//! A start recorded by the server, including controls accepted but not yet used and a turn split over key frames.

use super::*;
use sim_core::{EngineAtStart, Replay};
use sim_protocol::{EnginePhase, Event, StarterRefusal};

fn off() -> SimConfig {
    let mut setup = config();
    setup.vehicle.engine_at_start = Some(EngineAtStart::Off);
    setup
}

fn jump(host: &mut Host, change: Control) -> StateUpdate {
    let epoch = host.epoch();
    let shown = single_state(control(host, change));
    let mut expected = sim_server::state_update(host.sim(), None);
    expected.epoch = epoch + 1;
    expected.replay = shown.replay;
    expected.events.clear();
    assert_eq!(shown, expected);
    shown
}

/// The clock reaches tick 301 with a reset and ignition waiting, and a starter the server keeps holding.
/// Neither that first tick nor the one after a second checkpoint partway through the turn gets a new frame.
#[test]
fn the_held_starter_pending_ignition_and_late_reset_survive_a_checkpoint() {
    let due = |tick: u64| Duration::from_nanos((tick * 1_000_000_000).div_ceil(60));
    let mut live = Host::new(Sim::new(off(), 1).unwrap(), Mode::RealTime);
    assert!(live.advance_to(Duration::ZERO).is_empty());
    for tick in 1..=300 {
        assert_eq!(single_state(live.advance_to(due(tick))).tick, tick);
    }
    jump(&mut live, Control::Reset);
    let held = Input {
        starter: true,
        brake: PEDAL_FULL,
        look: Look::LeftMirror,
        ..Input::default()
    };
    let first = Input {
        presses: Presses::IGNITION,
        ..held
    };
    assert!(live.handle(frame(300, &first)).is_empty());
    let mut resumed = Host::new(new_sim(2), Mode::RealTime);
    for tick in 301..=351 {
        if tick == 301 || tick == 325 {
            let bytes = checkpoint_bytes(control(&mut live, Control::Snapshot));
            jump(&mut resumed, Control::Restore(bytes.clone()));
            assert_eq!(
                checkpoint_bytes(control(&mut resumed, Control::Snapshot)),
                bytes
            );
        }
        let expected = single_state(live.advance_to(due(tick)));
        let mut actual = single_state(resumed.advance_to(due(tick)));
        assert_eq!(actual.epoch, resumed.epoch());
        actual.epoch = expected.epoch;
        assert_eq!(actual, expected);
        assert_eq!(resumed.sim().snapshot(), live.sim().snapshot());
        if tick == 301 {
            let bytes = replay_bytes(control(&mut resumed, Control::GetReplay));
            let replay = Replay::from_bytes(&bytes).unwrap();
            assert_eq!(
                replay.input_at(300),
                Some(Input {
                    reset: true,
                    ..first
                })
            );
        }
        let engine = resumed.sim().vehicle().drivetrain;
        assert!(engine.ignition, "tick {tick}: pending ignition was lost");
        assert_eq!(engine.running, tick >= 348, "tick {tick}");
    }
    let bytes = replay_bytes(control(&mut live, Control::GetReplay));
    let recorded = Replay::from_bytes(&bytes).unwrap();
    assert_eq!(
        recorded.input_at(300),
        Some(Input {
            reset: true,
            ..first
        })
    );
    for tick in 301..351 {
        assert_eq!(recorded.input_at(tick), Some(held));
    }
    let bytes = replay_bytes(control(&mut resumed, Control::GetReplay));
    let resumed = Replay::from_bytes(&bytes).unwrap();
    assert_eq!(resumed.start_tick(), 324);
    assert_eq!(resumed.input_at(324), Some(held));
    assert_eq!(
        resumed.state_at(351).unwrap().snapshot(),
        live.sim().snapshot()
    );
}

#[path = "../../../sim-core/tests/common/start.rs"]
mod start;

const MANUAL: &str = include_str!("../../../sim-core/tests/vehicles/manual.toml");

fn manual() -> SimConfig {
    let mut vehicle = VehicleParams::from_toml(MANUAL).unwrap();
    vehicle.engine_at_start = Some(EngineAtStart::Off);
    SimConfig {
        vehicle,
        ..config()
    }
}

// The reset travels as a control, then as part of the recording's applied input. Epochs count the
// connection's jumps, so check that field here before comparing the two drives.
fn drive(host: &mut Host, tick: u64) -> StateUpdate {
    let input = start::input(tick);
    if input.reset {
        jump(host, Control::Reset);
    }
    let mut state = single_state(host.handle(frame(tick - 1, &input)));
    assert_eq!(state.epoch, host.epoch());
    state.epoch = 0;
    state
}

/// The same attempt boundaries as sim-core's every_start_phase_restores_and_continues, through the server.
#[test]
fn every_diesel_start_continues_from_a_checkpoint_and_a_take_over() {
    let setup = manual();
    let host = |seed| Host::new(Sim::new(setup.clone(), seed).unwrap(), Mode::Lockstep);
    let mut live = host(7);
    let mut states = vec![sim_server::state_update(live.sim(), None)];
    let mut saves = vec![live.sim().snapshot()];
    let mut checkpoints = vec![(0, checkpoint_bytes(control(&mut live, Control::Snapshot)))];
    for tick in 1..=start::END {
        states.push(drive(&mut live, tick));
        saves.push(live.sim().snapshot());
        if start::BOUNDARIES.contains(&tick) {
            checkpoints.push((
                tick,
                checkpoint_bytes(control(&mut live, Control::Snapshot)),
            ));
        }
        let engine = live.sim().vehicle().drivetrain;
        assert_eq!(engine.ignition, tick >= 45, "tick {tick}");
        assert_eq!(
            engine.running,
            matches!(tick, 363 | 429..=449 | 629..),
            "tick {tick}"
        );
    }

    let bytes = replay_bytes(control(&mut live, Control::GetReplay));
    let replay = Replay::from_bytes(&bytes).unwrap();
    assert_eq!(replay.to_bytes(), bytes);
    for tick in 1..=start::END {
        assert_eq!(replay.input_at(tick - 1), Some(start::input(tick)));
    }
    let mut restored = host(8);
    let mut player = host(9);
    jump(&mut player, Control::PlayReplay(bytes.clone()));
    for (tick, checkpoint) in checkpoints {
        jump(&mut restored, Control::Restore(checkpoint));
        let epoch = player.epoch();
        let shown = jump(&mut player, Control::PlayFrom { tick, epoch });
        assert!(shown.replay.is_some());
        assert_eq!(player.sim().snapshot(), saves[tick as usize]);
        assert!(
            jump(&mut player, Control::TakeOver { tick })
                .replay
                .is_none()
        );
        for resumed in [&mut restored, &mut player] {
            assert_eq!(resumed.sim().snapshot(), saves[tick as usize]);
            for next in tick + 1..=start::END {
                assert_eq!(
                    drive(resumed, next),
                    states[next as usize],
                    "from {tick} to {next}"
                );
                assert!(
                    resumed.sim().snapshot() == saves[next as usize],
                    "from {tick} to {next}"
                );
            }
        }
        assert_eq!(
            replay_bytes(control(&mut player, Control::GetReplay)),
            bytes
        );

        // A checkpoint starts a fresh recording. Its first key frame can be in an extended turn
        // even after the diesel wait lamp has gone out.
        if tick == 300 {
            let tail = replay_bytes(control(&mut restored, Control::GetReplay));
            let mut short = host(10);
            let first = jump(&mut short, Control::PlayReplay(tail));
            assert_eq!(first.replay.unwrap().start_tick, tick);
            assert_eq!(first.drivetrain.engine, EnginePhase::Turning);
            assert!(!first.drivetrain.lamps.wait);
            assert_eq!(short.sim().snapshot(), saves[tick as usize]);
            for next in tick + 1..=start::END {
                let mut played = single_state(short.handle(frame(next - 1, &Input::default())));
                assert_eq!(played.epoch, short.epoch());
                assert!(played.replay.take().is_some());
                played.epoch = 0;
                assert_eq!(played, states[next as usize]);
            }
        }
    }
}

/// The menu describes a clutch lock and off start. A recording of the same drawing uses neutral,
/// starts running and fires in eight ticks. Those choices still govern the first live input after a jump.
#[test]
fn the_recorded_starter_lock_duration_and_held_edge_survive_load_and_reset() {
    let other = MANUAL.replace("lock = \"clutch\"", "lock = \"neutral\"");
    let mut recorded = SimConfig {
        vehicle: VehicleParams::from_toml(&other).unwrap(),
        ..config()
    };
    recorded.vehicle.engine_at_start = Some(EngineAtStart::Running);
    let starter = recorded.vehicle.drivetrain.starter.as_mut().unwrap();
    starter.time_s = 0.125;
    starter.wait_s = None;
    starter.wait_factor = None;

    let mut source = Host::new(Sim::new(recorded.clone(), 1).unwrap(), Mode::Lockstep);
    let held = Input {
        starter: true,
        ..Input::default()
    };
    let refused = single_state(source.handle(frame(0, &held)));
    assert_eq!(
        refused.events,
        [Event::StarterRefused(StarterRefusal::Running)]
    );
    let (_, checkpoint, replay) = saved(&mut source);
    for offered in [Control::Restore(checkpoint), Control::PlayReplay(replay)] {
        let mut host = Host::new(Sim::new(manual(), 2).unwrap(), Mode::Lockstep);
        if jump(&mut host, offered).replay.is_some() {
            jump(&mut host, Control::TakeOver { tick: 1 });
        }
        assert_eq!(host.sim().config(), &recorded);
        assert!(single_state(host.handle(frame(1, &held))).events.is_empty());

        jump(&mut host, Control::Reset);
        let reset = single_state(host.handle(frame(2, &Input::default())));
        assert_eq!(reset.drivetrain.engine, EnginePhase::Running);
        let toggle = Input {
            presses: Presses::IGNITION,
            ..Input::default()
        };
        let off = single_state(host.handle(frame(3, &toggle)));
        assert!(!off.drivetrain.ignition);
        // No clutch input. The first turn uses neutral and the eighth tick fires.
        for tick in 4..12 {
            let input = if tick == 4 {
                Input {
                    starter: true,
                    ..toggle
                }
            } else {
                held
            };
            let state = single_state(host.handle(frame(tick, &input)));
            if tick < 11 {
                assert_eq!(state.drivetrain.engine, EnginePhase::Turning);
                assert!(state.events.is_empty());
            } else {
                assert_eq!(state.drivetrain.engine, EnginePhase::Running);
                assert_eq!(state.events, [Event::EngineStarted]);
            }
        }
        assert_eq!(host.sim().config(), &recorded);
    }
}

/// The replay and snapshot share an envelope. The checkpoint's shorter header carries its own checksum.
type Envelope = ([u8; 4], u16, String, (String, Option<u64>), u64, Vec<u8>);
type Checkpoint = ([u8; 4], u16, u64, Vec<u8>);

fn unique(haystack: &[u8], needle: &[u8]) -> usize {
    let mut matches = haystack
        .windows(needle.len())
        .enumerate()
        .filter(|(_, bytes)| *bytes == needle);
    let at = matches.next().expect("missing field").0;
    assert!(matches.next().is_none(), "ambiguous field");
    at
}

fn sealed(mut file: Envelope) -> Vec<u8> {
    file.4 = sim_core::fnv1a64(&file.5);
    postcard::to_stdvec(&file).unwrap()
}

#[test]
fn an_invalid_first_turn_is_refused_even_inside_an_intact_recording() {
    // At turn 15 of 44 the starter can still turn. A 15-tick starter should already have fired.
    let mut setup = off();
    let starter = setup.vehicle.drivetrain.starter.as_mut().unwrap();
    starter.time_s = 0.737125;
    let encoded = postcard::to_stdvec(&starter).unwrap();
    let mut shorter = starter.clone();
    shorter.time_s = 0.25;
    let mut sim = Sim::new(setup.clone(), 7).unwrap();
    for tick in 0..15 {
        sim.step(Input {
            starter: true,
            presses: if tick == 0 {
                Presses::IGNITION
            } else {
                Presses::NONE
            },
            ..Input::default()
        });
    }
    assert!(sim.vehicle().drivetrain.turning);
    let good = sim.snapshot();
    let mut source = Host::new(sim, Mode::Lockstep);
    let (_, checkpoint, replay) = saved(&mut source);
    let checkpoint = postcard::from_bytes::<Checkpoint>(&checkpoint).unwrap();
    let replay = postcard::from_bytes::<Envelope>(&replay).unwrap();
    assert_eq!((checkpoint.1, replay.1), (3, 6));
    let snapshot = postcard::from_bytes::<Envelope>(&good).unwrap();
    assert_eq!(snapshot.1, 14);
    let at = unique(&snapshot.5, &encoded);
    let mut complete = snapshot.clone();
    complete.5[at..at + encoded.len()].copy_from_slice(&postcard::to_stdvec(&shorter).unwrap());
    let mut unknown_lock = snapshot.clone();
    // The starter table starts with its lock.
    assert_eq!(encoded[0], 0);
    unknown_lock.5[at] = 127;
    let mut old = snapshot.clone();
    old.1 = 12;
    let mut other_build = snapshot;
    other_build.2.push_str("-other");
    let mut bit_flip = good.clone();
    *bit_flip.last_mut().unwrap() ^= 1;
    let mut trailing = good.clone();
    trailing.push(0);

    let mut live = new_sim(91);
    live.step(scripted_input(0));
    let mut twin = Sim::from_snapshot(&live.snapshot()).unwrap();
    for (bad, expected) in [
        (
            sealed(complete),
            "starter has turned 15 ticks, expected at least 1 and fewer than 15",
        ),
        (sealed(unknown_lock), "Serde Deserialization Error"),
        (
            sealed(old),
            "snapshot format 12, this build reads format 14",
        ),
        (sealed(other_build), "only restores into the build"),
        (bit_flip, "the state does not match its checksum"),
        (trailing, "1 bytes after the end of the state"),
    ] {
        let reason = Sim::from_snapshot(&bad)
            .err()
            .expect("accepted bad snapshot");
        assert!(reason.to_string().contains(expected), "{reason}");
        let before = live.snapshot();
        assert_eq!(live.restore(&bad), Err(reason));
        assert_eq!(live.snapshot(), before);
        let input = scripted_input(live.tick());
        live.step(input);
        twin.step(input);
        assert_eq!(live.snapshot(), twin.snapshot());

        // Replace the whole length-prefixed snapshot. A different checksum can change its encoded length.
        let replace = |body: &mut Vec<u8>| {
            let field = postcard::to_stdvec(&good).unwrap();
            let at = unique(body, &field);
            body.splice(at..at + field.len(), postcard::to_stdvec(&bad).unwrap());
        };
        let mut damaged = checkpoint.clone();
        replace(&mut damaged.3);
        damaged.2 = sim_core::fnv1a64(&damaged.3);
        let bytes = postcard::to_stdvec(&damaged).unwrap();
        let restore = Control::Restore(bytes);
        let mut damaged = replay.clone();
        replace(&mut damaged.5);
        let play = Control::PlayReplay(sealed(damaged));
        for offered in [restore, play] {
            refuses(&setup, offered.clone(), &[expected]);
            check_refusal(&setup, offered, &[expected], true);
        }
    }

    // The unedited first frame is admitted. Another rules preset still bars it.
    let mut other = setup.clone();
    other.rules.version += 1;
    for offered in [
        Control::Restore(postcard::to_stdvec(&checkpoint).unwrap()),
        Control::PlayReplay(sealed(replay)),
    ] {
        refuses(&other, offered.clone(), &["rules preset"]);
        let mut host = pending(&setup);
        jump(&mut host, offered);
        assert_eq!(host.sim().snapshot(), good);
    }
}
