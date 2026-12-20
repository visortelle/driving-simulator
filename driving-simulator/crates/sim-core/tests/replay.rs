//! Replays: the state after a take-over at tick T equals the continuous run at T, and a run continued from the
//! take-over equals the continuous run continued with the same inputs; the file round-trips and refuses damage.

mod common;

use sim_core::{Input, Look, PEDAL_FULL, Presses, Recorder, Replay, ReplayError, Sim};

/// A new simulation at tick 0, its car in P (the script's first tick selects D).
fn new_sim(seed: u64) -> Sim {
    Sim::new(common::sedan(), seed).unwrap()
}

/// D, pull away with the right indicator on, look in the left mirror, weave, brake to a stop, reverse, a reset
/// at tick 700, D again, drive on with the lights on.
fn scripted_input(tick: u64) -> Input {
    let mut input = match tick {
        0..200 => Input::from_fractions(1.0, 0.0, 0.0, false),
        200..400 => Input::from_fractions(
            0.5,
            0.0,
            if (tick / 40).is_multiple_of(2) {
                0.8
            } else {
                -0.8
            },
            false,
        ),
        400..650 => Input::from_fractions(0.0, 1.0, 0.0, false),
        _ => Input::from_fractions(0.7, 0.0, 0.3, tick % 100 < 20),
    };
    input.presses = match tick {
        0 => Presses::DRIVE,
        10 => Presses::INDICATE_RIGHT,
        650 => Presses::REVERSE,
        710 => Presses::DRIVE.with(Presses::LIGHTS),
        _ => Presses::NONE,
    };
    if tick == 0 || tick == 710 {
        input.brake = PEDAL_FULL;
    }
    if (150..170).contains(&tick) {
        input.look = Look::LeftMirror;
    }
    input.reset = tick == 700;
    input
}

/// Runs `ticks` ticks while recording; returns the replay and the snapshot after every tick (index = tick).
fn record(ticks: u64) -> (Replay, Vec<Vec<u8>>) {
    let mut sim = new_sim(21);
    let mut recorder = Recorder::start(&sim);
    let mut snapshots = vec![sim.snapshot()];
    for tick in 0..ticks {
        let input = scripted_input(tick);
        sim.step(input);
        recorder.record(input, &sim);
        snapshots.push(sim.snapshot());
    }
    (recorder.replay().clone(), snapshots)
}

#[test]
fn the_state_after_a_take_over_at_tick_t_equals_the_continuous_run_at_t() {
    let (replay, snapshots) = record(1000);
    let loaded = Replay::from_bytes(&replay.to_bytes()).unwrap();
    assert_eq!(loaded, replay);
    assert_eq!((loaded.start_tick(), loaded.end_tick()), (0, 1000));
    // On key frames, just after and just before them, in the middle of an interval, across the reset, the ends.
    for t in [0, 1, 299, 300, 301, 450, 599, 600, 699, 700, 701, 999, 1000] {
        let taken_over = loaded.state_at(t).unwrap();
        assert_eq!(taken_over.tick(), t);
        assert_eq!(
            taken_over.snapshot(),
            snapshots[t as usize],
            "take-over at tick {t} differs"
        );
    }
}

#[test]
fn a_run_continued_after_a_take_over_equals_the_continuous_run() {
    let (replay, _) = record(1000);
    // The continuous run, driven differently from tick 520 on.
    let new_input =
        |tick: u64| Input::from_fractions(0.2, 0.0, if tick % 90 < 45 { -1.0 } else { 0.5 }, false);
    let mut continuous = new_sim(21);
    for tick in 0..900 {
        continuous.step(if tick < 520 {
            scripted_input(tick)
        } else {
            new_input(tick)
        });
    }
    let mut taken_over = replay.state_at(520).unwrap();
    let mut recorder = Recorder::resume(replay.truncated(520));
    for tick in 520..900 {
        taken_over.step(new_input(tick));
        recorder.record(new_input(tick), &taken_over);
    }
    assert_eq!(taken_over.snapshot(), continuous.snapshot());
    // The recording now holds the original history to 520 and the new driving after it.
    let history = recorder.replay();
    assert_eq!(history.end_tick(), 900);
    assert_eq!(
        history.state_at(900).unwrap().snapshot(),
        continuous.snapshot()
    );
    assert_eq!(history.input_at(519), Some(scripted_input(519)));
    assert_eq!(history.input_at(520), Some(new_input(520)));
}

// The key frames' exact ticks are checked by the unit test
// `replay::tests::key_frames_come_exactly_every_interval_from_the_start`, which can see them.

/// Review 3, F2: through the core's public interface a reset is part of a tick's input, so recording the input
/// given to `step` (the recorder's contract) is enough to rebuild the reset.
#[test]
fn a_reset_given_to_the_core_reaches_the_recording() {
    let mut sim = new_sim(1);
    let mut recorder = Recorder::start(&sim);
    for tick in 0..100 {
        let input = scripted_input(tick);
        sim.step(input);
        recorder.record(input, &sim);
    }
    let reset = Input {
        reset: true,
        ..Input::default()
    };
    sim.step(reset);
    recorder.record(reset, &sim);
    assert!(sim.events().contains(&sim_core::Event::Reset));
    assert_eq!(
        recorder.replay().state_at(101).unwrap().snapshot(),
        sim.snapshot()
    );
}

#[test]
fn take_over_outside_the_recording_and_damaged_files_are_refused() {
    let mut sim = new_sim(2);
    let mut recorder = Recorder::start(&sim);
    for _ in 0..50 {
        sim.step(Input::default());
        recorder.record(Input::default(), &sim);
    }
    let replay = recorder.replay();
    assert!(matches!(
        replay.state_at(51),
        Err(ReplayError::OutOfRange {
            tick: 51,
            start: 0,
            end: 50
        })
    ));
    let bytes = replay.to_bytes();
    assert_eq!(
        Replay::from_bytes(b"DSIM...."),
        Err(ReplayError::NotAReplay)
    );
    assert!(matches!(
        Replay::from_bytes(&bytes[..bytes.len() - 3]),
        Err(ReplayError::Corrupt(_))
    ));
    let mut longer = bytes.clone();
    longer.push(7);
    assert!(matches!(
        Replay::from_bytes(&longer),
        Err(ReplayError::Corrupt(_))
    ));
    // A replay can start later than tick 0 (recording begins wherever the simulation is).
    let later = Recorder::start(&sim);
    assert_eq!(later.replay().start_tick(), 50);
    assert_eq!(
        Sim::from_snapshot(&new_sim(2).snapshot()).unwrap().tick(),
        0
    );
}
