//! Tests of the generator on small descriptions written here, and on the district of `data/worlds/district.toml`:
//! lanes and what lies beside them, the paths through a signalled crossing and their controls, the left-turn lane,
//! the conflict table, the plan, stop lines and signs, routes, and that one description always gives one network.

use road_network::{
    AreaKind, Beyond, Control, JunctionKind, Light, Line, Link, RoadMap, SignKind, StopKind, Turn,
};

use crate::generate_from_toml;

const DISTRICT: &str = include_str!("../../../data/worlds/district.toml");

fn street(name: &str, from: [f32; 2], to: [f32; 2], lanes: u32, extra: &str) -> String {
    format!(
        "[[street]]\nname = \"{name}\"\nkind = \"side\"\nfrom = [{}, {}]\nto = [{}, {}]\nlanes = {lanes}\n\
         speed_kmh = 30\n{extra}\n",
        from[0], from[1], to[0], to[1]
    )
}

#[test]
fn a_two_way_street_has_a_lane_each_way_beside_each_other_across_its_centre_line() {
    let text = format!(
        "name = \"t\"\n{}",
        street("A", [0.0, 0.0], [0.0, -100.0], 1, "centre_line = \"solid\"")
    );
    let network = generate_from_toml(&text).unwrap();
    assert_eq!(network.lanes.len(), 2);
    let (north, south) = (&network.lanes[0], &network.lanes[1]);
    // Right-hand traffic: northbound east of the axis.
    assert_eq!(north.centre, vec![[1.625, 0.0], [1.625, -100.0]]);
    assert_eq!(south.centre, vec![[-1.625, -100.0], [-1.625, 0.0]]);
    assert_eq!(
        (north.left.line, north.left.beyond),
        (
            Line::Solid,
            Beyond::Lane {
                lane: 1,
                same_direction: false
            }
        )
    );
    assert_eq!(north.right.beyond, Beyond::Kerb);
}

/// A crossing of a two-lane main street (left-turn lanes before the signals) with a one-lane minor street.
fn crossing() -> String {
    format!(
        "name = \"t\"\n{}{}[[junction]]\nat = [0.0, 0.0]\ncontrol = \"signals\"\nminor = [\"B\"]\n\
         left_turn_lane_m = 30.0\n",
        street("A", [0.0, 100.0], [0.0, -100.0], 2, ""),
        street("B", [-100.0, 0.0], [100.0, 0.0], 1, "")
    )
}

#[test]
fn a_signalled_crossing_gets_its_paths_controls_left_turn_lanes_conflicts_and_plan() {
    let network = generate_from_toml(&crossing()).unwrap();
    assert_eq!(network.junctions.len(), 1);
    let junction = &network.junctions[0];
    assert_eq!(junction.kind, JunctionKind::Crossing);
    // Main approaches: left from the inner lane, straight and right from the outer; minor: all three from one.
    let turns = |turn: Turn| network.connectors.iter().filter(|c| c.turn == turn).count();
    assert_eq!(
        (turns(Turn::Left), turns(Turn::Straight), turns(Turn::Right)),
        (4, 4, 4)
    );
    for connector in &network.connectors {
        let from = &network.lanes[connector.from as usize];
        let inner = !matches!(
            from.left.beyond,
            Beyond::Lane {
                same_direction: true,
                ..
            }
        );
        if from.kind == road_network::RoadKind::Side && network.streets[from.street as usize] == "A"
        {
            continue;
        }
        if network.streets[from.street as usize] == "A" {
            // The inner lane of the main street only turns left.
            assert_eq!(inner, connector.turn == Turn::Left, "{connector:?}");
        }
        assert!(matches!(connector.control, Control::Signal(_)));
    }
    // Six groups: per main approach straight and left, per minor approach one. Four phases: the main straight
    // groups, the main left-turn lanes, then each minor approach on its own, since its one group turns left across
    // the other's straight path: 30 + 13 + 17 + 17 s.
    assert_eq!(network.groups.len(), 6);
    let plan = &network.plans[0];
    assert_eq!(plan.cycle_ticks, 77 * 60);
    // Straight on the main street and straight on the minor street conflict; never two paths from one lane.
    let straight = |street: &str| {
        network
            .connectors
            .iter()
            .position(|c| {
                c.turn == Turn::Straight
                    && network.streets[network.lanes[c.from as usize].street as usize] == street
            })
            .unwrap() as u32
    };
    let (a, b) = (straight("A"), straight("B"));
    assert!(junction.conflicts.contains(&[a.min(b), a.max(b)]));
    for [x, y] in &junction.conflicts {
        assert_ne!(
            network.connectors[*x as usize].from,
            network.connectors[*y as usize].from
        );
    }
    // A stop line for each arriving lane, under its group; the main street's groups green first.
    assert_eq!(network.stop_lines.len(), 6);
    let main_group = match network.connectors[a as usize].control {
        Control::Signal(group) => group,
        _ => unreachable!(),
    };
    assert_eq!(plan.light(main_group, 0, true), Light::Green);
    assert!(
        network
            .stop_lines
            .iter()
            .all(|line| matches!(line.kind, StopKind::Signal(_)))
    );
    // A solid line beside the left-turn lane for its last 30 m, broken before.
    let solid = network
        .lanes
        .iter()
        .filter(|lane| lane.right.line == Line::Solid || lane.left.line == Line::Solid)
        .filter(|lane| network.streets[lane.street as usize] == "A")
        .count();
    assert_eq!(
        solid, 4,
        "both lanes of each approach's last stretch (the centre line is broken here)"
    );
}

#[test]
fn a_t_junction_with_a_stop_sign_controls_the_minor_arm_and_gives_the_major_one_priority() {
    let text = format!(
        "name = \"t\"\n{}{}[[junction]]\nat = [0.0, 0.0]\ncontrol = \"stop\"\nminor = [\"B\"]\n",
        street("A", [0.0, 100.0], [0.0, -100.0], 1, ""),
        street("B", [0.0, 0.0], [100.0, 0.0], 1, "")
    );
    let network = generate_from_toml(&text).unwrap();
    let minor = |c: &road_network::Connector| {
        network.streets[network.lanes[c.from as usize].street as usize] == "B"
    };
    for connector in &network.connectors {
        let expected = if minor(connector) {
            Control::Stop
        } else {
            Control::Priority
        };
        assert_eq!(connector.control, expected, "{connector:?}");
    }
    assert_eq!(network.stop_lines.len(), 1);
    assert_eq!(network.stop_lines[0].kind, StopKind::Stop);
    let kinds: Vec<SignKind> = network.signs.iter().map(|s| s.kind).collect();
    assert_eq!(kinds.iter().filter(|k| **k == SignKind::Stop).count(), 1);
    assert_eq!(
        kinds
            .iter()
            .filter(|k| **k == SignKind::PriorityRoad)
            .count(),
        2
    );
}

#[test]
fn the_district_holds_every_kind_of_junction_and_a_route_that_can_be_followed() {
    let network = generate_from_toml(DISTRICT).unwrap();
    let map = RoadMap::new(network.clone()).unwrap();
    let controls: Vec<Control> = network.connectors.iter().map(|c| c.control).collect();
    assert!(controls.iter().any(|c| matches!(c, Control::Signal(_))));
    for wanted in [
        Control::Stop,
        Control::GiveWay,
        Control::Priority,
        Control::Uncontrolled,
    ] {
        assert!(
            controls.contains(&wanted),
            "no path controlled by {wanted:?}"
        );
    }
    assert_eq!(network.plans.len(), 1);
    assert_eq!(network.crossings.len(), 2);
    assert!(!network.bays.is_empty());
    assert!(network.lanes.iter().any(|lane| lane.no_entry));
    let kinds: Vec<SignKind> = network.signs.iter().map(|s| s.kind).collect();
    for wanted in [
        SignKind::Stop,
        SignKind::GiveWay,
        SignKind::PriorityRoad,
        SignKind::SpeedLimit(50),
        SignKind::SpeedLimit(30),
        SignKind::NoEntry,
        SignKind::OneWay,
        SignKind::PedestrianCrossing,
    ] {
        assert!(kinds.contains(&wanted), "no {wanted:?} sign");
    }
    let count = |kind: AreaKind| network.areas.iter().filter(|a| a.kind == kind).count();
    assert_eq!(count(AreaKind::TrainingGround), 1);
    assert!(count(AreaKind::Block) >= 5 && count(AreaKind::Pavement) > 20);
    // The route: a chain of lanes and paths, each path leaving from the lane listed before it.
    let route = &network.routes[0];
    for pair in route.path.windows(2) {
        if let (Link::Lane(lane), Link::Connector(c)) = (pair[0], pair[1]) {
            assert_eq!(network.connectors[c as usize].from, lane);
        }
    }
    let turns: Vec<Turn> = route
        .path
        .iter()
        .filter_map(|link| match link {
            Link::Connector(c) => Some(network.connectors[*c as usize].turn),
            Link::Lane(_) => None,
        })
        .collect();
    assert_eq!(turns.len(), 10);
    assert_eq!(
        (turns[1], turns[2], turns[9]),
        (Turn::Left, Turn::Right, Turn::Left)
    );
    // A point on the main road, west of its axis at 300 m north of the training ground: a southbound lane.
    let location = map.locate_lane([-1.6, -300.0]).unwrap();
    let Link::Lane(lane) = location.on else {
        unreachable!()
    };
    assert_eq!(
        network.streets[network.lanes[lane as usize].street as usize],
        "Main road"
    );
    assert!(location.direction[1] > 0.99);
    // The training ground is carriageway; a block is not.
    assert!(map.on_carriageway([0.0, 0.0]));
    assert!(!map.on_carriageway([-75.0, -300.0]));
}

#[test]
fn one_description_always_gives_one_network() {
    let a = road_network::pack::pack(&generate_from_toml(DISTRICT).unwrap());
    let b = road_network::pack::pack(&generate_from_toml(DISTRICT).unwrap());
    assert_eq!(a, b);
}

/// Review of slice 3, round 1, F1: two junction paths that cross or merge are never green at the same tick.
#[test]
fn conflicting_paths_are_never_green_together() {
    let network = generate_from_toml(DISTRICT).unwrap();
    assert!(!network.plans.is_empty());
    for plan in &network.plans {
        let junction = &network.junctions[plan.junction as usize];
        for [a, b] in &junction.conflicts {
            let control = |c: u32| network.connectors[c as usize].control;
            let (Control::Signal(ga), Control::Signal(gb)) = (control(*a), control(*b)) else {
                continue;
            };
            for tick in 0..u64::from(plan.cycle_ticks) {
                let green = |group| plan.light(group, tick, true) == Light::Green;
                assert!(
                    !(green(ga) && green(gb)),
                    "paths {a} and {b} (groups {ga} and {gb}) are both green at tick {tick}"
                );
            }
        }
    }
}

/// Review of slice 3, round 1, F7: where a junction has no arm, the carriageway ends at the street's kerb, where
/// the pavement drawn there begins. North of the T where the main road meets North street lies pavement.
#[test]
fn a_junction_side_without_an_arm_ends_at_the_kerb_where_its_pavement_begins() {
    let network = generate_from_toml(DISTRICT).unwrap();
    let map = RoadMap::new(network.clone()).unwrap();
    let inside = |polygon: &[[f32; 2]], p: [f32; 2]| {
        let mut inside = false;
        let mut j = polygon.len() - 1;
        for i in 0..polygon.len() {
            let (a, b) = (polygon[i], polygon[j]);
            if (a[1] > p[1]) != (b[1] > p[1])
                && p[0] < a[0] + (p[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1])
            {
                inside = !inside;
            }
            j = i;
        }
        inside
    };
    let paved = |p: [f32; 2]| {
        network
            .areas
            .iter()
            .any(|area| area.kind == AreaKind::Pavement && inside(&area.polygon, p))
    };
    assert!(paved([0.0, -605.0]));
    assert!(!map.on_carriageway([0.0, -605.0]));
    // Nowhere is both: points on a 0.5 m grid over the district, off every edge (the district's edges lie on
    // multiples of 1/8 m).
    for i in 0..=640 {
        for k in 0..=920 {
            let p = [-160.13 + i as f32 * 0.5, -610.13 + k as f32 * 0.5];
            assert!(
                !(paved(p) && map.on_carriageway(p)),
                "{p:?} is pavement and carriageway"
            );
        }
    }
    // T-2237: the same where streets of two widths meet. At the T where the avenue (two lanes each way of 3.75 m) goes
    // on north as the alley (one of 2.5 m), the side with no arm ends at the kerb of the wider street running past,
    // 7.5 m west of the axis, and the pavement begins there.
    let network = generate_from_toml(&narrow_and_wide()).unwrap();
    let map = RoadMap::new(network.clone()).unwrap();
    let paved = |p: [f32; 2]| {
        network
            .areas
            .iter()
            .any(|area| area.kind == AreaKind::Pavement && inside(&area.polygon, p))
    };
    assert!(map.on_carriageway([-7.4, -100.0]) && !map.on_carriageway([-7.6, -100.0]));
    for i in 0..=640 {
        for k in 0..=740 {
            let p = [-160.13 + i as f32 * 0.5, -210.13 + k as f32 * 0.5];
            assert!(
                !(paved(p) && map.on_carriageway(p)),
                "streets of two widths: {p:?} is pavement and carriageway"
            );
        }
    }
    assert!(paved([-9.0, -100.0]));
}

/// Review of slice 3, round 1, F11: what lies beside a lane is beside it along its whole length, and says so back
/// (a neighbour's side toward the lane names the lane).
#[test]
fn every_lane_neighbour_runs_its_whole_length_and_names_it_back() {
    let network = generate_from_toml(DISTRICT).unwrap();
    let map = RoadMap::new(network.clone()).unwrap();
    for (id, lane) in network.lanes.iter().enumerate() {
        let id = id as u32;
        for (side, left) in [(lane.left, true), (lane.right, false)] {
            let Beyond::Lane {
                lane: other,
                same_direction,
            } = side.beyond
            else {
                continue;
            };
            let neighbour = &network.lanes[other as usize];
            // Going the same way, my left is its right; the opposite way, the same sides face each other.
            let back = if same_direction == left {
                neighbour.right
            } else {
                neighbour.left
            };
            assert_eq!(
                back.beyond,
                Beyond::Lane {
                    lane: id,
                    same_direction
                },
                "lane {id}'s neighbour {other} does not name it back"
            );
            let (_, d) = map.point_at(Link::Lane(id), 0.0);
            let across = if left { [d[1], -d[0]] } else { [-d[1], d[0]] };
            let width = (lane.width + neighbour.width) / 2.0;
            let length = map.length(Link::Lane(id));
            // Half a metre in from each end of the lane, moved across into the neighbour.
            for s in [0.5, length - 0.5] {
                let (at, _) = map.point_at(Link::Lane(id), s);
                let p = [at[0] + across[0] * width, at[1] + across[1] * width];
                assert!(
                    map.locate_on(Link::Lane(other), p).is_some(),
                    "lane {id}'s neighbour {other} is not beside it at {p:?}"
                );
            }
        }
    }
}

/// Review of slice 3, round 2, F5: a bend keeps every lane: with two lanes each way, four paths follow the road,
/// lane by lane, and every arriving lane goes on.
#[test]
fn a_bend_keeps_every_lane() {
    let text = format!(
        "name = \"t\"\n{}{}",
        street("A", [0.0, 100.0], [0.0, 0.0], 2, ""),
        street("B", [0.0, 0.0], [100.0, 0.0], 2, "")
    );
    let network = generate_from_toml(&text).unwrap();
    assert_eq!(network.junctions.len(), 1);
    assert_eq!(network.junctions[0].kind, JunctionKind::Bend);
    assert_eq!(network.connectors.len(), 4);
    assert!(network.connectors.iter().all(|c| c.turn == Turn::Straight));
    for (id, lane) in network.lanes.iter().enumerate() {
        let arriving = network.connectors.iter().any(|c| c.to == id as u32)
            || network.connectors.iter().any(|c| c.from == id as u32)
            || lane.next.is_empty() && lane.previous.is_empty();
        assert!(arriving, "lane {id} is cut off at the bend");
    }
    // Lane by lane: inner to inner, outer to outer.
    for c in &network.connectors {
        let side = |lane: u32| {
            matches!(
                network.lanes[lane as usize].left.beyond,
                Beyond::Lane {
                    same_direction: true,
                    ..
                }
            )
        };
        assert_eq!(side(c.from), side(c.to), "{c:?}");
    }
}

/// Review of slice 3, round 2, F4: a route moves into the lane beside only across a line that may be crossed there.
#[test]
fn a_route_changes_lane_only_across_a_line_it_may_cross() {
    let network = generate_from_toml(DISTRICT).unwrap();
    for route in &network.routes {
        for pair in route.path.windows(2) {
            let (Link::Lane(a), Link::Lane(b)) = (pair[0], pair[1]) else {
                continue;
            };
            let lane = &network.lanes[a as usize];
            for side in [lane.left, lane.right] {
                if side.beyond
                    == (Beyond::Lane {
                        lane: b,
                        same_direction: true,
                    })
                {
                    assert_ne!(
                        side.line,
                        Line::Solid,
                        "route {} moves from lane {a} into {b} across a solid line",
                        route.name
                    );
                }
            }
        }
    }
}

/// Review of slice 3, round 3, F5: a route whose turn needs a lane change no stretch before it allows (it starts
/// beside the left-turn lane, across its solid line) is refused, not made across the line.
#[test]
fn a_route_that_could_only_change_lane_across_a_solid_line_is_refused() {
    let text = DISTRICT.split("[[route]]").next().unwrap().to_string()
        + "[[route]]\nname = \"short\"\nstreet = \"Main road\"\nstart_m = 220.0\nforward = true\n\
           turns = [\"left\"]\nend_m = 25.0\n";
    let error = generate_from_toml(&text).unwrap_err();
    assert!(
        error.contains("short") && error.contains("solid"),
        "{error}"
    );
}

/// Review of slice 3, round 4, F5: a route's move into the lane beside comes after its start. Starting 0.05 m before
/// the solid line beside the left-turn lane, with a left turn, leaves no room to move over: the route is refused.
#[test]
fn a_route_must_move_over_after_its_start() {
    let text = DISTRICT.split("[[route]]").next().unwrap().to_string()
        + "[[route]]\nname = \"late\"\nstreet = \"Main road\"\nstart_m = 201.7\nforward = true\n\
           turns = [\"left\"]\nend_m = 25.0\n";
    let error = generate_from_toml(&text).unwrap_err();
    assert!(error.contains("late"), "{error}");
}

/// Review of slice 3, round 5, F5: parking ranges listed far one first give no pavement over the bays of the other.
#[test]
fn parking_ranges_in_either_order_leave_their_bays_clear_of_pavement() {
    let text = DISTRICT.replace(
        "[[parking]]\nstreet = \"South street\"\nside = \"left\"\nfrom_m = 20.0\nto_m = 110.0\n",
        "[[parking]]\nstreet = \"South street\"\nside = \"left\"\nfrom_m = 80.0\nto_m = 110.0\n\n\
         [[parking]]\nstreet = \"South street\"\nside = \"left\"\nfrom_m = 20.0\nto_m = 50.0\n",
    );
    assert_ne!(text, DISTRICT);
    let network = generate_from_toml(&text).unwrap();
    let map = RoadMap::new(network.clone()).unwrap();
    let inside = |polygon: &[[f32; 2]], p: [f32; 2]| {
        let mut inside = false;
        let mut j = polygon.len() - 1;
        for i in 0..polygon.len() {
            let (a, b) = (polygon[i], polygon[j]);
            if (a[1] > p[1]) != (b[1] > p[1])
                && p[0] < a[0] + (p[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1])
            {
                inside = !inside;
            }
            j = i;
        }
        inside
    };
    for p in [[-120.0, -204.5], [-60.0, -204.5]] {
        let paved = network
            .areas
            .iter()
            .any(|area| area.kind == AreaKind::Pavement && inside(&area.polygon, p));
        assert!(
            !(paved && map.on_carriageway(p)),
            "{p:?} is pavement and carriageway"
        );
    }
}

/// T-2328: the quiet route's 600 cuts used to make lane 203 name 255, which named 202 back.
/// On this straight district every cut is square, so the two ends across a marking agree exactly along the street.
#[test]
fn neighbouring_pieces_share_the_districts_cuts() {
    use road_network::pack::{pack, unpack};
    use road_network::transform::{MIN_PIECE_M, cut_across, densify, seeded_cuts};

    let district = generate_from_toml(DISTRICT).unwrap();
    let fine = densify(&district, 1.0);
    // seeded_cuts sets the low bit.
    for seed in (0x5EED_2280..0x5EED_2298).step_by(2) {
        for count in [600, 60, 240] {
            let cuts = seeded_cuts(&district, seed, count);
            for (order, network) in [
                ("cut first", densify(&cut_across(&district, &cuts), 1.0)),
                ("densify first", cut_across(&fine, &cuts)),
            ] {
                let case = format!("seed {seed:#x}, {count} cuts, {order}");
                network.check().unwrap_or_else(|e| panic!("{case}: {e}"));
                assert!(network.lanes.len() > district.lanes.len() + count, "{case}");
                let bytes = pack(&network);
                let map = RoadMap::new(network).expect(&case);
                let read = unpack(&bytes).expect(&case);
                assert_eq!(map.network(), read.network(), "{case}");
                for (id, lane) in map.network().lanes.iter().enumerate() {
                    let length = map.length(Link::Lane(id as u32));
                    assert!(length >= MIN_PIECE_M, "{case}, lane {id}: {length} m");
                    let a = lane.centre[0];
                    let b = *lane.centre.last().unwrap();
                    let axis = usize::from(a[0] == b[0]);
                    for side in [lane.left, lane.right] {
                        if let Beyond::Lane {
                            lane: other,
                            same_direction,
                        } = side.beyond
                        {
                            let line = &map.network().lanes[other as usize].centre;
                            let mut ends = [line[0][axis], line.last().unwrap()[axis]];
                            if !same_direction {
                                ends.reverse();
                            }
                            assert_eq!([a[axis], b[axis]], ends, "{case}, lanes {id} and {other}");
                        }
                    }
                }
            }
        }
    }
}

/// Rule 1 of the review of slice 3, round 5: the network's answers do not depend on how its lines are cut. The
/// district, two small networks and the narrow and wide streets of T-2237, as generated, and lanes joined round plain
/// bends; with a point every metre along every line; cut across the road at
/// seeded places (pieces down to a metre); and both. At seeded points near lane ends, junction mouths and kerbs and
/// anywhere: the same place on a lane and the same offset (within 1 mm), the same answer on the carriageway, the same
/// limit, kind and line beside, and the same stop lines ahead (within 1 mm).
#[test]
fn the_networks_answers_do_not_depend_on_how_its_lines_are_cut() {
    use road_network::transform::{cut_across, densify, seeded_cuts, seeded_points};
    let networks = [
        DISTRICT.to_string(),
        crossing(),
        format!(
            "name = \"t\"\n{}{}[[junction]]\nat = [0.0, 0.0]\ncontrol = \"stop\"\nminor = [\"B\"]\n",
            street("A", [0.0, 100.0], [0.0, -100.0], 2, ""),
            street("B", [-100.0, 0.0], [0.0, 0.0], 1, "")
        ),
    ];
    let mut built: Vec<road_network::Network> = networks
        .iter()
        .map(|text| generate_from_toml(text).unwrap())
        .collect();
    built.push(joined_lanes());
    // T-2237: streets of two widths, last, so that the networks before keep their seeds.
    built.push(generate_from_toml(&narrow_and_wide()).unwrap());
    for (n, network) in built.into_iter().enumerate() {
        let seed = 0x5EED_0500 + n as u64;
        let base = RoadMap::new(network.clone()).unwrap();
        let cuts = seeded_cuts(&network, seed, 24);
        let points = seeded_points(&network, seed, 1500);
        let variants = [
            ("a point every metre", densify(&network, 1.0)),
            ("cut across the road", cut_across(&network, &cuts)),
            ("both", densify(&cut_across(&network, &cuts), 1.0)),
        ];
        for (name, changed) in variants {
            let lanes_before = network.lanes.len();
            let other = RoadMap::new(changed).unwrap_or_else(|e| {
                panic!("seed {seed:#x}, {name}: the changed network is refused: {e}")
            });
            if name != "a point every metre" {
                assert!(
                    other.network().lanes.len() > lanes_before,
                    "seed {seed:#x}: nothing was cut"
                );
            }
            let matched = same_answers(seed, name, &base, &other, &points);
            // Not vacuous: the four joined lanes, the smallest network, have some 60 points near their ends and kerbs.
            assert!(
                matched >= 50,
                "seed {seed:#x}: only {matched} of {} points on a lane",
                points.len()
            );
        }
    }
}

/// The answers of two maps of one network, compared at `points` (see the test above); how many points are on a lane.
fn same_answers(
    seed: u64,
    name: &str,
    base: &RoadMap,
    other: &RoadMap,
    points: &[[f32; 2]],
) -> usize {
    let mut matched = 0;
    let close = |a: f32, b: f32| (a - b).abs() <= 1e-3;
    let lane = |map: &RoadMap, link: Link| match link {
        Link::Lane(id) => map.network().lanes[id as usize].clone(),
        Link::Connector(_) => unreachable!(),
    };
    for &p in points {
        let context = || format!("seed {seed:#x}, {name}, at {p:?}");
        assert_eq!(
            base.on_carriageway(p),
            other.on_carriageway(p),
            "{}",
            context()
        );
        let (a, b) = match (base.locate_lane(p), other.locate_lane(p)) {
            (None, None) => continue,
            (Some(a), Some(b)) => (a, b),
            (a, b) => panic!("{}: {a:?} against {b:?}", context()),
        };
        matched += 1;
        let (pa, pb) = (base.point_at(a.on, a.s).0, other.point_at(b.on, b.s).0);
        assert!(
            close(pa[0], pb[0]) && close(pa[1], pb[1]) && close(a.offset, b.offset),
            "{}: {a:?} at {pa:?} against {b:?} at {pb:?}",
            context()
        );
        assert!(
            close(a.direction[0], b.direction[0]) && close(a.direction[1], b.direction[1]),
            "{}: the direction {:?} against {:?}",
            context(),
            a.direction,
            b.direction
        );
        let (la, lb) = (lane(base, a.on), lane(other, b.on));
        assert_eq!(
            (la.speed_limit_kmh, la.kind, la.street),
            (lb.speed_limit_kmh, lb.kind, lb.street),
            "{}",
            context()
        );
        let beside = |lane: &road_network::Lane, offset: f32| {
            if offset < 0.0 {
                lane.left.line
            } else {
                lane.right.line
            }
        };
        assert_eq!(
            beside(&la, a.offset),
            beside(&lb, b.offset),
            "{}",
            context()
        );
        // The stop lines ahead, out to 150 m; those near the horizon may fall either side of it by a rounding.
        let ahead = |map: &RoadMap, at| {
            let mut lines = map.stop_lines_ahead(at, 150.0);
            lines.sort_by_key(|&(line, _)| line);
            lines
        };
        let (ka, kb) = (ahead(base, &a), ahead(other, &b));
        for (mine, theirs) in [(&ka, &kb), (&kb, &ka)] {
            for &(line, distance) in mine.iter().filter(|(_, d)| *d < 149.0) {
                assert!(
                    theirs.iter().any(|&(l, d)| l == line && close(d, distance)),
                    "{}: stop lines ahead {ka:?} against {kb:?}",
                    context()
                );
            }
        }
    }
    matched
}

/// Rule 4 of the review of slice 3, round 5: the network does not depend on the order the description lists things
/// in. The district's streets, junctions, crossings, parking, areas and routes (one route given twice more under
/// other names), and each junction's minor streets, shuffled by a seeded generator: the same pack, byte for byte, and
/// so the same fingerprint. Where the order would decide which of two was meant, the description is refused.
#[test]
fn the_network_does_not_depend_on_the_order_of_its_description() {
    use crate::{Description, generate};
    let seed = 0x5EED_0504u64;
    let mut description: Description = toml::from_str(DISTRICT).unwrap();
    for name in ["second", "third"] {
        let mut route = description.route[0].clone();
        route.name = name.to_string();
        description.route.push(route);
    }
    let expected = road_network::pack::pack(&generate(&description).unwrap());
    let mut state = seed;
    let mut next = move |n: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % n.max(1) as u64) as usize
    };
    fn shuffle<T>(list: &mut [T], next: &mut impl FnMut(usize) -> usize) {
        for i in (1..list.len()).rev() {
            list.swap(i, next(i + 1));
        }
    }
    for round in 0..12 {
        let mut d = description.clone();
        shuffle(&mut d.street, &mut next);
        shuffle(&mut d.junction, &mut next);
        for junction in &mut d.junction {
            shuffle(&mut junction.minor, &mut next);
        }
        shuffle(&mut d.crossing, &mut next);
        shuffle(&mut d.parking, &mut next);
        shuffle(&mut d.area, &mut next);
        shuffle(&mut d.route, &mut next);
        let packed = road_network::pack::pack(&generate(&d).unwrap());
        assert!(
            packed == expected,
            "seed {seed:#x}, round {round}: another network"
        );
    }
    // Two of one name, or two at one place: refused.
    let mut twice = description.clone();
    twice.street.push(description.street[1].clone());
    assert!(generate(&twice).unwrap_err().contains("two streets"));
    let mut twice = description.clone();
    twice.junction.push(description.junction[0].clone());
    assert!(generate(&twice).unwrap_err().contains("two junctions"));
    let mut twice = description.clone();
    twice.route.push(description.route[0].clone());
    assert!(generate(&twice).unwrap_err().contains("two routes"));
    let mut twice = description.clone();
    twice.crossing.push(description.crossing[0].clone());
    assert!(generate(&twice).unwrap_err().contains("two crossings"));
}

/// Review of slice 3, round 6, F1: a stop line obeys the signal of its lane's own paths. The outer northbound line at
/// the lights given the group of the left-turn lane beside it, at the same junction, is refused.
#[test]
fn a_stop_line_under_another_movements_signal_is_refused() {
    let mut network = generate_from_toml(DISTRICT).unwrap();
    let (outer, inner) = {
        let find = |x: f32| {
            network
                .stop_lines
                .iter()
                .position(|line| {
                    let end = *network.lanes[line.lane as usize].centre.last().unwrap();
                    (end[0] - x).abs() < 0.01 && (end[1] + 391.75).abs() < 0.01
                })
                .unwrap()
        };
        (find(4.875), find(1.625))
    };
    assert_ne!(
        network.stop_lines[outer].kind,
        network.stop_lines[inner].kind
    );
    network.stop_lines[outer].kind = network.stop_lines[inner].kind;
    assert!(RoadMap::new(network).is_err());
}

/// Lanes joined end to end with no junction between, round plain bends and with their limits changing (review of
/// slice 3, round 6, F3): north at 30 km/h, a right-angled bend into east at 50, straight on at 40, then a bend of 45
/// degrees into a lane of two segments at 20.
fn joined_lanes() -> road_network::Network {
    use road_network::{Lane, Network, RoadKind, Side};
    let kerb = Side {
        line: Line::None,
        beyond: Beyond::Kerb,
    };
    let centres: [(Vec<[f32; 2]>, f32); 4] = [
        (vec![[0.0, 60.0], [0.0, 0.0]], 30.0),
        (vec![[0.0, 0.0], [40.0, 0.0]], 50.0),
        (vec![[40.0, 0.0], [80.0, 0.0]], 40.0),
        (vec![[80.0, 0.0], [95.0, -15.0], [100.0, -40.0]], 20.0),
    ];
    let count = centres.len() as u32;
    let lanes = centres
        .into_iter()
        .enumerate()
        .map(|(i, (centre, limit))| {
            let i = i as u32;
            Lane {
                centre,
                width: 3.25,
                kind: RoadKind::Side,
                speed_limit_kmh: Some(limit),
                street: 0,
                left: kerb,
                right: kerb,
                next: if i + 1 < count {
                    vec![Link::Lane(i + 1)]
                } else {
                    vec![]
                },
                previous: if i > 0 {
                    vec![Link::Lane(i - 1)]
                } else {
                    vec![]
                },
                no_entry: false,
            }
        })
        .collect();
    Network {
        name: "joined".to_string(),
        streets: vec!["Bends".to_string()],
        lanes,
        ..Network::default()
    }
}

/// Rule 3 of the review of slice 3, round 5, walked as a class (round 6, F1 and F2): seeded corruptions of the
/// district's references, each to another value in range and with every reference that names it back repaired, so
/// that only what the references mean is wrong. A junction path sent to or from another lane, a lane joined to another
/// lane, a stop line given another group or put on another lane, a path given another group: every one is refused.
#[test]
fn every_reference_bent_with_its_reciprocals_repaired_is_refused() {
    use road_network::Control;
    let seed = 0x5EED_0600u64;
    let network = generate_from_toml(DISTRICT).unwrap();
    let mut state = seed;
    let mut next = move |n: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % n.max(1) as u64) as usize
    };
    let lanes = network.lanes.len();
    let groups = network.groups.len();
    let signal_lines: Vec<usize> = (0..network.stop_lines.len())
        .filter(|&i| matches!(network.stop_lines[i].kind, StopKind::Signal(_)))
        .collect();
    let signal_paths: Vec<usize> = (0..network.connectors.len())
        .filter(|&i| matches!(network.connectors[i].control, Control::Signal(_)))
        .collect();
    let joined: Vec<(usize, u32)> = (0..lanes)
        .flat_map(|a| {
            network.lanes[a]
                .next
                .iter()
                .filter_map(move |link| match link {
                    Link::Lane(b) => Some((a, *b)),
                    Link::Connector(_) => None,
                })
        })
        .collect();
    let mut counts = [0usize; 6];
    for case in 0..300 {
        let mut n = network.clone();
        let kind = case % 6;
        let what = match kind {
            0 => {
                let c = next(n.connectors.len());
                let old = n.connectors[c].to;
                let new = (old as usize + 1 + next(lanes - 1)) % lanes;
                n.connectors[c].to = new as u32;
                n.lanes[old as usize]
                    .previous
                    .retain(|l| *l != Link::Connector(c as u32));
                n.lanes[new].previous.push(Link::Connector(c as u32));
                format!("junction path {c} sent to lane {new}")
            }
            1 => {
                let c = next(n.connectors.len());
                let old = n.connectors[c].from;
                let new = (old as usize + 1 + next(lanes - 1)) % lanes;
                n.connectors[c].from = new as u32;
                n.lanes[old as usize]
                    .next
                    .retain(|l| *l != Link::Connector(c as u32));
                n.lanes[new].next.push(Link::Connector(c as u32));
                format!("junction path {c} from lane {new}")
            }
            2 => {
                let (a, old) = joined[next(joined.len())];
                let new = (old as usize + 1 + next(lanes - 1)) % lanes;
                for link in n.lanes[a].next.iter_mut() {
                    if *link == Link::Lane(old) {
                        *link = Link::Lane(new as u32);
                    }
                }
                n.lanes[old as usize]
                    .previous
                    .retain(|l| *l != Link::Lane(a as u32));
                n.lanes[new].previous.push(Link::Lane(a as u32));
                format!("lane {a} joined to lane {new}")
            }
            3 => {
                let line = signal_lines[next(signal_lines.len())];
                let StopKind::Signal(old) = n.stop_lines[line].kind else {
                    unreachable!()
                };
                let new = (old as usize + 1 + next(groups - 1)) % groups;
                n.stop_lines[line].kind = StopKind::Signal(new as u32);
                format!("stop line {line} given group {new}")
            }
            4 => {
                let line = next(n.stop_lines.len());
                let old = n.stop_lines[line].lane as usize;
                let new = (old + 1 + next(lanes - 1)) % lanes;
                n.stop_lines[line].lane = new as u32;
                format!("stop line {line} put on lane {new}")
            }
            _ => {
                let c = signal_paths[next(signal_paths.len())];
                let Control::Signal(old) = n.connectors[c].control else {
                    unreachable!()
                };
                let new = (old as usize + 1 + next(groups - 1)) % groups;
                n.connectors[c].control = Control::Signal(new as u32);
                format!("junction path {c} given group {new}")
            }
        };
        assert!(
            RoadMap::new(n).is_err(),
            "seed {seed:#x}, case {case}: {what} was accepted"
        );
        counts[kind] += 1;
    }
    assert!(
        counts.iter().all(|&c| c >= 40),
        "seed {seed:#x}: {counts:?}"
    );
}

/// T-2237: a network of narrow and wide streets, of 2.5 m and 3.75 m lanes. The district's lanes are 3.75 m wide, and
/// the wide streets name no width of their own: the avenue, two lanes each way, with signals and left-turn lanes where it
/// crosses the narrow street; the back street, joined to narrow streets round two bends; and a stub that ends at the
/// narrow street. The narrow streets name 2.5 m: the narrow street, a stub that ends at the avenue, the side road, and
/// the alley, as which the avenue goes on north, in line, at the side road's T. A zebra and parking on each width, and
/// a route round the block.
fn narrow_and_wide() -> String {
    let narrow = "lane_width_m = 2.5";
    format!(
        "name = \"narrow and wide\"\nlane_width_m = 3.75\n{}{}{}{}{}{}{}\
         [[junction]]\nat = [0.0, 0.0]\ncontrol = \"signals\"\nminor = [\"Narrow street\"]\nleft_turn_lane_m = 30.0\n\
         [[junction]]\nat = [0.0, 80.0]\ncontrol = \"give_way\"\nminor = [\"Narrow stub\"]\n\
         [[junction]]\nat = [0.0, -100.0]\ncontrol = \"give_way\"\nminor = [\"Side road\"]\n\
         [[junction]]\nat = [-100.0, 0.0]\ncontrol = \"stop\"\nminor = [\"Wide stub\"]\n\
         [[crossing]]\nat = [75.0, 0.0]\n\
         [[crossing]]\nat = [0.0, 50.0]\n\
         [[parking]]\nstreet = \"Narrow street\"\nside = \"right\"\nfrom_m = 170.0\nto_m = 206.0\n\
         [[parking]]\nstreet = \"Avenue\"\nside = \"right\"\nfrom_m = 10.0\nto_m = 46.0\n\
         [[route]]\nname = \"round\"\nstreet = \"Avenue\"\nstart_m = 20.0\nforward = true\n\
         turns = [\"straight\", \"right\", \"straight\", \"straight\", \"right\"]\nend_m = 30.0\n",
        street("Avenue", [0.0, 150.0], [0.0, -100.0], 2, ""),
        street("Alley", [0.0, -100.0], [0.0, -200.0], 1, narrow),
        street("Back street", [150.0, 0.0], [150.0, -100.0], 1, ""),
        street("Narrow street", [-150.0, 0.0], [150.0, 0.0], 1, narrow),
        street("Narrow stub", [-80.0, 80.0], [0.0, 80.0], 1, narrow),
        street("Side road", [0.0, -100.0], [150.0, -100.0], 1, narrow),
        street("Wide stub", [-100.0, 0.0], [-100.0, 80.0], 1, ""),
    )
}

/// T-2237: each lane is as wide as its street names, or as the district's lanes where the street names nothing, and
/// lies that wide from the street's axis: its centre a half, one and a half, and so on, widths out. The network of
/// narrow and wide streets, which the network's check took (`generate` runs it).
#[test]
fn every_lane_is_as_wide_as_its_street_names_or_else_as_the_districts_lanes() {
    let text = narrow_and_wide();
    let description: crate::Description = toml::from_str(&text).unwrap();
    let network = generate_from_toml(&text).unwrap();
    assert_eq!(network.streets.len(), 7);
    assert!(network.routes.len() == 1 && network.bays.len() == 12 && network.crossings.len() == 2);
    let narrow = ["Alley", "Narrow street", "Narrow stub", "Side road"];
    for (s, name) in network.streets.iter().enumerate() {
        let width = if narrow.contains(&name.as_str()) {
            2.5
        } else {
            3.75
        };
        let street = description
            .street
            .iter()
            .find(|st| &st.name == name)
            .unwrap();
        let across = if street.from[0] == street.to[0] { 0 } else { 1 };
        let lanes: Vec<_> = network
            .lanes
            .iter()
            .filter(|lane| lane.street == s as u32)
            .collect();
        assert!(!lanes.is_empty(), "{name} has no lanes");
        for lane in lanes {
            assert_eq!(lane.width, width, "a lane of {name}");
            for p in &lane.centre {
                let out = (p[across] - street.from[across]).abs() / width - 0.5;
                assert!(
                    (out - out.round()).abs() < 1e-4 && out.round() < street.lanes as f32,
                    "a lane of {name} is {out} widths and a half from its axis at {p:?}"
                );
            }
        }
    }
}

/// T-2237: where streets of two widths meet, each keeps its own. A junction path takes the narrower of the two lanes it
/// joins; a stop line spans its own lane; a signal head stands half its own lane's width and 0.8 m beyond the end of its
/// lane at the kerb, or 0.4 m on the left of a left-turn lane; a sign at a junction or of a limit 1.2 m beyond its own
/// lane's kerb; a zebra and the bays span or follow their own street. Where the avenue goes on in line as the alley,
/// the straight paths run aslant from lane to lane, and the T's side with no arm reaches the avenue's kerb, the wider of
/// the two streets running past it.
#[test]
fn where_streets_of_two_widths_meet_each_keeps_its_width_and_a_path_takes_the_narrower() {
    let network = generate_from_toml(&narrow_and_wide()).unwrap();
    let close = |a: f32, b: f32| (a - b).abs() < 1e-4;
    let length = |a: [f32; 2], b: [f32; 2]| ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
    let street = |lane: u32| network.streets[network.lanes[lane as usize].street as usize].as_str();
    let mut joining_two_widths = 0;
    for c in &network.connectors {
        let (from, to) = (
            network.lanes[c.from as usize].width,
            network.lanes[c.to as usize].width,
        );
        assert_eq!(c.width, from.min(to), "{c:?}");
        joining_two_widths += usize::from(from != to);
    }
    assert!(
        joining_two_widths >= 8,
        "only {joining_two_widths} paths join two widths"
    );
    let mut widths: Vec<f32> = Vec::new();
    for line in &network.stop_lines {
        let width = network.lanes[line.lane as usize].width;
        assert!(close(length(line.ends[0], line.ends[1]), width), "{line:?}");
        widths.push(width);
    }
    assert!(
        widths.contains(&2.5) && widths.contains(&3.75),
        "{widths:?}"
    );
    assert_eq!(network.heads.len(), 6);
    for head in &network.heads {
        let (gap, width) = network
            .stop_lines
            .iter()
            .filter(|line| line.kind == StopKind::Signal(head.group))
            .map(|line| {
                let lane = &network.lanes[line.lane as usize];
                (length(head.at, *lane.centre.last().unwrap()), lane.width)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap();
        assert!(
            close(gap, width / 2.0 + 0.8) || close(gap, width / 2.0 + 0.4),
            "{head:?}"
        );
    }
    let mut kerb_signs = 0;
    for sign in &network.signs {
        let kerbside = matches!(
            sign.kind,
            SignKind::Stop | SignKind::GiveWay | SignKind::PriorityRoad | SignKind::SpeedLimit(_)
        );
        let Some(lane) = sign.lane.filter(|_| kerbside) else {
            continue;
        };
        let data = &network.lanes[lane as usize];
        let (a, b) = (data.centre[0], data.centre[1]);
        let d = [b[0] - a[0], b[1] - a[1]];
        let gap = (d[0] * (sign.at[1] - a[1]) - d[1] * (sign.at[0] - a[0])).abs() / length(a, b);
        assert!(
            close(gap, data.width / 2.0 + 1.2),
            "{sign:?} on {}",
            street(lane)
        );
        kerb_signs += 1;
    }
    assert!(kerb_signs >= 20, "{kerb_signs}");
    let mut zebras: Vec<f32> = network
        .crossings
        .iter()
        .map(|crossing| length(crossing.area[0], crossing.area[1]))
        .collect();
    zebras.sort_by(f32::total_cmp);
    assert!(
        close(zebras[0], 5.0) && close(zebras[1], 15.0),
        "{zebras:?}"
    );
    for bay in &network.bays {
        let inner = (bay.area[0], bay.area[1]);
        let (axis, kerb) = match street(bay.lane) {
            "Narrow street" => (1, 2.5),
            "Avenue" => (0, 7.5),
            other => panic!("a bay on {other}"),
        };
        assert!(
            close(inner.0[axis], kerb) && close(inner.1[axis], kerb),
            "{bay:?}"
        );
    }
    // The T where the avenue goes on as the alley: its area reaches 7.5 m west, the avenue's kerb, where no street
    // leaves; its straight paths run from each lane of one street to the lane of the other.
    let t = network
        .junctions
        .iter()
        .position(|j| j.area.iter().any(|p| close(p[1], -107.5)))
        .unwrap();
    let west = network.junctions[t]
        .area
        .iter()
        .map(|p| p[0])
        .fold(f32::MAX, f32::min);
    assert!(close(west, -7.5), "the T reaches {west} m west");
    let straight: Vec<([f32; 2], [f32; 2])> = network
        .connectors
        .iter()
        .filter(|c| c.junction == t as u32 && c.turn == Turn::Straight)
        .map(|c| (c.centre[0], *c.centre.last().unwrap()))
        .collect();
    for (from_x, to_x) in [(1.875, 1.25), (5.625, 1.25), (-1.25, -1.875)] {
        assert!(
            straight
                .iter()
                .any(|(a, b)| close(a[0], from_x) && close(b[0], to_x)),
            "no straight path from x = {from_x} to x = {to_x}: {straight:?}"
        );
    }
}

/// T-2237: a street that names its lane width is laid out as a district of that width. The district, each street
/// naming 3.75 m under the district's 3.25 m, gives the same pack, byte for byte, as the district whose lanes are all
/// 3.75 m wide; and another pack than its own, so the width named is used wherever a width is.
#[test]
fn a_street_naming_its_lane_width_is_laid_out_as_a_district_of_that_width() {
    let wide = DISTRICT.replace("lane_width_m = 3.25", "lane_width_m = 3.75");
    let named = DISTRICT.replace("[[street]]\n", "[[street]]\nlane_width_m = 3.75\n");
    assert_eq!(wide.matches("lane_width_m = 3.75").count(), 1);
    assert_eq!(named.matches("lane_width_m = 3.75").count(), 7);
    assert!(named.contains("\nlane_width_m = 3.25\n"));
    let pack = |text: &str| road_network::pack::pack(&generate_from_toml(text).unwrap());
    assert!(
        pack(&named) == pack(&wide),
        "a street's own width is not used everywhere"
    );
    assert!(pack(&named) != pack(DISTRICT));
}

/// T-2237: a lane width that a network does not take, more than 0.5 m and less than 10 m, is refused, naming where it is
/// written: a street, or the district. A width that is not a number, infinite, zero or negative is among them. At the
/// bounds the network's own check refuses a lane, and just inside them takes it, as the generator does.
#[test]
fn a_lane_width_a_network_does_not_take_is_refused_naming_the_street_or_the_district() {
    let text = |district: &str, own: &str| {
        format!(
            "name = \"t\"\nlane_width_m = {district}\n{}",
            street(
                "Narrow",
                [0.0, 0.0],
                [0.0, -100.0],
                1,
                &format!("lane_width_m = {own}")
            )
        )
    };
    let inside = [0.5f32.next_up(), 2.5, 3.75, 10.0f32.next_down()];
    for w in inside.map(|w| format!("{w}")) {
        assert!(
            generate_from_toml(&text("3.25", &w)).is_ok(),
            "the street's {w} m"
        );
        assert!(
            generate_from_toml(&text(&w, "2.5")).is_ok(),
            "the district's {w} m"
        );
    }
    let bounds = "is not one a network takes (more than 0.5 m and less than 10 m)";
    for w in ["nan", "inf", "-inf", "0.0", "-2.5", "0.5", "10.0", "12.0"] {
        let error = generate_from_toml(&text("3.25", w)).unwrap_err();
        assert!(
            error.starts_with("street \"Narrow\": a lane width of ") && error.ends_with(bounds),
            "the street's {w}: {error}"
        );
        let error = generate_from_toml(&text(w, "2.5")).unwrap_err();
        assert!(
            error.starts_with("the district's lane width of ") && error.ends_with(bounds),
            "the district's {w}: {error}"
        );
    }
    let mut network = generate_from_toml(&text("3.25", "2.5")).unwrap();
    for (w, taken) in [
        (0.5, false),
        (0.5f32.next_up(), true),
        (10.0, false),
        (10.0f32.next_down(), true),
    ] {
        for lane in &mut network.lanes {
            lane.width = w;
        }
        assert_eq!(
            network.check().is_ok(),
            taken,
            "the network's check of {w} m lanes"
        );
    }
}

/// T-2237: a lane width can leave no room for a junction or a bay, and the description is refused, naming the street or
/// the parking. Streets A and B, 20 m apart, crossed by C: with B's two lanes each way 2.5 m wide, C has 2.5 m of lane
/// between the two junctions; 3.75 m wide, none. Parking on D from 13 m, where D leaves E: with E's three lanes each way
/// 2.5 m wide, the first bay lies clear of the junction; 3.75 m wide, the junction reaches past the bay's middle.
#[test]
fn a_lane_width_that_leaves_no_room_for_a_junction_or_a_bay_is_refused() {
    let junctions = |w: &str| {
        format!(
            "name = \"t\"\n{}{}{}",
            street("A", [0.0, 100.0], [0.0, -100.0], 1, "lane_width_m = 2.5"),
            street(
                "B",
                [20.0, 100.0],
                [20.0, -100.0],
                2,
                &format!("lane_width_m = {w}")
            ),
            street("C", [-50.0, 0.0], [70.0, 0.0], 1, "lane_width_m = 2.5")
        )
    };
    assert!(generate_from_toml(&junctions("2.5")).is_ok());
    assert_eq!(
        generate_from_toml(&junctions("3.75")).unwrap_err(),
        "street \"C\" has no room between junctions"
    );
    let bays = |w: &str| {
        format!(
            "name = \"t\"\n{}{}[[parking]]\nstreet = \"D\"\nside = \"right\"\nfrom_m = 13.0\nto_m = 25.0\n",
            street("D", [0.0, 0.0], [100.0, 0.0], 1, "lane_width_m = 2.5"),
            street(
                "E",
                [0.0, 100.0],
                [0.0, -100.0],
                3,
                &format!("lane_width_m = {w}")
            )
        )
    };
    assert_eq!(generate_from_toml(&bays("2.5")).unwrap().bays.len(), 2);
    assert_eq!(
        generate_from_toml(&bays("3.75")).unwrap_err(),
        "parking on \"D\" at 13 m is beside no lane"
    );
}

/// T-2237: a lane width can leave a crossing no room, and the description is refused, naming the crossing. A crossing's
/// signs stand 1.2 m and half the carriageway beyond the middle of the outer lane, and a network takes a sign at most
/// 12 m from its lane: on a street of two lanes each way 5 m wide, 11.2 m; 5.5 m wide, 12.2 m. And a crossing 12 m from
/// where B crosses A: with B's two lanes each way 2.5 m wide, the junction's area ends 10 m from B's axis, before the
/// zebra; 3.75 m wide, 12.5 m, over it, where it would cross no lane.
#[test]
fn a_lane_width_that_puts_a_crossing_in_a_junction_or_its_signs_too_far_is_refused() {
    let wide = |w: &str| {
        format!(
            "name = \"t\"\n{}[[crossing]]\nat = [0.0, -50.0]\n",
            street(
                "Wide",
                [0.0, 100.0],
                [0.0, -100.0],
                2,
                &format!("lane_width_m = {w}")
            )
        )
    };
    let network = generate_from_toml(&wide("5.0")).unwrap();
    let crossing_signs = network
        .signs
        .iter()
        .filter(|sign| matches!(sign.kind, SignKind::PedestrianCrossing))
        .count();
    assert!(network.crossings.len() == 1 && crossing_signs == 2);
    assert_eq!(
        generate_from_toml(&wide("5.5")).unwrap_err(),
        "street \"Wide\": the crossing at [0.0, -50.0] would put its signs 12.2 m from their lane, more than the \
         12 m a network takes"
    );
    let by_junction = |w: &str| {
        format!(
            "name = \"t\"\n{}{}[[crossing]]\nat = [0.0, 12.0]\n",
            street("A", [0.0, 100.0], [0.0, -100.0], 1, "lane_width_m = 2.5"),
            street(
                "B",
                [-100.0, 0.0],
                [100.0, 0.0],
                2,
                &format!("lane_width_m = {w}")
            )
        )
    };
    let network = generate_from_toml(&by_junction("2.5")).unwrap();
    assert!(network.crossings.len() == 1 && network.crossings[0].lanes.len() == 2);
    assert_eq!(
        generate_from_toml(&by_junction("3.75")).unwrap_err(),
        "the crossing at [0.0, 12.0] reaches into a junction"
    );
}

/// T-2237, review round 1, F1: a crossing or a bay that reaches only partly into a junction's area is refused too, not
/// only one whose middle lies there. A crossing 14 m from where B crosses A spans 12 m to 16 m: with B's two lanes each
/// way 2.5 m wide, the junction's area ends 10 m from B's axis, short of it; 3.75 m wide, 12.5 m, over its first half
/// metre. Parking on D from 14 m, where D leaves E: with E's three lanes each way 2.5 m wide, the junction's area
/// reaches 12.5 m along D, short of the first bay; 3.75 m wide, 16.25 m, over the bay's first 2.25 m, while the bay's
/// middle, at 17 m, lies beside a lane.
#[test]
fn finding_f1_a_crossing_or_a_bay_reaching_partly_into_a_junction_is_refused() {
    let crossing = |w: &str| {
        format!(
            "name = \"t\"\n{}{}[[crossing]]\nat = [0.0, 14.0]\n",
            street("A", [0.0, 100.0], [0.0, -100.0], 1, "lane_width_m = 2.5"),
            street(
                "B",
                [-100.0, 0.0],
                [100.0, 0.0],
                2,
                &format!("lane_width_m = {w}")
            )
        )
    };
    let bays = |w: &str| {
        format!(
            "name = \"t\"\n{}{}[[parking]]\nstreet = \"D\"\nside = \"right\"\nfrom_m = 14.0\nto_m = 26.0\n",
            street("D", [0.0, 0.0], [100.0, 0.0], 1, "lane_width_m = 2.5"),
            street(
                "E",
                [0.0, 100.0],
                [0.0, -100.0],
                3,
                &format!("lane_width_m = {w}")
            )
        )
    };
    let network = generate_from_toml(&crossing("2.5")).unwrap();
    assert!(network.crossings.len() == 1 && network.crossings[0].lanes.len() == 2);
    assert_eq!(generate_from_toml(&bays("2.5")).unwrap().bays.len(), 2);
    let refused = (
        generate_from_toml(&crossing("3.75")).err(),
        generate_from_toml(&bays("3.75")).err(),
    );
    assert_eq!(
        refused,
        (
            Some("the crossing at [0.0, 14.0] reaches into a junction".to_string()),
            Some("parking on \"D\" at 14 m reaches into a junction".to_string())
        )
    );
}
