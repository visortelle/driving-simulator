//! The host: one simulation, its pacing, its recording and its message handling, with no threads and no waiting.
//! Time comes in as an argument, so tests drive the real-time schedule with made-up times; `crate::spawn` runs a
//! host on its own thread with a real clock.

use sim_core::{Input, Presses, Recorder, Replay, Sim, TICKS_PER_SECOND};
use sim_protocol::{
    Change, ClientMessage, Control, DecodeError, PROTOCOL_VERSION, ServerMessage, Welcome,
    WorldInfo,
};
use std::time::Duration;

use crate::checkpoint::Checkpoint;
use crate::convert;

/// When ticks happen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The game: one tick per 1/60 s of wall time, each with the newest input frame received.
    RealTime,
    /// Tests and automation, as fast as possible: one tick per input frame, at once, no waiting.
    Lockstep,
}

/// A real-time host runs at most this many overdue ticks at once (100 ms); after a longer stall (a debugger, a
/// sleeping laptop) it drops the missed time instead of racing through it.
pub const MAX_CATCH_UP_TICKS: u64 = 6;

/// The most a drive's recording holds (`Replay::held_bytes`): 32 MiB. It is half the largest frame, so the file
/// of a recording within it fits one message however many of its bytes are inputs. It holds about an hour and a
/// half of the district with its traffic, and far longer without, which is more than a driving test lasts. Past
/// it the recording forgets its oldest five seconds, since what a learner watches again is what just happened.
/// Its newest key frame and the inputs after it are kept whatever they take, so a state larger than this is
/// still recorded, as that alone (`Recorder::within`).
pub const RECORDING_BYTES: usize = 32 << 20;

pub struct Host {
    sim: Sim,
    mode: Mode,
    paused: bool,
    /// The newest held controls received (no presses), used by every real-time tick until replaced. Part of a
    /// checkpoint.
    held: Input,
    /// A reset asked for by a control message, applied with the next live tick. Part of a checkpoint.
    reset_next: bool,
    /// Presses received in frames and not yet applied: the next live tick applies them, once. Part of a
    /// checkpoint.
    presses_next: Presses,
    /// Real time: the instant at which `origin_tick` was due. None until the first call to `advance_to`, and
    /// again after a resume or a replay change; a schedule that no longer fits (a stall, a checkpoint from
    /// another clock) is replaced at the next call. Part of a checkpoint.
    schedule: Option<(Duration, u64)>,
    /// Everything driven live since the start, the last restore or the last take-over, less whatever the bound
    /// made it forget: the newest `recording_bytes` of it, cut at a key frame.
    recorder: Recorder,
    /// The bound given to every recorder this host makes (`Recorder::within`).
    recording_bytes: usize,
    /// The replay being played: its inputs replace live input; it holds at its end until a take-over.
    playing: Option<Replay>,
    /// The changes of the timeline carried out on this connection (`Control::change`), on every message sent (see
    /// `ServerMessage`). Not part of a checkpoint: it counts what the connection did, not the simulation.
    epoch: u64,
}

impl Host {
    pub fn new(sim: Sim, mode: Mode) -> Host {
        Host::recording_within(sim, mode, RECORDING_BYTES)
    }

    /// `new` with another bound on the recording. Private, since every host the game or the server makes holds
    /// `RECORDING_BYTES`: only this module's tests give another, to see a recording forget within a short drive.
    fn recording_within(sim: Sim, mode: Mode, bytes: usize) -> Host {
        let recorder = Recorder::start(&sim).within(bytes);
        Host {
            sim,
            mode,
            paused: false,
            held: Input::default(),
            reset_next: false,
            presses_next: Presses::NONE,
            schedule: None,
            recorder,
            recording_bytes: bytes,
            playing: None,
            epoch: 0,
        }
    }

    pub fn sim(&self) -> &Sim {
        &self.sim
    }

    /// The epoch: how many changes of the timeline this host has carried out.
    pub fn epoch(&self) -> u64 {
        self.epoch
    }

    /// Whether the clock is stopped by `Pause`.
    pub fn paused(&self) -> bool {
        self.paused
    }

    /// Decodes one message and handles it; returns the replies.
    pub fn handle_bytes(&mut self, bytes: &[u8]) -> Vec<ServerMessage> {
        match sim_protocol::decode::<ClientMessage>(bytes) {
            Ok(message) => self.handle(message),
            Err(error @ DecodeError::Version { .. }) => vec![ServerMessage::Refused {
                reason: error.to_string(),
                epoch: self.epoch,
            }],
            Err(error) => vec![self.error(error.to_string())],
        }
    }

    pub fn handle(&mut self, message: ClientMessage) -> Vec<ServerMessage> {
        match message {
            ClientMessage::Hello {
                protocol_version, ..
            } if protocol_version != PROTOCOL_VERSION => {
                vec![ServerMessage::Refused {
                    reason: format!(
                        "client speaks protocol {protocol_version}, server speaks {PROTOCOL_VERSION}"
                    ),
                    epoch: self.epoch,
                }]
            }
            ClientMessage::Hello { .. } => vec![ServerMessage::Welcome(Welcome {
                protocol_version: PROTOCOL_VERSION,
                build_id: sim_core::SIM_BUILD_ID.to_string(),
                ticks_per_second: TICKS_PER_SECOND,
                tick: self.sim.tick(),
                vehicle: convert::vehicle_info(&self.sim.config().vehicle),
                exercise: convert::exercise_info(&self.sim.config().exercise),
                rules: self.sim.config().rules.id(),
                world: self.sim.config().world.as_ref().map(|world| WorldInfo {
                    network: world.network.clone(),
                    fingerprint: world.fingerprint,
                    profile: world.profile.id(),
                }),
                vehicle_kinds: convert::vehicle_kinds(self.sim.config()),
                epoch: self.epoch,
            })],
            ClientMessage::Input(frame) => match self.mode {
                Mode::RealTime => {
                    self.held = self.accept_presses(convert::input(&frame));
                    Vec::new()
                }
                Mode::Lockstep if frame.tick == self.sim.tick() => {
                    let held = self.accept_presses(convert::input(&frame));
                    match self.step(held) {
                        Some(update) => vec![update],
                        None => vec![self.error("the replay has ended: take over to drive on")],
                    }
                }
                Mode::Lockstep => {
                    let tick = self.sim.tick();
                    vec![self.error(format!(
                        "input for tick {} refused: the next tick is {tick}",
                        frame.tick
                    ))]
                }
            },
            ClientMessage::Control(control) => self.control(control),
        }
    }

    fn control(&mut self, control: Control) -> Vec<ServerMessage> {
        match control {
            Control::Pause => self.paused = true,
            Control::Resume => {
                self.paused = false;
                self.schedule = None;
            }
            // Replayed ticks use the recorded input, so a reset cannot apply while a replay plays.
            Control::Reset if self.playing.is_some() => {
                return self.declined(
                    Change::Reset,
                    "a replay is playing: take over before resetting",
                );
            }
            // A new attempt: a change of the timeline from now, answered at once, though the reset itself waits
            // for the next live tick (a checkpoint taken meanwhile carries it), whose input records it.
            Control::Reset => {
                self.reset_next = true;
                return self.changed();
            }
            Control::Snapshot => {
                let checkpoint = Checkpoint {
                    simulation: self.sim.snapshot(),
                    held: self.held,
                    reset_next: self.reset_next,
                    presses_next: self.presses_next,
                    schedule: self.schedule,
                };
                return vec![ServerMessage::Snapshot {
                    tick: self.sim.tick(),
                    state_hash: self.sim.state_hash(),
                    bytes: checkpoint.to_bytes(),
                    epoch: self.epoch,
                }];
            }
            Control::Restore(bytes) => {
                let restored = Checkpoint::from_bytes(&bytes).and_then(|checkpoint| {
                    let sim =
                        Sim::from_snapshot_on(&checkpoint.simulation, self.sim.road().cloned())
                            .map_err(|e| e.to_string())?;
                    self.same_setup(&sim)?;
                    Ok((sim, checkpoint))
                });
                return match restored {
                    Ok((sim, checkpoint)) => {
                        self.sim = sim;
                        self.held = checkpoint.held;
                        self.reset_next = checkpoint.reset_next;
                        self.presses_next = checkpoint.presses_next;
                        self.recorder = Recorder::start(&self.sim).within(self.recording_bytes);
                        let replies = self.restart(None);
                        // On the same clock the next ticks fall due when they would have; a schedule from
                        // another clock does not fit and starts afresh at the next call (`fitting_schedule`).
                        self.schedule = checkpoint.schedule;
                        replies
                    }
                    Err(e) => self.declined(Change::Restore, format!("restore refused: {e}")),
                };
            }
            Control::GetReplay => {
                return vec![ServerMessage::Replay {
                    bytes: self.source().to_bytes(),
                    epoch: self.epoch,
                }];
            }
            Control::PlayReplay(bytes) => {
                let started = Replay::from_bytes_on(&bytes, self.sim.road().cloned())
                    .and_then(|replay| Ok((replay.state_at(replay.start_tick())?, replay)))
                    .map_err(|e| e.to_string())
                    .and_then(|(sim, replay)| self.same_setup(&sim).map(|()| (sim, replay)));
                return match started {
                    Ok((sim, replay)) => {
                        self.sim = sim;
                        // The replay's ticks bring their own input: a reset or presses meant for the live drive
                        // are dropped.
                        self.reset_next = false;
                        self.presses_next = Presses::NONE;
                        self.restart(Some(replay))
                    }
                    Err(e) => self.declined(Change::PlayReplay, format!("replay refused: {e}")),
                };
            }
            // A tick read in another epoch is of another recording, or of the drive before a change: not this one
            // (review of slice 3, round 5, F2). Checked before anything else of either control, so a row of an
            // older list is answered for its epoch and not for its moment.
            Control::PlayFrom { epoch, .. } | Control::PlayMoment { epoch, .. }
                if epoch != self.epoch =>
            {
                return self.declined(
                    Change::PlayFrom,
                    format!(
                        "that moment was read from the drive shown in epoch {epoch}, and the drive shown changed \
                         since (epoch {}): choose it again",
                        self.epoch
                    ),
                );
            }
            Control::PlayFrom { tick, .. } => return self.play_from(tick),
            // The client names the moment it wants to watch, so only the server needs to know where its
            // recording starts: a moment still held plays from the first tick held when the lead before it is
            // not, and a moment that is gone is refused in words a learner can use (T-2251).
            Control::PlayMoment { from, moment, .. } => {
                let start = self.source().start_tick();
                if moment < start {
                    return self.declined(
                        Change::PlayFrom,
                        "that moment is no longer recorded: the recording starts after it",
                    );
                }
                return self.play_from(from.max(start));
            }
            Control::TakeOver { tick } => {
                let source = self.source();
                let taken = source
                    .state_at(tick)
                    .map(|sim| (sim, source.truncated(tick)));
                return match taken {
                    Ok((sim, history)) => {
                        // The recording keeps the history up to the take-over and goes on with live driving;
                        // the state now comes from the recording, so a reset or presses asked for before are
                        // dropped.
                        self.recorder = Recorder::resume(history).within(self.recording_bytes);
                        self.sim = sim;
                        self.reset_next = false;
                        self.presses_next = Presses::NONE;
                        self.restart(None)
                    }
                    Err(e) => self.declined(Change::TakeOver, format!("take-over refused: {e}")),
                };
            }
        }
        Vec::new()
    }

    /// What a moment is played from, taken over or read out of: the replay playing, or else the drive recorded so
    /// far.
    fn source(&self) -> &Replay {
        self.playing.as_ref().unwrap_or(self.recorder.replay())
    }

    /// Plays the source from `tick`: the nearest key frame at or before it restored and the recorded inputs re-run
    /// up to it. A tick outside the source is refused with the range it covers.
    fn play_from(&mut self, tick: u64) -> Vec<ServerMessage> {
        let source = self.source().clone();
        match source.state_at(tick) {
            Ok(sim) => {
                // The recording's ticks bring their own input, as for a replay file.
                self.sim = sim;
                self.reset_next = false;
                self.presses_next = Presses::NONE;
                self.restart(Some(source))
            }
            Err(e) => self.declined(Change::PlayFrom, format!("replay refused: {e}")),
        }
    }

    /// The answer to a change of the timeline the host does not carry out: it names the change, and the epoch
    /// stays as it was.
    fn declined(&self, change: Change, reason: impl Into<String>) -> Vec<ServerMessage> {
        vec![ServerMessage::Declined {
            change,
            reason: reason.into(),
            epoch: self.epoch,
        }]
    }

    fn error(&self, message: impl Into<String>) -> ServerMessage {
        ServerMessage::Error {
            message: message.into(),
            epoch: self.epoch,
        }
    }

    /// The client builds once from the welcome. Match the complete drawing, including
    /// the ordered mirror records, and refuse a different class even for identical
    /// drawings. The name, power and grip can come from the recording.
    fn same_setup(&self, other: &Sim) -> Result<(), String> {
        let (ours, theirs) = (self.sim.config(), other.config());
        let described = |sim: &Sim| sim_protocol::VehicleInfo {
            name: String::new(),
            ..convert::vehicle_info(&sim.config().vehicle)
        };
        let current = described(&self.sim);
        let mut saved = described(other);
        let class = saved.class != current.class;
        let mirrors = saved.cab.mirrors != current.cab.mirrors;
        saved.class = current.class;
        if saved != current {
            let mut reason = "its car has other dimensions than the car being drawn".to_string();
            if mirrors {
                reason.push_str(" and different mirrors");
            }
            if class {
                reason.push_str(" and a different class");
            }
            return Err(reason);
        }
        if class {
            return Err("its vehicle has a different class".to_string());
        }
        if theirs.exercise != ours.exercise {
            return Err(format!(
                "it is a drive of the exercise \"{}\" as its file was then, and this is \"{}\": choose that \
                 exercise first",
                theirs.exercise.key, ours.exercise.key
            ));
        }
        if theirs.rules != ours.rules {
            let same_name = theirs.rules.id() == ours.rules.id();
            return Err(format!(
                "it was judged with the rules preset {}{}, this game judges with {}",
                theirs.rules.id(),
                if same_name {
                    " holding other values"
                } else {
                    ""
                },
                ours.rules.id()
            ));
        }
        // The streets: the same road network under the same country's rules profile, or none on both sides
        // (review of slice 3, round 1, F2).
        if theirs.world != ours.world {
            let named = |world: Option<&sim_core::WorldConfig>| match world {
                Some(world) => format!(
                    "on the road network {} under the rules profile {}",
                    world.network,
                    world.profile.id()
                ),
                None => "on no road network".to_string(),
            };
            let (theirs, ours) = (theirs.world.as_ref(), ours.world.as_ref());
            let same_names = named(theirs) == named(ours);
            return Err(format!(
                "it was driven {}{}, this game drives {}",
                named(theirs),
                if same_names {
                    " holding other values"
                } else {
                    ""
                },
                named(ours)
            ));
        }
        Ok(())
    }

    /// After the simulation was replaced: start the real-time schedule afresh, set what plays, and answer.
    fn restart(&mut self, playing: Option<Replay>) -> Vec<ServerMessage> {
        self.playing = playing;
        self.schedule = None;
        self.changed()
    }

    /// A change of the timeline carried out: a new epoch, and the answer, the state now. A jump in time is no
    /// tick, so the answer carries no events: those of the tick that led to the state happened before, and a
    /// client must not react to them again (a finish reopening its fault list).
    fn changed(&mut self) -> Vec<ServerMessage> {
        self.epoch += 1;
        let mut update = self.update();
        update.events.clear();
        vec![ServerMessage::State(update)]
    }

    /// The state for drawing, in the current epoch.
    fn update(&self) -> sim_protocol::StateUpdate {
        sim_protocol::StateUpdate {
            epoch: self.epoch,
            ..convert::state_update(&self.sim, self.playing.as_ref())
        }
    }

    /// Whether the clock drives ticks now: in real time, not paused, and not held at the end of a replay.
    fn ticks_on_the_clock(&self) -> bool {
        let replay_ended = self
            .playing
            .as_ref()
            .is_some_and(|replay| replay.input_at(self.sim.tick()).is_none());
        self.mode == Mode::RealTime && !self.paused && !replay_ended
    }

    /// The schedule, if it fits the simulation at `now`: started, not in the future, at or before the simulation's
    /// tick, and due at `now` for between the simulation's tick and `MAX_CATCH_UP_TICKS` more. A schedule that
    /// does not fit (none yet, a stall, a checkpoint from another clock) is replaced by one starting at `now`.
    fn fitting_schedule(&self, now: Duration) -> Option<(Duration, u64)> {
        let (origin, origin_tick) = self.schedule?;
        let tick = self.sim.tick();
        if now < origin || origin_tick > tick {
            return None;
        }
        let due = origin_tick + ticks_in(now - origin);
        (tick..=tick + MAX_CATCH_UP_TICKS)
            .contains(&due)
            .then_some((origin, origin_tick))
    }

    /// Real time: runs every tick due at `now` and returns their state updates. Does nothing in lockstep, while
    /// paused or at the end of a replay.
    pub fn advance_to(&mut self, now: Duration) -> Vec<ServerMessage> {
        if !self.ticks_on_the_clock() {
            return Vec::new();
        }
        let tick = self.sim.tick();
        let Some((origin, origin_tick)) = self.fitting_schedule(now) else {
            self.schedule = Some((now, tick));
            return Vec::new();
        };
        let due = origin_tick + ticks_in(now - origin);
        (tick..due).map_while(|_| self.step(self.held)).collect()
    }

    /// Real time: how long after `now` the next tick is due. None in lockstep, while paused or at the end of a
    /// replay: then only a message can make something happen.
    pub fn next_tick_in(&self, now: Duration) -> Option<Duration> {
        if !self.ticks_on_the_clock() {
            return None;
        }
        // Without a fitting schedule, `advance_to` must run at once to start one.
        let Some((origin, origin_tick)) = self.fitting_schedule(now) else {
            return Some(Duration::ZERO);
        };
        let ticks_after_origin = (self.sim.tick() + 1 - origin_tick) as u128;
        // The tick is due once `ticks_in(elapsed)` reaches it: at the ceiling of its exact time in nanoseconds.
        let per_second = TICKS_PER_SECOND as u128;
        let due_nanos = (ticks_after_origin * 1_000_000_000).div_ceil(per_second);
        Some((origin + Duration::from_nanos(due_nanos as u64)).saturating_sub(now))
    }

    /// Adds a frame's presses to those waiting for the next live tick and returns its held controls.
    fn accept_presses(&mut self, input: Input) -> Input {
        self.presses_next = self.presses_next.with(input.presses);
        Input {
            presses: Presses::NONE,
            ..input
        }
    }

    /// Runs one tick: with the replay's input while one plays (None once it has ended), otherwise with `live`,
    /// any pending reset and the waiting presses, recorded as applied, so the replay holds them in its inputs.
    fn step(&mut self, live: Input) -> Option<ServerMessage> {
        if let Some(replay) = &self.playing {
            let input = replay.input_at(self.sim.tick())?;
            self.sim.step(input);
        } else {
            let reset = std::mem::take(&mut self.reset_next);
            let presses = std::mem::take(&mut self.presses_next);
            let input = Input {
                reset: live.reset || reset,
                presses: live.presses.with(presses),
                ..live
            };
            self.sim.step(input);
            self.recorder.record(input, &self.sim);
        }
        Some(ServerMessage::State(self.update()))
    }
}

/// Whole ticks in a span of time, computed from the span (never by adding up step lengths, so nothing drifts).
fn ticks_in(span: Duration) -> u64 {
    (span.as_nanos() * TICKS_PER_SECOND as u128 / 1_000_000_000) as u64
}

#[cfg(test)]
#[path = "host_tests.rs"]
mod tests;
