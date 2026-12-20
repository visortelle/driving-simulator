//! sim-core: the driving simulation. It advances in fixed steps; the integer tick counter is its only time. The
//! whole state (configuration, tick, random source, events, physics, the car, its switches) serialises into a
//! snapshot, so a run resumed from a snapshot continues exactly like the uninterrupted run. No Godot, no input or
//! output, no threads, no wall clock, no global state.

mod controls;
mod drawn;
mod drivetrain;
mod event;
mod exercise;
mod fmath;
mod input;
mod judge;
mod profile;
mod replay;
mod rng;
mod road;
pub mod route;
mod rules;
mod snapshot;
mod street;
pub mod traffic;
mod traffic_data;
mod traffic_map;
mod vehicle;
mod world;

use std::sync::Arc;

use rapier3d::prelude::PhysicsWorld;
use serde::{Deserialize, Serialize};

pub use controls::{ControlsView, Indicator, Lights, Wipers};
pub use drawn::{Drawn, DrawnAxle, DrawnLamp, DrawnPart, LampKind, Role};
pub use drivetrain::{DrivetrainView, EngineAtStart, EngineLamps, Gear, StarterRefusal};
pub use event::Event;
pub use exercise::{
    CONE_HEIGHT, Compass, Cone, Exercise, Goal, Kerb, PARKED_CAR_HEIGHT, Rect, Side, TrafficChoice,
    traffic_of,
};
pub use input::{Input, Lever, Look, PEDAL_FULL, Presses, STEER_FULL, pedal_from_fraction};
pub use judge::{AttemptView, Fault, RouteView};
pub use profile::{AmberRule, DefaultSpeeds, DrivingSide, Profile};
pub use replay::{KEY_FRAME_INTERVAL, Recorder, Replay, ReplayError};
/// The road network the simulation reads, and its lane matching.
pub use road_network;
pub use road_network::{Light, Location, RoadMap};
pub use rules::{FaultKind, Manoeuvre, Rules, Score, Tier};
pub use snapshot::{SIM_BUILD_ID, SnapshotError, fnv1a64};
pub use traffic::{TrafficConfig, TrafficSetup, TrafficView};
pub use vehicle::TrailerParams;
pub use vehicle::{
    Cab, ControlParams, Drive, Mirror, Selector, VehicleClass, VehicleParams, VehicleView,
    WheelView, body_box,
};

use controls::Controls;
use judge::{Judge, Moment};
use rng::Rng;
use road::RoadState;
use street::Streets;
use vehicle::Vehicle;

/// Simulation steps per simulated second.
pub const TICKS_PER_SECOND: u32 = 60;
/// Length of one step in seconds.
pub const DT: f32 = 1.0 / TICKS_PER_SECOND as f32;
/// The largest tick a real run can hold: 2^62 ticks are over two billion years at 60 per second. Snapshots and
/// replays beyond it are damaged files and refused, which also keeps every sum of ticks far from overflowing.
pub const MAX_TICK: u64 = 1 << 62;

/// What a simulation is created from. Saved inside every snapshot, so a snapshot restores on its own, except for
/// the road network, which is too large to repeat in every key frame: the configuration names it by its
/// fingerprint, and it is given beside the snapshot (a `RoadMap`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SimConfig {
    pub vehicle: VehicleParams,
    /// The exercise driven: its geometry, its start pose (where a reset puts the car too), goal and limits.
    pub exercise: Exercise,
    /// The rules preset the drive is judged with.
    pub rules: Rules,
    /// The streets driven on, if any.
    pub world: Option<WorldConfig>,
}

fn class_key(class: VehicleClass) -> &'static str {
    match class {
        VehicleClass::Car => "car",
        VehicleClass::Van => "van",
        VehicleClass::Truck => "truck",
        VehicleClass::TractorUnit => "tractor_unit",
    }
}

impl SimConfig {
    /// Parse a preset for a drive. Name the driven class even in errors from the car table.
    /// Setup and restore check that the vehicle can satisfy the chosen groups.
    pub fn rules_from_toml(vehicle: &VehicleParams, text: &str) -> Result<Rules, String> {
        Rules::from_toml(text).map_err(|why| Self::rules_error(vehicle, why))
    }

    fn rules_error(vehicle: &VehicleParams, why: String) -> String {
        format!("driven class {}: {why}", class_key(vehicle.class))
    }

    fn check(&self, map: Option<&RoadMap>) -> Result<(), String> {
        self.vehicle.check()?;
        self.exercise.check()?;
        self.rules
            .check()
            .map_err(|why| Self::rules_error(&self.vehicle, why))?;
        let drive = self.drive_rules();
        for manoeuvre in Manoeuvre::ALL {
            if let Some(index) = drive
                .groups(manoeuvre)
                .position(|mut group| group.next().is_none())
            {
                let class = class_key(self.vehicle.class);
                let source = if drive.table.is_some() {
                    format!("observation.{class}")
                } else {
                    "observation".to_owned()
                };
                return Err(format!(
                    "{}: driven class {class}, {source}.{}, group {} has no available look",
                    self.rules.id(),
                    manoeuvre.key(),
                    index + 1
                ));
            }
        }
        check_world(self, map)
    }

    fn drive_rules(&self) -> DriveRules<'_> {
        let o = &self.rules.observation;
        let table = match self.vehicle.class {
            VehicleClass::Car => None,
            VehicleClass::Van => o.van.as_ref(),
            VehicleClass::Truck => o.truck.as_ref(),
            VehicleClass::TractorUnit => o.tractor_unit.as_ref(),
        };
        DriveRules {
            preset: &self.rules,
            vehicle: &self.vehicle,
            table,
        }
    }
}

/// A view of this drive's preset. Only the original tables and input memory are saved.
#[derive(Clone, Copy)]
struct DriveRules<'a> {
    preset: &'a Rules,
    vehicle: &'a VehicleParams,
    table: Option<&'a rules::ObservationTable>,
}

impl<'a> DriveRules<'a> {
    fn groups(
        self,
        manoeuvre: Manoeuvre,
    ) -> impl Iterator<Item = impl Iterator<Item = Look> + 'a> + 'a {
        self.preset
            .observation
            .groups(self.table, manoeuvre)
            .iter()
            .map(move |group| {
                group
                    .iter()
                    .copied()
                    .filter(move |&look| self.vehicle.has_check(look))
            })
    }
}

/// A road network to drive on, by name and content fingerprint, with the rules profile of its country.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorldConfig {
    pub network: String,
    pub fingerprint: u64,
    pub profile: Profile,
    /// The other drivers (slice 4): their data and the drive's traffic seed, or none.
    #[serde(default)]
    pub traffic: Option<TrafficSetup>,
}

impl WorldConfig {
    /// The configuration for driving on `map` under `profile`.
    pub fn new(map: &RoadMap, profile: Profile) -> WorldConfig {
        WorldConfig {
            network: map.network().name.clone(),
            fingerprint: map.fingerprint(),
            profile,
            traffic: None,
        }
    }
}

/// Where the car starts and where a reset puts it, on the ground plane.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartPose {
    pub x_m: f32,
    pub z_m: f32,
    /// 0 faces -z; positive angles turn to the right.
    pub heading_deg: f32,
}

pub struct Sim {
    state: State,
    /// The road network the configuration names, if any: read by every tick, never changed, not in snapshots.
    road: Option<Arc<RoadMap>>,
    /// With traffic: what it computes once from the network, the profile and its data (the give-way table among
    /// it); not in snapshots.
    traffic_map: Option<Arc<traffic::TrafficMap>>,
}

/// Everything that changes or matters while the simulation runs. Snapshots are this struct, complete.
#[derive(Serialize, Deserialize)]
struct State {
    config: SimConfig,
    seed: u64,
    tick: u64,
    rng: Rng,
    /// Events of the last tick.
    events: Vec<Event>,
    physics: PhysicsWorld,
    vehicle: Vehicle,
    /// Indicators, lights, wipers, horn, and where the driver looks.
    controls: Controls,
    /// The fault engine's attempt: the faults so far and what it remembers between ticks.
    judge: Judge,
    /// With a road network: the car's place on it and the signals' clocks.
    road: Option<RoadState>,
    /// With traffic: the other drivers and the parked cars (slice 4).
    #[serde(default)]
    traffic: Option<traffic::Traffic>,
}

impl State {
    /// What a decoded state must satisfy before the simulation runs it: everything a tick or a view relies on.
    fn check(&self, map: Option<&RoadMap>) -> Result<(), String> {
        self.config.check(map)?;
        if self.tick > MAX_TICK {
            return Err(format!("tick {} is beyond what any run reaches", self.tick));
        }
        let dt = self.physics.integration_parameters.dt;
        if dt != DT {
            return Err(format!("a step of {dt} s, this simulation steps {DT} s"));
        }
        self.vehicle.check(&self.config.vehicle, &self.physics)?;
        self.controls.check(self.tick)?;
        match (&self.road, map) {
            (Some(road), Some(map)) => road.check(map, self.tick)?,
            (None, None) => {}
            _ => return Err("the road state does not fit the configuration".to_string()),
        }
        self.judge.check(&self.config.exercise, self.tick)?;
        // A reset applies its input on the reset tick. Only the initial state has taken no steps.
        let steps = self.tick - self.judge.view().started_at.saturating_sub(1);
        self.vehicle
            .check_steps(&self.config.vehicle, &self.physics, steps)?;
        let setup = self
            .config
            .world
            .as_ref()
            .and_then(|world| world.traffic.as_ref());
        match (&self.traffic, setup, map) {
            (Some(traffic), Some(setup), Some(map)) => {
                let world = self
                    .config
                    .world
                    .as_ref()
                    .expect("traffic comes with a world");
                let tmap = traffic::TrafficMap::new(map, &world.profile, &setup.config)?;
                traffic.check(map, &tmap, &setup.config, &self.physics)?;
                // Once the route indices are safe to read, check the times the standoff measures against this clock.
                for (id, _, _, _, waiting, entered) in traffic.positions() {
                    if entered > self.tick
                        || waiting.is_some_and(|t| !(entered..=self.tick).contains(&t))
                    {
                        return Err(format!(
                            "vehicle {id} has an impossible entry or wait at tick {}",
                            self.tick
                        ));
                    }
                }
            }
            (None, None, _) => {}
            _ => return Err("the traffic does not fit the configuration".to_string()),
        }
        self.judge
            .check_streets(&self.config.exercise, map, self.tick)
    }
}

/// With traffic in the configuration: what it computes once from the network (refused without a network); a network
/// on which a driver would wait for ever is refused.
fn traffic_map(
    config: &SimConfig,
    map: Option<&RoadMap>,
) -> Result<Option<Arc<traffic::TrafficMap>>, String> {
    match (config.world.as_ref(), map) {
        (Some(world), Some(map)) => world
            .traffic
            .as_ref()
            .map(|setup| traffic::TrafficMap::new(map, &world.profile, &setup.config).map(Arc::new))
            .transpose(),
        _ => Ok(None),
    }
}

/// The configuration's world and the road network given must agree: both absent, or the network the world names;
/// an exercise that follows a route needs a network that has it.
fn check_world(config: &SimConfig, map: Option<&RoadMap>) -> Result<(), String> {
    if let Goal::Route { name } = &config.exercise.goal
        && map
            .and_then(|map| route::RoutePlan::new(map, name))
            .is_none()
    {
        return Err(format!(
            "the exercise follows the route {name:?}, which no road network given has"
        ));
    }
    match (&config.world, map) {
        (None, None) => Ok(()),
        (Some(world), Some(map)) if map.fingerprint() == world.fingerprint => world.profile.check(),
        (Some(world), Some(map)) => Err(format!(
            "the configuration drives on the road network {} ({:016x}); the one given is {:016x}",
            world.network,
            world.fingerprint,
            map.fingerprint()
        )),
        (Some(world), None) => Err(format!(
            "the configuration drives on the road network {}, and none is given",
            world.network
        )),
        (None, Some(_)) => {
            Err("a road network is given for a configuration without one".to_string())
        }
    }
}

impl Sim {
    /// A new simulation at tick 0, the car at the exercise's start, with no road network. Fails if the
    /// configuration's values are out of range or it names a road network.
    pub fn new(config: SimConfig, seed: u64) -> Result<Sim, String> {
        Sim::new_on(config, seed, None)
    }

    /// A new simulation on the road network the configuration names (or none).
    pub fn new_on(config: SimConfig, seed: u64, road: Option<Arc<RoadMap>>) -> Result<Sim, String> {
        config.check(road.as_deref())?;
        let mut physics = world::new_physics();
        let vehicle = Vehicle::new(&config.vehicle, &config.exercise.start, &mut physics);
        config.exercise.add_obstacles(&mut physics);
        // Fills the broad phase, so the wheels' first ray casts already see the ground.
        physics.detect_collisions(&(), &());
        let judge = Judge::new(&config.exercise, 0);
        let road_state = road.as_deref().map(|map| {
            let mut state = RoadState::new(map);
            let outline = vehicle.outline(&config.vehicle, &physics);
            state.update(map, middle(&outline), front(&outline));
            state
        });
        let traffic_map = traffic_map(&config, road.as_deref())?;
        let traffic = match (&traffic_map, &config.world, road.as_deref()) {
            (Some(tmap), Some(world), Some(map)) => {
                let setup = world
                    .traffic
                    .as_ref()
                    .expect("a traffic map comes with a setup");
                let traffic = traffic::Traffic::new(map, tmap, setup, &mut physics);
                physics.detect_collisions(&(), &());
                Some(traffic)
            }
            _ => None,
        };
        Ok(Sim {
            state: State {
                config,
                seed,
                tick: 0,
                rng: Rng::new(seed),
                events: Vec::new(),
                physics,
                vehicle,
                controls: Controls::default(),
                judge,
                road: road_state,
                traffic,
            },
            road,
            traffic_map,
        })
    }

    /// Restores a simulation, with no road network, from a snapshot made by [`Sim::snapshot`]. The decoded state is
    /// checked, so an edited or damaged file is refused instead of stopping the simulation at its next tick.
    pub fn from_snapshot(bytes: &[u8]) -> Result<Sim, SnapshotError> {
        Sim::from_snapshot_on(bytes, None)
    }

    /// Restores a simulation from a snapshot, on `road` if the snapshot names a road network: it must be that one.
    pub fn from_snapshot_on(
        bytes: &[u8],
        road: Option<Arc<RoadMap>>,
    ) -> Result<Sim, SnapshotError> {
        let (state, rules, world): (State, String, Option<u64>) = snapshot::decode(bytes)?;
        if rules != state.config.rules.id() {
            return Err(SnapshotError::Corrupt(format!(
                "the header names the rules preset {rules}, the state holds {}",
                state.config.rules.id()
            )));
        }
        if world != state.config.world.as_ref().map(|w| w.fingerprint) {
            return Err(SnapshotError::Corrupt(
                "the header names another road network than the state".to_string(),
            ));
        }
        // The road network given must be the one the snapshot names; none for a snapshot without one (review of
        // slice 3, round 1, F2).
        let road = match (world, road) {
            (None, None) => None,
            (Some(found), Some(map)) if map.fingerprint() == found => Some(map),
            (found, given) => {
                return Err(SnapshotError::World {
                    found,
                    given: given.map(|map| map.fingerprint()),
                });
            }
        };
        state
            .check(road.as_deref())
            .map_err(SnapshotError::Corrupt)?;
        let traffic_map =
            traffic_map(&state.config, road.as_deref()).map_err(SnapshotError::Corrupt)?;
        Ok(Sim {
            state,
            road,
            traffic_map,
        })
    }

    /// Advances one tick with the given input; the car is reset first if the input asks for it. The input is the
    /// tick's whole input: recording it (see `Recorder::record`) is enough to replay the tick.
    pub fn step(&mut self, input: Input) {
        let State {
            config,
            tick,
            rng,
            events,
            physics,
            vehicle,
            controls,
            judge,
            road,
            traffic,
            ..
        } = &mut self.state;
        // The tick this step completes: what the state shows afterwards, and the time of everything it records.
        let now = *tick + 1;
        events.clear();
        if input.reset {
            vehicle.reset(&config.vehicle, &config.exercise.start, physics);
            *controls = Controls::default();
            // A new attempt: the faults of the last one stay in the replay.
            *judge = Judge::new(&config.exercise, now);
            events.push(Event::Reset);
        }
        controls.apply(&input, now);
        vehicle.apply_input(&input, &config.vehicle, physics, events);
        controls.self_cancel(vehicle.steering(), &config.vehicle.controls);
        vehicle.update(&config.vehicle, physics);
        // The other drivers move from the state at the start of the tick, the player's car among it (rule 3), and
        // their boxes are where they will be when the physics steps.
        if let (Some(traffic), Some(tmap), Some(map), Some(world), Some(road)) = (
            traffic.as_mut(),
            self.traffic_map.as_deref(),
            self.road.as_deref(),
            config.world.as_ref(),
            road.as_ref(),
        ) && let Some(setup) = world.traffic.as_ref()
        {
            let outline = vehicle.outline(&config.vehicle, physics);
            let velocity = physics.bodies[vehicle.chassis()].linvel();
            let ctx = traffic::Ctx {
                map,
                tmap,
                profile: &world.profile,
                road,
                setup,
                player: Some(traffic::Player {
                    outline,
                    velocity: [velocity.x, velocity.z],
                    on: road.centre,
                }),
            };
            traffic.step(&ctx, now, physics);
        }
        // The car's velocity on the ground as it comes into the step: a contact the step meets is given this speed,
        // since the step's solver absorbs the impact (T-2098).
        let came_in = {
            let velocity = physics.bodies[vehicle.chassis()].linvel();
            [velocity.x, velocity.z]
        };
        physics.step();
        *tick = now;
        let view = vehicle.view(&config.vehicle, physics);
        let contacts = match traffic.as_mut() {
            Some(traffic) => traffic.contacts(physics, vehicle.chassis(), came_in),
            None => Vec::new(),
        };
        let outline = vehicle.outline(&config.vehicle, physics);
        if let (Some(road), Some(map)) = (road.as_mut(), self.road.as_deref()) {
            road.update(map, middle(&outline), front(&outline));
        }
        let moment = Moment {
            now,
            outline,
            centre: [view.position[0], view.position[2]],
            speed: view.forward_speed,
            steering: view.steering,
            selector: view.selector,
            brake: input.brake_fraction(),
            controls,
            contacts: &contacts,
        };
        let streets = match (&config.world, self.road.as_deref(), road.as_ref()) {
            (Some(world), Some(map), Some(road)) => Some(Streets {
                map,
                profile: &world.profile,
                road,
            }),
            _ => None,
        };
        judge.update(
            &moment,
            &config.exercise,
            config.drive_rules(),
            streets.as_ref(),
            rng,
            events,
        );
    }

    /// The other drivers and parked cars within the drawing radius of the player's car, nearest first.
    pub fn traffic_view(&self) -> Vec<TrafficView> {
        let (Some(traffic), Some(map), Some(world)) = (
            self.state.traffic.as_ref(),
            self.road.as_deref(),
            self.state.config.world.as_ref(),
        ) else {
            return Vec::new();
        };
        let Some(setup) = world.traffic.as_ref() else {
            return Vec::new();
        };
        let at = self.vehicle().position;
        traffic.view(map, &setup.config, [at[0], at[2]], traffic::VIEW_RADIUS_M)
    }

    /// The traffic's state, for tests and tools.
    pub fn traffic(&self) -> Option<&traffic::Traffic> {
        self.state.traffic.as_ref()
    }

    /// Number of ticks done since the start.
    pub fn tick(&self) -> u64 {
        self.state.tick
    }

    pub fn seed(&self) -> u64 {
        self.state.seed
    }

    pub fn config(&self) -> &SimConfig {
        &self.state.config
    }

    /// The ordered alternatives in each required group for this drive, excluding unavailable looks.
    pub fn observation_groups(&self, manoeuvre: Manoeuvre) -> Vec<Vec<Look>> {
        self.config()
            .drive_rules()
            .groups(manoeuvre)
            .map(Iterator::collect)
            .collect()
    }
    /// Events of the last tick.
    pub fn events(&self) -> &[Event] {
        &self.state.events
    }

    pub fn vehicle(&self) -> VehicleView {
        self.state
            .vehicle
            .view(&self.state.config.vehicle, &self.state.physics)
    }

    /// The faults of the current attempt, in the order raised.
    pub fn faults(&self) -> &[Fault] {
        self.state.judge.faults()
    }

    /// The current attempt: when it started, finished, and when the emergency stop's signal came.
    pub fn attempt(&self) -> AttemptView {
        self.state.judge.view()
    }

    /// On a route: the step the car is on and whether it is off the route.
    pub fn route(&self) -> Option<RouteView> {
        self.state.judge.route()
    }

    pub fn controls(&self) -> ControlsView {
        let state = &self.state;
        state
            .controls
            .view(state.tick, &state.config.vehicle.controls)
    }

    /// The complete state as bytes, with the build, the rules preset and the road network named in the header.
    pub fn snapshot(&self) -> Vec<u8> {
        let config = &self.state.config;
        snapshot::encode(
            &self.state,
            &config.rules.id(),
            config.world.as_ref().map(|world| world.fingerprint),
        )
    }

    /// Replaces the whole state with a snapshot's, on this simulation's road network. On error the simulation is
    /// left unchanged.
    pub fn restore(&mut self, bytes: &[u8]) -> Result<(), SnapshotError> {
        *self = Sim::from_snapshot_on(bytes, self.road.clone())?;
        Ok(())
    }

    /// The road network driven on, if any.
    pub fn road(&self) -> Option<&Arc<RoadMap>> {
        self.road.as_ref()
    }

    /// Where the car's centre is on the road network after the last tick: a lane, or a junction path.
    pub fn location(&self) -> Option<Location> {
        self.state.road.as_ref().and_then(|road| road.centre)
    }

    /// The speed limit where the car is, as it is judged: its lane's under the rules profile (in a junction, the
    /// lane's it came from), or the exercise's off the network.
    pub fn speed_limit_kmh(&self) -> f32 {
        let config = &self.state.config;
        let street = match (&config.world, self.road.as_deref(), &self.state.road) {
            (Some(world), Some(map), Some(road)) => self.state.judge.street_limit_kmh(&Streets {
                map,
                profile: &world.profile,
                road,
            }),
            _ => None,
        };
        street.unwrap_or(config.exercise.speed_limit_kmh)
    }

    /// The light of every signal group of the road network, in the order of its groups.
    pub fn lights(&self) -> Vec<Light> {
        let (Some(world), Some(map), Some(road)) = (
            &self.state.config.world,
            self.road.as_deref(),
            &self.state.road,
        ) else {
            return Vec::new();
        };
        (0..map.network().groups.len() as u32)
            .map(|group| road.light(map, &world.profile, group, self.state.tick))
            .collect()
    }

    /// A 64-bit hash of the complete state: equal states have equal hashes.
    pub fn state_hash(&self) -> u64 {
        snapshot::fnv1a64(&self.snapshot())
    }
}

/// How a message names a road network: "on the road network 0123456789abcdef", or "on no road network".
fn on_network(fingerprint: Option<u64>) -> String {
    match fingerprint {
        Some(fingerprint) => format!("on the road network {fingerprint:016x}"),
        None => "on no road network".to_string(),
    }
}

/// The middle of the car's outline on the ground.
fn middle(outline: &[[f32; 2]; 4]) -> [f32; 2] {
    let sum = outline
        .iter()
        .fold([0.0f32; 2], |s, p| [s[0] + p[0], s[1] + p[1]]);
    [sum[0] / 4.0, sum[1] / 4.0]
}

/// The middle of the car's front edge on the ground (the outline's first two corners).
fn front(outline: &[[f32; 2]; 4]) -> [f32; 2] {
    [
        (outline[0][0] + outline[1][0]) / 2.0,
        (outline[0][1] + outline[1][1]) / 2.0,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    mod observations;
    mod starting;

    use crate::drivetrain::Drivetrain;

    pub(super) fn sedan() -> SimConfig {
        let text = include_str!("../../../data/vehicles/sedan.toml");
        let exercise = include_str!("../../../data/exercises/free.toml");
        let rules = include_str!("../../../data/rules/presets/default.toml");
        SimConfig {
            vehicle: VehicleParams::from_toml(text).unwrap(),
            exercise: Exercise::from_toml(exercise).unwrap(),
            rules: Rules::from_toml(rules).unwrap(),
            world: None,
        }
    }

    fn manual() -> SimConfig {
        let text = include_str!("../tests/vehicles/manual.toml");
        SimConfig {
            vehicle: VehicleParams::from_toml(text).unwrap(),
            ..sedan()
        }
    }

    /// Which wheels share an engine's force is read from the body's place in the tick itself, which a snapshot holds:
    /// a car falling from one side's wheels onto the other's, its clutch slipping, goes on from a snapshot the same.
    #[test]
    fn a_car_restored_while_its_wheels_land_goes_on_the_same() {
        let first = |clutch| Input {
            throttle: PEDAL_FULL / 2,
            clutch: pedal_from_fraction(clutch),
            lever: Lever::Slot1,
            ..Input::default()
        };
        let mut sim = Sim::new(manual(), 1).unwrap();
        for _ in 0..60 {
            sim.step(first(1.0));
        }
        sim.step(first(0.6));
        let view = sim.vehicle().drivetrain;
        assert!(view.running && !view.held && view.direction == 1.0);
        // Rolled about its forward axis and raised, so that the wheels of its left side hang.
        let body = &mut sim.state.physics.bodies[sim.state.vehicle.chassis()];
        let (sin, cos) = fmath::sin_cos(-0.15 / 2.0);
        let at = body.translation() + rapier3d::prelude::Vector::new(0.0, 0.15, 0.0);
        let turned = rapier3d::prelude::Rotation::from_xyzw(0.0, 0.0, sin, cos);
        body.set_position(rapier3d::prelude::Pose::from_parts(at, turned), true);
        sim.step(first(0.6));
        let wheels = sim.vehicle().wheels;
        assert!(!wheels[0].in_contact && wheels[1].in_contact);

        let mut restored = Sim::from_snapshot(&sim.snapshot()).unwrap();
        for tick in 0..120 {
            sim.step(first(0.6));
            restored.step(first(0.6));
            assert_eq!(sim.snapshot(), restored.snapshot(), "tick {tick} after it");
        }
        assert!(sim.vehicle().wheels.iter().all(|wheel| wheel.in_contact));
    }

    #[test]
    fn the_random_source_position_survives_a_snapshot() {
        let mut sim = Sim::new(sedan(), 7).unwrap();
        for _ in 0..5 {
            sim.state.rng.next_u64();
        }
        let mut restored = Sim::from_snapshot(&sim.snapshot()).unwrap();
        let expected: Vec<u64> = (0..3).map(|_| sim.state.rng.next_u64()).collect();
        let got: Vec<u64> = (0..3).map(|_| restored.state.rng.next_u64()).collect();
        assert_eq!(got, expected);
        // And the hash sees the position: one more draw changes it.
        let before = restored.state_hash();
        restored.state.rng.next_u64();
        assert_ne!(restored.state_hash(), before);
    }

    #[test]
    fn a_configuration_with_bad_values_is_refused_at_creation_and_in_a_snapshot() {
        let mut config = sedan();
        config.vehicle.body.mass_kg = f32::NAN;
        assert!(Sim::new(config, 1).is_err());

        let mut sim = Sim::new(sedan(), 1).unwrap();
        let good = sim.snapshot();
        sim.state.config.vehicle.body.mass_kg = f32::NAN;
        let edited = sim.snapshot();
        assert!(matches!(
            Sim::from_snapshot(&edited),
            Err(SnapshotError::Corrupt(_))
        ));
        let mut other = Sim::from_snapshot(&good).unwrap();
        assert!(other.restore(&edited).is_err());
        assert_eq!(other.snapshot(), good);
    }

    /// Review of slice 3, round 3, F6: a snapshot whose street memory names a lane the network does not have is
    /// refused on restore, before the simulation runs a tick of it, and the running simulation is kept.
    #[test]
    fn a_snapshot_remembering_a_lane_not_in_the_network_is_refused() {
        let text = include_str!("../../../data/worlds/district.toml");
        let map = Arc::new(RoadMap::new(district_gen::generate_from_toml(text).unwrap()).unwrap());
        let profile = include_str!("../../../data/rules/countries/generic-right.toml");
        let config = SimConfig {
            exercise: Exercise::from_toml(include_str!("../../../data/exercises/district.toml"))
                .unwrap(),
            world: Some(WorldConfig::new(&map, Profile::from_toml(profile).unwrap())),
            ..sedan()
        };
        let mut sim = Sim::new_on(config, 1, Some(map.clone())).unwrap();
        let good = sim.snapshot();
        sim.state.judge.street_mut().damage_straddle(u32::MAX);
        let damaged = sim.snapshot();
        assert!(matches!(
            Sim::from_snapshot_on(&damaged, Some(map.clone())),
            Err(SnapshotError::Corrupt(_))
        ));
        let mut running = Sim::from_snapshot_on(&good, Some(map)).unwrap();
        assert!(running.restore(&damaged).is_err());
        assert_eq!(running.snapshot(), good);
    }

    fn district_with_traffic(seed: u64) -> (Arc<RoadMap>, Sim) {
        let text = include_str!("../../../data/worlds/district.toml");
        let map = Arc::new(RoadMap::new(district_gen::generate_from_toml(text).unwrap()).unwrap());
        let profile = include_str!("../../../data/rules/countries/generic-right.toml");
        let mut world = WorldConfig::new(&map, Profile::from_toml(profile).unwrap());
        world.traffic = Some(TrafficSetup {
            config: TrafficConfig::from_toml(include_str!("../../../data/traffic/default.toml"))
                .unwrap(),
            seed,
        });
        let config = SimConfig {
            exercise: Exercise::from_toml(include_str!("../../../data/exercises/district.toml"))
                .unwrap(),
            world: Some(world),
            ..sedan()
        };
        let mut sim = Sim::new_on(config, 1, Some(map.clone())).unwrap();
        for _ in 0..1200 {
            sim.step(Input::default());
        }
        (map, sim)
    }

    /// Round 2, F7 and round 3: refuse traffic whose references or entry time cannot belong to this drive.
    #[test]
    fn a_snapshot_with_traffic_the_data_does_not_fit_is_refused() {
        let (map, sim) = district_with_traffic(7);
        let good = sim.snapshot();
        for what in [
            "parked kind",
            "parked colour",
            "car colour",
            "future entry",
            "extra entry",
            "entry lane",
            "waiting kind",
        ] {
            let mut damaged = Sim::from_snapshot_on(&good, Some(map.clone())).unwrap();
            damaged.state.traffic.as_mut().unwrap().damage(what);
            assert!(
                matches!(
                    Sim::from_snapshot_on(&damaged.snapshot(), Some(map.clone())),
                    Err(SnapshotError::Corrupt(_))
                ),
                "{what}: accepted"
            );
        }
    }

    #[test]
    fn round3_a_saved_wait_belongs_between_entry_and_the_saved_tick() {
        let seed = 7;
        let (map, mut sim) = district_with_traffic(seed);
        let good = sim.snapshot();
        let tick = sim.tick();
        let cars = sim.state.traffic.as_ref().unwrap().positions();
        assert!(!cars.is_empty(), "seed {seed}");
        for (id, _, _, _, _, entered) in cars {
            let mut changed = Sim::from_snapshot_on(&good, Some(map.clone())).unwrap();
            for since in [
                entered,
                entered.midpoint(tick),
                tick,
                tick + 60,
                tick + 1,
                entered - 1,
            ] {
                let traffic = changed.state.traffic.as_mut().unwrap();
                traffic.set_waiting(id, Some(since));
                let saved = changed.snapshot();
                if (entered..=tick).contains(&since) {
                    assert!(
                        Sim::from_snapshot_on(&saved, Some(map.clone())).is_ok(),
                        "seed {seed}, wait {since}"
                    );
                } else {
                    assert!(
                        matches!(sim.restore(&saved), Err(SnapshotError::Corrupt(_))),
                        "seed {seed}, entry {entered}, tick {tick}, accepted wait {since}"
                    );
                    assert_eq!(sim.snapshot(), good, "seed {seed}, wait {since}");
                }
            }
        }
    }

    /// Decodable but unusable states, each of which would panic at the next tick or view: refused on restore,
    /// and the running simulation is kept.
    #[test]
    fn a_snapshot_the_simulation_cannot_run_is_refused() {
        /// What a damage is called, and the damage.
        type Damage = (&'static str, fn(&mut State));
        let good = Sim::new(sedan(), 1).unwrap().snapshot();
        let damaged = |damage: fn(&mut State)| {
            let mut sim = Sim::from_snapshot(&good).unwrap();
            damage(&mut sim.state);
            sim.snapshot()
        };
        let cases: [Damage; 9] = [
            ("an exercise line turned inside out", |state| {
                state.config.exercise.markings.push(Rect {
                    x0: 1.0,
                    z0: 0.0,
                    x1: 0.0,
                    z1: 1.0,
                });
            }),
            ("a tick beyond what any run reaches", |state| {
                state.tick = MAX_TICK + 1;
            }),
            ("a car moving at an undefined speed", |state| {
                let body = &mut state.physics.bodies[state.vehicle.chassis()];
                body.set_linvel(rapier3d::prelude::Vector::new(f32::NAN, 0.0, 0.0), false);
            }),
            ("the car's body removed from the physics world", |state| {
                state.physics.remove_body(state.vehicle.chassis());
            }),
            ("another step length", |state| {
                state.physics.integration_parameters.dt = 1.0 / 30.0;
            }),
            ("a look remembered from after the current tick", |state| {
                state.controls.apply(
                    &Input {
                        look: Look::LeftMirror,
                        ..Input::default()
                    },
                    5,
                );
            }),
            ("a car without wheels", |state| {
                state.vehicle.remove_wheels();
            }),
            ("an automatic's engine at a speed", |state| {
                state.vehicle.drivetrain_mut().set_engine_speed(80.0);
            }),
            ("an automatic with a lever", |state| {
                *state.vehicle.drivetrain_mut() =
                    Drivetrain::new(&manual().vehicle.drivetrain, EngineAtStart::Running);
            }),
        ];
        for (what, damage) in cases {
            let bytes = damaged(damage);
            assert!(
                matches!(Sim::from_snapshot(&bytes), Err(SnapshotError::Corrupt(_))),
                "accepted a snapshot with {what}"
            );
            let mut running = Sim::from_snapshot(&good).unwrap();
            assert!(running.restore(&bytes).is_err());
            assert_eq!(
                running.snapshot(),
                good,
                "restoring {what} changed the state"
            );
        }
    }
}
