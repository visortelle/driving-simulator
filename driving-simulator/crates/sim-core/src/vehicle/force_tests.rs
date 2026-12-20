//! The forces at the wheels (`mod.rs`): each row of SPEC-sim-vehicles' table, forwards and mirrored; and an engine's
//! force shared among the driven wheels that are on the ground in the tick itself.

use super::*;
use crate::Lever;

const SEDAN: &str = include_str!("../../../../data/vehicles/sedan.toml");
const MANUAL: &str = include_str!("../../tests/vehicles/manual.toml");
const THREE_AXLES: &str = include_str!("../../tests/vehicles/three-axle.toml");

fn read(text: &str) -> VehicleParams {
    VehicleParams::from_toml(text).unwrap()
}

/// A car at its start, in a world of its own whose ground its wheels' rays already see.
fn built(params: &VehicleParams) -> (Vehicle, PhysicsWorld) {
    let mut physics = crate::world::new_physics();
    let car = Vehicle::new(params, &StartPose::default(), &mut physics);
    physics.detect_collisions(&(), &());
    (car, physics)
}

fn tick(car: &mut Vehicle, params: &VehicleParams, physics: &mut PhysicsWorld, input: &Input) {
    car.apply_input(input, params, physics, &mut Vec::new());
    car.update(params, physics);
    physics.step();
}

fn drive(direction: f32, drive_n: f32) -> Push {
    Push {
        direction,
        drive_n,
        holding_n: 0.0,
        park_lock: false,
    }
}

fn engine_forces(car: &Vehicle) -> Vec<f32> {
    let wheels = car.controller.wheels().iter();
    wheels.map(|wheel| wheel.engine_force).collect()
}

/// Where the controller's own rays, cast in the last `update`, found something under a wheel.
fn controllers_flags(car: &Vehicle) -> Vec<bool> {
    let wheels = car.controller.wheels().iter();
    wheels
        .map(|wheel| wheel.raycast_info().is_in_contact)
        .collect()
}

#[test]
fn a_wheel_is_given_what_the_table_says_forwards_and_mirrored() {
    // The drive at the wheel, the force that holds it back, its brake, rolling resistance, the lock; the speed along
    // its gear; then the engine force along its gear and the brake, as a force.
    for (row, f, h, s, r, l, speed, engine, brake) in [
        ("1", 1000.0, 0.0, 0.0, 30.0, 5.0, 8.0, 1000.0, 35.0),
        (
            "1, against the gear",
            1000.0,
            0.0,
            0.0,
            30.0,
            0.0,
            -8.0,
            1000.0,
            30.0,
        ),
        ("2", 1000.0, 0.0, 40.0, 30.0, 5.0, 8.0, 960.0, 35.0),
        (
            "2, at a stand",
            1000.0,
            0.0,
            40.0,
            30.0,
            0.0,
            0.0,
            960.0,
            30.0,
        ),
        ("3", 400.0, 0.0, 1000.0, 30.0, 5.0, 8.0, 0.0, 635.0),
        (
            "3, both alike",
            1000.0,
            0.0,
            1000.0,
            30.0,
            0.0,
            0.0,
            0.0,
            30.0,
        ),
        ("4", 1000.0, 0.0, 400.0, 30.0, 5.0, -0.001, 1400.0, 35.0),
        ("5", 1000.0, 0.0, 1500.0, 30.0, 5.0, -1.0, 0.0, 2535.0),
        (
            "5, both alike",
            1000.0,
            0.0,
            1000.0,
            0.0,
            0.0,
            -1.0,
            0.0,
            2000.0,
        ),
        (
            "6, held back",
            0.0,
            300.0,
            400.0,
            30.0,
            5.0,
            8.0,
            0.0,
            735.0,
        ),
        (
            "6, held back, against the gear",
            0.0,
            300.0,
            0.0,
            30.0,
            0.0,
            -8.0,
            0.0,
            330.0,
        ),
        ("6", 0.0, 0.0, 0.0, 30.0, 0.0, 0.0, 0.0, 30.0),
    ] {
        for d in [1.0, -1.0] {
            let found = wheel_force(d * f, h, s, r, l, d, d * speed);
            assert_eq!(found, (d * engine, brake * DT), "row {row}, direction {d}");
        }
    }
    // SPEC-sim-vehicles, AC3: a reverse drive of 1,000 N against a brake of 40 N; a vehicle rolling backwards at 1 m/s
    // in a forward gear, its drive and its brake 1,000 N; one a hair backwards, its brake 400 N, and the tick after.
    assert_eq!(
        wheel_force(-1000.0, 0.0, 40.0, 0.0, 0.0, -1.0, -5.0).0,
        -960.0
    );
    assert_eq!(
        wheel_force(1000.0, 0.0, 1000.0, 0.0, 0.0, 1.0, -1.0),
        (0.0, 2000.0 * DT)
    );
    assert_eq!(
        wheel_force(1000.0, 0.0, 400.0, 0.0, 0.0, 1.0, -0.001).0,
        1400.0
    );
    assert_eq!(
        wheel_force(1000.0, 0.0, 400.0, 0.0, 0.0, 1.0, 0.001).0,
        600.0
    );
    // No drive is handed back as it came: a reverse gear's is a negative zero, and stays the bits it was.
    let (engine, _) = wheel_force(-0.0, 0.0, 400.0, 30.0, 0.0, -1.0, -5.0);
    assert_eq!(engine.to_bits(), (-0.0f32).to_bits());
}

/// A file's two brake forces and its mass have no largest value, so a brake may be infinite; it is never an undefined
/// number, and no engine force is either.
#[test]
fn a_brake_past_the_largest_number_is_infinite_and_never_undefined() {
    let (inf, max) = (f32::INFINITY, f32::MAX);
    for (row, f, h, s, r, l, speed) in [
        ("3, an infinite brake", 1000.0, 0.0, inf, 30.0, 0.0, 1.0),
        ("5, an infinite brake", 1000.0, 0.0, inf, 30.0, 0.0, -1.0),
        ("6, an infinite brake", 0.0, 300.0, inf, 30.0, 0.0, 1.0),
        // Sums of numbers that are none of them infinite.
        ("1", 1000.0, 0.0, 0.0, max, max, 1.0),
        ("2", 1000.0, 0.0, 1.0, max, max, 1.0),
        ("3", 1000.0, 0.0, max, max, 0.0, 1.0),
        ("4", 1000.0, 0.0, 1.0, max, max, -1.0),
        (
            "5, where s + r + l is none",
            1.5e38,
            0.0,
            1.5e38,
            5e37,
            0.0,
            -1.0,
        ),
        ("6", 0.0, max, max, 30.0, 0.0, 1.0),
    ] {
        for d in [1.0, -1.0] {
            let (engine, brake) = wheel_force(d * f, h, s, r, l, d, d * speed);
            assert!(engine.is_finite(), "row {row}, direction {d}: {engine}");
            assert_eq!(brake, inf, "row {row}, direction {d}");
        }
    }
    // The largest engine force: half of a file's largest, with the largest brake below it, against the gear.
    let half = max / 2.0;
    assert!(
        wheel_force(half, 0.0, half.next_down(), 30.0, 0.0, 1.0, -1.0)
            .0
            .is_finite()
    );

    // An infinite brake stops a car as any brake large enough does.
    let mut params = read(SEDAN);
    params.brakes.max_force_n = max;
    params.brakes.handbrake_force_n = max;
    assert_eq!(params.check(), Ok(()));
    let (mut car, mut physics) = built(&params);
    car.drivetrain.set_selector(Selector::Drive);
    physics.bodies[car.chassis].set_linvel(Vector::new(0.0, 0.0, -5.0), true);
    let both = Input::from_fractions(0.0, 1.0, 0.0, true);
    for _ in 0..180 {
        tick(&mut car, &params, &mut physics, &both);
        assert_eq!(car.check(&params, &physics), Ok(()));
    }
    assert_eq!(car.controller.wheels()[2].brake, inf);
    let speed = forward_speed(&physics.bodies[car.chassis]);
    assert!(speed.abs() < 0.01, "it still rolls at {speed} m/s");
}

/// SPEC-sim-vehicles, AC3: driven by 1,000 N at each of two wheels and braked by 400 N at each wheel, the car moves
/// off though it rolls a hair the other way, which a brake the larger would not let it.
#[test]
fn a_car_a_hair_the_wrong_way_moves_off_against_its_brakes() {
    let mut params = read(SEDAN);
    params.brakes.max_force_n = 1600.0;
    for axle in &mut params.axle {
        axle.brake_share = 0.5;
    }
    assert_eq!(params.check(), Ok(()));
    let braked = Input::from_fractions(0.0, 1.0, 0.0, false);
    for direction in [1.0, -1.0] {
        let (mut car, mut physics) = built(&params);
        for _ in 0..120 {
            tick(&mut car, &params, &mut physics, &Input::default());
        }
        let body = &mut physics.bodies[car.chassis];
        let forward = *body.rotation() * Vector::NEG_Z;
        body.set_linvel(forward * (direction * -0.001), true);
        for i in 0..120 {
            let speed = forward_speed(&physics.bodies[car.chassis]);
            assert_eq!(speed * direction < 0.0, i == 0, "tick {i}: {speed} m/s");
            car.drive_wheels(&braked, &params, &physics, speed, &drive(direction, 2000.0));
            let force = direction * if i == 0 { 1400.0 } else { 600.0 };
            assert_eq!(engine_forces(&car), [force, force, 0.0, 0.0], "tick {i}");
            car.update(&params, &mut physics);
            physics.step();
        }
        let speed = forward_speed(&physics.bodies[car.chassis]);
        assert!(
            speed * direction > 0.2,
            "{speed} m/s, direction {direction}"
        );
    }
}

#[test]
fn a_force_is_shared_by_the_driven_wheels_on_the_ground_or_by_all_of_them_when_none_is() {
    let flags = |flags: [bool; 4]| {
        let mut all = [false; MAX_WHEELS];
        all[..4].copy_from_slice(&flags);
        all
    };
    let front = flags([true, true, false, false]);
    let four = flags([true; 4]);
    for (driven, grounded, expected) in [
        (front, flags([true; 4]), [0.5, 0.5, 0.0, 0.0]),
        (
            front,
            flags([false, true, true, true]),
            [0.0, 1.0, 0.0, 0.0],
        ),
        (
            front,
            flags([true, false, true, true]),
            [1.0, 0.0, 0.0, 0.0],
        ),
        (
            front,
            flags([false, false, true, true]),
            [0.5, 0.5, 0.0, 0.0],
        ),
        (front, flags([false; 4]), [0.5, 0.5, 0.0, 0.0]),
        (
            four,
            flags([true, false, true, true]),
            [1.0 / 3.0, 0.0, 1.0 / 3.0, 1.0 / 3.0],
        ),
        (four, flags([false; 4]), [0.25; 4]),
    ] {
        for (push, along, holding) in [
            (drive(1.0, 3000.0), 3000.0, 0.0),
            (drive(-1.0, 3000.0), -3000.0, 0.0),
            (
                Push {
                    holding_n: 600.0,
                    ..drive(1.0, 0.0)
                },
                0.0,
                600.0,
            ),
        ] {
            let found = shares(&push, driven, grounded);
            for (i, share) in expected.into_iter().enumerate() {
                let wanted = (share * along, share * holding);
                let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
                assert!(
                    near(found[i].0, wanted.0) && near(found[i].1, wanted.1),
                    "wheel {i} of {driven:?} on {grounded:?}: {:?}, not {wanted:?}",
                    found[i]
                );
            }
            assert!(found[4..].iter().all(|share| *share == (0.0, 0.0)));
        }
    }
}

/// The manual test vehicle's body rolled about its forward axis and raised, so that the wheels of one side hang: its
/// left side's with `side` 1, its right side's with -1.
fn rolled(params: &VehicleParams, side: f32) -> Pose {
    let (sin, cos) = fmath::sin_cos(-0.15 * side / 2.0);
    Pose::from_parts(
        Vector::new(0.0, params.body.centre_of_mass_height_m + 0.15, 0.0),
        Rotation::from_xyzw(0.0, 0.0, sin, cos),
    )
}

#[test]
fn an_engines_force_goes_to_the_driven_wheels_on_the_ground_in_the_tick_itself() {
    let params = read(MANUAL);
    let (mut car, mut physics) = built(&params);
    let standing = *physics.bodies[car.chassis].position();
    let lifted = Pose::from_parts(Vector::new(0.0, 2.0, 0.0), standing.rotation);
    let push = drive(1.0, 2000.0);
    let shared = |car: &mut Vehicle, physics: &PhysicsWorld| {
        car.drive_wheels(&Input::default(), &params, physics, 0.0, &push);
        engine_forces(car)
    };
    let alike = [1000.0, 1000.0, 0.0, 0.0];

    // The first tick: the controller has cast no ray yet, and all its flags are down.
    physics.bodies[car.chassis].set_position(rolled(&params, 1.0), true);
    assert_eq!(controllers_flags(&car), [false; 4]);
    assert_eq!(shared(&mut car, &physics), [0.0, 2000.0, 0.0, 0.0]);

    // Each pose is cast by the drivetrain's side first and by the controller after; no step moves the body between.
    for (what, pose, on_the_ground, forces) in [
        ("standing", standing, [true, true], alike),
        (
            "its left wheels hanging",
            rolled(&params, 1.0),
            [false, true],
            [0.0, 2000.0, 0.0, 0.0],
        ),
        (
            "its right wheels hanging",
            rolled(&params, -1.0),
            [true, false],
            [2000.0, 0.0, 0.0, 0.0],
        ),
        ("lifted clear", lifted, [false, false], alike),
        ("standing again", standing, [true, true], alike),
        (
            "its right wheels hanging again",
            rolled(&params, -1.0),
            [true, false],
            [2000.0, 0.0, 0.0, 0.0],
        ),
    ] {
        physics.bodies[car.chassis].set_position(pose, true);
        let found = shared(&mut car, &physics);
        car.update(&params, &mut physics);
        assert_eq!(controllers_flags(&car)[..2], on_the_ground, "{what}");
        assert_eq!(found, forces, "{what}");
    }

    // A reset: the flags still say what the last cast found.
    car.reset(&params, &StartPose::default(), &mut physics);
    assert_eq!(controllers_flags(&car)[..2], [true, false]);
    assert_eq!(shared(&mut car, &physics), alike);
}

/// The vehicle's own rays find what the controller's find a moment later, in every tick of a fall from one side's
/// wheels onto the other's.
#[test]
fn the_vehicles_rays_are_the_controllers() {
    let params = read(MANUAL);
    let (mut car, mut physics) = built(&params);
    let body = &mut physics.bodies[car.chassis];
    body.set_position(rolled(&params, 1.0), true);
    body.set_angvel(Vector::new(0.0, 0.0, 2.5), true);
    let mut seen = Vec::new();
    for i in 0..180 {
        car.apply_input(&Input::default(), &params, &physics, &mut Vec::new());
        let found = car.on_the_ground_now(&params, &physics);
        car.update(&params, &mut physics);
        let flags = controllers_flags(&car);
        assert_eq!(found[..2], flags[..2], "tick {i}");
        assert!(
            found[2..].iter().all(|found| !found),
            "a wheel that is not driven"
        );
        seen.push((flags[0], flags[1]));
        physics.step();
    }
    for both in [(false, true), (true, false), (true, true)] {
        assert!(seen.contains(&both), "{both:?} never came: {seen:?}");
    }
    assert_eq!(seen.last(), Some(&(true, true)));
}

/// How far the manual test vehicle, stalled in first, rolls from `speed` with its lever at `lever`.
fn rolls(speed: f32, lever: Lever) -> f32 {
    let params = read(MANUAL);
    let (mut car, mut physics) = built(&params);
    let stall = |clutch| Input {
        clutch,
        lever: Lever::Slot1,
        ..Input::default()
    };
    tick(&mut car, &params, &mut physics, &stall(crate::PEDAL_FULL));
    for _ in 0..120 {
        tick(&mut car, &params, &mut physics, &stall(0));
    }
    let view = car.view(&params, &physics).drivetrain;
    assert!(view.ignition && !view.running, "{view:?}");

    let body = &mut physics.bodies[car.chassis];
    let forward = *body.rotation() * Vector::NEG_Z;
    body.set_linvel(forward * speed, true);
    let start = body.translation();
    let input = Input {
        throttle: crate::PEDAL_FULL,
        lever,
        ..Input::default()
    };
    for i in 0..900 {
        tick(&mut car, &params, &mut physics, &input);
        assert!(
            engine_forces(&car).iter().all(|force| *force == 0.0),
            "driven in tick {i}"
        );
        // Its body rocks on its springs as it stops, by less than a hundredth of the speed it came with.
        let now = forward_speed(&physics.bodies[car.chassis]);
        assert!(
            now / speed > -0.01,
            "from {speed} m/s to {now}, the other way, in tick {i}"
        );
    }
    let body = &physics.bodies[car.chassis];
    let now = forward_speed(body);
    assert!(now.abs() < 1e-3, "still rolling at {now} m/s");
    (body.translation() - start).length()
}

#[test]
fn a_stalled_engine_in_gear_holds_a_car_that_would_roll_either_way_and_never_pushes_it() {
    for speed in [1.0, -1.0] {
        let (in_gear, free) = (rolls(speed, Lever::Slot1), rolls(speed, Lever::Neutral));
        assert!(
            free >= 3.0 * in_gear && in_gear > 0.1,
            "from {speed} m/s: {in_gear} m in gear, {free} m in neutral"
        );
    }
}

/// The table's rows 2 to 5 hold for every scheme: a wheel of an automatic_v0 that is driven and has the handbrake is
/// given the difference of the two, where its drive alone used to win.
#[test]
fn an_automatics_driven_wheel_with_the_handbrake_is_given_what_is_left_of_the_two() {
    let params = read(THREE_AXLES);
    // Four driven wheels of six; the handbrake on the last axle, which is driven.
    let quarter = params.drivetrain.max_force_n / 4.0;
    let rolling = params.tyres.rolling_resistance * params.body.mass_kg * GRAVITY / 6.0;
    let left = params.brakes.handbrake_force_n / 2.0 - quarter;
    assert!(left > 0.0);
    for (selector, direction) in [(Selector::Drive, 1.0), (Selector::Reverse, -1.0)] {
        for handbrake in [false, true] {
            let (mut car, physics) = built(&params);
            car.drivetrain.set_selector(selector);
            let input = Input::from_fractions(1.0, 0.0, 0.0, handbrake);
            car.apply_input(&input, &params, &physics, &mut Vec::new());
            let full = direction * quarter;
            let (last, brake) = if handbrake { (0.0, left) } else { (full, 0.0) };
            let what = format!("{selector:?}, the handbrake {handbrake}");
            assert_eq!(
                engine_forces(&car),
                [full, full, 0.0, 0.0, last, last],
                "{what}"
            );
            for wheel in &car.controller.wheels()[4..] {
                let wanted = (brake + rolling) * DT;
                assert!(
                    (wheel.brake / wanted - 1.0).abs() < 1e-5,
                    "{what}: {}",
                    wheel.brake
                );
            }
        }
    }
}
