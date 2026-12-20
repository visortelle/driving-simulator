//! Unit tests of the street checks (`street.rs`) on the district (`data/worlds/district.toml`), with made-up
//! moments: a car of 1.8 by 4.7 m is moved tick by tick along straight legs at a set speed, matched to the network
//! as the simulation does, and judged by the whole fault engine. Each drive starts having looked in the centre mirror
//! and over the left shoulder, so the car passes the default move-off check.
//!
//! The district's places used here: the main road at x = 0 running north (-z), lanes northbound at x = 1.625
//! (inner) and 4.875 (outer), southbound at -1.625 and -4.875; South street at z = -200 running east, its eastbound
//! lane at z = -198.375; the stop junction where they cross, its box from x = -11.5 to 11.5 and z = -208.25 to
//! -191.75; the lights where the main road crosses Cross street (z = -400), the northbound stop lines at
//! z = -391.75; West street at x = -150 running north, its northbound lane at x = -148.375.

use std::sync::OnceLock;

use super::*;
use crate::controls::Controls;
use crate::judge::Judge;
use crate::rng::Rng;
use crate::{Exercise, Input, Look, Presses, Selector};

const NORTH: Point = [0.0, -1.0];
const EAST: Point = [1.0, 0.0];
const WEST: Point = [-1.0, 0.0];

fn district() -> &'static RoadMap {
    static MAP: OnceLock<RoadMap> = OnceLock::new();
    MAP.get_or_init(|| {
        let text = include_str!("../../../data/worlds/district.toml");
        RoadMap::new(district_gen::generate_from_toml(text).unwrap()).unwrap()
    })
}

fn profile() -> Profile {
    Profile::from_toml(include_str!(
        "../../../data/rules/countries/generic-right.toml"
    ))
    .unwrap()
}

/// The outline with its middle at `at`, heading along the unit vector `heading`: front left, front right, rear
/// right, rear left.
fn outline(at: Point, heading: Point) -> [[f32; 2]; 4] {
    let right = [-heading[1], heading[0]];
    let corner = |ahead: f32, aside: f32| {
        [
            at[0] + heading[0] * ahead + right[0] * aside,
            at[1] + heading[1] * ahead + right[1] * aside,
        ]
    };
    [
        corner(2.35, -0.9),
        corner(2.35, 0.9),
        corner(-2.35, 0.9),
        corner(-2.35, -0.9),
    ]
}

struct Drive {
    map: &'static RoadMap,
    profile: Profile,
    setup: crate::SimConfig,
    judge: Judge,
    road: RoadState,
    controls: Controls,
    now: u64,
    at: Point,
    heading: Point,
}

impl Drive {
    /// A car standing at `at` in the district, facing along `heading`, at tick `now`.
    fn new(at: Point, heading: Point, now: u64) -> Drive {
        Drive::on(district(), at, heading, now)
    }

    /// A car standing at `at` on `map`, facing along `heading`, at tick `now`.
    fn on(map: &'static RoadMap, at: Point, heading: Point, now: u64) -> Drive {
        let exercise = Exercise::from_toml(&format!(
            "key = \"t\"\nspeed_limit_kmh = 50.0\nstart = {{ x_m = {:?}, z_m = {:?}, heading_deg = 0.0 }}\n\
             goal = \"free\"\n",
            at[0], at[1]
        ))
        .unwrap();
        let mut drive = Drive {
            map,
            profile: profile(),
            judge: Judge::new(&exercise, now),
            setup: crate::SimConfig {
                exercise,
                ..crate::tests::sedan()
            },
            road: RoadState::new(map),
            controls: Controls::default(),
            now,
            at,
            heading,
        };
        drive.look(Look::CentreMirror);
        drive.look(Look::LeftShoulder);
        drive
    }

    fn look(&mut self, look: Look) {
        let input = Input {
            look,
            ..Input::default()
        };
        self.controls.apply(&input, self.now);
    }

    fn press(&mut self, presses: Presses) {
        let input = Input {
            presses,
            ..Input::default()
        };
        self.controls.apply(&input, self.now);
    }

    /// One tick with the car at `at`, facing `heading`, at `speed` m/s.
    fn tick(&mut self, at: Point, heading: Point, speed: f32) {
        self.now += 1;
        let outline = outline(at, heading);
        let front = mean(outline[0], outline[1]);
        self.road
            .update(self.map, mean(front, mean(outline[2], outline[3])), front);
        let moment = Moment {
            contacts: &[],
            now: self.now,
            outline,
            centre: at,
            speed,
            steering: 0.0,
            selector: Selector::Drive,
            brake: 0.0,
            controls: &self.controls,
        };
        let streets = Streets {
            map: self.map,
            profile: &self.profile,
            road: &self.road,
        };
        self.judge.update(
            &moment,
            &self.setup.exercise,
            self.setup.drive_rules(),
            Some(&streets),
            &mut Rng::new(1),
            &mut Vec::new(),
        );
        (self.at, self.heading) = (at, heading);
    }

    /// Straight to `to` at `kmh`, one tick per step, the last step landing exactly on `to`.
    fn go(&mut self, to: Point, kmh: f32) -> &mut Drive {
        self.leg(to, kmh, false)
    }

    /// Backwards to `to` at `kmh`, facing away from it.
    fn back(&mut self, to: Point, kmh: f32) -> &mut Drive {
        self.leg(to, kmh, true)
    }

    fn leg(&mut self, to: Point, kmh: f32, reversing: bool) -> &mut Drive {
        let from = self.at;
        let leg = sub(to, from);
        let length = dot(leg, leg).sqrt();
        let along = [leg[0] / length, leg[1] / length];
        let (heading, speed) = if reversing {
            ([-along[0], -along[1]], -kmh / 3.6)
        } else {
            (along, kmh / 3.6)
        };
        let steps = (length / (kmh / 3.6 / 60.0)).ceil() as u32;
        for i in 1..=steps {
            let t = i as f32 / steps as f32;
            let at = if i == steps {
                to
            } else {
                [from[0] + leg[0] * t, from[1] + leg[1] * t]
            };
            self.tick(at, heading, speed);
        }
        self
    }

    /// Through each of `points` in turn at `kmh`.
    fn through(&mut self, points: &[Point], kmh: f32) -> &mut Drive {
        for p in points {
            if *p != self.at {
                self.go(*p, kmh);
            }
        }
        self
    }

    /// Standing still for `ticks`.
    fn stand(&mut self, ticks: u32) -> &mut Drive {
        for _ in 0..ticks {
            self.tick(self.at, self.heading, 0.0);
        }
        self
    }

    fn faults(&self) -> Vec<FaultKind> {
        self.judge.faults().iter().map(|fault| fault.kind).collect()
    }
}

/// The plan of the lights on the main road (77 s since review round 1 of slice 3, which gave each minor approach a
/// phase of its own): its straight groups green from tick 0 to 1500, amber to 1680, red after, and red with amber
/// from 4530 to the end of the cycle at 4620.
#[test]
fn passing_the_lights_on_red_on_red_and_amber_and_on_an_amber_the_car_could_stop_for() {
    // Green: through, and straight on into the next lane.
    let mut green = Drive::new([4.875, -330.0], NORTH, 100);
    green.go([4.875, -430.0], 40.0);
    assert_eq!(green.faults(), vec![]);
    // Red.
    let mut red = Drive::new([4.875, -370.0], NORTH, 1700);
    red.go([4.875, -430.0], 40.0);
    assert_eq!(red.faults(), vec![FaultKind::RedLight]);
    // Red and amber, before the green.
    let mut red_amber = Drive::new([4.875, -380.0], NORTH, 4560);
    red_amber.go([4.875, -400.0], 40.0);
    assert_eq!(red_amber.faults(), vec![FaultKind::RedLight]);
    assert!(red_amber.judge.faults()[0].tick < 4620);
    // Amber, seen 40 m before the line at 40 km/h (stopping needs about 32 m), then sped up to 52 km/h (under the
    // limit and its tolerance) to pass it before red: a fault where the profile asks to stop on amber, none where it
    // lets drivers go on.
    for (amber, expected) in [
        (AmberRule::StopIfAble, vec![FaultKind::RedLight]),
        (AmberRule::Proceed, vec![]),
    ] {
        let mut drive = Drive::new([4.875, -349.4], NORTH, 1499);
        drive.profile.amber = amber;
        drive.go([4.875, -350.0], 40.0).go([4.875, -400.0], 52.0);
        assert!(drive.judge.faults().iter().all(|f| f.tick < 1680));
        assert_eq!(drive.faults(), expected, "{amber:?}");
    }
    // Amber seen 11 m before the line at 50 km/h, too close to stop: going on is right.
    let mut close = Drive::new([4.875, -378.4], NORTH, 1499);
    close.go([4.875, -400.0], 50.0);
    assert_eq!(close.faults(), vec![]);
}

#[test]
fn a_stop_sign_needs_the_car_to_stand_still_just_before_its_line() {
    // Its front 2 m before the line, standing for 40 ticks (the preset's standing time is 30): then on, with no
    // looks needed to move off again in the lane.
    let mut stopped = Drive::new([-60.0, -198.375], EAST, 10);
    stopped
        .go([-15.85, -198.375], 25.0)
        .stand(40)
        .go([30.0, -198.375], 20.0);
    assert_eq!(stopped.faults(), vec![]);
    // Rolling through.
    let mut rolled = Drive::new([-60.0, -198.375], EAST, 10);
    rolled.go([30.0, -198.375], 20.0);
    assert_eq!(rolled.faults(), vec![FaultKind::StopSignNotStopped]);
    // Standing 6 m before the line, beyond the 3 m zone, then rolling through.
    let mut early = Drive::new([-60.0, -198.375], EAST, 10);
    early
        .go([-19.85, -198.375], 25.0)
        .stand(40)
        .go([30.0, -198.375], 20.0);
    assert_eq!(early.faults(), vec![FaultKind::StopSignNotStopped]);
    // Too short a stop in the zone (20 ticks).
    let mut short = Drive::new([-60.0, -198.375], EAST, 10);
    short
        .go([-15.85, -198.375], 25.0)
        .stand(20)
        .go([30.0, -198.375], 20.0);
    assert_eq!(short.faults(), vec![FaultKind::StopSignNotStopped]);
}

#[test]
fn reaching_the_solid_centre_line_is_one_fault_until_clear_of_it_and_a_broken_line_none() {
    // In the inner northbound lane, twice over the solid centre line and back, then across the broken line into the
    // outer lane, indicating and looking in the mirror first, as a lane change needs (T-2183).
    let mut drive = Drive::new([1.625, -215.0], NORTH, 10);
    drive
        .go([1.625, -225.0], 30.0)
        .go([0.5, -235.0], 30.0)
        .go([0.5, -245.0], 30.0)
        .go([1.625, -255.0], 30.0)
        .go([0.5, -265.0], 30.0);
    drive.press(Presses::INDICATE_RIGHT);
    drive.look(Look::RightMirror);
    drive
        .go([1.625, -275.0], 30.0)
        .go([4.875, -295.0], 30.0)
        .go([4.875, -320.0], 30.0);
    assert_eq!(drive.faults(), vec![FaultKind::SolidLineCrossed; 2]);
    // Just short of it: the left corners at most 0.04 m from the line's middle (the touch margin is 0.02 m).
    let mut near = Drive::new([1.625, -215.0], NORTH, 10);
    near.go([0.96, -275.0], 30.0).go([0.96, -300.0], 30.0);
    assert_eq!(near.faults(), vec![]);
}

#[test]
fn driving_against_the_lanes_and_into_a_one_way_street_past_its_no_entry_sign() {
    // Northwards in the southbound inner lane: one fault once past 10 m, however far it goes on.
    let mut wrong = Drive::new([-1.625, -215.0], NORTH, 10);
    wrong.go([-1.625, -224.0], 30.0);
    assert_eq!(wrong.faults(), vec![]);
    wrong.go([-1.625, -260.0], 30.0);
    assert_eq!(wrong.faults(), vec![FaultKind::WrongWay]);
    // From West street, right into Mill lane at its end, where the no-entry sign stands: that fault, and no
    // second one for the metres driven in it the wrong way.
    let network = district().network();
    let mill = network
        .lanes
        .iter()
        .find(|lane| lane.no_entry)
        .expect("Mill lane is one way");
    let end = *mill.centre.last().unwrap();
    let mut drive = Drive::new([-148.375, -470.0], NORTH, 10);
    drive
        .go([-148.375, end[1]], 20.0)
        .go([end[0] + 30.0, end[1]], 20.0);
    assert_eq!(drive.faults(), vec![FaultKind::NoEntry]);
}

#[test]
fn going_over_the_kerb_is_one_fault_until_back_on_the_carriageway() {
    // East along South street, drifting right until the right corners are 0.75 m past the kerb, and back.
    let mut drive = Drive::new([-100.0, -198.375], EAST, 10);
    drive
        .go([-90.0, -198.375], 25.0)
        .go([-85.0, -196.9], 25.0)
        .go([-75.0, -196.9], 25.0)
        .go([-70.0, -198.375], 25.0)
        .go([-60.0, -198.375], 25.0);
    assert_eq!(drive.faults(), vec![FaultKind::LeftCarriageway]);
}

/// From the main road northbound, right into South street at the stop junction (the main road has priority). The
/// indicator is pressed at the start (shown for over a second at the junction), the mirror look 7 m before it.
#[test]
fn a_turn_at_a_junction_needs_a_lane_with_that_turn_the_indicator_and_the_mirror() {
    let turn_right = |lane_x: f32, indicate: bool, look: bool| {
        let mut drive = Drive::new([lane_x, -170.0], NORTH, 10);
        if indicate {
            drive.press(Presses::INDICATE_RIGHT);
        }
        drive.go([lane_x, -185.0], 25.0);
        if look {
            drive.look(Look::RightMirror);
        }
        drive
            .go([lane_x, -198.375], 20.0)
            .go([30.0, -198.375], 20.0);
        drive.faults()
    };
    assert_eq!(turn_right(4.875, true, true), vec![]);
    assert_eq!(
        turn_right(1.625, true, true),
        vec![FaultKind::WrongLaneForTurn]
    );
    assert_eq!(
        turn_right(4.875, false, true),
        vec![FaultKind::SignalTurning]
    );
    assert_eq!(
        turn_right(4.875, true, false),
        vec![FaultKind::ObservationTurning]
    );
    assert_eq!(
        turn_right(1.625, false, false),
        vec![
            FaultKind::WrongLaneForTurn,
            FaultKind::ObservationTurning,
            FaultKind::SignalTurning
        ]
    );
    // Straight on needs neither, and the faults of a turn are dated where the car left its lane.
    let mut straight = Drive::new([4.875, -170.0], NORTH, 10);
    straight.go([4.875, -240.0], 25.0);
    assert_eq!(straight.faults(), vec![]);
    let mut late = Drive::new([4.875, -170.0], NORTH, 10);
    late.go([4.875, -198.375], 20.0).go([30.0, -198.375], 20.0);
    let fault = late.judge.faults()[0];
    assert!((fault.position[1] - -191.75).abs() < 0.2, "{fault:?}");
}

#[test]
fn the_speed_limit_on_the_streets_is_the_lanes_with_the_profiles_tolerance() {
    // South street: 30 km/h, and the profile allows 3 more. 32 km/h for 3 s is no fault; 35 km/h is one.
    let mut within = Drive::new([-100.0, -198.375], EAST, 10);
    within.go([-73.0, -198.375], 32.0);
    assert_eq!(within.faults(), vec![]);
    let mut over = Drive::new([-100.0, -198.375], EAST, 10);
    over.go([-71.0, -198.375], 35.0);
    assert_eq!(over.faults(), vec![FaultKind::Speeding]);
}

#[test]
fn the_same_moments_give_the_same_faults_and_the_memory_round_trips() {
    let run = || {
        let mut drive = Drive::new([1.625, -170.0], NORTH, 10);
        drive.go([1.625, -198.375], 20.0);
        let bytes = postcard::to_stdvec(&drive.judge).unwrap();
        // Halfway through the junction: the memory restored from its bytes judges the rest the same.
        drive.judge = postcard::from_bytes(&bytes).unwrap();
        drive.go([30.0, -198.375], 20.0);
        drive.judge.faults().to_vec()
    };
    let first = run();
    assert_eq!(
        first.iter().map(|f| f.kind).collect::<Vec<_>>(),
        vec![
            FaultKind::WrongLaneForTurn,
            FaultKind::ObservationTurning,
            FaultKind::SignalTurning
        ]
    );
    assert_eq!(run(), first);
}

/// A point `ahead` metres short of `line` along `heading` (a unit vector along x or z), computed so that the car's
/// front, 2.35 m ahead of its middle there, lies exactly on the line in the outline's own arithmetic.
fn middle_with_front_on(line: f32, heading: Point) -> f32 {
    let along = if heading[0] != 0.0 {
        heading[0]
    } else {
        heading[1]
    };
    let mut middle = line - along * 2.35;
    for _ in 0..8 {
        let front = middle + along * 2.35;
        if front == line {
            return middle;
        }
        middle = f32::from_bits(if (front > line) == (middle > 0.0) {
            middle.to_bits() - 1
        } else {
            middle.to_bits() + 1
        });
    }
    panic!("no middle puts the front exactly on {line}");
}

/// Review of slice 3, round 1, F3: a stop line is passed when the front goes beyond it, not when it reaches it.
#[test]
fn reaching_a_stop_line_is_not_passing_it() {
    let line = [[-11.5, -200.0], [-11.5, -196.75]];
    assert!(crossing([-12.0, -198.0], [-11.5, -198.0], line, EAST).is_none());
    assert!(crossing([-11.5, -198.0], [-11.4, -198.0], line, EAST).is_some());
    assert!(crossing([-12.0, -198.0], [-11.4, -198.0], line, EAST).is_some());
    // At the stop sign of South street: the front stops exactly on the line, stands, and goes on: no fault.
    let x = middle_with_front_on(-11.5, EAST);
    let mut stopped = Drive::new([-60.0, -198.375], EAST, 10);
    stopped
        .go([x, -198.375], 25.0)
        .stand(40)
        .go([30.0, -198.375], 20.0);
    assert_eq!(stopped.faults(), vec![]);
    // At the lights: the front reaches the line on green and stands there; it goes on once red: a red light.
    let z = middle_with_front_on(-391.75, NORTH);
    let mut waited = Drive::new([4.875, -380.0], NORTH, 1000);
    waited.go([4.875, z], 20.0);
    let reached = waited.now;
    waited
        .stand(1800 - reached as u32)
        .go([4.875, -430.0], 20.0);
    assert!(reached < 1500);
    assert_eq!(waited.faults(), vec![FaultKind::RedLight]);
}

/// Review of slice 3, round 1, F4: inside a junction the speed limit is the one of the lane the car came from, not
/// of whichever path its middle is nearest. Across the stop junction from South street (30 km/h), at 35 km/h for
/// 2.6 s, through the point where its path crosses the main road's (50 km/h): one speeding fault.
#[test]
fn in_a_junction_the_limit_is_the_one_of_the_lane_the_car_came_from() {
    let x = middle_with_front_on(-12.5, EAST);
    let mut drive = Drive::new([-60.0, -198.375], EAST, 10);
    drive
        .go([x, -198.375], 25.0)
        .stand(40)
        .go([-5.0, -198.375], 20.0)
        .go([4.875, -198.375], 35.0)
        .go([20.0, -198.375], 35.0)
        .go([40.0, -198.375], 25.0);
    assert_eq!(drive.faults(), vec![FaultKind::Speeding]);
}

/// Review of slice 3, round 1, F5: a corner over a solid line counts wherever the corner is, also on the next
/// stretch of the lane. Astride the broken line between the main road's northbound lanes, the front reaches the
/// solid line where the left-turn lane begins (z = -351.75) while the middle is still before it.
#[test]
fn a_solid_line_ahead_of_the_middle_is_seen() {
    let mut drive = Drive::new([3.25, -320.0], NORTH, 10);
    drive.go([3.25, -350.0], 20.0).stand(30);
    assert_eq!(drive.faults(), vec![FaultKind::SolidLineCrossed]);
}

/// Review of slice 3, round 1, F6: backing into a one-way street at its no-entry end is coming in past the sign.
#[test]
fn reversing_into_a_one_way_street_past_its_no_entry_sign() {
    let mut drive = Drive::new([-148.375, -470.0], NORTH, 10);
    drive.go([-148.375, -500.0], 20.0).go([-149.5, -500.0], 5.0);
    drive.look(Look::CentreMirror);
    drive.look(Look::RightShoulder);
    drive.back([-125.0, -500.0], 8.0);
    assert_eq!(drive.faults(), vec![FaultKind::NoEntry]);
}

/// Review of slice 3, round 1, F7: the far side of North street at the T with the main road is pavement, not part
/// of the junction: drifting onto it there is leaving the carriageway.
#[test]
fn the_pavement_beyond_a_t_junction_is_off_the_carriageway() {
    let mut drive = Drive::new([30.0, -601.625], WEST, 10);
    drive
        .go([8.0, -601.625], 25.0)
        .go([0.0, -603.6], 15.0)
        .go([-8.0, -601.625], 15.0)
        .go([-30.0, -601.625], 25.0);
    assert_eq!(drive.faults(), vec![FaultKind::LeftCarriageway]);
}

/// Review of slice 3, round 1, F8: where the profile allows turning on red, a turn to the kerb side after standing
/// at the line is no red light; straight on, or without the stop, or where it is not allowed, it is.
#[test]
fn turning_on_red_where_the_profile_allows_it() {
    let network = district().network();
    let lane = match district().locate_lane([4.875, -390.0]).unwrap().on {
        Link::Lane(lane) => lane,
        Link::Connector(_) => unreachable!(),
    };
    let right = network
        .connectors
        .iter()
        .find(|path| path.from == lane && path.turn == Turn::Right)
        .unwrap();
    let mut beyond = right.centre.clone();
    let end = *beyond.last().unwrap();
    beyond.push([end[0] + 20.0, end[1]]);
    let z = middle_with_front_on(-391.75 + 1.0, NORTH);
    let red_turn = |allowed: bool, stop: bool, turn: bool| {
        let mut drive = Drive::new([4.875, -370.0], NORTH, 1700);
        drive.profile.turn_on_red = allowed;
        drive.press(Presses::INDICATE_RIGHT);
        drive.go([4.875, z], 20.0);
        if stop {
            drive.stand(40);
        }
        drive.look(Look::RightMirror);
        if turn {
            drive.through(&beyond, 13.0);
        } else {
            drive.go([4.875, -430.0], 15.0);
        }
        assert!(drive.now < 4530, "still red");
        drive.faults()
    };
    assert_eq!(red_turn(true, true, true), vec![]);
    assert_eq!(red_turn(false, true, true), vec![FaultKind::RedLight]);
    assert_eq!(red_turn(true, false, true), vec![FaultKind::RedLight]);
    assert_eq!(red_turn(true, true, false), vec![FaultKind::RedLight]);
}

/// A value near `target` whose image under `f` is exactly `target`, searched among its neighbouring floats: a car
/// placed by it has its front exactly where a line is, in the outline's own arithmetic.
fn exactly(target: f32, start: f32, f: impl Fn(f32) -> f32) -> f32 {
    let mut candidates = vec![start];
    for step in 1..16u32 {
        candidates.push(f32::from_bits(start.to_bits() + step));
        candidates.push(f32::from_bits(start.to_bits() - step));
    }
    candidates
        .into_iter()
        .find(|c| f(*c) == target)
        .unwrap_or_else(|| panic!("nothing near {start} gives exactly {target}"))
}

/// Review of slice 3, round 2, F1: where two stop lines meet, a front passing exactly there passes one of them. At
/// the lights both northbound groups are red at tick 2600; the front crosses exactly at x = 3.25, where the inner
/// lane's line ends and the outer lane's begins.
#[test]
fn a_line_crossed_where_two_lines_meet_counts_once() {
    let x = exactly(3.25, 3.25, |x| {
        let corners = outline([x, -380.0], NORTH);
        mean(corners[0], corners[1])[0]
    });
    let mut drive = Drive::new([x, -380.0], NORTH, 2600);
    drive.go([x, -400.0], 20.0);
    let reds = drive
        .faults()
        .into_iter()
        .filter(|kind| *kind == FaultKind::RedLight)
        .count();
    assert_eq!(reds, 1, "{:?}", drive.faults());
}

/// Review of slice 3, round 2, F2: where turning on red is allowed, a front put past the red line and taken back
/// before the car turned is a red light, judged as it comes back, not left for a later turn on green to settle.
#[test]
fn a_red_line_passed_and_backed_out_of_is_a_red_light() {
    let network = district().network();
    let lane = match district().locate_lane([4.875, -390.0]).unwrap().on {
        Link::Lane(lane) => lane,
        Link::Connector(_) => unreachable!(),
    };
    let right = network
        .connectors
        .iter()
        .find(|path| path.from == lane && path.turn == Turn::Right)
        .unwrap();
    let mut beyond = right.centre.clone();
    let end = *beyond.last().unwrap();
    beyond.push([end[0] + 20.0, end[1]]);
    let z = middle_with_front_on(-391.75 + 1.0, NORTH);
    let mut drive = Drive::new([4.875, -370.0], NORTH, 1700);
    drive.profile.turn_on_red = true;
    drive.go([4.875, z], 20.0).stand(40);
    // The front 1 m past the red line (it crosses halfway along this leg), the middle well behind it; then back,
    // looking first.
    drive.go([4.875, z - 2.0], 5.0);
    let leg_end = drive.now;
    drive.look(Look::CentreMirror);
    drive.look(Look::RightShoulder);
    drive.back([4.875, z], 5.0);
    // Waiting for the next green (tick 4620), indicating right, then the turn.
    drive.stand((4560 - drive.now) as u32);
    drive.press(Presses::INDICATE_RIGHT);
    drive.stand(80);
    drive.look(Look::RightMirror);
    drive.through(&beyond, 13.0);
    assert_eq!(drive.faults(), vec![FaultKind::RedLight]);
    // Dated where the front passed the line: halfway along the 2 m leg at 5 km/h, 43 ticks before its end.
    let fault = drive.judge.faults()[0];
    assert!(
        fault.tick < leg_end && leg_end - fault.tick < 50,
        "{fault:?}, the leg ended at {leg_end}"
    );
}

/// Two northbound lanes side by side, 200 m long, with a line that may be crossed from the inner lane (broken on
/// its side) but not from the outer one (solid on its side).
fn one_way_line() -> &'static RoadMap {
    static MAP: OnceLock<RoadMap> = OnceLock::new();
    MAP.get_or_init(|| {
        use road_network::{Beyond, Lane, Line, Network, RoadKind, Side};
        let lane = |x: f32, left: Side, right: Side| Lane {
            centre: vec![[x, 0.0], [x, -200.0]],
            width: 3.25,
            kind: RoadKind::Main,
            speed_limit_kmh: Some(50.0),
            street: 0,
            left,
            right,
            next: Vec::new(),
            previous: Vec::new(),
            no_entry: false,
        };
        let kerb = Side {
            line: Line::None,
            beyond: Beyond::Kerb,
        };
        let beside = |line: Line, other: u32| Side {
            line,
            beyond: Beyond::Lane {
                lane: other,
                same_direction: true,
            },
        };
        let network = Network {
            name: "one way line".to_string(),
            streets: vec!["A".to_string()],
            lanes: vec![
                lane(1.625, kerb, beside(Line::Broken, 1)),
                lane(4.875, beside(Line::Solid, 0), kerb),
            ],
            ..Network::default()
        };
        RoadMap::new(network).unwrap()
    })
}

/// Review of slice 3, round 2, F3: a lane change across a line that may be crossed from one side only is judged by
/// the side it began from. Both are indicated and looked for, as a lane change needs (T-2183).
#[test]
fn a_line_crossed_from_its_broken_side_is_no_fault() {
    let mut allowed = Drive::on(one_way_line(), [1.625, -20.0], NORTH, 10);
    allowed.go([1.625, -40.0], 30.0);
    allowed.press(Presses::INDICATE_RIGHT);
    allowed.look(Look::RightMirror);
    allowed.go([4.875, -80.0], 30.0).go([4.875, -120.0], 30.0);
    assert_eq!(allowed.faults(), vec![]);
    let mut forbidden = Drive::on(one_way_line(), [4.875, -20.0], NORTH, 10);
    forbidden.go([4.875, -40.0], 30.0);
    forbidden.press(Presses::INDICATE_LEFT);
    forbidden.look(Look::LeftMirror);
    forbidden.go([1.625, -80.0], 30.0).go([1.625, -120.0], 30.0);
    assert_eq!(forbidden.faults(), vec![FaultKind::SolidLineCrossed]);
}

/// A network generated from a description written in the test, kept for the rest of the run.
fn generated(text: &str) -> &'static RoadMap {
    let network = district_gen::generate_from_toml(text).unwrap();
    Box::leak(Box::new(RoadMap::new(network).unwrap()))
}

/// Street A, two lanes each way north and south through a stop junction where it gives way; street B, one lane
/// each way east and west, has priority. A's northbound lines meet at x = 3.25, z = 8.25.
const STOP_CROSSING: &str = "name = \"stop crossing\"\n\
    [[street]]\nname = \"A\"\nkind = \"main\"\nfrom = [0.0, 100.0]\nto = [0.0, -100.0]\nlanes = 2\nspeed_kmh = 50\n\
    [[street]]\nname = \"B\"\nkind = \"side\"\nfrom = [-100.0, 0.0]\nto = [100.0, 0.0]\nlanes = 1\nspeed_kmh = 30\n\
    [[junction]]\nat = [0.0, 0.0]\ncontrol = \"stop\"\nminor = [\"A\"]\n";

/// Review of slice 3, round 3, F1: a stop made with the front where two stop lines meet counts for the line the
/// front then passes.
#[test]
fn a_stop_where_two_lines_meet_counts_for_the_line_passed() {
    let map = generated(STOP_CROSSING);
    let x = exactly(3.25, 3.25, |x| {
        let corners = outline([x, 20.0], NORTH);
        mean(corners[0], corners[1])[0]
    });
    let z = middle_with_front_on(8.25 + 1.0, NORTH);
    let mut drive = Drive::on(map, [x, 40.0], NORTH, 10);
    drive.go([x, z], 20.0).stand(40).go([x, -30.0], 20.0);
    assert_eq!(drive.faults(), vec![]);
}

/// Review of slice 3, round 3, F2: where turning on red is allowed, a front put past the red line and taken back
/// behind it into the lane beside, the middle never in the junction, is a red light all the same.
#[test]
fn a_red_line_backed_out_of_into_the_lane_beside_is_a_red_light() {
    let x = exactly(3.35, 3.35, |x| {
        let corners = outline([x, -380.0], NORTH);
        mean(corners[0], corners[1])[0]
    });
    let z = middle_with_front_on(-391.75 + 1.0, NORTH);
    let mut drive = Drive::new([x, -370.0], NORTH, 1700);
    drive.profile.turn_on_red = true;
    drive.go([x, z], 20.0).stand(40);
    // The front 1 m past the line, the middle behind it. The nose turns left, so the front, still past the line,
    // is over the inner lane's approach; then the car backs along its own axis until the front is behind the line
    // again, still over the inner lane's approach. The middle stays out of the junction throughout.
    drive.go([x, z - 2.0], 5.0);
    drive.go([x - 0.05, z - 2.1], 3.0);
    drive.look(Look::CentreMirror);
    drive.look(Look::RightShoulder);
    drive.back([x - 0.05 + 0.536, z - 2.1 + 1.073], 3.0);
    let front = mean(
        outline(drive.at, drive.heading)[0],
        outline(drive.at, drive.heading)[1],
    );
    assert!(
        front[0] < 3.25 && front[1] > -391.75 && drive.at[1] > -391.75,
        "{front:?}"
    );
    drive.stand(60);
    let reds = drive
        .faults()
        .into_iter()
        .filter(|kind| *kind == FaultKind::RedLight)
        .count();
    assert_eq!(reds, 1, "{:?}", drive.faults());
}

/// Two northbound lanes side by side in three stretches of 50 m (z 0 to -150), the line between them broken over
/// the first two and solid over the third.
fn three_stretches() -> &'static RoadMap {
    static MAP: OnceLock<RoadMap> = OnceLock::new();
    MAP.get_or_init(|| {
        use road_network::{Beyond, Lane, Line, Network, RoadKind, Side};
        let mut lanes = Vec::new();
        for k in 0..3u32 {
            let line = if k < 2 { Line::Broken } else { Line::Solid };
            let (z0, z1) = (-50.0 * k as f32, -50.0 * (k + 1) as f32);
            let (inner, outer) = (2 * k, 2 * k + 1);
            let lane = |x: f32, left: Side, right: Side, own: u32| Lane {
                centre: vec![[x, z0], [x, z1]],
                width: 3.25,
                kind: RoadKind::Main,
                speed_limit_kmh: Some(50.0),
                street: 0,
                left,
                right,
                next: if k < 2 {
                    vec![Link::Lane(own + 2)]
                } else {
                    Vec::new()
                },
                previous: if k > 0 {
                    vec![Link::Lane(own - 2)]
                } else {
                    Vec::new()
                },
                no_entry: false,
            };
            let kerb = Side {
                line: Line::None,
                beyond: Beyond::Kerb,
            };
            let beside = |other: u32| Side {
                line,
                beyond: Beyond::Lane {
                    lane: other,
                    same_direction: true,
                },
            };
            lanes.push(lane(1.625, kerb, beside(outer), inner));
            lanes.push(lane(4.875, beside(inner), kerb, outer));
        }
        let network = Network {
            name: "three stretches".to_string(),
            streets: vec!["A".to_string()],
            lanes,
            ..Network::default()
        };
        RoadMap::new(network).unwrap()
    })
}

/// Review of slice 3, round 3, F3: astride the line between two lanes all the way, the crossing is judged on every
/// stretch it reaches: one fault where the line turns solid, two stretches on.
#[test]
fn astride_a_line_through_several_stretches_the_solid_one_is_seen() {
    let mut drive = Drive::on(three_stretches(), [3.25, -20.0], NORTH, 10);
    drive.go([3.25, -120.0], 30.0);
    assert_eq!(drive.faults(), vec![FaultKind::SolidLineCrossed]);
    let fault = drive.judge.faults()[0];
    assert!(
        (fault.position[1] - (-100.0 + 2.35)).abs() < 0.3,
        "{fault:?}"
    );
}

/// Two streets of two lanes each way meeting in a bend: north (A, from z = 100 to 0), then east (B, from x = 0 to
/// 100).
const TWO_LANE_BEND: &str = "name = \"bend\"\n\
    [[street]]\nname = \"A\"\nkind = \"side\"\nfrom = [0.0, 100.0]\nto = [0.0, 0.0]\nlanes = 2\nspeed_kmh = 30\n\
    [[street]]\nname = \"B\"\nkind = \"side\"\nfrom = [0.0, 0.0]\nto = [100.0, 0.0]\nlanes = 2\nspeed_kmh = 30\n";

/// Review of slice 3, round 3, F4: following a bend, coming out in the lane beside is following the road, no turn:
/// no indicator or mirror is due, and no lane is wrong for it. Nor is it a lane change (T-2183): the middle crosses
/// no line between lanes on a street.
#[test]
fn round_a_bend_into_the_lane_beside_is_no_turn() {
    let map = generated(TWO_LANE_BEND);
    let mut drive = Drive::on(map, [1.625, 40.0], NORTH, 10);
    drive
        .go([1.625, 11.5], 20.0)
        .go([3.0, 7.5], 13.0)
        .go([6.0, 5.4], 13.0)
        .go([11.5, 4.875], 13.0)
        .go([40.0, 4.875], 20.0);
    let turns: Vec<FaultKind> = drive
        .faults()
        .into_iter()
        .filter(|kind| {
            matches!(
                kind,
                FaultKind::WrongLaneForTurn
                    | FaultKind::ObservationTurning
                    | FaultKind::SignalTurning
                    | FaultKind::ObservationLaneChange
                    | FaultKind::SignalLaneChange
            )
        })
        .collect();
    assert_eq!(turns, vec![], "{:?}", drive.faults());
}

/// Review of slice 3, round 3, F6: a remembered crossing that names a lane the network does not have is refused,
/// as the simulation's checks refuse a snapshot holding it.
#[test]
fn a_crossing_remembered_on_a_lane_not_in_the_network_is_refused() {
    let drive = Drive::new([4.875, -215.0], NORTH, 10);
    let mut judge = drive.judge.clone();
    judge.street_mut().straddles = vec![Straddle {
        lane: u32::MAX,
        left: false,
        faulted: false,
        signalled: [false; 2],
        observed: [false; 2],
        middle: Middle::Unseen,
    }];
    assert!(judge.street_mut().check(district(), 10).is_err());
    assert!(
        judge
            .check_streets(&drive.setup.exercise, Some(district()), 10)
            .is_err()
    );
}

/// Street A, two lanes each way north and south through lights with no left-turn lanes, so each approach's lanes
/// share one group; street B, one lane each way, the minor street. A's northbound lines are at z = 8.25, its group
/// green from tick 0 to 1500 and amber to 1680.
const ONE_GROUP_LIGHTS: &str = "name = \"one group\"\n\
    [[street]]\nname = \"A\"\nkind = \"main\"\nfrom = [0.0, 200.0]\nto = [0.0, -200.0]\nlanes = 2\nspeed_kmh = 50\n\
    [[street]]\nname = \"B\"\nkind = \"side\"\nfrom = [-200.0, 0.0]\nto = [200.0, 0.0]\nlanes = 1\nspeed_kmh = 30\n\
    [[junction]]\nat = [0.0, 0.0]\ncontrol = \"signals\"\nminor = [\"B\"]\n";

/// Review of slice 3, round 4, F1: whether the car could stop for an amber is decided when it first saw that amber,
/// and moving into the lane beside under the same lights does not decide it again.
#[test]
fn moving_into_the_lane_beside_under_the_same_amber_keeps_the_obligation_to_stop() {
    let map = generated(ONE_GROUP_LIGHTS);
    // The front 40 m before the line at 40 km/h when the amber comes at tick 1500 (stopping needs about 32 m); then
    // 52 km/h and into the outer lane, passing the line before red. The lane change, with no indicator or look, is two
    // faults of its own (T-2183).
    let mut drive = Drive::on(map, [1.625, 51.2], NORTH, 1499);
    drive
        .go([1.625, 50.6], 40.0)
        .go([4.875, 30.0], 52.0)
        .go([4.875, -10.0], 52.0);
    assert!(drive.judge.faults().iter().all(|fault| fault.tick < 1680));
    assert_eq!(
        drive.faults(),
        vec![
            FaultKind::ObservationLaneChange,
            FaultKind::SignalLaneChange,
            FaultKind::RedLight
        ]
    );
}

/// Review of slice 3, round 4, F2: a stop made in front of a stop line counts for the whole line across the
/// approach, also where the car, setting off, passes the part in front of the lane beside.
#[test]
fn a_stop_counts_for_the_whole_stop_line_across_the_approach() {
    let map = generated(STOP_CROSSING);
    let z = middle_with_front_on(8.25 + 1.0, NORTH);
    // Setting off, the middle comes into the lane beside: a lane change, indicated and looked for (T-2183).
    let mut drive = Drive::on(map, [3.23, 40.0], NORTH, 10);
    drive.press(Presses::INDICATE_RIGHT);
    drive.go([3.23, z], 20.0);
    drive.look(Look::RightMirror);
    drive
        .stand(40)
        .go([3.35, z - 3.6], 10.0)
        .go([3.35, -30.0], 20.0);
    assert_eq!(drive.faults(), vec![]);
}

/// Review of slice 3, round 4, F3: from across the broken line between the main road's northbound lanes straight on
/// across its solid centre line, with no moment clear of a line between: the solid line is a crossing of its own.
#[test]
fn from_one_line_onto_another_the_solid_one_is_seen() {
    let mut drive = Drive::new([4.875, -220.0], NORTH, 10);
    drive
        .go([4.875, -230.0], 30.0)
        .go([0.5, -242.0], 30.0)
        .go([0.5, -270.0], 30.0);
    let solid = drive
        .faults()
        .into_iter()
        .filter(|kind| *kind == FaultKind::SolidLineCrossed)
        .count();
    assert_eq!(solid, 1, "{:?}", drive.faults());
}

/// Review of slice 3, round 4, F4: astride the line, every corner over it is judged: backing until the rear is over
/// the solid stretch, the front still over the broken one, is one fault.
#[test]
fn a_solid_line_under_any_corner_is_seen() {
    let south = [0.0, 1.0];
    let mut drive = Drive::on(three_stretches(), [3.25, -90.0], south, 10);
    drive.back([3.25, -99.0], 5.0).go([3.25, -90.0], 5.0);
    assert_eq!(drive.faults(), vec![FaultKind::SolidLineCrossed]);
    let fault = drive.judge.faults()[0];
    assert!(
        (fault.position[1] - (-100.0 + 2.35)).abs() < 0.3,
        "{fault:?}"
    );
}

/// Review of slice 3, round 5, F1: the amber is decided when it begins, wherever the line is along the approach,
/// not only once the front is on the last stretch before it. The front 41 m before the outer northbound line (one
/// metre short of the 40 m stretch beside the left-turn lane) at 46 km/h when the amber comes (stopping needs about
/// 40 m), then faster to pass the line before red.
#[test]
fn an_amber_begun_before_the_last_stretch_is_decided_then() {
    let z = middle_with_front_on(-391.75 + 41.0 + 46.0 / 3.6 / 60.0, NORTH);
    let mut drive = Drive::new([4.875, z], NORTH, 1499);
    drive
        .go([4.875, z - 1.0], 46.0)
        .go([4.875, z - 6.0], 49.0)
        .go([4.875, -400.0], 52.0);
    assert!(drive.judge.faults().iter().all(|fault| fault.tick < 1680));
    assert_eq!(drive.faults(), vec![FaultKind::RedLight]);
}

/// Rule 2 of the review of slice 3, round 5: seeded drives at the lights of one group, the amber coming (tick 1500)
/// with the front 5 to 150 m before the line at 10 to 60 km/h, keeping the lane or moving into the lane beside, on
/// the network as generated or given with a point every metre and cut across the road at seeded places. The test
/// works the verdict out itself from the profile's terms: the car could stop if its reaction distance and braking
/// distance at its speed then fit in the distance to the line, and passing on that amber is then a red light; a car
/// that could not stop passes freely while the amber lasts; passing on red is a red light. Cases within half a metre
/// of could-stop are left out.
#[test]
fn an_amber_is_judged_by_where_and_how_fast_the_car_was_when_it_came_however_the_road_is_cut() {
    use road_network::transform::{cut_across, densify, seeded_cuts};
    let seed = 0x5EED_0502u64;
    let plain = generated(ONE_GROUP_LIGHTS);
    let network = plain.network().clone();
    let cut: &'static RoadMap = Box::leak(Box::new(
        RoadMap::new(densify(
            &cut_across(&network, &seeded_cuts(&network, seed, 30)),
            1.0,
        ))
        .unwrap(),
    ));
    let profile = profile();
    let mut state = seed;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % 1_000_000) as f32 / 1_000_000.0
    };
    let line = 8.25;
    let (mut ran, mut free) = (0, 0);
    for case in 0..160 {
        let distance = 5.0 + next() * 145.0;
        let kmh = 10.0 + next() * 50.0;
        let change = next() < 0.5;
        let on_cut = next() < 0.5;
        let after_red = case % 4 == 3;
        let v = kmh / 3.6;
        let needed = v * profile.reaction_s + v * v / (2.0 * profile.amber_braking_mps2);
        if (distance - needed).abs() < 0.5 {
            continue;
        }
        let expected = usize::from(after_red || distance >= needed);
        // Heading north: the front 2.35 m ahead of the middle, the line at z = 8.25.
        let middle = line + distance + 2.35;
        let x = if change { 1.625 } else { 4.875 };
        let map = if on_cut { cut } else { plain };
        let mut drive = Drive::on(map, [x, middle + v / 60.0], NORTH, 1498);
        drive.go([x, middle], kmh).go([x, middle - v / 60.0], kmh);
        // Then on to pass the line about 1.5 s into the amber, or 0.5 s into the red.
        let left = middle - v / 60.0 - 2.35 - line;
        let seconds = if after_red { 3.5 } else { 1.5 };
        let speed = (left / seconds * 3.6).max(1.0);
        let end = line - 5.0 - 2.35;
        if change {
            drive.go([4.875, line + 2.35 + left / 2.0], speed);
        }
        drive.go([4.875, end], speed);
        let red_lights = drive
            .faults()
            .iter()
            .filter(|kind| **kind == FaultKind::RedLight)
            .count();
        assert_eq!(
            red_lights,
            expected,
            "seed {seed:#x}, case {case}: amber with the front {distance:.2} m before the line at {kmh:.1} km/h \
             (stopping needs {needed:.2} m), {} the lane, {}, passing {}",
            if change {
                "moving over from"
            } else {
                "keeping"
            },
            if on_cut {
                "the road cut"
            } else {
                "the road as generated"
            },
            if after_red { "on red" } else { "on amber" }
        );
        if expected == 1 { ran += 1 } else { free += 1 }
    }
    assert!(
        ran >= 20 && free >= 20,
        "seed {seed:#x}: {ran} red lights, {free} passed freely"
    );
}

/// Review of slice 3, round 6, F4: the amber and the crossing ask one question, which line owns the place. With a
/// left-turn lane under a group of its own, the front exactly on the line between it and the outer lane, 10 m before
/// the lines at 40 km/h when the outer group turns amber (stopping needs about 32 m), then across during the amber:
/// no red light.
#[test]
fn on_the_line_between_two_groups_the_amber_and_the_crossing_name_one_line() {
    let map = generated(&ONE_GROUP_LIGHTS.replace(
        "minor = [\"B\"]\n",
        "minor = [\"B\"]\nleft_turn_lane_m = 40.0\n",
    ));
    let x = exactly(3.25, 3.25, |x| {
        let corners = outline([x, 20.0], NORTH);
        mean(corners[0], corners[1])[0]
    });
    let z = middle_with_front_on(8.25 + 10.0, NORTH);
    let v = 40.0 / 3.6;
    let mut drive = Drive::on(map, [x, z + v / 60.0], NORTH, 1498);
    drive.go([x, z], 40.0).go([x, -10.0], 40.0);
    let red_lights = drive
        .faults()
        .into_iter()
        .filter(|kind| *kind == FaultKind::RedLight)
        .count();
    assert_eq!(red_lights, 0, "{:?}", drive.faults());
}

/// The two northbound lines meet just past the lanes' ends, within the accepted join tolerance.
/// Try the original approach and short final pieces. Keep the front exactly between the lanes.
fn shifted_approach(text: &str, check: impl Fn(&'static RoadMap, Point, u64)) {
    let mut network = district_gen::generate_from_toml(text).unwrap();
    let x = exactly(3.25, 3.25, |x| {
        let corners = outline([x, 20.0], NORTH);
        mean(corners[0], corners[1])[0]
    });
    let z = 8.25 - 0.03125;
    for line in &mut network.stop_lines {
        if line.ends.iter().all(|p| p[1] == 8.25) {
            for end in &mut line.ends {
                end[1] = z;
            }
        }
    }
    let seed = 0x5EED_2307;
    let mut rng = Rng::new(seed);
    for i in 0..5 {
        let cut = 8.25 + (10 + rng.below(80)) as f32 / 1000.0;
        let cuts = [[[-12.0, cut], [12.0, cut]]];
        let n =
            road_network::transform::cut_across_with(&network, &cuts[..usize::from(i > 0)], 0.005);
        let map = Box::leak(Box::new(RoadMap::new(n).unwrap()));
        check(map, [x, middle_with_front_on(z, NORTH)], seed);
    }
}

#[test]
fn a_stop_on_a_shifted_shared_line_counts_for_the_crossing() {
    shifted_approach(STOP_CROSSING, |map, at, seed| {
        let mut drive = Drive::on(map, [at[0], 14.0], NORTH, 10);
        drive.go(at, 10.0).stand(40).go([at[0], 8.0], 10.0);
        assert!(
            !drive.faults().contains(&FaultKind::StopSignNotStopped),
            "seed {seed:#x}: {:?}",
            drive.faults()
        );
        let mut rolling = Drive::on(map, [at[0], 14.0], NORTH, 10);
        rolling.go(at, 10.0).go([at[0], 8.0], 10.0);
        assert_eq!(
            rolling
                .faults()
                .iter()
                .filter(|&&kind| kind == FaultKind::StopSignNotStopped)
                .count(),
            1,
            "seed {seed:#x}: {:?}",
            rolling.faults()
        );
    });
}

#[test]
fn amber_between_the_lane_end_and_the_shifted_line_keeps_its_group() {
    let lights = ONE_GROUP_LIGHTS.replace(
        "minor = [\"B\"]\n",
        "minor = [\"B\"]\nleft_turn_lane_m = 40.0\n",
    );
    shifted_approach(&lights, |map, [x, z], seed| {
        // Amber starts at tick 1500 with the front still just short of the paint.
        let mut drive = Drive::on(map, [x, z + 0.2], NORTH, 1498);
        drive.tick([x, z + 0.015625], NORTH, 40.0 / 3.6);
        drive.tick([x, z - 0.17], NORTH, 40.0 / 3.6);
        assert!(
            !drive.faults().contains(&FaultKind::RedLight),
            "seed {seed:#x}: {:?}",
            drive.faults()
        );
        // The same crossing late in amber, after ample room to stop.
        let mut early = Drive::on(map, [x, z + 6.0], NORTH, 1498);
        early.go([x, z - 0.2], 10.0);
        assert_eq!(
            early
                .faults()
                .iter()
                .filter(|&&kind| kind == FaultKind::RedLight)
                .count(),
            1,
            "seed {seed:#x}: {:?}",
            early.faults()
        );
    });
}

/// The district with stop line `index` moved by `shift` (both ends), within the accepted tolerance.
fn with_line_moved(index: usize, shift: Point) -> &'static RoadMap {
    let mut network = district().network().clone();
    for end in network.stop_lines[index].ends.iter_mut() {
        *end = [end[0] + shift[0], end[1] + shift[1]];
    }
    Box::leak(Box::new(RoadMap::new(network).unwrap()))
}

/// Drives straight across stop line `index` of `map`, along its lane, from 20 m before it to 12 m beyond, at
/// `start`; the faults raised.
fn across_line(map: &'static RoadMap, index: usize, start: u64) -> Vec<FaultKind> {
    let line = map.network().stop_lines[index];
    let lane = road_network::Link::Lane(line.lane);
    let (end, d) = map.point_at(lane, map.length(lane));
    let back = |m: f32| [end[0] - d[0] * m, end[1] - d[1] * m];
    let mut drive = Drive::on(map, back(22.35), d, start);
    drive.go(back(-12.0), 30.0);
    drive.faults()
}

/// A tick from which group `group` shows red for at least ten seconds.
fn red_for_ten_seconds(map: &RoadMap, group: u32) -> u64 {
    let road = RoadState::new(map);
    let profile = profile();
    (0..20_000u64)
        .step_by(30)
        .find(|&t| {
            (t..t + 600)
                .step_by(30)
                .all(|u| road.light(map, &profile, group, u) == Light::Red)
        })
        .unwrap()
}

/// Review of slice 4, round 1, F10: the outer northbound line at the lights moved 1 cm forward, which the network
/// accepts, is still the line a crossing on red is judged at.
#[test]
fn a_line_moved_within_the_tolerance_still_judges_a_red_light() {
    let base = district();
    let index = base
        .network()
        .stop_lines
        .iter()
        .position(|line| {
            let end = *base.network().lanes[line.lane as usize]
                .centre
                .last()
                .unwrap();
            (end[0] - 4.875).abs() < 0.01 && (end[1] + 391.75).abs() < 0.01
        })
        .unwrap();
    let map = with_line_moved(index, [0.0, -0.01]);
    let StopKind::Signal(group) = map.network().stop_lines[index].kind else {
        panic!()
    };
    let faults = across_line(map, index, red_for_ten_seconds(map, group));
    assert!(faults.contains(&FaultKind::RedLight), "{faults:?}");
}

/// Slice 3, round 6, F4's class, walked (review of slice 4, round 1, F10): every signal and stop line of the district,
/// moved by seeded offsets along and across within the tolerance the network accepts, is still the line a crossing is
/// judged at: on red, a red light; at a stop sign without stopping, a stop sign not stopped.
#[test]
fn every_line_moved_within_the_tolerance_is_still_judged() {
    let seed = 0x5EED_4701u64;
    let mut state = seed;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % 1_000_000) as f32 / 1_000_000.0
    };
    let base = district();
    let mut judged = 0;
    for (index, line) in base.network().stop_lines.iter().enumerate() {
        let lane = road_network::Link::Lane(line.lane);
        let (_, d) = base.point_at(lane, base.length(lane));
        let r = [-d[1], d[0]];
        let tolerance = road_network::JOIN_M * 0.98;
        for _ in 0..2 {
            let (along, across) = (
                (next() * 2.0 - 1.0) * tolerance * 0.7,
                (next() * 2.0 - 1.0) * tolerance * 0.7,
            );
            let shift = [d[0] * along + r[0] * across, d[1] * along + r[1] * across];
            let map = with_line_moved(index, shift);
            let (start, expected) = match line.kind {
                StopKind::Signal(group) => (red_for_ten_seconds(map, group), FaultKind::RedLight),
                StopKind::Stop => (100, FaultKind::StopSignNotStopped),
                StopKind::GiveWay => continue,
            };
            let faults = across_line(map, index, start);
            assert!(
                faults.contains(&expected),
                "seed {seed:#x}: stop line {index} moved {along:.3} m along and {across:.3} m across: {faults:?}"
            );
            judged += 1;
        }
    }
    assert!(judged >= 10, "seed {seed:#x}: {judged} lines judged");
}

/// Review of slice 4, round 2, F3: the approach to the lights split 5 cm before its line (the stop line on the 5 cm
/// piece), which the network accepts: a crossing on red is still a red light.
#[test]
fn a_line_at_the_end_of_a_very_short_piece_is_still_judged() {
    let base = district();
    let index = base
        .network()
        .stop_lines
        .iter()
        .position(|line| {
            let end = *base.network().lanes[line.lane as usize]
                .centre
                .last()
                .unwrap();
            (end[0] - 4.875).abs() < 0.01 && (end[1] + 391.75).abs() < 0.01
        })
        .unwrap();
    let lane = road_network::Link::Lane(base.network().stop_lines[index].lane);
    let (p, d) = base.point_at(lane, base.length(lane) - 0.05);
    let r = [-d[1], d[0]];
    let network = road_network::transform::cut_across_with(
        base.network(),
        &[[
            [p[0] - r[0] * 12.0, p[1] - r[1] * 12.0],
            [p[0] + r[0] * 12.0, p[1] + r[1] * 12.0],
        ]],
        0.01,
    );
    let map: &'static RoadMap = Box::leak(Box::new(RoadMap::new(network).unwrap()));
    let StopKind::Signal(group) = map.network().stop_lines[index].kind else {
        panic!()
    };
    let faults = across_line(map, index, red_for_ten_seconds(map, group));
    assert!(faults.contains(&FaultKind::RedLight), "{faults:?}");
}

/// Slice 3, round 6, F4's class (review of slice 4, round 2, F3): every signal and stop line of the district at the end
/// of a lane cut at a seeded distance before it, from a centimetre to 60 cm, is still the line a crossing is judged at.
#[test]
fn every_line_at_the_end_of_a_short_piece_is_still_judged() {
    let seed = 0x5EED_4C01u64;
    let mut state = seed;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % 1_000_000) as f32 / 1_000_000.0
    };
    let base = district();
    let mut judged = 0;
    for (index, line) in base.network().stop_lines.iter().enumerate() {
        let (start, expected) = match line.kind {
            StopKind::Signal(group) => (red_for_ten_seconds(base, group), FaultKind::RedLight),
            StopKind::Stop => (100, FaultKind::StopSignNotStopped),
            StopKind::GiveWay => continue,
        };
        let lane = road_network::Link::Lane(line.lane);
        let piece = 0.01 + next() * 0.59;
        let (p, d) = base.point_at(lane, base.length(lane) - piece);
        let r = [-d[1], d[0]];
        let network = road_network::transform::cut_across_with(
            base.network(),
            &[[
                [p[0] - r[0] * 12.0, p[1] - r[1] * 12.0],
                [p[0] + r[0] * 12.0, p[1] + r[1] * 12.0],
            ]],
            0.005,
        );
        let map: &'static RoadMap = Box::leak(Box::new(RoadMap::new(network).unwrap()));
        let faults = across_line(map, index, start);
        assert!(
            faults.contains(&expected),
            "seed {seed:#x}: stop line {index} at the end of a {piece:.3} m piece: {faults:?}"
        );
        judged += 1;
    }
    // The district has eight signal and stop lines.
    assert!(judged >= 8, "seed {seed:#x}: {judged} lines judged");
}

// Lane changes (T-2183). The main road's northbound lanes between z = -215 and -300, where the line between them is
// broken: from the outer lane (x = 4.875) into the inner (x = 1.625) is a lane change to the left. The middle is
// across once it is the touch margin (0.02 m) past the line at x = 3.25.

const SOUTH: Point = [0.0, 1.0];

/// At 30 km/h from z = -215: 20 m straight on, then `before` (the indicator, a look, or nothing), 10 m on, the move
/// into the lane beside on the left (`left`) or on the right over 20 m, and 25 m on. The outline reaches the line
/// about 87 ticks after `before`, and the middle is across about 146 ticks after it.
fn lane_change(left: bool, before: impl FnOnce(&mut Drive)) -> Drive {
    let (from, to) = if left { (4.875, 1.625) } else { (1.625, 4.875) };
    let mut drive = Drive::new([from, -215.0], NORTH, 10);
    drive.go([from, -235.0], 30.0);
    before(&mut drive);
    drive
        .go([from, -245.0], 30.0)
        .go([to, -265.0], 30.0)
        .go([to, -290.0], 30.0);
    drive
}

/// `ticks` ticks north at 30 km/h, moving `dx` sideways each tick, still facing north.
fn ahead(drive: &mut Drive, ticks: u32, dx: f32) {
    let v = 30.0 / 3.6;
    for _ in 0..ticks {
        let at = [drive.at[0] + dx, drive.at[1] - v / 60.0];
        drive.tick(at, NORTH, v);
    }
}

/// The lane changes' faults among a drive's faults.
fn lane_changes(drive: &Drive) -> Vec<FaultKind> {
    drive
        .faults()
        .into_iter()
        .filter(|kind| {
            matches!(
                kind,
                FaultKind::ObservationLaneChange | FaultKind::SignalLaneChange
            )
        })
        .collect()
}

/// T-2183: a lane change needs the indicator and the mirror on its side, each missing one a fault of its own, dated
/// on the tick the middle came across.
#[test]
fn a_lane_change_without_the_indicator_or_the_mirror_on_its_side_is_a_fault_for_each() {
    use FaultKind::{ObservationLaneChange as Unobserved, SignalLaneChange as Unsignalled};
    for left in [true, false] {
        let (own, other) = if left {
            (
                (Presses::INDICATE_LEFT, Look::LeftMirror),
                (Presses::INDICATE_RIGHT, Look::RightMirror),
            )
        } else {
            (
                (Presses::INDICATE_RIGHT, Look::RightMirror),
                (Presses::INDICATE_LEFT, Look::LeftMirror),
            )
        };
        let cases = [
            ("both", Some(own.0), Some(own.1), vec![]),
            ("no indicator", None, Some(own.1), vec![Unsignalled]),
            ("no look", Some(own.0), None, vec![Unobserved]),
            ("neither", None, None, vec![Unobserved, Unsignalled]),
            (
                "the other indicator",
                Some(other.0),
                Some(own.1),
                vec![Unsignalled],
            ),
            (
                "the other mirror",
                Some(own.0),
                Some(other.1),
                vec![Unobserved],
            ),
        ];
        let way = if left { "left" } else { "right" };
        for (case, press, look, expected) in cases {
            let drive = lane_change(left, |drive| {
                if let Some(press) = press {
                    drive.press(press);
                }
                if let Some(look) = look {
                    drive.look(look);
                }
            });
            assert_eq!(drive.faults(), expected, "to the {way}, {case}");
            // The first tick across moves the middle 0.022 m sideways, so it is that close to 3.25 -/+ 0.02.
            let across = if left { 3.23 } else { 3.27 };
            for fault in drive.judge.faults() {
                assert!(
                    (fault.position[0] - across).abs() < 0.03,
                    "to the {way}, {case}: {fault:?}"
                );
            }
        }
    }
}

/// Review of T-2183's plan, round 2: the middle is placed against the line on the tick the outline reaches it, so a
/// middle across on the very next tick is judged; so is one of a car that starts astride, 1 cm short of the line.
#[test]
fn a_middle_across_the_line_on_the_tick_after_the_outline_reached_it_is_judged() {
    let v = 30.0 / 3.6;
    // (to the left, the middle's x on the first tick, then on the next): the outline reaching the line on the first
    // tick, then astride from the start.
    for (left, first, then) in [
        (true, 4.16, 3.22),
        (false, 2.34, 3.28),
        (true, 3.26, 3.22),
        (false, 3.24, 3.28),
    ] {
        let mut drive = Drive::new([first, -240.0], NORTH, 10);
        drive.tick([first, -240.0 - v / 60.0], NORTH, v);
        drive.tick([then, -240.0 - 2.0 * v / 60.0], NORTH, v);
        ahead(&mut drive, 60, 0.0);
        assert_eq!(
            drive.faults(),
            vec![
                FaultKind::ObservationLaneChange,
                FaultKind::SignalLaneChange
            ],
            "to the {}, from x = {first}",
            if left { "left" } else { "right" }
        );
    }
}

/// T-2183: the indicator and the look count as they were when the outline reached the line, however they are when
/// the middle comes across: shown 60 ticks then is enough and 59 is not, a look 180 ticks old counts and one 181 old
/// does not; and the hazard lights make the indicator no signal. Here the car moves 0.05 m left a tick: the outline
/// reaches the line on the 15th tick of the move and the middle is across on the 33rd.
#[test]
fn the_indicator_and_the_look_count_as_they_were_when_the_outline_reached_the_line() {
    // The indicator shown `shown` ticks when the outline reaches the line and switched off before the middle comes
    // across; the left mirror looked at as the move begins.
    let indicator = |shown: u32| {
        let mut drive = Drive::new([4.875, -230.0], NORTH, 10);
        drive.press(Presses::INDICATE_LEFT);
        ahead(&mut drive, shown - 15, 0.0);
        drive.look(Look::LeftMirror);
        ahead(&mut drive, 20, -0.05);
        drive.press(Presses::INDICATE_LEFT);
        ahead(&mut drive, 20, -0.05);
        ahead(&mut drive, 30, 0.0);
        drive.faults()
    };
    assert_eq!(indicator(60), vec![]);
    assert_eq!(indicator(59), vec![FaultKind::SignalLaneChange]);
    // The left mirror looked at `age` ticks before the outline reaches the line, and 18 ticks more before the middle
    // comes across; the indicator on throughout.
    let look = |age: u32| {
        let mut drive = Drive::new([4.875, -230.0], NORTH, 10);
        drive.press(Presses::INDICATE_LEFT);
        drive.look(Look::LeftMirror);
        ahead(&mut drive, age - 15, 0.0);
        ahead(&mut drive, 40, -0.05);
        ahead(&mut drive, 30, 0.0);
        drive.faults()
    };
    assert_eq!(look(180), vec![]);
    assert_eq!(look(181), vec![FaultKind::ObservationLaneChange]);
    let hazard = lane_change(true, |drive| {
        drive.press(Presses::INDICATE_LEFT);
        drive.press(Presses::HAZARD);
        drive.look(Look::LeftMirror);
    });
    assert_eq!(hazard.faults(), vec![FaultKind::SignalLaneChange]);
}

/// T-2183: an indicator and a look given once the outline is on the line count when they are in time for the middle
/// coming across; an indicator in time for neither moment does not. Here the car moves 0.01 m left a tick: the
/// outline reaches the line on the 71st tick of the move and the middle is across on the 165th.
#[test]
fn an_indicator_and_a_look_given_on_the_line_count_when_in_time_for_the_middle() {
    let late = |press_at: u32| {
        let mut drive = Drive::new([4.875, -230.0], NORTH, 10);
        ahead(&mut drive, 20, 0.0);
        ahead(&mut drive, 80, -0.01);
        drive.look(Look::LeftMirror);
        ahead(&mut drive, press_at - 80, -0.01);
        drive.press(Presses::INDICATE_LEFT);
        ahead(&mut drive, 200 - press_at, -0.01);
        ahead(&mut drive, 30, 0.0);
        drive.faults()
    };
    // Shown 85 ticks when the middle comes across, then 15.
    assert_eq!(late(80), vec![]);
    assert_eq!(late(150), vec![FaultKind::SignalLaneChange]);
}

/// T-2183: one judgement for each crossing. The middle going back and forth over the line three times while the
/// outline stays across it is one lane change; the outline clear of the line by more than the release margin, and
/// then over again, is a second.
#[test]
fn a_middle_weaving_over_the_line_is_one_lane_change_until_the_outline_is_clear_of_it() {
    use FaultKind::{ObservationLaneChange as Unobserved, SignalLaneChange as Unsignalled};
    let mut drive = Drive::new([4.875, -230.0], NORTH, 10);
    ahead(&mut drive, 20, 0.0);
    // The middle at x = 3.075, across since the 33rd tick.
    ahead(&mut drive, 36, -0.05);
    for _ in 0..3 {
        ahead(&mut drive, 6, 0.05);
        ahead(&mut drive, 6, -0.05);
    }
    assert_eq!(drive.faults(), vec![Unobserved, Unsignalled]);
    // Back to x = 4.375, the left corners 0.225 m clear of the line; then over again.
    ahead(&mut drive, 26, 0.05);
    ahead(&mut drive, 10, 0.0);
    ahead(&mut drive, 30, -0.05);
    assert_eq!(
        drive.faults(),
        vec![Unobserved, Unsignalled, Unobserved, Unsignalled]
    );
}

/// T-2183: only a car driving forwards and facing along the lanes changes lanes. Facing south in the northbound
/// lanes and moving from one into the other, or backing over the line into the lane beside, is no lane change.
#[test]
fn facing_against_the_lanes_or_backing_over_the_line_is_no_lane_change() {
    let mut against = Drive::new([4.875, -290.0], SOUTH, 10);
    against
        .go([4.875, -285.0], 20.0)
        .go([1.625, -265.0], 20.0)
        .go([1.625, -250.0], 20.0);
    assert_eq!(lane_changes(&against), vec![], "{:?}", against.faults());
    let mut backing = Drive::new([4.875, -260.0], NORTH, 10);
    backing
        .back([4.875, -255.0], 5.0)
        .back([1.625, -240.0], 5.0)
        .back([1.625, -235.0], 5.0);
    assert_eq!(lane_changes(&backing), vec![], "{:?}", backing.faults());
}

/// T-2183: moving over the centre line into the lane going the other way, and back, is no lane change (South street,
/// as in the recorded drive district-wrong-way).
#[test]
fn into_the_lane_going_the_other_way_and_back_is_no_lane_change() {
    let mut drive = Drive::new([-100.0, -198.375], EAST, 10);
    drive
        .go([-90.0, -198.375], 25.0)
        .go([-80.0, -201.625], 25.0)
        .go([-55.0, -201.625], 25.0)
        .go([-45.0, -198.375], 25.0)
        .go([-30.0, -198.375], 25.0);
    assert_eq!(lane_changes(&drive), vec![], "{:?}", drive.faults());
}

/// T-2183: a crossing whose middle passes through a junction is no lane change. The outline reaching the line before
/// the stop junction on the main road (its box from z = -191.75 to -208.25) and the middle coming out of it across
/// the line raises nothing; a middle coming out on the near side and crossing in the street after is judged.
#[test]
fn a_crossing_made_in_a_junction_is_no_lane_change_and_one_after_it_is() {
    let mut through = Drive::new([4.875, -170.0], NORTH, 10);
    through
        .go([4.875, -180.0], 30.0)
        .go([4.0, -188.0], 30.0)
        .go([2.8, -212.0], 30.0)
        .go([1.625, -230.0], 30.0)
        .go([1.625, -250.0], 30.0);
    assert_eq!(lane_changes(&through), vec![], "{:?}", through.faults());
    let mut after = Drive::new([4.875, -170.0], NORTH, 10);
    after
        .go([4.875, -180.0], 30.0)
        .go([4.0, -188.0], 30.0)
        .go([3.6, -212.0], 30.0)
        .go([2.6, -230.0], 30.0)
        .go([1.625, -250.0], 30.0);
    assert_eq!(
        lane_changes(&after),
        vec![
            FaultKind::ObservationLaneChange,
            FaultKind::SignalLaneChange
        ],
        "{:?}",
        after.faults()
    );
}

/// T-2183: where the road is cut, the crossing goes on along the lanes joined end to end. A lane change whose middle
/// comes across where one stretch ends and the next begins (z = -50) is judged once.
#[test]
fn a_lane_change_across_the_end_of_a_stretch_is_judged_once() {
    let mut drive = Drive::on(three_stretches(), [4.875, -10.0], NORTH, 10);
    drive
        .go([4.875, -30.0], 30.0)
        .go([1.625, -69.5], 30.0)
        .go([1.625, -90.0], 30.0);
    assert_eq!(
        drive.faults(),
        vec![
            FaultKind::ObservationLaneChange,
            FaultKind::SignalLaneChange
        ]
    );
    let fault = drive.judge.faults()[0];
    assert!((fault.position[1] - (-50.0)).abs() < 0.3, "{fault:?}");
}

/// T-2183: the judge's memory restored from its bytes judges a lane change as the whole drive does: taken on the tick
/// the outline reaches the line, while the middle is still on the near side, and once it is across.
#[test]
fn a_lane_change_is_judged_once_across_a_snapshot_of_the_judges_memory() {
    let run = |snapshot: Option<u32>| {
        let mut drive = Drive::new([4.875, -230.0], NORTH, 10);
        ahead(&mut drive, 20, 0.0);
        for k in 1..=60 {
            ahead(&mut drive, 1, -0.05);
            if snapshot == Some(k) {
                let bytes = postcard::to_stdvec(&drive.judge).unwrap();
                drive.judge = postcard::from_bytes(&bytes).unwrap();
            }
        }
        ahead(&mut drive, 30, 0.0);
        drive.judge.faults().to_vec()
    };
    let whole = run(None);
    assert_eq!(
        whole.iter().map(|fault| fault.kind).collect::<Vec<_>>(),
        vec![
            FaultKind::ObservationLaneChange,
            FaultKind::SignalLaneChange
        ]
    );
    for k in [15, 25, 40] {
        assert_eq!(run(Some(k)), whole, "restored after tick {k} of the move");
    }
}

/// T-2183: the middle counts as across only once it is the touch margin past the line, so a middle held within a
/// centimetre either side of the line for 2 s is no lane change.
#[test]
fn a_middle_held_along_the_line_is_no_lane_change() {
    let mut drive = Drive::new([3.26, -230.0], NORTH, 10);
    for k in 0..12 {
        ahead(&mut drive, 1, if k % 2 == 0 { -0.02 } else { 0.02 });
        ahead(&mut drive, 9, 0.0);
    }
    assert_eq!(drive.faults(), vec![]);
}

/// A van whose exercise and street requirements can be told apart from the car's.
/// Depart cleanly, then let both departure looks expire before making any more.
fn van(x: f32, z: f32) -> Drive {
    let mut d = Drive::new([x, z], NORTH, 10);
    d.setup.vehicle.class = crate::VehicleClass::Van;
    let v = d.setup.rules.observation.van.as_mut().unwrap();
    v.turning_left = vec![vec![Look::LeftShoulder]];
    v.turning_right = vec![vec![Look::RightShoulder]];
    v.changing_lane_left = vec![vec![Look::RightMirror], vec![Look::LeftShoulder]];
    v.changing_lane_right = vec![vec![Look::LeftMirror], vec![Look::RightShoulder]];
    d.look(Look::RightMirror);
    ahead(&mut d, 181, 0.0);
    assert!(d.faults().is_empty());
    d
}

#[test]
fn junction_entry_uses_the_driven_class() {
    for (x, z, exit, signal, mirror, shoulder) in [
        (
            4.875,
            -198.375,
            30.0,
            Presses::INDICATE_RIGHT,
            Look::RightMirror,
            Look::RightShoulder,
        ),
        (
            1.625,
            -201.625,
            -30.0,
            Presses::INDICATE_LEFT,
            Look::LeftMirror,
            Look::LeftShoulder,
        ),
    ] {
        for (early, late, clean) in [
            (shoulder, Look::Ahead, true),
            (mirror, Look::Ahead, false),
            (Look::Ahead, shoulder, false),
        ] {
            let mut d = van(x, -145.0);
            d.press(signal);
            d.go([x, -185.0], 25.0);
            d.look(early);
            d.go([x, z], 20.0);
            let entry = d.judge.street_mut().entry.unwrap();
            assert!((entry.place[1] + 191.75).abs() < 0.2);
            d.look(late);
            d.go([exit, z], 20.0);
            if clean {
                assert!(d.faults().is_empty(), "{x} {early:?}: {:?}", d.faults());
            } else {
                assert_eq!(
                    d.faults(),
                    [FaultKind::ObservationTurning],
                    "{x} {early:?} {late:?}"
                );
                let fault = d.judge.faults()[0];
                assert_eq!((fault.tick, fault.position), (entry.tick, entry.place));
            }
        }
    }
}

#[test]
fn lane_checks_must_be_complete_at_one_instant() {
    for (x, dx, signal, car, mirror, shoulder) in [
        (
            4.875,
            -0.05,
            Presses::INDICATE_LEFT,
            Look::LeftMirror,
            Look::RightMirror,
            Look::LeftShoulder,
        ),
        (
            1.625,
            0.05,
            Presses::INDICATE_RIGHT,
            Look::RightMirror,
            Look::LeftMirror,
            Look::RightShoulder,
        ),
    ] {
        // Relative to the start of lateral motion. First contact at 15, crossing at 33.
        for (look, first, second, clean) in [
            (mirror, -165, -164, true),  // both at contact only
            (mirror, 20, 21, true),      // both at crossing only
            (mirror, -165, 20, false),   // never together
            (mirror, -166, -165, false), // mirror already 181 ticks old
            (car, -165, -164, false),
            (car, 20, 21, false),
        ] {
            let mut d = van(x, -215.0);
            d.press(signal);
            for t in -166..=33 {
                if t > -166 {
                    ahead(&mut d, 1, if t > 0 { dx } else { 0.0 });
                }
                if t == first {
                    d.look(look);
                }
                if t == second {
                    d.look(shoulder);
                }
                if [14, 15, 32, 33].contains(&t) {
                    let crossings = &d.judge.street_mut().straddles;
                    assert_eq!(crossings.is_empty(), t == 14, "tick {t}");
                    if t >= 15 {
                        assert_eq!(crossings[0].middle == Middle::Crossed, t == 33, "tick {t}");
                    }
                }
                if t < 33 {
                    assert!(d.faults().is_empty());
                }
            }
            let expected = if clean {
                vec![]
            } else {
                vec![FaultKind::ObservationLaneChange]
            };
            assert_eq!(
                d.faults(),
                expected,
                "lane {x} {look:?} at {first}, shoulder at {second}"
            );
            if let Some(fault) = d.judge.faults().first() {
                assert_eq!((fault.tick, fault.position), (d.now, d.at));
            }
        }
    }
}

#[test]
fn only_subsequent_forward_starts_in_traffic_are_exempt() {
    let mut d = Drive::new([4.875, -220.0], NORTH, 10);
    d.setup.vehicle.class = crate::VehicleClass::Van;
    // The seeded centre mirror is fitted but excluded for the van.
    d.go([4.875, -225.0], 15.0);
    assert_eq!(d.faults(), [FaultKind::ObservationMovingOff]);
    d.stand(200).go([4.875, -230.0], 15.0);
    assert_eq!(d.faults(), [FaultKind::ObservationMovingOff]);
    d.stand(200).back([4.875, -228.0], 5.0);
    assert_eq!(
        d.faults(),
        [
            FaultKind::ObservationMovingOff,
            FaultKind::ObservationReversing
        ]
    );

    let corners = district().network().bays[0].area;
    let centre = mean(corners[0], corners[2]);
    // Drive half a metre to the centre, then start again while still inside the bay.
    let mut bay = Drive::new([centre[0] + 0.5, centre[1]], WEST, 10);
    bay.setup.vehicle.class = crate::VehicleClass::Van;
    bay.look(Look::LeftMirror);
    bay.go(centre, 4.0).stand(200);
    assert!(bay.road.centre.is_none());
    assert!(bay.faults().is_empty());
    bay.go([centre[0] - 0.5, centre[1]], 4.0);
    assert_eq!(bay.faults(), [FaultKind::ObservationMovingOff]);
}
