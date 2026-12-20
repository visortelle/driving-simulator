//! A vehicle of three axles, described by a file in this folder, drives, turns, stops and goes on from a snapshot with
//! no change to the code (SPEC-sim-vehicles, criterion 2); and what one more axle costs.

mod common;

#[path = "common/shoulders.rs"]
mod shoulders;

use sim_core::{Input, Presses, Selector, Sim, SimConfig, VehicleParams};
use std::time::Instant;

const THREE_AXLES: &str = include_str!("vehicles/three-axle.toml");

/// The vehicle of three axles, driving freely.
fn three_axles() -> SimConfig {
    SimConfig {
        vehicle: VehicleParams::from_toml(THREE_AXLES).unwrap(),
        ..common::sedan()
    }
}

#[test]
fn a_three_axle_vehicle_file_drives_with_no_change_to_the_code() {
    let mut sim = Sim::new(three_axles(), 1).unwrap();
    // It drives as the file's first variant.
    let vehicle = &sim.config().vehicle;
    assert_eq!(vehicle.chosen_variant.as_deref(), Some("standard"));
    assert_eq!(vehicle.steering, vehicle.variant[0].steering);
    assert_eq!(vehicle.drivetrain, vehicle.variant[0].drivetrain);

    // It stands in P on its six wheels.
    common::hold(&mut sim, Input::default(), 60);
    let view = sim.vehicle();
    assert_eq!(view.wheels.len(), 6);
    assert!(view.wheels.iter().all(|wheel| wheel.in_contact));
    assert!(
        view.forward_speed.abs() < 0.01,
        "{} m/s",
        view.forward_speed
    );

    // It drives off, reaches 20 km/h within ten seconds, and turns right: by more than 30 degrees in two seconds.
    common::select(&mut sim, Presses::DRIVE);
    assert_eq!(sim.vehicle().selector, Selector::Drive);
    let ticks = common::accelerate_to(&mut sim, 20.0);
    assert!(ticks < 600, "20 km/h took {ticks} ticks");
    let ahead = common::forward(&sim.vehicle());
    common::hold(&mut sim, Input::from_fractions(0.1, 0.0, 1.0, false), 120);
    let view = sim.vehicle();
    let now = common::forward(&view);
    let along = ahead[0] * now[0] + ahead[2] * now[2];
    assert!(
        along < 30f32.to_radians().cos(),
        "it turned too little: {along}"
    );
    assert!(now[0] > 0.0, "it turned to the left: {now:?}");
    assert!(common::up(&view)[1] > 0.95, "it tipped over");

    // It stops within six seconds, and stands in P.
    common::hold(&mut sim, Input::from_fractions(0.0, 1.0, 0.0, false), 360);
    common::select(&mut sim, Presses::PARK);
    common::hold(&mut sim, Input::default(), 60);
    let view = sim.vehicle();
    assert_eq!(view.selector, Selector::Park);
    assert!(
        view.forward_speed.abs() < 0.01,
        "{} m/s",
        view.forward_speed
    );
    assert!(view.wheels.iter().all(|wheel| wheel.in_contact));
}

/// The restored simulation is the same before any tick, since the server shows it at once.
#[test]
fn a_three_axle_snapshot_restores_with_its_view_and_goes_on_the_same() {
    let mut sim = Sim::new(three_axles(), 7).unwrap();
    common::select(&mut sim, Presses::DRIVE);
    common::hold(&mut sim, Input::from_fractions(0.6, 0.0, 0.0, false), 120);
    common::hold(&mut sim, Input::from_fractions(0.3, 0.0, 0.8, false), 30);
    let view = sim.vehicle();
    let steer = |wheel: usize| view.wheels[wheel].steer;
    assert!(steer(0) > 0.1 && steer(2) > 0.05 && steer(4) == 0.0);

    let mut restored = Sim::from_snapshot(&sim.snapshot()).unwrap();
    assert_eq!(restored.vehicle(), view);
    assert_eq!(
        restored.config().vehicle.chosen_variant.as_deref(),
        Some("standard")
    );
    for tick in 0..120 {
        let steer = if tick < 60 { -0.6 } else { 0.2 };
        let input = Input::from_fractions(0.4, 0.0, steer, false);
        sim.step(input);
        restored.step(input);
    }
    assert_eq!(restored.snapshot(), sim.snapshot());
}

/// A unit for `an_axle_costs`: `axles` axles, the first in front and steered, the second driven.
fn unit(axles: usize) -> VehicleParams {
    let mut text = r#"
name = "A unit"
class = "truck"
[body]
mass_kg = 20000.0
length_m = 10.0
width_m = 2.5
height_m = 3.5
ground_clearance_m = 0.4
centre_of_mass_height_m = 1.3
front_axle_load_share = 0.35
[[shape]]
from_m = [-1.25, 0.4, -5.0]
to_m = [1.25, 3.5, 5.0]
[tyres]
friction = 0.8
rolling_resistance = 0.006
[drivetrain]
scheme = "automatic_v0"
max_force_n = 60000.0
max_power_kw = 250.0
reverse_max_speed_kmh = 15.0
[drivetrain.starter]
lock = "park_or_neutral"
time_s = 1.0
[brakes]
max_force_n = 120000.0
handbrake_force_n = 0.0
[steering]
max_angle_deg = 40.0
turns_lock_to_lock = 4.0
half_angle_speed_kmh = 40.0
rate_deg_per_s = 60.0
[aero]
drag_area_m2 = 5.0
[controls]
indicator_flashes_per_minute = 90.0
indicator_cancel_arm_deg = 5.0
indicator_cancel_release_deg = 2.0
"#
    .to_string();
    for axle in 0..axles {
        text += &format!(
            r#"
[[axle]]
group = "{group}"
behind_first_m = {behind:?}
track_m = 2.0
steer = {steer:?}
driven = {driven}
tyres = "single"
liftable = false
radius_m = 0.5
width_m = 0.3
stiffness_n_per_m = 300000.0
damping_compression_ns_per_m = 15000.0
damping_rebound_ns_per_m = 25000.0
travel_m = 0.1
brake_share = {brake:?}
handbrake = false
"#,
            group = if axle == 0 { "front" } else { "rear" },
            behind = if axle == 0 {
                0.0
            } else {
                3.0 + 1.25 * axle as f32
            },
            steer = if axle == 0 { 1.0 } else { 0.0 },
            driven = axle == 1,
            brake = 1.0 / axles as f32,
        );
    }
    VehicleParams::from_toml(&text).unwrap()
}

/// What one more axle costs (SPEC-sim-vehicles, Performance): in a whole tick of the simulation, driving freely on the
/// training ground, and in a snapshot. Run by hand, in a release build:
/// `cargo test --release -p sim-core --test axles an_axle_costs -- --ignored --nocapture`.
#[test]
#[ignore = "a measurement, run by hand in a release build"]
fn an_axle_costs() {
    const TICKS: u32 = 3000;
    const ROUNDS: usize = 21;
    let counts = [2, 3, 4, 5];
    let configs = counts.map(|axles| SimConfig {
        vehicle: unit(axles),
        rules: shoulders::rules(),
        ..common::sedan()
    });
    // The counts take turns, so whatever else the machine does slows them alike; the first round only warms up.
    let mut runs: [Vec<f64>; 4] = Default::default();
    for round in 0..=ROUNDS {
        for (config, runs) in configs.iter().zip(&mut runs) {
            let mut sim = Sim::new(config.clone(), 1).unwrap();
            common::select(&mut sim, Presses::DRIVE);
            let started = Instant::now();
            common::hold(
                &mut sim,
                Input::from_fractions(0.2, 0.0, 0.05, false),
                TICKS,
            );
            if round > 0 {
                runs.push(started.elapsed().as_secs_f64() * 1e6 / f64::from(TICKS));
            }
        }
    }
    let mut micros = Vec::new();
    let mut bytes = Vec::new();
    for ((axles, config), runs) in counts.iter().zip(configs).zip(&mut runs) {
        runs.sort_by(f64::total_cmp);
        micros.push(runs[ROUNDS / 2]);
        bytes.push(Sim::new(config, 1).unwrap().snapshot().len());
        println!(
            "{axles} axles: {:.2} microseconds a tick, the middle of {ROUNDS} runs ({:.2} to {:.2}); a snapshot of {} bytes",
            runs[ROUNDS / 2],
            runs[0],
            runs[ROUNDS - 1],
            bytes[bytes.len() - 1]
        );
    }
    // The slope of the least-squares line through the four points.
    let (mean_x, mean_y) = (3.5, micros.iter().sum::<f64>() / 4.0);
    let (up, across) = counts
        .iter()
        .zip(&micros)
        .fold((0.0, 0.0), |(up, across), (x, y)| {
            let dx = *x as f64 - mean_x;
            (up + dx * (y - mean_y), across + dx * dx)
        });
    let steps: Vec<usize> = bytes.windows(2).map(|pair| pair[1] - pair[0]).collect();
    println!(
        "one more axle: {:.2} microseconds a tick; {steps:?} bytes of a snapshot",
        up / across
    );
}
