//! Start, stall, late reset and edited saves through both complete snapshot readers.

use super::*;

const RPM: f32 = std::f32::consts::TAU / 60.0;
const STALL: f32 = 400.0 * RPM;
const FIRST: Gear = Gear::Forward(1);

fn off(mut config: SimConfig) -> Sim {
    config.vehicle.engine_at_start = Some(EngineAtStart::Off);
    Sim::new(config, 7).unwrap()
}

fn press() -> Input {
    Input {
        presses: Presses::IGNITION,
        ..hold()
    }
}

fn hold() -> Input {
    Input {
        starter: true,
        clutch: PEDAL_FULL,
        ..Input::default()
    }
}

fn repeat(sim: &mut Sim, input: Input, ticks: u64) {
    for _ in 0..ticks {
        sim.step(input);
    }
}

/// Restoring over a different drive and constructing from the same bytes must agree immediately and later.
fn accepted(sim: &Sim) {
    let saved = sim.snapshot();
    let mut a = Sim::from_snapshot(&saved).unwrap();
    let mut b = Sim::new(sedan(), 11).unwrap();
    b.restore(&saved).unwrap();
    assert_eq!(a.vehicle(), sim.vehicle());
    assert_eq!(a.snapshot(), saved);
    assert_eq!(b.snapshot(), saved);
    for input in [hold(), Input::default(), press(), hold()] {
        a.step(input);
        b.step(input);
        assert_eq!(a.snapshot(), b.snapshot());
        assert_eq!(a.vehicle(), b.vehicle());
        Sim::from_snapshot(&a.snapshot()).unwrap();
    }
}

fn rejected(saved: &[u8], reason: &str) {
    let mut running = Sim::new(sedan(), 13).unwrap();
    running.step(Input {
        brake: PEDAL_FULL,
        presses: Presses::DRIVE,
        ..Input::default()
    });
    let before = running.snapshot();
    let mut twin = Sim::from_snapshot(&before).unwrap();
    let error = Sim::from_snapshot(saved)
        .err()
        .expect("accepted an invalid snapshot");
    assert!(
        error.to_string().contains(reason),
        "expected {reason:?} in {error}"
    );
    assert_eq!(running.restore(saved), Err(error));
    assert_eq!(running.snapshot(), before);
    let next = Input::from_fractions(1.0, 0.0, 0.0, false);
    running.step(next);
    twin.step(next);
    assert_eq!(running.snapshot(), twin.snapshot());
}

fn refuse_edit(sim: &Sim, reason: &str, damage: impl FnOnce(&mut Drivetrain)) {
    let mut edited = Sim::from_snapshot(&sim.snapshot()).unwrap();
    damage(edited.state.vehicle.drivetrain_mut());
    rejected(&edited.snapshot(), reason);
}

#[test]
fn adjacent_torque_points_can_coincide_after_speed_conversion() {
    let mut config = manual();
    let first = 800.02515_f32;
    let second = 800.0252_f32;
    assert_eq!(first.next_up(), second);
    assert_eq!(first * RPM, second * RPM);
    config
        .vehicle
        .drivetrain
        .engine
        .as_mut()
        .unwrap()
        .full_torque_nm = vec![[first, 120.0], [second, 600.0], [801.0, 120.0]];
    let mut sim = Sim::new(config, 1).unwrap();
    for (throttle, speed) in [(9377, 83.77845_f32), (PEDAL_FULL, 133.77596_f32)] {
        sim.step(Input {
            throttle,
            ..Input::default()
        });
        assert_eq!(
            sim.vehicle().drivetrain.engine_speed.to_bits(),
            speed.to_bits()
        );
        accepted(&sim);
    }
}

#[test]
fn the_first_step_can_hold_at_a_converted_zero_stall_speed() {
    let first = Input {
        lever: Lever::Slot1,
        ..Input::default()
    };
    for n in 1..=16 {
        let [starter, stall, idle, max] = [n, n + 1, n + 2, n + 3].map(f32::from_bits);
        if n == 1 {
            assert_eq!([starter, stall, idle, max].map(|rpm| rpm * RPM), [0.0; 4]);
        }
        let mut config = manual();
        let table = &mut config.vehicle.drivetrain;
        table.starter.as_mut().unwrap().speed_rpm = Some(starter);
        let engine = table.engine.as_mut().unwrap();
        (engine.stall_rpm, engine.idle_rpm, engine.max_rpm) = (stall, idle, max);
        let mut sim = Sim::new(config, 1).unwrap();
        sim.step(first);
        let view = sim.vehicle().drivetrain;
        assert_eq!(view.taken, Some(FIRST));
        assert_eq!(
            (view.held, view.running, view.engine_speed),
            (stall * RPM == 0.0, stall * RPM == 0.0, 0.0)
        );
        accepted(&sim);
    }
    let mut config = manual();
    config
        .vehicle
        .drivetrain
        .gearbox
        .as_mut()
        .unwrap()
        .window_rpm = 800.0;
    let mut ordinary = Sim::new(config, 1).unwrap();
    ordinary.step(first);
    assert_eq!(ordinary.vehicle().drivetrain.taken, Some(FIRST));
    assert!(ordinary.vehicle().drivetrain.running);
    refuse_edit(&ordinary, "first step holds", |d| {
        d.set_gear(FIRST, FIRST, true)
    });
}

#[test]
fn the_firing_step_is_exact_and_a_later_running_speed_needs_no_history() {
    let mut sim = off(manual());
    sim.step(press());
    repeat(&mut sim, hold(), 179);
    assert_eq!(sim.tick(), 180);
    assert_eq!(sim.events(), &[Event::EngineStarted]);
    assert_eq!(sim.vehicle().drivetrain.engine_speed, STALL);
    accepted(&sim);
    refuse_edit(&sim, "earliest firing", |d| d.set_engine_speed(70.0));
    refuse_edit(&sim, "earliest firing", |d| d.set_pedals(false, true));
    refuse_edit(&sim, "earliest firing", |d| d.set_pedals(true, false));

    for (throttle, expected) in [(0, 45.42957), (PEDAL_FULL, 56.8879)] {
        let mut next = Sim::from_snapshot(&sim.snapshot()).unwrap();
        next.step(Input {
            throttle,
            ..Input::default()
        });
        assert!((next.vehicle().drivetrain.engine_speed - expected).abs() < 0.00001);
        accepted(&next);
    }
    let mut later = off(manual());
    later.step(Input {
        presses: Presses::IGNITION,
        ..Input::default()
    });
    repeat(&mut later, hold(), 180);
    assert_eq!(later.tick(), 181);
    assert_eq!(later.events(), &[Event::EngineStarted]);
    assert_eq!(later.vehicle().drivetrain.engine_speed, STALL);
    accepted(&later);

    sim.step(Input::default());
    sim.state.vehicle.drivetrain_mut().set_engine_speed(70.0);
    accepted(&sim);
    for bad in [
        STALL.next_down(),
        (100_000.0 * RPM).next_up(),
        f32::INFINITY,
        f32::NAN,
    ] {
        refuse_edit(&sim, "running engine", |d| d.set_engine_speed(bad));
    }
}

fn neutral_lock() -> SimConfig {
    let mut config = manual();
    let text = include_str!("../../tests/vehicles/manual.toml")
        .replace("lock = \"clutch\"", "lock = \"neutral\"");
    config.vehicle = VehicleParams::from_toml(&text).unwrap();
    config
}

fn six_ticks(cap: f32) -> Sim {
    let mut config = neutral_lock();
    let table = &mut config.vehicle.drivetrain;
    let starter = table.starter.as_mut().unwrap();
    (starter.time_s, starter.wait_s, starter.wait_factor) = (0.05, Some(0.2), Some(2.0));
    table.engine.as_mut().unwrap().governor_max_nm = cap;
    let mut sim = off(config);
    sim.step(press());
    repeat(&mut sim, hold(), 5);
    assert_eq!(sim.events(), &[Event::EngineStarted]);
    sim
}

#[test]
fn a_stall_in_neutral_with_the_starter_held_already_turns_again() {
    let mut sim = six_ticks(10.0);
    accepted(&sim);
    let mut reverse = six_ticks(10.0);
    reverse.step(Input {
        lever: Lever::Reverse,
        ..hold()
    });
    assert_eq!(reverse.vehicle().drivetrain.taken, Some(Gear::Reverse));
    assert!(!reverse.vehicle().drivetrain.turning && !reverse.vehicle().drivetrain.running);
    accepted(&reverse);
    let mut released = six_ticks(10.0);
    for tick in 7..=9 {
        released.step(Input::default());
        accepted(&released);
        refuse_edit(&released, "engine is stopped", |d| {
            d.set_pedals(true, false)
        });
        sim.step(hold());
        assert_eq!(sim.tick(), tick);
        assert_eq!(sim.vehicle().drivetrain.turning, tick < 9);
        if tick == 8 {
            refuse_edit(&sim, "fewer than 3", |d| d.set_turn(3, false, 0));
        }
        accepted(&sim);
    }
    assert_eq!(sim.events(), &[Event::EngineStarted]);
    repeat(&mut released, Input::default(), 300);
    refuse_edit(&released, "engine is stopped", |d| {
        d.set_pedals(true, false)
    });
}

#[test]
fn only_below_the_converted_threshold_is_a_stall() {
    for cap in [17.49, 17.5, 17.51] {
        let mut sim = six_ticks(cap);
        sim.step(Input::default());
        let view = sim.vehicle().drivetrain;
        assert_eq!(view.running, cap >= 17.5);
        assert_eq!(view.engine_speed == STALL, cap == 17.5);
        assert_eq!(view.engine_speed > STALL, cap > 17.5);
        accepted(&sim);
    }
}

#[test]
fn reverse_is_taken_at_the_first_step_but_can_be_pending_later() {
    for reset in [false, true] {
        for immediate in [false, true] {
            for neutral in [false, true] {
                let mut config = if neutral { neutral_lock() } else { manual() };
                if immediate {
                    let starter = config.vehicle.drivetrain.starter.as_mut().unwrap();
                    (starter.time_s, starter.wait_s, starter.wait_factor) = (0.01, None, None);
                }
                let mut sim = off(config);
                if reset {
                    repeat(&mut sim, Input::default(), 300);
                }
                sim.step(Input {
                    reset,
                    lever: Lever::Reverse,
                    ..press()
                });
                let view = sim.vehicle().drivetrain;
                assert_eq!(view.taken, Some(Gear::Reverse));
                assert_eq!(view.turning, !neutral && !immediate);
                assert_eq!(view.running, !neutral && immediate);
                assert_eq!(
                    sim.events()
                        .contains(&Event::StarterRefused(StarterRefusal::Neutral)),
                    neutral
                );
                accepted(&sim);
                if !neutral {
                    refuse_edit(&sim, "first step takes", |d| {
                        d.set_gear(Gear::Neutral, Gear::Reverse, false)
                    });
                    if !immediate {
                        refuse_edit(&sim, "attempt age 1", |d| d.set_turn(1, true, 179));
                    }
                }
            }
        }
    }

    let mut sim = Sim::new(manual(), 1).unwrap();
    for tick in 0..150 {
        let clutch = if tick < 30 {
            1.0
        } else {
            0.65 - 0.3 * (tick - 30) as f32 / 120.0
        };
        sim.step(Input {
            lever: Lever::Slot1,
            clutch: pedal_from_fraction(clutch),
            throttle: pedal_from_fraction(0.3),
            ..Input::default()
        });
    }
    assert!(sim.vehicle().forward_speed > 0.3);
    for i in 0..=5 {
        sim.step(Input {
            lever: Lever::Reverse,
            clutch: PEDAL_FULL,
            ..Input::default()
        });
        let view = sim.vehicle().drivetrain;
        assert_eq!(
            (view.taken, view.asked),
            (Some(Gear::Neutral), Some(Gear::Reverse))
        );
        if i == 0 || i == 5 {
            accepted(&sim);
        }
    }
}

#[test]
fn starter_progress_cannot_predate_creation_or_a_late_reset() {
    for reset in [false, true] {
        let mut sim = off(sedan());
        let preceding = reset.then(|| {
            repeat(&mut sim, Input::default(), 253);
            sim.step(press());
            repeat(&mut sim, hold(), 46);
            sim.state.vehicle.drivetrain_mut().clone()
        });
        sim.step(Input { reset, ..press() });
        accepted(&sim);
        if let Some(old) = preceding {
            refuse_edit(&sim, "attempt age 1", |d| *d = old);
        }
        for k in [2, 47] {
            refuse_edit(&sim, "attempt age 1", |d| d.set_turn(k, false, 0));
        }
        repeat(&mut sim, hold(), 47);
        assert!(sim.events().contains(&Event::EngineStarted));
        accepted(&sim);
        for (gear, presses) in [
            (Selector::Drive, Presses::DRIVE),
            (Selector::Reverse, Presses::REVERSE),
        ] {
            refuse_edit(&sim, "earliest firing", |d| d.set_selector(gear));
            let mut next = Sim::from_snapshot(&sim.snapshot()).unwrap();
            next.step(Input {
                presses,
                brake: PEDAL_FULL,
                ..hold()
            });
            assert_eq!(next.vehicle().selector, gear);
            accepted(&next);
        }
    }
    let mut sim = off(sedan());
    accepted(&sim);
    refuse_edit(&sim, "zero steps", |d| d.set_selector(Selector::Neutral));
    refuse_edit(&sim, "zero steps", |d| d.set_pedals(true, false));
    let body = &mut sim.state.physics.bodies[sim.state.vehicle.chassis()];
    body.set_linvel(rapier3d::prelude::Vector::new(0.0, 0.0, 1.0), false);
    rejected(&sim.snapshot(), "forward speed at zero steps");
    let sim = Sim::new(manual(), 1).unwrap();
    accepted(&sim);
    for (taken, asked, held) in [
        (FIRST, FIRST, false),
        (Gear::Neutral, FIRST, false),
        (FIRST, FIRST, true),
    ] {
        refuse_edit(&sim, "zero steps", |d| d.set_gear(taken, asked, held));
    }
    refuse_edit(&sim, "zero steps", |d| d.set_engine_speed(70.0));
    refuse_edit(&sim, "zero steps", |d| d.set_pedals(false, true));
    refuse_edit(&sim, "zero steps", |d| {
        *d = Drivetrain::new(&manual().vehicle.drivetrain, EngineAtStart::Off)
    });
}

#[test]
fn the_loaded_stall_ends_step_three_and_can_restart_on_four() {
    let mut sim = Sim::new(manual(), 1).unwrap();
    sim.step(Input {
        lever: Lever::Slot1,
        clutch: PEDAL_FULL,
        ..Input::default()
    });
    sim.step(Input::default());
    assert!(sim.vehicle().drivetrain.running);
    sim.step(Input::default());
    assert!(!sim.vehicle().drivetrain.running);
    accepted(&sim);
    let mut neutral = Sim::from_snapshot(&sim.snapshot()).unwrap();
    neutral.step(Input {
        lever: Lever::Neutral,
        ..Input::default()
    });
    assert_eq!(neutral.vehicle().drivetrain.taken, Some(Gear::Neutral));
    accepted(&neutral);
    sim.step(hold());
    assert!(sim.vehicle().drivetrain.turning && !sim.vehicle().drivetrain.lamps.wait);
    accepted(&sim);
}

/// A repaired checksum cannot turn an unknown engine phase into a valid enum.
#[test]
fn a_damaged_start_never_replaces_the_running_drive() {
    type Envelope<'a> = ([u8; 4], u16, &'a str, (&'a str, Option<u64>), u64, Vec<u8>);
    let mut sim = off(manual());
    sim.step(press());
    repeat(&mut sim, hold(), 72);
    let bytes = sim.snapshot();
    let (magic, version, build, setup, checksum, mut body) =
        postcard::from_bytes::<Envelope>(&bytes).unwrap();
    let old = postcard::to_stdvec(&(magic, 12_u16, build, setup, checksum, &body)).unwrap();
    rejected(&old, "snapshot format 12, this build reads format 14");
    let foreign =
        postcard::to_stdvec(&(magic, version, "other build", setup, checksum, &body)).unwrap();
    rejected(&foreign, "snapshot made by simulation build other build");
    let mut trailing = bytes.clone();
    trailing.push(1);
    rejected(&trailing, "bytes after the end");
    let drive = postcard::to_stdvec(sim.state.vehicle.drivetrain_mut()).unwrap();
    let positions: Vec<_> = body
        .windows(drive.len())
        .enumerate()
        .filter_map(|(i, part)| (part == drive).then_some(i))
        .collect();
    assert_eq!(positions.len(), 1);
    let engine = positions[0] + 1; // ignition, then the phase
    assert_eq!(body[engine], 1);
    body[engine] = 127;
    let damaged = postcard::to_stdvec(&(magic, version, build, setup, checksum, &body)).unwrap();
    rejected(&damaged, "does not match its checksum");
    let invalid =
        postcard::to_stdvec(&(magic, version, build, setup, fnv1a64(&body), &body)).unwrap();
    rejected(&invalid, "snapshot is damaged");
}
