//! The car, version 0: a Rapier rigid body carried by Rapier's ray-cast vehicle controller (suspension, tyre
//! side friction, brake clamping; a port of Bullet's raycast vehicle), driven by the force of its drivetrain
//! (`crate::drivetrain`) and by this module's brakes, steering and resistances. Parameters arrive in physical units
//! and are converted here to the controller's units.
//!
//! The car's frame has its origin at the centre of mass, +x to the right, +y up and -z forward (Godot's
//! convention). Wheels are always ordered axle by axle from the front, left then right.

#[cfg(test)]
mod force_tests;
mod params;
#[cfg(test)]
mod params_tests;
#[cfg(test)]
mod wheel_tests;

pub use crate::drivetrain::Selector;
pub use params::{Cab, ControlParams, Drive, Mirror, TrailerParams, VehicleClass, VehicleParams};

use params::{Axle, MAX_AXLES};
use rapier3d::control::{DynamicRayCastVehicleController, WheelTuning};
use rapier3d::prelude::*;
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};

#[cfg(test)]
use crate::Presses;
use crate::drivetrain::{Drivetrain, DrivetrainEvent, DrivetrainView, Push};
use crate::{DT, Event, Input, StartPose, fmath};

const GRAVITY: f32 = 9.81;
/// Air at 20 °C at sea level, kg per cubic metre.
const AIR_DENSITY: f32 = 1.2;
/// Suspension length (hard point to wheel centre) left at full bump, in metres.
const BUMP_STOP_LENGTH: f32 = 0.05;
const KMH: f32 = 1.0 / 3.6;
const DEGREE: f32 = PI / 180.0;
const MAX_WHEELS: usize = 2 * MAX_AXLES;

/// What the game draws and what tests measure.
#[derive(Clone, Debug, PartialEq)]
pub struct VehicleView {
    /// Centre of mass in the world, metres.
    pub position: [f32; 3],
    /// Orientation as a quaternion (x, y, z, w).
    pub rotation: [f32; 4],
    /// Velocity of the centre of mass, m/s.
    pub velocity: [f32; 3],
    /// Speed along the car's forward axis, m/s; negative when rolling backwards.
    pub forward_speed: f32,
    /// The selector; of a vehicle with a lever, its gear's direction in the selector's words, never P.
    pub selector: Selector,
    pub drivetrain: DrivetrainView,
    /// The brake pedal was pressed during the last tick.
    pub brake_lamps: bool,
    /// The handbrake was applied during the last tick.
    pub handbrake: bool,
    /// Road-wheel angle of an axle that takes all of the steering, radians, positive to the right.
    pub steering: f32,
    /// Axle by axle from the front, left then right.
    pub wheels: Vec<WheelView>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WheelView {
    /// Wheel centre in the car's frame, metres.
    pub center: [f32; 3],
    /// Road-wheel angle, radians, positive to the right.
    pub steer: f32,
    /// Rotation about the axle in [0, 2π), growing while the wheel rolls forward.
    pub spin: f32,
    pub in_contact: bool,
}

#[derive(Serialize, Deserialize)]
pub struct Vehicle {
    chassis: RigidBodyHandle,
    controller: DynamicRayCastVehicleController,
    drivetrain: Drivetrain,
    /// Road-wheel angle of an axle that takes all of the steering, radians, positive to the right.
    steering: f32,
    brake_lamps: bool,
    handbrake: bool,
}

impl Vehicle {
    /// Adds the car's body to the physics world, standing at its static ride height at `start`.
    pub fn new(params: &VehicleParams, start: &StartPose, physics: &mut PhysicsWorld) -> Vehicle {
        let mass = params.body.mass_kg;
        let rigid_body = RigidBodyBuilder::dynamic()
            .pose(start_pose(params, start))
            .additional_mass_properties(MassProperties::new(Vector::ZERO, mass, inertia(params)))
            // The player's car never sleeps: a sleeping body would ignore the controller's impulses.
            .can_sleep(false);
        let mut colliders = params.colliders().into_iter().map(|(center, half)| {
            ColliderBuilder::cuboid(half[0], half[1], half[2])
                .translation(Vector::from_array(center))
                .density(0.0)
                .friction(0.5)
        });
        let first = colliders.next().expect("a checked vehicle has a shape");
        let (chassis, _) = physics.insert(rigid_body, first);
        for collider in colliders {
            physics.insert_collider(collider, Some(chassis));
        }

        let mut controller = DynamicRayCastVehicleController::new(chassis);
        for (axle, left) in axle_ends(params) {
            let suspension = wheel_suspension(params, axle, left);
            controller.add_wheel(
                suspension.hard_point,
                -Vector::Y,
                // The axle points right, so the controller's rolling direction (normal × axle) is -z, forward.
                Vector::X,
                suspension.rest_length,
                axle.radius_m,
                &suspension.tuning,
            );
        }
        Vehicle {
            chassis,
            controller,
            drivetrain: start_drivetrain(params),
            steering: 0.0,
            brake_lamps: false,
            handbrake: false,
        }
    }

    /// Refuses a car the simulation could not run (from an edited or damaged snapshot): its body missing, not
    /// dynamic or with an undefined pose or velocity; its wheels attached to another body, not two on each axle, or
    /// tuned otherwise than `params` give; a steering angle undefined or past the lock, or a wheel turned otherwise
    /// than its axle's share of it; or a drivetrain that refuses its state. Each of these would stop or derail the
    /// next tick, or show what no tick made.
    pub fn check(&self, params: &VehicleParams, physics: &PhysicsWorld) -> Result<(), String> {
        let Some(body) = physics
            .bodies
            .get(self.chassis)
            .filter(|body| body.is_dynamic())
        else {
            return Err("the car's body is missing from the physics world".to_string());
        };
        let pose = body.position();
        let finite = pose.translation.is_finite()
            && pose.rotation.is_finite()
            && body.linvel().is_finite()
            && body.angvel().is_finite();
        if !finite {
            return Err("the car's position or velocity is undefined".to_string());
        }
        if self.controller.chassis != self.chassis {
            return Err("the car's wheels are attached to another body".to_string());
        }
        let wheels = self.controller.wheels();
        let expected = 2 * params.axle.len();
        if wheels.len() != expected {
            return Err(format!(
                "the car has {} wheels, not {expected}",
                wheels.len()
            ));
        }
        let mut ends = wheels.iter().zip(axle_ends(params));
        let as_built = ends.all(|(wheel, (axle, left))| {
            let built = wheel_suspension(params, axle, left);
            let tuning = &built.tuning;
            wheel.chassis_connection_point_cs == built.hard_point
                && wheel.direction_cs == -Vector::Y
                && wheel.axle_cs == Vector::X
                && wheel.suspension_rest_length == built.rest_length
                && wheel.radius == axle.radius_m
                && wheel.suspension_stiffness == tuning.suspension_stiffness
                && wheel.damping_compression == tuning.suspension_compression
                && wheel.damping_relaxation == tuning.suspension_damping
                && wheel.max_suspension_travel == tuning.max_suspension_travel
                && wheel.side_friction_stiffness == tuning.side_friction_stiffness
                && wheel.friction_slip == tuning.friction_slip
                && wheel.max_suspension_force == tuning.max_suspension_force
        });
        if !as_built {
            return Err("the car's wheels do not match its parameters".to_string());
        }
        // A thousandth of a radian allows for the rounding of `steering += target - steering` at full lock.
        let lock = params.steering.max_angle_deg * DEGREE + 1e-3;
        if !self.steering.is_finite() || self.steering.abs() > lock {
            return Err(format!(
                "steering angle {} rad is undefined or past the lock",
                self.steering
            ));
        }
        for (index, (wheel, (axle, _))) in wheels.iter().zip(axle_ends(params)).enumerate() {
            let turned = wheel_angle(self.steering, axle);
            // True of an undefined angle too.
            if wheel.steering != turned {
                return Err(format!(
                    "wheel {}: steering angle {} rad, not the {turned} rad its axle's share of the steering gives",
                    index + 1,
                    wheel.steering
                ));
            }
        }
        self.drivetrain.check(&params.drivetrain)
    }

    /// Once the car and the attempt's clock have both been checked.
    pub fn check_steps(
        &self,
        params: &VehicleParams,
        physics: &PhysicsWorld,
        steps: u64,
    ) -> Result<(), String> {
        if steps == 0 && forward_speed(&physics.bodies[self.chassis]) != 0.0 {
            return Err("the car has nonzero forward speed at zero steps".to_string());
        }
        self.drivetrain.check_steps(
            &params.drivetrain,
            params.engine_at_start.unwrap_or_default(),
            steps,
        )
    }

    /// Road-wheel angle of an axle that takes all of the steering, radians, positive to the right.
    pub fn steering(&self) -> f32 {
        self.steering
    }

    /// The chassis' handle in the physics world: the traffic reads its speed and its contacts through it (tests
    /// damage a state through it).
    pub fn chassis(&self) -> RigidBodyHandle {
        self.chassis
    }

    /// Takes the wheels off (tests damage a state with it).
    #[cfg(test)]
    pub fn remove_wheels(&mut self) {
        self.controller = DynamicRayCastVehicleController::new(self.chassis);
    }

    /// The drivetrain (tests damage a state with it).
    #[cfg(test)]
    pub fn drivetrain_mut(&mut self) -> &mut Drivetrain {
        &mut self.drivetrain
    }

    /// Puts the car back at the start, at rest, in P or neutral, its engine as at the start, with the wheels straight.
    pub fn reset(&mut self, params: &VehicleParams, start: &StartPose, physics: &mut PhysicsWorld) {
        let body = &mut physics.bodies[self.chassis];
        body.set_position(start_pose(params, start), true);
        body.set_linvel(Vector::ZERO, true);
        body.set_angvel(Vector::ZERO, true);
        self.drivetrain = start_drivetrain(params);
        self.steering = 0.0;
        self.brake_lamps = false;
        self.handbrake = false;
    }

    /// Turns the driver's input into wheel forces, brake limits and steering for this tick.
    pub fn apply_input(
        &mut self,
        input: &Input,
        params: &VehicleParams,
        physics: &PhysicsWorld,
        events: &mut Vec<Event>,
    ) {
        let speed = forward_speed(&physics.bodies[self.chassis]);
        let mut moves = Vec::new();
        let push = self.drivetrain.step(
            &params.drivetrain,
            params.driven_radius_m(),
            input,
            speed,
            &mut moves,
        );
        events.extend(moves.into_iter().map(|event| match event {
            DrivetrainEvent::Moved(to) => Event::SelectorMoved(to),
            DrivetrainEvent::Refused(to) => Event::SelectorRefused(to),
            DrivetrainEvent::EngineStarted => Event::EngineStarted,
            DrivetrainEvent::StarterRefused(reason) => Event::StarterRefused(reason),
        }));
        self.brake_lamps = input.brake > 0;
        self.handbrake = input.handbrake;
        self.drive_wheels(input, params, physics, speed, &push);
    }

    /// Gives each wheel its engine force, its brake and its angle for this tick, in which the car rolls forward at
    /// `speed` (m/s) and its drivetrain gives `push`.
    fn drive_wheels(
        &mut self,
        input: &Input,
        params: &VehicleParams,
        physics: &PhysicsWorld,
        speed: f32,
        push: &Push,
    ) {
        let brakes = &params.brakes;
        let service = input.brake_fraction() * brakes.max_force_n;
        // What each axle with the handbrake takes of it.
        let handbrake = if input.handbrake {
            let axles = params.axle.iter().filter(|axle| axle.handbrake).count();
            brakes.handbrake_force_n / axles as f32
        } else {
            0.0
        };
        let wheel_count = (2 * params.axle.len()) as f32;
        let rolling = params.tyres.rolling_resistance * params.body.mass_kg * GRAVITY / wheel_count;
        // P locks the transmission: a driven wheel may take up to the whole car's weight as braking impulse.
        let park_lock = if push.park_lock {
            params.body.mass_kg * GRAVITY
        } else {
            0.0
        };

        // Steering: the wheels turn at a limited rate toward a target whose largest angle shrinks with speed, so
        // that the largest angle asks for roughly the same sideways grip at every speed.
        let steering = &params.steering;
        let relative_speed = speed / (steering.half_angle_speed_kmh * KMH);
        let limit = steering.max_angle_deg * DEGREE / (1.0 + relative_speed * relative_speed);
        let target = input.steer_fraction() * limit;
        let max_turn = steering.rate_deg_per_s * DEGREE * DT;
        self.steering += (target - self.steering).clamp(-max_turn, max_turn);

        // An automatic_v0 drives all its driven wheels; an engine's force goes to those on the ground.
        let mut driven = [false; MAX_WHEELS];
        for (driven, (axle, _)) in driven.iter_mut().zip(axle_ends(params)) {
            *driven = axle.driven;
        }
        let grounded = if params.drivetrain.has_engine() {
            self.on_the_ground_now(params, physics)
        } else {
            driven
        };
        let shares = shares(push, driven, grounded);
        let wheels = self.controller.wheels_mut().iter_mut().zip(shares);
        for ((wheel, (drive, holding)), (axle, _)) in wheels.zip(axle_ends(params)) {
            let axle_brake = if axle.handbrake {
                (service * axle.brake_share + handbrake) / 2.0
            } else {
                service * axle.brake_share / 2.0
            };
            let lock = if axle.driven { park_lock } else { 0.0 };
            let direction = push.direction;
            (wheel.engine_force, wheel.brake) =
                wheel_force(drive, holding, axle_brake, rolling, lock, direction, speed);
            wheel.steering = wheel_angle(self.steering, axle);
        }
    }

    /// Which of the driven wheels are on the ground in this tick. The controller's flags tell of the last tick until
    /// `update` casts its rays, after the forces are given: these are the same rays, a moment sooner.
    fn on_the_ground_now(
        &self,
        params: &VehicleParams,
        physics: &PhysicsWorld,
    ) -> [bool; MAX_WHEELS] {
        let queries = physics.broad_phase.as_query_pipeline(
            physics.narrow_phase.query_dispatcher(),
            &physics.bodies,
            &physics.colliders,
            QueryFilter::new().exclude_rigid_body(self.chassis),
        );
        let pose = physics.bodies[self.chassis].position();
        let mut grounded = [false; MAX_WHEELS];
        let wheels = self.controller.wheels().iter().zip(axle_ends(params));
        for (grounded, (wheel, (axle, _))) in grounded.iter_mut().zip(wheels) {
            let from = *pose * wheel.chassis_connection_point_cs;
            let down = (pose.rotation * wheel.direction_cs)
                * (wheel.suspension_rest_length + wheel.radius);
            *grounded = axle.driven
                && queries
                    .cast_ray_and_get_normal(&Ray::new(from, down), 1.0, true)
                    .is_some();
        }
        grounded
    }

    /// Runs the controller (ray casts, suspension, tyre impulses) and the air drag; call before the physics step.
    pub fn update(&mut self, params: &VehicleParams, physics: &mut PhysicsWorld) {
        let queries = physics.broad_phase.as_query_pipeline_mut(
            physics.narrow_phase.query_dispatcher(),
            &mut physics.bodies,
            &mut physics.colliders,
            QueryFilter::new().exclude_rigid_body(self.chassis),
        );
        self.controller.update_vehicle(DT, queries);
        for wheel in self.controller.wheels_mut() {
            // Keeps the spin angle small so it stays precise; it is only drawn.
            wheel.rotation = wheel.rotation.rem_euclid(TAU);
        }
        let body = &mut physics.bodies[self.chassis];
        let velocity = body.linvel();
        let drag = velocity * (-0.5 * AIR_DENSITY * params.aero.drag_area_m2 * velocity.length());
        body.apply_impulse(drag * DT, true);
    }

    /// The body's outline on the ground: its four corners (x, z), in order around it.
    pub fn outline(&self, params: &VehicleParams, physics: &PhysicsWorld) -> [[f32; 2]; 4] {
        let pose = physics.bodies[self.chassis].position();
        let (center, half) = body_box(params);
        let center = Vector::from_array(center);
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(sx, sz)| {
            let corner = *pose * (center + Vector::new(sx * half[0], 0.0, sz * half[2]));
            [corner.x, corner.z]
        })
    }

    pub fn view(&self, params: &VehicleParams, physics: &PhysicsWorld) -> VehicleView {
        let body = &physics.bodies[self.chassis];
        let wheels = self.controller.wheels().iter().zip(axle_ends(params));
        let wheels = wheels.map(|(wheel, (axle, _))| {
            let info = wheel.raycast_info();
            let center =
                wheel.chassis_connection_point_cs + wheel.direction_cs * info.suspension_length;
            WheelView {
                center: center.to_array(),
                steer: if axle.steer == 0.0 {
                    0.0
                } else {
                    self.steering * axle.steer
                },
                spin: wheel.rotation,
                in_contact: info.is_in_contact,
            }
        });
        VehicleView {
            position: body.translation().to_array(),
            rotation: body.rotation().to_array(),
            velocity: body.linvel().to_array(),
            forward_speed: forward_speed(body),
            selector: self.drivetrain.selector(),
            drivetrain: self.drivetrain.view(),
            brake_lamps: self.brake_lamps,
            handbrake: self.handbrake,
            steering: self.steering,
            wheels: wheels.collect(),
        }
    }
}

/// The body as one box: its centre in the car's frame and its half sizes, in metres.
pub fn body_box(params: &VehicleParams) -> ([f32; 3], [f32; 3]) {
    params.body_box()
}

/// Inertia of a uniform box the size of the body: a documented simplification for version 0.
fn inertia(params: &VehicleParams) -> Vector {
    let mass = params.body.mass_kg;
    let full = Vector::from_array(body_box(params).1) * 2.0;
    Vector::new(
        mass / 12.0 * (full.y * full.y + full.z * full.z),
        mass / 12.0 * (full.x * full.x + full.z * full.z),
        mass / 12.0 * (full.x * full.x + full.y * full.y),
    )
}

/// The wheels, in their order: each one's axle, and whether it is the left one.
fn axle_ends(params: &VehicleParams) -> impl Iterator<Item = (&Axle, bool)> {
    params
        .axle
        .iter()
        .flat_map(|axle| [(axle, true), (axle, false)])
}

/// The drivetrain of a car at its start, its engine as the drive's configuration says.
fn start_drivetrain(params: &VehicleParams) -> Drivetrain {
    Drivetrain::new(
        &params.drivetrain,
        params.engine_at_start.unwrap_or_default(),
    )
}

/// Each wheel's share of the drivetrain's force: what drives it, along the car, and what holds it back. The driven
/// wheels on the ground share it equally; when none is, all the driven ones do.
fn shares(
    push: &Push,
    driven: [bool; MAX_WHEELS],
    grounded: [bool; MAX_WHEELS],
) -> [(f32, f32); MAX_WHEELS] {
    let mut takes: [bool; MAX_WHEELS] = std::array::from_fn(|i| driven[i] && grounded[i]);
    if !takes.contains(&true) {
        takes = driven;
    }
    let count = takes.iter().filter(|takes| **takes).count() as f32;
    takes.map(|takes| {
        if takes {
            (
                push.direction * push.drive_n / count,
                push.holding_n / count,
            )
        } else {
            (0.0, 0.0)
        }
    })
}

/// A wheel's engine force and its brake, by the table of SPEC-sim-vehicles (*Forces at the wheels*): `f` the drive at
/// the wheel, along the car; `h` the force with which the engine holds it back; `s` its service brake and handbrake;
/// `r` rolling resistance; `l` the lock of P; `d` the gear's direction; `v` the car's forward speed.
///
/// The controller's brake is the largest impulse a tick may stop the wheel with, and it ignores the brake of a wheel
/// with an engine force: so a wheel that is driven and braked is given the difference of the two. Rolling resistance
/// is a small permanent brake, which also holds the car still at rest.
fn wheel_force(f: f32, h: f32, s: f32, r: f32, l: f32, d: f32, v: f32) -> (f32, f32) {
    if f == 0.0 {
        return (f, (s + r + l + h) * DT);
    }
    if s == 0.0 {
        return (f, (s + r + l) * DT);
    }
    let against = v * d < 0.0;
    if f.abs() > s {
        let net = if against { f + d * s } else { f - d * s };
        (net, (r + l) * DT)
    } else {
        let net = if against { s + f.abs() } else { s - f.abs() };
        (0.0, (net + r + l) * DT)
    }
}

/// The angle the controller gives a wheel of `axle`; the controller steers to the left for positive angles.
fn wheel_angle(steering: f32, axle: &Axle) -> f32 {
    if axle.steer == 0.0 {
        0.0
    } else {
        -(steering * axle.steer)
    }
}

struct WheelSuspension {
    hard_point: Vector,
    rest_length: f32,
    tuning: WheelTuning,
}

/// One wheel's mounting and spring, converted to the controller's units (stiffness and damping per kilogram of
/// the car). The spring's free length is chosen so the static load compresses it to `travel_m` +
/// `BUMP_STOP_LENGTH`: the body then rests level, with the wheel centre one radius above the ground.
fn wheel_suspension(params: &VehicleParams, axle: &Axle, left: bool) -> WheelSuspension {
    let body = &params.body;
    let static_load = body.mass_kg * GRAVITY * params.axle_load_share(axle) / 2.0;
    let sag = static_load / axle.stiffness_n_per_m;
    let static_length = axle.travel_m + BUMP_STOP_LENGTH;
    let half_track = axle.track_m / 2.0;
    let hard_point = Vector::new(
        if left { -half_track } else { half_track },
        -body.centre_of_mass_height_m + axle.radius_m + static_length,
        params.axle_place(axle),
    );
    let wheel_count = (2 * params.axle.len()) as f32;
    let tuning = WheelTuning {
        suspension_stiffness: axle.stiffness_n_per_m / body.mass_kg,
        suspension_compression: axle.damping_compression_ns_per_m / body.mass_kg,
        suspension_damping: axle.damping_rebound_ns_per_m / body.mass_kg,
        // Allows the spring to compress from its free length down to the bump stop.
        max_suspension_travel: sag + axle.travel_m,
        // The controller works out each wheel's sideways push as if the others gave none, so more than four
        // would push a sliding car back the other way; all of them together push as four do.
        side_friction_stiffness: (4.0 / wheel_count).min(1.0),
        friction_slip: axle.friction.unwrap_or(params.tyres.friction),
        // A wheel may carry the weight of the whole car before the controller caps its force.
        max_suspension_force: body.mass_kg * GRAVITY,
    };
    WheelSuspension {
        hard_point,
        rest_length: static_length + sag,
        tuning,
    }
}

/// The start pose: centre of mass at its static height above the start point; heading 0 faces -z, positive
/// headings turn to the right.
fn start_pose(params: &VehicleParams, start: &StartPose) -> Pose {
    let (sin, cos) = fmath::sin_cos(-start.heading_deg * DEGREE / 2.0);
    Pose::from_parts(
        Vector::new(start.x_m, params.body.centre_of_mass_height_m, start.z_m),
        Rotation::from_xyzw(0.0, sin, 0.0, cos),
    )
}

fn forward_speed(body: &RigidBody) -> f32 {
    body.linvel().dot(*body.rotation() * Vector::NEG_Z)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sedan() -> VehicleParams {
        VehicleParams::from_toml(include_str!("../../../../data/vehicles/sedan.toml")).unwrap()
    }

    #[test]
    fn the_view_shows_the_handbrake_of_the_last_tick_and_a_reset_releases_it() {
        let params = sedan();
        let mut physics = crate::world::new_physics();
        let mut car = Vehicle::new(&params, &StartPose::default(), &mut physics);
        assert!(!car.view(&params, &physics).handbrake);
        car.apply_input(
            &Input::from_fractions(0.0, 0.0, 0.0, true),
            &params,
            &physics,
            &mut Vec::new(),
        );
        assert!(car.view(&params, &physics).handbrake);
        car.apply_input(
            &Input::from_fractions(0.0, 0.0, 0.0, false),
            &params,
            &physics,
            &mut Vec::new(),
        );
        assert!(!car.view(&params, &physics).handbrake);
        car.apply_input(
            &Input::from_fractions(0.0, 0.0, 0.0, true),
            &params,
            &physics,
            &mut Vec::new(),
        );
        car.reset(&params, &StartPose::default(), &mut physics);
        assert!(!car.view(&params, &physics).handbrake);
    }

    #[test]
    fn a_car_the_next_tick_could_not_use_is_refused_and_full_lock_is_not() {
        let params = sedan();
        let new_car = || {
            let mut physics = crate::world::new_physics();
            let car = Vehicle::new(&params, &StartPose::default(), &mut physics);
            (car, physics)
        };
        // Full lock reached by steering, rounding included, is a valid state.
        let (mut car, physics) = new_car();
        let full_right = Input::from_fractions(0.0, 0.0, 1.0, false);
        for _ in 0..60 {
            car.apply_input(&full_right, &params, &physics, &mut Vec::new());
        }
        assert_eq!(car.check(&params, &physics), Ok(()));

        type Damage = (&'static str, fn(&mut Vehicle));
        let damages: [Damage; 6] = [
            ("an undefined steering angle", |car| car.steering = f32::NAN),
            ("a steering angle far past the lock", |car| {
                car.steering = 1.0
            }),
            ("a spring of undefined stiffness", |car| {
                car.controller.wheels_mut()[2].suspension_stiffness = f32::NAN;
            }),
            ("a front wheel turned and the steering straight", |car| {
                car.controller.wheels_mut()[1].steering = 0.3;
            }),
            ("a rear wheel turned", |car| {
                car.controller.wheels_mut()[2].steering = 0.1;
            }),
            ("a wheel of undefined angle", |car| {
                car.controller.wheels_mut()[3].steering = f32::NAN;
            }),
        ];
        for (what, damage) in damages {
            let (mut car, physics) = new_car();
            damage(&mut car);
            assert!(
                car.check(&params, &physics).is_err(),
                "accepted a car with {what}"
            );
        }
    }
}
