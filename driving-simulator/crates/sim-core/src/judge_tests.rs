//! Unit tests of the fault engine (`judge.rs`), on made-up moments: each kind is raised at the tick and place
//! it happens, once per event, two events in one tick give two faults in a fixed order, the tolerances end at
//! exact ticks, a clean moment raises nothing, and nothing is judged after the finish.

use super::*;
use crate::{Input, Look, Presses};

fn rules() -> DriveRules<'static> {
    static SETUP: std::sync::OnceLock<crate::SimConfig> = std::sync::OnceLock::new();
    SETUP.get_or_init(crate::tests::sedan).drive_rules()
}

/// A free exercise from the origin with the given extra lines, speed limit 30 km/h.
fn exercise(extra: &str) -> Exercise {
    Exercise::from_toml(&format!(
        "key = \"t\"\nspeed_limit_kmh = 30.0\nstart = {{ x_m = 0.0, z_m = 0.0, heading_deg = 0.0 }}\n{extra}\n"
    ))
    .unwrap()
}

/// The outline of a car 1.8 by 4.7 m centred at (x, z), facing north.
fn outline(x: f32, z: f32) -> [[f32; 2]; 4] {
    [[-0.9, -2.35], [0.9, -2.35], [0.9, 2.35], [-0.9, 2.35]].map(|[a, b]| [x + a, z + b])
}

/// A moment of a car at (x, z) facing north, driving at `speed` m/s in D, wheels straight, brake released.
fn at(now: u64, x: f32, z: f32, speed: f32, controls: &Controls) -> Moment<'_> {
    Moment {
        contacts: &[],
        now,
        outline: outline(x, z),
        centre: [x, z],
        speed,
        steering: 0.0,
        selector: Selector::Drive,
        brake: 0.0,
        controls,
    }
}

/// Runs one moment and returns the kinds raised in it.
fn judge(judge: &mut Judge, exercise: &Exercise, moment: &Moment) -> Vec<FaultKind> {
    let before = judge.faults().len();
    judge.update(
        moment,
        exercise,
        rules(),
        None,
        &mut Rng::new(1),
        &mut Vec::new(),
    );
    judge.faults()[before..].iter().map(|f| f.kind).collect()
}

fn looked(controls: &mut Controls, looks: &[Look], now: u64) {
    for look in looks {
        controls.apply(
            &Input {
                look: *look,
                ..Input::default()
            },
            now,
        );
    }
}

#[test]
fn a_touch_is_one_fault_at_its_tick_and_place_and_resting_against_it_raises_no_more() {
    let exercise =
        exercise("lines = [{ x0 = 1.0, z0 = -10.0, x1 = 1.15, z1 = 10.0 }]\ngoal = \"free\"");
    let controls = Controls::default();
    let mut j = Judge::new(&exercise, 0);
    // The car's right side at x = 0.9 + offset: clear of the line at 0.0, touching from 0.09 (within the 0.02
    // touch margin of x = 1.0), resting against it, wobbling back within the 0.1 release margin, then clear.
    let offsets = [0.0, 0.05, 0.09, 0.2, 0.15, 0.03, 0.09, -0.05, 0.11];
    let raised: Vec<(u64, Vec<FaultKind>)> = offsets
        .iter()
        .enumerate()
        .map(|(i, dx)| {
            let now = i as u64 + 1;
            (
                now,
                judge(&mut j, &exercise, &at(now, *dx, 0.0, 0.2, &controls)),
            )
        })
        .filter(|(_, kinds)| !kinds.is_empty())
        .collect();
    // Touched at tick 3; the wobble down to 0.03 stays within the release margin; at -0.05 it is clear (0.15 m
    // away), so tick 9 is a second touch.
    assert_eq!(
        raised,
        vec![
            (3, vec![FaultKind::LineTouched]),
            (9, vec![FaultKind::LineTouched])
        ]
    );
    let first = j.faults()[0];
    assert_eq!((first.tick, first.position), (3, [0.09, 0.0]));
    assert_eq!((first.tier, first.points), (Tier::Yellow, 1));
}

#[test]
fn two_contacts_in_one_tick_are_two_faults_in_a_fixed_order() {
    // Each within the 0.02 m touch margin of the car standing at the origin.
    let exercise = exercise(
        "lines = [{ x0 = 0.91, z0 = -10.0, x1 = 1.06, z1 = 10.0 }]\n\
         cones = [{ x = -1.0, z = 0.0, r = 0.18 }]\n\
         parked_cars = [{ x0 = -0.5, z0 = -5.0, x1 = 0.5, z1 = -2.34 }]\ngoal = \"free\"",
    );
    // Looks given, so moving off (from the start at the origin to the first place) raises nothing.
    let mut controls = Controls::default();
    looked(&mut controls, &[Look::CentreMirror, Look::LeftShoulder], 1);
    let mut j = Judge::new(&exercise, 0);
    assert_eq!(
        judge(&mut j, &exercise, &at(1, -0.5, 3.0, 0.2, &controls)),
        vec![]
    );
    // Moving to the origin touches the line, the cone and the parked car in the same tick.
    assert_eq!(
        judge(&mut j, &exercise, &at(2, 0.0, 0.0, 0.2, &controls)),
        vec![
            FaultKind::LineTouched,
            FaultKind::ConeTouched,
            FaultKind::ObstacleTouched
        ]
    );
    assert!(j.faults().iter().all(|fault| fault.tick == 2));
    assert_eq!(j.faults()[2].tier, Tier::Red);
}

#[test]
fn moving_off_and_reversing_need_their_looks_within_the_window_to_the_tick() {
    let exercise = exercise("goal = \"free\"");
    // Starting to move at tick 1000 (and there already 0.31 m from where it stood, past the 0.3 m move distance)
    // after a mirror and a shoulder at tick 820 (180 ticks: the 3 s window) is clean; after looks at tick 819 it
    // is not. Standing at tick 999 judges nothing; moving within 0.29 m of the start is not yet a move-off.
    for (look_at, expected) in [(820, vec![]), (819, vec![FaultKind::ObservationMovingOff])] {
        let mut controls = Controls::default();
        looked(
            &mut controls,
            &[Look::CentreMirror, Look::LeftShoulder],
            look_at,
        );
        let mut j = Judge::new(&exercise, 0);
        assert_eq!(
            judge(&mut j, &exercise, &at(999, 0.0, 0.0, 0.0, &controls)),
            vec![]
        );
        assert_eq!(
            judge(&mut j, &exercise, &at(1000, 0.0, -0.31, 0.3, &controls)),
            expected
        );
    }
    let mut j = Judge::new(&exercise, 0);
    assert_eq!(
        judge(
            &mut j,
            &exercise,
            &at(1, 0.0, -0.29, 0.3, &Controls::default())
        ),
        vec![]
    );
    // Reversing as slowly as 0.3 m/s (about 1 km/h) is judged once the car is 0.3 m behind where it stood: a
    // mirror alone is not enough; the centre mirror and a shoulder are.
    for (looks, expected) in [
        (
            &[Look::RightMirror][..],
            vec![FaultKind::ObservationReversing],
        ),
        (&[Look::CentreMirror, Look::RightShoulder][..], vec![]),
    ] {
        let mut controls = Controls::default();
        looked(&mut controls, looks, 990);
        let mut j = Judge::new(&exercise, 0);
        assert_eq!(
            judge(&mut j, &exercise, &at(1000, 0.0, 0.31, -0.3, &controls)),
            expected
        );
    }
}

#[test]
fn creeping_or_hovering_at_the_still_speed_moves_off_once_and_a_real_stop_starts_again() {
    let exercise = exercise("goal = \"free\"");
    let controls = Controls::default();
    let mut j = Judge::new(&exercise, 0);
    let mut kinds = Vec::new();
    let mut z = 0.0;
    // Creeping north at 0.21 m/s for 10 s: once 0.3 m from where it stood it has moved off, once; resting
    // (0.002 m/s, under the rest speed) for 29 ticks is no stop; resting for 30 ticks is, and 0.3 m further on is a
    // second move-off.
    let speeds = [
        vec![0.21; 600],
        vec![0.002; 29],
        vec![0.21; 10],
        vec![0.0; 30],
        vec![0.55; 40],
    ]
    .concat();
    for (i, speed) in speeds.iter().enumerate() {
        z -= speed / 60.0;
        kinds.extend(judge(
            &mut j,
            &exercise,
            &at(i as u64 + 1, 0.0, z, *speed, &controls),
        ));
    }
    assert_eq!(kinds, vec![FaultKind::ObservationMovingOff; 2]);
    // Raised once 0.3 m away (tick 86, and 33 ticks after the stop that ends at tick 669), dated at the start of
    // each movement: tick 1, and tick 670.
    let ticks: Vec<u64> = j.faults().iter().map(|fault| fault.tick).collect();
    assert_eq!(ticks, vec![1, 670]);
}

#[test]
fn the_move_off_signal_counts_for_the_first_move_off_and_from_its_minimum() {
    let exercise = exercise("move_off_signal = \"left\"\ngoal = \"free\"");
    let moving = 1.0;
    // Looks given, so only the signal is judged: on for 59 ticks is too short, 60 (1 s) is enough.
    for (shown, expected) in [(59, vec![FaultKind::SignalMovingOff]), (60, vec![])] {
        let mut controls = Controls::default();
        looked(
            &mut controls,
            &[Look::CentreMirror, Look::LeftShoulder],
            900,
        );
        controls.apply(
            &Input {
                presses: Presses::INDICATE_LEFT,
                ..Input::default()
            },
            1000 - shown,
        );
        let mut j = Judge::new(&exercise, 0);
        judge(&mut j, &exercise, &at(999, 0.0, 0.0, 0.0, &controls));
        assert_eq!(
            judge(&mut j, &exercise, &at(1000, 0.0, -0.31, moving, &controls)),
            expected
        );
        // Stopping (half a second still) and moving off again later needs no signal (and the looks are old).
        for now in 1100..1130 {
            judge(&mut j, &exercise, &at(now, 0.0, -0.31, 0.0, &controls));
        }
        assert_eq!(
            judge(&mut j, &exercise, &at(1130, 0.0, -0.62, moving, &controls)),
            vec![FaultKind::ObservationMovingOff]
        );
    }
}

#[test]
fn speeding_is_one_fault_per_stretch_longer_than_the_tolerance() {
    let exercise = exercise("goal = \"free\"");
    let controls = Controls::default();
    let mut j = Judge::new(&exercise, 0);
    let fast = 31.0 / 3.6;
    let mut raised = Vec::new();
    // 120 ticks over (the 2 s tolerance) is allowed; the 121st raises it; then back at the limit and over again.
    for now in 1..=400 {
        let speed = if (1..=121).contains(&now) || (200..=330).contains(&now) {
            fast
        } else {
            29.0 / 3.6
        };
        for kind in judge(&mut j, &exercise, &at(now, 0.0, 0.0, speed, &controls)) {
            raised.push((now, kind));
        }
    }
    let speeding: Vec<u64> = raised
        .iter()
        .filter(|(_, kind)| *kind == FaultKind::Speeding)
        .map(|(now, _)| *now)
        .collect();
    assert_eq!(speeding, vec![121, 320]);
}

#[test]
fn turns_need_the_matching_mirror_and_the_indicator_when_the_exercise_asks() {
    let exercise = exercise("observe_turns = true\nsignal_turns = true\ngoal = \"free\"");
    let mut controls = Controls::default();
    looked(&mut controls, &[Look::LeftMirror], 95);
    let mut j = Judge::new(&exercise, 0);
    // Driving north at 3 m/s (0.05 m a tick), from 1 m past the start, so the car is moving forward throughout.
    let mut turn = |now: u64, degrees: f32, controls: &Controls| {
        let mut moment = at(now, 0.0, -1.0 - 0.05 * (now - 99) as f32, 3.0, controls);
        moment.steering = degrees.to_radians();
        judge(&mut j, &exercise, &moment)
    };
    // Moving forward; a right turn starts at 11 degrees with no right mirror and no signal: two faults. The
    // turn lasts while the wheels stay beyond 5 degrees; back to 4 it ends; a left turn then, after a look in the
    // left mirror, still lacks its signal.
    turn(99, 0.0, &controls);
    assert_eq!(
        turn(100, 11.0, &controls),
        vec![FaultKind::ObservationTurning, FaultKind::SignalTurning]
    );
    assert_eq!(turn(101, 6.0, &controls), vec![]);
    assert_eq!(turn(102, 11.0, &controls), vec![]);
    assert_eq!(turn(103, 4.0, &controls), vec![]);
    assert_eq!(turn(104, -12.0, &controls), vec![FaultKind::SignalTurning]);
}

#[test]
fn the_park_goal_finishes_in_p_after_moving_and_judges_the_bay_the_kerb_and_the_facing() {
    let exercise = exercise(
        "[goal.park]\nbay = { x0 = -1.2, z0 = -3.0, x1 = 1.2, z1 = 3.0 }\n\
         kerb = { rect = { x0 = 1.2, z0 = -10.0, x1 = 1.5, z1 = 10.0 }, max_distance_m = 0.2 }\n\
         facing = { heading_deg = 0.0, tolerance_deg = 20.0 }",
    );
    let mut controls = Controls::default();
    looked(&mut controls, &[Look::CentreMirror, Look::LeftShoulder], 1);
    let parked = |x: f32, now: u64, j: &mut Judge| {
        let mut moment = at(now, x, 0.0, 0.0, &controls);
        moment.selector = Selector::Park;
        judge(j, &exercise, &moment)
    };
    // P before the car has moved does not finish the attempt.
    let mut j = Judge::new(&exercise, 0);
    assert_eq!(parked(0.0, 1, &mut j), vec![]);
    assert_eq!(j.view().finished_at, None);
    // Moved (0.5 m north), then P inside the bay, facing north, but 0.3 m from the kerb: finished, too far.
    judge(&mut j, &exercise, &at(2, 0.0, -0.5, 1.0, &controls));
    assert_eq!(parked(0.0, 3, &mut j), vec![FaultKind::FarFromKerb]);
    assert_eq!(j.view().finished_at, Some(3));
    // Nothing is judged after the finish.
    assert_eq!(
        judge(&mut j, &exercise, &at(4, 5.0, 0.0, 20.0, &controls)),
        vec![]
    );
    // Close to the kerb and inside: clean. Half out of the bay: outside, and touching the kerb on the way.
    let mut j = Judge::new(&exercise, 0);
    judge(&mut j, &exercise, &at(1, 0.2, -0.5, 1.0, &controls));
    assert_eq!(parked(0.2, 2, &mut j), vec![]);
    let mut j = Judge::new(&exercise, 0);
    judge(&mut j, &exercise, &at(1, 0.0, -0.5, 1.0, &controls));
    assert_eq!(
        parked(0.5, 2, &mut j),
        vec![FaultKind::KerbTouched, FaultKind::OutsideBay]
    );
    // The same place facing south (the outline turned half round): facing the wrong way.
    let mut j = Judge::new(&exercise, 0);
    judge(&mut j, &exercise, &at(1, 0.2, -0.5, 1.0, &controls));
    let mut moment = at(2, 0.2, 0.0, 0.0, &controls);
    moment.outline = [
        moment.outline[2],
        moment.outline[3],
        moment.outline[0],
        moment.outline[1],
    ];
    moment.selector = Selector::Park;
    assert_eq!(
        judge(&mut j, &exercise, &moment),
        vec![FaultKind::FacingWrongWay]
    );
}

#[test]
fn the_slalom_judges_each_cone_once_on_its_side_and_finishes_at_the_line() {
    let exercise = exercise(
        "cones = [{ x = 0.0, z = -10.0, r = 0.18 }, { x = 0.0, z = -20.0, r = 0.18 }]\n\
         [goal.slalom]\npass = [\"west\", \"east\"]\nfinish = { x0 = -5.0, z0 = -32.0, x1 = 5.0, z1 = -31.7 }",
    );
    let mut controls = Controls::default();
    looked(&mut controls, &[Look::CentreMirror, Look::LeftShoulder], 1);
    let mut j = Judge::new(&exercise, 0);
    // West of the first cone (right), then west of the second as well (wrong), reaching the finish.
    let path = [
        (-2.0, -5.0),
        (-2.0, -10.0),
        (-2.0, -10.5),
        (-2.0, -20.0),
        (0.0, -28.0),
        (0.0, -29.5),
    ];
    let kinds: Vec<(u64, Vec<FaultKind>)> = path
        .iter()
        .enumerate()
        .map(|(i, (x, z))| {
            let now = i as u64 + 1;
            (
                now,
                judge(&mut j, &exercise, &at(now, *x, *z, 3.0, &controls)),
            )
        })
        .filter(|(_, kinds)| !kinds.is_empty())
        .collect();
    assert_eq!(kinds, vec![(4, vec![FaultKind::ConeMissed])]);
    assert_eq!(j.view().finished_at, Some(6));
}

#[test]
fn the_emergency_stop_signals_after_the_drawn_delay_and_judges_reaction_and_distance() {
    let exercise = exercise(
        "[goal.emergency_stop]\ntarget_speed_kmh = 40.0\nsignal_delay_min_s = 1.0\nsignal_delay_max_s = 1.0\n\
         max_reaction_s = 1.0\nmax_stopping_distance_m = 20.0",
    );
    let controls = Controls::default();
    let mut j = Judge::new(&exercise, 0);
    let step = |j: &mut Judge, now: u64, z: f32, speed: f32, brake: f32| {
        let mut moment = at(now, 0.0, z, speed, &controls);
        moment.brake = brake;
        judge(j, &exercise, &moment)
    };
    // 40 km/h reached at tick 10; the signal comes 60 ticks later (both delays are 1 s).
    step(&mut j, 10, 0.0, 40.0 / 3.6, 0.0);
    step(&mut j, 69, -10.0, 40.0 / 3.6, 0.0);
    assert_eq!(j.view().stop_signal_at, None);
    let mut events = Vec::new();
    j.update(
        &at(70, 0.0, -11.0, 40.0 / 3.6, &controls),
        &exercise,
        rules(),
        None,
        &mut Rng::new(1),
        &mut events,
    );
    assert_eq!(j.view().stop_signal_at, Some(70));
    assert_eq!(events, vec![Event::StopSignal]);
    // No brake by tick 130 (60 ticks) is still in time; at 131 the reaction is too slow; the car passes 20 m
    // from where it was at the signal at tick 140; it stands still from tick 150 and is finished at the 30th
    // still tick.
    assert_eq!(step(&mut j, 130, -20.0, 11.0, 0.0), vec![]);
    assert_eq!(
        step(&mut j, 131, -21.0, 11.0, 0.0),
        vec![FaultKind::SlowReaction]
    );
    assert_eq!(step(&mut j, 132, -22.0, 9.0, 1.0), vec![]);
    assert_eq!(
        step(&mut j, 140, -31.5, 5.0, 1.0),
        vec![FaultKind::LongStoppingDistance]
    );
    for now in 150..179 {
        step(&mut j, now, -33.0, 0.0, 1.0);
    }
    assert_eq!(j.view().finished_at, None);
    step(&mut j, 179, -33.0, 0.0, 1.0);
    assert_eq!(j.view().finished_at, Some(179));
}

#[test]
fn the_stop_line_is_clean_when_stopped_in_the_zone_and_a_fault_once_when_run() {
    let exercise = exercise(
        "[goal.stop_line]\nline = { x0 = -2.0, z0 = -20.0, x1 = 2.0, z1 = -19.7 }\n\
         zone = { x0 = -2.0, z0 = -19.7, x1 = 2.0, z1 = -17.7 }",
    );
    // Looks given: the car, put down far from the exercise's start, counts as having moved off.
    let mut controls = Controls::default();
    looked(&mut controls, &[Look::CentreMirror, Look::LeftShoulder], 1);
    // Stopped with the front 1 m before the line (centre at z = -19.7 + 1.0 + 2.35): clean, finished at the
    // 30th still tick (half a second).
    let mut j = Judge::new(&exercise, 0);
    for now in 1..=30 {
        assert_eq!(
            judge(&mut j, &exercise, &at(now, 0.0, -16.35, 0.0, &controls)),
            vec![]
        );
        assert_eq!(j.view().finished_at.is_some(), now == 30);
    }
    // Run over the line: one fault at the touch, none while on it; finished once stopped beyond it.
    let mut j = Judge::new(&exercise, 0);
    assert_eq!(
        judge(&mut j, &exercise, &at(1, 0.0, -17.0, 3.0, &controls)),
        vec![]
    );
    assert_eq!(
        judge(&mut j, &exercise, &at(2, 0.0, -17.4, 3.0, &controls)),
        vec![FaultKind::NotStoppedAtLine]
    );
    assert_eq!(
        judge(&mut j, &exercise, &at(3, 0.0, -18.0, 3.0, &controls)),
        vec![]
    );
    for now in 4..=33 {
        judge(&mut j, &exercise, &at(now, 0.0, -25.0, 0.0, &controls));
    }
    assert_eq!(j.view().finished_at, Some(33));
    assert_eq!(j.faults().len(), 1);
}

/// An emergency stop whose signal comes `delay_s` after the target speed, with a 1 s reaction and 20 m limit.
fn emergency_stop(delay_s: f32) -> Exercise {
    exercise(&format!(
        "[goal.emergency_stop]\ntarget_speed_kmh = 40.0\nsignal_delay_min_s = {delay_s}\n\
         signal_delay_max_s = {delay_s}\nmax_reaction_s = 1.0\nmax_stopping_distance_m = 20.0"
    ))
}

/// Review of slice 2, round 1, F1: one uninterrupted slow creep, forwards or backwards at 0.12 m/s (0.43 km/h)
/// for 10 s, is one move-off or one start of reversing, not one every 0.3 m.
#[test]
fn an_uninterrupted_slow_creep_moves_off_or_reverses_once() {
    let exercise = exercise("goal = \"free\"");
    let controls = Controls::default();
    for (speed, expected) in [
        (0.12f32, FaultKind::ObservationMovingOff),
        (-0.12, FaultKind::ObservationReversing),
    ] {
        let mut j = Judge::new(&exercise, 0);
        let mut z = 0.0;
        let mut kinds = Vec::new();
        for now in 1..=600 {
            z -= speed / 60.0;
            kinds.extend(judge(&mut j, &exercise, &at(now, 0.0, z, speed, &controls)));
        }
        assert_eq!(kinds, vec![expected], "creeping at {speed} m/s");
    }
}

/// A hard stop's settling (the centre moving back at 0.1 m/s for a few ticks, about a centimetre) is no start of
/// reversing, since it stays within the move distance; driving backwards 0.3 m from where the car turned round,
/// without a full stop, is one.
#[test]
fn a_braked_car_settling_back_does_not_reverse_but_turning_round_does() {
    let exercise = exercise("goal = \"free\"");
    let mut controls = Controls::default();
    looked(&mut controls, &[Look::CentreMirror, Look::LeftShoulder], 1);
    let mut j = Judge::new(&exercise, 0);
    let mut z = 0.0;
    let mut raised = Vec::new();
    // Forwards at 3 m/s, braked to 0, settling back for 6 ticks, standing; then forwards again and, without
    // stopping for half a second, backwards at 0.5 m/s.
    let speeds = [
        vec![3.0; 60],
        vec![0.0; 2],
        vec![-0.1; 6],
        vec![0.0; 60],
        vec![1.0; 60],
        vec![-0.5; 60],
    ]
    .concat();
    for (i, speed) in speeds.iter().enumerate() {
        z -= speed / 60.0;
        for kind in judge(
            &mut j,
            &exercise,
            &at(i as u64 + 1, 0.0, z, *speed, &controls),
        ) {
            raised.push((i as u64 + 1, kind));
        }
    }
    // Only the reverse at the end, 0.3 m (36 ticks at 0.5 m/s) after the turn at tick 189 (the looks of tick 1
    // are too old by then); moving off again at tick 147 was within their window.
    assert_eq!(raised, vec![(225, FaultKind::ObservationReversing)]);
}

/// Review of slice 2, round 1, F2: the stopping distance is the distance travelled after the signal, not the
/// straight line from where the signal came: an arc of 28 m that ends 12 m from it is over the 20 m limit, raised
/// at the tick the travel passes 20 m.
#[test]
fn the_stopping_distance_is_the_path_travelled_after_the_signal() {
    let exercise = emergency_stop(1.0);
    let mut controls = Controls::default();
    looked(&mut controls, &[Look::CentreMirror, Look::LeftShoulder], 5);
    let mut j = Judge::new(&exercise, 0);
    let step = |j: &mut Judge, now: u64, place: [f32; 2], speed: f32, brake: f32| {
        let mut moment = at(now, place[0], place[1], speed, &controls);
        moment.brake = brake;
        judge(j, &exercise, &moment)
    };
    step(&mut j, 10, [0.0, 0.0], 12.0, 0.0);
    step(&mut j, 70, [0.0, -12.0], 12.0, 0.0);
    assert_eq!(j.view().stop_signal_at, Some(70));
    // Braking at once, along three quarters of a circle of radius 6 m (28.3 m) about (6, -12), 0.2 m a tick
    // (reported at 8 m/s, under the helper's 30 km/h limit, so nothing else is raised).
    let mut raised = Vec::new();
    let radius = 6.0f32;
    for i in 1..=141u64 {
        let angle = (i as f32 * 0.2 / radius).min(1.5 * std::f32::consts::PI);
        let place = [6.0 - radius * angle.cos(), -12.0 - radius * angle.sin()];
        for kind in step(&mut j, 70 + i, place, 8.0, 1.0) {
            raised.push((70 + i, kind));
        }
    }
    // 20 m at 0.2 m a tick is passed on the 101st tick after the signal.
    assert_eq!(raised, vec![(171, FaultKind::LongStoppingDistance)]);
}

/// Review of slice 2, round 1, F5: with a 1 s (60-tick) reaction limit, a first brake 60 ticks after the signal is
/// in time, and a first brake 61 ticks after it is too late, raised at that tick.
#[test]
fn a_first_brake_after_the_reaction_limit_is_a_slow_reaction() {
    let exercise = emergency_stop(1.0);
    // Looks given, so moving off raises nothing; the car is reported at 12 m/s for under the speeding tolerance.
    let mut controls = Controls::default();
    looked(&mut controls, &[Look::CentreMirror, Look::LeftShoulder], 5);
    for (brake_at, expected) in [
        (130u64, vec![]),
        (131, vec![(131, FaultKind::SlowReaction)]),
    ] {
        let mut j = Judge::new(&exercise, 0);
        let mut raised = Vec::new();
        for now in [10u64, 70].into_iter().chain(71..=brake_at) {
            let mut moment = at(now, 0.0, -(now as f32) * 0.2, 12.0, &controls);
            moment.brake = if now == brake_at { 1.0 } else { 0.0 };
            for kind in judge(&mut j, &exercise, &moment) {
                raised.push((now, kind));
            }
        }
        assert_eq!(j.view().stop_signal_at, Some(70));
        assert_eq!(raised, expected, "first brake at tick {brake_at}");
    }
}

/// Review of slice 2, round 1, F6: while the hazard lights flash, no direction is signalled, so the indicator's
/// minimum counts from the moment they go off: moving off at once then lacks the signal.
#[test]
fn time_under_the_hazard_lights_does_not_count_as_signalling() {
    let exercise = exercise("move_off_signal = \"left\"\ngoal = \"free\"");
    let mut controls = Controls::default();
    looked(
        &mut controls,
        &[Look::CentreMirror, Look::LeftShoulder],
        170,
    );
    controls.apply(
        &Input {
            presses: Presses::INDICATE_LEFT.with(Presses::HAZARD),
            ..Input::default()
        },
        0,
    );
    controls.apply(
        &Input {
            presses: Presses::HAZARD,
            ..Input::default()
        },
        180,
    );
    assert_eq!(controls.signalling(Indicator::Left, 180), Some(0));
    assert_eq!(controls.signalling(Indicator::Left, 240), Some(60));
    let mut j = Judge::new(&exercise, 0);
    assert_eq!(
        judge(&mut j, &exercise, &at(181, 0.0, -0.31, 1.0, &controls)),
        vec![FaultKind::SignalMovingOff]
    );
}

/// Review of slice 2, round 1, F7: stopping before the signal is no emergency stop. Braking before the signal
/// cancels it; standing still then neither brings the signal nor finishes the exercise.
#[test]
fn stopping_before_the_signal_neither_signals_nor_finishes() {
    let exercise = emergency_stop(3.0);
    let controls = Controls::default();
    let mut j = Judge::new(&exercise, 0);
    // 40 km/h at tick 10 (the signal would come at 190); full brake from tick 20, standing still from tick 100.
    for now in 10..=600u64 {
        let speed = if now < 20 {
            12.0
        } else {
            (12.0 - (now - 20) as f32 * 0.15).max(0.0)
        };
        let mut moment = at(now, 0.0, -10.0, speed, &controls);
        moment.brake = if now >= 20 { 1.0 } else { 0.0 };
        judge(&mut j, &exercise, &moment);
    }
    assert_eq!(j.view().stop_signal_at, None);
    assert_eq!(j.view().finished_at, None);
}

/// Feeds `speeds` (m/s, one per tick from tick 1, positive forwards) to a car facing north from the origin, its
/// place advancing by the speed each tick, with the given controls; returns each fault raised as (tick raised,
/// kind, tick dated, place).
fn drive_straight(
    exercise: &Exercise,
    speeds: &[f32],
    controls: &Controls,
) -> Vec<(u64, FaultKind, u64, [f32; 2])> {
    let mut j = Judge::new(exercise, 0);
    let mut z = 0.0;
    let mut raised = Vec::new();
    for (i, speed) in speeds.iter().enumerate() {
        z -= speed / 60.0;
        let now = i as u64 + 1;
        let before = j.faults().len();
        judge(&mut j, exercise, &at(now, 0.0, z, *speed, controls));
        for fault in &j.faults()[before..] {
            raised.push((now, fault.kind, fault.tick, fault.position));
        }
    }
    raised
}

/// Review of slice 2, round 2, F1: an uninterrupted creep is one movement however slow it is, here 0.02 m/s (below
/// the 0.1 km/h of preset v2) for 50 s, forwards and backwards: one move-off, one start of reversing.
#[test]
fn an_uninterrupted_creep_is_one_movement_however_slow() {
    let exercise = exercise("goal = \"free\"");
    let controls = Controls::default();
    for (speed, expected) in [
        (0.02f32, FaultKind::ObservationMovingOff),
        (-0.02, FaultKind::ObservationReversing),
    ] {
        let kinds: Vec<FaultKind> = drive_straight(&exercise, &[speed; 3000], &controls)
            .into_iter()
            .map(|(_, kind, _, _)| kind)
            .collect();
        assert_eq!(kinds, vec![expected], "creeping at {speed} m/s");
    }
}

/// Review of slice 2, round 2, F2: the looks are judged at the moment the car starts to move. Looks taken while
/// already reversing do not count (here at ticks 120 and 121 of a reverse at 0.13 m/s begun at tick 1, before it
/// was 0.3 m long); the fault is dated and placed at the start.
#[test]
fn looks_taken_after_the_car_began_reversing_do_not_count() {
    let exercise = exercise("goal = \"free\"");
    let mut controls = Controls::default();
    let mut j = Judge::new(&exercise, 0);
    let mut z = 0.0;
    let mut raised = Vec::new();
    for now in 1..=200u64 {
        if now == 120 || now == 121 {
            let look = if now == 120 {
                Look::CentreMirror
            } else {
                Look::RightShoulder
            };
            looked(&mut controls, &[look], now);
        }
        z += 0.13 / 60.0;
        let before = j.faults().len();
        judge(&mut j, &exercise, &at(now, 0.0, z, -0.13, &controls));
        raised.extend(
            j.faults()[before..]
                .iter()
                .map(|f| (now, f.kind, f.tick, f.position)),
        );
    }
    // Raised once 0.3 m behind the standing place (tick 139, at 0.00217 m a tick), dated and placed at the start:
    // tick 1, 0.00217 m behind the origin.
    assert_eq!(
        raised,
        vec![(139, FaultKind::ObservationReversing, 1, [0.0, 0.13 / 60.0])]
    );
}

/// Review of slice 2, round 2, F2: looks taken just before a slow reverse count, however long the reverse takes to
/// reach 0.3 m (here five seconds at 0.06 m/s, longer than the 3 s window).
#[test]
fn looks_just_before_a_slow_start_count_however_long_it_takes() {
    let exercise = exercise("goal = \"free\"");
    let mut controls = Controls::default();
    looked(&mut controls, &[Look::CentreMirror, Look::RightShoulder], 9);
    let speeds = [vec![0.0; 9], vec![-0.06; 400]].concat();
    assert_eq!(drive_straight(&exercise, &speeds, &controls), vec![]);
}

/// Review of slice 2, round 2, F3: turning the wheels while standing is no turn, though the car stood for less
/// than the standing time since it last moved; a turn is judged only when the car rolls forwards with the wheels
/// past the angle.
#[test]
fn turning_the_wheels_while_standing_is_no_turn() {
    let exercise = exercise("observe_turns = true\nsignal_turns = true\ngoal = \"free\"");
    let mut controls = Controls::default();
    looked(&mut controls, &[Look::CentreMirror, Look::LeftShoulder], 1);
    let mut j = Judge::new(&exercise, 0);
    // Forwards at 3 m/s with straight wheels for a second, then standing at once while the wheels turn right by
    // 1.5 degrees a tick for ten ticks, to 15 degrees.
    let mut raised = Vec::new();
    for now in 1..=70u64 {
        let moving = now <= 60;
        let z = -0.05 * now.min(60) as f32;
        let mut moment = at(now, 0.0, z, if moving { 3.0 } else { 0.0 }, &controls);
        moment.steering = if moving {
            0.0
        } else {
            (1.5 * (now - 60) as f32).to_radians()
        };
        raised.extend(judge(&mut j, &exercise, &moment));
    }
    assert_eq!(raised, vec![]);
}

/// Review of slice 2, round 3, F1: a movement counts once the car is 0.3 m from where it stood or from where this
/// movement began. 0.2 m forwards (no move-off yet), a tick at rest, then 0.4 m backwards, no looks: one start of
/// reversing, dated and placed where the car began to reverse (tick 52), though the car never got 0.3 m from
/// where it stood. And the other way round, inching: 0.245 m forwards, 0.021 m back, forwards again: a move-off
/// once 0.3 m from where it stood, judged at the last start (tick 77), though no single movement was 0.3 m long.
#[test]
fn turning_round_before_the_move_distance_measures_the_new_movement_from_there() {
    let exercise = exercise("goal = \"free\"");
    // The faults of a straight drive at `speeds`, and the place of the car at `tick`.
    let judged = |speeds: &[f32]| -> Vec<(FaultKind, u64, [f32; 2])> {
        drive_straight(&exercise, speeds, &Controls::default())
            .into_iter()
            .map(|(_, kind, tick, place)| (kind, tick, place))
            .collect()
    };
    let place = |speeds: &[f32], tick: usize| {
        let mut z = 0.0f32;
        for speed in &speeds[..tick] {
            z -= speed / 60.0;
        }
        [0.0, z]
    };
    let reversing = [vec![0.24; 50], vec![0.0], vec![-0.24; 100], vec![0.0; 30]].concat();
    let inching = [vec![0.21; 70], vec![-0.21; 6], vec![0.21; 40]].concat();
    assert_eq!(
        (judged(&reversing), judged(&inching)),
        (
            vec![(FaultKind::ObservationReversing, 52, place(&reversing, 52))],
            vec![(FaultKind::ObservationMovingOff, 77, place(&inching, 77))]
        )
    );
}

/// Review of slice 2, round 3, F2: a turn begun in the first 0.3 m from a standstill is judged as at its
/// beginning. The wheels stand at 15° right; the car creeps off at 0.07 m/s at tick 100, so the movement is
/// confirmed only at tick 357. A right-mirror look and the indicator at tick 200 come too late: two faults, dated
/// at tick 100. A look at tick 90 with the indicator on since tick 20 count, though they are long past by 357.
#[test]
fn a_turn_begun_while_moving_off_is_judged_at_its_beginning() {
    let exercise = exercise("observe_turns = true\nsignal_turns = true\ngoal = \"free\"");
    let indicate = |controls: &mut Controls, now: u64| {
        let input = Input {
            presses: Presses::INDICATE_RIGHT,
            ..Input::default()
        };
        controls.apply(&input, now);
    };
    let creep = |late: bool| {
        let mut controls = Controls::default();
        if !late {
            indicate(&mut controls, 20);
            looked(&mut controls, &[Look::RightMirror], 90);
        }
        looked(&mut controls, &[Look::CentreMirror, Look::LeftShoulder], 90);
        let mut j = Judge::new(&exercise, 0);
        let mut z = 0.0;
        let mut raised = Vec::new();
        for now in 1..=500u64 {
            if late && now == 200 {
                indicate(&mut controls, now);
                looked(&mut controls, &[Look::RightMirror], now);
            }
            let speed = if now < 100 { 0.0 } else { 0.07 };
            z -= speed / 60.0;
            let mut moment = at(now, 0.0, z, speed, &controls);
            moment.steering = 15f32.to_radians();
            let before = j.faults().len();
            judge(&mut j, &exercise, &moment);
            raised.extend(j.faults()[before..].iter().map(|f| (now, f.kind, f.tick)));
        }
        raised
    };
    // (late, in time)
    assert_eq!(
        (creep(true), creep(false)),
        (
            vec![
                (357, FaultKind::ObservationTurning, 100),
                (357, FaultKind::SignalTurning, 100)
            ],
            vec![]
        )
    );
}

/// Feeds a car creeping north at 0.07 m/s from tick 100 (the movement confirmed at tick 357) with the wheels at
/// `degrees(tick)` and the moving-off looks at tick 90, in an exercise that judges turns; `act(controls, tick)`
/// may press or look before each moment. Returns the turn faults as (tick raised, kind, tick dated).
fn creep_turning(
    to: u64,
    degrees: impl Fn(u64) -> f32,
    act: impl Fn(&mut Controls, u64),
) -> Vec<(u64, FaultKind, u64)> {
    let exercise = exercise("observe_turns = true\nsignal_turns = true\ngoal = \"free\"");
    let mut controls = Controls::default();
    looked(&mut controls, &[Look::CentreMirror, Look::LeftShoulder], 90);
    let mut j = Judge::new(&exercise, 0);
    let mut z = 0.0;
    let mut raised = Vec::new();
    for now in 1..=to {
        act(&mut controls, now);
        let speed = if now < 100 { 0.0 } else { 0.07 };
        z -= speed / 60.0;
        let mut moment = at(now, 0.0, z, speed, &controls);
        moment.steering = degrees(now).to_radians();
        let before = j.faults().len();
        judge(&mut j, &exercise, &moment);
        raised.extend(j.faults()[before..].iter().map(|f| (now, f.kind, f.tick)));
    }
    raised
}

/// Review of slice 2, round 4, F1: every turn begun in the first 0.3 m of a movement is judged as at its own
/// beginning, not only the first, with no side mirror and no indicator before any of them; each raises its two
/// faults when the movement is confirmed (tick 357), dated at its own beginning. A: right from tick 100 to 139,
/// left from 200 to 239 (over before the confirmation), right again from 300 on (a new turn, still going). B: right
/// from 100 to 139, then left from 300 on, still going at the confirmation. In both, the mirror on the side of the
/// last turn and its indicator come at tick 320, too late for it.
#[test]
fn every_turn_begun_while_moving_off_is_judged_at_its_own_beginning() {
    let late = |side: Side| {
        move |controls: &mut Controls, now: u64| {
            if now == 320 {
                let (press, mirror) = match side {
                    Side::Left => (Presses::INDICATE_LEFT, Look::LeftMirror),
                    Side::Right => (Presses::INDICATE_RIGHT, Look::RightMirror),
                };
                let input = Input {
                    presses: press,
                    ..Input::default()
                };
                controls.apply(&input, now);
                looked(controls, &[mirror], now);
            }
        }
    };
    let a = creep_turning(
        400,
        |now| match now {
            100..=139 | 300.. => 15.0,
            200..=239 => -15.0,
            _ => 0.0,
        },
        late(Side::Right),
    );
    let b = creep_turning(
        400,
        |now| match now {
            100..=139 => 15.0,
            300.. => -15.0,
            _ => 0.0,
        },
        late(Side::Left),
    );
    let both = |tick: u64| {
        [
            (357, FaultKind::ObservationTurning, tick),
            (357, FaultKind::SignalTurning, tick),
        ]
    };
    assert_eq!(
        (a, b),
        (
            [both(100), both(200), both(300)].concat(),
            [both(100), both(300)].concat()
        )
    );
}

/// Review of slice 2, round 4, F1: a turn begun in a movement that never reached 0.3 m is void, and a turn the
/// car stopped in goes on. The wheels at 15° right throughout, no looks: the car rolls 0.05 m and stops (the turn
/// begun then goes with that movement); it moves off for real at tick 200: one turn, dated 200; it stops in that
/// turn and drives on at tick 400 with the wheels still turned: the same turn, no more turn faults.
#[test]
fn a_turn_in_a_movement_that_did_not_count_is_void_and_one_stopped_in_goes_on() {
    let exercise = exercise("observe_turns = true\nsignal_turns = true\ngoal = \"free\"");
    let controls = Controls::default();
    let mut j = Judge::new(&exercise, 0);
    let mut z = 0.0;
    for now in 1..=600u64 {
        let speed = match now {
            100..=129 => 0.1,
            200..=299 | 400..=499 => 1.0,
            _ => 0.0,
        };
        z -= speed / 60.0;
        let mut moment = at(now, 0.0, z, speed, &controls);
        moment.steering = 15f32.to_radians();
        judge(&mut j, &exercise, &moment);
    }
    let turns: Vec<(FaultKind, u64)> = j
        .faults()
        .iter()
        .filter(|f| {
            matches!(
                f.kind,
                FaultKind::ObservationTurning | FaultKind::SignalTurning
            )
        })
        .map(|f| (f.kind, f.tick))
        .collect();
    assert_eq!(
        turns,
        vec![
            (FaultKind::ObservationTurning, 200),
            (FaultKind::SignalTurning, 200)
        ]
    );
}

#[test]
fn the_vans_looks_count_at_first_roll_only() {
    let mut setup = crate::tests::sedan();
    setup.vehicle.class = crate::VehicleClass::Van;
    let exercise = &setup.exercise;
    for (speed, kind) in [
        (0.06, FaultKind::ObservationMovingOff),
        (-0.06, FaultKind::ObservationReversing),
    ] {
        for (start, look_tick, clean) in [(280, 100, true), (281, 100, false), (280, 281, false)] {
            let mut j = Judge::new(exercise, 0);
            let mut controls = Controls::default();
            let mut z = 0.0;
            for now in 1..=start + 310 {
                if now == look_tick {
                    looked(&mut controls, &[Look::RightMirror], now);
                }
                if now == 101 {
                    looked(&mut controls, &[Look::LeftShoulder], now);
                }
                let velocity = if now < start { 0.0 } else { speed };
                z -= velocity / 60.0;
                j.update(
                    &at(now, 0.0, z, velocity, &controls),
                    exercise,
                    setup.drive_rules(),
                    None,
                    &mut Rng::new(1),
                    &mut Vec::new(),
                );
                if z.abs() <= 0.3 || clean {
                    assert!(j.faults().is_empty(), "{now} {start} {look_tick}");
                }
            }
            if !clean {
                assert_eq!(j.faults().len(), 1);
                let fault = j.faults()[0];
                assert_eq!(
                    (fault.kind, fault.tick, fault.position),
                    (kind, start, [0.0, -speed / 60.0])
                );
            }
        }
    }
}

#[test]
fn exercise_turns_use_the_driven_class() {
    use crate::VehicleClass::{Car, Van};
    let mut setup = crate::tests::sedan();
    setup.exercise.observe_turns = true;
    let van = setup.rules.observation.van.as_mut().unwrap();
    // The departure must reveal neither of the two mirrors.
    van.moving_off = vec![vec![Look::LeftShoulder]];
    setup.rules.observation.moving_off = van.moving_off.clone();
    van.turning_left = vec![vec![Look::RightMirror]];
    van.turning_right = vec![vec![Look::LeftMirror]];
    for (angle, car, other) in [
        (-15f32, Look::LeftMirror, Look::RightMirror),
        (15f32, Look::RightMirror, Look::LeftMirror),
    ] {
        for class in [Van, Car] {
            setup.vehicle.class = class;
            let (required, wrong) = if class == Van {
                (other, car)
            } else {
                (car, other)
            };
            for (look, tick, signal, expected) in [
                (required, 90, false, vec![]),
                (wrong, 90, false, vec![FaultKind::ObservationTurning]),
                (required, 200, false, vec![FaultKind::ObservationTurning]),
                (required, 90, true, vec![FaultKind::SignalTurning]),
            ] {
                setup.exercise.signal_turns = signal;
                let mut j = Judge::new(&setup.exercise, 0);
                let mut controls = Controls::default();
                let mut z = 0.0;
                for now in 1..=357 {
                    if now == 89 {
                        looked(&mut controls, &[Look::LeftShoulder], now);
                    }
                    if now == tick {
                        looked(&mut controls, &[look], now);
                    }
                    let speed = if now < 100 { 0.0 } else { 0.07 };
                    z -= speed / 60.0;
                    let mut moment = at(now, 0.0, z, speed, &controls);
                    moment.steering = angle.to_radians();
                    j.update(
                        &moment,
                        &setup.exercise,
                        setup.drive_rules(),
                        None,
                        &mut Rng::new(1),
                        &mut Vec::new(),
                    );
                    if now < 357 {
                        assert!(j.faults().is_empty());
                    }
                }
                let kinds: Vec<_> = j.faults().iter().map(|f| f.kind).collect();
                assert_eq!(kinds, expected, "{class:?} {angle} {look:?} at {tick}");
                for fault in j.faults() {
                    assert_eq!((fault.tick, fault.position), (100, [0.0, -0.07 / 60.0]));
                }
            }
        }
    }
}
