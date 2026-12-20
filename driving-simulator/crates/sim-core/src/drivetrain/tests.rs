//! The drivetrain's state and its tick (`mod.rs`), with no vehicle: a test gives the speed the body would have.

mod start;

use super::params_tests::{AUTOMATIC, clutch, engine, gearbox, manual, read};
use super::*;
use crate::input::{PEDAL_FULL, pedal_from_fraction};

const FIRST: Gear = Gear::Forward(1);
/// The test vehicle's driven wheels, in metres.
const RADIUS: f32 = 0.32;
/// The turns of the test vehicle's engine for one of its wheels, in first.
const TOTAL: f32 = 3.6 * 4.4;
/// Newtons at its wheels in first for each newton metre through the clutch.
const IN_FIRST: f32 = TOTAL * 0.92 / RADIUS;

/// The accelerator's and the clutch's travel, and where the lever is.
fn pedals(accelerator: f32, clutch: f32, lever: Lever) -> Input {
    Input {
        throttle: pedal_from_fraction(accelerator),
        clutch: pedal_from_fraction(clutch),
        lever,
        ..Input::default()
    }
}

/// A manual in `gear`, its engine running at `speed` radians a second.
fn in_gear(gear: Gear, speed: f32) -> Drivetrain {
    Drivetrain {
        ignition: true,
        engine: EngineState::Running,
        preheat: 0,
        starter_held: false,
        clutch_open: false,
        engine_speed: speed,
        held: false,
        gearbox: GearboxState::Lever {
            taken: gear,
            asked: gear,
        },
    }
}

fn held(drivetrain: Drivetrain) -> Drivetrain {
    Drivetrain {
        held: true,
        ..drivetrain
    }
}

/// A tick of a manual on the test vehicle's wheels, at the body's `speed`.
fn tick(drivetrain: &mut Drivetrain, table: &DrivetrainParams, input: &Input, speed: f32) -> Push {
    let mut events = Vec::new();
    let push = drivetrain.step(table, RADIUS, input, speed, &mut events);
    assert_eq!(events, [], "a manual has no selector");
    assert!(
        push.drive_n == 0.0 || push.holding_n == 0.0,
        "both forces: {push:?}"
    );
    push
}

fn near(what: &str, found: f32, expected: f32) {
    let allowed = 1e-5 * expected.abs().max(1.0);
    assert!(
        (found - expected).abs() <= allowed,
        "{what}: {found}, not {expected}"
    );
}

/// An engine that stopped by itself.
fn assert_stalled(drivetrain: &Drivetrain) {
    let view = drivetrain.view();
    assert!(
        view.ignition && !view.running && !view.held,
        "not a stalled engine: {view:?}"
    );
    assert_eq!(view.engine_speed, 0.0);
}

/// A manual that keeps the numbers plain: 1 kg·m², a clutch of 10 N·m, every ratio and the wheels' radius 1, nothing
/// lost, and an idle next to nothing. With the input given here its engine has `torque` at every speed.
fn plain(torque: f32) -> (DrivetrainParams, Input) {
    let mut table = manual();
    let engine = engine(&mut table);
    (engine.stall_rpm, engine.idle_rpm, engine.max_rpm) = (1.0, 2.0, MAX_RPM);
    engine.inertia_kgm2 = 1.0;
    engine.full_torque_nm = vec![[0.0, torque.max(0.0)]];
    engine.holding_torque_nm = vec![[0.0, (-torque).max(0.0)]];
    table.starter.as_mut().unwrap().speed_rpm = Some(0.5);
    clutch(&mut table).max_torque_nm = 10.0;
    let gearbox = gearbox(&mut table);
    gearbox.ratios = vec![1.0];
    gearbox.reverse_ratio = 1.0;
    gearbox.final_drive = 1.0;
    gearbox.efficiency = 1.0;
    assert_eq!(table.check(), Ok(()));
    let accelerator = if torque > 0.0 { 1.0 } else { 0.0 };
    (table, pedals(accelerator, 0.0, Lever::None))
}

#[test]
fn the_start_is_as_the_configuration_says() {
    let start = |table: &DrivetrainParams, engine| {
        let drivetrain = Drivetrain::new(table, engine);
        assert_eq!(drivetrain.check(table), Ok(()));
        drivetrain.view()
    };
    let running = DrivetrainView {
        ignition: true,
        running: true,
        turning: false,
        lamps: EngineLamps::default(),
        engine_speed: 800.0 * RPM,
        direction: 0.0,
        held: false,
        taken: Some(Gear::Neutral),
        asked: Some(Gear::Neutral),
    };
    let off = DrivetrainView {
        ignition: false,
        running: false,
        engine_speed: 0.0,
        ..running
    };
    assert_eq!(start(&manual(), EngineAtStart::Running), running);
    assert_eq!(start(&manual(), EngineAtStart::Off), off);
    // An automatic's engine has no speed, and no lever.
    let automatic = |view| DrivetrainView {
        engine_speed: 0.0,
        taken: None,
        asked: None,
        ..view
    };
    let table = read(AUTOMATIC).unwrap();
    assert_eq!(start(&table, EngineAtStart::Running), automatic(running));
    assert_eq!(start(&table, EngineAtStart::Off), automatic(off));
    assert_eq!(
        Drivetrain::new(&table, EngineAtStart::Off).selector(),
        Selector::Park
    );
}

/// An automatic with its selector at `at`.
fn selector_at(at: Selector, table: &DrivetrainParams) -> Drivetrain {
    let mut drivetrain = Drivetrain::new(table, EngineAtStart::Running);
    drivetrain.set_selector(at);
    drivetrain
}

#[test]
fn the_selector_moves_by_its_rules_and_says_what_became_of_each_press() {
    use Selector::*;
    let table = read(AUTOMATIC).unwrap();
    // From where, the press, to where, the brake, the speed, and whether the car allows it.
    for (from, press, to, brake, speed, allowed) in [
        // Out of P only with the brake pressed.
        (Park, Presses::DRIVE, Drive, 0.0, 0.0, false),
        (Park, Presses::DRIVE, Drive, 0.09, 0.0, false),
        (Park, Presses::DRIVE, Drive, 0.11, 0.0, true),
        (Park, Presses::REVERSE, Reverse, 0.09, 0.0, false),
        (Park, Presses::NEUTRAL, Neutral, 0.09, 0.0, false),
        (Park, Presses::NEUTRAL, Neutral, 0.11, 0.0, true),
        // Into P only when stopped.
        (Drive, Presses::PARK, Park, 0.0, 0.29, true),
        (Drive, Presses::PARK, Park, 0.0, 0.3, false),
        (Reverse, Presses::PARK, Park, 0.0, -0.3, false),
        // Into R not while rolling forward.
        (Drive, Presses::REVERSE, Reverse, 0.0, 0.29, true),
        (Drive, Presses::REVERSE, Reverse, 0.0, 0.3, false),
        (Neutral, Presses::REVERSE, Reverse, 0.0, -5.0, true),
        // Into D not while rolling backward.
        (Reverse, Presses::DRIVE, Drive, 0.0, -0.29, true),
        (Reverse, Presses::DRIVE, Drive, 0.0, -0.3, false),
        (Neutral, Presses::DRIVE, Drive, 0.0, 5.0, true),
        // Into N always.
        (Drive, Presses::NEUTRAL, Neutral, 0.0, 30.0, true),
        (Reverse, Presses::NEUTRAL, Neutral, 0.0, -5.0, true),
    ] {
        let mut drivetrain = selector_at(from, &table);
        let input = Input {
            brake: pedal_from_fraction(brake),
            presses: press,
            ..Input::default()
        };
        let mut events = Vec::new();
        let push = drivetrain.step(&table, RADIUS, &input, speed, &mut events);
        let (at, event) = if allowed {
            (to, DrivetrainEvent::Moved(to))
        } else {
            (from, DrivetrainEvent::Refused(to))
        };
        let what = format!("{from:?} to {to:?} with the brake at {brake} and {speed} m/s");
        assert_eq!(drivetrain.selector(), at, "{what}");
        assert_eq!(events, [event], "{what}");
        assert_eq!(push.park_lock, at == Park, "{what}");
    }

    // A press of where it stands does nothing; several in one tick act in the order P, R, N, D.
    let mut drivetrain = selector_at(Drive, &table);
    let mut press = |presses| {
        let input = Input {
            presses,
            ..Input::default()
        };
        let mut events = Vec::new();
        drivetrain.step(&table, RADIUS, &input, 0.0, &mut events);
        (drivetrain.selector(), events)
    };
    assert_eq!(press(Presses::DRIVE), (Drive, vec![]));
    let both = Presses::DRIVE.with(Presses::REVERSE);
    let moved = vec![
        DrivetrainEvent::Moved(Reverse),
        DrivetrainEvent::Moved(Drive),
    ];
    assert_eq!(press(both), (Drive, moved));
}

#[test]
fn an_automatic_drives_by_its_force_and_its_power_while_its_engine_runs() {
    use Selector::*;
    let table = read(AUTOMATIC).unwrap();
    let push = |engine, at, accelerator, brake, speed| {
        let mut drivetrain = Drivetrain::new(&table, engine);
        drivetrain.set_selector(at);
        let input = Input::from_fractions(accelerator, brake, 0.0, false);
        let push = drivetrain.step(&table, RADIUS, &input, speed, &mut Vec::new());
        assert_eq!(drivetrain.view().engine_speed, 0.0);
        assert_eq!(push.holding_n, 0.0);
        (push.direction, push.drive_n)
    };
    let running =
        |at, accelerator, brake, speed| push(EngineAtStart::Running, at, accelerator, brake, speed);
    // The largest force, from a stand up to where the power allows less.
    assert_eq!(running(Drive, 1.0, 0.0, 0.0), (1.0, 5000.0));
    assert_eq!(running(Drive, 1.0, 0.0, 10.0), (1.0, 5000.0));
    assert_eq!(running(Drive, 1.0, 0.0, 34.0), (1.0, 2500.0));
    assert_eq!(running(Drive, 1.0, 0.0, -0.2), (1.0, 5000.0));
    // Half the accelerator, as its whole number has it.
    let half = f32::from(pedal_from_fraction(0.5)) / f32::from(PEDAL_FULL);
    assert_eq!(running(Drive, 0.5, 0.0, 10.0), (1.0, half * 5000.0));
    // Backwards, up to 20 km/h.
    assert_eq!(running(Reverse, 1.0, 0.0, -5.5), (-1.0, 5000.0));
    assert_eq!(running(Reverse, 1.0, 0.0, -5.6), (-1.0, 0.0));
    // The brake cuts it, and P and N have none.
    assert_eq!(running(Drive, 1.0, 0.01, 10.0), (1.0, 0.0));
    assert_eq!(running(Neutral, 1.0, 0.0, 10.0), (0.0, 0.0));
    assert_eq!(running(Park, 1.0, 0.0, 0.0), (0.0, 0.0));
    // The engine off: the selector still moves, and there is no drive.
    for at in [Drive, Reverse] {
        let direction = if at == Drive { 1.0 } else { -1.0 };
        assert_eq!(
            push(EngineAtStart::Off, at, 1.0, 0.0, 0.0),
            (direction, 0.0)
        );
    }
}

#[test]
fn an_engine_gains_speed_by_its_net_torque_and_a_held_one_turns_with_the_wheels() {
    // SPEC-sim-vehicles, AC3: 10 N·m on 1 kg·m², and 10 m/s on wheels of 0.5 m through a total ratio of 10.
    assert_eq!(speed_gained(10.0, 1.0), 1.0 / 6.0);
    assert_eq!(gear_side(10.0, 0.5, 10.0), 200.0);
    // Rolling with the gear is above zero: backwards in reverse, whose ratio is below it.
    assert_eq!(gear_side(-10.0, 0.5, -10.0), 200.0);
    assert_eq!(gear_side(-10.0, 0.5, 10.0), -200.0);

    // The same two through a tick: the engine alone, in neutral; and held.
    let (mut table, input) = plain(10.0);
    let mut alone = in_gear(Gear::Neutral, 100.0);
    let push = tick(&mut alone, &table, &input, 30.0);
    near(
        "the engine alone",
        alone.engine_speed,
        100.0 + speed_gained(10.0, 1.0),
    );
    assert_eq!(
        (push.direction, push.drive_n, push.holding_n),
        (0.0, 0.0, 0.0)
    );
    gearbox(&mut table).final_drive = 10.0;
    let mut turned = held(in_gear(FIRST, 150.0));
    turned.step(&table, 0.5, &input, 10.0, &mut Vec::new());
    assert_eq!((turned.engine_speed, turned.held), (200.0, true));
}

#[test]
fn an_engines_torque_is_the_accelerators_share_of_its_two_tables_and_its_governors() {
    let mut table = manual();
    let engine = engine(&mut table);
    let torque = |rpm: f32, accelerator| engine_torque(engine, rpm * RPM, accelerator);
    // At 2,000 rpm: 170 N·m of drive; 20 and 12 of 22 parts up to 40 N·m of holding.
    let holding = 20.0 + 20.0 * 1200.0 / 2200.0;
    near("all the way down", torque(2000.0, 1.0), 170.0);
    near("released", torque(2000.0, 0.0), -holding);
    near(
        "a quarter",
        torque(2000.0, 0.25),
        0.25 * 170.0 - 0.75 * holding,
    );
    // Below idle the governor adds 5 N·m for each rad/s, and 60 at most.
    near("at idle", torque(800.0, 0.0), -20.0);
    let below = 800.0 - 2.0 / RPM;
    near(
        "2 rad/s below",
        torque(below, 0.0),
        -(15.0 + 5.0 * below / 800.0) + 10.0,
    );
    near(
        "far below",
        torque(410.0, 0.0),
        -(15.0 + 5.0 * 410.0 / 800.0) + 60.0,
    );
    // Above its largest speed only the holding torque is left.
    near("at its largest speed", torque(6000.0, 1.0), 140.0);
    near("above it", torque(6000.1, 1.0), 0.0);
    near("above it, released", torque(6000.1, 0.0), -70.0);
}

#[test]
fn a_clutch_passes_all_up_to_its_bite_none_past_it_and_a_share_between() {
    let bites = |low, high| Clutch {
        max_torque_nm: 300.0,
        bite_range: [low, high],
    };
    let wide = bites(0.25, 0.75);
    for (travel, passes) in [
        (0.0, 300.0),
        (0.25, 300.0),
        (0.375, 225.0),
        (0.5, 150.0),
        (0.625, 75.0),
        (0.75, 0.0),
        (1.0, 0.0),
    ] {
        assert_eq!(clutch_limit(&wide, travel), passes, "at {travel}");
    }
    // A bite a hair wide is a step.
    let hair = 0.5_f32.next_up();
    let narrow = bites(0.5, hair);
    for (travel, passes) in [(0.0, 300.0), (0.5, 300.0), (hair, 0.0), (1.0, 0.0)] {
        assert_eq!(clutch_limit(&narrow, travel), passes, "at {travel}");
    }
}

#[test]
fn the_slot_asked_for_is_the_levers_or_a_step_along_the_row() {
    use Gear::{Forward, Neutral, Reverse};
    let table = manual();
    let mut drivetrain = Drivetrain::new(&table, EngineAtStart::Running);
    // With the clutch down and at a stand, every slot is taken as it is asked for.
    let mut asked = |lever, presses| {
        let input = Input {
            presses,
            ..pedals(0.0, 1.0, lever)
        };
        tick(&mut drivetrain, &table, &input, 0.0);
        let view = drivetrain.view();
        assert_eq!(view.taken, view.asked);
        view.asked.unwrap()
    };
    let (up, down) = (Presses::GEAR_UP, Presses::GEAR_DOWN);
    // The row R, N, 1 to 5, and its two ends.
    for slot in [1, 2, 3, 4, 5, 5] {
        assert_eq!(asked(Lever::None, up), Forward(slot));
    }
    for slot in [4, 3, 2, 1] {
        assert_eq!(asked(Lever::None, down), Forward(slot));
    }
    for slot in [Neutral, Reverse, Reverse] {
        assert_eq!(asked(Lever::None, down), slot);
    }
    for slot in [Neutral, Forward(1)] {
        assert_eq!(asked(Lever::None, up), slot);
    }
    // Both in one tick change nothing, and neither does a tick with none.
    assert_eq!(asked(Lever::None, up.with(down)), Forward(1));
    assert_eq!(asked(Lever::None, Presses::NONE), Forward(1));

    // A lever's slot; one the gearbox lacks is none of its slots, so neutral.
    for (lever, slot) in [
        (Lever::Slot5, Forward(5)),
        (Lever::Slot6, Neutral),
        (Lever::Slot1, Forward(1)),
        (Lever::Slot7, Neutral),
        (Lever::Slot2, Forward(2)),
        (Lever::Slot8, Neutral),
        (Lever::Slot3, Forward(3)),
        (Lever::Neutral, Neutral),
        (Lever::Slot4, Forward(4)),
        (Lever::Reverse, Reverse),
    ] {
        assert_eq!(asked(lever, Presses::NONE), slot);
        // With a lever the two presses count for nothing.
        assert_eq!(asked(lever, up), slot);
        assert_eq!(asked(lever, down), slot);
    }
    // Where the lever was last is where the presses go on from.
    assert_eq!(asked(Lever::Slot3, Presses::NONE), Forward(3));
    assert_eq!(asked(Lever::None, Presses::NONE), Forward(3));
    assert_eq!(asked(Lever::None, up), Forward(4));
}

#[test]
fn a_slot_is_taken_with_the_clutch_past_its_bite_or_where_the_speeds_fit() {
    let table = manual();
    let idle = 800.0 * RPM;
    let window = 150.0 * RPM;
    let taken = |lever, clutch, engine_speed, speed| {
        let mut drivetrain = in_gear(Gear::Neutral, engine_speed);
        tick(&mut drivetrain, &table, &pedals(0.0, clutch, lever), speed);
        drivetrain.view().taken.unwrap()
    };
    // At a stand an idling engine fits no gear: the clutch, past its bite at 0.65.
    assert_eq!(taken(Lever::Slot1, 0.64, idle, 0.0), Gear::Neutral);
    assert_eq!(taken(Lever::Slot1, 0.66, idle, 0.0), FIRST);
    // At 4 m/s first turns at 198 rad/s: without the clutch, an engine within 150 rpm of it.
    let side = gear_side(4.0, RADIUS, TOTAL);
    for (off, fits) in [
        (0.0, true),
        (0.99, true),
        (-0.99, true),
        (1.01, false),
        (-1.01, false),
    ] {
        let found = taken(Lever::Slot1, 0.0, side + off * window, 4.0);
        assert_eq!(
            found,
            if fits { FIRST } else { Gear::Neutral },
            "{off} windows"
        );
    }
    // Reverse only at a stand, whatever the clutch and the speeds allow.
    for (speed, stands) in [
        (0.0, true),
        (0.29, true),
        (-0.29, true),
        (0.3, false),
        (-0.3, false),
    ] {
        let expected = if stands { Gear::Reverse } else { Gear::Neutral };
        assert_eq!(
            taken(Lever::Reverse, 1.0, idle, speed),
            expected,
            "at {speed} m/s"
        );
    }
    let side = gear_side(-1.0, RADIUS, -3.4 * 4.4);
    assert_eq!(taken(Lever::Reverse, 0.0, side, -1.0), Gear::Neutral);
}

#[test]
fn leaving_a_slot_is_neutral_at_once_and_the_slot_asked_for_is_taken_in_the_first_tick_it_may_be() {
    let table = manual();
    let window = 150.0 * RPM;
    // From first to second at 4 m/s with the clutch left alone and the accelerator released: the engine comes down.
    let mut drivetrain = held(in_gear(FIRST, gear_side(4.0, RADIUS, TOTAL)));
    let side = gear_side(4.0, RADIUS, 2.1 * 4.4);
    let input = pedals(0.0, 0.0, Lever::Slot2);
    let mut ticks = 0;
    loop {
        let fits = (drivetrain.engine_speed - side).abs() <= window;
        let push = tick(&mut drivetrain, &table, &input, 4.0);
        let view = drivetrain.view();
        assert_eq!(view.asked, Some(Gear::Forward(2)));
        if fits {
            assert_eq!(view.taken, Some(Gear::Forward(2)));
            assert_eq!(push.direction, 1.0);
            break;
        }
        assert_eq!((view.taken, view.held), (Some(Gear::Neutral), false));
        assert_eq!(
            (push.direction, push.drive_n, push.holding_n),
            (0.0, 0.0, 0.0)
        );
        ticks += 1;
        assert!(ticks < 120, "second is never taken");
    }
    assert!(ticks > 10, "taken after {ticks} ticks");

    // Neutral is always taken; and a slot, as the clutch passes its bite.
    tick(
        &mut drivetrain,
        &table,
        &pedals(0.0, 0.0, Lever::Neutral),
        4.0,
    );
    assert_eq!(drivetrain.view().taken, Some(Gear::Neutral));
    for (clutch, taken) in [
        (0.0, Gear::Neutral),
        (0.64, Gear::Neutral),
        (0.66, Gear::Forward(5)),
    ] {
        tick(
            &mut drivetrain,
            &table,
            &pedals(0.0, clutch, Lever::Slot5),
            1.0,
        );
        assert_eq!(
            drivetrain.view().taken,
            Some(taken),
            "the clutch at {clutch}"
        );
    }
}

#[test]
fn a_tick_of_the_clutch_is_split_where_its_two_sides_meet() {
    // What the tick begins with: the engine's speed, whether the clutch was held, the gearbox's side, the engine's
    // torque. What it ends with: the engine's speed, the mean of the torque passed toward the wheels, whether it holds.
    #[rustfmt::skip]
    let cases = [
        ("the engine slower, meeting as the tick ends", 100.0, false, 100.5, 20.0, 100.5, -10.0, false),
        ("the tick after it", 100.5, false, 100.5, 20.0, 100.5 + 10.0 / 60.0, 10.0, false),
        ("slower, meeting at half the tick, then holding", 100.0, false, 100.125, 5.0, 100.125, -2.5, true),
        ("faster, meeting at half the tick, then holding", 100.0, false, 99.875, -5.0, 99.875, 2.5, true),
        ("slower, then running ahead", 100.0, false, 100.25, 20.0, 100.25 + 10.0 / 120.0, 0.0, false),
        ("faster, then falling behind", 100.0, false, 99.75, -20.0, 99.75 - 10.0 / 120.0, 0.0, false),
        ("equal, driving within the clutch", 100.0, false, 100.0, 5.0, 100.0, 5.0, true),
        ("equal, holding back within the clutch", 100.0, false, 100.0, -5.0, 100.0, -5.0, true),
        ("equal, driving beyond the clutch", 100.0, false, 100.0, 20.0, 100.0 + 10.0 / 60.0, 10.0, false),
        ("equal, holding back beyond it", 100.0, false, 100.0, -20.0, 100.0 - 10.0 / 60.0, -10.0, false),
        ("slower and not meeting", 100.0, false, 110.0, 0.0, 100.0 + 10.0 / 60.0, -10.0, false),
        ("faster and not meeting", 100.0, false, 90.0, 0.0, 100.0 - 10.0 / 60.0, 10.0, false),
        ("held, the body a little faster", 100.0, true, 101.0, 5.0, 101.0, 5.0, true),
        ("held, the torque beyond the clutch", 100.0, true, 101.0, 20.0, 101.0 + 10.0 / 60.0, 10.0, false),
    ];
    for (what, speed, was_held, side, torque, ends_at, passed, holds) in cases {
        let (table, input) = plain(torque);
        // Forwards, and the same backwards in reverse.
        for (gear, direction) in [(FIRST, 1.0), (Gear::Reverse, -1.0)] {
            let mut drivetrain = in_gear(gear, speed);
            drivetrain.held = was_held;
            let push = drivetrain.step(&table, 1.0, &input, direction * side, &mut Vec::new());
            near(what, drivetrain.engine_speed, ends_at);
            near(what, push.drive_n - push.holding_n, passed);
            assert!(
                push.drive_n == 0.0 || push.holding_n == 0.0,
                "{what}: {push:?}"
            );
            assert_eq!(
                (drivetrain.held, push.direction),
                (holds, direction),
                "{what}"
            );
        }
    }
}

/// The cases' numbers: the same in every run.
struct Dice(u64);

impl Dice {
    fn roll(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn one_in(&mut self, count: u64) -> bool {
        self.roll().is_multiple_of(count)
    }

    fn one_of<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.roll() as usize % of.len()]
    }

    fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * ((self.roll() >> 40) as f32 / (1_u32 << 24) as f32)
    }
}

/// A tick of a running engine and its clutch walked in 4,096 parts: in each the clutch slips toward the other side and
/// lands on it where it would pass it, and from then on it holds, or slips the way the torque goes. The engine's speed
/// after it, and the mean of the torque passed toward the wheels.
fn walked(speed: f32, side: f32, torque: f32, limit: f32, inertia: f32) -> (f64, f64) {
    const PARTS: u16 = 4096;
    let [mut speed, side, torque, limit, inertia] =
        [speed, side, torque, limit, inertia].map(f64::from);
    let part = f64::from(DT) / f64::from(PARTS);
    let mut passed = 0.0;
    for _ in 0..PARTS {
        let now = if speed < side {
            -limit
        } else if speed > side {
            limit
        } else {
            torque.clamp(-limit, limit)
        };
        let next = speed + (torque - now) / inertia * part;
        let would_pass = (speed < side && next > side) || (speed > side && next < side);
        speed = if would_pass { side } else { next };
        passed += now / f64::from(PARTS);
    }
    (speed, passed)
}

#[test]
fn a_tick_of_the_clutch_is_that_of_one_walked_in_4096_parts() {
    let mut dice = Dice(2204);
    // How many began with the sides equal, never met, held, ran ahead, fell behind.
    let mut seen = [0_u32; 5];
    for case in 0..10_000 {
        let limit = dice.between(1.0, 300.0);
        let torque = limit * dice.between(-2.0, 2.0);
        let inertia = dice.between(0.05, 2.0);
        let speed = dice.between(0.0, 200.0);
        // The most the tick's torques could do.
        let largest = torque.abs() + limit;
        let step = speed_gained(largest, inertia);
        let equal = dice.one_in(8);
        let gap = if equal {
            0.0
        } else {
            step * dice.between(-2.0, 2.0)
        };
        let side = speed + gap;

        let tick = clutch_tick(speed, side, torque, limit, inertia);
        let what = format!(
            "case {case}: an engine of {inertia} kg·m² at {speed} rad/s giving {torque} N·m, the gearbox's side at \
             {side}, the clutch at {limit}: {tick:?}"
        );
        let (walked_speed, walked_passed) = walked(speed, side, torque, limit, inertia);
        assert!(
            (f64::from(tick.speed) - walked_speed).abs() <= 1e-3 * f64::from(step),
            "{what}, not {walked_speed}"
        );
        assert!(
            (f64::from(tick.passed) - walked_passed).abs() <= 1e-3 * f64::from(largest),
            "{what}, not {walked_passed}"
        );
        assert_eq!(
            tick.held,
            walked_speed == f64::from(side) && torque.abs() <= limit,
            "{what}"
        );

        // One history of the torque gives both: what the engine gained is what it gave and did not pass.
        let gained = f64::from(inertia) * (f64::from(tick.speed) - f64::from(speed));
        let kept = (f64::from(torque) - f64::from(tick.passed)) * f64::from(DT);
        let digits = inertia * (speed.abs() + side.abs() + step) + largest * DT;
        assert!(
            (gained - kept).abs() <= 2.0 * f64::from(digits * f32::EPSILON),
            "{what}: gained {gained}, kept {kept}"
        );

        let kind = if equal {
            0
        } else if tick.held {
            2
        } else if tick.passed.abs() == limit {
            1
        } else if torque > 0.0 {
            3
        } else {
            4
        };
        seen[kind] += 1;
    }
    assert!(seen.iter().all(|cases| *cases >= 400), "{seen:?}");
}

/// What a tick of a body of 1,200 kg on level ground leaves of its speed, moved by the drivetrain alone.
fn moved(speed: f32, push: &Push) -> f32 {
    speed + push.direction * push.drive_n / 1200.0 * DT
}

/// First let in from the pressed clutch over `ticks`, at a stand: each tick's speed as it began, its view, its push.
fn let_in(ticks: u16, accelerator: f32) -> Vec<(f32, DrivetrainView, Push)> {
    let table = manual();
    let mut drivetrain = in_gear(FIRST, 800.0 * RPM);
    let mut speed = 0.0;
    let step = |i: u16| {
        let clutch = 1.0 - f32::from(i) / f32::from(ticks);
        let before = speed;
        let input = pedals(accelerator, clutch, Lever::None);
        let push = tick(&mut drivetrain, &table, &input, speed);
        speed = moved(speed, &push);
        (before, drivetrain.view(), push)
    };
    (0..180).map(step).collect()
}

#[test]
fn let_in_slowly_the_clutch_slips_and_then_holds() {
    let ticks = let_in(120, 0.3);
    let holds = ticks.iter().position(|(_, view, _)| view.held).unwrap();
    let (slipping, holding) = ticks.split_at(holds);
    // The engine's side is the faster, and the clutch's share drives.
    let driving = |tick: &&(f32, DrivetrainView, Push)| tick.2.drive_n > 0.0;
    assert!(slipping.iter().filter(driving).count() > 10);
    for (speed, view, push) in slipping {
        assert!(view.running && view.engine_speed > gear_side(*speed, RADIUS, TOTAL));
        assert_eq!(push.holding_n, 0.0);
    }
    for (speed, view, push) in holding {
        assert!(view.running && view.held, "{view:?}");
        assert_eq!(view.engine_speed, gear_side(*speed, RADIUS, TOTAL));
        assert!(push.drive_n > 0.0);
    }
    assert!(holding.len() > 60);
}

#[test]
fn let_go_at_once_the_clutch_stalls_the_engine_which_then_only_holds() {
    let ticks = let_in(1, 0.0);
    let stalls = ticks.iter().position(|(_, view, _)| !view.running).unwrap();
    assert!((2..10).contains(&stalls), "after {stalls} ticks");
    // The clutch pressed, then driving up to the tick of the stall and in it, then holding.
    for (i, (_, _, push)) in ticks.iter().enumerate() {
        let (drive, holding) = (push.drive_n > 0.0, push.holding_n > 0.0);
        assert_eq!(
            (drive, holding),
            ((1..=stalls).contains(&i), i > stalls),
            "tick {i}"
        );
    }

    let table = manual();
    let mut stalled = in_gear(FIRST, 0.0);
    stalled.engine = EngineState::Stopped;
    // With the holding torque of a stopped engine, or as much as the clutch passes; the accelerator does nothing.
    let passes_10 = 0.64;
    let limit = clutch_limit(
        table.clutch.as_ref().unwrap(),
        pedals(0.0, passes_10, Lever::None).clutch_fraction(),
    );
    assert!((9.0..11.0).contains(&limit));
    for (what, clutch, lever, torque) in [
        ("the clutch released", 0.0, Lever::None, 15.0),
        ("the clutch half way", 0.5, Lever::None, 15.0),
        ("the clutch just biting", passes_10, Lever::None, limit),
        ("the clutch pressed", 1.0, Lever::None, 0.0),
        ("neutral", 0.0, Lever::Neutral, 0.0),
    ] {
        for accelerator in [0.0, 1.0] {
            for speed in [0.0, 1.0, -1.0] {
                let push = tick(
                    &mut stalled,
                    &table,
                    &pedals(accelerator, clutch, lever),
                    speed,
                );
                near(what, push.holding_n, torque * IN_FIRST);
                assert_eq!(push.drive_n, 0.0, "{what}");
                assert_stalled(&stalled);
            }
        }
    }
}

#[test]
fn the_tick_of_a_stall_gives_its_force_and_the_next_only_holds() {
    let table = manual();
    let released = pedals(0.0, 0.0, Lever::None);
    let after = |drivetrain: &mut Drivetrain, speed| {
        assert_stalled(drivetrain);
        let push = tick(drivetrain, &table, &released, speed);
        assert_eq!(push.drive_n, 0.0);
        near("the next tick", push.holding_n, 15.0 * IN_FIRST);
        assert_stalled(drivetrain);
    };
    // Slipping: the clutch let go at a stand, the engine a little above its stall speed.
    let mut slipping = in_gear(FIRST, 410.0 * RPM);
    let push = tick(&mut slipping, &table, &released, 0.0);
    near("the tick of the stall", push.drive_n, 300.0 * IN_FIRST);
    after(&mut slipping, 0.0);

    // Held: the body braked to where first turns the engine at 380 rpm. The tick passes the engine's own torque there:
    // the governor's 60 N·m less what holds it back.
    let mut braked = held(in_gear(FIRST, 410.0 * RPM));
    let speed = 380.0 * RPM / TOTAL * RADIUS;
    let push = tick(&mut braked, &table, &released, speed);
    near(
        "the tick of the stall",
        push.drive_n,
        (60.0 - (15.0 + 5.0 * 380.0 / 800.0)) * IN_FIRST,
    );
    after(&mut braked, speed);
}

#[test]
fn a_change_up_under_power_drives_until_the_clutch_is_open() {
    let table = manual();
    let speed = 4.0;
    let mut drivetrain = held(in_gear(FIRST, gear_side(speed, RADIUS, TOTAL)));
    let (mut held, mut ran_ahead) = (0, 0);
    for i in 0..=20_u16 {
        let input = pedals(1.0, f32::from(i) / 20.0, Lever::None);
        let push = tick(&mut drivetrain, &table, &input, speed);
        let view = drivetrain.view();
        let open = clutch_limit(table.clutch.as_ref().unwrap(), input.clutch_fraction()) == 0.0;
        assert_eq!(push.holding_n, 0.0, "holding the car back at {i}");
        assert_eq!(push.drive_n == 0.0, open);
        held += u32::from(view.held);
        ran_ahead += u32::from(!view.held && !open);
    }
    assert!(
        held >= 5 && ran_ahead >= 2,
        "{held} held, {ran_ahead} ran ahead"
    );
}

#[test]
fn braked_to_a_stand_in_gear_the_engine_follows_the_wheels_down_and_stalls() {
    let table = manual();
    let mut drivetrain = held(in_gear(FIRST, gear_side(4.0, RADIUS, TOTAL)));
    let mut stalled_at = None;
    for i in 0..=40_u16 {
        let speed = 4.0 - f32::from(i) / 10.0;
        tick(
            &mut drivetrain,
            &table,
            &pedals(0.0, 0.0, Lever::None),
            speed,
        );
        let side = gear_side(speed, RADIUS, TOTAL);
        if stalled_at.is_none() && drivetrain.engine == EngineState::Running {
            assert_eq!((drivetrain.engine_speed, drivetrain.held), (side, true));
            assert!(side >= 400.0 * RPM);
        } else {
            assert_stalled(&drivetrain);
            stalled_at = stalled_at.or(Some(side));
        }
    }
    assert!(stalled_at.unwrap() < 400.0 * RPM);
}

#[test]
fn rolling_against_its_gear_the_clutch_drives_along_the_gear() {
    let table = manual();
    for (gear, speed, direction) in [(FIRST, -1.0, 1.0), (Gear::Reverse, 1.0, -1.0)] {
        // Half way in, with the engine pulling: the clutch slips, and its share is a drive against the motion.
        let mut drivetrain = in_gear(gear, 2000.0 * RPM);
        let push = tick(
            &mut drivetrain,
            &table,
            &pedals(1.0, 0.5, Lever::None),
            speed,
        );
        assert!(push.drive_n > 0.0 && push.holding_n == 0.0, "{push:?}");
        assert_eq!(push.direction, direction);
        assert!(drivetrain.view().running && !drivetrain.view().held);
    }
}

#[test]
fn wheels_that_turn_an_engine_past_its_ceiling_leave_it_there() {
    let table = manual();
    for speed in [1e4, 1e6, f32::MAX, f32::INFINITY] {
        let mut drivetrain = held(in_gear(FIRST, 800.0 * RPM));
        let push = tick(
            &mut drivetrain,
            &table,
            &pedals(0.0, 0.0, Lever::None),
            speed,
        );
        assert_eq!((drivetrain.engine_speed, drivetrain.held), (CEILING, true));
        near("its holding torque", push.holding_n, 70.0 * IN_FIRST);
        assert_eq!(drivetrain.check(&table), Ok(()));
    }
    // The other way the engine stalls.
    let mut drivetrain = held(in_gear(FIRST, 800.0 * RPM));
    tick(
        &mut drivetrain,
        &table,
        &pedals(0.0, 0.0, Lever::None),
        f32::MIN,
    );
    assert_stalled(&drivetrain);
}

const SLOTS: [Lever; 8] = [
    Lever::Slot1,
    Lever::Slot2,
    Lever::Slot3,
    Lever::Slot4,
    Lever::Slot5,
    Lever::Slot6,
    Lever::Slot7,
    Lever::Slot8,
];

/// Drives `table` for 240 ticks, its pedals, its lever and the body's speed drawn again now and then, a stalled engine
/// started again as a restored state may have it: after every tick each number is finite and the state restores.
fn keeps_its_numbers_finite(table: &DrivetrainParams, speeds: &[f32], dice: &mut Dice) {
    assert_eq!(table.check(), Ok(()), "{table:?}");
    let engine = table.engine.as_ref().unwrap();
    let starts = [engine.stall_rpm * RPM, engine.idle_rpm * RPM, CEILING];
    let top = SLOTS[table.gearbox.as_ref().unwrap().ratios.len() - 1];
    let levers = [Lever::Neutral, Lever::Slot1, top, Lever::Reverse];
    let radius = dice.one_of(&[MIN_RADIUS_M, RADIUS, f32::MAX]);

    let mut drivetrain = Drivetrain::new(table, EngineAtStart::Running);
    let (mut input, mut speed) = (Input::default(), speeds[0]);
    for i in 0..240 {
        if dice.one_in(4) {
            let (accelerator, clutch) = (dice.one_of(&[0.0, 1.0]), dice.one_of(&[0.0, 0.5, 1.0]));
            input = pedals(accelerator, clutch, dice.one_of(&levers));
        }
        if dice.one_in(4) {
            speed = dice.one_of(speeds);
        }
        if drivetrain.engine == EngineState::Stopped && dice.one_in(4) {
            drivetrain.engine = EngineState::Running;
            drivetrain.ignition = true;
            drivetrain.clutch_open = false;
            drivetrain.engine_speed = dice.one_of(&starts);
            drivetrain.held = drivetrain.direction() != 0.0 && dice.one_in(2);
            assert_eq!(drivetrain.check(table), Ok(()), "{drivetrain:?}");
        }
        let push = drivetrain.step(table, radius, &input, speed, &mut Vec::new());
        let forces = [push.drive_n, push.holding_n];
        let finite =
            drivetrain.engine_speed.is_finite() && forces.iter().all(|force| force.is_finite());
        let one_way = forces.iter().all(|force| *force >= 0.0) && forces.contains(&0.0);
        let bytes = postcard::to_stdvec(&drivetrain).unwrap();
        let restores = postcard::from_bytes(&bytes).as_ref() == Ok(&drivetrain)
            && drivetrain.check(table).is_ok();
        assert!(
            finite && one_way && restores,
            "tick {i} at {speed} m/s on wheels of {radius} m, with {input:?}: {push:?}, {drivetrain:?}, {:?}; {table:?}",
            drivetrain.check(table)
        );
    }
}

type Change = fn(&mut DrivetrainParams);

/// A table's limits (`params.rs`), each at its smallest and at its largest.
const CORNERS: [[Change; 2]; 14] = {
    /// The smallest number above zero, and the number after it, and the one after that.
    const LEAST: [f32; 3] = [f32::from_bits(1), f32::from_bits(2), f32::from_bits(3)];
    const MOST: [f32; 3] = [
        MAX_RPM.next_down().next_down(),
        MAX_RPM.next_down(),
        MAX_RPM,
    ];
    /// The largest torque.
    const TORQUE: f32 = 100_000.0;
    fn speeds(table: &mut DrivetrainParams, [stall, idle, max]: [f32; 3]) {
        let engine = engine(table);
        (engine.stall_rpm, engine.idle_rpm, engine.max_rpm) = (stall, idle, max);
        table.starter.as_mut().unwrap().speed_rpm = Some(stall.next_down());
    }
    [
        [
            |t| speeds(t, [LEAST[1], LEAST[2], f32::from_bits(4)]),
            |t| speeds(t, MOST),
        ],
        // Stall and idle at their smallest with the largest speed there is, and the other way about.
        [
            |t| speeds(t, [LEAST[1], LEAST[2], MAX_RPM]),
            |t| speeds(t, [400.0, 800.0, 800.0_f32.next_up()]),
        ],
        [
            |t| engine(t).inertia_kgm2 = 0.001,
            |t| engine(t).inertia_kgm2 = 1000.0,
        ],
        [
            |t| engine(t).governor_nm_per_rad_s = 0.0,
            |t| engine(t).governor_nm_per_rad_s = TORQUE,
        ],
        [
            |t| engine(t).governor_max_nm = 0.0,
            |t| engine(t).governor_max_nm = TORQUE,
        ],
        [
            |t| engine(t).full_torque_nm = vec![[0.0, 0.0]],
            |t| engine(t).full_torque_nm = vec![[0.0, TORQUE], [MAX_RPM, TORQUE]],
        ],
        [
            |t| engine(t).holding_torque_nm = vec![[0.0, 0.0]],
            |t| engine(t).holding_torque_nm = vec![[0.0, TORQUE], [MAX_RPM, TORQUE]],
        ],
        // A step as steep as can be, at the smallest speed and at the largest.
        [
            |t| engine(t).full_torque_nm = vec![[0.0, TORQUE], [LEAST[0], 0.0]],
            |t| engine(t).holding_torque_nm = vec![[MOST[1], 0.0], [MOST[2], TORQUE]],
        ],
        [
            |t| clutch(t).max_torque_nm = LEAST[0],
            |t| clutch(t).max_torque_nm = TORQUE,
        ],
        [
            |t| clutch(t).bite_range = [0.0, LEAST[0]],
            |t| clutch(t).bite_range = [0.0, 1.0],
        ],
        [
            |t| gearbox(t).ratios = vec![0.01],
            |t| gearbox(t).ratios = vec![100.0; 8],
        ],
        [
            |t| gearbox(t).reverse_ratio = 0.01,
            |t| gearbox(t).reverse_ratio = 100.0,
        ],
        [
            |t| gearbox(t).final_drive = 0.01,
            |t| gearbox(t).final_drive = 100.0,
        ],
        [
            |t| {
                gearbox(t).efficiency = LEAST[0];
                gearbox(t).window_rpm = 0.0;
            },
            |t| {
                gearbox(t).efficiency = 1.0;
                gearbox(t).window_rpm = MAX_RPM;
            },
        ],
    ]
};

#[test]
fn every_accepted_table_keeps_every_number_finite() {
    const SPEEDS: [f32; 7] = [0.0, 0.001, -0.001, 30.0, -30.0, f32::MAX, f32::MIN];
    let mut dice = Dice(4022);
    // Every limit one at a time, and all together; each at every speed alone, and changing from one to another.
    let mut tables = Vec::new();
    for end in [0, 1] {
        let mut all = manual();
        for corner in &CORNERS {
            let mut one = manual();
            corner[end](&mut one);
            tables.push(one);
            corner[end](&mut all);
        }
        tables.push(all);
    }
    for table in &tables {
        for speed in SPEEDS {
            keeps_its_numbers_finite(table, &[speed], &mut dice);
        }
        keeps_its_numbers_finite(table, &SPEEDS, &mut dice);
    }
    // A thousand mixtures: each limit at its smallest, at its largest, or the test vehicle's.
    for _ in 0..1000 {
        let mut table = manual();
        for corner in &CORNERS {
            match dice.roll() % 3 {
                0 => corner[0](&mut table),
                1 => corner[1](&mut table),
                _ => {}
            }
        }
        keeps_its_numbers_finite(&table, &SPEEDS, &mut dice);
    }
}

#[test]
fn a_state_no_tick_leaves_is_refused() {
    let (automatic, manual) = (read(AUTOMATIC).unwrap(), manual());
    let idle = 800.0 * RPM;
    let selector = || selector_at(Selector::Drive, &automatic);
    let lever = |taken, asked| Drivetrain {
        gearbox: GearboxState::Lever { taken, asked },
        ..in_gear(FIRST, idle)
    };
    let stopped = |engine_speed| Drivetrain {
        engine: EngineState::Stopped,
        ..in_gear(FIRST, engine_speed)
    };
    for accepted in [
        in_gear(FIRST, 400.0 * RPM),
        in_gear(Gear::Neutral, CEILING),
        lever(Gear::Neutral, Gear::Forward(5)),
        held(in_gear(Gear::Reverse, idle)),
        stopped(0.0),
        Drivetrain {
            ignition: false,
            ..stopped(0.0)
        },
    ] {
        assert_eq!(accepted.check(&manual), Ok(()), "{accepted:?}");
    }
    let engine = |state: Drivetrain, engine_speed| Drivetrain {
        engine_speed,
        ..state
    };
    let dark = |state: Drivetrain| Drivetrain {
        ignition: false,
        ..state
    };
    #[rustfmt::skip]
    let cases = [
        ("a manual's selector", selector(), &manual, "scheme manual"),
        ("an automatic's lever", lever(FIRST, FIRST), &automatic, "scheme automatic_v0"),
        ("a sixth gear of five", lever(Gear::Forward(6), FIRST), &manual, "gear 6"),
        ("a gear 0", lever(Gear::Forward(0), FIRST), &manual, "gear 0"),
        ("a sixth slot asked for", lever(FIRST, Gear::Forward(6)), &manual, "gear 6"),
        ("a different gear asked for", lever(FIRST, Gear::Reverse), &manual, "asked"),
        ("an engine below its stall speed", in_gear(FIRST, f32::next_down(400.0 * RPM)), &manual, "41.887"),
        ("an engine above its ceiling", in_gear(FIRST, CEILING.next_up()), &manual, "10471.9"),
        ("an engine turning backwards", in_gear(FIRST, -idle), &manual, "-83.77"),
        ("an infinite speed", in_gear(FIRST, f32::INFINITY), &manual, "inf"),
        ("an undefined speed", in_gear(FIRST, f32::NAN), &manual, "NaN"),
        ("a stopped engine that turns", stopped(idle), &manual, "83.77"),
        ("a stopped engine's undefined speed", stopped(f32::NAN), &manual, "NaN"),
        ("an automatic's engine speed", engine(selector(), 1.0), &automatic, "1 rad/s"),
        ("an automatic's undefined speed", engine(selector(), f32::NAN), &automatic, "NaN"),
        ("an automatic's held clutch", held(selector()), &automatic, "clutch"),
        ("a held clutch in neutral", held(in_gear(Gear::Neutral, idle)), &manual, "clutch"),
        ("a clutch held by a stopped engine", held(stopped(0.0)), &manual, "clutch"),
        ("a manual's engine running with the ignition off", dark(in_gear(FIRST, idle)), &manual, "ignition"),
        ("an automatic's", dark(selector()), &automatic, "ignition"),
    ];
    for (what, state, table, words) in cases {
        let Err(refusal) = state.check(table) else {
            panic!("accepted {what}: {state:?}");
        };
        assert!(
            refusal.contains(words),
            "the refusal of {what} does not say {words:?}: {refusal}"
        );
    }
}

#[test]
fn a_state_is_written_and_read_back() {
    let automatic = read(AUTOMATIC).unwrap();
    for state in [
        selector_at(Selector::Reverse, &automatic),
        Drivetrain::new(&automatic, EngineAtStart::Off),
        Drivetrain::new(&manual(), EngineAtStart::Running),
        held(in_gear(Gear::Forward(5), 123.456)),
        in_gear(Gear::Reverse, CEILING),
    ] {
        let bytes = postcard::to_stdvec(&state).unwrap();
        assert_eq!(postcard::from_bytes::<Drivetrain>(&bytes).unwrap(), state);
    }
}
