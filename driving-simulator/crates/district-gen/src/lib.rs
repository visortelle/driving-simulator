//! district-gen: writes the road network of a small test district from a short description (`Description`, read
//! from TOML): straight streets along x or z with their lanes each way, lane widths, speed limits and one-way streets;
//! how each junction is controlled; pedestrian crossings; kerbside parking; areas such as the training ground; and
//! fixed routes as the turns taken at each junction. From it come the lane centre lines (split into stretches where
//! the markings change), the turning paths through junctions as arcs, the stop and give-way lines, the conflict
//! tables, the signal groups with a fixed-time plan, the signal heads and signs, the crossings, parking bays,
//! pavements and blocks.
//!
//! What it does not do: curves, slopes, junctions other than right angles, roundabouts, real places. It is the
//! generator for tests and prototypes; the city pipeline will write the same network format, and nothing in the
//! game depends on how a network was made. Only plain arithmetic is used (no sine or cosine), so a description
//! gives the same network, byte for byte, on every machine.

mod extras;
mod junctions;
mod lanes;
#[cfg(test)]
mod tests;

use road_network::{Network, Point, RoadMap};
use serde::Deserialize;

/// A district, as written in `data/worlds/*.toml`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Description {
    pub name: String,
    /// The width of the lanes of every street that names none of its own.
    #[serde(default = "default_lane_width")]
    pub lane_width_m: f32,
    #[serde(default = "default_pavement")]
    pub pavement_m: f32,
    #[serde(default)]
    pub street: Vec<Street>,
    #[serde(default)]
    pub junction: Vec<JunctionSpec>,
    #[serde(default)]
    pub crossing: Vec<CrossingSpec>,
    #[serde(default)]
    pub parking: Vec<ParkingSpec>,
    #[serde(default)]
    pub area: Vec<AreaSpec>,
    #[serde(default)]
    pub route: Vec<RouteSpec>,
}

fn default_lane_width() -> f32 {
    3.25
}

fn default_pavement() -> f32 {
    3.0
}

/// A straight street from `from` to `to`, along x or along z.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Street {
    pub name: String,
    pub kind: KindSpec,
    pub from: Point,
    pub to: Point,
    /// Lanes each way; on a one-way street, its lanes.
    pub lanes: u32,
    /// The width of each of its lanes; without one, the district's `lane_width_m`.
    #[serde(default)]
    pub lane_width_m: Option<f32>,
    pub speed_kmh: f32,
    /// Traffic only from `from` toward `to`.
    #[serde(default)]
    pub one_way: bool,
    /// The line between the two directions.
    #[serde(default = "broken")]
    pub centre_line: LineSpec,
}

fn broken() -> LineSpec {
    LineSpec::Broken
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KindSpec {
    Main,
    Side,
    Access,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineSpec {
    Broken,
    Solid,
}

/// How the junction at `at` is controlled. Junctions not listed are uncontrolled (bends follow the road).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JunctionSpec {
    pub at: Point,
    pub control: ControlSpec,
    /// The streets whose arms stop or give way; at signals, the streets of the last phase.
    #[serde(default)]
    pub minor: Vec<String>,
    /// At signals: on approaches with two or more lanes, the inner lane turns left only for this many metres
    /// before the junction, with a solid line beside it.
    #[serde(default)]
    pub left_turn_lane_m: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ControlSpec {
    Signals,
    Stop,
    GiveWay,
    None,
}

/// A zebra crossing over the street at `at`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrossingSpec {
    pub at: Point,
}

/// Parking bays along a street, on its `right` or `left` side as seen from `from`, between two distances from
/// `from`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParkingSpec {
    pub street: String,
    pub side: SideSpec,
    pub from_m: f32,
    pub to_m: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SideSpec {
    Left,
    Right,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AreaSpec {
    pub kind: AreaKindSpec,
    pub from: Point,
    pub to: Point,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AreaKindSpec {
    TrainingGround,
}

/// A route: from `start_m` along a street, in its direction (`forward`) or against it, the turn taken at each
/// junction met, and the end `end_m` along the last lane.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RouteSpec {
    pub name: String,
    pub street: String,
    pub start_m: f32,
    pub forward: bool,
    pub turns: Vec<TurnSpec>,
    pub end_m: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TurnSpec {
    Straight,
    Left,
    Right,
}

/// Reads a description and writes its network, checked.
pub fn generate_from_toml(text: &str) -> Result<Network, String> {
    let description: Description = toml::from_str(text).map_err(|e| e.to_string())?;
    generate(&description)
}

/// Writes the network of a description, checked. The network does not depend on the order the description lists
/// things in (`canonical`).
pub fn generate(description: &Description) -> Result<Network, String> {
    let description = &canonical(description)?;
    let mut network = Network {
        name: description.name.clone(),
        streets: description.street.iter().map(|s| s.name.clone()).collect(),
        ..Network::default()
    };
    let layout = lanes::lay_out(description, &mut network)?;
    junctions::connect(description, &layout, &mut network)?;
    extras::furnish(description, &layout, &mut network)?;
    RoadMap::new(network.clone())?;
    Ok(network)
}

/// The description in one order, whatever order it was written in (review of slice 3, round 5, rule 4): streets by
/// name, junctions and crossings by place, a junction's minor streets by name, parking by street, side and start,
/// areas by kind and place, routes by name. Where the order would decide which of two was meant, the description is
/// refused: two streets or two routes of one name, two junctions or two crossings at one place (overlapping parking
/// is refused where the bays are laid). The turns of a route keep their order: it is the order of the junctions met,
/// and carries meaning.
pub fn canonical(description: &Description) -> Result<Description, String> {
    let mut d = description.clone();
    let place = |a: &Point, b: &Point| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1]));
    d.street.sort_by(|a, b| a.name.cmp(&b.name));
    if let Some(pair) = d
        .street
        .windows(2)
        .find(|pair| pair[0].name == pair[1].name)
    {
        return Err(format!("two streets are called \"{}\"", pair[0].name));
    }
    d.junction.sort_by(|a, b| place(&a.at, &b.at));
    if let Some(pair) = d.junction.windows(2).find(|pair| pair[0].at == pair[1].at) {
        return Err(format!("two junctions are described at {:?}", pair[0].at));
    }
    for junction in &mut d.junction {
        junction.minor.sort();
        junction.minor.dedup();
    }
    d.crossing.sort_by(|a, b| place(&a.at, &b.at));
    if let Some(pair) = d.crossing.windows(2).find(|pair| pair[0].at == pair[1].at) {
        return Err(format!("two crossings are described at {:?}", pair[0].at));
    }
    d.parking.sort_by(|a, b| {
        a.street
            .cmp(&b.street)
            .then((a.side == SideSpec::Right).cmp(&(b.side == SideSpec::Right)))
            .then(a.from_m.total_cmp(&b.from_m))
            .then(a.to_m.total_cmp(&b.to_m))
    });
    d.area.sort_by(|a, b| {
        (a.kind as u8)
            .cmp(&(b.kind as u8))
            .then(place(&a.from, &b.from))
            .then(place(&a.to, &b.to))
    });
    d.route.sort_by(|a, b| a.name.cmp(&b.name));
    if let Some(pair) = d.route.windows(2).find(|pair| pair[0].name == pair[1].name) {
        return Err(format!("two routes are called \"{}\"", pair[0].name));
    }
    Ok(d)
}

// Plain vector arithmetic on the ground.
pub(crate) fn add(a: Point, b: Point) -> Point {
    [a[0] + b[0], a[1] + b[1]]
}

pub(crate) fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}

pub(crate) fn scale(a: Point, k: f32) -> Point {
    [a[0] * k, a[1] * k]
}

pub(crate) fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

/// The right of a direction of travel (x east, z south).
pub(crate) fn right(d: Point) -> Point {
    [-d[1], d[0]]
}
