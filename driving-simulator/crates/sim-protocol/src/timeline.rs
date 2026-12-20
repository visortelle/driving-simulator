//! The client's side of the timeline rule (see `ServerMessage`): which state to show and which events to act on,
//! from the server's messages and the changes of the timeline the client asked for. Plain logic with no I/O: the
//! game's bridge tells it every control it sends and every state or refusal it receives, and reads from it what to
//! show and what to act on.
//!
//! What is shown is always the newest state of the current epoch: until a change's answer comes, the state is
//! what it is, and the answer replaces it. Acting on events is different: until a change the client asked for is
//! answered, it cannot know whether the events arriving meanwhile still count. A change carried out replaces them
//! (once its answer comes they are of an older epoch), a refused one does not. So events wait while a change
//! waits; then those the change replaced are dropped, or, on a refusal, all are released, in order, as if the
//! change had never been asked for. The server answers every change at once, so events never wait long, and
//! nothing waits for what cannot come. A client normally has one change waiting; two asked for before the first
//! answer (two keys in one frame) are settled one after the other, in the order the server answers them, which is
//! the order they were sent.

use std::collections::VecDeque;

use crate::{Change, Control, Event, StateUpdate};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Timeline {
    /// The epoch of what is shown.
    epoch: u64,
    /// Changes asked for and not yet answered, oldest first.
    asked: VecDeque<Change>,
    /// The newest state of the current epoch.
    shown: Option<StateUpdate>,
    /// Events of the current epoch not yet taken.
    events: Vec<Event>,
}

impl Timeline {
    /// A session that starts in `epoch` (the welcome's).
    pub fn starting_at(epoch: u64) -> Timeline {
        Timeline {
            epoch,
            ..Timeline::default()
        }
    }

    /// The client sends `control`.
    pub fn sent(&mut self, control: &Control) {
        self.asked.extend(control.change());
    }

    /// A state update arrived; returns true when what is shown changed.
    pub fn received(&mut self, update: StateUpdate) -> bool {
        if update.epoch < self.epoch {
            return false;
        }
        if update.epoch > self.epoch {
            // The first update of a new epoch: the oldest changes asked for were carried out, and the events of
            // what came before it are replaced.
            for _ in self.epoch..update.epoch {
                self.asked.pop_front();
            }
            self.epoch = update.epoch;
            self.events.clear();
        }
        self.events.extend_from_slice(&update.events);
        self.shown = Some(update);
        true
    }

    /// The server refused `change` in `epoch`: nothing is replaced. A refusal of anything else than the oldest
    /// change waiting, or of another epoch, answers nothing this client asked and is ignored.
    pub fn declined(&mut self, change: Change, epoch: u64) {
        if epoch == self.epoch && self.asked.front() == Some(&change) {
            self.asked.pop_front();
        }
    }

    /// The newest state to show.
    pub fn shown(&self) -> Option<&StateUpdate> {
        self.shown.as_ref()
    }

    /// The epoch of what is shown.
    pub fn epoch(&self) -> u64 {
        self.epoch
    }

    /// Whether a change asked for is still waiting for its answer.
    pub fn waiting(&self) -> bool {
        !self.asked.is_empty()
    }

    /// The events to act on since the last call, in order: those of the current epoch, and none while a change is
    /// waiting for its answer, since it may replace them.
    pub fn take_events(&mut self) -> Vec<Event> {
        if self.asked.is_empty() {
            std::mem::take(&mut self.events)
        } else {
            Vec::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        ControlsState, DrivetrainState, EngineLamps, EnginePhase, ExerciseState, Indicator, Lights,
        Look, Selector, StarterRefusal, WheelState, Wipers,
    };

    fn update(tick: u64, epoch: u64, events: &[Event]) -> StateUpdate {
        StateUpdate {
            tick,
            position: [0.0; 3],
            rotation: [0.0, 0.0, 0.0, 1.0],
            speed_kmh: 0.0,
            selector: Selector::Park,
            drivetrain: DrivetrainState {
                ignition: false,
                engine: EnginePhase::Stopped,
                lamps: EngineLamps {
                    battery: false,
                    oil: false,
                    engine: false,
                    wait: false,
                },
            },
            controls: ControlsState {
                indicator: Indicator::Off,
                hazard: false,
                flash_on: false,
                lights: Lights::Off,
                wipers: Wipers::Off,
                horn: false,
                look: Look::Ahead,
                brake_lamps: false,
                handbrake: false,
            },
            wheels: vec![
                WheelState {
                    center: [0.0; 3],
                    steer: 0.0,
                    spin: 0.0,
                    in_contact: true,
                };
                4
            ],
            events: events.to_vec(),
            replay: None,
            exercise: ExerciseState {
                started_at: 0,
                faults: Vec::new(),
                finished_at: None,
                stop_signal_at: None,
            },
            speed_limit_kmh: 30.0,
            lights: Vec::new(),
            route: None,
            vehicles_near: Vec::new(),
            epoch,
        }
    }

    fn shown_tick(timeline: &Timeline) -> Option<u64> {
        timeline.shown().map(|update| update.tick)
    }

    #[test]
    fn a_skipped_start_keeps_only_the_current_drives_events() {
        let mut t = Timeline::default();
        t.sent(&Control::PlayReplay(vec![1]));
        let refused = Event::StarterRefused(StarterRefusal::IgnitionOff);
        t.received(update(1, 0, std::slice::from_ref(&refused)));
        let mut turning = update(2, 0, &[]);
        turning.drivetrain = DrivetrainState {
            ignition: true,
            engine: EnginePhase::Turning,
            lamps: EngineLamps {
                battery: true,
                oil: true,
                engine: true,
                wait: false,
            },
        };
        t.received(turning);
        let mut fired = update(49, 0, &[Event::EngineStarted]);
        fired.drivetrain.ignition = true;
        fired.drivetrain.engine = EnginePhase::Running;
        t.received(fired.clone());
        let mut latest = update(50, 0, &[]);
        latest.drivetrain = fired.drivetrain;
        t.received(latest.clone());
        assert_eq!(t.shown(), Some(&latest));
        assert!(t.take_events().is_empty());
        t.declined(Change::PlayReplay, 0);
        assert_eq!(t.take_events(), [refused, Event::EngineStarted]);

        t.sent(&Control::TakeOver { tick: 0 });
        t.received(update(
            51,
            0,
            &[Event::StarterRefused(StarterRefusal::Running)],
        ));
        let fresh = update(0, 1, &[]);
        t.received(fresh.clone());
        assert!(!t.received(fired));
        assert_eq!(t.shown(), Some(&fresh));
        assert!(!t.waiting() && t.take_events().is_empty());
    }

    #[test]
    fn a_change_carried_out_drops_the_events_it_replaced() {
        let mut t = Timeline::default();
        t.received(update(1, 0, &[Event::Finished]));
        // The finish was read but not yet acted on when the restart went out; another update is on its way.
        t.sent(&Control::Reset);
        t.received(update(2, 0, &[Event::Fault("cone_touched".into())]));
        assert_eq!((shown_tick(&t), t.take_events()), (Some(2), vec![]));
        t.received(update(2, 1, &[]));
        assert_eq!((shown_tick(&t), t.take_events()), (Some(2), vec![]));
        assert!(!t.waiting());
        // Nothing of the older epoch is shown any more.
        assert!(!t.received(update(3, 0, &[Event::Finished])));
        assert_eq!((t.epoch(), t.take_events()), (1, vec![]));
    }

    #[test]
    fn a_refused_change_releases_every_event_that_waited_in_order() {
        let mut t = Timeline::default();
        t.received(update(1, 0, &[]));
        t.sent(&Control::PlayReplay(vec![1]));
        t.received(update(2, 0, &[Event::Fault("cone_touched".into())]));
        t.received(update(3, 0, &[Event::Finished]));
        assert_eq!((shown_tick(&t), t.take_events()), (Some(3), vec![]));
        t.declined(Change::PlayReplay, 0);
        assert_eq!(
            t.take_events(),
            vec![Event::Fault("cone_touched".into()), Event::Finished]
        );
    }

    #[test]
    fn two_changes_asked_at_once_are_settled_in_order() {
        let mut t = Timeline::default();
        t.received(update(1, 0, &[Event::Finished]));
        t.sent(&Control::Reset);
        t.sent(&Control::TakeOver { tick: 1 });
        // The restart is carried out: the finish goes, but the take-over still waits.
        t.received(update(1, 1, &[]));
        t.received(update(2, 1, &[Event::Reset]));
        assert_eq!(
            (t.epoch(), shown_tick(&t), t.take_events()),
            (1, Some(2), vec![])
        );
        // The take-over is refused: what the restart led to is acted on.
        t.declined(Change::TakeOver, 1);
        assert_eq!(t.take_events(), vec![Event::Reset]);
    }

    #[test]
    fn a_refusal_that_answers_nothing_asked_is_ignored() {
        let mut t = Timeline::default();
        t.sent(&Control::PlayFrom { tick: 0, epoch: 0 });
        t.received(update(1, 0, &[Event::Finished]));
        t.declined(Change::Reset, 0);
        t.declined(Change::PlayFrom, 1);
        assert!(t.waiting());
        t.declined(Change::PlayFrom, 0);
        assert_eq!(t.take_events(), vec![Event::Finished]);
    }
}
