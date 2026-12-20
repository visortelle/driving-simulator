//! Lane matching: which lane or junction path a point is on, how far along it and how far from its centre, and
//! whether a point is on the carriageway at all; the lanes joined end to end around a lane; the stop lines and the
//! junction paths ahead of a place, by one walk. A uniform grid of 8 m cells, built once, lists the centre-line
//! segments near each cell; a query reads one cell's list in a fixed order with plain arithmetic (no sine, no cosine),
//! so it answers the same on every device.
//!
//! The answers do not depend on how the lines are cut (review of slice 3, round 5, rule 1): a point is projected on
//! a whole centre line, and whether it lies before the line's start or after its end is decided for the line the
//! lanes joined end to end make, never for one stretch of it.

use serde::{Deserialize, Serialize};

use crate::{AreaKind, ConnectorId, GroupId, LaneId, Link, Network, Point, pack};

const CELL: f32 = 8.0;

/// Where a point is on a lane or junction path.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Location {
    pub on: Link,
    /// Metres along the centre line from its start.
    pub s: f32,
    /// Metres from the centre line, positive to the right of the direction of travel.
    pub offset: f32,
    /// The direction of travel there, a unit vector.
    pub direction: Point,
}

impl Location {
    /// Equally near, prefer the line with the point on its left, then the direction. Use the same
    /// order for two projections on one line and on separate pieces of it.
    fn match_key(&self) -> (f32, bool, Point) {
        (self.offset.abs(), self.offset >= 0.0, self.direction)
    }
}

/// A checked network, ready to be asked: the network itself, its fingerprint, and what is computed from it once.
#[derive(Debug)]
pub struct RoadMap {
    network: Network,
    fingerprint: u64,
    /// Per lane, then per junction path: the distance along the centre line at each of its points.
    lane_s: Vec<Vec<f32>>,
    connector_s: Vec<Vec<f32>>,
    /// Per lane: the stop line's index and how far the paint lies past the end, signed.
    line_at_end: Vec<Option<(u32, f32)>>,
    /// Per signal group: the plan that runs its light (an index into the network's), or none.
    plan_of_group: Vec<Option<u32>>,
    /// The grid: its south-west corner, size in cells, and per cell the segments near it, in a fixed order.
    origin: Point,
    columns: usize,
    rows: usize,
    cells: Vec<Vec<(Link, u32)>>,
}

impl RoadMap {
    /// Checks the network and builds what the queries need.
    pub fn new(network: Network) -> Result<RoadMap, String> {
        network.check()?;
        let fingerprint = pack::fingerprint(&network);
        let lengths = |line: &[Point]| {
            let mut s = vec![0.0f32];
            for pair in line.windows(2) {
                s.push(s[s.len() - 1] + distance(pair[0], pair[1]));
            }
            s
        };
        let lane_s: Vec<Vec<f32>> = network.lanes.iter().map(|l| lengths(&l.centre)).collect();
        let connector_s = network
            .connectors
            .iter()
            .map(|c| lengths(&c.centre))
            .collect();
        // Every segment with its half width, to size the grid and fill it.
        let mut segments: Vec<(Link, u32, Point, Point, f32)> = Vec::new();
        for (id, lane) in network.lanes.iter().enumerate() {
            for (i, pair) in lane.centre.windows(2).enumerate() {
                segments.push((
                    Link::Lane(id as u32),
                    i as u32,
                    pair[0],
                    pair[1],
                    lane.width / 2.0,
                ));
            }
        }
        for (id, connector) in network.connectors.iter().enumerate() {
            for (i, pair) in connector.centre.windows(2).enumerate() {
                let half = connector.width / 2.0;
                segments.push((Link::Connector(id as u32), i as u32, pair[0], pair[1], half));
            }
        }
        let (mut low, mut high) = ([f32::MAX; 2], [f32::MIN; 2]);
        for (_, _, a, b, half) in &segments {
            for axis in 0..2 {
                low[axis] = low[axis].min(a[axis].min(b[axis]) - half);
                high[axis] = high[axis].max(a[axis].max(b[axis]) + half);
            }
        }
        if segments.is_empty() {
            (low, high) = ([0.0; 2], [CELL; 2]);
        }
        let columns = ((high[0] - low[0]) / CELL) as usize + 1;
        let rows = ((high[1] - low[1]) / CELL) as usize + 1;
        let mut cells = vec![Vec::new(); columns * rows];
        for (link, i, a, b, half) in &segments {
            let cell = |x: f32, z: f32| {
                let column = (((x - low[0]) / CELL).max(0.0) as usize).min(columns - 1);
                let row = (((z - low[1]) / CELL).max(0.0) as usize).min(rows - 1);
                (column, row)
            };
            let (c0, r0) = cell(a[0].min(b[0]) - half, a[1].min(b[1]) - half);
            let (c1, r1) = cell(a[0].max(b[0]) + half, a[1].max(b[1]) + half);
            for row in r0..=r1 {
                for column in c0..=c1 {
                    cells[row * columns + column].push((*link, *i));
                }
            }
        }
        let mut line_at_end = vec![None; network.lanes.len()];
        for (index, line) in network.stop_lines.iter().enumerate() {
            let centre = &network.lanes[line.lane as usize].centre;
            let end = centre[centre.len() - 1];
            let prev = centre[centre.len() - 2];
            let [x, z] = line.ends[0];
            let shift = ((x - end[0]) * (end[0] - prev[0]) + (z - end[1]) * (end[1] - prev[1]))
                / distance(prev, end);
            line_at_end[line.lane as usize] = Some((index as u32, shift));
        }
        // A junction's light runs on the first plan listed for it; `check` has kept every junction in range.
        let mut plan_of_junction = vec![None; network.junctions.len()];
        for (index, plan) in network.plans.iter().enumerate() {
            plan_of_junction[plan.junction as usize].get_or_insert(index as u32);
        }
        let plan_of_group = network
            .groups
            .iter()
            .map(|group| plan_of_junction[group.junction as usize])
            .collect();
        Ok(RoadMap {
            network,
            fingerprint,
            lane_s,
            connector_s,
            line_at_end,
            plan_of_group,
            origin: low,
            columns,
            rows,
            cells,
        })
    }

    pub fn network(&self) -> &Network {
        &self.network
    }

    /// The network's content fingerprint (see `pack`).
    pub fn fingerprint(&self) -> u64 {
        self.fingerprint
    }

    /// The plan that runs `group`'s light, as an index into the network's plans: the first one listed for the
    /// group's junction, found once when the map is built. `None` where the junction has no plan.
    pub fn plan_of(&self, group: GroupId) -> Option<usize> {
        self.plan_of_group[group as usize].map(|index| index as usize)
    }

    /// The length of a lane's or junction path's centre line.
    pub fn length(&self, link: Link) -> f32 {
        let s = self.lengths(link);
        s[s.len() - 1]
    }

    fn lengths(&self, link: Link) -> &[f32] {
        match link {
            Link::Lane(id) => &self.lane_s[id as usize],
            Link::Connector(id) => &self.connector_s[id as usize],
        }
    }

    fn centre(&self, link: Link) -> &[Point] {
        match link {
            Link::Lane(id) => &self.network.lanes[id as usize].centre,
            Link::Connector(id) => &self.network.connectors[id as usize].centre,
        }
    }

    fn width(&self, link: Link) -> f32 {
        match link {
            Link::Lane(id) => self.network.lanes[id as usize].width,
            Link::Connector(id) => self.network.connectors[id as usize].width,
        }
    }

    /// The point `s` metres along a lane or junction path (clamped to its ends), and the direction there.
    pub fn point_at(&self, link: Link, s: f32) -> (Point, Point) {
        let (line, lengths) = (self.centre(link), self.lengths(link));
        let s = s.clamp(0.0, lengths[lengths.len() - 1]);
        let i = lengths
            .windows(2)
            .position(|pair| s <= pair[1])
            .unwrap_or(lengths.len() - 2);
        let (a, b) = (line[i], line[i + 1]);
        let length = lengths[i + 1] - lengths[i];
        let t = (s - lengths[i]) / length;
        let direction = [(b[0] - a[0]) / length, (b[1] - a[1]) / length];
        (
            [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t],
            direction,
        )
    }

    /// The lane whose band (within half its width of its centre line, between its ends) holds `p`: the nearest
    /// centre line wins, with ties decided by the bend, side and direction.
    pub fn locate_lane(&self, p: Point) -> Option<Location> {
        self.locate(p, |link| matches!(link, Link::Lane(_)))
    }

    /// The junction path whose band holds `p`, chosen the same way. Paths through one junction overlap, so this
    /// names one of them; `junction_at` names the junction.
    pub fn locate_connector(&self, p: Point) -> Option<Location> {
        self.locate(p, |link| matches!(link, Link::Connector(_)))
    }

    /// `p` against one lane or junction path: the nearest point of its whole centre line however far beside or beyond
    /// it (an end, if `p` lies beyond one), with the offset to it.
    pub fn project(&self, link: Link, p: Point) -> Location {
        let segments = 0..self.centre(link).len() - 1;
        self.nearest(link, p, segments)
            .expect("a centre line has a segment")
            .0
    }

    /// `p` against one lane or junction path, however far beside it: the nearest point of its whole centre line,
    /// unless that is its start with `p` before it, or its end with `p` after it.
    pub fn locate_on(&self, link: Link, p: Point) -> Option<Location> {
        let segments = 0..self.centre(link).len() - 1;
        match self.nearest(link, p, segments)? {
            (location, Past::Beside) => Some(location),
            _ => None,
        }
    }

    /// `p` against the line the lanes joined end to end around `lane` make (`run_around`, `reach` metres each way):
    /// its nearest point on any of them, unless `p` lies before that line's
    /// start or after its end. A corner of the car is measured this way against the lane under the car, wherever the
    /// lane is cut into stretches.
    pub fn locate_along(&self, lane: LaneId, p: Point, reach: f32) -> Option<Location> {
        let mut best: Option<Location> = None;
        for id in self.run_around(lane, reach) {
            let link = Link::Lane(id);
            let Some((location, beyond)) = self.nearest(link, p, 0..self.centre(link).len() - 1)
            else {
                continue;
            };
            if self.not_its_own(id, p, beyond, location.offset.abs()) {
                continue;
            }
            if best.is_none_or(|b| location.match_key() < b.match_key()) {
                best = Some(location);
            }
        }
        best
    }

    /// The lanes joined end to end with `lane` (plain continuations, no junction between), each way along every
    /// branch: `lane` first, then those ahead, then those behind, breadth first in the order the links name them. A
    /// lane is walked into while the lanes walked between it and `lane` are shorter than `reach` together, so the
    /// stretch of line covered does not depend on how the line is cut.
    pub fn run_around(&self, lane: LaneId, reach: f32) -> Vec<LaneId> {
        let mut run = vec![lane];
        for ahead in [true, false] {
            let links = |id: LaneId| {
                let data = &self.network.lanes[id as usize];
                if ahead { &data.next } else { &data.previous }
            };
            let mut queue: std::collections::VecDeque<(LaneId, f32)> =
                plain(links(lane)).map(|id| (id, 0.0)).collect();
            while let Some((id, walked)) = queue.pop_front() {
                if run.contains(&id) {
                    continue;
                }
                run.push(id);
                let walked = walked + self.length(Link::Lane(id));
                if walked < reach {
                    queue.extend(plain(links(id)).map(|next| (next, walked)));
                }
            }
        }
        run
    }

    /// The stop lines ahead of a place on a lane or junction path, along the lanes and paths that follow on every
    /// branch, with the distance to each along the way, out to `horizon` metres (review of slice 3, round 5, rule
    /// 2): each line once, at its shortest distance, nearest first (then the lower index). A line further than
    /// `horizon` along every branch is not listed.
    pub fn stop_lines_ahead(&self, from: &Location, horizon: f32) -> Vec<(u32, f32)> {
        // Paint just inside the horizon may belong to a lane ending just outside it.
        self.ahead(from.on, from.s, horizon + crate::JOIN_M, |lane, end| {
            let (index, shift) = self.line_at_end[lane as usize]?;
            let distance = end + shift;
            (0.0..=horizon)
                .contains(&distance)
                .then_some((index, distance))
        })
    }

    /// The junction paths ahead of the place `s` metres along `on` (a lane or a junction path), along the lanes and
    /// paths that follow on every branch, with the distance to where each begins, its line, out to `horizon` metres:
    /// each path once, at its shortest distance, nearest first (then the lower id). A path at `horizon` is listed, one
    /// further along every branch is not; the path the place is on is listed only where the way comes back to it.
    /// The walk is the stop lines' (rule 14 of the system model: one search for what lies ahead).
    pub fn paths_ahead(&self, on: Link, s: f32, horizon: f32) -> Vec<(ConnectorId, f32)> {
        self.ahead(on, s, horizon, |lane, end| {
            self.network.lanes[lane as usize]
                .next
                .iter()
                .filter_map(move |link| match *link {
                    Link::Connector(path) => Some((path, end)),
                    Link::Lane(_) => None,
                })
        })
    }

    /// Walk lane ends nearest first. All lengths are nonnegative, so the first time an end comes off the
    /// queue its distance is final. Each line or path belongs to just one such end (Network::check_owners).
    fn ahead<I: IntoIterator<Item = (u32, f32)>>(
        &self,
        on: Link,
        s: f32,
        horizon: f32,
        at_end: impl Fn(LaneId, f32) -> I,
    ) -> Vec<(u32, f32)> {
        let mut pending = WalkSet::Empty;
        let mut walked = WalkSet::Empty;
        let mut found = WalkSet::Empty;
        // A path has just one destination. Add its length before the lane's, keeping the f32 sums in order.
        let enqueue = |queue: &mut WalkSet, link, mut start: f32| {
            let lane = match link {
                Link::Lane(id) => id,
                Link::Connector(id) => {
                    start += self.length(link);
                    if start >= horizon {
                        return;
                    }
                    self.network.connectors[id as usize].to
                }
            };
            let end = start + self.length(Link::Lane(lane));
            if end <= horizon {
                queue.insert_at(lane, end);
            }
        };
        enqueue(&mut pending, on, -s);
        while let Some((lane, end)) = pending.pop_nearest() {
            if !walked.insert(u64::from(lane)) {
                continue;
            }
            for (index, distance) in at_end(lane, end) {
                // Paint can be offset from the lane end. A lane can also name the same path twice.
                found.insert_at(index, distance);
            }
            if end < horizon {
                for &next in &self.network.lanes[lane as usize].next {
                    enqueue(&mut pending, next, end);
                }
            }
        }
        std::iter::from_fn(|| found.pop_nearest()).collect()
    }

    fn locate(&self, p: Point, wanted: impl Fn(Link) -> bool) -> Option<Location> {
        let column = (p[0] - self.origin[0]) / CELL;
        let row = (p[1] - self.origin[1]) / CELL;
        if !(column >= 0.0 && row >= 0.0) {
            return None;
        }
        let (column, row) = (column as usize, row as usize);
        if column >= self.columns || row >= self.rows {
            return None;
        }
        let mut best: Option<Location> = None;
        // The cell lists the segments of each line together: each line is projected as a whole on those of its
        // segments near the cell, which hold its nearest point to `p` whenever that is within its band.
        for segments in self.cells[row * self.columns + column].chunk_by(|a, b| a.0 == b.0) {
            let link = segments[0].0;
            if !wanted(link) {
                continue;
            }
            let near = segments.iter().map(|&(_, i)| i as usize);
            let Some((location, beyond)) = self.nearest(link, p, near) else {
                continue;
            };
            let distance = location.offset.abs();
            let ends = match link {
                Link::Lane(id) => self.not_its_own(id, p, beyond, distance),
                Link::Connector(_) => beyond != Past::Beside,
            };
            if ends || distance > self.width(link) / 2.0 {
                continue;
            }
            if best.is_none_or(|b| location.match_key() < b.match_key()) {
                best = Some(location);
            }
        }
        best
    }

    /// Whether `p`, found `gap` metres from lane `lane`, before its start or after its end (`beyond`), is not that
    /// lane's: the lane begins or ends the line the lanes joined end to end make (no plain predecessor, or
    /// successor), or a lane joined to it there is nearer (it is that lane's, or beyond it). Outside a bend where two
    /// lanes meet, the bisector decides which claims it.
    fn not_its_own(&self, lane: LaneId, p: Point, beyond: Past, gap: f32) -> bool {
        let data = &self.network.lanes[lane as usize];
        let joined: Vec<LaneId> = match beyond {
            Past::Beside => return false,
            Past::Start => plain(&data.previous).collect(),
            Past::End => plain(&data.next).collect(),
        };
        joined.is_empty()
            || joined.iter().any(|&other| {
                let link = Link::Lane(other);
                let Some((at, past)) = self.nearest(link, p, 0..self.centre(link).len() - 1) else {
                    return false;
                };
                match (beyond, past) {
                    // Outside a bend, past the end of one and before the start of the next, both are as near: the
                    // line halving the bend decides (review of slice 3, round 6, F3).
                    (Past::End, Past::Start) => {
                        !Self::before_bend(&data.centre, self.centre(link), p)
                    }
                    (Past::Start, Past::End) => {
                        Self::before_bend(self.centre(link), &data.centre, p)
                    }
                    // Otherwise the other is as near or nearer: where they meet the place is the next lane's.
                    _ => at.offset.abs() <= gap,
                }
            })
    }

    /// Whether `p` lies before the line halving the bend where `a` ends and `b` begins.
    fn before_bend(a: &[Point], b: &[Point], p: Point) -> bool {
        let unit = |p: Point, q: Point| {
            let d = distance(p, q);
            [(q[0] - p[0]) / d, (q[1] - p[1]) / d]
        };
        let (d1, d2) = (unit(a[a.len() - 2], a[a.len() - 1]), unit(b[0], b[1]));
        let halving = [d1[0] + d2[0], d1[1] + d2[1]];
        (p[0] - b[0][0]) * halving[0] + (p[1] - b[0][1]) * halving[1] < 0.0
    }

    /// The nearest point on the segments in order, and whether that is the line's start with `p`
    /// before it or its end with `p` after it.
    fn nearest(
        &self,
        link: Link,
        p: Point,
        segments: impl Iterator<Item = usize>,
    ) -> Option<(Location, Past)> {
        let (line, lengths) = (self.centre(link), self.lengths(link));
        let last = line.len() - 2;
        // Where a lane goes on into another with no junction between, its end is the next one's start (half-open).
        let joined = match link {
            Link::Lane(id) => plain(&self.network.lanes[id as usize].next)
                .next()
                .is_some(),
            Link::Connector(_) => false,
        };
        let mut best: Option<(Location, Past)> = None;
        for i in segments {
            let (a, b) = (line[i], line[i + 1]);
            let length = lengths[i + 1] - lengths[i];
            let u = [(b[0] - a[0]) / length, (b[1] - a[1]) / length];
            let v = [p[0] - a[0], p[1] - a[1]];
            let along = v[0] * u[0] + v[1] * u[1];
            let t = along.clamp(0.0, length);
            // The ends exactly, so that two lanes joined there find the same point.
            let nearest = if t <= 0.0 {
                a
            } else if t >= length {
                b
            } else {
                [a[0] + u[0] * t, a[1] + u[1] * t]
            };
            let across = u[0] * v[1] - u[1] * v[0];
            let gap = distance(p, nearest);
            let beyond = if i == 0 && along < 0.0 {
                Past::Start
            } else if i == last && (along > length || (joined && along >= length)) {
                Past::End
            } else {
                Past::Beside
            };
            let location = Location {
                on: link,
                s: lengths[i] + t,
                offset: if across >= 0.0 { gap } else { -gap },
                direction: u,
            };
            if best.is_none_or(|(previous, _)| {
                // Both projections hit the same vertex. A cut here would use the bisector too.
                if i > 0 && t == 0.0 && previous.s == lengths[i] && previous.offset.abs() == gap {
                    !Self::before_bend(&line[..=i], &line[i..], p)
                } else {
                    location.match_key() < previous.match_key()
                }
            }) {
                best = Some((location, beyond));
            }
        }
        best
    }

    /// The junction whose area holds `p`.
    pub fn junction_at(&self, p: Point) -> Option<u32> {
        self.network
            .junctions
            .iter()
            .position(|junction| inside(&junction.area, p))
            .map(|i| i as u32)
    }

    /// Whether `p` is on the carriageway: on a lane or junction path, in a junction, a parking bay, a median or
    /// the training ground.
    pub fn on_carriageway(&self, p: Point) -> bool {
        self.locate_lane(p).is_some()
            || self.locate_connector(p).is_some()
            || self.junction_at(p).is_some()
            || self.network.bays.iter().any(|bay| inside(&bay.area, p))
            || self.network.areas.iter().any(|area| {
                matches!(area.kind, AreaKind::TrainingGround | AreaKind::Median)
                    && inside(&area.polygon, p)
            })
    }
}

/// A compressed binary radix tree for the walk's ids and ordered pairs. Each fork tests a lower bit than
/// its parent, so insertion and removal follow at most 64 forks. Each new key adds at most one fork.
/// Even including the ordering of results, time and space grow at most as the successor entries read.
#[derive(Default)]
enum WalkSet {
    #[default]
    Empty,
    One(u64),
    Fork {
        sample: u64,
        bit: u64,
        children: Box<[Self; 2]>,
    },
}

impl WalkSet {
    fn insert_at(&mut self, id: u32, distance: f32) {
        // Nonnegative distances have the order of their bits. At equal distance the lower index wins.
        self.insert((u64::from(distance.to_bits()) << 32) | u64::from(id));
    }

    fn insert(&mut self, key: u64) -> bool {
        let sample = match self {
            Self::Empty => {
                *self = Self::One(key);
                return true;
            }
            Self::One(old) if *old == key => return false,
            Self::One(old) => *old,
            Self::Fork {
                sample,
                bit,
                children,
            } => {
                // Only the bits above the fork are shared, even after the sample itself was removed.
                if (key ^ *sample).leading_zeros() >= bit.leading_zeros() {
                    return children[usize::from(key & *bit != 0)].insert(key);
                }
                *sample
            }
        };
        // The first differing bit separates this key from the entire old subtree.
        let bit = 1 << (63 - (key ^ sample).leading_zeros());
        let mut children = [std::mem::take(self), Self::One(key)];
        if key & bit == 0 {
            children.swap(0, 1);
        }
        *self = Self::Fork {
            sample,
            bit,
            children: Box::new(children),
        };
        true
    }

    fn pop_nearest(&mut self) -> Option<(u32, f32)> {
        match self {
            Self::Empty => None,
            Self::One(key) => {
                let pair = (*key as u32, f32::from_bits((*key >> 32) as u32));
                *self = Self::Empty;
                Some(pair)
            }
            Self::Fork { children, .. } => {
                let first = children[0].pop_nearest();
                if matches!(children[0], Self::Empty) {
                    *self = std::mem::take(&mut children[1]);
                }
                first
            }
        }
    }
}

/// Where a point lies against a centre line: beside it, before its start, or after its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Past {
    Beside,
    Start,
    End,
}

/// The lanes among `links`: plain continuations, not junction paths.
fn plain(links: &[Link]) -> impl Iterator<Item = LaneId> + '_ {
    links.iter().filter_map(|link| match link {
        Link::Lane(id) => Some(*id),
        Link::Connector(_) => None,
    })
}

fn distance(a: Point, b: Point) -> f32 {
    let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
    (dx * dx + dz * dz).sqrt()
}

/// Whether `p` is inside a simple polygon (even-odd rule).
pub(crate) fn inside(polygon: &[Point], p: Point) -> bool {
    let mut inside = false;
    let mut j = polygon.len() - 1;
    for i in 0..polygon.len() {
        let (a, b) = (polygon[i], polygon[j]);
        if (a[1] > p[1]) != (b[1] > p[1]) {
            let x = a[0] + (p[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1]);
            if p[0] < x {
                inside = !inside;
            }
        }
        j = i;
    }
    inside
}

/// Each fork goes 6 m straight or 10 m via a 3-4-5 bend, then rejoins for 2 m to the paint.
/// A path and the next approach add 2 m each. The last path closes the ring.
#[test]
fn the_walk_ahead_visits_each_lane_once_through_repeated_forks_and_merges() {
    use crate::{Beyond, Connector, Control, Junction, JunctionKind, Lane, Line, RoadKind, Side};
    use crate::{StopKind, StopLine, Turn};
    use Link::{Connector as Path, Lane as Road};
    use std::cell::Cell;

    let kerb = Side {
        line: Line::None,
        beyond: Beyond::Kerb,
    };
    let lane = |centre, previous, next| Lane {
        centre,
        width: 3.0,
        kind: RoadKind::Main,
        street: 0,
        speed_limit_kmh: None,
        left: kerb,
        right: kerb,
        previous,
        next,
        no_entry: false,
    };
    for seed in 0x5EED_2236u32..0x5EED_223A {
        for forks in [8, 64, 512] {
            let mut network = Network {
                streets: vec!["Ring".into()],
                ..Network::default()
            };
            for i in 0..forks {
                let a = 4 * i;
                let x = 12.0 * i as f32;
                let (start, end) = ([x, 0.0], [x + 6.0, 0.0]);
                let mut branches = vec![Road(a + 1), Road(a + 2)];
                if seed.rotate_right(i) & 1 != 0 {
                    branches.reverse();
                }
                let previous = vec![Path((i + forks - 1) % forks)];
                let branch = |centre| lane(centre, vec![Road(a)], vec![Road(a + 3)]);
                let line = x + 8.0;
                network.lanes.extend([
                    lane(vec![[x - 2.0, 0.0], start], previous, branches.clone()),
                    branch(vec![start, [x + 3.0, 4.0], end]),
                    branch(vec![start, end]),
                    // A checked network can name the same path twice.
                    lane(vec![end, [line, 0.0]], branches, vec![Path(i), Path(i)]),
                ]);
                network.stop_lines.push(StopLine {
                    lane: a + 3,
                    kind: StopKind::Stop,
                    ends: [[line, -1.5], [line, 1.5]],
                });
                let next = (i + 1) % forks;
                network.connectors.push(Connector {
                    junction: i,
                    from: a + 3,
                    to: 4 * next,
                    centre: vec![[line, 0.0], [12.0 * next as f32 - 2.0, 0.0]],
                    width: 3.0,
                    turn: Turn::Straight,
                    control: Control::Stop,
                });
                network.junctions.push(Junction {
                    kind: JunctionKind::Crossing,
                    area: vec![[line, -2.0], [line + 2.0, 0.0], [line, 2.0]],
                    connectors: vec![i],
                    conflicts: vec![],
                });
            }
            let map = RoadMap::new(network).unwrap_or_else(|e| panic!("seed {seed:#x}: {e}"));
            let at = map.project(Road(0), [-1.0, 0.0]);
            let visited = vec![Cell::new(false); map.network.lanes.len()];
            map.ahead(at.on, at.s, f32::INFINITY, |lane, _| {
                assert!(
                    !visited[lane as usize].replace(true),
                    "seed {seed:#x}, {forks} forks, lane {lane} visited again"
                );
                None
            });
            assert!(visited.iter().all(Cell::get), "seed {seed:#x}");
            let expected: Vec<_> = (0..forks).map(|i| (i, 9.0 + 12.0 * i as f32)).collect();
            let horizon = expected.last().unwrap().1;
            assert_eq!(
                map.paths_ahead(at.on, at.s, horizon),
                expected,
                "seed {seed:#x}"
            );
            assert_eq!(
                map.stop_lines_ahead(&at, horizon),
                expected,
                "seed {seed:#x}"
            );
        }
    }
}
