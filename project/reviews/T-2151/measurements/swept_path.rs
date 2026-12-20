//! The district measurement of T-2151: which vehicles can take which of the district's junction paths without a
//! fault of their outline? The question, the method and the pass marks are in README.md beside this file. This file
//! is added to a COPY of sim-core as `tests/swept_path.rs` and run as a test that prints its numbers; it is never
//! part of the game.
//!
//! Plain geometry at walking pace, no physics: the middle of the towing vehicle's rear axles follows a straight
//! line, one arc and a straight line; the body points along that way; a trailer's axles follow its hitch as a towed
//! point does. Every corner of every unit is judged with the road network's own queries, the way
//! `sim-core/src/street.rs` judges the car's outline today ("The outline on a solid line between lanes", "The
//! outline off the carriageway"), with the preset's margins. Two things are simpler here than in the simulation, and
//! both err toward finding a fault: a line is judged from the lane under the unit's middle at each moment (the
//! simulation judges a crossing from the side it began on; the program counts the lines that differ by side and
//! prints the number), and inside a junction off every path the lane counted is the last one the middle was on.
//!
//! `BASELINE_RAW` names the folder with the recorded drives' output (`<drive>.csv`, as `baseline.py capture` keeps
//! it): the calibration rebuilds the sedan's outline from them and compares the faults.

use std::collections::{BTreeMap, BTreeSet};

use sim_core::road_network::{Beyond, Line, Link, Point, RoadMap, Turn};

/// `data/rules/presets/default.toml`: `touch_margin_m`, `release_margin_m` (checked against the file below).
const TOUCH: f32 = 0.02;
const RELEASE: f32 = 0.10;
/// `sim-core/src/street.rs`: `RUN_REACH_M`.
const REACH: f32 = 12.0;
/// A pose every 5 cm of the way; the search judges every fourth first, then every one of a way that passed.
const STEP: f32 = 0.05;
const COARSE: usize = 4;
/// A way is judged from the front end this far short of the end of the lane it leaves, until the last unit's rear
/// end is this far into the lane it joins.
const BEFORE: f32 = 5.0;
const AFTER: f32 = 5.0;
const DEG: f32 = std::f32::consts::PI / 180.0;

fn add(a: Point, b: Point) -> Point {
    [a[0] + b[0], a[1] + b[1]]
}
fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}
fn scale(a: Point, k: f32) -> Point {
    [a[0] * k, a[1] * k]
}
fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}
fn cross(a: Point, b: Point) -> f32 {
    a[0] * b[1] - a[1] * b[0]
}
fn length(a: Point) -> f32 {
    dot(a, a).sqrt()
}
fn unit(a: Point) -> Point {
    scale(a, 1.0 / length(a))
}
/// To the right of a direction of travel (x east, z south: right of north is east).
fn right(d: Point) -> Point {
    [-d[1], d[0]]
}
/// `v` turned to the right by `angle` radians (to the left for a negative angle).
fn turned(v: Point, angle: f32) -> Point {
    let (sin, cos) = angle.sin_cos();
    [v[0] * cos - v[1] * sin, v[0] * sin + v[1] * cos]
}

/// A unit's body on the ground: metres from its reference point (the middle of its rear axles) to its front end, its
/// length and its width.
#[derive(Clone, Copy)]
struct BodyBox {
    front: f32,
    length: f32,
    width: f32,
}

/// The four corners in the simulation's order: front left, front right, rear right, rear left.
fn outline(reference: Point, forward: Point, body: &BodyBox) -> [Point; 4] {
    let side = right(forward);
    let (front, rear, half) = (body.front, body.front - body.length, body.width / 2.0);
    let at = |along: f32, across: f32| add(add(reference, scale(forward, along)), scale(side, across));
    [at(front, -half), at(front, half), at(rear, half), at(rear, -half)]
}

/// As `sim-core/src/lib.rs` takes it: the mean of the four corners.
fn middle(outline: &[Point; 4]) -> Point {
    scale(add(add(outline[0], outline[1]), add(outline[2], outline[3])), 0.25)
}

#[derive(Clone, Copy)]
struct Towed {
    /// The hitch on the towing vehicle, metres ahead of the middle of its rear axles (negative: behind).
    hitch_ahead: f32,
    /// From the hitch to the middle of the trailer's axles.
    to_axle: f32,
    body: BodyBox,
}

#[derive(Clone, Copy)]
struct Vehicle {
    id: &'static str,
    name: &'static str,
    wheelbase: f32,
    lock_deg: f32,
    body: BodyBox,
    trailer: Option<Towed>,
}

impl Vehicle {
    /// The tightest arc the middle of the rear axles can follow, with both front wheels at the lock.
    fn tightest(&self) -> f32 {
        self.wheelbase / (self.lock_deg * DEG).tan()
    }
    /// From the middle of the towing vehicle's rear axles back to the rear end of the last unit, standing straight.
    fn rear_reach(&self) -> f32 {
        match &self.trailer {
            Some(towed) => towed.to_axle - towed.hitch_ahead + towed.body.length - towed.body.front,
            None => self.body.length - self.body.front,
        }
    }
}

/// Targets of the classes, grade C, as README.md lists them; the sedan is `data/vehicles/sedan.toml`.
fn vehicles() -> Vec<Vehicle> {
    let sedan_body = BodyBox { front: 3.70, length: 4.70, width: 1.80 };
    let tractor_body = BodyBox { front: 5.10, length: 6.00, width: 2.55 };
    let alone = |id, name, wheelbase, lock_deg, body| Vehicle { id, name, wheelbase, lock_deg, body, trailer: None };
    vec![
        alone("D0", "sedan", 2.70, 35.0, sedan_body),
        alone("D1", "small hatchback", 2.50, 38.0, BodyBox { front: 3.30, length: 3.90, width: 1.70 }),
        alone("D2", "delivery van", 3.65, 40.0, BodyBox { front: 4.60, length: 5.95, width: 2.05 }),
        alone("D3", "rigid truck", 5.00, 42.0, BodyBox { front: 6.40, length: 9.00, width: 2.55 }),
        alone("D4", "tractor unit alone", 3.70, 45.0, tractor_body),
        Vehicle {
            trailer: Some(Towed {
                hitch_ahead: 0.60,
                to_axle: 7.70,
                body: BodyBox { front: 9.30, length: 13.60, width: 2.55 },
            }),
            ..alone("D5", "tractor unit with a semi-trailer", 3.70, 45.0, tractor_body)
        },
        Vehicle {
            trailer: Some(Towed {
                hitch_ahead: -1.05,
                to_axle: 3.90,
                body: BodyBox { front: 2.60, length: 5.20, width: 2.30 },
            }),
            ..alone("D6", "sedan with a caravan", 2.70, 35.0, sedan_body)
        },
    ]
}

/// What the two tests say of one outline at one moment.
#[derive(Clone, Copy, Default)]
struct Seen {
    /// A corner off the carriageway, with the touch margin and with the release margin.
    off: bool,
    off_held: bool,
    /// A corner across a solid line, with each margin; how far past the line the furthest corner is.
    solid: bool,
    solid_held: bool,
    solid_by: f32,
    /// A corner across a line that is not solid (into another lane or onto a median).
    other_line: bool,
}

/// The fault engine's two tests of an outline. `came_from` is the lane the middle was last on, for a middle inside a
/// junction and on none of its paths. `held` asks for the release margin's answers too (the calibration needs them).
fn see(map: &RoadMap, outline: &[Point; 4], came_from: &mut Option<u32>, held: bool) -> Seen {
    let network = map.network();
    let centre = middle(outline);
    let lanes: Vec<u32> = match map.locate_lane(centre).or_else(|| map.locate_connector(centre)).map(|at| at.on) {
        Some(Link::Lane(lane)) => {
            *came_from = Some(lane);
            vec![lane]
        }
        Some(Link::Connector(id)) => {
            let path = &network.connectors[id as usize];
            vec![path.from, path.to]
        }
        None => came_from.iter().copied().collect(),
    };
    let mut seen = Seen::default();
    for corner in outline {
        let out = sub(*corner, centre);
        let beyond = |margin: f32| add(*corner, scale(out, margin / length(out)));
        seen.off |= !map.on_carriageway(beyond(TOUCH));
        if held {
            seen.off_held |= !map.on_carriageway(beyond(RELEASE));
        }
        let under = lanes.iter().find_map(|&lane| {
            map.locate_along(lane, *corner, REACH).and_then(|at| match at.on {
                Link::Lane(id) => Some((id, at.offset)),
                Link::Connector(_) => None,
            })
        });
        let Some((id, offset)) = under else { continue };
        let lane = &network.lanes[id as usize];
        for (margin, releasing) in [(TOUCH, false), (RELEASE, true)] {
            let reach = lane.width / 2.0 - margin;
            let side = if offset < -reach {
                lane.left
            } else if offset > reach {
                lane.right
            } else {
                continue;
            };
            if matches!(side.beyond, Beyond::Kerb) {
                continue;
            }
            if side.line == Line::Solid {
                if releasing {
                    seen.solid_held = true;
                } else {
                    seen.solid = true;
                    seen.solid_by = seen.solid_by.max(offset.abs() - reach);
                }
            } else if !releasing {
                seen.other_line = true;
            }
        }
    }
    seen
}

/// How far the furthest corner is off the carriageway: moved toward the outline's middle by this much it is on it
/// again (found by halving, to a centimetre; 9 m when it is further off than that).
fn off_by(map: &RoadMap, outline: &[Point; 4]) -> f32 {
    let centre = middle(outline);
    let mut worst = 0.0f32;
    for corner in outline {
        if map.on_carriageway(*corner) {
            continue;
        }
        let inward = unit(sub(centre, *corner));
        let on = |by: f32| map.on_carriageway(add(*corner, scale(inward, by)));
        let reach = length(sub(centre, *corner)).min(9.0);
        if !on(reach) {
            worst = worst.max(9.0);
            continue;
        }
        let (mut low, mut high) = (0.0f32, reach);
        while high - low > 0.01 {
            let mid = (low + high) / 2.0;
            if on(mid) {
                high = mid;
            } else {
                low = mid;
            }
        }
        worst = worst.max(high);
    }
    worst
}

fn straight(points: &mut Vec<(Point, Point)>, from: Point, direction: Point, metres: f32) {
    if metres <= 0.0 {
        return;
    }
    let n = (metres / STEP).ceil() as usize;
    for i in 0..=n {
        points.push((add(from, scale(direction, metres * i as f32 / n as f32)), direction));
    }
}

/// The way of the middle of the towing vehicle's rear axles, as points and headings every `STEP` metres: straight
/// along the lane it leaves, one arc of `radius`, straight along the lane it joins (a straight path: from the one
/// lane's end to the other's start). `a` is the end of the first lane and `b` the start of the second, each moved
/// sideways by the offset tried. The way begins with the front end `BEFORE` metres short of `a`, or where the arc
/// begins if that is earlier, and ends with the last unit's rear end `AFTER` metres past `b`, or past the arc's end
/// if that is later; `front` and `rear` are the vehicle's reach ahead of and behind the point that follows the way.
fn way(a: Point, d_in: Point, b: Point, d_out: Point, radius: f32, front: f32, rear: f32) -> Vec<(Point, Point)> {
    let mut points = Vec::new();
    let turn = cross(d_in, d_out);
    let angle = dot(d_in, d_out).clamp(-1.0, 1.0).acos();
    if angle < 1.0 * DEG {
        straight(&mut points, sub(a, scale(d_in, front + BEFORE)), d_in, front + BEFORE);
        let across = sub(b, a);
        if length(across) > 1.0e-3 {
            straight(&mut points, a, unit(across), length(across));
        }
        straight(&mut points, b, d_out, rear + AFTER);
        return points;
    }
    // Where the two lines meet (`t` metres on from `a`, and `t_out` metres short of `b`), and the arc touching both.
    let t = cross(sub(b, a), d_out) / turn;
    let corner = add(a, scale(d_in, t));
    let t_out = dot(sub(b, corner), d_out);
    let tangent = radius * (angle / 2.0).tan();
    let (arc_in, arc_out) = (sub(corner, scale(d_in, tangent)), add(corner, scale(d_out, tangent)));
    let to_right = if turn > 0.0 { 1.0 } else { -1.0 };
    let centre = add(arc_in, scale(right(d_in), to_right * radius));
    let lead_in = (t + front + BEFORE - tangent).max(0.0);
    let lead_out = (t_out - tangent).max(0.0) + rear + AFTER;
    if lead_in > 0.0 {
        straight(&mut points, sub(arc_in, scale(d_in, lead_in)), d_in, lead_in);
    } else {
        points.push((arc_in, d_in));
    }
    let n = (radius * angle / STEP).ceil().max(1.0) as usize;
    for i in 1..=n {
        let by = to_right * angle * i as f32 / n as f32;
        points.push((add(centre, turned(sub(arc_in, centre), by)), turned(d_in, by)));
    }
    straight(&mut points, arc_out, d_out, lead_out);
    points
}

#[derive(Clone, Copy, Default)]
struct Driven {
    off: bool,
    solid: bool,
    other_line: bool,
    off_by: f32,
    solid_by: f32,
    /// The largest angle between the towing vehicle and its trailer, in degrees.
    hitch_deg: f32,
}

impl Driven {
    fn fault(&self) -> bool {
        self.off || self.solid
    }
    /// The larger overshoot, for choosing the least bad way.
    fn overshoot(&self) -> f32 {
        self.off_by.max(self.solid_by)
    }
}

/// Drives `vehicle` along `way`, judging every `stride`-th pose (the trailer follows through every one); with
/// `whole` to the end, measuring the overshoots, without it only to the first fault.
fn drive(map: &RoadMap, vehicle: &Vehicle, way: &[(Point, Point)], stride: usize, whole: bool) -> Driven {
    let mut driven = Driven::default();
    let mut came_from = [None, None];
    let mut axle: Option<Point> = None;
    let last = way.len() - 1;
    for (i, (rear, forward)) in way.iter().enumerate() {
        let towed = vehicle.trailer.as_ref().map(|towed| {
            let hitch = add(*rear, scale(*forward, towed.hitch_ahead));
            let was = axle.unwrap_or_else(|| sub(hitch, scale(*forward, towed.to_axle)));
            let along = unit(sub(hitch, was));
            let now = sub(hitch, scale(along, towed.to_axle));
            axle = Some(now);
            (outline(now, along, &towed.body), dot(*forward, along).clamp(-1.0, 1.0).acos() / DEG)
        });
        if let Some((_, hitch_deg)) = towed {
            driven.hitch_deg = driven.hitch_deg.max(hitch_deg);
        }
        if i % stride != 0 && i != last {
            continue;
        }
        let units = [Some(outline(*rear, *forward, &vehicle.body)), towed.map(|(corners, _)| corners)];
        for (unit, corners) in units.iter().enumerate() {
            let Some(corners) = corners else { continue };
            let seen = see(map, corners, &mut came_from[unit], false);
            driven.off |= seen.off;
            driven.solid |= seen.solid;
            driven.other_line |= seen.other_line;
            if whole {
                driven.solid_by = driven.solid_by.max(seen.solid_by);
                if seen.off {
                    driven.off_by = driven.off_by.max(off_by(map, corners).max(0.01));
                }
            }
        }
        if !whole && driven.fault() {
            break;
        }
    }
    driven
}

#[derive(Clone, Copy)]
struct Found {
    /// 0: clean in its own lanes; 1: clean across a line that is not solid; 2: no clean way found.
    class: u8,
    offset_in: f32,
    offset_out: f32,
    radius: f32,
    driven: Driven,
}

/// The ways searched for one path: where in the lane to arrive and to leave (metres right of its middle) and the
/// arc's radius (multiples of the tightest the steering lock allows), the least unusual first.
fn candidates(vehicle: &Vehicle, straight: bool) -> Vec<(f32, f32, f32)> {
    let offsets = [
        0.0, 0.25, -0.25, 0.5, -0.5, 0.75, -0.75, 1.0, -1.0, 1.5, -1.5, 2.0, -2.0, 2.5, -2.5, 3.0, -3.0, 3.5, -3.5,
    ];
    let tightest = vehicle.tightest();
    let mut all = Vec::new();
    for (i, offset_in) in offsets.iter().enumerate() {
        for (j, offset_out) in offsets.iter().enumerate() {
            if straight {
                if i == j {
                    all.push((i + j, 0, *offset_in, *offset_out, tightest));
                }
                continue;
            }
            for (k, times) in [1.0, 1.25, 1.6, 2.0, 3.0, 5.0].iter().enumerate() {
                all.push((i + j, k, *offset_in, *offset_out, tightest * times));
            }
        }
    }
    all.sort_by_key(|(unusual, k, ..)| (*unusual, *k));
    all.into_iter().map(|(_, _, a, b, r)| (a, b, r)).collect()
}

fn search(map: &RoadMap, vehicle: &Vehicle, connector: usize) -> Found {
    let network = map.network();
    let path = &network.connectors[connector];
    let (from, to) = (&network.lanes[path.from as usize].centre, &network.lanes[path.to as usize].centre);
    let (p_in, d_in) = (from[from.len() - 1], unit(sub(from[from.len() - 1], from[from.len() - 2])));
    let (p_out, d_out) = (to[0], unit(sub(to[1], to[0])));
    let is_straight = dot(d_in, d_out).clamp(-1.0, 1.0).acos() < 1.0 * DEG;
    let all = candidates(vehicle, is_straight);
    let ways = |c: &(f32, f32, f32)| {
        way(
            add(p_in, scale(right(d_in), c.0)),
            d_in,
            add(p_out, scale(right(d_out), c.1)),
            d_out,
            c.2,
            vehicle.body.front,
            vehicle.rear_reach(),
        )
    };
    let found = |class: u8, c: &(f32, f32, f32), driven: Driven| Found {
        class,
        offset_in: c.0,
        offset_out: c.1,
        radius: c.2,
        driven,
    };
    let better = |best: &Option<Found>, driven: &Driven| best.is_none_or(|b| driven.overshoot() < b.driven.overshoot());
    let mut across: Option<Found> = None;
    let mut best: Option<Found> = None;
    for c in &all {
        let points = ways(c);
        let coarse = drive(map, vehicle, &points, COARSE, false);
        if coarse.fault() || (coarse.other_line && across.is_some()) {
            continue;
        }
        let fine = drive(map, vehicle, &points, 1, true);
        if fine.fault() {
            if better(&best, &fine) {
                best = Some(found(2, c, fine));
            }
            continue;
        }
        if !fine.other_line {
            return found(0, c, fine);
        }
        across.get_or_insert(found(1, c, fine));
    }
    if let Some(found) = across {
        return found;
    }
    // No clean way: the least overshoot among the ways searched, judged every fourth pose.
    for c in &all {
        let driven = drive(map, vehicle, &ways(c), COARSE, true);
        if driven.fault() && better(&best, &driven) {
            best = Some(found(2, c, driven));
        }
    }
    best.expect("a way with a fault, where none is clean")
}

/// A recorded drive of the district: its rows (tick, x, z, heading in degrees) and the outline faults the simulation
/// recorded (tick, kind).
struct Recorded {
    name: String,
    rows: Vec<(u64, f32, f32, f32)>,
    faults: Vec<(u64, String)>,
}

fn recorded() -> Vec<Recorded> {
    let raw = std::env::var("BASELINE_RAW").expect("BASELINE_RAW names the folder of the recorded drives' output");
    let mut drives = Vec::new();
    let mut scenarios: Vec<_> = std::fs::read_dir("../../data/scenarios")
        .expect("the scenarios' folder")
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "toml"))
        .collect();
    scenarios.sort();
    for scenario in scenarios {
        let text = std::fs::read_to_string(&scenario).unwrap();
        if !text.lines().any(|line| line.trim() == "world = \"district\"") {
            continue;
        }
        let name = scenario.file_stem().unwrap().to_string_lossy().to_string();
        let output = std::fs::read_to_string(format!("{raw}/{name}.csv")).expect("the drive's output");
        let (mut rows, mut faults) = (Vec::new(), Vec::new());
        for line in output.lines() {
            if let Some(rest) = line.strip_prefix("# fault ") {
                let field = |key: &str| {
                    rest.split_whitespace()
                        .find_map(|part| part.strip_prefix(key))
                        .unwrap()
                        .to_string()
                };
                let kind = field("kind=");
                if kind == "left_carriageway" || kind == "solid_line_crossed" {
                    faults.push((field("tick=").parse().unwrap(), kind));
                }
            } else if !line.starts_with('#') && !line.starts_with("tick") && !line.trim().is_empty() {
                let cells: Vec<&str> = line.split(',').collect();
                rows.push((
                    cells[0].parse().unwrap(),
                    cells[1].parse().unwrap(),
                    cells[3].parse().unwrap(),
                    cells[4].parse().unwrap(),
                ));
            }
        }
        drives.push(Recorded { name, rows, faults });
    }
    drives
}

/// The sedan's outline from a recorded row: the centre of mass, the heading (0 faces -z, positive to the right), and
/// the box centred between the axles (`vehicle/mod.rs`, `body_box_vectors`), so its rear axle is 1.62 m behind the
/// centre of mass (wheelbase 2.70 m, 60 % of the load in front).
fn recorded_outline(x: f32, z: f32, heading_deg: f32) -> [Point; 4] {
    let (sin, cos) = (heading_deg * DEG).sin_cos();
    let forward = [sin, -cos];
    outline(sub([x, z], scale(forward, 1.62)), forward, &vehicles()[0].body)
}

/// DC: the program's two tests over the recorded drives, against the faults the simulation recorded. Returns the
/// junction paths each drive took with no outline fault, and whether the calibration holds.
fn calibrate(map: &RoadMap, drives: &[Recorded]) -> (BTreeSet<usize>, bool) {
    let network = map.network();
    let mut taken = BTreeSet::new();
    let mut holds = true;
    println!("\nDC, the two tests over the recorded drives of the district:");
    for drive in drives {
        let mut came_from = None;
        let (mut off, mut solid) = (false, false);
        let mut raised: Vec<(u64, String)> = Vec::new();
        // The lanes the middle was on, in order, with the tick it came onto each.
        let mut lanes: Vec<(u32, u64)> = Vec::new();
        for (tick, x, z, heading) in &drive.rows {
            let corners = recorded_outline(*x, *z, *heading);
            if let Some(Link::Lane(lane)) = map.locate_lane(middle(&corners)).map(|at| at.on)
                && lanes.last().is_none_or(|(last, _)| *last != lane)
            {
                lanes.push((lane, *tick));
            }
            let seen = see(map, &corners, &mut came_from, true);
            if seen.off && !off {
                raised.push((*tick, "left_carriageway".to_string()));
            }
            off = if off { seen.off_held } else { seen.off };
            if seen.solid && !solid {
                raised.push((*tick, "solid_line_crossed".to_string()));
            }
            solid = if solid { seen.solid_held } else { seen.solid };
        }
        let same = raised.len() == drive.faults.len()
            && raised
                .iter()
                .zip(&drive.faults)
                .all(|((tick, kind), (t, k))| kind == k && tick.abs_diff(*t) <= 3);
        holds &= same;
        println!(
            "  {:<28} {:>6} rows; recorded {:?}; the program's tests {:?}  {}",
            drive.name,
            drive.rows.len(),
            drive.faults,
            raised,
            if same { "ok" } else { "DIFFERENT" }
        );
        for pair in lanes.windows(2) {
            let ((from, _), (to, entered)) = (pair[0], pair[1]);
            let Some(connector) = network
                .connectors
                .iter()
                .position(|path| path.from == from && path.to == to)
            else {
                continue;
            };
            // Taken clean: no outline fault from 10 s before the middle was on the lane beyond until 5 s after.
            if !drive
                .faults
                .iter()
                .any(|(tick, _)| tick + 600 >= entered && *tick <= entered + 300)
            {
                taken.insert(connector);
            }
        }
    }
    (taken, holds)
}

#[test]
fn swept_path() {
    let preset = std::fs::read_to_string("../../data/rules/presets/default.toml").unwrap();
    assert!(preset.contains("touch_margin_m = 0.02") && preset.contains("release_margin_m = 0.10"));
    let description = std::fs::read_to_string("../../data/worlds/district.toml").unwrap();
    let network = district_gen::generate_from_toml(&description).unwrap();
    let map = RoadMap::new(network).unwrap();
    let network = map.network();
    println!(
        "\nThe district measurement of T-2151 (README.md): {} lanes, {} junction paths in {} junctions, fingerprint {:016x}",
        network.lanes.len(),
        network.connectors.len(),
        network.junctions.len(),
        map.fingerprint()
    );
    let mut sides: BTreeMap<String, usize> = BTreeMap::new();
    let mut one_sided = 0;
    for lane in &network.lanes {
        for (left, side) in [(true, lane.left), (false, lane.right)] {
            let beyond = match side.beyond {
                Beyond::Kerb => "the kerb",
                Beyond::Lane { same_direction: true, .. } => "a lane the same way",
                Beyond::Lane { same_direction: false, .. } => "a lane the other way",
                Beyond::Median => "a median",
            };
            *sides.entry(format!("{:?} to {beyond}", side.line)).or_default() += 1;
            // The same line seen from the lane beyond it: going the same way its other side, the other way the same.
            if let Beyond::Lane { lane: other, same_direction } = side.beyond {
                let other = &network.lanes[other as usize];
                let facing = if same_direction != left { other.left } else { other.right };
                one_sided += (facing.line != side.line) as usize;
            }
        }
    }
    println!("lane sides: {sides:?}; lines that differ by the side they are seen from: {one_sided}");
    println!(
        "lane widths: {:?}; lane lengths, shortest three: {:?}",
        network.lanes.iter().map(|lane| format!("{:.2}", lane.width)).collect::<BTreeSet<_>>(),
        {
            let mut lengths: Vec<f32> = (0..network.lanes.len()).map(|id| map.length(Link::Lane(id as u32))).collect();
            lengths.sort_by(f32::total_cmp);
            lengths.into_iter().take(3).collect::<Vec<_>>()
        }
    );

    let drives = recorded();
    let (taken, holds) = calibrate(&map, &drives);
    println!(
        "DC {}: junction paths the recorded drives took with no outline fault: {:?}",
        if holds { "HOLDS" } else { "FAILS" },
        taken
    );

    let route: BTreeSet<usize> = network
        .routes
        .iter()
        .flat_map(|route| route.path.iter())
        .filter_map(|link| match link {
            Link::Connector(id) => Some(*id as usize),
            Link::Lane(_) => None,
        })
        .collect();
    let name = |lane: u32| network.streets[network.lanes[lane as usize].street as usize].clone();
    // Threads: `SWEPT_THREADS` when it names a number, else all but two of the machine's.
    let workers = std::env::var("SWEPT_THREADS")
        .ok()
        .and_then(|text| text.parse::<usize>().ok())
        .filter(|n| *n > 0)
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(4, |n| n.get().saturating_sub(2).max(1)));
    let mut table = Vec::new();
    for vehicle in vehicles() {
        let started = std::time::Instant::now();
        let paths: Vec<usize> = (0..network.connectors.len()).collect();
        let mut found: Vec<Option<Found>> = vec![None; paths.len()];
        std::thread::scope(|scope| {
            let handles: Vec<_> = (0..workers)
                .map(|worker| {
                    let (map, vehicle, paths) = (&map, &vehicle, &paths);
                    scope.spawn(move || {
                        paths
                            .iter()
                            .filter(|c| **c % workers == worker)
                            .map(|c| (*c, search(map, vehicle, *c)))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            for handle in handles {
                for (c, result) in handle.join().unwrap() {
                    found[c] = Some(result);
                }
            }
        });
        let found: Vec<Found> = found.into_iter().map(|f| f.expect("every path searched")).collect();
        let count = |class: u8, turn: Option<Turn>| {
            found
                .iter()
                .zip(&network.connectors)
                .filter(|(f, path)| f.class == class && turn.is_none_or(|t| path.turn == t))
                .count()
        };
        println!(
            "\n{} {} (wheelbase {} m, lock {} degrees, tightest arc of the rear axles' middle {:.2} m): searched in {:.0} s on {workers} threads",
            vehicle.id,
            vehicle.name,
            vehicle.wheelbase,
            vehicle.lock_deg,
            vehicle.tightest(),
            started.elapsed().as_secs_f32()
        );
        println!(
            "  of {} paths: {} clean in its own lanes, {} clean across a line that is not solid, {} with no clean way found",
            found.len(),
            count(0, None),
            count(1, None),
            count(2, None)
        );
        for turn in [Turn::Straight, Turn::Left, Turn::Right] {
            println!(
                "    {:?}: {} / {} / {}",
                turn,
                count(0, Some(turn)),
                count(1, Some(turn)),
                count(2, Some(turn))
            );
        }
        if vehicle.trailer.is_some() {
            let widest = found.iter().filter(|f| f.class < 2).map(|f| f.driven.hitch_deg).fold(0.0f32, f32::max);
            println!("  the largest angle at the hitch on a clean way: {widest:.0} degrees");
        }
        for (c, f) in found.iter().enumerate().filter(|(_, f)| f.class == 2) {
            let path = &network.connectors[c];
            println!(
                "    no clean way: path {c} ({} to {}, {:?}{}): least overshoot found {:.2} m ({}), arriving {:+.2} m and leaving {:+.2} m right of the lane's middle on an arc of {:.1} m",
                name(path.from),
                name(path.to),
                path.turn,
                if route.contains(&c) { ", on the route" } else { "" },
                f.driven.overshoot(),
                match (f.driven.off, f.driven.solid) {
                    (true, true) => "off the carriageway and across a solid line",
                    (true, false) => "off the carriageway",
                    _ => "across a solid line",
                },
                f.offset_in,
                f.offset_out,
                f.radius
            );
        }
        // Added after the first run (README.md), recorded only: which paths need a line crossed, and how the two
        // lanes of each lie to one another.
        if std::env::var_os("SWEPT_DETAIL").is_some() {
            for (c, f) in found.iter().enumerate().filter(|(_, f)| f.class == 1) {
                let path = &network.connectors[c];
                let (from, to) = (&network.lanes[path.from as usize].centre, &network.lanes[path.to as usize].centre);
                let (p_in, d_in) = (from[from.len() - 1], unit(sub(from[from.len() - 1], from[from.len() - 2])));
                let gap = sub(to[0], p_in);
                println!(
                    "    across a line that is not solid: path {c} ({} to {}, {:?}{}): the lane it joins begins {:.2} m on and {:+.2} m to the right of the lane it leaves; arriving {:+.2} m and leaving {:+.2} m right of the lane's middle on an arc of {:.1} m",
                    name(path.from),
                    name(path.to),
                    path.turn,
                    if route.contains(&c) { ", on the route" } else { "" },
                    dot(gap, d_in),
                    dot(gap, right(d_in)),
                    f.offset_in,
                    f.offset_out,
                    f.radius
                );
            }
        }
        let on_route = |class: u8| route.iter().filter(|c| found[**c].class == class).count();
        println!(
            "  the route's {} paths: {} / {} / {}",
            route.len(),
            on_route(0),
            on_route(1),
            on_route(2)
        );
        if vehicle.id == "D0" {
            let missed: Vec<&usize> = taken.iter().filter(|c| found[**c].class == 2).collect();
            println!(
                "  D0 {}: paths a recorded drive took clean for which the search found no clean way: {:?}",
                if missed.is_empty() { "HOLDS" } else { "FAILS" },
                missed
            );
        }
        table.push((vehicle, count(0, None), count(1, None), count(2, None), on_route(2)));
    }
    println!("\n| | vehicle | clean in its own lanes | clean across a line that is not solid | no clean way found | of those on the route |");
    println!("|---|---|---|---|---|---|");
    for (vehicle, own, across, none, route_none) in table {
        println!("| {} | {} | {own} | {across} | {none} | {route_none} |", vehicle.id, vehicle.name);
    }
}
