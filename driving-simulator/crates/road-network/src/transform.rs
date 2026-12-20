//! The same network with its lines cut differently, for the tests of rule 1 (review of slice 3, round 5): more
//! points along every centre line (`densify`), and every lane that crosses a line across the road cut there into
//! lanes joined end to end (`cut_across`). A network changed so must answer every question as before: which lane a
//! point is on (the same place on it, the same offset), whether it is on the carriageway, the limit and the line
//! beside it, the stop lines ahead; and a drive on it must raise the same faults at the same ticks.

use crate::{Beyond, LaneId, Link, Network, Point};

/// The network with points added along every centre line (lanes and junction paths), none further apart than
/// `step` metres, its own points kept.
pub fn densify(network: &Network, step: f32) -> Network {
    let fine = |line: &[Point]| {
        let mut out = vec![line[0]];
        for pair in line.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let pieces = (distance(a, b) / step).ceil().max(1.0) as usize;
            for k in 1..pieces {
                let t = k as f32 / pieces as f32;
                out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
            }
            out.push(b);
        }
        out
    };
    let mut network = network.clone();
    for lane in &mut network.lanes {
        lane.centre = fine(&lane.centre);
    }
    for connector in &mut network.connectors {
        connector.centre = fine(&connector.centre);
    }
    network
}

/// The network with lanes cut across the road into pieces joined end to end. The first piece keeps the lane's
/// id. The others are added at the end of the list, in order. A cut must cross the whole group of lanes beside
/// each other and leave at least `MIN_PIECE_M` on every lane of the group. What named the lane
/// names the piece it concerns: its successors and the junction paths from it, the last piece; its stop line, the
/// last piece; a sign, bay or crossing, the pieces beside it; a route, the pieces it runs along.
pub fn cut_across(network: &Network, cuts: &[[Point; 2]]) -> Network {
    cut_across_with(network, cuts, MIN_PIECE_M)
}

/// `cut_across` with a minimum piece length of `min_piece` metres on every lane.
pub fn cut_across_with(network: &Network, cuts: &[[Point; 2]], min_piece: f32) -> Network {
    let mut out = network.clone();
    let count = network.lanes.len();
    let lengths: Vec<_> = network
        .lanes
        .iter()
        .map(|l| cumulative(&l.centre))
        .collect();
    let bounds = shared_bounds(network, &lengths, cuts, min_piece);
    // Per lane of the original: its pieces in order, with where each begins along the lane.
    let mut pieces: Vec<Vec<(LaneId, f32)>> = Vec::with_capacity(count);
    for (id, lane) in network.lanes.iter().enumerate() {
        let mut list = Vec::new();
        let mut piece = id;
        for (k, pair) in bounds[id].windows(2).enumerate() {
            if k > 0 {
                piece = out.lanes.len();
                out.lanes.push(lane.clone());
            }
            list.push((piece as LaneId, pair[0].s));
            out.lanes[piece].centre =
                piece_points(&lane.centre, &lengths[id], pair[0], pair[1]).collect();
        }
        pieces.push(list);
    }
    let last = |lane: LaneId| pieces[lane as usize].last().unwrap().0;
    // Joined end to end: the first piece comes after what came before the lane (the last piece of a lane cut too),
    // the last piece goes on to what followed the lane (whose first piece kept its id).
    for (id, list) in pieces.iter().enumerate() {
        let original = &network.lanes[id];
        for (k, &(piece, _)) in list.iter().enumerate() {
            let previous = if k == 0 {
                original
                    .previous
                    .iter()
                    .map(|link| match *link {
                        Link::Lane(before) => Link::Lane(last(before)),
                        other => other,
                    })
                    .collect()
            } else {
                vec![Link::Lane(list[k - 1].0)]
            };
            let next = if k + 1 == list.len() {
                original.next.clone()
            } else {
                vec![Link::Lane(list[k + 1].0)]
            };
            let lane = &mut out.lanes[piece as usize];
            lane.previous = previous;
            lane.next = next;
            // The same two boundaries, in reverse order across an opposing lane.
            for side in [&mut lane.left, &mut lane.right] {
                if let Beyond::Lane {
                    lane: other,
                    same_direction,
                } = &mut side.beyond
                {
                    let index = if *same_direction {
                        k
                    } else {
                        list.len() - 1 - k
                    };
                    *other = pieces[*other as usize][index].0;
                }
            }
        }
    }
    for connector in &mut out.connectors {
        connector.from = last(connector.from);
    }
    for line in &mut out.stop_lines {
        line.lane = last(line.lane);
    }
    // The piece of the original lane `lane` beside point `p`.
    let beside = |lane: LaneId, p: Point| -> LaneId {
        let list = &pieces[lane as usize];
        let centre = &network.lanes[lane as usize].centre;
        let s = project(centre, &lengths[lane as usize], p);
        list.iter()
            .rev()
            .find(|&&(_, from)| from <= s)
            .unwrap_or(&list[0])
            .0
    };
    for sign in &mut out.signs {
        if let Some(lane) = sign.lane {
            sign.lane = Some(beside(lane, sign.at));
        }
    }
    for bay in &mut out.bays {
        bay.lane = beside(bay.lane, centroid(&bay.area));
    }
    for crossing in &mut out.crossings {
        let mut lanes = Vec::new();
        for &lane in &crossing.lanes {
            let mut named: Vec<LaneId> = crossing.area.iter().map(|p| beside(lane, *p)).collect();
            named.sort();
            named.dedup();
            // Every piece between the first and the last named.
            let list = &pieces[lane as usize];
            let index = |id: LaneId| list.iter().position(|&(piece, _)| piece == id).unwrap();
            let (low, high) = (
                named.iter().map(|&id| index(id)).min().unwrap(),
                named.iter().map(|&id| index(id)).max().unwrap(),
            );
            lanes.extend(list[low..=high].iter().map(|&(piece, _)| piece));
        }
        crossing.lanes = lanes;
    }
    // Routes: the pieces each lane of the path is driven along. Where the path moves into the lane beside, it moves
    // from the last piece of the lane it leaves into the last piece of the lane it enters.
    for route in &mut out.routes {
        let path = route.path.clone();
        let mut new_path = Vec::new();
        let (mut start_s, mut end_s) = (route.start_s, route.end_s);
        for (k, link) in path.iter().enumerate() {
            let Link::Lane(lane) = *link else {
                new_path.push(*link);
                continue;
            };
            let list = &pieces[lane as usize];
            let data = &network.lanes[lane as usize];
            let total = *lengths[lane as usize].last().unwrap();
            let moved_in = k > 0
                && matches!(path[k - 1], Link::Lane(before) if !data.previous.contains(&Link::Lane(before)));
            let from = if moved_in {
                list.last().unwrap().1
            } else if k == 0 {
                start_s
            } else {
                0.0
            };
            let to = if k + 1 == path.len() { end_s } else { total };
            // From the piece holding `from` to the piece holding `to` (an end on a cut belongs to the piece before).
            let first = list
                .iter()
                .rposition(|&(_, begins)| begins <= from)
                .unwrap_or(0);
            let end = list
                .iter()
                .rposition(|&(_, begins)| begins < to)
                .unwrap_or(0);
            let chosen: Vec<(LaneId, f32)> = list[first..=end.max(first)].to_vec();
            if k == 0 {
                start_s -= chosen[0].1;
            }
            if k + 1 == path.len() {
                end_s -= chosen.last().unwrap().1;
            }
            new_path.extend(chosen.iter().map(|&(piece, _)| Link::Lane(piece)));
        }
        route.path = new_path;
        route.start_s = start_s;
        route.end_s = end_s;
    }
    out
}

/// Keep the intersection itself. Interpolating it again from the distance along two opposing
/// lanes can move a shared end, even on a straight road.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
struct Bound {
    s: f32,
    point: Point,
}

fn piece_points(
    line: &[Point],
    lengths: &[f32],
    from: Bound,
    to: Bound,
) -> impl Iterator<Item = Point> {
    let first = lengths.partition_point(|&s| s <= from.s);
    let end = lengths.partition_point(|&s| s < to.s);
    std::iter::once(from.point)
        .chain(line[first..end].iter().copied())
        .chain([to.point])
}

/// Measure the points the map will receive. Subtracting two rounded distances along
/// the original line can admit a piece just below the minimum.
fn long_enough(line: &[Point], lengths: &[f32], from: Bound, to: Bound, minimum: f32) -> bool {
    if to.s <= from.s {
        return false;
    }
    let mut previous = from.point;
    let mut length = 0.0;
    for p in piece_points(line, lengths, from, to).skip(1) {
        length += distance(previous, p);
        if length >= minimum {
            return true;
        }
        previous = p;
    }
    false
}

/// One list of boundaries per lane, in travel order. Each group walks the cuts in one common
/// direction, chosen by centre-line geometry so that renumbering lanes cannot change a close pair.
fn shared_bounds(
    network: &Network,
    lengths: &[Vec<f32>],
    cuts: &[[Point; 2]],
    min_piece: f32,
) -> Vec<Vec<Bound>> {
    let lanes = &network.lanes;
    let mut bounds = vec![Vec::new(); lanes.len()];
    let mut order: Vec<_> = (0..lanes.len()).collect();
    order.sort_by(|&a, &b| lanes[a].centre.partial_cmp(&lanes[b].centre).unwrap());
    let end = |id: usize, last: bool| {
        let i = if last { lengths[id].len() - 1 } else { 0 };
        Bound {
            s: lengths[id][i],
            point: lanes[id].centre[i],
        }
    };
    for root in order {
        if !bounds[root].is_empty() {
            continue;
        }
        let mut group = vec![(root, false)];
        bounds[root].push(end(root, false));
        let mut i = 0;
        while i < group.len() {
            let (id, reverse) = group[i];
            i += 1;
            for side in [lanes[id].left, lanes[id].right] {
                if let Beyond::Lane {
                    lane,
                    same_direction,
                } = side.beyond
                {
                    let other = lane as usize;
                    if bounds[other].is_empty() {
                        let backwards = reverse ^ !same_direction;
                        group.push((other, backwards));
                        bounds[other].push(end(other, backwards));
                    }
                }
            }
        }

        for row in crossings_across_group(network, lengths, &group, cuts) {
            // Check both resulting pieces on every lane before keeping any of them.
            // A skew cut can even fall behind the preceding cut on just one lane.
            let fits = group.iter().zip(&row).all(|(&(id, reverse), &at)| {
                let last = *bounds[id].last().unwrap();
                let finish = end(id, !reverse);
                let (lo, hi) = if reverse {
                    (finish, last)
                } else {
                    (last, finish)
                };
                let line = &lanes[id].centre;
                long_enough(line, &lengths[id], lo, at, min_piece)
                    && long_enough(line, &lengths[id], at, hi, min_piece)
            });
            if fits {
                for (&(id, _), at) in group.iter().zip(row) {
                    bounds[id].push(at);
                }
            }
        }
        for (id, reverse) in group {
            bounds[id].push(end(id, !reverse));
            if reverse {
                bounds[id].reverse();
            }
        }
    }
    bounds
}

/// Match crossings of the same cut, including repeated visits on a bend. A cut
/// through a vertex counts once. A cut that misses part of the group has no match.
fn crossings_across_group(
    network: &Network,
    lengths: &[Vec<f32>],
    group: &[(usize, bool)],
    cuts: &[[Point; 2]],
) -> Vec<Vec<Bound>> {
    let mut candidates = Vec::new();
    'cut: for &[a, b] in cuts {
        let mut rows = Vec::new();
        for &(id, reverse) in group {
            let mut hits = Vec::new();
            for (i, pair) in network.lanes[id].centre.windows(2).enumerate() {
                if let Some(point) = crossing(pair[0], pair[1], a, b) {
                    hits.push(Bound {
                        s: lengths[id][i] + distance(pair[0], point),
                        point,
                    });
                }
            }
            hits.dedup();
            if hits.is_empty() {
                continue 'cut;
            }
            if reverse {
                hits.reverse();
            }
            if rows.is_empty() {
                rows.resize_with(hits.len(), || Vec::with_capacity(group.len()));
            } else if hits.len() != rows.len() {
                continue 'cut;
            }
            for (row, hit) in rows.iter_mut().zip(hits) {
                row.push(hit);
            }
        }
        candidates.extend(rows);
    }
    candidates.sort_by(|a, b| a.partial_cmp(b).unwrap());
    candidates
}

/// `count` lines across the road at places a generator seeded with `seed` picks (for `cut_across`): each square to
/// a lane at a point along it, 12 m to each side, and every third followed by two more a metre apart, so pieces as
/// short as a metre are made.
pub fn seeded_cuts(network: &Network, seed: u64, count: usize) -> Vec<[Point; 2]> {
    let mut state = seed | 1;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut cuts = Vec::new();
    while cuts.len() < count && !network.lanes.is_empty() {
        let lane = &network.lanes[(next() % network.lanes.len() as u64) as usize];
        let lengths = cumulative(&lane.centre);
        let total = lengths[lengths.len() - 1];
        let first = (next() % 10_000) as f32 / 10_000.0 * total;
        let repeats = if cuts.len() % 3 == 0 { 3 } else { 1 };
        for k in 0..repeats {
            let s = first + k as f32;
            if s >= total {
                break;
            }
            let i = lengths
                .windows(2)
                .position(|pair| s <= pair[1])
                .unwrap_or(lengths.len() - 2);
            let (a, b) = (lane.centre[i], lane.centre[i + 1]);
            let d = distance(a, b);
            let right = [-(b[1] - a[1]) / d, (b[0] - a[0]) / d];
            let p = point_at(&lane.centre, &lengths, s);
            cuts.push([
                [p[0] - right[0] * 12.0, p[1] - right[1] * 12.0],
                [p[0] + right[0] * 12.0, p[1] + right[1] * 12.0],
            ]);
        }
    }
    cuts
}

/// Points a generator seeded with `seed` picks where answers are likely to change: around the ends of every lane
/// (junction mouths, the ends of stretches), near its kerbs and lines, anywhere along it; and `extra` anywhere
/// around the network.
pub fn seeded_points(network: &Network, seed: u64, extra: usize) -> Vec<Point> {
    let mut state = seed | 1;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % 1_000_000) as f32 / 1_000_000.0
    };
    let mut points = Vec::new();
    let (mut low, mut high) = ([f32::MAX; 2], [f32::MIN; 2]);
    for lane in &network.lanes {
        let lengths = cumulative(&lane.centre);
        let total = lengths[lengths.len() - 1];
        let half = lane.width / 2.0;
        let at = |s: f32, offset: f32| {
            let s = s.clamp(0.0, total);
            let i = lengths
                .windows(2)
                .position(|pair| s <= pair[1])
                .unwrap_or(lengths.len() - 2);
            let (a, b) = (lane.centre[i], lane.centre[i + 1]);
            let d = distance(a, b);
            let (u, r) = (
                [(b[0] - a[0]) / d, (b[1] - a[1]) / d],
                [-(b[1] - a[1]) / d, (b[0] - a[0]) / d],
            );
            let p = point_at(&lane.centre, &lengths, s);
            [p[0] + r[0] * offset, p[1] + r[1] * offset, u[0], u[1]]
        };
        for (s, beyond) in [(0.0, -1.0), (total, 1.0)] {
            for _ in 0..3 {
                let q = at(s, (next() * 2.0 - 1.0) * (half + 1.0));
                let along = beyond * next() * 3.0 - beyond * 0.5;
                points.push([q[0] + q[2] * along, q[1] + q[3] * along]);
            }
        }
        for _ in 0..3 {
            let side = if next() < 0.5 { -1.0 } else { 1.0 };
            let q = at(next() * total, side * (half + (next() - 0.5) * 0.6));
            points.push([q[0], q[1]]);
            let q = at(next() * total, (next() * 2.0 - 1.0) * half);
            points.push([q[0], q[1]]);
        }
        for p in &lane.centre {
            for axis in 0..2 {
                low[axis] = low[axis].min(p[axis] - 10.0);
                high[axis] = high[axis].max(p[axis] + 10.0);
            }
        }
    }
    for _ in 0..extra {
        points.push([
            low[0] + next() * (high[0] - low[0]),
            low[1] + next() * (high[1] - low[1]),
        ]);
    }
    points
}

/// The shortest piece `cut_across` makes.
pub const MIN_PIECE_M: f32 = 0.5;

fn distance(a: Point, b: Point) -> f32 {
    ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt()
}

fn cumulative(line: &[Point]) -> Vec<f32> {
    let mut s = vec![0.0f32];
    for pair in line.windows(2) {
        s.push(s[s.len() - 1] + distance(pair[0], pair[1]));
    }
    s
}

fn point_at(line: &[Point], lengths: &[f32], s: f32) -> Point {
    let i = lengths
        .windows(2)
        .position(|pair| s <= pair[1])
        .unwrap_or(lengths.len() - 2);
    let (a, b) = (line[i], line[i + 1]);
    let t = ((s - lengths[i]) / (lengths[i + 1] - lengths[i])).clamp(0.0, 1.0);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// How far along `line` its nearest point to `p` is.
fn project(line: &[Point], lengths: &[f32], p: Point) -> f32 {
    let mut best = (f32::MAX, 0.0);
    for (i, pair) in line.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        let length = lengths[i + 1] - lengths[i];
        let u = [(b[0] - a[0]) / length, (b[1] - a[1]) / length];
        let t = ((p[0] - a[0]) * u[0] + (p[1] - a[1]) * u[1]).clamp(0.0, length);
        let gap = distance(p, [a[0] + u[0] * t, a[1] + u[1] * t]);
        if gap < best.0 {
            best = (gap, lengths[i] + t);
        }
    }
    best.1
}

fn centroid(area: &[Point]) -> Point {
    let n = area.len() as f32;
    [
        area.iter().map(|p| p[0]).sum::<f32>() / n,
        area.iter().map(|p| p[1]).sum::<f32>() / n,
    ]
}

/// The crossing of the two segments, rounded to the lane's precision only at the end.
fn crossing(a: Point, b: Point, c: Point, d: Point) -> Option<Point> {
    let [a, b, c, d] = [a, b, c, d].map(|p| p.map(f64::from));
    let r = [b[0] - a[0], b[1] - a[1]];
    let q = [d[0] - c[0], d[1] - c[1]];
    let denominator = r[0] * q[1] - r[1] * q[0];
    if denominator == 0.0 {
        return None;
    }
    let w = [c[0] - a[0], c[1] - a[1]];
    let t = (w[0] * q[1] - w[1] * q[0]) / denominator;
    let u = (w[0] * r[1] - w[1] * r[0]) / denominator;
    ((0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u))
        .then(|| [(a[0] + t * r[0]) as f32, (a[1] + t * r[1]) as f32])
}
