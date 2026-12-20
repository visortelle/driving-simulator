//! road-network: the road network the simulation reads, with no Godot and no knowledge of how a network was made
//! (a test, the district generator, a city pipeline later). Lanes with their centre lines, widths, kinds, speed
//! limits, successors and what lies beside them; the paths through junctions (connectors), how each is controlled
//! and which of them conflict; stop and give-way lines; pedestrian crossings; signal groups, their fixed-time plans
//! and heads; signs from a small neutral vocabulary; speed zones; parking bays; areas such as the training ground
//! and the blocks between streets; routes. `RoadMap` answers which lane a point is on, how far along it and how far
//! from its centre, from a grid built when it is loaded, with plain arithmetic only, so the answer is the same on
//! every device. A network is stored as a pack (`pack`): a header with a format version and a content
//! fingerprint, which names the network in snapshots and replays.
//!
//! Coordinates are metres on the ground, x east and z south (-z is north, as in the game). Every centre line runs
//! in its lane's direction of travel; "right" and "left" are as seen by a driver going that way. Ids are indices
//! into the network's lists.

mod locate;
pub mod pack;
mod signals;
pub mod transform;

use serde::{Deserialize, Serialize};

pub use locate::{Location, RoadMap};
pub use signals::Light;

/// A point on the ground, (x, z) in metres.
pub type Point = [f32; 2];
pub type LaneId = u32;
pub type ConnectorId = u32;
pub type JunctionId = u32;
pub type GroupId = u32;

/// The kind of road a lane belongs to: the rules profile gives each kind its default speed limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoadKind {
    Main,
    Side,
    /// A short road joining two places, such as the link to the training ground.
    Access,
}

/// A painted line between two lanes, or a lane and a median.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Line {
    None,
    Broken,
    Solid,
}

/// What lies beside a lane on one side, and the line between.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Side {
    pub line: Line,
    pub beyond: Beyond,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Beyond {
    /// The kerb: the carriageway ends.
    Kerb,
    /// Another lane, the same way or the opposite way.
    Lane { lane: LaneId, same_direction: bool },
    /// A painted median, paved but not a lane.
    Median,
}

/// Where a lane leads or comes from: another lane (a plain continuation) or a path through a junction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Link {
    Lane(LaneId),
    Connector(ConnectorId),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lane {
    /// The centre line, in the direction of travel; at least two points.
    pub centre: Vec<Point>,
    pub width: f32,
    pub kind: RoadKind,
    /// The signposted limit, or none for the rules profile's default for the kind.
    pub speed_limit_kmh: Option<f32>,
    /// The street's name, as an index into `Network::streets`.
    pub street: u32,
    pub left: Side,
    pub right: Side,
    /// What follows the lane's end, and what leads into its start.
    pub next: Vec<Link>,
    pub previous: Vec<Link>,
    /// A no-entry sign stands at the lane's end, facing drivers who would come into it there, against its direction.
    pub no_entry: bool,
}

/// The manoeuvre a junction path is, as the driver makes it: following the road (also through a bend), or a turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Turn {
    Straight,
    Left,
    Right,
}

/// How a junction path is controlled.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Control {
    Signal(GroupId),
    Stop,
    GiveWay,
    /// The path has priority (a priority road through a junction where the others give way).
    Priority,
    /// No sign and no signal: the rules profile's default rule applies.
    Uncontrolled,
}

/// A path through a junction, from the end of one lane to the start of another.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Connector {
    pub junction: JunctionId,
    pub from: LaneId,
    pub to: LaneId,
    pub centre: Vec<Point>,
    pub width: f32,
    pub turn: Turn,
    pub control: Control,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum JunctionKind {
    /// Streets meet or cross.
    Crossing,
    /// One street bends; its paths follow the road.
    Bend,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Junction {
    pub kind: JunctionKind,
    /// The paved area the paths cross, a convex polygon.
    pub area: Vec<Point>,
    pub connectors: Vec<ConnectorId>,
    /// The pairs of paths that cross or merge, each pair once, the lower id first.
    pub conflicts: Vec<[ConnectorId; 2]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StopKind {
    Signal(GroupId),
    Stop,
    GiveWay,
}

/// A stop or give-way line across the end of a lane, where it meets a junction.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct StopLine {
    pub lane: LaneId,
    pub kind: StopKind,
    pub ends: [Point; 2],
}

/// A pedestrian crossing (zebra) over the lanes it names.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Crossing {
    /// The rectangle's corners in order. Edge 0–1 goes across traffic and 0–3 along it, in either direction.
    pub area: [Point; 4],
    pub lanes: Vec<LaneId>,
}

/// A set of junction paths that get green together.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignalGroup {
    pub junction: JunctionId,
}

/// A fixed-time plan for one junction's groups: within each cycle, every group is green over its window, amber for
/// `amber_ticks` after it, red otherwise; where the rules profile shows red and amber together, the last
/// `red_amber_ticks` before green show both.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SignalPlan {
    pub junction: JunctionId,
    pub cycle_ticks: u32,
    /// The plan's cycle starts this many ticks after tick 0, so neighbouring junctions can be offset.
    pub offset_ticks: u32,
    pub amber_ticks: u32,
    pub red_amber_ticks: u32,
    pub greens: Vec<Green>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Green {
    pub group: GroupId,
    /// Ticks into the cycle: green from `from` until just before `to`.
    pub from: u32,
    pub to: u32,
}

/// A signal head: its lamps face `facing` (a unit vector) and show its group's light.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SignalHead {
    pub at: Point,
    pub facing: Point,
    pub group: GroupId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SignKind {
    Stop,
    GiveWay,
    PriorityRoad,
    SpeedLimit(u16),
    NoEntry,
    OneWay,
    PedestrianCrossing,
}

/// A sign on a post at `at`, its face turned toward `facing` (a unit vector), for the lane it names if any.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sign {
    pub kind: SignKind,
    pub at: Point,
    pub facing: Point,
    pub lane: Option<LaneId>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SpeedZone {
    pub area: Vec<Point>,
    pub limit_kmh: f32,
}

/// A parking bay beside a lane.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ParkingBay {
    pub area: [Point; 4],
    pub lane: LaneId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AreaKind {
    /// Paved, with no lanes: the training ground. Part of the carriageway.
    TrainingGround,
    /// A painted median between the two directions: paved, part of the carriageway, not a lane.
    Median,
    /// A pavement beside the carriageway.
    Pavement,
    /// The land between streets, behind the pavements, where buildings stand.
    Block,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Area {
    pub kind: AreaKind,
    pub polygon: Vec<Point>,
}

/// A fixed route: the lanes and junction paths in order, starting `start_s` metres along the first (review of slice
/// 3, round 4, F5) and ending `end_s` metres along the last.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Route {
    pub name: String,
    pub path: Vec<Link>,
    pub start_s: f32,
    pub end_s: f32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Network {
    pub name: String,
    pub streets: Vec<String>,
    pub lanes: Vec<Lane>,
    pub connectors: Vec<Connector>,
    pub junctions: Vec<Junction>,
    pub stop_lines: Vec<StopLine>,
    pub crossings: Vec<Crossing>,
    pub groups: Vec<SignalGroup>,
    pub plans: Vec<SignalPlan>,
    pub heads: Vec<SignalHead>,
    pub signs: Vec<Sign>,
    pub zones: Vec<SpeedZone>,
    pub bays: Vec<ParkingBay>,
    pub areas: Vec<Area>,
    pub routes: Vec<Route>,
}

impl Network {
    /// Refuses a network the simulation could not read safely: references out of range or to something not of the
    /// referrer's own (review of slice 3, round 5, rule 3), lines with fewer than two points or repeated points,
    /// values that are not finite or out of range, plans that do not fit their cycle.
    pub fn check(&self) -> Result<(), String> {
        self.check_values()?;
        self.check_owners()
    }

    fn check_values(&self) -> Result<(), String> {
        let lanes = self.lanes.len() as u32;
        let connectors = self.connectors.len() as u32;
        let junctions = self.junctions.len() as u32;
        let groups = self.groups.len() as u32;
        let link_ok = |link: &Link| match *link {
            Link::Lane(id) => id < lanes,
            Link::Connector(id) => id < connectors,
        };
        let point_ok = |p: &Point| p[0].is_finite() && p[1].is_finite();
        let line_ok = |line: &[Point]| {
            line.len() >= 2
                && line.iter().all(point_ok)
                && line.windows(2).all(|pair| pair[0] != pair[1])
        };
        let side_ok = |side: &Side| match side.beyond {
            Beyond::Lane { lane, .. } => lane < lanes,
            Beyond::Kerb | Beyond::Median => true,
        };
        for (id, lane) in self.lanes.iter().enumerate() {
            let fail = |what: &str| Err(format!("lane {id}: {what}"));
            if !line_ok(&lane.centre) {
                return fail("its centre line needs two or more distinct, finite points");
            }
            if !(lane.width > 0.5 && lane.width < 10.0) {
                return fail("its width is out of range");
            }
            if lane
                .speed_limit_kmh
                .is_some_and(|limit| !(limit > 0.0 && limit < 200.0))
            {
                return fail("its speed limit is out of range");
            }
            if lane.street as usize >= self.streets.len() {
                return fail("its street is not in the list");
            }
            if !side_ok(&lane.left) || !side_ok(&lane.right) {
                return fail("a neighbour is not in the list");
            }
            if !lane.next.iter().chain(&lane.previous).all(link_ok) {
                return fail("a successor or predecessor is not in the list");
            }
        }
        // A lane beside another has it beside itself: going the same way, my left is its right; the opposite way,
        // the same sides face each other. (The lines may differ, as a line that may be crossed from one side only.)
        for (id, lane) in self.lanes.iter().enumerate() {
            for (side, left) in [(lane.left, true), (lane.right, false)] {
                let Beyond::Lane {
                    lane: other,
                    same_direction,
                } = side.beyond
                else {
                    continue;
                };
                let neighbour = &self.lanes[other as usize];
                let back = if same_direction == left {
                    neighbour.right
                } else {
                    neighbour.left
                };
                let named = Beyond::Lane {
                    lane: id as u32,
                    same_direction,
                };
                if back.beyond != named {
                    return Err(format!(
                        "lane {id}: lane {other} beside it does not have it beside itself"
                    ));
                }
            }
        }
        for (id, connector) in self.connectors.iter().enumerate() {
            let fail = |what: &str| Err(format!("junction path {id}: {what}"));
            if connector.junction >= junctions || connector.from >= lanes || connector.to >= lanes {
                return fail("its junction or a lane is not in the list");
            }
            if !line_ok(&connector.centre) || !(connector.width > 0.5 && connector.width < 10.0) {
                return fail("its centre line or width is unusable");
            }
            if matches!(connector.control, Control::Signal(group) if group >= groups) {
                return fail("its signal group is not in the list");
            }
            if let Control::Signal(group) = connector.control
                && self.groups[group as usize].junction != connector.junction
            {
                return fail("its signal group is not one of its junction's");
            }
        }
        for (id, junction) in self.junctions.iter().enumerate() {
            let fail = |what: &str| Err(format!("junction {id}: {what}"));
            if junction.area.len() < 3 || !junction.area.iter().all(point_ok) {
                return fail("its area needs three or more finite points");
            }
            let own = |c: &ConnectorId| {
                *c < connectors && self.connectors[*c as usize].junction == id as u32
            };
            if !junction.connectors.iter().all(own) {
                return fail("a path is not one of its own");
            }
            if !junction
                .conflicts
                .iter()
                .all(|[a, b]| a < b && own(a) && own(b))
            {
                return fail("a conflict names a path that is not its own, or not lower first");
            }
        }
        for (id, line) in self.stop_lines.iter().enumerate() {
            let group_ok = !matches!(line.kind, StopKind::Signal(group) if group >= groups);
            if line.lane >= lanes || !group_ok || !line.ends.iter().all(point_ok) {
                return Err(format!(
                    "stop line {id}: it names a lane or signal group not in the list"
                ));
            }
        }
        for (id, crossing) in self.crossings.iter().enumerate() {
            if !crossing.area.iter().all(point_ok) || crossing.lanes.iter().any(|l| *l >= lanes) {
                return Err(format!(
                    "crossing {id}: its area is unusable or a lane is not in the list"
                ));
            }
        }
        if self.groups.iter().any(|group| group.junction >= junctions) {
            return Err("a signal group names a junction not in the list".to_string());
        }
        for plan in &self.plans {
            let fits = |green: &Green| {
                green.group < groups
                    && self.groups[green.group as usize].junction == plan.junction
                    && green.from < green.to
                    && green.to <= plan.cycle_ticks
            };
            if let Some(green) = plan.greens.iter().find(|green| {
                green.group < groups
                    && plan.junction < junctions
                    && self.groups[green.group as usize].junction != plan.junction
            }) {
                return Err(format!(
                    "the signal plan of junction {}: its green names signal group {}, not one of the junction's",
                    plan.junction, green.group
                ));
            }
            if plan.junction >= junctions
                || plan.cycle_ticks == 0
                || plan.offset_ticks >= plan.cycle_ticks
                || plan.amber_ticks + plan.red_amber_ticks >= plan.cycle_ticks
                || !plan.greens.iter().all(fits)
            {
                return Err(format!(
                    "the signal plan of junction {} does not fit its cycle",
                    plan.junction
                ));
            }
            // Paths that cross or merge are never free together: a group's green and the amber after it, as windows on
            // the cycle (an amber may run past its end into the next cycle), do not meet a conflicting group's
            // (review of slice 3, round 2, F6).
            let cycle = plan.cycle_ticks;
            let windows = move |group: GroupId| {
                plan.greens
                    .iter()
                    .filter(move |g| g.group == group)
                    .map(move |g| (g.from, g.to - g.from + plan.amber_ticks))
            };
            let meet = |(a, la): (u32, u32), (b, lb): (u32, u32)| {
                (b + cycle - a) % cycle < la || (a + cycle - b) % cycle < lb
            };
            for [a, b] in &self.junctions[plan.junction as usize].conflicts {
                let control = |c: ConnectorId| self.connectors[c as usize].control;
                let (Control::Signal(ga), Control::Signal(gb)) = (control(*a), control(*b)) else {
                    continue;
                };
                if windows(ga).any(|x| windows(gb).any(|y| meet(x, y))) {
                    return Err(format!(
                        "the signal plan of junction {} gives the conflicting paths {a} and {b} green together",
                        plan.junction
                    ));
                }
            }
        }
        if self
            .heads
            .iter()
            .any(|head| head.group >= groups || !point_ok(&head.at) || !point_ok(&head.facing))
        {
            return Err("a signal head is unusable".to_string());
        }
        for (id, sign) in self.signs.iter().enumerate() {
            if sign.lane.is_some_and(|l| l >= lanes) || !point_ok(&sign.at) {
                return Err(format!(
                    "sign {id}: its lane is not in the list or its place is unusable"
                ));
            }
        }
        let polygon_ok = |polygon: &[Point]| polygon.len() >= 3 && polygon.iter().all(point_ok);
        if !self
            .zones
            .iter()
            .all(|zone| polygon_ok(&zone.area) && zone.limit_kmh > 0.0 && zone.limit_kmh < 200.0)
            || !self.areas.iter().all(|area| polygon_ok(&area.polygon))
        {
            return Err("a speed zone or area is unusable".to_string());
        }
        for (id, bay) in self.bays.iter().enumerate() {
            if !polygon_ok(&bay.area) || bay.lane >= lanes {
                return Err(format!(
                    "parking bay {id}: its area is unusable or its lane is not in the list"
                ));
            }
        }
        for route in &self.routes {
            if route.path.is_empty()
                || !route.path.iter().all(link_ok)
                || !route.end_s.is_finite()
                || !(route.start_s.is_finite() && route.start_s >= 0.0)
            {
                return Err(format!(
                    "the route \"{}\": a step is not in the list, or it starts or ends unusably",
                    route.name
                ));
            }
        }
        Ok(())
    }

    /// Every reference points to something of the referrer's own (review of slice 3, round 5, rule 3): a lane's
    /// successors and predecessors name it back, and so do the junction paths from and into it; a path's signal group
    /// is its junction's (checked with the ranges above), and a stop line's the junction its lane leads into; a
    /// crossing's lanes cross it; a sign or a bay stands beside its lane; a route's steps follow one another. The
    /// ranges are checked first.
    fn check_owners(&self) -> Result<(), String> {
        let lanes = &self.lanes;
        for (id, connector) in self.connectors.iter().enumerate() {
            let me = Link::Connector(id as u32);
            if !lanes[connector.from as usize].next.contains(&me)
                || !lanes[connector.to as usize].previous.contains(&me)
            {
                return Err(format!(
                    "junction path {id}: its lanes do not name it as their successor and predecessor"
                ));
            }
        }
        for (id, lane) in lanes.iter().enumerate() {
            let me = id as u32;
            for link in &lane.next {
                let named_back = match *link {
                    Link::Lane(next) => lanes[next as usize].previous.contains(&Link::Lane(me)),
                    Link::Connector(path) => self.connectors[path as usize].from == me,
                };
                if !named_back {
                    return Err(format!(
                        "lane {id}: its successor {link:?} does not come from it"
                    ));
                }
            }
            for link in &lane.previous {
                let named_back = match *link {
                    Link::Lane(before) => lanes[before as usize].next.contains(&Link::Lane(me)),
                    Link::Connector(path) => self.connectors[path as usize].to == me,
                };
                if !named_back {
                    return Err(format!(
                        "lane {id}: its predecessor {link:?} does not lead into it"
                    ));
                }
            }
        }
        // Connections meet where they say (review of slice 3, round 6, F2): a junction path starts where its lane
        // ends and ends where the next starts, a lane ends where the lane after it starts, and a stop line lies
        // across the end of its lane, each within `JOIN_M`.
        let meet = |a: Point, b: Point| {
            let (dx, dz) = (a[0] - b[0], a[1] - b[1]);
            (dx * dx + dz * dz).sqrt() <= JOIN_M
        };
        let end = |lane: LaneId| *lanes[lane as usize].centre.last().unwrap();
        let start = |lane: LaneId| lanes[lane as usize].centre[0];
        for (id, connector) in self.connectors.iter().enumerate() {
            if !meet(connector.centre[0], end(connector.from))
                || !meet(*connector.centre.last().unwrap(), start(connector.to))
            {
                return Err(format!(
                    "junction path {id}: its ends do not meet the end of lane {} and the start of lane {}",
                    connector.from, connector.to
                ));
            }
        }
        for (id, lane) in lanes.iter().enumerate() {
            for link in &lane.next {
                if let Link::Lane(next) = *link
                    && !meet(end(id as u32), start(next))
                {
                    return Err(format!(
                        "lane {id}: it does not end where its successor {next} starts"
                    ));
                }
            }
        }
        // A crossing is judged once. Its line must reach both lane edges, in either order:
        // even a line running along the lane can have the right midpoint.
        let mut has_line = vec![false; lanes.len()];
        for (id, line) in self.stop_lines.iter().enumerate() {
            let lane = &lanes[line.lane as usize];
            if has_line[line.lane as usize] {
                return Err(format!(
                    "stop line {id}: lane {} already has a line",
                    line.lane
                ));
            }
            has_line[line.lane as usize] = true;
            let [x, z] = end(line.lane);
            let [px, pz] = lane.centre[lane.centre.len() - 2];
            let (dx, dz) = (x - px, z - pz);
            let scale = lane.width / (2.0 * (dx * dx + dz * dz).sqrt());
            let left = [x + dz * scale, z - dx * scale];
            let right = [x - dz * scale, z + dx * scale];
            let [a, b] = line.ends;
            if !(meet(a, left) && meet(b, right) || meet(a, right) && meet(b, left)) {
                return Err(format!(
                    "stop line {id}: it does not lie across the end of lane {}",
                    line.lane
                ));
            }
            // One source for the signal of an approach (review of slice 3, round 6, F1): the line's kind is the
            // control of every path from its lane.
            let control = match line.kind {
                StopKind::Signal(group) => Control::Signal(group),
                StopKind::Stop => Control::Stop,
                StopKind::GiveWay => Control::GiveWay,
            };
            for link in &lane.next {
                if let Link::Connector(path) = *link
                    && self.connectors[path as usize].control != control
                {
                    return Err(format!(
                        "stop line {id}: it is {:?}, but junction path {path} from its lane is {:?}",
                        line.kind, self.connectors[path as usize].control
                    ));
                }
            }
        }
        for (id, line) in self.stop_lines.iter().enumerate() {
            let StopKind::Signal(group) = line.kind else {
                continue;
            };
            let into = self.lanes[line.lane as usize]
                .next
                .iter()
                .filter_map(|link| match link {
                    Link::Connector(path) => Some(self.connectors[*path as usize].junction),
                    Link::Lane(_) => None,
                })
                .collect::<Vec<_>>();
            if !into.contains(&self.groups[group as usize].junction) {
                return Err(format!(
                    "stop line {id}: its signal group {group} is not one of the junction its lane leads into"
                ));
            }
        }
        for (id, crossing) in self.crossings.iter().enumerate() {
            if crossing.lanes.is_empty() {
                return Err(format!("crossing {id}: it names no lane"));
            }
            for &lane in &crossing.lanes {
                let centre = &lanes[lane as usize].centre;
                let mut found = false;
                // Only the part under the crossing matters. A lane can bend elsewhere or end in the crossing.
                for pair in centre.windows(2) {
                    if !crosses(pair[0], pair[1], &crossing.area) {
                        continue;
                    }
                    found = true;
                    if !crossing_aligned(&crossing.area, pair[0], pair[1]) {
                        return Err(format!(
                            "crossing {id}: its first edge must run across lane {lane} and its last along it"
                        ));
                    }
                }
                if !found {
                    return Err(format!("crossing {id}: lane {lane} does not cross it"));
                }
            }
        }
        for (id, sign) in self.signs.iter().enumerate() {
            if let Some(lane) = sign.lane
                && gap(&self.lanes[lane as usize].centre, sign.at) > BESIDE_M
            {
                return Err(format!("sign {id}: lane {lane} is not beside it"));
            }
        }
        for (id, bay) in self.bays.iter().enumerate() {
            let middle = [
                bay.area.iter().map(|p| p[0]).sum::<f32>() / 4.0,
                bay.area.iter().map(|p| p[1]).sum::<f32>() / 4.0,
            ];
            if gap(&self.lanes[bay.lane as usize].centre, middle) > BESIDE_M {
                return Err(format!(
                    "parking bay {id}: lane {} is not beside it",
                    bay.lane
                ));
            }
        }
        for route in &self.routes {
            for (k, pair) in route.path.windows(2).enumerate() {
                let follows = match (pair[0], pair[1]) {
                    (Link::Lane(a), Link::Lane(b)) => {
                        lanes[a as usize].next.contains(&Link::Lane(b)) || self.beside(a, b)
                    }
                    (Link::Lane(a), Link::Connector(c)) => self.connectors[c as usize].from == a,
                    (Link::Connector(c), Link::Lane(b)) => self.connectors[c as usize].to == b,
                    (Link::Connector(_), Link::Connector(_)) => false,
                };
                if !follows {
                    return Err(format!(
                        "the route \"{}\": step {} does not follow step {k}",
                        route.name,
                        k + 1
                    ));
                }
            }
        }
        Ok(())
    }

    /// Whether lane `b` is beside lane `a` going the same way, across any number of such lanes.
    fn beside(&self, a: LaneId, b: LaneId) -> bool {
        for left in [true, false] {
            let mut at = a;
            for _ in 0..self.lanes.len() {
                let lane = &self.lanes[at as usize];
                match (if left { lane.left } else { lane.right }).beyond {
                    Beyond::Lane {
                        lane: next,
                        same_direction: true,
                    } => {
                        if next == b {
                            return true;
                        }
                        at = next;
                    }
                    _ => break,
                }
            }
        }
        false
    }
}

/// How near a sign or a parking bay stands to the centre line of the lane it is for.
pub const BESIDE_M: f32 = 12.0;

/// How near the ends of a connection must meet (a junction path and its lanes, lanes joined end to end, a stop line
/// and its lane's end).
pub const JOIN_M: f32 = 0.05;

/// The distance from `p` to the nearest point of `line`.
fn gap(line: &[Point], p: Point) -> f32 {
    line.windows(2)
        .map(|pair| {
            let (a, b) = (pair[0], pair[1]);
            let d = [b[0] - a[0], b[1] - a[1]];
            let length2 = d[0] * d[0] + d[1] * d[1];
            let t = (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / length2).clamp(0.0, 1.0);
            let q = [a[0] + d[0] * t - p[0], a[1] + d[1] * t - p[1]];
            (q[0] * q[0] + q[1] * q[1]).sqrt()
        })
        .fold(f32::MAX, f32::min)
}

/// Check both pairs of opposite edges against the lane, allowing for rounding of the corners (1 mm in 10 m).
fn crossing_aligned(&[a, b, c, d]: &[Point; 4], from: Point, to: Point) -> bool {
    let (x, z) = (to[0] - from[0], to[1] - from[1]);
    let parallel = |p: Point, q: Point, dx: f32, dz: f32| {
        let (u, v) = (q[0] - p[0], q[1] - p[1]);
        let error = dx * v - dz * u;
        error * error < 1e-8 * (dx * dx + dz * dz) * (u * u + v * v)
    };
    parallel(a, b, -z, x) && parallel(d, c, -z, x) && parallel(a, d, x, z) && parallel(b, c, x, z)
}

/// Whether the segment meets the crossing: an end inside, or an intersection with an edge.
fn crosses(a: Point, b: Point, area: &[Point; 4]) -> bool {
    if locate::inside(area, a) || locate::inside(area, b) {
        return true;
    }
    let side = |a: Point, b: Point, p: Point| {
        (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
    };
    (0..area.len()).any(|i| {
        let (c, d) = (area[i], area[(i + 1) % area.len()]);
        // Collinear segments have zero on both side tests even when far apart.
        (0..2).all(|k| a[k].min(b[k]) <= c[k].max(d[k]) && c[k].min(d[k]) <= a[k].max(b[k]))
            && side(a, b, c) * side(a, b, d) <= 0.0
            && side(c, d, a) * side(c, d, b) <= 0.0
    })
}

#[cfg(test)]
mod tests;
