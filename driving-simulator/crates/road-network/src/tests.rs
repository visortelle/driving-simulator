//! Tests of the network on a small one built here: lane matching (lane, distance along, signed offset, ties, the
//! gaps between bands, junctions), the grid against a search of every segment, the pack and its fingerprint, the
//! refusal of unusable networks, the signal plans, and the junction paths ahead of a place (on a ring road).

use super::*;
use crate::pack::{PackError, pack, unpack};

fn side(line: Line, beyond: Beyond) -> Side {
    Side { line, beyond }
}

fn lane(centre: Vec<Point>, left: Side, next: Vec<Link>, previous: Vec<Link>) -> Lane {
    Lane {
        centre,
        width: 3.0,
        kind: RoadKind::Main,
        speed_limit_kmh: Some(50.0),
        street: 0,
        left,
        right: side(Line::None, Beyond::Kerb),
        next,
        previous,
        no_entry: false,
    }
}

/// A street running north through a junction at the origin (a 20 m square), one lane each way, and a right turn
/// from the northbound lane into a street going east.
fn small() -> Network {
    let opposite = |lane| {
        side(
            Line::Solid,
            Beyond::Lane {
                lane,
                same_direction: false,
            },
        )
    };
    Network {
        name: "small".to_string(),
        streets: vec!["North road".to_string(), "East road".to_string()],
        lanes: vec![
            // 0: northbound, south of the junction.
            lane(
                vec![[1.5, 50.0], [1.5, 10.0]],
                opposite(1),
                vec![Link::Connector(0), Link::Connector(1)],
                vec![],
            ),
            // 1: southbound, south of the junction.
            lane(
                vec![[-1.5, 10.0], [-1.5, 50.0]],
                opposite(0),
                vec![],
                vec![],
            ),
            // 2: eastbound, east of the junction.
            lane(
                vec![[10.0, 1.5], [50.0, 1.5]],
                side(Line::None, Beyond::Kerb),
                vec![],
                vec![Link::Connector(0)],
            ),
            // 3: northbound, north of the junction.
            lane(
                vec![[1.5, -10.0], [1.5, -50.0]],
                side(Line::None, Beyond::Kerb),
                vec![],
                vec![Link::Connector(1)],
            ),
        ],
        connectors: vec![
            Connector {
                junction: 0,
                from: 0,
                to: 2,
                centre: vec![[1.5, 10.0], [4.0, 4.0], [10.0, 1.5]],
                width: 3.0,
                turn: Turn::Right,
                control: Control::Signal(0),
            },
            Connector {
                junction: 0,
                from: 0,
                to: 3,
                centre: vec![[1.5, 10.0], [1.5, -10.0]],
                width: 3.0,
                turn: Turn::Straight,
                control: Control::Signal(0),
            },
        ],
        junctions: vec![Junction {
            kind: JunctionKind::Crossing,
            area: vec![[-10.0, -10.0], [10.0, -10.0], [10.0, 10.0], [-10.0, 10.0]],
            connectors: vec![0, 1],
            conflicts: vec![],
        }],
        groups: vec![SignalGroup { junction: 0 }],
        plans: vec![SignalPlan {
            junction: 0,
            cycle_ticks: 3600,
            offset_ticks: 600,
            amber_ticks: 180,
            red_amber_ticks: 90,
            greens: vec![Green {
                group: 0,
                from: 0,
                to: 1200,
            }],
        }],
        ..Network::default()
    }
}

#[test]
fn a_point_is_located_on_its_lane_with_the_distance_along_and_the_offset_to_the_right() {
    let map = RoadMap::new(small()).unwrap();
    let at = |x: f32, z: f32| map.locate_lane([x, z]).map(|l| (l.on, l.s, l.offset));
    // Northbound: 20 m from its start; east is to the driver's right.
    assert_eq!(at(2.0, 30.0), Some((Link::Lane(0), 20.0, 0.5)));
    // Southbound: east is to the driver's left.
    assert_eq!(at(-1.0, 30.0), Some((Link::Lane(1), 20.0, -0.5)));
    // On the line between them, as near to both: the lower id.
    assert_eq!(at(0.0, 30.0), Some((Link::Lane(0), 20.0, -1.5)));
    // Beyond both bands, and past a lane's end, inside the junction.
    assert_eq!(at(3.5, 30.0), None);
    assert_eq!(at(1.5, 5.0), None);
    assert_eq!(map.junction_at([1.5, 5.0]), Some(0));
    assert!(map.on_carriageway([1.5, 5.0]));
    assert!(!map.on_carriageway([3.5, 30.0]));
    // A junction path, and a point along it.
    assert_eq!(
        map.locate_connector([1.5, 0.0]).map(|l| (l.on, l.s)),
        Some((Link::Connector(1), 10.0))
    );
    assert_eq!(
        map.point_at(Link::Lane(0), 15.0),
        ([1.5, 35.0], [0.0, -1.0])
    );
}

/// The grid gives what a search of every lane's whole centre line gives, for many points around the network (its
/// lanes join no lane end to end, so each line is one lane).
#[test]
fn the_grid_finds_what_a_search_of_every_segment_finds() {
    let map = RoadMap::new(small()).unwrap();
    let network = map.network();
    let links: Vec<(Link, f32)> = network
        .lanes
        .iter()
        .enumerate()
        .map(|(id, lane)| (Link::Lane(id as u32), lane.width))
        .collect();
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % 12_000) as f32 / 100.0 - 60.0
    };
    for _ in 0..20_000 {
        let p = [next(), next()];
        let mut best: Option<(f32, Location)> = None;
        for &(link, width) in &links {
            let Some(location) = map.locate_on(link, p) else {
                continue;
            };
            let d = location.offset.abs();
            if d <= width / 2.0
                && best
                    .as_ref()
                    .is_none_or(|(bd, b)| (d, link, location.s) < (*bd, b.on, b.s))
            {
                best = Some((d, location));
            }
        }
        assert_eq!(map.locate_lane(p), best.map(|(_, l)| l), "at {p:?}");
    }
}

#[test]
fn the_pack_round_trips_and_its_fingerprint_follows_the_content() {
    let network = small();
    let bytes = pack(&network);
    let map = unpack(&bytes).unwrap();
    assert_eq!(map.network(), &network);
    assert_eq!(map.fingerprint(), pack::fingerprint(&network));
    let mut other = small();
    other.lanes[0].speed_limit_kmh = Some(30.0);
    assert_ne!(pack::fingerprint(&other), map.fingerprint());
    // A changed byte in the body, another format, and something else altogether are refused.
    let mut damaged = bytes.clone();
    let last = damaged.len() - 1;
    damaged[last] ^= 0x01;
    assert!(matches!(unpack(&damaged), Err(PackError::Damaged(_))));
    let mut later = bytes.clone();
    later[4] = later[4].wrapping_add(1);
    assert!(matches!(
        unpack(&later),
        Err(PackError::FormatVersion { .. } | PackError::NotAPack)
    ));
    assert!(matches!(unpack(b"not a pack"), Err(PackError::NotAPack)));
}

/// What a damage is called, and the damage.
type Damage = (&'static str, fn(&mut Network));

#[test]
fn a_network_naming_what_it_does_not_hold_is_refused() {
    let damages: [Damage; 5] = [
        ("a successor", |n| n.lanes[0].next.push(Link::Lane(9))),
        ("a neighbour", |n| {
            n.lanes[0].left.beyond = Beyond::Lane {
                lane: 9,
                same_direction: false,
            }
        }),
        ("a signal group", |n| {
            n.connectors[0].control = Control::Signal(5)
        }),
        ("a green past the cycle", |n| n.plans[0].greens[0].to = 4000),
        ("a centre line of one point", |n| {
            n.lanes[1].centre.truncate(1)
        }),
    ];
    for (what, damage) in damages {
        let mut network = small();
        damage(&mut network);
        assert!(RoadMap::new(network).is_err(), "accepted {what}");
    }
}

/// Review of slice 3, round 1, F1 and F11: a plan that gives conflicting paths green together, and a lane whose
/// neighbour does not have it beside itself, are refused.
#[test]
fn conflicting_greens_and_one_sided_neighbours_are_refused() {
    let damages: [Damage; 3] = [
        ("two conflicting paths under one group", |n| {
            n.junctions[0].conflicts = vec![[0, 1]];
        }),
        ("two conflicting groups green together", |n| {
            n.junctions[0].conflicts = vec![[0, 1]];
            n.groups.push(SignalGroup { junction: 0 });
            n.connectors[1].control = Control::Signal(1);
            n.plans[0].greens.push(Green {
                group: 1,
                from: 1000,
                to: 2000,
            });
        }),
        ("a neighbour that does not name the lane back", |n| {
            n.lanes[1].left.beyond = Beyond::Lane {
                lane: 2,
                same_direction: false,
            }
        }),
    ];
    for (what, damage) in damages {
        let mut network = small();
        damage(&mut network);
        assert!(RoadMap::new(network).is_err(), "accepted {what}");
    }
    // The same two groups one after the other are fine.
    let mut network = small();
    network.junctions[0].conflicts = vec![[0, 1]];
    network.groups.push(SignalGroup { junction: 0 });
    network.connectors[1].control = Control::Signal(1);
    network.plans[0].greens.push(Green {
        group: 1,
        from: 1500,
        to: 2500,
    });
    RoadMap::new(network).unwrap();
}

#[test]
fn a_plan_shows_green_amber_and_red_and_red_with_amber_where_the_profile_shows_it() {
    let plan = &small().plans[0];
    // The cycle starts at tick 600 (its offset): green for 20 s, amber 3 s, red, and red with amber 1.5 s before.
    let at = |tick: u64, red_amber: bool| plan.light(0, tick, red_amber);
    assert_eq!(at(0, true), Light::Red);
    assert_eq!(at(600, true), Light::Green);
    assert_eq!(at(1799, true), Light::Green);
    assert_eq!(at(1800, true), Light::Amber);
    assert_eq!(at(1979, true), Light::Amber);
    assert_eq!(at(1980, true), Light::Red);
    assert_eq!(at(4110, true), Light::RedAmber);
    assert_eq!(at(4110, false), Light::Red);
    assert_eq!(at(4199, true), Light::RedAmber);
    assert_eq!(at(4200, true), Light::Green);
    // A group the plan never gives green.
    assert_eq!(plan.light(1, 600, true), Light::Red);
}

/// Review of slice 3, round 2, F6: a conflicting group may not get green while the other still shows amber: the
/// windows compared are green and the amber after it.
#[test]
fn a_green_during_a_conflicting_amber_is_refused() {
    let mut network = small();
    network.junctions[0].conflicts = vec![[0, 1]];
    network.groups.push(SignalGroup { junction: 0 });
    network.connectors[1].control = Control::Signal(1);
    // Group 0 is green from 0 to 1200, then amber for 180 ticks; group 1 green from 1200.
    network.plans[0].greens.push(Green {
        group: 1,
        from: 1200,
        to: 2400,
    });
    assert!(RoadMap::new(network.clone()).is_err());
    // After the amber, it may.
    network.plans[0].greens[1].from = 1380;
    RoadMap::new(network.clone()).unwrap();
    // Nor across the end of the cycle: a green to 3600 shows amber into the next cycle's first ticks.
    network.plans[0].greens = vec![
        Green {
            group: 0,
            from: 2000,
            to: 3600,
        },
        Green {
            group: 1,
            from: 0,
            to: 1000,
        },
    ];
    assert!(RoadMap::new(network).is_err());
}

/// Review of slice 3, round 5, F3: a lone lane 60 m long, given by its two ends and by a point every metre, matches
/// the same: nothing beyond either end.
#[test]
fn a_lane_given_by_more_points_matches_the_same_beyond_its_ends() {
    for points in [2, 61] {
        let centre: Vec<Point> = (0..points)
            .map(|k| [0.0, -60.0 * k as f32 / (points - 1) as f32])
            .collect();
        let network = Network {
            name: "lone".to_string(),
            streets: vec!["A".to_string()],
            lanes: vec![lane(centre, side(Line::None, Beyond::Kerb), vec![], vec![])],
            ..Network::default()
        };
        let map = RoadMap::new(network).unwrap();
        for p in [[0.0, 0.5], [0.0, -60.5]] {
            assert_eq!(map.locate_lane(p), None, "{points} points, at {p:?}");
            assert_eq!(
                map.locate_on(Link::Lane(0), p),
                None,
                "{points} points, at {p:?}"
            );
        }
    }
}

/// Review of slice 3, round 5, F4: a path's signal group must belong to the path's own junction.
#[test]
fn a_path_controlled_by_another_junctions_group_is_refused() {
    let mut network = small();
    network.junctions[0].conflicts = vec![[0, 1]];
    network.junctions.push(Junction {
        kind: JunctionKind::Crossing,
        area: vec![[100.0, -10.0], [120.0, -10.0], [120.0, 10.0], [100.0, 10.0]],
        connectors: vec![],
        conflicts: vec![],
    });
    network.groups.push(SignalGroup { junction: 1 });
    network.connectors[1].control = Control::Signal(1);
    let plan = |junction: u32, group: u32| SignalPlan {
        junction,
        cycle_ticks: 300,
        offset_ticks: 0,
        amber_ticks: 30,
        red_amber_ticks: 0,
        greens: vec![Green {
            group,
            from: 0,
            to: 60,
        }],
    };
    network.plans = vec![plan(0, 0), plan(1, 1)];
    assert!(RoadMap::new(network).is_err());
}

/// The small network with what every kind of reference needs: a second junction with its own signal group and
/// plan, a stop line at the end of the northbound lane, a crossing over the lane north of the junction, a sign and a
/// parking bay beside lanes, a signal head and a route.
fn rich() -> Network {
    let mut network = small();
    network.junctions.push(Junction {
        kind: JunctionKind::Crossing,
        area: vec![[100.0, -10.0], [120.0, -10.0], [120.0, 10.0], [100.0, 10.0]],
        connectors: vec![],
        conflicts: vec![],
    });
    network.groups.push(SignalGroup { junction: 1 });
    network.plans.push(SignalPlan {
        junction: 1,
        cycle_ticks: 300,
        offset_ticks: 0,
        amber_ticks: 30,
        red_amber_ticks: 0,
        greens: vec![Green {
            group: 1,
            from: 0,
            to: 60,
        }],
    });
    network.stop_lines.push(StopLine {
        lane: 0,
        kind: StopKind::Signal(0),
        ends: [[0.0, 10.0], [3.0, 10.0]],
    });
    network.crossings.push(Crossing {
        area: [[0.0, -31.0], [3.0, -31.0], [3.0, -29.0], [0.0, -29.0]],
        lanes: vec![3],
    });
    network.signs.push(Sign {
        kind: SignKind::Stop,
        at: [4.0, 30.0],
        facing: [0.0, 1.0],
        lane: Some(0),
    });
    network.bays.push(ParkingBay {
        area: [[3.0, -40.0], [5.0, -40.0], [5.0, -45.0], [3.0, -45.0]],
        lane: 3,
    });
    network.heads.push(SignalHead {
        at: [4.0, 11.0],
        facing: [0.0, 1.0],
        group: 0,
    });
    network.routes.push(Route {
        name: "r".to_string(),
        path: vec![Link::Lane(0), Link::Connector(1), Link::Lane(3)],
        start_s: 0.0,
        end_s: 10.0,
    });
    network
}

/// A corruption of a reference: what it is, the name the refusal must give, and the change.
type Corruption = (&'static str, &'static str, Box<dyn Fn(&mut Network)>);

/// Rule 3 of the review of slice 3, round 5: a network is refused unless every reference points to something of its
/// own. Each kind of reference is corrupted twice where it can be, once out of range and once naming something that
/// is not its own, and the refusal names what holds the reference.
#[test]
fn every_reference_out_of_range_or_not_its_own_is_refused_by_name() {
    assert_eq!(RoadMap::new(rich()).err(), None);
    let far = 99;
    let cases: Vec<Corruption> = vec![
        (
            "a path's group, out of range",
            "junction path 1",
            Box::new(move |n| n.connectors[1].control = Control::Signal(far)),
        ),
        (
            "a path's group, another junction's",
            "junction path 1",
            Box::new(|n| n.connectors[1].control = Control::Signal(1)),
        ),
        (
            "a stop line's group, out of range",
            "stop line 0",
            Box::new(move |n| n.stop_lines[0].kind = StopKind::Signal(far)),
        ),
        (
            "a stop line's group, another junction's",
            "stop line 0",
            Box::new(|n| n.stop_lines[0].kind = StopKind::Signal(1)),
        ),
        (
            "a stop line's lane, out of range",
            "stop line 0",
            Box::new(move |n| n.stop_lines[0].lane = far),
        ),
        (
            "a stop line's lane, leading into no junction of its group",
            "stop line 0",
            Box::new(|n| n.stop_lines[0].lane = 1),
        ),
        (
            "a plan's green, out of range",
            "signal plan of junction 0",
            Box::new(move |n| n.plans[0].greens[0].group = far),
        ),
        (
            "a plan's green, another junction's group",
            "signal plan of junction 0",
            Box::new(|n| n.plans[0].greens[0].group = 1),
        ),
        (
            "a crossing's lane, out of range",
            "crossing 0",
            Box::new(move |n| n.crossings[0].lanes = vec![far]),
        ),
        (
            "a crossing's lane, not crossing it",
            "crossing 0",
            Box::new(|n| n.crossings[0].lanes = vec![2]),
        ),
        (
            "a sign's lane, out of range",
            "sign 0",
            Box::new(move |n| n.signs[0].lane = Some(far)),
        ),
        (
            "a sign's lane, not beside it",
            "sign 0",
            Box::new(|n| n.signs[0].lane = Some(2)),
        ),
        (
            "a bay's lane, out of range",
            "parking bay 0",
            Box::new(move |n| n.bays[0].lane = far),
        ),
        (
            "a bay's lane, not beside it",
            "parking bay 0",
            Box::new(|n| n.bays[0].lane = 2),
        ),
        (
            "a route's step, out of range",
            "route \"r\"",
            Box::new(move |n| n.routes[0].path[2] = Link::Lane(far)),
        ),
        (
            "a route's step, not following",
            "route \"r\"",
            Box::new(|n| n.routes[0].path[1] = Link::Connector(0)),
        ),
        (
            "a lane's successor, out of range",
            "lane 0",
            Box::new(move |n| n.lanes[0].next.push(Link::Lane(far))),
        ),
        (
            "a lane's successor, not coming from it",
            "lane 1",
            Box::new(|n| n.lanes[1].next.push(Link::Lane(3))),
        ),
        (
            "a path's lane, out of range",
            "junction path 0",
            Box::new(move |n| n.connectors[0].from = far),
        ),
        (
            "a path's lane, not leading into it",
            "junction path 0",
            Box::new(|n| n.connectors[0].from = 1),
        ),
        (
            "a path's junction, out of range",
            "junction path 0",
            Box::new(move |n| n.connectors[0].junction = far),
        ),
        (
            "a path's junction, not holding it",
            "junction path 0",
            Box::new(|n| n.connectors[0].junction = 1),
        ),
        (
            "a group's junction, out of range",
            "signal group",
            Box::new(move |n| n.groups[0].junction = far),
        ),
        (
            "a group's junction, not its paths'",
            "signal group",
            Box::new(|n| n.groups[0].junction = 1),
        ),
        (
            "a head's group, out of range",
            "signal head",
            Box::new(move |n| n.heads[0].group = far),
        ),
        (
            "a neighbour, out of range",
            "lane 0",
            Box::new(move |n| {
                n.lanes[0].left.beyond = Beyond::Lane {
                    lane: far,
                    same_direction: false,
                }
            }),
        ),
        (
            "a neighbour, not naming it back",
            "lane 0",
            Box::new(|n| {
                n.lanes[0].left.beyond = Beyond::Lane {
                    lane: 2,
                    same_direction: false,
                }
            }),
        ),
    ];
    for (what, named, damage) in cases {
        let mut network = rich();
        damage(&mut network);
        match RoadMap::new(network) {
            Ok(_) => panic!("{what}: accepted"),
            Err(error) => assert!(
                error.contains(named),
                "{what}: the refusal \"{error}\" does not name {named}"
            ),
        }
    }
}

/// Review of slice 3, round 6, F2: a junction path must start where its lane ends and end where the lane it leads
/// to starts, even when every reference names it back: the straight path sent to the eastbound lane is refused.
#[test]
fn a_path_whose_ends_do_not_meet_its_lanes_is_refused() {
    let mut network = small();
    network.connectors[1].to = 2;
    network.lanes[3]
        .previous
        .retain(|link| *link != Link::Connector(1));
    network.lanes[2].previous.push(Link::Connector(1));
    assert!(RoadMap::new(network).is_err());
}

/// T-2328: nine cuts in three overlapping runs near the south end of two opposing lanes.
#[test]
fn neighbouring_pieces_keep_the_same_close_cuts_in_both_directions() {
    let mut lanes = small().lanes;
    lanes.truncate(2);
    lanes[0].next.clear();
    let network = Network {
        streets: vec!["A".into()],
        lanes,
        ..Network::default()
    };
    let seed = 39;
    let cuts = transform::seeded_cuts(&network, seed, 9);
    let cut = transform::cut_across(&network, &cuts);
    cut.check().unwrap_or_else(|e| panic!("seed {seed}: {e}"));
    assert_eq!(cut.lanes.len(), 14, "seed {seed}");
    for lane in &cut.lanes {
        let Beyond::Lane {
            lane: other,
            same_direction: false,
        } = lane.left.beyond
        else {
            panic!("seed {seed}: lost the opposite lane");
        };
        let opposite = &cut.lanes[other as usize].centre;
        assert_eq!(
            [lane.centre[0][1], lane.centre[1][1]],
            [opposite[1][1], opposite[0][1]],
            "seed {seed}"
        );
    }
}

/// The shorter outer lane rules out cuts that miss it, leave too little at its end,
/// come too close to a kept cut or pass it in the other order.
#[test]
fn neighbouring_pieces_follow_the_same_skew_cuts_across_the_whole_road() {
    let mut network = small();
    let beside = |lane| {
        side(
            Line::Broken,
            Beyond::Lane {
                lane,
                same_direction: true,
            },
        )
    };
    network.lanes[0].right = beside(4);
    network.lanes.push(lane(
        vec![[4.5, 38.0], [4.5, 14.0]],
        beside(0),
        vec![],
        vec![],
    ));
    network.check().unwrap();
    let mut cuts = [
        [[-1.5, 20.0], [4.5, 32.0]],
        [[-1.5, 22.0], [4.5, 34.0]],
        [[-1.5, 12.0], [4.5, 13.0]],
        [[-1.5, 16.0], [4.5, 15.0]],
        [[-1.5, 25.0], [4.5, 35.0]],
        [[-1.5, 30.0], [4.5, 22.0]],
        [[-1.5, 17.0], [1.5, 18.0]],
    ];
    let cut = transform::cut_across_with(&network, &cuts, 2.0);
    cut.check().unwrap();
    cuts.reverse();
    assert_eq!(transform::cut_across_with(&network, &cuts, 2.0), cut);
    assert_eq!(cut.lanes.len(), network.lanes.len() + 6);
    // The short pieces between the two skew cuts have no overlap along the street.
    let middle = |id: usize, ends| {
        let [Link::Lane(next)] = cut.lanes[id].next[..] else {
            panic!("no cut on lane {id}")
        };
        let line = &cut.lanes[next as usize].centre;
        assert_eq!([line[0][1], line[1][1]], ends);
        next
    };
    let inner = &cut.lanes[middle(0, [28.0, 26.0]) as usize];
    assert_eq!(inner.right, beside(middle(4, [34.0, 32.0])));
    assert_eq!(
        inner.left.beyond,
        Beyond::Lane {
            lane: middle(1, [20.0, 22.0]),
            same_direction: false,
        }
    );
}

/// One verdict per lane end. A second copy of the same line would judge the crossing twice.
#[test]
fn a_lane_end_has_only_one_stop_line() {
    for seed in 0x5EED_2307..0x5EED_230F {
        let original = if seed % 2 == 0 { rich() } else { ring() };
        let cuts = transform::seeded_cuts(&original, seed, 6);
        let mut network = transform::cut_across(&original, &cuts);
        network.check().unwrap();
        let mut copy = network.stop_lines[0];
        if seed & 2 != 0 {
            copy.ends.reverse();
        }
        network.stop_lines.push(copy);
        assert!(
            network.check().is_err_and(|e| e.contains("stop line 1")),
            "seed {seed:#x}: accepted duplicate {copy:?}"
        );
    }
}

/// A correct midpoint alone cannot tell a line across a lane from one along it or a mere point.
#[test]
fn both_ends_of_a_stop_line_meet_the_lane_edges_in_either_order() {
    for seed in 0x5EED_2307..0x5EED_230F {
        let original = rich();
        let cuts = transform::seeded_cuts(&original, seed, 6);
        let mut network = transform::cut_across(&original, &cuts);
        let mut check = |mut ends: [Point; 2], valid| {
            for _ in 0..2 {
                ends.reverse();
                network.stop_lines[0].ends = ends;
                let result = network.check();
                assert_eq!(
                    result.is_ok(),
                    valid,
                    "seed {seed:#x}, {ends:?}: {result:?}"
                );
            }
        };
        check([[0.0, 10.04], [3.0, 10.04]], true);
        check([[1.5, 8.5], [1.5, 11.5]], false);
        check([[1.5, 10.0]; 2], false);
        check([[0.0, 10.06], [3.0, 9.94]], false);
    }
}

/// The same footprint, starting one corner later, would turn the bars across traffic. The order matters even
/// on a square, with a cut through the crossing or a bend elsewhere on the lane.
#[test]
fn a_crossings_first_edge_runs_across_traffic_and_its_last_along_it() {
    let mut network = rich();
    network.lanes[3].centre = vec![[1.5, -10.0], [1.5, -35.0], [20.0, -35.0]];
    for width in [2.5, 3.25, 3.75, 4.0] {
        let (left, right) = (1.5 - width / 2.0, 1.5 + width / 2.0);
        network.lanes[3].width = width;
        network.crossings[0].area = [[left, -32.0], [right, -32.0], [right, -28.0], [left, -28.0]];
        let cut = transform::cut_across(&network, &[[[-5.0, -30.0], [5.0, -30.0]]]);
        assert_eq!(cut.crossings[0].lanes.len(), 2);
        for mut map in [network.clone(), cut] {
            for corner in 0..4 {
                let result = map.check();
                if corner % 2 == 0 {
                    result.unwrap();
                } else {
                    assert!(
                        result.is_err_and(|e| e.contains("crossing 0") && e.contains("lane 3")),
                        "accepted the wrong first edge at width {width}, corner {corner}"
                    );
                }
                map.crossings[0].area.rotate_left(1);
            }
        }
    }
}

/// One stretch crosses the zebra, another runs on the extension of its edge, well clear of it. Only a
/// direction over the paint counts, including on the second visit or on a second lane.
#[test]
fn every_lane_must_follow_the_bars_only_where_it_meets_the_crossing() {
    let mut network = rich();
    network.lanes[3]
        .centre
        .extend([[10.0, -31.0], [20.0, -31.0]]);
    network.check().unwrap();
    network.lanes[3]
        .centre
        .extend([[20.0, -30.0], [-5.0, -30.0]]);
    assert!(network.check().unwrap_err().contains("lane 3"));

    let mut network = rich();
    network.lanes[2]
        .centre
        .extend([[4.0, -30.0], [-5.0, -30.0]]);
    network.crossings[0].lanes.push(2);
    assert!(network.check().unwrap_err().contains("lane 2"));
    network.crossings[0].lanes.clear();
    assert!(network.check().unwrap_err().contains("crossing 0"));
}

#[test]
fn a_shifted_line_is_ahead_only_as_far_as_the_paint() {
    for seed in 0x5EED_2307..0x5EED_230F {
        let mut network = rich();
        let z = if seed % 2 == 0 { 10.03125 } else { 9.96875 };
        for end in &mut network.stop_lines[0].ends {
            end[1] = z;
        }
        let cuts = transform::seeded_cuts(&network, seed, 6);
        let map = RoadMap::new(transform::cut_across(&network, &cuts)).unwrap();
        for d in [2.984375, 3.0, 3.015625] {
            let at = map.locate_lane([1.5, z + d]).unwrap();
            let expected = if d <= 3.0 { vec![(0, d)] } else { vec![] };
            assert_eq!(
                map.stop_lines_ahead(&at, 3.0),
                expected,
                "seed {seed:#x}, {d}"
            );
        }
        if z > 10.0 {
            let past = map.locate_lane([1.5, 10.0]).unwrap();
            assert!(
                map.stop_lines_ahead(&past, 3.0).is_empty(),
                "seed {seed:#x}"
            );
        }
    }
}

/// Two lanes joined end to end round a plain bend, no junction between: north to the corner at 30 km/h, then east
/// at 50 km/h.
fn plain_bend() -> Network {
    let mut first = lane(
        vec![[0.0, 10.0], [0.0, 0.0]],
        side(Line::None, Beyond::Kerb),
        vec![Link::Lane(1)],
        vec![],
    );
    first.speed_limit_kmh = Some(30.0);
    let second = lane(
        vec![[0.0, 0.0], [10.0, 0.0]],
        side(Line::None, Beyond::Kerb),
        vec![],
        vec![Link::Lane(0)],
    );
    Network {
        name: "bend".to_string(),
        streets: vec!["A".to_string()],
        lanes: vec![first, second],
        ..Network::default()
    }
}

/// Review of slice 3, round 6, F3: outside a plain bend, where both lanes' ends are as near, the matching decides by
/// geometry, never by an id: cutting the first lane changes no answer there (the place, the offset, the direction,
/// the limit).
#[test]
fn outside_a_plain_bend_a_cut_changes_no_answer() {
    let before = RoadMap::new(plain_bend()).unwrap();
    let after = RoadMap::new(crate::transform::cut_across(
        &plain_bend(),
        &[[[-5.0, 5.0], [5.0, 5.0]]],
    ))
    .unwrap();
    assert_eq!(after.network().lanes.len(), 3);
    let answer = |map: &RoadMap, p: Point| {
        let at = map.locate_lane(p).unwrap();
        let Link::Lane(id) = at.on else {
            unreachable!()
        };
        (
            map.point_at(at.on, at.s).0,
            at.offset,
            at.direction,
            map.network().lanes[id as usize].speed_limit_kmh,
        )
    };
    for p in [
        [-0.5, -0.5],
        [-0.2, -0.6],
        [-0.6, -0.2],
        [-1.0, -0.4],
        [-0.4, -1.0],
    ] {
        assert_eq!(answer(&before, p), answer(&after, p), "at {p:?}");
    }
}

fn cut_at_bend(turn: f32) -> (RoadMap, RoadMap) {
    let mut network = plain_bend();
    network.lanes.truncate(1);
    network.lanes[0].next.clear();
    network.lanes[0].centre.push([turn * 10.0, 0.0]);
    let cut = transform::cut_across(&network, &[[[-2.0, 2.0], [2.0, -2.0]]]);
    assert_eq!(cut.lanes.len(), 2);
    (RoadMap::new(network).unwrap(), RoadMap::new(cut).unwrap())
}

/// D-0184, T-2306. Only query 3's measured rounding of the distance back to x is expected.
/// Remove the pin and should_panic when the distance is fixed or T-2308 lands.
#[test]
#[should_panic(expected = "T-2306: two steps in x")]
fn t_2306_distance_round_trip_at_a_cut_bend() {
    let (before, after) = cut_at_bend(-1.0);
    let seed = 0x5EED_2307;
    let p = transform::seeded_points(after.network(), seed, 0)[3];
    assert_eq!(p, [-2.0792851, -0.26437002], "seed {seed:#x}");
    let project = |map: &RoadMap| {
        let at = map.locate_lane(p).unwrap();
        map.point_at(at.on, at.s).0
    };
    let pair = (project(&before), project(&after));
    assert_eq!(pair, ([-2.0792847, 0.0], [p[0], 0.0]), "seed {seed:#x}");
    assert_eq!(pair.0, pair.1, "T-2306: two steps in x, seed {seed:#x}");
}

/// Cut through the vertex itself. The same side of each bend must own the point on both maps.
#[test]
fn cutting_at_a_bend_keeps_the_matched_direction() {
    for turn in [-1.0, 1.0] {
        let (before, after) = cut_at_bend(turn);
        let seed = 0x5EED_2307;
        let mut points = transform::seeded_points(after.network(), seed, 2000);
        points.extend([[0.0, 0.0], [-0.5 * turn, -0.5], [0.5 * turn, 0.5]]);
        for p in points {
            let answer = |map: &RoadMap| map.locate_lane(p).map(|at| (at.direction, at.offset));
            assert_eq!(
                answer(&before),
                answer(&after),
                "seed {seed:#x}, {turn}, {p:?}"
            );
        }
    }
}

/// A ring road through a junction (a 20 m square at the origin): east into it (lane 0, 50 m, a give-way line across its
/// end), straight across (path 0, 20 m), then round the ring by lanes joined end to end at its corners (lanes 1 to 4:
/// 50, 58.5, 120 and 58.5 m) back into lane 0; and a turn from lane 0 (path 1, 13 m) out of the ring (lane 5, 40 m),
/// through a second junction (path 2, 20 m) into a last lane (lane 6, 40 m).
fn ring() -> Network {
    let kerb = || side(Line::None, Beyond::Kerb);
    let path =
        |junction: u32, from: LaneId, to: LaneId, centre: Vec<Point>, turn: Turn| Connector {
            junction,
            from,
            to,
            centre,
            width: 3.0,
            turn,
            control: if from == 0 {
                Control::GiveWay
            } else {
                Control::Uncontrolled
            },
        };
    Network {
        name: "ring".to_string(),
        streets: vec!["Ring road".to_string()],
        lanes: vec![
            lane(
                vec![[-60.0, 1.5], [-10.0, 1.5]],
                kerb(),
                vec![Link::Connector(0), Link::Connector(1)],
                vec![Link::Lane(4)],
            ),
            lane(
                vec![[10.0, 1.5], [60.0, 1.5]],
                kerb(),
                vec![Link::Lane(2)],
                vec![Link::Connector(0)],
            ),
            lane(
                vec![[60.0, 1.5], [60.0, 60.0]],
                kerb(),
                vec![Link::Lane(3)],
                vec![Link::Lane(1)],
            ),
            lane(
                vec![[60.0, 60.0], [-60.0, 60.0]],
                kerb(),
                vec![Link::Lane(4)],
                vec![Link::Lane(2)],
            ),
            lane(
                vec![[-60.0, 60.0], [-60.0, 1.5]],
                kerb(),
                vec![Link::Lane(0)],
                vec![Link::Lane(3)],
            ),
            lane(
                vec![[-1.5, -7.0], [-1.5, -47.0]],
                kerb(),
                vec![Link::Connector(2)],
                vec![Link::Connector(1)],
            ),
            lane(
                vec![[-1.5, -67.0], [-1.5, -107.0]],
                kerb(),
                vec![],
                vec![Link::Connector(2)],
            ),
        ],
        connectors: vec![
            path(0, 0, 1, vec![[-10.0, 1.5], [10.0, 1.5]], Turn::Straight),
            path(
                0,
                0,
                5,
                vec![[-10.0, 1.5], [-4.0, -1.0], [-1.5, -7.0]],
                Turn::Left,
            ),
            path(1, 5, 6, vec![[-1.5, -47.0], [-1.5, -67.0]], Turn::Straight),
        ],
        junctions: vec![
            Junction {
                kind: JunctionKind::Crossing,
                area: vec![[-10.0, -10.0], [10.0, -10.0], [10.0, 10.0], [-10.0, 10.0]],
                connectors: vec![0, 1],
                conflicts: vec![],
            },
            Junction {
                kind: JunctionKind::Crossing,
                area: vec![[-11.5, -67.0], [8.5, -67.0], [8.5, -47.0], [-11.5, -47.0]],
                connectors: vec![2],
                conflicts: vec![],
            },
        ],
        stop_lines: vec![StopLine {
            lane: 0,
            kind: StopKind::GiveWay,
            ends: [[-10.0, 0.0], [-10.0, 3.0]],
        }],
        ..Network::default()
    }
}

/// Rule 14's one walk, read for the junction paths ahead: on both ways from lane 0 (a branch), each path once at its
/// shortest distance, nearest first and then the lower id, out to the horizon and at it; the ring ends the walk, and
/// the path a place is on is listed only where the way comes back to it. The stop line across the end of lane 0 is
/// found by the same walk at the same distance. Cut at seeded places, the network gives the same paths at the same
/// distances (within 1 mm) from the same places, on its lanes and on its paths.
#[test]
fn the_paths_ahead_are_each_listed_once_at_their_shortest_distance_however_the_lanes_are_cut() {
    use crate::transform::{cut_across, seeded_cuts, seeded_points};
    let map = RoadMap::new(ring()).unwrap();
    // Both paths from lane 0 at `d`, and path 2 out of the ring 13 + 40 m further.
    let both = |d: f32| vec![(0, d), (1, d)];
    let all = |d: f32| vec![(0, d), (1, d), (2, d + 53.0)];
    // From 10 m along lane 1, round the ring to the end of lane 0: 40 + 58.5 + 120 + 58.5 + 50 m.
    assert_eq!(map.paths_ahead(Link::Lane(1), 10.0, 1000.0), all(327.0));
    assert_eq!(map.paths_ahead(Link::Lane(1), 10.0, 327.0), both(327.0));
    assert_eq!(map.paths_ahead(Link::Lane(1), 10.0, 326.5), vec![]);
    let at = Location {
        on: Link::Lane(1),
        s: 10.0,
        offset: 0.0,
        direction: [1.0, 0.0],
    };
    assert_eq!(map.stop_lines_ahead(&at, 1000.0), vec![(0, 327.0)]);
    // From 20 m along lane 0: both paths 30 m on, listed once though the ring comes back to them 357 m further.
    assert_eq!(map.paths_ahead(Link::Lane(0), 20.0, 1000.0), all(30.0));
    assert_eq!(map.paths_ahead(Link::Lane(0), 20.0, 60.0), both(30.0));
    // From 5 m along path 0: the paths where the ring comes back to them.
    assert_eq!(map.paths_ahead(Link::Connector(0), 5.0, 1000.0), all(352.0));
    // Out of the ring: path 2, then nothing.
    assert_eq!(map.paths_ahead(Link::Lane(5), 1.0, 1000.0), vec![(2, 39.0)]);
    assert_eq!(map.paths_ahead(Link::Lane(6), 1.0, 1000.0), vec![]);
    for n in 0..8u64 {
        let seed = 0x5EED_2106 + n;
        let network = ring();
        let cut = RoadMap::new(cut_across(&network, &seeded_cuts(&network, seed, 6))).unwrap();
        assert!(
            cut.network().lanes.len() > network.lanes.len(),
            "seed {seed:#x}: nothing was cut"
        );
        let mut matched = 0;
        for p in seeded_points(&network, seed, 200) {
            for (a, b) in [
                (map.locate_lane(p), cut.locate_lane(p)),
                (map.locate_connector(p), cut.locate_connector(p)),
            ] {
                let (a, b) = match (a, b) {
                    (None, None) => continue,
                    (Some(a), Some(b)) => (a, b),
                    (a, b) => panic!("seed {seed:#x}, at {p:?}: {a:?} against {b:?}"),
                };
                matched += 1;
                let (pa, pb) = (
                    map.paths_ahead(a.on, a.s, 1000.0),
                    cut.paths_ahead(b.on, b.s, 1000.0),
                );
                assert!(
                    pa.len() == pb.len()
                        && pa
                            .iter()
                            .zip(&pb)
                            .all(|(x, y)| x.0 == y.0 && (x.1 - y.1).abs() <= 1e-3),
                    "seed {seed:#x}, at {p:?}: {pa:?} against {pb:?}"
                );
            }
        }
        // Not vacuous: some 70 places on a lane or a path for each seed.
        assert!(matched >= 50, "seed {seed:#x}: only {matched} places");
    }
}

/// T-2192: each signal group's plan is found once, when the map is built, and is the one a search of every plan
/// finds: the first listed for the group's junction, whatever order the plans are listed in; a group whose junction
/// has no plan has none, and its light stays red.
#[test]
fn each_groups_plan_is_found_once_and_is_the_first_of_its_junction() {
    let mut network = rich();
    network.plans.reverse();
    let second = network.plans[1].clone();
    network.plans.push(second);
    network.junctions.push(Junction {
        kind: JunctionKind::Crossing,
        area: vec![[200.0, -10.0], [220.0, -10.0], [220.0, 10.0], [200.0, 10.0]],
        connectors: vec![],
        conflicts: vec![],
    });
    network.groups.push(SignalGroup { junction: 2 });
    let searched: Vec<Option<usize>> = network
        .groups
        .iter()
        .map(|group| {
            network
                .plans
                .iter()
                .position(|plan| plan.junction == group.junction)
        })
        .collect();
    let map = RoadMap::new(network).unwrap();
    let found: Vec<Option<usize>> = (0..map.network().groups.len())
        .map(|group| map.plan_of(group as GroupId))
        .collect();
    assert_eq!(found, searched);
    assert_eq!(found, vec![Some(1), Some(0), None]);
}
