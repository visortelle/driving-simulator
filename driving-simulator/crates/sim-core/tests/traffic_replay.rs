//! The other drivers come through a snapshot and a replay unchanged (rules 3, 4, 18 and 19 of the system model). On
//! the district with the shipped traffic, its arrivals doubled for the snapshots, the player's car stands in the main
//! road with a queue behind it, pulls away, turns into South street, stops there and drives on, and:
//! - a snapshot taken at a seeded tick in the middle of traffic (vehicles queued, moving and entering), restored into a
//!   new simulation and in place, continues tick for tick to the same state hash as the run that was not interrupted,
//!   new arrivals included;
//! - a replay of the drive, played from its first key frame with its own inputs, reaches the drive's state hash at
//!   every key frame, and a take-over at a seeded key frame continues tick for tick like the drive.
//!
//! Each test prints its seed when it fails, and says what differs: the traffic, the player's car or the rest.

mod common;

use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::Arc;

use sim_core::road_network::Link;
use sim_core::traffic::{Traffic, draw};
use sim_core::{
    Input, KEY_FRAME_INTERVAL, Presses, Recorder, Replay, RoadMap, Sim, TrafficConfig,
    TrafficSetup, VehicleView,
};

const EXERCISE: &str = include_str!("../../../data/exercises/district.toml");
const TRAFFIC: &str = include_str!("../../../data/traffic/default.toml");

/// The district's free drive with the shipped traffic, its two arrival rates multiplied by `arrivals`; `seed` is its
/// traffic seed and the simulation's.
fn new_sim(map: &Arc<RoadMap>, seed: u64, arrivals: f64) -> Sim {
    let mut config = common::on(map, EXERCISE);
    let mut traffic = TrafficConfig::from_toml(TRAFFIC).unwrap();
    traffic.arrivals.main_per_hour *= arrivals;
    traffic.arrivals.side_per_hour *= arrivals;
    config.world.as_mut().unwrap().traffic = Some(TrafficSetup {
        config: traffic,
        seed,
    });
    Sim::new_on(config, seed, Some(map.clone())).unwrap()
}

/// The player's drive, the same for every seed. For 50 s the car stands in D in the main road's outer lane, 15 m past
/// where the lane enters the district: the vehicles that enter the lane queue behind it, and the next ones wait at the
/// entry for room. Then it pulls away, turns right into South street, stops there for 10 s and drives on.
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

/// Drives `sim` on to `tick`.
fn drive_to(sim: &mut Sim, tick: u64) {
    while sim.tick() < tick {
        sim.step(drive(sim.tick()));
    }
}

/// A number in `range` picked by `seed`.
fn pick(seed: u64, range: Range<u64>) -> u64 {
    range.start + (draw(seed, 0, 0) * (range.end - range.start) as f64) as u64
}

/// A run's state after a tick: its hash, and its traffic and car, to say what differs when another run's hash is not
/// the same.
struct Moment {
    hash: u64,
    traffic: Option<Traffic>,
    car: VehicleView,
}

impl Moment {
    fn of(sim: &Sim) -> Moment {
        Moment {
            hash: sim.state_hash(),
            traffic: sim.traffic().cloned(),
            car: sim.vehicle(),
        }
    }
}

/// Fails, saying where and what differs, unless `sim` has the state hash of `expected`.
fn assert_same(sim: &Sim, expected: &Moment, context: &str) {
    if sim.state_hash() == expected.hash {
        return;
    }
    let differs = if sim.traffic() != expected.traffic.as_ref() {
        "the traffic differs"
    } else if sim.vehicle() != expected.car {
        "the player's car differs"
    } else {
        "the traffic and the player's car are the same, the rest of the state differs"
    };
    panic!("{context}, at tick {}: {differs}", sim.tick());
}

/// For each seed, with the traffic's arrivals doubled: drives to a tick in `splits` picked by the seed, and on to the
/// first tick within `splits` at which the traffic is busy (more than five vehicles, some standing and some moving),
/// takes a snapshot and drives `stretch` ticks more, in which vehicles enter. Then the snapshot, restored into a new
/// simulation and in place (the run is `stretch` ticks further on by then), drives the same ticks to the same state hash
/// as the run that was not interrupted, tick for tick. (T-2229: since each arrival takes the lane its route needs, the
/// shipped rates leave the district too quiet at these ticks on some seeds, with no queue standing anywhere.)
fn resumes_like_the_uninterrupted_run(seeds: &[u64], splits: Range<u64>, stretch: u64) {
    let map = common::district();
    let busy = |sim: &Sim| {
        let traffic = sim.traffic().unwrap();
        let speeds: Vec<f64> = traffic.positions().iter().map(|p| p.3).collect();
        let standing = speeds.iter().filter(|&&v| v < 0.1).count();
        let moving = speeds.iter().filter(|&&v| v > 1.0).count();
        (
            traffic.len() > 5 && standing > 0 && moving > 0,
            speeds,
            standing,
            moving,
        )
    };
    for &seed in seeds {
        let mut sim = new_sim(&map, seed, 2.0);
        drive_to(&mut sim, pick(seed, splits.clone()));
        while !busy(&sim).0 && sim.tick() + 1 < splits.end {
            sim.step(drive(sim.tick()));
        }
        let split = sim.tick();
        let traffic = sim.traffic().unwrap();
        let (is_busy, speeds, standing, moving) = busy(&sim);
        assert!(
            is_busy,
            "seed {seed:#x}: at tick {split}, {} vehicles at {speeds:?} m/s",
            traffic.len()
        );
        let vehicles = traffic.len();
        let snapshot = sim.snapshot();
        let mut uninterrupted = vec![Moment::of(&sim)];
        while sim.tick() < split + stretch {
            sim.step(drive(sim.tick()));
            uninterrupted.push(Moment::of(&sim));
        }
        let entered = sim
            .traffic()
            .unwrap()
            .positions()
            .iter()
            .filter(|p| p.5 > split)
            .count();
        assert!(
            entered > 0,
            "seed {seed:#x}: no vehicle entered from tick {split} to {}",
            sim.tick()
        );
        let fresh = Sim::from_snapshot_on(&snapshot, Some(map.clone())).unwrap_or_else(|e| {
            panic!("seed {seed:#x}: the snapshot of tick {split} was refused: {e}")
        });
        sim.restore(&snapshot).unwrap_or_else(|e| {
            panic!("seed {seed:#x}: the snapshot of tick {split} was refused in place: {e}")
        });
        for (how, mut resumed) in [
            ("restored into a new simulation", fresh),
            ("restored in place", sim),
        ] {
            let context = format!("seed {seed:#x}, the snapshot of tick {split} {how}");
            assert_same(&resumed, &uninterrupted[0], &context);
            for expected in &uninterrupted[1..] {
                resumed.step(drive(resumed.tick()));
                assert_same(&resumed, expected, &context);
            }
        }
        eprintln!(
            "seed {seed:#x}: snapshot of tick {split}, {vehicles} vehicles ({standing} standing, {moving} moving); \
             after {stretch} ticks, vehicles that entered since: {entered}"
        );
    }
}

/// Snapshots taken while the car stands in South street (ticks 4100 to 4500); each stretch of 10 s goes on past the
/// moment it pulls away.
#[test]
fn a_snapshot_in_the_middle_of_traffic_resumes_like_the_uninterrupted_run() {
    resumes_like_the_uninterrupted_run(&[0x5EED_5001, 0x5EED_5002, 0x5EED_5003], 4100..4500, 600);
}

/// The long version, for the record: eight seeds, a minute after each snapshot. About a minute in a debug build:
/// `cargo test --manifest-path driving-simulator/Cargo.toml -p sim-core --test traffic_replay -- --ignored`.
#[test]
#[ignore]
fn a_snapshot_in_the_middle_of_traffic_resumes_like_the_uninterrupted_run_for_a_minute() {
    let seeds: Vec<u64> = (0x5EED_5011..0x5EED_5019).collect();
    resumes_like_the_uninterrupted_run(&seeds, 4100..4500, 3600);
}

/// The drive is recorded from tick 2700, the car standing with the queue behind it, to tick 4800, the car driving on
/// in South street. Played from its first key frame with its own inputs, the replay reaches the drive's state hash at
/// every key frame, and each key frame restores to it; saved and loaded, it is the same replay. A take-over at a key
/// frame picked by the seed, driven on with the recorded inputs, continues tick for tick like the drive, and the
/// recording it goes on with is the drive's own.
#[test]
fn a_replay_in_traffic_reaches_every_key_frame_and_a_take_over_continues_like_the_drive() {
    let seed = 0x5EED_5101;
    let (start, end) = (2700, 4800);
    let keys: Vec<u64> = (start..=end).step_by(KEY_FRAME_INTERVAL as usize).collect();
    // A key frame between the first and the last.
    let take_over = keys[pick(seed, 1..keys.len() as u64 - 1) as usize];
    let map = common::district();
    let network = map.network();
    let street = |sim: &Sim| match sim.location().map(|at| at.on) {
        Some(Link::Lane(lane)) => {
            network.streets[network.lanes[lane as usize].street as usize].as_str()
        }
        _ => "",
    };
    let mut sim = new_sim(&map, seed, 1.0);
    drive_to(&mut sim, start);

    // The traffic reacts to the car: a vehicle stands right behind it.
    let car = sim.vehicle().position;
    let queued = sim
        .traffic()
        .unwrap()
        .vehicles(&map, &TrafficConfig::from_toml(TRAFFIC).unwrap())
        .iter()
        .any(|v| {
            v.4 < 0.1 && (v.1[0] - car[0]).abs() < 1.0 && (0.0..10.0).contains(&(v.1[1] - car[2]))
        });
    assert!(
        queued,
        "seed {seed:#x}: at tick {start}, nobody queues behind the car"
    );

    // The drive, recorded: the state at every key frame, and at every tick from the take-over on.
    let mut recorder = Recorder::start(&sim);
    let mut drove = BTreeMap::new();
    let (mut waiting_at_keys, mut stood_in_south_street) = (0, false);
    loop {
        let tick = sim.tick();
        if (tick - start).is_multiple_of(KEY_FRAME_INTERVAL) && sim.traffic().unwrap().waiting() > 0
        {
            waiting_at_keys += 1;
        }
        if tick >= take_over || (tick - start).is_multiple_of(KEY_FRAME_INTERVAL) {
            drove.insert(tick, Moment::of(&sim));
        }
        stood_in_south_street |=
            street(&sim) == "South street" && sim.vehicle().forward_speed.abs() < 0.01;
        if tick == end {
            break;
        }
        let input = drive(tick);
        sim.step(input);
        recorder.record(input, &sim);
    }
    assert!(
        waiting_at_keys > 0,
        "seed {seed:#x}: at no key frame does an arrival wait at an entry for room"
    );
    assert!(
        stood_in_south_street
            && street(&sim) == "South street"
            && sim.vehicle().forward_speed > 1.0,
        "seed {seed:#x}: the car did not turn into South street, stop there and drive on"
    );
    let replay = recorder.replay().clone();

    // Played from its first key frame with its own inputs; and each key frame restored.
    let mut played = replay.state_at(start).unwrap_or_else(|e| {
        panic!("seed {seed:#x}: the key frame of tick {start} was refused: {e}")
    });
    for &key in &keys {
        while played.tick() < key {
            played.step(replay.input_at(played.tick()).unwrap());
        }
        assert_same(
            &played,
            &drove[&key],
            &format!("seed {seed:#x}, the replay played from tick {start}"),
        );
        let restored = replay.state_at(key).unwrap_or_else(|e| {
            panic!("seed {seed:#x}: the key frame of tick {key} was refused: {e}")
        });
        assert_same(
            &restored,
            &drove[&key],
            &format!("seed {seed:#x}, the key frame"),
        );
    }

    // Saved and loaded: loading runs the recording once more and checks every key frame byte for byte.
    let loaded = Replay::from_bytes_on(&replay.to_bytes(), Some(map.clone()))
        .unwrap_or_else(|e| panic!("seed {seed:#x}: the saved replay was refused: {e}"));
    assert!(
        loaded == replay,
        "seed {seed:#x}: the replay changed when saved and loaded"
    );

    // The take-over.
    let context = format!("seed {seed:#x}, taken over at tick {take_over}");
    let mut taken_over = loaded
        .state_at(take_over)
        .unwrap_or_else(|e| panic!("{context}: refused: {e}"));
    let mut continued = Recorder::resume(loaded.truncated(take_over));
    assert_same(&taken_over, &drove[&take_over], &context);
    while taken_over.tick() < end {
        let input = loaded.input_at(taken_over.tick()).unwrap();
        taken_over.step(input);
        continued.record(input, &taken_over);
        assert_same(&taken_over, &drove[&taken_over.tick()], &context);
    }
    assert!(
        continued.replay() == &replay,
        "{context}: the recording it went on with is not the drive's"
    );
    eprintln!(
        "seed {seed:#x}: {} key frames from tick {start} to {end}, an arrival waiting at an entry at {waiting_at_keys} \
         of them; taken over at tick {take_over}",
        keys.len()
    );
}
