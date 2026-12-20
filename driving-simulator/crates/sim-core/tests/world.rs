//! The simulation on a road network, the district of `data/worlds/district.toml` (generated here): the car is
//! matched to its lane every tick; the traffic lights run their plan on the simulation's clock, as state; and the
//! network's fingerprint travels in snapshots and replays, which restore only on that network.

mod common;

use std::sync::Arc;

use sim_core::road_network::Link;
use sim_core::{
    Input, Light, Presses, Recorder, Replay, ReplayError, RoadMap, Sim, SimConfig, SnapshotError,
};

use common::district;

const EXERCISE: &str = include_str!("../../../data/exercises/district.toml");

fn config(map: &RoadMap) -> SimConfig {
    common::on(map, EXERCISE)
}

fn sim(map: &Arc<RoadMap>) -> Sim {
    Sim::new_on(config(map), 1, Some(map.clone())).unwrap()
}

#[test]
fn the_car_is_matched_to_its_lane_every_tick() {
    let map = district();
    let mut sim = sim(&map);
    let start = sim.location().unwrap();
    let Link::Lane(lane) = start.on else {
        panic!("not on a lane: {start:?}")
    };
    let network = map.network();
    assert_eq!(
        network.streets[network.lanes[lane as usize].street as usize],
        "Main road"
    );
    // In the middle of the outer northbound lane, facing its way.
    assert!(
        start.offset.abs() < 0.3 && start.direction[1] < -0.99,
        "{start:?}"
    );
    assert_eq!(sim.speed_limit_kmh(), 50.0);
    common::select(&mut sim, Presses::DRIVE);
    common::hold(&mut sim, Input::from_fractions(0.5, 0.0, 0.0, false), 180);
    let later = sim.location().unwrap();
    assert_eq!(later.on, start.on);
    assert!(
        later.s > start.s + 5.0 && later.offset.abs() < 0.3,
        "{start:?} then {later:?}"
    );
}

#[test]
fn the_lights_run_their_plan_on_the_simulation_clock_and_come_back_from_a_snapshot() {
    let map = district();
    let mut sim = sim(&map);
    assert_eq!(sim.lights().len(), 6);
    let green = |sim: &Sim| sim.lights().iter().filter(|l| **l == Light::Green).count();
    let at = |sim: &mut Sim, tick: u64| {
        while sim.tick() < tick {
            sim.step(Input::default());
        }
    };
    // The main road's straight groups (both approaches), its left-turn lanes, then the cross street: two at a time.
    assert_eq!(green(&sim), 2);
    at(&mut sim, 1500);
    assert_eq!(
        sim.lights().iter().filter(|l| **l == Light::Amber).count(),
        2
    );
    at(&mut sim, 1760);
    // The left-turn groups show red and amber together before their green (the generic profile shows it).
    assert_eq!(
        sim.lights()
            .iter()
            .filter(|l| **l == Light::RedAmber)
            .count(),
        2
    );
    let snapshot = sim.snapshot();
    at(&mut sim, 1800);
    assert_eq!(green(&sim), 2);
    // Restored 40 ticks back, the same lights come again at the same ticks.
    let mut restored = Sim::from_snapshot_on(&snapshot, Some(map.clone())).unwrap();
    at(&mut restored, 1800);
    assert_eq!(restored.lights(), sim.lights());
    assert_eq!(restored.state_hash(), sim.state_hash());
}

#[test]
fn a_snapshot_and_a_replay_name_their_road_network_and_restore_only_on_it() {
    let map = district();
    let mut other = map.network().clone();
    other.lanes[0].speed_limit_kmh = Some(40.0);
    let other = Arc::new(RoadMap::new(other).unwrap());
    // A configuration naming the network is refused without it or with another.
    assert!(Sim::new(config(&map), 1).is_err());
    assert!(Sim::new_on(config(&map), 1, Some(other.clone())).is_err());

    let mut sim = sim(&map);
    common::select(&mut sim, Presses::DRIVE);
    let mut recorder = Recorder::start(&sim);
    let input = Input::from_fractions(0.4, 0.0, 0.0, false);
    for _ in 0..350 {
        sim.step(input);
        recorder.record(input, &sim);
    }
    let bytes = sim.snapshot();
    let fingerprint = map.fingerprint();
    assert!(matches!(
        Sim::from_snapshot(&bytes),
        Err(SnapshotError::World { found, given: None }) if found == Some(fingerprint)
    ));
    assert!(matches!(
        Sim::from_snapshot_on(&bytes, Some(other.clone())),
        Err(SnapshotError::World { .. })
    ));
    let restored = Sim::from_snapshot_on(&bytes, Some(map.clone())).unwrap();
    assert_eq!(restored.state_hash(), sim.state_hash());

    let recording = recorder.replay().to_bytes();
    assert!(matches!(
        Replay::from_bytes(&recording),
        Err(ReplayError::World { found, given: None }) if found == Some(fingerprint)
    ));
    assert!(matches!(
        Replay::from_bytes_on(&recording, Some(other)),
        Err(ReplayError::World { .. })
    ));
    let replay = Replay::from_bytes_on(&recording, Some(map.clone())).unwrap();
    let end = replay.state_at(replay.end_tick()).unwrap();
    assert_eq!(end.state_hash(), sim.state_hash());

    // Review of slice 3, round 1, F2: a drive without a road network restores and plays only without one.
    let mut plain = Sim::new(common::config(EXERCISE), 1).unwrap();
    let mut recorder = Recorder::start(&plain);
    for _ in 0..30 {
        plain.step(input);
        recorder.record(input, &plain);
    }
    assert!(matches!(
        Sim::from_snapshot_on(&plain.snapshot(), Some(map.clone())),
        Err(SnapshotError::World { found: None, given: Some(given) }) if given == fingerprint
    ));
    assert!(matches!(
        Replay::from_bytes_on(&recorder.replay().to_bytes(), Some(map.clone())),
        Err(ReplayError::World { found: None, given: Some(given) }) if given == fingerprint
    ));
    assert!(Sim::from_snapshot(&plain.snapshot()).is_ok());
}
