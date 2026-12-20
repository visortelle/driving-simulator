//! Records the district's drives, `data/scenarios/district-*.toml`: a scripted driver takes the simulated car along a
//! planned path through the district (`data/worlds/district.toml`, generated here as `./run.sh` does). It follows the
//! path's centre line by pure pursuit, holds the speed to a profile that slows for turns and stops where the plan
//! says (at a stop sign, at a red light until green, at the end), and signals and looks as a careful driver does,
//! except for the one mistake each drive is made for. Each scenario file gets the inputs held five ticks each. The
//! simulation is deterministic, so the file replays exactly this drive, and `--check` then holds it to the faults the
//! plan intends; the recorder refuses to write a drive that raised others. Run from the driving-simulator folder:
//!   cargo run -p sim-server --example record_district [<drive> ...]
//! which writes the drives named (`contact` for `district-contact.toml`), or every drive if none is named.
//! The fault drives start near their place, from the start files in `data/scenarios/starts/` (free driving in the
//! district from another start); the clean drive follows the route "tour" of the exercise `district_route`. A drive
//! among the other drivers (`data/traffic/default.toml`, with the drive's traffic seed) sees none of them, but for
//! the one below: the scripted driver follows its plan whatever they do, so the seed decides who is where. A contact with another
//! vehicle ends the drive under the shipped preset; the driver then brakes, stands a second, and backs off a metre
//! without a look behind, a mistake that only a drive going on after the contact would judge.
//! One drive watches the other drivers (T-2101): the route in traffic, `route-traffic-clean`, whose driver keeps a gap
//! to the vehicle ahead on its path and, where the route gives way, stands at the line until the junction is clear. It
//! is recorded with the first traffic seed from 1 up with which it drives clean and finishes; with none up to 50,
//! nothing is written and each seed's faults are printed.

use std::fmt::Write as _;
use std::sync::Arc;

use sim_core::road_network::{Beyond, Line, Link, Point, RoadMap, StopKind, Turn};
use sim_core::{
    Exercise, FaultKind, Indicator, Input, Light, Look, Presses, Profile, Rules, Sim, SimConfig,
    TrafficConfig, TrafficSetup, VehicleParams, WorldConfig,
};

/// Inputs change every this many ticks.
const HOLD: u64 = 5;
/// The comfortable deceleration the speed profile plans with, m/s².
const DECELERATION: f32 = 1.5;
/// Where a stop puts the car's centre before a stop line: the front then stands about a metre before it.
const STOP_BACK_M: f32 = 3.4;
/// Speed through a turn, km/h.
const TURN_KMH: f32 = 13.0;
/// How far a turn's path is held toward the outside of the turn, so the inner side of the car clears the kerb.
const WIDE_M: f32 = 0.5;
/// After a contact: how long the driver stands braked before backing off, how far it backs off, and the throttle.
const STAND_AFTER_CONTACT: u64 = 60;
const BACK_OFF_M: f32 = 1.0;
const BACK_OFF_THROTTLE: f32 = 0.15;
/// A driver that watches the other drivers (T-2101): how far along its path it looks for a vehicle to follow, how
/// near the path that vehicle's centre must be, and how far behind the vehicle's back it plans to stop.
const FOLLOW_AHEAD_M: f32 = 60.0;
const FOLLOW_SIDE_M: f32 = 1.5;
const FOLLOW_GAP_M: f32 = 2.0;
/// Where its route gives way, it goes once no other driver is in the junction or would reach it within this, s.
const CLEAR_S: f32 = 5.0;
/// The traffic seeds the route in traffic is tried with, in order; the first clean, finished drive is written.
const TRAFFIC_SEEDS: std::ops::RangeInclusive<u64> = 1..=50;
const DATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");

#[derive(Clone, Copy, Debug)]
enum Hold {
    /// Stand this many ticks, then go.
    Ticks(u64),
    /// Stop unless the group shows green (and go on when it does); once too close to stop, go on.
    Green(u32),
    /// Stand at least this many ticks, then go once the junction is clear: no other driver inside its area, and none
    /// that would reach it within `CLEAR_S`. Only for a driver that watches the other drivers (T-2101).
    Clear(u64, u32),
}

#[derive(Clone, Copy, Debug)]
enum Action {
    Press(Presses),
    /// Look this way for this many ticks.
    Look(Look, u64),
    /// Have the indicator show this side, or nothing: a press only if it shows otherwise (T-2183). A drive uses
    /// these or indicator presses, never both in one decision.
    Indicate(Indicator),
}

/// The path to follow: points about a metre apart, each with the speed allowed there (km/h); stops and actions at
/// point indices.
#[derive(Default)]
struct Path {
    points: Vec<Point>,
    caps: Vec<f32>,
    stops: Vec<(usize, Hold)>,
    actions: Vec<(usize, Action)>,
}

/// Builds a path along the network's lanes and junction paths.
struct Builder<'a> {
    map: &'a RoadMap,
    path: Path,
    /// The lane followed, how far along it the path has come, and the path's offset to the right of its centre.
    lane: u32,
    s: f32,
    offset: f32,
    kmh: f32,
}

impl<'a> Builder<'a> {
    fn start(map: &'a RoadMap, at: Point, kmh: f32) -> Builder<'a> {
        let location = map.locate_lane(at).expect("the start is in a lane");
        let Link::Lane(lane) = location.on else {
            unreachable!()
        };
        let mut builder = Builder {
            map,
            path: Path::default(),
            lane,
            s: location.s,
            offset: 0.0,
            kmh,
        };
        builder.point(at);
        builder
    }

    /// Standing at `at`, off the lanes, before the start of `lane`: straight on to it.
    fn start_before(map: &'a RoadMap, at: Point, lane: u32, kmh: f32) -> Builder<'a> {
        let mut builder = Builder {
            map,
            path: Path::default(),
            lane,
            s: 0.0,
            offset: 0.0,
            kmh,
        };
        builder.point(at);
        builder.line_to(map.network().lanes[lane as usize].centre[0]);
        builder
    }

    fn point(&mut self, p: Point) {
        self.path.points.push(p);
        self.path.caps.push(self.kmh);
    }

    fn length(&self) -> f32 {
        self.map.length(Link::Lane(self.lane))
    }

    /// Along the lane (and its plain continuations) for `metres`, the offset changing evenly to `offset_to`.
    fn along(&mut self, metres: f32, offset_to: f32) -> &mut Self {
        let (from, mut done) = (self.offset, 0.0);
        while done < metres - 1e-3 {
            let step = (metres - done).min(1.0);
            done += step;
            self.s += step;
            if self.s > self.length() {
                let network = self.map.network();
                let next =
                    network.lanes[self.lane as usize]
                        .next
                        .iter()
                        .find_map(|link| match link {
                            Link::Lane(next) => Some(*next),
                            Link::Connector(_) => None,
                        });
                match next {
                    Some(next) => {
                        self.s -= self.length();
                        self.lane = next;
                    }
                    None => {
                        self.s = self.length();
                        done = metres;
                    }
                }
            }
            self.offset = from + (offset_to - from) * (done / metres).min(1.0);
            let (p, d) = self.map.point_at(Link::Lane(self.lane), self.s);
            self.point([p[0] - d[1] * self.offset, p[1] + d[0] * self.offset]);
        }
        self
    }

    /// Along the lane to `before` metres before its end.
    fn until_end(&mut self, before: f32) -> &mut Self {
        let metres = (self.length() - before - self.s).max(0.0);
        self.along(metres, self.offset)
    }

    /// Into the lane beside on `left` (the same way), sideways over `metres` along the road.
    fn change_lane(&mut self, left: bool, metres: f32) -> &mut Self {
        let lane = &self.map.network().lanes[self.lane as usize];
        let side = if left { lane.left } else { lane.right };
        let Beyond::Lane {
            lane: beside,
            same_direction: true,
        } = side.beyond
        else {
            panic!("no lane beside lane {} on that side", self.lane)
        };
        assert_eq!(side.line, Line::Broken, "a lane change over a solid line");
        let width = lane.width;
        self.along(metres, if left { -width } else { width });
        self.lane = beside;
        self.offset = 0.0;
        self
    }

    /// Through the junction ahead on its path from this lane with `turn`, at `kmh`: the rest of the lane moving
    /// toward the outside of the turn, the path held there, and the next lane starting there.
    fn through(&mut self, turn: Turn, kmh: f32) -> &mut Self {
        let network = self.map.network();
        // On along plain continuations to the lane the path leaves from.
        while !network
            .connectors
            .iter()
            .any(|path| path.from == self.lane && path.turn == turn)
        {
            let (lane, room) = (self.lane, self.length() - self.s);
            self.along(room + 0.5, self.offset);
            assert_ne!(self.lane, lane, "lane {lane} has no path {turn:?}");
        }
        let path = network
            .connectors
            .iter()
            .find(|path| path.from == self.lane && path.turn == turn)
            .unwrap_or_else(|| panic!("lane {} has no path {turn:?}", self.lane));
        let shift = -side(&path.centre) * WIDE_M;
        let room = self.length() - self.s;
        self.along(room, shift);
        let saved = self.kmh;
        self.kmh = kmh;
        for pair in path.centre.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let length = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
            let d = [(b[0] - a[0]) / length, (b[1] - a[1]) / length];
            self.point([b[0] - d[1] * shift, b[1] + d[0] * shift]);
        }
        self.kmh = saved;
        self.lane = path.to;
        self.s = 0.0;
        self.offset = shift;
        self
    }

    /// A turn of the driver's own, where the network has no path: the rest of the lane, then an arc from its end
    /// (leaving along the lane) to `to`, arriving along `along`, at `kmh`; held `wide` metres toward the outside
    /// like `through` (none into a lane too narrow for it).
    fn arc(&mut self, to: Point, along: Point, kmh: f32, wide: f32) -> &mut Self {
        let (_, t_in) = self.map.point_at(Link::Lane(self.lane), self.s);
        let turning = -t_in[1] * along[0] + t_in[0] * along[1];
        let shift = -turning.signum() * wide;
        let room = self.length() - self.s;
        self.along(room, shift);
        self.offset = shift;
        let to = [to[0] - along[1] * shift, to[1] + along[0] * shift];
        let p = *self.path.points.last().unwrap();
        let corner = if t_in[1].abs() < 0.5 {
            [to[0], p[1]]
        } else {
            [p[0], to[1]]
        };
        let a = (corner[0] - p[0]) * t_in[0] + (corner[1] - p[1]) * t_in[1];
        let b = (to[0] - corner[0]) * along[0] + (to[1] - corner[1]) * along[1];
        let k = 0.5523;
        let p1 = [p[0] + t_in[0] * k * a, p[1] + t_in[1] * k * a];
        let p2 = [to[0] - along[0] * k * b, to[1] - along[1] * k * b];
        let saved = self.kmh;
        self.kmh = kmh;
        for i in 1..=12 {
            let t = i as f32 / 12.0;
            let r = 1.0 - t;
            let w = [r * r * r, 3.0 * r * r * t, 3.0 * r * t * t, t * t * t];
            let x = w[0] * p[0] + w[1] * p1[0] + w[2] * p2[0] + w[3] * to[0];
            let z = w[0] * p[1] + w[1] * p1[1] + w[2] * p2[1] + w[3] * to[1];
            self.point([x, z]);
        }
        self.kmh = saved;
        self
    }

    /// Straight on to `to`, off the lanes.
    fn line_to(&mut self, to: Point) -> &mut Self {
        let p = *self.path.points.last().unwrap();
        let length = ((to[0] - p[0]).powi(2) + (to[1] - p[1]).powi(2)).sqrt();
        let steps = length.ceil().max(1.0) as usize;
        for i in 1..=steps {
            let t = i as f32 / steps as f32;
            self.point([p[0] + (to[0] - p[0]) * t, p[1] + (to[1] - p[1]) * t]);
        }
        self
    }

    /// Continue in the lane whose start is here (after an arc of the driver's own, still held to its side).
    fn onto(&mut self, lane: u32) -> &mut Self {
        self.lane = lane;
        self.s = 0.0;
        self
    }

    fn speed(&mut self, kmh: f32) -> &mut Self {
        self.kmh = kmh;
        self
    }

    fn stop(&mut self, hold: Hold) -> &mut Self {
        self.path.stops.push((self.path.points.len() - 1, hold));
        self
    }

    /// An action at the next point the path will have (after a stop: once the car moves on from it).
    fn act_next(&mut self, action: Action) -> &mut Self {
        self.path.actions.push((self.path.points.len(), action));
        self
    }

    /// An action where the path has come to, or `back` metres before it.
    fn act(&mut self, back: f32, action: Action) -> &mut Self {
        let mut at = self.path.points.len() - 1;
        let mut gone = 0.0;
        while at > 0 && gone < back {
            let (p, q) = (self.path.points[at - 1], self.path.points[at]);
            gone += ((q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2)).sqrt();
            at -= 1;
        }
        self.path.actions.push((at, action));
        self
    }
}

/// What the driver does in one plan: where it starts, how long it waits there, the path, what it should raise.
struct Plan {
    name: &'static str,
    about: &'static str,
    exercise: &'static str,
    /// Ticks standing (in D, the brake held) before moving off; the looks for moving off come just before.
    wait: u64,
    path: Path,
    faults: Vec<&'static str>,
    finished: bool,
    /// Among the other drivers, with this traffic seed; or alone on the streets.
    traffic: Option<u64>,
    /// Whether the driver watches the other drivers (T-2101): it keeps a gap to the vehicle ahead on its path and,
    /// where it gives way, stands until the junction is clear; its traffic seed is searched (`record_in_traffic`).
    /// Every other driver follows its plan whatever the others do.
    watches_traffic: bool,
}

/// The driver's state between decisions.
struct Driver {
    progress: usize,
    next_stop: usize,
    stood: u64,
    look: Look,
    look_until: u64,
    next_action: usize,
    integral: f32,
}

fn main() {
    let text = std::fs::read_to_string(format!("{DATA}/worlds/district.toml")).unwrap();
    let map = Arc::new(RoadMap::new(district_gen::generate_from_toml(&text).unwrap()).unwrap());
    let plans = plans(&map);
    let named: Vec<String> = std::env::args().skip(1).collect();
    if let Some(unknown) = named
        .iter()
        .find(|name| !plans.iter().any(|plan| plan.name == name.as_str()))
    {
        println!("no drive is called {unknown:?}");
        std::process::exit(1);
    }
    let mut failed = false;
    for plan in plans
        .into_iter()
        .filter(|plan| named.is_empty() || named.iter().any(|name| name == plan.name))
    {
        let mut plan = plan;
        let recorded = if plan.watches_traffic {
            record_in_traffic(&map, &mut plan)
        } else {
            record(&map, &plan)
        };
        match recorded {
            Ok(summary) => println!("{}: {summary}", plan.name),
            Err(error) => {
                println!("{}: NOT WRITTEN, {error}", plan.name);
                failed = true;
            }
        }
    }
    if failed {
        std::process::exit(1);
    }
}

/// The drives: one per fault of the streets, and the clean route; T-2101: the clean route in traffic too.
fn plans(map: &RoadMap) -> Vec<Plan> {
    let network = map.network();
    let mut plans = Vec::new();
    let east = [1.0, 0.0];
    let left_mirror = Action::Look(Look::LeftMirror, 30);
    let right_mirror = Action::Look(Look::RightMirror, 30);
    let indicate_right = Action::Press(Presses::INDICATE_RIGHT);

    // Through the lights on red: the main road's straight groups are red from 28 s to 77 s of each 77 s cycle.
    let mut b = Builder::start(map, [4.875, -310.0], 40.0);
    b.through(Turn::Straight, 40.0)
        .along(20.0, 0.0)
        .stop(Hold::Ticks(60));
    plans.push(Plan {
        name: "red-light",
        about: "waits 27 s at the start, then drives north in the outer lane through the lights at Cross street, which are red by then",
        exercise: "starts/main-road-310-outer.toml",
        wait: 1620,
        path: b.path,
        faults: vec!["red_light"],
        finished: false,
        traffic: None,
        watches_traffic: false,
    });

    // Past the stop sign of South street without stopping.
    let mut b = Builder::start(map, [-100.0, -198.375], 25.0);
    b.through(Turn::Straight, 25.0)
        .along(30.0, 0.0)
        .stop(Hold::Ticks(60));
    plans.push(Plan {
        name: "stop-sign",
        about: "drives east along South street over the stop line at the main road without stopping, and straight on",
        exercise: "starts/south-street-100.toml",
        wait: 0,
        path: b.path,
        faults: vec!["stop_sign_not_stopped"],
        finished: false,
        traffic: None,
        watches_traffic: false,
    });

    // Over the main road's limit.
    let mut b = Builder::start(map, [4.875, -215.0], 66.0);
    b.through(Turn::Straight, 66.0)
        .along(40.0, 0.0)
        .speed(30.0)
        .along(30.0, 0.0)
        .stop(Hold::Ticks(60));
    plans.push(Plan {
        name: "speeding",
        about: "drives north on the main road at about 66 km/h where the limit is 50 (and 3 more allowed) for several seconds, through the lights on green, then slows and stops",
        exercise: "starts/main-road-215-outer.toml",
        wait: 0,
        path: b.path,
        faults: vec!["speeding"],
        finished: false,
        traffic: None,
        watches_traffic: false,
    });

    // Over the solid centre line.
    let mut b = Builder::start(map, [1.625, -215.0], 35.0);
    b.along(20.0, 0.0)
        .along(10.0, -1.0)
        .along(10.0, -1.0)
        .along(10.0, 0.0)
        .along(40.0, 0.0)
        .stop(Hold::Ticks(60));
    plans.push(Plan {
        name: "solid-line",
        about: "drives north in the main road's inner lane and drifts a metre left, over the solid centre line, and back",
        exercise: "starts/main-road-215-inner.toml",
        wait: 0,
        path: b.path,
        faults: vec!["solid_line_crossed"],
        finished: false,
        traffic: None,
        watches_traffic: false,
    });

    // On the wrong side of a side street.
    let south = locate(map, [-100.0, -198.375]);
    assert_eq!(
        network.lanes[south as usize].left.line,
        Line::Broken,
        "South street's centre line is broken"
    );
    let mut b = Builder::start(map, [-100.0, -198.375], 25.0);
    b.along(10.0, 0.0)
        .along(10.0, -3.25)
        .along(25.0, -3.25)
        .along(10.0, 0.0)
        .along(15.0, 0.0)
        .stop(Hold::Ticks(60));
    plans.push(Plan {
        name: "wrong-way",
        about: "drives east along South street, moves over the broken centre line into the westbound lane, drives on in it for 25 m against its direction, and moves back",
        exercise: "starts/south-street-100.toml",
        wait: 0,
        path: b.path,
        faults: vec!["wrong_way"],
        finished: false,
        traffic: None,
        watches_traffic: false,
    });

    // Into the one-way Mill lane at its end.
    let mill = network
        .lanes
        .iter()
        .position(|lane| lane.no_entry)
        .expect("Mill lane is one way") as u32;
    let mill_end = *network.lanes[mill as usize].centre.last().unwrap();
    let mut b = Builder::start(map, [-151.625, -540.0], 25.0);
    b.act(0.0, Action::Press(Presses::INDICATE_LEFT))
        .until_end(15.0)
        .speed(TURN_KMH)
        .until_end(8.0)
        .act(0.0, left_mirror)
        .arc([mill_end[0] - 4.0, mill_end[1]], east, 8.0, 0.0)
        .line_to([mill_end[0] + 25.0, mill_end[1]])
        .stop(Hold::Ticks(60));
    plans.push(Plan {
        name: "no-entry",
        about: "drives south along West street and turns left into Mill lane at its far end, past the no-entry sign, against its one way",
        exercise: "starts/west-street-540-south.toml",
        wait: 0,
        path: b.path,
        faults: vec!["no_entry"],
        finished: false,
        traffic: None,
        watches_traffic: false,
    });

    // Over the kerb.
    let mut b = Builder::start(map, [-100.0, -198.375], 25.0);
    b.along(10.0, 0.0)
        .along(8.0, 1.3)
        .along(6.0, 1.3)
        .along(8.0, 0.0)
        .along(20.0, 0.0)
        .stop(Hold::Ticks(60));
    plans.push(Plan {
        name: "kerb",
        about: "drives east along South street and drifts right until the right side of the car is over the kerb, and back",
        exercise: "starts/south-street-100.toml",
        wait: 0,
        path: b.path,
        faults: vec!["left_carriageway"],
        finished: false,
        traffic: None,
        watches_traffic: false,
    });

    // Right turn from the inner lane, at the stop junction where the main road has priority.
    let south_east = locate(map, [30.0, -198.375]);
    let south_east_start = network.lanes[south_east as usize].centre[0];
    for (name, about, lane_x, indicate, look, faults) in [
        (
            "wrong-lane",
            "turns right from the main road's inner lane (which leads straight on or left) into South street, indicating and looking in the right mirror",
            1.625,
            true,
            true,
            vec!["wrong_lane_for_turn"],
        ),
        (
            "no-indicator",
            "turns right from the main road's outer lane into South street, looking in the right mirror but without indicating",
            4.875,
            false,
            true,
            vec!["signal_turning"],
        ),
        (
            "no-mirror",
            "turns right from the main road's outer lane into South street, indicating but without the look in the right mirror",
            4.875,
            true,
            false,
            vec!["observation_turning"],
        ),
    ] {
        let mut b = Builder::start(map, [lane_x, -170.0], 25.0);
        if indicate {
            b.act(0.0, indicate_right);
        }
        b.until_end(15.0).speed(TURN_KMH).until_end(8.0);
        if look {
            b.act(0.0, right_mirror);
        }
        if lane_x > 3.0 {
            b.through(Turn::Right, TURN_KMH);
        } else {
            b.arc(south_east_start, east, TURN_KMH, WIDE_M)
                .onto(south_east);
        }
        b.speed(25.0).along(25.0, 0.0).stop(Hold::Ticks(60));
        plans.push(Plan {
            name,
            about,
            exercise: if lane_x > 3.0 {
                "starts/main-road-170-outer.toml"
            } else {
                "starts/main-road-170-inner.toml"
            },
            wait: 0,
            path: b.path,
            faults,
            finished: false,
            traffic: None,
            watches_traffic: false,
        });
    }

    // T-2183: from the main road's outer lane into the inner one, over the broken line between them, at 40 km/h: the
    // indicator 30 m before the move and the left mirror 5 m before it, each left out by one drive, and the indicator
    // off after it.
    for (name, about, indicate, look, faults) in [
        (
            "lane-change-clean",
            "drives north on the main road and moves from the outer lane into the inner one, indicating left and looking in the left mirror first, with the indicator off after it, and stops",
            true,
            true,
            vec![],
        ),
        (
            "lane-change-no-indicator",
            "drives north on the main road and moves from the outer lane into the inner one, looking in the left mirror but without indicating, and stops",
            false,
            true,
            vec!["signal_lane_change"],
        ),
        (
            "lane-change-no-mirror",
            "drives north on the main road and moves from the outer lane into the inner one, indicating left but without the look in the left mirror, and stops",
            true,
            false,
            vec!["observation_lane_change"],
        ),
    ] {
        let mut b = Builder::start(map, [4.875, -215.0], 40.0);
        b.along(15.0, 0.0);
        if indicate {
            b.act(0.0, Action::Indicate(Indicator::Left));
        }
        b.along(25.0, 0.0);
        if look {
            b.act(0.0, left_mirror);
        }
        b.along(5.0, 0.0)
            .change_lane(true, 30.0)
            .act(0.0, Action::Indicate(Indicator::Off))
            .along(30.0, 0.0)
            .stop(Hold::Ticks(60));
        plans.push(Plan {
            name,
            about,
            exercise: "starts/main-road-215-outer.toml",
            wait: 0,
            path: b.path,
            faults,
            finished: false,
            traffic: None,
            watches_traffic: false,
        });
    }

    plans.push(route_plan(map, left_mirror, right_mirror, false));

    // Into the back of the queue at the lights at Cross street, among the other drivers of traffic seed 7. The driver
    // stands on the training ground, in line with the main road's outer northbound lane and 25 m before it, so the
    // vehicles that arrive enter the lane ahead of it. It moves off 44 s in: the outer lane's first three arrivals,
    // all in the lane by then, stand at the red light from 47, 56 and 63 s, and the lights turn green at 77 s. At
    // 40 km/h it comes up behind the third and drives into its standing back without braking, 68 s in (tick 4089).
    // No fourth arrival has entered the lane when the drive ends.
    let outer = locate(map, [4.875, -160.0]);
    let mut b = Builder::start_before(map, [4.875, -125.0], outer, 40.0);
    b.through(Turn::Straight, 40.0)
        .through(Turn::Straight, 40.0)
        .along(20.0, 0.0)
        .stop(Hold::Ticks(60));
    plans.push(Plan {
        name: "contact",
        about: "drives up from the training ground and north on the main road among the other drivers, and runs into the back of the queue at the red light at Cross street without braking; then it brakes, stands a second, and backs off a metre without a look behind",
        exercise: "starts/training-ground-125-outer.toml",
        wait: 2560,
        path: b.path,
        faults: vec!["vehicle_contact"],
        finished: true,
        traffic: Some(7),
        watches_traffic: false,
    });

    // T-2101: the route again, among the other drivers, its driver watching them.
    plans.push(route_plan(map, left_mirror, right_mirror, true));
    plans
}

/// The route "tour" driven carefully: the indicator 45 m before each turn, the mirror on that side 10 m before,
/// slowing for turns, standing at the stop sign, waiting at the lights for green, and stopping at the end; before its
/// lane change (T-2183), the indicator 30 m before the move, the mirror on that side 5 m before, and the indicator off
/// after it unless the turn it leads to is to that side. With
/// `watches_traffic` (T-2101) the same among the other drivers: the driver also keeps a gap to the vehicle ahead (in
/// `decide`) and, where the route gives way (its stop sign; any give-way line), stands at the line until the
/// junction is clear.
fn route_plan(
    map: &RoadMap,
    left_mirror: Action,
    right_mirror: Action,
    watches_traffic: bool,
) -> Plan {
    let network = map.network();
    let route = network
        .routes
        .iter()
        .find(|route| route.name == "tour")
        .unwrap();
    let mut b = Builder::start(map, [4.875, -170.0], 40.0);
    for link in &route.path {
        let Link::Connector(id) = *link else {
            continue;
        };
        let path = &network.connectors[id as usize];
        let limit = network.lanes[b.lane as usize]
            .speed_limit_kmh
            .unwrap_or(50.0);
        b.speed((limit - 10.0).max(20.0));
        // The lane the path leaves from: this one, one it continues into, or one beside those.
        let mut chain = vec![b.lane];
        while let Some(next) = network.lanes[*chain.last().unwrap() as usize]
            .next
            .iter()
            .find_map(|link| match link {
                Link::Lane(next) => Some(*next),
                Link::Connector(_) => None,
            })
        {
            chain.push(next);
        }
        let turning = path.turn != Turn::Straight;
        let bend = network.junctions[path.junction as usize].kind
            == sim_core::road_network::JunctionKind::Bend;
        let signal = matches!((turning, bend), (true, false));
        let turn_to = if path.turn == Turn::Left {
            Indicator::Left
        } else {
            Indicator::Right
        };
        if !chain.contains(&path.from) {
            // Move over where the line allows it: on this stretch, ending 10 m before its end. T-2183: the indicator
            // toward the lane beside 30 m before the move and the mirror on that side 5 m before it, both kept within
            // the stretch before the move (so that the path and the order of the actions stay as they were); the
            // indicator off after the move, unless the turn ahead is to that side.
            let lane = &network.lanes[b.lane as usize];
            let left = matches!(
                lane.left.beyond,
                Beyond::Lane {
                    same_direction: true,
                    ..
                }
            );
            let (toward, mirror) = if left {
                (Indicator::Left, left_mirror)
            } else {
                (Indicator::Right, right_mirror)
            };
            let room = b.length() - b.s;
            let before = room - 40.0;
            let within = (before - 1.0).max(0.0);
            b.along(before, 0.0)
                .act(within.min(30.0), Action::Indicate(toward))
                .act(within.min(5.0), mirror)
                .change_lane(left, 30.0);
            if !(signal && turn_to == toward) {
                b.act(0.0, Action::Indicate(Indicator::Off));
            }
        }
        // Follow on to the lane the path leaves from.
        while b.lane != path.from {
            b.until_end(0.0);
            b.along(1.0, 0.0);
        }
        let room = b.length() - b.s;
        if signal {
            // An `Indicate`, not a press: the indicator may already show this side, from the lane change (T-2183).
            b.along((room - 45.0).max(0.0), 0.0)
                .act(0.0, Action::Indicate(turn_to));
        }
        let stop = network
            .stop_lines
            .iter()
            .find(|line| line.lane == path.from)
            .map(|line| line.kind);
        let mirror = if path.turn == Turn::Left {
            left_mirror
        } else {
            right_mirror
        };
        if turning || bend {
            b.until_end(15.0).speed(TURN_KMH);
        }
        match stop {
            Some(StopKind::Stop) => {
                let hold = if watches_traffic {
                    Hold::Clear(60, path.junction)
                } else {
                    Hold::Ticks(60)
                };
                b.until_end(STOP_BACK_M).stop(hold);
                if signal {
                    b.act_next(mirror);
                }
            }
            Some(StopKind::GiveWay) if watches_traffic => {
                b.until_end(STOP_BACK_M).stop(Hold::Clear(0, path.junction));
                if signal {
                    b.act_next(mirror);
                }
            }
            Some(StopKind::Signal(group)) => {
                b.until_end(STOP_BACK_M).stop(Hold::Green(group));
                if signal {
                    b.act_next(mirror);
                }
            }
            _ => {
                b.until_end(8.0);
                if signal {
                    b.act(0.0, mirror);
                }
            }
        }
        let through = if turning || bend { TURN_KMH } else { 30.0 };
        b.through(path.turn, through);
    }
    // To the end, 25 m along the last lane, and stop there.
    b.speed(25.0);
    let end = route.end_s;
    b.along((end - b.s).max(0.0), 0.0).stop(Hold::Ticks(90));
    Plan {
        name: if watches_traffic {
            "route-traffic-clean"
        } else {
            "route-clean"
        },
        about: if watches_traffic {
            "follows the route \"tour\" of the exercise district_route with care among the other drivers: indicating and looking before each turn and before its lane change, slowing for turns, keeping a gap to the vehicle ahead, standing at the stop sign until no other driver is in the junction or would reach it within 5 s, waiting at the lights for green, keeping to the limits, and stopping at the end"
        } else {
            "follows the route \"tour\" of the exercise district_route with care: indicating and looking before each turn and before its lane change, slowing for turns, standing at the stop sign, waiting at the lights for green, keeping to the limits, and stopping at the end"
        },
        exercise: "../exercises/district_route.toml",
        wait: 0,
        path: b.path,
        faults: Vec::new(),
        finished: true,
        traffic: None,
        watches_traffic,
    }
}

/// The way a path turns, from its first direction to its last: -1 left, 1 right, 0 straight on.
fn side(centre: &[Point]) -> f32 {
    let unit = |a: Point, b: Point| {
        let length = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
        [(b[0] - a[0]) / length, (b[1] - a[1]) / length]
    };
    let first = unit(centre[0], centre[1]);
    let last = unit(centre[centre.len() - 2], centre[centre.len() - 1]);
    // Right of travel, with x east and z south: (-z, x).
    let rightwards = -first[1] * last[0] + first[0] * last[1];
    if rightwards > 0.5 {
        1.0
    } else if rightwards < -0.5 {
        -1.0
    } else {
        0.0
    }
}

fn locate(map: &RoadMap, at: Point) -> u32 {
    match map.locate_lane(at).expect("in a lane").on {
        Link::Lane(lane) => lane,
        Link::Connector(_) => unreachable!(),
    }
}

/// Drives one plan and writes its scenario file; returns what the drive raised.
fn record(map: &Arc<RoadMap>, plan: &Plan) -> Result<String, String> {
    let read = |file: &str| std::fs::read_to_string(format!("{DATA}/scenarios/{file}")).unwrap();
    let profile = Profile::from_toml(&read("../rules/countries/generic-right.toml")).unwrap();
    let traffic = plan.traffic.map(|seed| TrafficSetup {
        config: TrafficConfig::from_toml(&read("../traffic/default.toml")).unwrap(),
        seed,
    });
    let config = SimConfig {
        vehicle: VehicleParams::from_toml(&read("../vehicles/sedan.toml")).unwrap(),
        exercise: Exercise::from_toml(&read(plan.exercise)).unwrap(),
        rules: Rules::from_toml(&read("../rules/presets/default.toml")).unwrap(),
        world: Some(WorldConfig {
            traffic,
            ..WorldConfig::new(map, profile)
        }),
    };
    // T-2101: a driver that watches the other drivers keeps its gap from where its car's front is.
    let watch = plan.watches_traffic.then(|| {
        let (centre, half) = sim_core::body_box(&config.vehicle);
        half[2] - centre[2]
    });
    let mut sim = Sim::new_on(config, 1, Some(map.clone())).unwrap();
    let path = &plan.path;
    let mut along = vec![0.0f32];
    for pair in path.points.windows(2) {
        let d = ((pair[1][0] - pair[0][0]).powi(2) + (pair[1][1] - pair[0][1]).powi(2)).sqrt();
        along.push(along.last().unwrap() + d);
    }
    let mut driver = Driver {
        progress: 0,
        next_stop: 0,
        stood: 0,
        look: Look::Ahead,
        look_until: 0,
        next_action: 0,
        integral: 0.0,
    };
    let mut entries = String::new();
    let mut held = (0.0f32, 1.0f32, 0.0f32, Look::CentreMirror);
    let moving_at = plan.wait + 80;
    let mut tick = 0u64;
    let mut done_at = None;
    // After a contact with another vehicle: its tick, and where the car stood when it began to back off.
    let mut contact: Option<(u64, Option<Point>)> = None;
    while tick < 30_000 {
        let mut presses = Presses::NONE;
        let mut next = held;
        if let Some((at, backing_from)) = contact.as_mut() {
            // The driver stops following its path: it brakes and stands, then backs off without a look behind.
            if tick.is_multiple_of(HOLD) {
                let view = sim.vehicle();
                let here = [view.position[0], view.position[2]];
                let stand = (0.0, 1.0, 0.0, Look::Ahead);
                match *backing_from {
                    None if tick >= *at + STAND_AFTER_CONTACT
                        && view.forward_speed.abs() < 0.05 =>
                    {
                        presses = Presses::REVERSE;
                        next = (BACK_OFF_THROTTLE, 0.0, 0.0, Look::Ahead);
                        *backing_from = Some(here);
                    }
                    None => next = stand,
                    Some(from) => {
                        let gone =
                            ((here[0] - from[0]).powi(2) + (here[1] - from[1]).powi(2)).sqrt();
                        if gone >= BACK_OFF_M {
                            next = stand;
                            done_at.get_or_insert(tick);
                        }
                    }
                }
            }
        } else if tick < moving_at {
            // Standing in D with the brake held: the centre mirror, then the left shoulder, just before moving off.
            let look = if tick + 40 >= moving_at {
                Look::LeftShoulder
            } else if tick + 80 >= moving_at {
                Look::CentreMirror
            } else {
                Look::Ahead
            };
            next = (0.0, 1.0, 0.0, look);
            if tick == 0 {
                presses = Presses::DRIVE;
            }
        } else if tick.is_multiple_of(HOLD) {
            let (control, pressed) = decide(&sim, path, &along, &mut driver, tick, watch);
            next = control;
            presses = pressed;
            if driver.next_stop >= path.stops.len() && done_at.is_none() {
                done_at = Some(tick);
            }
        }
        if tick == 0 || next != held || presses != Presses::NONE {
            held = next;
            entry(&mut entries, tick, held, presses);
        }
        let input = Input {
            look: held.3,
            presses,
            ..Input::from_fractions(held.0, held.1, held.2, false)
        };
        sim.step(input);
        tick += 1;
        if contact.is_none()
            && sim
                .faults()
                .iter()
                .any(|fault| fault.kind == FaultKind::VehicleContact)
        {
            contact = Some((tick, None));
        }
        if done_at.is_some_and(|at| tick >= at + 60) {
            break;
        }
    }
    let raised: Vec<&str> = sim.faults().iter().map(|f| f.kind.key()).collect();
    let finished = sim.attempt().finished_at.is_some();
    let summary = format!("{} ticks, faults {raised:?}, finished {finished}", tick);
    for fault in sim.faults() {
        let speeds = fault.speeds_kmh.map_or(String::new(), |[mine, other]| {
            format!(", at {mine:.1} km/h, the other at {other:.1} km/h")
        });
        eprintln!(
            "  {} {} at tick {} ({:.1}, {:.1}){speeds}",
            plan.name,
            fault.kind.key(),
            fault.tick,
            fault.position[0],
            fault.position[1]
        );
    }
    if done_at.is_none() {
        return Err(format!("did not reach the end of its path: {summary}"));
    }
    if raised != plan.faults || finished != plan.finished {
        return Err(format!(
            "meant to raise {:?} and finish {}, {summary}",
            plan.faults, plan.finished
        ));
    }
    let mut out = String::new();
    let expected: Vec<String> = plan.faults.iter().map(|f| format!("\"{f}\"")).collect();
    // T-2101: the route in traffic says in its first line which traffic seed it drives in, and why that one.
    let seed_note = match (plan.watches_traffic, plan.traffic) {
        (true, Some(seed)) => format!(
            " Among the other drivers of traffic seed {seed}, the first seed from 1 up with which this driver drives clean and finishes."
        ),
        _ => String::new(),
    };
    writeln!(
        out,
        "# Recorded drive in the district, \"{}\": a scripted driver {}.{seed_note}",
        plan.name, plan.about
    )
    .unwrap();
    writeln!(
        out,
        "# Before moving off, with the brake held in D: a look in the centre mirror, then over the left shoulder."
    )
    .unwrap();
    writeln!(out, "# Written by crates/sim-server/examples/record_district.rs (inputs held five ticks each); not edited by hand.").unwrap();
    writeln!(
        out,
        "# Run: sim-headless <this file> --check (on the pack ./run.sh generates)\n"
    )
    .unwrap();
    writeln!(out, "seed = 1").unwrap();
    writeln!(out, "vehicle = \"../vehicles/sedan.toml\"").unwrap();
    writeln!(out, "exercise = \"{}\"", plan.exercise).unwrap();
    writeln!(out, "rules = \"../rules/presets/default.toml\"").unwrap();
    writeln!(out, "world = \"district\"").unwrap();
    writeln!(out, "profile = \"../rules/countries/generic-right.toml\"").unwrap();
    if let Some(seed) = plan.traffic {
        writeln!(
            out,
            "traffic = {{ data = \"../traffic/default.toml\", seed = {seed} }}"
        )
        .unwrap();
    } else {
        writeln!(out, "traffic = \"none\"").unwrap();
    }
    writeln!(out, "ticks = {tick}").unwrap();
    writeln!(out, "expect_faults = [{}]", expected.join(", ")).unwrap();
    writeln!(out, "expect_finished = {}", plan.finished).unwrap();
    writeln!(out, "input = [").unwrap();
    out.push_str(&entries);
    writeln!(out, "]").unwrap();
    let file = format!("{DATA}/scenarios/district-{}.toml", plan.name);
    std::fs::write(&file, out).map_err(|e| format!("{file}: {e}"))?;
    Ok(summary)
}

/// T-2101: records a plan whose driver watches the other drivers with the first of `TRAFFIC_SEEDS` with which it
/// drives clean and finishes. Each seed that does not is printed with what it raised; nothing is written for it, and
/// nothing at all if no seed does.
fn record_in_traffic(map: &Arc<RoadMap>, plan: &mut Plan) -> Result<String, String> {
    for seed in TRAFFIC_SEEDS {
        plan.traffic = Some(seed);
        match record(map, plan) {
            Ok(summary) => return Ok(format!("traffic seed {seed}, {summary}")),
            Err(error) => println!("{} with traffic seed {seed}: {error}", plan.name),
        }
    }
    Err(format!(
        "no traffic seed from {} to {} gives a clean drive that finishes",
        TRAFFIC_SEEDS.start(),
        TRAFFIC_SEEDS.end()
    ))
}

/// One line of the input list: what changed at `tick`, as the scenario file writes it.
fn entry(
    out: &mut String,
    tick: u64,
    (throttle, brake, steer, look): (f32, f32, f32, Look),
    presses: Presses,
) {
    let mut fields = vec![format!("tick = {tick}")];
    if throttle != 0.0 {
        fields.push(format!("throttle = {throttle:?}"));
    }
    if brake != 0.0 {
        fields.push(format!("brake = {brake:?}"));
    }
    if steer != 0.0 {
        fields.push(format!("steer = {steer:?}"));
    }
    if look != Look::Ahead {
        fields.push(format!("look = \"{}\"", look_name(look)));
    }
    if presses != Presses::NONE {
        let names: Vec<String> = Presses::NAMED
            .iter()
            .filter(|(_, press)| presses.contains(*press))
            .map(|(name, _)| format!("\"{name}\""))
            .collect();
        fields.push(format!("press = [{}]", names.join(", ")));
    }
    writeln!(out, "  {{ {} }},", fields.join(", ")).unwrap();
}

/// The actions due at the path's point `progress`, taken from `next` on in path order: their presses, and the last look
/// due with its ticks. Of the `Indicate` actions due, the last counts, and it presses only if the indicator, showing
/// `shown`, shows otherwise (T-2183). A raw indicator press due with one is refused, naming the path's point.
fn due(
    actions: &[(usize, Action)],
    next: &mut usize,
    progress: usize,
    shown: Indicator,
) -> (Presses, Option<(Look, u64)>) {
    let (mut presses, mut look, mut indicate) = (Presses::NONE, None, None);
    while let Some(&(at, action)) = actions.get(*next) {
        if at > progress {
            break;
        }
        match action {
            Action::Press(press) => presses = presses.with(press),
            Action::Look(way, ticks) => look = Some((way, ticks)),
            Action::Indicate(wanted) => indicate = Some(wanted),
        }
        *next += 1;
    }
    if let Some(wanted) = indicate {
        assert!(
            !presses.contains(Presses::INDICATE_LEFT) && !presses.contains(Presses::INDICATE_RIGHT),
            "an indicator press and an Indicate due together, at the path's point {progress}"
        );
        presses = presses.with(indicator_press(shown, wanted));
    }
    (presses, look)
}

/// The press that has the indicator show `wanted` where it shows `shown` (T-2183): a press of a side shows that side,
/// or switches the indicator off where that side shows (`Controls::apply`), so off is the shown side's press.
fn indicator_press(shown: Indicator, wanted: Indicator) -> Presses {
    let press = |side| match side {
        Indicator::Left => Presses::INDICATE_LEFT,
        Indicator::Right => Presses::INDICATE_RIGHT,
        Indicator::Off => Presses::NONE,
    };
    if shown == wanted {
        Presses::NONE
    } else if wanted == Indicator::Off {
        press(shown)
    } else {
        press(wanted)
    }
}

fn look_name(look: Look) -> &'static str {
    match look {
        Look::Ahead => "ahead",
        Look::LeftShoulder => "left_shoulder",
        Look::LeftMirror => "left_mirror",
        Look::CentreMirror => "centre_mirror",
        Look::RightMirror => "right_mirror",
        Look::RightShoulder => "right_shoulder",
    }
}

/// The held controls for the next ticks (rounded as the file writes them) and the presses now. `watch`: for a driver
/// that watches the other drivers (T-2101), how far its car's front is ahead of the car's position, m.
fn decide(
    sim: &Sim,
    path: &Path,
    along: &[f32],
    driver: &mut Driver,
    tick: u64,
    watch: Option<f32>,
) -> ((f32, f32, f32, Look), Presses) {
    let view = sim.vehicle();
    let at = [view.position[0], view.position[2]];
    let kmh = view.forward_speed * 3.6;
    let distance = |p: Point| ((p[0] - at[0]).powi(2) + (p[1] - at[1]).powi(2)).sqrt();
    // Progress: the nearest point a little ahead of the last.
    let window =
        (driver.progress..(driver.progress + 40).min(path.points.len())).collect::<Vec<_>>();
    if let Some(best) = window
        .iter()
        .copied()
        .min_by(|a, b| distance(path.points[*a]).total_cmp(&distance(path.points[*b])))
    {
        driver.progress = best;
    }
    let here = along[driver.progress];
    // Actions reached.
    let (presses, due_look) = due(
        &path.actions,
        &mut driver.next_action,
        driver.progress,
        sim.controls().indicator,
    );
    if let Some((way, ticks)) = due_look {
        driver.look = way;
        driver.look_until = tick + ticks;
    }
    let look = if tick < driver.look_until {
        driver.look
    } else {
        Look::Ahead
    };
    // The speed allowed: the caps ahead, reachable at the planned deceleration, and the next stop.
    let mut target = f32::MAX;
    let mut j = driver.progress;
    while j < path.points.len() && along[j] - here < 80.0 {
        let cap = path.caps[j] / 3.6;
        target = target.min((cap * cap + 2.0 * DECELERATION * (along[j] - here)).sqrt());
        j += 1;
    }
    // T-2101: a driver that watches the other drivers keeps a gap to the nearest one driving on its path ahead: the
    // speed from which it stops `FOLLOW_GAP_M` behind that vehicle's back.
    let others = if watch.is_some() {
        sim.traffic_view()
    } else {
        Vec::new()
    };
    if let Some(front) = watch {
        let backs = others
            .iter()
            .filter(|other| !other.parked)
            .filter_map(|other| {
                (driver.progress..path.points.len())
                    .take_while(|j| along[*j] - here < FOLLOW_AHEAD_M)
                    .find(|j| {
                        let p = path.points[*j];
                        let (dx, dz) = (p[0] - other.centre[0], p[1] - other.centre[1]);
                        (dx * dx + dz * dz).sqrt() < FOLLOW_SIDE_M
                    })
                    .map(|j| along[j] - here - other.size[2] / 2.0)
            });
        if let Some(back) = backs.reduce(f32::min) {
            let room = back - front - FOLLOW_GAP_M;
            target = target.min((2.0 * DECELERATION * room.max(0.0)).sqrt());
        }
    }
    let mut holding = false;
    while let Some((stop_index, hold)) = path.stops.get(driver.next_stop).copied() {
        let gap = along[stop_index] - here + residual(at, path, driver.progress, stop_index);
        let green = |group: u32| sim.lights().get(group as usize) == Some(&Light::Green);
        if let Hold::Green(group) = hold
            && driver.stood == 0
        {
            // On through on green, and on amber when too close to stop; never on red.
            let v = kmh / 3.6;
            let go = match sim.lights().get(group as usize) {
                Some(Light::Green) => true,
                Some(Light::Amber) => gap < v * v / (2.0 * 2.5) + 1.0,
                _ => false,
            };
            if go {
                if gap < 1.0 {
                    driver.next_stop += 1;
                }
                break;
            }
        }
        target = target.min((2.0 * DECELERATION * (gap - 0.3).max(0.0)).sqrt());
        if gap < 1.0 && kmh.abs() < 0.5 {
            driver.stood += HOLD;
            holding = true;
            let release = match hold {
                Hold::Ticks(ticks) => driver.stood >= ticks,
                Hold::Green(group) => driver.stood >= 30 && green(group),
                Hold::Clear(ticks, junction) => {
                    driver.stood >= ticks && junction_clear(sim, junction, &others)
                }
            };
            if release {
                driver.next_stop += 1;
                driver.stood = 0;
                holding = false;
                continue;
            }
        }
        break;
    }
    let target_kmh = target * 3.6;
    // Steering: pure pursuit of the point a lookahead distance along the path.
    let lookahead = 2.0 + 0.3 * view.forward_speed.max(0.0);
    let mut k = driver.progress;
    while k + 1 < path.points.len() && along[k] - here < lookahead {
        k += 1;
    }
    let goal = path.points[k];
    let heading = sim_server::heading_deg(view.rotation).to_radians();
    let (dx, dz) = (goal[0] - at[0], goal[1] - at[1]);
    // The car's right in ground coordinates (x east, z south): heading 0 faces -z.
    let right = dx * heading.cos() + dz * heading.sin();
    let curvature = 2.0 * right / (dx * dx + dz * dz).max(1.0);
    let limit = 35f32.to_radians() / (1.0 + (kmh / 40.0).powi(2));
    let steer = (2.7 * curvature).atan() / limit;
    // Speed: throttle with an integral term, or the brake.
    let error = target_kmh - kmh;
    let (throttle, brake) = if holding || (target_kmh < 0.5 && kmh < 1.0) {
        driver.integral = 0.0;
        (0.0, 0.6)
    } else if error >= -1.5 {
        driver.integral = (driver.integral + error * 0.002).clamp(0.0, 0.4);
        ((0.04 + 0.05 * error + driver.integral).clamp(0.0, 0.7), 0.0)
    } else {
        driver.integral = 0.0;
        (0.0, (0.06 * -error).clamp(0.05, 0.8))
    };
    let round = |v: f32| (v.clamp(-1.0, 1.0) * 1000.0).round() / 1000.0;
    ((round(throttle), round(brake), round(steer), look), presses)
}

/// T-2101: whether no other driver is inside the junction's area, and none would reach it within `CLEAR_S` (its
/// distance to the area over its speed).
fn junction_clear(sim: &Sim, junction: u32, others: &[sim_core::TrafficView]) -> bool {
    let Some(map) = sim.road() else {
        return true;
    };
    let area = &map.network().junctions[junction as usize].area;
    others.iter().filter(|other| !other.parked).all(|other| {
        let distance = distance_to_area(area, other.centre);
        distance > 0.0 && distance >= CLEAR_S * other.speed.abs()
    })
}

/// How far `p` is from the convex polygon `area`; 0 inside it.
fn distance_to_area(area: &[Point], p: Point) -> f32 {
    let (mut left, mut right) = (false, false);
    let mut nearest = f32::MAX;
    for (i, a) in area.iter().enumerate() {
        let b = area[(i + 1) % area.len()];
        let (ex, ez) = (b[0] - a[0], b[1] - a[1]);
        let (px, pz) = (p[0] - a[0], p[1] - a[1]);
        let cross = ex * pz - ez * px;
        left |= cross > 0.0;
        right |= cross < 0.0;
        let t = ((px * ex + pz * ez) / (ex * ex + ez * ez)).clamp(0.0, 1.0);
        nearest = nearest.min(((px - t * ex).powi(2) + (pz - t * ez).powi(2)).sqrt());
    }
    if left && right { nearest } else { 0.0 }
}

/// How far the car is past (negative) or short of its progress point along the path toward a stop ahead.
fn residual(at: Point, path: &Path, progress: usize, stop: usize) -> f32 {
    let p = path.points[progress];
    let q = path.points[(progress + 1).min(path.points.len() - 1).max(progress)];
    let (ux, uz) = (q[0] - p[0], q[1] - p[1]);
    let length = (ux * ux + uz * uz).sqrt();
    if length == 0.0 || stop < progress {
        return 0.0;
    }
    -((at[0] - p[0]) * ux + (at[1] - p[1]) * uz) / length
}

#[cfg(test)]
mod tests {
    use super::*;

    /// T-2183, review of its plan, round 3: an `Indicate` presses only what changes the indicator: nothing for the side
    /// shown, a side's press to show that side, and the shown side's press to switch it off.
    #[test]
    fn an_indicate_presses_only_what_changes_the_indicator() {
        use Indicator::{Left, Off, Right};
        let (left, right, none) = (
            Presses::INDICATE_LEFT,
            Presses::INDICATE_RIGHT,
            Presses::NONE,
        );
        for (shown, wanted, press) in [
            (Off, Off, none),
            (Off, Left, left),
            (Off, Right, right),
            (Left, Off, left),
            (Left, Left, none),
            (Left, Right, right),
            (Right, Off, right),
            (Right, Left, left),
            (Right, Right, none),
        ] {
            assert_eq!(
                indicator_press(shown, wanted),
                press,
                "{shown:?} to {wanted:?}"
            );
        }
    }

    /// T-2183, review of its plan, round 3: of the `Indicate` actions due in one decision, the last counts, with the
    /// other presses and the last look due; an action further along waits for its point.
    #[test]
    fn of_the_indicate_actions_due_together_the_last_counts() {
        let actions = [
            (3, Action::Indicate(Indicator::Left)),
            (3, Action::Look(Look::LeftMirror, 30)),
            (4, Action::Indicate(Indicator::Off)),
            (5, Action::Press(Presses::HAZARD)),
            (5, Action::Indicate(Indicator::Right)),
            (9, Action::Indicate(Indicator::Off)),
        ];
        let mut next = 0;
        assert_eq!(
            due(&actions, &mut next, 6, Indicator::Left),
            (
                Presses::INDICATE_RIGHT.with(Presses::HAZARD),
                Some((Look::LeftMirror, 30))
            )
        );
        assert_eq!(next, 5);
        assert_eq!(
            due(&actions, &mut next, 8, Indicator::Right),
            (Presses::NONE, None)
        );
        assert_eq!(next, 5);
        // The indicator already off: nothing to press.
        assert_eq!(
            due(&actions, &mut next, 9, Indicator::Off),
            (Presses::NONE, None)
        );
        assert_eq!(next, 6);
    }

    /// T-2183, review of its plan, round 3: an indicator press and an `Indicate` due in one decision are refused.
    #[test]
    #[should_panic(
        expected = "an indicator press and an Indicate due together, at the path's point 2"
    )]
    fn an_indicator_press_due_with_an_indicate_is_refused() {
        let actions = [
            (1, Action::Press(Presses::INDICATE_LEFT)),
            (2, Action::Indicate(Indicator::Off)),
        ];
        due(&actions, &mut 0, 2, Indicator::Left);
    }
}
