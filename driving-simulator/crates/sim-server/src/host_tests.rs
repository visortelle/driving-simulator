//! The host's tests of the bound on a drive's recording (T-2181). They are here and not under `tests/` because
//! they give a host a bound small enough to be passed within a short drive, which only this module can
//! (`Host::recording_within`). A drive longer than the bound keeps driving, tick for tick like the same drive
//! recorded with the default bound, while its recording keeps only its newest part: at every key frame what it
//! holds is within the bound, it still loads, it ends at the simulation's tick, and its start only moves forward.
//! A moment before that start is refused, by `PlayFrom` and by `TakeOver`, with the sentence that says what the
//! recording still covers, and a take-over inside what it keeps goes on exactly as the other drive did. A state
//! larger than the bound is recorded as its newest key frame and the inputs after it alone.
//!
//! Then the rows of the fault list on such a drive (T-2251), which the same short bound reaches: a row whose
//! three seconds of lead the recording has forgotten plays from the first tick it still holds; a row whose fault
//! is gone, from before a restored checkpoint or before the first snapshot of the replay file playing, is
//! declined in plain words with nothing changed; and a row read in another epoch is declined for its epoch.

use std::sync::Arc;

use sim_core::{
    Exercise, Input, KEY_FRAME_INTERVAL, Look, Presses, Profile, Replay, RoadMap, Rules, Sim,
    SimConfig, TrafficConfig, TrafficSetup, VehicleParams, WorldConfig,
};
use sim_protocol::{Change, ClientMessage, Control, ServerMessage, StateUpdate};

use super::{Host, Mode};

const SEDAN: &str = include_str!("../../../data/vehicles/sedan.toml");
const RULES: &str = include_str!("../../../data/rules/presets/default.toml");
const FREE: &str = include_str!("../../../data/exercises/free.toml");
const DISTRICT: &str = include_str!("../../../data/worlds/district.toml");
const PROFILE: &str = include_str!("../../../data/rules/countries/generic-right.toml");
const EXERCISE: &str = include_str!("../../../data/exercises/district.toml");
const TRAFFIC: &str = include_str!("../../../data/traffic/default.toml");

/// The simulation's seed and the traffic's, as `data/exercises/district.toml` gives the traffic's.
const SEED: u64 = 1;

/// The sedan driving freely, judged by the default rules, on no road network.
fn free() -> SimConfig {
    SimConfig {
        vehicle: VehicleParams::from_toml(SEDAN).unwrap(),
        exercise: Exercise::from_toml(FREE).unwrap(),
        rules: Rules::from_toml(RULES).unwrap(),
        world: None,
    }
}

/// The district, generated from its description as `./run.sh` does.
fn district() -> Arc<RoadMap> {
    Arc::new(RoadMap::new(district_gen::generate_from_toml(DISTRICT).unwrap()).unwrap())
}

/// The district's free drive, with the shipped traffic or without. The car starts 8 m east of its place in the
/// exercise, beside the main road instead of in its entry lane: the other drivers then pass it and come into the
/// world, where a car standing in the lane holds them outside it.
fn district_drive(map: &RoadMap, traffic: bool) -> SimConfig {
    let mut world = WorldConfig::new(map, Profile::from_toml(PROFILE).unwrap());
    if traffic {
        world.traffic = Some(TrafficSetup {
            config: TrafficConfig::from_toml(TRAFFIC).unwrap(),
            seed: SEED,
        });
    }
    let mut config = SimConfig {
        world: Some(world),
        exercise: Exercise::from_toml(EXERCISE).unwrap(),
        ..free()
    };
    config.exercise.start.x_m += 8.0;
    config
}

/// The car standing with the brake held: every tick is recorded, and the drive lasts as long as it is given.
fn brake() -> Input {
    Input::from_fractions(0.0, 1.0, 0.0, false)
}

/// The same, with the horn, the driver's look and one switch after another changing along the drive. The car
/// stays where it is, so the drive is as long as it is given, while the state differs from tick to tick: a
/// recording that kept the wrong inputs could then not lead to its own key frames.
fn standing(tick: u64) -> Input {
    const SWITCHES: [Presses; 4] = [
        Presses::INDICATE_LEFT,
        Presses::INDICATE_RIGHT,
        Presses::LIGHTS,
        Presses::WIPERS,
    ];
    let step = usize::try_from(tick).expect("the drives of this test are short");
    Input {
        horn: tick.is_multiple_of(7),
        look: Look::AWAY[step / 11 % Look::AWAY.len()],
        presses: if tick.is_multiple_of(23) {
            SWITCHES[step / 23 % SWITCHES.len()]
        } else {
            Presses::NONE
        },
        ..brake()
    }
}

/// What the live driver does after a take-over.
fn other_input(tick: u64) -> Input {
    Input::from_fractions(0.3, 0.0, if tick % 80 < 40 { -1.0 } else { 1.0 }, false)
}

fn frame(tick: u64, input: &Input) -> ClientMessage {
    ClientMessage::Input(crate::frame(tick, input))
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

fn snapshot_bytes(replies: Vec<ServerMessage>) -> Vec<u8> {
    match replies.as_slice() {
        [ServerMessage::Snapshot { bytes, .. }] => bytes.clone(),
        other => panic!("expected the checkpoint, got {other:?}"),
    }
}

/// Drives two lockstep hosts of the same simulation the same inputs for `ticks` ticks, one recording within
/// `bound` and one with the default bound, and checks what the bound promises of the shorter one.
fn a_drive_past_its_bound(
    what: &str,
    config: &SimConfig,
    road: Option<Arc<RoadMap>>,
    bound: usize,
    ticks: u64,
) {
    let sim = || Sim::new_on(config.clone(), SEED, road.clone()).unwrap();
    let mut bounded = Host::recording_within(sim(), Mode::Lockstep, bound);
    let mut whole = Host::new(sim(), Mode::Lockstep);
    let mut starts = Vec::new();
    for tick in 0..ticks {
        let sent = frame(tick, &standing(tick));
        let state = single_state(bounded.handle(sent.clone()));
        single_state(whole.handle(sent));
        assert_eq!(state.tick, tick + 1);
        assert_eq!(
            bounded.sim().state_hash(),
            whole.sim().state_hash(),
            "{what}: the two drives parted at tick {tick}"
        );
        if (tick + 1).is_multiple_of(KEY_FRAME_INTERVAL) {
            let bytes = replay_bytes(control(&mut bounded, Control::GetReplay));
            let kept = Replay::from_bytes_on(&bytes, road.clone()).unwrap_or_else(|e| {
                panic!(
                    "{what}: the recording at tick {} does not load: {e}",
                    tick + 1
                )
            });
            assert!(
                kept.held_bytes() <= bound,
                "{what}: at tick {} the recording holds {} bytes, over its bound of {bound}",
                tick + 1,
                kept.held_bytes()
            );
            assert_eq!(
                kept.end_tick(),
                bounded.sim().tick(),
                "{what}: the recording does not end at the tick driven"
            );
            starts.push(kept.start_tick());
        }
    }
    assert!(
        starts.windows(2).all(|pair| pair[0] <= pair[1]),
        "{what}: the recording's start moved back: {starts:?}"
    );
    let (start, end) = (
        *starts.last().expect("at least one key frame"),
        bounded.sim().tick(),
    );
    assert!(
        start > 0,
        "{what}: nothing was forgotten in {ticks} ticks, so the bound of {bound} bytes was never passed"
    );

    // A moment the recording no longer covers is refused, and the refusal says what it does cover.
    let outside = format!(
        "tick {} is outside the recording ({start} to {end})",
        start - 1
    );
    let epoch = bounded.epoch();
    let refused = control(
        &mut bounded,
        Control::PlayFrom {
            tick: start - 1,
            epoch,
        },
    );
    let reason = declined(&refused, Change::PlayFrom);
    assert!(reason.contains(&outside), "{what}: {reason}");
    let refused = control(&mut bounded, Control::TakeOver { tick: start - 1 });
    let reason = declined(&refused, Change::TakeOver);
    assert!(reason.contains(&outside), "{what}: {reason}");
    assert_eq!(
        bounded.sim().tick(),
        end,
        "{what}: a refused moment changed the drive"
    );

    // A take-over inside what the recording keeps goes on exactly as the unbounded drive does from that tick.
    let at = start + KEY_FRAME_INTERVAL / 2;
    single_state(control(&mut bounded, Control::TakeOver { tick: at }));
    single_state(control(&mut whole, Control::TakeOver { tick: at }));
    assert_eq!(
        bounded.sim().state_hash(),
        whole.sim().state_hash(),
        "{what}: the take-over at tick {at} landed elsewhere than the unbounded drive"
    );
    for tick in at..at + KEY_FRAME_INTERVAL {
        let sent = frame(tick, &other_input(tick));
        single_state(bounded.handle(sent.clone()));
        single_state(whole.handle(sent));
    }
    assert_eq!(
        bounded.sim().state_hash(),
        whole.sim().state_hash(),
        "{what}: the drives parted after the take-over at tick {at}"
    );
}

/// Enough for about five intervals of the drive below without traffic, and about three with it.
const SMALL_BOUND: usize = 60_000;

#[test]
fn a_drive_past_its_bound_keeps_driving_and_keeps_its_newest_part() {
    a_drive_past_its_bound("free driving", &free(), None, SMALL_BOUND, 6_000);
}

/// The same on the district with the shipped traffic, where the key frames differ in size as road users come in,
/// so how many intervals the bound holds changes along the drive. Kept to 2,400 ticks, since every key frame
/// loads the recording again and a tick in traffic costs many times a tick of free driving.
#[test]
fn a_drive_in_traffic_past_its_bound_keeps_driving_and_keeps_its_newest_part() {
    let map = district();
    a_drive_past_its_bound(
        "the district's traffic",
        &district_drive(&map, true),
        Some(map.clone()),
        SMALL_BOUND,
        2_400,
    );
}

/// A state larger than the bound (review of T-2181, round 1, F1). Nothing older is left to forget for it, so the
/// recording holds its newest key frame and the inputs after it, which is more than the bound. The drive goes on
/// like the same drive under the default bound, and what is kept still loads and plays from its start.
#[test]
fn a_state_larger_than_the_bound_is_recorded_as_its_newest_key_frame_alone() {
    let sim = || Sim::new(free(), SEED).unwrap();
    let bound = sim().snapshot().len() / 2;
    let mut bounded = Host::recording_within(sim(), Mode::Lockstep, bound);
    let mut whole = Host::new(sim(), Mode::Lockstep);
    let (newest, after_it) = (2 * KEY_FRAME_INTERVAL, 100);
    let mut newest_key_frame = 0;
    for tick in 0..newest + after_it {
        let sent = frame(tick, &standing(tick));
        assert_eq!(single_state(bounded.handle(sent.clone())).tick, tick + 1);
        single_state(whole.handle(sent));
        if tick + 1 == newest {
            newest_key_frame = bounded.sim().snapshot().len();
        }
    }
    assert_eq!(
        bounded.sim().state_hash(),
        whole.sim().state_hash(),
        "the drive under a bound smaller than its state parted from the drive under the default bound"
    );
    let bytes = replay_bytes(control(&mut bounded, Control::GetReplay));
    let kept = Replay::from_bytes_on(&bytes, None).expect("what is kept loads");
    assert_eq!(
        (kept.start_tick(), kept.end_tick()),
        (newest, newest + after_it),
        "the recording is not its newest key frame and the inputs after it"
    );
    assert_eq!(
        kept.held_bytes(),
        newest_key_frame + after_it as usize * size_of::<Input>(),
        "the recording holds something else than its newest key frame and the inputs after it"
    );
    assert!(
        kept.held_bytes() > bound,
        "a key frame of {newest_key_frame} bytes fits the bound of {bound}: this is not the case meant"
    );

    let epoch = bounded.epoch();
    let refused = control(
        &mut bounded,
        Control::PlayFrom {
            tick: newest - 1,
            epoch,
        },
    );
    let reason = declined(&refused, Change::PlayFrom);
    let outside = format!(
        "tick {} is outside the recording ({newest} to {})",
        newest - 1,
        newest + after_it
    );
    assert!(reason.contains(&outside), "{reason}");
    let playing = single_state(control(
        &mut bounded,
        Control::PlayFrom {
            tick: newest,
            epoch,
        },
    ));
    assert_eq!(
        playing.tick, newest,
        "what is kept does not play from its start"
    );
}

/// The lead a row of the fault list asks for: three seconds, as `game/main.gd`'s `REPLAY_LEAD_TICKS`.
const LEAD: u64 = 180;

/// The tick the car drives off at in the long drive below, and in the short one.
const MOVES_OFF: u64 = 1_555;
const MOVES_OFF_EARLY: u64 = 100;

/// The tick the short drive takes its checkpoint at, and restores it at.
const RESTORE_AT: u64 = 400;

/// The car standing with the brake held as in `standing`, the driver looking ahead throughout; the selector into D
/// the tick before `off`, with the brake still held; the accelerator from `off` on. So the car moves off with no
/// look in a mirror and none over a shoulder, which the default rules judge: `observation_moving_off`, dated where
/// the car began to roll, a tick or two after `off`.
fn moving_off_at(off: u64, tick: u64) -> Input {
    let waiting = Input {
        look: Look::Ahead,
        ..standing(tick)
    };
    if tick + 1 == off {
        Input {
            presses: waiting.presses.with(Presses::DRIVE),
            ..waiting
        }
    } else if tick < off {
        waiting
    } else {
        Input::from_fractions(0.3, 0.0, 0.0, false)
    }
}

/// Drives `host` that drive from tick `from` to tick `to`, and returns the state it ends at.
fn drive_to(host: &mut Host, from: u64, to: u64, off: u64) -> StateUpdate {
    let mut state = None;
    for tick in from..to {
        state = Some(single_state(
            host.handle(frame(tick, &moving_off_at(off, tick))),
        ));
    }
    state.expect("a drive of at least one tick")
}

/// The tick of the drive's one fault for moving off without a look.
fn moving_off_fault(state: &StateUpdate) -> u64 {
    state
        .exercise
        .faults
        .iter()
        .find(|fault| fault.kind == "observation_moving_off")
        .unwrap_or_else(|| {
            panic!(
                "moving off without a look raises its fault; the faults are {:?}",
                state.exercise.faults
            )
        })
        .tick
}

/// The drive's recording, or the replay playing, as it is now.
fn recording(host: &mut Host) -> Replay {
    let bytes = replay_bytes(control(host, Control::GetReplay));
    Replay::from_bytes_on(&bytes, None).expect("the recording loads")
}

/// The whole sentence a row is declined with when the recording no longer holds its moment.
const GONE: &str = "that moment is no longer recorded: the recording starts after it";

/// A row of the fault list as the game builds it (`game/main.gd`, `_on_fault_chosen`): the tick to play from,
/// three seconds before the fault and held to the attempt's start; the fault's own tick; and the epoch of the
/// state the row was read from.
struct Row {
    from: u64,
    moment: u64,
    epoch: u64,
}

impl Row {
    /// The row of `state`'s fault for moving off without a look.
    fn of(state: &StateUpdate) -> Row {
        let moment = moving_off_fault(state);
        Row {
            from: moment.saturating_sub(LEAD).max(state.exercise.started_at),
            moment,
            epoch: state.epoch,
        }
    }

    /// What the game sends for it.
    fn sent(&self) -> Control {
        Control::PlayMoment {
            from: self.from,
            moment: self.moment,
            epoch: self.epoch,
        }
    }

    /// The plain control for its tick, which the rewind, a headless client and the tests still send.
    fn plain(&self) -> Control {
        Control::PlayFrom {
            tick: self.from,
            epoch: self.epoch,
        }
    }
}

/// A bound that keeps two of this simulation's key frames and never three. The recorder forgets while its key
/// frames, the inputs held and room for the next interval's inputs pass the bound, so k key frames need k(S + I),
/// with S a snapshot's length and I an interval's inputs as they lie in memory; 5(S + I)/2 lies between two and
/// three. Snapshots grow a little along a drive, which the room on either side covers.
fn two_key_frames(sim: &Sim) -> usize {
    let snapshot = sim.snapshot().len();
    let inputs = KEY_FRAME_INTERVAL as usize * size_of::<Input>();
    let bound = 5 * (snapshot + inputs) / 2;
    println!(
        "a snapshot is {snapshot} bytes, an interval's inputs {inputs}, so the bound is {bound}"
    );
    bound
}

/// A row read from one state and delivered after the recording has forgotten the three seconds before its fault,
/// while the fault itself is still held (T-2251): the server plays from the first tick it holds. The plain control
/// for the same tick keeps its refusal about ticks, which is what the rewind and the tests ask for.
#[test]
fn a_row_whose_lead_was_forgotten_plays_from_the_first_tick_still_held() {
    let sim = || Sim::new(free(), SEED).unwrap();
    let bound = two_key_frames(&sim());
    let mut host = Host::recording_within(sim(), Mode::Lockstep, bound);
    let row = Row::of(&drive_to(&mut host, 0, 1_790, MOVES_OFF));
    println!(
        "the fault for moving off without a look is dated at tick {}",
        row.moment
    );
    assert!(
        (1_500..1_680).contains(&row.moment),
        "the fault is dated at tick {}, so this drive is not the case meant",
        row.moment
    );
    // Read while the recording still holds the three seconds before the fault.
    let held = recording(&mut host);
    assert_eq!(held.start_tick(), 1_200);
    assert!(
        (held.start_tick()..=held.end_tick()).contains(&row.from),
        "the recording ({} to {}) does not hold the row's tick {}",
        held.start_tick(),
        held.end_tick(),
        row.from
    );

    // Delivered a quarter of a second later, by when those seconds are gone.
    drive_to(&mut host, 1_790, 1_805, MOVES_OFF);
    assert_eq!(recording(&mut host).start_tick(), 1_500);
    let playing = single_state(control(&mut host, row.sent()));
    assert_eq!(
        playing.tick, 1_500,
        "the row did not play from the first tick still held"
    );
    // Run to the end of what is held: the replay reaches the fault again, dated as it was.
    let mut state = playing;
    for tick in 1_500..1_805 {
        state = single_state(host.handle(frame(tick, &Input::default())));
    }
    assert_eq!(
        moving_off_fault(&state),
        row.moment,
        "the replay did not reach the fault"
    );

    let mut twin = Host::recording_within(sim(), Mode::Lockstep, bound);
    drive_to(&mut twin, 0, 1_805, MOVES_OFF);
    assert_eq!(
        declined(&control(&mut twin, row.plain()), Change::PlayFrom),
        format!(
            "replay refused: tick {} is outside the recording (1500 to 1805)",
            row.from
        )
    );
}

/// The same drive carried on until the recording has forgotten the fault itself (T-2251): the row is declined in
/// plain words, nothing changes, and the drive goes on live.
#[test]
fn a_row_whose_fault_was_forgotten_is_declined_in_plain_words() {
    let sim = || Sim::new(free(), SEED).unwrap();
    let mut host = Host::recording_within(sim(), Mode::Lockstep, two_key_frames(&sim()));
    let row = Row::of(&drive_to(&mut host, 0, 1_790, MOVES_OFF));
    drive_to(&mut host, 1_790, 2_105, MOVES_OFF);
    assert_eq!(recording(&mut host).start_tick(), 1_800);
    assert!(
        row.moment < 1_800,
        "the fault at tick {} is still held, so this drive is not the case meant",
        row.moment
    );

    let before = (host.epoch(), host.sim().tick(), host.sim().state_hash());
    assert_eq!(
        declined(&control(&mut host, row.sent()), Change::PlayFrom),
        GONE
    );
    assert_eq!(
        (host.epoch(), host.sim().tick(), host.sim().state_hash()),
        before,
        "the declined row changed the drive"
    );
    let state = single_state(host.handle(frame(2_105, &moving_off_at(MOVES_OFF, 2_105))));
    assert_eq!(
        (state.tick, state.replay),
        (2_106, None),
        "the next frame was not answered as the live drive"
    );
}

/// A drive that raises a fault, takes a checkpoint at `RESTORE_AT`, restores it at once and drives a second more:
/// recording starts afresh at the restored state, while the restored attempt keeps the faults it had. Returns the
/// host, the row of that fault as the game builds it there, and what is recorded as a file, which starts after
/// the fault its first key frame holds.
fn a_restored_drive() -> (Host, Row, Vec<u8>) {
    let mut host = Host::new(Sim::new(free(), SEED).unwrap(), Mode::Lockstep);
    drive_to(&mut host, 0, RESTORE_AT, MOVES_OFF_EARLY);
    let checkpoint = snapshot_bytes(control(&mut host, Control::Snapshot));
    let row = Row::of(&single_state(control(
        &mut host,
        Control::Restore(checkpoint),
    )));
    drive_to(&mut host, RESTORE_AT, RESTORE_AT + 60, MOVES_OFF_EARLY);
    let held = recording(&mut host);
    assert_eq!(
        (held.start_tick(), held.end_tick()),
        (RESTORE_AT, RESTORE_AT + 60),
        "the recording does not start afresh at the restored checkpoint"
    );
    assert!(
        row.moment < RESTORE_AT,
        "the fault at tick {} is not before the restored checkpoint",
        row.moment
    );
    (host, row, held.to_bytes())
}

/// A fault from before a restored checkpoint (T-2251): the row of it is declined in plain words, while the plain
/// control is still refused with the recording's range, which is the defect this task removes. The boundary: a
/// moment at the restored tick plays from it, one tick before it is declined and nothing changes.
#[test]
fn a_row_of_a_fault_before_a_restored_checkpoint_is_declined_in_plain_words() {
    let (mut host, row, _) = a_restored_drive();
    assert_eq!(
        declined(&control(&mut host, row.sent()), Change::PlayFrom),
        GONE
    );
    assert_eq!(
        declined(&control(&mut host, row.plain()), Change::PlayFrom),
        format!(
            "replay refused: tick {} is outside the recording ({RESTORE_AT} to {})",
            row.from,
            RESTORE_AT + 60
        )
    );

    let before = (host.epoch(), host.sim().tick(), host.sim().state_hash());
    let just_before = Control::PlayMoment {
        from: row.from,
        moment: RESTORE_AT - 1,
        epoch: row.epoch,
    };
    assert_eq!(
        declined(&control(&mut host, just_before), Change::PlayFrom),
        GONE
    );
    assert_eq!(
        (host.epoch(), host.sim().tick(), host.sim().state_hash()),
        before,
        "the declined moment changed the drive"
    );
    let at_the_restore = Control::PlayMoment {
        from: row.from,
        moment: RESTORE_AT,
        epoch: row.epoch,
    };
    assert_eq!(
        single_state(control(&mut host, at_the_restore)).tick,
        RESTORE_AT,
        "the moment at the restored tick did not play from it"
    );
}

/// Both answers of a source that starts after a fault: the row of that fault is declined in plain words, and a
/// moment inside the source plays from its first tick, since the row's `from` lies before it.
fn the_two_answers(host: &mut Host, row: &Row, inside: u64, what: &str) {
    let epoch = host.epoch();
    let gone = Control::PlayMoment {
        from: row.from,
        moment: row.moment,
        epoch,
    };
    assert_eq!(
        declined(&control(host, gone), Change::PlayFrom),
        GONE,
        "{what}"
    );
    let still_held = Control::PlayMoment {
        from: row.from,
        moment: inside,
        epoch,
    };
    assert_eq!(
        single_state(control(host, still_held)).tick,
        RESTORE_AT,
        "{what}: the moment inside did not play from the first tick held"
    );
}

/// A replay file that starts after a fault its first snapshot holds (T-2251), played on a fresh host: the row of
/// that fault is declined in plain words, and a take-over inside the file changes neither answer.
#[test]
fn a_row_of_a_fault_before_a_played_replay_file_is_declined_in_plain_words() {
    let (_, _, file) = a_restored_drive();
    let mut host = Host::new(Sim::new(free(), SEED).unwrap(), Mode::Lockstep);
    let playing = single_state(control(&mut host, Control::PlayReplay(file)));
    assert_eq!(
        playing.tick, RESTORE_AT,
        "the file did not play from its start"
    );
    let row = Row::of(&playing);
    let inside = RESTORE_AT + 30;
    the_two_answers(&mut host, &row, inside, "playing the file");
    single_state(control(&mut host, Control::TakeOver { tick: inside }));
    the_two_answers(&mut host, &row, inside, "after a take-over");
}

/// The epoch comes first (T-2251): a row read in another epoch is declined for its epoch, even when its moment is
/// also no longer recorded.
#[test]
fn a_row_of_another_epoch_is_declined_for_its_epoch_and_not_for_its_moment() {
    let (mut host, row, _) = a_restored_drive();
    let read_in = row.epoch + 1;
    let stale = Control::PlayMoment {
        from: row.from,
        moment: row.moment,
        epoch: read_in,
    };
    assert_eq!(
        declined(&control(&mut host, stale), Change::PlayFrom),
        format!(
            "that moment was read from the drive shown in epoch {read_in}, and the drive shown changed since \
             (epoch {}): choose it again",
            row.epoch
        )
    );
}
