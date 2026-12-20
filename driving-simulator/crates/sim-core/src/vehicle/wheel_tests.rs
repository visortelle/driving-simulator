//! The unit built from its description (`mod.rs`): the sedan's numbers and forces are to the bit those of the code
//! before a description held any number of axles; a unit of three axles takes each axle's own numbers; and units on
//! six, eight and ten wheels settle when pushed sideways, as the sedan's four wheels do (SPEC-sim-vehicles, W1).

use super::params::{Axle, VehicleParams};
use super::*;

const SEDAN: &str = include_str!("../../../../data/vehicles/sedan.toml");
const THREE_AXLES: &str = include_str!("../../tests/vehicles/three-axle.toml");

fn sedan() -> VehicleParams {
    VehicleParams::from_toml(SEDAN).unwrap()
}

/// A car at its start, in a world of its own whose ground its wheels' rays already see.
fn built(params: &VehicleParams) -> (Vehicle, PhysicsWorld) {
    let mut physics = crate::world::new_physics();
    let car = Vehicle::new(params, &StartPose::default(), &mut physics);
    physics.detect_collisions(&(), &());
    (car, physics)
}

fn apply(car: &mut Vehicle, params: &VehicleParams, physics: &PhysicsWorld, input: &Input) {
    car.apply_input(input, params, physics, &mut Vec::new());
}

/// The colliders on the car's body, in the order it got them: centre from the centre of mass, and half sizes.
fn colliders(car: &Vehicle, physics: &PhysicsWorld) -> Vec<([f32; 3], [f32; 3])> {
    physics.bodies[car.chassis]
        .colliders()
        .iter()
        .map(|handle| {
            let collider = &physics.colliders[*handle];
            let centre = collider.position_wrt_parent().unwrap().translation;
            let half = collider.shape().as_cuboid().unwrap().half_extents;
            (centre.to_array(), half.to_array())
        })
        .collect()
}

fn bits<const N: usize>(values: [f32; N]) -> [u32; N] {
    values.map(f32::to_bits)
}

fn near<const N: usize>(found: [f32; N], wanted: [f32; N]) -> bool {
    found.iter().zip(wanted).all(|(f, w)| (f - w).abs() < 1e-5)
}

/// The car as the code worked it out before T-2203: the same expressions in the same order, copied from commit
/// cb055619 with the working tree of 2026-12-09, fed from the sedan's file of today. Nothing but this test reads them.
mod before {
    use super::*;

    /// The four wheels were all alike: the first axle's numbers stand for the tables `wheels` and `suspension`.
    fn wheels(params: &VehicleParams) -> &Axle {
        &params.axle[0]
    }

    fn axle_distances(params: &VehicleParams) -> (f32, f32) {
        let wheelbase = params.axle[1].behind_first_m;
        let front_share = params.body.front_axle_load_share;
        (wheelbase * (1.0 - front_share), wheelbase * front_share)
    }

    pub fn body_box_vectors(params: &VehicleParams) -> (Vector, Vector) {
        let body = &params.body;
        let (to_front_axle, to_rear_axle) = axle_distances(params);
        let box_height = body.height_m - body.ground_clearance_m;
        let center = Vector::new(
            0.0,
            body.ground_clearance_m + box_height / 2.0 - body.centre_of_mass_height_m,
            (to_rear_axle - to_front_axle) / 2.0,
        );
        (
            center,
            Vector::new(body.width_m / 2.0, box_height / 2.0, body.length_m / 2.0),
        )
    }

    pub fn inertia(params: &VehicleParams) -> Vector {
        let body = &params.body;
        let full = body_box_vectors(params).1 * 2.0;
        Vector::new(
            body.mass_kg / 12.0 * (full.y * full.y + full.z * full.z),
            body.mass_kg / 12.0 * (full.x * full.x + full.z * full.z),
            body.mass_kg / 12.0 * (full.x * full.x + full.y * full.y),
        )
    }

    pub fn outline(params: &VehicleParams, pose: &Pose) -> [[f32; 2]; 4] {
        let (center, half) = body_box_vectors(params);
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(sx, sz)| {
            let corner = *pose * (center + Vector::new(sx * half.x, 0.0, sz * half.z));
            [corner.x, corner.z]
        })
    }

    /// A wheel's hard point, rest length, radius and tuning.
    pub fn wheel(params: &VehicleParams, index: usize) -> (Vector, f32, f32, WheelTuning) {
        let (body, suspension) = (&params.body, wheels(params));
        let front = index < 2;
        let left = index.is_multiple_of(2);
        let (to_front_axle, to_rear_axle) = axle_distances(params);
        let axle_share = if front {
            body.front_axle_load_share
        } else {
            1.0 - body.front_axle_load_share
        };
        let static_load = body.mass_kg * GRAVITY * axle_share / 2.0;
        let sag = static_load / suspension.stiffness_n_per_m;
        let static_length = suspension.travel_m + BUMP_STOP_LENGTH;
        let half_track = wheels(params).track_m / 2.0;
        let hard_point = Vector::new(
            if left { -half_track } else { half_track },
            -body.centre_of_mass_height_m + wheels(params).radius_m + static_length,
            if front { -to_front_axle } else { to_rear_axle },
        );
        let tuning = WheelTuning {
            suspension_stiffness: suspension.stiffness_n_per_m / body.mass_kg,
            suspension_compression: suspension.damping_compression_ns_per_m / body.mass_kg,
            suspension_damping: suspension.damping_rebound_ns_per_m / body.mass_kg,
            max_suspension_travel: sag + suspension.travel_m,
            side_friction_stiffness: 1.0,
            friction_slip: params.tyres.friction,
            max_suspension_force: body.mass_kg * GRAVITY,
        };
        (
            hard_point,
            static_length + sag,
            wheels(params).radius_m,
            tuning,
        )
    }

    /// A wheel's engine force, brake and angle, and the angle its view gives, for a front-drive car with the selector
    /// at `selector`, the forward speed `speed` and the road wheels at `steering`.
    pub fn forces(
        params: &VehicleParams,
        (selector, speed, steering): (Selector, f32, f32),
        input: &Input,
        index: usize,
    ) -> [f32; 4] {
        let (throttle, brake) = (input.throttle_fraction(), input.brake_fraction());
        let direction = match selector {
            Selector::Drive => 1.0,
            Selector::Reverse => -1.0,
            Selector::Park | Selector::Neutral => 0.0,
        };
        let speed_along = speed * direction;
        let engine = &params.drivetrain;
        let mut traction = direction.abs()
            * throttle
            * engine
                .max_force_n
                .min(engine.max_power_kw * 1000.0 / speed_along.max(1.0));
        let over_reverse_limit =
            selector == Selector::Reverse && speed_along >= engine.reverse_max_speed_kmh * KMH;
        if brake > 0.0 || over_reverse_limit {
            traction = 0.0;
        }
        let front_share = params.axle[0].brake_share;
        let service = brake * params.brakes.max_force_n;
        let handbrake = if input.handbrake {
            params.brakes.handbrake_force_n
        } else {
            0.0
        };
        let front_brake = service * front_share / 2.0;
        let rear_brake = (service * (1.0 - front_share) + handbrake) / 2.0;
        let rolling = params.tyres.rolling_resistance * params.body.mass_kg * GRAVITY / 4.0;
        let park_lock = if selector == Selector::Park {
            params.body.mass_kg * GRAVITY
        } else {
            0.0
        };
        let driven_count = 2.0;
        let front = index < 2;
        let driven = front;
        let engine_force = if driven {
            direction * traction / driven_count
        } else {
            0.0
        };
        let lock = if driven { park_lock } else { 0.0 };
        [
            engine_force,
            ((if front { front_brake } else { rear_brake }) + rolling + lock) * DT,
            if front { -steering } else { 0.0 },
            if front { steering } else { 0.0 },
        ]
    }
}

#[test]
fn the_sedans_numbers_are_those_of_before_to_the_bit() {
    let params = sedan();
    let (car, physics) = built(&params);

    // The body: its box, what collides, its inertia and its outline.
    let (center, half) = before::body_box_vectors(&params);
    let (found_center, found_half) = body_box(&params);
    assert_eq!(bits(found_center), bits(center.to_array()));
    assert_eq!(bits(found_half), bits(half.to_array()));
    let found = colliders(&car, &physics);
    assert_eq!(found.len(), 1);
    assert_eq!(bits(found[0].0), bits(center.to_array()));
    assert_eq!(bits(found[0].1), bits(half.to_array()));
    assert_eq!(
        bits(inertia(&params).to_array()),
        bits(before::inertia(&params).to_array())
    );
    let pose = physics.bodies[car.chassis].position();
    assert_eq!(
        car.outline(&params, &physics).map(bits),
        before::outline(&params, pose).map(bits)
    );

    // The wheels.
    let wheels = car.controller.wheels();
    assert_eq!(wheels.len(), 4);
    for (index, wheel) in wheels.iter().enumerate() {
        let (hard_point, rest_length, radius, tuning) = before::wheel(&params, index);
        assert_eq!(
            bits(wheel.chassis_connection_point_cs.to_array()),
            bits(hard_point.to_array()),
            "wheel {index}"
        );
        assert_eq!(
            bits([
                wheel.suspension_rest_length,
                wheel.radius,
                wheel.suspension_stiffness,
                wheel.damping_compression,
                wheel.damping_relaxation,
                wheel.max_suspension_travel,
                wheel.side_friction_stiffness,
                wheel.friction_slip,
                wheel.max_suspension_force,
            ]),
            bits([
                rest_length,
                radius,
                tuning.suspension_stiffness,
                tuning.suspension_compression,
                tuning.suspension_damping,
                tuning.max_suspension_travel,
                tuning.side_friction_stiffness,
                tuning.friction_slip,
                tuning.max_suspension_force,
            ]),
            "wheel {index}"
        );
    }

    // The forces and the angles, in every way a wheel is driven, braked, held and turned.
    let pedals = |throttle, brake, steer, handbrake| {
        Input::from_fractions(throttle, brake, steer, handbrake)
    };
    let situations = [
        (
            "P at rest",
            Selector::Park,
            0.0,
            pedals(0.0, 0.0, 0.0, false),
            1,
        ),
        (
            "P, pedals pressed",
            Selector::Park,
            0.0,
            pedals(1.0, 0.3, 0.0, true),
            1,
        ),
        (
            "D, pulling",
            Selector::Drive,
            10.0,
            pedals(0.6, 0.0, 0.0, false),
            1,
        ),
        (
            "D, from rest",
            Selector::Drive,
            0.5,
            pedals(1.0, 0.0, 0.0, false),
            1,
        ),
        (
            "D, braking",
            Selector::Drive,
            10.0,
            pedals(0.5, 0.4, 0.0, false),
            1,
        ),
        (
            "R",
            Selector::Reverse,
            -3.0,
            pedals(0.7, 0.0, -0.4, false),
            5,
        ),
        (
            "R past its limit",
            Selector::Reverse,
            -6.0,
            pedals(0.7, 0.0, 0.0, false),
            1,
        ),
        (
            "N, handbrake",
            Selector::Neutral,
            2.0,
            pedals(0.0, 0.0, 0.0, true),
            1,
        ),
        (
            "N, both brakes",
            Selector::Neutral,
            2.0,
            pedals(0.0, 1.0, 0.0, true),
            1,
        ),
        (
            "full right lock",
            Selector::Drive,
            1.0,
            pedals(0.2, 0.0, 1.0, false),
            30,
        ),
        (
            "half left",
            Selector::Drive,
            15.0,
            pedals(0.2, 0.0, -0.5, false),
            7,
        ),
        (
            "straight ahead",
            Selector::Drive,
            0.0,
            pedals(0.0, 0.0, 0.0, false),
            1,
        ),
    ];
    for (what, selector, speed, input, ticks) in situations {
        let (mut car, mut physics) = built(&params);
        car.drivetrain.set_selector(selector);
        physics.bodies[car.chassis].set_linvel(Vector::new(0.0, 0.0, -speed), true);
        for _ in 0..ticks {
            apply(&mut car, &params, &physics, &input);
        }
        let speed = forward_speed(&physics.bodies[car.chassis]);
        let state = (selector, speed, car.steering);
        let view = car.view(&params, &physics);
        for (index, wheel) in car.controller.wheels().iter().enumerate() {
            let found = [
                wheel.engine_force,
                wheel.brake,
                wheel.steering,
                view.wheels[index].steer,
            ];
            let wanted = before::forces(&params, state, &input, index);
            assert_eq!(
                bits(found),
                bits(wanted),
                "{what}, wheel {index}: engine force, brake, angle and the view's {found:?}, not {wanted:?}"
            );
        }
    }
}

#[test]
fn a_unit_takes_each_axles_own_numbers() {
    let params = VehicleParams::from_toml(THREE_AXLES).unwrap();
    let (mut car, physics) = built(&params);

    // Its axle groups' middles stand 0.80 m and 5.40 m behind the first axle, 4.60 m apart. The front group carries
    // 0.55 of the weight, so the centre of mass is 0.45 of that, 2.07 m, behind the front group's middle.
    let places = [-2.07 - 0.80, -2.07 + 0.80, 2.53];
    let weight = 12000.0 * GRAVITY;
    let loads = [
        weight * 0.55 / 4.0,
        weight * 0.55 / 4.0,
        weight * 0.45 / 2.0,
    ];
    let wheels = car.controller.wheels();
    assert_eq!(wheels.len(), 6);
    for (index, wheel) in wheels.iter().enumerate() {
        let (axle, place, load) = (&params.axle[index / 2], places[index / 2], loads[index / 2]);
        let side = if index.is_multiple_of(2) { -0.5 } else { 0.5 };
        let hard_point = [
            side * axle.track_m,
            -1.0 + axle.radius_m + axle.travel_m + 0.05,
            place,
        ];
        assert!(
            near(wheel.chassis_connection_point_cs.to_array(), hard_point),
            "wheel {index} hangs at {}, not at {hard_point:?}",
            wheel.chassis_connection_point_cs
        );
        let sag = load / axle.stiffness_n_per_m;
        let rest_length = axle.travel_m + 0.05 + sag;
        let friction = if index < 4 { 1.0 } else { 0.9 };
        assert!(
            near(
                [
                    wheel.radius,
                    wheel.suspension_rest_length,
                    wheel.max_suspension_travel,
                    wheel.friction_slip,
                    wheel.side_friction_stiffness,
                ],
                [
                    [0.48, 0.46, 0.50][index / 2],
                    rest_length,
                    sag + axle.travel_m,
                    friction,
                    4.0 / 6.0,
                ]
            ),
            "wheel {index}"
        );
    }

    // What collides: the cab and the box. The frame's origin, midway between the two groups' middles, is 0.23 m behind
    // the centre of mass.
    let found = colliders(&car, &physics);
    assert_eq!(found.len(), 2);
    assert!(near(found[0].0, [0.0, 0.65, 0.23 - 3.40]) && near(found[0].1, [1.15, 1.25, 0.90]));
    assert!(near(found[1].0, [0.0, 0.95, 0.23 + 0.65]) && near(found[1].1, [1.20, 1.05, 3.05]));
    // The outline is the whole body's rectangle, from the first shape's front: 8 m long, though the cab is 1.8 m.
    let (front, rear) = (0.23 - 4.30, 0.23 - 4.30 + 8.0);
    let corners = [[-1.2, front], [1.2, front], [1.2, rear], [-1.2, rear]];
    for (corner, wanted) in car.outline(&params, &physics).into_iter().zip(corners) {
        assert!(
            near(corner, wanted),
            "a corner at {corner:?}, not {wanted:?}"
        );
    }

    // P at rest: the park lock on the driven wheels, the first axle's and the last's; rolling resistance on all six.
    let rolling = 0.008 * weight / 6.0;
    apply(&mut car, &params, &physics, &Input::default());
    for (index, wheel) in car.controller.wheels().iter().enumerate() {
        let driven = !(2..4).contains(&index);
        let wanted = (rolling + if driven { weight } else { 0.0 }) * DT;
        assert!((wheel.brake / wanted - 1.0).abs() < 1e-5, "wheel {index}");
    }
    // D: the drive is shared by those four wheels.
    car.drivetrain.set_selector(Selector::Drive);
    apply(
        &mut car,
        &params,
        &physics,
        &Input::from_fractions(1.0, 0.0, 1.0, false),
    );
    for (index, wheel) in car.controller.wheels().iter().enumerate() {
        let wanted = if (2..4).contains(&index) {
            0.0
        } else {
            30000.0 / 4.0
        };
        assert!(
            (wheel.engine_force - wanted).abs() < 0.1,
            "wheel {index}: {}",
            wheel.engine_force
        );
    }
    // Each wheel turns by its axle's share of the steering, and its view says so.
    let turned = car.steering;
    assert!(turned > 0.0);
    let view = car.view(&params, &physics);
    for (index, wheel) in car.controller.wheels().iter().enumerate() {
        let steer = [turned, turned * 0.7, 0.0][index / 2];
        assert_eq!(
            (wheel.steering, view.wheels[index].steer),
            (-steer, steer),
            "wheel {index}"
        );
    }
    assert_eq!(view.wheels.len(), 6);
    // The service brake by the axles' shares, and the handbrake on the last axle alone.
    apply(
        &mut car,
        &params,
        &physics,
        &Input::from_fractions(0.0, 0.5, 0.0, true),
    );
    for (index, wheel) in car.controller.wheels().iter().enumerate() {
        let service = 0.5 * 80000.0 * [0.30, 0.30, 0.40][index / 2] / 2.0;
        let handbrake = if index < 4 { 0.0 } else { 40000.0 / 2.0 };
        let wanted = (service + handbrake + rolling) * DT;
        assert!((wheel.brake / wanted - 1.0).abs() < 1e-4, "wheel {index}");
    }

    // A first shape off the centre line takes the outline with it.
    let mut aside = sedan();
    aside.shape[0].from_m[0] = -0.8;
    aside.shape[0].to_m[0] = 1.0;
    let (center, half) = body_box(&aside);
    assert!((center[0] - 0.1).abs() < 1e-6 && (half[0] - 0.9).abs() < 1e-6);
}

/// The plan reviewer's case: driven at both ends but not on every axle. The forces read each axle, never a summary.
#[test]
fn an_undriven_axle_among_driven_ones_gets_no_drive_and_no_park_lock() {
    let mut params = sedan();
    params.axle[1].driven = true;
    params.axle.push(Axle {
        behind_first_m: 3.9,
        driven: false,
        handbrake: false,
        brake_share: 0.0,
        ..params.axle[1].clone()
    });
    assert_eq!(params.check(), Ok(()));
    assert_eq!(params.drive(), Drive::Mixed);
    let (mut car, physics) = built(&params);
    apply(&mut car, &params, &physics, &Input::default());
    let weight = params.body.mass_kg * GRAVITY;
    for (index, wheel) in car.controller.wheels().iter().enumerate() {
        assert_eq!(wheel.brake > weight * DT, index < 4, "wheel {index} in P");
    }
    car.drivetrain.set_selector(Selector::Drive);
    apply(
        &mut car,
        &params,
        &physics,
        &Input::from_fractions(1.0, 0.0, 0.0, false),
    );
    for (index, wheel) in car.controller.wheels().iter().enumerate() {
        let wanted = if index < 4 { 5000.0 / 4.0 } else { 0.0 };
        assert_eq!(wheel.engine_force, wanted, "wheel {index} in D");
    }
}

/// A restored car whose wheels stand at other angles than its steering gives them is refused, as one no tick could
/// have made: the view a restore sends would not be what the next tick draws.
#[test]
fn a_restored_wheel_stands_at_its_axles_share_of_the_steering() {
    let params = VehicleParams::from_toml(THREE_AXLES).unwrap();
    let (mut car, physics) = built(&params);
    assert_eq!(car.check(&params, &physics), Ok(()));
    let turn = Input::from_fractions(0.0, 0.0, 0.8, false);
    for _ in 0..20 {
        apply(&mut car, &params, &physics, &turn);
    }
    assert_eq!(car.check(&params, &physics), Ok(()));
    // A wheel of the second axle, which takes 0.7 of the steering, given all of it.
    let angle = car.controller.wheels()[2].steering;
    let whole = car.controller.wheels()[0].steering;
    car.controller.wheels_mut()[2].steering = whole;
    let refusal = car.check(&params, &physics).unwrap_err();
    assert!(
        refusal.contains("wheel 3") && refusal.contains(&format!("{whole}")),
        "{refusal}"
    );
    car.controller.wheels_mut()[2].steering = angle;
    assert_eq!(car.check(&params, &physics), Ok(()));
}

/// A unit as T-2151 measured W1 on it (`project/reviews/T-2151/measurements/hitch_spike.rs`, its `rigid`), as a
/// vehicle's file: its axles at `front` and `rear` metres behind its centre of mass, 6,000 kg for each.
fn rigid(front: &[f32], rear: &[f32]) -> VehicleParams {
    let middle = |places: &[f32]| places.iter().sum::<f32>() / places.len() as f32;
    let (front_middle, rear_middle) = (middle(front), middle(rear));
    let axles = front.len() + rear.len();
    // The frame's origin is midway between the groups; the body runs from 4.9 m ahead of the centre of mass to 4.6 m
    // behind it.
    let origin = (front_middle + rear_middle) / 2.0;
    let mut text = format!(
        r#"
name = "W1 on {wheels} wheels"
class = "truck"
[body]
mass_kg = {mass:?}
length_m = 9.5
width_m = 2.55
height_m = 3.6
ground_clearance_m = 0.4
centre_of_mass_height_m = 1.5
front_axle_load_share = {share:?}
[[shape]]
from_m = [-1.275, 0.4, {from:?}]
to_m = [1.275, 3.6, {to:?}]
[tyres]
friction = 0.8
rolling_resistance = 0.006
[drivetrain]
scheme = "automatic_v0"
max_force_n = 50000.0
max_power_kw = 200.0
reverse_max_speed_kmh = 15.0
[drivetrain.starter]
lock = "park_or_neutral"
time_s = 1.0
[brakes]
max_force_n = 100000.0
handbrake_force_n = 0.0
[steering]
max_angle_deg = 42.0
turns_lock_to_lock = 5.0
half_angle_speed_kmh = 40.0
rate_deg_per_s = 60.0
[aero]
drag_area_m2 = 5.0
[controls]
indicator_flashes_per_minute = 90.0
indicator_cancel_arm_deg = 5.0
indicator_cancel_release_deg = 2.0
"#,
        wheels = 2 * axles,
        mass = 6000.0 * axles as f32,
        // The weight's lever about the rear group's middle, over the distance between the groups'.
        share = rear_middle / (rear_middle - front_middle),
        from = -4.9 - origin,
        to = 4.6 - origin,
    );
    let groups = front
        .iter()
        .map(|place| ("front", place))
        .chain(rear.iter().map(|place| ("rear", place)));
    for (index, (group, place)) in groups.enumerate() {
        text += &format!(
            r#"
[[axle]]
group = "{group}"
behind_first_m = {behind:?}
track_m = 2.04
steer = {steer:?}
driven = {driven}
tyres = "single"
liftable = false
radius_m = 0.50
width_m = 0.30
stiffness_n_per_m = 400000.0
damping_compression_ns_per_m = 18000.0
damping_rebound_ns_per_m = 28000.0
travel_m = 0.10
brake_share = {brake:?}
handbrake = false
"#,
            behind = place - front[0],
            steer = if index == 0 { 1.0 } else { 0.0 },
            driven = index + 1 == axles,
            brake = 1.0 / axles as f32,
        );
    }
    VehicleParams::from_toml(&text).unwrap_or_else(|e| panic!("{e}\n{text}"))
}

/// SPEC-sim-vehicles, W1, taken at the ground: a unit on six, eight or ten wheels pushed sideways to 0.5 and to
/// 0.1 m/s moves at most 2 % of the push the other way, and is below 1 % of it within a tenth of a second.
#[test]
fn units_on_six_eight_and_ten_wheels_settle_when_pushed_sideways() {
    let layouts: [(&[f32], &[f32]); 3] = [
        (&[-3.2], &[1.4, 2.75]),
        (&[-3.6, -1.9], &[1.6, 2.95]),
        (&[-3.6, -1.9], &[1.0, 2.3, 3.6]),
    ];
    for (front, rear) in layouts {
        let params = rigid(front, rear);
        let wheels = 2 * (front.len() + rear.len());
        let rear_middle = rear.iter().sum::<f32>() / rear.len() as f32;
        for push in [0.5, 0.1] {
            let (mut car, mut physics) = built(&params);
            let tick = |car: &mut Vehicle, physics: &mut PhysicsWorld, input: Input| {
                car.apply_input(&input, &params, physics, &mut Vec::new());
                car.update(&params, physics);
                physics.step();
            };
            // In N, which turns no wheel and locks none, standing for two seconds.
            let neutral = Input {
                presses: Presses::NEUTRAL,
                ..Input::from_fractions(0.0, 1.0, 0.0, false)
            };
            tick(&mut car, &mut physics, neutral);
            assert_eq!(car.drivetrain.selector(), Selector::Neutral);
            for _ in 0..120 {
                tick(&mut car, &mut physics, Input::default());
            }
            let view = car.view(&params, &physics);
            assert_eq!(view.wheels.len(), wheels);
            assert!(
                view.wheels.iter().all(|wheel| wheel.in_contact),
                "{wheels} wheels: one hangs"
            );
            let body = &physics.bodies[car.chassis];
            let up = *body.rotation() * Vector::Y;
            assert!(
                up.x.abs() < 0.002 && up.z.abs() < 0.002,
                "{wheels} wheels: it stands tilted, {up}"
            );
            for wheel in car.controller.wheels() {
                assert_eq!(wheel.side_friction_stiffness, 4.0 / wheels as f32);
            }

            physics.bodies[car.chassis].set_linvel(Vector::new(push, 0.0, 0.0), true);
            let samples: Vec<f32> = (0..60)
                .map(|_| {
                    tick(&mut car, &mut physics, Input::default());
                    // At the ground, under the rear group's middle, as a share of the push.
                    let body = &physics.bodies[car.chassis];
                    let at = *body.position() * Vector::new(0.0, -1.5, rear_middle);
                    let right = *body.rotation() * Vector::X;
                    body.velocity_at_point(at).dot(right) / push
                })
                .collect();
            let back = samples.iter().fold(0.0f32, |most, v| most.max(-v));
            let settled = samples
                .iter()
                .rposition(|v| v.abs() >= 0.01)
                .map_or(0, |i| i + 1);
            println!(
                "W1, {wheels} wheels pushed to {push} m/s: back {back:.4}, settled after {settled} ticks"
            );
            assert!(
                back <= 0.02,
                "{wheels} wheels at {push} m/s: {back} the other way; {samples:?}"
            );
            // A tenth of a second is six ticks: every sample from the sixth on is below 1 %.
            assert!(
                samples[5..].iter().all(|v| v.abs() < 0.01),
                "{wheels} wheels at {push} m/s: not settled within a tenth of a second; {samples:?}"
            );
        }
    }
}
