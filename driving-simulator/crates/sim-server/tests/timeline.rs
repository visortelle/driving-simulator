//! The timeline rule (see `sim_protocol::ServerMessage`), walked through orderings instead of named one by one.
//! A real host, running in real time on a clock the test moves, and the client's `Timeline` with the game's
//! reactions to it (as `game/main.gd` reacts), joined by two queues that each deliver in order, as the transport
//! does. A seeded generator picks every next step: the host handles a message, its clock moves on a tick, a message
//! reaches the client, the game takes its events (a frame), or the player does something: opens or closes the
//! fault list, chooses a row of it (review of slice 3, round 5, rule 5), restarts, plays from a tick, plays a replay
//! or restores a checkpoint (valid or damaged), takes over, drives. After every step: nothing of an older epoch is
//! shown, events are acted on only when nothing asked for can still replace them, the fault list is held open by a
//! finish only if that finish is of the current epoch, and a row chosen from a list read in an older epoch is
//! refused. Whenever both queues are empty: the client shows the last update the host sent, has acted on exactly
//! the events of the host's current epoch (nothing lost, nothing a refusal left out), and the host is paused
//! exactly when the client asked it to be. A failure names its seed and its last steps. The cases of earlier
//! reviews run as named sequences.

use sim_core::{Exercise, Input, Presses, Rules, Sim, SimConfig, VehicleParams};
use sim_protocol::timeline::Timeline;
use sim_protocol::{Change, ClientMessage, Control, Event, ServerMessage, StateUpdate};
use sim_server::{Host, Mode};
use std::collections::VecDeque;
use std::sync::OnceLock;
use std::time::Duration;

/// Sequences walked, and steps in each.
const SEQUENCES: u64 = 160;
const STEPS: usize = 400;
/// One tick of the host's clock, rounded up so that each step of the clock is due exactly one tick.
const TICK: Duration = Duration::from_nanos(16_666_667);
/// The recorded driver presses P from this tick on, until the car is in P and the exercise finished.
const PARK_FROM: u64 = 70;

fn config() -> SimConfig {
    SimConfig {
        vehicle: VehicleParams::from_toml(include_str!("../../../data/vehicles/sedan.toml"))
            .unwrap(),
        exercise: Exercise::from_toml(include_str!("../../../data/exercises/bay_forwards.toml"))
            .unwrap(),
        rules: Rules::from_toml(include_str!("../../../data/rules/presets/default.toml")).unwrap(),
        world: None,
    }
}

/// The recorded driver: D with the brake, a little throttle, the brake, then P.
fn driving(tick: u64) -> Input {
    let mut input = if (1..=36).contains(&tick) {
        Input::from_fractions(0.6, 0.0, 0.0, false)
    } else {
        Input::from_fractions(0.0, 1.0, 0.0, false)
    };
    input.presses = match tick {
        0 => Presses::DRIVE,
        PARK_FROM.. => Presses::PARK,
        _ => Presses::NONE,
    };
    input
}

/// A replay of bay parking forwards that ends on the tick it finishes, that finish, and a checkpoint of its start.
struct Fixtures {
    replay: Vec<u8>,
    finish: u64,
    checkpoint: Vec<u8>,
}

fn fixtures() -> &'static Fixtures {
    static FIXTURES: OnceLock<Fixtures> = OnceLock::new();
    FIXTURES.get_or_init(|| {
        let mut host = Host::new(Sim::new(config(), 1).unwrap(), Mode::Lockstep);
        let checkpoint = match host
            .handle(ClientMessage::Control(Control::Snapshot))
            .as_slice()
        {
            [ServerMessage::Snapshot { bytes, .. }] => bytes.clone(),
            other => panic!("expected a checkpoint, got {other:?}"),
        };
        let mut tick = 0;
        let finish = loop {
            let replies = host.handle(ClientMessage::Input(sim_server::frame(
                tick,
                &driving(tick),
            )));
            let [ServerMessage::State(state)] = replies.as_slice() else {
                panic!("expected a state, got {replies:?}")
            };
            if let Some(finish) = state.exercise.finished_at {
                break finish;
            }
            tick += 1;
            assert!(tick < 200, "the recorded drive never finished");
        };
        let replay = match host
            .handle(ClientMessage::Control(Control::GetReplay))
            .as_slice()
        {
            [ServerMessage::Replay { bytes, .. }] => bytes.clone(),
            other => panic!("expected the replay, got {other:?}"),
        };
        Fixtures {
            replay,
            finish,
            checkpoint,
        }
    })
}

/// The host, the client, and what is on its way between them.
struct World {
    name: String,
    host: Host,
    now: Duration,
    to_host: VecDeque<ClientMessage>,
    to_client: VecDeque<ServerMessage>,
    timeline: Timeline,
    /// The game's fault list (the drive paused while it is open), and the epoch of the finish that opened it.
    list_open: bool,
    opened_by_finish: Option<u64>,
    /// The epoch of the state the list's rows were read from (filled again when the epoch shown changes, as
    /// `main.gd` does); rows chosen, and those the host found of another epoch.
    list_epoch: u64,
    rows_chosen: usize,
    stale_rows: usize,
    /// The client's last request: pause (true) or resume.
    asked_pause: bool,
    /// The events the game acted on in the timeline's epoch, with that epoch; finishes acted on in all.
    acted: (u64, Vec<Event>),
    finishes: usize,
    /// What the host sent: its newest state, and the events of all states of its current epoch, with that epoch.
    sent_last: Option<StateUpdate>,
    sent: (u64, Vec<Event>),
    declined: usize,
    log: Vec<String>,
}

impl World {
    fn new(name: impl Into<String>) -> World {
        World {
            name: name.into(),
            host: Host::new(Sim::new(config(), 1).unwrap(), Mode::RealTime),
            now: Duration::ZERO,
            to_host: VecDeque::new(),
            to_client: VecDeque::new(),
            timeline: Timeline::default(),
            list_open: false,
            opened_by_finish: None,
            list_epoch: 0,
            rows_chosen: 0,
            stale_rows: 0,
            asked_pause: false,
            acted: (0, Vec::new()),
            finishes: 0,
            sent_last: None,
            sent: (0, Vec::new()),
            declined: 0,
            log: Vec::new(),
        }
    }

    fn fail(&self, what: &str) -> ! {
        let from = self.log.len().saturating_sub(40);
        panic!(
            "{}: {what}\nthe last steps:\n{}",
            self.name,
            self.log[from..].join("\n")
        );
    }

    fn send(&mut self, message: ClientMessage) {
        if let ClientMessage::Control(control) = &message {
            self.timeline.sent(control);
        }
        self.to_host.push_back(message);
    }

    /// Messages the host sent, noted and put on their way to the client.
    fn host_sent(&mut self, replies: Vec<ServerMessage>) {
        for message in replies {
            if let ServerMessage::State(state) = &message {
                if state.epoch != self.sent.0 {
                    self.sent = (state.epoch, Vec::new());
                }
                self.sent.1.extend_from_slice(&state.events);
                self.sent_last = Some(state.clone());
            }
            self.to_client.push_back(message);
        }
    }

    /// The host handles the oldest message on its way to it.
    fn serve(&mut self) -> bool {
        let Some(message) = self.to_host.pop_front() else {
            return false;
        };
        // A row of a list read in another epoch belongs to another drive: refused, nothing changed.
        let before = self.host.epoch();
        let stale = matches!(
            &message,
            ClientMessage::Control(
                Control::PlayFrom { epoch, .. } | Control::PlayMoment { epoch, .. }
            ) if *epoch != before
        );
        let replies = self.host.handle(message);
        if stale {
            self.stale_rows += 1;
            let refused = matches!(
                replies.as_slice(),
                [ServerMessage::Declined {
                    change: Change::PlayFrom,
                    ..
                }]
            );
            if !refused || self.host.epoch() != before {
                self.fail("a row of a list read in another epoch was played");
            }
        }
        self.host_sent(replies);
        true
    }

    /// The host's clock moves on a tick.
    fn tick(&mut self) {
        self.now += TICK;
        let replies = self.host.advance_to(self.now);
        self.host_sent(replies);
    }

    /// The oldest message on its way to the client arrives.
    fn deliver(&mut self) -> bool {
        let Some(message) = self.to_client.pop_front() else {
            return false;
        };
        match message {
            ServerMessage::State(state) => {
                self.timeline.received(state);
            }
            ServerMessage::Declined { change, epoch, .. } => {
                self.declined += 1;
                self.timeline.declined(change, epoch);
            }
            _ => {}
        }
        true
    }

    /// A frame of the game: it acts on the events the timeline releases, as `main.gd` does, every frame whether a
    /// new state came or not (slice 2, round 7, F1): a finish opens the fault list, which pauses the drive; a reset
    /// closes it.
    fn frame(&mut self) {
        let events = self.timeline.take_events();
        if !events.is_empty()
            && (self.timeline.waiting() || self.timeline.epoch() != self.host.epoch())
        {
            self.fail(&format!(
                "{events:?} acted on while a change asked for could still replace them"
            ));
        }
        if self.acted.0 != self.timeline.epoch() {
            self.acted = (self.timeline.epoch(), Vec::new());
        }
        if self.list_open {
            self.list_epoch = self.timeline.epoch();
        }
        for event in events {
            match event {
                Event::Finished if !self.list_open => {
                    self.finishes += 1;
                    self.open_list(Some(self.timeline.epoch()));
                }
                Event::Reset => self.close_list(),
                _ => {}
            }
            self.acted.1.push(event);
        }
    }

    fn open_list(&mut self, by_finish: Option<u64>) {
        self.list_open = true;
        self.list_epoch = self.timeline.epoch();
        self.opened_by_finish = by_finish;
        self.asked_pause = true;
        self.send(ClientMessage::Control(Control::Pause));
    }

    fn close_list(&mut self) {
        if self.list_open {
            self.list_open = false;
            self.opened_by_finish = None;
            self.asked_pause = false;
            self.send(ClientMessage::Control(Control::Resume));
        }
    }

    /// A change the player asks for: as in `main.gd`, the list closes first.
    fn change(&mut self, control: Control) {
        self.close_list();
        self.send(ClientMessage::Control(control));
    }

    fn shown(&self) -> &StateUpdate {
        self.timeline
            .shown()
            .unwrap_or_else(|| self.fail("nothing is shown"))
    }

    fn shown_tick(&self) -> u64 {
        self.timeline.shown().map_or(0, |state| state.tick)
    }

    /// Everything on its way arrives, both ways, the clock stopped, and the game acts, until nothing moves.
    fn settle(&mut self) {
        loop {
            while self.serve() {}
            while self.deliver() {}
            self.frame();
            if self.to_host.is_empty() && self.to_client.is_empty() {
                return;
            }
        }
    }

    /// The game's rhythm: a tick, everything arrives, a frame.
    fn run(&mut self) {
        self.tick();
        self.settle();
        self.check_settled();
    }

    /// After every step.
    fn check(&self) {
        if self
            .timeline
            .shown()
            .is_some_and(|state| state.epoch != self.timeline.epoch())
        {
            self.fail("a state of an older epoch is shown");
        }
        if self.timeline.epoch() > self.host.epoch() {
            self.fail("the client is in an epoch the host never reached");
        }
        if let Some(epoch) = self.opened_by_finish
            && epoch != self.timeline.epoch()
        {
            self.fail("the fault list is held open by a finish of an older epoch");
        }
    }

    /// With both queues empty.
    fn check_settled(&self) {
        self.check();
        if self.timeline.waiting() {
            self.fail("a change still waits with nothing on its way");
        }
        if self.timeline.shown() != self.sent_last.as_ref() {
            self.fail("the client does not show the last update the host sent");
        }
        let acted: &[Event] = if self.acted.0 == self.sent.0 {
            &self.acted.1
        } else {
            &[]
        };
        if acted != self.sent.1.as_slice() {
            self.fail(&format!(
                "acted on {acted:?}, but the host's epoch {} has {:?}",
                self.sent.0, self.sent.1
            ));
        }
        if self.host.paused() != self.asked_pause {
            self.fail("the host is paused other than the client asked");
        }
    }
}

/// What can happen next.
#[derive(Clone, Debug)]
enum Step {
    Serve,
    Tick,
    Deliver,
    Frame,
    Settle,
    OpenList,
    CloseList,
    Restart,
    PlayFrom(u64),
    /// A row of the open fault list: playing from a little before the fault, as read in the list's epoch.
    ChooseRow(u64),
    PlayReplay {
        valid: bool,
    },
    TakeOver,
    Restore {
        valid: bool,
    },
    Drive(u64),
}

/// SplitMix64, to pick steps.
struct Picker(u64);

impl Picker {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z ^ (z >> 31)) % n.max(1)
    }
}

impl World {
    fn pick(&self, picker: &mut Picker, finish: u64) -> Step {
        loop {
            let step = match picker.below(205) {
                0..36 => Step::Serve,
                36..96 => Step::Tick,
                96..140 => Step::Deliver,
                140..166 => Step::Frame,
                166..168 => Step::Settle,
                168..172 => Step::OpenList,
                172..178 => Step::CloseList,
                178..180 => Step::Restart,
                // Anywhere, sometimes beyond any recording (refused); or just before the replay's finish, so the
                // walk often meets a finish.
                180..183 => Step::PlayFrom(picker.below(finish + 20)),
                183..189 => Step::PlayFrom(finish - picker.below(4)),
                189..193 => Step::PlayReplay {
                    valid: picker.below(4) > 0,
                },
                193..195 => Step::TakeOver,
                195..197 => Step::Restore {
                    valid: picker.below(2) > 0,
                },
                197..200 => Step::ChooseRow(picker.below(8)),
                _ => Step::Drive(picker.below(4)),
            };
            match step {
                Step::Serve if self.to_host.is_empty() => continue,
                Step::Deliver if self.to_client.is_empty() => continue,
                // Playing from a moment on screen reads it in the epoch shown: while a change waits that may be
                // refused (rule 5), which the rows of the fault list walk; this step is for reaching finishes.
                Step::PlayFrom(_) if self.timeline.waiting() => continue,
                _ => return step,
            }
        }
    }

    fn take(&mut self, step: &Step, fixtures: &Fixtures) {
        let damaged = || vec![1, 2, 3];
        match step {
            Step::Serve => {
                self.serve();
            }
            Step::Tick => self.tick(),
            Step::Deliver => {
                self.deliver();
            }
            Step::Frame => self.frame(),
            Step::Settle => {
                self.settle();
                self.check_settled();
            }
            Step::OpenList if !self.list_open => self.open_list(None),
            Step::OpenList => {}
            Step::CloseList => self.close_list(),
            Step::Restart => self.change(Control::Reset),
            Step::PlayFrom(tick) => {
                let epoch = self.timeline.epoch();
                self.change(Control::PlayFrom { tick: *tick, epoch });
            }
            // A list opened before any state arrived has no rows. A row names the moment it wants to watch as
            // well as the tick to play from, as the game does (T-2251).
            Step::ChooseRow(row) if self.list_open && self.timeline.shown().is_some() => {
                let faults = &self.shown().exercise.faults;
                let (from, moment) = match faults.get(*row as usize % faults.len().max(1)) {
                    Some(fault) => (fault.tick.saturating_sub(30), fault.tick),
                    None => {
                        let started_at = self.shown().exercise.started_at;
                        (started_at, started_at)
                    }
                };
                let epoch = self.list_epoch;
                self.rows_chosen += 1;
                self.change(Control::PlayMoment {
                    from,
                    moment,
                    epoch,
                });
            }
            Step::ChooseRow(_) => {}
            Step::PlayReplay { valid } => self.change(Control::PlayReplay(if *valid {
                fixtures.replay.clone()
            } else {
                damaged()
            })),
            Step::TakeOver => self.change(Control::TakeOver {
                tick: self.shown_tick(),
            }),
            Step::Restore { valid } => self.change(Control::Restore(if *valid {
                fixtures.checkpoint.clone()
            } else {
                damaged()
            })),
            Step::Drive(kind) => {
                let mut input = match kind {
                    1 => Input::from_fractions(0.5, 0.0, 0.0, false),
                    _ => Input::from_fractions(0.0, 1.0, 0.0, false),
                };
                input.presses = match kind {
                    2 => Presses::PARK,
                    3 => Presses::DRIVE,
                    _ => Presses::NONE,
                };
                let frame = sim_server::frame(self.shown_tick(), &input);
                self.send(ClientMessage::Input(frame));
            }
        }
        self.check();
    }
}

#[test]
fn every_ordering_keeps_the_timeline_rule() {
    let fixtures = fixtures();
    let (mut finishes, mut declined, mut changes) = (0, 0, 0);
    let (mut rows, mut stale) = (0, 0);
    for seed in 0..SEQUENCES {
        let mut picker = Picker(seed);
        let mut world = World::new(format!("seed {seed}"));
        for n in 0..STEPS {
            let step = world.pick(&mut picker, fixtures.finish);
            world.log.push(format!("{n}: {step:?}"));
            world.take(&step, fixtures);
        }
        world.settle();
        world.check_settled();
        finishes += world.finishes;
        declined += world.declined;
        changes += world.host.epoch();
        rows += world.rows_chosen;
        stale += world.stale_rows;
    }
    // The walk reached what it is for: finishes acted on, refusals, and many changes carried out.
    eprintln!(
        "{SEQUENCES} sequences of {STEPS} steps: {finishes} finishes acted on, {declined} refusals, \
         {changes} changes carried out, {rows} rows chosen ({stale} of a list read in an older epoch)"
    );
    assert!(
        finishes >= 20 && declined >= 100 && changes >= 500 && rows >= 50 && stale >= 5,
        "finishes {finishes}, refusals {declined}, changes {changes}, rows {rows}, stale rows {stale}"
    );
}

/// Plays the recorded replay in the game's rhythm until `until` holds of what the client shows.
fn play_until(world: &mut World, until: impl Fn(&StateUpdate) -> bool) {
    world.change(Control::PlayReplay(fixtures().replay.clone()));
    world.settle();
    for _ in 0..400 {
        if until(world.shown()) {
            return;
        }
        world.run();
    }
    world.fail("the replay never got there");
}

/// Review of slice 2, round 2, F4: taking over at the finish does not finish again.
#[test]
fn review_2_f4_a_take_over_at_the_finish_does_not_finish_again() {
    let mut world = World::new("review 2, F4");
    play_until(&mut world, |shown| shown.exercise.finished_at.is_some());
    assert!(world.list_open, "the finish did not open the list");
    world.change(Control::TakeOver {
        tick: world.shown_tick(),
    });
    world.settle();
    for _ in 0..10 {
        world.run();
    }
    assert!(!world.list_open && !world.host.paused() && world.shown().replay.is_none());
}

/// Review of slice 2, round 5, F1, case A: a finish that arrived but was not yet acted on, then a rewind.
#[test]
fn review_5_f1_a_finish_read_before_a_rewind_does_not_pause_it() {
    let finish = fixtures().finish;
    let mut world = World::new("review 5, F1, A");
    play_until(&mut world, |shown| shown.tick + 10 >= finish);
    while world.shown().exercise.finished_at.is_none() {
        world.tick();
        while world.deliver() {}
    }
    let epoch = world.timeline.epoch();
    world.change(Control::PlayFrom {
        tick: finish - 40,
        epoch,
    });
    world.settle();
    world.check_settled();
    for _ in 0..10 {
        world.run();
    }
    // The first tick after a jump starts the clock; the replay has run on from there since.
    assert!(!world.list_open && !world.host.paused());
    assert!(world.shown_tick() > finish - 40 + 5 && world.shown_tick() < finish);
}

/// Review of slice 2, round 5, F1, case B: the finish and the rewind's answer arrive in one batch.
#[test]
fn review_5_f1_a_finish_and_a_rewind_in_one_batch_do_not_pause_it() {
    let finish = fixtures().finish;
    let mut world = World::new("review 5, F1, B");
    play_until(&mut world, |shown| shown.tick + 10 >= finish);
    while world.host.sim().attempt().finished_at.is_none() {
        world.tick();
    }
    let epoch = world.timeline.epoch();
    world.change(Control::PlayFrom {
        tick: finish - 40,
        epoch,
    });
    while world.serve() {}
    while world.deliver() {}
    world.frame();
    world.settle();
    world.check_settled();
    assert!(!world.list_open && !world.host.paused());
}

/// Review of slice 2, round 6, F1: a replay asked for and refused while the last updates of the replay playing are
/// on their way, the replay held at its end: those updates are shown, and their finish acted on.
#[test]
fn review_6_f1_a_refused_replay_keeps_the_last_update_and_its_finish() {
    let finish = fixtures().finish;
    let mut world = World::new("review 6, F1");
    play_until(&mut world, |shown| shown.tick + 20 >= finish);
    for _ in 0..60 {
        world.tick();
    }
    world.change(Control::PlayReplay(vec![1, 2, 3]));
    world.settle();
    world.check_settled();
    let shown = world.shown();
    let end = shown.replay.map(|replay| replay.end_tick);
    assert_eq!(
        (Some(shown.tick), world.declined),
        (end, 1),
        "not the replay's last update"
    );
    assert!(world.list_open && world.opened_by_finish == Some(world.timeline.epoch()));
}

/// Review of slice 2, round 6, F2: the live finish waits unread, the player restarts with the list closed, and the
/// game reads the old finish before the host handles the restart: a new attempt starts, with no faults, the list
/// closed and the drive running.
#[test]
fn review_6_f2_a_restart_with_an_unread_finish_starts_a_new_attempt() {
    let mut world = World::new("review 6, F2");
    play_until(&mut world, |shown| shown.tick >= PARK_FROM);
    world.change(Control::TakeOver { tick: PARK_FROM });
    world.settle();
    let mut park = Input::from_fractions(0.0, 1.0, 0.0, false);
    park.presses = Presses::PARK;
    world.send(ClientMessage::Input(sim_server::frame(PARK_FROM, &park)));
    while world.serve() {}
    for _ in 0..10 {
        if world.host.sim().attempt().finished_at.is_some() {
            break;
        }
        world.tick();
    }
    assert!(
        world.host.sim().attempt().finished_at.is_some(),
        "no live finish"
    );
    world.change(Control::Reset);
    while world.deliver() {}
    world.frame();
    world.settle();
    world.run();
    world.run();
    let attempt = &world.shown().exercise;
    assert!(
        attempt.started_at > PARK_FROM
            && attempt.faults.is_empty()
            && attempt.finished_at.is_none(),
        "no new attempt: {attempt:?}"
    );
    assert!(!world.list_open && !world.host.paused());
}

/// Review of slice 3, round 5, F2: the fault list read, then a replay asked for, and a row chosen before the replay's
/// answer was read: the row is of the drive before the replay, so it is refused, and the replay plays on as asked.
/// `row` is what the row sends, in the epoch the list was read in.
fn a_row_chosen_while_a_replay_loads_is_refused(name: &str, row: impl Fn(u64) -> Control) {
    let mut world = World::new(name);
    for _ in 0..30 {
        world.run();
    }
    world.open_list(None);
    world.settle();
    let read_in = world.list_epoch;
    world.change(Control::PlayReplay(fixtures().replay.clone()));
    world.send(ClientMessage::Control(row(read_in)));
    world.settle();
    world.check_settled();
    assert_eq!((world.stale_rows, world.declined), (1, 1));
    let shown = world.shown();
    assert!(
        shown.replay.is_some() && shown.tick == 0,
        "{:?}",
        shown.tick
    );
}

#[test]
fn review_s3_5_f2_a_row_chosen_while_a_replay_loads_is_refused() {
    a_row_chosen_while_a_replay_loads_is_refused("review of slice 3, round 5, F2", |epoch| {
        Control::PlayFrom { tick: 10, epoch }
    });
}

/// The same with the control a row of the fault list sends since T-2251: the epoch is read before the recording,
/// so a row of an older list is refused whatever its moment.
#[test]
fn review_s3_5_f2_a_row_chosen_with_its_moment_while_a_replay_loads_is_refused() {
    a_row_chosen_while_a_replay_loads_is_refused(
        "review of slice 3, round 5, F2, with the moment",
        |epoch| Control::PlayMoment {
            from: 10,
            moment: 40,
            epoch,
        },
    );
}
