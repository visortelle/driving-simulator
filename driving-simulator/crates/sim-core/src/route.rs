//! A fixed route on the road network, as an exercise follows it: the lanes it takes in order (with the junction
//! path between two of them), how far along it the car has come, whether it has left it, where it ends, and the
//! examiner's next instruction. Progress counts lanes, not junction paths: a car that crosses a junction wide of its
//! path is still on the route when it comes out in the right lane, and a car in a lane beside the route's (the
//! same street and direction) is on the route too. Nothing here depends on how the lanes are cut into stretches
//! (review of slice 3, round 5, rule 1): how far the car may get ahead of its step is counted in junctions, and the
//! end is reached by the distance to it along the route.

use road_network::{
    Beyond, ConnectorId, Control, JunctionKind, LaneId, Link, Location, Network, Point, RoadMap,
    Turn,
};

/// Before the end of the route, the car finishes by standing still within this many metres of its end point.
pub const FINISH_ZONE_M: f32 = 15.0;

/// A route of the network, ready to follow.
#[derive(Clone, Debug, PartialEq)]
pub struct RoutePlan {
    /// The lanes in order; progress is an index into them.
    pub lanes: Vec<LaneId>,
    /// After each lane, the junction path to the next one (none for a plain continuation, and after the last).
    pub paths: Vec<Option<ConnectorId>>,
    /// The end point: this far along the last lane.
    pub end_s: f32,
}

/// What the examiner says next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Instruction {
    /// At the junction ahead, `distance_m` away: a turn (or straight on) under its control, or, where the road
    /// bends, follow it.
    Junction {
        turn: Turn,
        control: Control,
        bend: bool,
        distance_m: f32,
    },
    /// No junction left: pull up at the end, `distance_m` away.
    End { distance_m: f32 },
}

impl Instruction {
    /// The key of its words in the texts file: `route.<left|right|straight>.<signal|stop|give_way|junction>`,
    /// `route.bend` or `route.end`.
    pub fn key(&self) -> String {
        match *self {
            Instruction::Junction { bend: true, .. } => "route.bend".to_string(),
            Instruction::Junction { turn, control, .. } => {
                let turn = match turn {
                    Turn::Left => "left",
                    Turn::Right => "right",
                    Turn::Straight => "straight",
                };
                let control = match control {
                    Control::Signal(_) => "signal",
                    Control::Stop => "stop",
                    Control::GiveWay => "give_way",
                    Control::Priority | Control::Uncontrolled => "junction",
                };
                format!("route.{turn}.{control}")
            }
            Instruction::End { .. } => "route.end".to_string(),
        }
    }

    pub fn distance_m(&self) -> f32 {
        match *self {
            Instruction::Junction { distance_m, .. } | Instruction::End { distance_m } => {
                distance_m
            }
        }
    }
}

impl RoutePlan {
    /// The route called `name`, or none if the network has no such route or it has no lane.
    pub fn new(map: &RoadMap, name: &str) -> Option<RoutePlan> {
        let route = map
            .network()
            .routes
            .iter()
            .find(|route| route.name == name)?;
        let mut lanes = Vec::new();
        let mut paths: Vec<Option<ConnectorId>> = Vec::new();
        for link in &route.path {
            match *link {
                Link::Lane(lane) => {
                    lanes.push(lane);
                    paths.push(None);
                }
                Link::Connector(path) => {
                    if let Some(last) = paths.last_mut() {
                        *last = Some(path);
                    }
                }
            }
        }
        (!lanes.is_empty()).then_some(RoutePlan {
            lanes,
            paths,
            end_s: route.end_s,
        })
    }

    pub fn last(&self) -> usize {
        self.lanes.len() - 1
    }

    /// The step the car is on after it was on `step`, its middle now on `lane`: the first step that `lane` counts as
    /// (the same lane, or one beside it the same way) from `step` up to the next junction and the lanes after it up
    /// to the one beyond, or none when it is off the route.
    pub fn advance(&self, map: &RoadMap, step: usize, lane: LaneId) -> Option<usize> {
        let network = map.network();
        let mut junctions = 0;
        for k in step..self.lanes.len() {
            if beside_or_same(network, self.lanes[k], lane) {
                return Some(k);
            }
            if self.paths[k].is_some() {
                junctions += 1;
                if junctions == 2 {
                    return None;
                }
            }
        }
        // The first tick out of the last junction can already be on a piece past the end.
        // The same two-junction limit above applies to the whole finish zone.
        self.past_end(map, lane).map(|_| self.last())
    }

    /// For a lane joined end to end after the last lane (or beside such a lane), how far its start lies past the
    /// route's end, while that is within the finish zone.
    fn past_end(&self, map: &RoadMap, lane: LaneId) -> Option<f32> {
        use std::cmp::Reverse;
        use std::collections::{BTreeSet, BinaryHeap};

        let network = map.network();
        let last = self.lanes[self.last()];
        let remaining = map.length(Link::Lane(last)) - self.end_s;
        if remaining > FINISH_ZONE_M || beside_or_same(network, last, lane) {
            return None;
        }
        // Visit lane ends nearest first, once each, even at forks that rejoin or loop.
        // Non-negative distances from the last lane's end have the same order as their bits.
        let mut pending = BinaryHeap::from([Reverse((0u32, last))]);
        let mut visited = BTreeSet::new();
        while let Some(Reverse((bits, at))) = pending.pop() {
            let walked = f32::from_bits(bits);
            let start = remaining + walked;
            if start > FINISH_ZONE_M {
                break;
            }
            if !visited.insert(at) {
                continue;
            }
            for &link in &network.lanes[at as usize].next {
                let Link::Lane(next) = link else { continue };
                if beside_or_same(network, next, lane) {
                    return Some(start);
                }
                pending.push(Reverse(((walked + map.length(link)).to_bits(), next)));
            }
        }
        None
    }

    /// Whether a car standing at `location` on step `step` has reached the end: past the last junction, and within
    /// `FINISH_ZONE_M` of the end along the route.
    pub fn at_end(&self, map: &RoadMap, step: usize, location: &Location) -> bool {
        if let (true, Link::Lane(lane)) = (step == self.last(), location.on)
            && let Some(start) = self.past_end(map, lane)
        {
            return start + location.s <= FINISH_ZONE_M;
        }
        !self.paths[step..self.last()].iter().any(Option::is_some)
            && self.to_end(map, step, location.s).abs() <= FINISH_ZONE_M
    }

    /// The distance along the route from `s` metres along step `step` to the end: the lanes from that step on, a
    /// move into the lane beside counted once (it stays on the same stretch).
    fn to_end(&self, map: &RoadMap, step: usize, s: f32) -> f32 {
        let network = map.network();
        let mut distance = -s;
        for k in step..self.last() {
            if !self.changes_lane(network, k) {
                distance += map.length(Link::Lane(self.lanes[k]));
            }
        }
        distance + self.end_s
    }

    /// Whether the route moves from step `k` into the lane beside, on the same stretch.
    fn changes_lane(&self, network: &Network, k: usize) -> bool {
        self.paths[k].is_none()
            && self
                .lanes
                .get(k + 1)
                .is_some_and(|&next| beside_or_same(network, self.lanes[k], next))
    }

    /// The next instruction for a car on step `step`, `s` metres along that step's lane (or the lane beside it).
    pub fn instruction(&self, map: &RoadMap, step: usize, s: f32) -> Instruction {
        let network = map.network();
        let mut distance = -s;
        for k in step..self.lanes.len() {
            // A move into the lane beside (before a turn from it) stays on the same stretch: counted once.
            if self.changes_lane(network, k) {
                continue;
            }
            distance += map.length(Link::Lane(self.lanes[k]));
            if let Some(id) = self.paths[k] {
                let path = &network.connectors[id as usize];
                return Instruction::Junction {
                    turn: path.turn,
                    control: path.control,
                    bend: network.junctions[path.junction as usize].kind == JunctionKind::Bend,
                    distance_m: distance.max(0.0),
                };
            }
        }
        Instruction::End {
            distance_m: self.to_end(map, step, s).max(0.0),
        }
    }
}

/// Whether `lane` is `of` or a lane beside it going the same way (across any number of such lanes).
pub(crate) fn beside_or_same(network: &Network, of: LaneId, lane: LaneId) -> bool {
    if of == lane {
        return true;
    }
    for step in [
        |l: &road_network::Lane| l.left,
        |l: &road_network::Lane| l.right,
    ] {
        let mut at = of;
        // A network has finitely many lanes; the bound stops a malformed one that loops.
        for _ in 0..network.lanes.len() {
            match step(&network.lanes[at as usize]).beyond {
                Beyond::Lane {
                    lane: next,
                    same_direction: true,
                } => {
                    if next == lane {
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

/// The route's line for the map: its lanes and junction paths in order, from its start to its end. Where the route
/// moves into the lane beside, the line moves across from 30 m to 10 m before the end of the stretch it moves on
/// (or over all of a shorter one), the stretch the route allows it on (review of slice 3, round 2, F4), measured
/// along the lanes joined end to end however they are cut (round 5, rule 1).
pub fn overlay(map: &RoadMap, name: &str) -> Vec<Point> {
    let network = map.network();
    let Some(route) = network.routes.iter().find(|route| route.name == name) else {
        return Vec::new();
    };
    let mut line: Vec<Point> = Vec::new();
    // Where in `line` the stretch being drawn began: after a junction path, at the start, or where the lines beside
    // the lanes changed.
    let mut stretch = 0;
    let mut sides: Option<(road_network::Line, road_network::Line)> = None;
    // After moving over: the line joins the next lane this far before its end.
    let mut enter_before: Option<f32> = None;
    for (i, &link) in route.path.iter().enumerate() {
        let id = match link {
            Link::Connector(id) => {
                line.extend_from_slice(&network.connectors[id as usize].centre);
                stretch = line.len();
                sides = None;
                continue;
            }
            Link::Lane(id) => id,
        };
        let lane = &network.lanes[id as usize];
        let length = map.length(link);
        if sides != Some((lane.left.line, lane.right.line)) && enter_before.is_none() {
            stretch = line.len();
        }
        sides = Some((lane.left.line, lane.right.line));
        let to = if i + 1 == route.path.len() {
            route.end_s.clamp(0.0, length)
        } else {
            length
        };
        match enter_before.take() {
            Some(before) => line.extend(along_back(map, id, before)),
            None => {
                // The first lane from where the route starts (review of slice 3, round 4, F5).
                let from = if i == 0 {
                    route.start_s.min(length)
                } else {
                    0.0
                };
                line.push(map.point_at(link, from).0);
                // The centre line's own points in between.
                let mut s = 0.0;
                for pair in lane.centre.windows(2) {
                    s += ((pair[1][0] - pair[0][0]).powi(2) + (pair[1][1] - pair[0][1]).powi(2))
                        .sqrt();
                    if s > from && s < to {
                        line.push(pair[1]);
                    }
                }
                line.push(map.point_at(link, to).0);
            }
        }
        if let Some(Link::Lane(next)) = route.path.get(i + 1)
            && !lane.next.contains(&Link::Lane(*next))
        {
            let drawn: f32 = line[stretch.min(line.len())..]
                .windows(2)
                .map(|pair| distance(pair[0], pair[1]))
                .sum();
            let back = 30.0f32.min(drawn);
            shorten(&mut line, stretch, back);
            enter_before = Some(10.0f32.min(back));
        }
    }
    line
}

fn distance(a: Point, b: Point) -> f32 {
    ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt()
}

/// Takes `by` metres off the end of `line`, no further back than its point `keep`.
fn shorten(line: &mut Vec<Point>, keep: usize, by: f32) {
    let mut left = by;
    while line.len() > keep + 1 && left > 0.0 {
        let (a, b) = (line[line.len() - 2], line[line.len() - 1]);
        let d = distance(a, b);
        if d > left {
            let t = (d - left) / d;
            let n = line.len();
            line[n - 1] = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
            return;
        }
        left -= d;
        line.pop();
    }
}

/// The line along the lanes joined end to end that end with lane `lane`, from `before` metres before its end to its
/// end.
fn along_back(map: &RoadMap, lane: LaneId, before: f32) -> Vec<Point> {
    let network = map.network();
    // The lanes back from `lane` that the distance reaches into.
    let mut chain = vec![lane];
    let mut walked = map.length(Link::Lane(lane));
    while walked < before {
        let Some(previous) = network.lanes[chain[chain.len() - 1] as usize]
            .previous
            .iter()
            .find_map(|link| match link {
                Link::Lane(id) => Some(*id),
                Link::Connector(_) => None,
            })
        else {
            break;
        };
        chain.push(previous);
        walked += map.length(Link::Lane(previous));
    }
    chain.reverse();
    let mut points = Vec::new();
    let mut from = (walked - before).max(0.0);
    for id in chain {
        let link = Link::Lane(id);
        let length = map.length(link);
        if from < length {
            points.push(map.point_at(link, from).0);
            let mut s = 0.0;
            for pair in network.lanes[id as usize].centre.windows(2) {
                s += distance(pair[0], pair[1]);
                if s > from && s < length {
                    points.push(pair[1]);
                }
            }
            points.push(map.point_at(link, length).0);
        }
        from = (from - length).max(0.0);
    }
    points
}

#[cfg(test)]
mod tests {
    use super::*;

    fn district() -> RoadMap {
        let text = include_str!("../../../data/worlds/district.toml");
        RoadMap::new(district_gen::generate_from_toml(text).unwrap()).unwrap()
    }

    /// Review of slice 3, round 4, F5: the route's line on the map begins where the route starts, 20 m along the
    /// main road, not at the start of its first lane.
    #[test]
    fn the_tours_line_begins_at_its_start() {
        let map = district();
        let route = &map.network().routes[0];
        let line = overlay(&map, "tour");
        assert_eq!(route.start_s, 20.0);
        assert_eq!(line[0], map.point_at(route.path[0], 20.0).0);
        assert_eq!(line[0], [4.875, -170.0]);
    }

    /// Review of slice 3, round 2, F4: on the map the tour moves into the left-turn lane where the line between may
    /// be crossed: across the main road's lanes before the solid line beside the left-turn lane begins (z = -351.75),
    /// at least 5 m before it.
    #[test]
    fn the_tours_line_moves_over_where_the_line_may_be_crossed() {
        let map = district();
        let line = overlay(&map, "tour");
        let mut moves = 0;
        for pair in line.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let on_main_road = [a, b].iter().all(|p| p[1] < -208.0 && p[1] > -392.0);
            if on_main_road && (a[0] - 3.25) * (b[0] - 3.25) < 0.0 {
                moves += 1;
                assert!(
                    a[1] > -351.75 + 5.0 && b[1] > -351.75 + 5.0,
                    "the line moves over from {a:?} to {b:?}"
                );
            }
        }
        assert_eq!(moves, 1);
    }

    fn one_lane() -> Network {
        use road_network::{Beyond, Lane, Line, Network, RoadKind, Route, Side};
        let kerb = Side {
            line: Line::None,
            beyond: Beyond::Kerb,
        };
        Network {
            name: "one lane".to_string(),
            streets: vec!["A".to_string()],
            lanes: vec![Lane {
                centre: vec![[0.0, 60.0], [0.0, 0.0]],
                width: 3.25,
                kind: RoadKind::Side,
                speed_limit_kmh: Some(30.0),
                street: 0,
                left: kerb,
                right: kerb,
                next: vec![],
                previous: vec![],
                no_entry: false,
            }],
            routes: vec![Route {
                name: "r".to_string(),
                path: vec![Link::Lane(0)],
                start_s: 0.0,
                end_s: 30.0,
            }],
            ..Network::default()
        }
    }

    /// Review of slice 3, round 6, F5: a route ending 30 m along a 60 m lane; a car standing 35 m along it has
    /// finished, also when the lane is cut 31 m along, which leaves the piece it stands on out of the route.
    #[test]
    fn a_car_past_the_end_in_the_finish_zone_finishes_however_the_lane_is_cut() {
        let network = one_lane();
        let cut = road_network::transform::cut_across(&network, &[[[-5.0, 29.0], [5.0, 29.0]]]);
        for map in [RoadMap::new(network).unwrap(), RoadMap::new(cut).unwrap()] {
            let plan = RoutePlan::new(&map, "r").unwrap();
            let location = map.locate_lane([0.0, 25.0]).unwrap();
            let Link::Lane(lane) = location.on else {
                unreachable!()
            };
            let step = plan.advance(&map, 0, lane);
            assert_eq!(step, Some(0), "{} lanes", map.network().lanes.len());
            assert!(
                plan.at_end(&map, 0, &location),
                "{} lanes",
                map.network().lanes.len()
            );
        }
    }

    #[test]
    fn the_finish_zone_follows_every_plain_branch_in_either_order() {
        use road_network::transform::cut_across;
        let mut fork = cut_across(&one_lane(), &[[[-5.0, 29.0], [5.0, 29.0]]]);
        let mut east = fork.lanes[1].clone();
        east.centre = vec![[0.0, 29.0], [29.0, 29.0]];
        fork.lanes.push(east);
        fork.lanes[0].next.push(Link::Lane(2));
        let seed = 0x5EED_2307;
        let mut rng = crate::rng::Rng::new(seed);
        for _ in 0..8 {
            let x = 1.0 + rng.below(12) as f32;
            let mut network = cut_across(&fork, &[[[x, 25.0], [x, 32.0]]]);
            for _ in 0..2 {
                network.lanes[0].next.reverse();
                let map = RoadMap::new(network.clone()).unwrap();
                let plan = RoutePlan::new(&map, "r").unwrap();
                for d in [4.0, 14.0, 15.0] {
                    for p in [[d, 29.0], [0.0, 29.0 - d]] {
                        let at = map.locate_lane(p).unwrap();
                        let Link::Lane(lane) = at.on else {
                            unreachable!()
                        };
                        let step = plan.advance(&map, 0, lane);
                        assert_eq!(step, Some(0), "seed {seed:#x}, cut {x}, at {p:?}");
                        assert_eq!(
                            plan.at_end(&map, 0, &at),
                            d <= 14.0,
                            "seed {seed:#x}, at {p:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_first_tick_out_of_the_last_junction_can_land_past_the_end() {
        let base = district();
        let mut network = base.network().clone();
        let route = &mut network.routes[0];
        route.end_s = 0.02;
        let last = *route.path.last().unwrap();
        let car = base.point_at(last, 0.15).0;
        let seed = 0x5EED_2307;
        let mut rng = crate::rng::Rng::new(seed);
        for _ in 0..6 {
            let s = 0.03 + rng.below(100) as f32 / 1000.0;
            let ([x, z], _) = base.point_at(last, s);
            let cut = road_network::transform::cut_across_with(
                &network,
                &[[[x - 10.0, z], [x + 10.0, z]]],
                0.005,
            );
            for n in [network.clone(), cut] {
                let map = RoadMap::new(n).unwrap();
                let plan = RoutePlan::new(&map, "tour").unwrap();
                let at = map.locate_lane(car).unwrap();
                let Link::Lane(lane) = at.on else {
                    unreachable!()
                };
                let mut junctions = plan
                    .paths
                    .iter()
                    .enumerate()
                    .rev()
                    .filter(|(_, c)| c.is_some());
                let before = junctions.next().unwrap().0;
                let earlier = junctions.next().unwrap().0;
                assert_eq!(plan.advance(&map, earlier, lane), None, "seed {seed:#x}");
                assert_eq!(
                    plan.advance(&map, before, lane),
                    Some(plan.last()),
                    "seed {seed:#x}, cut {s}"
                );
                assert!(plan.at_end(&map, plan.last(), &at), "seed {seed:#x}");
            }
        }
    }

    #[test]
    fn the_tour_is_followed_lane_by_lane_with_its_instructions_and_end() {
        let map = district();
        let network = map.network();
        let plan = RoutePlan::new(&map, "tour").unwrap();
        assert!(RoutePlan::new(&map, "nowhere").is_none());
        assert_eq!(plan.lanes.len(), plan.paths.len());
        // Ten junctions, the last lane with none after it.
        assert_eq!(plan.paths.iter().flatten().count(), 10);
        assert_eq!(plan.paths[plan.last()], None);
        // The first instruction, from the start 20 m along the main road: straight on over the stop junction (the
        // main road has priority there), its line about 22 m ahead; then left at the lights.
        let first = plan.instruction(&map, 0, 20.0);
        assert_eq!(first.key(), "route.straight.junction");
        assert!((first.distance_m() - 21.75).abs() < 0.01, "{first:?}");
        let lights = (0..plan.lanes.len())
            .map(|k| plan.instruction(&map, k, 0.0))
            .find(|i| i.key() != "route.straight.junction")
            .unwrap();
        assert_eq!(lights.key(), "route.left.signal");
        // On the last lane: pull up at the end, which is 25 m along it.
        let end = plan.instruction(&map, plan.last(), 5.0);
        assert_eq!(end, Instruction::End { distance_m: 20.0 });
        // The inner lane counts for the outer one beside it, the opposite lane does not; a lane further on (up to
        // two steps) is progress, beyond that it is off the route.
        let first_lane = &network.lanes[plan.lanes[0] as usize];
        let Beyond::Lane { lane: beside, .. } = first_lane.left.beyond else {
            panic!("the main road has two lanes each way")
        };
        assert_eq!(plan.advance(&map, 0, beside), Some(0));
        let Beyond::Lane { lane: opposite, .. } = network.lanes[beside as usize].left.beyond else {
            panic!("the inner lane has the opposite lane on its left")
        };
        assert_eq!(plan.advance(&map, 0, opposite), None);
        // Steps 1 and 2 are the outer and the inner lane of one stretch, side by side: either counts as step 1.
        assert_eq!(plan.advance(&map, 0, plan.lanes[2]), Some(1));
        assert_eq!(plan.advance(&map, 1, plan.lanes[3]), Some(3));
        assert_eq!(plan.advance(&map, 0, plan.lanes[4]), None);
        // Before the lights the route moves into the inner lane on the stretch before the left-turn lane, across the
        // broken line (review of slice 3, round 2, F4), and on into the left-turn lane: two stretches, each counted
        // once.
        let before = plan.instruction(&map, 1, 0.0);
        let stretches =
            map.length(Link::Lane(plan.lanes[1])) + map.length(Link::Lane(plan.lanes[3]));
        assert_eq!(before.key(), "route.left.signal");
        assert!((before.distance_m() - stretches).abs() < 0.01, "{before:?}");
    }
}
