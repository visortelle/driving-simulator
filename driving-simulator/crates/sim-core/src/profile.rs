//! The rules profile of a country: what differs between countries' road rules, read from data
//! (`data/rules/countries/*.toml`), never from code. For now one generic profile for right-hand traffic.

use road_network::{Lane, RoadKind};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub name: String,
    /// Raised whenever a value changes: a recording judged by other values is refused, not judged again.
    pub version: u32,
    pub driving_side: DrivingSide,
    /// Red and amber are shown together before green.
    pub red_amber: bool,
    /// What amber demands.
    pub amber: AmberRule,
    /// Under `stop_if_able`: a driver who could have stopped before the line, braking this hard after the reaction
    /// time from where amber came on, must stop.
    pub amber_braking_mps2: f32,
    pub reaction_s: f32,
    /// Over a lane's limit by more than this counts as speeding.
    pub speed_tolerance_kmh: f32,
    /// Turning toward the kerb side on red, after stopping, is allowed.
    pub turn_on_red: bool,
    /// The limit of a lane with no signposted one, by kind of road.
    pub default_speed_kmh: DefaultSpeeds,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DrivingSide {
    Right,
    Left,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AmberRule {
    /// Stop unless too close to stop safely.
    StopIfAble,
    /// Amber may be passed; only red must not.
    Proceed,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DefaultSpeeds {
    pub main: f32,
    pub side: f32,
    pub access: f32,
}

impl Profile {
    pub fn from_toml(text: &str) -> Result<Profile, String> {
        let profile: Profile = toml::from_str(text).map_err(|e| e.to_string())?;
        profile.check()?;
        Ok(profile)
    }

    /// The profile's name and version, as files and messages name it: `generic-right v1`.
    pub fn id(&self) -> String {
        format!("{} v{}", self.name, self.version)
    }

    pub fn check(&self) -> Result<(), String> {
        let speeds = self.default_speed_kmh;
        let in_range = |v: f32, low: f32, high: f32| v.is_finite() && low <= v && v <= high;
        if !(in_range(self.amber_braking_mps2, 0.5, 10.0)
            && in_range(self.reaction_s, 0.0, 3.0)
            && in_range(self.speed_tolerance_kmh, 0.0, 30.0)
            && [speeds.main, speeds.side, speeds.access]
                .iter()
                .all(|v| in_range(*v, 5.0, 150.0)))
        {
            return Err(format!(
                "rules profile {}: a value is out of range",
                self.id()
            ));
        }
        Ok(())
    }

    /// A lane's speed limit: its signposted one, or the default for its kind of road.
    pub fn limit_kmh(&self, lane: &Lane) -> f32 {
        lane.speed_limit_kmh.unwrap_or(match lane.kind {
            RoadKind::Main => self.default_speed_kmh.main,
            RoadKind::Side => self.default_speed_kmh.side,
            RoadKind::Access => self.default_speed_kmh.access,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_generic_profile_reads_and_a_profile_with_values_out_of_range_is_refused() {
        let text = include_str!("../../../data/rules/countries/generic-right.toml");
        let profile = Profile::from_toml(text).unwrap();
        assert_eq!(profile.id(), format!("generic-right v{}", profile.version));
        assert_eq!(profile.driving_side, DrivingSide::Right);
        let broken = text.replace("speed_tolerance_kmh = ", "speed_tolerance_kmh = 100 + ");
        assert!(Profile::from_toml(&broken).is_err());
        let mut out_of_range = profile.clone();
        out_of_range.amber_braking_mps2 = f32::NAN;
        assert!(out_of_range.check().is_err());
    }
}
