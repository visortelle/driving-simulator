//! A rules preset (`data/rules/presets/*.toml`): the tier and points of every kind of fault (the owner's yellow
//! and red points), the tolerances before a fault is raised, and which looks count as observation before a
//! manoeuvre. Country-neutral: nothing about a country's rules is written in code. sim-core parses the text; the
//! preset travels inside the simulation's configuration, so every snapshot and replay carries the one it was
//! recorded with.

use serde::{Deserialize, Serialize};

use crate::{Look, TICKS_PER_SECOND};

/// The kinds of fault, each with a stable key: the preset scores it under that key, and the game finds its texts
/// under `fault.<key>.what` and `fault.<key>.why`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FaultKind {
    LineTouched,
    ConeTouched,
    ObstacleTouched,
    KerbTouched,
    OutsideBay,
    FarFromKerb,
    FacingWrongWay,
    ConeMissed,
    ObservationMovingOff,
    ObservationReversing,
    ObservationTurning,
    ObservationLaneChange,
    SignalMovingOff,
    SignalTurning,
    SignalLaneChange,
    Speeding,
    NotStoppedAtLine,
    SlowReaction,
    LongStoppingDistance,
    RedLight,
    StopSignNotStopped,
    SolidLineCrossed,
    WrongWay,
    NoEntry,
    LeftCarriageway,
    WrongLaneForTurn,
    VehicleContact,
}

impl FaultKind {
    pub const ALL: [FaultKind; 27] = [
        FaultKind::LineTouched,
        FaultKind::ConeTouched,
        FaultKind::ObstacleTouched,
        FaultKind::KerbTouched,
        FaultKind::OutsideBay,
        FaultKind::FarFromKerb,
        FaultKind::FacingWrongWay,
        FaultKind::ConeMissed,
        FaultKind::ObservationMovingOff,
        FaultKind::ObservationReversing,
        FaultKind::ObservationTurning,
        FaultKind::ObservationLaneChange,
        FaultKind::SignalMovingOff,
        FaultKind::SignalTurning,
        FaultKind::SignalLaneChange,
        FaultKind::Speeding,
        FaultKind::NotStoppedAtLine,
        FaultKind::SlowReaction,
        FaultKind::LongStoppingDistance,
        FaultKind::RedLight,
        FaultKind::StopSignNotStopped,
        FaultKind::SolidLineCrossed,
        FaultKind::WrongWay,
        FaultKind::NoEntry,
        FaultKind::LeftCarriageway,
        FaultKind::WrongLaneForTurn,
        FaultKind::VehicleContact,
    ];

    /// The stable key of the kind, and of its explanation.
    pub fn key(self) -> &'static str {
        match self {
            FaultKind::LineTouched => "line_touched",
            FaultKind::ConeTouched => "cone_touched",
            FaultKind::ObstacleTouched => "obstacle_touched",
            FaultKind::KerbTouched => "kerb_touched",
            FaultKind::OutsideBay => "outside_bay",
            FaultKind::FarFromKerb => "far_from_kerb",
            FaultKind::FacingWrongWay => "facing_wrong_way",
            FaultKind::ConeMissed => "cone_missed",
            FaultKind::ObservationMovingOff => "observation_moving_off",
            FaultKind::ObservationReversing => "observation_reversing",
            FaultKind::ObservationTurning => "observation_turning",
            FaultKind::ObservationLaneChange => "observation_lane_change",
            FaultKind::SignalMovingOff => "signal_moving_off",
            FaultKind::SignalTurning => "signal_turning",
            FaultKind::SignalLaneChange => "signal_lane_change",
            FaultKind::Speeding => "speeding",
            FaultKind::NotStoppedAtLine => "not_stopped_at_line",
            FaultKind::SlowReaction => "slow_reaction",
            FaultKind::LongStoppingDistance => "long_stopping_distance",
            FaultKind::RedLight => "red_light",
            FaultKind::StopSignNotStopped => "stop_sign_not_stopped",
            FaultKind::SolidLineCrossed => "solid_line_crossed",
            FaultKind::WrongWay => "wrong_way",
            FaultKind::NoEntry => "no_entry",
            FaultKind::LeftCarriageway => "left_carriageway",
            FaultKind::WrongLaneForTurn => "wrong_lane_for_turn",
            FaultKind::VehicleContact => "vehicle_contact",
        }
    }

    pub fn from_key(key: &str) -> Option<FaultKind> {
        FaultKind::ALL.into_iter().find(|kind| kind.key() == key)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tier {
    Yellow,
    Red,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Score {
    pub tier: Tier,
    pub points: u32,
    /// Whether the fault ends the attempt (slice 4: a contact with another vehicle).
    #[serde(default)]
    pub ends_drive: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    pub name: String,
    /// Changed whenever a value changes.
    pub version: u32,
    pub tolerances: Tolerances,
    pub observation: Observation,
    pub faults: Scores,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tolerances {
    pub observation_window_s: f32,
    pub signal_min_s: f32,
    pub speeding_s: f32,
    /// How far from where it stood the car must get to count as moving (off, or backwards).
    pub move_distance_m: f32,
    /// How long the car must rest to have stopped.
    pub still_s: f32,
    pub turn_steer_deg: f32,
    pub touch_margin_m: f32,
    pub release_margin_m: f32,
    pub brake_pedal: f32,
    /// On the streets: a stop at a stop sign counts with the car's front at most this far before the line.
    pub stop_zone_m: f32,
    /// On the streets: driving forwards against the lanes' direction further than this is a fault.
    pub wrong_way_m: f32,
}

/// The car's six requirements and optional replacements for the other classes.
/// Each group needs one available look within the observation window.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    pub moving_off: Vec<Vec<Look>>,
    pub reversing: Vec<Vec<Look>>,
    pub turning_left: Vec<Vec<Look>>,
    pub turning_right: Vec<Vec<Look>>,
    /// Into the lane beside on the left, and on the right, on the streets.
    pub changing_lane_left: Vec<Vec<Look>>,
    pub changing_lane_right: Vec<Vec<Look>>,
    pub van: Option<ObservationTable>,
    pub truck: Option<ObservationTable>,
    pub tractor_unit: Option<ObservationTable>,
}

/// A supplied override replaces the whole car table. No nesting or field defaults.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObservationTable {
    pub moving_off: Vec<Vec<Look>>,
    pub reversing: Vec<Vec<Look>>,
    pub turning_left: Vec<Vec<Look>>,
    pub turning_right: Vec<Vec<Look>>,
    pub changing_lane_left: Vec<Vec<Look>>,
    pub changing_lane_right: Vec<Vec<Look>>,
}

/// The six checks, in preset order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Manoeuvre {
    MovingOff,
    Reversing,
    TurningLeft,
    TurningRight,
    ChangingLaneLeft,
    ChangingLaneRight,
}

impl Manoeuvre {
    pub const ALL: [Self; 6] = [
        Self::MovingOff,
        Self::Reversing,
        Self::TurningLeft,
        Self::TurningRight,
        Self::ChangingLaneLeft,
        Self::ChangingLaneRight,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::MovingOff => "moving_off",
            Self::Reversing => "reversing",
            Self::TurningLeft => "turning_left",
            Self::TurningRight => "turning_right",
            Self::ChangingLaneLeft => "changing_lane_left",
            Self::ChangingLaneRight => "changing_lane_right",
        }
    }
}

impl Observation {
    pub(crate) fn groups<'a>(
        &'a self,
        table: Option<&'a ObservationTable>,
        manoeuvre: Manoeuvre,
    ) -> &'a [Vec<Look>] {
        match manoeuvre {
            Manoeuvre::MovingOff => table.map_or(&self.moving_off, |t| &t.moving_off),
            Manoeuvre::Reversing => table.map_or(&self.reversing, |t| &t.reversing),
            Manoeuvre::TurningLeft => table.map_or(&self.turning_left, |t| &t.turning_left),
            Manoeuvre::TurningRight => table.map_or(&self.turning_right, |t| &t.turning_right),
            Manoeuvre::ChangingLaneLeft => {
                table.map_or(&self.changing_lane_left, |t| &t.changing_lane_left)
            }
            Manoeuvre::ChangingLaneRight => {
                table.map_or(&self.changing_lane_right, |t| &t.changing_lane_right)
            }
        }
    }
}

/// The score of every kind of fault; the preset must give each one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scores {
    pub line_touched: Score,
    pub cone_touched: Score,
    pub obstacle_touched: Score,
    pub kerb_touched: Score,
    pub outside_bay: Score,
    pub far_from_kerb: Score,
    pub facing_wrong_way: Score,
    pub cone_missed: Score,
    pub observation_moving_off: Score,
    pub observation_reversing: Score,
    pub observation_turning: Score,
    pub observation_lane_change: Score,
    pub signal_moving_off: Score,
    pub signal_turning: Score,
    pub signal_lane_change: Score,
    pub speeding: Score,
    pub not_stopped_at_line: Score,
    pub slow_reaction: Score,
    pub long_stopping_distance: Score,
    pub red_light: Score,
    pub stop_sign_not_stopped: Score,
    pub solid_line_crossed: Score,
    pub wrong_way: Score,
    pub no_entry: Score,
    pub left_carriageway: Score,
    pub wrong_lane_for_turn: Score,
    pub vehicle_contact: Score,
}

impl Rules {
    /// Parses and checks a preset's text.
    pub fn from_toml(text: &str) -> Result<Rules, String> {
        let rules: Rules = toml::from_str(text).map_err(|e| e.to_string())?;
        rules.check()?;
        Ok(rules)
    }

    /// The preset's name and version, as files and messages name it: `default v3`.
    pub fn id(&self) -> String {
        format!("{} v{}", self.name, self.version)
    }

    /// Refuses tolerances the fault engine could not use: undefined or out of range, a release margin inside the
    /// touch margin, a brake position of 1 or more, an empty group of looks.
    pub fn check(&self) -> Result<(), String> {
        if self.name.is_empty() || self.version == 0 {
            return Err("a preset needs a name and a version above 0".to_string());
        }
        let t = &self.tolerances;
        for (name, value) in [
            ("observation_window_s", t.observation_window_s),
            ("signal_min_s", t.signal_min_s),
            ("speeding_s", t.speeding_s),
            ("move_distance_m", t.move_distance_m),
            ("still_s", t.still_s),
            ("turn_steer_deg", t.turn_steer_deg),
            ("release_margin_m", t.release_margin_m),
            ("brake_pedal", t.brake_pedal),
            ("stop_zone_m", t.stop_zone_m),
            ("wrong_way_m", t.wrong_way_m),
        ] {
            if !(value > 0.0 && value <= 1000.0) {
                return Err(format!(
                    "tolerances.{name} must be above 0 and at most 1000, found {value}"
                ));
            }
        }
        if !(t.touch_margin_m >= 0.0 && t.touch_margin_m < t.release_margin_m) {
            return Err(
                "tolerances.touch_margin_m must be 0 or more and below release_margin_m"
                    .to_string(),
            );
        }
        if t.brake_pedal >= 1.0 {
            return Err("tolerances.brake_pedal must be below 1".to_string());
        }
        let o = &self.observation;
        for (path, table) in std::iter::once(("observation", None)).chain(
            [
                ("observation.van", o.van.as_ref()),
                ("observation.truck", o.truck.as_ref()),
                ("observation.tractor_unit", o.tractor_unit.as_ref()),
            ]
            .into_iter()
            .filter(|(_, table)| table.is_some()),
        ) {
            for manoeuvre in Manoeuvre::ALL {
                if let Some(index) = o.groups(table, manoeuvre).iter().position(Vec::is_empty) {
                    return Err(format!(
                        "{}: {path}.{}, group {} is empty",
                        self.id(),
                        manoeuvre.key(),
                        index + 1
                    ));
                }
            }
        }
        Ok(())
    }

    pub fn score(&self, kind: FaultKind) -> Score {
        let s = &self.faults;
        match kind {
            FaultKind::LineTouched => s.line_touched,
            FaultKind::ConeTouched => s.cone_touched,
            FaultKind::ObstacleTouched => s.obstacle_touched,
            FaultKind::KerbTouched => s.kerb_touched,
            FaultKind::OutsideBay => s.outside_bay,
            FaultKind::FarFromKerb => s.far_from_kerb,
            FaultKind::FacingWrongWay => s.facing_wrong_way,
            FaultKind::ConeMissed => s.cone_missed,
            FaultKind::ObservationMovingOff => s.observation_moving_off,
            FaultKind::ObservationReversing => s.observation_reversing,
            FaultKind::ObservationTurning => s.observation_turning,
            FaultKind::ObservationLaneChange => s.observation_lane_change,
            FaultKind::SignalMovingOff => s.signal_moving_off,
            FaultKind::SignalTurning => s.signal_turning,
            FaultKind::SignalLaneChange => s.signal_lane_change,
            FaultKind::Speeding => s.speeding,
            FaultKind::NotStoppedAtLine => s.not_stopped_at_line,
            FaultKind::SlowReaction => s.slow_reaction,
            FaultKind::LongStoppingDistance => s.long_stopping_distance,
            FaultKind::RedLight => s.red_light,
            FaultKind::StopSignNotStopped => s.stop_sign_not_stopped,
            FaultKind::SolidLineCrossed => s.solid_line_crossed,
            FaultKind::WrongWay => s.wrong_way,
            FaultKind::NoEntry => s.no_entry,
            FaultKind::LeftCarriageway => s.left_carriageway,
            FaultKind::WrongLaneForTurn => s.wrong_lane_for_turn,
            FaultKind::VehicleContact => s.vehicle_contact,
        }
    }
}

/// A duration in seconds as whole ticks, rounded: how the fault engine measures every tolerance and limit.
pub fn ticks(seconds: f32) -> u64 {
    (seconds * TICKS_PER_SECOND as f32).round() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEFAULT: &str = include_str!("../../../data/rules/presets/default.toml");

    #[test]
    fn the_default_preset_scores_every_kind_and_keys_are_unique() {
        let rules = Rules::from_toml(DEFAULT).unwrap();
        assert_eq!(rules.id(), format!("default v{}", rules.version));
        assert!(rules.version >= 1);
        for kind in FaultKind::ALL {
            assert_eq!(FaultKind::from_key(kind.key()), Some(kind));
            assert!(rules.score(kind).points > 0, "{kind:?} scores nothing");
        }
        assert_eq!(ticks(rules.tolerances.observation_window_s), 180);
    }

    #[test]
    fn the_default_has_four_complete_observation_tables() {
        use Look::*;
        let preset = Rules::from_toml(DEFAULT).unwrap();
        assert_eq!(preset.id(), "default v7");
        let parsed: toml::Value = toml::from_str(DEFAULT).unwrap();
        let car = &parsed["observation"];
        for class in ["car", "van", "truck", "tractor_unit"] {
            let (table, key) = if class == "car" {
                (car, "[observation]".to_owned())
            } else {
                (&car[class], format!("[observation.{class}]"))
            };
            let header = DEFAULT.lines().find(|line| line.starts_with(&key)).unwrap();
            assert!(header.contains("country-neutral placeholder"), "{header}");
            let sides = vec![LeftMirror, RightMirror];
            let shoulders = vec![LeftShoulder, RightShoulder];
            let mut start = sides.clone();
            let mut reverse = sides;
            if class == "car" {
                start.insert(0, CentreMirror);
                reverse = vec![CentreMirror];
            }
            for (field, expected) in [
                ("moving_off", vec![start, shoulders.clone()]),
                ("reversing", vec![reverse, shoulders]),
                ("turning_left", vec![vec![LeftMirror]]),
                ("turning_right", vec![vec![RightMirror]]),
                ("changing_lane_left", vec![vec![LeftMirror]]),
                ("changing_lane_right", vec![vec![RightMirror]]),
            ] {
                let actual: Vec<Vec<Look>> = table[field].clone().try_into().unwrap();
                assert_eq!(actual, expected, "{class}.{field}");
            }
        }
    }

    #[test]
    fn every_supplied_observation_table_must_be_whole() {
        let (header, rest) = DEFAULT.split_once("[observation]").unwrap();
        let (tables, scores) = rest.split_once("[faults]").unwrap();
        let car = tables.split("[observation.").next().unwrap();
        let parse = |tables: &str| {
            Rules::from_toml(&format!("{header}[observation]{tables}[faults]{scores}"))
        };
        parse(car).unwrap();
        for name in ["", "van", "truck", "tractor_unit"] {
            let build = |fields: &str| {
                if name.is_empty() {
                    parse(fields)
                } else {
                    parse(&format!("{car}\n[observation.{name}]\n{fields}"))
                }
            };
            build(car).unwrap();
            assert!(build("").is_err());
            for field in car.lines().filter(|line| line.contains(" = ")) {
                let key = field.split_once(" = ").unwrap().0;
                let missing = build(&car.replace(field, "")).unwrap_err();
                assert!(missing.contains(key), "{name}: {missing}");
                let empty = build(&car.replace(field, &format!("{key} = [[]]"))).unwrap_err();
                assert!(
                    empty.contains(key) && empty.contains("group 1 is empty"),
                    "{name}: {empty}"
                );
                build(&car.replace(field, &format!("{key} = []"))).unwrap();
            }
            assert!(build(&format!("{car}typo = []\n")).is_err());
            if !name.is_empty() {
                assert!(build(&format!("{car}[observation.{name}.van]\n{car}")).is_err());
            }
        }
    }

    #[test]
    fn a_preset_missing_a_kind_or_with_bad_tolerances_is_refused() {
        let missing = DEFAULT.replace("speeding = { tier = \"yellow\", points = 1 }\n", "");
        assert!(Rules::from_toml(&missing).unwrap_err().contains("speeding"));
        let inside = DEFAULT.replace("release_margin_m = 0.10", "release_margin_m = 0.01");
        assert!(Rules::from_toml(&inside).is_err());
        let tier = DEFAULT.replace("tier = \"red\"", "tier = \"black\"");
        assert!(Rules::from_toml(&tier).is_err());
        let looks = DEFAULT.replace("changing_lane_left = [[\"left_mirror\"]]\n", "");
        assert_ne!(looks, DEFAULT);
        assert!(
            Rules::from_toml(&looks)
                .unwrap_err()
                .contains("changing_lane_left")
        );
    }
}
