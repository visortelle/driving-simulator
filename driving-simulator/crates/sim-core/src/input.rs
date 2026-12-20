//! The driver's input for one tick. Analog controls are integers, so an input is exact in replays and on the
//! wire and can never be NaN; the simulation converts them to fractions when it applies them. Held controls
//! (pedals, steering, handbrake, horn, starter, the lever's level, the tipping body's two controls, where the driver
//! looks) hold for as long as the player holds them; presses (indicator stalk, hazard switch, light and wiper
//! switches, the selector, the gear, range and split switches, the ignition, a unit's own controls) act once, on the
//! tick they are in. Every control of SPEC-sim-vehicles is here, so the formats that hold an input change once for
//! them; each control's default is its rest, and an input with every new control at rest is the input of before.

use serde::{Deserialize, Serialize};

/// What the driver does during one tick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Input {
    /// Accelerator: 0 released, `PEDAL_FULL` fully pressed.
    pub throttle: u16,
    /// Brake: 0 released, `PEDAL_FULL` fully pressed.
    pub brake: u16,
    /// Clutch pedal: 0 released, `PEDAL_FULL` fully pressed.
    pub clutch: u16,
    /// Steering: `-STEER_FULL` full left, `STEER_FULL` full right (`i16::MIN` counts as full left).
    pub steer: i16,
    /// The steering comes from a wheel: the road wheels are to follow its angle, without the keyboard's limit by
    /// speed. Off for a keyboard and a gamepad.
    pub steer_from_wheel: bool,
    pub handbrake: bool,
    pub horn: bool,
    /// The starter, held to turn the engine.
    pub starter: bool,
    /// Where a shifter's lever is, held as long as it is there; `Lever::None` without one.
    pub lever: Lever,
    /// The tipping body's two held controls: raise it, lower it.
    pub tipping_up: bool,
    pub tipping_down: bool,
    /// Where the driver looks during this tick.
    pub look: Look,
    /// Switches pressed during this tick, each acting once.
    pub presses: Presses,
    /// Puts the car back at its start position at the beginning of this tick: a new attempt at the exercise.
    pub reset: bool,
}

pub const PEDAL_FULL: u16 = u16::MAX;
pub const STEER_FULL: i16 = i16::MAX;

/// Where the driver looks: ahead, in one of the three mirrors, or over a shoulder.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Look {
    #[default]
    Ahead,
    LeftShoulder,
    LeftMirror,
    CentreMirror,
    RightMirror,
    RightShoulder,
}

impl Look {
    /// Every look but ahead, in a fixed order (left to right): the order of the look memory.
    pub const AWAY: [Look; 5] = [
        Look::LeftShoulder,
        Look::LeftMirror,
        Look::CentreMirror,
        Look::RightMirror,
        Look::RightShoulder,
    ];

    /// Index into `AWAY`, or None for ahead.
    pub fn away_index(self) -> Option<usize> {
        Look::AWAY.iter().position(|look| *look == self)
    }
}

/// Where a shifter's lever is (SPEC-sim-vehicles, the table of controls): no lever (a keyboard, a gamepad, or no
/// shifter), neutral, a slot 1 to 8, or R. Scenario files write "none", "neutral", "1" to "8" and "reverse".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lever {
    #[default]
    None,
    Neutral,
    #[serde(rename = "1")]
    Slot1,
    #[serde(rename = "2")]
    Slot2,
    #[serde(rename = "3")]
    Slot3,
    #[serde(rename = "4")]
    Slot4,
    #[serde(rename = "5")]
    Slot5,
    #[serde(rename = "6")]
    Slot6,
    #[serde(rename = "7")]
    Slot7,
    #[serde(rename = "8")]
    Slot8,
    Reverse,
}

/// Switches pressed during one tick, as bits. A press keeps its bit for good: a replay names its presses by them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Presses(pub u32);

impl Presses {
    pub const NONE: Presses = Presses(0);
    /// The indicator stalk to the left: indicates left, or switches a left indicator off.
    pub const INDICATE_LEFT: Presses = Presses(1 << 0);
    pub const INDICATE_RIGHT: Presses = Presses(1 << 1);
    /// The hazard switch: on or off.
    pub const HAZARD: Presses = Presses(1 << 2);
    /// The light switch, one step: off, dipped beam, main beam, off.
    pub const LIGHTS: Presses = Presses(1 << 3);
    /// The wiper switch, one step: off, slow, fast, off.
    pub const WIPERS: Presses = Presses(1 << 4);
    /// The selector to P, R, N or D.
    pub const PARK: Presses = Presses(1 << 5);
    pub const REVERSE: Presses = Presses(1 << 6);
    pub const NEUTRAL: Presses = Presses(1 << 7);
    pub const DRIVE: Presses = Presses(1 << 8);
    /// The lever one slot up (manual), or one gear up (sequential, automated in its manual mode); and down.
    pub const GEAR_UP: Presses = Presses(1 << 9);
    pub const GEAR_DOWN: Presses = Presses(1 << 10);
    /// The range switch on the lever: switches the range chosen ahead, low or high.
    pub const RANGE: Presses = Presses(1 << 11);
    /// The splitter's switch: switches the half chosen ahead, low or high.
    pub const SPLIT: Presses = Presses(1 << 12);
    /// The ignition: on or off.
    pub const IGNITION: Presses = Presses(1 << 13);
    /// A unit's coupling: couples or uncouples. A unit's own press acts on every unit of the combination that
    /// declares its kind.
    pub const COUPLING: Presses = Presses(1 << 14);
    /// A unit's supports (its legs or its jockey wheel): lowers or raises them.
    pub const SUPPORTS: Presses = Presses(1 << 15);
    /// A unit's liftable axles: lifts or lowers them.
    pub const LIFT_AXLE: Presses = Presses(1 << 16);

    /// Every press with its name, as scenario files and the game write them, in the order of their bits.
    pub const NAMED: [(&'static str, Presses); 17] = [
        ("indicate_left", Presses::INDICATE_LEFT),
        ("indicate_right", Presses::INDICATE_RIGHT),
        ("hazard", Presses::HAZARD),
        ("lights", Presses::LIGHTS),
        ("wipers", Presses::WIPERS),
        ("park", Presses::PARK),
        ("reverse", Presses::REVERSE),
        ("neutral", Presses::NEUTRAL),
        ("drive", Presses::DRIVE),
        ("gear_up", Presses::GEAR_UP),
        ("gear_down", Presses::GEAR_DOWN),
        ("range", Presses::RANGE),
        ("split", Presses::SPLIT),
        ("ignition", Presses::IGNITION),
        ("coupling", Presses::COUPLING),
        ("supports", Presses::SUPPORTS),
        ("lift_axle", Presses::LIFT_AXLE),
    ];

    pub fn from_name(name: &str) -> Option<Presses> {
        Presses::NAMED
            .iter()
            .find(|(known, _)| *known == name)
            .map(|(_, press)| *press)
    }

    pub fn contains(self, press: Presses) -> bool {
        press.0 != 0 && self.0 & press.0 == press.0
    }

    pub fn with(self, press: Presses) -> Presses {
        Presses(self.0 | press.0)
    }
}

impl Input {
    /// Builds an input from fractions (pedals 0 to 1, steering -1 to 1); values outside the range are clamped.
    pub fn from_fractions(throttle: f32, brake: f32, steer: f32, handbrake: bool) -> Input {
        Input {
            throttle: pedal_from_fraction(throttle),
            brake: pedal_from_fraction(brake),
            steer: steer_from_fraction(steer),
            handbrake,
            ..Input::default()
        }
    }

    pub fn throttle_fraction(&self) -> f32 {
        self.throttle as f32 / PEDAL_FULL as f32
    }

    pub fn brake_fraction(&self) -> f32 {
        self.brake as f32 / PEDAL_FULL as f32
    }

    pub fn clutch_fraction(&self) -> f32 {
        self.clutch as f32 / PEDAL_FULL as f32
    }

    /// Positive to the right.
    pub fn steer_fraction(&self) -> f32 {
        (self.steer as f32 / STEER_FULL as f32).clamp(-1.0, 1.0)
    }
}

/// A pedal's position from a fraction, 0 released to 1 pressed; a value outside is clamped and NaN reads as 0.
pub fn pedal_from_fraction(x: f32) -> u16 {
    // `as` saturates and maps NaN to 0.
    (x.clamp(0.0, 1.0) * PEDAL_FULL as f32 + 0.5) as u16
}

fn steer_from_fraction(x: f32) -> i16 {
    let scaled = x.clamp(-1.0, 1.0) * STEER_FULL as f32;
    (if scaled >= 0.0 {
        scaled + 0.5
    } else {
        scaled - 0.5
    }) as i16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fractions_round_trip_at_the_ends_and_in_the_middle() {
        let full = Input::from_fractions(1.0, 1.0, 1.0, false);
        assert_eq!(
            (full.throttle, full.brake, full.steer),
            (PEDAL_FULL, PEDAL_FULL, STEER_FULL)
        );
        let left = Input::from_fractions(0.0, 0.0, -1.0, false);
        assert_eq!(left.steer, -STEER_FULL);
        assert_eq!(left.steer_fraction(), -1.0);
        let half = Input::from_fractions(0.5, 0.25, -0.5, false);
        assert!((half.throttle_fraction() - 0.5).abs() < 1e-4);
        assert!((half.brake_fraction() - 0.25).abs() < 1e-4);
        assert!((half.steer_fraction() + 0.5).abs() < 1e-4);
        for travel in [0.0, 0.75, 1.0] {
            let clutch = pedal_from_fraction(travel);
            let found = Input { clutch, ..half }.clutch_fraction();
            assert!((found - travel).abs() < 1e-4, "{found}, not {travel}");
        }
    }

    #[test]
    fn out_of_range_and_nan_are_clamped() {
        let input = Input::from_fractions(f32::NAN, 7.0, -3.0, false);
        assert_eq!(
            (input.throttle, input.brake, input.steer),
            (0, PEDAL_FULL, -STEER_FULL)
        );
        let min = Input {
            steer: i16::MIN,
            ..Input::default()
        };
        assert_eq!(min.steer_fraction(), -1.0);
    }

    /// Every press's name in the order of its bit: the name at index `i` is the press of bit `i`, for good. A replay
    /// names its presses by these bits, so no line here ever changes or goes; a new press is added at the end, with
    /// the next bit.
    const BY_BIT: [&str; 17] = [
        "indicate_left",
        "indicate_right",
        "hazard",
        "lights",
        "wipers",
        "park",
        "reverse",
        "neutral",
        "drive",
        "gear_up",
        "gear_down",
        "range",
        "split",
        "ignition",
        "coupling",
        "supports",
        "lift_axle",
    ];

    #[test]
    fn every_press_has_its_own_bit_and_name_for_good() {
        let names: Vec<&str> = Presses::NAMED.iter().map(|(name, _)| *name).collect();
        assert_eq!(
            names, BY_BIT,
            "a press was renamed, moved or removed, or a new one is not at the end"
        );
        for (bit, (name, press)) in Presses::NAMED.iter().enumerate() {
            assert_eq!(u64::from(press.0), 1u64 << bit, "{name} is not bit {bit}");
            assert_eq!(
                Presses::from_name(name),
                Some(*press),
                "{name} does not give its own press"
            );
        }
        assert_eq!(Presses::from_name("fly"), None);
        assert_eq!(Presses::from_name(""), None);
        assert!(!Presses::NONE.contains(Presses::NONE));
    }

    /// An input's size in postcard, as replays and checkpoints hold it: today's controls at rest throughout, the
    /// new ones at rest, at each step of their encoding, and all at their widest.
    #[test]
    fn an_input_takes_14_bytes_at_rest_and_18_with_only_the_new_controls_at_their_widest() {
        let rest = Input::default();
        // The eight presses after the selector's, bits 9 to 16.
        let new_presses = Presses::NAMED[9..]
            .iter()
            .fold(Presses::NONE, |all, (_, press)| all.with(*press));
        let widest = Input {
            clutch: PEDAL_FULL,
            steer_from_wheel: true,
            starter: true,
            lever: Lever::Reverse,
            tipping_up: true,
            tipping_down: true,
            presses: new_presses,
            ..rest
        };
        let clutch = |clutch| Input { clutch, ..rest };
        let pressed = |presses| Input { presses, ..rest };
        let cases = [
            ("every control at rest", rest, 14),
            ("the clutch at 127", clutch(127), 14),
            ("the clutch at 128", clutch(128), 15),
            ("the clutch at 16383", clutch(16_383), 15),
            ("the clutch at 16384", clutch(16_384), 16),
            ("the ignition (bit 13)", pressed(Presses::IGNITION), 15),
            ("the coupling (bit 14)", pressed(Presses::COUPLING), 16),
            ("only the new controls at their widest", widest, 18),
        ];
        for (what, input, bytes) in cases {
            let size = postcard::to_stdvec(&input).unwrap().len();
            println!("an input with {what}: {size} bytes");
            assert_eq!(
                size, bytes,
                "an input with {what}: its format changed, so the replay's and the checkpoint's versions go up and \
                 the figures on the vehicles' page and in the spec's performance notes are corrected"
            );
        }
    }
}
