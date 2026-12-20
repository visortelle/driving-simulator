//! Determinism of the whole simulation with the car driven: equal seeds and inputs give equal states, a snapshot
//! restores to an equal state, and a run resumed from a snapshot equals the uninterrupted run, byte for byte.

mod common;

use common::new_sim;
use sim_core::{Event, Indicator, Input, Lights, Look, PEDAL_FULL, Presses, Selector, Sim};

/// A drive that exercises every control: pulling away with the left indicator on and the lights switched on,
/// a look in the right mirror, steering both ways (the turn cancels the indicator), braking to a stop, reverse,
/// the handbrake, the hazard lights, a reset, and off again in D.
fn scripted_input(tick: u64) -> Input {
    let second = tick as f32 / 60.0;
    let mut input = match second {
        s if s < 4.0 => Input::from_fractions(1.0, 0.0, 0.0, false),
        s if s < 6.0 => Input::from_fractions(0.6, 0.0, -0.8, false),
        s if s < 8.0 => Input::from_fractions(0.6, 0.0, 0.5, false),
        s if s < 10.0 => Input::from_fractions(0.0, 1.0, 0.0, false),
        s if s < 13.0 => Input::from_fractions(0.6, 0.0, 0.3, false),
        s if s < 14.0 => Input::from_fractions(0.0, 0.0, 0.0, true),
        _ => Input::from_fractions(0.3, 0.0, -1.0, false),
    };
    input.presses = match tick {
        20 => Presses::INDICATE_LEFT.with(Presses::LIGHTS),
        600 => Presses::REVERSE,
        640 => Presses::HAZARD.with(Presses::WIPERS),
        905 => Presses::DRIVE,
        _ => Presses::NONE,
    };
    if tick == 905 {
        input.brake = PEDAL_FULL;
    }
    input.look = if (100..130).contains(&tick) {
        Look::RightMirror
    } else {
        Look::Ahead
    };
    input.horn = (650..660).contains(&tick);
    input.reset = tick == 900;
    input
}

fn run(seed: u64, ticks: u64) -> Sim {
    let mut sim = new_sim(seed);
    for tick in 0..ticks {
        sim.step(scripted_input(tick));
    }
    sim
}

#[test]
fn the_scripted_drive_really_drives_signals_reverses_and_resets() {
    let mut sim = new_sim(1);
    let mut events = Vec::new();
    let mut fastest: f32 = 0.0;
    let mut reversed = false;
    let mut indicator = Vec::new();
    for tick in 0..1200 {
        sim.step(scripted_input(tick));
        events.extend_from_slice(sim.events());
        fastest = fastest.max(sim.vehicle().forward_speed);
        reversed |= sim.vehicle().forward_speed < -1.0;
        if indicator.last() != Some(&sim.controls().indicator) {
            indicator.push(sim.controls().indicator);
        }
    }
    assert!(fastest > 10.0, "the car never got going: {fastest} m/s");
    assert!(reversed, "the car never drove backwards");
    assert!(events.contains(&Event::SelectorMoved(Selector::Reverse)));
    assert!(events.contains(&Event::Reset));
    assert!(events.contains(&Event::SelectorMoved(Selector::Drive)));
    // The left indicator came on, and the left turn and its return cancelled it.
    assert_eq!(
        indicator,
        vec![Indicator::Off, Indicator::Left, Indicator::Off]
    );
}

#[test]
fn two_runs_with_the_same_seed_and_inputs_are_equal() {
    let a = run(11, 1200);
    let b = run(11, 1200);
    // One tick more than the script: the tick that moved the selector to D.
    assert_eq!(a.tick(), 1201);
    assert_eq!(a.snapshot(), b.snapshot());
    assert_eq!(a.state_hash(), b.state_hash());
}

#[test]
fn the_state_hash_sees_the_seed_and_the_input() {
    assert_ne!(run(11, 10).state_hash(), run(12, 10).state_hash());
    let mut steered = new_sim(11);
    for tick in 0..10 {
        let mut input = scripted_input(tick);
        input.steer = 1;
        steered.step(input);
    }
    assert_ne!(steered.state_hash(), run(11, 10).state_hash());
}

#[test]
fn a_snapshot_restores_to_an_equal_state() {
    let sim = run(5, 700);
    let bytes = sim.snapshot();
    println!("snapshot: {} bytes", bytes.len());
    let restored = Sim::from_snapshot(&bytes).unwrap();
    assert_eq!(restored.tick(), 701);
    assert_eq!(restored.snapshot(), bytes);
    assert_eq!(restored.state_hash(), sim.state_hash());
    assert_eq!(restored.vehicle(), sim.vehicle());
    // The switches are part of what is restored: at tick 700 the lights are on, so are the hazard lights and
    // the wipers, and the car is in R.
    let controls = restored.controls();
    assert_eq!(controls, sim.controls());
    assert!(controls.hazard && controls.lights == Lights::Dipped);
    assert_eq!(restored.vehicle().selector, Selector::Reverse);

    let mut other = run(6, 3);
    other.restore(&bytes).unwrap();
    assert_eq!(other.snapshot(), bytes);
}

#[test]
fn a_run_resumed_from_a_snapshot_equals_the_continuous_run() {
    // Snapshots taken while signalling, while looking in a mirror, while braking, while reversing, and just
    // before the reset.
    for split in [50, 115, 590, 655, 899] {
        let mut continuous = run(3, split);
        let mut resumed = Sim::from_snapshot(&continuous.snapshot()).unwrap();
        for tick in split..1300 {
            continuous.step(scripted_input(tick));
            resumed.step(scripted_input(tick));
            assert_eq!(
                resumed.snapshot(),
                continuous.snapshot(),
                "split {split}: states differ after tick {tick}"
            );
        }
        assert_eq!(resumed.events(), continuous.events());
    }
}

#[test]
fn restore_refuses_damaged_bytes_and_keeps_the_state() {
    let mut sim = run(9, 30);
    let before = sim.snapshot();
    let mut damaged = before.clone();
    damaged.truncate(damaged.len() / 2);
    assert!(sim.restore(&damaged).is_err());
    assert!(sim.restore(b"not a snapshot").is_err());
    assert_eq!(sim.snapshot(), before);
}
