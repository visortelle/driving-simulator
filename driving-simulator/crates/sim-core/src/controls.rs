//! The driver's switches and gaze: indicators (cancelled by the steering column after a turn, as in a real car),
//! hazard lights, headlights, wipers, horn, and where the driver looks, with the memory of when they last looked
//! in each direction. Part of the simulation's state, so snapshots, replays and take-overs keep all of it, and the
//! fault engine judges signals and observation from it alone.
//!
//! Ticks here are the simulation's tick after the step being run (the tick a state update shows).

use serde::{Deserialize, Serialize};

use crate::vehicle::ControlParams;
use crate::{Input, Look, Presses};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Indicator {
    Off,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lights {
    Off,
    Dipped,
    Main,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Wipers {
    Off,
    Slow,
    Fast,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Controls {
    indicator: Indicator,
    /// The tick the indicator was last set to a side: its lamps flash from there, and the fault engine measures
    /// from it how long a signal has been given.
    indicator_since: u64,
    /// Set once the wheels have turned toward the indicated side; the indicator cancels as they come back.
    cancel_armed: bool,
    hazard: bool,
    hazard_since: u64,
    lights: Lights,
    wipers: Wipers,
    horn: bool,
    look: Look,
    /// The last tick the driver looked in each direction of `Look::AWAY`.
    looked: [Option<u64>; 5],
}

/// What the game draws of the switchgear and what the fault engine reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ControlsView {
    pub indicator: Indicator,
    pub hazard: bool,
    pub lights: Lights,
    pub wipers: Wipers,
    pub horn: bool,
    pub look: Look,
    /// Whether the flashing lamps (the indicator's, or all four with the hazard lights) are lit at this tick.
    pub flash_on: bool,
}

impl Default for Controls {
    fn default() -> Controls {
        Controls {
            indicator: Indicator::Off,
            indicator_since: 0,
            cancel_armed: false,
            hazard: false,
            hazard_since: 0,
            lights: Lights::Off,
            wipers: Wipers::Off,
            horn: false,
            look: Look::Ahead,
            looked: [None; 5],
        }
    }
}

impl Controls {
    /// Applies the tick's presses and held controls; `now` is the tick being completed.
    pub fn apply(&mut self, input: &Input, now: u64) {
        let presses = input.presses;
        for (press, side) in [
            (Presses::INDICATE_LEFT, Indicator::Left),
            (Presses::INDICATE_RIGHT, Indicator::Right),
        ] {
            if presses.contains(press) {
                if self.indicator == side {
                    self.indicator = Indicator::Off;
                } else {
                    self.indicator = side;
                    self.indicator_since = now;
                }
                self.cancel_armed = false;
            }
        }
        if presses.contains(Presses::HAZARD) {
            self.hazard = !self.hazard;
            self.hazard_since = now;
            // While the hazard lights flash no direction shows: an indicator left on starts showing its side,
            // and counting toward the signal's minimum, when they go off.
            if !self.hazard && self.indicator != Indicator::Off {
                self.indicator_since = now;
            }
        }
        if presses.contains(Presses::LIGHTS) {
            self.lights = match self.lights {
                Lights::Off => Lights::Dipped,
                Lights::Dipped => Lights::Main,
                Lights::Main => Lights::Off,
            };
        }
        if presses.contains(Presses::WIPERS) {
            self.wipers = match self.wipers {
                Wipers::Off => Wipers::Slow,
                Wipers::Slow => Wipers::Fast,
                Wipers::Fast => Wipers::Off,
            };
        }
        self.horn = input.horn;
        self.look = input.look;
        if let Some(index) = input.look.away_index() {
            self.looked[index] = Some(now);
        }
    }

    /// The steering column's cancel: once the road wheels (`steering`, radians, positive right) have turned past
    /// the arm angle toward the indicated side, the indicator switches off as they come back below the release
    /// angle. A lane change, which turns the wheels less, leaves it on.
    pub fn self_cancel(&mut self, steering: f32, params: &ControlParams) {
        let toward_side = match self.indicator {
            Indicator::Off => return,
            Indicator::Left => -steering,
            Indicator::Right => steering,
        };
        let degrees = toward_side.to_degrees();
        if degrees > params.indicator_cancel_arm_deg {
            self.cancel_armed = true;
        } else if self.cancel_armed && degrees < params.indicator_cancel_release_deg {
            self.indicator = Indicator::Off;
            self.cancel_armed = false;
        }
    }

    /// Refuses switch times after `tick` (from an edited or damaged snapshot): the flashing and the fault
    /// engine subtract them from the current tick.
    pub fn check(&self, tick: u64) -> Result<(), String> {
        let times = [self.indicator_since, self.hazard_since]
            .into_iter()
            .chain(self.looked.iter().flatten().copied());
        if times.into_iter().any(|time| time > tick) {
            return Err(format!("a switch or a look is dated after tick {tick}"));
        }
        Ok(())
    }

    pub fn view(&self, now: u64, params: &ControlParams) -> ControlsView {
        let since = if self.hazard {
            self.hazard_since
        } else {
            self.indicator_since
        };
        let half_period = params.flash_half_period_ticks();
        ControlsView {
            indicator: self.indicator,
            hazard: self.hazard,
            lights: self.lights,
            wipers: self.wipers,
            horn: self.horn,
            look: self.look,
            flash_on: ((now - since) / half_period).is_multiple_of(2),
        }
    }

    /// For how many ticks up to `now` the indicator has shown `side`, or None when it does not (the hazard
    /// lights flash both sides and signal no direction).
    pub fn signalling(&self, side: Indicator, now: u64) -> Option<u64> {
        (self.indicator == side && side != Indicator::Off && !self.hazard)
            .then(|| now - self.indicator_since)
    }

    /// Whether the driver looked toward `look` at some tick from `now - window` to `now`.
    pub fn looked_within(&self, look: Look, now: u64, window: u64) -> bool {
        look.away_index()
            .and_then(|index| self.looked[index])
            .is_some_and(|tick| now - tick <= window)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params() -> ControlParams {
        ControlParams {
            indicator_flashes_per_minute: 90.0,
            indicator_cancel_arm_deg: 5.0,
            indicator_cancel_release_deg: 2.0,
        }
    }

    fn press(controls: &mut Controls, press: Presses, now: u64) {
        let input = Input {
            presses: press,
            ..Input::default()
        };
        controls.apply(&input, now);
    }

    #[test]
    fn the_stalk_toggles_and_a_turn_and_its_return_cancel_the_indicator() {
        let mut controls = Controls::default();
        press(&mut controls, Presses::INDICATE_LEFT, 10);
        assert_eq!(controls.signalling(Indicator::Left, 70), Some(60));
        // Turning right, or left by less than the arm angle (a lane change), leaves it on.
        for degrees in [10.0f32, -4.0, 0.0] {
            controls.self_cancel(degrees.to_radians(), &params());
            assert_eq!(controls.indicator, Indicator::Left);
        }
        // Left past the arm angle, still turning, then back toward straight: cancelled below the release angle.
        for degrees in [-6.0f32, -20.0, -3.0] {
            controls.self_cancel(degrees.to_radians(), &params());
            assert_eq!(controls.indicator, Indicator::Left);
        }
        controls.self_cancel((-1.5f32).to_radians(), &params());
        assert_eq!(controls.indicator, Indicator::Off);
        // The stalk: right, then right again switches it off.
        press(&mut controls, Presses::INDICATE_RIGHT, 100);
        assert_eq!(controls.signalling(Indicator::Right, 100), Some(0));
        press(&mut controls, Presses::INDICATE_RIGHT, 101);
        assert_eq!(controls.signalling(Indicator::Right, 101), None);
    }

    #[test]
    fn the_lamps_flash_at_the_set_rate_from_the_switch_on_and_hazards_signal_no_side() {
        let mut controls = Controls::default();
        press(&mut controls, Presses::INDICATE_RIGHT, 7);
        // 90 flashes a minute: 20 ticks lit, 20 dark.
        let lit: Vec<bool> = [7, 26, 27, 46, 47]
            .map(|now| controls.view(now, &params()).flash_on)
            .to_vec();
        assert_eq!(lit, vec![true, true, false, false, true]);
        press(&mut controls, Presses::HAZARD, 50);
        assert!(controls.view(50, &params()).flash_on);
        assert_eq!(controls.signalling(Indicator::Right, 60), None);
    }

    #[test]
    fn looks_are_remembered_per_direction_for_the_window() {
        let mut controls = Controls::default();
        let look = |look| Input {
            look,
            ..Input::default()
        };
        controls.apply(&look(Look::RightMirror), 100);
        controls.apply(&look(Look::Ahead), 101);
        assert!(controls.looked_within(Look::RightMirror, 280, 180));
        assert!(!controls.looked_within(Look::RightMirror, 281, 180));
        assert!(!controls.looked_within(Look::LeftMirror, 101, 180));
        assert!(!controls.looked_within(Look::Ahead, 101, 180));
        // A state at tick 99 cannot remember a look at tick 100.
        assert_eq!(
            controls.check(99),
            Err("a switch or a look is dated after tick 99".to_string())
        );
        assert_eq!(controls.check(100), Ok(()));
    }

    #[test]
    fn the_light_and_wiper_switches_step_round() {
        let mut controls = Controls::default();
        let mut seen = Vec::new();
        for now in 0..4 {
            press(&mut controls, Presses::LIGHTS.with(Presses::WIPERS), now);
            seen.push((controls.lights, controls.wipers));
        }
        assert_eq!(
            seen,
            vec![
                (Lights::Dipped, Wipers::Slow),
                (Lights::Main, Wipers::Fast),
                (Lights::Off, Wipers::Off),
                (Lights::Dipped, Wipers::Slow)
            ]
        );
    }
}
