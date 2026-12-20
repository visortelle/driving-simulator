//! A world in which a driver would wait for ever is refused when its traffic is set up (review of slice 4, round 2,
//! F6). A driver enters a junction or a crossing only with room after it for its length and gap, and that room ends at
//! the first line where it may have to stop; so a stop line, a give-way line or a line with no sign closer behind the
//! end of a junction path, or behind a crossing's far edge, than the longest vehicle of the traffic's data and the
//! largest gap of its drivers would hold the drivers before it for ever. Each network is built for the test from a
//! short description, with the line a little within or a little beyond that room, worked out from the data:
//! - within it, `Sim::new_on` refuses the world, and the message names the junction or the crossing, the line, the
//!   room there is and the room needed;
//! - beyond it, the same worlds load; so do worlds with a signal's line within it, left out on purpose (a driver goes
//!   on when it turns green), and the district;
//! - the room comes from the data (rule 23 of the system model): a longer vehicle or a larger gap refuses a world that
//!   loads with the shipped data;
//! - however the lanes are cut, at seeded places, the verdict and the room are the same (rule 13); each case prints
//!   its seed when it fails;
//! - the reviewer's case of review 1 (F1), a line exactly the room needed after a crossing, is refused.

mod common;

use std::sync::Arc;

use sim_core::road_network::Link;
use sim_core::road_network::transform::cut_across;
use sim_core::traffic::draw;
use sim_core::{RoadMap, Sim, TrafficConfig, TrafficSetup};

/// The margin the set-up check adds for the rounding of its sums, as its refusal states it ("and 0.001 m for the
/// rounding of the sums"): the check's own constant is the traffic's alone, so the tests hold its stated value.
const ROUNDING_M: f64 = 1e-3;

const FREE: &str = include_str!("../../../data/exercises/free.toml");
const TRAFFIC: &str = include_str!("../../../data/traffic/default.toml");

/// How far within or beyond the room the tests put a line, m.
const MARGIN: f64 = 0.1;

fn shipped() -> TrafficConfig {
    TrafficConfig::from_toml(TRAFFIC).unwrap()
}

/// The room a vehicle needs after a junction or a crossing: the data's longest vehicle and its drivers' largest gap.
fn need(config: &TrafficConfig) -> f64 {
    config
        .kinds
        .iter()
        .map(|kind| kind.length_m)
        .fold(0.0, f64::max)
        + config.driver.min_gap_m[1]
}

/// What `Sim::new_on` answers for the free drive on `map` with the traffic of `config`: `None` if the world loads,
/// otherwise its refusal.
fn refusal(map: RoadMap, config: TrafficConfig) -> Option<String> {
    let map = Arc::new(map);
    let mut sim = common::on(&map, FREE);
    sim.world.as_mut().unwrap().traffic = Some(TrafficSetup { config, seed: 1 });
    Sim::new_on(sim, 1, Some(map)).err()
}

fn network(text: &str) -> RoadMap {
    RoadMap::new(district_gen::generate_from_toml(text).unwrap()).unwrap()
}

/// Street C, one way east, meets street A at x = 0, where C has priority, then street B at x = `at`, under `control`
/// with C the minor street. A junction's box reaches 8.25 m along C from its centre (half the carriageway of A or B,
/// and 5 m), so the lane of C between the two boxes, which ends at C's line into B's junction, is `at` - 16.5 m long.
fn two_junctions(control: &str, at: f64) -> RoadMap {
    network(&format!(
        "name = \"two junctions\"\n\
         [[street]]\nname = \"A\"\nkind = \"side\"\nfrom = [0.0, -100.0]\nto = [0.0, 100.0]\nlanes = 1\nspeed_kmh = 30\n\
         [[street]]\nname = \"B\"\nkind = \"side\"\nfrom = [{at:.2}, -100.0]\nto = [{at:.2}, 100.0]\nlanes = 1\n\
         speed_kmh = 30\n\
         [[street]]\nname = \"C\"\nkind = \"main\"\nfrom = [-100.0, 0.0]\nto = [100.0, 0.0]\nlanes = 1\nspeed_kmh = 50\n\
         one_way = true\n\
         [[junction]]\nat = [0.0, 0.0]\ncontrol = \"stop\"\nminor = [\"A\"]\n\
         [[junction]]\nat = [{at:.2}, 0.0]\ncontrol = \"{control}\"\nminor = [\"C\"]\n"
    ))
}

/// The lane of C between the two junctions' boxes, and its length: the room after the first junction's paths.
fn between(map: &RoadMap, at: f64) -> (u32, f64) {
    let network = map.network();
    let lane = (0..network.lanes.len() as u32)
        .find(|&l| {
            let centre = &network.lanes[l as usize].centre;
            let (start, end) = (centre[0], centre[centre.len() - 1]);
            start[0] > 0.0 && f64::from(end[0]) < at && end[0] > start[0]
        })
        .unwrap();
    (lane, f64::from(map.length(Link::Lane(lane))))
}

/// Street C, one way east, meets street B at x = 0 under `control`, with C the minor street; a zebra crossing, 4 m
/// along C, crosses it at x = `at`, west of the junction's box (which reaches 8.25 m along C): its far edge is
/// -`at` - 10.25 m before C's line into the junction.
fn crossing_before(control: &str, at: f64) -> RoadMap {
    network(&format!(
        "name = \"crossing\"\n\
         [[street]]\nname = \"B\"\nkind = \"side\"\nfrom = [0.0, -100.0]\nto = [0.0, 100.0]\nlanes = 1\nspeed_kmh = 30\n\
         [[street]]\nname = \"C\"\nkind = \"main\"\nfrom = [-100.0, 0.0]\nto = [100.0, 0.0]\nlanes = 1\nspeed_kmh = 50\n\
         one_way = true\n\
         [[junction]]\nat = [0.0, 0.0]\ncontrol = \"{control}\"\nminor = [\"C\"]\n\
         [[crossing]]\nat = [{at:.2}, 0.0]\n"
    ))
}

/// The lane the crossing crosses, and the room from its far edge to the lane's end, where the line is: the crossing's
/// corners projected on the lane, as the traffic reads a crossing.
fn beyond_crossing(map: &RoadMap) -> (u32, f64) {
    let crossing = &map.network().crossings[0];
    assert_eq!(crossing.lanes.len(), 1, "the crossing crosses one lane");
    let link = Link::Lane(crossing.lanes[0]);
    let far = crossing
        .area
        .iter()
        .map(|p| map.project(link, *p).s)
        .fold(f32::MIN, f32::max);
    (
        crossing.lanes[0],
        f64::from(map.length(link)) - f64::from(far),
    )
}

/// Each kind of line a driver may have to stop at whatever the time, and how the message names it.
const LINES: [(&str, &str); 3] = [
    ("stop", "the stop line"),
    ("give_way", "the give-way line"),
    ("none", "the line with no sign"),
];

/// A stop line, a give-way line and a line with no sign 0.1 m within the room after a junction: the world is refused,
/// and the message names the junction, the line, the room there is and the room needed.
#[test]
fn a_line_within_the_room_after_a_junction_is_refused_by_name() {
    let config = shipped();
    let need = need(&config);
    for (control, line) in LINES {
        let at = 16.5 + need - MARGIN;
        let map = two_junctions(control, at);
        let (lane, room) = between(&map, at);
        assert!(room < need, "{control}: the lane between is {room:.2} m");
        let first = map.junction_at([0.0, 0.0]).unwrap();
        let second = map.junction_at([at as f32, 0.0]).unwrap();
        let message = refusal(map, config.clone()).unwrap_or_else(|| {
            panic!("{control}: the world loaded with its line {room:.2} m after the junction")
        });
        for part in [
            format!("junction {first}:"),
            format!("{line} where lane {lane} meets junction {second}"),
            format!("is {room:.3} m after"),
            format!("more than {:.3} m", need + ROUNDING_M),
        ] {
            assert!(
                message.contains(&part),
                "{control}: \"{part}\" is not in the message: {message}"
            );
        }
    }
}

/// The same lines 0.1 m within the room after a crossing's far edge: the world is refused, and the message names the
/// crossing, the line, the room there is and the room needed.
#[test]
fn a_line_within_the_room_after_a_crossing_is_refused_by_name() {
    let config = shipped();
    let need = need(&config);
    for (control, line) in LINES {
        let map = crossing_before(control, -(10.25 + need - MARGIN));
        let (lane, room) = beyond_crossing(&map);
        assert!(
            room < need,
            "{control}: the crossing ends {room:.2} m before the line"
        );
        let junction = map.junction_at([0.0, 0.0]).unwrap();
        let message = refusal(map, config.clone()).unwrap_or_else(|| {
            panic!("{control}: the world loaded with its line {room:.2} m after the crossing")
        });
        for part in [
            "crossing 0:".to_string(),
            format!("{line} where lane {lane} meets junction {junction}"),
            format!("is {room:.3} m after"),
            format!("more than {:.3} m", need + ROUNDING_M),
        ] {
            assert!(
                message.contains(&part),
                "{control}: \"{part}\" is not in the message: {message}"
            );
        }
    }
}

/// The same worlds with the line 0.1 m beyond the room load. So do they with a signal's line within the room, left out
/// on purpose: a driver goes on when it turns green. And so does the district.
#[test]
fn the_same_worlds_load_with_the_line_beyond_the_room() {
    let config = shipped();
    let need = need(&config);
    for (control, _) in LINES {
        let at = 16.5 + need + MARGIN;
        let map = two_junctions(control, at);
        let (_, room) = between(&map, at);
        assert!(room > need, "{control}: the lane between is {room:.2} m");
        assert_eq!(
            refusal(map, config.clone()),
            None,
            "{control}: the line {room:.2} m after the junction"
        );
        let map = crossing_before(control, -(10.25 + need + MARGIN));
        let (_, room) = beyond_crossing(&map);
        assert!(
            room > need,
            "{control}: the crossing ends {room:.2} m before the line"
        );
        assert_eq!(
            refusal(map, config.clone()),
            None,
            "{control}: the line {room:.2} m after the crossing"
        );
    }
    let at = 16.5 + need - MARGIN;
    let map = two_junctions("signals", at);
    let (_, room) = between(&map, at);
    assert!(room < need, "signals: the lane between is {room:.2} m");
    assert_eq!(
        refusal(map, config.clone()),
        None,
        "a signal's line {room:.2} m after the junction"
    );
    let map = crossing_before("signals", -(10.25 + need - MARGIN));
    let (_, room) = beyond_crossing(&map);
    assert!(
        room < need,
        "signals: the crossing ends {room:.2} m before the line"
    );
    assert_eq!(
        refusal(map, config.clone()),
        None,
        "a signal's line {room:.2} m after the crossing"
    );
    assert_eq!(
        refusal(network(common::DISTRICT), config),
        None,
        "the district"
    );
}

/// The room comes from the data: a world whose line stands 0.1 m beyond the room of the shipped data loads with it,
/// and is refused with a longest vehicle 0.2 m longer, or with a largest gap 0.2 m larger; the message gives the room
/// that data needs.
#[test]
fn the_room_comes_from_the_traffic_data() {
    let shipped = shipped();
    let at = 16.5 + need(&shipped) + MARGIN;
    assert_eq!(
        refusal(two_junctions("stop", at), shipped.clone()),
        None,
        "the shipped data"
    );
    let mut longer = shipped.clone();
    let longest = longer
        .kinds
        .iter_mut()
        .max_by(|a, b| a.length_m.total_cmp(&b.length_m))
        .unwrap();
    longest.length_m += 2.0 * MARGIN;
    let mut wider = shipped.clone();
    wider.driver.min_gap_m[1] += 2.0 * MARGIN;
    for (what, config) in [("a longer vehicle", longer), ("a larger gap", wider)] {
        let limit = need(&config) + ROUNDING_M;
        let message = refusal(two_junctions("stop", at), config)
            .unwrap_or_else(|| panic!("{what}: the world loaded"));
        assert!(
            message.contains(&format!("more than {limit:.3} m")),
            "{what}: the room needed, more than {limit:.3} m, is not in the message: {message}"
        );
    }
}

/// However the lanes are cut, the verdict and the room are the same (rule 13): the lane between the junctions cut at a
/// seeded place, and the crossing's lane cut at a seeded place inside the crossing and at another between it and the
/// line. The worlds within the room are refused with the room of the uncut world, those beyond it load. Each cut keeps
/// more than the least piece (0.5 m) from the lane's ends and the other cut, so it is made.
#[test]
fn the_verdict_does_not_depend_on_how_the_lanes_are_cut() {
    let config = shipped();
    let need = need(&config);
    let across = |x: f64| [[x as f32, -12.0], [x as f32, 12.0]];
    let made = |plain: &RoadMap, cut: &RoadMap, cuts: usize| {
        cut.network().lanes.len() == plain.network().lanes.len() + cuts
    };
    for seed in 1..=8u64 {
        for margin in [-MARGIN, MARGIN] {
            let at = 16.5 + need + margin;
            let plain = two_junctions("stop", at);
            let (_, room) = between(&plain, at);
            let cuts = [across(8.25 + 0.6 + (room - 1.2) * draw(seed, 1, 0))];
            let cut = RoadMap::new(cut_across(plain.network(), &cuts)).unwrap();
            assert!(
                made(&plain, &cut, cuts.len()),
                "seed {seed}: a cut was not made"
            );
            let verdict = refusal(cut, config.clone());
            if margin < 0.0 {
                let message = verdict.unwrap_or_else(|| {
                    panic!("seed {seed}: the cut world loaded, its line {room:.2} m on")
                });
                assert!(
                    message.contains(&format!("is {room:.3} m after")),
                    "seed {seed}: the cut world's room is not {room:.3} m: {message}"
                );
            } else {
                assert_eq!(
                    verdict, None,
                    "seed {seed}: the cut world, its line {room:.2} m on"
                );
            }

            let x = -(10.25 + need + margin);
            let plain = crossing_before("stop", x);
            let (_, room) = beyond_crossing(&plain);
            let cuts = [
                across(x - 1.4 + 2.8 * draw(seed, 2, 0)),
                across(x + 2.6 + (room - 1.2) * draw(seed, 3, 0)),
            ];
            let cut = RoadMap::new(cut_across(plain.network(), &cuts)).unwrap();
            assert!(
                made(&plain, &cut, cuts.len()),
                "seed {seed}: a cut was not made"
            );
            let verdict = refusal(cut, config.clone());
            if margin < 0.0 {
                let message = verdict.unwrap_or_else(|| {
                    panic!("seed {seed}: the cut crossing loaded, its line {room:.2} m on")
                });
                assert!(
                    message.contains(&format!("is {room:.3} m after")),
                    "seed {seed}: the cut crossing's room is not {room:.3} m: {message}"
                );
            } else {
                assert_eq!(
                    verdict, None,
                    "seed {seed}: the cut crossing, its line {room:.2} m on"
                );
            }
        }
    }
}

/// Review 1 of this check, F1, the reviewer's case: one kind of vehicle, 6 m long, gaps of exactly 2 m, and the
/// crossing's far edge exactly 8 m before the stop line. The running traffic holds a driver before the crossing at
/// that equality (`free_beyond`), so the world is refused.
#[test]
fn round1_f1_a_line_exactly_the_room_needed_after_a_crossing_is_refused() {
    let mut config = shipped();
    config.kinds.truncate(1);
    config.kinds[0].length_m = 6.0;
    config.driver.min_gap_m = [2.0, 2.0];
    let map = crossing_before("stop", -18.25);
    assert_eq!(beyond_crossing(&map).1, 8.0, "the room after the crossing");
    let message = refusal(map, config).unwrap_or_else(|| {
        panic!("the world loaded with its stop line exactly 8 m after the crossing")
    });
    assert!(message.contains("crossing 0:"), "{message}");
}

/// Every kind and every colour must fit the byte the traffic stores, including in a directly supplied setup.
#[test]
fn round3_kind_and_colour_indices_fit_at_load_and_at_start() {
    let seed = 0x5EED_2088;
    let mut mismatches = Vec::new();
    for count in [
        255,
        256,
        257,
        512,
        258 + (draw(seed, 0, 0) * 250.0) as usize,
    ] {
        for kinds in [true, false] {
            let mut data = shipped();
            if kinds {
                data.kinds.resize(count, data.kinds[0].clone());
            } else {
                let kind = (draw(seed, count as u64, 1) * data.kinds.len() as f64) as usize;
                data.kinds[kind].colours.resize(count, [0; 3]);
            }
            let loaded = TrafficConfig::from_toml(&toml::to_string(&data).unwrap()).is_ok();
            let started = refusal(network(common::DISTRICT), data).is_none();
            let fits = count <= 256;
            if (loaded, started) != (fits, fits) {
                mismatches.push((count, kinds, loaded, started));
            }
        }
    }
    assert!(
        mismatches.is_empty(),
        "seed {seed:#x}, (count, kinds, loaded, started) {mismatches:?}"
    );
}
