//! The exercises with the real car: every file under `data/exercises/` parses and puts the car at its start; cones
//! and parked cars are solid, so the car driven into one stops against it instead of passing through.

mod common;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use common::{EXERCISES, config, hold, select};
use sim_core::{
    Exercise, Goal, Input, Presses, Sim, TICKS_PER_SECOND, TrafficChoice, TrafficConfig,
    TrafficSetup, traffic_of,
};

#[test]
fn every_exercise_file_parses_and_starts_the_car_at_its_start_without_touching_anything() {
    let district = common::district();
    for (name, text) in EXERCISES {
        let config = config(text);
        assert_eq!(config.exercise.key, name);
        let start = config.exercise.start;
        // A route needs its road network; the others start without one.
        let mut sim = if matches!(config.exercise.goal, Goal::Route { .. }) {
            assert!(Sim::new(config, 1).is_err());
            Sim::new_on(common::on(&district, text), 1, Some(district.clone())).unwrap()
        } else {
            Sim::new(config, 1).unwrap()
        };
        hold(&mut sim, Input::default(), 60);
        let position = sim.vehicle().position;
        assert!(
            (position[0] - start.x_m).abs() < 0.01 && (position[2] - start.z_m).abs() < 0.01,
            "{name}: the car stands at {position:?}, not at its start"
        );
    }
}

/// T-2101, item 1: the district's free drive and its route have the shipped traffic, with traffic seed 1; the seven
/// exercises of the training ground have none.
#[test]
fn the_district_drives_have_the_shipped_traffic_and_the_training_ground_none() {
    for (name, text) in EXERCISES {
        let wanted = if ["district", "district_route"].contains(&name) {
            TrafficChoice::Data {
                data: "../traffic/default.toml".to_string(),
                seed: 1,
            }
        } else {
            TrafficChoice::None
        };
        assert_eq!(traffic_of(text), Ok(wanted), "{name}");
    }
}

/// T-2101: a file's `traffic` is left out of its exercise and nothing else changes: every exercise file and every
/// start file of the recorded drives reads as the exercise its text without the `traffic` line gives, read directly.
#[test]
fn every_exercise_and_start_file_reads_as_its_text_without_its_traffic_line() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let mut read = 0;
    for folder in ["exercises", "scenarios/starts"] {
        for entry in std::fs::read_dir(data.join(folder)).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|ext| ext != "toml") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            let without: String = text
                .lines()
                .filter(|line| line.split('=').next().map(str::trim) != Some("traffic"))
                .map(|line| format!("{line}\n"))
                .collect();
            let direct: Exercise = toml::from_str(&without).unwrap();
            assert_eq!(Exercise::from_toml(&text), Ok(direct), "{}", path.display());
            read += 1;
        }
    }
    assert!(
        read >= 17,
        "{read} files: the nine exercises and the eight starts"
    );
}

/// T-2101: the district check's quiet route (`game/tests/district_route_quiet.toml`) is the exercise `district_route`
/// without other drivers, so the check drives the route the game ships.
#[test]
fn the_district_checks_quiet_route_is_the_route_without_other_drivers() {
    let quiet = include_str!("../../../game/tests/district_route_quiet.toml");
    let (_, route) = EXERCISES
        .iter()
        .find(|(name, _)| *name == "district_route")
        .unwrap();
    assert_eq!(traffic_of(quiet), Ok(TrafficChoice::None));
    assert_eq!(Exercise::from_toml(quiet), Exercise::from_toml(route));
}

/// The game reads the traffic from the exercise. The recorded drive names it in the scenario instead.
#[test]
fn the_contact_checks_drive_is_the_contact_scenarios_start_and_traffic() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let drive = std::fs::read_to_string(root.join("game/tests/district_contact.toml"))
        .expect("the contact check's exercise");
    let scenario = include_str!("../../../data/scenarios/district-contact.toml");
    let fields: toml::Table = toml::from_str(scenario).unwrap();
    let start = root
        .join("data/scenarios")
        .join(fields["exercise"].as_str().unwrap());
    let start = std::fs::read_to_string(start).unwrap();
    assert_eq!(
        Exercise::from_toml(&drive),
        Ok(Exercise::from_toml(&start).unwrap())
    );
    let traffic = traffic_file(&drive, "../../game/tests");
    assert_eq!(traffic, traffic_file(scenario, "../../data/scenarios"));
    assert_eq!(
        traffic,
        (
            root.join("data/traffic/default.toml")
                .canonicalize()
                .unwrap(),
            7
        )
    );
}

/// The frame-time harness's drive (T-2100), which only a window can run: the game starts it for
/// `game/tests/traffic_frames.gd`.
const HARNESS_DRIVE: &str = include_str!("../../../game/tests/traffic_frames.toml");

/// The traffic data file an exercise file's text names and its traffic seed; the data file is relative to the
/// exercise file's folder, `folder` from this crate.
fn traffic_file(text: &str, folder: &str) -> (PathBuf, u64) {
    match traffic_of(text) {
        Ok(TrafficChoice::Data { data, seed }) => (
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(folder)
                .join(data)
                .canonicalize()
                .unwrap(),
            seed,
        ),
        other => panic!("not traffic from a data file: {other:?}"),
    }
}

/// The traffic data of `file`, read and checked as the simulation reads it.
fn traffic_data(file: &Path) -> TrafficConfig {
    TrafficConfig::from_toml(&std::fs::read_to_string(file).unwrap())
        .unwrap_or_else(|e| panic!("{}: {e}", file.display()))
}

/// T-2100: the frame-time harness's drive (`game/tests/traffic_frames.toml`) is the exercise `district` from another
/// start in the main road, with the same traffic seed, so the harness measures the drive the game ships, with one
/// stated exception. Its traffic data is its own (`game/tests/traffic_frames_data.toml`): the shipped data with more
/// arrivals an hour on the main road, under a name and a version of its own. At the shipped rate fewer than 50 road
/// users come near the harness's start (T-2229), and 50 are what it measures with.
#[test]
fn the_frame_harness_drive_is_the_district_from_another_start() {
    let (_, district) = EXERCISES
        .iter()
        .find(|(name, _)| *name == "district")
        .unwrap();
    let (own_file, own_seed) = traffic_file(HARNESS_DRIVE, "../../game/tests");
    let (shipped_file, shipped_seed) = traffic_file(district, "../../data/exercises");
    assert_eq!(own_seed, shipped_seed);
    let (mut own, shipped) = (traffic_data(&own_file), traffic_data(&shipped_file));
    assert_ne!(
        own.id(),
        shipped.id(),
        "the harness's traffic data goes by the shipped data's name and version"
    );
    assert!(
        own.arrivals.main_per_hour > shipped.arrivals.main_per_hour,
        "the harness's {} arrivals an hour on the main road are not more than the shipped {}",
        own.arrivals.main_per_hour,
        shipped.arrivals.main_per_hour
    );
    own.name = shipped.name.clone();
    own.version = shipped.version;
    own.arrivals.main_per_hour = shipped.arrivals.main_per_hour;
    assert_eq!(
        own, shipped,
        "the harness's traffic data differs from the shipped data in more than its name, its version and main_per_hour"
    );
    let mut busy = Exercise::from_toml(HARNESS_DRIVE).unwrap();
    let district = Exercise::from_toml(district).unwrap();
    assert_ne!(busy.start, district.start);
    busy.start = district.start;
    assert_eq!(busy, district);
}

/// T-2100: the frame-time harness's drive brings what the harness waits for. With the car standing at its start, the
/// brake held, 50 road users are near within the ten minutes the harness waits, and 50 or more stay near through
/// the minute after, which covers the 32 s it measures: 2 s to settle, then 10 s in each of three views. The harness
/// runs only in a window, so nothing else keeps this true: when the shipped arrivals went from 240 to 180 an hour
/// (T-2229), at most 49 came near and no test failed.
#[test]
fn the_frame_harness_drive_brings_50_road_users_near() {
    // The numbers below are the harness's own.
    let harness = include_str!("../../../game/tests/traffic_frames.gd");
    for line in [
        "const NEAR := 50",
        "const WAIT_MS := 600000",
        "const SETTLE_S := 2.0",
        "const VIEW_S := 10.0",
    ] {
        assert!(
            harness.lines().any(|said| said == line),
            "game/tests/traffic_frames.gd no longer says `{line}`: this test's numbers are the harness's"
        );
    }
    let (near, wait_s, after_s) = (50, 600, 60);
    let (file, seed) = traffic_file(HARNESS_DRIVE, "../../game/tests");
    let district = common::district();
    let mut config = common::on(&district, HARNESS_DRIVE);
    config.world.as_mut().unwrap().traffic = Some(TrafficSetup {
        config: traffic_data(&file),
        seed,
    });
    let mut sim = Sim::new_on(config, 1, Some(district.clone())).unwrap();
    let brake = Input::from_fractions(0.0, 1.0, 0.0, false);
    let second = u64::from(TICKS_PER_SECOND);
    let mut most = 0;
    let first = loop {
        let now = sim.traffic_view().len();
        if now >= near {
            break sim.tick();
        }
        most = most.max(now);
        assert!(
            sim.tick() < wait_s * second,
            "at most {most} road users near in the {wait_s} s the harness waits"
        );
        sim.step(brake);
    };
    while sim.tick() < first + after_s * second {
        sim.step(brake);
        let now = sim.traffic_view().len();
        assert!(
            now >= near,
            "{now} road users near at tick {}, after {near} at tick {first}: fewer within the {after_s} s after",
            sim.tick()
        );
    }
}

/// T-2100: the first wait of the traffic check (B1 of `game/tests/traffic.gd`) ends within its limit. With the car
/// standing at the district's start, the brake held, five road users have been faster than 2 m/s, one has come into
/// the list the game draws, one has left it and the order of those that stay has changed, all with a tenth of the
/// check's limit or more to spare. The game's checks are not part of these suites: when the shipped arrivals went from
/// 240 to 180 an hour (T-2229), the first road user left the list 36 s after the limit of that time, and no test here
/// failed.
#[test]
fn the_traffic_checks_first_wait_ends_within_its_limit() {
    // The numbers below are the check's own.
    let check = include_str!("../../../game/tests/traffic.gd");
    for line in ["const COVERAGE_S := 540.0", "const MOVING_MPS := 2.0"] {
        assert!(
            check.lines().any(|said| said == line),
            "game/tests/traffic.gd no longer says `{line}`: this test's numbers are the check's"
        );
    }
    let (limit_s, moving_mps) = (540, 2.0);
    let (_, drive) = EXERCISES
        .iter()
        .find(|(name, _)| *name == "district")
        .unwrap();
    let (file, seed) = traffic_file(drive, "../../data/exercises");
    let district = common::district();
    let mut config = common::on(&district, drive);
    config.world.as_mut().unwrap().traffic = Some(TrafficSetup {
        config: traffic_data(&file),
        seed,
    });
    let mut sim = Sim::new_on(config, 1, Some(district.clone())).unwrap();
    let brake = Input::from_fractions(0.0, 1.0, 0.0, false);
    let spare_from = limit_s * u64::from(TICKS_PER_SECOND) * 9 / 10;
    let mut moving = BTreeSet::new();
    let mut last: Vec<u64> = Vec::new();
    let (mut came, mut left, mut reordered) = (false, false, false);
    while moving.len() < 5 || !(came && left && reordered) {
        assert!(
            sim.tick() < spare_from,
            "by tick {} of the {limit_s} s the traffic check waits: {} road users faster than {moving_mps} m/s; one \
             came into the list: {came}; one left it: {left}; the order changed: {reordered}",
            sim.tick(),
            moving.len()
        );
        sim.step(brake);
        let view = sim.traffic_view();
        let now: Vec<u64> = view.iter().map(|user| user.identity).collect();
        moving.extend(
            view.iter()
                .filter(|user| user.speed > moving_mps)
                .map(|user| user.identity),
        );
        // As the check counts them: between two states, among the road users of both.
        let stayed_before: Vec<u64> = last.iter().copied().filter(|id| now.contains(id)).collect();
        let stayed_now: Vec<u64> = now.iter().copied().filter(|id| last.contains(id)).collect();
        if !stayed_now.is_empty() {
            came |= now.len() > stayed_now.len();
            left |= last.len() > stayed_before.len();
        }
        reordered |= stayed_before != stayed_now;
        last = now;
    }
}

/// Free driving from the origin facing north, with one obstacle 6 m ahead of the car's front.
fn obstacle_ahead(obstacle: &str) -> Sim {
    let text = format!(
        "key = \"test\"\nspeed_limit_kmh = 50.0\nstart = {{ x_m = 0.0, z_m = 0.0, heading_deg = 0.0 }}\n\
         {obstacle}\ngoal = \"free\"\n"
    );
    let mut sim = Sim::new(config(&text), 1).unwrap();
    select(&mut sim, Presses::DRIVE);
    sim
}

/// Drives at gentle throttle for six seconds; returns the furthest north (smallest z) the front of the car got.
fn drive_into(sim: &mut Sim) -> f32 {
    let (box_center, box_half) = sim_core::body_box(&sim.config().vehicle);
    let mut furthest = f32::MAX;
    for _ in 0..360 {
        sim.step(Input::from_fractions(0.3, 0.0, 0.0, false));
        let front = sim.vehicle().position[2] + box_center[2] - box_half[2];
        furthest = furthest.min(front);
    }
    furthest
}

#[test]
fn the_car_stops_against_a_parked_car_and_against_a_cone() {
    // The body's front is 2.08 m ahead of the centre of mass: the parked car's back is at z = -8.
    let mut sim = obstacle_ahead("parked_cars = [{ x0 = -0.9, z0 = -12.5, x1 = 0.9, z1 = -8.0 }]");
    let furthest = drive_into(&mut sim);
    let speed = sim.vehicle().forward_speed;
    println!(
        "parked car at z = -8: the front got to {furthest:.3}, speed after 6 s {speed:.3} m/s"
    );
    assert!(
        furthest > -8.05,
        "the car went into the parked car: front at {furthest}"
    );
    assert!(speed.abs() < 0.3, "the car did not stop: {speed} m/s");

    let mut sim = obstacle_ahead("cones = [{ x = 0.0, z = -8.18, r = 0.18 }]");
    let furthest = drive_into(&mut sim);
    println!("cone with its near side at z = -8: the front got to {furthest:.3}");
    assert!(
        furthest > -8.05,
        "the car went into the cone: front at {furthest}"
    );
    assert!(sim.vehicle().forward_speed.abs() < 0.3);
}
