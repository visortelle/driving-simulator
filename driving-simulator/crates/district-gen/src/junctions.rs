//! Junctions: the paths from each arriving lane to the lanes it may turn into (straight lines and arcs), how each
//! is controlled, which paths conflict, the stop and give-way lines, and at signals the groups, a fixed-time plan
//! and the heads.
//!
//! Which lane turns where: right turns from the outer lane into the outer lane, left turns from the inner lane into
//! the inner lane, straight on lane by lane; where the inner lane is a left-turn lane it only turns left. The plan:
//! the major streets' straight and right turns (25 s), their left-turn lanes (8 s), then the minor streets (12 s),
//! each followed by 3 s of amber and 2 s with every group red; red and amber together, where a rules profile shows
//! it, take the last 1.5 s before a green. No two paths that cross or merge are green together (review of slice 3,
//! round 1, F1): a group joins a phase only if none of its paths conflicts with those of the groups already in it,
//! so opposite minor approaches, whose single group also turns left across the other's straight path, get a phase
//! each.

use road_network::{
    ConnectorId, Control, Green, GroupId, Junction, JunctionKind, LaneId, Link, Network, Point,
    SignalGroup, SignalHead, SignalPlan, StopKind, StopLine, Turn,
};

use crate::lanes::{Arm, Layout};
use crate::{ControlSpec, Description, add, dot, right, scale, sub};

const TICKS: u32 = 60;
const GREEN_MAJOR_S: u32 = 25;
const GREEN_LEFT_S: u32 = 8;
const GREEN_MINOR_S: u32 = 12;
const AMBER_S: u32 = 3;
const ALL_RED_S: u32 = 2;
const RED_AMBER_TICKS: u32 = 90;
/// Points of a turning arc.
const ARC_SEGMENTS: usize = 12;

pub(crate) fn connect(
    description: &Description,
    layout: &Layout,
    network: &mut Network,
) -> Result<(), String> {
    for (j, junction) in layout.junctions.iter().enumerate() {
        let id = j as u32;
        let spec = junction.spec.map(|i| &description.junction[i]);
        let arms = &junction.arms;
        let bend = arms.len() == 2 && dot(arms[0].out, arms[1].out) == 0.0;
        let control = spec.map_or(ControlSpec::None, |spec| spec.control);
        let minor = |arm: &Arm| {
            spec.is_some_and(|spec| spec.minor.contains(&description.street[arm.street].name))
        };
        let (at, half) = (junction.at, junction.half);
        // How far the box reaches on each side: to where the lanes of a street leaving that way end, or, where no
        // street leaves, only to the kerb of the street running past (review of slice 3, round 1, F7), where the
        // pavement begins.
        let reach = |out: Point| {
            if arms.iter().any(|arm| arm.out == out) {
                if out[0] != 0.0 { half[0] } else { half[1] }
            } else {
                arms.iter()
                    .filter(|arm| dot(arm.out, out) == 0.0)
                    .map(|arm| layout.streets[arm.street].half)
                    .fold(0.0, f32::max)
            }
        };
        let (east, west) = (reach([1.0, 0.0]), reach([-1.0, 0.0]));
        let (south, north) = (reach([0.0, 1.0]), reach([0.0, -1.0]));
        let mut result = Junction {
            kind: if bend {
                JunctionKind::Bend
            } else {
                JunctionKind::Crossing
            },
            area: vec![
                [at[0] - west, at[1] - north],
                [at[0] + east, at[1] - north],
                [at[0] + east, at[1] + south],
                [at[0] - west, at[1] + south],
            ],
            connectors: Vec::new(),
            conflicts: Vec::new(),
        };
        // Signal groups: per arm arriving, one for straight and right, one for its left-turn lane if it has one.
        let mut groups: Vec<[Option<GroupId>; 2]> = vec![[None; 2]; arms.len()];
        if control == ControlSpec::Signals {
            for (a, arm) in arms.iter().enumerate() {
                if arm.incoming.is_empty() {
                    continue;
                }
                let slots = if arm.left_lane { 2 } else { 1 };
                for group in groups[a].iter_mut().take(slots) {
                    *group = Some(network.groups.len() as GroupId);
                    network.groups.push(SignalGroup { junction: id });
                }
            }
        }
        for (a, arm_in) in arms.iter().enumerate() {
            let t_in = scale(arm_in.out, -1.0);
            for (b, arm_out) in arms.iter().enumerate() {
                if a == b || arm_in.incoming.is_empty() || arm_out.outgoing.is_empty() {
                    continue;
                }
                let t_out = arm_out.out;
                let geometric = if t_out == t_in {
                    Turn::Straight
                } else if t_out == right(t_in) {
                    Turn::Right
                } else if t_out == scale(right(t_in), -1.0) {
                    Turn::Left
                } else {
                    continue;
                };
                let (incoming, outgoing) = (&arm_in.incoming, &arm_out.outgoing);
                // A path joins lanes of two streets, which may differ in width: it takes the narrower, so that its
                // band stays inside the lane at each end.
                let w = layout.streets[arm_in.street]
                    .lane_width
                    .min(layout.streets[arm_out.street].lane_width);
                let pairs: Vec<(usize, LaneId)> = match geometric {
                    // Straight on, and round a bend (which follows the road whichever way it turns: review of slice
                    // 3, round 2, F5), lane by lane.
                    _ if bend => (0..incoming.len())
                        .map(|i| (i, outgoing[i.min(outgoing.len() - 1)]))
                        .collect(),
                    Turn::Straight => (usize::from(arm_in.left_lane)..incoming.len())
                        .map(|i| (i, outgoing[i.min(outgoing.len() - 1)]))
                        .collect(),
                    Turn::Right => vec![(incoming.len() - 1, outgoing[outgoing.len() - 1])],
                    Turn::Left => vec![(0, outgoing[0])],
                };
                for (i, to) in pairs {
                    let from = incoming[i];
                    let left_lane = arm_in.left_lane && i == 0;
                    let path_control = match control {
                        _ if bend => Control::Uncontrolled,
                        ControlSpec::None => Control::Uncontrolled,
                        ControlSpec::Signals => {
                            Control::Signal(groups[a][usize::from(left_lane)].unwrap())
                        }
                        ControlSpec::Stop if minor(arm_in) => Control::Stop,
                        ControlSpec::GiveWay if minor(arm_in) => Control::GiveWay,
                        ControlSpec::Stop | ControlSpec::GiveWay => Control::Priority,
                    };
                    let p = *network.lanes[from as usize].centre.last().unwrap();
                    let q = network.lanes[to as usize].centre[0];
                    let connector = network.connectors.len() as u32;
                    network.connectors.push(road_network::Connector {
                        junction: id,
                        from,
                        to,
                        centre: path(p, t_in, q, t_out, geometric),
                        width: w,
                        turn: if bend { Turn::Straight } else { geometric },
                        control: path_control,
                    });
                    result.connectors.push(connector);
                    network.lanes[from as usize]
                        .next
                        .push(Link::Connector(connector));
                    network.lanes[to as usize]
                        .previous
                        .push(Link::Connector(connector));
                }
            }
        }
        // Paths conflict where they cross or merge into one lane, unless they leave from the same lane.
        for (k, &c1) in result.connectors.iter().enumerate() {
            for &c2 in &result.connectors[k + 1..] {
                let (x, y) = (
                    &network.connectors[c1 as usize],
                    &network.connectors[c2 as usize],
                );
                if x.from != y.from && (x.to == y.to || crosses(&x.centre, &y.centre)) {
                    result.conflicts.push([c1.min(c2), c1.max(c2)]);
                }
            }
        }
        // Stop and give-way lines, and the signal heads beside them, at the width of the arm's own lanes.
        for (a, arm) in arms.iter().enumerate() {
            let t_in = scale(arm.out, -1.0);
            let w = layout.streets[arm.street].lane_width;
            for (i, &lane) in arm.incoming.iter().enumerate() {
                let kind = match control {
                    _ if bend => None,
                    ControlSpec::Signals => Some(StopKind::Signal(
                        groups[a][usize::from(arm.left_lane && i == 0)].unwrap(),
                    )),
                    ControlSpec::Stop if minor(arm) => Some(StopKind::Stop),
                    ControlSpec::GiveWay if minor(arm) => Some(StopKind::GiveWay),
                    _ => None,
                };
                let Some(kind) = kind else { continue };
                let end = *network.lanes[lane as usize].centre.last().unwrap();
                let across = scale(right(t_in), w / 2.0);
                network.stop_lines.push(StopLine {
                    lane,
                    kind,
                    ends: [sub(end, across), add(end, across)],
                });
            }
            for (slot, group) in groups[a].iter().enumerate() {
                let Some(group) = *group else {
                    continue;
                };
                // The straight group's head at the right kerb, the left-turn lane's at its left edge.
                let (lane, side) = if slot == 0 {
                    (*arm.incoming.last().unwrap(), w / 2.0 + 0.8)
                } else {
                    (arm.incoming[0], -(w / 2.0 + 0.4))
                };
                let end = *network.lanes[lane as usize].centre.last().unwrap();
                network.heads.push(SignalHead {
                    at: add(end, scale(right(t_in), side)),
                    facing: arm.out,
                    group,
                });
            }
        }
        if control == ControlSpec::Signals && !bend {
            let plan = plan(id, arms, &groups, &minor, &result.conflicts, network);
            network.plans.push(plan);
        }
        network.junctions.push(result);
    }
    Ok(())
}

/// The fixed-time plan of a signalled junction. The groups take green in this order: the major streets' straight
/// and right groups, their left-turn lanes, the minor streets'. Each joins the first phase of its kind none of whose
/// groups has a path in conflict with one of its own, or opens a new phase.
fn plan(
    junction: u32,
    arms: &[Arm],
    groups: &[[Option<GroupId>; 2]],
    minor: &dyn Fn(&Arm) -> bool,
    conflicts: &[[ConnectorId; 2]],
    network: &Network,
) -> SignalPlan {
    let group_of = |c: ConnectorId| match network.connectors[c as usize].control {
        Control::Signal(group) => Some(group),
        _ => None,
    };
    let clash = |a: GroupId, b: GroupId| {
        a == b
            || conflicts.iter().any(|[x, y]| {
                let pair = (group_of(*x), group_of(*y));
                pair == (Some(a), Some(b)) || pair == (Some(b), Some(a))
            })
    };
    let mut order: Vec<(GroupId, u32)> = Vec::new();
    for (slot, green_s) in [(0, GREEN_MAJOR_S), (1, GREEN_LEFT_S)] {
        for (arm, slots) in arms.iter().zip(groups) {
            if let (false, Some(group)) = (minor(arm), slots[slot]) {
                order.push((group, green_s));
            }
        }
    }
    for (arm, slots) in arms.iter().zip(groups) {
        if minor(arm) {
            order.extend(slots.iter().flatten().map(|group| (*group, GREEN_MINOR_S)));
        }
    }
    let mut phases: Vec<(Vec<GroupId>, u32)> = Vec::new();
    for (group, green_s) in order {
        let joined = phases.iter_mut().find(|(members, s)| {
            *s == green_s && members.iter().all(|member| !clash(*member, group))
        });
        match joined {
            Some((members, _)) => members.push(group),
            None => phases.push((vec![group], green_s)),
        }
    }
    let mut greens = Vec::new();
    let mut t = 0;
    for (members, green_s) in phases {
        if members.is_empty() {
            continue;
        }
        for group in members {
            greens.push(Green {
                group,
                from: t,
                to: t + green_s * TICKS,
            });
        }
        t += (green_s + AMBER_S + ALL_RED_S) * TICKS;
    }
    SignalPlan {
        junction,
        cycle_ticks: t,
        offset_ticks: 0,
        amber_ticks: AMBER_S * TICKS,
        red_amber_ticks: RED_AMBER_TICKS,
        greens,
    }
}

/// The centre line of a path from `p` (arriving along `t_in`) to `q` (leaving along `t_out`): a straight line, or
/// for a turn a cubic Bézier arc through the corner, close to a quarter circle where the turn is square.
fn path(p: Point, t_in: Point, q: Point, t_out: Point, turn: Turn) -> Vec<Point> {
    if turn == Turn::Straight {
        return vec![p, q];
    }
    let corner = if t_in[1] == 0.0 {
        [q[0], p[1]]
    } else {
        [p[0], q[1]]
    };
    let (a, b) = (dot(sub(corner, p), t_in), dot(sub(q, corner), t_out));
    let k = 0.5523;
    let p1 = add(p, scale(t_in, k * a));
    let p2 = sub(q, scale(t_out, k * b));
    (0..=ARC_SEGMENTS)
        .map(|i| {
            let s = i as f32 / ARC_SEGMENTS as f32;
            let r = 1.0 - s;
            let terms = [r * r * r, 3.0 * r * r * s, 3.0 * r * s * s, s * s * s];
            let mut point = [0.0; 2];
            for (weight, control) in terms.iter().zip([p, p1, p2, q]) {
                point = add(point, scale(control, *weight));
            }
            point
        })
        .collect()
}

/// Whether two polylines cross (touching ends do not count).
fn crosses(a: &[Point], b: &[Point]) -> bool {
    let side = |p: Point, q: Point, r: Point| {
        let v = (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
        if v > 1e-6 {
            1
        } else if v < -1e-6 {
            -1
        } else {
            0
        }
    };
    a.windows(2).any(|s| {
        b.windows(2).any(|t| {
            let (d1, d2) = (side(s[0], s[1], t[0]), side(s[0], s[1], t[1]));
            let (d3, d4) = (side(t[0], t[1], s[0]), side(t[0], t[1], s[1]));
            d1 * d2 < 0 && d3 * d4 < 0
        })
    })
}
