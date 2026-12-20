//! Helpers shared by sim-core's integration tests: the shipped sedan and a few measurements.
#![allow(dead_code)]

use std::sync::Arc;

use sim_core::{
    Exercise, Input, PEDAL_FULL, Presses, Profile, RoadMap, Rules, Sim, SimConfig, VehicleParams,
    VehicleView, WorldConfig,
};

pub const SEDAN: &str = include_str!("../../../../data/vehicles/sedan.toml");
pub const RULES: &str = include_str!("../../../../data/rules/presets/default.toml");

pub const DISTRICT: &str = include_str!("../../../../data/worlds/district.toml");
pub const PROFILE: &str = include_str!("../../../../data/rules/countries/generic-right.toml");

/// Every exercise file, by name.
pub const EXERCISES: [(&str, &str); 9] = [
    (
        "district",
        include_str!("../../../../data/exercises/district.toml"),
    ),
    (
        "district_route",
        include_str!("../../../../data/exercises/district_route.toml"),
    ),
    ("free", include_str!("../../../../data/exercises/free.toml")),
    (
        "bay_forwards",
        include_str!("../../../../data/exercises/bay_forwards.toml"),
    ),
    (
        "bay_reverse",
        include_str!("../../../../data/exercises/bay_reverse.toml"),
    ),
    (
        "parallel",
        include_str!("../../../../data/exercises/parallel.toml"),
    ),
    (
        "slalom",
        include_str!("../../../../data/exercises/slalom.toml"),
    ),
    (
        "emergency_stop",
        include_str!("../../../../data/exercises/emergency_stop.toml"),
    ),
    (
        "stop_line",
        include_str!("../../../../data/exercises/stop_line.toml"),
    ),
];

/// The sedan, free driving from the origin facing north, the default rules.
pub fn sedan() -> SimConfig {
    config(include_str!("../../../../data/exercises/free.toml"))
}

/// The sedan in the exercise of the given file's text, the default rules.
pub fn config(exercise: &str) -> SimConfig {
    SimConfig {
        vehicle: VehicleParams::from_toml(SEDAN).unwrap(),
        exercise: Exercise::from_toml(exercise).unwrap(),
        rules: Rules::from_toml(RULES).unwrap(),
        world: None,
    }
}

/// The district, generated from its description as `./run.sh` does.
pub fn district() -> Arc<RoadMap> {
    let network = district_gen::generate_from_toml(DISTRICT).unwrap();
    Arc::new(RoadMap::new(network).unwrap())
}

/// The sedan in the exercise of the given file's text, on `map` under the generic profile.
pub fn on(map: &RoadMap, exercise: &str) -> SimConfig {
    SimConfig {
        world: Some(WorldConfig::new(map, Profile::from_toml(PROFILE).unwrap())),
        ..config(exercise)
    }
}

/// A new simulation whose car has been moved from P to D (one tick, with the brake pressed).
pub fn new_sim(seed: u64) -> Sim {
    let mut sim = Sim::new(sedan(), seed).unwrap();
    select(&mut sim, Presses::DRIVE);
    sim
}

/// One tick with the brake pressed and the selector pressed toward `press`.
pub fn select(sim: &mut Sim, press: Presses) {
    sim.step(Input {
        brake: PEDAL_FULL,
        presses: press,
        ..Input::default()
    });
}

pub fn hold(sim: &mut Sim, input: Input, ticks: u32) {
    for _ in 0..ticks {
        sim.step(input);
    }
}

pub fn kmh(view: &VehicleView) -> f32 {
    view.forward_speed * 3.6
}

/// The car's forward direction in the world (unit vector).
pub fn forward(view: &VehicleView) -> [f32; 3] {
    rotate(view.rotation, [0.0, 0.0, -1.0])
}

/// The car's up direction in the world (unit vector).
pub fn up(view: &VehicleView) -> [f32; 3] {
    rotate(view.rotation, [0.0, 1.0, 0.0])
}

/// Rotates `v` by the quaternion `q` = (x, y, z, w).
fn rotate(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
    let [x, y, z, w] = q;
    // t = 2 * (q.xyz × v); v' = v + w * t + q.xyz × t
    let t = [
        2.0 * (y * v[2] - z * v[1]),
        2.0 * (z * v[0] - x * v[2]),
        2.0 * (x * v[1] - y * v[0]),
    ];
    [
        v[0] + w * t[0] + (y * t[2] - z * t[1]),
        v[1] + w * t[1] + (z * t[0] - x * t[2]),
        v[2] + w * t[2] + (x * t[1] - y * t[0]),
    ]
}

pub fn horizontal_distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Full accelerator until the car reaches `target_kmh`; returns the ticks it took. Panics after a minute.
pub fn accelerate_to(sim: &mut Sim, target_kmh: f32) -> u32 {
    let full = Input::from_fractions(1.0, 0.0, 0.0, false);
    let mut ticks = 0;
    while kmh(&sim.vehicle()) < target_kmh {
        sim.step(full);
        ticks += 1;
        assert!(
            ticks < 60 * 60,
            "the car did not reach {target_kmh} km/h within a minute"
        );
    }
    ticks
}
