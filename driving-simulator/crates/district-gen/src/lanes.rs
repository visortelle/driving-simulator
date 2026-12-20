//! Streets into lanes: the junctions where streets meet (with their boxes and arms), the segments of each street
//! between junction boxes, and per segment and direction the lanes, in stretches where the markings change (a
//! left-turn lane before signals), with what lies beside each lane and the lines between.

use road_network::{Beyond, Lane, LaneId, Line, Link, Network, Point, RoadKind, Side};

use crate::{ControlSpec, Description, KindSpec, LineSpec, add, right, scale, sub};

/// Lanes end this far before the carriageway they meet, where the stop lines are. It sets how tight the turns are:
/// a right turn from the outer lane curves round the corner at about this plus half a lane (6.6 m with 3.25 m lanes),
/// which a car can follow; 1.5 m gave 3.1 m, tighter than a car turns.
pub(crate) const SETBACK: f32 = 5.0;
const EPS: f32 = 0.01;
/// The lane widths a network takes lie strictly between these: the bounds of `road_network::Network::check`, which
/// refuses a lane outside them by its number, not its street's name. A test holds the two to the same bounds.
const LANE_WIDTHS_M: [f32; 2] = [0.5, 10.0];

pub(crate) struct Layout {
    pub streets: Vec<StreetGeo>,
    pub junctions: Vec<JunctionGeo>,
    pub stretches: Vec<Stretch>,
}

pub(crate) struct StreetGeo {
    /// The unit direction from `from` to `to`.
    pub d: Point,
    pub length: f32,
    /// The width of each of its lanes: its own, or the district's.
    pub lane_width: f32,
    /// Half the carriageway's width.
    pub half: f32,
}

pub(crate) struct JunctionGeo {
    pub at: Point,
    /// Half the box's size along x and along z.
    pub half: Point,
    pub arms: Vec<Arm>,
    /// Its entry in the description, if listed.
    pub spec: Option<usize>,
}

/// One street leaving a junction, `out` pointing away from it, with the lanes arriving (inner to outer) and
/// leaving (inner to outer) on that arm.
pub(crate) struct Arm {
    pub street: usize,
    pub out: Point,
    pub incoming: Vec<LaneId>,
    pub outgoing: Vec<LaneId>,
    /// The inner incoming lane turns left only.
    pub left_lane: bool,
}

/// Lanes of one direction of a street over a stretch, `from` to `to` metres along the street's axis (from < to
/// whatever the direction), inner to outer (on a one-way street, left to right).
pub(crate) struct Stretch {
    pub street: usize,
    pub forward: bool,
    pub from: f32,
    pub to: f32,
    pub lanes: Vec<LaneId>,
}

impl JunctionGeo {
    /// How far the box reaches from its centre along a street with direction `d`.
    pub fn reach(&self, d: Point) -> f32 {
        if d[0] != 0.0 {
            self.half[0]
        } else {
            self.half[1]
        }
    }

    pub fn arm(&self, street: usize, out: Point) -> Option<usize> {
        self.arms
            .iter()
            .position(|arm| arm.street == street && arm.out == out)
    }
}

pub(crate) fn lay_out(description: &Description, network: &mut Network) -> Result<Layout, String> {
    let district = lane_width(description.lane_width_m, "the district's")?;
    let mut streets = Vec::new();
    for street in &description.street {
        let delta = sub(street.to, street.from);
        let along_x = delta[1] == 0.0 && delta[0] != 0.0;
        if !(along_x || (delta[0] == 0.0 && delta[1] != 0.0)) || street.lanes == 0 {
            return Err(format!(
                "street \"{}\": streets run along x or along z and have lanes",
                street.name
            ));
        }
        let w = match street.lane_width_m {
            Some(w) => lane_width(w, &format!("street \"{}\": a", street.name))?,
            None => district,
        };
        let length = delta[0].abs() + delta[1].abs();
        let lanes = if street.one_way {
            street.lanes
        } else {
            2 * street.lanes
        };
        streets.push(StreetGeo {
            d: scale(delta, 1.0 / length),
            length,
            lane_width: w,
            half: lanes as f32 * w / 2.0,
        });
    }
    // Junctions: wherever two crossing streets meet, in the order of their places.
    let mut points: Vec<Point> = Vec::new();
    for (i, a) in description.street.iter().enumerate() {
        for (j, b) in description.street.iter().enumerate().skip(i + 1) {
            if streets[i].d[0] == 0.0 && streets[j].d[0] == 0.0
                || streets[i].d[1] == 0.0 && streets[j].d[1] == 0.0
            {
                continue;
            }
            let (vertical, horizontal) = if streets[i].d[0] == 0.0 {
                (a, b)
            } else {
                (b, a)
            };
            let p = [vertical.from[0], horizontal.from[1]];
            if within(p, vertical.from, vertical.to)
                && within(p, horizontal.from, horizontal.to)
                && !points.contains(&p)
            {
                points.push(p);
            }
        }
    }
    points.sort_by(|a, b| (a[1], a[0]).partial_cmp(&(b[1], b[0])).unwrap());
    let mut junctions = Vec::new();
    for p in points {
        let mut half = [0.0f32; 2];
        let mut arms = Vec::new();
        for (s, street) in description.street.iter().enumerate() {
            let geo = &streets[s];
            if !within(p, street.from, street.to) {
                continue;
            }
            let t = along(geo, street.from, p);
            let axis = if geo.d[0] == 0.0 { 0 } else { 1 };
            half[axis] = half[axis].max(geo.half + SETBACK);
            for (out, exists) in [(scale(geo.d, -1.0), t > EPS), (geo.d, t < geo.length - EPS)] {
                if exists {
                    arms.push(Arm {
                        street: s,
                        out,
                        incoming: Vec::new(),
                        outgoing: Vec::new(),
                        left_lane: false,
                    });
                }
            }
        }
        let spec = description.junction.iter().position(|j| j.at == p);
        junctions.push(JunctionGeo {
            at: p,
            half,
            arms,
            spec,
        });
    }
    for (i, spec) in description.junction.iter().enumerate() {
        if !junctions.iter().any(|j| j.spec == Some(i)) {
            return Err(format!(
                "no streets meet at the junction listed at {:?}",
                spec.at
            ));
        }
    }
    let mut layout = Layout {
        streets,
        junctions,
        stretches: Vec::new(),
    };
    for (s, street) in description.street.iter().enumerate() {
        // The nodes along the street: its ends and its junctions.
        let (d, length) = (layout.streets[s].d, layout.streets[s].length);
        let mut nodes: Vec<(f32, Option<usize>)> = layout
            .junctions
            .iter()
            .enumerate()
            .filter(|(_, j)| within(j.at, street.from, street.to))
            .map(|(i, j)| (along(&layout.streets[s], street.from, j.at), Some(i)))
            .collect();
        nodes.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        if nodes.first().is_none_or(|(t, _)| *t > EPS) {
            nodes.insert(0, (0.0, None));
        }
        if nodes.last().is_none_or(|(t, _)| *t < length - EPS) {
            nodes.push((length, None));
        }
        for pair in nodes.windows(2) {
            let ((a, ja), (b, jb)) = (pair[0], pair[1]);
            let (start, end) = {
                let reach = |j: Option<usize>| j.map_or(0.0, |j| layout.junctions[j].reach(d));
                (a + reach(ja), b - reach(jb))
            };
            if end - start < 1.0 {
                return Err(format!(
                    "street \"{}\" has no room between junctions",
                    street.name
                ));
            }
            // The left-turn lane each direction has before signals at its end, if any; and the cuts along the
            // axis (from the segment's start) where either direction's markings change. Both directions are cut
            // at all of them, so lanes side by side across the centre line cover the same stretch (review of slice
            // 3, round 1, F11).
            let length = end - start;
            let left_turn = |to_j: Option<usize>| {
                to_j.and_then(|j| layout.junctions[j].spec)
                    .map(|spec| &description.junction[spec])
                    .filter(|spec| spec.control == ControlSpec::Signals && street.lanes >= 2)
                    .map_or(0.0, |spec| spec.left_turn_lane_m)
            };
            let usable = |turn: f32| {
                if turn > 0.0 && length > turn + 5.0 {
                    turn
                } else {
                    0.0
                }
            };
            let (forward_turn, backward_turn) = (usable(left_turn(jb)), usable(left_turn(ja)));
            let mut cuts = vec![0.0, length];
            if forward_turn > 0.0 {
                cuts.push(length - forward_turn);
            }
            if backward_turn > 0.0 && !street.one_way {
                cuts.push(backward_turn);
            }
            cuts.sort_by(|a, b| a.partial_cmp(b).unwrap());
            cuts.dedup_by(|a, b| (*a - *b).abs() < EPS);
            for forward in [true, false] {
                if street.one_way && !forward {
                    continue;
                }
                let (from_j, to_j) = if forward { (ja, jb) } else { (jb, ja) };
                lay_direction(
                    description,
                    &mut layout,
                    network,
                    s,
                    (start, end),
                    forward,
                    (from_j, to_j),
                    (&cuts, if forward { forward_turn } else { backward_turn }),
                );
            }
        }
    }
    oppose(description, &layout, network);
    Ok(layout)
}

/// The lanes of one direction of one segment, in stretches between the segment's cuts (`axis_cuts`, from its start
/// along the axis); where `left_turn` is above 0 the inner lane is a left-turn lane over that last part, with a
/// solid line beside it.
#[allow(clippy::too_many_arguments)]
fn lay_direction(
    description: &Description,
    layout: &mut Layout,
    network: &mut Network,
    s: usize,
    (start, end): (f32, f32),
    forward: bool,
    (from_j, to_j): (Option<usize>, Option<usize>),
    (axis_cuts, left_turn): (&[f32], f32),
) {
    let street = &description.street[s];
    let d = layout.streets[s].d;
    let w = layout.streets[s].lane_width;
    let n = street.lanes as usize;
    let t = if forward { d } else { scale(d, -1.0) };
    let length = end - start;
    // Cuts in travel order, as distances from the segment's start in that order.
    let cuts: Vec<f32> = if forward {
        axis_cuts.to_vec()
    } else {
        axis_cuts.iter().rev().map(|cut| length - cut).collect()
    };
    let offset = |i: usize| {
        if street.one_way {
            (i as f32 - (n as f32 - 1.0) / 2.0) * w
        } else {
            (i as f32 + 0.5) * w
        }
    };
    let axis_point = |u: f32| add(street.from, scale(d, u));
    let mut previous: Option<Vec<LaneId>> = None;
    for (k, pair) in cuts.windows(2).enumerate() {
        let approach = left_turn > 0.0 && pair[0] >= length - left_turn - EPS;
        // Axis distances of this stretch's ends, in travel order.
        let (u0, u1) = if forward {
            (start + pair[0], start + pair[1])
        } else {
            (end - pair[0], end - pair[1])
        };
        let first = network.lanes.len() as LaneId;
        let ids: Vec<LaneId> = (0..n).map(|i| first + i as LaneId).collect();
        for i in 0..n {
            let shift = scale(right(t), offset(i));
            let between = |other: usize| Side {
                line: if approach && (i.min(other), i.max(other)) == (0, 1) {
                    Line::Solid
                } else {
                    Line::Broken
                },
                beyond: Beyond::Lane {
                    lane: ids[other],
                    same_direction: true,
                },
            };
            let kerb = Side {
                line: Line::None,
                beyond: Beyond::Kerb,
            };
            network.lanes.push(Lane {
                centre: vec![add(axis_point(u0), shift), add(axis_point(u1), shift)],
                width: w,
                kind: match street.kind {
                    KindSpec::Main => RoadKind::Main,
                    KindSpec::Side => RoadKind::Side,
                    KindSpec::Access => RoadKind::Access,
                },
                speed_limit_kmh: Some(street.speed_kmh),
                street: s as u32,
                // The inner lane's left of a two-way street is the opposite lane, set by `oppose`.
                left: if i > 0 { between(i - 1) } else { kerb },
                right: if i + 1 < n { between(i + 1) } else { kerb },
                next: Vec::new(),
                previous: Vec::new(),
                no_entry: false,
            });
        }
        if let Some(previous) = &previous {
            for (a, b) in previous.iter().zip(&ids) {
                network.lanes[*a as usize].next.push(Link::Lane(*b));
                network.lanes[*b as usize].previous.push(Link::Lane(*a));
            }
        }
        layout.stretches.push(Stretch {
            street: s,
            forward,
            from: u0.min(u1),
            to: u0.max(u1),
            lanes: ids.clone(),
        });
        if k == 0
            && let Some(j) = from_j
        {
            let junction = &mut layout.junctions[j];
            if let Some(arm) = junction.arm(s, t) {
                junction.arms[arm].outgoing = ids.clone();
            }
        }
        previous = Some(ids);
    }
    if let Some(j) = to_j {
        let junction = &mut layout.junctions[j];
        if let Some(arm) = junction.arm(s, scale(t, -1.0)) {
            junction.arms[arm].incoming = previous.unwrap_or_default();
            junction.arms[arm].left_lane = left_turn > 0.0;
        }
    }
}

/// Two-way streets: the inner lane of each direction has the opposite direction's inner lane on its left, the one
/// beside its middle, across the street's centre line.
fn oppose(description: &Description, layout: &Layout, network: &mut Network) {
    for stretch in &layout.stretches {
        let street = &description.street[stretch.street];
        if street.one_way {
            continue;
        }
        let middle = (stretch.from + stretch.to) / 2.0;
        let opposite = layout.stretches.iter().find(|other| {
            other.street == stretch.street
                && other.forward != stretch.forward
                && other.from <= middle
                && middle <= other.to
        });
        if let Some(opposite) = opposite {
            network.lanes[stretch.lanes[0] as usize].left = Side {
                line: match street.centre_line {
                    LineSpec::Broken => Line::Broken,
                    LineSpec::Solid => Line::Solid,
                },
                beyond: Beyond::Lane {
                    lane: opposite.lanes[0],
                    same_direction: false,
                },
            };
        }
    }
}

/// A lane width as written, or its refusal, which names `whose` it is: one a network does not take, which includes
/// one that is not a number, infinite, zero or negative.
fn lane_width(w: f32, whose: &str) -> Result<f32, String> {
    let [above, below] = LANE_WIDTHS_M;
    if w > above && w < below {
        Ok(w)
    } else {
        Err(format!(
            "{whose} lane width of {w} m is not one a network takes (more than {above} m and less than {below} m)"
        ))
    }
}

/// Whether `p` lies on the segment from `a` to `b` (along x or z).
pub(crate) fn within(p: Point, a: Point, b: Point) -> bool {
    let inside = |v: f32, x: f32, y: f32| x.min(y) - EPS <= v && v <= x.max(y) + EPS;
    inside(p[0], a[0], b[0]) && inside(p[1], a[1], b[1])
}

/// The distance along a street from its `from` to `p`.
pub(crate) fn along(geo: &StreetGeo, from: Point, p: Point) -> f32 {
    crate::dot(sub(p, from), geo.d)
}
