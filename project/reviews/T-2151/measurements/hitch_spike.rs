//! The hitch measurement of T-2151: does a trailer on one of the physics library's impulse joints hold at the
//! simulation's settings (one solver iteration per tick, 60 ticks a second)? The questions, the manoeuvres and the
//! pass marks are in README.md beside this file. This file is added to a COPY of sim-core as
//! `src/vehicle/hitch_spike.rs` and run as a test that prints its numbers; it is never part of the game.
//!
//! The bodies are built the way `vehicle/mod.rs` builds the car (the same controller, the same conversion of springs
//! to its units, the same order of work in a tick), for any number of axles and with the hitch's load counted in the
//! static ride height. It measures with a wall clock and std's sine: it is a measurement, not simulation code.

use std::time::Instant;

use rapier3d::control::{DynamicRayCastVehicleController, WheelTuning};
use rapier3d::prelude::*;

use super::VehicleParams;
use crate::{DT, world};

const G: f32 = 9.81;
const BUMP_STOP: f32 = 0.05;
const KMH: f32 = 1.0 / 3.6;
const DEG: f32 = std::f32::consts::PI / 180.0;
const AIR: f32 = 1.2;
/// How fast the road wheels turn, degrees a second.
const STEER_RATE: f32 = 60.0;

#[derive(Clone)]
struct Axle {
    /// Metres behind the centre of mass (negative: ahead of it).
    z: f32,
    half_track: f32,
    radius: f32,
    /// Per wheel: spring in N/m, dampers in N s/m, bump travel above the standing position in m.
    stiffness: f32,
    damp_in: f32,
    damp_out: f32,
    travel: f32,
    steered: bool,
    driven: bool,
    /// The axle's largest braking force in N; none: 0.6 of the load it carries standing.
    brake_n: Option<f32>,
}

/// A box of the body that collides: from `z0` to `z1` behind the centre of mass, from `y0` to `y1` above the ground.
#[derive(Clone, Copy)]
struct Shape {
    z0: f32,
    z1: f32,
    y0: f32,
    y1: f32,
}

#[derive(Clone)]
struct Unit {
    name: &'static str,
    mass: f32,
    width: f32,
    /// The whole body as one box, for its inertia: its ends behind the centre of mass, its floor and roof above the
    /// ground.
    whole: Shape,
    shapes: Vec<Shape>,
    com_height: f32,
    axles: Vec<Axle>,
    /// The hitch point: metres behind the centre of mass, and above the ground.
    hitch_z: f32,
    hitch_height: f32,
    friction: f32,
    rolling: f32,
    drag_area: f32,
    /// Largest tractive force at the wheels, N, and power at the wheels, W.
    max_force: f32,
    max_power: f32,
    lock_deg: f32,
}

impl Unit {
    fn steered(&self) -> bool {
        self.axles.iter().any(|axle| axle.steered)
    }

    /// The wheelbase plain geometry uses: from the middle of the steered axles to the middle of the others.
    fn wheelbase(&self) -> f32 {
        self.rear_middle() - mean(self.axles.iter().filter(|a| a.steered).map(|a| a.z))
    }

    fn rear_middle(&self) -> f32 {
        mean(self.axles.iter().filter(|a| !a.steered).map(|a| a.z))
    }
}

fn mean(values: impl Iterator<Item = f32>) -> f32 {
    let all: Vec<f32> = values.collect();
    all.iter().sum::<f32>() / all.len() as f32
}

/// The load each axle carries when the unit stands level, in N, and the load at its hitch (positive presses the unit
/// down). A unit with steered axles carries the given hitch load on two groups, its steered axles and the others,
/// each group's axles sharing alike. A unit without steered axles is a trailer: its axles share alike and the hitch
/// carries the rest, so its hitch load follows from where its axles are (and is negative).
fn statics(unit: &Unit, pressed: f32) -> (Vec<f32>, f32) {
    let weight = unit.mass * G;
    let front: Vec<f32> = unit.axles.iter().filter(|a| a.steered).map(|a| a.z).collect();
    let rear: Vec<f32> = unit.axles.iter().filter(|a| !a.steered).map(|a| a.z).collect();
    let (nr, zr) = (rear.len() as f32, rear.iter().sum::<f32>());
    if front.is_empty() {
        let per_axle = weight / (nr - zr / unit.hitch_z);
        return (vec![per_axle; rear.len()], nr * per_axle - weight);
    }
    let (nf, zf) = (front.len() as f32, front.iter().sum::<f32>());
    // nf Nf + nr Nr = weight + pressed, and about the centre of mass Nf zf + Nr zr = pressed hitch_z.
    let rear_load = (pressed * unit.hitch_z - (weight + pressed) * zf / nf) / (zr - nr * zf / nf);
    let front_load = (weight + pressed - nr * rear_load) / nf;
    let loads = unit
        .axles
        .iter()
        .map(|axle| if axle.steered { front_load } else { rear_load })
        .collect();
    (loads, pressed)
}

struct Built {
    body: RigidBodyHandle,
    controller: DynamicRayCastVehicleController,
    /// Standing load per axle, N.
    loads: Vec<f32>,
    /// The hitch point in the body's frame.
    anchor: Vector,
}

#[derive(Clone, Copy, PartialEq)]
enum Hitch {
    /// Turns, nods and rolls.
    Ball,
    /// Turns and nods; the roll about the towing vehicle's long axis is locked.
    FifthWheel,
}

#[derive(Clone, Copy, Default)]
struct Drive {
    throttle: f32,
    brake: f32,
    /// The road-wheel angle asked for, degrees, positive to the right.
    steer_deg: f32,
    reverse: bool,
}

#[derive(Clone, Copy, Default)]
struct Sample {
    /// Distance between the two hitch points, m.
    gap: f32,
    x: [f32; 2],
    y: [f32; 2],
    z: [f32; 2],
    heading: [f32; 2],
    pitch: [f32; 2],
    roll: [f32; 2],
    speed: [f32; 2],
    turning: [f32; 2],
    /// The towing vehicle's speed along its heading, at its centre and at the middle of its rear axles.
    forward: f32,
    rear_forward: f32,
    /// Towing vehicle's heading less the trailer's, radians.
    hitch_angle: f32,
    /// Road-wheel angle, radians.
    steer: f32,
    finite: bool,
}

struct Rig {
    physics: PhysicsWorld,
    ground: ColliderHandle,
    units: Vec<Unit>,
    built: Vec<Built>,
    joint: Option<ImpulseJointHandle>,
    hitch: Hitch,
    steer: f32,
    /// Ticks in which a wheel's ray met something other than the ground, and in which a spring was capped.
    not_ground: u32,
    capped: u32,
    /// The fallbacks tried after the first run (README.md, "the next things tried"); both off as first run.
    /// HITCH_PRELOAD: the hitch's standing load in N, which this file applies to both bodies as an impulse before
    /// the wheels act, so that each unit's wheels meet a body in balance (0: off).
    preload: f32,
    /// HITCH_CARRIED: the hitch's whole force of the tick before, applied the same way (none: off). The impulse
    /// on the trailer, in N s; what the joint added in the step is read from the trailer's change of momentum.
    carried: Option<Vector>,
    /// HITCH_DAMPERS: the dampers are worked out by this file from the bodies' velocities as the last step left them,
    /// and the library's own are set to nothing. An impulse given to a body before its wheels act is otherwise read
    /// by the library's dampers as a movement of the body (the third run showed it: the tractor rode 14 mm high).
    own_dampers: bool,
    /// HITCH_CARRIED=vertical: of the hitch's force of the tick before only the part straight up and down is given
    /// first; what the hitch does along and across the road reaches the wheels through the step, as before.
    carried_vertical: bool,
    /// HITCH_CARRIED=joint (added after the review's round 1, README.md): as `carried_vertical`, but the force given
    /// first is brought up to date by the joint's own impulse of each step along its up-and-down row, not by the
    /// trailer's change of momentum.
    carried_joint: bool,
    /// Added after the review's round 1, for H10: while `record` is set, after each step while coupled, the trailer's
    /// change of momentum less gravity (its up-and-down part), the joint's own impulse on the trailer along its
    /// up-and-down row (its upward part), and along the road, each in N s.
    record: bool,
    last: [f32; 3],
}

impl Rig {
    /// The units standing at their static ride height, the towing vehicle's centre of mass above (0, start_z),
    /// heading -z; `share` is each wheel's sideways stiffness: none for the library's 1, or 4 over the unit's wheels.
    fn new(units: Vec<Unit>, hitch: Hitch, normalise: bool, start_z: f32) -> Rig {
        let mut physics = world::new_physics();
        let ground = physics
            .colliders
            .iter()
            .find(|(_, collider)| collider.parent().is_none())
            .map(|(handle, _)| handle)
            .expect("the world has its ground");
        // The trailer's statics first: what its hitch carries presses the towing vehicle down.
        let trailer = units.get(1).map(|unit| statics(unit, 0.0));
        let pressed = trailer.as_ref().map_or(0.0, |(_, hitch)| -hitch);
        let towing = statics(&units[0], pressed);
        let mut all = vec![towing];
        all.extend(trailer);
        let mut built = Vec::new();
        for (index, unit) in units.iter().enumerate() {
            let (loads, hitch_load) = &all[index];
            let anchor = Vector::new(0.0, unit.hitch_height - unit.com_height, unit.hitch_z);
            let z = if index == 0 {
                start_z
            } else {
                start_z + units[0].hitch_z - unit.hitch_z
            };
            let pose = Pose::from_parts(
                Vector::new(0.0, unit.com_height, z),
                Rotation::from_xyzw(0.0, 0.0, 0.0, 1.0),
            );
            let share = if normalise {
                (4.0 / (2 * unit.axles.len()) as f32).min(1.0)
            } else {
                1.0
            };
            let carried = unit.mass * G + hitch_load.max(0.0);
            built.push(build(unit, loads, carried, share, pose, anchor, &mut physics));
        }
        let joint = (built.len() == 2).then(|| couple(&mut physics, &built, hitch));
        let coupled = built.len() == 2;
        let preload = if coupled && std::env::var_os("HITCH_PRELOAD").is_some() { pressed } else { 0.0 };
        let carried = (coupled && std::env::var_os("HITCH_CARRIED").is_some()).then_some(Vector::ZERO);
        let own_dampers = coupled && std::env::var_os("HITCH_DAMPERS").is_some();
        let carried_vertical = std::env::var("HITCH_CARRIED").is_ok_and(|value| value == "vertical");
        let carried_joint = std::env::var("HITCH_CARRIED").is_ok_and(|value| value == "joint");
        // Fills the broad phase, so the wheels' first ray casts already see the ground (as `Sim::new_on` does).
        physics.detect_collisions(&(), &());
        let mut rig = Rig {
            physics,
            ground,
            units,
            built,
            joint,
            hitch,
            steer: 0.0,
            not_ground: 0,
            capped: 0,
            preload,
            carried,
            own_dampers,
            carried_vertical,
            carried_joint,
            record: false,
            last: [0.0; 3],
        };
        if own_dampers {
            rig.library_dampers(false);
        }
        rig
    }

    /// The library's dampers on (a unit alone, as every vehicle alone has them) or set to nothing (a coupled unit
    /// under HITCH_DAMPERS, whose dampers this file works out).
    fn library_dampers(&mut self, on: bool) {
        for (unit, built) in self.units.iter().zip(self.built.iter_mut()) {
            for (w, wheel) in built.controller.wheels_mut().iter_mut().enumerate() {
                let axle = &unit.axles[w / 2];
                wheel.damping_compression = if on { axle.damp_in / unit.mass } else { 0.0 };
                wheel.damping_relaxation = if on { axle.damp_out / unit.mass } else { 0.0 };
            }
        }
    }

    fn uncouple(&mut self) {
        let joint = self.joint.take().expect("coupled");
        self.physics.remove_impulse_joint(joint);
        if let Some(carried) = self.carried.as_mut() {
            *carried = Vector::ZERO;
        }
        if self.own_dampers {
            self.library_dampers(true);
        }
    }

    fn couple(&mut self) {
        self.joint = Some(couple(&mut self.physics, &self.built, self.hitch));
        if self.own_dampers {
            self.library_dampers(false);
        }
    }

    /// One tick, in the simulation's order: the input to the wheels, each unit's controller and air drag, the step.
    fn step(&mut self, drive: Drive) {
        let max_turn = STEER_RATE * DEG * DT;
        let lock = self.units[0].lock_deg;
        let target = drive.steer_deg.clamp(-lock, lock) * DEG;
        self.steer += (target - self.steer).clamp(-max_turn, max_turn);

        let direction = if drive.reverse { -1.0 } else { 1.0 };
        let speed_along = self.forward() * direction;
        for (index, (unit, built)) in self.units.iter().zip(self.built.iter_mut()).enumerate() {
            let mut traction = drive.throttle
                * unit
                    .max_force
                    .min(unit.max_power / speed_along.max(1.0));
            if drive.brake > 0.0 || index > 0 {
                traction = 0.0;
            }
            let driven_wheels = 2.0 * unit.axles.iter().filter(|a| a.driven).count() as f32;
            let steer = self.steer;
            for (w, wheel) in built.controller.wheels_mut().iter_mut().enumerate() {
                let axle = &unit.axles[w / 2];
                let load = built.loads[w / 2] / 2.0;
                let brake = drive.brake * axle.brake_n.map_or(0.6 * load, |n| n / 2.0);
                wheel.engine_force = if axle.driven && driven_wheels > 0.0 {
                    direction * traction / driven_wheels
                } else {
                    0.0
                };
                wheel.brake = (brake + unit.rolling * load) * DT;
                wheel.steering = if axle.steered { -steer } else { 0.0 };
            }
        }
        // A fallback: this file's own dampers, from the velocities the last step left, before anything else is given.
        if self.own_dampers && self.joint.is_some() {
            for (unit, built) in self.units.iter().zip(self.built.iter()) {
                let body = &self.physics.bodies[built.body];
                let pose = *body.position();
                let mut pushes = Vec::new();
                for (w, wheel) in built.controller.wheels().iter().enumerate() {
                    if !wheel.raycast_info().is_in_contact {
                        continue;
                    }
                    let axle = &unit.axles[w / 2];
                    let hard = pose * wheel.chassis_connection_point_cs;
                    // The ground is the plane y = 0 (world.rs): the wheel's contact lies under its hard point.
                    let at = Vector::new(hard.x, 0.0, hard.z);
                    let speed = body.velocity_at_point(at).y;
                    let damping = if speed < 0.0 { axle.damp_in } else { axle.damp_out };
                    // Never more pull than the spring pushed the tick before: a wheel does not hold the road down.
                    pushes.push((at, (-damping * speed).max(-wheel.wheel_suspension_force)));
                }
                let body = &mut self.physics.bodies[built.body];
                for (at, force) in pushes {
                    body.apply_impulse_at_point(Vector::new(0.0, force * DT, 0.0), at, true);
                }
            }
        }
        // A fallback, while coupled: the hitch's force is given to both bodies before their wheels act (on the
        // trailer as it is, on the towing vehicle the opposite, each at its own hitch point).
        if self.joint.is_some() {
            let push = self.carried.unwrap_or(Vector::new(0.0, self.preload * DT, 0.0));
            if push != Vector::ZERO {
                for (index, sign) in [(0usize, -1.0f32), (1, 1.0)] {
                    let body = &mut self.physics.bodies[self.built[index].body];
                    let at = *body.position() * self.built[index].anchor;
                    body.apply_impulse_at_point(push * sign, at, true);
                }
            }
        }
        for (unit, built) in self.units.iter().zip(self.built.iter_mut()) {
            let queries = self.physics.broad_phase.as_query_pipeline_mut(
                self.physics.narrow_phase.query_dispatcher(),
                &mut self.physics.bodies,
                &mut self.physics.colliders,
                QueryFilter::new().exclude_rigid_body(built.body),
            );
            built.controller.update_vehicle(DT, queries);
            let (mut other, mut capped) = (false, false);
            for wheel in built.controller.wheels_mut() {
                wheel.rotation = wheel.rotation.rem_euclid(std::f32::consts::TAU);
                let info = wheel.raycast_info();
                other |= info.is_in_contact && info.ground_object != Some(self.ground);
                capped |= wheel.wheel_suspension_force > wheel.max_suspension_force;
            }
            self.not_ground += other as u32;
            self.capped += capped as u32;
            let body = &mut self.physics.bodies[built.body];
            let velocity = body.linvel();
            let drag = velocity * (-0.5 * AIR * unit.drag_area * velocity.length());
            body.apply_impulse(drag * DT, true);
        }
        let before = self.carried.and(self.joint).map(|_| self.physics.bodies[self.built[1].body].linvel());
        // Added after the review's round 1: the towing unit's up axis as the step begins, along which the joint's
        // up-and-down row lies (README.md, "What the library keeps of a joint's impulse").
        let up = (self.carried_joint || self.record)
            .then(|| *self.physics.bodies[self.built[0].body].rotation() * Vector::Y);
        self.physics.step();
        if let (Some(before), Some(carried)) = (before, self.carried.as_mut()) {
            // In the step the trailer's momentum changes by gravity and by the joint, nothing else.
            let body = &self.physics.bodies[self.built[1].body];
            let momentum = (body.linvel() - before - self.physics.gravity * DT) * body.mass();
            // The joint's own impulse of the step along its rows up and down and along the road: the trailer
            // receives minus each (README.md).
            let rows = up.and_then(|up| {
                let joint = self.physics.impulse_joints.get(self.joint?)?;
                Some((-joint.impulses[1] * up.y, -joint.impulses[2]))
            });
            if self.carried_joint {
                carried.y += rows.map_or(0.0, |(up_and_down, _)| up_and_down);
            } else {
                *carried += momentum;
                if self.carried_vertical {
                    carried.x = 0.0;
                    carried.z = 0.0;
                }
            }
            if self.record {
                let (up_and_down, along) = rows.unwrap_or_default();
                self.last = [momentum.y, up_and_down, along];
            }
        }
    }

    fn tick(&mut self, drive: Drive) -> Sample {
        self.step(drive);
        self.sample()
    }

    /// The towing vehicle's speed along its heading, m/s.
    fn forward(&self) -> f32 {
        let body = &self.physics.bodies[self.built[0].body];
        body.linvel().dot(*body.rotation() * Vector::NEG_Z)
    }

    fn sample(&self) -> Sample {
        let mut sample = Sample {
            steer: self.steer,
            forward: self.forward(),
            finite: true,
            ..Sample::default()
        };
        let mut hitch_points = Vec::new();
        for (index, (unit, built)) in self.units.iter().zip(&self.built).enumerate() {
            let body = &self.physics.bodies[built.body];
            let pose = body.position();
            let forward = pose.rotation * Vector::NEG_Z;
            let right = pose.rotation * Vector::X;
            let at = body.translation();
            sample.x[index] = at.x;
            sample.y[index] = at.y;
            sample.z[index] = at.z;
            sample.heading[index] = forward.x.atan2(-forward.z);
            sample.pitch[index] = forward.y.clamp(-1.0, 1.0).asin();
            sample.roll[index] = right.y.clamp(-1.0, 1.0).asin();
            sample.speed[index] = body.linvel().length();
            sample.turning[index] = body.angvel().length();
            sample.finite &= at.is_finite() && body.linvel().is_finite() && body.angvel().is_finite();
            hitch_points.push(*pose * built.anchor);
            if index == 0 {
                let rear = *pose * Vector::new(0.0, 0.0, unit.rear_middle());
                sample.rear_forward = body.velocity_at_point(rear).dot(forward);
            }
        }
        if hitch_points.len() == 2 {
            sample.gap = (hitch_points[0] - hitch_points[1]).length();
            sample.hitch_angle = wrap(sample.heading[0] - sample.heading[1]);
            sample.finite &= sample.gap.is_finite();
        }
        sample
    }

    /// Everything that changes: the physics, the wheels and the steering angle.
    fn bytes(&self) -> Vec<u8> {
        let controllers: Vec<&DynamicRayCastVehicleController> =
            self.built.iter().map(|built| &built.controller).collect();
        let mut bytes =
            postcard::to_stdvec(&(&self.physics, controllers, self.steer)).expect("the state serialises");
        if let Some(carried) = self.carried {
            bytes.extend(postcard::to_stdvec(&[carried.x, carried.y, carried.z]).expect("three numbers"));
        }
        bytes
    }

    fn restore(&mut self, bytes: &[u8]) {
        let ((physics, controllers, steer), rest): ((PhysicsWorld, Vec<DynamicRayCastVehicleController>, f32), &[u8]) =
            postcard::take_from_bytes(bytes).expect("the bytes are a state");
        if self.carried.is_some() {
            let [x, y, z]: [f32; 3] = postcard::from_bytes(rest).expect("three numbers");
            self.carried = Some(Vector::new(x, y, z));
        }
        self.physics = physics;
        for (built, controller) in self.built.iter_mut().zip(controllers) {
            built.controller = controller;
        }
        self.steer = steer;
        self.joint = self.physics.impulse_joints().next().map(|(handle, _)| handle);
    }
}

fn wrap(angle: f32) -> f32 {
    let turn = std::f32::consts::TAU;
    (angle + turn / 2.0).rem_euclid(turn) - turn / 2.0
}

fn build(
    unit: &Unit,
    loads: &[f32],
    carried: f32,
    share: f32,
    pose: Pose,
    anchor: Vector,
    physics: &mut PhysicsWorld,
) -> Built {
    let whole = unit.whole;
    let full = Vector::new(unit.width, whole.y1 - whole.y0, whole.z1 - whole.z0);
    let m = unit.mass;
    // Inertia of a uniform box the size of the body, as the car's.
    let inertia = Vector::new(
        m / 12.0 * (full.y * full.y + full.z * full.z),
        m / 12.0 * (full.x * full.x + full.z * full.z),
        m / 12.0 * (full.x * full.x + full.y * full.y),
    );
    let body = physics.insert_body(
        RigidBodyBuilder::dynamic()
            .pose(pose)
            .additional_mass_properties(MassProperties::new(Vector::ZERO, m, inertia))
            .can_sleep(false),
    );
    for shape in &unit.shapes {
        let half = Vector::new(unit.width / 2.0, (shape.y1 - shape.y0) / 2.0, (shape.z1 - shape.z0) / 2.0);
        let centre = Vector::new(
            0.0,
            (shape.y0 + shape.y1) / 2.0 - unit.com_height,
            (shape.z0 + shape.z1) / 2.0,
        );
        physics.insert_collider(
            ColliderBuilder::cuboid(half.x, half.y, half.z)
                .translation(centre)
                .density(0.0)
                .friction(0.5),
            Some(body),
        );
    }
    let mut controller = DynamicRayCastVehicleController::new(body);
    for (axle, load) in unit.axles.iter().zip(loads) {
        let sag = load / 2.0 / axle.stiffness;
        let standing = axle.travel + BUMP_STOP;
        let tuning = WheelTuning {
            suspension_stiffness: axle.stiffness / m,
            suspension_compression: axle.damp_in / m,
            suspension_damping: axle.damp_out / m,
            max_suspension_travel: sag + axle.travel,
            side_friction_stiffness: share,
            friction_slip: unit.friction,
            // A wheel may carry all the unit carries (its weight and what the hitch presses on it).
            max_suspension_force: carried,
        };
        for side in [-1.0, 1.0] {
            controller.add_wheel(
                Vector::new(
                    side * axle.half_track,
                    -unit.com_height + axle.radius + standing,
                    axle.z,
                ),
                -Vector::Y,
                Vector::X,
                standing + sag,
                axle.radius,
                &tuning,
            );
        }
    }
    Built {
        body,
        controller,
        loads: loads.to_vec(),
        anchor,
    }
}

fn couple(physics: &mut PhysicsWorld, built: &[Built], hitch: Hitch) -> ImpulseJointHandle {
    let (a, b) = (&built[0], &built[1]);
    match hitch {
        Hitch::Ball => physics.insert_impulse_joint(
            a.body,
            b.body,
            SphericalJointBuilder::new()
                .local_anchor1(a.anchor)
                .local_anchor2(b.anchor)
                .contacts_enabled(false),
        ),
        // Locked: the three directions and the turn about z, the bodies' long axis.
        Hitch::FifthWheel => physics.insert_impulse_joint(
            a.body,
            b.body,
            GenericJointBuilder::new(JointAxesMask::LIN_AXES | JointAxesMask::ANG_Z)
                .local_anchor1(a.anchor)
                .local_anchor2(b.anchor)
                .contacts_enabled(false),
        ),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The vehicles: targets of their class, grade C (chosen for this measurement; no vehicle's file yet).

fn axle(z: f32, half_track: f32, radius: f32, spring: [f32; 4]) -> Axle {
    Axle {
        z,
        half_track,
        radius,
        stiffness: spring[0],
        damp_in: spring[1],
        damp_out: spring[2],
        travel: spring[3],
        steered: false,
        driven: false,
        brake_n: None,
    }
}

/// A tractor unit, two axles: 7,500 kg, wheelbase 3.70 m, 70 % on the front axle alone, fifth wheel 0.60 m ahead of
/// the rear axle and 1.15 m above the ground. The cab (2.36 m long, to 3.5 m) and the low frame behind it are two
/// boxes, so a trailer's front fits over the frame.
fn tractor() -> Unit {
    Unit {
        name: "tractor unit",
        mass: 7_500.0,
        width: 2.55,
        whole: Shape { z0: -2.51, z1: 3.49, y0: 0.35, y1: 3.5 },
        shapes: vec![
            Shape { z0: -2.51, z1: -0.15, y0: 0.35, y1: 3.5 },
            Shape { z0: -0.15, z1: 3.49, y0: 0.35, y1: 1.05 },
        ],
        com_height: 1.10,
        axles: vec![
            Axle { steered: true, ..axle(-1.11, 1.02, 0.50, [300_000.0, 12_000.0, 20_000.0, 0.10]) },
            Axle { driven: true, ..axle(2.59, 1.02, 0.50, [600_000.0, 25_000.0, 40_000.0, 0.10]) },
        ],
        hitch_z: 1.99,
        hitch_height: 1.15,
        friction: 0.8,
        rolling: 0.006,
        drag_area: 5.8,
        max_force: 80_000.0,
        max_power: 300_000.0,
        lock_deg: 45.0,
    }
}

/// A semi-trailer, three axles: 32,500 kg laden, 13.60 m long, kingpin 1.60 m behind its front, centre of mass
/// 5.13 m behind the kingpin (so the kingpin carries about a third), axles 6.40, 7.70 and 9.00 m behind the kingpin.
fn semi() -> Unit {
    Unit {
        name: "semi-trailer",
        mass: 32_500.0,
        width: 2.55,
        whole: Shape { z0: -6.73, z1: 6.87, y0: 1.10, y1: 4.0 },
        shapes: vec![Shape { z0: -6.73, z1: 6.87, y0: 1.10, y1: 4.0 }],
        com_height: 2.0,
        axles: [1.27, 2.57, 3.87]
            .iter()
            .map(|z| axle(*z, 1.02, 0.52, [380_000.0, 16_000.0, 26_000.0, 0.10]))
            .collect(),
        hitch_z: -5.13,
        hitch_height: 1.15,
        friction: 0.8,
        rolling: 0.006,
        drag_area: 0.0,
        max_force: 0.0,
        max_power: 0.0,
        lock_deg: 0.0,
    }
}

/// The sedan of `data/vehicles/sedan.toml`, with a tow ball 1.05 m behind its rear axle, 0.42 m above the ground.
fn sedan() -> Unit {
    let p = VehicleParams::from_toml(include_str!("../../../../data/vehicles/sedan.toml")).unwrap();
    let front_z = -p.wheels.wheelbase_m * (1.0 - p.body.front_axle_load_share);
    let rear_z = p.wheels.wheelbase_m * p.body.front_axle_load_share;
    let middle = (rear_z + front_z) / 2.0;
    let spring = [
        p.suspension.stiffness_n_per_m,
        p.suspension.damping_compression_ns_per_m,
        p.suspension.damping_rebound_ns_per_m,
        p.suspension.travel_m,
    ];
    let whole = Shape {
        z0: middle - p.body.length_m / 2.0,
        z1: middle + p.body.length_m / 2.0,
        y0: p.body.ground_clearance_m,
        y1: p.body.height_m,
    };
    let half_track = p.wheels.track_m / 2.0;
    Unit {
        name: "sedan",
        mass: p.body.mass_kg,
        width: p.body.width_m,
        whole,
        shapes: vec![whole],
        com_height: p.body.centre_of_mass_height_m,
        axles: vec![
            Axle {
                steered: true,
                driven: true,
                brake_n: Some(p.brakes.max_force_n * p.brakes.front_share),
                ..axle(front_z, half_track, p.wheels.radius_m, spring)
            },
            Axle {
                brake_n: Some(p.brakes.max_force_n * (1.0 - p.brakes.front_share)),
                ..axle(rear_z, half_track, p.wheels.radius_m, spring)
            },
        ],
        hitch_z: rear_z + 1.05,
        hitch_height: 0.42,
        friction: p.tyres.friction,
        rolling: p.tyres.rolling_resistance,
        drag_area: p.aero.drag_area_m2,
        max_force: p.engine.max_force_n,
        max_power: p.engine.max_power_kw * 1000.0,
        lock_deg: p.steering.max_angle_deg,
    }
}

/// A caravan, one axle: 1,300 kg, body 5.20 by 2.30 m beginning 1.30 m behind the ball, axle 3.90 m behind the ball,
/// centre of mass 0.20 m ahead of the axle (about 65 kg on the ball).
fn caravan() -> Unit {
    Unit {
        name: "caravan",
        mass: 1_300.0,
        width: 2.30,
        whole: Shape { z0: -2.40, z1: 2.80, y0: 0.40, y1: 2.60 },
        shapes: vec![Shape { z0: -2.40, z1: 2.80, y0: 0.40, y1: 2.60 }],
        com_height: 0.95,
        axles: vec![axle(0.20, 1.05, 0.31, [80_000.0, 3_000.0, 5_000.0, 0.07])],
        hitch_z: -3.70,
        hitch_height: 0.42,
        friction: 1.0,
        rolling: 0.012,
        drag_area: 2.4,
        max_force: 0.0,
        max_power: 0.0,
        lock_deg: 0.0,
    }
}

/// A rigid truck on `rear` rear axles and `front` steered ones (W1 only): 9.5 m long, 6,000 kg per axle.
fn rigid(front: &[f32], rear: &[f32]) -> Unit {
    let spring = [400_000.0, 18_000.0, 28_000.0, 0.10];
    let mut axles: Vec<Axle> = front
        .iter()
        .map(|z| Axle { steered: true, ..axle(*z, 1.02, 0.50, spring) })
        .collect();
    axles.extend(rear.iter().map(|z| axle(*z, 1.02, 0.50, spring)));
    let whole = Shape { z0: -4.9, z1: 4.6, y0: 0.4, y1: 3.6 };
    Unit {
        name: "rigid truck",
        mass: 6_000.0 * axles.len() as f32,
        width: 2.55,
        whole,
        shapes: vec![whole],
        com_height: 1.5,
        axles,
        hitch_z: 4.0,
        hitch_height: 0.9,
        friction: 0.8,
        rolling: 0.006,
        drag_area: 5.0,
        max_force: 60_000.0,
        max_power: 220_000.0,
        lock_deg: 42.0,
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The marks.

struct Marks {
    passed: u32,
    failed: u32,
}

impl Marks {
    /// One pass mark: `value` must not exceed `limit` (or, with `at_least`, must reach it).
    fn check(&mut self, id: &str, what: &str, value: f32, limit: f32, unit: &str, at_least: bool) {
        let ok = value.is_finite() && if at_least { value >= limit } else { value <= limit };
        if ok {
            self.passed += 1;
        } else {
            self.failed += 1;
        }
        println!(
            "  {id:<10} {what:<58} {value:>10.4} {unit:<6} (mark {} {limit}) {}",
            if at_least { ">=" } else { "<=" },
            if ok { "ok" } else { "FAIL" }
        );
    }

    fn note(&self, id: &str, what: &str, value: f32, unit: &str) {
        println!("  {id:<10} {what:<58} {value:>10.4} {unit:<6} (recorded)");
    }
}

fn peak(samples: &[Sample], of: impl Fn(&Sample) -> f32) -> f32 {
    samples.iter().map(|s| of(s).abs()).fold(0.0, f32::max)
}

struct Combination {
    id: &'static str,
    units: fn() -> Vec<Unit>,
    hitch: Hitch,
    /// The speed of H2 and of H5, km/h.
    fast: f32,
    swing: f32,
}

const HEAVY: Combination = Combination {
    id: "heavy",
    units: || vec![tractor(), semi()],
    hitch: Hitch::FifthWheel,
    fast: 80.0,
    swing: 60.0,
};
const LIGHT: Combination = Combination {
    id: "light",
    units: || vec![sedan(), caravan()],
    hitch: Hitch::Ball,
    fast: 100.0,
    swing: 80.0,
};

fn rig(c: &Combination) -> Rig {
    Rig::new((c.units)(), c.hitch, true, 900.0)
}

/// Full throttle until `kmh`; the samples of the way there.
fn accelerate(rig: &mut Rig, kmh: f32, samples: &mut Vec<Sample>) {
    for _ in 0..9_000 {
        if rig.forward() >= kmh * KMH {
            return;
        }
        samples.push(rig.tick(Drive { throttle: 1.0, ..Drive::default() }));
    }
    panic!("{} km/h not reached in 150 s", kmh);
}

/// The throttle that holds `kmh` (forwards or, with `reverse`, backwards).
fn hold(rig: &Rig, kmh: f32, steer_deg: f32, reverse: bool) -> Drive {
    let speed = rig.forward() * if reverse { -1.0 } else { 1.0 };
    Drive {
        throttle: ((kmh * KMH - speed) * 2.0).clamp(0.0, 1.0),
        brake: 0.0,
        steer_deg,
        reverse,
    }
}

/// Full braking until below 0.3 m/s, then 7 s more; the tick it first went below.
fn brake_to_rest(rig: &mut Rig, steer_deg: f32, samples: &mut Vec<Sample>) -> usize {
    let drive = Drive { brake: 1.0, steer_deg, ..Drive::default() };
    let mut slow = None;
    for _ in 0..3_600 {
        samples.push(rig.tick(drive));
        if rig.forward().abs() < 0.3 {
            slow = Some(samples.len());
            break;
        }
    }
    let slow = slow.expect("the combination slows below 0.3 m/s within 60 s");
    for _ in 0..420 {
        samples.push(rig.tick(drive));
    }
    slow
}

fn rests(marks: &mut Marks, id: &str, samples: &[Sample], slow: usize) {
    let after = &samples[(slow + 120).min(samples.len() - 1)..];
    marks.check(id, "speed from 2 s after slowing below 0.3 m/s, to the end", peak(after, |s| s.speed[0].max(s.speed[1])), 0.01, "m/s", false);
}

/// The hitch angle plain geometry gives for a steady turn: wheels that do not slip sideways, the trailer's axles
/// taken at their middle.
fn steady_angle(units: &[Unit], steer: f32) -> f32 {
    let radius = units[0].wheelbase() / steer.tan();
    let ahead = units[0].rear_middle() - units[0].hitch_z;
    let behind = units[1].rear_middle() - units[1].hitch_z;
    let mut angle = (behind / radius).clamp(-1.0, 1.0).asin();
    for _ in 0..50 {
        angle = ((behind - ahead * angle.cos()) / radius).clamp(-1.0, 1.0).asin();
    }
    angle
}

/// The rate at which plain geometry turns the hitch angle, from a tick's measured state.
fn geometric_rate(units: &[Unit], s: &Sample) -> f32 {
    let ahead = units[0].rear_middle() - units[0].hitch_z;
    let behind = units[1].rear_middle() - units[1].hitch_z;
    let towing = s.rear_forward * s.steer.tan() / units[0].wheelbase();
    let trailer = (s.rear_forward * s.hitch_angle.sin() + towing * ahead * s.hitch_angle.cos()) / behind;
    towing - trailer
}

fn h1(marks: &mut Marks, c: &Combination) {
    let mut rig = rig(c);
    let start = rig.sample();
    let samples: Vec<Sample> = (0..600).map(|_| rig.tick(Drive::default())).collect();
    let id = format!("H1 {}", c.id);
    marks.check(&id, "hitch gap, largest", peak(&samples, |s| s.gap) * 1000.0, 5.0, "mm", false);
    marks.check(&id, "speed of either body after the first second", peak(&samples[60..], |s| s.speed[0].max(s.speed[1])) * 1000.0, 5.0, "mm/s", false);
    marks.check(&id, "hitch angle after the first second", peak(&samples[60..], |s| s.hitch_angle) / DEG, 0.05, "deg", false);
    for unit in 0..2 {
        marks.check(&id, &format!("height of body {unit} against where it was placed"), peak(&samples, |s| s.y[unit] - start.y[unit]) * 1000.0, 10.0, "mm", false);
    }
    marks.note(&id, "pitch of the towing vehicle at the end", samples[599].pitch[0] / DEG, "deg");
    marks.note(&id, "pitch of the trailer at the end", samples[599].pitch[1] / DEG, "deg");
    report(&id, &rig);
}

fn report(id: &str, rig: &Rig) {
    println!(
        "  {id:<10} ticks with a wheel's ray on something other than the ground: {}; with a spring capped: {}",
        rig.not_ground, rig.capped
    );
}

fn h2(marks: &mut Marks, c: &Combination, seeded: bool, steer_deg: f32, name: &str) {
    let mut rig = rig(c);
    let mut samples = Vec::new();
    accelerate(&mut rig, c.fast, &mut samples);
    let reached = samples.len();
    let id = format!("{name} {}", c.id);
    if seeded {
        for _ in 0..60 {
            samples.push(rig.tick(Drive { throttle: 1.0, steer_deg, ..Drive::default() }));
        }
        while rig.steer.abs() > 0.01 * DEG {
            samples.push(rig.tick(Drive { throttle: 1.0, ..Drive::default() }));
        }
    }
    let onset = samples.len();
    let (z0, v0) = (samples[onset - 1].z[0], samples[onset - 1].forward);
    let slow = brake_to_rest(&mut rig, 0.0, &mut samples);
    marks.note(&id, "seconds to reach the speed", reached as f32 * DT, "s");
    marks.note(&id, "braking distance", (samples[slow - 1].z[0] - z0).abs(), "m");
    marks.note(&id, "mean deceleration", v0 / ((slow - onset) as f32 * DT), "m/s2");
    marks.check(&id, "hitch gap, largest", peak(&samples, |s| s.gap) * 1000.0, 20.0, "mm", false);
    if seeded {
        let at_onset = samples[onset - 1].hitch_angle.abs() / DEG;
        marks.check(&id, "hitch angle when braking begins (the run counts from 0.3)", at_onset, 0.3, "deg", true);
        marks.check(&id, "hitch angle when braking begins (the run counts to 3)", at_onset, 3.0, "deg", false);
        marks.check(&id, "largest hitch angle while braking, over the angle it began with", peak(&samples[onset..], |s| s.hitch_angle) / DEG / at_onset, 1.25, "ratio", false);
        marks.note(&id, "hitch angle at rest", samples[samples.len() - 1].hitch_angle / DEG, "deg");
    } else {
        marks.check(&id, "hitch angle, largest", peak(&samples, |s| s.hitch_angle) / DEG, 0.5, "deg", false);
        marks.check(&id, "either body off the straight line", peak(&samples, |s| s.x[0].abs().max(s.x[1].abs())), 0.05, "m", false);
    }
    rests(marks, &id, &samples, slow);
    report(&id, &rig);
}

fn h3(marks: &mut Marks, c: &Combination) {
    let mut rig = rig(c);
    let samples: Vec<Sample> = (0..3_600)
        .map(|_| {
            let drive = hold(&rig, 10.0, 20.0, false);
            rig.tick(drive)
        })
        .collect();
    let id = format!("H3 {}", c.id);
    let last = &samples[3_000..];
    let (low, high) = last.iter().fold((f32::MAX, f32::MIN), |(low, high), s| {
        (low.min(s.hitch_angle), high.max(s.hitch_angle))
    });
    let end = samples[3_599];
    let geometry = steady_angle(&rig.units, end.steer);
    marks.check(&id, "hitch gap, largest", peak(&samples, |s| s.gap) * 1000.0, 20.0, "mm", false);
    marks.check(&id, "change of the hitch angle over the last 10 s", (high - low) / DEG, 0.1, "deg", false);
    marks.note(&id, "hitch angle at the end", end.hitch_angle / DEG, "deg");
    marks.note(&id, "hitch angle plain geometry gives", geometry / DEG, "deg");
    marks.check(&id, "difference between the two", (end.hitch_angle - geometry).abs() / DEG, 1.5, "deg", false);
    marks.note(&id, "speed held", end.forward / KMH, "km/h");
    report(&id, &rig);
}

fn h4(marks: &mut Marks, c: &Combination) {
    let mut rig = rig(c);
    let mut samples = Vec::new();
    for _ in 0..1_800 {
        let drive = hold(&rig, 4.0, 10.0, true);
        samples.push(rig.tick(drive));
        if samples[samples.len() - 1].hitch_angle.abs() >= 60.0 * DEG {
            break;
        }
    }
    let id = format!("H4 {}", c.id);
    marks.check(&id, "hitch gap, largest", peak(&samples, |s| s.gap) * 1000.0, 20.0, "mm", false);
    marks.check(&id, "turning speed of either body, largest", peak(&samples, |s| s.turning[0].max(s.turning[1])), 2.0, "rad/s", false);
    let (mut squares, mut geometry_squares, mut count) = (0.0f64, 0.0f64, 0u32);
    for i in 6..samples.len() {
        if samples[i].hitch_angle.abs() >= 45.0 * DEG {
            break;
        }
        let measured = wrap(samples[i].hitch_angle - samples[i - 6].hitch_angle) / (6.0 * DT);
        let geometry = geometric_rate(&rig.units, &samples[i - 3]);
        squares += ((measured - geometry) as f64).powi(2);
        geometry_squares += (geometry as f64).powi(2);
        count += 1;
    }
    let rms = (squares / count as f64).sqrt() as f32;
    let geometry_rms = (geometry_squares / count as f64).sqrt() as f32;
    marks.check(&id, "rate of the hitch angle against geometry, root mean square", rms / DEG, 1.0, "deg/s", false);
    marks.check(&id, "the same over the geometric rate's root mean square", rms / geometry_rms, 0.15, "ratio", false);
    marks.note(&id, "geometric rate, root mean square", geometry_rms / DEG, "deg/s");
    marks.note(&id, "seconds driven", samples.len() as f32 * DT, "s");
    marks.note(&id, "hitch angle at the end", samples[samples.len() - 1].hitch_angle / DEG, "deg");
    report(&id, &rig);
}

/// H5's input, tick by tick from the first tick at speed: 2 s held, one swing of 4 s, 10 s straight.
fn swing(rig: &Rig, c: &Combination, tick: usize) -> Drive {
    let steer = if (120..360).contains(&tick) {
        2.0 * (std::f32::consts::TAU * (tick - 120) as f32 / 240.0).sin()
    } else {
        0.0
    };
    hold(rig, c.swing, steer, false)
}

const SWING_TICKS: usize = 960;

fn h5(marks: &mut Marks, c: &Combination) {
    let mut rig = rig(c);
    let mut samples = Vec::new();
    accelerate(&mut rig, c.swing, &mut samples);
    samples.clear();
    for tick in 0..SWING_TICKS {
        let drive = swing(&rig, c, tick);
        samples.push(rig.tick(drive));
    }
    let id = format!("H5 {}", c.id);
    marks.check(&id, "hitch gap, largest", peak(&samples, |s| s.gap) * 1000.0, 20.0, "mm", false);
    marks.note(&id, "hitch angle, largest", peak(&samples, |s| s.hitch_angle) / DEG, "deg");
    marks.note(&id, "sideways move of the towing vehicle", samples[SWING_TICKS - 1].x[0], "m");
    let (at_4, at_5) = (samples[360 + 240].hitch_angle.abs(), samples[360 + 300].hitch_angle.abs());
    marks.check(&id, "hitch angle 5 s after the swing", at_5 / DEG, 0.5, "deg", false);
    marks.check(&id, "the same less the angle a second earlier (falling: not above 0)", (at_5 - at_4) / DEG, 0.0, "deg", false);
    report(&id, &rig);
}

fn h6(marks: &mut Marks, c: &Combination) {
    let mut rig = rig(c);
    let mut samples = Vec::new();
    accelerate(&mut rig, 50.0, &mut samples);
    let steer = (rig.units[0].wheelbase() / 100.0).atan() / DEG;
    for _ in 0..600 {
        let drive = hold(&rig, 50.0, steer, false);
        samples.push(rig.tick(drive));
    }
    let onset = samples.len();
    let slow = brake_to_rest(&mut rig, steer, &mut samples);
    let id = format!("H6 {}", c.id);
    marks.check(&id, "hitch gap, largest", peak(&samples, |s| s.gap) * 1000.0, 30.0, "mm", false);
    marks.check(&id, "every number finite (1: yes)", samples.iter().all(|s| s.finite) as u8 as f32, 1.0, "", true);
    marks.note(&id, "hitch angle when braking begins", samples[onset - 1].hitch_angle / DEG, "deg");
    marks.note(&id, "hitch angle, largest while braking", peak(&samples[onset..], |s| s.hitch_angle) / DEG, "deg");
    marks.note(&id, "hitch angle at rest", samples[samples.len() - 1].hitch_angle / DEG, "deg");
    marks.note(&id, "seconds from braking to below 0.3 m/s", (slow - onset) as f32 * DT, "s");
    marks.note(&id, "roll of the trailer, largest", peak(&samples, |s| s.roll[1]) / DEG, "deg");
    report(&id, &rig);
}

fn h7(marks: &mut Marks, c: &Combination) {
    let run = |save_at: Option<usize>| {
        let mut rig = rig(c);
        accelerate(&mut rig, c.swing, &mut Vec::new());
        for tick in 0..SWING_TICKS {
            if save_at == Some(tick) {
                let bytes = rig.bytes();
                let mut fresh = Rig::new((c.units)(), c.hitch, true, 900.0);
                fresh.restore(&bytes);
                rig = fresh;
            }
            let drive = swing(&rig, c, tick);
            rig.step(drive);
        }
        rig.bytes()
    };
    let (first, second, resumed) = (run(None), run(None), run(Some(SWING_TICKS / 2)));
    let id = format!("H7 {}", c.id);
    marks.check(&id, "two runs end with the same bytes (1: yes)", (first == second) as u8 as f32, 1.0, "", true);
    marks.check(&id, "a run saved and restored at its middle too (1: yes)", (first == resumed) as u8 as f32, 1.0, "", true);
    marks.note(&id, "bytes of the state", first.len() as f32, "bytes");
}

fn h8(marks: &mut Marks, c: &Combination) {
    let time = |units: Vec<Unit>| {
        let mut rig = Rig::new(units, c.hitch, true, 900.0);
        let started = Instant::now();
        for _ in 0..60_000 {
            let drive = hold(&rig, 10.0, 20.0, false);
            rig.step(drive);
        }
        (started.elapsed().as_secs_f64() / 60_000.0 * 1.0e6) as f32
    };
    let alone = time(vec![(c.units)().remove(0)]);
    let pair = time((c.units)());
    let id = format!("H8 {}", c.id);
    marks.note(&id, "microseconds a tick, the towing vehicle alone", alone, "us");
    marks.check(&id, "microseconds a tick, with its trailer", pair, 50.0, "us", false);
    marks.check(&id, "what the trailer adds, over the towing vehicle alone", (pair - alone) / alone, 1.0, "ratio", false);
    let bytes = |units: Vec<Unit>| Rig::new(units, c.hitch, true, 900.0).bytes().len() as f32;
    marks.note(&id, "bytes of the state, the towing vehicle alone", bytes(vec![(c.units)().remove(0)]), "bytes");
    marks.note(&id, "bytes of the state, with its trailer", bytes((c.units)()), "bytes");
    if !cfg!(debug_assertions) {
        return;
    }
    println!("  {id:<10} NOT a release build: the times above do not count");
}

/// Uncoupled for one tick and coupled again, at rest, with and without a save and restore while uncoupled.
fn h9(marks: &mut Marks, c: &Combination) {
    let run = |save: bool| {
        let mut rig = rig(c);
        for _ in 0..600 {
            rig.step(Drive::default());
        }
        rig.uncouple();
        rig.step(Drive::default());
        if save {
            let bytes = rig.bytes();
            let mut fresh = Rig::new((c.units)(), c.hitch, true, 900.0);
            fresh.uncouple();
            fresh.restore(&bytes);
            rig = fresh;
        }
        rig.couple();
        let samples: Vec<Sample> = (0..120).map(|_| rig.tick(Drive::default())).collect();
        (rig.bytes(), samples)
    };
    let ((plain, samples), (saved, _)) = (run(false), run(true));
    let id = format!("H9 {}", c.id);
    marks.note(&id, "hitch gap after coupling again, largest", peak(&samples, |s| s.gap) * 1000.0, "mm");
    marks.note(&id, "hitch gap 2 s after coupling again", samples[119].gap * 1000.0, "mm");
    marks.note(&id, "speed of either body, largest", peak(&samples, |s| s.speed[0].max(s.speed[1])) * 1000.0, "mm/s");
    marks.check(&id, "the same bytes with a save and restore while uncoupled (1: yes)", (plain == saved) as u8 as f32, 1.0, "", true);
}

/// A body standing on six or eight wheels, pushed sideways to 0.5 m/s: the sideways speed at the middle of its rear
/// axles, tick by tick.
fn w1(marks: &mut Marks, wheels: usize, normalise: bool) {
    let unit = if wheels == 6 {
        rigid(&[-3.2], &[1.4, 2.75])
    } else {
        rigid(&[-3.6, -1.9], &[1.6, 2.95])
    };
    let rear = unit.rear_middle();
    let mut rig = Rig::new(vec![unit], Hitch::Ball, normalise, 0.0);
    for _ in 0..120 {
        rig.step(Drive::default());
    }
    let body = rig.built[0].body;
    rig.physics.bodies[body].set_linvel(Vector::new(0.5, 0.0, 0.0), true);
    let mut speeds = Vec::new();
    for _ in 0..60 {
        rig.step(Drive::default());
        let body = &rig.physics.bodies[body];
        let pose = body.position();
        let at = *pose * Vector::new(0.0, 0.0, rear);
        speeds.push(body.velocity_at_point(at).dot(pose.rotation * Vector::X));
    }
    let id = format!("W1 {wheels}{}", if normalise { " 4/n" } else { " 1" });
    let back = speeds.iter().fold(0.0f32, |worst, v| worst.max(-v)) / 0.5;
    let settled = speeds.iter().rposition(|v| v.abs() >= 0.005).map_or(0, |i| i + 1);
    let first: Vec<String> = speeds.iter().take(10).map(|v| format!("{v:+.3}")).collect();
    println!("  {id:<10} sideways speed at the rear axles, first ten ticks: {}", first.join(" "));
    if normalise {
        marks.check(&id, "largest speed the other way, over the push", back, 0.05, "ratio", false);
        marks.check(&id, "seconds until below 1 % of the push for good", settled as f32 * DT, 0.5, "s", false);
    } else {
        marks.note(&id, "largest speed the other way, over the push", back, "ratio");
        marks.note(&id, "seconds until below 1 % of the push for good", settled as f32 * DT, "s");
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Added after the review's round 1 (README.md, H10 and H11).

/// A fixed box, 1 m wide and `long` metres long, under the rear of a unit's rearmost box of the body as it stands
/// placed: its rear face `ahead` metres ahead of that box's rear, its top 20 mm above that box's floor; friction 0.5
/// as the exercises' obstacles.
fn add_box(rig: &mut Rig, index: usize, long: f32, ahead: f32) {
    let unit = &rig.units[index];
    let rear = unit.shapes.iter().copied().fold(unit.shapes[0], |a, b| if b.z1 > a.z1 { b } else { a });
    let at = rig.physics.bodies[rig.built[index].body].translation();
    let top = rear.y0 + 0.02;
    let middle = at.z + rear.z1 - ahead - long / 2.0;
    rig.physics.insert_collider(
        ColliderBuilder::cuboid(0.5, top / 2.0, long / 2.0)
            .translation(Vector::new(at.x, top / 2.0, middle))
            .friction(0.5),
        None,
    );
}

/// H10: the pair standing 10 s with a box under the rear of the trailer's body, the force given first brought up to
/// date by the trailer's change of momentum (run 11's form, "m") and by the joint's own impulse ("j"), both with this
/// file's dampers; then, to read them by, the towing vehicle alone on a box of its own.
fn h10(marks: &mut Marks, c: &Combination) {
    let standing = -statics(&(c.units)()[1], 0.0).1;
    marks.note(&format!("H10 {}", c.id), "the hitch's standing load", standing, "N");
    for (form, joint) in [("m", false), ("j", true)] {
        let mut rig = rig(c);
        rig.preload = 0.0;
        rig.carried = Some(Vector::ZERO);
        rig.carried_vertical = !joint;
        rig.carried_joint = joint;
        if !rig.own_dampers {
            rig.own_dampers = true;
            rig.library_dampers(false);
        }
        rig.record = true;
        add_box(&mut rig, 1, 1.0, 0.3);
        let (mut samples, mut steps) = (Vec::new(), Vec::new());
        for _ in 0..600 {
            samples.push(rig.tick(Drive::default()));
            steps.push((rig.last, rig.carried.map_or(0.0, |carried| carried.y)));
        }
        let id = format!("H10{form} {}", c.id);
        let last = &steps[540..];
        // Each in N s over the last second: the joint's own up-and-down impulse, the box's, the joint's along the road.
        let joint_up: f32 = last.iter().map(|(l, _)| l[1]).sum();
        let box_up: f32 = last.iter().map(|(l, _)| l[0] - l[1]).sum();
        let along: f32 = last.iter().map(|(l, _)| l[2]).sum();
        let given: f32 = last.iter().map(|(_, y)| y).sum();
        marks.check(&id, "hitch gap, largest", peak(&samples, |s| s.gap) * 1000.0, 5.0, "mm", false);
        marks.check(&id, "the box's force, last second, over the hitch's standing load", box_up / (60.0 * DT) / standing, 0.1, "ratio", true);
        marks.check(&id, "the joint's own up-and-down impulse over the box's, last second", joint_up.abs() / box_up.abs(), 0.05, "ratio", false);
        marks.note(&id, "speed of either body after the first second", peak(&samples[60..], |s| s.speed[0].max(s.speed[1])) * 1000.0, "mm/s");
        marks.note(&id, "force given first, upward, mean of the last second", given / 60.0 / DT, "N");
        marks.note(&id, "the box's up-and-down force, mean of the last second", box_up / (60.0 * DT), "N");
        marks.note(&id, "the joint's force along the road, mean of the last second", along / (60.0 * DT), "N");
        report(&id, &rig);
    }
    let mut alone = Rig::new(vec![(c.units)().remove(0)], c.hitch, true, 900.0);
    add_box(&mut alone, 0, 0.3, 0.05);
    let samples: Vec<Sample> = (0..600).map(|_| alone.tick(Drive::default())).collect();
    let id = format!("H10 {}", c.id);
    marks.note(&id, "the towing vehicle alone on a box: speed after the first second", peak(&samples[60..], |s| s.speed[0]) * 1000.0, "mm/s");
    report(&id, &alone);
}

/// H11: what axles cost. One unit, W1's rigid truck at 24,000 kg, on one steered axle 3.20 m ahead of its centre of
/// mass and one to four driven axles 1.30 m apart whose middle is 2.00 m behind it, timed as H8 times a unit, five
/// times round.
fn h11(marks: &mut Marks) {
    let rears: [&[f32]; 4] = [&[2.0], &[1.35, 2.65], &[0.70, 2.00, 3.30], &[0.05, 1.35, 2.65, 3.95]];
    let unit = |rear: &[f32]| {
        let mut unit = Unit { mass: 24_000.0, ..rigid(&[-3.2], rear) };
        for axle in unit.axles.iter_mut().filter(|axle| !axle.steered) {
            axle.driven = true;
        }
        unit
    };
    let mut times: Vec<Vec<f32>> = vec![Vec::new(); rears.len()];
    for _ in 0..5 {
        for (index, &rear) in rears.iter().enumerate() {
            let mut rig = Rig::new(vec![unit(rear)], Hitch::Ball, true, 900.0);
            let started = Instant::now();
            for _ in 0..60_000 {
                let drive = hold(&rig, 10.0, 20.0, false);
                rig.step(drive);
            }
            times[index].push((started.elapsed().as_secs_f64() / 60_000.0 * 1.0e6) as f32);
        }
    }
    let bytes: Vec<f32> = rears
        .iter()
        .map(|&rear| Rig::new(vec![unit(rear)], Hitch::Ball, true, 900.0).bytes().len() as f32)
        .collect();
    let mut medians = Vec::new();
    for (index, five) in times.iter().enumerate() {
        let id = format!("H11 {}", index + 2);
        let listed: Vec<String> = five.iter().map(|t| format!("{t:.3}")).collect();
        println!("  {id:<10} microseconds a tick, round by round: {}", listed.join(" "));
        let mut sorted = five.clone();
        sorted.sort_by(f32::total_cmp);
        medians.push(sorted[2]);
        marks.note(&id, "microseconds a tick, the median of five", sorted[2], "us");
        marks.note(&id, "bytes of the state", bytes[index], "bytes");
    }
    // Least squares over two to five axles: the sum of (axles - 3.5) times the median, over the sum of its squares, 5.
    let slope = medians.iter().enumerate().map(|(i, m)| (i as f32 - 1.5) * m).sum::<f32>() / 5.0;
    let steps: Vec<f32> = medians.windows(2).map(|pair| pair[1] - pair[0]).collect();
    marks.note("H11", "what one more axle adds to a tick, least squares", slope, "us");
    marks.note("H11", "the same, the smallest step between two medians", steps.iter().copied().fold(f32::MAX, f32::min), "us");
    marks.note("H11", "the same, the largest step between two medians", steps.iter().copied().fold(f32::MIN, f32::max), "us");
    let byte_steps: Vec<f32> = bytes.windows(2).map(|pair| pair[1] - pair[0]).collect();
    marks.note("H11", "what one more axle adds to the state, smallest step", byte_steps.iter().copied().fold(f32::MAX, f32::min), "bytes");
    marks.note("H11", "what one more axle adds to the state, largest step", byte_steps.iter().copied().fold(f32::MIN, f32::max), "bytes");
    marks.check("H11 5", "microseconds a tick on five axles, the median of five", medians[3], 50.0, "us", false);
    if cfg!(debug_assertions) {
        println!("  H11        NOT a release build: the times above do not count");
    }
}

/// The sedan built by this file stands on the same springs as the game's car (largest difference, relative).
fn same_as_the_car() {
    let params = VehicleParams::from_toml(include_str!("../../../../data/vehicles/sedan.toml")).unwrap();
    let rig = Rig::new(vec![sedan()], Hitch::Ball, true, 0.0);
    let mut worst = 0.0f32;
    for (index, wheel) in rig.built[0].controller.wheels().iter().enumerate() {
        let car = super::wheel_suspension(&params, index);
        let pairs = [
            (wheel.chassis_connection_point_cs.x, car.hard_point.x),
            (wheel.chassis_connection_point_cs.y, car.hard_point.y),
            (wheel.chassis_connection_point_cs.z, car.hard_point.z),
            (wheel.suspension_rest_length, car.rest_length),
            (wheel.suspension_stiffness, car.tuning.suspension_stiffness),
            (wheel.damping_compression, car.tuning.suspension_compression),
            (wheel.damping_relaxation, car.tuning.suspension_damping),
            (wheel.max_suspension_travel, car.tuning.max_suspension_travel),
            (wheel.max_suspension_force, car.tuning.max_suspension_force),
            (wheel.friction_slip, car.tuning.friction_slip),
        ];
        for (mine, cars) in pairs {
            worst = worst.max((mine - cars).abs() / cars.abs().max(1.0e-6));
        }
    }
    println!("  the sedan built here against the game's car, largest relative difference of a wheel's numbers: {worst:e}");
}

#[test]
fn hitch_spike() {
    let mut marks = Marks { passed: 0, failed: 0 };
    println!("\nThe hitch measurement of T-2151 (README.md); build: {}", if cfg!(debug_assertions) { "debug" } else { "release" });
    println!(
        "the hitch: the library's joint{}",
        match (std::env::var_os("HITCH_PRELOAD").is_some(), std::env::var_os("HITCH_CARRIED").is_some()) {
            (_, true) if std::env::var("HITCH_CARRIED").is_ok_and(|value| value == "vertical") => {
                ", with the up and down part of its force of the tick before applied to both bodies before the wheels act (HITCH_CARRIED=vertical)"
            }
            (_, true) if std::env::var("HITCH_CARRIED").is_ok_and(|value| value == "joint") => {
                ", with the up and down part of its force of the tick before applied to both bodies before the wheels act, brought up to date by the joint's own impulse of each step (HITCH_CARRIED=joint)"
            }
            (_, true) =>", with its force of the tick before applied to both bodies before the wheels act (HITCH_CARRIED)",
            (true, false) => ", with its standing load applied to both bodies before the wheels act (HITCH_PRELOAD)",
            (false, false) => " alone, as first run",
        }
    );
    if std::env::var_os("HITCH_DAMPERS").is_some() {
        println!("the dampers of coupled units: this file's own, from the velocities the last step left, while coupled; the library's while uncoupled (HITCH_DAMPERS)");
    }
    same_as_the_car();
    for c in [&HEAVY, &LIGHT] {
        let units = (c.units)();
        let (loads, hitch) = statics(&units[1], 0.0);
        let (towing, _) = statics(&units[0], -hitch);
        println!(
            "\n{}: {} ({} kg) with {} ({} kg); on the hitch {:.0} kg; axle loads in kg: towing {:?}, trailer {:?}",
            c.id,
            units[0].name,
            units[0].mass,
            units[1].name,
            units[1].mass,
            -hitch / G,
            towing.iter().map(|n| (n / G).round()).collect::<Vec<_>>(),
            loads.iter().map(|n| (n / G).round()).collect::<Vec<_>>()
        );
        h1(&mut marks, c);
        h2(&mut marks, c, false, 0.0, "H2");
        h2(&mut marks, c, true, 1.5, "H2b");
        if c.id == "heavy" {
            // Added after the first run (README.md): H2b's steering halved, so that the run counts.
            h2(&mut marks, c, true, 0.75, "H2c");
        }
        h3(&mut marks, c);
        h4(&mut marks, c);
        h5(&mut marks, c);
        h6(&mut marks, c);
        h7(&mut marks, c);
        h8(&mut marks, c);
        h9(&mut marks, c);
    }
    println!("\nbodies on more than four wheels:");
    for wheels in [6, 8] {
        w1(&mut marks, wheels, false);
        w1(&mut marks, wheels, true);
    }
    println!("\nMARKS: {} passed, {} failed", marks.passed, marks.failed);
    // Added after the review's round 1 (README.md): H10 and H11, run whatever the switches.
    println!("\nadded after the review's round 1:");
    for c in [&HEAVY, &LIGHT] {
        h10(&mut marks, c);
    }
    h11(&mut marks);
    println!("\nMARKS with the additions after the review's round 1: {} passed, {} failed", marks.passed, marks.failed);
    // Added after the first run: diagnostics without pass marks (hitch_diag.rs), only when asked for.
    if std::env::var_os("HITCH_DIAG").is_some() {
        diag::run();
    }
}

#[path = "hitch_diag.rs"]
mod diag;
