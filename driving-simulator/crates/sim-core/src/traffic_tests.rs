//! Tests of the traffic that walk its classes, without a screen, each printing its seed when it fails:
//! - long runs over several seeds, with checks after every step (no overlap of any two boxes, parked cars included;
//!   every box within the bands of the lanes and paths it covers; the colliders where the vehicles are; no line
//!   passed on red; everybody leaves in time; nobody waits at a clear junction);
//! - the network cut at seeded places changes no vehicle's path or timing (slice 3's rule 1);
//! - the player's car is a road user like any other: at seeded places and angles, standing, crawling or reversing,
//!   in lanes, across them, in junctions, before entries and beyond crossings, nobody touches it, enters onto it or
//!   stops on a crossing for it;
//! - the traffic and the fault engine judge an amber and a stop alike;
//! - the arrivals do not depend on the player (rule 2); the order of storage changes no byte (rule 3);
//! - the vehicles are the sizes the data gives, and the driver model is its formula with the data's numbers (rule 6);
//! - since review 2: never two road users on conflicting paths at once (standoffs included); the network cut near
//!   what controls it, with the player in it; the player's car given way to as a vehicle in its place; a front
//!   exactly on a line it must stop at stays; the geometry checks see the footprint each vehicle occupies; the
//!   clear-junction check is defined by the junction alone;
//! - the set-up check and the running traffic decide the room after a junction or a crossing alike: no world that
//!   loads holds a driver there for ever (review 1 of T-2106, F1).
//!
//! Since T-2104: two drivers due at the same instant where neither has priority never enter together; no driver
//! drives into the player's car crawling along a lane, straddling a line or through a junction, where the traffic
//! each place is about meets it and moves on once it is gone. The longest tests run shorter on every push, each with
//! its full length in an ignored twin named `…_in_full`.
//!
//! Since T-2229: an arrival takes the lane its route needs among the entries side by side, and the turns keep their
//! shares; its route does not depend on how the lanes are cut, nor on paths that share a turn or a lane; on a grid with
//! two lanes each way every arrival takes one of its entry's lanes; a waiting line holding both entries' arrivals
//! survives a snapshot; and the checks after every step keep each waiting line in order, on its entry's lane, one
//! vehicle entering per entry and step, with no arrival lost.
//!
//! Since T-2249: a driver does not follow another onto a junction path when the queue after it leaves room for one:
//! the room after the path holds each road user already on it with its length and gap, wherever a queue or a line lies
//! in that longer room, and a line of cars through a green keeps flowing. The long runs also check that nobody stands on
//! a junction path for more than 3 s without waiting at its line, and name what holds it.
//!
//! Since T-2250: the standoff's turn goes only to a driver whom only other road users hold at its line, never to one
//! held by its light, by a stop it has not made or for lack of room after its path; where the first to have stopped has
//! no room, the next to have stopped goes once its 4 s are up.
//!
//! Since T-2321: a cut that leaves the desired speed unchanged gives a driver no new reason to brake.
//! A lower limit or a bend still calls for braking above the driver's threshold.
//!
//! The reviewer's cases of reviews 1 and 2 of slice 4 are kept as named regression cases (`round1`, `round2`).

use super::*;
use crate::profile::Profile;
use road_network::transform::{cut_across, densify, seeded_cuts};

const DISTRICT: &str = include_str!("../../../data/worlds/district.toml");
const PROFILE: &str = include_str!("../../../data/rules/countries/generic-right.toml");
const TRAFFIC: &str = include_str!("../../../data/traffic/default.toml");

fn district() -> RoadMap {
    RoadMap::new(district_gen::generate_from_toml(DISTRICT).unwrap()).unwrap()
}

fn config() -> TrafficConfig {
    TrafficConfig::from_toml(TRAFFIC).unwrap()
}

/// No arrivals and no parked cars: only the vehicles a test places.
fn quiet() -> TrafficConfig {
    let mut config = config();
    config.arrivals.main_per_hour = 0.0;
    config.arrivals.side_per_hour = 0.0;
    config.parking.share = 0.0;
    config
}

/// The traffic on a network, stepped with its own physics (the player's car, if any, is a shape the test places).
struct Run<'a> {
    map: &'a RoadMap,
    tmap: TrafficMap,
    profile: Profile,
    road: RoadState,
    setup: TrafficSetup,
    physics: PhysicsWorld,
    traffic: Traffic,
    now: u64,
}

impl<'a> Run<'a> {
    fn new(map: &'a RoadMap, seed: u64, config: TrafficConfig) -> Run<'a> {
        Run::with_profile(map, seed, config, Profile::from_toml(PROFILE).unwrap())
    }

    fn with_profile(
        map: &'a RoadMap,
        seed: u64,
        config: TrafficConfig,
        profile: Profile,
    ) -> Run<'a> {
        let setup = TrafficSetup { config, seed };
        let tmap = TrafficMap::new(map, &profile, &setup.config).unwrap();
        let mut physics = crate::world::new_physics();
        let traffic = Traffic::new(map, &tmap, &setup, &mut physics);
        Run {
            map,
            tmap,
            road: RoadState::new(map),
            profile,
            setup,
            physics,
            traffic,
            now: 0,
        }
    }

    fn ctx(&self, player: Option<Player>) -> Ctx<'_> {
        Ctx {
            map: self.map,
            tmap: &self.tmap,
            profile: &self.profile,
            road: &self.road,
            setup: &self.setup,
            player,
        }
    }

    /// One step of the traffic, then of the physics, as the simulation does.
    fn step(&mut self, player: Option<Player>) -> StepReport {
        self.now += 1;
        let ctx = Ctx {
            map: self.map,
            tmap: &self.tmap,
            profile: &self.profile,
            road: &self.road,
            setup: &self.setup,
            player,
        };
        let report = self.traffic.step(&ctx, self.now, &mut self.physics);
        self.physics.step();
        report
    }

    fn light(&self, group: u32) -> Light {
        self.road.light(self.map, &self.profile, group, self.now)
    }

    fn decide(
        &self,
        player: Option<Player>,
        identity: u64,
    ) -> (f64, Option<f64>, Option<(u32, bool)>) {
        self.traffic
            .decide(&self.ctx(player), self.now + 1, identity)
    }

    fn place(&mut self, identity: u64, route: Vec<Link>, step: usize, s: f64, v: f64) {
        let config = self.setup.config.clone();
        self.traffic.place(
            &mut self.physics,
            self.map,
            &config,
            identity,
            0,
            route,
            step,
            s,
            v,
        );
    }

    /// As `place`, a vehicle of kind `kind` (T-2249).
    fn place_kind(
        &mut self,
        identity: u64,
        kind: u8,
        route: Vec<Link>,
        step: usize,
        s: f64,
        v: f64,
    ) {
        let config = self.setup.config.clone();
        self.traffic.place(
            &mut self.physics,
            self.map,
            &config,
            identity,
            kind,
            route,
            step,
            s,
            v,
        );
    }

    /// The driver of vehicle `identity`, for a value a test sets (T-2249).
    fn driver(&mut self, identity: u64) -> &mut Driver {
        &mut self
            .traffic
            .cars
            .iter_mut()
            .find(|car| car.identity == identity)
            .unwrap()
            .driver
    }
}

/// A player's car 4.5 m by 1.9 m at `centre`, facing along `heading` (a unit vector), standing.
fn standing(centre: Point, heading: Point) -> Player {
    Player {
        outline: Footprint::new(centre, heading, 1.9, 4.5).corners,
        velocity: [0.0, 0.0],
        on: None,
    }
}

/// The same, on the map: matched to the lane its middle is on, moving at `velocity`.
fn player_at(map: &RoadMap, centre: Point, heading: Point, velocity: Point) -> Player {
    let mut player = standing(centre, heading);
    player.velocity = velocity;
    player.on = map.locate_lane(centre);
    player
}

fn lane_ending_at(map: &RoadMap, p: Point) -> LaneId {
    let network = map.network();
    (0..network.lanes.len())
        .find(|&l| {
            let end = *network.lanes[l].centre.last().unwrap();
            (end[0] - p[0]).abs() < 0.01 && (end[1] - p[1]).abs() < 0.01
        })
        .unwrap() as LaneId
}

fn path(map: &RoadMap, from: LaneId, turn: Turn) -> ConnectorId {
    let network = map.network();
    (0..network.connectors.len())
        .find(|&c| network.connectors[c].from == from && network.connectors[c].turn == turn)
        .unwrap() as ConnectorId
}

fn plain_next(map: &RoadMap, lane: LaneId) -> Option<LaneId> {
    map.network().lanes[lane as usize]
        .next
        .iter()
        .find_map(|link| match link {
            Link::Lane(n) => Some(*n),
            Link::Connector(_) => None,
        })
}

/// A route from `lane` along the lanes joined end to end to path `c`, through it and into its lane.
fn route_to(map: &RoadMap, lane: LaneId, c: ConnectorId) -> Vec<Link> {
    let network = map.network();
    let mut route = vec![Link::Lane(lane)];
    let mut at = lane;
    while at != network.connectors[c as usize].from {
        at = plain_next(map, at).unwrap();
        route.push(Link::Lane(at));
    }
    route.push(Link::Connector(c));
    route.push(Link::Lane(network.connectors[c as usize].to));
    route
}

/// A line across the road square to lane `lane`, `s` metres along it.
fn across(map: &RoadMap, lane: LaneId, s: f32) -> [Point; 2] {
    let (p, d) = map.point_at(Link::Lane(lane), s);
    let r = [-d[1], d[0]];
    [
        [p[0] - r[0] * 12.0, p[1] - r[1] * 12.0],
        [p[0] + r[0] * 12.0, p[1] + r[1] * 12.0],
    ]
}

/// A seeded generator of numbers in [0, 1).
struct Seeded(u64);

impl Seeded {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        draw(self.0, 0, 0)
    }

    fn below(&mut self, n: usize) -> usize {
        ((self.next() * n as f64) as usize).min(n.saturating_sub(1))
    }
}

const STOP_JUNCTION_OUTER: Point = [4.875, -191.75];
const LIGHTS_OUTER: Point = [4.875, -391.75];

/// T-2249: the longest the long runs let a vehicle stand at rest with its body on a junction path, waiting at no line,
/// in ticks: 3 s at 60 a second. Counted in ticks, since `DT` is an f32 widened and 180 steps of it make
/// 3.000000156 s. A test's threshold, not a driver's number. The probe of 2026-12-12 counted such stands on the code
/// before T-2249: on the large grid's five seeds 30, every one over 3 s and 29 over 5 s; with the room after a path
/// holding those already on it, none over 1 s there or on the district.
const STAND_ON_PATH_TICKS: u64 = 3 * crate::TICKS_PER_SECOND as u64;

/// The checks after every step of a run.
struct Checks {
    previous: BTreeMap<u64, Link>,
    /// The player's car, if a test places one: a vehicle waiting for it is no vehicle waiting for nothing.
    player: Option<Player>,
    /// Per vehicle waiting at a line: since when its way has been clear (no red, nobody within 60 m).
    clear_since: BTreeMap<u64, u64>,
    entered: usize,
    left: usize,
    most: usize,
    /// How many arrivals waited to enter after the step before (T-2229), none before the first.
    waiting: Option<usize>,
    /// The longest any vehicle has been on the road, in ticks: the long run's margin to `leave_within_s` (T-2229).
    slowest: u64,
    /// T-2249: with a limit in ticks (`STAND_ON_PATH_TICKS`), nobody stands at rest with its body on a junction path for
    /// longer unless it waits at its line. Only the long runs set it: other tests stand vehicles on paths on purpose.
    stand_on_path: Option<u64>,
    /// Per vehicle standing on a junction path and waiting at no line: the tick a check first saw it there.
    standing_on_path: BTreeMap<u64, u64>,
}

impl Checks {
    fn new() -> Checks {
        Checks {
            previous: BTreeMap::new(),
            player: None,
            clear_since: BTreeMap::new(),
            entered: 0,
            left: 0,
            most: 0,
            waiting: None,
            slowest: 0,
            stand_on_path: None,
            standing_on_path: BTreeMap::new(),
        }
    }

    fn after(&mut self, run: &Run, report: &StepReport) -> Result<(), String> {
        let network = run.map.network();
        let config = &run.setup.config;
        self.entered += report.entered.len();
        self.left += report.left.len();
        self.most = self.most.max(run.traffic.len());
        let vehicles = run.traffic.vehicles(run.map, config);
        // No two boxes overlap, the parked cars among them.
        let mut boxes: Vec<(u64, Footprint)> = vehicles
            .iter()
            .map(|v| {
                (
                    v.0,
                    Footprint::new(v.1, v.2, f64::from(v.3[0]), f64::from(v.3[1])),
                )
            })
            .collect();
        boxes.extend(run.traffic.parked_footprints(config));
        boxes.sort_by(|a, b| a.1.middle()[0].total_cmp(&b.1.middle()[0]));
        for (k, a) in boxes.iter().enumerate() {
            for b in &boxes[k + 1..] {
                if b.1.middle()[0] - a.1.middle()[0] > 12.0 {
                    break;
                }
                if a.1.overlaps(&b.1, -0.01) {
                    return Err(format!(
                        "tick {}: {:#x} and {:#x} overlap",
                        run.now, a.0, b.0
                    ));
                }
            }
        }
        // Every box within the bands of the lanes and paths it covers.
        for (identity, excess) in run.traffic.band_excess(run.map, config) {
            if excess > 0.01 {
                return Err(format!(
                    "tick {}: vehicle {identity:#x} is {excess:.3} m off its band",
                    run.now
                ));
            }
        }
        // The colliders are the vehicles: every corner, the height and the size.
        for (identity, offset) in run.traffic.collider_mismatch(run.map, config, &run.physics) {
            if offset > 1e-3 {
                return Err(format!(
                    "tick {}: vehicle {identity:#x}'s collider is {offset} m off its box",
                    run.now
                ));
            }
        }
        // T-2229: each waiting line in the order of arrival (tick, then identity), every arrival in it on its entry's
        // lane, at most one vehicle entering from each entry in a step, and no arrival lost or made: those that waited
        // and those that arrived either entered or wait.
        for entry in &run.traffic.entries {
            if let Some(pair) = entry
                .waiting
                .windows(2)
                .find(|pair| (pair[0].tick, pair[0].identity) >= (pair[1].tick, pair[1].identity))
            {
                return Err(format!(
                    "tick {}: at lane {}, arrival {:#x} waits after {:#x}",
                    run.now, entry.lane, pair[1].identity, pair[0].identity
                ));
            }
            if let Some(arrival) = entry
                .waiting
                .iter()
                .find(|arrival| arrival.lane != entry.lane)
            {
                return Err(format!(
                    "tick {}: arrival {:#x} of lane {} waits at lane {}",
                    run.now, arrival.identity, arrival.lane, entry.lane
                ));
            }
        }
        let starts: Vec<Link> = report
            .entered
            .iter()
            .filter_map(|&(identity, _)| {
                run.traffic.cars.iter().find(|car| car.identity == identity)
            })
            .map(|car| car.route[0])
            .collect();
        for (k, start) in starts.iter().enumerate() {
            if starts[k + 1..].contains(start) {
                return Err(format!(
                    "tick {}: two vehicles entered at {start:?} in one step",
                    run.now
                ));
            }
        }
        let waiting = run.traffic.waiting();
        if let Some(before) = self.waiting
            && before + report.arrived.len() != waiting + report.entered.len()
        {
            return Err(format!(
                "tick {}: {before} waited and {} arrived, but {} entered and {waiting} wait",
                run.now,
                report.arrived.len(),
                report.entered.len()
            ));
        }
        self.waiting = Some(waiting);
        // For the clear junctions below, worked out once a step (T-2190) and placing road users where the rules place
        // them: on every link a body covers, with its rear's distance along each, walked as `Snapshot::of` walks it; and
        // each vehicle's next path within 60 m.
        let mut on: BTreeMap<Link, Vec<(u64, f64)>> = BTreeMap::new();
        let mut coming: BTreeMap<ConnectorId, Vec<u64>> = BTreeMap::new();
        // T-2249: the first junction path each body covers, from its front back.
        let mut on_path: BTreeMap<u64, ConnectorId> = BTreeMap::new();
        for car in &run.traffic.cars {
            let mut step = car.step as usize;
            let mut rear = car.s - config.kinds[car.kind as usize].length_m;
            loop {
                on.entry(car.route[step])
                    .or_default()
                    .push((car.identity, rear));
                if let Link::Connector(c) = car.route[step] {
                    on_path.entry(car.identity).or_insert(c);
                }
                if rear >= 0.0 || step == 0 {
                    break;
                }
                step -= 1;
                rear += f64::from(run.map.length(car.route[step]));
            }
            if let Some((_, q, _)) = next_path(run.map, car, 60.0) {
                coming.entry(q).or_default().push(car.identity);
            }
        }
        let mut now: BTreeMap<u64, Link> = BTreeMap::new();
        let mut standing: BTreeMap<u64, u64> = BTreeMap::new();
        for car in &run.traffic.cars {
            let (identity, link, v, waiting, entered) = (
                car.identity,
                car.route[car.step as usize],
                car.v,
                car.waiting_since,
                car.entered,
            );
            // No line passed on red.
            if let (Some(Link::Lane(lane)), Link::Connector(c)) =
                (self.previous.get(&identity), link)
            {
                let path = &network.connectors[c as usize];
                if path.from == *lane
                    && let Control::Signal(group) = path.control
                    && matches!(run.light(group), Light::Red | Light::RedAmber)
                {
                    return Err(format!(
                        "tick {}: vehicle {identity:#x} passed a line on red",
                        run.now
                    ));
                }
            }
            // Everybody leaves in time.
            self.slowest = self.slowest.max(run.now - entered);
            if (run.now - entered) as f64 * DT > config.arrivals.leave_within_s {
                return Err(format!(
                    "tick {}: vehicle {identity:#x} has not left since tick {entered}",
                    run.now
                ));
            }
            // Nobody waits at a junction whose way is clear (review of slice 4, round 2, F9: whoever queues behind it):
            // more than 10 s waiting at a line while its signal is green or it has none, no road user is on its path or
            // a path conflicting with it, none is coming to such a path within 60 m, and nobody is in the first 10 m
            // after its path; the player's car is in none of those places either. A road user is where its body is,
            // on every link it covers, and the 10 m are measured along the route however its lanes are cut (T-2190).
            let mut clear = false;
            if waiting.is_some()
                && let Some((k, c, _)) = next_path(run.map, car, config.gaps.decide_m)
            {
                let path = &network.connectors[c as usize];
                let conflicts: Vec<ConnectorId> = network.junctions[path.junction as usize]
                    .conflicts
                    .iter()
                    .filter_map(|&[a, b]| {
                        if a == c {
                            Some(b)
                        } else if b == c {
                            Some(a)
                        } else {
                            None
                        }
                    })
                    .collect();
                let green = match path.control {
                    Control::Signal(group) => run.light(group) == Light::Green,
                    _ => true,
                };
                // The links of its route within the first 10 m after its path, each with its offset from the path's end,
                // as `room_after` walks them.
                let mut after: Vec<(Link, f64)> = Vec::new();
                let mut offset = 0.0;
                for &next in &car.route[k + 1..] {
                    if offset >= 10.0 {
                        break;
                    }
                    after.push((next, offset));
                    offset += f64::from(run.map.length(next));
                }
                let others = |link: Link| {
                    on.get(&link)
                        .into_iter()
                        .flatten()
                        .filter(|other| other.0 != identity)
                };
                let busy = others(Link::Connector(c)).next().is_some()
                    || conflicts.iter().any(|&q| {
                        others(Link::Connector(q)).next().is_some()
                            || coming
                                .get(&q)
                                .is_some_and(|ids| ids.iter().any(|&id| id != identity))
                    })
                    || after
                        .iter()
                        .any(|&(next, offset)| others(next).any(|other| offset + other.1 < 10.0));
                // The player's car counts as any road user does (round 1's class B): on the junction, in the first
                // 10 m after the path, or on lanes leading within 60 m to a path conflicting with it; behind the
                // waiting driver, or anywhere else, it does not.
                let player_busy =
                    self.player.is_some_and(|p| {
                        Footprint { corners: p.outline }.samples().iter().any(|&q| {
                            if run.map.junction_at(q) == Some(path.junction) {
                                return true;
                            }
                            let Some(at) = run.map.locate_lane(q) else {
                                return false;
                            };
                            if after.iter().any(|&(next, offset)| {
                                next == at.on && offset + f64::from(at.s) < 10.0
                            }) {
                                return true;
                            }
                            let Link::Lane(mut lane) = at.on else {
                                return false;
                            };
                            let mut ahead = f64::from(run.map.length(at.on) - at.s);
                            while ahead <= 60.0 {
                                let next = &network.lanes[lane as usize].next;
                                if next.iter().any(
                                    |n| matches!(n, Link::Connector(x) if conflicts.contains(x)),
                                ) {
                                    return true;
                                }
                                let Some(on) = next.iter().find_map(|n| match n {
                                    Link::Lane(l) => Some(*l),
                                    Link::Connector(_) => None,
                                }) else {
                                    return false;
                                };
                                lane = on;
                                ahead += f64::from(run.map.length(Link::Lane(on)));
                            }
                            false
                        })
                    });
                clear = green && !busy && !player_busy;
            }
            if clear {
                let since = *self.clear_since.entry(identity).or_insert(run.now);
                if (run.now - since) as f64 * DT > 10.0 {
                    return Err(format!(
                        "tick {}: vehicle {identity:#x} has waited at a clear junction since tick {since} (speed {v}): {}",
                        run.now,
                        run.traffic
                            .explain(&run.ctx(self.player), run.now, identity)
                    ));
                }
            } else {
                self.clear_since.remove(&identity);
            }
            // T-2249: nobody stands at rest with its body on a junction path for longer than the limit, unless it waits
            // at its line; counted in ticks from the first check that saw it standing there.
            if let Some(limit) = self.stand_on_path
                && v < REST
                && waiting.is_none()
                && let Some(&c) = on_path.get(&identity)
            {
                let since = self
                    .standing_on_path
                    .get(&identity)
                    .copied()
                    .unwrap_or(run.now);
                standing.insert(identity, since);
                if run.now - since > limit {
                    return Err(format!(
                        "tick {}: vehicle {identity:#x} has stood on junction path {c} since tick {since}, waiting at \
                         no line; ahead of it: {}",
                        run.now,
                        ahead_of(run, car, &on)
                    ));
                }
            }
            now.insert(identity, link);
        }
        self.previous = now;
        self.standing_on_path = standing;
        Ok(())
    }
}

/// What the stand check names ahead of `car` (T-2249): the nearest vehicle along its route whose rear is ahead of its
/// front, within 60 m, read from `on`, the bodies on every link as `Checks::after` places them. Its identity, the link
/// its rear is on, how far ahead that rear is and its speed; or nobody.
fn ahead_of(run: &Run, car: &Car, on: &BTreeMap<Link, Vec<(u64, f64)>>) -> String {
    let mut nearest: Option<(f64, u64, Link)> = None;
    let mut offset = -car.s;
    for &link in &car.route[car.step as usize..] {
        if offset > 60.0 {
            break;
        }
        for &(identity, rear) in on.get(&link).into_iter().flatten() {
            let d = offset + rear;
            if identity != car.identity
                && (0.0..=60.0).contains(&d)
                && nearest.is_none_or(|(n, _, _)| d < n)
            {
                nearest = Some((d, identity, link));
            }
        }
        offset += f64::from(run.map.length(link));
    }
    match nearest {
        Some((d, identity, link)) => {
            let v = run
                .traffic
                .cars
                .iter()
                .find(|other| other.identity == identity)
                .map_or(0.0, |other| other.v);
            format!("vehicle {identity:#x} on {link:?}, its rear {d:.2} m ahead, at {v:.2} m/s")
        }
        None => "nobody within 60 m".to_string(),
    }
}

/// While the count of vehicles is at `target`, every entry's next arrival waits a step (T-2105; the long run's too).
fn hold(run: &mut Run, target: usize) {
    if run.traffic.len() >= target {
        for entry in &mut run.traffic.entries {
            entry.due += 1;
        }
    }
}

/// The long run on the district with the shipped data.
fn long_run(seeds: &[(u64, u64)]) {
    long_run_on(&district(), &config(), None, seeds);
}

/// The long run: several seeds on `map` driven with `data`, the checks after every step, the stand on a junction path
/// among them (T-2249). With `held`, the count of vehicles is held at that target by `hold`: the target must be reached
/// within 30 simulated minutes, the minutes count from then, and after every step of them the count stays within a tenth
/// of the target (T-2190). A seed stops at its first failure, which says what `explain` says of each vehicle it names;
/// the other seeds still run, and the run fails at the end with them all.
fn long_run_on(map: &RoadMap, data: &TrafficConfig, held: Option<usize>, seeds: &[(u64, u64)]) {
    let mut failures = Vec::new();
    for &(seed, minutes) in seeds {
        let mut run = Run::new(map, seed, data.clone());
        let mut checks = Checks::new();
        checks.stand_on_path = Some(STAND_ON_PATH_TICKS);
        let mut failed = None;
        // The tick the minutes count from (at once without a target) and the least and most vehicles since.
        let mut from = if held.is_none() { Some(0) } else { None };
        let (mut least, mut most) = (0, 0);
        while from.is_none_or(|from| run.now < from + minutes * 3600) {
            if let Some(target) = held {
                hold(&mut run, target);
            }
            let report = run.step(None);
            if let Err(e) = checks.after(&run, &report) {
                failed = Some(format!("seed {seed:#x}: {e}{}", explained(&run, &e)));
                break;
            }
            let Some(target) = held else {
                continue;
            };
            let count = run.traffic.len();
            match from {
                None if count >= target => {
                    from = Some(run.now);
                    (least, most) = (count, count);
                }
                None if run.now >= 30 * 3600 => {
                    failed = Some(format!(
                        "seed {seed:#x}: {target} vehicles not reached in 30 simulated minutes"
                    ));
                    break;
                }
                None => {}
                Some(_) => {
                    (least, most) = (least.min(count), most.max(count));
                    if 10 * count < 9 * target || 10 * count > 11 * target {
                        failed = Some(format!(
                            "seed {seed:#x}: tick {}: {count} vehicles, more than a tenth from {target}",
                            run.now
                        ));
                        break;
                    }
                }
            }
        }
        let span = match (held, from) {
            (None, _) => format!("{:.2} of {minutes} min", run.now as f64 * DT / 60.0),
            (Some(target), Some(from)) => format!(
                "{target} vehicles reached at {:.2} min, then held {:.2} of {minutes} min with {least} to {most}",
                from as f64 * DT / 60.0,
                (run.now - from) as f64 * DT / 60.0
            ),
            (Some(target), None) => format!(
                "{target} vehicles not reached in {:.2} min",
                run.now as f64 * DT / 60.0
            ),
        };
        eprintln!(
            "seed {seed:#x}: {span}, {} entered, {} left, at most {} at once, {} waiting to enter, the slowest {:.0} s \
             on the road",
            checks.entered,
            checks.left,
            checks.most,
            run.traffic.waiting(),
            checks.slowest as f64 * DT
        );
        match failed {
            Some(e) => {
                eprintln!("{e}");
                failures.push(e);
            }
            // More than 20 in and 10 out in ten minutes, in proportion for other lengths.
            None if checks.entered as u64 <= 2 * minutes || checks.left as u64 <= minutes => {
                failures.push(format!("seed {seed:#x}: too few vehicles"));
            }
            None => {}
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The traffic data the measurement grids are driven with (T-2105, T-2190): the shipped data at twice its arrival
/// rates, with no parked cars, and the grids' own limit on a vehicle's time on the road. 1,800 s, against the 900 s the
/// shipped data sets for the district: on the grid of 72 streets each way the slowest vehicles wait at the lights of
/// its edge's exits, which give their approach 12 s of a 94 s cycle (the slowest of five seeds with 2,000 vehicles held
/// 40 minutes was on the road 1,392 s, on 2026-12-08). A measured threshold for that workload, not a guarantee: a
/// failure is looked into before the limit is raised.
fn grid_data() -> TrafficConfig {
    let mut data = config();
    data.arrivals.main_per_hour *= 2.0;
    data.arrivals.side_per_hour *= 2.0;
    data.parking.share = 0.0;
    data.arrivals.leave_within_s = 1_800.0;
    data
}

/// The large grid's long run (T-2190): the measurement grid of 72 streets each way driven with its own data
/// (`grid_data`), 2,000 vehicles held 40 simulated minutes, five seeds, every check after every step, its time limit
/// included. Run by hand in the release build, from the repository's root, about 30 minutes: `nix develop --command
/// cargo test --release --manifest-path driving-simulator/Cargo.toml -p sim-core --lib -- --ignored --exact
/// traffic::tests::traffic_keeps_its_rules_on_a_large_grid --nocapture`.
#[test]
#[ignore]
fn traffic_keeps_its_rules_on_a_large_grid() {
    let map = RoadMap::new(district_gen::generate_from_toml(&measured_grid(72)).unwrap()).unwrap();
    long_run_on(
        &map,
        &grid_data(),
        Some(2_000),
        &[
            (0x5EED_4021, 40),
            (0x5EED_4022, 40),
            (0x5EED_4023, 40),
            (0x5EED_4024, 40),
            (0x5EED_4025, 40),
        ],
    );
}

/// What `explain` says of each driving vehicle a failure names (by its identity, written `0x…`).
fn explained(run: &Run, failure: &str) -> String {
    let driving: Vec<u64> = run.traffic.positions().iter().map(|p| p.0).collect();
    let mut named: Vec<u64> = failure
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter_map(|word| u64::from_str_radix(word.strip_prefix("0x")?, 16).ok())
        .filter(|identity| driving.contains(identity))
        .collect();
    named.dedup();
    named
        .iter()
        .map(|&identity| {
            let why = run.traffic.explain(&run.ctx(None), run.now, identity);
            format!("\n  {identity:#x}: {why}")
        })
        .collect()
}

/// The two shorter seeds run six minutes here, long enough for the first vehicles round the district to leave; the
/// full length is the twin below.
#[test]
fn traffic_keeps_its_rules_over_several_seeds() {
    // One seed longer than the 15 minutes every vehicle must leave within, so that check is reached.
    long_run(&[(0x5EED_4001, 16), (0x5EED_4002, 6), (0x5EED_4003, 6)]);
}

/// The full length: the two shorter seeds for ten minutes. Run by hand, from the repository's root: `nix develop
/// --command cargo test --manifest-path driving-simulator/Cargo.toml -p sim-core --lib -- --ignored --exact
/// traffic::tests::traffic_keeps_its_rules_over_several_seeds_in_full --nocapture`.
#[test]
#[ignore]
fn traffic_keeps_its_rules_over_several_seeds_in_full() {
    long_run(&[(0x5EED_4001, 16), (0x5EED_4002, 10), (0x5EED_4003, 10)]);
}

/// The long version, for the record: five seeds, two simulated hours each. Run by hand, from the repository's root:
/// `nix develop --command cargo test --manifest-path driving-simulator/Cargo.toml -p sim-core --lib -- --ignored
/// --exact traffic::tests::traffic_keeps_its_rules_for_hours --nocapture`.
#[test]
#[ignore]
fn traffic_keeps_its_rules_for_hours() {
    long_run(&[
        (0x5EED_4011, 120),
        (0x5EED_4012, 120),
        (0x5EED_4013, 120),
        (0x5EED_4014, 120),
        (0x5EED_4015, 120),
    ]);
}

/// Slice 3's rule 1 for the traffic (review of slice 4, round 1, F1, settled as its class): the district with a point
/// every metre along its lines and cut across the road at seeded places, down to a metre, gives every vehicle the same
/// entry and leaving ticks and the same place at every sampled tick (within 1 cm).
#[test]
fn the_traffic_does_not_depend_on_how_the_lanes_are_cut() {
    let plain = district();
    for seed in [0x5EED_4301u64, 0x5EED_4302] {
        let cut = RoadMap::new(densify(
            &cut_across(plain.network(), &seeded_cuts(plain.network(), seed, 40)),
            1.0,
        ))
        .unwrap();
        assert!(cut.network().lanes.len() > plain.network().lanes.len());
        let (mut a, mut b) = (
            Run::new(&plain, seed, config()),
            Run::new(&cut, seed, config()),
        );
        for tick in 0..4 * 3600 {
            let (ra, rb) = (a.step(None), b.step(None));
            assert_eq!(
                (&ra.entered, &ra.left),
                (&rb.entered, &rb.left),
                "seed {seed:#x}, tick {tick}: entries or leavings differ"
            );
            if tick % 30 == 0 {
                let (va, vb) = (
                    a.traffic.vehicles(&plain, &a.setup.config),
                    b.traffic.vehicles(&cut, &b.setup.config),
                );
                assert_eq!(va.len(), vb.len(), "seed {seed:#x}, tick {tick}");
                for (x, y) in va.iter().zip(&vb) {
                    let (dx, dz) = (x.1[0] - y.1[0], x.1[1] - y.1[1]);
                    assert!(
                        x.0 == y.0 && dx * dx + dz * dz < 1e-4,
                        "seed {seed:#x}, tick {tick}: vehicle {:#x} at {:?} against {:#x} at {:?}",
                        x.0,
                        x.1,
                        y.0,
                        y.1
                    );
                }
            }
        }
        assert!(
            a.traffic.len() > 5,
            "seed {seed:#x}: {} vehicles",
            a.traffic.len()
        );
    }
}

/// The player's car is a road user like any other (review of slice 4, round 1, F2, F3 and F9, settled as their
/// class): at seeded places and angles (in a lane, across one, aslant, in a junction, before an entry, just beyond a
/// crossing, at a red light), standing, crawling or reversing, with the physics stepped: no vehicle's box touches
/// it, none enters onto it, none stops on a crossing for it; and once it is taken away the queue behind it moves on.
/// Every case for a minute with the player, then until the queue has moved on; the full length is the twin below.
#[test]
fn the_players_car_is_a_road_user_like_any_other() {
    players_car_among_the_traffic(false);
}

/// The full length, for the record: every case for three minutes with the player and five after it. Run by hand, from
/// the repository's root: `nix develop --command cargo test --manifest-path driving-simulator/Cargo.toml -p sim-core
/// --lib -- --ignored --exact traffic::tests::the_players_car_is_a_road_user_like_any_other_in_full --nocapture`.
#[test]
#[ignore]
fn the_players_car_is_a_road_user_like_any_other_in_full() {
    players_car_among_the_traffic(true);
}

fn players_car_among_the_traffic(full: bool) {
    let map = district();
    let network = map.network();
    let seed = 0x5EED_4401u64;
    let mut pick = Seeded(seed);
    let main: Vec<LaneId> = (0..network.lanes.len() as LaneId)
        .filter(|&l| {
            network.lanes[l as usize].kind == RoadKind::Main && map.length(Link::Lane(l)) > 30.0
        })
        .collect();
    let crossing_areas: Vec<Footprint> = network
        .crossings
        .iter()
        .map(|crossing| Footprint {
            corners: crossing.area,
        })
        .collect();
    for case in 0..9u64 {
        let mut run = Run::new(&map, seed + case, config());
        // Where, which way, how fast.
        let (centre, heading, speed) = match case {
            // In a main road's lane, or across it, or aslant.
            0..=2 => {
                let lane = main[pick.below(main.len())];
                let length = map.length(Link::Lane(lane));
                let (p, d) =
                    map.point_at(Link::Lane(lane), length * (0.3 + 0.4 * pick.next() as f32));
                let shift = [0.0, 1.6, 0.8][case as usize];
                let heading = if case == 2 {
                    [d[0] * 0.87 - d[1] * 0.5, d[1] * 0.87 + d[0] * 0.5]
                } else {
                    d
                };
                ([p[0] - d[1] * shift, p[1] + d[0] * shift], heading, 0.0f32)
            }
            // In a junction.
            3 => {
                let junction = &network.junctions[pick.below(network.junctions.len())];
                let n = junction.area.len() as f32;
                let centre = [
                    junction.area.iter().map(|p| p[0]).sum::<f32>() / n,
                    junction.area.iter().map(|p| p[1]).sum::<f32>() / n,
                ];
                (centre, [1.0, 0.0], 0.0)
            }
            // Just before an entry lane's start, facing along it.
            4 => {
                let entry = run.tmap.entries[pick.below(run.tmap.entries.len())].0;
                let (start, d) = map.point_at(Link::Lane(entry), 0.0);
                ([start[0] - d[0] * 2.5, start[1] - d[1] * 2.5], d, 0.0)
            }
            // Just beyond a crossing, in its lane.
            5 => {
                let spans: Vec<(LaneId, (f64, f64))> = run
                    .tmap
                    .crossings
                    .iter()
                    .enumerate()
                    .filter_map(|(lane, spans)| spans.first().map(|span| (lane as LaneId, *span)))
                    .collect();
                let (lane, (_, to)) = spans[pick.below(spans.len())];
                let (p, d) = map.point_at(Link::Lane(lane), (to + 1.0 + 2.25) as f32);
                (p, d, 0.0)
            }
            // At the red light, 2.5 m before the line.
            6 => {
                let lane = lane_ending_at(&map, LIGHTS_OUTER);
                let (p, d) = map.point_at(Link::Lane(lane), map.length(Link::Lane(lane)) - 2.5);
                (p, d, 0.0)
            }
            // Crawling along a main road's lane, or reversing.
            _ => {
                let lane = main[pick.below(main.len())];
                let (p, d) = map.point_at(Link::Lane(lane), 10.0);
                (p, d, if case == 7 { 1.0 } else { -0.5 })
            }
        };
        let mut place = centre;
        let mut checks = Checks::new();
        for _ in 0..if full { 3 * 3600 } else { 3600 } {
            let velocity = [heading[0] * speed, heading[1] * speed];
            let player = player_at(&map, place, heading, velocity);
            let mine = Footprint {
                corners: player.outline,
            };
            checks.player = Some(player);
            let report = run.step(Some(player));
            if let Err(e) = checks.after(&run, &report) {
                panic!("seed {:#x}, case {case}: {e}", seed + case);
            }
            for v in run.traffic.vehicles(&map, &run.setup.config) {
                let theirs = Footprint::new(v.1, v.2, f64::from(v.3[0]), f64::from(v.3[1]));
                assert!(
                    !theirs.overlaps(&mine, 0.0),
                    "seed {:#x}, case {case}: vehicle {:#x} touched the player's car at {place:?}",
                    seed + case,
                    v.0
                );
                // Nobody stands on a crossing for the player.
                if v.4 < REST as f32 && case == 5 {
                    assert!(
                        !crossing_areas
                            .iter()
                            .any(|area| area.overlaps(&theirs, -0.01)),
                        "seed {:#x}, case {case}: vehicle {:#x} stands on a crossing",
                        seed + case,
                        v.0
                    );
                }
            }
            place = [
                place[0] + velocity[0] * DT as f32,
                place[1] + velocity[1] * DT as f32,
            ];
        }
        let name = format!("seed {:#x}, case {case}", seed + case);
        let queued = the_queue_moves_on(&mut run, &mut checks, place, REST, full, &name);
        eprintln!("{name}: {queued} standing within 60 m when taken away");
    }
}

/// The player's car taken away from `place`: the queue behind it (everyone within 60 m slower than `slower`) moves on
/// (`these_move_on`; a queue for a gap in a busy road further on among it). Returns the queue's length.
fn the_queue_moves_on(
    run: &mut Run,
    checks: &mut Checks,
    place: Point,
    slower: f64,
    full: bool,
    name: &str,
) -> usize {
    let stood: Vec<(u64, Point)> = run
        .traffic
        .vehicles(run.map, &run.setup.config)
        .iter()
        .filter(|v| {
            let (dx, dz) = (v.1[0] - place[0], v.1[1] - place[1]);
            v.4 < slower as f32 && dx * dx + dz * dz < 60.0 * 60.0
        })
        .map(|v| (v.0, v.1))
        .collect();
    these_move_on(run, checks, &stood, full, name);
    stood.len()
}

/// The player's car taken away: each of `stood` (a vehicle and where it stood) has moved on 15 m or left within five
/// minutes, with the checks after every step. Moved on is having been 15 m from where it stood at any time since: a
/// route that loops may bring it back to the same queue. At full length the five minutes are run whole; short, only
/// until all have moved on.
fn these_move_on(
    run: &mut Run,
    checks: &mut Checks,
    stood: &[(u64, Point)],
    full: bool,
    name: &str,
) {
    checks.player = None;
    let mut moved = vec![false; stood.len()];
    for _ in 0..5 * 3600 {
        let report = run.step(None);
        if let Err(e) = checks.after(run, &report) {
            panic!("{name}, after: {e}");
        }
        let now = run.traffic.vehicles(run.map, &run.setup.config);
        for (moved, &(identity, at)) in moved.iter_mut().zip(stood) {
            *moved |= now.iter().find(|v| v.0 == identity).is_none_or(|v| {
                let (dx, dz) = (v.1[0] - at[0], v.1[1] - at[1]);
                dx * dx + dz * dz > 15.0 * 15.0
            });
        }
        if !full && moved.iter().all(|&moved| moved) {
            break;
        }
    }
    for (&(identity, _), moved) in stood.iter().zip(moved) {
        assert!(
            moved,
            "{name}: vehicle {identity:#x} has not moved on: {}",
            run.traffic.explain(&run.ctx(None), run.now, identity)
        );
    }
}

/// No driver drives into the player's car while it can still stop (T-2104): the car crawling at a seeded speed between
/// 0.5 and 2 m/s along a lane of the main road, straddling the line on the lane's left while it moves (half in each of
/// two lanes: twice two the same way, once one each way across the centre line), and through a junction along one of
/// its paths from its approach lane into the lane beyond; three seeds each. Each case is about the traffic that meets
/// the car where it crawls, and is placed where that traffic comes within a minute (where it starts within 300 m of an
/// entry): along a lane, whoever comes behind the car in its lane; astride a line between two lanes the same way,
/// whoever comes behind it in the lane on its left; astride the centre line, whoever comes against it in the lane on
/// its left (for both straddles that lane is not an entry, where the arrivals come in already too close to stop);
/// through a junction, whoever comes to a path crossing or merging with the car's. Each case runs the traffic alone for
/// half a minute first. The car then appears at the start of its course once the rules below let it and a moving road
/// user the case is about is coming at it within 60 m (that one's box, carried on 60 m along its heading, reaches the
/// car's) with no line to stop at before it, within three minutes; along a lane also after a minute and a half
/// without one (at the start of an entry the arrivals come in behind it). Through a junction it appears as soon as the
/// rules let it, and waits at the junction's line, up to three minutes and outside the time it crawls, until a road
/// user is on a lane coming to a path across its own within 30 m of its line, moving and still able to stop before it
/// (its stopping distance at the data's emergency deceleration, plus the data's hard clearance, short of it), and not
/// before a light that holds it.
/// After every step the checks hold and no vehicle's box touches the car; the one in the junction has gone through it.
/// Every case meets the traffic it is about while the car moves: one of it within 30 m of the car's middle, slower than
/// the data's queue speed (for a straddle the same way, one in the lane on its left; through a junction, while the car
/// is between the junction's lines and only while the road user's own control lets it go: past its line, its light
/// green, its full stop made at a stop sign, or any other control). Every case has a queue of that traffic: those of
/// it slower than the queue speed within 60 m while the car was there, counted alike. Once the car is taken away each
/// of them moves on from where it last stood, and so does everyone else then within 60 m slower than the queue speed,
/// as in the test above.
///
/// The player causes no contact no driver could avoid. It never moves into where a road user's box will be at the end
/// of the step (carried on along its heading at its speed), parked cars among them. It appears, moves into the
/// junction, and moves from it into the lane beyond, only while no moving road user is too close to stop for it: none
/// whose box, carried on along its heading by its stopping distance at the data's emergency deceleration plus the
/// data's hard clearance, reaches where it moves (v² / (2 × 9.0 m/s²) + 0.2 m with `data/traffic/default.toml` today;
/// both read from the data). Short, it crawls its course for at most 90 s and the queue is watched until it has moved
/// on; the full length is the twin below.
#[test]
fn no_driver_drives_into_the_players_car_crawling() {
    players_car_crawling(false);
}

/// The full length, for the record: at most three minutes crawling (and up to three more at a junction's line) and
/// five after. Run by hand, from the repository's root: `nix develop --command cargo test --manifest-path
/// driving-simulator/Cargo.toml -p sim-core --lib -- --ignored --exact
/// traffic::tests::no_driver_drives_into_the_players_car_crawling_in_full --nocapture`.
#[test]
#[ignore]
fn no_driver_drives_into_the_players_car_crawling_in_full() {
    players_car_crawling(true);
}

/// The lanes and junction paths that start within `within` metres of an entry's start, along the network.
fn reached(map: &RoadMap, run: &Run, within: f64) -> Vec<Link> {
    let network = map.network();
    let mut start: BTreeMap<Link, f64> = run
        .tmap
        .entries
        .iter()
        .map(|entry| (Link::Lane(entry.0), 0.0))
        .collect();
    let mut todo: Vec<Link> = start.keys().copied().collect();
    while let Some(link) = todo.pop() {
        let end = start[&link] + f64::from(map.length(link));
        let next = match link {
            Link::Lane(lane) => network.lanes[lane as usize].next.clone(),
            Link::Connector(c) => vec![Link::Lane(network.connectors[c as usize].to)],
        };
        for link in next {
            if end <= within && start.get(&link).is_none_or(|&s| end < s) {
                start.insert(link, end);
                todo.push(link);
            }
        }
    }
    start.into_keys().collect()
}

fn players_car_crawling(full: bool) {
    // What a road user is to the case: behind the car in its lane, behind it in the lane on its left, coming against
    // it in that lane ahead of it, or on a path crossing or meeting the car's (or coming to one).
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
    enum Role {
        Behind,
        BehindLeft,
        Oncoming,
        Crossing,
    }
    let map = district();
    let network = map.network();
    let seed = 0x5EED_5201u64;
    let mut pick = Seeded(seed);
    let probe = Run::new(&map, seed, config());
    let driver = &probe.setup.config.driver;
    let (decel, clearance) = (driver.emergency_decel_mps2, driver.hard_clearance_m);
    let queue = probe.setup.config.gaps.queue_speed_mps;
    let gaps = &probe.setup.config.gaps;
    let (stop_zone, standing) = (gaps.stop_zone_m, gaps.stop_standing_s);
    // Where the traffic is within a minute: what starts within 300 m of an entry.
    let near = reached(&map, &probe, 300.0);
    let lanes: Vec<LaneId> = near
        .iter()
        .filter_map(|&link| match link {
            Link::Lane(lane)
                if network.lanes[lane as usize].kind == RoadKind::Main
                    && map.length(link) > 30.0 =>
            {
                Some(lane)
            }
            _ => None,
        })
        .collect();
    // The lane on a lane's left, if there is one, and whether it runs the other way (the line between is the centre
    // line).
    let left_of = |lane: LaneId| {
        let (p, d) = map.point_at(Link::Lane(lane), map.length(Link::Lane(lane)) / 2.0);
        let width = network.lanes[lane as usize].width;
        map.locate_lane([p[0] + d[1] * width, p[1] - d[0] * width])
            .and_then(|at| match at.on {
                Link::Lane(other) => {
                    Some((other, at.direction[0] * d[0] + at.direction[1] * d[1] < 0.0))
                }
                Link::Connector(_) => None,
            })
    };
    // A link, and those from which a road user comes onto it with no line to stop at between: the lanes it continues
    // and the junction paths into them (whoever is on a path is past its line).
    let upstream = |link: Link| {
        let mut links = vec![link];
        let mut k = 0;
        while k < links.len() {
            if let Link::Lane(lane) = links[k] {
                for &before in &network.lanes[lane as usize].previous {
                    if !links.contains(&before) {
                        links.push(before);
                    }
                }
            }
            k += 1;
        }
        links
    };
    // Main lanes long enough for the course whose lane on the left runs the same way (or the other way) and is one the
    // traffic comes along within a minute: it starts within 300 m of an entry and is not one (out of an entry the
    // arrivals come in already too close to stop).
    let straddled = |against: bool| -> Vec<LaneId> {
        (0..network.lanes.len() as LaneId)
            .filter(|&lane| {
                network.lanes[lane as usize].kind == RoadKind::Main
                    && map.length(Link::Lane(lane)) > 30.0
                    && left_of(lane).is_some_and(|(other, other_way)| {
                        other_way == against
                            && near.contains(&Link::Lane(other))
                            && !network.lanes[other as usize].previous.is_empty()
                    })
            })
            .collect()
    };
    // The paths crossing or merging with path `c` in its junction.
    let across = |c: ConnectorId| -> Vec<ConnectorId> {
        network.junctions[network.connectors[c as usize].junction as usize]
            .conflicts
            .iter()
            .filter_map(|&[a, b]| (a == c).then_some(b).or((b == c).then_some(a)))
            .collect()
    };
    // Paths through junctions, between lanes long enough for the course, that a path the traffic reaches within a
    // minute crosses or merges with.
    let paths: Vec<ConnectorId> = (0..network.connectors.len() as ConnectorId)
        .filter(|&c| {
            let path = &network.connectors[c as usize];
            across(c)
                .iter()
                .any(|&q| near.contains(&Link::Connector(q)))
                && map.length(Link::Lane(path.from)) > 15.0
                && map.length(Link::Lane(path.to)) > 15.0
        })
        .collect();
    let mut failures = Vec::new();
    for case in 0..9u64 {
        let name = format!("seed {:#x}, case {case}", seed + case);
        let mut run = Run::new(&map, seed + case, config());
        let speed = 0.5 + 1.5 * pick.next();
        // The course the car's middle follows (links, from and to along each), how far left of it the car keeps, and
        // where along it the car's front crosses into the junction and into the lane beyond.
        let (course, left, lines) = match case / 3 {
            // Along a lane, or straddling the line on its left (the middle seed the centre line), up to 3 m before its
            // end.
            kind @ (0 | 1) => {
                let choice = if kind == 0 {
                    lanes.clone()
                } else {
                    straddled(case == 4)
                };
                let lane = choice[pick.below(choice.len())];
                let length = f64::from(map.length(Link::Lane(lane)));
                let from = 2.25 + (length - 10.5) * 0.5 * pick.next();
                let left = if kind == 1 {
                    network.lanes[lane as usize].width / 2.0
                } else {
                    0.0
                };
                (
                    vec![(Link::Lane(lane), from, length - 5.25)],
                    left,
                    Vec::new(),
                )
            }
            // Through a junction: the front 2 to 8 m before its line, along the path, 10 m into the lane beyond.
            _ => {
                let c = paths[pick.below(paths.len())];
                let path = &network.connectors[c as usize];
                let approach = f64::from(map.length(Link::Lane(path.from)));
                let through = f64::from(map.length(Link::Connector(c)));
                let before = 2.0 + 6.0 * pick.next();
                let course = vec![
                    (Link::Lane(path.from), approach - before - 2.25, approach),
                    (Link::Connector(c), 0.0, through),
                    (Link::Lane(path.to), 0.0, 10.0),
                ];
                (course, 0.0, vec![before, before + through])
            }
        };
        let total: f64 = course.iter().map(|&(_, from, to)| to - from).sum();
        let at = |x: f64| {
            let mut x = x;
            for (k, &(link, from, to)) in course.iter().enumerate() {
                if x <= to - from || k + 1 == course.len() {
                    let (p, d) = map.point_at(link, (from + x) as f32);
                    return ([p[0] + d[1] * left, p[1] - d[0] * left], d);
                }
                x -= to - from;
            }
            unreachable!()
        };
        let mut checks = Checks::new();
        let parked = run.traffic.parked_footprints(&run.setup.config);
        // A road user's box carried on `by` metres along its heading.
        let carried = |v: &(u64, Point, Point, [f32; 2], f32), by: f64| {
            let half = (by / 2.0) as f32;
            Footprint::new(
                [v.1[0] + v.2[0] * half, v.1[1] + v.2[1] * half],
                v.2,
                f64::from(v.3[0]),
                f64::from(v.3[1]) + by,
            )
        };
        // The script's two rules for the box the car moves into: no road user's box where it will be at the end of the
        // step, parked cars among them; and, where it appears or crosses a line, no moving road user too close to stop.
        let moves_into = |vehicles: &[(u64, Point, Point, [f32; 2], f32)], next: &Footprint| {
            vehicles
                .iter()
                .any(|v| carried(v, f64::from(v.4) * DT).overlaps(next, 0.0))
                || parked.iter().any(|p| p.1.overlaps(next, 0.0))
        };
        let too_close = |vehicles: &[(u64, Point, Point, [f32; 2], f32)], next: &Footprint| {
            vehicles.iter().any(|v| {
                let v_ = f64::from(v.4);
                v_ >= REST && carried(v, v_ * v_ / (2.0 * decel) + clearance).overlaps(next, 0.0)
            })
        };
        // The traffic the case is about. Along a lane: whoever is behind the car in its lane. Astride the line between
        // two lanes the same way: whoever is behind it in the lane on its left. Astride the centre line: whoever comes
        // against it in the lane on its left, ahead of it. Through a junction: whoever is on a path that crosses or
        // meets the car's, or on a lane coming to one.
        let Link::Lane(lane) = course[0].0 else {
            unreachable!()
        };
        let beside = if left > 0.0 { left_of(lane) } else { None };
        let own = upstream(Link::Lane(lane));
        let other = beside.map_or_else(Vec::new, |(o, _)| upstream(Link::Lane(o)));
        let crossing = match course.get(1) {
            Some(&(Link::Connector(c), _, _)) => across(c),
            _ => Vec::new(),
        };
        let wanted = match beside {
            _ if !crossing.is_empty() => Role::Crossing,
            Some((_, true)) => Role::Oncoming,
            Some((_, false)) => Role::BehindLeft,
            None => Role::Behind,
        };
        let role = |run: &Run,
                    on: &BTreeMap<u64, Link>,
                    v: &(u64, Point, Point, [f32; 2], f32),
                    centre: Point,
                    heading: Point| {
            let link = *on.get(&v.0)?;
            if wanted == Role::Crossing {
                let q = match link {
                    Link::Connector(q) => Some(q),
                    Link::Lane(_) => run.traffic.next_path_of(&map, v.0, 100.0).map(|(q, _)| q),
                };
                return q.filter(|q| crossing.contains(q)).map(|_| Role::Crossing);
            }
            let ahead = (v.1[0] - centre[0]) * heading[0] + (v.1[1] - centre[1]) * heading[1] > 0.0;
            let along = v.2[0] * heading[0] + v.2[1] * heading[1] > 0.0;
            match (ahead, along) {
                (false, true) if own.contains(&link) => Some(Role::Behind),
                (false, true) if other.contains(&link) && wanted == Role::BehindLeft => {
                    Some(Role::BehindLeft)
                }
                (true, false) if other.contains(&link) && wanted == Role::Oncoming => {
                    Some(Role::Oncoming)
                }
                _ => None,
            }
        };
        // Whether a road user's own control lets it go now, so that only road users hold it: past its line; before it,
        // its light green, its full stop made at a stop sign (at rest within the data's stop zone for the data's
        // standing time, `rested` counting the steps), or any other control.
        let lets_go = |run: &Run, link: Link, identity: u64, rested: &BTreeMap<u64, u32>| {
            let Link::Lane(_) = link else {
                return true;
            };
            run.traffic
                .next_path_of(&map, identity, 100.0)
                .is_none_or(|(q, _)| match network.connectors[q as usize].control {
                    Control::Signal(g) => run.light(g) == Light::Green,
                    Control::Stop => rested
                        .get(&identity)
                        .is_some_and(|&n| f64::from(n) * DT >= standing),
                    _ => true,
                })
        };
        // A road user coming to a path that crosses or merges with the car's: on a lane within 30 m of its line,
        // moving and still able to stop before it (its stopping distance at the data's emergency deceleration, plus
        // the hard clearance, short of it), and not before a light that holds it (a stop sign holds it only for its
        // stop).
        let coming_across = |run: &Run, vehicles: &[(u64, Point, Point, [f32; 2], f32)]| {
            vehicles.iter().any(|v| {
                let v_ = f64::from(v.4);
                v_ >= REST
                    && run
                        .traffic
                        .next_path_of(&map, v.0, 30.0)
                        .is_some_and(|(q, d)| {
                            crossing.contains(&q)
                                && d >= v_ * v_ / (2.0 * decel) + clearance
                                && match network.connectors[q as usize].control {
                                    Control::Signal(g) => run.light(g) == Light::Green,
                                    _ => true,
                                }
                        })
            })
        };
        // The traffic alone for half a minute, then until the rules let the car appear at its first box and a moving
        // road user the case is about is coming at it within 60 m: along a lane, on the links before it, or after a
        // minute and a half without one (at the start of an entry, where the arrivals come in already too close to
        // stop, they come in behind it); astride a line, on the lane on its left or the links before that (against the
        // car, astride the centre line). Through a junction it waits at the line instead.
        let from = match wanted {
            Role::Behind => own.clone(),
            Role::BehindLeft | Role::Oncoming => other.clone(),
            Role::Crossing => Vec::new(),
        };
        let first = Footprint::new(at(0.0).0, at(0.0).1, 1.9, 4.5);
        let mut waited = 0;
        loop {
            let vehicles = run.traffic.vehicles(&map, &run.setup.config);
            let positions = run.traffic.positions();
            let coming = vehicles.iter().any(|v| {
                f64::from(v.4) >= REST
                    && carried(v, 60.0).overlaps(&first, 0.0)
                    && positions.iter().any(|p| p.0 == v.0 && from.contains(&p.1))
            });
            let enough = match wanted {
                Role::Behind => coming || waited >= 90 * 60,
                Role::BehindLeft | Role::Oncoming => coming,
                Role::Crossing => true,
            };
            if waited >= 30 * 60
                && enough
                && !moves_into(&vehicles, &first)
                && !too_close(&vehicles, &first)
            {
                break;
            }
            assert!(
                waited < 3 * 3600,
                "{name}: no moment to appear within three minutes"
            );
            let report = run.step(None);
            if let Err(e) = checks.after(&run, &report) {
                panic!("{name}, before the car appears: {e}");
            }
            waited += 1;
        }
        // At the junction's line the car waits, up to three minutes and outside the time it crawls, for a road user it
        // can stop on a lane coming to a path across its own. The traffic the case is about that the car met (below
        // the queue speed within 30 m of its middle while it moved; in a junction while it was between its lines and
        // the road user's own control let it go), and that queued for it (below the queue speed within 60 m while it
        // was there): what each is to the case and where it last stood.
        let (mut x, mut held, mut blocked, mut at_line, mut steps) = (0.0, 0, 0, 0, 0);
        let (mut met, mut queued, mut rested) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
        while x < total && steps < if full { 3 * 3600 } else { 90 * 60 } {
            let (centre, heading) = at(x);
            let ahead = (x + speed * DT).min(total);
            let (next_centre, next_heading) = at(ahead);
            let next = Footprint::new(next_centre, next_heading, 1.9, 4.5);
            let vehicles = run.traffic.vehicles(&map, &run.setup.config);
            let into = moves_into(&vehicles, &next);
            let line = lines.iter().any(|&g| x <= g && g < ahead);
            let close = line && too_close(&vehicles, &next);
            let waits = lines.first().is_some_and(|&g| x <= g && g < ahead)
                && !coming_across(&run, &vehicles);
            held += usize::from(close);
            blocked += usize::from(into);
            at_line += usize::from(waits);
            steps += usize::from(!waits);
            assert!(
                at_line < 3 * 3600,
                "{name}: nobody came across the car's path at the junction's line within three minutes"
            );
            let moving = ahead > x && !into && !close && !waits;
            let velocity = if moving {
                [heading[0] * speed as f32, heading[1] * speed as f32]
            } else {
                [0.0, 0.0]
            };
            let player = Player {
                outline: Footprint::new(centre, heading, 1.9, 4.5).corners,
                velocity,
                // As the simulation matches it: the lane under its middle, else the junction path.
                on: map
                    .locate_lane(centre)
                    .or_else(|| map.locate_connector(centre)),
            };
            let mine = Footprint {
                corners: player.outline,
            };
            checks.player = Some(player);
            let report = run.step(Some(player));
            if let Err(e) = checks.after(&run, &report) {
                panic!("{name}: {e}");
            }
            let there = match lines[..] {
                [enter, out] => enter <= x && x <= out + 4.5,
                _ => true,
            };
            let on: BTreeMap<u64, Link> =
                run.traffic.positions().iter().map(|p| (p.0, p.1)).collect();
            for v in run.traffic.vehicles(&map, &run.setup.config) {
                let theirs = Footprint::new(v.1, v.2, f64::from(v.3[0]), f64::from(v.3[1]));
                assert!(
                    !theirs.overlaps(&mine, 0.0),
                    "{name}: vehicle {:#x} touched the player's car at {centre:?}",
                    v.0
                );
                // Its full stop at a stop sign, counted as the data defines it (see `lets_go`).
                let at_stop = matches!(on.get(&v.0), Some(Link::Lane(_)))
                    && run
                        .traffic
                        .next_path_of(&map, v.0, 100.0)
                        .is_some_and(|(q, d)| {
                            matches!(network.connectors[q as usize].control, Control::Stop)
                                && d <= stop_zone
                        });
                let n: &mut u32 = rested.entry(v.0).or_insert(0);
                *n = if at_stop && (f64::from(v.4) < REST || f64::from(*n) * DT >= standing) {
                    *n + 1
                } else {
                    0
                };
                let (dx, dz) = (v.1[0] - centre[0], v.1[1] - centre[1]);
                let d2 = dx * dx + dz * dz;
                if !there || v.4 >= queue as f32 || d2 >= 60.0 * 60.0 {
                    continue;
                }
                if let Some(what) = role(&run, &on, &v, centre, heading)
                    .filter(|&what| what != Role::Crossing || lets_go(&run, on[&v.0], v.0, &rested))
                {
                    queued.insert(v.0, (what, v.1));
                    if moving && d2 < 30.0 * 30.0 {
                        met.insert(v.0, what);
                    }
                }
            }
            if moving {
                x = ahead;
            }
        }
        if let Some(&out) = lines.last() {
            assert!(
                x >= out + 4.5,
                "{name}: the player's car has not gone through the junction ({x:.2} of {total:.2} m)"
            );
        }
        let tally = |roles: Vec<Role>| {
            roles.into_iter().fold(BTreeMap::new(), |mut n, what| {
                *n.entry(what).or_insert(0usize) += 1;
                n
            })
        };
        let meetings = tally(met.values().copied().collect());
        let queue_of = tally(queued.values().map(|q| q.0).collect());
        if !meetings.contains_key(&wanted) {
            failures.push(format!(
                "{name}: met none of the traffic it is about ({wanted:?}) while it was there; met {meetings:?}"
            ));
        }
        if !queue_of.contains_key(&wanted) {
            failures.push(format!(
                "{name}: no queue of the traffic it is about ({wanted:?}) when taken away; queued {queue_of:?}"
            ));
        }
        // Taken away: the traffic the case is about that queued for it moves on from where it last stood, and so does
        // everyone else then within 60 m slower than the queue speed.
        let place = at(x).0;
        let mut stood: BTreeMap<u64, Point> = queued.iter().map(|(&id, q)| (id, q.1)).collect();
        for v in run.traffic.vehicles(&map, &run.setup.config) {
            let (dx, dz) = (v.1[0] - place[0], v.1[1] - place[1]);
            if v.4 < queue as f32 && dx * dx + dz * dz < 60.0 * 60.0 {
                stood.entry(v.0).or_insert(v.1);
            }
        }
        let stood: Vec<(u64, Point)> = stood.into_iter().collect();
        these_move_on(&mut run, &mut checks, &stood, full, &name);
        eprintln!(
            "{name}: {:?} at {speed:.2} m/s, {left} m left, appeared after {:.1} s, waited {:.1} s at the junction's \
             line, {x:.1} of {total:.1} m, held {held} steps at a line and {blocked} behind a road user; about \
             {wanted:?}: met {meetings:?} while it moved, queued {queue_of:?}, {} moved on when taken away",
            course.iter().map(|c| c.0).collect::<Vec<_>>(),
            waited as f64 * DT,
            at_line as f64 * DT,
            stood.len()
        );
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The traffic and the fault engine judge an amber and a stop alike (review of slice 4, round 1, F6 and F8, settled
/// as their class with slice 3's round 5, F1): at seeded distances and speeds when an amber begins, a driver goes on
/// only where the fault engine's rule excuses it (and it is across before red at its speed); at seeded creeping
/// speeds at a stop sign, a stop is made only at rest by the fault engine's measurement.
#[test]
fn the_traffic_and_the_fault_engine_judge_amber_and_stops_alike() {
    let map = district();
    let network = map.network();
    let seed = 0x5EED_4501u64;
    let mut pick = Seeded(seed);
    let outer = lane_ending_at(&map, LIGHTS_OUTER);
    let c = path(&map, outer, Turn::Straight);
    let Control::Signal(group) = network.connectors[c as usize].control else {
        panic!()
    };
    let line = map
        .point_at(Link::Lane(outer), map.length(Link::Lane(outer)))
        .0;
    // Under both of the profile's amber rules (review of slice 4, round 2, F8).
    for rule in [
        crate::profile::AmberRule::StopIfAble,
        crate::profile::AmberRule::Proceed,
    ] {
        let mut profile = Profile::from_toml(PROFILE).unwrap();
        profile.amber = rule;
        let (mut went, mut stopped) = (0, 0);
        for case in 0..80 {
            let mut run = Run::with_profile(&map, 1, quiet(), profile.clone());
            // The tick before the amber begins.
            let begins = (1..20_000)
                .find(|&t| {
                    run.road.light(&map, &profile, group, t) == Light::Amber
                        && run.road.light(&map, &profile, group, t - 1) != Light::Amber
                })
                .unwrap();
            run.now = begins - 1;
            let d = 5.0 + pick.next() * 95.0;
            let v = 4.0 + pick.next() * 9.8;
            let needed = f64::from(crate::street::amber_needed_m(&profile, v as f32));
            let across = v * run.tmap.amber_s[group as usize];
            if (d - needed).abs() < 0.2 || (d - across).abs() < 0.2 {
                continue;
            }
            let front = [line[0], line[1] + d as f32];
            let at = map.locate_lane(front).unwrap();
            let Link::Lane(lane) = at.on else { panic!() };
            run.place(1, route_to(&map, lane, c), 0, f64::from(at.s), v);
            run.step(None);
            // The fault engine's rule, policy included: proceed always excuses; stop-if-able only within its need.
            let excused = crate::street::amber_excused(&profile, d as f32, v as f32);
            assert_eq!(
                excused,
                rule == crate::profile::AmberRule::Proceed || d < needed
            );
            let expected = excused && d <= across;
            assert_eq!(
                run.traffic.memory(1).1,
                Some((group, expected)),
                "seed {seed:#x}, {rule:?}, case {case}: the amber begins {d:.2} m before the line at {v:.2} m/s (the \
                 fault engine needs {needed:.2} m to stop)"
            );
            if expected {
                went += 1;
            } else {
                stopped += 1;
            }
        }
        assert!(
            went >= 10 && stopped >= 10,
            "seed {seed:#x}, {rule:?}: {went} went, {stopped} stopped"
        );
    }
    // Creeping at a stop sign: a stop counts only at rest by the fault engine's measurement.
    let stop = (0..network.connectors.len())
        .find(|&c| network.connectors[c].control == Control::Stop)
        .unwrap() as ConnectorId;
    let from = network.connectors[stop as usize].from;
    for creep in [0.0, 0.001, 0.004, 0.006, 0.02, 0.04] {
        let mut run = Run::new(&map, 1, quiet());
        run.place(
            1,
            vec![
                Link::Lane(from),
                Link::Connector(stop),
                Link::Lane(network.connectors[stop as usize].to),
            ],
            0,
            f64::from(map.length(Link::Lane(from))) - 2.5,
            creep,
        );
        for _ in 0..90 {
            run.traffic.set(1, creep, None);
            run.step(None);
        }
        let made = f64::from(run.traffic.memory(1).0) * DT >= run.setup.config.gaps.stop_standing_s;
        assert_eq!(made, creep < REST, "creeping at {creep} m/s");
    }
}

/// T-2322, traffic rule 5. The first arrival at entry 0 draws its kind with identity 0, counter 1.
/// The seeds put that draw at each cut-off and one draw either side of 75 %.
#[test]
fn arrivals_follow_the_vehicle_shares() {
    let map = district();
    let shipped = config();
    let mut equal = shipped.clone();
    equal.kinds[0].share = 1.0;
    equal.kinds[1].share = 1.0;
    let unit = 1.0 / (1_u64 << 53) as f64;
    for (seed, value, usual, even) in [
        (0x5B34_92E9_9243_5EE1, 0.50 - unit, "car", "car"),
        (0x4B40_37D3_02CE_07C4, 0.50, "car", "van"),
        (0x03CE_4B50_C0E8_97BA, 0.75 - unit, "car", "van"),
        (0x3F71_B2FA_9752_EF52, 0.75, "van", "van"),
        (0x74DE_C73C_BEA0_D189, 0.75 + unit, "van", "van"),
    ] {
        assert_eq!(draw(seed, 0, 1), value, "seed {seed:#x}");
        for (data, expected) in [(&shipped, usual), (&equal, even)] {
            let run = Run::new(&map, seed, data.clone());
            let arrival = schedule(&run.ctx(None), 0, 0, 0);
            assert_eq!(
                data.kinds[arrival.kind as usize].name, expected,
                "seed {seed:#x}, draw {value}, weights {} and {}",
                data.kinds[0].share, data.kinds[1].share
            );
        }
    }
}

/// Rule 2: the arrivals (who, where, when, which route, which vehicle and driver) are the same without the player,
/// with it standing in the main road, and with it blocking an entry for the first half of the run and then gone; the
/// blocked entry's vehicles came in order, none dropped. Two minutes here; the full six are the twin below.
#[test]
fn the_arrivals_do_not_depend_on_the_player() {
    arrivals_without_and_with_the_player(2);
}

/// The full length: six minutes, the entry blocked for three. Run by hand, from the repository's root: `nix develop
/// --command cargo test --manifest-path driving-simulator/Cargo.toml -p sim-core --lib -- --ignored --exact
/// traffic::tests::the_arrivals_do_not_depend_on_the_player_in_full --nocapture`.
#[test]
#[ignore]
fn the_arrivals_do_not_depend_on_the_player_in_full() {
    arrivals_without_and_with_the_player(6);
}

fn arrivals_without_and_with_the_player(minutes: u64) {
    let map = district();
    for seed in [0x5EED_4101u64, 0x5EED_4102, 0x5EED_4103] {
        let entries = TrafficMap::new(&map, &Profile::from_toml(PROFILE).unwrap(), &config())
            .unwrap()
            .entries;
        let entry = entries[(seed % entries.len() as u64) as usize].0;
        let (start, direction) = map.point_at(Link::Lane(entry), 6.0);
        let mut lists = Vec::new();
        for case in 0..3 {
            let mut run = Run::new(&map, seed, config());
            let mut arrived = Vec::new();
            let mut entered = Vec::new();
            for tick in 0..minutes * 3600 {
                let player = match case {
                    1 => Some(player_at(&map, [4.875, -300.0], [0.0, -1.0], [0.0, 0.0])),
                    2 if tick < minutes * 3600 / 2 => {
                        Some(player_at(&map, start, direction, [0.0, 0.0]))
                    }
                    _ => None,
                };
                let mut report = run.step(player);
                arrived.append(&mut report.arrived);
                entered.extend(report.entered.iter().map(|e| e.0));
            }
            for lane in arrived
                .iter()
                .map(|a| a.lane)
                .collect::<std::collections::BTreeSet<_>>()
            {
                let scheduled: Vec<u64> = arrived
                    .iter()
                    .filter(|a| a.lane == lane)
                    .map(|a| a.identity)
                    .collect();
                let came: Vec<u64> = entered
                    .iter()
                    .copied()
                    .filter(|id| scheduled.contains(id))
                    .collect();
                assert_eq!(
                    came,
                    scheduled[..came.len()],
                    "seed {seed:#x}, case {case}: entry lane {lane}"
                );
            }
            lists.push(
                arrived
                    .into_iter()
                    .map(|a| {
                        (
                            a.identity,
                            a.lane,
                            a.tick,
                            a.route.clone(),
                            a.kind,
                            a.colour,
                            a.character(),
                        )
                    })
                    .collect::<Vec<_>>(),
            );
        }
        // More than 20 in six minutes, in proportion for other lengths.
        assert!(
            lists[0].len() as u64 > 10 * minutes / 3,
            "seed {seed:#x}: {} arrivals",
            lists[0].len()
        );
        assert!(
            lists[0] == lists[1],
            "seed {seed:#x}: the player in the main road changed the arrivals"
        );
        assert!(
            lists[0] == lists[2],
            "seed {seed:#x}: the player blocking an entry changed the arrivals"
        );
    }
}

/// Rule 3 (review of slice 4, round 1, F12, settled as its class): the vehicles stored in seeded orders before every
/// step give the same state, byte for byte, the traffic's and the physics', with the physics stepped.
#[test]
fn the_order_of_storage_changes_no_byte_of_the_state() {
    let map = district();
    for seed in [0x5EED_4601u64, 0x5EED_4602] {
        let (mut a, mut b) = (
            Run::new(&map, seed, config()),
            Run::new(&map, seed, config()),
        );
        for tick in 0..3 * 3600u64 {
            b.traffic.shuffle_storage(seed ^ tick);
            a.step(None);
            b.step(None);
            if tick % 600 == 599 {
                assert!(
                    postcard::to_stdvec(&a.traffic).unwrap()
                        == postcard::to_stdvec(&b.traffic).unwrap(),
                    "seed {seed:#x}, tick {tick}: the traffic's bytes differ"
                );
                assert!(
                    postcard::to_stdvec(&a.physics).unwrap()
                        == postcard::to_stdvec(&b.physics).unwrap(),
                    "seed {seed:#x}, tick {tick}: the physics' bytes differ"
                );
            }
        }
        assert!(
            a.traffic.len() > 5,
            "seed {seed:#x}: {} vehicles",
            a.traffic.len()
        );
    }
}

/// Why a route breaks the rules of T-2229, if it does: each link follows the one before it, the route starts on the
/// arrival's lane, and it ends on a way out, a lane with nothing after it that is not the link to the training ground.
fn route_problem(map: &RoadMap, arrival: &Arrival) -> Option<String> {
    let network = map.network();
    let route = &arrival.route;
    if route.first() != Some(&Link::Lane(arrival.lane)) {
        return Some(format!("it does not start on its lane {}", arrival.lane));
    }
    for pair in route.windows(2) {
        let follows = match (pair[0], pair[1]) {
            (Link::Lane(a), next) => network.lanes[a as usize].next.contains(&next),
            (Link::Connector(c), Link::Lane(b)) => network.connectors[c as usize].to == b,
            (Link::Connector(_), Link::Connector(_)) => false,
        };
        if !follows {
            return Some(format!("{:?} does not follow {:?}", pair[1], pair[0]));
        }
    }
    match route.last() {
        Some(&Link::Lane(last))
            if network.lanes[last as usize].next.is_empty()
                && network.lanes[last as usize].kind != RoadKind::Access =>
        {
            None
        }
        other => Some(format!("it ends on {other:?}, not on a way out")),
    }
}

/// The turns a route takes, junction by junction.
fn turns_taken(map: &RoadMap, route: &[Link]) -> Vec<Turn> {
    route
        .iter()
        .filter_map(|link| match link {
            Link::Connector(c) => Some(map.network().connectors[*c as usize].turn),
            Link::Lane(_) => None,
        })
        .collect()
}

fn turn_index(turn: Turn) -> usize {
    match turn {
        Turn::Left => 0,
        Turn::Straight => 1,
        Turn::Right => 2,
    }
}

/// Left, straight and right as shares of the counts.
fn shares(counts: [usize; 3]) -> [f64; 3] {
    let n: usize = counts.iter().sum();
    counts.map(|count| count as f64 / n as f64)
}

/// The data's turning shares, left, straight and right, out of one.
fn turning_shares(turns: &Turns) -> [f64; 3] {
    let total = turns.left + turns.straight + turns.right;
    [
        turns.left / total,
        turns.straight / total,
        turns.right / total,
    ]
}

/// T-2229: an arriving vehicle takes the lane its route needs, so at the district's first two junctions the turns keep
/// the turning shares (before, lane 8's straight routes all ended in the protected left at junction 6, and lane 9's never
/// did), and every route is one chain from one of the entries to a way out.
#[test]
fn an_arrival_takes_the_lane_its_route_needs_and_its_turns_keep_the_shares() {
    let map = district();
    let seed = 0x5EED_2229;
    let run = Run::new(&map, seed, config());
    let ctx = run.ctx(None);
    let entries = run.tmap.entries.clone();
    assert_eq!(
        entries.len(),
        2,
        "the district's entries are the main road's two northbound lanes: {entries:?}"
    );
    let (mut first, mut second) = ([0usize; 3], [0usize; 3]);
    for e in 0..entries.len() {
        for k in 0..2000 {
            let arrival = schedule(&ctx, e as u32, k, 0);
            if let Some(problem) = route_problem(&map, &arrival) {
                panic!(
                    "seed {seed:#x}, arrival {e}/{k}: {problem}: {:?}",
                    arrival.route
                );
            }
            assert!(
                entries.iter().any(|&(lane, _)| lane == arrival.lane),
                "seed {seed:#x}, arrival {e}/{k} enters on lane {}",
                arrival.lane
            );
            let taken = turns_taken(&map, &arrival.route);
            first[turn_index(taken[0])] += 1;
            if taken[0] == Turn::Straight {
                second[turn_index(taken[1])] += 1;
            }
        }
    }
    let want = turning_shares(&run.setup.config.turns);
    for (which, counts) in [
        ("the first junction", first),
        ("the second, after straight on at the first", second),
    ] {
        let got = shares(counts);
        for i in 0..3 {
            assert!(
                (got[i] - want[i]).abs() <= 0.03,
                "seed {seed:#x}: at {which} the turns are {got:.3?} (left, straight, right) of {} routes, the shares {want:.3?}",
                counts.iter().sum::<usize>()
            );
        }
    }
}

/// The point halfway along a centre line, and the line's direction there.
fn halfway(line: &[Point]) -> (Point, Point) {
    let length = |a: Point, b: Point| ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
    let mut left = line
        .windows(2)
        .map(|pair| length(pair[0], pair[1]))
        .sum::<f32>()
        / 2.0;
    for pair in line.windows(2) {
        let piece = length(pair[0], pair[1]);
        if left <= piece {
            let t = left / piece;
            let at = [
                pair[0][0] + t * (pair[1][0] - pair[0][0]),
                pair[0][1] + t * (pair[1][1] - pair[0][1]),
            ];
            return (
                at,
                [
                    (pair[1][0] - pair[0][0]) / piece,
                    (pair[1][1] - pair[0][1]) / piece,
                ],
            );
        }
        left -= piece;
    }
    unreachable!("a centre line has a length")
}

/// Cut just the lane a turn leads into. Separate it with medians first so the cutter
/// leaves its neighbours whole, then put the original neighbours beside the second half.
fn with_one_lane_cut(network: &road_network::Network, lane: LaneId) -> RoadMap {
    use road_network::Beyond;

    let (at, along) = halfway(&network.lanes[lane as usize].centre);
    let across = [-along[1], along[0]];
    let cut = [
        [at[0] - across[0], at[1] - across[1]],
        [at[0] + across[0], at[1] + across[1]],
    ];
    let mut isolated = network.clone();
    let mut links = Vec::new();
    for (id, data) in isolated.lanes.iter_mut().enumerate() {
        for (left, side) in [(true, &mut data.left), (false, &mut data.right)] {
            if let Beyond::Lane {
                lane: other,
                same_direction,
            } = side.beyond
                && (id == lane as usize || other == lane)
            {
                links.push((id as LaneId, left, other, same_direction));
                side.beyond = Beyond::Median;
            }
        }
    }
    let mut cut_network = cut_across(&isolated, &[cut]);
    assert_eq!(
        cut_network.lanes.len(),
        network.lanes.len() + 1,
        "the cut makes one more piece"
    );
    let after = |id| {
        if id == lane {
            network.lanes.len() as LaneId
        } else {
            id
        }
    };
    for (id, left, other, same_direction) in links {
        let data = &mut cut_network.lanes[after(id) as usize];
        let side = if left {
            &mut data.left
        } else {
            &mut data.right
        };
        side.beyond = Beyond::Lane {
            lane: after(other),
            same_direction,
        };
    }
    RoadMap::new(cut_network).unwrap()
}

/// T-2229, rule 13 of the system model: the arrivals' lanes and routes do not depend on how the lanes are cut. With the
/// district cut across the road at seeded places, and with the lane that the first entry's straight path reaches cut
/// while the lane beside it is not, every arrival takes the same lane and the same junction paths.
#[test]
fn the_arrivals_routes_do_not_depend_on_how_the_lanes_are_cut() {
    let plain = district();
    let network = plain.network();
    let first_entry = Run::new(&plain, 1, config()).tmap.entries[0].0;
    let straight_target = network.lanes[first_entry as usize]
        .next
        .iter()
        .find_map(|link| match link {
            Link::Connector(c) if network.connectors[*c as usize].turn == Turn::Straight => {
                Some(network.connectors[*c as usize].to)
            }
            _ => None,
        })
        .expect("the first entry has a straight path");
    let mut cut_maps = vec![(
        "one lane cut, the lane beside it not",
        with_one_lane_cut(network, straight_target),
    )];
    for seed in [0x5EED_4301u64, 0x5EED_4302] {
        let cut = RoadMap::new(densify(
            &cut_across(network, &seeded_cuts(network, seed, 40)),
            1.0,
        ))
        .unwrap();
        cut_maps.push(("cut across the road at seeded places", cut));
    }
    let paths = |route: &[Link]| -> Vec<ConnectorId> {
        route
            .iter()
            .filter_map(|link| match link {
                Link::Connector(c) => Some(*c),
                Link::Lane(_) => None,
            })
            .collect()
    };
    for seed in [1u64, 0x5EED_2229] {
        let a = Run::new(&plain, seed, config());
        for (what, cut) in &cut_maps {
            let b = Run::new(cut, seed, config());
            assert_eq!(
                a.tmap.entries, b.tmap.entries,
                "seed {seed:#x}, {what}: the entries differ"
            );
            for e in 0..a.tmap.entries.len() {
                for k in 0..1000 {
                    let (x, y) = (
                        schedule(&a.ctx(None), e as u32, k, 0),
                        schedule(&b.ctx(None), e as u32, k, 0),
                    );
                    assert_eq!(
                        (x.lane, paths(&x.route)),
                        (y.lane, paths(&y.route)),
                        "seed {seed:#x}, {what}: arrival {e}/{k} takes another lane or other junction paths"
                    );
                }
            }
        }
    }
}

/// The network with one more path, in the junction where lane `from` ends: from it into lane `to`, of the turn `turn`,
/// controlled as the lane's first path is. It is added to both lanes' links and to the junction's paths; the network's
/// check asks a conflict's form, not that the list is complete, and no vehicle drives on it in these tests.
fn with_extra_path(
    network: &road_network::Network,
    from: LaneId,
    to: LaneId,
    turn: Turn,
) -> RoadMap {
    let mut network = network.clone();
    let like = network.lanes[from as usize]
        .next
        .iter()
        .find_map(|link| match link {
            Link::Connector(c) => Some(*c),
            Link::Lane(_) => None,
        })
        .expect("the lane ends at a junction");
    let mut path = network.connectors[like as usize].clone();
    path.from = from;
    path.to = to;
    path.turn = turn;
    path.centre = vec![
        *network.lanes[from as usize].centre.last().unwrap(),
        network.lanes[to as usize].centre[0],
    ];
    let id = network.connectors.len() as ConnectorId;
    let junction = path.junction;
    network.connectors.push(path);
    network.lanes[from as usize].next.push(Link::Connector(id));
    network.lanes[to as usize]
        .previous
        .push(Link::Connector(id));
    network.junctions[junction as usize].connectors.push(id);
    RoadMap::new(network).unwrap()
}

/// T-2229: where a lane has two paths of one turn, and two paths of the chosen turn lead into one lane, the turn is still
/// drawn once by its share and every route is one chain to a way out; where the candidates' runs end at different
/// places, a drawn candidate's place is kept, a third of the time for one candidate of three.
#[test]
fn routes_keep_the_shares_where_paths_share_a_turn_or_a_lane() {
    let plain = district();
    let network = plain.network();
    let entries: Vec<LaneId> = Run::new(&plain, 1, config())
        .tmap
        .entries
        .iter()
        .map(|&(lane, _)| lane)
        .collect();
    let target = |lane: LaneId, turn: Turn| {
        network.lanes[lane as usize]
            .next
            .iter()
            .find_map(|link| match link {
                Link::Connector(c) if network.connectors[*c as usize].turn == turn => {
                    Some(network.connectors[*c as usize].to)
                }
                _ => None,
            })
    };
    let inner = *entries
        .iter()
        .find(|&&lane| target(lane, Turn::Left).is_some())
        .expect("an entry turns left");
    let outer = *entries
        .iter()
        .find(|&&lane| lane != inner)
        .expect("two entries");
    let beside = target(outer, Turn::Straight).expect("the other entry goes straight on");
    let left = target(inner, Turn::Left).unwrap();
    let cases = [
        (
            "a second straight path, into the lane beside",
            with_extra_path(network, inner, beside, Turn::Straight),
            None,
        ),
        (
            "a straight path into the lane its left turn reaches",
            with_extra_path(network, inner, left, Turn::Straight),
            Some(left),
        ),
    ];
    let seed = 0x5EED_2231;
    for (what, map, elsewhere) in &cases {
        let run = Run::new(map, seed, config());
        let ctx = run.ctx(None);
        let (mut first, mut straight, mut there) = ([0usize; 3], 0usize, 0usize);
        for e in 0..run.tmap.entries.len() {
            for k in 0..2000 {
                let arrival = schedule(&ctx, e as u32, k, 0);
                if let Some(problem) = route_problem(map, &arrival) {
                    panic!(
                        "seed {seed:#x}, {what}, arrival {e}/{k}: {problem}: {:?}",
                        arrival.route
                    );
                }
                let taken = turns_taken(map, &arrival.route);
                first[turn_index(taken[0])] += 1;
                if taken[0] == Turn::Straight {
                    straight += 1;
                    let after = arrival
                        .route
                        .iter()
                        .position(|link| matches!(link, Link::Connector(_)))
                        .unwrap()
                        + 1;
                    if elsewhere.is_some_and(|lane| arrival.route[after] == Link::Lane(lane)) {
                        there += 1;
                    }
                }
            }
        }
        let (got, want) = (shares(first), turning_shares(&run.setup.config.turns));
        for i in 0..3 {
            assert!(
                (got[i] - want[i]).abs() <= 0.03,
                "seed {seed:#x}, {what}: the first junction's turns are {got:.3?}, the shares {want:.3?}"
            );
        }
        if elsewhere.is_some() {
            let part = there as f64 / straight as f64;
            assert!(
                (part - 1.0 / 3.0).abs() <= 0.04,
                "seed {seed:#x}, {what}: {part:.3} of the {straight} straight routes go that way, not a third"
            );
        }
    }
}

/// T-2229 beyond the district: on a generated grid whose main streets have two lanes each way, every arrival takes one
/// of its entry's candidates, the lane its route starts on, and its route is one chain to a way out.
#[test]
fn on_a_grid_with_two_lanes_each_way_every_arrival_takes_a_candidate_and_reaches_a_way_out() {
    let map =
        RoadMap::new(district_gen::generate_from_toml(&measured_grid_with(6, 2)).unwrap()).unwrap();
    for seed in [0x5EED_2232u64, 0x5EED_2233, 0x5EED_2234] {
        let run = Run::new(&map, seed, config());
        let ctx = run.ctx(None);
        let (mut grouped, mut beside) = (0usize, 0usize);
        for (e, &(lane, _)) in run.tmap.entries.iter().enumerate() {
            let candidates = &run.tmap.candidates[run.tmap.entry_candidates[e] as usize];
            grouped += usize::from(candidates.len() > 1);
            for k in 0..300 {
                let arrival = schedule(&ctx, e as u32, k, 0);
                if let Some(problem) = route_problem(&map, &arrival) {
                    panic!(
                        "seed {seed:#x}, arrival {e}/{k}: {problem}: {:?}",
                        arrival.route
                    );
                }
                assert!(
                    candidates.contains(&arrival.lane),
                    "seed {seed:#x}, arrival {e}/{k} enters on lane {}, not one of {candidates:?}",
                    arrival.lane
                );
                beside += usize::from(arrival.lane != lane);
            }
        }
        assert!(
            grouped >= 4 && beside > 0,
            "seed {seed:#x}: {grouped} entries have an entry beside them, and {beside} arrivals took it"
        );
    }
}

/// T-2229: a waiting line that holds arrivals of both entries survives a snapshot. A player's car stands in the outer
/// entry lane 20 m after its start, so the arrivals that need that lane wait; the traffic and the physics round trip
/// through postcard, the state check passes, and both runs go on for ten minutes to the same bytes.
#[test]
fn a_waiting_line_with_both_entries_arrivals_survives_a_snapshot() {
    let map = district();
    let network = map.network();
    let seed = 0x5EED_2235;
    let mut run = Run::new(&map, seed, config());
    let outer = run
        .tmap
        .entries
        .iter()
        .map(|&(lane, _)| lane)
        .find(|&lane| {
            network.lanes[lane as usize].next.iter().any(|link| {
                matches!(link, Link::Connector(c) if network.connectors[*c as usize].turn == Turn::Right)
            })
        })
        .expect("an entry turns right");
    let (at, along) = map.point_at(Link::Lane(outer), 20.0);
    let player = player_at(&map, at, along, [0.0, 0.0]);
    let mixed = |run: &Run| {
        run.traffic.entries.iter().any(|entry| {
            let first = entry.waiting.first().map(|arrival| arrival.identity >> 32);
            entry
                .waiting
                .iter()
                .any(|arrival| Some(arrival.identity >> 32) != first)
        })
    };
    while !mixed(&run) {
        run.step(Some(player));
        assert!(
            run.now < 20 * 3600,
            "seed {seed:#x}: no waiting line held arrivals of both entries in 20 minutes"
        );
    }
    let traffic: Traffic =
        postcard::from_bytes(&postcard::to_stdvec(&run.traffic).unwrap()).unwrap();
    let physics: PhysicsWorld =
        postcard::from_bytes(&postcard::to_stdvec(&run.physics).unwrap()).unwrap();
    traffic
        .check(&map, &run.tmap, &run.setup.config, &physics)
        .unwrap();
    let mut copy = Run::new(&map, seed, config());
    copy.traffic = traffic;
    copy.physics = physics;
    copy.now = run.now;
    for tick in 0..10 * 3600 {
        run.step(Some(player));
        copy.step(Some(player));
        if tick % 600 == 599 {
            assert!(
                postcard::to_stdvec(&run.traffic).unwrap()
                    == postcard::to_stdvec(&copy.traffic).unwrap(),
                "seed {seed:#x}, tick {}: the traffic's bytes differ",
                run.now
            );
            assert!(
                postcard::to_stdvec(&run.physics).unwrap()
                    == postcard::to_stdvec(&copy.physics).unwrap(),
                "seed {seed:#x}, tick {}: the physics' bytes differ",
                run.now
            );
        }
    }
}

/// T-2322, traffic rule 18. Read the lamps in the view with the front on the approach, path and exit.
#[test]
fn indicators_and_brake_lamps_follow_the_thresholds() {
    let seed = 0x5EED_2322;
    let map = line_after("stop", 60.0, false, None);
    let lane = into_first_junction(&map);
    let approach = f64::from(map.length(Link::Lane(lane)));
    for (turn, side) in [(Turn::Left, -1), (Turn::Right, 1), (Turn::Straight, 0)] {
        let route = route_to(&map, lane, path(&map, lane, turn));
        let end = f64::from(map.length(route[1]));
        let mut run = Run::new(&map, seed, quiet());
        run.place(1, route, 0, approach - 40.01, 5.0);
        for (step, s, indicator) in [
            (0, approach - 40.01, 0),
            (0, approach - 40.0, side),
            (0, approach - 39.99, side),
            (1, 0.0, side),
            (1, end / 2.0, side),
            (1, end, side),
            (2, 0.01, 0),
        ] {
            for (speed, acceleration, braking) in [
                (5.0, -0.49, false),
                (5.0, -0.50, false),
                (5.0, -0.51, true),
                (0.0, 0.0, true),
            ] {
                let car = &mut run.traffic.cars[0];
                car.step = step;
                car.s = s;
                car.v = speed;
                car.a = acceleration;
                let view = run
                    .traffic
                    .view(&map, &run.setup.config, [0.0; 2], VIEW_RADIUS_M);
                assert_eq!(
                    (view[0].indicator, view[0].braking),
                    (indicator, braking),
                    "seed {seed:#x}, {turn:?}, link {step} at {s} m, {speed} m/s, {acceleration} m/s²"
                );
            }
        }
    }
}

/// Rule 6 (review of slice 4, round 1, F13): every parked vehicle has its kind's declared size and fits its bay with
/// the data's margin, for each kind on its own; a kind that fits no bay parks nowhere.
#[test]
fn parked_vehicles_have_their_declared_sizes_and_fit_their_bays() {
    let map = district();
    let network = map.network();
    for kind in config().kinds {
        let mut data = quiet();
        data.kinds = vec![kind.clone()];
        data.parking.share = 1.0;
        let run = Run::new(&map, 1, data.clone());
        let parked = run.traffic.parked_footprints(&data);
        assert_eq!(
            parked.len(),
            network.bays.len(),
            "{}: not every bay holds one",
            kind.name
        );
        for (_, footprint) in parked {
            let c = footprint.corners;
            let side = |a: Point, b: Point| ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
            assert!(
                (side(c[1], c[2]) - kind.length_m as f32).abs() < 1e-3,
                "{}",
                kind.name
            );
            assert!(
                (side(c[0], c[1]) - kind.width_m as f32).abs() < 1e-3,
                "{}",
                kind.name
            );
        }
    }
    let mut data = quiet();
    data.kinds.truncate(1);
    data.kinds[0].length_m = 7.0;
    data.parking.share = 1.0;
    let run = Run::new(&map, 1, data.clone());
    assert!(
        run.traffic.parked_footprints(&data).is_empty(),
        "a 7 m vehicle parked in a 6 m bay"
    );
}

/// The reviewer's cases of review 1 of slice 4, one per finding, kept as named regression cases.
mod round1 {
    use super::*;

    /// F1: a vehicle whose front is 4 m beyond a junction, its rear still on the junction path, occupies that path and
    /// leaves no room after the junction, also with the lane after the junction cut 1 m after its start.
    #[test]
    fn f1_a_cut_after_the_junction_changes_neither_occupancy_nor_room_to_leave() {
        let plain = district();
        let c = path(
            &plain,
            lane_ending_at(&plain, STOP_JUNCTION_OUTER),
            Turn::Straight,
        );
        let after = plain.network().connectors[c as usize].to;
        let cut = RoadMap::new(cut_across(plain.network(), &[across(&plain, after, 1.0)])).unwrap();
        // The opposite left turn conflicts with the straight path.
        let q = plain
            .network()
            .connectors
            .iter()
            .enumerate()
            .find(|(i, p)| {
                p.turn == Turn::Left
                    && p.control == Control::Priority
                    && plain.network().junctions[p.junction as usize]
                        .conflicts
                        .contains(&[c.min(*i as u32), c.max(*i as u32)])
            })
            .map(|(i, _)| i as ConnectorId)
            .unwrap();
        for map in [&plain, &cut] {
            let network = map.network();
            // X: front 4 m beyond the junction, standing.
            let mut x_route = vec![Link::Connector(c)];
            let mut at = network.connectors[c as usize].to;
            x_route.push(Link::Lane(at));
            let mut s = 4.0;
            while f64::from(map.length(Link::Lane(at))) < s {
                s -= f64::from(map.length(Link::Lane(at)));
                at = plain_next(map, at).unwrap();
                x_route.push(Link::Lane(at));
            }
            let x_step = x_route.len() - 1;
            let lanes = network.lanes.len();
            // Y alone with X: the opposite left turn, standing 1 m before its line, sees the path occupied.
            let mut run = Run::new(map, 1, quiet());
            run.place(1, x_route.clone(), x_step, s, 0.0);
            let y_from = network.connectors[q as usize].from;
            let y_route = vec![
                Link::Lane(y_from),
                Link::Connector(q),
                Link::Lane(network.connectors[q as usize].to),
            ];
            run.place(
                2,
                y_route,
                0,
                f64::from(map.length(Link::Lane(y_from))) - 1.0,
                0.0,
            );
            let (_, y_room, _) = run.decide(None, 2);
            assert!(
                y_room.is_some_and(|r| r <= 1.0),
                "{lanes} lanes: the occupied path was not seen: {y_room:?}"
            );
            // Z alone with X: on the straight path's lane, 5 m before the junction at 5 m/s, sees no room after it.
            let mut run = Run::new(map, 1, quiet());
            run.place(1, x_route, x_step, s, 0.0);
            let z_from = network.connectors[c as usize].from;
            run.place(
                3,
                vec![
                    Link::Lane(z_from),
                    Link::Connector(c),
                    Link::Lane(network.connectors[c as usize].to),
                ],
                0,
                f64::from(map.length(Link::Lane(z_from))) - 5.0,
                5.0,
            );
            let (_, z_room, _) = run.decide(None, 3);
            assert!(
                z_room.is_some_and(|r| r <= 5.0),
                "{lanes} lanes: no room after the junction was not seen: {z_room:?}"
            );
        }
    }

    /// F1: the player's car coming on the road with priority keeps a minor road's driver waiting, also with the
    /// player's lane cut between it and the junction.
    #[test]
    fn f1_a_cut_before_the_junction_keeps_the_players_priority() {
        let plain = district();
        let outer = lane_ending_at(&plain, STOP_JUNCTION_OUTER);
        let c = path(&plain, outer, Turn::Straight);
        let length = plain.length(Link::Lane(outer));
        let cut = RoadMap::new(cut_across(
            plain.network(),
            &[across(&plain, outer, length - 5.0)],
        ))
        .unwrap();
        let network = plain.network();
        let q = (0..network.connectors.len() as u32)
            .find(|&q| {
                let p = &network.connectors[q as usize];
                p.control == Control::Stop
                    && network.junctions[p.junction as usize]
                        .conflicts
                        .contains(&[c.min(q), c.max(q)])
            })
            .unwrap();
        for map in [&plain, &cut] {
            let network = map.network();
            let mut run = Run::new(map, 1, quiet());
            let y_from = network.connectors[q as usize].from;
            run.place(
                2,
                vec![
                    Link::Lane(y_from),
                    Link::Connector(q),
                    Link::Lane(network.connectors[q as usize].to),
                ],
                0,
                f64::from(map.length(Link::Lane(y_from))) - 2.0,
                0.0,
            );
            run.traffic.set(2, 0.0, Some(600));
            // The player 20 m before the junction at 10 m/s.
            let (p, d) = plain.point_at(Link::Lane(outer), length - 20.0 - 2.25);
            let player = player_at(map, p, d, [d[0] * 10.0, d[1] * 10.0]);
            let (_, room, _) = run.decide(Some(player), 2);
            assert!(
                room.is_some_and(|r| r <= 2.0),
                "{} lanes: the player's priority was not seen: {room:?}",
                network.lanes.len()
            );
        }
    }

    /// F2: an arrival does not enter while the player's car stands just before the entry lane's start. Five minutes
    /// here; the full twenty are the twin below.
    #[test]
    fn f2_no_arrival_enters_onto_a_player_standing_before_the_entry() {
        no_arrival_enters_onto_the_player(5);
    }

    /// The full length, twenty minutes. Run by hand, from the repository's root: `nix develop --command cargo test
    /// --manifest-path driving-simulator/Cargo.toml -p sim-core --lib -- --ignored --exact
    /// traffic::tests::round1::f2_no_arrival_enters_onto_a_player_standing_before_the_entry_in_full --nocapture`.
    #[test]
    #[ignore]
    fn f2_no_arrival_enters_onto_a_player_standing_before_the_entry_in_full() {
        no_arrival_enters_onto_the_player(20);
    }

    fn no_arrival_enters_onto_the_player(minutes: u64) {
        let map = district();
        let mut run = Run::new(&map, 0x5EED_4201, config());
        let entry = run.tmap.entries[0].0;
        let (start, d) = map.point_at(Link::Lane(entry), 0.0);
        let player = standing([start[0] - d[0] * 2.5, start[1] - d[1] * 2.5], d);
        let mine = Footprint {
            corners: player.outline,
        };
        for _ in 0..minutes * 60 * 60 {
            run.step(Some(player));
            for v in run.traffic.vehicles(&map, &run.setup.config) {
                let theirs = Footprint::new(v.1, v.2, f64::from(v.3[0]), f64::from(v.3[1]));
                assert!(
                    !theirs.overlaps(&mine, 0.0),
                    "vehicle {:#x} entered onto the player",
                    v.0
                );
            }
        }
    }

    /// F3: a player standing at a red light does not hold up a driver on a conflicting green path.
    #[test]
    fn f3_a_player_waiting_at_red_does_not_hold_up_green_traffic() {
        let map = district();
        let network = map.network();
        let outer = lane_ending_at(&map, LIGHTS_OUTER);
        let c = path(&map, outer, Turn::Straight);
        let Control::Signal(g) = network.connectors[c as usize].control else {
            panic!()
        };
        let mut run = Run::new(&map, 1, quiet());
        let (q, h) = network.junctions[network.connectors[c as usize].junction as usize]
            .conflicts
            .iter()
            .filter_map(|&[a, b]| {
                let q = if a == c {
                    b
                } else if b == c {
                    a
                } else {
                    return None;
                };
                match network.connectors[q as usize].control {
                    Control::Signal(h) => Some((q, h)),
                    _ => None,
                }
            })
            .next()
            .unwrap();
        let tick = (1..10_000)
            .find(|&t| {
                run.road.light(&map, &run.profile, g, t) == Light::Red
                    && run.road.light(&map, &run.profile, h, t) == Light::Green
            })
            .unwrap();
        run.now = tick - 1;
        let w_from = network.connectors[q as usize].from;
        run.place(
            2,
            vec![
                Link::Lane(w_from),
                Link::Connector(q),
                Link::Lane(network.connectors[q as usize].to),
            ],
            0,
            f64::from(map.length(Link::Lane(w_from))) - 1.0,
            0.0,
        );
        let length = map.length(Link::Lane(outer));
        let (p, d) = map.point_at(Link::Lane(outer), length - 2.5);
        let (_, room, _) = run.decide(Some(player_at(&map, p, d, [0.0, 0.0])), 2);
        assert!(
            room.is_none_or(|r| r > 1.0),
            "the player at red held up green traffic: {room:?}"
        );
    }

    /// F4: a vehicle behind, on another path from the same lane, does not stop the vehicle ahead.
    #[test]
    fn f4_a_vehicle_behind_on_a_sibling_path_does_not_stop_the_one_ahead() {
        let map = district();
        let network = map.network();
        let lane = lane_ending_at(&map, LIGHTS_OUTER);
        let straight = path(&map, lane, Turn::Straight);
        let right = path(&map, lane, Turn::Right);
        assert!(map.length(Link::Connector(straight)) > 16.0);
        let mut run = Run::new(&map, 1, quiet());
        run.now = 100;
        run.place(
            1,
            vec![
                Link::Connector(straight),
                Link::Lane(network.connectors[straight as usize].to),
            ],
            0,
            15.0,
            5.0,
        );
        run.place(
            2,
            vec![
                Link::Connector(right),
                Link::Lane(network.connectors[right as usize].to),
            ],
            0,
            1.0,
            5.0,
        );
        let (_, room, _) = run.decide(None, 1);
        assert!(
            room.is_none_or(|r| r > 1.0),
            "the vehicle behind stopped the one ahead: {room:?}"
        );
    }

    /// F5: in a cycle of priority at the uncontrolled T-junction (each waits for the next), the first to have stopped
    /// goes after the standoff time, keeps that grant as it moves off, and enters its path without stopping again.
    #[test]
    fn f5_the_standoff_winner_keeps_its_grant_until_it_has_entered() {
        let map = district();
        let network = map.network();
        let profile = Profile::from_toml(PROFILE).unwrap();
        let table = GiveWay::new(&map, &profile);
        let junction = network
            .junctions
            .iter()
            .position(|j| {
                j.connectors.len() == 6
                    && j.connectors
                        .iter()
                        .all(|&c| network.connectors[c as usize].control == Control::Uncontrolled)
            })
            .unwrap();
        let paths = &network.junctions[junction].connectors;
        let yields = |a: ConnectorId, b: ConnectorId| {
            table
                .conflicts(a)
                .iter()
                .any(|&(q, who)| q == b && who == Yield::Me)
        };
        let from = |c: ConnectorId| network.connectors[c as usize].from;
        let cycle = paths
            .iter()
            .flat_map(|&a| {
                paths
                    .iter()
                    .flat_map(move |&b| paths.iter().map(move |&c| [a, b, c]))
            })
            .find(|&[a, b, c]| {
                from(a) != from(b)
                    && from(b) != from(c)
                    && from(a) != from(c)
                    && yields(a, b)
                    && yields(b, c)
                    && yields(c, a)
            })
            .expect("a cycle of priority at the T-junction");
        let mut run = Run::new(&map, 1, quiet());
        run.now = 1000;
        for (k, &c) in cycle.iter().enumerate() {
            let lane = from(c);
            let identity = k as u64 + 1;
            run.place(
                identity,
                vec![
                    Link::Lane(lane),
                    Link::Connector(c),
                    Link::Lane(network.connectors[c as usize].to),
                ],
                0,
                f64::from(map.length(Link::Lane(lane))) - 2.0,
                0.0,
            );
            // They stopped one after another, the first five seconds ago.
            run.traffic
                .set_waiting(identity, Some(1000 - 300 + k as u64));
        }
        let mut moved_off = false;
        for _ in 0..20 * 60 {
            run.step(None);
            let first = run.traffic.positions().into_iter().find(|p| p.0 == 1);
            match first {
                Some((_, Link::Lane(_), _, v, _, _)) => {
                    if moved_off {
                        assert!(v > REST, "the winner stopped again before its path");
                        assert!(
                            run.traffic.granted(1).is_some(),
                            "the winner lost its grant before its path"
                        );
                    }
                    moved_off |= v > REST;
                }
                _ => return,
            }
        }
        panic!("the first to have stopped never entered its path");
    }

    /// F6: the amber is decided when it begins: 46.5 m before the line at 50 km/h (stopping needs about 46 m by the
    /// profile's rule), the driver stops, and keeps that decision as it comes nearer.
    #[test]
    fn f6_an_amber_is_decided_when_it_begins() {
        let map = district();
        let outer = lane_ending_at(&map, LIGHTS_OUTER);
        let c = path(&map, outer, Turn::Straight);
        let line = map
            .point_at(Link::Lane(outer), map.length(Link::Lane(outer)))
            .0;
        let front = [line[0], line[1] + 46.5];
        let at = map.locate_lane(front).unwrap();
        let Link::Lane(lane) = at.on else { panic!() };
        let mut run = Run::new(&map, 1, quiet());
        run.now = 1499;
        run.place(1, route_to(&map, lane, c), 0, f64::from(at.s), 50.0 / 3.6);
        for _ in 0..40 {
            run.step(None);
        }
        let Control::Signal(g) = map.network().connectors[c as usize].control else {
            panic!()
        };
        assert_eq!(
            run.traffic.memory(1).1,
            Some((g, false)),
            "the driver did not keep the stop it could make"
        );
    }

    /// F7: a driver going on through an amber does not speed up beyond its desired speed.
    #[test]
    fn f7_an_amber_gone_through_does_not_force_acceleration() {
        let map = district();
        let outer = lane_ending_at(&map, LIGHTS_OUTER);
        let c = path(&map, outer, Turn::Straight);
        let mut run = Run::new(&map, 1, quiet());
        run.now = 1499;
        let length = f64::from(map.length(Link::Lane(outer)));
        run.place(1, route_to(&map, outer, c), 0, length - 10.0, 50.0 / 3.6);
        let (accel, _, amber) = run.decide(None, 1);
        assert!(amber.is_some_and(|(_, go)| go), "{amber:?}");
        assert!(
            accel <= 1e-6,
            "accelerated at {accel} m/s² at its desired speed"
        );
    }

    /// F8: creeping at 0.04 m/s within the stop zone is no stop.
    #[test]
    fn f8_a_creep_is_no_stop() {
        let map = district();
        let network = map.network();
        let c = (0..network.connectors.len())
            .find(|&c| network.connectors[c].control == Control::Stop)
            .unwrap() as ConnectorId;
        let from = network.connectors[c as usize].from;
        let mut run = Run::new(&map, 1, quiet());
        run.place(
            1,
            vec![
                Link::Lane(from),
                Link::Connector(c),
                Link::Lane(network.connectors[c as usize].to),
            ],
            0,
            f64::from(map.length(Link::Lane(from))) - 2.5,
            0.04,
        );
        for _ in 0..120 {
            run.traffic.set(1, 0.04, None);
            run.step(None);
        }
        assert_eq!(run.traffic.memory(1).0, 0, "a creep counted as standing");
    }

    /// F9: a driver waits before a pedestrian crossing while the player's car stands just beyond it.
    #[test]
    fn f9_a_player_beyond_a_crossing_keeps_the_crossing_clear() {
        let map = district();
        let mut run = Run::new(&map, 1, quiet());
        let (lane, (from, to)) = run
            .tmap
            .crossings
            .iter()
            .enumerate()
            .find_map(|(lane, spans)| spans.first().map(|span| (lane as LaneId, *span)))
            .unwrap();
        assert!(from > 15.0, "the crossing is {from} m along its lane");
        run.place(1, vec![Link::Lane(lane)], 0, from - 15.0, 5.0);
        let (p, d) = map.point_at(Link::Lane(lane), (to + 1.0 + 2.25) as f32);
        let (_, room, _) = run.decide(Some(player_at(&map, p, d, [0.0, 0.0])), 1);
        assert!(
            room.is_some_and(|r| r <= 15.0),
            "the driver would stop on the crossing: {room:?}"
        );
    }

    /// F11: a contact records the size of the player's velocity, also when it moves sideways.
    #[test]
    fn f11_a_contact_records_the_players_whole_speed() {
        let map = district();
        let mut data = quiet();
        data.parking.share = 1.0;
        let mut run = Run::new(&map, 1, data.clone());
        let (_, parked) = run.traffic.parked_footprints(&data)[0];
        let middle = parked.middle();
        let body = run.physics.insert(
            RigidBodyBuilder::dynamic()
                .translation(Vector::new(middle[0] + 1.5, 0.75, middle[1]))
                .linvel(Vector::new(3.0, 0.0, 0.0)),
            ColliderBuilder::cuboid(0.95, 0.7, 2.25),
        );
        let came_in = {
            let velocity = run.physics.bodies[body.0].linvel();
            [velocity.x, velocity.z]
        };
        run.physics.detect_collisions(&(), &());
        let contacts = run.traffic.contacts(&run.physics, body.0, came_in);
        assert_eq!(contacts.len(), 1, "{contacts:?}");
        assert!(
            (contacts[0].speeds_kmh[0] - 10.8).abs() < 0.01,
            "{contacts:?}"
        );
    }

    /// F12: the vehicles stored in another order give the same state, byte for byte.
    #[test]
    fn f12_storage_order_changes_no_byte_of_the_state() {
        let map = district();
        let (mut a, mut b) = (
            Run::new(&map, 0x5EED_4212, config()),
            Run::new(&map, 0x5EED_4212, config()),
        );
        for _ in 0..1800 {
            b.traffic.reverse_storage();
            a.step(None);
            b.step(None);
        }
        assert!(a.traffic.len() > 2);
        assert!(
            postcard::to_stdvec(&a.traffic).unwrap() == postcard::to_stdvec(&b.traffic).unwrap(),
            "the bytes differ"
        );
    }

    /// F13: a parked van has the van's size.
    #[test]
    fn f13_a_parked_van_has_the_vans_size() {
        let map = district();
        let mut config = quiet();
        config.kinds.retain(|kind| kind.name == "van");
        config.parking.share = 1.0;
        let run = Run::new(&map, 1, config.clone());
        let bay = &map.network().bays[0];
        let views = run.traffic.view(&map, &config, bay.area[0], 20.0);
        let parked = views.iter().find(|v| v.parked).unwrap();
        assert_eq!(parked.size, [2.0, 2.2, 5.4]);
    }

    /// F14: a vehicle wider than its lane is off its band.
    #[test]
    fn f14_a_vehicle_wider_than_its_lane_is_off_its_band() {
        let map = district();
        let mut config = quiet();
        config.kinds.truncate(1);
        config.kinds[0].width_m = 4.0;
        let mut run = Run::new(&map, 1, config);
        let lane = lane_ending_at(&map, LIGHTS_OUTER);
        run.place(1, vec![Link::Lane(lane)], 0, 10.0, 0.0);
        let report = run.step(None);
        assert!(
            Checks::new().after(&run, &report).is_err(),
            "a 4 m wide vehicle passed as within its 3.25 m lane"
        );
    }
}

/// The deciding tests of review 2 of slice 4, one per finding, kept as named regression cases.
mod round2 {
    use super::*;
    use crate::profile::AmberRule;

    /// The uncontrolled T-junction's cycle of priority: three paths from three lanes, each giving way to the next.
    pub(super) fn t_cycle(map: &RoadMap) -> [ConnectorId; 3] {
        let network = map.network();
        let profile = Profile::from_toml(PROFILE).unwrap();
        let table = GiveWay::new(map, &profile);
        let junction = network
            .junctions
            .iter()
            .position(|j| {
                j.connectors.len() == 6
                    && j.connectors
                        .iter()
                        .all(|&c| network.connectors[c as usize].control == Control::Uncontrolled)
            })
            .unwrap();
        let paths = network.junctions[junction].connectors.clone();
        let yields = |a: ConnectorId, b: ConnectorId| {
            table
                .conflicts(a)
                .iter()
                .any(|&(q, who)| q == b && who == Yield::Me)
        };
        let from = |c: ConnectorId| network.connectors[c as usize].from;
        paths
            .iter()
            .flat_map(|&a| {
                paths
                    .iter()
                    .flat_map(|&b| paths.iter().map(move |&c| [a, b, c]))
                    .collect::<Vec<_>>()
            })
            .find(|&[a, b, c]| {
                from(a) != from(b)
                    && from(b) != from(c)
                    && from(a) != from(c)
                    && yields(a, b)
                    && yields(b, c)
                    && yields(c, a)
            })
            .unwrap()
    }

    pub(super) fn place_at_line(run: &mut Run, identity: u64, c: ConnectorId, before: f64, v: f64) {
        let network = run.map.network();
        let lane = network.connectors[c as usize].from;
        let to = network.connectors[c as usize].to;
        let length = f64::from(run.map.length(Link::Lane(lane)));
        run.place(
            identity,
            vec![Link::Lane(lane), Link::Connector(c), Link::Lane(to)],
            0,
            length - before,
            v,
        );
    }

    /// F1: two drivers waiting at the T-junction on conflicting paths, the one giving way having waited longer, the
    /// third that held the other gone: never both on their paths at once.
    #[test]
    fn f1_a_standoff_grant_never_lets_two_conflicting_drivers_in_together() {
        let map = district();
        let [yielding, priority, _] = t_cycle(&map);
        let mut run = Run::new(&map, 1, quiet());
        run.now = 1000;
        place_at_line(&mut run, 1, yielding, 2.0, 0.0);
        place_at_line(&mut run, 2, priority, 2.0, 0.0);
        run.traffic.set_waiting(1, Some(700));
        run.traffic.set_waiting(2, Some(710));
        for _ in 0..30 * 60 {
            run.step(None);
            let on: Vec<Link> = run.traffic.positions().iter().map(|p| p.1).collect();
            assert!(
                !(on.contains(&Link::Connector(yielding))
                    && on.contains(&Link::Connector(priority))),
                "tick {}: both conflicting drivers are in the junction",
                run.now
            );
        }
    }

    fn crossing_lane(run: &Run) -> (LaneId, f64, f64) {
        run.tmap
            .crossings
            .iter()
            .enumerate()
            .find_map(|(lane, spans)| spans.first().map(|&(from, to)| (lane as LaneId, from, to)))
            .unwrap()
    }

    /// F2: a crossing cut in two inside it: a driver still waits before the crossing while the player's car stands
    /// just beyond it.
    #[test]
    fn f2_a_crossing_cut_inside_is_still_kept_clear() {
        let plain = district();
        let probe = Run::new(&plain, 1, quiet());
        let (lane, from, to) = crossing_lane(&probe);
        let cut = RoadMap::new(cut_across(
            plain.network(),
            &[across(&plain, lane, (to - 1.0) as f32)],
        ))
        .unwrap();
        let (p, d) = plain.point_at(Link::Lane(lane), (to + 6.0 + 2.25) as f32);
        for map in [&plain, &cut] {
            let mut run = Run::new(map, 1, quiet());
            let mut route = vec![Link::Lane(lane)];
            let mut at = lane;
            while let Some(next) = plain_next(map, at) {
                route.push(Link::Lane(next));
                at = next;
            }
            run.place(1, route, 0, from - 15.0, 5.0);
            for _ in 0..20 * 60 {
                run.step(Some(player_at(map, p, d, [0.0, 0.0])));
            }
            let front = run.traffic.vehicles(map, &run.setup.config)[0];
            let front = [front.1[0] + front.2[0] * 2.2, front.1[1] + front.2[1] * 2.2];
            let s = f64::from(plain.project(Link::Lane(lane), front).s);
            assert!(
                s <= from + 0.01,
                "{} lanes: the driver stopped with its front {s:.2} m along, on the crossing from {from:.2}",
                map.network().lanes.len()
            );
        }
    }

    /// F2: a stop approach cut 1 m before its line: the stop made before the cut is not lost after it.
    #[test]
    fn f2_a_stop_is_not_lost_where_its_lane_is_cut() {
        let plain = district();
        let network = plain.network();
        let c = (0..network.connectors.len())
            .find(|&c| network.connectors[c].control == Control::Stop)
            .unwrap() as ConnectorId;
        let lane = network.connectors[c as usize].from;
        let length = plain.length(Link::Lane(lane));
        let cut = RoadMap::new(cut_across(network, &[across(&plain, lane, length - 1.0)])).unwrap();
        let mut passed = Vec::new();
        for map in [&plain, &cut] {
            let n = map.network();
            let mut run = Run::new(map, 1, quiet());
            let mut route = vec![Link::Lane(lane)];
            let mut at = lane;
            while let Some(next) = plain_next(map, at) {
                route.push(Link::Lane(next));
                at = next;
            }
            route.push(Link::Connector(c));
            route.push(Link::Lane(n.connectors[c as usize].to));
            run.place(1, route, 0, f64::from(length) - 15.0, 0.0);
            let mut tick = None;
            for _ in 0..30 * 60 {
                run.step(None);
                if run
                    .traffic
                    .positions()
                    .iter()
                    .any(|p| p.1 == Link::Connector(c))
                {
                    tick = Some(run.now);
                    break;
                }
            }
            passed.push(tick);
        }
        assert_eq!(
            passed[0], passed[1],
            "the line was passed at another tick on the cut lane"
        );
    }

    /// F2: an entry cut 1 m after its start: an arrival does not enter while the player's car stands 2.5 m in.
    #[test]
    fn f2_an_entry_cut_short_still_sees_the_player_on_it() {
        let plain = district();
        let probe = Run::new(&plain, 0x5EED_4221, config());
        let entry = probe.tmap.entries[0].0;
        let cut = RoadMap::new(cut_across(plain.network(), &[across(&plain, entry, 1.0)])).unwrap();
        let (p, d) = plain.point_at(Link::Lane(entry), 2.5 + 2.25);
        let mut entered = Vec::new();
        for map in [&plain, &cut] {
            let mut run = Run::new(map, 0x5EED_4221, config());
            let mut list = Vec::new();
            for _ in 0..3 * 3600 {
                let report = run.step(Some(player_at(map, p, d, [0.0, 0.0])));
                list.extend(report.entered);
            }
            entered.push(list);
        }
        assert_eq!(
            entered[0], entered[1],
            "the cut entry let other arrivals in"
        );
    }

    /// F4: a driver with its front exactly on a red line does not move onto the junction path.
    #[test]
    fn f4_a_front_exactly_on_a_red_line_stays() {
        let map = district();
        let network = map.network();
        let outer = lane_ending_at(&map, LIGHTS_OUTER);
        let c = path(&map, outer, Turn::Straight);
        let Control::Signal(g) = network.connectors[c as usize].control else {
            panic!()
        };
        let mut run = Run::new(&map, 1, quiet());
        let red = (1..20_000)
            .find(|&t| run.road.light(&map, &run.profile, g, t) == Light::Red)
            .unwrap();
        run.now = red;
        let length = f64::from(map.length(Link::Lane(outer)));
        run.place(1, route_to(&map, outer, c), 0, length, 1.0);
        run.step(None);
        let on = run.traffic.positions()[0].1;
        assert_eq!(
            on,
            Link::Lane(outer),
            "the driver moved onto the junction path on red"
        );
    }

    /// F5: the player standing on the road with priority with its front 0.95 m before the line (its centre 3.2 m):
    /// a driver of the minor road who has stopped goes after the standoff time.
    #[test]
    fn f5_a_player_standing_at_its_line_is_passed_after_the_standoff_time() {
        let map = district();
        let network = map.network();
        let outer = lane_ending_at(&map, STOP_JUNCTION_OUTER);
        let straight = path(&map, outer, Turn::Straight);
        let q = (0..network.connectors.len() as u32)
            .find(|&q| {
                let p = &network.connectors[q as usize];
                p.control == Control::Stop
                    && p.turn == Turn::Straight
                    && network.junctions[p.junction as usize]
                        .conflicts
                        .contains(&[straight.min(q), straight.max(q)])
            })
            .unwrap();
        let mut run = Run::new(&map, 1, quiet());
        place_at_line(&mut run, 1, q, 2.0, 0.0);
        let (p, d) = map.point_at(Link::Lane(outer), map.length(Link::Lane(outer)) - 3.2);
        let player = player_at(&map, p, d, [0.0, 0.0]);
        for _ in 0..40 * 60 {
            run.step(Some(player));
            if run
                .traffic
                .positions()
                .iter()
                .any(|p| p.1 == Link::Connector(q))
            {
                return;
            }
        }
        panic!("the minor road's driver waited for ever for the standing player");
    }

    /// Two signalled junctions 20 m apart on street C: 3.5 m of lane between their boxes. At the first C is the major
    /// road, at the second the minor one, so the first can show green while the second shows red.
    const CLOSE: &str = "name = \"close\"\n\
        [[street]]\nname = \"A\"\nkind = \"side\"\nfrom = [0.0, 100.0]\nto = [0.0, -100.0]\nlanes = 1\nspeed_kmh = 30\n\
        [[street]]\nname = \"B\"\nkind = \"side\"\nfrom = [20.0, 100.0]\nto = [20.0, -100.0]\nlanes = 1\nspeed_kmh = 30\n\
        [[street]]\nname = \"C\"\nkind = \"main\"\nfrom = [-100.0, 0.0]\nto = [120.0, 0.0]\nlanes = 1\nspeed_kmh = 50\n\
        [[junction]]\nat = [0.0, 0.0]\ncontrol = \"signals\"\nminor = [\"A\"]\n\
        [[junction]]\nat = [20.0, 0.0]\ncontrol = \"signals\"\nminor = [\"C\"]\n";

    /// F6: a driver does not enter a junction whose way out is shorter than it and ends at a red line.
    #[test]
    fn f6_no_entering_a_junction_whose_short_way_out_ends_at_red() {
        let map = RoadMap::new(district_gen::generate_from_toml(CLOSE).unwrap()).unwrap();
        let network = map.network();
        // Eastbound on C: the lane into the first junction, its straight path, the short lane, the second path.
        let first = (0..network.lanes.len() as LaneId)
            .find(|&l| {
                let c = &network.lanes[l as usize].centre;
                let end = c[c.len() - 1];
                c[0][0] < end[0] && end[1].abs() < 3.0 && end[0] < 0.0 && end[0] > -10.0
            })
            .unwrap();
        let c1 = path(&map, first, Turn::Straight);
        let short = network.connectors[c1 as usize].to;
        assert!(
            map.length(Link::Lane(short)) < 5.0,
            "the lane between is {} m",
            map.length(Link::Lane(short))
        );
        let c2 = path(&map, short, Turn::Straight);
        let (Control::Signal(g1), Control::Signal(g2)) = (
            network.connectors[c1 as usize].control,
            network.connectors[c2 as usize].control,
        ) else {
            panic!()
        };
        let mut run = Run::new(&map, 1, quiet());
        let tick = (1..20_000)
            .find(|&t| {
                run.road.light(&map, &run.profile, g1, t) == Light::Green
                    && run.road.light(&map, &run.profile, g2, t) == Light::Red
            })
            .unwrap();
        run.now = tick;
        let route = vec![
            Link::Lane(first),
            Link::Connector(c1),
            Link::Lane(short),
            Link::Connector(c2),
            Link::Lane(network.connectors[c2 as usize].to),
        ];
        run.place(
            1,
            route,
            0,
            f64::from(map.length(Link::Lane(first))) - 10.0,
            5.0,
        );
        let (_, room, _) = run.decide(None, 1);
        assert!(
            room.is_some_and(|r| r <= 10.0),
            "the driver would enter the junction with no room after it: {room:?}"
        );
    }

    /// A signalled junction with a zebra crossing just before it: the crossing (4 m) ends 1.25 m before the line of
    /// the eastbound lane, less than a vehicle's length.
    const NEAR: &str = "name = \"near\"\n\
        [[street]]\nname = \"A\"\nkind = \"side\"\nfrom = [0.0, 100.0]\nto = [0.0, -100.0]\nlanes = 1\nspeed_kmh = 30\n\
        [[street]]\nname = \"C\"\nkind = \"main\"\nfrom = [-150.0, 0.0]\nto = [150.0, 0.0]\nlanes = 1\nspeed_kmh = 50\n\
        [[junction]]\nat = [0.0, 0.0]\ncontrol = \"signals\"\nminor = [\"A\"]\n\
        [[crossing]]\nat = [-11.5, 0.0]\n";

    /// F6, its crossing: a driver does not go over a crossing whose far side is closer to a red line than its length
    /// (it would stand on the crossing at the line); it waits before the crossing, and goes on the green.
    #[test]
    fn f6_no_stopping_on_a_crossing_just_before_a_red_line() {
        let map = RoadMap::new(district_gen::generate_from_toml(NEAR).unwrap()).unwrap();
        let network = map.network();
        // Eastbound on C: the lane into the junction.
        let first = (0..network.lanes.len() as LaneId)
            .find(|&l| {
                let c = &network.lanes[l as usize].centre;
                let end = c[c.len() - 1];
                c[0][0] < end[0] && end[1].abs() < 3.0 && end[0] < 0.0 && end[0] > -12.0
            })
            .unwrap();
        let c = path(&map, first, Turn::Straight);
        let Control::Signal(g) = network.connectors[c as usize].control else {
            panic!()
        };
        let mut run = Run::new(&map, 1, quiet());
        let (from, to) = run.tmap.crossings[first as usize][0];
        let length = f64::from(map.length(Link::Lane(first)));
        assert!(
            length - to < run.setup.config.kinds[0].length_m,
            "the crossing ends {:.2} m before the line",
            length - to
        );
        let start = {
            let red = |t: u64| run.road.light(&map, &run.profile, g, t) == Light::Red;
            (1..20_000)
                .find(|&t| (t..t + 10 * 60).step_by(30).all(red))
                .unwrap()
        };
        run.now = start;
        run.place(
            1,
            vec![
                Link::Lane(first),
                Link::Connector(c),
                Link::Lane(network.connectors[c as usize].to),
            ],
            0,
            from - 25.0,
            6.0,
        );
        while run.road.light(&map, &run.profile, g, run.now) == Light::Red {
            run.step(None);
        }
        let (_, on, s, v, _, _) = run.traffic.positions()[0];
        assert!(
            on == Link::Lane(first) && s <= from + 0.01 && v < REST,
            "on red the driver stood on {on:?} with its front {s:.2} m along at {v:.3} m/s; the crossing from {from:.2} \
             to {to:.2}, the line at {length:.2}"
        );
        let mut gone = false;
        for _ in 0..90 * 60 {
            run.step(None);
            if run
                .traffic
                .positions()
                .first()
                .is_none_or(|p| p.1 != Link::Lane(first))
            {
                gone = true;
                break;
            }
        }
        assert!(gone, "the driver never went on");
    }

    /// F8: with the profile's proceed-on-amber rule, a driver 28 m from the line at 10 m/s when the amber begins, across
    /// before red at its speed, goes on.
    #[test]
    fn f8_the_profiles_amber_rule_is_the_traffics() {
        let map = district();
        let outer = lane_ending_at(&map, LIGHTS_OUTER);
        let c = path(&map, outer, Turn::Straight);
        let Control::Signal(g) = map.network().connectors[c as usize].control else {
            panic!()
        };
        let mut profile = Profile::from_toml(PROFILE).unwrap();
        profile.amber = AmberRule::Proceed;
        let mut run = Run::with_profile(&map, 1, quiet(), profile.clone());
        let begins = (1..20_000)
            .find(|&t| {
                run.road.light(&map, &profile, g, t) == Light::Amber
                    && run.road.light(&map, &profile, g, t - 1) != Light::Amber
            })
            .unwrap();
        run.now = begins - 1;
        let line = map
            .point_at(Link::Lane(outer), map.length(Link::Lane(outer)))
            .0;
        let at = map.locate_lane([line[0], line[1] + 28.0]).unwrap();
        let Link::Lane(lane) = at.on else { panic!() };
        run.place(1, route_to(&map, lane, c), 0, f64::from(at.s), 10.0);
        run.step(None);
        assert_eq!(run.traffic.memory(1).1, Some((g, true)));
    }

    /// F9: the oracle sees a driver stuck at a clear junction even with a follower queued behind it.
    #[test]
    fn f9_the_oracle_sees_a_stall_with_a_queue_behind_it() {
        let map = district();
        let [c, _, _] = t_cycle(&map);
        let mut run = Run::new(&map, 1, quiet());
        run.now = 1000;
        place_at_line(&mut run, 1, c, 2.0, 0.0);
        place_at_line(&mut run, 2, c, 2.0 + 4.4 + 10.0, 0.0);
        run.traffic.set_waiting(1, Some(1000));
        let mut checks = Checks::new();
        let report = StepReport::default();
        let mut failed = false;
        for _ in 0..12 * 60 {
            run.now += 1;
            failed |= checks.after(&run, &report).is_err();
        }
        assert!(
            failed,
            "a driver stuck 12 s at a clear junction passed the oracle"
        );
    }

    /// F10: a collider turned a quarter turn about its centre disagrees with its vehicle.
    #[test]
    fn f10_a_collider_turned_about_its_centre_disagrees_with_its_vehicle() {
        let map = district();
        let mut run = Run::new(&map, 1, quiet());
        let lane = lane_ending_at(&map, LIGHTS_OUTER);
        run.place(1, vec![Link::Lane(lane)], 0, 20.0, 0.0);
        let report = run.step(None);
        assert!(Checks::new().after(&run, &report).is_ok());
        let body = run.traffic.body_of(1);
        let pose = *run.physics.bodies[body].position();
        let turned = Pose::from_parts(
            pose.translation,
            Rotation::from_xyzw(
                0.0,
                std::f32::consts::FRAC_1_SQRT_2,
                0.0,
                std::f32::consts::FRAC_1_SQRT_2,
            ) * pose.rotation,
        );
        run.physics.bodies[body].set_position(turned, true);
        assert!(
            Checks::new().after(&run, &report).is_err(),
            "a collider a quarter turn off passed"
        );
    }

    /// F11: at its desired speed, however low, a free driver does not accelerate.
    #[test]
    fn f11_no_floor_under_the_desired_speed() {
        let driver = Driver {
            speed_factor: 1.0,
            time_gap: 1.5,
            min_gap: 2.0,
            accel: 1.8,
            decel: 2.0,
        };
        let accel = idm(&driver, 0.1, 0.1, None);
        assert!(
            accel.abs() < 1e-9,
            "accelerated at {accel} m/s² at its desired speed of 0.1 m/s"
        );
    }
}

/// T-2249, the check of the check: the long runs' stand on a junction path (`STAND_ON_PATH_TICKS`). On the district,
/// nothing stepped, as `round2::f9` runs: X stands with its front 1 m past the end of the straight path from
/// `STOP_JUNCTION_OUTER`, 3.4 m of its tail on the path, and Y stands 2 m ahead of it. With the check on, X standing and
/// waiting at no line is caught the tick after it has stood 180 ticks (3 s), the failure naming X, the path and Y with
/// its distance and speed, or nobody once Y is gone. It is not caught while X waits at its line or moves above the rest
/// speed, nor until 180 ticks after it stood again, nor with the check off. Every scene stays under 10 s, so the
/// clear-junction check stays quiet.
#[test]
fn the_long_runs_catch_a_vehicle_standing_on_a_junction_path_and_name_what_holds_it() {
    const X: u64 = 0x2249_D001;
    const Y: u64 = 0x2249_D002;
    let map = district();
    let c = path(
        &map,
        lane_ending_at(&map, STOP_JUNCTION_OUTER),
        Turn::Straight,
    );
    let length = f64::from(map.length(Link::Connector(c)));
    let car = quiet().kinds[0].length_m;
    let after = Link::Lane(map.network().connectors[c as usize].to);
    let start = 1000;
    // One scene: X placed, and Y with `y`, both standing; the stand check on with `on`; then `ticks` ticks, each running
    // `each` (which may change X) and the checks. The first failure, with the tick counted from the first check.
    let play = |y: bool, on: bool, ticks: u64, each: &dyn Fn(&mut Run, u64)| {
        let mut run = Run::new(&map, 1, quiet());
        run.now = start;
        let (route, step, s) = around(&map, c, length + 1.0, car).unwrap();
        run.place(X, route, step, s, 0.0);
        if y {
            let (route, step, s) = around(&map, c, length + 1.0 + 2.0 + car, car).unwrap();
            run.place(Y, route, step, s, 0.0);
        }
        // The scene: X's front 1 m along the lane after the path, so its rear is 3.4 m back on the path; Y's rear 2 m
        // ahead of X's front on that lane; both at rest, waiting at no line.
        let at = |id: u64| *run.traffic.positions().iter().find(|p| p.0 == id).unwrap();
        let (_, on_x, s_x, v_x, waiting_x, _) = at(X);
        assert!(
            on_x == after
                && (s_x - 1.0).abs() < 1e-9
                && car - s_x > 3.4 - 1e-9
                && car - s_x < length
                && v_x == 0.0
                && waiting_x.is_none(),
            "X on {on_x:?} at {s_x} at {v_x} m/s, waiting {waiting_x:?}; the path {c} is {length} m"
        );
        if y {
            let (_, on_y, s_y, v_y, waiting_y, _) = at(Y);
            assert!(
                on_y == after
                    && (s_y - car - 3.0).abs() < 1e-9
                    && v_y == 0.0
                    && waiting_y.is_none(),
                "Y on {on_y:?} at {s_y} at {v_y} m/s, waiting {waiting_y:?}"
            );
        }
        let mut checks = Checks::new();
        if on {
            checks.stand_on_path = Some(STAND_ON_PATH_TICKS);
        }
        let report = StepReport::default();
        for n in 1..=ticks {
            each(&mut run, n);
            run.now += 1;
            if let Err(e) = checks.after(&run, &report) {
                return Some((n, e));
            }
        }
        None
    };
    // The first check sees X standing at tick `start + 1`; 180 ticks later it still passes, and the next one fails.
    let first = STAND_ON_PATH_TICKS + 2;
    let caught = |since: u64, at: u64| {
        format!(
            "tick {}: vehicle {X:#x} has stood on junction path {c} since tick {}, waiting at no line; ahead of it: ",
            start + at,
            start + since
        )
    };
    let mut failures = Vec::new();
    let mut expect = |scene: &str, got: Option<(u64, String)>, want: Option<(u64, String)>| {
        let fine = match (&got, &want) {
            (None, None) => true,
            (Some((n, e)), Some((m, text))) => n == m && e.starts_with(text.as_str()),
            _ => false,
        };
        if !fine {
            failures.push(format!("{scene}: the checks said {got:?}, not {want:?}"));
        }
    };
    expect(
        "standing, Y ahead",
        play(true, true, 300, &|_, _| {}),
        Some((
            first,
            caught(1, first)
                + &format!("vehicle {Y:#x} on {after:?}, its rear 2.00 m ahead, at 0.00 m/s"),
        )),
    );
    expect(
        "standing, nobody ahead",
        play(false, true, 300, &|_, _| {}),
        Some((first, caught(1, first) + "nobody within 60 m")),
    );
    expect(
        "waiting at its line",
        play(true, true, 300, &|run, n| {
            if n == 1 {
                run.traffic.set_waiting(X, Some(start));
            }
        }),
        None,
    );
    expect(
        "moving at 0.01 m/s",
        play(true, true, 300, &|run, n| {
            if n == 1 {
                run.traffic.set(X, 0.01, None);
            }
        }),
        None,
    );
    // Standing 150 ticks (2.5 s), moving at the 151st check, standing again from the 152nd: caught 180 ticks after that.
    expect(
        "standing 2.5 s, moving a tick, standing again",
        play(true, true, 400, &|run, n| match n {
            151 => run.traffic.set(X, 0.01, None),
            152 => run.traffic.set(X, 0.0, None),
            _ => {}
        }),
        Some((152 + first - 1, caught(152, 152 + first - 1))),
    );
    expect("the check off", play(true, false, 300, &|_, _| {}), None);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Junction exclusion (review of slice 4, round 2, F1, settled as its class): at the district's junctions without
/// lights, two to four drivers placed at seeded distances and speeds before seeded paths, some having waited at their
/// lines for seeded times (standoffs among them): never two road users on conflicting paths at once, and everyone has
/// entered its path within a minute.
#[test]
fn never_two_road_users_on_conflicting_paths_at_once() {
    let map = district();
    let network = map.network();
    let seed = 0x5EED_4801u64;
    let mut pick = Seeded(seed);
    let unsignalled: Vec<usize> = (0..network.junctions.len())
        .filter(|&j| {
            let paths = &network.junctions[j].connectors;
            paths.len() >= 4
                && paths
                    .iter()
                    .all(|&c| !matches!(network.connectors[c as usize].control, Control::Signal(_)))
        })
        .collect();
    assert!(unsignalled.len() >= 3);
    let mut standoffs = 0;
    for case in 0..60u64 {
        let j = unsignalled[pick.below(unsignalled.len())];
        let junction = &network.junctions[j];
        let mut run = Run::new(&map, 1, quiet());
        run.now = 2000;
        // Paths from different lanes.
        let mut chosen: Vec<ConnectorId> = Vec::new();
        for _ in 0..2 + pick.below(3) {
            let c = junction.connectors[pick.below(junction.connectors.len())];
            let from = network.connectors[c as usize].from;
            if chosen
                .iter()
                .all(|&o| network.connectors[o as usize].from != from)
            {
                chosen.push(c);
            }
        }
        if chosen.len() < 2 {
            continue;
        }
        for (k, &c) in chosen.iter().enumerate() {
            let identity = k as u64 + 1;
            let lane = network.connectors[c as usize].from;
            let length = f64::from(map.length(Link::Lane(lane)));
            let standing = pick.next() < 0.6;
            let (before, v) = if standing {
                (2.0, 0.0)
            } else {
                (3.0 + pick.next() * 27.0, pick.next() * 8.0)
            };
            run.place(
                identity,
                vec![
                    Link::Lane(lane),
                    Link::Connector(c),
                    Link::Lane(network.connectors[c as usize].to),
                ],
                0,
                (length - before).max(0.0),
                v,
            );
            if standing {
                run.traffic
                    .set_waiting(identity, Some(2000 - 60 * (1 + pick.below(10)) as u64));
                run.traffic.set(identity, 0.0, Some(600));
            }
        }
        let conflicts = &junction.conflicts;
        let mut entered: Vec<u64> = Vec::new();
        for _ in 0..60 * 60 {
            run.step(None);
            let on: Vec<(u64, ConnectorId)> = run
                .traffic
                .positions()
                .iter()
                .filter_map(|p| match p.1 {
                    Link::Connector(c) => Some((p.0, c)),
                    Link::Lane(_) => None,
                })
                .collect();
            for &(a, ca) in &on {
                if !entered.contains(&a) {
                    entered.push(a);
                }
                for &(b, cb) in &on {
                    assert!(
                        a == b || !conflicts.contains(&[ca.min(cb), ca.max(cb)]),
                        "seed {seed:#x}, case {case}: vehicles {a} and {b} on conflicting paths {ca} and {cb} at tick {}",
                        run.now
                    );
                }
            }
            if entered.len() == chosen.len() && on.is_empty() {
                break;
            }
        }
        assert_eq!(
            entered.len(),
            chosen.len(),
            "seed {seed:#x}, case {case}: not everyone entered: {entered:?} of {chosen:?}"
        );
        standoffs += usize::from(chosen.len() >= 3);
    }
    assert!(
        standoffs >= 5,
        "seed {seed:#x}: {standoffs} cases of three or more"
    );
}

/// T-2191: what the plan reads from the snapshot, each vehicle's amber and its decision at the junction ahead, is
/// what working them out afresh gives, the standoff rule included, for every vehicle before the next step. Returns how
/// many of them the standoff rule covers, the ones `Snapshot::decision` decides again.
fn decisions_as_afresh(run: &Run) -> usize {
    let ctx = run.ctx(None);
    let now = run.now + 1;
    let old = Snapshot::of(&run.traffic.cars, &ctx, now);
    let mut covered = 0;
    for (i, car) in run.traffic.cars.iter().enumerate() {
        let amber = amber_now(i, &old, &ctx, now);
        assert_eq!(
            old.amber[i], amber,
            "vehicle {} at tick {now}: the amber",
            car.identity
        );
        assert_eq!(
            old.decision(i, &ctx, now),
            junction(i, &old, &ctx, now, amber, true),
            "vehicle {} at tick {now}: the decision at the junction ahead",
            car.identity
        );
        covered += usize::from(old.ahead[i].is_some_and(|at| {
            car.granted == Some(at.k as u16) || old.winner.get(&at.junction) == Some(&i)
        }));
    }
    covered
}

/// T-2191: the plan reads the decisions the snapshot worked out, and they are those worked out afresh at every step: in
/// the cycle of priority at the uncontrolled T-junction, whose winner and then its grant the standoff rule covers (as
/// `f5_the_standoff_winner_keeps_its_grant_until_it_has_entered`), and in three minutes of the district's traffic at
/// twice its arrivals.
#[test]
fn the_plan_reads_the_decisions_worked_out_once_and_they_are_those_worked_out_afresh() {
    let map = district();
    let network = map.network();
    let profile = Profile::from_toml(PROFILE).unwrap();
    let table = GiveWay::new(&map, &profile);
    let junction = network
        .junctions
        .iter()
        .position(|j| {
            j.connectors.len() == 6
                && j.connectors
                    .iter()
                    .all(|&c| network.connectors[c as usize].control == Control::Uncontrolled)
        })
        .unwrap();
    let paths = &network.junctions[junction].connectors;
    let yields = |a: ConnectorId, b: ConnectorId| {
        table
            .conflicts(a)
            .iter()
            .any(|&(q, who)| q == b && who == Yield::Me)
    };
    let from = |c: ConnectorId| network.connectors[c as usize].from;
    let cycle = paths
        .iter()
        .flat_map(|&a| {
            paths
                .iter()
                .flat_map(move |&b| paths.iter().map(move |&c| [a, b, c]))
        })
        .find(|&[a, b, c]| {
            from(a) != from(b)
                && from(b) != from(c)
                && from(a) != from(c)
                && yields(a, b)
                && yields(b, c)
                && yields(c, a)
        })
        .expect("a cycle of priority at the T-junction");
    let mut run = Run::new(&map, 1, quiet());
    run.now = 1000;
    for (k, &c) in cycle.iter().enumerate() {
        let lane = from(c);
        let identity = k as u64 + 1;
        run.place(
            identity,
            vec![
                Link::Lane(lane),
                Link::Connector(c),
                Link::Lane(network.connectors[c as usize].to),
            ],
            0,
            f64::from(map.length(Link::Lane(lane))) - 2.0,
            0.0,
        );
        run.traffic
            .set_waiting(identity, Some(1000 - 300 + k as u64));
    }
    let mut covered = 0;
    for _ in 0..20 * 60 {
        covered += decisions_as_afresh(&run);
        run.step(None);
    }
    assert!(covered > 0, "the standoff rule covered no vehicle");
    let mut data = config();
    data.arrivals.main_per_hour *= 2.0;
    data.arrivals.side_per_hour *= 2.0;
    let mut run = Run::new(&map, 0x2191, data);
    let (mut checked, mut busiest) = (0, 0);
    for _ in 0..3 * 60 * 60 {
        decisions_as_afresh(&run);
        (checked, busiest) = (checked + run.traffic.len(), busiest.max(run.traffic.len()));
        run.step(None);
    }
    assert!(busiest >= 20, "only {busiest} vehicles at once");
    eprintln!("{checked} decisions checked in the district's traffic, {busiest} vehicles at most");
}

/// A tie the long run may never meet (T-2104). In the district every pair with neither priority is under signals.
/// At seeded points of the plan's cycle, two drivers due at the same instant must enter within two cycles and
/// never occupy both paths at once. The unsignalled case is in `round3`.
#[test]
fn a_tie_where_neither_has_priority_never_lets_both_in() {
    let map = district();
    let network = map.network();
    let seed = 0x5EED_5101u64;
    let mut pick = Seeded(seed);
    let table = GiveWay::new(&map, &Profile::from_toml(PROFILE).unwrap());
    let signals =
        |c: ConnectorId| matches!(network.connectors[c as usize].control, Control::Signal(_));
    let mut ties = 0;
    for (j, junction) in network.junctions.iter().enumerate() {
        for &[a, b] in &junction.conflicts {
            if !table.conflicts(a).contains(&(b, Yield::Neither)) {
                continue;
            }
            assert!(
                signals(a) && signals(b),
                "seed {seed:#x}: expected signals for district paths {a} and {b} at junction {j}"
            );
            let plan = network
                .plans
                .iter()
                .find(|plan| plan.junction == j as u32)
                .unwrap();
            let cycle = u64::from(plan.cycle_ticks);
            for case in 0..2 {
                let mut run = Run::new(&map, 1, quiet());
                run.now = 10 * cycle + pick.below(cycle as usize) as u64;
                // A distance and a speed of few binary digits: the fronts are placed exactly, so both drivers are due
                // at the same instant to the bit.
                let before = 2.0 + pick.below(28 * 64) as f64 / 64.0;
                let v = pick.below(64) as f64 / 8.0;
                for (identity, c) in [(1, a), (2, b)] {
                    let path = &network.connectors[c as usize];
                    let length = f64::from(map.length(Link::Lane(path.from)));
                    let route = vec![
                        Link::Lane(path.from),
                        Link::Connector(c),
                        Link::Lane(path.to),
                    ];
                    run.place(identity, route, 0, length - before, v);
                }
                let due = [1, 2].map(|identity| run.traffic.next_path_of(&map, identity, 100.0));
                assert!(
                    due == [Some((a, before)), Some((b, before))],
                    "seed {seed:#x}, paths {a} and {b}, case {case}: not a tie: {due:?}"
                );
                let mut entered = [false; 2];
                for _ in 0..2 * cycle {
                    run.step(None);
                    let on = run.traffic.positions();
                    let on_a = on.iter().any(|p| p.0 == 1 && p.1 == Link::Connector(a));
                    let on_b = on.iter().any(|p| p.0 == 2 && p.1 == Link::Connector(b));
                    assert!(
                        !(on_a && on_b),
                        "seed {seed:#x}, paths {a} and {b}, case {case}: both on their paths at tick {}",
                        run.now
                    );
                    entered = [entered[0] || on_a, entered[1] || on_b];
                    if entered == [true; 2] && !on_a && !on_b {
                        break;
                    }
                }
                assert!(
                    entered == [true; 2],
                    "seed {seed:#x}, paths {a} and {b}, case {case}: entered within two cycles: {entered:?}"
                );
                ties += 1;
            }
        }
    }
    assert!(ties >= 10, "seed {seed:#x}: {ties} ties");
}

/// Slice 3's rule 1 for the traffic, with the player and near what controls it (review of slice 4, round 2, F2,
/// settled with its class): the district cut 1 m before every stop line, inside every crossing and 1 m after every
/// entry's start, and at seeded places, with the player's car standing at the same seeded place in both: the same
/// entries, leavings and places.
#[test]
fn the_traffic_with_the_player_does_not_depend_on_how_the_lanes_are_cut() {
    let plain = district();
    let network = plain.network();
    let probe = Run::new(&plain, 1, config());
    let mut cuts: Vec<[Point; 2]> = Vec::new();
    for line in &network.stop_lines {
        cuts.push(across(
            &plain,
            line.lane,
            plain.length(Link::Lane(line.lane)) - 1.0,
        ));
    }
    for (lane, spans) in probe.tmap.crossings.iter().enumerate() {
        for &(from, to) in spans {
            cuts.push(across(&plain, lane as LaneId, ((from + to) / 2.0) as f32));
        }
    }
    for &(lane, _) in &probe.tmap.entries {
        cuts.push(across(&plain, lane, 1.0));
    }
    for seed in [0x5EED_4901u64, 0x5EED_4902, 0x5EED_4903] {
        let mut all = cuts.clone();
        all.extend(seeded_cuts(network, seed, 20));
        let cut = RoadMap::new(cut_across(network, &all)).unwrap();
        let mut pick = Seeded(seed);
        // Where the player stands: just beyond a crossing, 2.5 m into an entry, or before a stop line.
        let (lane, s) = match seed % 3 {
            0 => {
                let (lane, (_, to)) = probe
                    .tmap
                    .crossings
                    .iter()
                    .enumerate()
                    .find_map(|(l, spans)| spans.first().map(|span| (l as LaneId, *span)))
                    .unwrap();
                (lane, (to + 3.0 + 2.25) as f32)
            }
            1 => (
                probe.tmap.entries[pick.below(probe.tmap.entries.len())].0,
                4.75,
            ),
            _ => {
                let line = &network.stop_lines[pick.below(network.stop_lines.len())];
                (line.lane, plain.length(Link::Lane(line.lane)) - 8.0)
            }
        };
        let (p, d) = plain.point_at(Link::Lane(lane), s);
        let (mut a, mut b) = (
            Run::new(&plain, seed, config()),
            Run::new(&cut, seed, config()),
        );
        for tick in 0..3 * 3600 {
            let (ra, rb) = (
                a.step(Some(player_at(&plain, p, d, [0.0, 0.0]))),
                b.step(Some(player_at(&cut, p, d, [0.0, 0.0]))),
            );
            assert_eq!(
                (&ra.entered, &ra.left),
                (&rb.entered, &rb.left),
                "seed {seed:#x}, tick {tick}"
            );
            if tick % 30 == 0 {
                let (va, vb) = (
                    a.traffic.vehicles(&plain, &a.setup.config),
                    b.traffic.vehicles(&cut, &b.setup.config),
                );
                assert_eq!(va.len(), vb.len(), "seed {seed:#x}, tick {tick}");
                for (x, y) in va.iter().zip(&vb) {
                    let (dx, dz) = (x.1[0] - y.1[0], x.1[1] - y.1[1]);
                    assert!(
                        x.0 == y.0 && dx * dx + dz * dz < 1e-4,
                        "seed {seed:#x}, tick {tick}: vehicle {:#x} at {:?} against {:#x} at {:?}",
                        x.0,
                        x.1,
                        y.0,
                        y.1
                    );
                }
            }
        }
    }
}

/// The player's car and a vehicle are measured alike (review of slice 4, round 2, F5, settled with round 1's class
/// B): at seeded places and speeds on the roads with priority at the district's junctions without lights, a driver of
/// the minor road, its stop made, waits for the player's car exactly when it waits for a vehicle of the same size in
/// the same place going any of the ways the player's car could.
#[test]
fn the_players_car_and_a_vehicle_in_its_place_are_given_way_to_alike() {
    let map = district();
    let network = map.network();
    let seed = 0x5EED_4A01u64;
    let mut pick = Seeded(seed);
    let profile = Profile::from_toml(PROFILE).unwrap();
    let table = GiveWay::new(&map, &profile);
    let mut data = quiet();
    let mut player_sized = data.kinds[0].clone();
    player_sized.length_m = 4.5;
    player_sized.width_m = 1.9;
    data.kinds = vec![player_sized];
    // Pairs (priority path, minor path) that conflict, the minor one giving way.
    let mut pairs: Vec<(ConnectorId, ConnectorId)> = Vec::new();
    for c in 0..network.connectors.len() as ConnectorId {
        for &(q, who) in table.conflicts(c) {
            let minor = network.connectors[q as usize].control;
            if who == Yield::Other && matches!(minor, Control::Stop | Control::GiveWay) {
                pairs.push((c, q));
            }
        }
    }
    assert!(pairs.len() >= 5);
    let (mut waited, mut went) = (0, 0);
    for case in 0..120 {
        let (major, minor) = pairs[pick.below(pairs.len())];
        let lane = network.connectors[major as usize].from;
        let length = f64::from(map.length(Link::Lane(lane)));
        let front = (0.2 + pick.next() * 40.0).min(length - 0.5);
        let speed = if pick.next() < 0.3 {
            0.0
        } else {
            pick.next() * 12.0
        };
        let (p, d) = map.point_at(Link::Lane(lane), (length - front - 2.25) as f32);
        let decide = |occupant: Option<ConnectorId>| {
            let mut run = Run::new(&map, 1, data.clone());
            run.now = 1000;
            let from = network.connectors[minor as usize].from;
            let mlength = f64::from(map.length(Link::Lane(from)));
            run.place(
                9,
                vec![
                    Link::Lane(from),
                    Link::Connector(minor),
                    Link::Lane(network.connectors[minor as usize].to),
                ],
                0,
                mlength - 2.0,
                0.0,
            );
            run.traffic.set(9, 0.0, Some(600));
            match occupant {
                None => run.decide(
                    Some(player_at(
                        &map,
                        p,
                        d,
                        [d[0] * speed as f32, d[1] * speed as f32],
                    )),
                    9,
                ),
                Some(path) => {
                    run.place(
                        1,
                        vec![
                            Link::Lane(lane),
                            Link::Connector(path),
                            Link::Lane(network.connectors[path as usize].to),
                        ],
                        0,
                        length - front,
                        speed,
                    );
                    run.decide(None, 9)
                }
            }
        };
        let holds = |decision: (f64, Option<f64>, Option<(u32, bool)>)| {
            decision.1.is_some_and(|r| r <= 2.0)
        };
        let for_player = holds(decide(None));
        let paths: Vec<ConnectorId> = network.lanes[lane as usize]
            .next
            .iter()
            .filter_map(|l| match l {
                Link::Connector(c) => Some(*c),
                Link::Lane(_) => None,
            })
            .collect();
        let for_vehicle = paths.iter().any(|&path| holds(decide(Some(path))));
        assert_eq!(
            for_player, for_vehicle,
            "seed {seed:#x}, case {case}: front {front:.2} m before the line at {speed:.2} m/s on path {major}'s lane, minor path {minor}"
        );
        if for_player { waited += 1 } else { went += 1 }
    }
    assert!(
        waited >= 10 && went >= 10,
        "seed {seed:#x}: waited {waited}, went {went}"
    );
}

/// Red always means stop, also on the exact boundary (review of slice 4, round 2, F4): at every signal line on red and
/// every stop line with no stop made, a driver with its front exactly on the line at seeded slow speeds does not move
/// onto the junction path.
#[test]
fn a_front_exactly_on_a_line_it_must_stop_at_stays() {
    let map = district();
    let network = map.network();
    let seed = 0x5EED_4B01u64;
    let mut pick = Seeded(seed);
    let mut checked = 0;
    for line in &network.stop_lines {
        let lane = line.lane;
        let paths: Vec<ConnectorId> = network.lanes[lane as usize]
            .next
            .iter()
            .filter_map(|l| match l {
                Link::Connector(c) => Some(*c),
                Link::Lane(_) => None,
            })
            .collect();
        let c = paths[pick.below(paths.len())];
        let mut run = Run::new(&map, 1, quiet());
        match line.kind {
            road_network::StopKind::Signal(g) => {
                run.now = (1..20_000)
                    .find(|&t| {
                        run.road.light(&map, &run.profile, g, t) == Light::Red
                            && run.road.light(&map, &run.profile, g, t + 2) == Light::Red
                    })
                    .unwrap();
            }
            road_network::StopKind::Stop => {}
            road_network::StopKind::GiveWay => continue,
        }
        let speed = pick.next() * 3.0;
        run.place(
            1,
            vec![
                Link::Lane(lane),
                Link::Connector(c),
                Link::Lane(network.connectors[c as usize].to),
            ],
            0,
            f64::from(map.length(Link::Lane(lane))),
            speed,
        );
        run.step(None);
        assert_eq!(
            run.traffic.positions()[0].1,
            Link::Lane(lane),
            "seed {seed:#x}: line of lane {lane} at {speed:.2} m/s"
        );
        checked += 1;
    }
    // The district has eight signal and stop lines.
    assert!(checked >= 8, "seed {seed:#x}: {checked} lines");
}

/// The geometry checks see the footprint each vehicle occupies (review of slice 4, round 1, F14, and round 2, F10,
/// settled as their class). In a seeded run of the district:
/// - a seeded vehicle's collider moved, turned about its centre or raised by a seeded amount, or its declared width or
///   height changed by one, is caught exactly when a corner, its height or its size is more than 1 mm off;
/// - every vehicle, widened by a seeded amount, has the band excess of its corners' plain distances from the centre
///   lines of the lanes and paths it covers, less their half widths, on straight lanes and curved paths alike: no
///   allowance.
#[test]
fn the_geometry_checks_see_the_footprint_each_vehicle_occupies() {
    let map = district();
    let network = map.network();
    let seed = 0x5EED_4D01u64;
    let mut pick = Seeded(seed);
    let mut run = Run::new(&map, seed, config());
    for _ in 0..2 * 3600 {
        run.step(None);
    }
    let config = run.setup.config.clone();
    let ids: Vec<u64> = run.traffic.positions().iter().map(|p| p.0).collect();
    assert!(ids.len() >= 10, "seed {seed:#x}: {} vehicles", ids.len());
    let mismatch = |run: &Run, config: &TrafficConfig, id: u64| {
        run.traffic
            .collider_mismatch(&map, config, &run.physics)
            .into_iter()
            .find(|m| m.0 == id)
            .unwrap()
            .1 as f64
    };
    let (mut caught, mut passed) = (0, 0);
    for case in 0..150 {
        let id = ids[pick.below(ids.len())];
        let before = mismatch(&run, &config, id);
        assert!(
            before < 5e-4,
            "seed {seed:#x}: vehicle {id:#x}'s collider is {before} m off before any change"
        );
        let amount = pick.next() * 0.004;
        let what = pick.below(5);
        if (amount - 1e-3).abs() < before + 2e-4 {
            continue;
        }
        let body = run.traffic.body_of(id);
        let pose = *run.physics.bodies[body].position();
        let size = run
            .traffic
            .vehicles(&map, &config)
            .into_iter()
            .find(|v| v.0 == id)
            .unwrap()
            .3;
        let mut changed = config.clone();
        match what {
            // Moved on the ground.
            0 => {
                let a = pick.next() * std::f64::consts::TAU;
                let by = Vector::new((amount * a.cos()) as f32, 0.0, (amount * a.sin()) as f32);
                run.physics.bodies[body]
                    .set_position(Pose::from_parts(pose.translation + by, pose.rotation), true);
            }
            // Turned about its centre so far that each corner moves by `amount`.
            1 => {
                let r = f64::from(size[0]).hypot(f64::from(size[1])) / 2.0;
                let sign = if pick.next() < 0.5 { -1.0 } else { 1.0 };
                let half = sign * (amount / (2.0 * r)).asin();
                let turn = Rotation::from_xyzw(0.0, half.sin() as f32, 0.0, half.cos() as f32);
                run.physics.bodies[body].set_position(
                    Pose::from_parts(pose.translation, turn * pose.rotation),
                    true,
                );
            }
            // Raised.
            2 => {
                let by = Vector::new(0.0, amount as f32, 0.0);
                run.physics.bodies[body]
                    .set_position(Pose::from_parts(pose.translation + by, pose.rotation), true);
            }
            // Declared wider, or taller.
            3 => changed
                .kinds
                .iter_mut()
                .for_each(|kind| kind.width_m += 2.0 * amount),
            _ => changed
                .kinds
                .iter_mut()
                .for_each(|kind| kind.height_m += 2.0 * amount),
        }
        let after = mismatch(&run, &changed, id);
        run.physics.bodies[body].set_position(pose, true);
        assert_eq!(
            after > 1e-3,
            amount > 1e-3,
            "seed {seed:#x}, case {case}: change {what} of vehicle {id:#x} by {amount:.5} m measured {after:.5} m"
        );
        if after > 1e-3 {
            caught += 1;
        } else {
            passed += 1;
        }
    }
    assert!(
        caught >= 20 && passed >= 20,
        "seed {seed:#x}: {caught} caught, {passed} passed"
    );
    // The bands, measured plainly.
    let centre_line = |link: Link| match link {
        Link::Lane(id) => (
            network.lanes[id as usize].centre.as_slice(),
            f64::from(network.lanes[id as usize].width) / 2.0,
        ),
        Link::Connector(id) => (
            network.connectors[id as usize].centre.as_slice(),
            f64::from(network.connectors[id as usize].width) / 2.0,
        ),
    };
    let distance = |line: &[Point], p: Point| {
        line.windows(2)
            .map(|w| {
                let ab = [f64::from(w[1][0] - w[0][0]), f64::from(w[1][1] - w[0][1])];
                let ap = [f64::from(p[0] - w[0][0]), f64::from(p[1] - w[0][1])];
                let t = ((ap[0] * ab[0] + ap[1] * ab[1]) / (ab[0] * ab[0] + ab[1] * ab[1]))
                    .clamp(0.0, 1.0);
                (ap[0] - t * ab[0]).hypot(ap[1] - t * ab[1])
            })
            .fold(f64::MAX, f64::min)
    };
    let (mut curved, mut out) = (0, 0);
    for case in 0..40 {
        for _ in 0..60 {
            run.step(None);
        }
        let mut wide = config.clone();
        // Up to 0.8 m more on each side: some corners well out of their bands, some still in.
        let delta = pick.next() * 1.6;
        wide.kinds.iter_mut().for_each(|kind| kind.width_m += delta);
        let measured: BTreeMap<u64, f64> =
            run.traffic.band_excess(&map, &wide).into_iter().collect();
        for car in &run.traffic.cars {
            let spec = &wide.kinds[car.kind as usize];
            // Entering, its rear still behind the route's start: the band there is the first lane's, carried on.
            if car.step == 0 && car.s < spec.length_m {
                continue;
            }
            let (centre, heading) = centre_of(&map, car, spec.length_m);
            let links = covered(&map, car, spec.length_m);
            let plain = Footprint::new(centre, heading, spec.width_m, spec.length_m)
                .corners
                .iter()
                .map(|&corner| {
                    links
                        .iter()
                        .map(|&(link, _, _)| {
                            let (line, half) = centre_line(link);
                            distance(line, corner) - half
                        })
                        .fold(f64::MAX, f64::min)
                })
                .fold(f64::MIN, f64::max);
            let m = measured[&car.identity];
            assert!(
                (m - plain).abs() < 1e-3,
                "seed {seed:#x}, case {case}: vehicle {:#x} widened by {delta:.3} m: the check measured {m:.4} m, its \
                 corners are {plain:.4} m out",
                car.identity
            );
            curved += usize::from(links.iter().any(|&(link, _, _)| {
                matches!(link, Link::Connector(c) if network.connectors[c as usize].turn != Turn::Straight)
            }));
            out += usize::from(plain > 0.01);
        }
    }
    assert!(
        curved >= 20 && out >= 20,
        "seed {seed:#x}: {curved} on curved paths, {out} out of their bands"
    );
}

/// Where a road user stands by the line of junction path `q` (T-2190): its front `at` metres from the line, before it
/// (negative) along the lanes joined end to end into the line, on the path, or past its end along the lanes joined end
/// to end out of it. Its route reaches back `behind` metres from its front and on to 12 m past the path's end or to its
/// front, whichever is farther. Returns the route, its front's step and the distance along that link; None where the
/// joined lanes end first, or where a lane joins from more than one lane.
fn around(map: &RoadMap, q: ConnectorId, at: f64, behind: f64) -> Option<(Vec<Link>, usize, f64)> {
    let network = map.network();
    let path = &network.connectors[q as usize];
    let length = |link: Link| f64::from(map.length(link));
    // The links in order, each with where it starts, measured from the line.
    let mut links = vec![(Link::Connector(q), 0.0)];
    let (mut start, mut lane) = (0.0, path.from);
    loop {
        start -= length(Link::Lane(lane));
        links.insert(0, (Link::Lane(lane), start));
        if start <= at - behind {
            break;
        }
        let before: Vec<LaneId> = (0..network.lanes.len() as LaneId)
            .filter(|&l| plain_next(map, l) == Some(lane))
            .collect();
        let [one] = before[..] else {
            return None;
        };
        lane = one;
    }
    let (mut end, mut lane) = (length(Link::Connector(q)), Some(path.to));
    while end < at.max(length(Link::Connector(q)) + 12.0) {
        let Some(l) = lane else {
            break;
        };
        links.push((Link::Lane(l), end));
        end += length(Link::Lane(l));
        lane = plain_next(map, l);
    }
    if at > end {
        return None;
    }
    let first = links
        .iter()
        .rposition(|&(_, from)| from <= at - behind)
        .unwrap();
    let links = &links[first..];
    let step = links.iter().rposition(|&(_, from)| from <= at).unwrap();
    Some((
        links.iter().map(|&(link, _)| link).collect(),
        step,
        at - links[step].1,
    ))
}

/// The clear-junction check is defined by the junction alone (review of slice 4, round 2, F9, settled as its class
/// with round 1's case, the waits at red it counted), and places road users where the rules place them (T-2190, as its
/// class: a body on every link it covers, the first 10 m after a path along the route however the lanes are cut). A
/// driver stuck at its line, with one seeded road user near it, is caught after 10 s exactly when its junction is
/// clear: its signal green or none, nobody on its path or one conflicting with it, nobody coming to such a path within
/// 60 m, nobody in the first 10 m after it; whoever queues behind it, drives a path that does not conflict with it, has
/// just left one, or comes from farther away, the player's car as any other. Each case is drawn once and played on the
/// district and on the district cut across the road 1 to 9 m after the start of every lane that leaves a junction,
/// which also cuts the lanes coming the other way a few metres before their lines. Everybody is placed by distance from
/// a line, so a case is the same on both.
#[test]
fn the_clear_junction_check_is_defined_by_the_junction_alone() {
    let plain = district();
    let network = plain.network();
    let seed = 0x5EED_4E01u64;
    let cut = {
        let mut pick = Seeded(seed ^ 0xC07);
        let mut starts: Vec<LaneId> = network.connectors.iter().map(|c| c.to).collect();
        starts.sort_unstable();
        starts.dedup();
        let cuts: Vec<[Point; 2]> = starts
            .iter()
            .map(|&lane| across(&plain, lane, (1.0 + 8.0 * pick.next()) as f32))
            .collect();
        RoadMap::new(cut_across(network, &cuts)).unwrap()
    };
    assert!(cut.network().lanes.len() > network.lanes.len() + 50);
    let mut pick = Seeded(seed);
    let index = |x: f64, n: usize| ((x * n as f64) as usize).min(n - 1);
    let unsignalled: Vec<usize> = (0..network.junctions.len())
        .filter(|&j| {
            let paths = &network.junctions[j].connectors;
            paths.len() >= 4
                && paths
                    .iter()
                    .all(|&c| !matches!(network.connectors[c as usize].control, Control::Signal(_)))
        })
        .collect();
    let lights = path(&plain, lane_ending_at(&plain, LIGHTS_OUTER), Turn::Straight);
    let length_of = |c: ConnectorId| f64::from(plain.length(Link::Connector(c)));
    let car = quiet().kinds[0].length_m;
    /// Who is near the waiting driver: a road user placed by `around`, with its speed and how far behind its front its
    /// route starts (at least its length), the player's car standing with its
    /// middle there (and 3 m of lane behind it), or nobody.
    #[derive(Clone, Copy)]
    enum Near {
        User(ConnectorId, f64, f64, f64),
        Player(ConnectorId, f64),
        Nobody,
    }
    let (mut seen, mut players) = ([0usize; 12], [0usize; 3]);
    let (mut flagged, mut held) = (0, 0);
    for case in 0..400u64 {
        // Every draw of the case first, the same for both networks.
        let what = pick.below(12);
        let (j, p, k, which) = (pick.next(), pick.next(), pick.next(), pick.below(3));
        let u = pick.next();
        let c = if what == 8 || what == 9 {
            lights
        } else {
            let paths = &network.junctions[unsignalled[index(j, unsignalled.len())]].connectors;
            paths[index(p, paths.len())]
        };
        let path = &network.connectors[c as usize];
        let junction = &network.junctions[path.junction as usize];
        let conflicting: Vec<ConnectorId> = junction
            .conflicts
            .iter()
            .filter_map(|&[a, b]| {
                if a == c {
                    Some(b)
                } else if b == c {
                    Some(a)
                } else {
                    None
                }
            })
            .collect();
        // A path nothing conflicts with (a turn into the near lane at a T-junction) leaves nothing to tell apart.
        if conflicting.is_empty() {
            continue;
        }
        let q = conflicting[index(k, conflicting.len())];
        let (near, clear) = match what {
            // Queued behind it, on its lane.
            0 => (Near::User(c, -(2.0 + car + 1.0 + u * 30.0), 0.0, car), true),
            // On a path that does not conflict with its own, from another lane.
            1 => {
                let free: Vec<ConnectorId> = junction
                    .connectors
                    .iter()
                    .copied()
                    .filter(|&x| {
                        x != c
                            && !conflicting.contains(&x)
                            && network.connectors[x as usize].from != path.from
                    })
                    .collect();
                if free.is_empty() {
                    continue;
                }
                let x = free[index(k, free.len())];
                (
                    Near::User(x, length_of(x) * (0.3 + 0.5 * u), 3.0, car),
                    true,
                )
            }
            // Coming to a conflicting path from farther than 60 m, or from within it.
            2 => (Near::User(q, -(61.0 + u * 30.0), 8.0, car), true),
            3 => (Near::User(q, -(3.0 + u * 55.0), 8.0, car), false),
            // On a conflicting path.
            4 => (
                Near::User(q, length_of(q) * (0.2 + 0.6 * u), 3.0, car),
                false,
            ),
            // After its path, its rear within the first 10 m, or farther on.
            5 => (Near::User(c, length_of(c) + u * 9.5 + car, 0.0, car), false),
            6 => (
                Near::User(c, length_of(c) + 10.5 + u * 30.0 + car, 0.0, car),
                true,
            ),
            // The player's car, standing: behind it on its lane, coming to a conflicting path within 60 m, or in the
            // first 10 m after its path.
            7 => match which {
                0 => {
                    let siblings_conflict = network.lanes[path.from as usize]
                        .next
                        .iter()
                        .any(|n| matches!(n, Link::Connector(x) if conflicting.contains(x)));
                    (
                        Near::Player(c, -(2.0 + car + 2.25 + 10.0 + u * 45.0)),
                        !siblings_conflict,
                    )
                }
                1 => (Near::Player(q, -(2.25 + 1.0 + u * 50.0)), false),
                _ => (Near::Player(c, length_of(c) + 2.25 + 0.5 + u * 6.0), false),
            },
            // At the lights, nothing else near: green, or red.
            8 => (Near::Nobody, true),
            9 => (Near::Nobody, false),
            // On a conflicting path with its front past the path's end: its tail still on the path.
            10 => (
                Near::User(q, length_of(q) + 0.2 + u * (car - 0.4), 0.0, car),
                false,
            ),
            // Its rear just past a conflicting path's end, on a lane other than the one after the driver's path; its route
            // comes through that path.
            _ => {
                let left: Vec<ConnectorId> = conflicting
                    .iter()
                    .copied()
                    .filter(|&x| network.connectors[x as usize].to != path.to)
                    .collect();
                if left.is_empty() {
                    continue;
                }
                let x = left[index(k, left.len())];
                let at = length_of(x) + 0.05 + u * 2.95 + car;
                (Near::User(x, at, 0.0, at + 1.0), true)
            }
        };
        // The case on one network: what the checks said, or None where its lanes are too short for it.
        let play = |map: &RoadMap| -> Option<Option<String>> {
            let mut run = Run::new(map, 1, quiet());
            run.now = 2000;
            if let Control::Signal(group) = map.network().connectors[c as usize].control {
                let want = if what == 8 { Light::Green } else { Light::Red };
                run.now = (2000..40_000u64)
                    .find(|&t| {
                        (t..t + 13 * 60)
                            .step_by(20)
                            .all(|tick| run.road.light(map, &run.profile, group, tick) == want)
                    })
                    .unwrap();
            }
            let (route, step, s) = around(map, c, -2.0, car)?;
            let mut checks = Checks::new();
            let mut other = None;
            match near {
                Near::User(x, at, v, back) => other = Some((around(map, x, at, back)?, v)),
                Near::Player(x, at) => {
                    let (route, step, s) = around(map, x, at, 3.0)?;
                    let (point, heading) = map.point_at(route[step], s as f32);
                    checks.player = Some(player_at(map, point, heading, [0.0, 0.0]));
                }
                Near::Nobody => {}
            }
            run.place(1, route, step, s, 0.0);
            run.traffic.set_waiting(1, Some(run.now));
            if let Some(((route, step, s), v)) = other {
                run.place(2, route, step, s, v);
            }
            let report = StepReport::default();
            for _ in 0..12 * 60 {
                run.now += 1;
                if let Err(e) = checks.after(&run, &report) {
                    return Some(Some(e));
                }
            }
            Some(None)
        };
        let (Some(on_plain), Some(on_cut)) = (play(&plain), play(&cut)) else {
            continue;
        };
        for (name, failed) in [("the district", &on_plain), ("the cut district", &on_cut)] {
            if let Some(e) = failed {
                assert!(
                    e.contains("has waited at a clear junction"),
                    "seed {seed:#x}, case {case}, {name}: scene {what}: another check failed: {e}"
                );
            }
            assert_eq!(
                failed.is_some(),
                clear,
                "seed {seed:#x}, case {case}, {name}: scene {what} at path {c}: the check said {failed:?}"
            );
        }
        seen[what] += 1;
        if what == 7 {
            players[which] += 1;
        }
        if clear {
            flagged += 1;
        } else {
            held += 1;
        }
    }
    eprintln!(
        "seed {seed:#x}: scenes {seen:?}, the player's placements {players:?}, {flagged} caught, {held} not, on both \
         networks"
    );
    assert!(
        seen.iter().all(|&n| n >= 10)
            && players.iter().all(|&n| n >= 5)
            && flagged >= 60
            && held >= 60,
        "seed {seed:#x}: scenes {seen:?}, the player's placements {players:?}, {flagged} caught, {held} not"
    );
}

/// Rule 6, parameters are data (review of slice 4, round 1, F13, and round 2, F11, settled as their class): the
/// acceleration a driver takes is the Intelligent Driver Model's formula with the data's numbers and no others. Drivers
/// are drawn from the data's ranges, at seeded speeds and desired speeds from 1 cm/s to 20 m/s, free or behind a leader
/// at a seeded gap (2 cm and more) and speed.
#[test]
fn the_driver_model_is_its_formula_with_the_datas_numbers() {
    fn within([lo, hi]: [f64; 2], pick: &mut Seeded) -> f64 {
        lo + (hi - lo) * pick.next()
    }
    let ranges = config().driver;
    let seed = 0x5EED_4F01u64;
    let mut pick = Seeded(seed);
    for case in 0..2000 {
        let driver = Driver {
            speed_factor: within(ranges.speed_factor, &mut pick),
            time_gap: within(ranges.time_gap_s, &mut pick),
            min_gap: within(ranges.min_gap_m, &mut pick),
            accel: within(ranges.max_accel_mps2, &mut pick),
            decel: within(ranges.comfort_decel_mps2, &mut pick),
        };
        let v0 = 0.01 + pick.next() * 20.0;
        let v = pick.next() * 25.0;
        let leader = if pick.next() < 0.5 {
            Some((0.02 + pick.next() * 100.0, pick.next() * 20.0))
        } else {
            None
        };
        // a·[1 − (v/v0)⁴ − (s*/s)²], s* = s0 + max(0, v·T + v·Δv/(2√(ab))).
        let free = 1.0 - (v / v0).powi(4);
        let expected = match leader {
            None => driver.accel * free,
            Some((gap, lead)) => {
                let wanted = driver.min_gap
                    + (v * driver.time_gap
                        + v * (v - lead) / (2.0 * (driver.accel * driver.decel).sqrt()))
                    .max(0.0);
                driver.accel * (free - (wanted / gap).powi(2))
            }
        };
        let got = idm(&driver, v, v0, leader);
        assert!(
            (got - expected).abs() <= 1e-9 * expected.abs().max(1.0),
            "seed {seed:#x}, case {case}: v {v:.4}, v0 {v0:.4}, leader {leader:?}: {got} against {expected}"
        );
    }
}

/// Street C, one way east from x = -100 to 100, with the line of `control` (stop, give way or none) `room` metres
/// after a junction or a crossing on it. With `after_crossing`, a zebra crossing (4 m along C) ends `room` metres
/// before C's line into a junction at x = 0, where C is the minor street; otherwise C has priority at x = 0 and is the
/// minor street at a second junction, whose box (8.25 m from its centre, as the first's) begins `room` metres on.
/// With `cut`, C's lane is cut across within the room, `cut` (0 to 1) of the way along it.
fn line_after(control: &str, room: f64, after_crossing: bool, cut: Option<f64>) -> RoadMap {
    let side = |name: &str, x: f64| {
        format!(
            "[[street]]\nname = \"{name}\"\nkind = \"side\"\nfrom = [{x:?}, -100.0]\nto = [{x:?}, 100.0]\nlanes = 1\n\
             speed_kmh = 30\n"
        )
    };
    let c = "[[street]]\nname = \"C\"\nkind = \"main\"\nfrom = [-100.0, 0.0]\nto = [100.0, 0.0]\nlanes = 1\n\
             speed_kmh = 50\none_way = true\n";
    let (text, from) = if after_crossing {
        let far = -8.25 - room;
        let text = format!(
            "name = \"crossing\"\n{}{c}[[junction]]\nat = [0.0, 0.0]\ncontrol = \"{control}\"\nminor = [\"C\"]\n\
             [[crossing]]\nat = [{:?}, 0.0]\n",
            side("B", 0.0),
            far - 2.0
        );
        (text, far)
    } else {
        let at = room + 16.5;
        let text = format!(
            "name = \"two junctions\"\n{}{}{c}[[junction]]\nat = [0.0, 0.0]\ncontrol = \"stop\"\nminor = [\"A\"]\n\
             [[junction]]\nat = [{at:?}, 0.0]\ncontrol = \"{control}\"\nminor = [\"C\"]\n",
            side("A", 0.0),
            side("B", at)
        );
        (text, 8.25)
    };
    let mut network = district_gen::generate_from_toml(&text).unwrap();
    if let Some(u) = cut {
        let x = (from + 0.6 + (room - 1.2) * u) as f32;
        let lanes = network.lanes.len();
        network = cut_across(&network, &[[[x, -12.0], [x, 12.0]]]);
        assert_eq!(network.lanes.len(), lanes + 1, "no cut at x = {x}");
    }
    RoadMap::new(network).unwrap()
}

/// The route straight on along the lanes joined end to end from `lane`, through the next `paths` junctions.
fn straight_on(map: &RoadMap, lane: LaneId, paths: usize) -> Vec<Link> {
    let mut route = vec![Link::Lane(lane)];
    let mut at = lane;
    for _ in 0..paths {
        while let Some(next) = plain_next(map, at) {
            at = next;
            route.push(Link::Lane(at));
        }
        let c = path(map, at, Turn::Straight);
        at = map.network().connectors[c as usize].to;
        route.extend([Link::Connector(c), Link::Lane(at)]);
    }
    route
}

/// Review 1 of T-2106, F1, by its class (rule 25): the set-up check and the running traffic's rooms after a junction
/// (`room_after`) and after a crossing (`free_beyond`) decide one boundary, in different arithmetic. The rule kept: no
/// world that loads holds a driver there for ever. Seeded lengths and gaps (quarter metres on even seeds, so the line
/// falls exactly at the room needed; any values on odd seeds, with the lane cut within the room, so the sums round),
/// and a stop, give-way or no-sign line at the room needed and up to three margins under and over it, after a crossing
/// and after a junction. Wherever the world loads, a vehicle standing before the crossing or the junction is let go by
/// its own decision; it is refused with the line at the room needed or closer, and loads two margins beyond it.
#[test]
fn no_world_that_loads_holds_a_driver_for_ever_after_a_junction_or_a_crossing() {
    let profile = Profile::from_toml(PROFILE).unwrap();
    for n in 0..12u64 {
        let seed = 0x2106_F100 + n;
        let mut pick = Seeded(seed);
        let exact = n % 2 == 0;
        let (length, gap) = if exact {
            let quarters =
                |base: f64, count: usize, pick: &mut Seeded| base + pick.below(count) as f64 / 4.0;
            (quarters(3.0, 37, &mut pick), quarters(1.0, 9, &mut pick))
        } else {
            (3.0 + 9.0 * pick.next(), 1.0 + 2.0 * pick.next())
        };
        let control = ["stop", "give_way", "none"][pick.below(3)];
        let cut = (!exact).then(|| pick.next());
        let mut data = quiet();
        data.kinds.truncate(1);
        data.kinds[0].length_m = length;
        data.driver.min_gap_m = [gap, gap];
        let need = length + gap;
        for k in -3..=3 {
            let room = need + f64::from(k) * ROUNDING_M;
            for after_crossing in [true, false] {
                let map = line_after(control, room, after_crossing, cut);
                let network = map.network();
                let place = if after_crossing {
                    "crossing"
                } else {
                    "junction"
                };
                let context = format!(
                    "seed {seed:#x}: a vehicle of {length} m, a gap of {gap} m, a {control} line {room} m after the \
                     {place}"
                );
                let loads = TrafficMap::new(&map, &profile, &data).is_ok();
                if loads {
                    let mut run = Run::new(&map, 1, data.clone());
                    // Standing 3 m before the crossing, or 5 m before the first junction's line.
                    let (lane, before, paths) = if after_crossing {
                        (network.crossings[0].lanes[0], 3.0, 1)
                    } else {
                        let first = (0..network.lanes.len() as LaneId)
                            .find(|&l| {
                                let centre = &network.lanes[l as usize].centre;
                                let end = centre[centre.len() - 1];
                                (end[0] + 8.25).abs() < 0.01 && centre[0][0] < end[0]
                            })
                            .unwrap();
                        (first, 5.0, 2)
                    };
                    let s = if after_crossing {
                        run.tmap.crossings[lane as usize][0].0 - before
                    } else {
                        f64::from(map.length(Link::Lane(lane))) - before
                    };
                    run.place(1, straight_on(&map, lane, paths), 0, s, 0.0);
                    // The placed vehicle's gap is the data's, as the set-up check reads it.
                    run.traffic.cars[0].driver.min_gap = gap;
                    let (_, limit, _) = run.decide(None, 1);
                    assert!(
                        limit.is_none_or(|r| r > before),
                        "{context}: the world loads, and a vehicle {before} m before the {place} is held there \
                         (it may move {limit:?} m)"
                    );
                    // The probe can tell: with a gap a centimetre past the room, the same vehicle is held there.
                    run.traffic.cars[0].driver.min_gap = room - length + 0.01;
                    let (_, limit, _) = run.decide(None, 1);
                    assert!(
                        limit.is_some_and(|r| r <= before),
                        "{context}: a vehicle needing more than the room is let go (it may move {limit:?} m)"
                    );
                }
                if k <= 0 {
                    assert!(!loads, "{context}: loaded");
                }
                if k >= 2 {
                    assert!(loads, "{context}: refused");
                }
            }
        }
    }
}

/// T-2249: the route straight on from `lane` through the next `paths` junctions, then on along the lanes joined end to
/// end to where they end. A route that ends counts as room after a junction (`room_after`), so none of these routes may
/// end within that room, however the lane after it is cut.
fn straight_to_the_end(map: &RoadMap, lane: LaneId, paths: usize) -> Vec<Link> {
    let mut route = straight_on(map, lane, paths);
    let Some(&Link::Lane(mut at)) = route.last() else {
        panic!("a route straight on ends on a lane")
    };
    while let Some(next) = plain_next(map, at) {
        at = next;
        route.push(Link::Lane(at));
    }
    route
}

/// Where a front `d` metres after the end of the junction path at index `k` of `route` lies, along the route however
/// its lanes are cut: the step of its link and the distance along that link (T-2249).
fn after_path(map: &RoadMap, route: &[Link], k: usize, d: f64) -> (usize, f64) {
    let (mut step, mut s) = (k + 1, d);
    while s > f64::from(map.length(route[step])) {
        s -= f64::from(map.length(route[step]));
        step += 1;
    }
    (step, s)
}

/// Where vehicle `identity`'s rear and front are, in metres after the end of the junction path at index `k` of its
/// route (negative before that end), along its route however its lanes are cut (T-2249).
fn from_path_end(run: &Run, identity: u64, k: usize) -> (f64, f64) {
    let car = run
        .traffic
        .cars
        .iter()
        .find(|car| car.identity == identity)
        .unwrap();
    let length = |link: Link| f64::from(run.map.length(link));
    let step = car.step as usize;
    let front = if step > k {
        car.route[k + 1..step]
            .iter()
            .map(|&l| length(l))
            .sum::<f64>()
            + car.s
    } else {
        car.s - car.route[step..=k].iter().map(|&l| length(l)).sum::<f64>()
    };
    (
        front - run.setup.config.kinds[car.kind as usize].length_m,
        front,
    )
}

/// The road users on `link` as a step's snapshot lists them, the player's car (identity `u64::MAX`) among them: identity,
/// rear, front and speed along it (T-2249).
fn on_link(run: &Run, player: Option<Player>, link: Link) -> Vec<(u64, f64, f64, f64)> {
    let ctx = run.ctx(player);
    let old = Snapshot::of(&run.traffic.cars, &ctx, run.now + 1);
    old.on
        .get(&link)
        .into_iter()
        .flatten()
        .map(|o| {
            let identity = match o.who {
                Who::Car(i) => run.traffic.cars[i].identity,
                Who::Player => u64::MAX,
            };
            (identity, o.rear, o.front, o.speed)
        })
        .collect()
}

/// `line_after`'s lane of street C into its first junction (T-2249).
fn into_first_junction(map: &RoadMap) -> LaneId {
    let network = map.network();
    (0..network.lanes.len() as LaneId)
        .find(|&l| {
            let centre = &network.lanes[l as usize].centre;
            let end = centre[centre.len() - 1];
            (end[0] + 8.25).abs() < 0.01 && centre[0][0] < end[0]
        })
        .unwrap()
}

/// T-2249, its seeded case. The class (rule 25): the room after a stretch a driver must not stand on left out the road
/// users already on it ahead of the driver; a junction path is its first case found and measured. Twelve seeds on
/// `line_after`'s two junctions, street C with priority at the first and a stop line 60 m on, half of them with the lane
/// after the first junction cut within its first 16 m. The driver (F) is 3 m before its line; the car ahead (L) is wholly
/// on the path at F's speed, 3.5 to 5 m/s, F's natural gap ahead; each of them and the queue is a car or a van, with a
/// gap from the data's range. The queue, stalled in the lane after, leaves room for F alone or L alone, never both. F is
/// held at its line, also with the queue creeping below the queue speed. Stepped 30 s, F never passes its line, L ends
/// standing wholly in the lane after, and nobody is left on the path.
#[test]
fn a_driver_does_not_follow_another_onto_a_path_when_the_queue_after_it_leaves_room_for_one() {
    const F: u64 = 1;
    const L: u64 = 2;
    const Q: u64 = 3;
    let data = quiet();
    let queue = data.gaps.queue_speed_mps;
    let [low, high] = data.driver.min_gap_m;
    let margin = 0.5;
    let mut failures = Vec::new();
    let mut held_on_path = 0;
    for n in 0..12u64 {
        let seed = 0x2249_A000 + n;
        let mut pick = Seeded(seed);
        // Every draw first.
        let kinds: Vec<u8> = (0..3).map(|_| pick.below(2) as u8).collect();
        let gaps: Vec<f64> = (0..3).map(|_| low + (high - low) * pick.next()).collect();
        let v = 3.5 + 1.5 * pick.next();
        let u = pick.next();
        let creep = 0.5 + 2.0 * pick.next();
        // `line_after` cuts 0.6 m into the room plus this share of the rest (58.8 m): within the first 16 m.
        let cut = (n % 2 == 1).then(|| pick.next() * 15.4 / 58.8);
        let map = line_after("stop", 60.0, false, cut);
        let route = straight_to_the_end(&map, into_first_junction(&map), 2);
        let k = route
            .iter()
            .position(|link| matches!(link, Link::Connector(_)))
            .unwrap();
        let length = |link: Link| f64::from(map.length(link));
        let path_length = length(route[k]);
        let len = |kind: u8| data.kinds[kind as usize].length_m;
        let (own_f, own_l) = (len(kinds[0]) + gaps[0], len(kinds[1]) + gaps[1]);
        let r_q = own_f.max(own_l) + margin + u * (own_f.min(own_l) - 2.0 * margin);
        let mut run = Run::new(&map, 1, data.clone());
        run.place_kind(F, kinds[0], route.clone(), 0, length(route[0]) - 3.0, v);
        run.driver(F).min_gap = gaps[0];
        // L's rear F's natural gap ahead of F's front: its gap and the placed driver's time gap at its speed.
        let natural = gaps[0] + run.driver(F).time_gap * v;
        run.place_kind(
            L,
            kinds[1],
            route.clone(),
            k,
            natural - 3.0 + len(kinds[1]),
            v,
        );
        run.driver(L).min_gap = gaps[1];
        let (step, s) = after_path(&map, &route, k, r_q + len(kinds[2]));
        run.place_kind(Q, kinds[2], route.clone(), step, s, 0.0);
        run.driver(Q).min_gap = gaps[2];
        run.driver(Q).speed_factor = 0.0;
        let context = format!(
            "seed {seed:#x}{}: F of {:.1} m with a gap of {:.2} m at {v:.2} m/s, L of {:.1} m with {:.2} m, the queue's \
             rear {r_q:.2} m after the path",
            cut.map_or(String::new(), |u| format!(
                " (cut {:.2} m after the path)",
                0.6 + 58.8 * u
            )),
            len(kinds[0]),
            gaps[0],
            len(kinds[1]),
            gaps[1]
        );
        // The scene, before anything else: the queue at rest where it was put, L alone on the path and wholly on it,
        // faster than a queue, nobody else; no road user's rear within F's own length and gap after the path, the
        // queue's within F's and L's together; no line within 16 m after the path; F's line nearer F than the path's
        // end is to L's front.
        let (q_rear, _) = from_path_end(&run, Q, k);
        let on_path = on_link(&run, None, route[k]);
        assert!(
            (q_rear - r_q).abs() < 1e-9
                && run
                    .traffic
                    .positions()
                    .iter()
                    .all(|p| p.0 != Q || p.3 == 0.0)
                && run.traffic.len() == 3,
            "{context}: the queue's rear is {q_rear} m after the path, {} vehicles",
            run.traffic.len()
        );
        assert!(
            on_path.len() == 1
                && on_path[0].0 == L
                && on_path[0].1 >= 1.0
                && on_path[0].2 <= path_length
                && on_path[0].3 >= queue + 0.5,
            "{context}: on the path of {path_length} m: {on_path:?}"
        );
        assert!(
            own_f < q_rear && q_rear < own_f + own_l,
            "{context}: the queue leaves {q_rear:.2} m"
        );
        let mut offset = 0.0;
        for &link in &route[k + 1..] {
            if offset >= 16.0 {
                break;
            }
            assert!(
                matches!(link, Link::Lane(_)),
                "{context}: a line {offset} m after the path"
            );
            offset += length(link);
        }
        assert!(
            3.0 < path_length - on_path[0].2,
            "{context}: L's front is {} m before the path's end",
            path_length - on_path[0].2
        );
        // The decision: held at the line, with the queue standing and creeping.
        let (_, room, _) = run.decide(None, F);
        if !room.is_some_and(|r| r <= 3.0) {
            failures.push(format!(
                "{context}: F would follow L onto the path (it may move {room:?} m)"
            ));
        }
        run.traffic.set(Q, creep, None);
        let (_, room, _) = run.decide(None, F);
        if !room.is_some_and(|r| r <= 3.0) {
            failures.push(format!(
                "{context}: with the queue creeping at {creep:.2} m/s, F would follow L onto the path (it may move \
                 {room:?} m)"
            ));
        }
        run.traffic.set(Q, 0.0, None);
        // 30 s of steps.
        let mut passed = None;
        for _ in 0..30 * 60 {
            run.step(None);
            let f = run
                .traffic
                .cars
                .iter()
                .find(|car| car.identity == F)
                .unwrap();
            if passed.is_none() && f.step as usize >= k {
                passed = Some(run.now);
            }
        }
        if let Some(tick) = passed {
            failures.push(format!("{context}: F passed its line at tick {tick}"));
        }
        let (l_rear, _) = from_path_end(&run, L, k);
        let l_v = run
            .traffic
            .cars
            .iter()
            .find(|car| car.identity == L)
            .unwrap()
            .v;
        if l_rear < 0.0 || l_v >= REST {
            failures.push(format!(
                "{context}: after 30 s L's rear is {l_rear:.2} m after the path, at {l_v:.4} m/s"
            ));
        }
        let left = on_link(&run, None, route[k]);
        if !left.is_empty() {
            held_on_path += 1;
            failures.push(format!("{context}: after 30 s on the path: {left:?}"));
        }
    }
    assert!(
        failures.is_empty(),
        "{} failures, {held_on_path} seeds with a road user left on the path:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// A signalled junction where street C crosses street A, with about 140 m of lane after it: `round2::NEAR` without its
/// crossing (T-2249).
const GREEN: &str = "name = \"green\"\n\
    [[street]]\nname = \"A\"\nkind = \"side\"\nfrom = [0.0, 100.0]\nto = [0.0, -100.0]\nlanes = 1\nspeed_kmh = 30\n\
    [[street]]\nname = \"C\"\nkind = \"main\"\nfrom = [-150.0, 0.0]\nto = [150.0, 0.0]\nlanes = 1\nspeed_kmh = 50\n\
    [[junction]]\nat = [0.0, 0.0]\ncontrol = \"signals\"\nminor = [\"A\"]\n";

/// `GREEN`, with the lane after the eastbound straight path cut across `cut` metres after its start if given: the map,
/// the eastbound route through the junction to the network's end, and the path's index in it (T-2249).
fn green(cut: Option<f64>) -> (RoadMap, Vec<Link>, usize) {
    let into = |network: &road_network::Network| {
        (0..network.lanes.len() as LaneId)
            .find(|&l| {
                let c = &network.lanes[l as usize].centre;
                let end = c[c.len() - 1];
                c[0][0] < end[0] && end[1].abs() < 3.0 && end[0] < 0.0 && end[0] > -12.0
            })
            .unwrap()
    };
    let mut network = district_gen::generate_from_toml(GREEN).unwrap();
    if let Some(d) = cut {
        let lane = into(&network);
        let to = network
            .connectors
            .iter()
            .find(|p| p.from == lane && p.turn == Turn::Straight)
            .unwrap()
            .to;
        let x = network.lanes[to as usize].centre[0][0] + d as f32;
        let lanes = network.lanes.len();
        network = cut_across(&network, &[[[x, -12.0], [x, 12.0]]]);
        assert!(network.lanes.len() > lanes, "no cut at x = {x}");
    }
    let lane = into(&network);
    let map = RoadMap::new(network).unwrap();
    let route = straight_to_the_end(&map, lane, 1);
    let k = route
        .iter()
        .position(|link| matches!(link, Link::Connector(_)))
        .unwrap();
    (map, route, k)
}

/// The first tick from which the light of junction path `c` stays green for `seconds` (T-2249).
fn green_for(run: &Run, c: ConnectorId, seconds: u64) -> u64 {
    let Control::Signal(group) = run.map.network().connectors[c as usize].control else {
        panic!("path {c} has no light")
    };
    (1..20_000u64)
        .find(|&t| {
            (t..=t + seconds * 60)
                .all(|tick| run.road.light(run.map, &run.profile, group, tick) == Light::Green)
        })
        .unwrap()
}

/// T-2249, the line through a green that counting every road user on the path cut after each car (the probe's district,
/// 2026-12-12). Twelve seeds at `GREEN`'s light while it stays green, half of them with the lane after cut within its
/// first 16 m. The driver (F) 3 m before its line and the car ahead (L), wholly on the path, move at one speed from 3.5
/// to 5 m/s; the one before them (P) moves in the lane after at 3.5 to 5 m/s, its rear beyond F's own length and gap but
/// within the room L adds. P is no queue, so F is let go and reaches the path without standing.
#[test]
fn a_line_of_cars_through_a_green_keeps_flowing_while_the_lane_after_moves() {
    const F: u64 = 1;
    const L: u64 = 2;
    const P: u64 = 3;
    let data = quiet();
    let queue = data.gaps.queue_speed_mps;
    let [low, high] = data.driver.min_gap_m;
    let margin = 0.5;
    let mut failures = Vec::new();
    for n in 0..12u64 {
        let seed = 0x2249_B000 + n;
        let mut pick = Seeded(seed);
        let kinds: Vec<u8> = (0..3).map(|_| pick.below(2) as u8).collect();
        let gaps: Vec<f64> = (0..3).map(|_| low + (high - low) * pick.next()).collect();
        let v = 3.5 + 1.5 * pick.next();
        let v_p = 3.5 + 1.5 * pick.next();
        let u = pick.next();
        let cut = (n % 2 == 1).then(|| 0.6 + 15.4 * pick.next());
        let (map, route, k) = green(cut);
        let Link::Connector(c) = route[k] else {
            unreachable!()
        };
        let length = |link: Link| f64::from(map.length(link));
        let path_length = length(route[k]);
        let len = |kind: u8| data.kinds[kind as usize].length_m;
        let (own_f, own_l) = (len(kinds[0]) + gaps[0], len(kinds[1]) + gaps[1]);
        let p_rear = own_f + margin + u * (own_l - 2.0 * margin);
        let mut run = Run::new(&map, 1, data.clone());
        run.now = green_for(&run, c, 12);
        run.place_kind(F, kinds[0], route.clone(), 0, length(route[0]) - 3.0, v);
        run.driver(F).min_gap = gaps[0];
        let natural = gaps[0] + run.driver(F).time_gap * v;
        run.place_kind(
            L,
            kinds[1],
            route.clone(),
            k,
            natural - 3.0 + len(kinds[1]),
            v,
        );
        run.driver(L).min_gap = gaps[1];
        let (step, s) = after_path(&map, &route, k, p_rear + len(kinds[2]));
        run.place_kind(P, kinds[2], route.clone(), step, s, v_p);
        run.driver(P).min_gap = gaps[2];
        let context = format!(
            "seed {seed:#x}{}: F of {:.1} m with a gap of {:.2} m at {v:.2} m/s, L of {:.1} m with {:.2} m, P's rear \
             {p_rear:.2} m after the path at {v_p:.2} m/s",
            cut.map_or(String::new(), |d| format!(" (cut {d:.2} m after the path)")),
            len(kinds[0]),
            gaps[0],
            len(kinds[1]),
            gaps[1]
        );
        // The scene: green now and for the next 12 s; L alone on the path and wholly on it; P's speed and rear in
        // their ranges; nobody else.
        let Control::Signal(group) = map.network().connectors[c as usize].control else {
            unreachable!()
        };
        assert!(
            (run.now..=run.now + 12 * 60)
                .all(|t| run.road.light(&map, &run.profile, group, t) == Light::Green),
            "{context}: not green for 12 s from tick {}",
            run.now
        );
        let on_path = on_link(&run, None, route[k]);
        assert!(
            on_path.len() == 1
                && on_path[0].0 == L
                && on_path[0].1 >= 1.0
                && on_path[0].2 <= path_length
                && on_path[0].3 >= queue + 0.5,
            "{context}: on the path of {path_length} m: {on_path:?}"
        );
        let (rear, _) = from_path_end(&run, P, k);
        assert!(
            (rear - p_rear).abs() < 1e-9
                && (own_f + margin - 1e-9..=own_f + own_l - margin + 1e-9).contains(&rear)
                && v_p >= queue + 0.5
                && run.traffic.len() == 3,
            "{context}: P's rear {rear} m after the path, {} vehicles",
            run.traffic.len()
        );
        // The decision: let go.
        let (_, room, _) = run.decide(None, F);
        if !room.is_none_or(|r| r > 3.0) {
            failures.push(format!(
                "{context}: F is held at its line (it may move {room:?} m)"
            ));
            continue;
        }
        // Up to 10 s of steps: F reaches the path without standing.
        let mut outcome = None;
        for _ in 0..10 * 60 {
            run.step(None);
            let f = run
                .traffic
                .cars
                .iter()
                .find(|car| car.identity == F)
                .unwrap();
            if f.step as usize >= k {
                outcome = Some(None);
                break;
            }
            if f.v < REST {
                outcome = Some(Some(format!(
                    "F stood {:.2} m before its line at tick {}",
                    length(route[0]) - f.s,
                    run.now
                )));
                break;
            }
        }
        match outcome {
            Some(None) => {}
            Some(Some(stood)) => failures.push(format!("{context}: {stood}")),
            None => failures.push(format!("{context}: F did not reach the path in 10 s")),
        }
    }
    assert!(
        failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// T-2249, the driver's own room: twelve seeds at `GREEN`'s light while it stays green, half of them with the lane after
/// cut within its first 16 m. A road user faster than the queue speed (P), wholly in the lane after with its rear within
/// the driver's own length and gap, holds the driver (F) 3 m before its line: with the path empty, and with a car (L) on
/// it.
#[test]
fn a_road_user_within_the_drivers_own_length_and_gap_after_the_path_holds_it_moving_or_not() {
    const F: u64 = 1;
    const L: u64 = 2;
    const P: u64 = 3;
    let data = quiet();
    let queue = data.gaps.queue_speed_mps;
    let [low, high] = data.driver.min_gap_m;
    let mut failures = Vec::new();
    for n in 0..12u64 {
        let seed = 0x2249_C000 + n;
        let mut pick = Seeded(seed);
        let kinds: Vec<u8> = (0..3).map(|_| pick.below(2) as u8).collect();
        let gaps: Vec<f64> = (0..3).map(|_| low + (high - low) * pick.next()).collect();
        let v = 3.5 + 1.5 * pick.next();
        let v_p = 3.5 + 1.5 * pick.next();
        let u = pick.next();
        let cut = (n % 2 == 1).then(|| 0.6 + 15.4 * pick.next());
        let (map, route, k) = green(cut);
        let Link::Connector(c) = route[k] else {
            unreachable!()
        };
        let length = |link: Link| f64::from(map.length(link));
        let path_length = length(route[k]);
        let len = |kind: u8| data.kinds[kind as usize].length_m;
        let own_f = len(kinds[0]) + gaps[0];
        let p_rear = 0.3 + u * (own_f - 0.6);
        for with_l in [false, true] {
            let mut run = Run::new(&map, 1, data.clone());
            run.now = green_for(&run, c, 12);
            run.place_kind(F, kinds[0], route.clone(), 0, length(route[0]) - 3.0, v);
            run.driver(F).min_gap = gaps[0];
            if with_l {
                let natural = gaps[0] + run.driver(F).time_gap * v;
                run.place_kind(
                    L,
                    kinds[1],
                    route.clone(),
                    k,
                    natural - 3.0 + len(kinds[1]),
                    v,
                );
                run.driver(L).min_gap = gaps[1];
            }
            let (step, s) = after_path(&map, &route, k, p_rear + len(kinds[2]));
            run.place_kind(P, kinds[2], route.clone(), step, s, v_p);
            run.driver(P).min_gap = gaps[2];
            let context = format!(
                "seed {seed:#x}{}, {}: F of {:.1} m with a gap of {:.2} m at {v:.2} m/s, P's rear {p_rear:.2} m after the \
                 path at {v_p:.2} m/s",
                cut.map_or(String::new(), |d| format!(" (cut {d:.2} m after the path)")),
                if with_l {
                    "a car on the path"
                } else {
                    "the path empty"
                },
                len(kinds[0]),
                gaps[0]
            );
            // The scene: the path empty, or L alone on it and wholly on it; P wholly in the lane after, its rear within
            // F's own length and gap, faster than a queue.
            let on_path = on_link(&run, None, route[k]);
            assert!(
                if with_l {
                    on_path.len() == 1
                        && on_path[0].0 == L
                        && on_path[0].1 >= 1.0
                        && on_path[0].2 <= path_length
                } else {
                    on_path.is_empty()
                },
                "{context}: on the path: {on_path:?}"
            );
            let (rear, _) = from_path_end(&run, P, k);
            assert!(
                (rear - p_rear).abs() < 1e-9
                    && (0.3 - 1e-9..=own_f - 0.3 + 1e-9).contains(&rear)
                    && v_p >= queue + 0.5,
                "{context}: P's rear {rear} m after the path"
            );
            let (_, room, _) = run.decide(None, F);
            if !room.is_some_and(|r| r <= 3.0) {
                failures.push(format!("{context}: F is let go (it may move {room:?} m)"));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// T-2249, the edges of the longer room (the plan review's cases): twelve seeds, half of them with the lane after the
/// first junction cut within the room or within its first 16 m.
/// - A stop, give-way or no-sign line beyond the driver's own length and gap but within the room a car on the path adds
///   holds the driver at its line; with the path empty it does not.
/// - With two road users on the path, a stalled queue's rear 5 to 35 cm short of the room their two lengths and gaps
///   add holds the driver, and 5 to 35 cm beyond it does not.
/// - The player's car standing on the path counts with its length along the path and the deciding driver's gap, by the
///   same 5 to 35 cm either side. Read from `room_after` itself: while the middle of the player's car is in the
///   junction no driver enters it at all (`clear_to_enter`), so the decision cannot show the room.
#[test]
fn each_road_user_on_the_path_lengthens_the_room_and_a_line_within_it_holds_the_driver() {
    const F: u64 = 1;
    const L: u64 = 2;
    const M: u64 = 3;
    const Q: u64 = 4;
    let data = quiet();
    let [low, high] = data.driver.min_gap_m;
    let len = |kind: u8| data.kinds[kind as usize].length_m;
    let held = |room: Option<f64>| room.is_some_and(|r| r <= 3.0);
    // A line this close or closer behind a path is refused when the world is loaded
    // (`room_after_every_junction_and_crossing`).
    let limit = data.kinds.iter().map(|k| k.length_m).fold(0.0, f64::max) + high + ROUNDING_M;
    let mut failures = Vec::new();
    for n in 0..12u64 {
        let seed = 0x2249_E000 + n;
        let mut pick = Seeded(seed);
        let kinds: Vec<u8> = (0..4).map(|_| pick.below(2) as u8).collect();
        let gaps: Vec<f64> = (0..4).map(|_| low + (high - low) * pick.next()).collect();
        let v = 3.5 + 1.5 * pick.next();
        let control = ["stop", "give_way", "none"][pick.below(3)];
        let (u_line, u_cut, u_short, u_beyond, u_on) = (
            pick.next(),
            pick.next(),
            pick.next(),
            pick.next(),
            pick.next(),
        );
        let (own_f, own_l, own_m) = (
            len(kinds[0]) + gaps[0],
            len(kinds[1]) + gaps[1],
            len(kinds[2]) + gaps[2],
        );
        let cut_any = n % 2 == 1;
        let short = 0.05 + 0.3 * u_short;
        let beyond = 0.05 + 0.3 * u_beyond;
        // (i) A line within the longer room.
        {
            let (lo, hi) = (own_f.max(limit) + 0.5, own_f + own_l - 0.5);
            assert!(
                lo < hi,
                "seed {seed:#x}: no room for the line between {lo} and {hi}"
            );
            let room = lo + (hi - lo) * u_line;
            let map = line_after(control, room, false, cut_any.then_some(u_cut));
            let route = straight_to_the_end(&map, into_first_junction(&map), 2);
            let k = route
                .iter()
                .position(|link| matches!(link, Link::Connector(_)))
                .unwrap();
            let context = format!(
                "seed {seed:#x}, a {control} line {room:.2} m after the path{}: F of {:.1} m with a gap of {:.2} m, L of \
                 {:.1} m with {:.2} m",
                if cut_any { " (cut within it)" } else { "" },
                len(kinds[0]),
                gaps[0],
                len(kinds[1]),
                gaps[1]
            );
            // The scene: the world loads, and the line is where it was put, beyond F's own length and gap and within
            // F's and L's together.
            assert!(
                TrafficMap::new(&map, &Profile::from_toml(PROFILE).unwrap(), &data).is_ok(),
                "{context}: the world does not load"
            );
            let line = route[k + 1..]
                .iter()
                .scan(0.0, |offset, &link| {
                    let at = *offset;
                    *offset += f64::from(map.length(link));
                    Some((link, at))
                })
                .find(|(link, _)| matches!(link, Link::Connector(_)))
                .map(|(_, at)| at)
                .unwrap();
            assert!(
                (line - room).abs() < 1e-3 && own_f < line && line < own_f + own_l,
                "{context}: the line is {line} m after the path"
            );
            for with_l in [true, false] {
                let mut run = Run::new(&map, 1, data.clone());
                run.place_kind(
                    F,
                    kinds[0],
                    route.clone(),
                    0,
                    f64::from(map.length(route[0])) - 3.0,
                    v,
                );
                run.driver(F).min_gap = gaps[0];
                if with_l {
                    let natural = gaps[0] + run.driver(F).time_gap * v;
                    run.place_kind(
                        L,
                        kinds[1],
                        route.clone(),
                        k,
                        natural - 3.0 + len(kinds[1]),
                        v,
                    );
                    run.driver(L).min_gap = gaps[1];
                }
                let on_path = on_link(&run, None, route[k]);
                assert!(
                    on_path.len() == usize::from(with_l)
                        && on_path.iter().all(|o| o.0 == L && o.1 >= 1.0),
                    "{context}: on the path: {on_path:?}"
                );
                let room = run.decide(None, F).1;
                match (with_l, held(room)) {
                    (true, false) => failures.push(format!(
                        "{context}: with L on the path, F is let go (it may move {room:?} m)"
                    )),
                    (false, true) => failures.push(format!(
                        "{context}: with the path empty, F is held (it may move {room:?} m)"
                    )),
                    _ => {}
                }
            }
        }
        // The map of (ii) and (iii): the stop line 60 m on, the lane after cut within its first 16 m on half the seeds.
        let map = line_after("stop", 60.0, false, cut_any.then_some(u_cut * 15.4 / 58.8));
        let route = straight_to_the_end(&map, into_first_junction(&map), 2);
        let k = route
            .iter()
            .position(|link| matches!(link, Link::Connector(_)))
            .unwrap();
        let path_length = f64::from(map.length(route[k]));
        let lane = f64::from(map.length(route[0]));
        // (ii) Two road users on the path: L 1 to 1.5 m into it, M 1 to 2 m ahead of L, both at F's speed.
        {
            let l_rear = 1.0 + 0.5 * u_on;
            let m_rear = l_rear + len(kinds[1]) + 1.0 + u_on;
            let need = own_f + own_l + own_m;
            for (rear_q, want_held) in [(need - short, true), (need + beyond, false)] {
                let context = format!(
                    "seed {seed:#x}, two on the path{}: F of {:.1} m with a gap of {:.2} m, L of {:.1} m with {:.2} m, \
                     M of {:.1} m with {:.2} m, the room {need:.2} m, the queue's rear {rear_q:.2} m after the path",
                    if cut_any { " (cut)" } else { "" },
                    len(kinds[0]),
                    gaps[0],
                    len(kinds[1]),
                    gaps[1],
                    len(kinds[2]),
                    gaps[2]
                );
                let mut run = Run::new(&map, 1, data.clone());
                run.place_kind(F, kinds[0], route.clone(), 0, lane - 3.0, v);
                run.driver(F).min_gap = gaps[0];
                run.place_kind(L, kinds[1], route.clone(), k, l_rear + len(kinds[1]), v);
                run.driver(L).min_gap = gaps[1];
                run.place_kind(M, kinds[2], route.clone(), k, m_rear + len(kinds[2]), v);
                run.driver(M).min_gap = gaps[2];
                let (step, s) = after_path(&map, &route, k, rear_q + len(kinds[3]));
                run.place_kind(Q, kinds[3], route.clone(), step, s, 0.0);
                run.driver(Q).min_gap = gaps[3];
                run.driver(Q).speed_factor = 0.0;
                // The scene: L and M wholly on the path, the queue's rear where it was put, beyond F's own room.
                let on_path = on_link(&run, None, route[k]);
                let (q_rear, _) = from_path_end(&run, Q, k);
                assert!(
                    on_path.len() == 2
                        && on_path
                            .iter()
                            .all(|o| o.1 >= 1.0 && o.2 <= path_length - 0.1)
                        && (q_rear - rear_q).abs() < 1e-9
                        && own_f < q_rear,
                    "{context}: on the path {on_path:?}, the queue's rear {q_rear} m after it"
                );
                let room = run.decide(None, F).1;
                if held(room) != want_held {
                    failures.push(format!(
                        "{context}: F is {} (it may move {room:?} m)",
                        if want_held { "let go" } else { "held" }
                    ));
                }
            }
        }
        // (iii) The player's car standing wholly on the path, its rear 1 to 7 m into it.
        {
            let rear = 1.0 + 6.0 * u_on;
            let (centre, heading) = map.point_at(route[k], (rear + 2.25) as f32);
            let player = standing(centre, heading);
            for want_room in [false, true] {
                let mut run = Run::new(&map, 1, data.clone());
                run.place_kind(F, kinds[0], route.clone(), 0, lane - 3.0, v);
                run.driver(F).min_gap = gaps[0];
                let on_path = on_link(&run, Some(player), route[k]);
                let after = on_link(&run, Some(player), route[k + 1]);
                assert!(
                    on_path.len() == 1
                        && on_path[0].0 == u64::MAX
                        && on_path[0].1 >= 0.5
                        && on_path[0].2 <= path_length - 0.5
                        && after.is_empty(),
                    "seed {seed:#x}: the player's car on the path {on_path:?}, after it {after:?}"
                );
                let extent = on_path[0].2 - on_path[0].1;
                let need = own_f + extent + gaps[0];
                let rear_q = if want_room {
                    need + beyond
                } else {
                    need - short
                };
                let (step, s) = after_path(&map, &route, k, rear_q + len(kinds[3]));
                run.place_kind(Q, kinds[3], route.clone(), step, s, 0.0);
                run.driver(Q).min_gap = gaps[3];
                run.driver(Q).speed_factor = 0.0;
                let context = format!(
                    "seed {seed:#x}, the player's car on the path{}: F of {:.1} m with a gap of {:.2} m, the car's \
                     {extent:.3} m along the path, the room {need:.2} m, the queue's rear {rear_q:.2} m after the path",
                    if cut_any { " (cut)" } else { "" },
                    len(kinds[0]),
                    gaps[0]
                );
                // The scene: the player's car 4.5 m along the path, the queue's rear where it was put, beyond F's own
                // room.
                let (q_rear, _) = from_path_end(&run, Q, k);
                assert!(
                    (extent - 4.5).abs() < 0.01 && (q_rear - rear_q).abs() < 1e-9 && own_f < q_rear,
                    "{context}: the queue's rear {q_rear} m after the path"
                );
                let now = run.now + 1;
                let ctx = run.ctx(Some(player));
                let old = Snapshot::of(&run.traffic.cars, &ctx, now);
                let i = old.cars.iter().position(|car| car.identity == F).unwrap();
                if room_after(&old, &ctx, &old.cars[i], i, k, len(kinds[0]), now) != want_room {
                    failures.push(format!(
                        "{context}: the room after the path is {}",
                        if want_room { "refused" } else { "granted" }
                    ));
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// The grid of the measurement (T-2105), described as `data/worlds/district.toml` describes the district: `n` streets
/// each way, 100 m apart, two-way with one lane each way, a junction at every crossing, each street reaching 100 m past
/// the outer ones, where the vehicles arrive and leave. Every third street running north-south (the second, the fifth,
/// ...) is a main road at 50 km/h with priority, where the streets crossing it stop and give way in turn; the others
/// are side streets at 30 km/h. Where two side streets cross: traffic lights at every third street each way (the
/// first, the fourth, ...), the east-west street the minor one as at the district's lights; elsewhere one of them
/// gives way, the north-south one and the east-west one in a checkerboard.
fn measured_grid(n: usize) -> String {
    let at = |k: usize| (k as f64 - (n as f64 - 1.0) / 2.0) * 100.0;
    let end = at(n - 1) + 100.0;
    let main = |i: usize| i % 3 == 1;
    let mut text = String::from("name = \"measured grid\"\n");
    for i in 0..n {
        let (kind, speed) = if main(i) { ("main", 50) } else { ("side", 30) };
        text += &format!(
            "[[street]]\nname = \"V{i}\"\nkind = \"{kind}\"\nfrom = [{x:?}, {:?}]\nto = [{x:?}, {end:?}]\n\
             lanes = 1\nspeed_kmh = {speed}\n",
            -end,
            x = at(i)
        );
    }
    for j in 0..n {
        text += &format!(
            "[[street]]\nname = \"H{j}\"\nkind = \"side\"\nfrom = [{:?}, {z:?}]\nto = [{end:?}, {z:?}]\n\
             lanes = 1\nspeed_kmh = 30\n",
            -end,
            z = at(j)
        );
    }
    for i in 0..n {
        for j in 0..n {
            let (control, minor) = if main(i) {
                (["stop", "give_way"][j % 2], format!("H{j}"))
            } else if i % 3 == 0 && j % 3 == 0 {
                ("signals", format!("H{j}"))
            } else if (i + j) % 2 == 0 {
                ("give_way", format!("V{i}"))
            } else {
                ("give_way", format!("H{j}"))
            };
            text += &format!(
                "[[junction]]\nat = [{:?}, {:?}]\ncontrol = \"{control}\"\nminor = [\"{minor}\"]\n",
                at(i),
                at(j)
            );
        }
    }
    text
}

/// `measured_grid(n)` with `lanes` lanes each way on its main roads (T-2229).
fn measured_grid_with(n: usize, lanes: usize) -> String {
    let mut main = false;
    let mut text = String::new();
    for line in measured_grid(n).lines() {
        if line.starts_with("kind = ") {
            main = line == "kind = \"main\"";
        }
        if main && line == "lanes = 1" {
            text += &format!("lanes = {lanes}\n");
        } else {
            text += line;
            text += "\n";
        }
    }
    text
}

/// T-2105, a measurement and not a test (slice 4, step 6; experiment 3 of the audience and architecture report): how
/// long one step of the traffic takes without a screen, and the physics step after it, with 100, 500 and 2,000
/// vehicles driving on a generated grid (`measured_grid`) and no player's car. Run by hand, in the release build, from
/// the repository's root: `nix develop --command cargo test --release --manifest-path driving-simulator/Cargo.toml -p
/// sim-core --lib one_step_of_the_traffic_measured -- --ignored --nocapture`.
///
/// Per size: the shipped traffic data with its two arrival rates doubled in memory and no parked cars; the vehicles
/// arrive until the count driving reaches the target, which is then held for a settling minute and through the 10,800
/// steps (three simulated minutes) measured. The count is held by the arrivals' clocks: while it is at the target,
/// every entry's next arrival waits a step (delayed, never dropped, as a blocked entry delays one: rule 2). The lights
/// change as in the simulation: they are a function of the tick `Run` passes. Timed with `Instant`: `Traffic::step`
/// alone, and the physics step after it; nothing else.
///
/// The grids grow with the count (10, 24 and 72 streets each way): a driver heads for the nearest way out after the
/// data's six junctions, so the vehicles keep to the streets near the edge, and a grid holds them in proportion to its
/// edge. The numbers are those of traffic that flows: for each size the test prints how many vehicles entered and left
/// while measured, the share standing, how many wait at the entries, the longest time on the road and the step's
/// median in each third of the stretch, so each run shows whether its traffic still flowed.
#[test]
#[ignore]
fn one_step_of_the_traffic_measured_for_100_500_and_2000_vehicles() {
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
    /// The settling steps, then the steps measured, per size.
    const SETTLE: usize = 3_600;
    const STEPS: usize = 10_800;
    /// The value at percentile `p` of sorted times (nearest rank), in milliseconds.
    fn at(sorted: &[Duration], p: usize) -> f64 {
        sorted[(sorted.len() * p).div_ceil(100) - 1].as_secs_f64() * 1e3
    }
    /// Today's date (UTC), from the days since 1970 (H. Hinnant's civil-from-days).
    fn today() -> String {
        let days = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64
            / 86_400
            + 719_468;
        let (era, day) = (days.div_euclid(146_097), days.rem_euclid(146_097));
        let year = (day - day / 1_460 + day / 36_524 - day / 146_096) / 365;
        let in_year = day - (365 * year + year / 4 - year / 100);
        let m = (5 * in_year + 2) / 153;
        let month = if m < 10 { m + 3 } else { m - 9 };
        let year = year + era * 400 + i64::from(month <= 2);
        format!("{year}-{month:02}-{:02}", in_year - (153 * m + 2) / 5 + 1)
    }
    let (mut rows, mut notes, mut outside) = (Vec::new(), Vec::new(), Vec::new());
    for (target, n, seed) in [
        (100, 10, 0x2105_0100u64),
        (500, 24, 0x2105_0500),
        (2_000, 72, 0x2105_2000),
    ] {
        let map =
            RoadMap::new(district_gen::generate_from_toml(&measured_grid(n)).unwrap()).unwrap();
        let network = map.network();
        let controlled = |control: fn(Control) -> bool| {
            network
                .junctions
                .iter()
                .filter(|j| {
                    j.connectors
                        .iter()
                        .any(|&c| control(network.connectors[c as usize].control))
                })
                .count()
        };
        let on_main = network
            .junctions
            .iter()
            .filter(|j| {
                j.connectors.iter().any(|&c| {
                    network.lanes[network.connectors[c as usize].from as usize].kind
                        == RoadKind::Main
                })
            })
            .count();
        let controls = format!(
            "{} junctions, {on_main} of them on the main roads: {} with lights, {} with a stop sign, {} with a give-way \
             line",
            network.junctions.len(),
            controlled(|c| matches!(c, Control::Signal(_))),
            controlled(|c| c == Control::Stop),
            controlled(|c| c == Control::GiveWay)
        );
        let data = grid_data();
        let rates = (data.arrivals.main_per_hour, data.arrivals.side_per_hour);
        let mut run = Run::new(&map, seed, data);
        let mut warm = 0;
        while run.traffic.len() < target {
            run.step(None);
            warm += 1;
            assert!(
                warm < 30 * 3_600,
                "{target} vehicles: not reached in 30 simulated minutes"
            );
        }
        for _ in 0..SETTLE {
            hold(&mut run, target);
            run.step(None);
        }
        eprintln!("{target} vehicles: measuring {STEPS} steps");
        let mut times = [Vec::with_capacity(STEPS), Vec::with_capacity(STEPS)];
        let (mut least, mut most, mut sum, mut standing) = (usize::MAX, 0, 0, 0);
        let (mut entered, mut left) = (0, 0);
        for _ in 0..STEPS {
            hold(&mut run, target);
            run.now += 1;
            let ctx = Ctx {
                map: run.map,
                tmap: &run.tmap,
                profile: &run.profile,
                road: &run.road,
                setup: &run.setup,
                player: None,
            };
            let start = Instant::now();
            let report = run.traffic.step(&ctx, run.now, &mut run.physics);
            let between = Instant::now();
            run.physics.step();
            let end = Instant::now();
            times[0].push(between - start);
            times[1].push(end - between);
            let count = run.traffic.len();
            (least, most, sum) = (least.min(count), most.max(count), sum + count);
            standing += run.traffic.cars.iter().filter(|car| car.v < REST).count();
            entered += report.entered.len();
            left += report.left.len();
        }
        eprintln!("{target} vehicles: measured");
        let mean = sum as f64 / STEPS as f64;
        // The traffic step's median in each third of the stretch, to show whether it drifts while measured.
        let thirds: Vec<String> = times[0]
            .chunks(STEPS / 3)
            .map(|third| {
                let mut third = third.to_vec();
                third.sort();
                format!("{:.3}", at(&third, 50))
            })
            .collect();
        let oldest = run.traffic.cars.iter().map(|car| car.entered).min();
        let grid = format!("{n} x {n}");
        notes.push(format!(
            "{target:>5} vehicles: {grid} streets, {controls}; seed {seed:#x}"
        ));
        notes.push(format!(
            "      arrivals {} and {} an hour per entry lane (main road, side street); the count reached after {warm} \
             steps, then held {SETTLE} steps before measuring",
            rates.0, rates.1
        ));
        notes.push(format!(
            "      while measured: {entered} entered, {left} left, {:.0} % of the vehicles standing, {} waiting at the \
             entries at the end; the longest on the road {:.0} s of the {:.0} s simulated; the traffic step's median \
             by thirds {} ms",
            standing as f64 * 100.0 / sum as f64,
            run.traffic.waiting(),
            oldest.map_or(0.0, |tick| (run.now - tick) as f64 * DT),
            run.now as f64 * DT,
            thirds.join(", ")
        ));
        let mut cells = format!("{target:>8}  {grid:>7}  {least:>5}-{most:<5}");
        for list in &mut times {
            list.sort();
            cells += &format!(
                "  {:>7.3} {:>7.3} {:>7.3} {:>8.3}",
                at(list, 50),
                at(list, 99),
                at(list, 100),
                at(list, 50) * 1e3 / mean
            );
        }
        rows.push(cells);
        if (least as f64) < 0.9 * target as f64 || most as f64 > 1.1 * target as f64 {
            outside.push(format!("{target}: {least} to {most}"));
        }
    }
    println!(
        "\nOne step of the traffic without a screen (T-2105): {STEPS} steps per size, times in ms, per vehicle in µs \
         (the median over the mean count)\n\
         {:>8}  {:>7}  {:<11}  {:^32}  {:^32}\n\
         {:>8}  {:>7}  {:<11}  {:>7} {:>7} {:>7} {:>8}  {:>7} {:>7} {:>7} {:>8}",
        "",
        "",
        "",
        "traffic step (Traffic::step)",
        "physics step (after it)",
        "target",
        "grid",
        "vehicles",
        "median",
        "99th %",
        "worst",
        "per veh.",
        "median",
        "99th %",
        "worst",
        "per veh."
    );
    for row in &rows {
        println!("{row}");
    }
    println!(
        "date {} (UTC); build profile {}; build {}",
        today(),
        if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        },
        crate::SIM_BUILD_ID
    );
    for note in &notes {
        println!("{note}");
    }
    assert!(
        outside.is_empty(),
        "the count left 10 % of its target: {outside:?}"
    );
}

/// T-2250: the standoff's turn goes only to a driver who can use it.
mod standoff_turn {
    use super::round2::{place_at_line, t_cycle};
    use super::*;

    /// The first tick the tests step, and the tick of their scenes' snapshots (`Run::step` adds one to `now` first).
    const T1: u64 = 10_001;

    /// The scene with a blocked exit, asserted on the snapshot of tick `now`, each failure at once: the player's car, its
    /// middle and corners outside every junction, on lane `lane` alone; every vehicle at rest within the stop zone of
    /// its line and not free; and the room after its path as `room` says for its identity, asked as `junction` asks.
    fn assert_scene(
        run: &Run,
        player: Player,
        lane: LaneId,
        now: u64,
        room: impl Fn(u64) -> bool,
        context: &str,
    ) {
        let config = &run.setup.config;
        let ctx = run.ctx(Some(player));
        let old = Snapshot::of(&run.traffic.cars, &ctx, now);
        let middle = Footprint {
            corners: player.outline,
        }
        .middle();
        assert!(
            std::iter::once(middle)
                .chain(player.outline)
                .all(|p| run.map.junction_at(p).is_none()),
            "scene: {context}: the player's car reaches into a junction"
        );
        let on: Vec<Link> = old
            .on
            .iter()
            .filter(|(_, list)| list.iter().any(|o| o.who == Who::Player))
            .map(|(&link, _)| link)
            .collect();
        assert!(
            on == [Link::Lane(lane)],
            "scene: {context}: the player's car is on {on:?}"
        );
        for (i, car) in old.cars.iter().enumerate() {
            let Some((k, _, d_line)) = next_path(run.map, car, config.gaps.decide_m) else {
                panic!(
                    "scene: {context}: car {} has no junction path ahead",
                    car.identity
                )
            };
            assert!(
                car.v < REST && d_line <= config.gaps.stop_zone_m && !old.free[i],
                "scene: {context}: car {} stands {d_line:.2} m before its line at {} m/s, free {}",
                car.identity,
                car.v,
                old.free[i]
            );
            let length = config.kinds[car.kind as usize].length_m;
            let got = room_after(&old, &ctx, car, i, k, length, now);
            assert!(
                got == room(car.identity),
                "scene: {context}: car {}'s room after its path is {got}",
                car.identity
            );
        }
    }

    /// Car 1 has waited longest but has no room. Both other drivers have waited long enough to take the turn.
    #[test]
    fn the_standoffs_turn_goes_by_wait_then_identity_among_eligible_drivers() {
        let map = district();
        let cycle = t_cycle(&map);
        let blocked = &map.network().connectors[cycle[0] as usize];
        let (centre, heading) = map.point_at(Link::Lane(blocked.to), 3.0 + 2.25);
        let player = standing(centre, heading);
        let mut run = Run::new(&map, 1, quiet());
        for (k, c) in cycle.into_iter().enumerate() {
            place_at_line(&mut run, k as u64 + 1, c, 2.0, 0.0);
        }
        // Visit car 3 before car 2 so keeping the first driver seen cannot resolve the tie.
        run.traffic.reverse_storage();
        run.traffic.set_waiting(1, Some(T1 - 360));
        run.traffic.set_waiting(3, Some(T1 - 300));
        for (wait, expected) in [(260, 3), (300, 2)] {
            run.traffic.set_waiting(2, Some(T1 - wait));
            let context = format!("car 2 waited {wait} ticks and car 3 waited 300");
            assert_scene(&run, player, blocked.to, T1, |id| id != 1, &context);
            let old = Snapshot::of(&run.traffic.cars, &run.ctx(Some(player)), T1);
            let winner = old
                .winner
                .get(&blocked.junction)
                .map(|&i| old.cars[i].identity);
            assert_eq!(winner, Some(expected), "{context}");
        }
    }

    fn conflicting_paths(
        run: &Run,
        conflicts: &[[ConnectorId; 2]],
    ) -> Option<[(u64, ConnectorId); 2]> {
        let mut paths = Vec::new();
        for car in &run.traffic.cars {
            let length = run.setup.config.kinds[car.kind as usize].length_m;
            for (link, _, _) in covered(run.map, car, length) {
                if let Link::Connector(c) = link {
                    paths.push((car.identity, c));
                }
            }
        }
        for &(a, ca) in &paths {
            for &(b, cb) in &paths {
                if a < b && conflicts.contains(&[ca.min(cb), ca.max(cb)]) {
                    return Some([(a, ca), (b, cb)]);
                }
            }
        }
        None
    }

    /// With its front 1 m into the exit lane, the 4.4 m car still occupies its path until its rear clears it.
    #[test]
    fn the_conflict_check_counts_a_path_until_the_rear_clears_it() {
        let map = district();
        let network = map.network();
        let [a, b, _] = t_cycle(&map);
        let junction = network.connectors[a as usize].junction;
        let conflicts = &network.junctions[junction as usize].conflicts;
        let route = |c: ConnectorId| route_to(&map, network.connectors[c as usize].from, c);
        for (front, expected) in [(1.0, Some([(1, a), (2, b)])), (4.4, None)] {
            let mut run = Run::new(&map, 1, quiet());
            run.place(1, route(a), 2, front, 0.0);
            run.place(2, route(b), 1, 1.0, 0.0);
            assert_eq!(
                conflicting_paths(&run, conflicts),
                expected,
                "front {front} m into the exit lane"
            );
        }
    }

    /// Rule 16 of the traffic, its seeded case. The class (rule 25): the standoff's turn given to a driver whom the
    /// turn cannot move. At the cycle of priority of the district's uncontrolled T-junction (`t_cycle`), three drivers
    /// stand 2 m before their lines, each giving way to the next. X stopped first, 180 to 239 ticks before the first
    /// tick stepped, so its 4 s are up within the first second; N stopped at least 30 ticks after X and at least 90
    /// before that tick; L at least 30 ticks after N. The player's car stands in X's exit lane, its rear 1.0 to 5.5 m
    /// in, so X has no room after its path. Three seeds, each giving the roles to the three paths in all six ways. For
    /// 30 s X stays at its line and no two of them are ever on conflicting paths. N wins the first turn exactly 4 s
    /// after its wait began, enters first and is followed by L.
    #[test]
    fn the_standoffs_turn_passes_a_driver_without_room_to_the_next_to_have_stopped() {
        let map = district();
        let network = map.network();
        let cycle = t_cycle(&map);
        let exits = cycle.map(|c| network.connectors[c as usize].to);
        assert!(
            exits[0] != exits[1] && exits[1] != exits[2] && exits[0] != exits[2],
            "scene: the cycle's paths {cycle:?} share an exit: {exits:?}"
        );
        let junction = network.connectors[cycle[0] as usize].junction;
        let conflicts = &network.junctions[junction as usize].conflicts;
        let mut failures = Vec::new();
        for seed in [0x5EED_2250u64, 0x5EED_2251, 0x5EED_2252] {
            let mut pick = Seeded(seed);
            for [x, n, l] in [
                [0, 1, 2],
                [0, 2, 1],
                [1, 0, 2],
                [1, 2, 0],
                [2, 0, 1],
                [2, 1, 0],
            ] {
                // Every draw first: the stops, in ticks before the first tick stepped, and the player's rear.
                let age_x = 180 + pick.below(60) as u64;
                let age_n = 90 + pick.below(age_x as usize - 119) as u64;
                let age_l = pick.below(age_n as usize - 29) as u64;
                let rear = 1.0 + 4.5 * pick.next();
                // Car k + 1 at the cycle's path k.
                let mut run = Run::new(&map, 1, quiet());
                run.now = T1 - 1;
                for (k, &c) in cycle.iter().enumerate() {
                    place_at_line(&mut run, k as u64 + 1, c, 2.0, 0.0);
                }
                for (k, age) in [(x, age_x), (n, age_n), (l, age_l)] {
                    run.traffic.set_waiting(k as u64 + 1, Some(T1 - age));
                }
                let (centre, heading) = map.point_at(Link::Lane(exits[x]), (rear + 2.25) as f32);
                let player = standing(centre, heading);
                let context = format!(
                    "seed {seed:#x}: X car {} on path {}, N car {} on {}, L car {} on {}, stopped {age_x}, {age_n} \
                     and {age_l} ticks before tick {T1}; the player's rear {rear:.2} m into lane {}",
                    x + 1,
                    cycle[x],
                    n + 1,
                    cycle[n],
                    l + 1,
                    cycle[l],
                    exits[x]
                );
                assert_scene(
                    &run,
                    player,
                    exits[x],
                    T1,
                    |identity| identity != x as u64 + 1,
                    &context,
                );
                let x_lane = Link::Lane(network.connectors[cycle[x] as usize].from);
                let n_up = T1 - age_n + 240;
                let mut first = [None; 3];
                let mut broken = None;
                for _ in 0..30 * 60 {
                    // The turn is decided before movement. Even an early winner takes time to reach its path.
                    let tick = run.now + 1;
                    if tick <= n_up {
                        let old = Snapshot::of(&run.traffic.cars, &run.ctx(Some(player)), tick);
                        let winner = old.winner.get(&junction).map(|&i| old.cars[i].identity);
                        let expected = (tick == n_up).then_some(n as u64 + 1);
                        if winner != expected {
                            broken = Some(format!(
                                "at tick {tick} the winner is {winner:?}, expected {expected:?} (N due at {n_up})"
                            ));
                            break;
                        }
                    }
                    run.step(Some(player));
                    let on: Vec<(u64, Link)> =
                        run.traffic.positions().iter().map(|p| (p.0, p.1)).collect();
                    for &(identity, link) in &on {
                        if matches!(link, Link::Connector(_)) {
                            first[identity as usize - 1].get_or_insert(run.now);
                        }
                    }
                    if !on.contains(&(x as u64 + 1, x_lane)) {
                        broken = Some(format!(
                            "at tick {} X's front left its lane: {on:?}",
                            run.now
                        ));
                        break;
                    }
                    if let Some([(a, ca), (b, cb)]) = conflicting_paths(&run, conflicts) {
                        broken = Some(format!(
                            "at tick {} cars {a} and {b} are on conflicting paths {ca} and {cb}",
                            run.now
                        ));
                        break;
                    }
                }
                let (on_x, on_n, on_l) = (first[x], first[n], first[l]);
                let order = on_x.is_none()
                    && on_n.is_some_and(|t| t >= n_up && on_l.is_none_or(|u| u > t))
                    && on_l.is_some();
                if let Some(broken) = broken {
                    failures.push(format!("{context}: {broken}"));
                } else if !order {
                    failures.push(format!(
                        "{context}: first on a path at ticks X {on_x:?}, N {on_n:?}, L {on_l:?}; N's 4 s were up at \
                         tick {n_up}"
                    ));
                }
            }
        }
        assert!(
            failures.is_empty(),
            "{} of 18 cases failed:\n{}",
            failures.len(),
            failures.join("\n")
        );
    }

    /// Rule 16 of the traffic: a driver 2 m before the line of its straight path at the district's lights, at rest,
    /// held by red and then by amber, its wait begun 300 ticks before each snapshot, takes no turn: the junction has no
    /// winner. At rest it never goes on at amber, which needs it to reach its line before red at its speed.
    #[test]
    fn the_standoffs_turn_never_goes_to_a_driver_held_by_its_signal() {
        let map = district();
        let network = map.network();
        let c = path(&map, lane_ending_at(&map, LIGHTS_OUTER), Turn::Straight);
        let Control::Signal(group) = network.connectors[c as usize].control else {
            panic!("scene: path {c} has no light")
        };
        let junction = network.connectors[c as usize].junction;
        let config = quiet();
        let mut run = Run::new(&map, 1, config.clone());
        place_at_line(&mut run, 1, c, 2.0, 0.0);
        let mut failures = Vec::new();
        for light in [Light::Red, Light::Amber] {
            let tick = (10_000..30_000)
                .find(|&t| run.road.light(&map, &run.profile, group, t) == light)
                .unwrap();
            run.traffic.set_waiting(1, Some(tick - 300));
            let ctx = run.ctx(None);
            let old = Snapshot::of(&run.traffic.cars, &ctx, tick);
            let car = &old.cars[0];
            let d_line = next_path(&map, car, config.gaps.decide_m).map(|(_, _, d)| d);
            assert!(
                car.v < REST
                    && d_line.is_some_and(|d| d <= config.gaps.stop_zone_m)
                    && !old.free[0],
                "scene: at {light:?}, tick {tick}: the car {d_line:?} m before its line at {} m/s, free {}",
                car.v,
                old.free[0]
            );
            if let Some(&i) = old.winner.get(&junction) {
                failures.push(format!(
                    "at {light:?}, tick {tick}: car {} is the junction's winner",
                    old.cars[i].identity
                ));
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    /// Rule 16 of the traffic, on `round2`'s F5 scene: a driver 2 m before its stop line, at rest, its wait begun 300
    /// ticks before, gives way to the player's car standing on the main road with its front 0.95 m before its line.
    /// Before its stop is made the junction has no winner; once it is made, the driver is the junction's winner.
    #[test]
    fn the_standoffs_turn_goes_to_a_driver_at_a_stop_sign_once_its_stop_is_made() {
        let map = district();
        let network = map.network();
        let outer = lane_ending_at(&map, STOP_JUNCTION_OUTER);
        let straight = path(&map, outer, Turn::Straight);
        let q = (0..network.connectors.len() as u32)
            .find(|&q| {
                let p = &network.connectors[q as usize];
                p.control == Control::Stop
                    && p.turn == Turn::Straight
                    && network.junctions[p.junction as usize]
                        .conflicts
                        .contains(&[straight.min(q), straight.max(q)])
            })
            .unwrap();
        let junction = network.connectors[q as usize].junction;
        let conflicts = &network.junctions[junction as usize].conflicts;
        let config = quiet();
        let mut run = Run::new(&map, 1, config.clone());
        place_at_line(&mut run, 1, q, 2.0, 0.0);
        run.traffic.set_waiting(1, Some(T1 - 300));
        let (p, d) = map.point_at(Link::Lane(outer), map.length(Link::Lane(outer)) - 3.2);
        let player = player_at(&map, p, d, [0.0, 0.0]);
        let mut failures = Vec::new();
        for (stood, made) in [(0, false), (600, true)] {
            run.traffic.set(1, 0.0, Some(stood));
            let ctx = run.ctx(Some(player));
            let old = Snapshot::of(&run.traffic.cars, &ctx, T1);
            let seen = old.player.as_ref().and_then(|seen| seen.approach.as_ref());
            assert!(
                seen.is_some_and(|a| a.junction == junction
                    && a.paths
                        .iter()
                        .any(|&p| conflicts.contains(&[p.min(q), p.max(q)]))
                    && a.speed.abs() < REST
                    && a.distance <= config.gaps.stop_zone_m),
                "scene: stood {stood} ticks: the player's approach is {seen:?}"
            );
            let car = &old.cars[0];
            let d_line = next_path(&map, car, config.gaps.decide_m).map(|(_, _, d)| d);
            assert!(
                car.v < REST
                    && d_line.is_some_and(|d| d <= config.gaps.stop_zone_m)
                    && !old.free[0],
                "scene: stood {stood} ticks: the car {d_line:?} m before its line at {} m/s, free {}",
                car.v,
                old.free[0]
            );
            let winner = old.winner.get(&junction).map(|&i| old.cars[i].identity);
            if winner != made.then_some(1) {
                failures.push(format!(
                    "stood {stood} ticks (its stop {}made): the junction's winner is {winner:?}",
                    if made { "" } else { "not " }
                ));
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    /// Rule 16 of the traffic: at the cycle's junction, two drivers 2 m before their lines on paths that join one
    /// lane, at rest, their waits begun 300 and 290 ticks before the first tick stepped. The player's car stands in
    /// that lane, its rear 3.0 m in, so neither has room after its path, and neither takes the turn: the junction has
    /// no winner, no grant is given, and in 10 s neither front leaves its lane.
    #[test]
    fn where_every_waiting_driver_is_held_by_its_own_line_or_room_nobody_takes_the_turn() {
        let map = district();
        let network = map.network();
        let junction = network.connectors[t_cycle(&map)[0] as usize].junction;
        let paths = &network.junctions[junction as usize].connectors;
        let (a, b) = paths
            .iter()
            .flat_map(|&a| paths.iter().map(move |&b| (a, b)))
            .find(|&(a, b)| {
                let (pa, pb) = (
                    &network.connectors[a as usize],
                    &network.connectors[b as usize],
                );
                pa.from != pb.from
                    && pa.to == pb.to
                    && pa.control == Control::Uncontrolled
                    && pb.control == Control::Uncontrolled
            })
            .unwrap();
        let lane = network.connectors[a as usize].to;
        assert!(
            network.junctions[junction as usize]
                .conflicts
                .contains(&[a.min(b), a.max(b)]),
            "scene: paths {a} and {b} into lane {lane} do not conflict"
        );
        let mut run = Run::new(&map, 1, quiet());
        run.now = T1 - 1;
        place_at_line(&mut run, 1, a, 2.0, 0.0);
        place_at_line(&mut run, 2, b, 2.0, 0.0);
        run.traffic.set_waiting(1, Some(T1 - 300));
        run.traffic.set_waiting(2, Some(T1 - 290));
        let (centre, heading) = map.point_at(Link::Lane(lane), 3.0 + 2.25);
        let player = standing(centre, heading);
        let context = format!("paths {a} and {b} into lane {lane}, the player's rear 3.0 m in");
        assert_scene(&run, player, lane, T1, |_| false, &context);
        let mut failures = Vec::new();
        {
            let ctx = run.ctx(Some(player));
            let old = Snapshot::of(&run.traffic.cars, &ctx, T1);
            if let Some(&i) = old.winner.get(&junction) {
                failures.push(format!(
                    "at tick {T1} car {} is the junction's winner",
                    old.cars[i].identity
                ));
            }
        }
        let lanes = [
            (1, network.connectors[a as usize].from),
            (2, network.connectors[b as usize].from),
        ];
        'steps: for _ in 0..10 * 60 {
            run.step(Some(player));
            let positions = run.traffic.positions();
            for (identity, from) in lanes {
                let on = positions.iter().find(|p| p.0 == identity).map(|p| p.1);
                let granted = run.traffic.granted(identity);
                if granted.is_some() || on != Some(Link::Lane(from)) {
                    failures.push(format!(
                        "at tick {} car {identity} is on {on:?} with the grant {granted:?}",
                        run.now
                    ));
                    break 'steps;
                }
            }
        }
        assert!(failures.is_empty(), "{context}:\n{}", failures.join("\n"));
    }
}

/// T-2321, rule 13. Only changes of desired speed along the route can give a driver a new braking target.
mod anticipation {
    use super::*;
    use road_network::Beyond;

    const SEED: u64 = 0x2321;
    const V: f64 = 11.0;

    // The outer lane of M goes straight on and can turn right into S. Its neighbour stays at 45 km/h.
    const STREETS: &str = "name = \"anticipation\"\n\
        [[street]]\nname = \"M\"\nkind = \"main\"\nfrom = [-208.25, 0.0]\nto = [99.75, 0.0]\n\
        lanes = 2\nspeed_kmh = 45\none_way = true\n\
        [[street]]\nname = \"S\"\nkind = \"side\"\nfrom = [0.0, -100.0]\nto = [0.0, 100.0]\n\
        lanes = 1\nspeed_kmh = 30\n\
        [[junction]]\nat = [0.0, 0.0]\ncontrol = \"stop\"\nminor = [\"S\"]\n";

    enum Way {
        Straight,
        Right,
        RightWithCut,
    }

    fn neighbour(side: Beyond, scene: &str) -> LaneId {
        match side {
            Beyond::Lane {
                lane,
                same_direction: true,
            } => lane,
            _ => panic!("{scene}"),
        }
    }

    fn road(seed: u64, cuts: &[f32], limits: &[f32], way: Way) -> (RoadMap, Vec<Link>) {
        let scene = format!("scene: seed {seed:#x}, cuts {cuts:?}, limits {limits:?}");
        let plain =
            RoadMap::new(district_gen::generate_from_toml(STREETS).expect(&scene)).expect(&scene);
        let net = plain.network();
        let c = net
            .connectors
            .iter()
            .position(|p| {
                p.turn == Turn::Right
                    && net.lanes[p.from as usize].kind == RoadKind::Main
                    && net.lanes[p.to as usize].kind == RoadKind::Side
            })
            .expect(&scene);
        let path = &net.connectors[c];
        assert!(path.control == Control::Priority, "{scene}");
        let target = path.from;
        let source = neighbour(net.lanes[target as usize].left.beyond, &scene);
        for lane in [source, target] {
            assert!(net.lanes[lane as usize].previous.is_empty(), "{scene}");
            assert!(plain_next(&plain, lane).is_none(), "{scene}");
            assert!(
                (plain.length(Link::Lane(lane)) - 200.0).abs() < 1.0,
                "{scene}"
            );
        }

        let lines: Vec<_> = cuts.iter().map(|&s| across(&plain, target, s)).collect();
        let mut split = cut_across(net, &lines);
        assert!(limits.len() == cuts.len() + 1, "{scene}");
        assert!(
            split.lanes.len() == net.lanes.len() + 2 * cuts.len(),
            "{scene}"
        );
        let mut at = target;
        for (i, &limit) in limits.iter().enumerate() {
            let lane = &mut split.lanes[at as usize];
            lane.speed_limit_kmh = Some(limit);
            if i < cuts.len() {
                let [Link::Lane(next)] = lane.next.as_slice() else {
                    panic!("{scene}")
                };
                at = *next;
            }
        }
        let after = matches!(way, Way::RightWithCut);
        if after {
            let count = split.lanes.len();
            split = cut_across(&split, &[across(&plain, path.to, 5.0)]);
            assert!(split.lanes.len() == count + 2, "{scene}");
        }
        let map = RoadMap::new(split).expect(&scene);
        let path = &map.network().connectors[c];
        assert!(path.from == at && path.turn == Turn::Right, "{scene}");
        assert!(path.centre.len() > 2, "{scene}");
        let route = if matches!(way, Way::Straight) {
            straight_on(&map, target, 1)
        } else {
            let mut route = route_to(&map, target, c as ConnectorId);
            let mut out = path.to;
            while let Some(next) = plain_next(&map, out) {
                route.push(Link::Lane(next));
                out = next;
            }
            if after {
                assert!(out != path.to, "{scene}");
                assert!(map.length(Link::Lane(path.to)) == 5.0, "{scene}");
            }
            route
        };
        assert!(
            route.len() == limits.len() + 2 + usize::from(after),
            "{scene}"
        );
        (map, route)
    }

    fn at_progress(map: &RoadMap, route: &[Link], mut p: f64, seed: u64) -> (usize, f64) {
        for (step, &link) in route.iter().enumerate() {
            let length = link_length(map, link);
            if p <= length {
                return (step, p);
            }
            p -= length;
        }
        panic!("scene: seed {seed:#x}, progress past the route");
    }

    // Walk back from the event, then sum forward in the planner's order to check the exact distance.
    fn before_event(map: &RoadMap, route: &[Link], k: usize, d: f64) -> (usize, f64) {
        let mut step = k - 1;
        let mut s = link_length(map, route[step]) - d;
        while s < 0.0 {
            step -= 1;
            s += link_length(map, route[step]);
        }
        let mut distance = link_length(map, route[step]) - s;
        for &link in &route[step + 1..k] {
            distance += link_length(map, link);
        }
        assert!(
            distance.to_bits() == d.to_bits(),
            "scene: seed {SEED:#x}, {distance} m instead of {d} m"
        );
        (step, s)
    }

    fn query<'a>(
        map: &'a RoadMap,
        route: Vec<Link>,
        seed: u64,
        limits: &[f32],
        (step, s): (usize, f64),
    ) -> (Run<'a>, f64) {
        let scene = format!("scene: seed {seed:#x}, limits {limits:?}, route {route:?}");
        let mut run = Run::new(map, seed, quiet());
        let mut previous = None;
        for (&link, &limit) in route.iter().zip(limits) {
            let Link::Lane(id) = link else {
                panic!("{scene}")
            };
            let lane = &map.network().lanes[id as usize];
            let other = neighbour(lane.left.beyond, &scene);
            let source = &map.network().lanes[other as usize];
            assert!(neighbour(source.right.beyond, &scene) == id, "{scene}");
            assert!(map.length(link) == map.length(Link::Lane(other)), "{scene}");
            assert!(
                previous.is_none_or(|p| plain_next(map, p) == Some(other)),
                "{scene}"
            );
            assert!(
                plain_next(map, other).is_some() == plain_next(map, id).is_some(),
                "{scene}"
            );
            previous = Some(other);
            assert!(run.tmap.limit[other as usize] == 45.0 / 3.6, "{scene}");
            assert!(
                run.tmap.limit[id as usize] == f64::from(limit) / 3.6,
                "{scene}"
            );
        }
        run.place(1, route, step, s, V);
        let car = &run.traffic.cars[0];
        let d = car.driver;
        assert!(
            car.kind == 0 && d.speed_factor == 1.0 && d.accel == 1.8,
            "{scene}"
        );
        assert!(
            d.decel == 2.0 && d.time_gap == 1.5 && d.min_gap == 2.0,
            "{scene}"
        );
        let decide = run.setup.config.gaps.decide_m;
        assert!(next_path(map, car, decide).is_none(), "{scene}");
        let (accel, room, amber) = run.decide(None, 1);
        assert!(room.is_none() && amber.is_none(), "{scene}");
        (run, accel)
    }

    fn threshold(run: &Run) -> f64 {
        run.setup.config.driver.anticipation_share * run.traffic.cars[0].driver.decel
    }

    fn lane_speed(run: &Run, k: usize) -> f64 {
        let Link::Lane(lane) = run.traffic.cars[0].route[k] else {
            panic!("scene: seed {:#x}, expected lane at {k}", run.setup.seed);
        };
        run.tmap.limit[lane as usize]
    }

    #[test]
    fn an_unchanged_limit_after_a_cut_is_no_braking_event() {
        let mut differences = Vec::new();
        let mut check = |name: &str, cuts: &[f32], run: &Run, expected: f64, observed: f64| {
            let seed = run.setup.seed;
            let look = run.setup.config.driver.look_ahead_m;
            let car = &run.traffic.cars[0];
            assert!(
                next_path(run.map, car, look).is_none(),
                "scene: seed {seed:#x}"
            );
            if observed.to_bits() != expected.to_bits() {
                differences.push(format!(
                    "{name} seed {seed:#x} cuts {cuts:?}: expected {expected:?}, got {observed:?} m/s²"
                ));
            }
        };

        let mut cases = vec![("plain", SEED, vec![]), ("cut24", SEED, vec![24.0])];
        for (name, seed) in ["seed1", "seed2", "seed3", "seed4"]
            .into_iter()
            .zip(0x2321_0A01..=0x2321_0A04)
        {
            let mut rng = Seeded(seed);
            let cuts = [(2.0, 18.0), (21.0, 37.0), (40.0, 170.0)]
                .map(|(a, b)| (a + rng.next() * (b - a)) as f32);
            cases.push((name, seed, cuts.to_vec()));
        }
        let mut plain = 0.0;
        for (name, seed, cuts) in cases {
            let limits = vec![36.0; cuts.len() + 1];
            let (map, route) = road(seed, &cuts, &limits, Way::Straight);
            let front = at_progress(&map, &route, 20.0, seed);
            if name == "cut24" {
                assert!(
                    front == (0, 20.0) && link_length(&map, route[0]) - front.1 == 4.0,
                    "scene: seed {seed:#x}, cut at 24 m"
                );
            }
            let (run, a) = query(&map, route, seed, &limits, front);
            if cuts.is_empty() {
                plain = a;
                assert!(
                    (plain + 0.83538).abs() < 1e-9,
                    "scene: seed {seed:#x}, free acceleration {plain}"
                );
            }
            check(name, &cuts, &run, plain, a);
        }

        // At the exact end the step still belongs to the faster lane. The first lower target is at zero distance.
        for (name, cuts, limits) in [
            ("end", &[30.0][..], &[45.0, 25.0][..]),
            ("end33", &[30.0, 33.0], &[45.0, 25.0, 25.0]),
        ] {
            let (map, route) = road(SEED, cuts, limits, Way::Straight);
            let front = before_event(&map, &route, 1, 0.0);
            assert!(
                front == (0, 30.0) && front.1 == link_length(&map, route[0]),
                "scene: seed {SEED:#x}, {name}"
            );
            let (run, a) = query(&map, route, SEED, limits, front);
            if name == "end" {
                plain = a;
                assert!(
                    (plain - 0.720548352).abs() < 1e-9,
                    "scene: seed {SEED:#x}, free acceleration {plain}"
                );
            }
            check(name, cuts, &run, plain, a);
        }
        assert!(differences.is_empty(), "T-2321 mismatch: {differences:?}");
    }

    fn free(limit: f32, p: f64, expected: f64) -> f64 {
        let (map, route) = road(SEED, &[], &[limit], Way::Straight);
        let front = at_progress(&map, &route, p, SEED);
        let (_, a) = query(&map, route, SEED, &[limit], front);
        assert!(
            (a - expected).abs() < 1e-9,
            "scene: seed {SEED:#x}, free acceleration {a}"
        );
        a
    }

    #[test]
    fn a_lower_limit_ahead_is_braked_for_however_the_lane_is_cut() {
        let twin = free(36.0, 20.0, -0.83538);
        for (cuts, limits, k) in [
            (&[30.0][..], &[36.0, 25.0][..], 1),
            (&[24.0, 30.0], &[36.0, 36.0, 25.0], 2),
            (&[30.0, 35.0], &[36.0, 25.0, 25.0], 1),
        ] {
            let (map, route) = road(SEED, cuts, limits, Way::Straight);
            let front = before_event(&map, &route, k, 10.0);
            assert!(
                front == (0, 20.0) && link_length(&map, route[0]) == f64::from(cuts[0]),
                "scene: seed {SEED:#x}, cuts {cuts:?}"
            );
            let (run, a) = query(&map, route, SEED, limits, front);
            let t = lane_speed(&run, k);
            let needed = (V * V - t * t) / (2.0 * 10.0);
            assert!(
                needed > threshold(&run)
                    && -needed < twin
                    && (needed - 3.638734567901234).abs() < 1e-12,
                "scene: seed {SEED:#x}, cuts {cuts:?}"
            );
            assert_eq!(a.to_bits(), (-needed).to_bits(), "cuts {cuts:?}, got {a}");
        }
    }

    #[test]
    fn a_curve_ahead_is_braked_for_however_the_lane_is_cut() {
        let twin = free(36.0, 150.0, -0.83538);
        let mut plain = None;
        for (cuts, way) in [
            (&[][..], Way::Right),
            (&[180.0], Way::Right),
            (&[], Way::RightWithCut),
        ] {
            let limits = vec![36.0; cuts.len() + 1];
            let (map, route) = road(SEED, cuts, &limits, way);
            let k = limits.len();
            let Link::Connector(c) = route[k] else {
                panic!("scene: seed {SEED:#x}, missing turn")
            };
            let front = before_event(&map, &route, k, 50.0);
            assert!(front == (0, 150.0), "scene: seed {SEED:#x}, cuts {cuts:?}");
            let (run, a) = query(&map, route, SEED, &limits, front);
            let look = run.setup.config.driver.look_ahead_m;
            let cap = run.tmap.curve[c as usize];
            let needed = (V * V - cap * cap) / (2.0 * 50.0);
            let car = &run.traffic.cars[0];
            assert!(
                next_path(&map, car, look) == Some((k, c, 50.0)),
                "scene: seed {SEED:#x}, turn not in sight"
            );
            if car.route.len() > k + 2 {
                let added =
                    50.0 + link_length(&map, car.route[k]) + link_length(&map, car.route[k + 1]);
                assert!(
                    added < look
                        && lane_speed(&run, k + 1) == 30.0 / 3.6
                        && lane_speed(&run, k + 2) == 30.0 / 3.6,
                    "scene: seed {SEED:#x}, outgoing cut"
                );
            }
            assert!(
                cap.is_finite() && cap < 10.0 && needed > threshold(&run) && -needed < twin,
                "scene: seed {SEED:#x}, curve {cap}"
            );
            eprintln!("T-2321 curve {cap:?} m/s, demand {needed:?} m/s²");
            assert_eq!(a.to_bits(), (-needed).to_bits(), "cuts {cuts:?}, got {a}");
            let pair = (cap.to_bits(), a.to_bits());
            assert_eq!(pair, *plain.get_or_insert(pair));
        }
    }

    #[test]
    fn braking_that_needs_exactly_the_threshold_is_not_asked_for() {
        let twin = free(45.0, 12.5, 0.720548352);
        let limits = [45.0, 36.0];
        let (map, route) = road(SEED, &[30.0], &limits, Way::Straight);
        let front = before_event(&map, &route, 1, 17.5);
        assert!(front == (0, 12.5), "scene: seed {SEED:#x}, limit");
        let (run, a) = query(&map, route, SEED, &limits, front);
        let t = lane_speed(&run, 1);
        let needed = (V * V - t * t) / (2.0 * 17.5);
        assert!(
            needed.to_bits() == threshold(&run).to_bits(),
            "scene: seed {SEED:#x}, demand {needed}"
        );
        assert_eq!(a.to_bits(), twin.to_bits(), "expected {twin}, got {a}");
    }
}

/// The third reading of slice 4 (T-2088).
mod round3 {
    use super::*;

    /// Without signals, two lanes merging at a bend can have neither priority nor a difference in arrival time.
    #[test]
    fn tied_merging_drivers_take_turns_until_the_rear_is_clear() {
        let text = "name = \"merge\"\n\
            [[street]]\nname = \"A\"\nkind = \"main\"\nfrom = [-100.0, 0.0]\nto = [0.0, 0.0]\nlanes = 2\nspeed_kmh = 30\n\
            [[street]]\nname = \"B\"\nkind = \"main\"\nfrom = [0.0, 0.0]\nto = [0.0, 100.0]\nlanes = 1\nspeed_kmh = 30\n";
        let map = RoadMap::new(district_gen::generate_from_toml(text).unwrap()).unwrap();
        let [a, b] = map.network().junctions[0].conflicts[0];
        for seed in 1..=8 {
            let mut run = Run::new(&map, seed, quiet());
            assert!(
                run.tmap.giveway.conflicts(a).contains(&(b, Yield::Neither)),
                "seed {seed}"
            );
            let speed = if seed % 2 == 0 {
                0.0
            } else {
                Seeded(seed).next() * 5.0
            };
            let pair = if seed & 2 == 0 { [a, b] } else { [b, a] };
            for (id, path) in [(1, pair[0]), (2, pair[1])] {
                let before = if seed % 2 == 0 { 2.0 } else { 0.0 };
                round2::place_at_line(&mut run, id, path, before, speed);
            }
            let mut entered = [false; 2];
            for _ in 0..20 * 60 {
                if seed & 4 != 0 {
                    run.traffic.reverse_storage();
                }
                run.step(None);
                let mut inside = 0;
                for car in &run.traffic.cars {
                    let length = run.setup.config.kinds[car.kind as usize].length_m;
                    if covered(&map, car, length)
                        .iter()
                        .any(|(l, _, _)| matches!(l, Link::Connector(_)))
                    {
                        inside += 1;
                        entered[car.identity as usize - 1] = true;
                    }
                }
                assert!(inside <= 1, "seed {seed}, both merging at tick {}", run.now);
            }
            assert_eq!(entered, [true; 2], "seed {seed}");
        }
    }

    /// Keep a player just beyond the nearer crossing. The driver stops outside and goes when it clears.
    fn blocked_crossing(map: &RoadMap, seed: u64, count: usize, before: f64) {
        let mut lanes = 0;
        let config = quiet();
        let tmap = TrafficMap::new(map, &Profile::from_toml(PROFILE).unwrap(), &config).unwrap();
        let mut pick = Seeded(seed);
        for (lane, spans) in tmap.crossings.iter().enumerate() {
            if spans.len() != count {
                continue;
            }
            lanes += 1;
            let &(start, end) = spans.iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
            let link = Link::Lane(lane as LaneId);
            let (centre, heading) = map.point_at(link, (end + 2.75 + pick.next()) as f32);
            let player = standing(centre, heading);
            for kind in 0..config.kinds.len() {
                let mut run = Run::new(map, seed, config.clone());
                let v = if before == 0.0 { 0.0 } else { 4.0 };
                run.place_kind(1, kind as u8, vec![link], 0, start - before, v);
                for _ in 0..5 * 60 {
                    run.step(Some(player));
                    let front = run.traffic.cars[0].s;
                    assert!(
                        front <= start,
                        "seed {seed}, lane {lane}, kind {kind}, tick {}: {front} past {start}",
                        run.now
                    );
                }
                for _ in 0..3 * 60 {
                    run.step(None);
                }
                assert!(
                    run.traffic.cars[0].s > start,
                    "seed {seed}, lane {lane}, still held"
                );
            }
        }
        assert!(lanes >= 2, "seed {seed}, expected both directions");
    }

    #[test]
    fn distinct_crossings_are_kept_in_both_directions() {
        for seed in 1..=4 {
            let x = 95 + Seeded(seed).below(20);
            let text = format!("{DISTRICT}\n[[crossing]]\nat = [{x}.0, -400.0]\n");
            let map = RoadMap::new(district_gen::generate_from_toml(&text).unwrap()).unwrap();
            blocked_crossing(&map, seed, 2, 10.0);
        }
    }

    #[test]
    fn a_standing_front_at_the_crossing_waits_for_room() {
        blocked_crossing(&district(), 0x5EED_2088, 1, 0.0);
    }

    #[test]
    fn the_collider_check_sees_a_shape_displaced_on_its_body() {
        let map = district();
        for seed in 1..=12 {
            let mut run = Run::new(&map, seed, quiet());
            let mut pick = Seeded(seed);
            let link = Link::Lane(lane_ending_at(&map, STOP_JUNCTION_OUTER));
            run.place(1, vec![link], 0, 10.0 + pick.next(), 0.0);
            run.step(None);
            let body = run.traffic.body_of(1);
            let handle = run.physics.bodies[body].colliders()[0];
            let pose = *run.physics.colliders[handle].position();
            for amount in [0.0001, 0.01] {
                let mut changed = pose;
                match seed % 3 {
                    0 => changed.translation.x += amount,
                    1 => changed.translation.y += amount,
                    _ => changed.rotation = Rotation::from_rotation_y(amount) * pose.rotation,
                }
                run.physics.colliders[handle].set_position(changed);
                let error = run
                    .traffic
                    .collider_mismatch(&map, &run.setup.config, &run.physics)[0]
                    .1;
                assert_eq!(
                    error > 1e-3,
                    amount > 1e-3,
                    "seed {seed}, change {amount}, error {error}"
                );
            }
        }
    }
}
