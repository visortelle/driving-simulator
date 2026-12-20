//! Records the slalom drives `data/scenarios/slalom-clean.toml`, `slalom-wrong-side.toml` and `slalom-cone.toml`: a
//! scripted driver steers the simulated car through the cones of `data/exercises/slalom.toml` (pure pursuit of a
//! path, about 10 km/h) and prints the scenario file, its inputs held for five ticks each. The simulation is
//! deterministic, so the file replays exactly this drive. The clean drive weaves (west of the first cone, east of
//! the second and so on); with `wrong-side` the driver keeps west of every cone; with `cone` it weaves as the clean
//! drive does, but swings closer round the third cone, so the car's right side touches it. Run from the
//! driving-simulator folder:
//!   cargo run --example record_slalom > data/scenarios/slalom-clean.toml
//!   cargo run --example record_slalom wrong-side > data/scenarios/slalom-wrong-side.toml
//!   cargo run --example record_slalom cone > data/scenarios/slalom-cone.toml

use sim_core::{Exercise, Input, Look, PEDAL_FULL, Presses, Rules, Sim, SimConfig, VehicleParams};
use std::f32::consts::PI;
use std::fmt::Write;

/// Inputs change every this many ticks.
const HOLD: u64 = 5;
const TICKS: u64 = 1900;

/// How far the path swings to either side of the cones, metres.
const SWING: f32 = 2.3;

/// How far the `cone` drive's path swings round the third cone, metres. Each swing from 1.42 to 1.72 m in 2 cm
/// steps gives exactly one touch and a finish: below, the cone holds the car back until it cannot reach the finish
/// line in `TICKS`; above, the car passes clear.
const CLOSE: f32 = 1.6;

/// The drive to record, named by the first argument: none, `wrong-side` or `cone`.
#[derive(Clone, Copy, PartialEq)]
enum Drive {
    Clean,
    WrongSide,
    Cone,
}

/// The path's x at z: from x = 80 at the start (z = 78), half a wave west to the first cone (z = 64); then, when
/// weaving, `SWING` either side of the cones (12 m apart), otherwise `SWING` west of all of them; straight from the
/// last cone to the finish. The `cone` drive swings only `CLOSE` in the half wave round the third cone (z = 40),
/// between the two places where the path crosses the cones' line, so the path stays continuous.
fn path_x(z: f32, which: Drive) -> f32 {
    let s = 78.0 - z;
    if s < 14.0 {
        80.0 - SWING / 2.0 * (1.0 - (PI * s / 14.0).cos())
    } else if s < 62.0 && which != Drive::WrongSide {
        let swing = if which == Drive::Cone && (32.0..44.0).contains(&s) {
            CLOSE
        } else {
            SWING
        };
        80.0 - swing * (PI * (s - 14.0) / 12.0).cos()
    } else {
        80.0 - SWING
    }
}

/// The held controls for the next ticks: pure pursuit of a point 4 m ahead on the path, and the accelerator
/// holding 10 km/h. Values are rounded as the file writes them.
fn drive(sim: &Sim, which: Drive) -> (f32, f32) {
    let view = sim.vehicle();
    let [x, _, z] = view.position;
    let heading = sim_server::heading_deg(view.rotation).to_radians();
    let (ahead_z, ahead_x) = (z - 4.0, path_x(z - 4.0, which));
    let (dx, dz) = (ahead_x - x, ahead_z - z);
    // The car's right in ground coordinates (x east, z south): heading 0 faces -z.
    let right = dx * heading.cos() + dz * heading.sin();
    let curvature = 2.0 * right / (dx * dx + dz * dz);
    let speed_kmh = view.forward_speed * 3.6;
    let limit = 35f32.to_radians() / (1.0 + (speed_kmh / 40.0).powi(2));
    let steer = (2.7 * curvature).atan() / limit;
    let throttle = ((10.0 - speed_kmh) * 0.05 + 0.04).clamp(0.0, 0.4);
    let round = |v: f32| (v.clamp(-1.0, 1.0) * 1000.0).round() / 1000.0;
    (round(throttle), round(steer))
}

fn main() {
    let which = match std::env::args().nth(1).as_deref() {
        None => Drive::Clean,
        Some("wrong-side") => Drive::WrongSide,
        Some("cone") => Drive::Cone,
        Some(other) => panic!("no drive is called {other:?}: give none, wrong-side or cone"),
    };
    let header = "seed = 1\nvehicle = \"../vehicles/sedan.toml\"\nexercise = \"../exercises/slalom.toml\"\n\
                  rules = \"../rules/presets/default.toml\"\ntraffic = \"none\"\n";
    // The files the scenario names.
    let config = SimConfig {
        vehicle: VehicleParams::from_toml(include_str!("../../../data/vehicles/sedan.toml"))
            .unwrap(),
        exercise: Exercise::from_toml(include_str!("../../../data/exercises/slalom.toml")).unwrap(),
        rules: Rules::from_toml(include_str!("../../../data/rules/presets/default.toml")).unwrap(),
        world: None,
    };
    let mut sim = Sim::new(config, 1).unwrap();
    let mut out = String::new();
    let (what, route, expected) = match which {
        Drive::Clean => (
            "clean",
            "weaves through the cones, west of the first, east of the second and so on, and crosses the finish line. \
             Must raise no fault and finish",
            "[]",
        ),
        Drive::WrongSide => (
            "with faults",
            "keeps west of every cone, so the second and the fourth are passed on the wrong side (cone_missed, \
             twice), and crosses the finish line, which finishes the exercise",
            "[\"cone_missed\", \"cone_missed\"]",
        ),
        Drive::Cone => (
            "with faults",
            "weaves through the cones as the clean drive does, but swings closer round the third, so the car's \
             right side touches it and slides along it (cone_touched, once), and crosses the finish line, which \
             finishes the exercise",
            "[\"cone_touched\"]",
        ),
    };
    writeln!(out, "# Recorded drive, {what}: \"slalom\". With the brake held: D, a look in the centre mirror, then over").unwrap();
    writeln!(
        out,
        "# the left shoulder; then a scripted driver at about 10 km/h {route}."
    )
    .unwrap();
    writeln!(out, "# Written by crates/sim-server/examples/record_slalom.rs (inputs held five ticks each); not edited by hand.").unwrap();
    writeln!(out, "# Run: sim-headless <this file> --check\n").unwrap();
    write!(
        out,
        "{header}ticks = {TICKS}\nexpect_faults = {expected}\nexpect_finished = true\n"
    )
    .unwrap();
    let mut held = (0.0, 0.0);
    for tick in 0..TICKS {
        let input = match tick {
            0 => Input {
                brake: PEDAL_FULL,
                presses: Presses::DRIVE,
                look: Look::CentreMirror,
                ..Input::default()
            },
            1..40 => Input {
                brake: PEDAL_FULL,
                look: Look::CentreMirror,
                ..Input::default()
            },
            40..80 => Input {
                brake: PEDAL_FULL,
                look: Look::LeftShoulder,
                ..Input::default()
            },
            _ => {
                if tick % HOLD == 0 {
                    let next = drive(&sim, which);
                    if next != held || tick == 80 {
                        held = next;
                        write!(
                            out,
                            "\n[[input]]\ntick = {tick}\nthrottle = {}\nsteer = {}\n",
                            held.0, held.1
                        )
                        .unwrap();
                    }
                }
                Input::from_fractions(held.0, 0.0, held.1, false)
            }
        };
        match tick {
            0 => out.push_str("\n[[input]]\ntick = 0\nbrake = 1.0\npress = [\"drive\"]\nlook = \"centre_mirror\"\n"),
            40 => out.push_str("\n[[input]]\ntick = 40\nbrake = 1.0\nlook = \"left_shoulder\"\n"),
            _ => {}
        }
        sim.step(input);
    }
    print!("{out}");
    eprintln!(
        "faults {:?}, finished at {:?}",
        sim.faults()
            .iter()
            .map(|f| f.kind.key())
            .collect::<Vec<_>>(),
        sim.attempt().finished_at
    );
}
