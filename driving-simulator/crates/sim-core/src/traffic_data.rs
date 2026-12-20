//! The traffic's data (rule 6 of the traffic's design in `traffic.rs`): the drivers' ranges, the gaps they accept,
//! the arrivals, the turning shares, the parking and the kinds of vehicle, read from `data/traffic/*.toml` and
//! checked before a drive.
//!
//! Below the traffic and its map, which read it: it names nothing else in the crate (`tests/traffic_modules.rs`,
//! T-2230).

use serde::{Deserialize, Serialize};

/// The traffic's data (rule 6), read from `data/traffic/*.toml`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrafficConfig {
    pub name: String,
    pub version: u32,
    pub driver: DriverRanges,
    pub gaps: Gaps,
    pub arrivals: Arrivals,
    pub turns: Turns,
    pub parking: Parking,
    pub kinds: Vec<KindSpec>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DriverRanges {
    pub speed_factor: [f64; 2],
    pub time_gap_s: [f64; 2],
    pub min_gap_m: [f64; 2],
    pub max_accel_mps2: [f64; 2],
    pub comfort_decel_mps2: [f64; 2],
    pub emergency_decel_mps2: f64,
    pub curve_lateral_mps2: f64,
    pub look_ahead_m: f64,
    /// The least room kept to the road user ahead or a line, whatever the model says.
    pub hard_clearance_m: f64,
    /// A lower speed ahead is braked for once the deceleration it needs exceeds this share of the comfortable one.
    pub anticipation_share: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gaps {
    pub right_s: f64,
    pub straight_s: f64,
    pub left_s: f64,
    pub across_oncoming_s: f64,
    pub stop_zone_m: f64,
    pub stop_standing_s: f64,
    pub standoff_s: f64,
    pub decide_m: f64,
    /// Below this speed a road user ahead is a queue. Beyond a crossing a queue leaves no room; after a junction path it
    /// leaves none in the room the road users already on the path add to the driver's own length and gap (T-2249).
    pub queue_speed_mps: f64,
    /// A vehicle on another path from the same lane is followed until its rear is this far along its path.
    pub sibling_follow_m: f64,
    /// The least speed a time of arrival is worked out with (a standing road user arrives in distance / this).
    pub eta_floor_mps: f64,
    /// The indicator is on this far before a turn.
    pub indicator_m: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Arrivals {
    pub main_per_hour: f64,
    pub side_per_hour: f64,
    pub access_per_hour: f64,
    pub max_junctions: u32,
    pub leave_within_s: f64,
    /// An arrival enters only with this much room around its box, besides its gap.
    pub entry_margin_m: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Turns {
    pub left: f64,
    pub straight: f64,
    pub right: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Parking {
    pub share: f64,
    /// A parked vehicle keeps this much room to each side and end of its bay; a kind that does not fit is not parked.
    pub margin_m: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KindSpec {
    pub name: String,
    pub share: f64,
    pub length_m: f64,
    pub width_m: f64,
    pub height_m: f64,
    pub colours: Vec<[u8; 3]>,
}

impl TrafficConfig {
    pub fn from_toml(text: &str) -> Result<TrafficConfig, String> {
        let config: TrafficConfig = toml::from_str(text).map_err(|e| e.to_string())?;
        config.check()?;
        Ok(config)
    }

    /// The data's name and version, as messages name it: `default traffic v1`.
    pub fn id(&self) -> String {
        format!("{} v{}", self.name, self.version)
    }

    /// Refuses values the traffic could not use.
    pub fn check(&self) -> Result<(), String> {
        // A vehicle stores both its kind and its colour as zero-based byte indices.
        let count = usize::from(u8::MAX) + 1;
        if self.kinds.len() > count || self.kinds.iter().any(|k| k.colours.len() > count) {
            return Err(format!(
                "the traffic data \"{}\" allows at most {count} kinds and {count} colours per kind",
                self.name
            ));
        }
        let d = &self.driver;
        let range_ok =
            |r: [f64; 2]| r[0].is_finite() && r[1].is_finite() && 0.0 < r[0] && r[0] <= r[1];
        let ranges = [
            d.speed_factor,
            d.time_gap_s,
            d.min_gap_m,
            d.max_accel_mps2,
            d.comfort_decel_mps2,
        ];
        let positive = |v: f64| v.is_finite() && v > 0.0;
        let g = &self.gaps;
        let a = &self.arrivals;
        let shares_ok = |v: f64| v.is_finite() && v >= 0.0;
        if self.name.is_empty()
            || self.version == 0
            || !ranges.into_iter().all(range_ok)
            || d.speed_factor[1] > 1.0
            || ![
                d.emergency_decel_mps2,
                d.curve_lateral_mps2,
                d.look_ahead_m,
                d.hard_clearance_m,
                d.anticipation_share,
            ]
            .into_iter()
            .all(positive)
            || ![
                g.right_s,
                g.straight_s,
                g.left_s,
                g.across_oncoming_s,
                g.stop_zone_m,
                g.stop_standing_s,
                g.standoff_s,
                g.decide_m,
                g.queue_speed_mps,
                g.sibling_follow_m,
                g.eta_floor_mps,
                g.indicator_m,
                a.leave_within_s,
                a.entry_margin_m,
            ]
            .into_iter()
            .all(positive)
            || ![a.main_per_hour, a.side_per_hour, a.access_per_hour]
                .into_iter()
                .all(|v| v.is_finite() && (0.0..=3600.0).contains(&v))
            || ![self.turns.left, self.turns.straight, self.turns.right]
                .into_iter()
                .all(shares_ok)
            || !(0.0..=1.0).contains(&self.parking.share)
            || !(self.parking.margin_m.is_finite() && self.parking.margin_m >= 0.0)
            || self.kinds.is_empty()
            || !self.kinds.iter().all(|k| {
                shares_ok(k.share)
                    && positive(k.length_m)
                    && positive(k.width_m)
                    && positive(k.height_m)
                    && !k.colours.is_empty()
            })
            || self.kinds.iter().map(|k| k.share).sum::<f64>() <= 0.0
        {
            return Err(format!(
                "the traffic data \"{}\" has a value out of range",
                self.name
            ));
        }
        Ok(())
    }
}
