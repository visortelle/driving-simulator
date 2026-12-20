//! The drivetrain in a whole simulation (SPEC-sim-vehicles, criterion 3): the engine at a drive's start; a vehicle with
//! a manual gearbox that moves off, stalls, and goes on from a snapshot; and what its tick costs.

mod common;
#[path = "common/start.rs"]
mod start;

use sim_core::{
    EngineAtStart, Gear, Input, Lever, Presses, Selector, Sim, SimConfig, VehicleParams,
    VehicleView, pedal_from_fraction,
};
use std::time::Instant;

const MANUAL: &str = include_str!("vehicles/manual.toml");

/// The test vehicle with a manual gearbox, driving freely.
fn manual() -> SimConfig {
    SimConfig {
        vehicle: VehicleParams::from_toml(MANUAL).unwrap(),
        ..common::sedan()
    }
}

fn with_engine(config: SimConfig, at_start: EngineAtStart) -> SimConfig {
    let mut config = config;
    config.vehicle.engine_at_start = Some(at_start);
    config
}

/// The pedals, with the lever in first.
fn in_first(throttle: f32, brake: f32, clutch: f32) -> Input {
    Input {
        clutch: pedal_from_fraction(clutch),
        lever: Lever::Slot1,
        ..Input::from_fractions(throttle, brake, 0.0, false)
    }
}

/// How long `driver` drives.
const DRIVE: u32 = 480;

/// The driver at each tick of a drive that moves off in first, drives on, and brakes to a stand in gear.
fn driver(tick: u32) -> Input {
    match tick {
        0..30 => in_first(0.0, 0.0, 1.0),
        // The clutch let in through its bite, in two seconds.
        30..150 => in_first(0.3, 0.0, 0.65 - 0.3 * (tick - 30) as f32 / 120.0),
        150..330 => in_first(0.3, 0.0, 0.0),
        // The clutch is left alone.
        _ => in_first(0.0, 0.4, 0.0),
    }
}

/// How fast the wheels turn the engine in first, in radians a second, at the speed of `view`.
fn turned(config: &SimConfig, view: &VehicleView) -> f32 {
    let vehicle = &config.vehicle;
    let gearbox = vehicle.drivetrain.gearbox.as_ref().unwrap();
    view.forward_speed / vehicle.axle[0].radius_m * (gearbox.ratios[0] * gearbox.final_drive)
}

/// The car does not move, with the accelerator all the way down for two seconds.
fn goes_nowhere(sim: &mut Sim) {
    let before = sim.vehicle().position;
    common::hold(sim, in_first(1.0, 0.0, 0.0), 120);
    let moved = common::horizontal_distance(sim.vehicle().position, before);
    assert!(moved < 0.01, "it moved {moved} m");
}

#[test]
fn the_sedan_with_its_engine_off_at_the_start_stays_where_it_is() {
    let off = with_engine(common::sedan(), EngineAtStart::Off);
    let mut sim = Sim::new(off, 1).unwrap();
    common::select(&mut sim, Presses::DRIVE);
    goes_nowhere(&mut sim);
    let view = sim.vehicle();
    assert_eq!(view.selector, Selector::Drive);
    assert!(!view.drivetrain.ignition && !view.drivetrain.running);

    // The word "running", and no word, are the sedan of before.
    let running = with_engine(common::sedan(), EngineAtStart::Running);
    for config in [running, common::sedan()] {
        let mut sim = Sim::new(config, 1).unwrap();
        common::select(&mut sim, Presses::DRIVE);
        common::hold(&mut sim, Input::from_fractions(1.0, 0.0, 0.0, false), 120);
        let view = sim.vehicle();
        assert!(view.drivetrain.ignition && view.drivetrain.running);
        assert!(view.forward_speed > 5.0, "{} m/s", view.forward_speed);
    }
}

#[test]
fn a_manuals_engine_starts_and_resets_as_the_configuration_says() {
    let mut off = Sim::new(with_engine(manual(), EngineAtStart::Off), 1).unwrap();
    let mut fresh = Sim::new(manual(), 1).unwrap();
    let mut stalled = Sim::new(manual(), 1).unwrap();
    let view = off.vehicle().drivetrain;
    assert!(!view.ignition && !view.running && view.engine_speed == 0.0);
    let view = fresh.vehicle().drivetrain;
    assert!(view.ignition && view.running);
    assert_eq!(
        (view.engine_speed * 60.0 / std::f32::consts::TAU).round(),
        800.0
    );

    // In first with the clutch let go at once, the one that is off goes nowhere, and the one that runs stalls.
    for sim in [&mut off, &mut stalled] {
        common::hold(sim, in_first(0.0, 0.0, 1.0), 10);
    }
    goes_nowhere(&mut off);
    common::hold(&mut stalled, in_first(0.0, 0.0, 0.0), 60);
    let view = stalled.vehicle().drivetrain;
    assert!(view.ignition && !view.running);

    let reset = Input {
        reset: true,
        ..Input::default()
    };
    off.step(reset);
    stalled.step(reset);
    fresh.step(Input::default());
    let view = off.vehicle().drivetrain;
    assert!(!view.ignition && !view.running && view.taken == Some(Gear::Neutral));
    assert_eq!(stalled.vehicle().drivetrain, fresh.vehicle().drivetrain);
}

/// The clutch slips first, with the engine the faster; then it holds, and the engine turns as the wheels turn it. The
/// view after a tick shows the speed the next tick's drivetrain reads, so a held engine's speed is the one of the view
/// before.
#[test]
fn a_manual_moves_off_with_its_clutch_slipping_and_then_held() {
    let mut sim = Sim::new(manual(), 1).unwrap();
    let (mut slipped, mut held) = (0, 0);
    for tick in 0..330 {
        let side = turned(sim.config(), &sim.vehicle());
        sim.step(driver(tick));
        let view = sim.vehicle().drivetrain;
        assert!(view.running, "tick {tick}: it stalled");
        assert_eq!(view.taken, Some(Gear::Forward(1)), "tick {tick}");
        if view.held {
            assert_eq!(view.engine_speed, side, "tick {tick}: it holds");
            held += 1;
        } else if tick > 30 {
            assert_eq!(held, 0, "tick {tick}: it slips again");
            assert!(
                view.engine_speed > side,
                "tick {tick}: the engine is the slower"
            );
            slipped += 1;
        }
    }
    assert!(
        slipped >= 10 && held >= 60,
        "slipped {slipped} ticks, held {held}"
    );
    let speed = sim.vehicle().forward_speed;
    assert!(speed > 3.0, "{speed} m/s");
}

#[test]
fn a_manual_stalls_with_its_clutch_let_in_at_once_and_the_tick_of_the_stall_is_the_last_that_drives()
 {
    let mut sim = Sim::new(manual(), 1).unwrap();
    common::hold(&mut sim, in_first(0.0, 0.0, 1.0), 30);
    let mut stalled = false;
    for tick in 0..120 {
        let before = sim.vehicle().forward_speed;
        sim.step(in_first(0.0, 0.0, 0.0));
        let view = sim.vehicle();
        let gained = view.forward_speed - before;
        if stalled {
            // A little, once it stands: its body rocks on its springs.
            assert!(
                gained < 0.002,
                "tick {tick}: the stalled engine gave {gained} m/s"
            );
        } else {
            assert!(gained > 0.1, "tick {tick}: the engine gave {gained} m/s");
        }
        stalled = !view.drivetrain.running;
    }
    let view = sim.vehicle();
    assert!(stalled && view.drivetrain.ignition);
    assert!(
        view.forward_speed.abs() < 0.01,
        "{} m/s",
        view.forward_speed
    );
    goes_nowhere(&mut sim);
}

#[test]
fn a_manual_braked_to_a_stand_in_gear_stalls_and_stays() {
    let mut sim = Sim::new(manual(), 1).unwrap();
    for tick in 0..DRIVE {
        sim.step(driver(tick));
    }
    let view = sim.vehicle();
    assert!(view.drivetrain.ignition && !view.drivetrain.running);
    assert_eq!(view.drivetrain.taken, Some(Gear::Forward(1)));
    assert!(
        view.forward_speed.abs() < 0.01,
        "{} m/s",
        view.forward_speed
    );
    goes_nowhere(&mut sim);
}

#[test]
fn a_manuals_snapshot_restores_with_its_view_and_goes_on_the_same_and_so_does_a_second_run() {
    let mut sim = Sim::new(manual(), 7).unwrap();
    let mut restored = Vec::new();
    for tick in 0..DRIVE {
        // The clutch slips, the clutch holds, and the engine has stalled.
        for (at, held, running) in [(60, false, true), (200, true, true), (400, false, false)] {
            if tick == at {
                let view = sim.vehicle();
                let found = (view.drivetrain.held, view.drivetrain.running);
                assert_eq!(found, (held, running), "tick {tick}");
                let copy = Sim::from_snapshot(&sim.snapshot()).unwrap();
                assert_eq!(copy.vehicle(), view, "tick {tick}");
                restored.push(copy);
            }
        }
        sim.step(driver(tick));
        for copy in &mut restored {
            copy.step(driver(tick));
        }
    }
    let mut again = Sim::new(manual(), 7).unwrap();
    for tick in 0..DRIVE {
        again.step(driver(tick));
    }
    restored.push(again);
    assert_eq!(restored.len(), 4);
    for copy in restored {
        assert!(copy.snapshot() == sim.snapshot());
    }
}

/// With the smallest inertia a file may give, an engine's speed changes by thousands of radians a second in a tick: in
/// neutral, moving off, and stalling, every state still restores and every number of the view is a number.
#[test]
fn every_state_a_manual_reaches_restores() {
    let mut config = manual();
    let engine = config.vehicle.drivetrain.engine.as_mut().unwrap();
    engine.inertia_kgm2 = 0.001;
    let mut sim = Sim::new(config, 1).unwrap();
    let (mut fastest, mut held) = (0.0f32, 0);
    for tick in 0..420 {
        sim.step(match tick {
            0..20 => Input::from_fractions(1.0, 0.0, 0.0, false),
            20..30 => in_first(1.0, 0.0, 1.0),
            // A tenth of what the clutch can pass, until the car is fast enough for the engine to hold.
            30..120 => in_first(1.0, 0.0, 0.62),
            120..210 => in_first(1.0, 0.0, 0.0),
            210..360 => in_first(1.0, 1.0, 1.0),
            // Let go at once.
            360..390 => in_first(0.0, 0.0, 0.0),
            _ => in_first(1.0, 0.0, 0.0),
        });
        let view = sim.vehicle();
        let restored = Sim::from_snapshot(&sim.snapshot());
        let restored = restored.unwrap_or_else(|e| panic!("tick {tick}: {e}"));
        assert_eq!(restored.vehicle(), view, "tick {tick}");
        let wheels = view.wheels.iter();
        let mut numbers = wheels
            .flat_map(|wheel| wheel.center.into_iter().chain([wheel.steer, wheel.spin]))
            .chain(view.position)
            .chain(view.rotation)
            .chain(view.velocity)
            .chain([
                view.forward_speed,
                view.steering,
                view.drivetrain.engine_speed,
            ]);
        assert!(numbers.all(f32::is_finite), "tick {tick}: {view:?}");
        fastest = fastest.max(view.drivetrain.engine_speed);
        held += u32::from(view.drivetrain.held);
        let stalled = !view.drivetrain.running;
        assert_eq!(stalled, tick >= 360, "tick {tick}: {:?}", view.drivetrain);
    }
    // It turned far past its largest speed, and its clutch held.
    assert!(
        fastest > 1000.0 && held >= 30,
        "{fastest} rad/s, held {held} ticks"
    );
}

/// What an engine, a clutch and gears cost in a whole tick of the simulation, driving freely on the training ground in
/// first: the test vehicle against itself with the sedan's drivetrain. Run by hand, in a release build:
/// `cargo test --release -p sim-core --test drivetrain a_manual_gearbox_costs -- --ignored --nocapture`.
#[test]
#[ignore = "a measurement, run by hand in a release build"]
fn a_manual_gearbox_costs() {
    const TICKS: u32 = 3000;
    const ROUNDS: usize = 21;
    let mut automatic = manual();
    automatic.vehicle.drivetrain = common::sedan().vehicle.drivetrain;
    let configs = [("manual", manual()), ("automatic_v0", automatic)];
    // The two take turns, so whatever else the machine does slows them alike; the first round only warms up.
    let mut runs: [Vec<f64>; 2] = Default::default();
    for round in 0..=ROUNDS {
        for ((_, config), runs) in configs.iter().zip(&mut runs) {
            let mut sim = Sim::new(config.clone(), 1).unwrap();
            common::select(&mut sim, Presses::DRIVE);
            for tick in 0..300 {
                sim.step(driver(tick));
            }
            let held = Input {
                steer: Input::from_fractions(0.0, 0.0, 0.05, false).steer,
                ..in_first(0.2, 0.0, 0.0)
            };
            let started = Instant::now();
            common::hold(&mut sim, held, TICKS);
            if round > 0 {
                runs.push(started.elapsed().as_secs_f64() * 1e6 / f64::from(TICKS));
            }
            let view = sim.vehicle();
            assert!(view.forward_speed > 1.0 && view.drivetrain.running);
            assert_eq!(
                view.drivetrain.held,
                config.vehicle.drivetrain.engine.is_some()
            );
        }
    }
    for ((name, _), runs) in configs.iter().zip(&mut runs) {
        runs.sort_by(f64::total_cmp);
        println!(
            "{name}: {:.2} microseconds a tick, the middle of {ROUNDS} runs ({:.2} to {:.2})",
            runs[ROUNDS / 2],
            runs[0],
            runs[ROUNDS - 1]
        );
    }
}

/// Whole ticks and complete snapshot admission (including checksums). The large file has two 32-point
/// curves. Damage only one field in the saved table, keeping the envelope and checksum valid.
#[test]
#[ignore = "a measurement, run by hand in a release build"]
fn starter_and_restoration_costs() {
    fn damaged(sim: &Sim, bytes: &[u8]) -> Vec<u8> {
        type Envelope<'a> = ([u8; 4], u16, &'a str, (&'a str, Option<u64>), u64, Vec<u8>);
        let (magic, version, build, setup, _, mut body) =
            postcard::from_bytes::<Envelope>(bytes).unwrap();
        let mut table = sim.config().vehicle.drivetrain.clone();
        let good = postcard::to_stdvec(&table).unwrap();
        table.clutch.as_mut().unwrap().max_torque_nm = 0.0;
        let bad = postcard::to_stdvec(&table).unwrap();
        let hits: Vec<_> = body
            .windows(good.len())
            .enumerate()
            .filter_map(|(i, part)| (part == good).then_some(i))
            .collect();
        assert_eq!(hits.len(), 1);
        body[hits[0]..hits[0] + good.len()].copy_from_slice(&bad);
        postcard::to_stdvec(&(magic, version, build, setup, sim_core::fnv1a64(&body), body))
            .unwrap()
    }
    const SAMPLES: usize = 101;
    const BATCH: u32 = 32;
    for large in [false, true] {
        let mut config = manual();
        if large {
            let engine = config.vehicle.drivetrain.engine.as_mut().unwrap();
            // The final point still lies below the sampled speeds, exercising both full scans.
            let points = |nm| (0..32_u8).map(|i| [f32::from(i), nm]).collect();
            engine.full_torque_nm = points(120.0);
            engine.holding_torque_nm = points(20.0);
            let starter = config.vehicle.drivetrain.starter.as_mut().unwrap();
            starter.time_s = 60.0;
            starter.wait_s = Some(60.0);
            starter.wait_factor = Some(10.0);
        }
        for start in [EngineAtStart::Running, EngineAtStart::Off] {
            let turning = start == EngineAtStart::Off;
            let mut sim = Sim::new(with_engine(config.clone(), start), 1).unwrap();
            let input = Input {
                starter: turning,
                clutch: u16::MAX,
                ..Input::default()
            };
            sim.step(Input {
                presses: if turning {
                    Presses::IGNITION
                } else {
                    Presses::NONE
                },
                ..input
            });
            let saved = sim.snapshot();
            let bad = damaged(&sim, &saved);
            let error = sim.restore(&bad).unwrap_err().to_string();
            assert!(error.contains("drivetrain.clutch.max_torque_nm"), "{error}");
            let mut runs: [Vec<f64>; 3] = Default::default();
            for round in 0..=SAMPLES {
                sim.restore(&saved).unwrap();
                for (i, samples) in runs.iter_mut().enumerate() {
                    let before = Instant::now();
                    for _ in 0..BATCH {
                        match i {
                            0 => sim.step(input),
                            1 => sim.restore(&saved).unwrap(),
                            _ => assert!(sim.restore(&bad).is_err()),
                        }
                    }
                    if round > 0 {
                        samples.push(before.elapsed().as_secs_f64() * 1e6 / f64::from(BATCH));
                    }
                    if i == 0 {
                        let view = sim.vehicle().drivetrain;
                        assert_eq!(view.running, !turning);
                        assert_eq!(view.turning, turning);
                    }
                }
            }
            let [tick, load, refuse] = runs.map(|mut times| {
                times.sort_by(f64::total_cmp);
                times[SAMPLES / 2]
            });
            println!(
                "large={large}, start={start:?}, {} bytes, median of {SAMPLES} batches of {BATCH}, microseconds per operation: tick {tick:.3}, restore {load:.3}, refuse {refuse:.3}",
                saved.len()
            );
        }
    }
}

/// An extended turn crosses a key frame with its wait already over. After a stall, restart,
/// then reset late with ignition and starter applied on the reset tick itself.
#[test]
fn every_start_phase_restores_and_continues() {
    let config = with_engine(manual(), EngineAtStart::Off);
    let mut sim = Sim::new(config, 7).unwrap();
    let mut full = sim_core::Recorder::start(&sim);
    let mut short = sim_core::Recorder::start(&sim).within(1);
    let sample = |s: &Sim| {
        (
            s.snapshot(),
            s.vehicle(),
            s.events().to_vec(),
            s.faults().to_vec(),
        )
    };
    let mut saves = vec![sample(&sim)];
    for tick in 1..=start::END {
        let input = start::input(tick);
        sim.step(input);
        let view = sim.vehicle().drivetrain;
        assert_eq!(view.ignition, tick >= 45, "tick {tick}");
        assert_eq!(
            view.running,
            matches!(tick, 363 | 429..=449 | 629..),
            "tick {tick}"
        );
        assert_eq!(
            view.turning,
            matches!(tick, 184..=362 | 370..=428 | 450..=628),
            "tick {tick}"
        );
        assert_eq!(
            view.lamps.wait,
            matches!(tick, 45..=224 | 450..=628),
            "tick {tick}"
        );
        if tick == 450 {
            assert_eq!(sim.events(), &[sim_core::Event::Reset]);
        }
        full.record(input, &sim);
        short.record(input, &sim);
        saves.push(sample(&sim));
    }

    let full = sim_core::Replay::from_bytes(&full.replay().to_bytes()).unwrap();
    let short = sim_core::Replay::from_bytes(&short.replay().to_bytes()).unwrap();
    assert_eq!(short.start_tick(), 600);
    let mut restored = Sim::new(common::sedan(), 3).unwrap();
    for at in start::BOUNDARIES {
        let bytes = &saves[at as usize].0;
        let mut copy = Sim::from_snapshot(bytes).unwrap();
        restored.restore(bytes).unwrap();
        let mut replayed = full.state_at(at).unwrap();
        if at >= short.start_tick() {
            assert_eq!(short.state_at(at).unwrap().snapshot(), *bytes);
        }
        for tick in at..=full.end_tick() {
            let (expected, vehicle, events, faults) = &saves[tick as usize];
            for resumed in [&copy, &restored, &replayed] {
                assert!(
                    resumed.snapshot() == *expected,
                    "restored at {at}, now {tick}"
                );
                assert_eq!(resumed.state_hash(), sim_core::fnv1a64(expected));
                assert_eq!(resumed.vehicle(), *vehicle);
                assert_eq!(resumed.events(), events.as_slice());
                assert_eq!(resumed.faults(), faults.as_slice());
            }
            if let Some(input) = full.input_at(tick) {
                for resumed in [&mut copy, &mut restored, &mut replayed] {
                    resumed.step(input);
                }
            }
        }
    }
}
