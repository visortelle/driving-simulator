//! The other drivers, version 0 (slice 4): vehicles on the road network, as simulation state on the fixed clock.
//! The rules of the design (written in `docs/architecture.md`):
//! 1. The traffic is part of the state: complete in snapshots, simulated again in replays, the same everywhere.
//! 2. No shared random stream: every draw is a function of the traffic seed, the vehicle's identity and a counter of
//!    its own (`draw`). Who arrives where and when, with which route and character, is a schedule fixed by the seed;
//!    a blocked entry delays an arrival, never removes or reorders one.
//! 3. One step for all: each step reads the state as it was at its start, then writes, and the vehicles are stored
//!    in the order of their identities (`Traffic::step`).
//! 4. Plain arithmetic only: add, subtract, multiply, divide, square root, compare.
//! 5. Who gives way to whom is worked out once, as a table over the pairs of conflicting paths (`GiveWay`), and read
//!    through one function for every road user (`waits_for`).
//! 6. Parameters are data (`data/traffic/*.toml`, `TrafficConfig`), carried with the world.
//! 7. No client setting changes the simulation.
//!
//! And since review 1 of slice 4:
//! - The road is walked by distance, never one link at a time (slice 3's rule 1): a vehicle occupies every link its
//!   body covers, and room, priority and occupancy are read along the lanes joined end to end.
//! - The player's car is a road user like any other: its footprint occupies every lane and path it covers, so every
//!   check that reads the other vehicles reads it the same way (`Snapshot`).
//! - Where the traffic and the fault engine judge the same thing (an amber, a stop), both call one function.
//!
//! The driver model is the Intelligent Driver Model: free road toward a desired speed at or under the lane's limit
//! (and the speed a junction path's curve allows), and braking for what is ahead along the way: a road user, a line it
//! must stop at (red, an amber it can stop for, a stop sign, a give-way decision, no room to leave the junction or a
//! crossing). The vehicles are no rigid bodies: each is a kinematic box the physics is told about, so the player's car
//! meets them there.

use std::collections::BTreeMap;

use rapier3d::prelude::*;
#[cfg(test)]
use road_network::RoadKind;
use road_network::{
    ConnectorId, Control, JunctionId, LaneId, Light, Link, Location, Point, RoadMap, Turn,
};
use serde::{Deserialize, Serialize};

use crate::profile::{DrivingSide, Profile};
use crate::road::RoadState;
pub use crate::traffic_data::{
    Arrivals, DriverRanges, Gaps, KindSpec, Parking, TrafficConfig, Turns,
};
#[cfg(test)]
use crate::traffic_map::ROUNDING_M;
use crate::traffic_map::may_stop_any_time;
pub use crate::traffic_map::{Footprint, GiveWay, TrafficMap, Yield};

const DT: f64 = crate::DT as f64;
/// Below this speed (m/s) a road user is at rest: the fault engine's measurement, the same for every road user
/// (review of slice 4, round 1, F8). A measurement, not a parameter.
const REST: f64 = crate::judge::REST_SPEED as f64;
/// The radius around the player within which vehicles are reported for drawing: what is drawn, not what is
/// simulated (rule 7), so not a parameter of the driver model. 460 m covers the district's longest straight
/// sightline, the main road: 451.6 m from where it leaves the training ground to North street's far lane. A car
/// 1.8 m wide still measures 3.4 px at 250 m in the driver's view (75° over a window 720 px high), so a shorter
/// radius shows it appear out of nothing there; at 460 m it measures 1.8 px. The fog dims it but does not hide it
/// (T-2099).
pub const VIEW_RADIUS_M: f32 = 460.0;

/// Traffic on a drive: its data and its seed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TrafficSetup {
    pub config: TrafficConfig,
    pub seed: u64,
}

/// A draw in [0, 1): a function of the traffic seed, an identity and a counter of its own (rule 2), mixed with
/// SplitMix64's constants.
pub fn draw(seed: u64, identity: u64, counter: u32) -> f64 {
    let mut z = seed
        ^ identity.wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (u64::from(counter) + 1).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 53) as f64
}

/// The identity of the `k`-th arrival at entry `entry`.
fn arrival_identity(entry: u32, k: u32) -> u64 {
    (u64::from(entry) << 32) | u64::from(k)
}

/// The identity of the parked car in bay `bay`.
fn parked_identity(bay: u32) -> u64 {
    (0xFFFF_FFFFu64 << 32) | u64::from(bay)
}

/// One driver's own values, drawn when it arrives.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Driver {
    speed_factor: f64,
    time_gap: f64,
    min_gap: f64,
    accel: f64,
    decel: f64,
}

/// An arrival of the schedule: who, where, when, which route, which vehicle and driver.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Arrival {
    pub identity: u64,
    pub lane: LaneId,
    pub tick: u64,
    pub route: Vec<Link>,
    pub kind: u8,
    pub colour: u8,
    driver: Driver,
}

impl Arrival {
    /// The driver's values (speed factor, time gap, minimum gap, acceleration, deceleration), for the tests of rule 2.
    pub fn character(&self) -> [f64; 5] {
        let d = &self.driver;
        [d.speed_factor, d.time_gap, d.min_gap, d.accel, d.decel]
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Entry {
    lane: LaneId,
    /// The next arrival's number, and the tick it is due.
    next: u32,
    due: u64,
    /// Arrived, waiting for room to enter, in order.
    waiting: Vec<Arrival>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Car {
    identity: u64,
    kind: u8,
    colour: u8,
    driver: Driver,
    route: Vec<Link>,
    /// The link of the route the front is on, and how far along it the front is.
    step: u16,
    s: f64,
    v: f64,
    a: f64,
    entered: u64,
    /// Ticks at rest within the stop zone of a stop line ahead.
    stood: u32,
    /// Since when it has stood at a line, waiting to enter its junction.
    waiting_since: Option<u64>,
    /// The amber decided when it began, while it lasts: its group, and whether the driver goes on.
    amber: Option<(u32, bool)>,
    /// The junction path (an index into the route) the standoff rule let it enter: kept until it is on it.
    granted: Option<u16>,
    body: RigidBodyHandle,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Parked {
    identity: u64,
    kind: u8,
    colour: u8,
    centre: Point,
    direction: Point,
    collider: ColliderHandle,
}

/// The player's car as the other drivers see it at the start of the step.
#[derive(Clone, Copy, Debug)]
pub struct Player {
    pub outline: [Point; 4],
    pub velocity: Point,
    pub on: Option<Location>,
}

/// A contact between the player's car and another vehicle, raised once until they part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    pub place: Point,
    /// The player's speed and the other's, km/h.
    pub speeds_kmh: [f32; 2],
}

/// What a step reports, for the tests (nothing of it is state).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StepReport {
    pub arrived: Vec<Arrival>,
    pub entered: Vec<(u64, u64)>,
    pub left: Vec<(u64, u64)>,
}

/// A vehicle as the game draws it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrafficView {
    /// The road user's identity (rule 2), the same from tick to tick while it is on the road: the game keeps one
    /// drawn vehicle per road user by it, since a vehicle's place in the list changes as distances change.
    pub identity: u64,
    pub kind: u8,
    pub colour: [u8; 3],
    pub centre: Point,
    pub heading: Point,
    pub size: [f32; 3],
    pub speed: f32,
    pub braking: bool,
    /// -1 left, 1 right, 0 none.
    pub indicator: i8,
    pub parked: bool,
}

/// The traffic's state (rule 1): part of the simulation's state and its snapshots.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Traffic {
    entries: Vec<Entry>,
    /// The vehicles driving, in the order of their identities (rule 3).
    cars: Vec<Car>,
    parked: Vec<Parked>,
    /// The vehicles touching the player's car now.
    touching: Vec<u64>,
}

/// What a step needs to read.
pub(crate) struct Ctx<'a> {
    pub map: &'a RoadMap,
    pub tmap: &'a TrafficMap,
    pub profile: &'a Profile,
    pub road: &'a RoadState,
    pub setup: &'a TrafficSetup,
    pub player: Option<Player>,
}

impl Traffic {
    /// The traffic at tick 0: the first arrival of every entry scheduled, parked cars in the bays the seed fills.
    pub fn new(
        map: &RoadMap,
        tmap: &TrafficMap,
        setup: &TrafficSetup,
        physics: &mut PhysicsWorld,
    ) -> Traffic {
        let network = map.network();
        let config = &setup.config;
        let entries = tmap
            .entries
            .iter()
            .enumerate()
            .map(|(e, &(lane, per_hour))| Entry {
                lane,
                next: 0,
                due: headway(setup, e as u32, 0, per_hour),
                waiting: Vec::new(),
            })
            .collect();
        let mut parked = Vec::new();
        for (index, bay) in network.bays.iter().enumerate() {
            let identity = parked_identity(index as u32);
            if draw(setup.seed, identity, 0) >= config.parking.share {
                continue;
            }
            let n = bay.area.len() as f32;
            let centre = [
                bay.area.iter().map(|p| p[0]).sum::<f32>() / n,
                bay.area.iter().map(|p| p[1]).sum::<f32>() / n,
            ];
            let direction = map
                .locate_on(Link::Lane(bay.lane), centre)
                .map_or([0.0, -1.0], |at| at.direction);
            // The bay's size along its lane and across: a vehicle parks in it with its declared size, if it fits.
            let extent = |axis: Point| {
                let ds = bay.area.map(|p| f64::from(p[0] * axis[0] + p[1] * axis[1]));
                ds.iter().copied().fold(f64::MIN, f64::max)
                    - ds.iter().copied().fold(f64::MAX, f64::min)
            };
            let (long, wide) = (extent(direction), extent([-direction[1], direction[0]]));
            let fits = |k: &KindSpec| {
                k.length_m + 2.0 * config.parking.margin_m <= long
                    && k.width_m + 2.0 * config.parking.margin_m <= wide
            };
            let Some((kind, colour)) = pick_kind_where(setup, identity, fits) else {
                continue;
            };
            let spec = &config.kinds[kind as usize];
            let collider = physics.insert_collider(
                ColliderBuilder::cuboid(
                    (spec.width_m / 2.0) as f32,
                    (spec.height_m / 2.0) as f32,
                    (spec.length_m / 2.0) as f32,
                )
                .position(pose(centre, direction, spec.height_m / 2.0))
                .friction(0.5),
                None,
            );
            parked.push(Parked {
                identity,
                kind,
                colour,
                centre,
                direction,
                collider,
            });
        }
        Traffic {
            entries,
            cars: Vec::new(),
            parked,
            touching: Vec::new(),
        }
    }

    /// Number of vehicles driving.
    pub fn len(&self) -> usize {
        self.cars.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cars.is_empty()
    }

    /// The arrivals still waiting at the entries for room.
    pub fn waiting(&self) -> usize {
        self.entries.iter().map(|entry| entry.waiting.len()).sum()
    }

    /// One step (rule 3): every vehicle's next state from the state at the start of the step, then written; the
    /// arrivals due; the kinematic boxes moved to where the vehicles are.
    pub(crate) fn step(&mut self, ctx: &Ctx, now: u64, physics: &mut PhysicsWorld) -> StepReport {
        let mut report = StepReport::default();
        let cars = std::mem::take(&mut self.cars);
        let old = Snapshot::of(&cars, ctx, now);
        let mut next: Vec<Car> = Vec::with_capacity(cars.len());
        let mut gone: Vec<(u64, RigidBodyHandle)> = Vec::new();
        for (i, car) in cars.iter().enumerate() {
            let mut car = car.clone();
            let decision = plan(i, &old, ctx, now);
            let a = decision
                .accel
                .max(-ctx.setup.config.driver.emergency_decel_mps2);
            let mut v = car.v + a * DT;
            let mut ds = if v < 0.0 {
                let t = car.v / -a;
                v = 0.0;
                car.v * t / 2.0
            } else {
                (car.v + v) / 2.0 * DT
            };
            // Never into the road user ahead or past a line it must stop at, whatever the model says.
            if let Some(room) = decision.room
                && ds > room
            {
                ds = room.max(0.0);
                v = v.min(ds / DT);
            }
            car.a = a;
            car.v = v;
            car.s += ds;
            car.amber = decision.amber;
            car.stood = decision.stood;
            car.waiting_since = decision.waiting_since;
            car.granted = decision.granted;
            let mut left = false;
            while car.s > link_length(ctx.map, car.route[car.step as usize]) {
                car.s -= link_length(ctx.map, car.route[car.step as usize]);
                car.step += 1;
                if car.step as usize >= car.route.len() {
                    left = true;
                    break;
                }
                // The stop made and the wait belong to the junction ahead, not to a piece of lane: forgotten only
                // when the line is passed (review of slice 4, round 2, F2).
                if matches!(car.route[car.step as usize], Link::Connector(_)) {
                    car.stood = 0;
                    car.waiting_since = None;
                }
            }
            if car.granted.is_some_and(|k| car.step >= k) {
                car.granted = None;
            }
            if left {
                gone.push((car.identity, car.body));
                report.left.push((car.identity, now));
            } else {
                next.push(car);
            }
        }
        // Bodies leave in the order of their identities, so the physics' own lists do not depend on the storage.
        gone.sort_by_key(|&(identity, _)| identity);
        for (_, body) in gone {
            physics.remove_body_with_colliders(body, true);
        }
        // Arrivals: the schedule, then entering in order where there is room (rule 2), read from the step's start. Each
        // arrival waits at the entry of the lane its route needs (T-2229), in order of its tick and identity.
        let mut due = Vec::new();
        for (e, entry) in self.entries.iter_mut().enumerate() {
            let per_hour = ctx.tmap.entries[e].1;
            while entry.due <= now {
                due.push(schedule(ctx, e as u32, entry.next, entry.due));
                entry.next += 1;
                entry.due += headway(ctx.setup, e as u32, entry.next, per_hour);
            }
        }
        due.sort_by_key(|arrival| (arrival.tick, arrival.identity));
        for arrival in due {
            report.arrived.push(arrival.clone());
            let e =
                ctx.tmap.entry_of[arrival.lane as usize].expect("an arrival's lane is an entry");
            self.entries[e as usize].waiting.push(arrival);
        }
        for entry in self.entries.iter_mut() {
            if let Some(arrival) = entry.waiting.first()
                && let Some(v) = room_to_enter(&old, ctx, arrival)
            {
                let arrival = entry.waiting.remove(0);
                let spec = &ctx.setup.config.kinds[arrival.kind as usize];
                let (front, direction) = ctx.map.point_at(Link::Lane(arrival.lane), 0.0);
                let centre = [
                    front[0] - direction[0] * (spec.length_m / 2.0) as f32,
                    front[1] - direction[1] * (spec.length_m / 2.0) as f32,
                ];
                let body = insert_box(physics, spec, centre, direction);
                report.entered.push((arrival.identity, now));
                next.push(Car {
                    identity: arrival.identity,
                    kind: arrival.kind,
                    colour: arrival.colour,
                    driver: arrival.driver,
                    route: arrival.route,
                    step: 0,
                    s: 0.0,
                    v,
                    a: 0.0,
                    entered: now,
                    stood: 0,
                    waiting_since: None,
                    amber: None,
                    granted: None,
                    body,
                });
            }
        }
        // Stored in the order of their identities, whatever the order before (rule 3).
        next.sort_by_key(|car| car.identity);
        self.cars = next;
        for car in &self.cars {
            let spec = &ctx.setup.config.kinds[car.kind as usize];
            let (centre, direction) = centre_of(ctx.map, car, spec.length_m);
            if let Some(body) = physics.bodies.get_mut(car.body) {
                body.set_next_kinematic_position(pose(centre, direction, spec.height_m / 2.0));
            }
        }
        report
    }

    /// After the physics' step: the vehicles the player's car touches; those it did not touch before are contacts,
    /// with the player's speed and the other's. The player's is the size of `came_in`, its velocity on the ground as
    /// it came into the step (sideways included: review of slice 4, round 1, F11), not as the step left it: the
    /// step's solver has absorbed the impact by then, and a hit at 40 km/h read about 1 km/h (T-2098).
    pub fn contacts(
        &mut self,
        physics: &PhysicsWorld,
        chassis: RigidBodyHandle,
        came_in: [f32; 2],
    ) -> Vec<Contact> {
        let Some(body) = physics.bodies.get(chassis) else {
            return Vec::new();
        };
        let mut touching: Vec<(u64, Point, f32)> = Vec::new();
        for &collider in body.colliders() {
            for pair in physics.contact_pairs_with(collider) {
                if !pair.has_any_active_contact() {
                    continue;
                }
                let other = if pair.collider1 == collider {
                    pair.collider2
                } else {
                    pair.collider1
                };
                let car = self.cars.iter().find(|car| {
                    physics
                        .bodies
                        .get(car.body)
                        .is_some_and(|b| b.colliders().contains(&other))
                });
                let found = match car {
                    Some(car) => {
                        let at = physics.bodies[car.body].translation();
                        Some((car.identity, [at.x, at.z], (car.v * 3.6) as f32))
                    }
                    None => self
                        .parked
                        .iter()
                        .find(|parked| parked.collider == other)
                        .map(|parked| (parked.identity, parked.centre, 0.0)),
                };
                if let Some(found) = found {
                    touching.push(found);
                }
            }
        }
        touching.sort_by_key(|&(identity, _, _)| identity);
        touching.dedup_by_key(|t| t.0);
        let me = body.translation();
        let speed = (came_in[0] * came_in[0] + came_in[1] * came_in[1]).sqrt();
        let contacts = touching
            .iter()
            .filter(|(identity, _, _)| !self.touching.contains(identity))
            .map(|&(_, at, other)| Contact {
                place: [(me.x + at[0]) / 2.0, (me.z + at[1]) / 2.0],
                speeds_kmh: [speed * 3.6, other],
            })
            .collect();
        self.touching = touching.into_iter().map(|t| t.0).collect();
        contacts
    }

    /// The vehicles within `radius` of `around`, nearest first, for drawing.
    pub fn view(
        &self,
        map: &RoadMap,
        config: &TrafficConfig,
        around: Point,
        radius: f32,
    ) -> Vec<TrafficView> {
        let mut seen: Vec<(f32, u64, TrafficView)> = Vec::new();
        let near = |p: Point| {
            let (dx, dz) = (p[0] - around[0], p[1] - around[1]);
            dx * dx + dz * dz
        };
        for car in &self.cars {
            let spec = &config.kinds[car.kind as usize];
            let (centre, heading) = centre_of(map, car, spec.length_m);
            let d = near(centre);
            if d > radius * radius {
                continue;
            }
            seen.push((
                d,
                car.identity,
                TrafficView {
                    identity: car.identity,
                    kind: car.kind,
                    colour: spec.colours[car.colour as usize],
                    centre,
                    heading,
                    size: [
                        spec.width_m as f32,
                        spec.height_m as f32,
                        spec.length_m as f32,
                    ],
                    speed: car.v as f32,
                    braking: car.a < -0.5 || car.v < REST,
                    indicator: indicator(map, car, config.gaps.indicator_m),
                    parked: false,
                },
            ));
        }
        for parked in &self.parked {
            let spec = &config.kinds[parked.kind as usize];
            let d = near(parked.centre);
            if d > radius * radius {
                continue;
            }
            seen.push((
                d,
                parked.identity,
                TrafficView {
                    identity: parked.identity,
                    kind: parked.kind,
                    colour: spec.colours[parked.colour as usize],
                    centre: parked.centre,
                    heading: parked.direction,
                    size: [
                        spec.width_m as f32,
                        spec.height_m as f32,
                        spec.length_m as f32,
                    ],
                    speed: 0.0,
                    braking: false,
                    indicator: 0,
                    parked: true,
                },
            ));
        }
        seen.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        seen.into_iter().map(|(_, _, view)| view).collect()
    }

    /// Every driving vehicle: identity, centre, heading, size and speed (for the tests' checks).
    pub fn vehicles(
        &self,
        map: &RoadMap,
        config: &TrafficConfig,
    ) -> Vec<(u64, Point, Point, [f32; 2], f32)> {
        self.cars
            .iter()
            .map(|car| {
                let spec = &config.kinds[car.kind as usize];
                let (centre, heading) = centre_of(map, car, spec.length_m);
                (
                    car.identity,
                    centre,
                    heading,
                    [spec.width_m as f32, spec.length_m as f32],
                    car.v as f32,
                )
            })
            .collect()
    }

    /// Every parked car's box (for the tests' checks).
    pub fn parked_footprints(&self, config: &TrafficConfig) -> Vec<(u64, Footprint)> {
        self.parked
            .iter()
            .map(|parked| {
                let spec = &config.kinds[parked.kind as usize];
                (
                    parked.identity,
                    Footprint::new(parked.centre, parked.direction, spec.width_m, spec.length_m),
                )
            })
            .collect()
    }

    /// For each driving vehicle: identity, the link its front is on, how far along, its speed, since when it has
    /// waited at a line, and when it entered (for the restore check and the tests).
    pub fn positions(&self) -> Vec<(u64, Link, f64, f64, Option<u64>, u64)> {
        self.cars
            .iter()
            .map(|car| {
                (
                    car.identity,
                    car.route[car.step as usize],
                    car.s,
                    car.v,
                    car.waiting_since,
                    car.entered,
                )
            })
            .collect()
    }

    /// For each driving vehicle, how far a corner of its box lies outside the bands of the lanes and paths it covers
    /// (negative inside), with no allowance (review of slice 4, round 2, F10): the tests' check that no vehicle leaves
    /// the band of its lane or path. Behind a route's start (a vehicle entering), the first lane's band goes on along
    /// its direction.
    pub fn band_excess(&self, map: &RoadMap, config: &TrafficConfig) -> Vec<(u64, f64)> {
        let network = map.network();
        let half = |link: Link| match link {
            Link::Lane(id) => f64::from(network.lanes[id as usize].width) / 2.0,
            Link::Connector(id) => f64::from(network.connectors[id as usize].width) / 2.0,
        };
        self.cars
            .iter()
            .map(|car| {
                let spec = &config.kinds[car.kind as usize];
                let (centre, heading) = centre_of(map, car, spec.length_m);
                let footprint = Footprint::new(centre, heading, spec.width_m, spec.length_m);
                let covered = covered(map, car, spec.length_m);
                let (start, d) = map.point_at(car.route[0], 0.0);
                let worst = footprint
                    .corners
                    .iter()
                    .map(|corner| {
                        let v = [corner[0] - start[0], corner[1] - start[1]];
                        if car.step == 0 && v[0] * d[0] + v[1] * d[1] < 0.0 {
                            return f64::from((d[0] * v[1] - d[1] * v[0]).abs())
                                - half(car.route[0]);
                        }
                        covered
                            .iter()
                            .map(|&(link, _, _)| {
                                f64::from(map.project(link, *corner).offset.abs()) - half(link)
                            })
                            .fold(f64::MAX, f64::min)
                    })
                    .fold(f64::MIN, f64::max);
                (car.identity, worst)
            })
            .collect()
    }

    /// For each driving vehicle: how far its collider in the physics is from the box the traffic says it is, corner by
    /// corner on the ground, and in height and size (review of slice 4, round 2, F10): the tests' check that the
    /// colliders are the vehicles.
    pub fn collider_mismatch(
        &self,
        map: &RoadMap,
        config: &TrafficConfig,
        physics: &PhysicsWorld,
    ) -> Vec<(u64, f32)> {
        self.cars
            .iter()
            .map(|car| {
                let spec = &config.kinds[car.kind as usize];
                let (centre, heading) = centre_of(map, car, spec.length_m);
                let logical = Footprint::new(centre, heading, spec.width_m, spec.length_m);
                let body = &physics.bodies[car.body];
                let Some(collider) = body
                    .colliders()
                    .first()
                    .and_then(|&c| physics.colliders.get(c))
                else {
                    return (car.identity, f32::MAX);
                };
                let Some(cuboid) = collider.shape().as_cuboid() else {
                    return (car.identity, f32::MAX);
                };
                let h = cuboid.half_extents;
                let height = (spec.height_m / 2.0) as f32;
                let mut worst = (h.y - height).abs();
                // The shape can be offset on its body. Check both even before physics synchronises them.
                for pose in [body.position(), collider.position()] {
                    let actual =
                        [(-h.x, -h.z), (h.x, -h.z), (h.x, h.z), (-h.x, h.z)].map(|(x, z)| {
                            let p = pose.rotation * Vector::new(x, 0.0, z) + pose.translation;
                            worst = worst.max((p.y - height).abs());
                            [p.x, p.z]
                        });
                    for p in logical.corners {
                        let nearest = actual
                            .iter()
                            .map(|q| ((q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2)).sqrt())
                            .fold(f32::MAX, f32::min);
                        worst = worst.max(nearest);
                    }
                }
                (car.identity, worst)
            })
            .collect()
    }

    /// The signal group of the next junction path of vehicle `identity`, if it is under a signal (for the tests).
    pub fn next_signal(&self, map: &RoadMap, identity: u64) -> Option<u32> {
        let car = self.cars.iter().find(|car| car.identity == identity)?;
        car.route[car.step as usize..]
            .iter()
            .find_map(|link| match *link {
                Link::Connector(c) => match map.network().connectors[c as usize].control {
                    Control::Signal(group) => Some(Some(group)),
                    _ => Some(None),
                },
                Link::Lane(_) => None,
            })?
    }

    /// For the tests of rule 3: the vehicles stored in another order.
    pub fn reverse_storage(&mut self) {
        self.cars.reverse();
    }

    /// For the tests of rule 3: the vehicles stored in an order a generator seeded with `seed` picks.
    pub fn shuffle_storage(&mut self, seed: u64) {
        for i in (1..self.cars.len()).rev() {
            let j = (draw(seed, i as u64, 0) * (i + 1) as f64) as usize;
            self.cars.swap(i, j.min(i));
        }
    }

    /// Refuses a state the step or the view could not run on this network and data: every index they follow is
    /// checked (review of slice 4, round 2, F7) — the vehicles' kinds, colours, routes, places, bodies, grants and
    /// ambers; the parked cars' kinds, colours and colliders; the entries, which must be the network's, in its order,
    /// and the arrivals waiting at them.
    pub fn check(
        &self,
        map: &RoadMap,
        tmap: &TrafficMap,
        config: &TrafficConfig,
        physics: &PhysicsWorld,
    ) -> Result<(), String> {
        let network = map.network();
        let link_ok = |link: &Link| match *link {
            Link::Lane(id) => (id as usize) < network.lanes.len(),
            Link::Connector(id) => (id as usize) < network.connectors.len(),
        };
        let looks_ok = |kind: u8, colour: u8| {
            config
                .kinds
                .get(kind as usize)
                .is_some_and(|k| (colour as usize) < k.colours.len())
        };
        let cars_ok = self.cars.iter().all(|car| {
            !car.route.is_empty()
                && car.route.iter().all(link_ok)
                && (car.step as usize) < car.route.len()
                && car.s.is_finite()
                && car.s >= 0.0
                && car.v.is_finite()
                && car.v >= 0.0
                && car.a.is_finite()
                && looks_ok(car.kind, car.colour)
                && physics.bodies.get(car.body).is_some()
                && car.granted.is_none_or(|k| (k as usize) < car.route.len())
                && car
                    .amber
                    .is_none_or(|(group, _)| (group as usize) < network.groups.len())
        });
        let ordered = self
            .cars
            .windows(2)
            .all(|pair| pair[0].identity < pair[1].identity);
        let parked_ok = self.parked.iter().all(|parked| {
            looks_ok(parked.kind, parked.colour) && physics.colliders.get(parked.collider).is_some()
        });
        let entries_ok = self.entries.len() == tmap.entries.len()
            && self
                .entries
                .iter()
                .zip(&tmap.entries)
                .all(|(entry, &(lane, _))| {
                    entry.lane == lane
                        && entry.waiting.iter().all(|arrival| {
                            arrival.lane == lane
                                && looks_ok(arrival.kind, arrival.colour)
                                && !arrival.route.is_empty()
                                && arrival.route.iter().all(link_ok)
                        })
                });
        if cars_ok && ordered && parked_ok && entries_ok {
            Ok(())
        } else {
            Err(
                "the traffic's state does not fit the road network and the traffic's data"
                    .to_string(),
            )
        }
    }
}

/// The k-th headway at entry `e`, in ticks: uniform between half and one and a half times the mean (a uniform draw,
/// as an exponential would need a logarithm: rule 4).
fn headway(setup: &TrafficSetup, e: u32, k: u32, per_hour: f64) -> u64 {
    let mean = 3600.0 / per_hour * 60.0;
    let ticks = mean * (0.5 + draw(setup.seed, arrival_identity(e, k), 0));
    (ticks + 0.5) as u64
}

fn pick_kind(setup: &TrafficSetup, identity: u64) -> (u8, u8) {
    pick_kind_where(setup, identity, |_| true).expect("the data has a kind with a share")
}

/// A vehicle kind drawn by the shares among the kinds `allowed` picks, and a colour of it.
fn pick_kind_where(
    setup: &TrafficSetup,
    identity: u64,
    allowed: impl Fn(&KindSpec) -> bool,
) -> Option<(u8, u8)> {
    let kinds = &setup.config.kinds;
    let total: f64 = kinds.iter().filter(|k| allowed(k)).map(|k| k.share).sum();
    if total <= 0.0 {
        return None;
    }
    let mut pick = draw(setup.seed, identity, 1) * total;
    let mut kind = None;
    for (i, spec) in kinds.iter().enumerate().filter(|(_, k)| allowed(k)) {
        kind = Some(i);
        if pick < spec.share {
            break;
        }
        pick -= spec.share;
    }
    let kind = kind?;
    let colours = kinds[kind].colours.len();
    let colour = ((draw(setup.seed, identity, 2) * colours as f64) as usize).min(colours - 1);
    Some((kind as u8, colour as u8))
}

/// The arrival `k` at entry `e`: its vehicle, driver and route, all drawn from the seed and its identity. It takes the
/// lane its route needs among its entry's candidates, the entries beside it going the same way (T-2229).
fn schedule(ctx: &Ctx, e: u32, k: u32, tick: u64) -> Arrival {
    let setup = ctx.setup;
    let identity = arrival_identity(e, k);
    let (kind, colour) = pick_kind(setup, identity);
    let ranges = &setup.config.driver;
    let within = |range: [f64; 2], counter: u32| {
        range[0] + (range[1] - range[0]) * draw(setup.seed, identity, counter)
    };
    let driver = Driver {
        speed_factor: within(ranges.speed_factor, 3),
        time_gap: within(ranges.time_gap_s, 4),
        min_gap: within(ranges.min_gap_m, 5),
        accel: within(ranges.max_accel_mps2, 6),
        decel: within(ranges.comfort_decel_mps2, 7),
    };
    let lanes = &ctx.tmap.candidates[ctx.tmap.entry_candidates[e as usize] as usize];
    let route = route(ctx, identity, lanes);
    let Link::Lane(lane) = route[0] else {
        unreachable!("a route starts on a lane")
    };
    Arrival {
        identity,
        lane,
        tick,
        route,
        kind,
        colour,
        driver,
    }
}

/// A route to a way out from one of `lanes`, the entries side by side (T-2229): drawn over the turns they offer
/// together, so that the vehicle enters on the lane its route needs. Each candidate is a lane and the links that led to
/// it. Before candidates are compared, each follows the lanes joined end to end to the end of its run, so where a lane
/// is cut changes nothing (rule 13 of the system model). At a junction a turn is drawn by the turning shares among
/// those any candidate offers toward a way out; after the data's number of junctions, the turn of the first path
/// nearest a way out. The targets of that turn's paths are the next candidates, one per lane, the first path into it
/// kept. Where the runs end at different places, the place of a drawn candidate is kept. At the end one candidate is
/// drawn, and its links are the route. Every order is the entries' and the network's lists of successors, which a cut
/// keeps. With one lane whose paths at each junction differ in turn, the route is the one drawn before T-2229.
fn route(ctx: &Ctx, identity: u64, lanes: &[LaneId]) -> Vec<Link> {
    let network = ctx.map.network();
    let turns = &ctx.setup.config.turns;
    let seed = ctx.setup.seed;
    let to = |c: ConnectorId| network.connectors[c as usize].to;
    let to_exit = |c: ConnectorId| ctx.tmap.to_exit[to(c) as usize];
    let turn_of = |c: ConnectorId| network.connectors[c as usize].turn;
    let share = |turn: Turn| match turn {
        Turn::Left => turns.left,
        Turn::Straight => turns.straight,
        Turn::Right => turns.right,
    };
    let limit = 4 * network.lanes.len().max(1);
    // Every link walked, with the one before it (`usize::MAX`: none). A candidate is its last link, a lane; its history
    // is never copied.
    let mut links: Vec<(usize, Link)> = Vec::new();
    let lane_at = |links: &[(usize, Link)], i: usize| match links[i].1 {
        Link::Lane(id) => id,
        Link::Connector(_) => unreachable!("a candidate ends on a lane"),
    };
    let mut candidates: Vec<usize> = lanes
        .iter()
        .map(|&id| {
            links.push((usize::MAX, Link::Lane(id)));
            links.len() - 1
        })
        .collect();
    let mut junctions = 0u32;
    for _ in 0..limit {
        // Each candidate to the end of its run.
        for candidate in &mut candidates {
            for _ in 0..limit {
                let next = network.lanes[lane_at(&links, *candidate) as usize]
                    .next
                    .iter()
                    .find_map(|link| match link {
                        Link::Lane(id) => Some(*id),
                        Link::Connector(_) => None,
                    });
                let Some(next) = next else { break };
                links.push((*candidate, Link::Lane(next)));
                *candidate = links.len() - 1;
            }
        }
        // Where each run ends: before a junction, or where the network ends.
        let places: Vec<Option<JunctionId>> = candidates
            .iter()
            .map(|&i| {
                network.lanes[lane_at(&links, i) as usize]
                    .next
                    .iter()
                    .find_map(|link| match link {
                        Link::Connector(c) => Some(network.connectors[*c as usize].junction),
                        Link::Lane(_) => None,
                    })
            })
            .collect();
        if places.iter().any(|place| *place != places[0]) {
            let drawn = ((draw(seed, identity, 8) * candidates.len() as f64) as usize)
                .min(candidates.len() - 1);
            let keep = places[drawn];
            candidates = candidates
                .into_iter()
                .zip(places)
                .filter(|&(_, place)| place == keep)
                .map(|(i, _)| i)
                .collect();
        }
        let paths: Vec<(usize, ConnectorId)> = candidates
            .iter()
            .flat_map(|&i| {
                network.lanes[lane_at(&links, i) as usize]
                    .next
                    .iter()
                    .filter_map(move |link| match link {
                        Link::Connector(c) if to_exit(*c) != u32::MAX => Some((i, *c)),
                        _ => None,
                    })
            })
            .collect();
        if paths.is_empty() {
            break;
        }
        let chosen: Vec<(usize, ConnectorId)> =
            if junctions >= ctx.setup.config.arrivals.max_junctions {
                let best = paths.iter().map(|&(_, c)| to_exit(c)).min().unwrap();
                let first = paths.iter().find(|&&(_, c)| to_exit(c) == best).unwrap().1;
                paths
                    .iter()
                    .copied()
                    .filter(|&(_, c)| turn_of(c) == turn_of(first) && to_exit(c) == best)
                    .collect()
            } else {
                let mut kinds: Vec<Turn> = Vec::new();
                for &(_, c) in &paths {
                    if !kinds.contains(&turn_of(c)) {
                        kinds.push(turn_of(c));
                    }
                }
                let total: f64 = kinds.iter().map(|&turn| share(turn)).sum();
                let mut pick = draw(seed, identity, 10 + junctions) * total;
                let mut kind = kinds[kinds.len() - 1];
                for &turn in &kinds {
                    if pick < share(turn) {
                        kind = turn;
                        break;
                    }
                    pick -= share(turn);
                }
                if total <= 0.0 {
                    kind = kinds[0];
                }
                paths
                    .iter()
                    .copied()
                    .filter(|&(_, c)| turn_of(c) == kind)
                    .collect()
            };
        let mut next: Vec<usize> = Vec::new();
        for (i, c) in chosen {
            if next.iter().any(|&j| lane_at(&links, j) == to(c)) {
                continue;
            }
            links.push((i, Link::Connector(c)));
            links.push((links.len() - 1, Link::Lane(to(c))));
            next.push(links.len() - 1);
        }
        candidates = next;
        junctions += 1;
    }
    let drawn =
        ((draw(seed, identity, 9) * candidates.len() as f64) as usize).min(candidates.len() - 1);
    let mut route = Vec::new();
    let mut at = candidates[drawn];
    while at != usize::MAX {
        route.push(links[at].1);
        at = links[at].0;
    }
    route.reverse();
    route
}

fn link_length(map: &RoadMap, link: Link) -> f64 {
    f64::from(map.length(link))
}

/// The place `back` metres behind a car's front along its route, and the direction there; behind the route's
/// start, on along its first link's direction (a vehicle entering keeps its length behind the lane's start: review
/// of slice 4, round 1, F2).
fn along_route(map: &RoadMap, car: &Car, back: f64) -> (Point, Point) {
    let mut step = car.step as usize;
    let mut s = car.s - back;
    while s < 0.0 && step > 0 {
        step -= 1;
        s += link_length(map, car.route[step]);
    }
    if s < 0.0 {
        let (start, d) = map.point_at(car.route[0], 0.0);
        let s = s as f32;
        return ([start[0] + d[0] * s, start[1] + d[1] * s], d);
    }
    map.point_at(car.route[step], s as f32)
}

/// Where a vehicle's box is, and which way it points: its body lies along the line from its rear to its front, both
/// on its route, as a car's body follows its axles; not along the direction at its middle, which on a bend or where a
/// turn begins would swing its corners out of the band (review of slice 4, round 2, F10).
fn centre_of(map: &RoadMap, car: &Car, length: f64) -> (Point, Point) {
    let (front, there) = along_route(map, car, 0.0);
    let (rear, _) = along_route(map, car, length);
    let (dx, dz) = (front[0] - rear[0], front[1] - rear[1]);
    let chord = (dx * dx + dz * dz).sqrt();
    let heading = if chord > 1e-3 {
        [dx / chord, dz / chord]
    } else {
        there
    };
    (
        [(front[0] + rear[0]) / 2.0, (front[1] + rear[1]) / 2.0],
        heading,
    )
}

/// The links a car's body covers, with where its rear and front are on each (m along it).
fn covered(map: &RoadMap, car: &Car, length: f64) -> Vec<(Link, f64, f64)> {
    let mut links = Vec::new();
    let mut step = car.step as usize;
    let (mut front, mut rear) = (car.s, car.s - length);
    loop {
        let link = car.route[step];
        links.push((link, rear.max(0.0), front.min(link_length(map, link))));
        if rear >= 0.0 || step == 0 {
            break;
        }
        step -= 1;
        let previous = link_length(map, car.route[step]);
        front += previous;
        rear += previous;
    }
    links
}

/// The body's pose: its centre `lift` above the ground, its length along `direction`.
fn pose(centre: Point, direction: Point, lift: f64) -> Pose {
    // The box's -z points along `direction`: the rotation about y by the angle whose cosine is -dz and sine -dx,
    // from its half-angle's cosine and sine (plain arithmetic).
    let (dx, dz) = (f64::from(direction[0]), f64::from(direction[1]));
    let cos_half = ((1.0 - dz) / 2.0).max(0.0).sqrt();
    let sin_half = ((1.0 + dz) / 2.0).max(0.0).sqrt() * if dx > 0.0 { -1.0 } else { 1.0 };
    Pose::from_parts(
        Vector::new(centre[0], lift as f32, centre[1]),
        Rotation::from_xyzw(0.0, sin_half as f32, 0.0, cos_half as f32),
    )
}

fn insert_box(
    physics: &mut PhysicsWorld,
    spec: &KindSpec,
    centre: Point,
    direction: Point,
) -> RigidBodyHandle {
    let body = RigidBodyBuilder::kinematic_position_based()
        .pose(pose(centre, direction, spec.height_m / 2.0))
        .can_sleep(false);
    let collider = ColliderBuilder::cuboid(
        (spec.width_m / 2.0) as f32,
        (spec.height_m / 2.0) as f32,
        (spec.length_m / 2.0) as f32,
    )
    .friction(0.5);
    physics.insert(body, collider).0
}

/// -1 left, 1 right: the indicator on toward a turn within `within` metres ahead, or while turning.
fn indicator(map: &RoadMap, car: &Car, within: f64) -> i8 {
    let network = map.network();
    let mut distance = -car.s;
    for &link in &car.route[car.step as usize..] {
        if distance > within {
            break;
        }
        if let Link::Connector(c) = link {
            return match network.connectors[c as usize].turn {
                Turn::Left => -1,
                Turn::Right => 1,
                Turn::Straight => 0,
            };
        }
        distance += link_length(map, link);
    }
    0
}

/// Who a part of a lane or path is occupied by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Who {
    Car(usize),
    Player,
}

/// A road user on a lane or path: where its front and rear are along it (m), and its speed along it.
#[derive(Clone, Copy, Debug)]
struct Occupant {
    front: f64,
    rear: f64,
    speed: f64,
    who: Who,
}

/// The player's approach to a junction: the paths it could take from the lane it is on, how far its front is from
/// them along the lanes joined end to end, and its speed along them.
#[derive(Clone, Debug)]
struct Approach {
    junction: JunctionId,
    paths: Vec<ConnectorId>,
    distance: f64,
    speed: f64,
}

/// The player's car as the step reads it.
struct PlayerSeen {
    footprint: Footprint,
    approach: Option<Approach>,
}

/// The state at the start of the step, as every vehicle reads it (rule 3).
struct Snapshot<'a> {
    cars: &'a [Car],
    /// Per link: the road users on it, the player's car among them, by where their fronts are, then identity.
    on: BTreeMap<Link, Vec<Occupant>>,
    /// Per junction path: the vehicles coming to it along their routes, with their distance to its start.
    coming: BTreeMap<ConnectorId, Vec<(usize, f64)>>,
    player: Option<PlayerSeen>,
    /// The junction paths a vehicle holds a grant of the standoff rule for: reserved for it (review of slice 4, round
    /// 2, F1).
    reserved: BTreeMap<ConnectorId, usize>,
    /// Per vehicle: whether the rules alone, without the standoff rule, let it enter the junction path ahead now.
    free: Vec<bool>,
    /// Per vehicle: the amber it decided on at the start of the step (`amber_now`), and its decision at the junction
    /// ahead by the rules alone (`junction` without the standoff rule). The plan reads both rather than work them out
    /// again: only where the standoff rule covers a vehicle can its decision differ (`Snapshot::decision`).
    amber: Vec<Option<(u32, bool)>>,
    ahead: Vec<Option<AtJunction>>,
    /// Per junction in a standoff: the one vehicle the standoff rule lets go.
    winner: BTreeMap<JunctionId, usize>,
}

impl<'a> Snapshot<'a> {
    fn of(cars: &'a [Car], ctx: &Ctx, now: u64) -> Snapshot<'a> {
        let map = ctx.map;
        let network = map.network();
        let config = &ctx.setup.config;
        let look = config.driver.look_ahead_m;
        let mut on: BTreeMap<Link, Vec<Occupant>> = BTreeMap::new();
        let mut coming: BTreeMap<ConnectorId, Vec<(usize, f64)>> = BTreeMap::new();
        let mut reserved: BTreeMap<ConnectorId, usize> = BTreeMap::new();
        for (i, car) in cars.iter().enumerate() {
            // Every link its body covers, however short (slice 3's rule 1).
            let length = config.kinds[car.kind as usize].length_m;
            let mut step = car.step as usize;
            let (mut front, mut rear) = (car.s, car.s - length);
            loop {
                on.entry(car.route[step]).or_default().push(Occupant {
                    front,
                    rear,
                    speed: car.v,
                    who: Who::Car(i),
                });
                if rear >= 0.0 || step == 0 {
                    break;
                }
                step -= 1;
                let previous = link_length(map, car.route[step]);
                front += previous;
                rear += previous;
            }
            let here = car.route[car.step as usize];
            let mut distance = link_length(map, here) - car.s;
            for &ahead in &car.route[car.step as usize + 1..] {
                if distance > look {
                    break;
                }
                if let Link::Connector(c) = ahead {
                    coming.entry(c).or_default().push((i, distance));
                }
                distance += link_length(map, ahead);
            }
            if let Some(k) = car.granted
                && let Some(&Link::Connector(c)) = car.route.get(k as usize)
            {
                reserved.insert(c, i);
            }
        }
        // The player's car: its footprint on every lane and path it covers, with its speed along each.
        let player = ctx.player.map(|player| {
            let footprint = Footprint {
                corners: player.outline,
            };
            let samples = footprint.samples();
            let mut links: Vec<Link> = Vec::new();
            for p in &samples {
                links.extend(map.locate_lane(*p).map(|at| at.on));
                links.extend(map.locate_connector(*p).map(|at| at.on));
                if let Some(j) = map.junction_at(*p) {
                    links.extend(
                        network.junctions[j as usize]
                            .connectors
                            .iter()
                            .map(|&c| Link::Connector(c)),
                    );
                }
            }
            links.sort();
            links.dedup();
            for link in links {
                let half = match link {
                    Link::Lane(id) => network.lanes[id as usize].width,
                    Link::Connector(id) => network.connectors[id as usize].width,
                } / 2.0;
                let (mut lo, mut hi, mut direction) = (f64::MAX, f64::MIN, [0.0f32; 2]);
                for p in &samples {
                    let at = map.project(link, *p);
                    if at.offset.abs() <= half {
                        lo = lo.min(f64::from(at.s));
                        hi = hi.max(f64::from(at.s));
                        direction = at.direction;
                    }
                }
                if lo <= hi {
                    let speed = f64::from(
                        player.velocity[0] * direction[0] + player.velocity[1] * direction[1],
                    );
                    on.entry(link).or_default().push(Occupant {
                        front: hi,
                        rear: lo,
                        speed,
                        who: Who::Player,
                    });
                }
            }
            PlayerSeen {
                footprint,
                approach: approach(map, &player, look),
            }
        });
        let key = |occupant: &Occupant| match occupant.who {
            Who::Car(i) => cars[i].identity,
            Who::Player => u64::MAX,
        };
        for list in on.values_mut() {
            list.sort_by(|a, b| a.front.total_cmp(&b.front).then(key(a).cmp(&key(b))));
        }
        let mut snapshot = Snapshot {
            cars,
            on,
            coming,
            player,
            reserved,
            free: Vec::new(),
            winner: BTreeMap::new(),
            amber: Vec::new(),
            ahead: Vec::new(),
        };
        // First the rules alone: who may enter its junction path now without the standoff rule.
        let amber: Vec<Option<(u32, bool)>> = (0..cars.len())
            .map(|i| amber_now(i, &snapshot, ctx, now))
            .collect();
        let ahead: Vec<Option<AtJunction>> = (0..cars.len())
            .map(|i| junction(i, &snapshot, ctx, now, amber[i], false))
            .collect();
        let free: Vec<bool> = ahead.iter().map(|at| at.is_some_and(|j| j.may)).collect();
        // Then the standoff rule: at each junction, of those that only other road users hold, standing at their lines
        // for longer than the standoff time, the first to have stopped (then the lower identity) is the one that goes.
        let mut winner: BTreeMap<JunctionId, (u64, u64, usize)> = BTreeMap::new();
        for (i, car) in cars.iter().enumerate() {
            let (Some(since), false) = (car.waiting_since, free[i]) else {
                continue;
            };
            if !ahead[i].is_some_and(|at| at.others_only) {
                continue;
            }
            let Some((_, c, d_line)) = next_path(map, car, config.gaps.decide_m) else {
                continue;
            };
            let standing = car.v < REST && d_line <= config.gaps.stop_zone_m;
            if !standing || ((now - since) as f64 * DT) < config.gaps.standoff_s {
                continue;
            }
            let junction = network.connectors[c as usize].junction;
            let entry = winner.entry(junction).or_insert((since, car.identity, i));
            if (since, car.identity) < (entry.0, entry.1) {
                *entry = (since, car.identity, i);
            }
        }
        snapshot.free = free;
        snapshot.winner = winner.into_iter().map(|(j, (_, _, i))| (j, i)).collect();
        snapshot.amber = amber;
        snapshot.ahead = ahead;
        snapshot
    }

    /// Vehicle `i`'s decision at the junction ahead, the standoff rule included. The rules alone decided it in
    /// `Snapshot::of`, and that decision stands unless the standoff rule covers the vehicle at that path: a grant it
    /// holds for it, or the junction's winner (`clear_to_enter`'s exemption). Only then is it decided again.
    fn decision(&self, i: usize, ctx: &Ctx, now: u64) -> Option<AtJunction> {
        let car = &self.cars[i];
        match self.ahead[i] {
            Some(at)
                if car.granted == Some(at.k as u16)
                    || self.winner.get(&at.junction) == Some(&i) =>
            {
                junction(i, self, ctx, now, self.amber[i], true)
            }
            at => at,
        }
    }

    /// The road users on `link` other than car `i`.
    fn others(&self, link: Link, i: usize) -> impl Iterator<Item = &Occupant> {
        self.on
            .get(&link)
            .into_iter()
            .flatten()
            .filter(move |occupant| occupant.who != Who::Car(i))
    }
}

/// The player's approach: from the lane its middle is on, along the lanes joined end to end, to the paths of the
/// junction ahead (review of slice 4, round 1, F1: however the lanes are cut), measured from its front as a vehicle's
/// is (round 2, F5).
fn approach(map: &RoadMap, player: &Player, look: f64) -> Option<Approach> {
    let network = map.network();
    let on = player.on?;
    let Link::Lane(mut lane) = on.on else {
        return None;
    };
    let speed =
        f64::from(player.velocity[0] * on.direction[0] + player.velocity[1] * on.direction[1]);
    let front = player
        .outline
        .iter()
        .map(|corner| f64::from(map.project(on.on, *corner).s))
        .fold(f64::MIN, f64::max);
    let mut distance = link_length(map, on.on) - front;
    loop {
        let data = &network.lanes[lane as usize];
        if let Some(next) = data.next.iter().find_map(|link| match link {
            Link::Lane(id) => Some(*id),
            Link::Connector(_) => None,
        }) {
            if distance > look {
                return None;
            }
            distance += link_length(map, Link::Lane(next));
            lane = next;
            continue;
        }
        let paths: Vec<ConnectorId> = data
            .next
            .iter()
            .filter_map(|link| match link {
                Link::Connector(c) => Some(*c),
                Link::Lane(_) => None,
            })
            .collect();
        let junction = network.connectors[*paths.first()? as usize].junction;
        return Some(Approach {
            junction,
            paths,
            distance,
            speed,
        });
    }
}

/// A vehicle's decision for the step.
struct Decision {
    accel: f64,
    /// How far it may move at most this step (the road user ahead, a line it must stop at).
    room: Option<f64>,
    amber: Option<(u32, bool)>,
    stood: u32,
    waiting_since: Option<u64>,
    granted: Option<u16>,
}

/// The Intelligent Driver Model's acceleration toward `v0`, behind an obstacle `gap` metres ahead moving at `lead`.
/// No floor under the desired speed (review of slice 4, round 2, F11): at it, a free driver does not accelerate.
fn idm(driver: &Driver, v: f64, v0: f64, obstacle: Option<(f64, f64)>) -> f64 {
    let free = if v0 > 0.0 {
        let r = v / v0;
        1.0 - r * r * r * r
    } else if v > 0.0 {
        -1.0
    } else {
        0.0
    };
    match obstacle {
        None => driver.accel * free,
        Some((gap, lead)) => {
            let dv = v - lead;
            let wanted = driver.min_gap
                + (v * driver.time_gap + v * dv / (2.0 * (driver.accel * driver.decel).sqrt()))
                    .max(0.0);
            let gap = gap.max(0.01);
            driver.accel * (free - (wanted / gap) * (wanted / gap))
        }
    }
}

/// The amber of the signal path ahead, decided when it begins (review of slice 4, round 1, F6): the driver goes on
/// only where the profile's rule excuses it, by the fault engine's own function, policy included (round 2, F8), and
/// it is across before red at its speed, with room to leave the junction; otherwise it stops. An amber first seen
/// later is one it could have stopped for.
fn amber_now(i: usize, old: &Snapshot, ctx: &Ctx, now: u64) -> Option<(u32, bool)> {
    let car = &old.cars[i];
    let map = ctx.map;
    let network = map.network();
    let config = &ctx.setup.config;
    let mut amber = car.amber;
    if let Some((group, _)) = amber
        && ctx.road.light(map, ctx.profile, group, now) != Light::Amber
    {
        amber = None;
    }
    if let Some((k, c, d_line)) = next_path(map, car, config.driver.look_ahead_m)
        && let Control::Signal(group) = network.connectors[c as usize].control
        && ctx.road.light(map, ctx.profile, group, now) == Light::Amber
        && amber.is_none_or(|(g, _)| g != group)
    {
        let begins = now == 0 || ctx.road.light(map, ctx.profile, group, now - 1) != Light::Amber;
        let length = config.kinds[car.kind as usize].length_m;
        let go = begins
            && crate::street::amber_excused(ctx.profile, d_line as f32, car.v as f32)
            && d_line <= car.v * ctx.tmap.amber_s[group as usize]
            && room_after(old, ctx, car, i, k, length, now);
        amber = Some((group, go));
    }
    amber
}

/// What a vehicle decides at the junction ahead (within the decision distance), and where: the path's index in its
/// route and the path's junction.
#[derive(Clone, Copy, Debug, PartialEq)]
struct AtJunction {
    d_line: f64,
    may: bool,
    stood: u32,
    waiting_since: Option<u64>,
    granted: Option<u16>,
    k: usize,
    junction: JunctionId,
    /// Only other road users hold the driver: its light or stop sign lets it enter, the road after its path has
    /// room or an amber has committed it, and `clear_to_enter` says no. The standoff's turn goes only to such a
    /// driver (`Snapshot::of`), which reads it from the first phase, without the standoff rule. Decided again
    /// under that rule, a driver it clears has this false; nothing reads it there.
    others_only: bool,
}

/// The decision at the junction ahead: may the driver enter its path? By the signal or the stop sign, room to leave
/// the junction, and `clear_to_enter`; with `standoff`, the standoff rule may let it go too.
fn junction(
    i: usize,
    old: &Snapshot,
    ctx: &Ctx,
    now: u64,
    amber: Option<(u32, bool)>,
    standoff: bool,
) -> Option<AtJunction> {
    let car = &old.cars[i];
    let map = ctx.map;
    let network = map.network();
    let config = &ctx.setup.config;
    let (k, c, d_line) = next_path(map, car, config.gaps.decide_m)?;
    let path = &network.connectors[c as usize];
    let length = config.kinds[car.kind as usize].length_m;
    let at_rest = car.v < REST;
    let standing_at_line = at_rest && d_line <= config.gaps.stop_zone_m;
    let committed = matches!(path.control, Control::Signal(g) if amber == Some((g, true)));
    let mut stood = car.stood;
    let enter = match path.control {
        Control::Signal(group) => match ctx.road.light(map, ctx.profile, group, now) {
            Light::Green => true,
            Light::Amber => committed,
            // Red: nobody passes the line.
            Light::Red | Light::RedAmber => false,
        },
        Control::Stop => {
            // A full stop: at rest by the fault engine's measurement (review of slice 4, round 1, F8), within the
            // stop zone, for the standing time; once made, it holds until the line is passed.
            let made = f64::from(stood) * DT >= config.gaps.stop_standing_s;
            stood = if standing_at_line || (made && d_line <= config.gaps.stop_zone_m) {
                stood.saturating_add(1)
            } else {
                0
            };
            f64::from(stood) * DT >= config.gaps.stop_standing_s
        }
        _ => true,
    };
    let mut granted = car.granted;
    let mut may = enter && (committed || room_after(old, ctx, car, i, k, length, now));
    let mut others_only = false;
    if may {
        let (clear, by_standoff) = clear_to_enter(old, ctx, i, k, c, path, d_line, standoff);
        may = clear;
        others_only = !clear;
        if by_standoff {
            granted = Some(k as u16);
        }
    }
    let mut waiting_since = car.waiting_since;
    if !may {
        if standing_at_line && waiting_since.is_none() {
            waiting_since = Some(now);
        }
    } else if !at_rest {
        waiting_since = None;
    }
    Some(AtJunction {
        d_line,
        may,
        stood,
        waiting_since,
        granted,
        k,
        junction: path.junction,
        others_only,
    })
}

fn plan(i: usize, old: &Snapshot, ctx: &Ctx, now: u64) -> Decision {
    let car = &old.cars[i];
    let map = ctx.map;
    let network = map.network();
    let config = &ctx.setup.config;
    let look = config.driver.look_ahead_m;
    let spec = &config.kinds[car.kind as usize];
    let here = car.route[car.step as usize];
    let v0_of = |link: Link| match link {
        Link::Lane(id) => ctx.tmap.limit[id as usize] * car.driver.speed_factor,
        Link::Connector(c) => {
            let from = network.connectors[c as usize].from;
            (ctx.tmap.limit[from as usize] * car.driver.speed_factor)
                .min(ctx.tmap.curve[c as usize])
        }
    };
    let v0 = v0_of(here);
    let mut accel = idm(&car.driver, car.v, v0, None);
    let mut room: Option<f64> = None;
    let clearance = config.driver.hard_clearance_m;
    let obstacle = |accel: &mut f64, room: &mut Option<f64>, gap: f64, lead: f64, hard: bool| {
        *accel = accel.min(idm(&car.driver, car.v, v0, Some((gap, lead))));
        if hard {
            let limit = (gap - clearance).max(0.0);
            *room = Some(room.map_or(limit, |r: f64| r.min(limit)));
        }
    };
    // Whether it can still stop before a point `d` ahead (at the emergency deceleration).
    let can_stop = |d: f64| car.v * car.v / (2.0 * config.driver.emergency_decel_mps2) <= d;
    // Lower speeds ahead (a curve, a lower limit): brake in time to reach them, only where the desired speed changes
    // from the link before, so a cut between pieces with one limit is no braking event (T-2321).
    let mut before = v0;
    let mut distance = link_length(map, here) - car.s;
    for &ahead in &car.route[car.step as usize + 1..] {
        if distance > look {
            break;
        }
        let target = v0_of(ahead);
        if target != before && target < car.v && distance > 0.0 {
            let needed = (car.v * car.v - target * target) / (2.0 * distance);
            if needed > config.driver.anticipation_share * car.driver.decel {
                accel = accel.min(-needed);
            }
        }
        before = target;
        distance += link_length(map, ahead);
    }
    // The road user ahead along the route, the one leader the model follows: the nearest of the vehicles and the
    // player's car, on every link they cover.
    let mut leader: Option<(f64, f64)> = None;
    let mut consider = |gap: f64, speed: f64| {
        if leader.is_none_or(|(nearest, _)| gap < nearest) {
            leader = Some((gap, speed));
        }
    };
    let mut offset = -car.s;
    for &link in &car.route[car.step as usize..] {
        if offset > look {
            break;
        }
        for occupant in old.others(link, i) {
            // Ahead of the front (behind or level with it is no leader), within the look-ahead: measured to the road
            // user itself, not to where a link begins, so a cut changes nothing (slice 3's rule 1).
            if offset + occupant.front > 0.0 && offset + occupant.rear <= look {
                consider(offset + occupant.rear, occupant.speed);
            }
        }
        // Paths from one lane share their first metres: a road user ahead on any of them is followed until its rear
        // is the data's distance along it (and only if it is ahead: review of slice 4, round 1, F4).
        if let Link::Connector(c) = link {
            let from = network.connectors[c as usize].from;
            for sibling in &network.lanes[from as usize].next {
                let Link::Connector(sibling) = *sibling else {
                    continue;
                };
                if sibling == c {
                    continue;
                }
                for occupant in old.others(Link::Connector(sibling), i) {
                    if occupant.rear < config.gaps.sibling_follow_m
                        && offset + occupant.front > 0.0
                        && offset + occupant.rear <= look
                    {
                        consider(offset + occupant.rear, occupant.speed);
                    }
                }
            }
        }
        offset += link_length(map, link);
    }
    if let Some((gap, speed)) = leader {
        obstacle(&mut accel, &mut room, gap, speed, true);
    }
    // Pedestrian crossings ahead, whole: a crossing's stretches on lanes joined end to end are one crossing, however
    // the lanes are cut (review of slice 4, round 2, F2). Not entered without room to leave it, for vehicles and the
    // player's car alike.
    let mut crossings: Vec<(f64, f64)> = Vec::new();
    let mut offset = -car.s;
    for &link in &car.route[car.step as usize..] {
        if offset > config.gaps.decide_m && crossings.last().is_none_or(|c| c.1 < offset - 1e-3) {
            break;
        }
        if let Link::Lane(id) = link {
            for &(from, to) in &ctx.tmap.crossings[id as usize] {
                let (a, b) = (offset + from, offset + to);
                match crossings.last_mut() {
                    Some(last) if a <= last.1 + 1e-3 => last.1 = last.1.max(b),
                    _ => crossings.push((a, b)),
                }
            }
        }
        offset += link_length(map, link);
    }
    for (d_in, d_out) in crossings {
        if d_in < 0.0 || d_in > config.gaps.decide_m {
            continue;
        }
        if !free_beyond(
            old,
            ctx,
            car,
            i,
            d_in,
            d_out,
            spec.length_m + car.driver.min_gap,
            now,
        ) {
            obstacle(&mut accel, &mut room, d_in, 0.0, can_stop(d_in));
        }
    }
    // The amber, decided when it begins, and the junction ahead: may the driver enter its path? Both as the snapshot
    // worked them out (`Snapshot::decision`).
    let amber = old.amber[i];
    let mut stood = 0;
    let mut waiting_since = None;
    let mut granted = car.granted;
    if let Some(at) = old.decision(i, ctx, now) {
        if !at.may {
            // A hard limit also with the front exactly on the line (review of slice 4, round 2, F4).
            obstacle(&mut accel, &mut room, at.d_line, 0.0, at.d_line >= 0.0);
        }
        stood = at.stood;
        waiting_since = at.waiting_since;
        granted = at.granted;
    }
    Decision {
        accel,
        room,
        amber,
        stood,
        waiting_since,
        granted,
    }
}

/// The first junction path ahead within `within` metres, while the front is not on it yet: its index in the route,
/// the path, and the distance to its start.
fn next_path(map: &RoadMap, car: &Car, within: f64) -> Option<(usize, ConnectorId, f64)> {
    if matches!(car.route[car.step as usize], Link::Connector(_)) {
        return None;
    }
    let mut distance = -car.s;
    for (k, &link) in car.route.iter().enumerate().skip(car.step as usize) {
        if distance > within {
            return None;
        }
        if k > car.step as usize
            && let Link::Connector(c) = link
        {
            return Some((k, c, distance));
        }
        distance += link_length(map, link);
    }
    None
}

/// Whether the road after the junction path at route index `k` has room for the car to stand clear of the junction,
/// along its route however the lanes are cut (review of slice 4, round 1, F1). Within its own length and gap no road
/// user's rear may be, moving or not. Each road user already on the path ahead of it makes the room longer by its length
/// and the gap it will keep there (T-2249): a vehicle its own minimum gap; the player's car, its length along the path
/// and this driver's gap. In that longer part only a queue takes room, a road user slower than the data's queue speed,
/// so a line of cars through a green keeps flowing. A junction met within the room is gone through only where the
/// driver will not have to stop at its line (a green light, a road with priority); otherwise the room ends at that line
/// (round 2, F6). One driving off leaves the room a moment later; once those on the path have left it, the room is the
/// driver's own length and gap again.
fn room_after(
    old: &Snapshot,
    ctx: &Ctx,
    car: &Car,
    i: usize,
    k: usize,
    length: f64,
    now: u64,
) -> bool {
    let own = length + car.driver.min_gap;
    // Each road user already on the path ahead will stand in the lane after too, with its length and the gap it keeps.
    let ahead = old.others(car.route[k], i).fold(0.0, |sum, occupant| {
        sum + (occupant.front - occupant.rear)
            + match occupant.who {
                Who::Car(j) => old.cars[j].driver.min_gap,
                Who::Player => car.driver.min_gap,
            }
    });
    let need = own + ahead;
    let queue = ctx.setup.config.gaps.queue_speed_mps;
    let mut offset = 0.0;
    for &link in &car.route[k + 1..] {
        if let Link::Connector(c) = link
            && !through(ctx, c, now)
        {
            return false;
        }
        if old.others(link, i).any(|occupant| {
            let rear = offset + occupant.rear;
            rear < own || (rear < need && occupant.speed < queue)
        }) {
            return false;
        }
        offset += link_length(ctx.map, link);
        if offset >= need {
            return true;
        }
    }
    // The route leaves the network within the room: nothing beyond it.
    true
}

/// Whether a driver goes through the line of junction path `c` without having to stop there now: a green light, or a
/// road with priority. Anywhere else it may have to stop: at red or amber, at a stop sign, where it gives way, where
/// no sign gives it priority. The one meaning of "a line it may stop at" for the room after a junction and after a
/// crossing (review of slice 4, round 2, F6); its part that does not depend on the time is `may_stop_any_time`, which
/// the set-up reads too.
fn through(ctx: &Ctx, c: ConnectorId, now: u64) -> bool {
    match ctx.map.network().connectors[c as usize].control {
        Control::Signal(group) => ctx.road.light(ctx.map, ctx.profile, group, now) == Light::Green,
        control => !may_stop_any_time(control),
    }
}

/// Whether the road beyond a crossing from `d_in` to `d_out` metres ahead is free for `need` metres: no road user
/// standing or slow (a queue) with its rear within it, and no line the driver may have to stop at within it, where it
/// would stand on the crossing (review of slice 4, round 2, F6).
#[allow(clippy::too_many_arguments)]
fn free_beyond(
    old: &Snapshot,
    ctx: &Ctx,
    car: &Car,
    i: usize,
    d_in: f64,
    d_out: f64,
    need: f64,
    now: u64,
) -> bool {
    let mut offset = -car.s;
    for &link in &car.route[car.step as usize..] {
        if offset > d_out + need {
            break;
        }
        if let Link::Connector(c) = link
            && offset > d_in
            && !through(ctx, c, now)
        {
            return false;
        }
        if old.others(link, i).any(|occupant| {
            occupant.speed < ctx.setup.config.gaps.queue_speed_mps
                && offset + occupant.front > d_in
                && offset + occupant.rear < d_out + need
        }) {
            return false;
        }
        offset += link_length(ctx.map, link);
    }
    true
}

/// The one meaning of the give-way table, for every road user (review of slice 4, round 1, F3): whether a road user
/// about to enter path `mine` waits for another coming to path `other`. Between paths under signals the plan keeps
/// them apart in time, so neither waits for the other (only occupancy counts); otherwise the one that gives way waits
/// for the other within the accepted gap. Where neither has priority, the later waits. Both wait on a tie until
/// the standoff rule grants one a turn.
fn waits_for(
    ctx: &Ctx,
    mine: ConnectorId,
    other: ConnectorId,
    who: Yield,
    my_eta: f64,
    their_eta: f64,
    gap: f64,
) -> bool {
    let network = ctx.map.network();
    let signals = matches!(
        network.connectors[mine as usize].control,
        Control::Signal(_)
    ) && matches!(
        network.connectors[other as usize].control,
        Control::Signal(_)
    );
    match who {
        _ if signals => false,
        Yield::Other => false,
        Yield::Me => their_eta < gap,
        Yield::Neither => their_eta <= my_eta,
    }
}

/// Whether nothing stops the car entering path `c` (route index `k`): no conflicting path occupied by any road user
/// or reserved by another's grant, and none it must wait for by `waits_for` coming within the gap.
///
/// The standoff rule (with `standoff`; review of slice 4, round 1, F5, and round 2, F1): at each junction one vehicle,
/// the first to have stopped of those that only other road users hold at their lines (`Snapshot::winner`), may go past
/// those it waits for that the rules hold too, never past one the rules let go; it keeps that grant, which reserves its
/// path, until it is on it. A standing player at its line, who does not take its turn, is passed the same way. Returns
/// whether it is clear, and whether only the standoff rule made it so.
#[allow(clippy::too_many_arguments)]
fn clear_to_enter(
    old: &Snapshot,
    ctx: &Ctx,
    i: usize,
    k: usize,
    c: ConnectorId,
    path: &road_network::Connector,
    d_line: f64,
    standoff: bool,
) -> (bool, bool) {
    let config = &ctx.setup.config;
    let car = &old.cars[i];
    let floor = config.gaps.eta_floor_mps;
    let across = match ctx.profile.driving_side {
        DrivingSide::Right => Turn::Left,
        DrivingSide::Left => Turn::Right,
    };
    let gap = match (path.turn, path.control) {
        (turn, Control::Priority | Control::Uncontrolled) if turn == across => {
            config.gaps.across_oncoming_s
        }
        (turn, _) if turn == across => config.gaps.left_s,
        (Turn::Straight, _) => config.gaps.straight_s,
        _ => config.gaps.right_s,
    };
    let my_eta = d_line / car.v.max(floor);
    let exempt =
        standoff && (car.granted == Some(k as u16) || old.winner.get(&path.junction) == Some(&i));
    let mut by_standoff = false;
    for &(q, who) in ctx.tmap.giveway.conflicts(c) {
        // Occupied by any road user, or reserved by another's grant: never two on conflicting paths.
        if old.others(Link::Connector(q), i).next().is_some()
            || old.reserved.get(&q).is_some_and(|&j| j != i)
        {
            return (false, false);
        }
        if let Some(list) = old.coming.get(&q) {
            for &(j, d) in list {
                if j == i {
                    continue;
                }
                let their_eta = d / old.cars[j].v.max(floor);
                if waits_for(ctx, c, q, who, my_eta, their_eta, gap) {
                    if exempt && !old.free.get(j).copied().unwrap_or(false) {
                        by_standoff = true;
                    } else {
                        return (false, false);
                    }
                }
            }
        }
        // The player's car, by the paths it could take from the lane it is on.
        if let Some(seen) = &old.player
            && let Some(approach) = &seen.approach
            && approach.junction == path.junction
            && approach.paths.contains(&q)
        {
            let their_eta = approach.distance / approach.speed.max(floor);
            if waits_for(ctx, c, q, who, my_eta, their_eta, gap) {
                let standing =
                    approach.speed.abs() < REST && approach.distance <= config.gaps.stop_zone_m;
                if exempt && standing {
                    by_standoff = true;
                } else {
                    return (false, false);
                }
            }
        }
    }
    // The player's car inside the junction keeps everyone out of it.
    if let Some(seen) = &old.player
        && ctx.map.junction_at(seen.footprint.middle()) == Some(path.junction)
    {
        return (false, false);
    }
    (true, by_standoff)
}

/// The speed an arrival enters at, if its entry has room for it now: no road user within its gap ahead, along the
/// lanes joined end to end from the entry's start however they are cut (review of slice 4, round 2, F2), and its
/// box, from the lane's start back by its length, clear of the player's car by the data's margin (round 1, F2).
fn room_to_enter(old: &Snapshot, ctx: &Ctx, arrival: &Arrival) -> Option<f64> {
    let config = &ctx.setup.config;
    let network = ctx.map.network();
    let spec = &config.kinds[arrival.kind as usize];
    let mut v = ctx.tmap.limit[arrival.lane as usize] * arrival.driver.speed_factor;
    let margin = config.arrivals.entry_margin_m;
    // The nearest road user ahead of the entry.
    let mut nearest: Option<(f64, f64)> = None;
    let (mut offset, mut lane) = (0.0, arrival.lane);
    loop {
        for occupant in old.on.get(&Link::Lane(lane)).into_iter().flatten() {
            let rear = offset + occupant.rear;
            if nearest.is_none_or(|(r, _)| rear < r) {
                nearest = Some((rear, occupant.speed));
            }
        }
        offset += link_length(ctx.map, Link::Lane(lane));
        if nearest.is_some() || offset > config.driver.look_ahead_m {
            break;
        }
        let Some(next) = network.lanes[lane as usize]
            .next
            .iter()
            .find_map(|link| match link {
                Link::Lane(id) => Some(*id),
                Link::Connector(_) => None,
            })
        else {
            break;
        };
        lane = next;
    }
    if let Some((rear, speed)) = nearest {
        v = v.min(speed.max(0.0));
        if rear < arrival.driver.min_gap + v * arrival.driver.time_gap + margin {
            return None;
        }
    }
    if let Some(seen) = &old.player {
        let (start, d) = ctx.map.point_at(Link::Lane(arrival.lane), 0.0);
        let half = (spec.length_m / 2.0) as f32;
        let centre = [start[0] - d[0] * half, start[1] - d[1] * half];
        let footprint = Footprint::new(centre, d, spec.width_m, spec.length_m);
        if footprint.overlaps(&seen.footprint, margin as f32) {
            return None;
        }
    }
    Some(v)
}

/// For the tests: vehicles placed by hand, and what they would decide.
#[cfg(test)]
impl Traffic {
    /// A vehicle of kind `kind` on `route`, its front `s` metres along link `step`, at `v` m/s, with values in the
    /// middle of the data's ranges.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn place(
        &mut self,
        physics: &mut PhysicsWorld,
        map: &RoadMap,
        config: &TrafficConfig,
        identity: u64,
        kind: u8,
        route: Vec<Link>,
        step: usize,
        s: f64,
        v: f64,
    ) {
        let spec = &config.kinds[kind as usize];
        let mut car = Car {
            identity,
            kind,
            colour: 0,
            driver: Driver {
                speed_factor: 1.0,
                time_gap: 1.5,
                min_gap: 2.0,
                accel: 1.8,
                decel: 2.0,
            },
            route,
            step: step as u16,
            s,
            v,
            a: 0.0,
            entered: 0,
            stood: 0,
            waiting_since: None,
            amber: None,
            granted: None,
            body: RigidBodyHandle::invalid(),
        };
        let (centre, direction) = centre_of(map, &car, spec.length_m);
        car.body = insert_box(physics, spec, centre, direction);
        self.cars.push(car);
        self.cars.sort_by_key(|car| car.identity);
    }

    /// What vehicle `identity` would decide for the step to tick `now`: its acceleration, how far it may move, its
    /// amber decision.
    pub(crate) fn decide(
        &self,
        ctx: &Ctx,
        now: u64,
        identity: u64,
    ) -> (f64, Option<f64>, Option<(u32, bool)>) {
        let old = Snapshot::of(&self.cars, ctx, now);
        let i = self
            .cars
            .iter()
            .position(|car| car.identity == identity)
            .unwrap();
        let decision = plan(i, &old, ctx, now);
        (decision.accel, decision.room, decision.amber)
    }

    /// Sets vehicle `identity`'s speed (and, if given, its standing count, and since when it has waited at its
    /// line).
    pub(crate) fn set(&mut self, identity: u64, v: f64, stood: Option<u32>) {
        let car = self
            .cars
            .iter_mut()
            .find(|car| car.identity == identity)
            .unwrap();
        car.v = v;
        if let Some(stood) = stood {
            car.stood = stood;
        }
    }

    /// Sets since when vehicle `identity` has waited at its line.
    pub(crate) fn set_waiting(&mut self, identity: u64, since: Option<u64>) {
        let car = self
            .cars
            .iter_mut()
            .find(|car| car.identity == identity)
            .unwrap();
        car.waiting_since = since;
    }

    /// Vehicle `identity`'s standing count and amber decision.
    pub(crate) fn memory(&self, identity: u64) -> (u32, Option<(u32, bool)>) {
        let car = self
            .cars
            .iter()
            .find(|car| car.identity == identity)
            .unwrap();
        (car.stood, car.amber)
    }

    /// Why vehicle `identity` would or would not enter its junction now (for failure messages).
    pub(crate) fn explain(&self, ctx: &Ctx, now: u64, identity: u64) -> String {
        let old = Snapshot::of(&self.cars, ctx, now);
        let i = self
            .cars
            .iter()
            .position(|car| car.identity == identity)
            .unwrap();
        let car = &self.cars[i];
        let amber = amber_now(i, &old, ctx, now);
        let at = junction(i, &old, ctx, now, amber, true);
        let decision = plan(i, &old, ctx, now);
        format!(
            "on {:?} at {:.2}, v {:.4}, stood {}, waiting {:?}, granted {:?}, free {}, winner {:?}; junction may {:?}, \
             others only {:?}; decision accel {:.3} room {:?}",
            car.route[car.step as usize],
            car.s,
            car.v,
            car.stood,
            car.waiting_since,
            car.granted,
            old.free[i],
            old.winner,
            at.map(|at| at.may),
            old.ahead[i].map(|at| at.others_only),
            decision.accel,
            decision.room
        )
    }

    /// The next junction path of vehicle `identity` within `within` metres, and the distance to it (for the tests'
    /// checks).
    pub fn next_path_of(
        &self,
        map: &RoadMap,
        identity: u64,
        within: f64,
    ) -> Option<(ConnectorId, f64)> {
        let car = self.cars.iter().find(|car| car.identity == identity)?;
        next_path(map, car, within).map(|(_, c, d)| (c, d))
    }

    /// The physics body of vehicle `identity`.
    pub(crate) fn body_of(&self, identity: u64) -> RigidBodyHandle {
        self.cars
            .iter()
            .find(|car| car.identity == identity)
            .unwrap()
            .body
    }

    /// Damages the state the way a corrupt snapshot could: `what` names the field.
    pub(crate) fn damage(&mut self, what: &str) {
        match what {
            "parked kind" => self.parked[0].kind = 255,
            "parked colour" => self.parked[0].colour = 255,
            "car colour" => self.cars[0].colour = 255,
            "future entry" => self.cars[0].entered = u64::MAX,
            "extra entry" => {
                let entry = self.entries[0].clone();
                self.entries.push(entry);
            }
            "entry lane" => self.entries[0].lane = self.entries[1].lane,
            "waiting kind" => {
                let mut arrival =
                    self.entries[0]
                        .waiting
                        .first()
                        .cloned()
                        .unwrap_or_else(|| Arrival {
                            identity: 0,
                            lane: self.entries[0].lane,
                            tick: 0,
                            route: vec![Link::Lane(self.entries[0].lane)],
                            kind: 0,
                            colour: 0,
                            driver: self.cars.first().map(|car| car.driver).unwrap_or(Driver {
                                speed_factor: 1.0,
                                time_gap: 1.5,
                                min_gap: 2.0,
                                accel: 1.8,
                                decel: 2.0,
                            }),
                        });
                arrival.kind = 255;
                self.entries[0].waiting.push(arrival);
            }
            other => panic!("no damage called {other}"),
        }
    }

    /// Vehicle `identity`'s grant from the standoff rule, if any.
    pub(crate) fn granted(&self, identity: u64) -> Option<u16> {
        self.cars
            .iter()
            .find(|car| car.identity == identity)
            .and_then(|car| car.granted)
    }
}

#[cfg(test)]
#[path = "traffic_tests.rs"]
mod tests;
