//! Replays through the server's messages: a recording plays back with its own inputs (live input is ignored),
//! holds at its end, and a take-over at tick T continues exactly like the original run at T.

use sim_core::{Exercise, Input, Look, PEDAL_FULL, Presses, Rules, Sim, SimConfig, VehicleParams};
use sim_protocol::{Change, ClientMessage, Control, ReplayProgress, ServerMessage, StateUpdate};
use sim_server::{Host, Mode};
use std::time::Duration;

#[path = "replay/observations.rs"]
mod observations;
#[path = "../../sim-core/tests/common/shoulders.rs"]
mod shoulders;
#[path = "replay/start_recording.rs"]
mod start_recording;

const SEDAN: &str = include_str!("../../../data/vehicles/sedan.toml");
const RULES: &str = include_str!("../../../data/rules/presets/default.toml");

/// The sedan driving freely, judged by the default rules.
fn config() -> SimConfig {
    SimConfig {
        vehicle: VehicleParams::from_toml(SEDAN).unwrap(),
        exercise: Exercise::from_toml(include_str!("../../../data/exercises/free.toml")).unwrap(),
        rules: Rules::from_toml(RULES).unwrap(),
        world: None,
    }
}

fn new_sim(seed: u64) -> Sim {
    Sim::new(config(), seed).unwrap()
}

/// D, the left indicator, a look over the left shoulder, pull away, turn; D again after the reset at tick 300.
fn scripted_input(tick: u64) -> Input {
    let mut input = match tick {
        0..250 => Input::from_fractions(1.0, 0.0, 0.0, false),
        250..450 => Input::from_fractions(0.4, 0.0, 0.6, false),
        _ => Input::from_fractions(0.0, 1.0, -0.3, tick % 50 < 10),
    };
    input.presses = match tick {
        0 | 301 => Presses::DRIVE,
        5 => Presses::INDICATE_LEFT,
        _ => Presses::NONE,
    };
    if tick == 0 || tick == 301 {
        input.brake = PEDAL_FULL;
    }
    if (100..120).contains(&tick) {
        input.look = Look::LeftShoulder;
    }
    input
}

/// What the live driver does after a take-over; also the junk sent while a replay plays.
fn other_input(tick: u64) -> Input {
    Input::from_fractions(0.3, 0.0, if tick % 80 < 40 { -1.0 } else { 1.0 }, false)
}

fn frame(tick: u64, input: &Input) -> ClientMessage {
    ClientMessage::Input(sim_server::frame(tick, input))
}

fn control(host: &mut Host, control: Control) -> Vec<ServerMessage> {
    host.handle(ClientMessage::Control(control))
}

fn single_state(replies: Vec<ServerMessage>) -> StateUpdate {
    match replies.as_slice() {
        [ServerMessage::State(state)] => state.clone(),
        other => panic!("expected one state update, got {other:?}"),
    }
}

/// The reason of the one refusal in `replies`, which must name `change`.
fn declined(replies: &[ServerMessage], change: Change) -> String {
    match replies {
        [
            ServerMessage::Declined {
                change: named,
                reason,
                ..
            },
        ] if *named == change => reason.clone(),
        other => panic!("expected {change:?} declined, got {other:?}"),
    }
}

fn replay_bytes(replies: Vec<ServerMessage>) -> Vec<u8> {
    match replies.as_slice() {
        [ServerMessage::Replay { bytes, .. }] => bytes.clone(),
        other => panic!("expected the replay, got {other:?}"),
    }
}

fn checkpoint_bytes(replies: Vec<ServerMessage>) -> Vec<u8> {
    match replies.as_slice() {
        [ServerMessage::Snapshot { bytes, .. }] => bytes.clone(),
        other => panic!("expected a checkpoint, got {other:?}"),
    }
}

/// Drives a lockstep host for `ticks` ticks (a reset control before tick 300) and returns its replay's bytes,
/// with the snapshot after every tick of the same drive run directly.
fn record(ticks: u64) -> (Vec<u8>, Vec<Vec<u8>>) {
    let mut host = Host::new(new_sim(8), Mode::Lockstep);
    let mut direct = new_sim(8);
    let mut snapshots = vec![direct.snapshot()];
    for tick in 0..ticks {
        let mut input = scripted_input(tick);
        if tick == 300 {
            control(&mut host, Control::Reset);
            input.reset = true;
        }
        direct.step(input);
        snapshots.push(direct.snapshot());
        single_state(host.handle(frame(tick, &scripted_input(tick))));
    }
    assert_eq!(host.sim().snapshot(), direct.snapshot());
    (
        replay_bytes(control(&mut host, Control::GetReplay)),
        snapshots,
    )
}

#[test]
fn a_replay_plays_with_its_own_inputs_and_a_take_over_continues_like_the_original() {
    let (bytes, snapshots) = record(700);
    // Another simulation (another seed) plays it: the replay brings its own state.
    let mut player = Host::new(new_sim(99), Mode::Lockstep);
    let started = single_state(control(&mut player, Control::PlayReplay(bytes)));
    assert_eq!(started.tick, 0);
    assert_eq!(
        started.replay,
        Some(ReplayProgress {
            start_tick: 0,
            end_tick: 700
        })
    );
    // Live input is ignored while the replay plays.
    for tick in 0..400 {
        single_state(player.handle(frame(tick, &other_input(tick))));
        assert_eq!(
            player.sim().snapshot(),
            snapshots[tick as usize + 1],
            "playback differs after tick {tick}"
        );
    }

    // Take over at 350 (behind the playing tick, across the reset at 300): equals the original at 350.
    let taken = single_state(control(&mut player, Control::TakeOver { tick: 350 }));
    assert_eq!((taken.tick, taken.replay), (350, None));
    assert_eq!(player.sim().snapshot(), snapshots[350]);

    // Live driving continues exactly as the original run would have with the same inputs.
    let mut original = Sim::from_snapshot(&snapshots[350]).unwrap();
    for tick in 350..500 {
        single_state(player.handle(frame(tick, &other_input(tick))));
        original.step(other_input(tick));
    }
    assert_eq!(player.sim().snapshot(), original.snapshot());

    // And the recording now holds the replay's history to 350 plus the live driving.
    let history =
        sim_core::Replay::from_bytes(&replay_bytes(control(&mut player, Control::GetReplay)))
            .unwrap();
    assert_eq!((history.start_tick(), history.end_tick()), (0, 500));
    assert_eq!(
        history.state_at(500).unwrap().snapshot(),
        original.snapshot()
    );
}

#[test]
fn a_replay_holds_at_its_end_until_a_take_over() {
    let (bytes, snapshots) = record(120);
    let mut player = Host::new(new_sim(1), Mode::Lockstep);
    control(&mut player, Control::PlayReplay(bytes));
    for tick in 0..120 {
        single_state(player.handle(frame(tick, &Input::default())));
    }
    let replies = player.handle(frame(120, &Input::default()));
    assert!(
        matches!(replies.as_slice(), [ServerMessage::Error { message, .. }] if message.contains("ended"))
    );
    assert_eq!(player.sim().snapshot(), snapshots[120]);
    single_state(control(&mut player, Control::TakeOver { tick: 120 }));
    let after = single_state(player.handle(frame(120, &Input::default())));
    assert_eq!((after.tick, after.replay), (121, None));
}

#[test]
fn real_time_playback_runs_on_the_clock_and_stops_at_the_end() {
    let (bytes, snapshots) = record(90);
    let mut player = Host::new(new_sim(1), Mode::RealTime);
    control(&mut player, Control::PlayReplay(bytes));
    player.advance_to(Duration::ZERO);
    let mut ticks = 0;
    for step in 1..=300u64 {
        // Woken every 10 ms for 3 s: 180 ticks would be due, but the replay has 90.
        ticks += player.advance_to(Duration::from_millis(10 * step)).len();
    }
    assert_eq!(ticks, 90);
    assert_eq!(player.sim().snapshot(), snapshots[90]);
}

#[test]
fn without_a_replay_a_take_over_rewinds_the_drive_so_far() {
    let mut host = Host::new(new_sim(3), Mode::Lockstep);
    let mut direct = new_sim(3);
    let mut at_100 = Vec::new();
    for tick in 0..300 {
        host.handle(frame(tick, &scripted_input(tick)));
        direct.step(scripted_input(tick));
        if tick == 99 {
            at_100 = direct.snapshot();
        }
    }
    single_state(control(&mut host, Control::TakeOver { tick: 100 }));
    assert_eq!(host.sim().snapshot(), at_100);
    // The rewind dropped the drive after tick 100: the recording now ends there.
    let refused = control(&mut host, Control::TakeOver { tick: 101 });
    assert!(declined(&refused, Change::TakeOver).contains("outside"));
    assert_eq!(host.sim().snapshot(), at_100);
    assert_eq!(
        single_state(control(&mut host, Control::TakeOver { tick: 40 })).tick,
        40
    );
}

#[test]
fn a_damaged_replay_is_refused_and_the_drive_goes_on() {
    let mut host = Host::new(new_sim(3), Mode::Lockstep);
    host.handle(frame(0, &Input::default()));
    let before = host.sim().snapshot();
    let refused = control(&mut host, Control::PlayReplay(vec![1, 2, 3]));
    assert!(declined(&refused, Change::PlayReplay).contains("replay refused"));
    assert_eq!(host.sim().snapshot(), before);
    single_state(host.handle(frame(1, &Input::default())));
}

#[test]
fn an_ended_replay_asks_for_no_wake_ups_until_a_take_over() {
    let (bytes, _) = record(1);
    let mut player = Host::new(new_sim(1), Mode::RealTime);
    control(&mut player, Control::PlayReplay(bytes));
    let ms = Duration::from_millis;
    player.advance_to(ms(0));
    assert_eq!(player.advance_to(ms(17)).len(), 1, "the replay's one tick");
    assert_eq!(player.advance_to(ms(34)).len(), 0);
    // Ended: only a message can change anything, so the thread must not be woken for ticks.
    assert_eq!(player.next_tick_in(ms(34)), None);
    assert_eq!(player.next_tick_in(ms(1000)), None);
    single_state(control(&mut player, Control::TakeOver { tick: 1 }));
    assert_eq!(player.next_tick_in(ms(1000)), Some(Duration::ZERO));
}

#[test]
fn a_reset_while_a_replay_plays_is_refused_and_not_applied_after_the_take_over() {
    let (bytes, snapshots) = record(120);
    let mut player = Host::new(new_sim(1), Mode::Lockstep);
    control(&mut player, Control::PlayReplay(bytes));
    for tick in 0..60 {
        single_state(player.handle(frame(tick, &Input::default())));
    }
    let refused = control(&mut player, Control::Reset);
    assert!(declined(&refused, Change::Reset).contains("take over"));
    single_state(control(&mut player, Control::TakeOver { tick: 60 }));
    assert_eq!(player.sim().snapshot(), snapshots[60]);
    let after = single_state(player.handle(frame(60, &Input::default())));
    assert!(
        after
            .events
            .iter()
            .all(|event| *event != sim_protocol::Event::Reset)
    );
}

/// The game builds the car's model once, from the welcome; a replay or snapshot of a car with other dimensions
/// would be drawn wrongly, so it is refused, and the drive goes on.
#[test]
fn a_replay_or_snapshot_of_a_car_with_other_dimensions_is_refused() {
    let ours = SimConfig {
        rules: shoulders::rules(),
        ..config()
    };
    let mut wide = ours.clone();
    wide.vehicle.body.width_m = 2.2;
    // Its parts would no longer cover its outline, so it gives up its drawing and is drawn as its outline's box.
    wide.vehicle.draw.clear();
    wide.vehicle.lamps = None;
    wide.vehicle.cab = None;
    let wide = Sim::new(wide, 1).unwrap();
    let mut recording_host = Host::new(wide, Mode::Lockstep);
    let wide_checkpoint = checkpoint_bytes(control(&mut recording_host, Control::Snapshot));
    for tick in 0..30 {
        single_state(recording_host.handle(frame(tick, &Input::default())));
    }
    let wide_replay = replay_bytes(control(&mut recording_host, Control::GetReplay));

    let mut host = Host::new(Sim::new(ours.clone(), 1).unwrap(), Mode::Lockstep);
    let before = host.sim().snapshot();
    for offered in [
        Control::PlayReplay(wide_replay),
        Control::Restore(wide_checkpoint),
    ] {
        let change = offered.change().unwrap();
        let refused = control(&mut host, offered);
        assert!(declined(&refused, change).contains("dimensions"));
        assert_eq!(host.sim().snapshot(), before);
    }
    // A car with the same dimensions but another engine plays: only the drawing needs the same size.
    let mut stronger = ours;
    stronger.vehicle.drivetrain.max_power_kw = 120.0;
    let other_engine = Sim::new(stronger, 1).unwrap();
    let checkpoint = checkpoint_bytes(control(
        &mut Host::new(other_engine, Mode::Lockstep),
        Control::Snapshot,
    ));
    single_state(control(&mut host, Control::Restore(checkpoint)));
    assert_eq!(host.sim().config().vehicle.drivetrain.max_power_kw, 120.0);
}

/// A replay and a checkpoint of the drive recorded by `config` (30 ticks).
fn recorded_with(config: SimConfig) -> (Vec<u8>, Vec<u8>) {
    let mut host = Host::new(Sim::new(config, 1).unwrap(), Mode::Lockstep);
    for tick in 0..30 {
        single_state(host.handle(frame(tick, &scripted_input(tick))));
    }
    let checkpoint = checkpoint_bytes(control(&mut host, Control::Snapshot));
    (
        replay_bytes(control(&mut host, Control::GetReplay)),
        checkpoint,
    )
}

/// Step 6 of slice 2: a replay or checkpoint judged by another rules preset (another version, or the same name
/// with other values), recorded in another exercise, or made by another build is refused with a message that
/// says so, and the drive goes on unchanged; one of the same setup plays.
#[test]
fn a_replay_or_checkpoint_of_another_preset_exercise_or_build_is_refused_with_a_clear_message() {
    let ours = config().rules.id();
    let mut next_version = config();
    next_version.rules.version += 1;
    next_version.rules.tolerances.speeding_s = 3.0;
    let theirs = next_version.rules.id();
    let mut same_name = config();
    same_name.rules.tolerances.speeding_s = 3.0;
    let mut slalom = config();
    slalom.exercise =
        Exercise::from_toml(include_str!("../../../data/exercises/slalom.toml")).unwrap();
    let cases = [
        (
            next_version,
            format!("judged with the rules preset {theirs}, this game judges with {ours}"),
        ),
        (same_name, format!("{ours} holding other values")),
        (slalom, "drive of the exercise \"slalom\"".to_string()),
    ];
    let mut host = Host::new(new_sim(1), Mode::Lockstep);
    let before = host.sim().snapshot();
    for (other, expected) in cases {
        let (replay, checkpoint) = recorded_with(other);
        for offered in [Control::PlayReplay(replay), Control::Restore(checkpoint)] {
            let change = offered.change().unwrap();
            let refused = control(&mut host, offered);
            assert!(declined(&refused, change).contains(expected.as_str()));
            assert_eq!(host.sim().snapshot(), before);
        }
    }
    // Another build: the same replay, its header naming other code. The header: magic, format version, build,
    // (rules preset, road network's fingerprint), the body's checksum, the body.
    let (replay, _) = recorded_with(config());
    type Header = ([u8; 4], u16, String, (String, Option<u64>), u64, Vec<u8>);
    let parts = postcard::take_from_bytes::<Header>(&replay).unwrap().0;
    let old_build = postcard::to_stdvec(&(
        parts.0,
        parts.1,
        "sim-core/0.1.0+00000000000000aa",
        &parts.3,
        parts.4,
        &parts.5,
    ))
    .unwrap();
    let refused = control(&mut host, Control::PlayReplay(old_build));
    let reason = declined(&refused, Change::PlayReplay);
    assert!(
        reason.contains("sim-core/0.1.0+00000000000000aa")
            && reason.contains("only plays in the build"),
        "{reason}"
    );
    assert_eq!(host.sim().snapshot(), before);
    // The same setup plays.
    single_state(control(&mut host, Control::PlayReplay(replay)));
}

/// Review of slice 2, round 6 (the timeline rule): the epoch goes up exactly when the server carries out a change
/// of the timeline (a restart, a restored checkpoint, a replay, playing from a tick, a take-over), each answered at
/// once with a state of the new epoch and no events; a refused change is answered with a refusal that names it
/// and keeps the epoch; ticks and other controls keep it too.
#[test]
fn the_epoch_counts_the_changes_carried_out_each_answered_at_once() {
    let (bytes, _) = record(400);
    let mut host = Host::new(new_sim(8), Mode::Lockstep);
    let checkpoint = checkpoint_bytes(control(&mut host, Control::Snapshot));
    let epoch = |replies: Vec<ServerMessage>| {
        let state = single_state(replies);
        state.epoch
    };
    let mut epochs = vec![epoch(host.handle(frame(0, &other_input(0))))];
    let restart = single_state(control(&mut host, Control::Reset));
    assert!(restart.events.is_empty());
    epochs.push(restart.epoch);
    // The reset itself acts with the next tick, in the same epoch.
    let reset = single_state(host.handle(frame(1, &other_input(1))));
    assert!(reset.events.contains(&sim_protocol::Event::Reset));
    epochs.push(reset.epoch);
    epochs.push(epoch(control(&mut host, Control::PlayReplay(bytes))));
    for (asked, change) in [
        (Control::PlayReplay(vec![1, 2, 3]), Change::PlayReplay),
        (Control::Reset, Change::Reset),
        (Control::Restore(vec![1, 2, 3]), Change::Restore),
        (
            Control::PlayFrom {
                tick: 10_000,
                epoch: 2,
            },
            Change::PlayFrom,
        ),
        (Control::TakeOver { tick: 10_000 }, Change::TakeOver),
    ] {
        let refused = control(&mut host, asked);
        declined(&refused, change);
        assert!(matches!(
            refused.as_slice(),
            [ServerMessage::Declined { epoch: 2, .. }]
        ));
    }
    control(&mut host, Control::Pause);
    control(&mut host, Control::Resume);
    epochs.push(epoch(host.handle(frame(0, &other_input(0)))));
    let now = host.epoch();
    epochs.push(epoch(control(
        &mut host,
        Control::PlayFrom {
            tick: 0,
            epoch: now,
        },
    )));
    epochs.push(epoch(control(&mut host, Control::TakeOver { tick: 0 })));
    epochs.push(epoch(control(&mut host, Control::Restore(checkpoint))));
    epochs.push(epoch(host.handle(frame(0, &other_input(0)))));
    assert_eq!(epochs, vec![0, 1, 1, 2, 2, 3, 4, 5, 5]);
}

/// Review of slice 2, round 2, F4: a jump in time (a take-over, playing from a tick, the start of a replay) reports
/// the state it lands on, but not the events of the tick that led there: they happened before, and a client that
/// reacted to them again (here the reset of tick 300, as a finish would reopen the fault list) would be wrong.
#[test]
fn a_jump_in_time_reports_the_new_state_without_its_past_events() {
    let (bytes, _) = record(400);
    let replay = sim_core::Replay::from_bytes(&bytes).unwrap();
    // The state after tick 300 holds the reset among the events of its last tick.
    assert!(
        replay
            .state_at(301)
            .unwrap()
            .events()
            .contains(&sim_core::Event::Reset)
    );
    let mut host = Host::new(new_sim(8), Mode::Lockstep);
    for jump in [
        Control::PlayReplay(bytes.clone()),
        // Read from the replay started just before, in epoch 1.
        Control::PlayFrom {
            tick: 301,
            epoch: 1,
        },
        Control::TakeOver { tick: 301 },
    ] {
        let state = single_state(control(&mut host, jump.clone()));
        assert!(
            state.events.is_empty(),
            "{jump:?} reported {:?}",
            state.events
        );
    }
}

/// Review of slice 3, round 1, F2: a checkpoint or replay made without the road network, or on it under another
/// rules profile, is refused by a simulation driving on the district (with the same car, exercise and preset), and
/// its drive goes on unchanged; one made in the same world is taken.
#[test]
fn a_replay_or_checkpoint_of_another_world_is_refused() {
    use sim_core::{Profile, RoadMap, WorldConfig};
    use std::sync::Arc;
    let text = include_str!("../../../data/worlds/district.toml");
    let map = Arc::new(RoadMap::new(district_gen::generate_from_toml(text).unwrap()).unwrap());
    let profile = Profile::from_toml(include_str!(
        "../../../data/rules/countries/generic-right.toml"
    ))
    .unwrap();
    let district = |profile: Option<Profile>| SimConfig {
        exercise: Exercise::from_toml(include_str!("../../../data/exercises/district.toml"))
            .unwrap(),
        world: profile.map(|profile| WorldConfig::new(&map, profile)),
        ..config()
    };
    // Its replay and checkpoint after 30 ticks.
    let recorded = |config: SimConfig| {
        let road = config.world.as_ref().map(|_| map.clone());
        let mut host = Host::new(Sim::new_on(config, 1, road).unwrap(), Mode::Lockstep);
        for tick in 0..30 {
            single_state(host.handle(frame(tick, &scripted_input(tick))));
        }
        let checkpoint = checkpoint_bytes(control(&mut host, Control::Snapshot));
        (
            replay_bytes(control(&mut host, Control::GetReplay)),
            checkpoint,
        )
    };
    let mut lenient = profile.clone();
    lenient.speed_tolerance_kmh = 10.0;
    let mut host = Host::new(
        Sim::new_on(district(Some(profile.clone())), 1, Some(map.clone())).unwrap(),
        Mode::Lockstep,
    );
    let before = host.sim().snapshot();
    for (what, other) in [
        ("no road network", district(None)),
        ("another profile", district(Some(lenient))),
    ] {
        let (replay, checkpoint) = recorded(other);
        for offered in [Control::PlayReplay(replay), Control::Restore(checkpoint)] {
            let change = offered.change().unwrap();
            let replies = control(&mut host, offered);
            assert!(
                matches!(replies.as_slice(), [ServerMessage::Declined { .. }]),
                "{what}: {change:?} answered with {replies:?}"
            );
            println!("{what}: {}", declined(&replies, change));
            assert_eq!(
                host.sim().snapshot(),
                before,
                "{what}: {change:?} changed the drive"
            );
        }
    }
    let (replay, checkpoint) = recorded(district(Some(profile)));
    single_state(control(&mut host, Control::PlayReplay(replay)));
    single_state(control(&mut host, Control::Restore(checkpoint)));
}

/// Review of slice 3, round 5, F2: a fault chosen in the list of one drive, while another drive's replay is being
/// loaded, does not play that other drive from the first one's tick.
#[test]
fn a_fault_chosen_while_another_replay_loads_is_refused() {
    let (other, _) = record(400);
    let mut host = Host::new(new_sim(1), Mode::Lockstep);
    for tick in 0..300 {
        single_state(host.handle(frame(tick, &scripted_input(tick))));
    }
    // The list was read in this epoch; then P, and the row chosen before the replay's answer was read.
    let replies = control(&mut host, Control::PlayReplay(other));
    single_state(replies);
    let chosen = control(
        &mut host,
        Control::PlayFrom {
            tick: 250,
            epoch: 0,
        },
    );
    assert!(
        matches!(chosen.as_slice(), [ServerMessage::Declined { .. }]),
        "the row of the first drive played the second: {chosen:?}"
    );
}

/// A real-time drive with history, a running clock, and a reset, held controls and a press due next tick.
fn pending(config: &SimConfig) -> Host {
    let mut host = Host::new(Sim::new(config.clone(), 7).unwrap(), Mode::RealTime);
    assert!(host.advance_to(Duration::ZERO).is_empty());
    assert_eq!(
        single_state(host.advance_to(Duration::from_millis(17))).tick,
        1
    );
    single_state(control(&mut host, Control::Reset));
    let input = Input {
        presses: Presses::HAZARD.with(Presses::IGNITION),
        starter: true,
        look: Look::RightShoulder,
        ..other_input(1)
    };
    assert!(host.handle(frame(1, &input)).is_empty());
    host
}

fn saved(host: &mut Host) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    (
        host.sim().snapshot(),
        checkpoint_bytes(control(host, Control::Snapshot)),
        replay_bytes(control(host, Control::GetReplay)),
    )
}

#[track_caller]
fn refuses(ours: &SimConfig, offered: Control, expected: &[&str]) {
    check_refusal(ours, offered, expected, false);
}

#[track_caller]
fn check_refusal(ours: &SimConfig, offered: Control, expected: &[&str], paused: bool) {
    let mut host = pending(ours);
    let mut twin = pending(ours);
    if paused {
        control(&mut host, Control::Pause);
        control(&mut twin, Control::Pause);
    }
    let before = saved(&mut host);
    let epoch = host.epoch();
    assert_ne!(epoch, 0);
    let change = offered.change().unwrap();
    let replies = control(&mut host, offered);
    let reason = declined(&replies, change);
    assert_eq!(host.epoch(), epoch);
    assert!(
        matches!(replies.as_slice(), [ServerMessage::Declined { epoch: e, .. }] if *e == epoch)
    );
    for word in expected {
        assert!(
            reason.contains(word),
            "{change:?}: missing {word} in {reason}"
        );
    }
    for word in ["class", "mirrors", "other dimensions"] {
        assert_eq!(reason.contains(word), expected.contains(&word), "{reason}");
    }
    assert_eq!(saved(&mut host), before, "{change:?}");
    assert_eq!(host.paused(), twin.paused());
    if paused {
        for server in [&mut host, &mut twin] {
            assert!(server.advance_to(Duration::from_millis(34)).is_empty());
            control(server, Control::Resume);
            assert!(server.advance_to(Duration::from_millis(34)).is_empty());
        }
    }
    let now = Duration::from_millis(if paused { 51 } else { 34 });
    let next = single_state(host.advance_to(now));
    assert_eq!(next.tick, 2);
    assert_eq!(next, single_state(twin.advance_to(now)));
    assert_eq!(saved(&mut host), saved(&mut twin));
}

#[track_caller]
fn refuses_both(ours: &SimConfig, other: SimConfig, words: &[&str]) {
    let (replay, checkpoint) = recorded_with(other);
    refuses(ours, Control::Restore(checkpoint), words);
    refuses(ours, Control::PlayReplay(replay), words);
}

fn different_checks(a: &SimConfig, b: &SimConfig) -> Vec<sim_core::Manoeuvre> {
    let a = Sim::new(a.clone(), 1).unwrap();
    let b = Sim::new(b.clone(), 1).unwrap();
    sim_core::Manoeuvre::ALL
        .into_iter()
        .filter(|&m| a.observation_groups(m) != b.observation_groups(m))
        .collect()
}

#[test]
fn another_class_alone_is_refused() {
    let mut left = shoulders::rules();
    left.observation.moving_off = vec![vec![Look::LeftMirror]];
    let default = config().rules;
    for rules in [default.clone(), shoulders::rules(), left] {
        let setup = |class: &str| SimConfig {
            rules: rules.clone(),
            vehicle: VehicleParams::from_toml(
                &SEDAN.replace("class = \"car\"", &format!("class = \"{class}\"")),
            )
            .unwrap(),
            ..config()
        };
        let classes = ["car", "van", "truck", "tractor_unit"];
        for a in classes {
            let ours = setup(a);
            for b in classes.into_iter().filter(|b| *b != a) {
                let other = setup(b);
                assert_ne!(ours.vehicle.class, other.vehicle.class);
                assert_eq!(ours.vehicle.drawn(), other.vehicle.drawn());
                let different = if rules == default && (a == "car" || b == "car") {
                    vec![
                        sim_core::Manoeuvre::MovingOff,
                        sim_core::Manoeuvre::Reversing,
                    ]
                } else {
                    vec![]
                };
                assert_eq!(different_checks(&ours, &other), different, "{a} and {b}");
                refuses_both(&ours, other, &["class"]);
            }
        }
    }
    let mut other = config();
    other.vehicle =
        VehicleParams::from_toml(&SEDAN.replace("class = \"car\"", "class = \"van\"")).unwrap();
    other.rules.version += 1;
    refuses_both(&config(), other, &["class"]);
}

#[test]
fn an_old_cab_inside_either_recording_or_a_changed_later_frame_is_refused() {
    old_nested_snapshot(11);
}

#[test]
fn a_snapshot_before_the_starter_is_refused_inside_either_recording() {
    old_nested_snapshot(12);
}

#[test]
fn a_snapshot_before_class_tables_is_refused_inside_either_recording() {
    old_nested_snapshot(13);
}

fn old_nested_snapshot(format: u8) {
    // Change the nested snapshot version alone. Keep the current build and repair the outer checksum.
    type Envelope = ([u8; 4], u16, String, (String, Option<u64>), u64, Vec<u8>);
    let (replay, snapshots) = record(301);
    let mut host = Host::new(new_sim(1), Mode::Lockstep);
    let checkpoint = checkpoint_bytes(control(&mut host, Control::Snapshot));
    let (magic, version, _, mut body): ([u8; 4], u16, u64, Vec<u8>) =
        postcard::from_bytes(&checkpoint).unwrap();
    let old = |bytes: &mut [u8]| {
        assert_eq!(&bytes[..4], b"DSIM");
        bytes[4] = format;
    };
    let (_, start) = postcard::take_from_bytes::<usize>(&body).unwrap();
    let at = body.len() - start.len();
    old(&mut body[at..]);
    let checkpoint =
        postcard::to_stdvec(&(magic, version, sim_core::fnv1a64(&body), body)).unwrap();
    let message = format!("snapshot format {format}, this build reads format 14");
    let reason = [message.as_str()];
    refuses(&config(), Control::Restore(checkpoint), &reason);

    for tick in [0, 300] {
        let (magic, version, build, setup, _, mut body) =
            postcard::from_bytes::<Envelope>(&replay).unwrap();
        let snapshot = &snapshots[tick];
        let at = body
            .windows(snapshot.len())
            .position(|w| w == snapshot)
            .unwrap();
        old(&mut body[at..]);
        let replay =
            postcard::to_stdvec(&(magic, version, build, setup, sim_core::fnv1a64(&body), body))
                .unwrap();
        let expected = if tick == 0 {
            &reason[..]
        } else {
            &["key frame at tick 300"]
        };
        refuses(&config(), Control::PlayReplay(replay), expected);
    }
}

#[test]
fn another_mirror_arrangement_is_refused() {
    let ours = SimConfig {
        rules: shoulders::rules(),
        ..config()
    };
    type Edit = fn(&mut Vec<sim_core::Mirror>);
    let edits: [Edit; 9] = [
        |m| m[0].centre_m[0] += 0.01,
        |m| m[1].normal[0] += 0.1,
        |m| m[2].width_m += 0.01,
        |m| m[1].height_m += 0.01,
        |m| {
            m.remove(1);
        },
        |m| {
            m[0].look = Look::RightMirror;
            m[2].look = Look::LeftMirror;
        },
        |m| m.swap(0, 2),
        |m| m[1].normal = m[1].normal.map(|v| v * 2.0),
        Vec::clear,
    ];
    for change in edits {
        let mut other = ours.clone();
        change(&mut other.vehicle.cab.as_mut().unwrap().mirror);
        assert!(different_checks(&ours, &other).is_empty());
        refuses_both(&ours, other, &["mirrors", "other dimensions"]);
    }
    let mut other = ours.clone();
    other.vehicle.class = sim_core::VehicleClass::Truck;
    other.vehicle.draw[1].to_m[1] -= 0.01;
    refuses_both(&ours, other.clone(), &["class", "other dimensions"]);
    other.vehicle.cab.as_mut().unwrap().mirror.clear();
    refuses_both(&ours, other, &["class", "mirrors", "other dimensions"]);
}

#[test]
fn the_recorded_name_engine_and_grip_restore_with_the_same_class_and_drawing() {
    let ours = config();
    for change in ["none", "name", "engine", "grip"] {
        let mut other = ours.clone();
        match change {
            "name" => other.vehicle.name.push_str(" renamed"),
            "engine" => other.vehicle.drivetrain.max_power_kw = 120.0,
            "grip" => other.vehicle.tyres.friction = 0.8,
            _ => {}
        }
        let (replay, checkpoint) = recorded_with(other.clone());
        for offered in [Control::PlayReplay(replay), Control::Restore(checkpoint)] {
            let mut host = pending(&ours);
            single_state(control(&mut host, offered));
            assert_eq!(host.sim().config(), &other);
        }
    }
}
