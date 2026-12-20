//! What the traffic works out once from the road network, the rules' profile and its data, before its first step,
//! and only reads while it drives (`TrafficMap`): the give-way table over every pair of conflicting paths (`GiveWay`,
//! rule 5 of the traffic's design in `traffic.rs`), the entry lanes and their arrivals, the lanes an arrival may take
//! at each entry (T-2229), each lane's limit and way out,
//! each junction path's curve speed, the amber times and the stretches the pedestrian crossings cover; and the room
//! after every junction and crossing, without which a driver could wait for ever, so the world is refused when it is
//! loaded. `Footprint`, a box on the ground, is what the map and the step both measure with.
//!
//! Below the traffic: it uses the road network, the rules' profile and the traffic's data, never the step
//! (`tests/traffic_modules.rs`, T-2230).

use road_network::{
    Beyond, ConnectorId, Control, GroupId, LaneId, Link, Point, RoadKind, RoadMap, Turn,
};

use crate::profile::{DrivingSide, Profile};
use crate::traffic_data::TrafficConfig;

const DT: f64 = crate::DT as f64;

/// A box on the ground: its four corners in order, front left first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Footprint {
    pub corners: [Point; 4],
}

impl Footprint {
    /// The box centred at `centre`, its length along `heading` (a unit vector).
    pub fn new(centre: Point, heading: Point, width: f64, length: f64) -> Footprint {
        let (hw, hl) = ((width / 2.0) as f32, (length / 2.0) as f32);
        let r = [-heading[1], heading[0]];
        let corner = |a: f32, b: f32| {
            [
                centre[0] + heading[0] * hl * a + r[0] * hw * b,
                centre[1] + heading[1] * hl * a + r[1] * hw * b,
            ]
        };
        Footprint {
            corners: [
                corner(1.0, -1.0),
                corner(1.0, 1.0),
                corner(-1.0, 1.0),
                corner(-1.0, -1.0),
            ],
        }
    }

    /// Whether the two boxes come closer than `margin` (they overlap by more than `-margin`, if it is negative): the
    /// separating-axis test over the four edge directions.
    pub fn overlaps(&self, other: &Footprint, margin: f32) -> bool {
        let axis = |cs: &[Point; 4], k: usize| {
            let (a, b) = (cs[k], cs[(k + 1) % 4]);
            [b[0] - a[0], b[1] - a[1]]
        };
        for axis in [
            axis(&self.corners, 0),
            axis(&self.corners, 1),
            axis(&other.corners, 0),
            axis(&other.corners, 1),
        ] {
            let length = (axis[0] * axis[0] + axis[1] * axis[1]).sqrt();
            if length == 0.0 {
                continue;
            }
            let project = |cs: &[Point; 4]| {
                let ds = cs.map(|p| (p[0] * axis[0] + p[1] * axis[1]) / length);
                (
                    ds.iter().copied().fold(f32::MAX, f32::min),
                    ds.iter().copied().fold(f32::MIN, f32::max),
                )
            };
            let ((a0, a1), (b0, b1)) = (project(&self.corners), project(&other.corners));
            if a1 + margin <= b0 || b1 + margin <= a0 {
                return false;
            }
        }
        true
    }

    pub(crate) fn middle(&self) -> Point {
        let c = &self.corners;
        [(c[0][0] + c[2][0]) / 2.0, (c[0][1] + c[2][1]) / 2.0]
    }

    /// Points spread over the box: a grid of 9 along by 5 across.
    pub(crate) fn samples(&self) -> Vec<Point> {
        let c = &self.corners;
        let mut points = Vec::with_capacity(45);
        for i in 0..=8 {
            let t = i as f32 / 8.0;
            let left = [
                c[0][0] + (c[3][0] - c[0][0]) * t,
                c[0][1] + (c[3][1] - c[0][1]) * t,
            ];
            let right = [
                c[1][0] + (c[2][0] - c[1][0]) * t,
                c[1][1] + (c[2][1] - c[1][1]) * t,
            ];
            for j in 0..=4 {
                let u = j as f32 / 4.0;
                points.push([
                    left[0] + (right[0] - left[0]) * u,
                    left[1] + (right[1] - left[1]) * u,
                ]);
            }
        }
        points
    }
}

/// Who gives way at a pair of conflicting paths (rule 5), as seen from one of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Yield {
    /// This path gives way to the other.
    Me,
    /// The other gives way to this one.
    Other,
    /// Neither has priority: signals keep them apart in time, or the one nearer in time goes, and the standoff rule
    /// settles a tie.
    Neither,
}

/// The give-way table: for every junction path, the paths it conflicts with and who gives way, worked out once from
/// the network and the rules profile. The other drivers read it; the fault engine will read the same table.
#[derive(Clone, Debug, PartialEq)]
pub struct GiveWay {
    pairs: Vec<Vec<(ConnectorId, Yield)>>,
}

impl GiveWay {
    pub fn new(map: &RoadMap, profile: &Profile) -> GiveWay {
        let network = map.network();
        let mut pairs = vec![Vec::new(); network.connectors.len()];
        let rank = |control: Control| match control {
            Control::Signal(_) => 3,
            Control::Priority => 2,
            Control::Uncontrolled => 1,
            Control::GiveWay | Control::Stop => 0,
        };
        // The direction a path comes from (its lane's end) and where it turns.
        let arriving = |c: ConnectorId| {
            let path = &network.connectors[c as usize];
            map.point_at(Link::Lane(path.from), map.length(Link::Lane(path.from)))
                .1
        };
        let across = match profile.driving_side {
            DrivingSide::Right => Turn::Left,
            DrivingSide::Left => Turn::Right,
        };
        for junction in &network.junctions {
            for &[a, b] in &junction.conflicts {
                let (pa, pb) = (
                    &network.connectors[a as usize],
                    &network.connectors[b as usize],
                );
                let who = if matches!(pa.control, Control::Signal(_))
                    && matches!(pb.control, Control::Signal(_))
                {
                    Yield::Neither
                } else if rank(pa.control) != rank(pb.control) {
                    if rank(pa.control) < rank(pb.control) {
                        Yield::Me
                    } else {
                        Yield::Other
                    }
                } else {
                    let (da, db) = (arriving(a), arriving(b));
                    let facing = da[0] * db[0] + da[1] * db[1];
                    // b comes from a's right if it travels toward a's left.
                    let left_of_a = [da[1], -da[0]];
                    let from_right = db[0] * left_of_a[0] + db[1] * left_of_a[1];
                    if facing < -0.7 {
                        // Oncoming: the turn across the other stream gives way.
                        match (pa.turn == across, pb.turn == across) {
                            (true, false) => Yield::Me,
                            (false, true) => Yield::Other,
                            _ => Yield::Neither,
                        }
                    } else if from_right.abs() > 0.7 {
                        // Crossing: priority from the right in a right-hand profile, from the left in a left-hand one.
                        let b_on_priority_side = match profile.driving_side {
                            DrivingSide::Right => from_right > 0.0,
                            DrivingSide::Left => from_right < 0.0,
                        };
                        if b_on_priority_side {
                            Yield::Me
                        } else {
                            Yield::Other
                        }
                    } else {
                        Yield::Neither
                    }
                };
                pairs[a as usize].push((b, who));
                pairs[b as usize].push((
                    a,
                    match who {
                        Yield::Me => Yield::Other,
                        Yield::Other => Yield::Me,
                        Yield::Neither => Yield::Neither,
                    },
                ));
            }
        }
        GiveWay { pairs }
    }

    /// The paths `path` conflicts with, and who gives way.
    pub fn conflicts(&self, path: ConnectorId) -> &[(ConnectorId, Yield)] {
        &self.pairs[path as usize]
    }
}

/// What the traffic computes once from the network, the profile and its data: not part of the state.
#[derive(Debug)]
pub struct TrafficMap {
    pub giveway: GiveWay,
    /// The lanes where vehicles arrive, ordered by where they start, with their arrivals per hour.
    pub(crate) entries: Vec<(LaneId, f64)>,
    /// The lanes an arrival may take (T-2229): per group of entries side by side going the same way, its entries in
    /// the entries' order. An arrival takes the one its route needs.
    pub(crate) candidates: Vec<Vec<LaneId>>,
    /// Per entry: its group in `candidates`.
    pub(crate) entry_candidates: Vec<u32>,
    /// Per lane: the entry it is, if it is one.
    pub(crate) entry_of: Vec<Option<u32>>,
    /// Per lane: how many junctions to the nearest way out (u32::MAX: none).
    pub(crate) to_exit: Vec<u32>,
    /// Per lane: its limit, m/s.
    pub(crate) limit: Vec<f64>,
    /// Per junction path: the speed its curve allows, m/s.
    pub(crate) curve: Vec<f64>,
    /// Per signal group: how long its amber lasts, s.
    pub(crate) amber_s: Vec<f64>,
    /// Per lane: the stretches of it a pedestrian crossing covers, from and to (m along it).
    pub(crate) crossings: Vec<Vec<(f64, f64)>>,
}

impl TrafficMap {
    /// Refuses a network on which a driver would wait for ever (`room_after_every_junction_and_crossing`).
    pub fn new(
        map: &RoadMap,
        profile: &Profile,
        config: &TrafficConfig,
    ) -> Result<TrafficMap, String> {
        config.check()?;
        room_after_every_junction_and_crossing(map, config)?;
        let network = map.network();
        let lanes = network.lanes.len();
        let per_hour = |kind: RoadKind| match kind {
            RoadKind::Main => config.arrivals.main_per_hour,
            RoadKind::Side => config.arrivals.side_per_hour,
            RoadKind::Access => config.arrivals.access_per_hour,
        };
        let mut entries: Vec<(LaneId, f64)> = (0..lanes)
            .filter(|&id| network.lanes[id].previous.is_empty())
            .map(|id| (id as LaneId, per_hour(network.lanes[id].kind)))
            .filter(|&(_, flow)| flow > 0.0)
            .collect();
        entries.sort_by(|a, b| {
            let (p, q) = (
                network.lanes[a.0 as usize].centre[0],
                network.lanes[b.0 as usize].centre[0],
            );
            p[0].total_cmp(&q[0]).then(p[1].total_cmp(&q[1]))
        });
        // The lanes an arrival may take (T-2229): the entries beside each entry going the same way, across any number of
        // them, with itself, in the entries' order; the entries of a group share one list. Lanes beside each other
        // name each other (the network's check), so every entry of a group finds the same group.
        let mut entry_of = vec![None; lanes];
        for (e, &(lane, _)) in entries.iter().enumerate() {
            entry_of[lane as usize] = Some(e as u32);
        }
        let mut candidates: Vec<Vec<LaneId>> = Vec::new();
        let mut entry_candidates = vec![u32::MAX; entries.len()];
        for e in 0..entries.len() {
            if entry_candidates[e] != u32::MAX {
                continue;
            }
            let mut group = vec![entries[e].0];
            let mut k = 0;
            while k < group.len() {
                let lane = &network.lanes[group[k] as usize];
                for side in [lane.left, lane.right] {
                    if let Beyond::Lane {
                        lane: other,
                        same_direction: true,
                    } = side.beyond
                        && entry_of[other as usize].is_some()
                        && !group.contains(&other)
                    {
                        group.push(other);
                    }
                }
                k += 1;
            }
            group.sort_by_key(|&lane| entry_of[lane as usize]);
            for &lane in &group {
                entry_candidates[entry_of[lane as usize].unwrap() as usize] =
                    candidates.len() as u32;
            }
            candidates.push(group);
        }
        // Junctions to the nearest way out: a lane with nothing after it, other than the link to the training ground.
        let mut to_exit = vec![u32::MAX; lanes];
        for (id, lane) in network.lanes.iter().enumerate() {
            if lane.next.is_empty() && lane.kind != RoadKind::Access {
                to_exit[id] = 0;
            }
        }
        for _ in 0..lanes {
            let mut changed = false;
            for (id, lane) in network.lanes.iter().enumerate() {
                if lane.kind == RoadKind::Access {
                    continue;
                }
                for link in &lane.next {
                    let through = match *link {
                        Link::Lane(next) => to_exit[next as usize],
                        Link::Connector(c) => {
                            to_exit[network.connectors[c as usize].to as usize].saturating_add(1)
                        }
                    };
                    if through < to_exit[id] {
                        to_exit[id] = through;
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
        let limit = network
            .lanes
            .iter()
            .map(|lane| f64::from(profile.limit_kmh(lane)) / 3.6)
            .collect();
        // The radius of the circle through a path's ends and middle: plain arithmetic.
        let radius: Vec<f64> = (0..network.connectors.len())
            .map(|c| {
                let link = Link::Connector(c as ConnectorId);
                let length = map.length(link);
                let a = map.point_at(link, 0.0).0;
                let m = map.point_at(link, length / 2.0).0;
                let b = map.point_at(link, length).0;
                let side = |p: Point, q: Point| {
                    let (dx, dz) = (f64::from(q[0] - p[0]), f64::from(q[1] - p[1]));
                    (dx * dx + dz * dz).sqrt()
                };
                let area2 = (f64::from(m[0] - a[0]) * f64::from(b[1] - a[1])
                    - f64::from(m[1] - a[1]) * f64::from(b[0] - a[0]))
                .abs();
                if area2 < 1e-3 {
                    f64::INFINITY
                } else {
                    side(a, m) * side(m, b) * side(a, b) / (2.0 * area2)
                }
            })
            .collect();
        let curve = radius
            .iter()
            .map(|&r| (config.driver.curve_lateral_mps2 * r).sqrt())
            .collect();
        let amber_s = (0..network.groups.len())
            .map(|group| {
                map.plan_of(group as GroupId)
                    .map_or(0.0, |i| f64::from(network.plans[i].amber_ticks) * DT)
            })
            .collect();
        // A crossing's stretch of each lane it covers (`stretch`).
        let mut crossings = vec![Vec::new(); lanes];
        for crossing in &network.crossings {
            for &lane in &crossing.lanes {
                crossings[lane as usize].extend(stretch(map, crossing, lane));
            }
        }
        // The driver joins touching spans in travel order, which can run either way through the network's list.
        for spans in &mut crossings {
            spans.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
        Ok(TrafficMap {
            giveway: GiveWay::new(map, profile),
            entries,
            candidates,
            entry_candidates,
            entry_of,
            to_exit,
            limit,
            curve,
            amber_s,
            crossings,
        })
    }
}

/// The stretch of `lane` that `crossing` covers, from and to (m along it): its corners projected on the whole lane,
/// kept within it, so a lane cut across the crossing gives each piece its part (slice 3's rule 1). None where that
/// leaves nothing.
fn stretch(map: &RoadMap, crossing: &road_network::Crossing, lane: LaneId) -> Option<(f64, f64)> {
    let link = Link::Lane(lane);
    let along: Vec<f64> = crossing
        .area
        .iter()
        .map(|p| f64::from(map.project(link, *p).s))
        .collect();
    let from = along.iter().copied().fold(f64::MAX, f64::min);
    let to = along.iter().copied().fold(f64::MIN, f64::max);
    (from < to).then_some((from, to))
}

/// How much more than the room a vehicle needs the set-up check asks for (`room_after_every_junction_and_crossing`): a
/// margin of arithmetic, not a driver's number. The check sums the links' f32 lengths in the road network's walk, the
/// running traffic the same lengths in f64 along a route (`room_after`, `free_beyond`). Each f32 sum rounds by at most
/// half a unit in its last place, under a micrometre below 32 m: a millimetre covers a thousand, a link every 3 cm.
pub(crate) const ROUNDING_M: f64 = 1e-3;

/// Keeps the rule of the room after a junction or a crossing (review of slice 4, round 2, F6) from holding a driver for
/// ever: a world in which it would is refused when its traffic is set up, naming the place, as a network the
/// simulation could not read is refused (rule 15 of the system model).
///
/// A driver enters a junction or a crossing only with room after it for its length and gap, up to the first line where
/// it may have to stop (`room_after`, `free_beyond`, `through`; after a crossing, a line at exactly that room holds
/// it). So a line it may have to stop at whatever the time (`may_stop_any_time`) is refused no further behind the end of
/// a junction path or a crossing's far edge than the data's longest vehicle, its drivers' largest gap (rule 23) and
/// `ROUNDING_M`. The lines are the junction paths the road network finds ahead on every branch however the lanes are
/// cut (`RoadMap::paths_ahead`, rules 13 and 14): more ways than a route takes, so none is missed.
///
/// A signal's line within the room is left out on purpose: a driver goes on when it turns green. Only lights whose
/// greens never overlap would hold it for ever, and this check does not look for them.
fn room_after_every_junction_and_crossing(
    map: &RoadMap,
    config: &TrafficConfig,
) -> Result<(), String> {
    let network = map.network();
    let longest = config
        .kinds
        .iter()
        .map(|kind| kind.length_m)
        .fold(0.0, f64::max);
    let gap = config.driver.min_gap_m[1];
    // A line this close or closer is refused.
    let limit = longest + gap + ROUNDING_M;
    let needs = format!(
        "a vehicle needs more than {limit:.3} m there (the longest vehicle of {}, {longest:.2} m, the largest gap of \
         its drivers, {gap:.2} m, and {ROUNDING_M} m for the rounding of the sums)",
        config.id()
    );
    let line = |p: ConnectorId| {
        let path = &network.connectors[p as usize];
        let what = match path.control {
            Control::Stop => "the stop line",
            Control::GiveWay => "the give-way line",
            _ => "the line with no sign",
        };
        format!(
            "{what} where lane {} meets junction {}",
            path.from, path.junction
        )
    };
    // The nearest line within the limit that a driver may have to stop at whatever the time. The walk's f32 horizon
    // misses no f32 distance within the limit (none lies between the two); one just beyond is left out here.
    let within = |on: Link, s: f64| {
        map.paths_ahead(on, s as f32, limit as f32)
            .into_iter()
            .map(|(p, d)| (p, f64::from(d)))
            .find(|&(p, d)| d <= limit && may_stop_any_time(network.connectors[p as usize].control))
    };
    for (c, path) in network.connectors.iter().enumerate() {
        if let Some((p, room)) = within(Link::Lane(path.to), 0.0) {
            return Err(format!(
                "junction {}: {} is {room:.3} m after the end of its path {c}; {needs}, so a driver could wait for \
                 ever to enter junction {}",
                path.junction,
                line(p),
                path.junction
            ));
        }
    }
    for (x, crossing) in network.crossings.iter().enumerate() {
        // From its far edge on each lane it covers, the nearest line: a crossing cut into pieces is measured from the
        // last, where it ends however the lane is cut.
        let mut nearest: Option<(LaneId, ConnectorId, f64)> = None;
        for &lane in &crossing.lanes {
            if let Some((_, to)) = stretch(map, crossing, lane)
                && let Some((p, room)) = within(Link::Lane(lane), to)
                && nearest.is_none_or(|(_, _, r)| room < r)
            {
                nearest = Some((lane, p, room));
            }
        }
        if let Some((lane, p, room)) = nearest {
            return Err(format!(
                "crossing {x}: {} is {room:.3} m after its far edge on lane {lane}; {needs}, so a driver could wait \
                 for ever to go over crossing {x}",
                line(p)
            ));
        }
    }
    Ok(())
}

/// Whether the line of a path under `control` is one a driver may have to stop at whatever the time: a stop sign, a
/// give-way line, a line where no sign gives priority. A road with priority is gone through; a signal's line depends on
/// its light (`through`).
pub(crate) fn may_stop_any_time(control: Control) -> bool {
    match control {
        Control::Stop | Control::GiveWay | Control::Uncontrolled => true,
        Control::Priority | Control::Signal(_) => false,
    }
}
