//! The server: a run driven through it equals the direct run; the handshake; lockstep's refusal of wrong ticks;
//! snapshot and restore over messages; the real-time schedule (driven with made-up times, so nothing sleeps).

use sim_core::{Exercise, Input, Presses, Rules, Sim, SimConfig, VehicleParams};
use sim_protocol::{
    Change, ClientMessage, Control, Event, Indicator, PROTOCOL_VERSION, Selector, ServerMessage,
    StateUpdate,
};
use sim_server::{Host, MAX_CATCH_UP_TICKS, Mode, Pacing};
use std::time::Duration;

const SEDAN: &str = include_str!("../../../data/vehicles/sedan.toml");
const FREE: &str = include_str!("../../../data/exercises/free.toml");
const RULES: &str = include_str!("../../../data/rules/presets/default.toml");

/// A new simulation at tick 0, free driving, its car in P.
fn new_sim(seed: u64) -> Sim {
    let config = SimConfig {
        vehicle: VehicleParams::from_toml(SEDAN).unwrap(),
        exercise: Exercise::from_toml(FREE).unwrap(),
        rules: Rules::from_toml(RULES).unwrap(),
        world: None,
    };
    Sim::new(config, seed).unwrap()
}

/// D with the brake held, pull away with the left indicator on, steer, brake; a reset at tick 500.
fn scripted_input(tick: u64) -> Input {
    let mut input = match tick {
        0 => Input::from_fractions(0.0, 1.0, 0.0, false),
        1..240 => Input::from_fractions(1.0, 0.0, 0.0, false),
        240..360 => Input::from_fractions(0.5, 0.0, 0.7, false),
        360..480 => Input::from_fractions(0.0, 1.0, -0.2, false),
        _ => Input::from_fractions(0.2, 0.0, 0.0, true),
    };
    input.presses = match tick {
        0 => Presses::DRIVE.with(Presses::INDICATE_LEFT),
        _ => Presses::NONE,
    };
    input.reset = tick == 500;
    input
}

fn hello() -> ClientMessage {
    ClientMessage::Hello {
        protocol_version: PROTOCOL_VERSION,
        build_id: "test".to_string(),
    }
}

#[test]
fn a_run_driven_through_the_server_equals_the_direct_run() {
    let mut direct = new_sim(4);
    let client = sim_server::spawn(new_sim(4), Pacing::Lockstep);
    client.send(&hello()).unwrap();
    assert!(matches!(client.recv().unwrap(), ServerMessage::Welcome(_)));

    let mut saw_reset = false;
    let mut epoch = 0;
    for tick in 0..600 {
        let input = scripted_input(tick);
        direct.step(input);
        if input.reset {
            client
                .send(&ClientMessage::Control(Control::Reset))
                .unwrap();
            // A restart changes the timeline: answered at once, in the next epoch, with no events; the reset
            // itself acts with the next tick.
            let ServerMessage::State(answer) = client.recv().unwrap() else {
                panic!("expected the restart's answer")
            };
            epoch += 1;
            assert_eq!((answer.epoch, answer.events.len()), (epoch, 0));
        }
        client
            .send(&ClientMessage::Input(sim_server::frame(tick, &input)))
            .unwrap();
        let ServerMessage::State(state) = client.recv().unwrap() else {
            panic!("expected a state update")
        };
        assert_eq!(
            state,
            StateUpdate {
                epoch,
                ..sim_server::state_update(&direct, None)
            },
            "the update after tick {tick} differs"
        );
        saw_reset |= state.events.contains(&Event::Reset);
    }
    assert!(saw_reset);

    client
        .send(&ClientMessage::Control(Control::Snapshot))
        .unwrap();
    let ServerMessage::Snapshot {
        tick,
        state_hash,
        bytes,
        ..
    } = client.recv().unwrap()
    else {
        panic!()
    };
    assert_eq!(tick, 600);
    assert_eq!(state_hash, direct.state_hash());
    // The checkpoint restores, in another host, the very state of the direct run.
    let mut restored = Host::new(new_sim(99), Mode::Lockstep);
    restored.handle(ClientMessage::Control(Control::Restore(bytes)));
    assert_eq!(restored.sim().snapshot(), direct.snapshot());
}

#[test]
fn hello_is_answered_with_the_build_and_the_car_or_refused_for_another_protocol() {
    let mut host = Host::new(new_sim(1), Mode::Lockstep);
    let replies = host.handle(hello());
    let [ServerMessage::Welcome(welcome)] = replies.as_slice() else {
        panic!("{replies:?}")
    };
    assert_eq!(welcome.protocol_version, PROTOCOL_VERSION);
    assert_eq!(welcome.build_id, sim_core::SIM_BUILD_ID);
    assert_eq!(welcome.ticks_per_second, 60);
    let wheels: Vec<(f32, f32)> = welcome
        .vehicle
        .axles
        .iter()
        .map(|axle| (axle.wheel_radius, axle.wheel_width))
        .collect();
    assert_eq!(wheels, [(0.32, 0.21); 2]);
    let half = welcome.vehicle.body_half_extents;
    assert!(
        half.iter()
            .zip([0.9, 0.65, 2.35])
            .all(|(got, want)| (got - want).abs() < 1e-5),
        "{half:?}"
    );
    // No traffic, so no kinds of vehicle (`traffic_messages.rs` checks them with traffic).
    assert!(welcome.vehicle_kinds.is_empty());

    let other = ClientMessage::Hello {
        protocol_version: PROTOCOL_VERSION + 1,
        build_id: "x".to_string(),
    };
    assert!(matches!(
        host.handle(other).as_slice(),
        [ServerMessage::Refused { .. }]
    ));
    let foreign_bytes = postcard_free_bytes_of_another_version();
    assert!(matches!(
        host.handle_bytes(&foreign_bytes).as_slice(),
        [ServerMessage::Refused { .. }]
    ));
    // The current version, then bytes that are no message.
    assert!(matches!(
        host.handle_bytes(&[PROTOCOL_VERSION as u8, 0xff, 0xff])
            .as_slice(),
        [ServerMessage::Error { .. }]
    ));
    // A client of the first protocol (slice 1) is refused, not misread.
    assert!(matches!(
        host.handle_bytes(&[0x01, 0xff, 0xff]).as_slice(),
        [ServerMessage::Refused { .. }]
    ));
}

/// A message whose envelope says the next protocol version (postcard writes a u16 below 128 as one byte).
fn postcard_free_bytes_of_another_version() -> Vec<u8> {
    let mut bytes = sim_protocol::encode(&hello());
    bytes[0] = (PROTOCOL_VERSION + 1) as u8;
    bytes
}

#[test]
fn lockstep_refuses_inputs_for_any_tick_but_the_next() {
    let mut host = Host::new(new_sim(1), Mode::Lockstep);
    let frame = |tick| ClientMessage::Input(sim_server::frame(tick, &Input::default()));
    assert!(matches!(
        host.handle(frame(1)).as_slice(),
        [ServerMessage::Error { .. }]
    ));
    assert!(matches!(host.handle(frame(0)).as_slice(), [ServerMessage::State(s)] if s.tick == 1));
    // A duplicate of the frame just used is refused, not run twice.
    assert!(matches!(
        host.handle(frame(0)).as_slice(),
        [ServerMessage::Error { .. }]
    ));
    assert_eq!(host.sim().tick(), 1);
}

#[test]
fn snapshot_and_restore_over_messages_rewind_the_simulation() {
    let mut host = Host::new(new_sim(1), Mode::Lockstep);
    for tick in 0..100 {
        host.handle(ClientMessage::Input(sim_server::frame(
            tick,
            &scripted_input(tick),
        )));
    }
    let at_100 = host.sim().snapshot();
    let replies = host.handle(ClientMessage::Control(Control::Snapshot));
    let [ServerMessage::Snapshot { bytes, .. }] = replies.as_slice() else {
        panic!("{replies:?}")
    };
    let bytes = bytes.clone();
    for tick in 100..200 {
        host.handle(ClientMessage::Input(sim_server::frame(
            tick,
            &scripted_input(tick),
        )));
    }
    let restored = host.handle(ClientMessage::Control(Control::Restore(bytes.clone())));
    assert!(matches!(restored.as_slice(), [ServerMessage::State(s)] if s.tick == 100));
    assert_eq!(host.sim().snapshot(), at_100);
    // Damaged bytes, and a bare simulation snapshot (not a checkpoint), are refused and the state kept.
    for refused_bytes in [vec![1, 2, 3], at_100.clone()] {
        let refused = host.handle(ClientMessage::Control(Control::Restore(refused_bytes)));
        assert!(matches!(
            refused.as_slice(),
            [ServerMessage::Declined {
                change: Change::Restore,
                ..
            }]
        ));
        assert_eq!(host.sim().snapshot(), at_100);
    }
}

/// A reset accepted for the next tick is a request the restore does not cancel: a host that restores the
/// snapshot it just took continues exactly like one that did not.
#[test]
fn a_reset_accepted_before_a_snapshot_survives_restoring_it() {
    let mut uninterrupted = Host::new(new_sim(2), Mode::Lockstep);
    let mut restored = Host::new(new_sim(2), Mode::Lockstep);
    let mut snapshot = Vec::new();
    for host in [&mut uninterrupted, &mut restored] {
        for tick in 0..100 {
            host.handle(ClientMessage::Input(sim_server::frame(
                tick,
                &scripted_input(tick),
            )));
        }
        host.handle(ClientMessage::Control(Control::Reset));
        let replies = host.handle(ClientMessage::Control(Control::Snapshot));
        let [ServerMessage::Snapshot { bytes, .. }] = replies.as_slice() else {
            panic!("{replies:?}")
        };
        snapshot = bytes.clone();
    }
    restored.handle(ClientMessage::Control(Control::Restore(snapshot)));
    for host in [&mut uninterrupted, &mut restored] {
        let replies = host.handle(ClientMessage::Input(sim_server::frame(
            100,
            &scripted_input(100),
        )));
        assert!(
            matches!(replies.as_slice(), [ServerMessage::State(s)] if s.events.contains(&Event::Reset))
        );
    }
    assert_eq!(restored.sim().snapshot(), uninterrupted.sim().snapshot());
}

/// The checkpoint itself holds the reset accepted before it: a fresh host (another seed, no pending reset of its
/// own) that restores it continues exactly like the host that took it.
#[test]
fn a_checkpoint_holds_a_reset_accepted_before_it_even_in_a_fresh_host() {
    let mut original = Host::new(new_sim(2), Mode::Lockstep);
    for tick in 0..100 {
        original.handle(ClientMessage::Input(sim_server::frame(
            tick,
            &scripted_input(tick),
        )));
    }
    original.handle(ClientMessage::Control(Control::Reset));
    let replies = original.handle(ClientMessage::Control(Control::Snapshot));
    let [ServerMessage::Snapshot { bytes, .. }] = replies.as_slice() else {
        panic!("{replies:?}")
    };
    let mut fresh = Host::new(new_sim(99), Mode::Lockstep);
    let restored = fresh.handle(ClientMessage::Control(Control::Restore(bytes.clone())));
    assert!(matches!(restored.as_slice(), [ServerMessage::State(s)] if s.tick == 100));
    for host in [&mut original, &mut fresh] {
        let replies = host.handle(ClientMessage::Input(sim_server::frame(
            100,
            &scripted_input(100),
        )));
        assert!(
            matches!(replies.as_slice(), [ServerMessage::State(s)] if s.events.contains(&Event::Reset))
        );
    }
    assert_eq!(fresh.sim().snapshot(), original.sim().snapshot());
}

/// A real-time host holds the newest controls until others arrive; a checkpoint holds them too, so with the same
/// clock readings a fresh host that restores it drives on exactly like the host that took it.
#[test]
fn a_checkpoint_holds_the_controls_a_real_time_host_was_holding() {
    let mut original = Host::new(new_sim(2), Mode::RealTime);
    let throttle = Input::from_fractions(1.0, 0.0, 0.3, false);
    original.handle(ClientMessage::Input(sim_server::frame(0, &throttle)));
    let replies = original.handle(ClientMessage::Control(Control::Snapshot));
    let [ServerMessage::Snapshot { bytes, .. }] = replies.as_slice() else {
        panic!("{replies:?}")
    };
    let mut fresh = Host::new(new_sim(99), Mode::RealTime);
    fresh.handle(ClientMessage::Control(Control::Restore(bytes.clone())));
    for host in [&mut original, &mut fresh] {
        host.advance_to(ms(0));
        assert_eq!(count_states(&host.advance_to(ms(17))), 1);
    }
    assert_eq!(fresh.sim().snapshot(), original.sim().snapshot());
    assert!(
        fresh.sim().vehicle().steering > 0.0,
        "the restored host did not hold the controls"
    );
}

/// A checkpoint of a host whose clock is running holds its tick timing too: with the same clock readings and
/// messages, a host that restores it runs each later tick at the same moment, so the same controls reach it.
#[test]
fn a_checkpoint_of_a_running_host_keeps_its_tick_timing() {
    let mut original = Host::new(new_sim(2), Mode::RealTime);
    let throttle = Input::from_fractions(1.0, 0.0, 0.0, false);
    original.handle(ClientMessage::Input(sim_server::frame(0, &throttle)));
    original.advance_to(ms(0));
    assert_eq!(count_states(&original.advance_to(ms(20))), 1);
    let replies = original.handle(ClientMessage::Control(Control::Snapshot));
    let [ServerMessage::Snapshot { bytes, tick: 1, .. }] = replies.as_slice() else {
        panic!("{replies:?}")
    };
    let mut restored = Host::new(new_sim(99), Mode::RealTime);
    restored.handle(ClientMessage::Control(Control::Restore(bytes.clone())));
    for host in [&mut original, &mut restored] {
        host.advance_to(ms(20));
        host.advance_to(ms(34));
        host.handle(ClientMessage::Input(sim_server::frame(
            2,
            &Input::default(),
        )));
        host.advance_to(ms(37));
        assert_eq!(host.sim().tick(), 2);
    }
    assert_eq!(restored.sim().snapshot(), original.sim().snapshot());
}

/// A checkpoint restored by a host whose clock reads earlier times (another process, another clock) does not
/// wait for its old schedule: its ticks start afresh at the normal rate.
#[test]
fn a_checkpoint_from_another_clock_starts_its_ticks_afresh() {
    let mut original = Host::new(new_sim(2), Mode::RealTime);
    let start = ms(1_000_000);
    original.advance_to(start);
    assert_eq!(advance_in_steps(&mut original, start, start + ms(500)), 30);
    let replies = original.handle(ClientMessage::Control(Control::Snapshot));
    let [ServerMessage::Snapshot { bytes, .. }] = replies.as_slice() else {
        panic!("{replies:?}")
    };
    let mut restored = Host::new(new_sim(99), Mode::RealTime);
    restored.handle(ClientMessage::Control(Control::Restore(bytes.clone())));
    assert_eq!(restored.next_tick_in(ms(0)), Some(Duration::ZERO));
    restored.advance_to(ms(0));
    assert!(restored.next_tick_in(ms(0)).unwrap() <= ms(17));
    assert_eq!(advance_in_steps(&mut restored, ms(0), ms(1000)), 60);
    assert_eq!(restored.sim().tick(), 90);
}

/// A damaged checkpoint is refused as a whole, its controls included (here the last byte, which held the reset
/// flag when the controls were outside the checksum), and the drive goes on unchanged.
#[test]
fn a_damaged_checkpoint_is_refused_including_its_controls() {
    let mut host = Host::new(new_sim(2), Mode::Lockstep);
    for tick in 0..50 {
        host.handle(ClientMessage::Input(sim_server::frame(
            tick,
            &scripted_input(tick),
        )));
    }
    let replies = host.handle(ClientMessage::Control(Control::Snapshot));
    let [ServerMessage::Snapshot { bytes, .. }] = replies.as_slice() else {
        panic!("{replies:?}")
    };
    let mut damaged = bytes.clone();
    let last = damaged.len() - 1;
    damaged[last] ^= 0x01;
    let before = host.sim().snapshot();
    let refused = host.handle(ClientMessage::Control(Control::Restore(damaged)));
    assert!(
        matches!(
            refused.as_slice(),
            [ServerMessage::Declined {
                change: Change::Restore,
                ..
            }]
        ),
        "{refused:?}"
    );
    assert_eq!(host.sim().snapshot(), before);
    let next = host.handle(ClientMessage::Input(sim_server::frame(
        50,
        &scripted_input(50),
    )));
    assert!(
        matches!(next.as_slice(), [ServerMessage::State(s)] if !s.events.contains(&Event::Reset))
    );
}

fn ms(milliseconds: u64) -> Duration {
    Duration::from_millis(milliseconds)
}

fn count_states(replies: &[ServerMessage]) -> usize {
    replies
        .iter()
        .filter(|reply| matches!(reply, ServerMessage::State(_)))
        .count()
}

/// Advances the host as its thread does, waking every 10 ms from `from` to `to`; returns the ticks run. (One
/// call spanning more than `MAX_CATCH_UP_TICKS` would be a stall, which the host drops.)
fn advance_in_steps(host: &mut Host, from: Duration, to: Duration) -> usize {
    let mut now = from;
    let mut ticks = 0;
    while now < to {
        now = (now + ms(10)).min(to);
        ticks += count_states(&host.advance_to(now));
    }
    ticks
}

#[test]
fn real_time_runs_sixty_ticks_per_second_without_drift_whatever_the_wake_ups() {
    let mut host = Host::new(new_sim(1), Mode::RealTime);
    // Wake-ups at irregular moments, as an operating system gives them: 7, 23, 3, 31, 11 ms apart, repeated.
    let gaps = [7, 23, 3, 31, 11];
    let mut now = ms(1000);
    host.advance_to(now);
    let start = now;
    let mut ticks = 0;
    let mut i = 0;
    while now < start + ms(10_000) {
        now += ms(gaps[i % gaps.len()]);
        ticks += count_states(&host.advance_to(now));
        i += 1;
    }
    let expected = ((now - start).as_nanos() * 60 / 1_000_000_000) as usize;
    assert_eq!(ticks, expected);
    assert_eq!(host.sim().tick() as usize, expected);
    // The next tick is announced for the exact moment it falls due.
    let wait = host.next_tick_in(now).unwrap();
    assert!(count_states(&host.advance_to(now + wait - Duration::from_nanos(1))) == 0);
    assert!(count_states(&host.advance_to(now + wait)) == 1);
}

#[test]
fn real_time_drops_a_long_stall_instead_of_racing_through_it() {
    let mut host = Host::new(new_sim(1), Mode::RealTime);
    host.advance_to(ms(0));
    assert_eq!(advance_in_steps(&mut host, ms(0), ms(1000)), 60);
    // A short hiccup (5 ticks late) is caught up at once.
    assert_eq!(count_states(&host.advance_to(ms(1000 + 5 * 17))), 5);
    // A two-second stall is dropped: no burst now, then ticks resume at the normal rate.
    let before = host.sim().tick();
    const {
        assert!(
            MAX_CATCH_UP_TICKS < 120,
            "the stall below must exceed the catch-up limit"
        )
    };
    assert_eq!(count_states(&host.advance_to(ms(3100))), 0);
    assert_eq!(advance_in_steps(&mut host, ms(3100), ms(4100)), 60);
    assert_eq!(host.sim().tick(), before + 60);
}

#[test]
fn real_time_pause_stops_ticks_and_resume_does_not_burst() {
    let mut host = Host::new(new_sim(1), Mode::RealTime);
    host.advance_to(ms(0));
    assert_eq!(advance_in_steps(&mut host, ms(0), ms(500)), 30);
    host.handle(ClientMessage::Control(Control::Pause));
    assert_eq!(advance_in_steps(&mut host, ms(500), ms(5000)), 0);
    assert_eq!(host.next_tick_in(ms(5000)), None);
    host.handle(ClientMessage::Control(Control::Resume));
    assert_eq!(count_states(&host.advance_to(ms(5000))), 0);
    assert_eq!(advance_in_steps(&mut host, ms(5000), ms(5500)), 30);
    assert_eq!(host.sim().tick(), 60);
}

#[test]
fn real_time_holds_the_newest_input_and_applies_a_reset_with_the_next_tick() {
    let mut host = Host::new(new_sim(1), Mode::RealTime);
    host.advance_to(ms(0));
    let full = Input::from_fractions(1.0, 0.0, 0.0, false);
    // Two frames arrive between ticks: only the newest counts.
    host.handle(ClientMessage::Input(sim_server::frame(
        0,
        &Input::from_fractions(0.0, 1.0, 0.0, false),
    )));
    host.handle(ClientMessage::Input(sim_server::frame(0, &full)));
    assert_eq!(advance_in_steps(&mut host, ms(0), ms(3000)), 180);
    let mut direct = new_sim(1);
    for _ in 0..180 {
        direct.step(full);
    }
    assert_eq!(host.sim().snapshot(), direct.snapshot());

    host.handle(ClientMessage::Control(Control::Reset));
    let replies = host.advance_to(ms(3000 + 17));
    let [ServerMessage::State(state)] = replies.as_slice() else {
        panic!("expected one tick")
    };
    assert_eq!(state.events, vec![Event::Reset]);
    assert_eq!(state.selector, Selector::Park);
    assert!(
        state.position[2].abs() < 0.01,
        "the car was not put back: {:?}",
        state.position
    );
    // The reset is not repeated.
    let replies = host.advance_to(ms(3000 + 34));
    let [ServerMessage::State(next)] = replies.as_slice() else {
        panic!("{replies:?}")
    };
    assert!(next.events.is_empty());
}

/// A real-time host holds a frame's controls for every tick, but its presses act once: the indicator stalk
/// pressed in one frame, held over three ticks, switches the indicator on (three toggles would leave it off),
/// and the recording holds the press at exactly one tick.
#[test]
fn real_time_applies_a_press_once_however_long_its_frame_is_held_and_records_it() {
    let mut host = Host::new(new_sim(1), Mode::RealTime);
    host.advance_to(ms(0));
    let pressed = Input {
        presses: Presses::INDICATE_RIGHT,
        ..Input::from_fractions(0.0, 0.0, 0.2, false)
    };
    host.handle(ClientMessage::Input(sim_server::frame(0, &pressed)));
    assert_eq!(count_states(&host.advance_to(ms(50))), 3);
    let replies = host.handle(ClientMessage::Control(Control::GetReplay));
    let [ServerMessage::Replay { bytes, .. }] = replies.as_slice() else {
        panic!("{replies:?}")
    };
    let replay = sim_core::Replay::from_bytes(bytes).unwrap();
    let pressed_at: Vec<u64> = (0..3)
        .filter(|tick| replay.input_at(*tick).unwrap().presses == Presses::INDICATE_RIGHT)
        .collect();
    assert_eq!(pressed_at, vec![0]);
    let state = sim_server::state_update(host.sim(), None);
    assert_eq!(state.controls.indicator, Indicator::Right);
}

/// Presses received but not yet applied are part of a checkpoint: a fresh host that restores it applies them
/// at its next tick, like the host that took it.
#[test]
fn a_checkpoint_holds_presses_not_yet_applied() {
    let mut original = Host::new(new_sim(2), Mode::RealTime);
    original.advance_to(ms(0));
    let pressed = Input {
        presses: Presses::HAZARD.with(Presses::LIGHTS),
        ..Input::default()
    };
    original.handle(ClientMessage::Input(sim_server::frame(0, &pressed)));
    let replies = original.handle(ClientMessage::Control(Control::Snapshot));
    let [ServerMessage::Snapshot { bytes, tick: 0, .. }] = replies.as_slice() else {
        panic!("{replies:?}")
    };
    let mut fresh = Host::new(new_sim(99), Mode::RealTime);
    fresh.handle(ClientMessage::Control(Control::Restore(bytes.clone())));
    for host in [&mut original, &mut fresh] {
        host.advance_to(ms(0));
        assert_eq!(count_states(&host.advance_to(ms(17))), 1);
        assert!(host.sim().controls().hazard);
    }
    assert_eq!(fresh.sim().snapshot(), original.sim().snapshot());
}
