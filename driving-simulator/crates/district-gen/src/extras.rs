//! Everything beside the lanes and junction paths: signs (stop, give way, priority road, speed limits, one way and
//! no entry, pedestrian crossings), zebra crossings, kerbside parking bays, pavements, the blocks between streets,
//! speed zones, the training ground, and the routes.

use road_network::{
    Area, AreaKind, BESIDE_M, Beyond, Crossing, LaneId, Line, Link, Network, ParkingBay, Point,
    Route, Sign, SignKind, SpeedZone, Turn,
};

use crate::lanes::{Layout, Stretch, within};
use crate::{
    AreaKindSpec, ControlSpec, Description, RouteSpec, SideSpec, TurnSpec, add, dot, right, scale,
    sub,
};

/// Signs stand this far beyond the kerb.
const SIGN_SET_BACK: f32 = 1.2;
const BAY_LENGTH: f32 = 6.0;
const BAY_DEPTH: f32 = 2.4;
const ZEBRA_LENGTH: f32 = 4.0;

pub(crate) fn furnish(
    description: &Description,
    layout: &Layout,
    network: &mut Network,
) -> Result<(), String> {
    junction_signs(description, layout, network);
    street_signs(description, layout, network);
    crossings(description, layout, network)?;
    let bays = bays(description, layout, network)?;
    pavements(description, layout, network, &bays);
    blocks(description, layout, network, &bays);
    for (s, street) in description.street.iter().enumerate() {
        network.zones.push(SpeedZone {
            area: rectangle(street.from, street.to, layout.streets[s].half),
            limit_kmh: street.speed_kmh,
        });
    }
    for area in &description.area {
        let kind = match area.kind {
            AreaKindSpec::TrainingGround => AreaKind::TrainingGround,
        };
        network.areas.push(Area {
            kind,
            polygon: rectangle_between(area.from, area.to),
        });
    }
    for spec in &description.route {
        let route = route(spec, description, layout, network)?;
        network.routes.push(route);
    }
    Ok(())
}

/// Stop and give-way signs on the minor approaches, priority-road signs on the major ones.
fn junction_signs(description: &Description, layout: &Layout, network: &mut Network) {
    for junction in &layout.junctions {
        let Some(spec) = junction.spec.map(|i| &description.junction[i]) else {
            continue;
        };
        let (minor_kind, major) = match spec.control {
            ControlSpec::Stop => (SignKind::Stop, true),
            ControlSpec::GiveWay => (SignKind::GiveWay, true),
            ControlSpec::Signals | ControlSpec::None => continue,
        };
        for arm in &junction.arms {
            let Some(&outer) = arm.incoming.last() else {
                continue;
            };
            let minor = spec.minor.contains(&description.street[arm.street].name);
            let t_in = scale(arm.out, -1.0);
            let w = layout.streets[arm.street].lane_width;
            let lane = &network.lanes[outer as usize];
            let end = *lane.centre.last().unwrap();
            let length = dot(sub(end, lane.centre[0]), t_in);
            let (kind, before) = if minor {
                (minor_kind, 2.0)
            } else if major {
                (SignKind::PriorityRoad, 25.0f32.min(length - 1.0))
            } else {
                continue;
            };
            network.signs.push(Sign {
                kind,
                at: add(
                    sub(end, scale(t_in, before)),
                    scale(right(t_in), w / 2.0 + SIGN_SET_BACK),
                ),
                facing: arm.out,
                lane: Some(outer),
            });
        }
    }
}

/// Speed limits where each street's lanes begin, one-way signs where a one-way street is entered and no-entry
/// signs where it would be entered the wrong way (its lanes there marked), pedestrian-crossing signs before
/// crossings.
fn street_signs(description: &Description, layout: &Layout, network: &mut Network) {
    for stretch in &layout.stretches {
        let street = &description.street[stretch.street];
        let w = layout.streets[stretch.street].lane_width;
        let outer = *stretch.lanes.last().unwrap();
        let first = network.lanes[outer as usize]
            .previous
            .iter()
            .all(|link| !matches!(link, Link::Lane(_)));
        let last = network.lanes[outer as usize]
            .next
            .iter()
            .all(|link| !matches!(link, Link::Lane(_)));
        let centre = network.lanes[outer as usize].centre.clone();
        let t = direction(&centre);
        let kerb =
            |at: Point, toward: Point| add(at, scale(right(toward), w / 2.0 + SIGN_SET_BACK));
        if first {
            let at = add(centre[0], scale(t, 8.0));
            network.signs.push(Sign {
                kind: SignKind::SpeedLimit(street.speed_kmh as u16),
                at: kerb(at, t),
                facing: scale(t, -1.0),
                lane: Some(outer),
            });
            if street.one_way {
                network.signs.push(Sign {
                    kind: SignKind::OneWay,
                    at: kerb(add(centre[0], scale(t, 3.0)), t),
                    facing: scale(t, -1.0),
                    lane: Some(outer),
                });
            }
        }
        if street.one_way && last {
            // Facing drivers who would come in here against the street's direction, on their right.
            let entering = scale(t, -1.0);
            let leftmost = stretch.lanes[0];
            let left_end = *network.lanes[leftmost as usize].centre.last().unwrap();
            network.signs.push(Sign {
                kind: SignKind::NoEntry,
                at: add(
                    sub(left_end, scale(t, 1.0)),
                    scale(right(entering), w / 2.0 + SIGN_SET_BACK),
                ),
                facing: t,
                lane: Some(leftmost),
            });
            for &lane in &stretch.lanes {
                network.lanes[lane as usize].no_entry = true;
            }
        }
    }
}

/// Zebra crossings across the street at each listed point, with the lanes they cross, and a sign before each for
/// every direction of travel.
fn crossings(
    description: &Description,
    layout: &Layout,
    network: &mut Network,
) -> Result<(), String> {
    for spec in &description.crossing {
        let s = description
            .street
            .iter()
            .position(|street| within(spec.at, street.from, street.to))
            .ok_or_else(|| format!("no street passes the crossing at {:?}", spec.at))?;
        let geo = &layout.streets[s];
        let w = geo.lane_width;
        let (along, across) = (
            scale(geo.d, ZEBRA_LENGTH / 2.0),
            scale(right(geo.d), geo.half),
        );
        let area = [
            sub(sub(spec.at, along), across),
            add(sub(spec.at, along), across),
            add(add(spec.at, along), across),
            sub(add(spec.at, along), across),
        ];
        // A junction's area, grown by a wide street crossing there, can reach over the crossing, wholly or in part.
        if reaches_into_a_junction(network, &area) {
            return Err(format!(
                "the crossing at {:?} reaches into a junction",
                spec.at
            ));
        }
        let u = dot(sub(spec.at, description.street[s].from), geo.d);
        let stretches: Vec<&Stretch> = layout
            .stretches
            .iter()
            .filter(|st| st.street == s && st.from <= u && u <= st.to)
            .collect();
        // Its signs stand beyond the kerb, this far from the middle of the outer lane; a network takes a sign at most
        // `BESIDE_M` from its lane.
        let side = geo.half + SIGN_SET_BACK - w / 2.0;
        let offset = w / 2.0 + side.max(0.0);
        if offset > BESIDE_M {
            return Err(format!(
                "street \"{}\": the crossing at {:?} would put its signs {offset} m from their lane, more than the \
                 {BESIDE_M} m a network takes",
                description.street[s].name, spec.at
            ));
        }
        let lanes: Vec<LaneId> = stretches.iter().flat_map(|st| st.lanes.clone()).collect();
        network.crossings.push(Crossing { area, lanes });
        for stretch in stretches {
            let outer = *stretch.lanes.last().unwrap();
            let t = direction(&network.lanes[outer as usize].centre);
            let lane_point = road_point(network, outer, spec.at);
            network.signs.push(Sign {
                kind: SignKind::PedestrianCrossing,
                at: add(sub(lane_point, scale(t, 6.0)), scale(right(t), offset)),
                facing: scale(t, -1.0),
                lane: Some(outer),
            });
        }
    }
    Ok(())
}

/// Whether an area beside or across a street, a rectangle given by its corners, shares more than an edge with a
/// junction's area. Both lie along x and z, so their spans on the two axes tell.
fn reaches_into_a_junction(network: &Network, area: &[Point]) -> bool {
    let span = |corners: &[Point], k: usize| {
        corners
            .iter()
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), p| {
                (lo.min(p[k]), hi.max(p[k]))
            })
    };
    network.junctions.iter().any(|junction| {
        (0..2).all(|k| {
            let ((a0, a1), (b0, b1)) = (span(area, k), span(&junction.area, k));
            a0 < b1 && b0 < a1
        })
    })
}

/// The kerbside bays of each listed range, and per (street, right side?) the ranges, for pavements and blocks.
fn bays(
    description: &Description,
    layout: &Layout,
    network: &mut Network,
) -> Result<Vec<(usize, bool, f32, f32)>, String> {
    let mut ranges = Vec::new();
    for spec in &description.parking {
        let s = description
            .street
            .iter()
            .position(|street| street.name == spec.street)
            .ok_or_else(|| format!("no street \"{}\" for parking", spec.street))?;
        let street = &description.street[s];
        let geo = &layout.streets[s];
        let on_right = spec.side == SideSpec::Right;
        // The lanes beside the bays: going `from` to `to` on the right side, the other way on the left.
        let forward = on_right || street.one_way;
        let normal = scale(right(geo.d), if on_right { 1.0 } else { -1.0 });
        let mut u = spec.from_m;
        while u + BAY_LENGTH <= spec.to_m + 0.01 {
            let middle = u + BAY_LENGTH / 2.0;
            let stretch = layout
                .stretches
                .iter()
                .find(|st| {
                    st.street == s && st.forward == forward && st.from <= middle && middle <= st.to
                })
                .ok_or_else(|| {
                    format!("parking on \"{}\" at {u} m is beside no lane", spec.street)
                })?;
            // The lane at that kerb: the outer lane, or on a one-way street's left the leftmost.
            let lane = if !on_right && street.one_way {
                stretch.lanes[0]
            } else {
                *stretch.lanes.last().unwrap()
            };
            // Bays side by side with no ground between them, only their painted lines: the strip they make is
            // carriageway all along, with the pavement behind it (review of slice 3, round 1, F10).
            let a = add(street.from, scale(geo.d, u));
            let b = add(street.from, scale(geo.d, u + BAY_LENGTH));
            let (inner, outer) = (scale(normal, geo.half), scale(normal, geo.half + BAY_DEPTH));
            let area = [add(a, inner), add(b, inner), add(b, outer), add(a, outer)];
            // Its middle beside a lane, a bay can still reach into a junction's area grown by a wide street.
            if reaches_into_a_junction(network, &area) {
                return Err(format!(
                    "parking on \"{}\" at {u} m reaches into a junction",
                    spec.street
                ));
            }
            network.bays.push(ParkingBay { area, lane });
            u += BAY_LENGTH;
        }
        // The pavement is set back where the bays are.
        ranges.push((s, on_right, spec.from_m, u));
    }
    // Ranges on one side of a street may be listed in any order (review of slice 3, round 5, F5), but two that
    // overlap would put bays over bays: refused.
    let mut sorted = ranges.clone();
    sorted.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)).then(a.2.total_cmp(&b.2)));
    for pair in sorted.windows(2) {
        let ((s0, side0, _, to0), (s1, side1, from1, _)) = (pair[0], pair[1]);
        if s0 == s1 && side0 == side1 && from1 < to0 - 0.01 {
            return Err(format!(
                "parking on \"{}\" overlaps other parking on the same side at {from1} m",
                description.street[s0].name
            ));
        }
    }
    Ok(ranges)
}

/// Pavements along every stretch of carriageway, set back behind parking bays, and around the sides of junction
/// boxes that no street leaves from.
fn pavements(
    description: &Description,
    layout: &Layout,
    network: &mut Network,
    bays: &[(usize, bool, f32, f32)],
) {
    let p = description.pavement_m;
    for (s, street) in description.street.iter().enumerate() {
        let geo = &layout.streets[s];
        // The street's carriageway runs between junction boxes: the stretches' extent along it.
        let mut runs: Vec<(f32, f32)> = layout
            .stretches
            .iter()
            .filter(|st| st.street == s)
            .map(|st| (st.from, st.to))
            .collect();
        runs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let mut merged: Vec<(f32, f32)> = Vec::new();
        for (a, b) in runs {
            match merged.last_mut() {
                Some(last) if a <= last.1 + 0.01 => last.1 = last.1.max(b),
                _ => merged.push((a, b)),
            }
        }
        for (a, b) in merged {
            for on_right in [true, false] {
                let normal = scale(right(geo.d), if on_right { 1.0 } else { -1.0 });
                // Pieces along the run: set back where bays are, in order along the street however the parking
                // was listed (review of slice 3, round 5, F5).
                let mut set_back: Vec<(f32, f32)> = bays
                    .iter()
                    .filter(|&&(bs, side, from, to)| {
                        bs == s && side == on_right && to > a && from < b
                    })
                    .map(|&(_, _, from, to)| (from.max(a), to.min(b)))
                    .collect();
                set_back.sort_by(|x, y| x.0.total_cmp(&y.0));
                let mut cuts = vec![(a, geo.half)];
                for (from, to) in set_back {
                    cuts.push((from, geo.half + BAY_DEPTH));
                    cuts.push((to, geo.half));
                }
                cuts.push((b, geo.half));
                for pair in cuts.windows(2) {
                    let ((u0, inner), (u1, _)) = (pair[0], pair[1]);
                    if u1 - u0 < 0.01 {
                        continue;
                    }
                    let a = add(street.from, scale(geo.d, u0));
                    let b = add(street.from, scale(geo.d, u1));
                    let (i, o) = (scale(normal, inner), scale(normal, inner + p));
                    network.areas.push(Area {
                        kind: AreaKind::Pavement,
                        polygon: vec![add(a, i), add(b, i), add(b, o), add(a, o)],
                    });
                }
            }
        }
    }
    for junction in &layout.junctions {
        for out in [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]] {
            if junction.arms.iter().any(|arm| arm.out == out) {
                continue;
            }
            // The streets running past this side, which may be two of different widths in line: the widest one's kerb
            // is this far from the junction's centre, where the junction's area ends (`junctions::connect`).
            let past = junction
                .arms
                .iter()
                .filter(|arm| dot(arm.out, out) == 0.0)
                .map(|arm| layout.streets[arm.street].half)
                .fold(0.0, f32::max);
            let along = [out[1].abs(), out[0].abs()];
            let reach = if along[0] != 0.0 {
                junction.half[0]
            } else {
                junction.half[1]
            } + p;
            let (inner, outer) = (scale(out, past), scale(out, past + p));
            let (a, b) = (scale(along, -reach), scale(along, reach));
            let at = junction.at;
            network.areas.push(Area {
                kind: AreaKind::Pavement,
                polygon: vec![
                    add(add(at, inner), a),
                    add(add(at, inner), b),
                    add(add(at, outer), b),
                    add(add(at, outer), a),
                ],
            });
        }
    }
}

/// The land between streets, behind the pavements: the cells between neighbouring street axes, each side set back
/// where a street runs along it.
fn blocks(
    description: &Description,
    layout: &Layout,
    network: &mut Network,
    bays: &[(usize, bool, f32, f32)],
) {
    let mut xs: Vec<f32> = Vec::new();
    let mut zs: Vec<f32> = Vec::new();
    for (s, street) in description.street.iter().enumerate() {
        let (list, value) = if layout.streets[s].d[0] == 0.0 {
            (&mut xs, street.from[0])
        } else {
            (&mut zs, street.from[1])
        };
        if !list.contains(&value) {
            list.push(value);
        }
    }
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    zs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let p = description.pavement_m;
    // How far a cell's side gives way to a street running along it, or 0.
    let set_back = |vertical: bool, value: f32, low: f32, high: f32| {
        description
            .street
            .iter()
            .enumerate()
            .filter(|(s, street)| {
                (layout.streets[*s].d[0] == 0.0) == vertical
                    && (if vertical {
                        street.from[0]
                    } else {
                        street.from[1]
                    }) == value
            })
            .filter(|(_, street)| {
                let (a, b) = if vertical {
                    (
                        street.from[1].min(street.to[1]),
                        street.from[1].max(street.to[1]),
                    )
                } else {
                    (
                        street.from[0].min(street.to[0]),
                        street.from[0].max(street.to[0]),
                    )
                };
                a < high && b > low
            })
            .map(|(s, _)| {
                let parking = bays.iter().any(|(bs, _, _, _)| *bs == s);
                layout.streets[s].half + p + 1.0 + if parking { BAY_DEPTH } else { 0.0 }
            })
            .fold(0.0f32, f32::max)
    };
    for column in xs.windows(2) {
        for row in zs.windows(2) {
            let (x0, x1, z0, z1) = (column[0], column[1], row[0], row[1]);
            let west = x0 + set_back(true, x0, z0, z1);
            let east = x1 - set_back(true, x1, z0, z1);
            let north = z0 + set_back(false, z0, x0, x1);
            let south = z1 - set_back(false, z1, x0, x1);
            if east - west > 4.0 && south - north > 4.0 {
                network.areas.push(Area {
                    kind: AreaKind::Block,
                    polygon: rectangle_between([west, north], [east, south]),
                });
            }
        }
    }
}

/// A route: the lanes and junction paths from its start, turning as listed, to its end.
fn route(
    spec: &RouteSpec,
    description: &Description,
    layout: &Layout,
    network: &Network,
) -> Result<Route, String> {
    let fail = |what: &str| Err(format!("route \"{}\": {what}", spec.name));
    let Some(s) = description
        .street
        .iter()
        .position(|st| st.name == spec.street)
    else {
        return fail("its street is not described");
    };
    let Some(stretch) = layout.stretches.iter().find(|st| {
        st.street == s
            && st.forward == spec.forward
            && st.from <= spec.start_m
            && spec.start_m <= st.to
    }) else {
        return fail("it starts beside no lane");
    };
    let mut lane = *stretch.lanes.last().unwrap();
    // How far along that lane the route starts (its lanes run from the stretch's `from` going forward, from its
    // `to` going back).
    let start_s = if spec.forward {
        spec.start_m - stretch.from
    } else {
        stretch.to - spec.start_m
    };
    let mut path = vec![Link::Lane(lane)];
    let follow = |lane: &mut LaneId, path: &mut Vec<Link>| {
        while let Some(Link::Lane(next)) = network.lanes[*lane as usize]
            .next
            .iter()
            .find(|link| matches!(link, Link::Lane(_)))
        {
            *lane = *next;
            path.push(Link::Lane(*lane));
        }
    };
    for (k, wanted) in spec.turns.iter().enumerate() {
        follow(&mut lane, &mut path);
        let turn = match wanted {
            TurnSpec::Straight => Turn::Straight,
            TurnSpec::Left => Turn::Left,
            TurnSpec::Right => Turn::Right,
        };
        // The lanes arriving beside this one, the same way: the path may start from any of them.
        let mut approach = vec![lane];
        let mut sideways = |first: LaneId, go_left: bool| {
            let mut at = first;
            loop {
                let side = if go_left {
                    network.lanes[at as usize].left
                } else {
                    network.lanes[at as usize].right
                };
                match side.beyond {
                    Beyond::Lane {
                        lane,
                        same_direction: true,
                    } => {
                        approach.push(lane);
                        at = lane;
                    }
                    _ => break,
                }
            }
        };
        sideways(lane, true);
        sideways(lane, false);
        let Some(connector) = approach.iter().find_map(|&from| {
            network.lanes[from as usize]
                .next
                .iter()
                .find_map(|link| match link {
                    Link::Connector(c) if network.connectors[*c as usize].turn == turn => Some(*c),
                    _ => None,
                })
        }) else {
            return fail(&format!("no path for turn {} ({wanted:?})", k + 1));
        };
        let from = network.connectors[connector as usize].from;
        if from != lane && !move_over(network, &mut path, lane, from, start_s) {
            return fail(&format!(
                "turn {} ({wanted:?}) needs a move into the lane beside that only a solid line allows here; start \
                 the route further back or choose another turn",
                k + 1
            ));
        }
        path.push(Link::Connector(connector));
        lane = network.connectors[connector as usize].to;
        path.push(Link::Lane(lane));
    }
    // The end: along the last lane, through its plain continuations.
    let mut end = spec.end_m;
    loop {
        let centre = &network.lanes[lane as usize].centre;
        let length: f32 = centre
            .windows(2)
            .map(|pair| {
                let d = sub(pair[1], pair[0]);
                dot(d, d).sqrt()
            })
            .sum();
        if end <= length {
            break;
        }
        match network.lanes[lane as usize]
            .next
            .iter()
            .find(|l| matches!(l, Link::Lane(_)))
        {
            Some(Link::Lane(next)) => {
                end -= length;
                lane = *next;
                path.push(Link::Lane(lane));
            }
            _ => return fail("it ends beyond its last lane"),
        }
    }
    Ok(Route {
        name: spec.name.clone(),
        path,
        start_s,
        end_s: end,
    })
}

/// The room a route needs on a stretch to move into the lane beside: the map draws the move over 20 m of it.
const MOVE_OVER_M: f32 = 20.0;

/// Moves the route, which ends in `lane`, into the lane `from` beside it, going the same way: on the last stretch
/// just followed where every line crossed may be crossed from this side, then on along the lanes of `from`'s side
/// (review of slice 3, round 2, F4: before a left-turn lane, not across the solid line beside it). Returns false,
/// leaving the route as it was, where no stretch allows it: such a route is refused (round 3, F5), never made across
/// a solid line. On the route's first lane only the part after its start (`start_s`) counts, and a stretch needs
/// `MOVE_OVER_M` of room for the move (round 4, F5).
fn move_over(
    network: &Network,
    path: &mut Vec<Link>,
    lane: LaneId,
    from: LaneId,
    start_s: f32,
) -> bool {
    // Which side `from` lies on, and how many lanes over.
    let walk = |left: bool| {
        let mut at = lane;
        for steps in 1..=network.lanes.len() {
            let data = &network.lanes[at as usize];
            match (if left { data.left } else { data.right }).beyond {
                Beyond::Lane {
                    lane: next,
                    same_direction: true,
                } if next == from => return Some(steps),
                Beyond::Lane {
                    lane: next,
                    same_direction: true,
                } => at = next,
                _ => return None,
            }
        }
        None
    };
    let Some((left, steps)) = walk(true)
        .map(|steps| (true, steps))
        .or_else(|| walk(false).map(|steps| (false, steps)))
    else {
        return false;
    };
    // The lane `steps` over from `at` on that side, if no line on the way is solid from this side.
    let over = |at: LaneId| {
        let mut at = at;
        for _ in 0..steps {
            let data = &network.lanes[at as usize];
            let side = if left { data.left } else { data.right };
            match side.beyond {
                Beyond::Lane {
                    lane: next,
                    same_direction: true,
                } if side.line != Line::Solid => at = next,
                _ => return None,
            }
        }
        Some(at)
    };
    // The stretches just followed, each the plain continuation of the one before; the latest that allows it.
    let mut first = path.len() - 1;
    while first > 0 {
        match (path[first - 1], path[first]) {
            (Link::Lane(a), Link::Lane(b))
                if network.lanes[a as usize].next.contains(&Link::Lane(b)) =>
            {
                first -= 1
            }
            _ => break,
        }
    }
    for j in (first..path.len()).rev() {
        let Link::Lane(at) = path[j] else { continue };
        let centre = &network.lanes[at as usize].centre;
        let length: f32 = centre
            .windows(2)
            .map(|pair| {
                let d = sub(pair[1], pair[0]);
                dot(d, d).sqrt()
            })
            .sum();
        let room = if j == 0 { length - start_s } else { length };
        if room < MOVE_OVER_M {
            continue;
        }
        let Some(mut beside) = over(at) else { continue };
        // Over on stretch j, then on along the lanes beside to `from`.
        let mut tail = vec![Link::Lane(beside)];
        while beside != from {
            let next = network.lanes[beside as usize]
                .next
                .iter()
                .find_map(|link| match link {
                    Link::Lane(next) => Some(*next),
                    Link::Connector(_) => None,
                });
            match next {
                Some(next) => {
                    beside = next;
                    tail.push(Link::Lane(next));
                }
                None => break,
            }
        }
        if beside == from {
            path.truncate(j + 1);
            path.extend(tail);
            return true;
        }
    }
    false
}

/// The unit direction of a straight centre line.
fn direction(centre: &[Point]) -> Point {
    let d = sub(centre[1], centre[0]);
    scale(d, 1.0 / dot(d, d).sqrt())
}

/// The point of a lane's centre line beside `p` (the lane is straight).
fn road_point(network: &Network, lane: LaneId, p: Point) -> Point {
    let centre = &network.lanes[lane as usize].centre;
    let t = direction(centre);
    add(centre[0], scale(t, dot(sub(p, centre[0]), t)))
}

/// The rectangle around a street's axis from `a` to `b`, `half` to each side.
fn rectangle(a: Point, b: Point, half: f32) -> Vec<Point> {
    let d = sub(b, a);
    let n = scale(right(scale(d, 1.0 / dot(d, d).sqrt())), half);
    vec![sub(a, n), sub(b, n), add(b, n), add(a, n)]
}

/// The axis-aligned rectangle with corners `a` and `b`.
fn rectangle_between(a: Point, b: Point) -> Vec<Point> {
    let (x0, x1) = (a[0].min(b[0]), a[0].max(b[0]));
    let (z0, z1) = (a[1].min(b[1]), a[1].max(b[1]));
    vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
}
