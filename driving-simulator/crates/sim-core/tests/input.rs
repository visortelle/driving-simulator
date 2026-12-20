//! The controls the input carries for the vehicles to come (SPEC-sim-vehicles, its first criterion): set and varied
//! on every tick, with all seven of their presses, they change no byte of the state of a drive that uses every
//! control of today.

mod common;

use sim_core::{Input, Lever, Look, Presses};

/// Every level of the lever.
const LEVERS: [Lever; 11] = [
    Lever::None,
    Lever::Neutral,
    Lever::Slot1,
    Lever::Slot2,
    Lever::Slot3,
    Lever::Slot4,
    Lever::Slot5,
    Lever::Slot6,
    Lever::Slot7,
    Lever::Slot8,
    Lever::Reverse,
];

/// The drive: moving off with the left indicator, a look in the left mirror, steering, the horn, braking to a
/// stop, the handbrake, reverse with the hazard lights, a reset, and off again in D.
fn script(tick: u64) -> Input {
    let mut input = match tick {
        0..240 => Input::from_fractions(0.8, 0.0, 0.0, false),
        240..420 => Input::from_fractions(0.5, 0.0, -0.6, false),
        420..600 => Input::from_fractions(0.0, 1.0, 0.0, false),
        600..660 => Input::from_fractions(0.0, 0.0, 0.0, true),
        660..780 => Input::from_fractions(0.4, 0.0, 0.3, false),
        780..800 => Input::from_fractions(0.0, 1.0, 0.0, false),
        _ => Input::from_fractions(0.3, 0.0, 0.0, false),
    };
    input.presses = match tick {
        20 => Presses::INDICATE_LEFT,
        600 => Presses::REVERSE.with(Presses::HAZARD),
        790 => Presses::DRIVE,
        _ => Presses::NONE,
    };
    input.look = if (100..160).contains(&tick) {
        Look::LeftMirror
    } else {
        Look::Ahead
    };
    input.horn = (300..310).contains(&tick);
    input.reset = tick == 780;
    input
}

/// `input` with the controls nothing of the sedan reads, set and varied with the tick. A manual gearbox (T-2204) reads
/// the clutch, the lever and gear up and down, and the sedan has none; nor has it the sequential and automated ones
/// (T-2207), range and split (T-2208) or the units' controls (T-2212). A criterion that has the sedan read one of the
/// rest removes that one line, and the others stay covered. The sedan reads the ignition and starter (T-2205).
fn unread(input: Input, tick: u64) -> Input {
    Input {
        clutch: (tick * 7_919 % 65_536) as u16,
        lever: LEVERS[tick as usize % LEVERS.len()],
        steer_from_wheel: tick.is_multiple_of(5),
        tipping_up: tick.is_multiple_of(7),
        tipping_down: tick.is_multiple_of(11),
        presses: input
            .presses
            .with(Presses::GEAR_UP)
            .with(Presses::GEAR_DOWN)
            .with(Presses::RANGE)
            .with(Presses::SPLIT)
            .with(Presses::COUPLING)
            .with(Presses::SUPPORTS)
            .with(Presses::LIFT_AXLE),
        ..input
    }
}

#[test]
fn the_controls_nothing_reads_yet_change_no_byte_of_the_state() {
    let mut plain = common::new_sim(11);
    let mut busy = common::new_sim(11);
    let mut fastest = 0.0f32;
    for tick in 0..900 {
        plain.step(script(tick));
        busy.step(unread(script(tick), tick));
        fastest = fastest.max(common::kmh(&plain.vehicle()));
        if tick % 60 == 59 {
            assert!(
                plain.snapshot() == busy.snapshot(),
                "the states part by tick {}",
                plain.tick()
            );
        }
    }
    assert_eq!(plain.state_hash(), busy.state_hash());
    // A drive that stood still would prove little.
    assert!(fastest > 20.0, "the car reached only {fastest} km/h");
}
