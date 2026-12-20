//! What a drive's recording costs (T-2181). The measurement prints the bytes a minute, the file and the cost of
//! loading a drive of an hour, how long the default bound holds and what a tick costs once the recording forgets.
//! It is ignored in a test run and run by hand, in a release build. What the bound promises of a drive past it is
//! tested in `src/host_tests.rs`, where a host can be given a bound small enough for a short drive.

use std::ops::RangeInclusive;
use std::sync::Arc;
use std::time::Instant;

use sim_core::{
    Exercise, Input, KEY_FRAME_INTERVAL, Profile, Recorder, Replay, RoadMap, Rules, Sim, SimConfig,
    TICKS_PER_SECOND, TrafficConfig, TrafficSetup, VehicleParams, WorldConfig,
};
use sim_protocol::{ClientMessage, Control, ServerMessage, StateUpdate};
use sim_server::{Host, Mode, RECORDING_BYTES};

const SEDAN: &str = include_str!("../../../data/vehicles/sedan.toml");
const RULES: &str = include_str!("../../../data/rules/presets/default.toml");
const FREE: &str = include_str!("../../../data/exercises/free.toml");
const DISTRICT: &str = include_str!("../../../data/worlds/district.toml");
const PROFILE: &str = include_str!("../../../data/rules/countries/generic-right.toml");
const EXERCISE: &str = include_str!("../../../data/exercises/district.toml");
const TRAFFIC: &str = include_str!("../../../data/traffic/default.toml");

/// The simulation's seed and the traffic's, as `data/exercises/district.toml` gives the traffic's.
const SEED: u64 = 1;
/// Ticks in a simulated minute.
const PER_MINUTE: u64 = 60 * TICKS_PER_SECOND as u64;

/// The sedan driving freely, judged by the default rules, on no road network.
fn free() -> SimConfig {
    SimConfig {
        vehicle: VehicleParams::from_toml(SEDAN).unwrap(),
        exercise: Exercise::from_toml(FREE).unwrap(),
        rules: Rules::from_toml(RULES).unwrap(),
        world: None,
    }
}

/// The district, generated from its description as `./run.sh` does.
fn district() -> Arc<RoadMap> {
    Arc::new(RoadMap::new(district_gen::generate_from_toml(DISTRICT).unwrap()).unwrap())
}

/// The district's free drive, with the shipped traffic or without. The car starts 8 m east of its place in the
/// exercise, beside the main road instead of in its entry lane: the other drivers then pass it and come into the
/// world, where a car standing in the lane holds them outside it.
fn district_drive(map: &RoadMap, traffic: bool) -> SimConfig {
    let mut world = WorldConfig::new(map, Profile::from_toml(PROFILE).unwrap());
    if traffic {
        world.traffic = Some(TrafficSetup {
            config: TrafficConfig::from_toml(TRAFFIC).unwrap(),
            seed: SEED,
        });
    }
    let mut config = SimConfig {
        world: Some(world),
        exercise: Exercise::from_toml(EXERCISE).unwrap(),
        ..free()
    };
    config.exercise.start.x_m += 8.0;
    config
}

/// The car standing with the brake held: every tick is recorded, and the drive lasts as long as it is given.
fn brake() -> Input {
    Input::from_fractions(0.0, 1.0, 0.0, false)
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

/// An hour of recording, minute by minute and in all: the file's bytes, the bytes held, and what loading and
/// checking it through `PlayReplay` costs. `report` names the minutes printed one by one.
fn an_hour_of_recording(
    what: &str,
    config: &SimConfig,
    road: Option<Arc<RoadMap>>,
    report: RangeInclusive<u64>,
) {
    let sim = || Sim::new_on(config.clone(), SEED, road.clone()).unwrap();
    let mut host = Host::new(sim(), Mode::Lockstep);
    // What the key frames hold, counted as `Replay::held_bytes` counts them: the first and one every interval.
    let mut key_bytes = host.sim().snapshot().len();
    let (mut last_file, mut last_held) = (0usize, 0usize);
    let ticks = 60 * PER_MINUTE;
    let started = Instant::now();
    for tick in 0..ticks {
        single_state(host.handle(frame(tick, &brake())));
        let done = tick + 1;
        if done.is_multiple_of(KEY_FRAME_INTERVAL) {
            key_bytes += host.sim().snapshot().len();
        }
        if !done.is_multiple_of(PER_MINUTE) {
            continue;
        }
        // The minute before the first one printed is measured too, so that every line's "this minute" is true.
        let minute = done / PER_MINUTE;
        if !(*report.start() - 1..=*report.end()).contains(&minute) {
            continue;
        }
        let held = key_bytes + done as usize * size_of::<Input>();
        let file = replay_bytes(control(&mut host, Control::GetReplay)).len();
        if minute >= *report.start() {
            println!(
                "{what}, minute {minute}: the file {file} bytes, {} this minute; held {held} bytes, {} this \
                 minute; {} road users inside",
                file - last_file,
                held - last_held,
                host.sim().traffic().map_or(0, |traffic| traffic.len()),
            );
        }
        (last_file, last_held) = (file, held);
    }
    let drove = started.elapsed();
    let file = replay_bytes(control(&mut host, Control::GetReplay));
    let loaded = Replay::from_bytes_on(&file, road.clone()).unwrap();
    assert_eq!(
        loaded.held_bytes(),
        key_bytes + ticks as usize * size_of::<Input>(),
        "{what}: the held bytes printed above are not the recording's"
    );
    assert_eq!(
        loaded.start_tick(),
        0,
        "{what}: an hour no longer fits the default bound"
    );
    let mut player = Host::new(sim(), Mode::Lockstep);
    let loading = Instant::now();
    single_state(control(&mut player, Control::PlayReplay(file.clone())));
    let load = loading.elapsed();
    println!(
        "{what}, an hour ({ticks} ticks): the file {} bytes, held {} bytes; driven in {:.1} s; PlayReplay \
         loaded and checked it in {:.2} s = {:.1} us a tick",
        file.len(),
        loaded.held_bytes(),
        drove.as_secs_f64(),
        load.as_secs_f64(),
        load.as_secs_f64() * 1e6 / ticks as f64,
    );
}

/// How long the default bound holds, what loading a full recording costs, and what a tick costs once the
/// recording forgets. The recording is read from the recorder and not through the host's `GetReplay`, since
/// reading it that way at every key frame would write the whole file a few thousand times.
fn what_the_default_bound_holds(what: &str, config: &SimConfig, road: Option<Arc<RoadMap>>) {
    let sim = || Sim::new_on(config.clone(), SEED, road.clone()).unwrap();
    let mut sim_of_the_drive = sim();
    let mut recorder = Recorder::start(&sim_of_the_drive).within(RECORDING_BYTES);
    let mut forgot_at = None;
    let mut steps = Vec::new();
    let started = Instant::now();
    while steps.len() < 3 * KEY_FRAME_INTERVAL as usize {
        if forgot_at.is_some() {
            let at = Instant::now();
            sim_of_the_drive.step(brake());
            recorder.record(brake(), &sim_of_the_drive);
            steps.push(at.elapsed().as_secs_f64() * 1e6);
        } else {
            sim_of_the_drive.step(brake());
            recorder.record(brake(), &sim_of_the_drive);
            if recorder.replay().start_tick() > 0 {
                forgot_at = Some(sim_of_the_drive.tick());
            }
        }
    }
    let drove = started.elapsed();
    let forgot_at = forgot_at.expect("the bound was passed");
    let replay = recorder.replay();
    let file = replay.to_bytes();
    let mut player = Host::new(sim(), Mode::Lockstep);
    let loading = Instant::now();
    single_state(control(&mut player, Control::PlayReplay(file.clone())));
    let load = loading.elapsed();
    let kept = replay.end_tick() - replay.start_tick();
    steps.sort_by(f64::total_cmp);
    println!(
        "{what}, the default bound of {RECORDING_BYTES} bytes: first forgotten at tick {forgot_at}, so it holds \
         {:.1} minutes; the recording then keeps {kept} ticks, {} bytes held and {} bytes as a file; driven in \
         {:.1} s; PlayReplay loaded and checked it in {:.2} s = {:.1} us a tick",
        forgot_at as f64 / PER_MINUTE as f64,
        replay.held_bytes(),
        file.len(),
        drove.as_secs_f64(),
        load.as_secs_f64(),
        load.as_secs_f64() * 1e6 / kept as f64,
    );
    println!(
        "{what}, {} ticks once the bound forgets (the simulation's step and the recording, not the host's state \
         message): the middle tick {:.1} us, the longest {:.1} us",
        steps.len(),
        steps[steps.len() / 2],
        steps[steps.len() - 1],
    );
}

/// What a drive's recording costs (T-2181): the bytes a minute with and without the district's traffic, the file
/// and the cost of loading a drive of an hour, how long the default bound holds and what loading that full
/// recording costs, and the longest tick once the bound forgets beside the middle one. Run by hand, in a release
/// build: `cargo test --release -p sim-server --test recording -- --ignored --nocapture`.
#[test]
#[ignore = "a measurement, run by hand in a release build"]
fn what_a_recording_costs() {
    let map = district();
    println!(
        "build {} in {}",
        sim_core::SIM_BUILD_ID,
        if cfg!(debug_assertions) {
            "a debug build, as run.sh makes the game's"
        } else {
            "a release build"
        }
    );
    println!(
        "an input takes {} bytes in memory, and a key frame comes every {KEY_FRAME_INTERVAL} ticks",
        size_of::<Input>()
    );
    // Both on the district, so only the other drivers differ between the two lines of every figure.
    let (quiet, busy) = (district_drive(&map, false), district_drive(&map, true));
    an_hour_of_recording("no traffic", &quiet, Some(map.clone()), 1..=3);
    an_hour_of_recording("the district's traffic", &busy, Some(map.clone()), 11..=20);
    what_the_default_bound_holds("no traffic", &quiet, Some(map.clone()));
    what_the_default_bound_holds("the district's traffic", &busy, Some(map.clone()));
}
