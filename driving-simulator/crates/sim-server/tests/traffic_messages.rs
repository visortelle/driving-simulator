//! The vehicles near the player in the state messages (T-2099; rules 4, 18 and 20 of the system model). On the district
//! with the shipped traffic, a lockstep server drives the player's car among the other drivers: it stands in the main
//! road with a queue behind it, pulls away, turns into South street along its parked cars, stops there and drives on.
//! Then:
//! - every list sent is the list taken again from the state it came with, the traffic's vehicles stored in reverse
//!   and in an order picked by the seed: how the simulation stores its vehicles changes no list;
//! - a replay of the drive, played through another server, sends tick for tick the lists the drive sent;
//! - every list is what it says: within the drawing radius, nearest first, ties by identity, each road user once,
//!   with driving vehicles and parked cars among the lists;
//! - the welcome, which sends each kind's size once, gives every vehicle the size the simulation gives it;
//! - the measurement prints the size of a state message with 0, 50 and 200 vehicles near and of one record, and the
//!   lists' lengths along the drive.
//!
//! Each test prints its seed when it fails.

use std::sync::Arc;

use sim_core::traffic::{Traffic, VIEW_RADIUS_M};
use sim_core::{
    Exercise, Input, Presses, Profile, RoadMap, Rules, Sim, SimConfig, TrafficConfig, TrafficSetup,
    TrafficView, VehicleParams, WorldConfig,
};
use sim_protocol::{
    ClientMessage, Control, Indicator, NearVehicle, PROTOCOL_VERSION, ServerMessage, StateUpdate,
    encode,
};
use sim_server::{Host, Mode};

const SEDAN: &str = include_str!("../../../data/vehicles/sedan.toml");
const RULES: &str = include_str!("../../../data/rules/presets/default.toml");
const DISTRICT: &str = include_str!("../../../data/worlds/district.toml");
const PROFILE: &str = include_str!("../../../data/rules/countries/generic-right.toml");
const EXERCISE: &str = include_str!("../../../data/exercises/district.toml");
const TRAFFIC: &str = include_str!("../../../data/traffic/default.toml");

/// The drives' seeds: each is the drive's traffic seed and the simulation's.
const SEEDS: [u64; 2] = [0x5EED_2099_0001, 0x5EED_2099_0002];
/// The drive's length in ticks: past the moment the car drives on in South street.
const END: u64 = 4800;

/// The district, generated from its description as `./run.sh` does.
fn district() -> Arc<RoadMap> {
    Arc::new(RoadMap::new(district_gen::generate_from_toml(DISTRICT).unwrap()).unwrap())
}

/// The district's free drive with the shipped traffic, `seed` its traffic seed and the simulation's.
fn new_sim(map: &Arc<RoadMap>, seed: u64) -> Sim {
    let mut world = WorldConfig::new(map, Profile::from_toml(PROFILE).unwrap());
    world.traffic = Some(TrafficSetup {
        config: TrafficConfig::from_toml(TRAFFIC).unwrap(),
        seed,
    });
    let config = SimConfig {
        vehicle: VehicleParams::from_toml(SEDAN).unwrap(),
        exercise: Exercise::from_toml(EXERCISE).unwrap(),
        rules: Rules::from_toml(RULES).unwrap(),
        world: Some(world),
    };
    Sim::new_on(config, seed, Some(map.clone())).unwrap()
}

/// The player's drive of `crates/sim-core/tests/traffic_replay.rs`, the same for every seed. For 50 s the car stands
/// in D in the main road's outer lane, 15 m past where the lane enters the district: the vehicles that enter the lane
/// queue behind it. Then it pulls away, turns right into South street, stops there for 10 s and drives on.
fn drive(tick: u64) -> Input {
    let pedals = |throttle, brake, steer| Input::from_fractions(throttle, brake, steer, false);
    let mut input = match tick {
        0..3000 => pedals(0.0, 1.0, 0.0),
        3000..3200 => pedals(0.5, 0.0, 0.0),
        3200..3330 => pedals(0.0, 0.0, 0.0),
        3330..3390 => pedals(0.0, 0.25, 0.0),
        3390..3455 => pedals(0.0, 0.0, 0.0),
        3455..3685 => pedals(0.08, 0.0, 0.7),
        3685..3800 => pedals(0.2, 0.0, 0.0),
        3800..3900 => pedals(0.0, 0.4, 0.0),
        3900..4500 => pedals(0.0, 1.0, 0.0),
        4500..4700 => pedals(0.3, 0.0, 0.0),
        _ => pedals(0.0, 0.0, 0.0),
    };
    if tick == 0 {
        input.presses = Presses::DRIVE;
    }
    input
}

fn frame(tick: u64, input: &Input) -> ClientMessage {
    ClientMessage::Input(sim_server::frame(tick, input))
}

fn control(host: &mut Host, control: Control) -> Vec<ServerMessage> {
    host.handle(ClientMessage::Control(control))
}

fn single_state(replies: Vec<ServerMessage>) -> StateUpdate {
    match replies.as_slice() {
        [ServerMessage::State(state)] => state.clone(),
        other => panic!("expected one state update, got {other:?}"),
    }
}

fn replay_bytes(replies: Vec<ServerMessage>) -> Vec<u8> {
    match replies.as_slice() {
        [ServerMessage::Replay { bytes, .. }] => bytes.clone(),
        other => panic!("expected the replay, got {other:?}"),
    }
}

/// The vehicles of `sim`'s state taken again as `Sim::traffic_view` takes them (around the player's car, within the
/// drawing radius), from a copy of its traffic stored in another order by `reorder`.
fn taken_again(
    sim: &Sim,
    map: &RoadMap,
    config: &TrafficConfig,
    reorder: impl Fn(&mut Traffic),
) -> Vec<TrafficView> {
    let mut traffic = sim.traffic().unwrap().clone();
    reorder(&mut traffic);
    let at = sim.vehicle().position;
    traffic.view(map, config, [at[0], at[2]], VIEW_RADIUS_M)
}

/// Whether `sent` is `view` as the wire carries it: the same road user with the same values, its indicator by side.
/// The test's own reading of the record, so the server's conversion is checked against it as well.
fn sent_as(sent: &NearVehicle, view: &TrafficView) -> bool {
    let side = match sent.indicator {
        Indicator::Left => -1,
        Indicator::Off => 0,
        Indicator::Right => 1,
    };
    ((u64::from(sent.id[0]) << 32) | u64::from(sent.id[1])) == view.identity
        && sent.kind == view.kind
        && sent.colour == view.colour
        && sent.position == view.centre
        && sent.heading == view.heading
        && sent.speed_mps == view.speed
        && sent.braking == view.braking
        && side == view.indicator.signum()
        && sent.parked == view.parked
}

/// A drive through a lockstep server: the state it sent after every tick, the first being the state before any tick;
/// and the drive's replay.
struct Drove {
    states: Vec<StateUpdate>,
    replay: Vec<u8>,
}

/// Drives the district with `seed` through a lockstep server for `END` ticks. After every tick, the list sent must be
/// the list taken again with the traffic stored in reverse and in an order picked by the seed and the tick, and the
/// welcome must give each vehicle's kind the size the simulation gives the vehicle.
fn drive_through_a_server(map: &Arc<RoadMap>, seed: u64) -> Drove {
    let config = TrafficConfig::from_toml(TRAFFIC).unwrap();
    let mut host = Host::new(new_sim(map, seed), Mode::Lockstep);
    let hello = ClientMessage::Hello {
        protocol_version: PROTOCOL_VERSION,
        build_id: "test".to_string(),
    };
    let kinds = match host.handle(hello).as_slice() {
        [ServerMessage::Welcome(welcome)] => welcome.vehicle_kinds.clone(),
        other => panic!("expected the welcome, got {other:?}"),
    };
    let mut states = vec![sim_server::state_update(host.sim(), None)];
    for tick in 0..END {
        let state = single_state(host.handle(frame(tick, &drive(tick))));
        let sim = host.sim();
        let reversed = taken_again(sim, map, &config, |traffic| traffic.reverse_storage());
        let shuffled = taken_again(sim, map, &config, |traffic| {
            traffic.shuffle_storage(seed ^ tick)
        });
        // The game sizes a vehicle by its kind, from the welcome, where the size is sent once.
        let sized_otherwise = reversed.iter().find(|view| {
            kinds.get(usize::from(view.kind)).map(|kind| kind.size) != Some(view.size)
        });
        assert!(
            sized_otherwise.is_none(),
            "seed {seed:#x}, after tick {tick}: the welcome's kinds {kinds:?} size {sized_otherwise:?} otherwise"
        );
        for (how, views) in [("in reverse", reversed), ("in a shuffled order", shuffled)] {
            let same = views.len() == state.vehicles_near.len()
                && views
                    .iter()
                    .zip(&state.vehicles_near)
                    .all(|(view, sent)| sent_as(sent, view));
            assert!(
                same,
                "seed {seed:#x}, after tick {tick}: with the vehicles stored {how}, the view is {views:?}, but \
                 {:?} was sent",
                state.vehicles_near
            );
        }
        states.push(state);
    }
    Drove {
        states,
        replay: replay_bytes(control(&mut host, Control::GetReplay)),
    }
}

/// The square of a vehicle's distance from the player's car in `state`, worked out as the simulation does, and its
/// identity: the order of the list.
fn order_key(state: &StateUpdate, vehicle: &NearVehicle) -> (f32, u64) {
    let [x, _, z] = state.position;
    let (dx, dz) = (vehicle.position[0] - x, vehicle.position[1] - z);
    (
        dx * dx + dz * dz,
        (u64::from(vehicle.id[0]) << 32) | u64::from(vehicle.id[1]),
    )
}

/// Fails unless the list of `state` is what it says: every vehicle within the drawing radius, nearest first, ties by
/// identity, each road user once.
fn check_list(state: &StateUpdate, seed: u64) {
    let list = &state.vehicles_near;
    let tick = state.tick;
    for pair in list.windows(2) {
        let (a, b) = (order_key(state, &pair[0]), order_key(state, &pair[1]));
        assert!(
            a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).is_lt(),
            "seed {seed:#x}, at tick {tick}: not nearest first and ties by identity, each road user once: {pair:?}"
        );
    }
    let beyond = list
        .iter()
        .find(|vehicle| order_key(state, vehicle).0 > VIEW_RADIUS_M * VIEW_RADIUS_M);
    assert!(
        beyond.is_none(),
        "seed {seed:#x}, at tick {tick}: beyond the drawing radius: {beyond:?}"
    );
}

/// Rules 20 and 4 for what is sent: the lists of a drive in traffic do not depend on how the simulation stores its
/// vehicles, and its replay sends the same lists, tick for tick.
#[test]
fn the_lists_sent_do_not_depend_on_storage_and_a_replay_sends_the_drives_lists() {
    let map = district();
    for seed in SEEDS {
        let drove = drive_through_a_server(&map, seed);
        let mut with_both = 0;
        for state in &drove.states {
            check_list(state, seed);
            let parked = state.vehicles_near.iter().filter(|v| v.parked).count();
            if parked > 0 && parked < state.vehicles_near.len() {
                with_both += 1;
            }
        }
        assert!(
            with_both > 0,
            "seed {seed:#x}: no list holds both a driving vehicle and a parked car, so the test proves nothing"
        );

        // The replay, played through another server, live input ignored.
        let mut player = Host::new(new_sim(&map, seed), Mode::Lockstep);
        let started = single_state(control(&mut player, Control::PlayReplay(drove.replay)));
        assert!(
            started.tick == 0 && started.vehicles_near == drove.states[0].vehicles_near,
            "seed {seed:#x}: the replay starts with another list than the drive did"
        );
        for tick in 0..END {
            let played = single_state(player.handle(frame(tick, &Input::default())));
            let sent = &drove.states[tick as usize + 1];
            assert!(
                played.tick == sent.tick && played.vehicles_near == sent.vehicles_near,
                "seed {seed:#x}, after tick {tick}: the replay sends {:?}, the drive sent {:?}",
                played.vehicles_near,
                sent.vehicles_near
            );
        }
        let longest = drove
            .states
            .iter()
            .map(|state| state.vehicles_near.len())
            .max()
            .unwrap_or(0);
        eprintln!(
            "seed {seed:#x}: {END} ticks, lists of up to {longest} vehicles, {with_both} of them with driving \
             vehicles and parked cars; the replay sent the same lists"
        );
    }
}

/// The measurement: the size of a state message with 0, 50 and 200 vehicles near and of one record, and the lists'
/// lengths along the drive of the first seed, with how many of each list lie within 250 m (the radius before
/// T-2099). The traffic fills the district from empty, so after the drive the car stands, brake held, until ten
/// simulated minutes have passed. The 50 and the 200 are both taken from the busiest list, in its order and from its
/// start again when it runs out, so their records are the drive's, and a list shorter than 50 is repeated for both.
/// It also holds the record to the sizes its type states. To read it: `cargo test --manifest-path driving-simulator/Cargo.toml -p sim-server --test traffic_messages
/// -- --nocapture`.
#[test]
fn the_size_of_a_state_message_with_0_50_and_200_vehicles_near() {
    const TEN_MINUTES: u64 = 36_000;
    let map = district();
    let seed = SEEDS[0];
    let mut host = Host::new(new_sim(&map, seed), Mode::Lockstep);
    let size = |state: &StateUpdate| encode(&ServerMessage::State(state.clone())).len();
    let within_250 = |state: &StateUpdate| {
        let list = &state.vehicles_near;
        let near = |vehicle: &&NearVehicle| order_key(state, vehicle).0 <= 250.0 * 250.0;
        list.iter().filter(near).count()
    };
    println!(
        "seed {seed:#x}, drawing radius {VIEW_RADIUS_M} m; the drive to tick {END}, then standing; every 30 s:"
    );
    let mut busiest = sim_server::state_update(host.sim(), None);
    // The size of every record sent, once a second: a driving vehicle's and a parked car's.
    let (mut driving, mut parked): (Vec<usize>, Vec<usize>) = (Vec::new(), Vec::new());
    let (mut longest_within_250, mut sum, mut sum_within_250) = (0, 0, 0);
    for tick in 0..TEN_MINUTES {
        let input = if tick < END {
            drive(tick)
        } else {
            Input::from_fractions(0.0, 1.0, 0.0, false)
        };
        let state = single_state(host.handle(frame(tick, &input)));
        let list = &state.vehicles_near;
        let (count, near) = (list.len(), within_250(&state));
        (sum, sum_within_250) = (sum + count, sum_within_250 + near);
        longest_within_250 = longest_within_250.max(near);
        if state.tick.is_multiple_of(60) {
            for vehicle in list {
                let bytes = postcard::to_stdvec(vehicle).unwrap().len();
                if vehicle.parked {
                    parked.push(bytes);
                } else {
                    driving.push(bytes);
                }
            }
        }
        if state.tick.is_multiple_of(1800) {
            println!(
                "  tick {:5}: {:2} vehicles near, {:2} of them parked, {:2} within 250 m; the message {:4} bytes",
                state.tick,
                count,
                list.iter().filter(|vehicle| vehicle.parked).count(),
                near,
                size(&state)
            );
        }
        if count > busiest.vehicles_near.len() {
            busiest = state;
        }
    }
    println!(
        "over {TEN_MINUTES} ticks: {:.1} vehicles near on average, {:.1} within 250 m; at most {} and {}",
        sum as f64 / TEN_MINUTES as f64,
        sum_within_250 as f64 / TEN_MINUTES as f64,
        busiest.vehicles_near.len(),
        longest_within_250
    );

    // One record.
    let range = |sizes: &[usize]| {
        (
            sizes.iter().copied().min().unwrap_or(0),
            sizes.iter().copied().max().unwrap_or(0),
        )
    };
    let (driving_range, parked_range) = (range(&driving), range(&parked));
    println!(
        "one record: {} to {} bytes for a driving vehicle ({} weighed), {} to {} for a parked car ({} weighed)",
        driving_range.0,
        driving_range.1,
        driving.len(),
        parked_range.0,
        parked_range.1,
        parked.len()
    );
    assert!(
        !driving.is_empty() && !parked.is_empty(),
        "seed {seed:#x}: no driving vehicle or no parked car was sent"
    );
    assert!(
        (29..=31).contains(&driving_range.0)
            && (29..=31).contains(&driving_range.1)
            && parked_range == (33, 33),
        "seed {seed:#x}: the records are no longer the sizes `NearVehicle` states (29 to 31 bytes driving, 33 \
         parked): {driving_range:?} and {parked_range:?}"
    );

    // 0, 50 and 200 vehicles near: the busiest state, with its list taken in order, from its start again when it
    // runs out.
    println!(
        "the busiest state: tick {}, {} vehicles near ({} parked), {} faults in its attempt, {} bytes",
        busiest.tick,
        busiest.vehicles_near.len(),
        busiest.vehicles_near.iter().filter(|v| v.parked).count(),
        busiest.exercise.faults.len(),
        size(&busiest)
    );
    for n in [0, 50, 200] {
        let state = StateUpdate {
            vehicles_near: busiest
                .vehicles_near
                .iter()
                .cycle()
                .take(n)
                .copied()
                .collect(),
            ..busiest.clone()
        };
        let bytes = size(&state);
        let parked_near = state.vehicles_near.iter().filter(|v| v.parked).count();
        println!(
            "a state message with {n:3} vehicles near ({parked_near:2} parked): {bytes:5} bytes, {:6} bytes a second \
             at 60 a second",
            bytes * 60
        );
    }
}
