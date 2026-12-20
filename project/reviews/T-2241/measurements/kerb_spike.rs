//! T-2241, the measurements of how a wheel meets a kerb. Every question and every mark is in README.md beside this file,
//! written before this program was first compiled; a number like 6.4 or 7.2 is a part of that page.
//!
//! The runner (run.sh) puts this file into the frozen copy of the game as crates/sim-core/src/vehicle/kerb_spike.rs and
//! adds a call of `update` at the top of the copy's `Vehicle::update`. Nothing here is code of the game.
//!
//! In order: the options (7); the reference for the sweep (README.md, "Added"); a run and what it records (6.3); the
//! course (6.2); the report; the marks (6.4), one function for each group; the sixty ticks in full; where the failures
//! come from ("Added"); the costs.

use super::*;

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::hint::black_box;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use rapier3d::control::Wheel;
use rapier3d::parry::query::{ShapeCastOptions, cast_shapes};
use rapier3d::parry::shape::{Cuboid, Cylinder};

use crate::{
    Exercise, Look, PEDAL_FULL, Profile, RoadMap, Rules, Sim, SimConfig, TrafficConfig, TrafficSetup, WorldConfig,
};

// ---------------------------------------------------------------------------------------------- the options (7)

/// EPS: how much nearer than the ray's a sweep's contact must be, and how far above the ray's surface (7.2, step 3).
const EPS: f32 = 0.005;
/// U: below this upward part of its normal a contact is a kerb's face (7.4).
const STEEP: f32 = 0.30;
/// The least upward part of a normal that counts as a hit (7.2, step 2).
const LEAST_UP: f32 = 0.02;
/// A plate's half sides (7.2, step 6).
const PLATE: (f32, f32) = (0.05, 0.005);

/// What a run drives under: the game's own lines with nothing added, or one of the four options.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Line {
    Today,
    W1,
    W2,
    W2n,
    W3,
}

const OPTIONS: [Line; 4] = [Line::W1, Line::W2, Line::W2n, Line::W3];
const FIVE: [Line; 5] = [Line::Today, Line::W1, Line::W2, Line::W2n, Line::W3];

impl Line {
    fn name(self) -> &'static str {
        match self {
            Line::Today => "today",
            Line::W1 => "W1",
            Line::W2 => "W2",
            Line::W2n => "W2n",
            Line::W3 => "W3",
        }
    }
}

/// How a run is made ("What the build adds", How a run is made, 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    Recorded,
    Plain,
    Timed,
}

#[derive(Clone, Copy)]
struct Setting {
    line: Line,
    way: Way,
    /// Step 7 of 7.2, left out only in the recorded runs that say so.
    step_seven: bool,
    /// K0-4b: the right front wheel gets a plate at this length, whatever it meets.
    forced: Option<f32>,
    /// The game's own lines are being run from inside a recorded tick.
    inside: bool,
}

thread_local! {
    static SETTING: Cell<Setting> = const {
        Cell::new(Setting { line: Line::Today, way: Way::Plain, step_seven: true, forced: None, inside: false })
    };
    /// The library's cast; another only in the diagnostic runs.
    static FOUND_BY: Cell<Sweeping> = const { Cell::new(library_sweep) };
    /// What the last tick's update noted.
    static NOTE: RefCell<Option<Note>> = const { RefCell::new(None) };
}

fn set(line: Line, way: Way, step_seven: bool) {
    SETTING.set(Setting { line, way, step_seven, forced: None, inside: false });
}

/// A border's identity: who numbered it (1 the world's network, 2 an exercise) and its number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Border {
    source: u8,
    number: u32,
}

/// The mark a raised collider carries: bits 0 to 7 the role (1, raised ground), 8 to 15 the source, 16 to 47 the number.
fn mark_of(border: Border) -> u128 {
    1 | (border.source as u128) << 8 | (border.number as u128) << 16
}

fn border_of(collider: &Collider) -> Option<Border> {
    let bits = collider.user_data;
    (bits & 0xFF == 1).then_some(Border { source: (bits >> 8) as u8, number: (bits >> 16) as u32 })
}

/// A wheel where its suspension hangs from the body: all that steps 2 and 3 of 7.2 need to know of it.
#[derive(Clone, Copy, Debug)]
struct Hung {
    /// The hard point, the suspension's direction and the axle, in the world.
    hp: Vector,
    d: Vector,
    a: Vector,
    rest: f32,
    radius: f32,
    half_width: f32,
}

impl Hung {
    /// Step 1 of 7.2, by the library's own formulas.
    fn of(wheel: &Wheel, pose: &Pose, half_width: f32) -> Hung {
        let d = pose.rotation * wheel.direction_cs;
        let steered = rotation_from_angle(-d * wheel.steering);
        Hung {
            hp: *pose * wheel.chassis_connection_point_cs,
            d,
            a: steered * (pose.rotation * wheel.axle_cs),
            rest: wheel.suspension_rest_length,
            radius: wheel.radius,
            half_width,
        }
    }

    /// The wheel's centre at a suspension length.
    fn centre(&self, length: f32) -> Vector {
        self.hp + self.d * length
    }
}

#[derive(Clone, Copy, Debug)]
struct Sweep {
    /// The suspension length at which the wheel touches.
    s: f32,
    p: Vector,
    n: Vector,
    collider: ColliderHandle,
    border: Border,
    /// Whether it counts as a hit (step 2).
    counts: bool,
    in_touch: bool,
}

#[derive(Clone, Copy, Debug)]
struct OwnRay {
    s: f32,
    q: Vector,
    n: Vector,
    border: Option<Border>,
    inside: bool,
    can_move: bool,
}

/// What a wheel met this tick (steps 2 and 3).
#[derive(Clone, Copy, Debug)]
struct Met {
    sweep: Option<Sweep>,
    /// Whether the wheel's own ray was cast, and what it hit.
    looked: bool,
    ray: Option<OwnRay>,
    answers: bool,
}

/// The rotation that turns +y onto a unit vector (not the downward one).
fn from_y_to(target: Vector) -> Rotation {
    Rotation::from_xyzw(target.z, 0.0, -target.x, 1.0 + target.y).normalize()
}

/// Step 2 of 7.2.
fn sweep(wheel: &Hung, physics: &PhysicsWorld) -> Option<Sweep> {
    FOUND_BY.get()(wheel, physics)
}

/// A way to find step 2's contact.
type Sweeping = fn(&Hung, &PhysicsWorld) -> Option<Sweep>;

fn library_sweep(wheel: &Hung, physics: &PhysicsWorld) -> Option<Sweep> {
    let raised = |_: ColliderHandle, collider: &Collider| border_of(collider).is_some();
    let shape = Cylinder::new(wheel.half_width, wheel.radius);
    let from = Pose::from_parts(wheel.hp - wheel.d * wheel.radius, from_y_to(wheel.a));
    let (collider, hit) = physics
        .query_pipeline_with_filter(QueryFilter::new().predicate(&raised))
        .cast_shape(&from, wheel.d, &shape, ShapeCastOptions::with_max_time_of_impact(wheel.rest + wheel.radius))?;
    Some(Sweep {
        s: hit.time_of_impact - wheel.radius,
        p: hit.witness1,
        n: hit.normal1,
        collider,
        border: border_of(&physics.colliders[collider]).expect("the filter lets only raised ground through"),
        counts: hit.normal1.dot(-wheel.d) > LEAST_UP,
        in_touch: hit.time_of_impact <= 0.0,
    })
}

/// The library's own query for a wheel.
fn own_ray(wheel: &Hung, physics: &PhysicsWorld, car: Option<RigidBodyHandle>) -> Option<OwnRay> {
    let mut filter = QueryFilter::new();
    if let Some(car) = car {
        filter = filter.exclude_rigid_body(car);
    }
    let reach = wheel.rest + wheel.radius;
    let ray = Ray::new(wheel.hp, wheel.d * reach);
    let (handle, hit) = physics.query_pipeline_with_filter(filter).cast_ray_and_get_normal(&ray, 1.0, true)?;
    let collider = &physics.colliders[handle];
    Some(OwnRay {
        s: hit.time_of_impact * reach - wheel.radius,
        q: ray.point_at(hit.time_of_impact),
        n: hit.normal,
        border: border_of(collider),
        inside: hit.time_of_impact == 0.0,
        can_move: collider.parent().is_some_and(|body| physics.bodies[body].is_dynamic_or_kinematic()),
    })
}

/// Steps 2 and 3 of 7.2 for one wheel: a function of the wheel's pose, its size and reach, and the world's colliders.
fn meet(wheel: &Hung, physics: &PhysicsWorld, car: Option<RigidBodyHandle>) -> Met {
    let mut met = Met { sweep: sweep(wheel, physics), looked: false, ray: None, answers: false };
    if let Some(sweep) = met.sweep {
        met.looked = true;
        met.ray = own_ray(wheel, physics, car);
        met.answers = sweep.counts
            && met.ray.is_none_or(|ray| sweep.s < ray.s - EPS && (sweep.p - ray.q).dot(ray.n) > EPS);
    }
    met
}

/// The facts of 7.5.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Fact {
    edge: Option<Edge>,
    standing: Option<Border>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Edge {
    border: Border,
    /// The upward part u of the contact's normal, and the body's speed at the contact along the normal.
    up: f32,
    speed: f32,
}

impl Fact {
    fn of(wheel: &Hung, met: &Met, body: Option<&RigidBody>) -> Fact {
        let edge = met.sweep.filter(|_| met.answers).map(|sweep| Edge {
            border: sweep.border,
            up: sweep.n.dot(-wheel.d),
            speed: body.map_or(0.0, |body| body.velocity_at_point(sweep.p).dot(sweep.n)),
        });
        Fact { edge, standing: met.sweep.and(met.ray).and_then(|ray| ray.border) }
    }

    fn borders(&self) -> (Option<Border>, Option<Border>) {
        (self.edge.map(|edge| edge.border), self.standing)
    }
}

/// Which rule answered for a wheel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rule {
    Ray,
    Sweep,
    Held,
    GaveWay,
    Forced,
}

/// Why a tick was given back to today's lines (7.2, step 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Back {
    RayInside,
    SweepInTouch,
    CanMove,
}

#[derive(Clone, Copy, Debug)]
struct Face {
    /// The effective inverse mass at the contact, 1/kg.
    w: f32,
    /// N s.
    impulse: f32,
    capped: bool,
    /// The speed into the face that is left after the impulse, m/s.
    left: f32,
}

#[derive(Clone, Copy, Debug)]
struct WheelNote {
    hung: Hung,
    met: Met,
    fact: Fact,
    rule: Rule,
    /// In a tick that gave the library its contacts: the length and the normal this wheel was given.
    given: Option<(f32, Vector)>,
    torque: Vector,
    face: Option<Face>,
}

impl WheelNote {
    /// The length of the answering contact, before the library's clamp.
    fn asked(&self) -> Option<f32> {
        self.given.map(|(s, _)| s).or(self.met.ray.map(|ray| ray.s))
    }
}

/// The car's body at one instant.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Motion {
    pose: Pose,
    v: Vector,
    w: Vector,
}

impl Motion {
    fn of(body: &RigidBody) -> Motion {
        Motion { pose: *body.position(), v: body.linvel(), w: body.angvel() }
    }

    fn ahead(&self) -> Vector {
        self.pose.rotation * Vector::NEG_Z
    }

    fn speed(&self) -> f32 {
        self.v.dot(self.ahead())
    }

    /// Degrees; positive to the right.
    fn heading(&self) -> f32 {
        let ahead = self.ahead();
        ahead.x.atan2(-ahead.z) / DEGREE
    }

    /// Degrees; positive with the nose up.
    fn pitch(&self) -> f32 {
        self.ahead().y.asin() / DEGREE
    }

    /// Degrees; positive with the right side down.
    fn roll(&self) -> f32 {
        (-(self.pose.rotation * Vector::X).y).asin() / DEGREE
    }

    fn is_finite(&self) -> bool {
        self.pose.translation.is_finite() && self.pose.rotation.is_finite() && self.v.is_finite() && self.w.is_finite()
    }
}

struct Note {
    /// The body as the tick's vehicle update found it.
    start: Motion,
    wheels: Vec<WheelNote>,
    back: Option<Back>,
    /// The library was given plates.
    plates: bool,
    /// The turning rate right after the vehicle's update (not in a plain run's tick that was given back).
    rate_after: Option<Vector>,
}

/// The body's effective inverse mass at a point along a unit vector.
fn inverse_mass_at(body: &RigidBody, p: Vector, n: Vector) -> f32 {
    let props = body.mass_properties();
    let arm = (p - body.center_of_mass()).cross(n);
    (n * n).dot(props.effective_inv_mass) + arm.dot(props.effective_world_inv_inertia * arm)
}

/// Called at the top of the copy's `Vehicle::update`. False: the copy's own lines run the tick. True: the tick is done.
pub(super) fn update(vehicle: &mut Vehicle, params: &VehicleParams, physics: &mut PhysicsWorld) -> bool {
    let setting = SETTING.get();
    if setting.inside || setting.line == Line::Today {
        return false;
    }
    let car = vehicle.chassis;
    let body = &physics.bodies[car];
    let start = Motion::of(body);
    // Steps 1 to 3, and the facts of 7.5: the same under every option.
    let mut wheels: Vec<WheelNote> = vehicle
        .controller
        .wheels()
        .iter()
        .map(|wheel| {
            let hung = Hung::of(wheel, &start.pose, params.wheels.width_m / 2.0);
            let met = meet(&hung, physics, Some(car));
            let fact = Fact::of(&hung, &met, Some(body));
            WheelNote { hung, met, fact, rule: Rule::Ray, given: None, torque: Vector::ZERO, face: None }
        })
        .collect();
    black_box(&wheels);
    // Step 4.
    let answered = wheels.iter().any(|wheel| wheel.met.answers) || setting.forced.is_some();
    if setting.line == Line::W1 || !answered {
        return todays(vehicle, params, physics, start, wheels, None);
    }
    // Step 5.
    for wheel in wheels.iter_mut().filter(|wheel| !wheel.met.looked) {
        wheel.met.looked = true;
        wheel.met.ray = own_ray(&wheel.hung, physics, Some(car));
    }
    let any = |is: fn(&Met) -> bool| wheels.iter().any(|wheel| is(&wheel.met));
    let back = if any(|met| met.ray.is_some_and(|ray| ray.inside)) {
        Some(Back::RayInside)
    } else if any(|met| met.sweep.is_some_and(|sweep| sweep.in_touch)) {
        Some(Back::SweepInTouch)
    } else if any(|met| met.ray.is_some_and(|ray| ray.can_move)) {
        Some(Back::CanMove)
    } else {
        None
    };
    if back.is_some() {
        return todays(vehicle, params, physics, start, wheels, back);
    }
    // Step 6: each wheel's answer.
    for (index, wheel) in wheels.iter_mut().enumerate() {
        let up = -wheel.hung.d;
        wheel.given = wheel.met.ray.map(|ray| (ray.s, ray.n));
        if let Some(length) = setting.forced.filter(|_| index == 1) {
            (wheel.rule, wheel.given) = (Rule::Forced, Some((length, up)));
        } else if let Some(sweep) = wheel.met.sweep.filter(|_| wheel.met.answers) {
            let swept = match setting.line {
                Line::W2 => Some((Rule::Sweep, up)),
                Line::W3 if sweep.n.dot(up) < STEEP => {
                    let w = inverse_mass_at(body, sweep.p, sweep.n);
                    let into = (-body.velocity_at_point(sweep.p).dot(sweep.n)).max(0.0);
                    let cap = vehicle.controller.wheels()[index].max_suspension_force * DT;
                    if into / w <= cap {
                        wheel.face = Some(Face { w, impulse: 0.0, capped: false, left: 0.0 });
                        None
                    } else {
                        let level = (sweep.n - up * sweep.n.dot(up)).normalize();
                        Some((Rule::GaveWay, up * STEEP + level * (1.0 - STEEP * STEEP).sqrt()))
                    }
                }
                _ => Some((Rule::Sweep, sweep.n)),
            };
            match swept {
                Some((rule, normal)) => (wheel.rule, wheel.given) = (rule, Some((sweep.s, normal))),
                None => wheel.rule = Rule::Held,
            }
        }
    }
    let plates = wheels.iter().any(|wheel| matches!(wheel.rule, Rule::Sweep | Rule::GaveWay | Rule::Forced));
    if plates {
        let (mut stand_ins, mut tree) = (ColliderSet::new(), BroadPhaseBvh::new());
        for wheel in &wheels {
            if let Some((length, normal)) = wheel.given {
                let handle = stand_ins.insert(plate(&wheel.hung, length, normal));
                tree.set_aabb(&physics.integration_parameters, handle, stand_ins[handle].compute_aabb());
            }
        }
        let queries = tree.as_query_pipeline_mut(
            physics.narrow_phase.query_dispatcher(),
            &mut physics.bodies,
            &mut stand_ins,
            QueryFilter::new(),
        );
        vehicle.controller.update_vehicle(DT, queries);
    } else {
        let queries = physics.broad_phase.as_query_pipeline_mut(
            physics.narrow_phase.query_dispatcher(),
            &mut physics.bodies,
            &mut physics.colliders,
            QueryFilter::new().exclude_rigid_body(car),
        );
        vehicle.controller.update_vehicle(DT, queries);
    }
    let gravity = physics.gravity;
    let body = &mut physics.bodies[car];
    // Step 7.
    let normals = matches!(setting.line, Line::W2n | Line::W3) && setting.step_seven;
    for (wheel, library) in wheels.iter_mut().zip(vehicle.controller.wheels()) {
        if normals && matches!(wheel.rule, Rule::Sweep | Rule::GaveWay) {
            let info = library.raycast_info();
            let push = library.wheel_suspension_force.min(library.max_suspension_force) * DT;
            wheel.torque = (centre_plane_point(wheel) - info.contact_point_ws).cross(info.contact_normal_ws * push);
            body.apply_torque_impulse(wheel.torque, true);
        }
    }
    // Step 8.
    for (wheel, library) in wheels.iter_mut().zip(vehicle.controller.wheels()) {
        if let (Some(face), Some(sweep)) = (&mut wheel.face, wheel.met.sweep) {
            let cap = library.max_suspension_force * DT;
            let speed = (body.velocity_at_point(sweep.p) + gravity * DT).dot(sweep.n);
            let wanted = (-speed).max(0.0) / face.w;
            face.impulse = wanted.min(cap);
            face.capped = wanted > cap;
            body.apply_impulse_at_point(sweep.n * face.impulse, sweep.p, true);
            face.left = (-(body.velocity_at_point(sweep.p) + gravity * DT).dot(sweep.n)).max(0.0);
        }
    }
    // Step 9, as the copy's own lines.
    for wheel in vehicle.controller.wheels_mut() {
        wheel.rotation = wheel.rotation.rem_euclid(TAU);
    }
    let velocity = body.linvel();
    let drag = velocity * (-0.5 * AIR_DENSITY * params.aero.drag_area_m2 * velocity.length());
    body.apply_impulse(drag * DT, true);
    let rate_after = Some(body.angvel());
    if setting.way != Way::Timed {
        NOTE.set(Some(Note { start, wheels, back: None, plates, rate_after }));
    }
    true
}

/// p_c of 7.2, step 7: the point of the tyre's centre plane nearest the sweep's point.
fn centre_plane_point(wheel: &WheelNote) -> Vector {
    let sweep = wheel.met.sweep.expect("only a wheel that took its sweep's answer is asked");
    nearest_in_centre_plane(&wheel.hung, &sweep)
}

fn nearest_in_centre_plane(wheel: &Hung, sweep: &Sweep) -> Vector {
    sweep.p - wheel.a * (sweep.p - wheel.centre(sweep.s)).dot(wheel.a)
}

/// The stand-in a wheel's ray is to hit at a suspension length, facing along a normal (7.2, step 6).
fn plate(wheel: &Hung, length: f32, normal: Vector) -> ColliderBuilder {
    let top = wheel.hp + wheel.d * (length + wheel.radius);
    ColliderBuilder::cuboid(PLATE.0, PLATE.1, PLATE.0)
        .position(Pose::from_parts(top - normal * PLATE.1, from_y_to(normal)))
}

/// A tick that is today's: the copy's own lines run it. A recorded run calls them from here, to read what follows them.
fn todays(
    vehicle: &mut Vehicle,
    params: &VehicleParams,
    physics: &mut PhysicsWorld,
    start: Motion,
    wheels: Vec<WheelNote>,
    back: Option<Back>,
) -> bool {
    let setting = SETTING.get();
    if setting.way == Way::Timed {
        return false;
    }
    let mut note = Note { start, wheels, back, plates: false, rate_after: None };
    let recorded = setting.way == Way::Recorded;
    if recorded {
        for wheel in note.wheels.iter_mut().filter(|wheel| !wheel.met.looked) {
            wheel.met.ray = own_ray(&wheel.hung, physics, Some(vehicle.chassis)); // for the record only
        }
        SETTING.set(Setting { inside: true, ..setting });
        vehicle.update(params, physics);
        SETTING.set(setting);
        note.rate_after = Some(physics.bodies[vehicle.chassis].angvel());
    }
    NOTE.set(Some(note));
    recorded
}

// ------------------------------------------------------------------- the reference for the sweep (README.md, "Added")

/// A vector in double precision.
type Wide = [f64; 3];

fn wide(v: Vector) -> Wide {
    [v.x as f64, v.y as f64, v.z as f64]
}

fn narrow(v: Wide) -> Vector {
    Vector::new(v[0] as f32, v[1] as f32, v[2] as f32)
}

fn dot(a: Wide, b: Wide) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// a × p + b × q.
fn mix(a: Wide, p: f64, b: Wide, q: f64) -> Wide {
    [a[0] * p + b[0] * q, a[1] * p + b[1] * q, a[2] * p + b[2] * q]
}

/// A raised box in double precision: its centre, its axes and its half sides.
struct WideBox {
    centre: Wide,
    axes: [Wide; 3],
    half: Wide,
}

impl WideBox {
    fn of(collider: &Collider) -> WideBox {
        let pose = collider.position();
        let half = collider.shape().as_cuboid().expect("every raised solid is a box").half_extents;
        WideBox {
            centre: wide(pose.translation),
            axes: [Vector::X, Vector::Y, Vector::Z].map(|axis| wide(pose.rotation * axis)),
            half: wide(half),
        }
    }

    /// The first contact of a wheel that comes down its suspension's line: the length, and the normal. No contact is
    /// an infinite length.
    fn first_contact(&self, wheel: &Hung) -> (f64, Wide) {
        let (hp, d, a) = (wide(wheel.hp), wide(wheel.d), wide(wheel.a));
        let (w, r) = (wheel.half_width as f64, wheel.radius as f64);
        let mut best = (f64::NEG_INFINITY, self.axes[1]);
        for (axis, sign) in [(0, 1.0), (0, -1.0), (2, 1.0), (2, -1.0)] {
            let bound = |angle: f64| {
                let (sin, cos) = angle.to_radians().sin_cos();
                let n = mix(self.axes[1], cos, self.axes[axis], sin * sign);
                let across = dot(n, a);
                let reach = w * across.abs() + r * (1.0 - across * across).max(0.0).sqrt();
                let gap = dot(n, mix(hp, 1.0, self.centre, -1.0)) - (self.half[1] * cos + self.half[axis] * sin) - reach;
                let toward = -dot(n, d);
                let s = if toward > 1e-9 {
                    gap / toward
                } else if gap + r * toward > 0.0 {
                    f64::INFINITY // the wheel starts beyond the box along n and never comes nearer
                } else {
                    f64::NEG_INFINITY
                };
                (s, n)
            };
            let top = (0..=360).map(|k| k as f64 * 0.25).max_by(|p, q| bound(*p).0.total_cmp(&bound(*q).0)).unwrap();
            let (mut low, mut high) = ((top - 0.25).max(0.0), (top + 0.25).min(90.0));
            for _ in 0..80 {
                let (p, q) = (low + (high - low) / 3.0, high - (high - low) / 3.0);
                if bound(p).0 < bound(q).0 { low = p } else { high = q }
            }
            for found in [bound(top), bound((low + high) / 2.0)] {
                if found.0 > best.0 {
                    best = found;
                }
            }
        }
        best
    }

    /// The same as a game would find it: for each of the box's two level axes, a golden section over the directions from
    /// one face over the top to the face opposite.
    fn quick_contact(&self, wheel: &Hung) -> (f64, Wide) {
        use std::f64::consts::FRAC_PI_2;
        const RATIO: f64 = 0.618_033_988_749_894_9;
        let (hp, d, a) = (wide(wheel.hp), wide(wheel.d), wide(wheel.a));
        let (w, r) = (wheel.half_width as f64, wheel.radius as f64);
        let from = mix(hp, 1.0, self.centre, -1.0);
        let mut best = (f64::NEG_INFINITY, self.axes[1]);
        for axis in [0, 2] {
            let of = |v: Wide| (dot(self.axes[1], v), dot(self.axes[axis], v));
            let ((up_a, out_a), (up_d, out_d), (up_p, out_p)) = (of(a), of(d), of(from));
            let bound = |angle: f64| {
                let (sin, cos) = angle.sin_cos();
                let across = up_a * cos + out_a * sin;
                let reach = w * across.abs() + r * (1.0 - across * across).max(0.0).sqrt();
                let gap = up_p * cos + out_p * sin - (self.half[1] * cos + self.half[axis] * sin.abs()) - reach;
                let toward = -(up_d * cos + out_d * sin);
                if toward > 1e-9 {
                    gap / toward
                } else if gap + r * toward > 0.0 {
                    f64::INFINITY
                } else {
                    f64::NEG_INFINITY
                }
            };
            let (mut low, mut high) = (-FRAC_PI_2, FRAC_PI_2);
            let (mut p, mut q) = (high - RATIO * (high - low), low + RATIO * (high - low));
            let (mut at_p, mut at_q) = (bound(p), bound(q));
            for _ in 0..40 {
                if at_p < at_q {
                    (low, p, at_p) = (p, q, at_q);
                    q = low + RATIO * (high - low);
                    at_q = bound(q);
                } else {
                    (high, q, at_q) = (q, p, at_p);
                    p = high - RATIO * (high - low);
                    at_p = bound(p);
                }
            }
            let (s, angle) = if at_p > at_q { (at_p, p) } else { (at_q, q) };
            if s > best.0 {
                best = (s, mix(self.axes[1], angle.cos(), self.axes[axis], angle.sin()));
            }
        }
        best
    }

    /// The same by plain points: the least length at which a point of the tread enters the box. 21 circles across the
    /// tyre's width, with a point in each of the given directions.
    fn by_points(&self, wheel: &Hung, circle: &[(f64, f64)]) -> f64 {
        let (hp, d, a) = (wide(wheel.hp), wide(wheel.d), wide(wheel.a));
        let up = mix([0.0, 1.0, 0.0], 1.0, a, -a[1]);
        let up = mix(up, 1.0 / dot(up, up).sqrt(), up, 0.0);
        let ahead = [a[1] * up[2] - a[2] * up[1], a[2] * up[0] - a[0] * up[2], a[0] * up[1] - a[1] * up[0]];
        let along = self.axes.map(|axis| dot(d, axis));
        let mut least = f64::INFINITY;
        for k in 0..=20 {
            let middle = mix(hp, 1.0, a, (k as f64 / 10.0 - 1.0) * wheel.half_width as f64);
            for (sin, cos) in circle {
                let rim = mix(ahead, cos * wheel.radius as f64, up, sin * wheel.radius as f64);
                let from = mix(mix(middle, 1.0, rim, 1.0), 1.0, self.centre, -1.0);
                let (mut enters, mut leaves) = (f64::NEG_INFINITY, f64::INFINITY);
                for axis in 0..3 {
                    let at = dot(from, self.axes[axis]);
                    if along[axis].abs() < 1e-12 {
                        if at.abs() > self.half[axis] {
                            enters = f64::INFINITY;
                        }
                        continue;
                    }
                    let (p, q) = ((-self.half[axis] - at) / along[axis], (self.half[axis] - at) / along[axis]);
                    enters = enters.max(p.min(q));
                    leaves = leaves.min(p.max(q));
                }
                if enters <= leaves {
                    least = least.min(enters);
                }
            }
        }
        least
    }
}

/// Step 2 of 7.2 by the reference.
fn reference_sweep(wheel: &Hung, physics: &PhysicsWorld) -> Option<Sweep> {
    swept(wheel, physics, WideBox::first_contact)
}

/// The same by the quick arithmetic.
fn quick_sweep(wheel: &Hung, physics: &PhysicsWorld) -> Option<Sweep> {
    swept(wheel, physics, WideBox::quick_contact)
}

/// Step 2 of 7.2 by the library's cast, against no more of each box than lies within NEAR of the wheel's hard point.
fn near_sweep(wheel: &Hung, physics: &PhysicsWorld) -> Option<Sweep> {
    const NEAR: f32 = 0.6;
    let shape = Cylinder::new(wheel.half_width, wheel.radius);
    let from = Pose::from_parts(wheel.hp - wheel.d * wheel.radius, from_y_to(wheel.a));
    let options = ShapeCastOptions::with_max_time_of_impact(wheel.rest + wheel.radius);
    let mut found: Option<Sweep> = None;
    for (handle, collider) in physics.colliders.iter() {
        let Some(border) = border_of(collider) else { continue };
        let pose = collider.position();
        let local = pose.rotation.inverse() * (wheel.hp - pose.translation);
        let half = collider.shape().as_cuboid().expect("every raised solid is a box").half_extents;
        let cut = |at: f32, half: f32| {
            let (low, high) = ((at - NEAR).max(-half), (at + NEAR).min(half));
            (low < high).then_some(((low + high) / 2.0, (high - low) / 2.0))
        };
        let (Some((x, half_x)), Some((z, half_z))) = (cut(local.x, half.x), cut(local.z, half.z)) else { continue };
        let part = Cuboid::new(Vector::new(half_x, half.y, half_z));
        let place = Pose::from_parts(pose.translation + pose.rotation * Vector::new(x, 0.0, z), pose.rotation);
        let Ok(Some(hit)) = cast_shapes(&place, Vector::ZERO, &part, &from, wheel.d, &shape, options) else { continue };
        let hit = hit.transform1_by(&place);
        let s = hit.time_of_impact - wheel.radius;
        if found.is_none_or(|best| s < best.s) {
            found = Some(Sweep {
                s,
                p: hit.witness1,
                n: hit.normal1,
                collider: handle,
                border,
                counts: hit.normal1.dot(-wheel.d) > LEAST_UP,
                in_touch: hit.time_of_impact <= 0.0,
            });
        }
    }
    found
}

fn swept(wheel: &Hung, physics: &PhysicsWorld, contact: fn(&WideBox, &Hung) -> (f64, Wide)) -> Option<Sweep> {
    let mut found: Option<(f64, Wide, ColliderHandle, Border)> = None;
    for (handle, collider) in physics.colliders.iter() {
        let Some(border) = border_of(collider) else { continue };
        // A box a metre or more to the side of the wheel is out of its reach.
        let pose = collider.position();
        let local = pose.rotation.inverse() * (wheel.hp - pose.translation);
        let half = collider.shape().as_cuboid().expect("every raised solid is a box").half_extents;
        if local.x.abs() > half.x + 1.0 || local.z.abs() > half.z + 1.0 {
            continue;
        }
        let (s, n) = contact(&WideBox::of(collider), wheel);
        if s <= wheel.rest as f64 && found.is_none_or(|(least, ..)| s < least) {
            found = Some((s, n, handle, border));
        }
    }
    let (s, n, collider, border) = found?;
    let a = wide(wheel.a);
    let across = dot(n, a);
    let radial = mix(n, 1.0, a, -across);
    let side = if across.abs() < 1e-6 { 0.0 } else { across.signum() };
    let centre = mix(wide(wheel.hp), 1.0, wide(wheel.d), s);
    let on_tread = mix(centre, 1.0, radial, -(wheel.radius as f64) / dot(radial, radial).sqrt());
    let p = narrow(mix(on_tread, 1.0, a, -side * wheel.half_width as f64));
    let n = narrow(n);
    let start = -wheel.radius as f64;
    Some(Sweep {
        s: s.max(start) as f32,
        p,
        n,
        collider,
        border,
        counts: n.dot(-wheel.d) > LEAST_UP,
        in_touch: s <= start,
    })
}

// ------------------------------------------------------------------------------- a run and what it records (6.3)

const SEDAN: &str = include_str!("../../../../data/vehicles/sedan.toml");
const RULES: &str = include_str!("../../../../data/rules/presets/default.toml");
const FREE: &str = include_str!("../../../../data/exercises/free.toml");
const SLALOM: &str = include_str!("../../../../data/exercises/slalom.toml");
const DISTRICT: &str = include_str!("../../../../data/worlds/district.toml");
const DISTRICT_EXERCISE: &str = include_str!("../../../../data/exercises/district.toml");
const TRAFFIC: &str = include_str!("../../../../data/traffic/default.toml");
const PROFILE: &str = include_str!("../../../../data/rules/countries/generic-right.toml");
/// The seed of every run, the traffic's too.
const SEED: u64 = 11;
/// Ticks a car settles with the brake before a run.
const SETTLE: usize = 120;
/// What the car stands at: each wheel's suspension length on level ground.
const STANDING: f32 = 0.13;

fn sedan() -> VehicleParams {
    VehicleParams::from_toml(SEDAN).unwrap()
}

/// What the program itself knows of the sedan, for its plain arithmetic.
#[derive(Clone)]
struct Car {
    mass: f32,
    inertia: Vector,
    stiffness: f32,
    radius: f32,
    half_width: f32,
    hard_points: Vec<Vector>,
    rests: Vec<f32>,
    body_centre: Vector,
    body_half: Vector,
}

impl Car {
    fn sedan() -> Car {
        let params = sedan();
        let (body_centre, body_half) = body_box_vectors(&params);
        let full = body_half * 2.0;
        let mass = params.body.mass_kg;
        let suspensions: Vec<_> = (0..4).map(|index| wheel_suspension(&params, index)).collect();
        Car {
            mass,
            inertia: Vector::new(
                mass / 12.0 * (full.y * full.y + full.z * full.z),
                mass / 12.0 * (full.x * full.x + full.z * full.z),
                mass / 12.0 * (full.x * full.x + full.y * full.y),
            ),
            stiffness: params.suspension.stiffness_n_per_m,
            radius: params.wheels.radius_m,
            half_width: params.wheels.width_m / 2.0,
            hard_points: suspensions.iter().map(|s| s.hard_point).collect(),
            rests: suspensions.iter().map(|s| s.rest_length).collect(),
            body_centre,
            body_half,
        }
    }

    /// The middle of the body's front lower edge, in the car's frame.
    fn front(&self) -> Vector {
        self.body_centre - Vector::new(0.0, self.body_half.y, self.body_half.z)
    }

    /// The energy of turning, J.
    fn turning(&self, motion: &Motion) -> f64 {
        let w = motion.pose.rotation.inverse() * motion.w;
        0.5 * (self.inertia.x as f64 * (w.x as f64).powi(2)
            + self.inertia.y as f64 * (w.y as f64).powi(2)
            + self.inertia.z as f64 * (w.z as f64).powi(2))
    }

    /// The body's change of turning rate for an angular impulse, by the car's own figures.
    fn turned_by(&self, pose: &Pose, impulse: Vector) -> Vector {
        pose.rotation * ((pose.rotation.inverse() * impulse) / self.inertia)
    }
}

/// A wheel as the library left it after the vehicle's update.
#[derive(Clone, Copy, Debug)]
struct After {
    length: f32,
    contact: bool,
    force: f32,
    /// The suspension's impulse as it was applied, N s.
    push: f32,
    q: Vector,
    n: Vector,
    axle: Vector,
    least: f32,
    most: f32,
}

struct Tick {
    note: Option<Note>,
    wheels: Vec<After>,
    /// The body after the tick.
    end: Motion,
    hash: u64,
    /// The body's box is in contact with raised ground.
    touched: bool,
    finite: bool,
}

/// One tick of a run, and its record.
fn step(sim: &mut Sim, input: Input) -> Tick {
    NOTE.set(None);
    sim.step(input);
    let (vehicle, physics) = (&sim.state.vehicle, &sim.state.physics);
    let body = &physics.bodies[vehicle.chassis];
    let wheels: Vec<After> = vehicle
        .controller
        .wheels()
        .iter()
        .map(|wheel| {
            let info = wheel.raycast_info();
            After {
                length: info.suspension_length,
                contact: info.is_in_contact,
                force: wheel.wheel_suspension_force,
                push: wheel.wheel_suspension_force.min(wheel.max_suspension_force) * DT,
                q: info.contact_point_ws,
                n: info.contact_normal_ws,
                axle: wheel.axle(),
                least: wheel.suspension_rest_length - wheel.max_suspension_travel,
                most: wheel.suspension_rest_length + wheel.max_suspension_travel,
            }
        })
        .collect();
    let own = body.colliders()[0];
    let touched = physics.contact_pairs_with(own).any(|pair| {
        let other = if pair.collider1 == own { pair.collider2 } else { pair.collider1 };
        pair.has_any_active_contact() && border_of(&physics.colliders[other]).is_some()
    });
    let end = Motion::of(body);
    let finite = end.is_finite()
        && wheels.iter().all(|w| w.length.is_finite() && w.force.is_finite() && w.q.is_finite() && w.n.is_finite());
    Tick { note: NOTE.take(), wheels, end, hash: sim.state_hash(), touched, finite }
}

/// The lowest point of a wheel's circle in the tyre's centre plane.
fn lowest(centre: Vector, axle: Vector, radius: f32) -> Vector {
    centre + (axle * axle.y - Vector::Y).normalize() * radius
}

struct Run {
    name: String,
    line: Line,
    car: Car,
    solids: Vec<Solid>,
    /// The face plane across the path (z) of a Block met square or of a Top's far edge.
    face_z: f32,
    /// A Side's face plane (x) and its height.
    side: Option<(f32, f32)>,
    began: Motion,
    ticks: Vec<Tick>,
    snapshot: Vec<u8>,
    marked: bool,
    step_seven: bool,
    /// K0-8: what was read, what is written, and whether they agree.
    start: String,
    start_ok: bool,
}

impl Run {
    fn len(&self) -> usize {
        self.ticks.len()
    }

    /// The body as tick t's update found it; for t past the last tick, as the run ended.
    fn at(&self, t: usize) -> &Motion {
        match self.ticks.get(t) {
            Some(Tick { note: Some(note), .. }) => &note.start,
            _ if t == 0 => &self.began,
            _ => &self.ticks[t - 1].end,
        }
    }

    fn note(&self, t: usize, wheel: usize) -> &WheelNote {
        &self.ticks[t].note.as_ref().expect("a run under an option notes every tick").wheels[wheel]
    }

    fn after(&self, t: usize, wheel: usize) -> &After {
        &self.ticks[t].wheels[wheel]
    }

    fn wheels(&self) -> usize {
        self.car.hard_points.len()
    }

    /// The wheel's centre, at the length the tick's update gave.
    fn centre(&self, t: usize, wheel: usize) -> Vector {
        self.note(t, wheel).hung.centre(self.after(t, wheel).length)
    }

    fn foot(&self, t: usize, wheel: usize) -> Vector {
        lowest(self.centre(t, wheel), self.note(t, wheel).hung.a, self.car.radius)
    }

    fn g(&self, t: usize, wheel: usize) -> f32 {
        self.foot(t, wheel).y
    }

    /// The lift asked: the height of the lowest point of the wheel placed at the answering contact.
    fn lift_asked(&self, t: usize, wheel: usize) -> Option<f32> {
        let note = self.note(t, wheel);
        note.asked().map(|s| lowest(note.hung.centre(s), note.hung.a, self.car.radius).y)
    }

    fn stands(&self, t: usize, wheel: usize) -> bool {
        let foot = self.foot(t, wheel);
        self.solids.iter().any(|solid| solid.inside(foot) >= 0.0 && foot.y >= solid.top() - 0.01)
    }

    /// The middle of the two front wheels' centres.
    fn axle(&self, t: usize) -> Vector {
        (self.centre(t, 0) + self.centre(t, 1)) * 0.5
    }

    fn first_touch(&self) -> Option<usize> {
        (0..self.len()).find(|&t| {
            (0..self.wheels()).any(|wheel| {
                let note = self.note(t, wheel);
                let ray = note.met.ray.map_or(note.hung.rest, |ray| ray.s);
                note.met.sweep.is_some_and(|sweep| sweep.counts && ray - sweep.s > 0.001)
            })
        })
    }

    fn body_contact(&self) -> Option<usize> {
        self.ticks.iter().position(|tick| tick.touched)
    }

    /// The mechanical energy at tick t's start, J.
    fn energy(&self, t: usize) -> f64 {
        let at = self.at(t);
        let spring: f64 = (0..self.wheels())
            .map(|wheel| 0.5 * self.car.stiffness as f64 * ((self.car.rests[wheel] - self.after(t, wheel).length) as f64).powi(2))
            .sum();
        let moving = 0.5 * self.car.mass as f64 * at.v.length_squared() as f64;
        moving + self.car.turning(at) + self.car.mass as f64 * GRAVITY as f64 * at.pose.translation.y as f64 + spring
    }

    /// The same with the speed and the turning rate halfway between the tick's start and the next one's.
    fn energy_halfway(&self, t: usize) -> f64 {
        let (at, next) = (self.at(t), self.at(t + 1));
        let half = Motion { pose: at.pose, v: (at.v + next.v) * 0.5, w: (at.w + next.w) * 0.5 };
        let moving = |m: &Motion| 0.5 * self.car.mass as f64 * m.v.length_squared() as f64 + self.car.turning(m);
        self.energy(t) - moving(at) + moving(&half)
    }

    /// The largest rise of the energy over its value at tick `from`, over the ticks after it.
    fn rise(&self, from: usize) -> f64 {
        let first = self.energy(from);
        (from + 1..self.len()).map(|t| self.energy(t) - first).fold(0.0, f64::max)
    }

    /// The larger distance beyond the Side's face of the two points where the rim of the tyre's outer side is at the
    /// kerb's height; nothing while the rim is above that height.
    fn overlap(&self, t: usize, wheel: usize) -> Option<f32> {
        let (face, height) = self.side.expect("only a Side run has an overlap");
        let hung = &self.note(t, wheel).hung;
        let outer = self.centre(t, wheel) + hung.a * hung.half_width;
        let along = Vector::Y.cross(hung.a).normalize();
        let up = hung.a.cross(along);
        let sin = (height - outer.y) / (hung.radius * up.y);
        (sin.abs() <= 1.0).then(|| {
            let cos = (1.0 - sin * sin).sqrt();
            let [one, other] = [cos, -cos].map(|cos| (outer + (along * cos + up * sin) * hung.radius).x - face);
            one.max(other)
        })
    }

    /// The largest overlap of the right wheels.
    fn worst_overlap(&self) -> Option<f32> {
        (0..self.len()).flat_map(|t| [self.overlap(t, 1), self.overlap(t, 3)]).flatten().reduce(f32::max)
    }

    /// The body's velocity at the right front hard point toward +x, the side a Side stands on.
    fn toward_side(&self, t: usize) -> f32 {
        let (at, hp) = (self.at(t), self.note(t, 1).hung.hp);
        (at.v + at.w.cross(hp - at.pose.translation)).x
    }

    fn speeds(&self) -> impl Iterator<Item = f32> + '_ {
        (0..=self.len()).map(|t| self.at(t).speed())
    }

    /// The largest change of the body's velocity in one tick.
    fn jolt(&self) -> f32 {
        (0..self.len()).map(|t| (self.at(t + 1).v - self.at(t).v).length()).fold(0.0, f32::max)
    }

    fn extremes(&self, what: fn(&Motion) -> f32) -> (f32, f32) {
        (0..=self.len()).map(|t| what(self.at(t))).fold((f32::MAX, f32::MIN), |(low, high), x| (low.min(x), high.max(x)))
    }

    /// The first tick from which the front axle is at least `past` beyond the face plane.
    fn passes(&self, past: f32) -> Option<usize> {
        (0..self.len()).find(|&t| self.face_z - self.axle(t).z >= past)
    }

    /// The first tick in which every one of the wheels stands on the kerb.
    fn stood(&self, wheels: &[usize]) -> Option<usize> {
        (0..self.len()).find(|&t| wheels.iter().all(|&wheel| self.stands(t, wheel)))
    }

    /// Ticks in which any of the wheels stands on the kerb.
    fn standing_ticks(&self, wheels: &[usize]) -> usize {
        (0..self.len()).filter(|&t| wheels.iter().any(|&wheel| self.stands(t, wheel))).count()
    }

    fn highest(&self, wheels: &[usize]) -> f32 {
        (0..self.len()).flat_map(|t| wheels.iter().map(move |&w| (t, w))).map(|(t, w)| self.g(t, w)).fold(f32::MIN, f32::max)
    }

    fn answered(&self, t: usize) -> bool {
        (0..self.wheels()).any(|wheel| self.note(t, wheel).met.answers)
    }

    fn facts(&self, t: usize) -> Vec<(Option<Border>, Option<Border>)> {
        (0..self.wheels()).map(|wheel| self.note(t, wheel).fact.borders()).collect()
    }

    fn has_edge(&self, t: usize, wheel: usize) -> bool {
        self.note(t, wheel).fact.edge.is_some()
    }

    fn has_standing(&self, t: usize, wheel: usize) -> bool {
        self.note(t, wheel).fact.standing.is_some()
    }

    /// A run's head (6.3).
    fn head(&self) -> String {
        let option = |t: Option<usize>, none: &str| t.map_or(none.to_string(), |t| format!("tick {t}"));
        let touch = match self.line {
            Line::Today => "-".to_string(),
            _ => option(self.first_touch(), "no touch"),
        };
        let (low, high) = self.extremes(Motion::pitch);
        let (left, right) = self.extremes(Motion::roll);
        format!(
            "run  {:<26} {:<5} {}| touch {touch} | {} | pitch {low:.2} {high:.2} roll {left:.2} {right:.2}",
            self.name,
            format!("{}{}", self.line.name(), if self.step_seven { "" } else { " -7" }),
            self.start,
            option(self.body_contact(), "no body contact").replace("tick", "body at"),
        )
    }
}

// ------------------------------------------------------------------------------------------------ the course (6.2)

/// A raised box, its near face turned to +z before it is turned about the vertical.
#[derive(Clone, Copy, Debug)]
struct Solid {
    centre: Vector,
    half: Vector,
    /// About the vertical, radians.
    turn: f32,
    border: Border,
}

const ONE: Border = Border { source: 1, number: 1 };

impl Solid {
    fn new(x: (f32, f32), height: f32, z: (f32, f32)) -> Solid {
        Solid {
            centre: Vector::new((x.0 + x.1) / 2.0, height / 2.0, (z.0 + z.1) / 2.0),
            half: Vector::new((x.1 - x.0) / 2.0, height / 2.0, (z.1 - z.0) / 2.0),
            turn: 0.0,
            border: ONE,
        }
    }

    fn top(&self) -> f32 {
        self.centre.y + self.half.y
    }

    fn rotation(&self) -> Rotation {
        let (sin, cos) = fmath::sin_cos(self.turn / 2.0);
        Rotation::from_xyzw(0.0, sin, 0.0, cos)
    }

    /// How far a point lies inside the top's outline; below zero, how far outside it.
    fn inside(&self, point: Vector) -> f32 {
        let local = self.rotation().inverse() * (point - self.centre);
        let (x, z) = (local.x.abs() - self.half.x, local.z.abs() - self.half.z);
        if x <= 0.0 && z <= 0.0 { -x.max(z) } else { -(x.max(0.0).powi(2) + z.max(0.0).powi(2)).sqrt() }
    }

    fn collider(&self) -> ColliderBuilder {
        ColliderBuilder::cuboid(self.half.x, self.half.y, self.half.z)
            .position(Pose::from_parts(self.centre, self.rotation()))
            .friction(1.0)
            .user_data(mark_of(self.border))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SlabBody {
    Kinematic,
    Dynamic,
    Fixed,
}

/// A point of the car that a fixture puts somewhere.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Point {
    Centre,
    RightFront,
    FrontAxle,
    BodyFront,
}

impl Point {
    /// In the car's frame, the front wheels at the given lengths.
    fn local(self, car: &Car, lengths: [f32; 2]) -> Vector {
        let wheel = |index: usize| car.hard_points[index] - Vector::Y * lengths[index];
        match self {
            Point::Centre => Vector::ZERO,
            Point::RightFront => wheel(1),
            Point::FrontAxle => (wheel(0) + wheel(1)) * 0.5,
            Point::BodyFront => car.front(),
        }
    }
}

/// What is done to the settled car between two ticks, before the run's first tick.
#[derive(Clone, Copy, Debug)]
enum Then {
    /// Its place and heading are set to the start's and it is given a speed, along its heading and to its right, m/s.
    Set { ahead: f32, right: f32 },
    /// F4, F5, IC5: it is moved straight sideways until the forward rim point of its right front wheel, at the kerb's
    /// height, is so far beyond the Side's face, and given a speed straight away from the face, m/s.
    Rim { beyond: f32, away: Option<f32> },
    /// MG1, MG2: it is moved along its path until its front axle is at this z, and the slab is given its speed.
    Along { z: f32 },
    Nothing,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Pedals {
    Coast,
    Press,
    Brake,
    /// The brake, and full lock to the right.
    BrakeAtLock,
    /// Held at a speed in km/h: accelerator 0.3 below it, none above.
    Held(f32),
    /// Held, at full lock to the right.
    Turning(f32),
    /// Held, steering back toward x = 0.
    Row(f32),
    /// The scripted drive of sim-core's tests/determinism.rs.
    Script,
    /// Accelerator 0.3 and nothing else.
    Straight,
    /// The drive of sim-core's tests/traffic_replay.rs.
    District,
}

/// The distance a run's fixture names (K0-8), m.
#[derive(Clone, Copy, Debug)]
enum Named {
    Nothing,
    /// From the right front wheel's centre, along the path, to the near face.
    WheelToFace(f32),
    AxleToFace(f32),
    BodyToFace(f32),
    /// From the front axle to a Top's far edge.
    AxleToFarEdge(f32),
    /// From the nearest corner of the right front wheel's footprint to the Side's face.
    CornerToSide(f32),
    TyresToSide(f32),
    /// The right front wheel's forward rim point beyond the Side's face.
    RimBeyondSide(f32),
    /// The body's centre is to stand here (x, z).
    Centre(f32, f32),
}

#[derive(Clone)]
enum World {
    /// The free exercise, the car settled and put in its place.
    Course,
    /// An exercise's own start, driven from P to D and off.
    Exercise(&'static str),
    /// The district with the shipped traffic.
    District(Arc<RoadMap>),
}

#[derive(Clone)]
struct Manoeuvre {
    name: String,
    world: World,
    solids: Vec<Solid>,
    slab: Option<(SlabBody, f32)>,
    /// Where a point of the car is put, and the car's heading in degrees.
    point: Point,
    x: f32,
    z: f32,
    heading: f32,
    raise: f32,
    then: Then,
    pedals: Pedals,
    ticks: usize,
    named: Named,
    face_z: f32,
    side: Option<(f32, f32)>,
    /// A run of a gate or of a behaviour mark (U1).
    marked: bool,
}

const KMH_15: f32 = 15.0;
/// The near face of a Block: the right front wheel's centre stands at (0.78, −1.08), 0.6 m before it.
const WHEEL_AT: (f32, f32) = (0.78, -1.08);
const FACE: f32 = -1.68;

impl Manoeuvre {
    fn new(name: impl Into<String>) -> Manoeuvre {
        Manoeuvre {
            name: name.into(),
            world: World::Course,
            solids: Vec::new(),
            slab: None,
            point: Point::Centre,
            x: 0.0,
            z: 0.0,
            heading: 0.0,
            raise: 0.0,
            then: Then::Set { ahead: 0.0, right: 0.0 },
            pedals: Pedals::Coast,
            ticks: 300,
            named: Named::Nothing,
            face_z: FACE,
            side: None,
            marked: true,
        }
    }

    fn kmh(mut self, kmh: f32) -> Manoeuvre {
        self.then = Then::Set { ahead: kmh * KMH, right: 0.0 };
        self
    }

    fn ticks(mut self, ticks: usize) -> Manoeuvre {
        self.ticks = ticks;
        self
    }

    fn pedals(mut self, pedals: Pedals) -> Manoeuvre {
        self.pedals = pedals;
        self
    }

    /// A run that is recorded only.
    fn recorded(mut self) -> Manoeuvre {
        self.marked = false;
        self
    }

    /// Block(h, φ), the right front wheel's centre 0.6 m before its face.
    fn block(name: impl Into<String>, h: f32, angle: f32) -> Manoeuvre {
        let (sin, cos) = fmath::sin_cos(angle * DEGREE);
        let face = Vector::new(WHEEL_AT.0, h / 2.0, FACE);
        let solid = Solid {
            centre: face + Vector::new(cos, 0.0, -sin) * 20.0,
            half: Vector::new(20.0, h / 2.0, 20.0),
            turn: (angle - 90.0) * DEGREE,
            border: ONE,
        };
        Manoeuvre {
            solids: vec![solid],
            point: Point::RightFront,
            x: WHEEL_AT.0,
            z: WHEEL_AT.1,
            named: Named::WheelToFace(0.6),
            ..Manoeuvre::new(name)
        }
    }

    /// The same block met square, the body's front so far before its face.
    fn block_from_body(name: impl Into<String>, h: f32, before: f32) -> Manoeuvre {
        Manoeuvre {
            point: Point::BodyFront,
            x: 0.0,
            z: FACE + before,
            named: Named::BodyToFace(before),
            ..Manoeuvre::block(name, h, 90.0)
        }
    }

    /// Side(h), the car heading toward it, the nearest corner of the right front wheel's footprint `gap` before its face.
    fn side(name: impl Into<String>, h: f32, heading: f32, gap: f32) -> Manoeuvre {
        let (sin, cos) = fmath::sin_cos(heading * DEGREE);
        let wheel = (0.78 * cos + 1.08 * sin, 0.78 * sin - 1.08 * cos);
        let face = wheel.0 + 0.105 * cos + 0.32 * sin + gap;
        Manoeuvre {
            solids: vec![Solid::new((face, face + 4.0), h, (-100.0, 20.0))],
            point: Point::RightFront,
            x: wheel.0,
            z: wheel.1,
            heading,
            ticks: 240,
            named: Named::CornerToSide(gap),
            side: Some((face, h)),
            ..Manoeuvre::new(name)
        }
    }

    /// Strip(h, d), its near face so far before the front axle; h = 0 is the same drive with no strip.
    fn strip(name: impl Into<String>, h: f32, d: f32, before: f32) -> Manoeuvre {
        let near = WHEEL_AT.1 - before;
        let solids = if h > 0.0 { vec![Solid::new((-20.0, 20.0), h, (near - d, near))] } else { Vec::new() };
        Manoeuvre {
            named: if h > 0.0 { Named::AxleToFace(before) } else { Named::Nothing },
            solids,
            point: Point::FrontAxle,
            z: WHEEL_AT.1,
            ticks: 90,
            face_z: near,
            ..Manoeuvre::new(name)
        }
    }

    /// Top(h): standing on a box whose far edge is 3 m ahead of the front axle.
    fn top(name: impl Into<String>, h: f32) -> Manoeuvre {
        let edge = WHEEL_AT.1 - 3.0;
        Manoeuvre {
            solids: vec![Solid::new((-20.0, 20.0), h, (edge, edge + 40.0))],
            point: Point::FrontAxle,
            z: WHEEL_AT.1,
            raise: h,
            ticks: 240,
            named: Named::AxleToFarEdge(3.0),
            face_z: edge,
            ..Manoeuvre::new(name)
        }
    }

    /// The Row drive of C2 over the given boxes.
    fn row(name: impl Into<String>, solids: Vec<Solid>) -> Manoeuvre {
        Manoeuvre {
            solids,
            z: 450.0,
            ticks: 1200,
            pedals: Pedals::Row(10.0),
            named: Named::Centre(0.0, 450.0),
            ..Manoeuvre::new(name).kmh(10.0)
        }
    }

    /// An exercise's own drive from P to D and off.
    fn exercise(name: impl Into<String>, text: &'static str, pedals: Pedals, ticks: usize) -> Manoeuvre {
        Manoeuvre { world: World::Exercise(text), pedals, ticks, then: Then::Nothing, ..Manoeuvre::new(name) }
    }

    /// The simulation before its first tick, with the run's raised ground.
    fn sim(&self) -> (Sim, Option<RigidBodyHandle>) {
        let car = Car::sedan();
        let nominal = self.point.local(&car, [STANDING; 2]);
        let (sin, cos) = fmath::sin_cos(self.heading * DEGREE);
        let (x, z) = (self.x - nominal.x * cos + nominal.z * sin, self.z - nominal.x * sin - nominal.z * cos);
        let heading = self.heading;
        let start = format!(
            "key = \"free\"\nspeed_limit_kmh = 50.0\n\
             start = {{ x_m = {x:?}, z_m = {z:?}, heading_deg = {heading:?} }}\ngoal = \"free\"\ntraffic = \"none\"\n"
        );
        let (exercise, map) = match &self.world {
            World::Course => (start.as_str(), None),
            World::Exercise(text) => (*text, None),
            World::District(map) => (DISTRICT_EXERCISE, Some(map)),
        };
        let world = map.map(|map| {
            let mut world = WorldConfig::new(map, Profile::from_toml(PROFILE).unwrap());
            world.traffic = Some(TrafficSetup { config: TrafficConfig::from_toml(TRAFFIC).unwrap(), seed: SEED });
            world
        });
        let config = SimConfig {
            vehicle: sedan(),
            exercise: Exercise::from_toml(exercise).unwrap(),
            rules: Rules::from_toml(RULES).unwrap(),
            world,
        };
        let mut sim = Sim::new_on(config, SEED, map.cloned()).unwrap();
        let physics = &mut sim.state.physics;
        for solid in &self.solids {
            physics.insert_collider(solid.collider(), None);
        }
        let slab = self.slab.map(|(kind, z)| {
            let body = match kind {
                SlabBody::Kinematic => RigidBodyBuilder::kinematic_velocity_based(),
                SlabBody::Dynamic => RigidBodyBuilder::dynamic(),
                SlabBody::Fixed => RigidBodyBuilder::fixed(),
            };
            let slab = ColliderBuilder::cuboid(1.5, 0.01, 1.5)
                .mass(500.0)
                .friction(0.0)
                .friction_combine_rule(CoefficientCombineRule::Min);
            physics.insert(body.translation(Vector::new(0.0, 0.01, z)), slab).0
        });
        if !self.solids.is_empty() || slab.is_some() {
            physics.detect_collisions(&(), &());
        }
        if self.raise > 0.0 {
            let body = &mut physics.bodies[sim.state.vehicle.chassis];
            let mut pose = *body.position();
            pose.translation.y += self.raise;
            body.set_position(pose, true);
        }
        (sim, slab)
    }

    /// The simulation as the run's first tick finds it.
    fn begin(&self) -> Sim {
        let (mut sim, slab) = self.sim();
        if let World::District(_) = self.world {
            return sim;
        }
        sim.step(Input { brake: PEDAL_FULL, presses: Presses::DRIVE, ..Input::default() });
        if let World::Exercise(_) = self.world {
            return sim;
        }
        for _ in 0..SETTLE {
            sim.step(Input::from_fractions(0.0, 1.0, 0.0, false));
        }
        self.put(&mut sim, slab);
        sim
    }

    /// Between two ticks: the settled car is put where the run begins.
    fn put(&self, sim: &mut Sim, slab: Option<RigidBodyHandle>) {
        let car = Car::sedan();
        let wheels = sim.state.vehicle.controller.wheels();
        let lengths = [wheels[0].raycast_info().suspension_length, wheels[1].raycast_info().suspension_length];
        let bodies = &mut sim.state.physics.bodies;
        let body = &mut bodies[sim.state.vehicle.chassis];
        let now = Motion::of(body);
        match self.then {
            Then::Nothing => {}
            Then::Set { ahead, right } => {
                let (sin, cos) = fmath::sin_cos((now.heading() - self.heading) * DEGREE / 2.0);
                let rotation = (Rotation::from_xyzw(0.0, sin, 0.0, cos) * now.pose.rotation).normalize();
                let arm = rotation * self.point.local(&car, lengths);
                let place = Vector::new(self.x - arm.x, now.pose.translation.y, self.z - arm.z);
                body.set_position(Pose::from_parts(place, rotation), true);
                let (sin, cos) = fmath::sin_cos(self.heading * DEGREE);
                body.set_linvel(Vector::new(sin, 0.0, -cos) * ahead + Vector::new(cos, 0.0, sin) * right, true);
                body.set_angvel(Vector::ZERO, true);
            }
            Then::Rim { beyond, away } => {
                // Plain arithmetic of a level wheel: its side 0.105 m to the right of its centre, and its rim at the
                // kerb's height the chord's half ahead of it.
                let (face, height) = self.side.expect("a Rim is put against a Side");
                let centre = now.pose * Point::RightFront.local(&car, lengths);
                let (sin, cos) = fmath::sin_cos(now.heading() * DEGREE);
                let chord = (car.radius * car.radius - (centre.y - height).powi(2)).sqrt();
                let rim = centre.x + car.half_width * cos + chord * sin;
                let sideways = (face + beyond - rim) / cos;
                let mut pose = now.pose;
                pose.translation += Vector::new(cos, 0.0, sin) * sideways;
                body.set_position(pose, true);
                if let Some(away) = away {
                    body.set_linvel(Vector::new(-away, 0.0, 0.0), true);
                }
            }
            Then::Along { z } => {
                let axle = now.pose * Point::FrontAxle.local(&car, lengths);
                let mut pose = now.pose;
                pose.translation.z += z - axle.z;
                body.set_position(pose, true);
                let slab = slab.expect("an Along is a run with a slab");
                bodies[slab].set_linvel(Vector::NEG_Z, true);
            }
        }
    }

    /// K0-8: the start as the body's pose, the wheels' places and the boxes give it.
    fn start(&self, sim: &Sim) -> (String, bool) {
        if !matches!(self.world, World::Course) {
            return (String::new(), true);
        }
        let car = Car::sedan();
        let (vehicle, physics) = (&sim.state.vehicle, &sim.state.physics);
        let now = Motion::of(&physics.bodies[vehicle.chassis]);
        let centre = |index: usize| {
            let wheel = &vehicle.controller.wheels()[index];
            now.pose * (wheel.chassis_connection_point_cs - Vector::Y * wheel.raycast_info().suspension_length)
        };
        let axle = (centre(0) + centre(1)) * 0.5;
        let ahead = { let a = now.ahead(); Vector::new(a.x, 0.0, a.z).normalize() };
        let right = Vector::new(-ahead.z, 0.0, ahead.x);
        let first = physics.colliders.iter().map(|(_, c)| c).find(|c| border_of(c).is_some());
        // The first box's near face: a point of it, and the direction it faces.
        let face = first.map(|c| {
            let out = c.position().rotation * Vector::Z;
            (c.position().translation + out * c.shape().as_cuboid().unwrap().half_extents.z, out)
        });
        let to_face = |from: Vector| face.map_or(f32::NAN, |(p, out)| (p - from).dot(out) / ahead.dot(out));
        let far = first.map_or(f32::NAN, |c| c.position().translation.z - c.shape().as_cuboid().unwrap().half_extents.z);
        let side = first.map_or(f32::NAN, |c| c.position().translation.x - c.shape().as_cuboid().unwrap().half_extents.x);
        let (read, named) = match self.named {
            Named::Nothing => (0.0, 0.0),
            Named::WheelToFace(d) => (to_face(centre(1)), d),
            Named::AxleToFace(d) => (to_face(axle), d),
            Named::BodyToFace(d) => (to_face(now.pose * car.front()), d),
            Named::AxleToFarEdge(d) => (axle.z - far, d),
            Named::CornerToSide(d) => (side - (centre(1) + right * 0.105 + ahead * 0.32).x, d),
            Named::TyresToSide(d) => (side - (centre(1) + right * 0.105).x, d),
            Named::RimBeyondSide(d) => {
                let (_, height) = self.side.unwrap();
                let drop = centre(1).y - height;
                ((centre(1) + right * 0.105 + ahead * (0.32f32 * 0.32 - drop * drop).sqrt()).x - side, d)
            }
            Named::Centre(x, z) => ((now.pose.translation - Vector::new(x, now.pose.translation.y, z)).length(), 0.0),
        };
        let speed = match self.then {
            Then::Set { ahead, right } => ahead.hypot(right),
            Then::Rim { away, .. } => away.unwrap_or(0.0),
            Then::Along { .. } | Then::Nothing => 0.0,
        };
        let ok = (read - named).abs() <= 0.001
            && (now.heading() - self.heading).abs() <= 0.01
            && (now.v.length() - speed).abs() <= 0.001;
        let text = format!(
            "start {read:.4} m ({named:.4}) {:.3}° {:.4} m/s ({speed:.4}) {} ",
            now.heading(),
            now.v.length(),
            if ok { "ok" } else { "OFF" },
        );
        (text, ok)
    }

    fn input(&self, sim: &Sim, t: usize) -> Input {
        let pedals = |throttle: f32, brake: f32, steer: f32| Input::from_fractions(throttle, brake, steer, false);
        let held = |kmh: f32| if sim.vehicle().forward_speed < kmh * KMH { 0.3 } else { 0.0 };
        match self.pedals {
            Pedals::Coast => pedals(0.0, 0.0, 0.0),
            Pedals::Press => pedals(1.0, 0.0, 0.0),
            Pedals::Brake => pedals(0.0, 1.0, 0.0),
            Pedals::BrakeAtLock => pedals(0.0, 1.0, 1.0),
            Pedals::Held(kmh) => pedals(held(kmh), 0.0, 0.0),
            Pedals::Turning(kmh) => pedals(held(kmh), 0.0, 1.0),
            Pedals::Row(kmh) => pedals(held(kmh), 0.0, (-0.5 * sim.vehicle().position[0]).clamp(-0.1, 0.1)),
            Pedals::Straight => pedals(0.3, 0.0, 0.0),
            Pedals::Script => scripted_input(t as u64),
            Pedals::District => district_drive(sim.tick()),
        }
    }

    fn make(&self, line: Line, way: Way, step_seven: bool) -> Run {
        set(line, way, step_seven);
        let mut sim = self.begin();
        let began = Motion::of(&sim.state.physics.bodies[sim.state.vehicle.chassis]);
        let (start, start_ok) = self.start(&sim);
        let ticks = (0..self.ticks).map(|t| { let input = self.input(&sim, t); step(&mut sim, input) }).collect();
        Run {
            name: self.name.clone(),
            line,
            car: Car::sedan(),
            solids: self.solids.clone(),
            face_z: self.face_z,
            side: self.side,
            began,
            ticks,
            snapshot: sim.snapshot(),
            marked: self.marked,
            step_seven,
            start,
            start_ok,
        }
    }
}

/// sim-core's tests/determinism.rs, its scripted drive.
fn scripted_input(tick: u64) -> Input {
    let second = tick as f32 / 60.0;
    let mut input = match second {
        s if s < 4.0 => Input::from_fractions(1.0, 0.0, 0.0, false),
        s if s < 6.0 => Input::from_fractions(0.6, 0.0, -0.8, false),
        s if s < 8.0 => Input::from_fractions(0.6, 0.0, 0.5, false),
        s if s < 10.0 => Input::from_fractions(0.0, 1.0, 0.0, false),
        s if s < 13.0 => Input::from_fractions(0.6, 0.0, 0.3, false),
        s if s < 14.0 => Input::from_fractions(0.0, 0.0, 0.0, true),
        _ => Input::from_fractions(0.3, 0.0, -1.0, false),
    };
    input.presses = match tick {
        20 => Presses::INDICATE_LEFT.with(Presses::LIGHTS),
        600 => Presses::REVERSE,
        640 => Presses::HAZARD.with(Presses::WIPERS),
        905 => Presses::DRIVE,
        _ => Presses::NONE,
    };
    if tick == 905 {
        input.brake = PEDAL_FULL;
    }
    input.look = if (100..130).contains(&tick) { Look::RightMirror } else { Look::Ahead };
    input.horn = (650..660).contains(&tick);
    input.reset = tick == 900;
    input
}

/// sim-core's tests/traffic_replay.rs, its drive.
fn district_drive(tick: u64) -> Input {
    let pedals = |throttle, brake, steer| Input::from_fractions(throttle, brake, steer, false);
    let mut input = match tick {
        0..3000 => pedals(0.0, 1.0, 0.0),
        3000..3200 => pedals(0.5, 0.0, 0.0),
        3200..3330 => pedals(0.0, 0.0, 0.0),
        3330..3390 => pedals(0.0, 0.25, 0.0),
        3390..3455 => pedals(0.0, 0.0, 0.0),
        3455..3685 => pedals(0.08, 0.0, 0.7),
        3685..3800 => pedals(0.2, 0.0, 0.0),
        3800..3900 => pedals(0.0, 0.4, 0.0),
        3900..4500 => pedals(0.0, 1.0, 0.0),
        4500..4700 => pedals(0.3, 0.0, 0.0),
        _ => pedals(0.0, 0.0, 0.0),
    };
    if tick == 0 {
        input.presses = Presses::DRIVE;
    }
    input
}

fn district() -> Arc<RoadMap> {
    Arc::new(RoadMap::new(district_gen::generate_from_toml(DISTRICT).unwrap()).unwrap())
}

// The runs that marks share, by the names of 6.4.

fn e1(h: f32) -> Manoeuvre {
    Manoeuvre::block(format!("E1 {h:.3} m"), h, 90.0).kmh(3.0)
}

fn e2(h: f32) -> Manoeuvre {
    Manoeuvre::block(format!("E2 {h:.3} m"), h, 90.0).kmh(KMH_15).ticks(180)
}

/// E2's drive with no block.
fn e2_flat() -> Manoeuvre {
    Manoeuvre { solids: Vec::new(), named: Named::Nothing, ..Manoeuvre { name: "E2 no block".into(), ..e2(0.12) } }
}

fn e3() -> Manoeuvre {
    Manoeuvre::block("E3 0.12 m", 0.12, 90.0).kmh(5.0)
}

fn e5(angle: f32, kmh: f32) -> Manoeuvre {
    let ticks = if kmh < 10.0 { 300 } else { 180 };
    Manoeuvre::block(format!("E5 {angle:.0}° {kmh:.0} km/h"), 0.12, angle).kmh(kmh).ticks(ticks)
}

fn f1() -> Manoeuvre {
    Manoeuvre::side("F1", 0.12, 5.0, 0.15).kmh(8.0)
}

/// F4's placing, and F5's and IC5's: the rim so far beyond the face, and a speed away from it.
fn beside(name: &str, beyond: f32, away: Option<f32>) -> Manoeuvre {
    Manoeuvre {
        then: Then::Rim { beyond, away },
        named: Named::RimBeyondSide(beyond),
        ..Manoeuvre::side(name, 0.12, 5.0, 0.15)
    }
}

/// N1 to N3 at a speed, one of `of` phases.
fn n(mark: usize, kmh: f32, phase: usize, of: usize) -> Manoeuvre {
    let (h, d) = [(0.11, 0.16), (0.05, 0.10), (0.025, 0.05)][mark - 1];
    let before = 5.0 + phase as f32 * kmh * KMH * DT / of as f32;
    Manoeuvre::strip(format!("N{mark} {kmh:.0} km/h {phase}/{of}"), h, d, before).kmh(kmh)
}

fn d1() -> Manoeuvre {
    Manoeuvre::top("D1", 0.12).kmh(10.0)
}

/// Boxes of a Row between two values of x, each `long` metres, from z = +460 to z = −490, moved along the path.
fn row_of(h: f32, count: usize, long: f32, x: (f32, f32), moved: f32) -> Vec<Solid> {
    let start = 460.0 - moved;
    (0..count).map(|k| Solid::new(x, h, (start - (k + 1) as f32 * long, start - k as f32 * long))).collect()
}

const RIGHT: (f32, f32) = (0.4, 1.6);

fn row() -> Manoeuvre {
    Manoeuvre::row("Row", row_of(0.12, 95, 10.0, RIGHT, 0.0))
}

fn fl1() -> Manoeuvre {
    Manoeuvre::exercise("FL1", FREE, Pedals::Script, 1200)
}

fn flc() -> Manoeuvre {
    Manoeuvre { solids: vec![Solid::new((-20.0, 20.0), 0.12, (-50.0, -10.0))], ..Manoeuvre { name: "FLc".into(), ..fl1() } }
}

// --------------------------------------------------------------------------------------------------- the report

enum Limit {
    AtMost(f64),
    AtLeast(f64),
}

use Limit::{AtLeast, AtMost};

#[derive(Default)]
struct Lab {
    runs: BTreeMap<String, Rc<Run>>,
    /// Every mark printed: its id, the option, and what came of it.
    results: Vec<(String, String, &'static str)>,
    // K0-4, over every run: ticks with plates, misses, the worst differences, the ticks given back by reason.
    plated: usize,
    misses: usize,
    worst: [f32; 3],
    back: BTreeMap<String, BTreeMap<&'static str, usize>>,
    // U1 and K0-8.
    not_finite: Vec<String>,
    leaning: BTreeMap<&'static str, f32>,
    off: Vec<String>,
    made: usize,
}

impl Lab {
    fn run(&mut self, m: &Manoeuvre, line: Line) -> Rc<Run> {
        self.run_as(m, line, Way::Recorded, true)
    }

    fn plain(&mut self, m: &Manoeuvre, line: Line) -> Rc<Run> {
        self.run_as(m, line, Way::Plain, true)
    }

    fn run_as(&mut self, m: &Manoeuvre, line: Line, way: Way, step_seven: bool) -> Rc<Run> {
        let key = format!("{}|{}|{way:?}|{step_seven}", m.name, line.name());
        if let Some(run) = self.runs.get(&key) {
            return run.clone();
        }
        let run = Rc::new(m.make(line, way, step_seven));
        println!("  {}", run.head());
        self.take(&run);
        self.runs.insert(key, run.clone());
        run
    }

    /// A run that is made once more, and not kept.
    fn once(&mut self, m: &Manoeuvre, line: Line, way: Way) -> Run {
        let run = m.make(line, way, true);
        self.take(&run);
        run
    }

    /// What is counted over every run: K0-4, K0-8 and U1.
    fn take(&mut self, run: &Run) {
        self.made += 1;
        let name = format!("{} {}", run.name, run.line.name());
        if !run.start_ok {
            self.off.push(name.clone());
        }
        if run.marked {
            let lean = [run.extremes(Motion::pitch), run.extremes(Motion::roll)]
                .iter()
                .fold(0.0f32, |most, (low, high)| most.max(-low).max(*high));
            let worst = self.leaning.entry(run.line.name()).or_default();
            *worst = worst.max(lean);
        }
        self.take_ticks(&run.name, &name, &run.ticks);
    }

    fn take_ticks(&mut self, run: &str, name: &str, ticks: &[Tick]) {
        if ticks.iter().any(|tick| !tick.finite) {
            self.not_finite.push(name.to_string());
        }
        for tick in ticks {
            let Some(note) = &tick.note else { continue };
            if let Some(back) = note.back {
                let reason = match back {
                    Back::RayInside => "a ray starts inside",
                    Back::SweepInTouch => "a sweep starts in touch",
                    Back::CanMove => "a body that can move",
                };
                *self.back.entry(run.to_string()).or_default().entry(reason).or_default() += 1;
            }
            if !note.plates {
                continue;
            }
            self.plated += 1;
            for (wheel, after) in note.wheels.iter().zip(&tick.wheels) {
                let Some((length, normal)) = wheel.given else { continue };
                if !after.contact {
                    self.misses += 1;
                    continue;
                }
                let place = wheel.hung.hp + wheel.hung.d * (length + wheel.hung.radius);
                let off = [
                    (after.length - length.clamp(after.least, after.most)).abs(),
                    (after.q - place).length(),
                    (after.n - normal).abs().max_element(),
                ];
                for (worst, off) in self.worst.iter_mut().zip(off) {
                    *worst = worst.max(off);
                }
            }
        }
    }

    fn line(&mut self, id: &str, who: &str, what: &str, value: &str, mark: &str, result: &'static str) {
        println!("  {id:<5}| {who:<5}| {what} | {value} | {mark} | {result}");
        self.results.push((id.to_string(), who.to_string(), result));
    }

    fn mark(&mut self, id: &str, who: &str, what: &str, value: f64, unit: &str, limit: Limit) -> bool {
        let (sign, bound, ok) = match limit {
            AtMost(bound) => ("<=", bound, value <= bound),
            AtLeast(bound) => (">=", bound, value >= bound),
        };
        let mark = format!("mark {sign} {bound}");
        self.line(id, who, what, &format!("{value:.5} {unit}"), &mark, if ok { "ok" } else { "FAIL" });
        ok
    }

    fn not_reached(&mut self, id: &str, who: &str, what: &str) {
        self.line(id, who, what, "-", "mark", "not reached");
    }

    fn recorded(&mut self, id: &str, who: &str, what: &str, value: impl std::fmt::Display) {
        println!("  {id:<5}| {who:<5}| {what} | {value} | - | recorded");
    }
}

fn heading(text: &str) {
    println!("\n== {text}");
}

fn release() {
    if cfg!(debug_assertions) {
        println!("NOT A RELEASE BUILD: its numbers do not count");
    }
}

fn or_never(t: Option<usize>) -> f64 {
    t.map_or(f64::INFINITY, |t| t as f64)
}

// ----------------------------------------------------------------------------------------------- the marks (6.4)

#[test]
fn marks() {
    release();
    every_mark(&mut Lab::default());
}

fn every_mark(lab: &mut Lab) {
    own_checks(lab);
    instruments(lab);
    nothing_raised(lab);
    the_edge(lab);
    the_face(lab);
    strips_and_drops(lab);
    the_judged_cases(lab);
    the_facts(lab);
    pieces(lab);
    seeded(lab);
    moving_ground(lab);
    the_same_twice(lab);
    restored(lab);
    recorded_edges(lab);
    recorded_faces(lab);
    recorded_rest(lab);
    the_notes_claims(lab);
    close(lab);
}

/// K0-1 to K0-3, K0-4b, K0-5 to K0-7. K0-4 and K0-8 are counted over every run and printed at the end.
fn own_checks(lab: &mut Lab) {
    heading("K0, the program's own checks");
    let car = Car::sedan();
    set(Line::W3, Way::Plain, true);
    let mut sim = Manoeuvre { then: Then::Nothing, ..Manoeuvre::new("at rest") }.begin();
    let pose = *sim.state.physics.bodies[sim.state.vehicle.chassis].position();
    let wheels = sim.state.vehicle.controller.wheels();
    let length = wheels.iter().map(|w| (w.raycast_info().suspension_length - STANDING).abs()).fold(0.0, f32::max);
    let height = car.hard_points.iter().map(|&hp| ((pose * hp).y - 0.45).abs()).fold(0.0, f32::max);
    lab.mark("K0-1", "all", "at rest: a suspension length from 0.13 m", length as f64, "m", AtMost(0.001));
    lab.mark("K0-1", "all", "at rest: a hard point from 0.45 m up", height as f64, "m", AtMost(0.002));

    // K0-4b, on the car at rest.
    SETTING.set(Setting { line: Line::W2, forced: Some(0.01), ..SETTING.get() });
    let tick = step(&mut sim, Input::from_fractions(0.0, 1.0, 0.0, false));
    let note = tick.note.as_ref().unwrap();
    let (wheel, after) = (&note.wheels[1], &tick.wheels[1]);
    let place = wheel.hung.hp + wheel.hung.d * (0.01 + wheel.hung.radius);
    let length = (after.length - 0.05).abs() as f64;
    lab.mark("K0-4b", "all", "the length after a plate at 0.01 m, from 0.05 m", length, "m", AtMost(0.0002));
    let point = (after.q - place).length() as f64;
    lab.mark("K0-4b", "all", "the contact point, from the plate", point, "m", AtMost(0.0002));

    let (sim, _) = e2(0.12).sim();
    let down = Ray::new(Vector::new(0.0, 1.0, FACE - 1.0), -Vector::Y);
    let hit = sim.state.physics.query_pipeline().cast_ray(&down, 10.0, true).map_or(f32::NAN, |(_, toi)| 1.0 - toi);
    lab.mark("K0-2", "all", "a ray down behind a block's face, from h", (hit - 0.12).abs() as f64, "m", AtMost(0.0001));

    let run = lab.run(&Manoeuvre::new("K0-3 full lock").kmh(10.0).pedals(Pedals::Turning(10.0)).ticks(120), Line::W3);
    let axle = (0..run.len())
        .flat_map(|t| (0..run.wheels()).map(move |w| (t, w)))
        .map(|(t, w)| (run.note(t, w).hung.a - run.after(t, w).axle).abs().max_element())
        .fold(0.0, f32::max);
    lab.mark("K0-3", "all", "the sweep's axis from the library's axle", axle as f64, "", AtMost(0.00001));

    let top = on_a_block();
    let runs = [(lab.run(&top, Line::W2n), 300, "on a block"), (lab.run(&row(), Line::W2n), 600, "on the Row")];
    for (run, ticks, place) in runs {
        let answered = (0..ticks).filter(|&t| run.answered(t)).count();
        lab.mark("K0-5", "all", &format!("ticks a sweep answered {place}"), answered as f64, "ticks", AtMost(0.0));
        let short = (0..ticks)
            .flat_map(|t| (0..run.wheels()).map(move |w| (t, w)))
            .filter_map(|(t, w)| run.note(t, w).met.sweep.zip(run.note(t, w).met.ray))
            .map(|(sweep, ray)| ray.s - sweep.s)
            .fold(f32::MIN, f32::max);
        lab.recorded("K0-5", "all", &format!("the largest ray less sweep {place}"), format!("{short:.6} m"));
    }

    for line in [Line::W2n, Line::W3] {
        let run = lab.run(&e2(0.12), line);
        let touch = run.first_touch().unwrap_or(0);
        let end = run.stood(&[0, 1]).unwrap_or(usize::MAX).min(touch + 60).min(run.len() - 1);
        // The change of the turning rate across the update, less what the pushes at the points asked for would give.
        let off = |t: usize, moved: bool| {
            let note = run.ticks[t].note.as_ref().unwrap();
            let com = note.start.pose.translation;
            let angular = (0..run.wheels()).filter(|&w| run.after(t, w).contact).fold(Vector::ZERO, |sum, w| {
                let (wheel, after) = (&note.wheels[w], run.after(t, w));
                let at = match wheel.rule {
                    Rule::Sweep | Rule::GaveWay if moved => centre_plane_point(wheel),
                    _ => after.q,
                };
                sum + (at - com).cross(after.n * after.push)
            });
            let change = note.rate_after.unwrap() - note.start.w;
            (change - run.car.turned_by(&note.start.pose, angular)).length() as f64
        };
        let worst = (touch..=end).map(|t| off(t, true)).fold(0.0, f64::max);
        let what = format!("the turning rate's change from the pushes', ticks {touch} to {end}");
        lab.mark("K0-6", line.name(), &what, worst, "rad/s", AtMost(0.0025));
        let first = (0..run.len()).find(|&t| run.answered(t));
        let control = first.map_or(0.0, |t| off(t, false));
        lab.mark("K0-6", line.name(), "control: with the library's points", control, "rad/s", AtLeast(0.007));
    }

    for line in OPTIONS {
        let run = lab.run(&e2(0.12), line);
        let angle = (0..run.len()).filter(|&t| run.has_edge(t, 0)).map(|t| {
            let wheel = run.note(t, 0);
            let sweep = wheel.met.sweep.unwrap();
            let centre = wheel.hung.centre(sweep.s);
            let on_axle = centre + wheel.hung.a * (sweep.p - centre).dot(wheel.hung.a);
            let to = (on_axle - sweep.p).normalize();
            to.cross(sweep.n).length().atan2(to.dot(sweep.n)) / DEGREE
        });
        // Nothing to read is no pass: it stays at infinity.
        let angle = angle.reduce(f32::max).map_or(f64::INFINITY, |angle| angle as f64);
        lab.mark("K0-7", line.name(), "E2: the normal from the line to the axle", angle, "°", AtMost(1.0));
        let run = lab.run(&f1(), line);
        let touching: Vec<usize> = (0..run.len()).filter(|&t| run.has_edge(t, 1)).collect();
        let none = if touching.is_empty() { f32::INFINITY } else { 0.0 };
        let (mut along, mut tangent) = (none, none);
        for t in touching {
            let wheel = run.note(t, 1);
            let sweep = wheel.met.sweep.unwrap();
            let radial = sweep.p - wheel.hung.centre(sweep.s);
            let rim = wheel.hung.a.cross(radial).normalize();
            along = along.max(sweep.n.z.abs());
            tangent = tangent.max(sweep.n.dot(rim).abs());
        }
        lab.mark("K0-7", line.name(), "F1: the normal's part along the kerb", along as f64, "", AtMost(0.02));
        lab.mark("K0-7", line.name(), "F1: the normal's part along the rim", tangent as f64, "", AtMost(0.02));
    }
}

/// K0-5's block: 300 ticks from 10 km/h, at least 5 m from any edge.
fn on_a_block() -> Manoeuvre {
    let solids = vec![Solid::new((-20.0, 20.0), 0.12, (-30.0, 10.0))];
    Manoeuvre { solids, raise: 0.12, ..Manoeuvre::new("K0-5 on a block").kmh(10.0) }
}

/// The distance at which the lift of 2.3 is `more` than nothing.
fn touching_at(h: f32, more: f32) -> f32 {
    let r = 0.32f32;
    (r * r - (r - h + more).powi(2)).sqrt()
}

/// δ of 2.3: the lift of a rigid wheel whose centre is x before a face of height h.
fn rigid_lift(h: f32, x: f32) -> f32 {
    h + (0.32f32 * 0.32 - x * x).max(0.0).sqrt() - 0.32
}

fn instruments(lab: &mut Lab) {
    heading("IC, the instruments' checks (under W1; IC7 under every option)");
    let flat = Manoeuvre { then: Then::Nothing, ..Manoeuvre::new("IC1 flat").pedals(Pedals::Brake).ticks(1) };
    let top = Manoeuvre { then: Then::Nothing, ..Manoeuvre::top("IC1 Top", 0.12).pedals(Pedals::Brake).ticks(1) };
    let (flat, top) = (lab.run(&flat, Line::W1), lab.run(&top, Line::W1));
    let off = |run: &Run, h: f32| (0..4).map(|w| (run.g(0, w) - h).abs()).fold(0.0, f32::max) as f64;
    lab.mark("IC1", "all", "g at rest on the flat, from 0", off(&flat, 0.0), "m", AtMost(0.002));
    lab.mark("IC1", "all", "g at rest on Top(0.12), from 0.12", off(&top, 0.12), "m", AtMost(0.002));
    let standing = |run: &Run| (0..4).filter(|&w| run.stands(0, w)).count() as f64;
    lab.mark("IC2", "all", "wheels that stand on the kerb at rest on Top(0.12)", standing(&top), "", AtLeast(4.0));
    // The flat: the same question of a car before E2's block.
    let before = Manoeuvre { then: Then::Nothing, named: Named::Nothing, ..e2(0.12).pedals(Pedals::Brake).ticks(1) };
    let before = lab.run(&Manoeuvre { name: "IC2 flat".into(), ..before }, Line::W1);
    lab.mark("IC2", "all", "wheels that stand on it at rest on the flat", standing(&before), "", AtMost(0.0));

    let run = lab.run(&Manoeuvre::new("IC3 coasting").kmh(10.0), Line::W1);
    let last = run.len() - 1;
    lab.mark("IC3", "all", "the energy above its first value, coasting", run.rise(0), "J", AtMost(1.0));
    let way: f64 = (0..last)
        .map(|t| (run.at(t + 1).pose.translation - run.at(t).pose.translation).length() as f64)
        .sum();
    let fall = (run.energy(0) - run.energy(last)) / (170.7 * way);
    lab.mark("IC3", "all", "its fall over 170.7 N times the way driven", fall, "", AtLeast(0.90));
    lab.mark("IC3", "all", "its fall over 170.7 N times the way driven", fall, "", AtMost(1.15));

    let one = lab.run(&e2_flat(), Line::W1);
    let two = lab.once(&e2_flat(), Line::W1, Way::Recorded);
    let speed = |run: &Run| run.at(run.passes(1.5).unwrap()).speed() as f64;
    lab.mark("IC4", "all", "the speed cost between two flat runs", (speed(&one) - speed(&two)).abs(), "m/s", AtMost(0.0));

    let run = lab.run(&beside("IC5", 0.010, None).ticks(1), Line::W1);
    let overlap = run.overlap(0, 1).map_or(f64::NAN, |o| o as f64);
    lab.recorded("IC5", "all", "the overlap placed at 0.010 m", format!("{overlap:.5} m"));
    lab.mark("IC5", "all", "the overlap placed at 0.010 m, from it", (overlap - 0.010).abs(), "m", AtMost(0.001));

    let none = Manoeuvre { name: "IC6 no strip".into(), ..Manoeuvre::strip("", 0.0, 0.16, 5.0).kmh(50.0) };
    let run = lab.run(&none, Line::W1);
    let shorter = [0, 1].map(|w| shortening(&run, w, 0.16)).into_iter().fold(f32::MIN, f32::max) as f64;
    lab.mark("IC6", "all", "a wheel's shortening with no strip", shorter, "m", AtMost(0.002));

    for line in OPTIONS {
        let run = lab.run(&e2(0.12), line);
        let near = touching_at(0.12, 0.001);
        let expected = (0..run.len()).find(|&t| (0..2).any(|w| run.note(t, w).hung.hp.z - FACE < near));
        let off = or_never(run.first_touch()) - expected.map_or(f64::NAN, |t| t as f64);
        lab.mark("IC7", line.name(), "E2: the first touch from the tick worked out", off.abs(), "ticks", AtMost(1.0));
        let run = lab.run(&beside("F4", 0.005, None), line);
        let touch = or_never(run.first_touch());
        lab.mark("IC7", line.name(), "F4: the first touch, from the tick of the placing", touch, "ticks", AtMost(0.0));
        for m in [fl1(), on_a_block()] {
            let run = lab.run(&m, line);
            let touches = run.first_touch().is_some() as u8 as f64;
            lab.mark("IC7", line.name(), &format!("{}: a first touch is reported", m.name), touches, "", AtMost(0.0));
        }
    }
}

/// Ticks whose state hash is not the other run's, and one more if the last snapshots are not the same bytes.
fn differing(a: &Run, b: &Run) -> f64 {
    let ticks = a.ticks.iter().zip(&b.ticks).filter(|(a, b)| a.hash != b.hash).count();
    (ticks + (a.snapshot != b.snapshot) as usize) as f64
}

/// FL1 to FL4 and their control.
fn nothing_raised(lab: &mut Lab) {
    heading("FL, where nothing is raised every tick is today's");
    let today = lab.plain(&fl1(), Line::Today);
    let car = Car::sedan();
    let largest = (0..=today.len())
        .flat_map(|t| {
            let pose = today.at(t).pose;
            let (c, h) = (car.body_centre, car.body_half);
            [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                .map(|(x, z)| (pose * (c + Vector::new(x * h.x, 0.0, z * h.z))).x)
        })
        .fold(f32::MIN, f32::max);
    lab.recorded("FL3", "all", "the largest x the car reaches in FL1", format!("{largest:.3} m"));
    let beyond = Solid::new((largest + 50.0, largest + 90.0), 0.12, (-20.0, 20.0));
    let drives = [
        ("FL1", fl1()),
        ("FL2", Manoeuvre::exercise("FL2 slalom", SLALOM, Pedals::Straight, 600)),
        ("FL3", Manoeuvre { name: "FL3".into(), solids: vec![beyond], ..fl1() }),
        ("FL4", fl4(&district())),
    ];
    for (id, m) in drives {
        let today = lab.plain(&m, Line::Today);
        for line in OPTIONS {
            let run = lab.plain(&m, line);
            lab.mark(id, line.name(), "ticks that differ from today's lines", differing(&today, &run), "ticks", AtMost(0.0));
        }
        if id == "FL4" {
            lab.runs.retain(|name, _| !name.starts_with("FL4")); // 4,800 ticks of every line: not needed again
        }
    }
    let one = lab.plain(&flc(), Line::W1);
    for line in [Line::W2, Line::W2n, Line::W3] {
        let run = lab.plain(&flc(), line);
        lab.mark("FLc", line.name(), "ticks that differ from W1 with a kerb", differing(&one, &run), "ticks", AtLeast(1.0));
    }
}

fn fl4(map: &Arc<RoadMap>) -> Manoeuvre {
    let m = Manoeuvre::exercise("FL4 district", "", Pedals::District, 4800);
    Manoeuvre { world: World::District(map.clone()), ..m }
}

/// E1 to E5, EN and F6's runs of the edge.
fn the_edge(lab: &mut Lab) {
    heading("E, the edge");
    for line in OPTIONS {
        let who = line.name();
        let mut rising: Vec<(String, Rc<Run>)> = Vec::new();
        for h in [0.08, 0.12] {
            let run = lab.run(&e1(h), line);
            let what = format!("ticks a front wheel stands on {h} m at 3 km/h");
            match run.first_touch() {
                Some(_) => { lab.mark("E1", who, &what, run.standing_ticks(&[0, 1]) as f64, "ticks", AtMost(0.0)); }
                None => lab.not_reached("E1", who, &what),
            }
            let end = run.axle(run.len() - 1).z - FACE;
            let highest = run.highest(&[0, 1]);
            lab.recorded("E1", who, &format!("{h} m: the front axle's end before the face; the highest g"),
                format!("{end:.3} m; {highest:.4} m"));
            rising.push((format!("E1 {h} m"), run));
        }
        let flat = lab.run(&e2_flat(), line);
        for h in [0.08f32, 0.12] {
            let run = lab.run(&e2(h), line);
            let (low, high) = (if h < 0.1 { 0.10 } else { 0.15 }, 1.05);
            let climbs = format!("ticks from first touch to both front wheels on {h} m");
            let costs = format!("the speed {h} m costs at 15 km/h");
            match run.first_touch() {
                Some(touch) => {
                    let ticks = or_never(run.stood(&[0, 1])) - touch as f64;
                    lab.mark("E2", who, &climbs, ticks, "ticks", AtMost(60.0));
                    let speed = |run: &Run| run.passes(1.5).map_or(f64::NAN, |t| run.at(t).speed() as f64);
                    let cost = speed(&flat) - speed(&run);
                    lab.mark("E2", who, &costs, cost, "m/s", AtLeast(low));
                    lab.mark("E2", who, &costs, cost, "m/s", AtMost(high));
                }
                None => {
                    lab.not_reached("E2", who, &climbs);
                    lab.not_reached("E2", who, &costs);
                }
            }
            rising.push((format!("E2 {h} m"), run));
        }
        let run = lab.run(&e3(), line);
        let what = "the largest loss of speed in a tick, 5 km/h";
        match run.first_touch() {
            Some(touch) => {
                let speeds: Vec<f32> = run.speeds().collect();
                let most = (touch..(touch + 30).min(run.len())).map(|t| speeds[t] - speeds[t + 1]).fold(f32::MIN, f32::max);
                let most = most as f64 * 60.0;
                lab.mark("E3", who, what, most, "m/s²", AtLeast(5.0));
                lab.mark("E3", who, what, most, "m/s²", AtMost(15.5));
            }
            None => lab.not_reached("E3", who, what),
        }
        let jolted = run;
        for (name, run) in [("E1", lab.run(&e1(0.12), line)), ("E2", lab.run(&e2(0.12), line))] {
            let what = format!("{name} 0.12 m: the lift asked from the rigid wheel's");
            let x0 = touching_at(0.12, 0.0);
            let mut ticks = 0;
            let worst = (0..run.len())
                .filter_map(|t| {
                    let wheel = run.note(t, 0);
                    let before = wheel.hung.centre(wheel.asked()?).z - FACE;
                    (before > 0.0 && before < x0).then(|| {
                        ticks += 1;
                        (run.lift_asked(t, 0).unwrap() - rigid_lift(0.12, before)).abs()
                    })
                })
                .fold(0.0, f32::max);
            if run.first_touch().is_none() || ticks == 0 {
                lab.not_reached("E4", who, &what);
            } else {
                lab.mark("E4", who, &format!("{what}, {ticks} ticks"), worst as f64, "m", AtMost(0.007));
            }
        }
        for angle in [45.0, 30.0] {
            for kmh in [2.0, 15.0] {
                let run = lab.run(&e5(angle, kmh), line);
                let what = format!("{angle}°, {kmh} km/h");
                match run.first_touch() {
                    Some(_) if kmh < 10.0 => {
                        let ticks = run.standing_ticks(&[1]) as f64;
                        lab.mark("E5", who, &format!("{what}: ticks the right front wheel stands"), ticks, "ticks", AtMost(0.0));
                    }
                    Some(touch) => {
                        let ticks = or_never(run.stood(&[1])) - touch as f64;
                        lab.mark("E5", who, &format!("{what}: ticks from first touch until it stands"), ticks, "ticks", AtMost(60.0));
                    }
                    None => lab.not_reached("E5", who, &what),
                }
                rising.push((format!("E5 {what}"), run));
            }
        }
        rising.push(("F1".into(), lab.run(&f1(), line)));
        for (name, run) in &rising {
            let what = format!("{name}: the energy's largest rise");
            match run.first_touch() {
                Some(touch) => {
                    lab.mark("EN", who, &what, run.rise(touch.saturating_sub(1)), "J", AtMost(100.0));
                }
                None => lab.not_reached("EN", who, &what),
            }
        }
        rising.push(("E3".into(), jolted));
        for (name, run) in &rising {
            lab.mark("F6", who, &format!("{name}: the largest jolt in a tick"), run.jolt() as f64, "m/s", AtMost(0.66));
        }
    }
}

/// F1 to F5.
fn the_face(lab: &mut Lab) {
    heading("F, the face");
    for line in OPTIONS {
        let who = line.name();
        let run = lab.run(&f1(), line);
        let whats = ["the highest g of a right wheel", "the largest overlap", "the speed away above the speed toward"];
        match run.first_touch() {
            Some(touch) => {
                lab.mark("F1", who, whats[0], run.highest(&[1, 3]) as f64, "m", AtMost(0.03));
                let overlap = run.worst_overlap().map_or(f64::NEG_INFINITY, |o| o as f64);
                lab.mark("F2", who, whats[1], overlap, "m", AtMost(0.02));
                let toward = run.toward_side(touch.saturating_sub(1));
                let away = (touch + 1..=(touch + 60).min(run.len() - 1)).map(|t| -run.toward_side(t)).fold(f32::MIN, f32::max);
                lab.mark("F3", who, whats[2], (away - toward) as f64, "m/s", AtMost(0.02));
                lab.recorded("F3", who, "toward the face before the touch; the largest speed away",
                    format!("{toward:.4} m/s; {away:.4} m/s"));
            }
            None => for (id, what) in ["F1", "F2", "F3"].into_iter().zip(whats) {
                lab.not_reached(id, who, what);
            },
        }
        lab.recorded("F1", who, "what the face did", faces(&run));

        let rest = lab.run(&beside("F4", 0.005, None), line);
        let speed = (0..=rest.len()).map(|t| rest.at(t).v.length()).fold(0.0, f32::max);
        lab.mark("F4", who, "the largest speed of a car at rest", speed as f64, "m/s", AtMost(0.01));
        // The tick before the move: the same car, settled, where it stood.
        let before = settled_energy(lab, line);
        let rise = (0..rest.len()).map(|t| rest.energy(t) - before).fold(f64::MIN, f64::max);
        lab.mark("F4", who, "the energy above its value before the move", rise, "J", AtMost(1.0));
        let grown = |run: &Run| {
            let Some(first) = run.overlap(0, 1) else { return f64::NAN };
            (1..run.len()).filter_map(|t| run.overlap(t, 1)).map(|o| o - first).fold(0.0, f32::max) as f64
        };
        lab.mark("F4", who, "the overlap's growth", grown(&rest), "m", AtMost(0.001));

        let part = lab.run(&beside("F5", 0.005, Some(0.2)), line);
        let away = (0..part.len()).map(|t| -part.toward_side(t)).fold(f32::MIN, f32::max);
        lab.mark("F5", who, "the speed away of a wheel that is leaving", away as f64, "m/s", AtMost(0.21));
        lab.mark("F5", who, "the overlap's growth", grown(&part), "m", AtMost(0.001));
        let pushed: f32 = (0..part.len()).flat_map(|t| (0..4).map(move |w| (t, w)))
            .filter_map(|(t, w)| part.note(t, w).face).map(|face| face.impulse).sum();
        lab.recorded("F5", who, "the sum of the face's impulses", format!("{pushed:.4} N s"));
    }
}

/// The mechanical energy of F4's car in the last tick before it is moved.
fn settled_energy(lab: &mut Lab, line: Line) -> f64 {
    let m = Manoeuvre { then: Then::Nothing, named: Named::Nothing, ..beside("F4 settled", 0.005, None) };
    lab.once(&m.pedals(Pedals::Brake).ticks(1), line, Way::Recorded).energy(0)
}

/// What the face did in a run, in words.
fn faces(run: &Run) -> String {
    let notes = || (0..run.len()).flat_map(|t| (0..run.wheels()).map(move |w| run.note(t, w)));
    let held = notes().filter(|n| n.rule == Rule::Held).count();
    let gave = notes().filter(|n| n.rule == Rule::GaveWay).count();
    let capped: Vec<f32> = notes().filter_map(|n| n.face).filter(|f| f.capped).map(|f| f.left).collect();
    let w = notes().filter_map(|n| n.face).map(|f| f.w).fold(f32::MIN, f32::max);
    let left = capped.iter().copied().fold(0.0, f32::max);
    let overlap = run.worst_overlap().map_or("none".to_string(), |o| format!("{o:.4} m"));
    let stands = (0..run.wheels()).filter(|&wheel| run.stands(run.len() - 1, wheel)).count();
    format!(
        "wheel-ticks held {held}, gave way {gave}, at the cap {} (speed left at most {left:.4} m/s); w {}; largest \
         overlap {overlap}; highest g of a right wheel {:.4} m; wheels on the kerb at the end {stands}; heading at the \
         end {:.2}°",
        capped.len(),
        if held > 0 { format!("{w:.6} per kg") } else { "-".into() },
        run.highest(&[1, 3]),
        run.at(run.len()).heading(),
    )
}

/// The N marks' measure: how much shorter a wheel's suspension gets while the front axle is within 0.5 m of the strip.
fn shortening(run: &Run, wheel: usize, deep: f32) -> f32 {
    let near = |t: usize| { let z = run.axle(t).z; z <= run.face_z + 0.5 && z >= run.face_z - deep - 0.5 };
    let Some(first) = (0..run.len()).find(|&t| near(t)) else { return f32::NAN };
    let before = run.after(first.saturating_sub(1), wheel).length;
    let shortest = (first..run.len()).filter(|&t| near(t)).map(|t| run.after(t, wheel).length).fold(f32::MAX, f32::min);
    before - shortest
}

/// N1 to N3, D1.
fn strips_and_drops(lab: &mut Lab) {
    heading("N and D, strips and dropping off");
    for line in OPTIONS {
        let who = line.name();
        for (mark, deep, least) in [(1, 0.16, 0.01), (2, 0.10, 0.01), (3, 0.05, 0.005)] {
            let mut short = Vec::new();
            let mut upward = 0.0f32;
            for phase in 0..8 {
                let run = lab.run(&n(mark, 50.0, phase, 8), line);
                short.push(shortening(&run, 0, deep).min(shortening(&run, 1, deep)));
                upward = upward.max((0..run.len()).map(|t| run.at(t + 1).v.y - run.at(t).v.y).fold(0.0, f32::max));
            }
            let (id, met) = (format!("N{mark}"), short.iter().filter(|&&s| s >= least).count());
            let what = format!("phases of 8 in which both front wheels shorten by {least} m");
            lab.mark(&id, who, &what, met as f64, "", AtLeast(8.0));
            let least = short.iter().copied().fold(f32::MAX, f32::min);
            lab.recorded(&id, who, "the least shortening; the largest upward jolt of the body",
                format!("{least:.4} m; {upward:.3} m/s"));
        }
        let run = lab.run(&d1(), line);
        let fall = (1..run.len()).flat_map(|t| [0, 1].map(|w| (run.g(t, w) - run.g(t - 1, w)).abs())).fold(0.0, f32::max);
        lab.mark("D1", who, "the largest change of a front wheel's g in a tick", fall as f64, "m", AtMost(0.07));
        let apart: Vec<usize> = (0..4).map(|w| (0..run.len()).filter(|&t| !run.after(t, w).contact).count()).collect();
        lab.recorded("D1", who, "ticks without contact, by wheel", format!("{apart:?}"));
    }
}

/// T3.
fn the_judged_cases(lab: &mut Lab) {
    heading("T3, the judged cases");
    for line in OPTIONS {
        let who = line.name();
        let ticks = |run: &Run, what: fn(&Run, usize, usize) -> bool, wheel: usize| {
            (0..run.len()).filter(|&t| what(run, t, wheel)).collect::<Vec<_>>()
        };
        let any_standing = |run: &Run| (0..4).map(|w| ticks(run, Run::has_standing, w).len()).sum::<usize>();
        let touched = |run: &Run| [0, 1].iter().filter(|&&w| !ticks(run, Run::has_edge, w).is_empty()).count();
        let run = lab.run(&e1(0.12), line);
        lab.mark("T3", who, "E1: front wheels with the edge fact", touched(&run) as f64, "", AtLeast(2.0));
        lab.mark("T3", who, "E1: wheel-ticks with the standing fact", any_standing(&run) as f64, "", AtMost(0.0));
        let run = lab.run(&e2(0.12), line);
        let mounted = [0, 1].iter().filter(|&&w| {
            let (edge, standing) = (ticks(&run, Run::has_edge, w), ticks(&run, Run::has_standing, w));
            edge.first().is_some_and(|first| standing.iter().any(|t| t > first))
        });
        lab.mark("T3", who, "E2: front wheels with the edge fact and later the standing", mounted.count() as f64, "", AtLeast(2.0));
        let run = lab.run(&f1(), line);
        lab.mark("T3", who, "F1: ticks the right front wheel has the edge fact", ticks(&run, Run::has_edge, 1).len() as f64, "", AtLeast(1.0));
        lab.mark("T3", who, "F1: wheel-ticks with the standing fact", any_standing(&run) as f64, "", AtMost(0.0));
        let run = lab.run(&fl1(), line);
        let edges: usize = (0..4).map(|w| ticks(&run, Run::has_edge, w).len()).sum();
        lab.mark("T3", who, "FL1: wheel-ticks with either fact", (edges + any_standing(&run)) as f64, "", AtMost(0.0));
    }
}

/// T1 and T2: the facts against plain arithmetic from the boxes the program placed.
fn the_facts(lab: &mut Lab) {
    heading("T1 and T2, the facts against plain arithmetic");
    for line in OPTIONS {
        let who = line.name();
        let (mut asked, mut wrong, mut skipped) = (0, Vec::new(), 0);
        for m in [e1(0.08), e1(0.12), e2(0.08), e2(0.12), d1(), row()] {
            let run = lab.run(&m, line);
            // The Row's boxes together are one top.
            let top = if m.name == "Row" { Solid::new(RIGHT, 0.12, (-490.0, 460.0)) } else { run.solids[0] };
            for t in 0..run.len() {
                for w in 0..4 {
                    let wheel = run.note(t, w);
                    let far = (wheel.hung.hp.y - top.top()) / -wheel.hung.d.y;
                    let inside = top.inside(wheel.hung.hp + wheel.hung.d * far);
                    if inside.abs() < 0.002 {
                        skipped += 1;
                        continue;
                    }
                    let expected = inside > 0.0 && far >= 0.0 && far <= wheel.hung.rest + wheel.hung.radius;
                    asked += 1;
                    if wheel.fact.standing != expected.then_some(top.border) {
                        wrong.push(format!("{} tick {t} wheel {w}: {:?}, {inside:.4} m inside", m.name, wheel.fact.standing));
                    }
                }
            }
        }
        lab.mark("T1", who, &format!("wheel-ticks of {asked} with another standing fact"), wrong.len() as f64, "", AtMost(0.0));
        lab.recorded("T1", who, "wheel-ticks left out at the top's outline; the first that are wrong",
            format!("{skipped}; {:?}", &wrong[..wrong.len().min(6)]));

        let (mut asked, mut wrong, mut skipped) = (0, Vec::new(), 0);
        for m in [e1(0.12), e2(0.12), d1()] {
            let run = lab.run(&m, line);
            let (top, edge_z) = (run.solids[0], run.face_z);
            for t in 0..run.len() {
                for w in 0..2 {
                    let wheel = run.note(t, w);
                    let Hung { hp, d, rest, radius, .. } = wheel.hung;
                    let at_top = top.inside(hp + d * ((hp.y - top.top()) / -d.y));
                    let road = hp.y / -d.y;
                    let on_road = top.inside(hp + d * road);
                    let edge = wheel.fact.edge.map(|edge| edge.border);
                    let expected = if at_top > 0.002 {
                        Some(false)
                    } else if at_top < 0.0 && on_road < 0.0 && road <= rest + radius {
                        // s_e: the circle about the suspension's line first touches the edge's line, coming from above.
                        let (y, z) = (hp.y - top.top(), hp.z - edge_z);
                        let (aa, b, c) = (d.y * d.y + d.z * d.z, y * d.y + z * d.z, y * y + z * z - radius * radius);
                        let touching = (b * b >= aa * c)
                            .then(|| (-b - (b * b - aa * c).sqrt()) / aa)
                            .filter(|s| *s >= -radius && *s <= rest);
                        let s_r = road - radius;
                        match touching {
                            Some(s_e) if s_e < s_r - EPS - 0.002 => Some(true),
                            Some(s_e) if s_e <= s_r - EPS + 0.002 => None,
                            _ => Some(false),
                        }
                    } else {
                        None
                    };
                    let Some(expected) = expected else {
                        skipped += 1;
                        continue;
                    };
                    asked += 1;
                    if edge != expected.then_some(top.border) {
                        wrong.push(format!("{} tick {t} wheel {w}: {edge:?}", m.name));
                    }
                }
            }
        }
        lab.mark("T2", who, &format!("wheel-ticks of {asked} with another edge fact"), wrong.len() as f64, "", AtMost(0.0));
        lab.recorded("T2", who, "wheel-ticks the arithmetic leaves open; the first that are wrong",
            format!("{skipped}; {:?}", &wrong[..wrong.len().min(6)]));
    }
}

/// The largest distance between two runs' cars, and the largest difference of their headings in degrees.
fn apart(a: &Run, b: &Run) -> (f64, f64) {
    a.ticks.iter().zip(&b.ticks).fold((0.0, 0.0), |(place, turn), (a, b)| {
        let d = (a.end.pose.translation - b.end.pose.translation).length() as f64;
        let h = (a.end.heading() - b.end.heading()).abs() as f64;
        (f64::max(place, d), f64::max(turn, h))
    })
}

/// P1 to P4: how the ground is cut into boxes.
fn pieces(lab: &mut Lab) {
    heading("P1 to P4, ground in pieces");
    let whole = Manoeuvre::row("Row of one box", vec![Solid::new(RIGHT, 0.12, (-490.0, 460.0))]);
    let turned = Manoeuvre::row("Row from the far end", row_of(0.12, 95, 10.0, RIGHT, 0.0).into_iter().rev().collect());
    let joint = {
        let m = e2(0.12);
        let solid = m.solids[0];
        let (left, right) = (solid.centre.x - 20.0, solid.centre.x + 20.0);
        let (near, far) = (solid.centre.z + 20.0, solid.centre.z - 20.0);
        let solids = vec![Solid::new((left, 0.78), 0.12, (far, near)), Solid::new((0.78, right), 0.12, (far, near))];
        Manoeuvre { name: "P3 two boxes".into(), solids, ..m }.ticks(120)
    };
    let side = {
        let m = f1();
        let (face, h) = m.side.unwrap();
        let solids = (0..100).map(|k| Solid::new((face, face + 4.0), h, (20.0 - 1.2 * (k + 1) as f32, 20.0 - 1.2 * k as f32)));
        Manoeuvre { name: "P4 100 boxes".into(), solids: solids.collect(), ..m }
    };
    for line in OPTIONS {
        let who = line.name();
        let one = lab.run(&row(), line);
        for (id, other) in [("P1", lab.run(&whole, line)), ("P2", lab.run(&turned, line))] {
            let (place, turn) = apart(&one, &other);
            lab.mark(id, who, "the largest distance between the two cars", place, "m", AtMost(0.001));
            lab.mark(id, who, "the largest difference of heading", turn, "°", AtMost(0.01));
            let ticks = (0..one.len()).filter(|&t| one.facts(t) != other.facts(t)).count();
            lab.mark(id, who, "ticks with other facts", ticks as f64, "ticks", AtMost(0.0));
            let edges: usize = [&one, &other].iter().map(|run| (0..run.len()).filter(|&t| run.answered(t)).count()).sum();
            lab.mark(id, who, "ticks with an edge fact in either", edges as f64, "ticks", AtMost(0.0));
            let same = one.ticks.iter().zip(&other.ticks).all(|(a, b)| a.end == b.end);
            lab.recorded(id, who, "pose and velocity the same bit for bit", same);
        }
        let (one, two) = (lab.run(&e2(0.12), line), lab.run(&joint, line));
        let (place, turn) = apart(&one, &two); // over the shorter run's 120 ticks
        lab.mark("P3", who, "the largest distance between the two cars", place, "m", AtMost(0.005));
        lab.mark("P3", who, "the largest difference of heading", turn, "°", AtMost(0.05));
        let first = |run: &Run, w: usize| (0..120).find(|&t| run.stands(t, w));
        let late = [0, 1].map(|w| match (first(&one, w), first(&two, w)) {
            (Some(a), Some(b)) => a.abs_diff(b) as f64,
            (None, None) => 0.0,
            _ => f64::INFINITY,
        });
        lab.mark("P3", who, "a front wheel's first stand, ticks apart", late[0].max(late[1]), "ticks", AtMost(1.0));
        lab.mark("P3", who, "facts that name another border", strangers(&[&one, &two]), "", AtMost(0.0));

        let (one, many) = (lab.run(&f1(), line), lab.run(&side, line));
        let (place, turn) = apart(&one, &many);
        lab.mark("P4", who, "the largest distance between the two cars", place, "m", AtMost(0.005));
        lab.mark("P4", who, "the largest difference of heading", turn, "°", AtMost(0.05));
        let first = |run: &Run, w: usize| (0..run.len()).find(|&t| run.has_edge(t, w));
        let late = [1, 3].map(|w| match (first(&one, w), first(&many, w)) {
            (Some(a), Some(b)) => a.abs_diff(b) as f64,
            (None, None) => 0.0,
            _ => f64::INFINITY,
        });
        lab.mark("P4", who, "a right wheel's first edge fact, ticks apart", late[0].max(late[1]), "ticks", AtMost(1.0));
        lab.mark("P4", who, "facts that name another border", strangers(&[&one, &many]), "", AtMost(0.0));
        let standing: usize = [&one, &many]
            .iter()
            .map(|run| (0..run.len()).flat_map(|t| (0..4).map(move |w| (t, w))).filter(|&(t, w)| run.has_standing(t, w)).count())
            .sum();
        lab.mark("P4", who, "wheel-ticks with the standing fact in either", standing as f64, "", AtMost(0.0));
    }
}

/// Facts in the runs that name a border other than the one every box of theirs carries.
fn strangers(runs: &[&Rc<Run>]) -> f64 {
    let named = |run: &Run| {
        (0..run.len())
            .flat_map(|t| run.facts(t))
            .flat_map(|(edge, standing)| [edge, standing])
            .flatten()
            .filter(|border| *border != ONE)
            .count()
    };
    runs.iter().map(|run| named(run)).sum::<usize>() as f64
}

/// splitmix64, as README.md gives it.
struct Draws(u64);

impl Draws {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Even over [low, high).
    fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * ((self.next() >> 11) as f64 / (1u64 << 53) as f64)
    }
}

fn world_of(solids: &[Solid]) -> PhysicsWorld {
    let mut physics = crate::world::new_physics();
    for solid in solids {
        physics.insert_collider(solid.collider(), None);
    }
    physics.detect_collisions(&(), &());
    physics
}

/// P5's poses: 1,000 of an edge at a joint and 1,000 of a face at a joint.
fn poses() -> (Vec<Hung>, Vec<Hung>) {
    let car = Car::sedan();
    let hung = |hp: Vector, d: Vector, a: Vector| Hung {
        hp,
        d,
        a,
        rest: car.rests[0],
        radius: car.radius,
        half_width: car.half_width,
    };
    let mut draws = Draws(2241);
    let edges: Vec<Hung> = (0..1000)
        .map(|_| {
            let before = draws.between(0.2357, 0.2598) as f32;
            let aside = draws.between(-0.15, 0.15) as f32;
            let turn = draws.between(-5.0, 5.0) as f32 * DEGREE;
            let lean = draws.between(-5.0, 5.0) as f32 * DEGREE;
            let leaned = rotation_from_angle(Vector::Z * lean);
            let a = leaned * (rotation_from_angle(Vector::Y * turn) * Vector::X);
            hung(Vector::new(aside, 0.45, before), leaned * -Vector::Y, a)
        })
        .collect();
    let faces: Vec<Hung> = (0..1000)
        .map(|_| {
            let heading = draws.between(1.0, 10.0) as f32 * DEGREE;
            let beyond = draws.between(-0.01, 0.01) as f32;
            let along = draws.between(-0.15, 0.15) as f32;
            let (sin, cos) = fmath::sin_cos(heading);
            let chord = (car.radius * car.radius - 0.2f32 * 0.2).sqrt();
            let x = beyond - car.half_width * cos - chord * sin;
            hung(Vector::new(x, 0.45, -40.0 + along), -Vector::Y, Vector::new(cos, 0.0, sin))
        })
        .collect();
    (edges, faces)
}

/// P5: seeded wheel poses at the thresholds and across joints, with no car.
fn seeded(lab: &mut Lab) {
    heading("P5, seeded cases");
    let (edges, faces) = poses();
    let block = |h: f32| vec![Solid::new((-20.0, 20.0), h, (-40.0, 0.0))];
    let halves = vec![Solid::new((-20.0, 0.0), 0.12, (-40.0, 0.0)), Solid::new((0.0, 20.0), 0.12, (-40.0, 0.0))];
    let side = |h: f32| vec![Solid::new((0.0, 4.0), h, (-100.0, 20.0))];
    let hundred: Vec<Solid> = (0..100)
        .map(|k| Solid::new((0.0, 4.0), 0.12, (20.0 - 1.2 * (k + 1) as f32, 20.0 - 1.2 * k as f32)))
        .collect();
    let families = [
        ("an edge at a joint", edges, block(0.12), halves, block(0.121)),
        ("a face at a joint", faces, side(0.12), hundred, side(0.121)),
    ];
    for (name, poses, one, many, higher) in families {
        let worlds = [world_of(&one), world_of(&many), world_of(&higher)];
        let (mut other, mut threshold, mut threshold_other) = (0, 0, 0);
        let (mut both, mut s_off, mut p_off, mut n_off) = (0, 0.0f32, 0.0f32, 0.0f32);
        let (mut compared, mut told) = (0, 0);
        let mut counts = [0usize; 4];
        for wheel in &poses {
            let met = [0, 1, 2].map(|k| meet(wheel, &worlds[k], None));
            let facts = [0, 1].map(|k| Fact::of(wheel, &met[k], None).borders());
            counts[0] += met[0].sweep.is_some() as usize;
            counts[1] += met[0].answers as usize;
            counts[2] += facts[0].1.is_some() as usize;
            counts[3] += met[0].sweep.is_some_and(|s| !s.counts) as usize;
            let at_threshold = met[..2].iter().any(|met| {
                let Some(sweep) = met.sweep else { return false };
                let level = (sweep.n.dot(-wheel.d) - LEAST_UP).abs() < 0.0005;
                level || met.ray.is_some_and(|ray| {
                    (ray.s - sweep.s - EPS).abs() < 0.0005 || ((sweep.p - ray.q).dot(ray.n) - EPS).abs() < 0.0005
                })
            });
            let differs = met[0].answers != met[1].answers || facts[0] != facts[1];
            if at_threshold {
                threshold += 1;
                threshold_other += differs as usize;
            } else {
                other += differs as usize;
            }
            if let ([true, true], Some(a), Some(b)) = ([met[0].answers, met[1].answers], met[0].sweep, met[1].sweep) {
                both += 1;
                s_off = s_off.max((a.s - b.s).abs());
                p_off = p_off.max((nearest_in_centre_plane(wheel, &a) - nearest_in_centre_plane(wheel, &b)).length());
                n_off = n_off.max((a.n - b.n).abs().max_element());
            }
            if let ([true, true], Some(a), Some(b)) = ([met[0].answers, met[2].answers], met[0].sweep, met[2].sweep) {
                compared += 1;
                told += ((a.s - b.s).abs() > 0.0005) as usize;
            }
        }
        lab.mark("P5", "all", &format!("{name}: poses whose answer or facts differ"), other as f64, "", AtMost(0.0));
        lab.mark("P5", "all", &format!("{name}: s_sw's largest difference"), s_off as f64, "m", AtMost(0.0005));
        lab.mark("P5", "all", &format!("{name}: p_c's largest difference"), p_off as f64, "m", AtMost(0.001));
        lab.mark("P5", "all", &format!("{name}: the normal's largest difference"), n_off as f64, "", AtMost(0.002));
        let share = told as f64 / compared as f64;
        lab.mark("P5", "all", &format!("{name}: control, 0.001 m higher is told"), share, "", AtLeast(0.9));
        lab.recorded("P5", "all", &format!("{name}: poses at a threshold, and how many of those differ"), format!("{threshold}; {threshold_other}"));
        lab.recorded("P5", "all", &format!("{name}: of 1,000: the sweep hit, answered, standing, hit and not counted; both answered; compared"),
            format!("{counts:?}; {both}; {compared}"));
    }
}

/// MG1 and MG2's runs: the block, the slab on a body, the car moved onto it.
fn moving(kind: SlabBody) -> Manoeuvre {
    let m = Manoeuvre::block(format!("MG {kind:?}"), 0.12, 90.0);
    Manoeuvre {
        slab: Some((kind, FACE + 2.90)),
        point: Point::FrontAxle,
        x: 0.0,
        z: FACE + 10.0,
        then: Then::Along { z: FACE + 0.20 },
        named: Named::AxleToFace(0.20),
        ticks: 30,
        ..m
    }
}

fn moving_ground(lab: &mut Lab) {
    heading("MG1 and MG2, a body that can move under the rear wheels");
    let fixed_today = lab.plain(&moving(SlabBody::Fixed), Line::Today);
    for (id, kind) in [("MG1", SlabBody::Kinematic), ("MG2", SlabBody::Dynamic)] {
        let today = lab.plain(&moving(kind), Line::Today);
        // Today's lines, the moving slab against the fixed one: the car alone is compared.
        let told = today.ticks.iter().zip(&fixed_today.ticks).filter(|(a, b)| a.end != b.end).count();
        for line in OPTIONS {
            let who = line.name();
            let run = lab.plain(&moving(kind), line);
            lab.mark(id, who, "ticks that differ from today's lines", differing(&today, &run), "ticks", AtMost(0.0));
            let edges = [0, 1].iter().filter(|&&w| run.has_edge(0, w)).count();
            lab.mark(id, who, "front wheels with the edge fact at the placing", edges as f64, "", AtLeast(2.0));
            if line != Line::W1 {
                let plates = run.ticks.iter().filter(|tick| tick.note.as_ref().unwrap().plates).count();
                lab.mark(id, who, "ticks that used plates", plates as f64, "ticks", AtMost(0.0));
                let back = |t: usize| run.ticks[t].note.as_ref().unwrap().back == Some(Back::CanMove);
                let wrong = (0..run.len()).filter(|&t| back(t) != run.answered(t)).count();
                lab.mark(id, who, "ticks given back otherwise than where a sweep answered", wrong as f64, "ticks", AtMost(0.0));
                lab.mark(id, who, "the tick of the placing is given back", back(0) as u8 as f64, "", AtLeast(1.0));
                let fixed = lab.plain(&moving(SlabBody::Fixed), line);
                let what = "control: with a fixed slab, ticks that differ from today's lines";
                lab.mark(id, who, what, differing(&fixed_today, &fixed), "ticks", AtLeast(1.0));
            }
            let what = "control: today's lines, ticks the car moves otherwise on the moving slab";
            lab.mark(id, who, what, told as f64, "ticks", AtLeast(1.0));
        }
    }
}

/// SA1.
fn the_same_twice(lab: &mut Lab) {
    heading("SA1, the same run twice");
    for line in OPTIONS {
        for m in [e2(0.12), e5(30.0, KMH_15), d1(), f1(), n(1, 50.0, 0, 8), flc(), row()] {
            let one = lab.run(&m, line);
            let two = lab.once(&m, line, Way::Plain);
            lab.mark("SA1", line.name(), &format!("{}: ticks that differ", m.name), differing(&one, &two), "ticks", AtMost(0.0));
        }
        let faster = Manoeuvre { then: Then::Set { ahead: KMH_15 * KMH + 0.001, right: 0.0 }, ..e2(0.12) };
        let (one, two) = (lab.run(&e2(0.12), line), lab.once(&faster, line, Way::Plain));
        let differ = differing(&one, &two);
        lab.mark("SA1", line.name(), "control: 0.001 m/s faster, ticks that differ", differ, "ticks", AtLeast(1.0));
    }
}

/// SA2.
fn restored(lab: &mut Lab) {
    heading("SA2, a run restored from a snapshot goes on the same");
    for line in OPTIONS {
        // For W1 the ticks are W3's.
        let finds = if line == Line::W1 { Line::W3 } else { line };
        let first_answer = |run: &Run| (0..run.len()).find(|&t| run.answered(t));
        let edge = lab.run(&e2(0.12), finds);
        let drop = lab.run(&d1(), finds);
        let face = lab.run(&f1(), finds);
        let long = lab.run(&row(), finds);
        let stood = (0..edge.len()).find(|&t| edge.stands(t, 0) || edge.stands(t, 1));
        let falls = (0..drop.len()).find(|&t| [0, 1].iter().any(|&w| drop.g(t, w) < drop.g(0, w) - 0.005));
        let joint = (0..long.len()).find(|&t| {
            [1, 3].iter().any(|&w| { let z = long.after(t, w).q.z / 10.0; (z - z.round()).abs() * 10.0 < 0.05 })
        });
        // A snapshot is taken after the tick; FLc's after that many ticks.
        let takes = [
            (e2(0.12), vec![first_answer(&edge), stood]),
            (d1(), vec![falls]),
            (f1(), vec![first_answer(&face)]),
            (flc(), [50, 115, 590, 655, 899].map(|t| Some(t - 1)).to_vec()),
            (row(), vec![joint]),
        ];
        for (m, ticks) in takes {
            let whole = lab.run(&m, line);
            for tick in ticks {
                let Some(tick) = tick else {
                    lab.not_reached("SA2", line.name(), &format!("{}: the tick of the snapshot", m.name));
                    continue;
                };
                let plates = if whole.ticks[tick].note.as_ref().unwrap().plates { ", a tick with plates" } else { "" };
                let what = format!("{}: ticks that differ after tick {tick}'s snapshot{plates}", m.name);
                set(line, Way::Plain, true);
                let mut sim = m.begin();
                for t in 0..=tick {
                    let input = m.input(&sim, t);
                    sim.step(input);
                }
                let mut again = match Sim::from_snapshot(&sim.snapshot()) {
                    Ok(again) => again,
                    Err(refused) => {
                        println!("  SA2: {} {}: the snapshot of tick {tick} was refused: {refused}", m.name, line.name());
                        lab.mark("SA2", line.name(), &what, f64::INFINITY, "ticks", AtMost(0.0));
                        continue;
                    }
                };
                let resumed: Vec<Tick> = (tick + 1..m.ticks)
                    .map(|t| {
                        let input = m.input(&again, t);
                        step(&mut again, input)
                    })
                    .collect();
                let facts = |tick: &Tick| tick.note.as_ref().unwrap().wheels.iter().map(|w| w.fact).collect::<Vec<_>>();
                let wrong = resumed
                    .iter()
                    .zip(&whole.ticks[tick + 1..])
                    .filter(|(now, was)| now.hash != was.hash || facts(now) != facts(was))
                    .count();
                lab.take_ticks(&m.name, &format!("{} {} resumed", m.name, line.name()), &resumed);
                lab.mark("SA2", line.name(), &what, wrong as f64, "ticks", AtMost(0.0));
            }
        }
    }
}

// ----------------------------------------------------------------------------- what is recorded only (6.4)

/// How an edge run ended, in words.
fn edges(run: &Run) -> String {
    let touch = run.first_touch();
    let stood = run.stood(&[0, 1]);
    let at_touch = touch.map_or("not reached".into(), |t| format!("{:.3} m/s", run.at(t).speed()));
    let past = run.passes(1.5).map_or("not reached".into(), |t| {
        let energy = touch.map_or(f64::NAN, |touch| run.energy(t) - run.energy(touch.saturating_sub(1)));
        format!("{:.3} m/s, energy {energy:+.0} J", run.at(t).speed())
    });
    let end = run.axle(run.len() - 1).z - run.face_z;
    format!(
        "at first touch {at_touch}; front wheels both stand {}; highest g {:.4} m; 1.5 m past: {past}; axle at the end {end:+.3} m",
        stood.map_or("never".into(), |t| format!("at tick {t}")),
        run.highest(&[0, 1]),
    )
}

fn recorded_edges(lab: &mut Lab) {
    heading("recorded only: the edge");
    let mut drives = Vec::new();
    for h in [0.025, 0.05] {
        drives.push(e1(h).recorded());
    }
    drives.push(Manoeuvre::block_from_body("E1 0.150 m", 0.15, 0.5).kmh(3.0).recorded());
    for h in [0.025, 0.05, 0.08, 0.12] {
        drives.push(Manoeuvre::block(format!("E1 at 5 km/h {h:.3} m"), h, 90.0).kmh(5.0).recorded());
    }
    drives.push(Manoeuvre::block_from_body("E1 at 5 km/h 0.150 m", 0.15, 0.5).kmh(5.0).recorded());
    for h in [0.08f32, 0.12] {
        let before = (2.0 * 0.32 * h - h * h).sqrt() + 0.05;
        let m = Manoeuvre::block(format!("from rest {h:.3} m"), h, 90.0);
        let m = Manoeuvre { point: Point::FrontAxle, x: 0.0, z: FACE + before, named: Named::AxleToFace(before), ..m };
        drives.push(m.pedals(Pedals::Press).recorded());
    }
    for m in &drives {
        for line in OPTIONS {
            let run = lab.run(m, line);
            lab.recorded("E", line.name(), &m.name, edges(&run));
        }
    }
    // The runs of the marks, the same reductions; and E1's rocking.
    for m in [e1(0.08), e1(0.12), e2(0.08), e2(0.12), e3(), e5(45.0, 2.0), e5(45.0, 15.0), e5(30.0, 2.0), e5(30.0, 15.0)] {
        for line in OPTIONS {
            let run = lab.run(&m, line);
            lab.recorded("E", line.name(), &m.name, edges(&run));
            if m.name.starts_with("E1") {
                let last: Vec<f32> = (run.len() - 60..run.len()).map(|t| run.at(t).pitch()).collect();
                let (low, high) = last.iter().fold((f32::MAX, f32::MIN), |(l, h), &x| (l.min(x), h.max(x)));
                lab.recorded("E1", line.name(), &format!("{}: the pitch over its last 60 ticks", m.name), format!("{low:.3}° to {high:.3}°"));
            }
        }
    }
    let flat = lab.run(&e2_flat(), Line::W1);
    for m in [e1(0.12), e2(0.12), e5(30.0, KMH_15)] {
        let m = m.recorded();
        for line in [Line::W2n, Line::W3] {
            for (step_seven, name) in [(true, "with step 7"), (false, "without step 7")] {
                let run = lab.run_as(&m, line, Way::Recorded, step_seven);
                let cost = run.passes(1.5).map_or("-".into(), |t| format!("{:.3} m/s", flat.at(flat.passes(1.5).unwrap()).speed() - run.at(t).speed()));
                let (low, high) = run.extremes(Motion::pitch);
                let (left, right) = run.extremes(Motion::roll);
                let body = run.body_contact().map_or("no".into(), |t| format!("at tick {t}"));
                lab.recorded("-7", line.name(), &format!("{} {name}", m.name),
                    format!("{}; costs {cost}; pitch {low:.2}° to {high:.2}°, roll {left:.2}° to {right:.2}°; the body touches: {body}", edges(&run)));
            }
        }
    }
}

fn recorded_faces(lab: &mut Lab) {
    heading("recorded only: the face");
    let mut drives = Vec::new();
    for angle in [2.0, 10.0, 15.0, 20.0] {
        for kmh in [3.0, 8.0, 15.0] {
            let (gap, ticks) = if angle < 5.0 { (0.05, 360) } else { (0.15, 240) };
            drives.push(Manoeuvre::side(format!("F1 {angle:.0}° {kmh:.0} km/h"), 0.12, angle, gap).kmh(kmh).ticks(ticks));
        }
    }
    drives.push(Manoeuvre::side("F1 5° 60 km/h", 0.12, 5.0, 0.15).kmh(60.0));
    drives.push(Manoeuvre::side("F1 Side(0.20)", 0.20, 5.0, 0.15).kmh(8.0));
    let parallel = |name: &str, gap: f32, right: f32| {
        // Heading 0: the tyres' sides are 0.105 m outside the wheels' centres.
        let m = Manoeuvre::side(name, 0.12, 0.0, gap);
        Manoeuvre { named: Named::TyresToSide(gap), then: Then::Set { ahead: 0.0, right }, ..m }
    };
    drives.push(parallel("full lock at rest", 0.05, 0.0).pedals(Pedals::BrakeAtLock));
    drives.push(parallel("sideways 0.5 m/s", 0.003, 0.5));
    for m in drives {
        for line in OPTIONS {
            let run = lab.run(&m.clone().recorded(), line);
            lab.recorded("F", line.name(), &m.name, faces(&run));
        }
    }
    for m in [f1(), beside("F4", 0.005, None), beside("F5", 0.005, Some(0.2))] {
        for line in OPTIONS {
            let run = lab.run(&m, line);
            lab.recorded("F", line.name(), &m.name, faces(&run));
        }
    }
}

fn recorded_rest(lab: &mut Lab) {
    heading("recorded only: strips at 56 and 62 km/h, a one-sided drop, braking, the body");
    for kmh in [56.0, 62.0] {
        for line in OPTIONS {
            let (mut not_shorter, mut unmet) = (0, 0);
            for phase in 0..32 {
                let m = n(3, kmh, phase, 32).recorded();
                let run = lab.once(&m, line, Way::Recorded);
                not_shorter += (shortening(&run, 0, 0.05).min(shortening(&run, 1, 0.05)) < 0.005) as usize;
                let met = (0..run.len()).any(|t| [0, 1].iter().any(|&w| run.has_edge(t, w) || run.has_standing(t, w)));
                unmet += !met as usize;
            }
            lab.recorded("N3", line.name(), &format!("{kmh} km/h, 32 phases: a front wheel not shortened by 0.005 m; the strip not met at all"),
                format!("{not_shorter}; {unmet}"));
        }
    }
    let one_sided = {
        let mut m = Manoeuvre::top("one side off Top(0.12)", 0.12).kmh(30.0).recorded();
        m.solids.push(Solid::new((-20.0, 0.0), 0.12, (m.face_z - 40.0, m.face_z)));
        m
    };
    let braking = Manoeuvre::block_from_body("braking at a kerb", 0.12, 3.0).kmh(30.0).pedals(Pedals::Brake).ticks(240).recorded();
    let body = Manoeuvre::block_from_body("B1 Block(0.20)", 0.20, 0.5).kmh(5.0).recorded();
    for line in OPTIONS {
        let who = line.name();
        let run = lab.run(&one_sided, line);
        let fall = (1..run.len()).flat_map(|t| [1, 3].map(|w| (run.g(t, w) - run.g(t - 1, w)).abs())).fold(0.0, f32::max);
        let (left, right) = run.extremes(Motion::roll);
        lab.recorded("D", who, &one_sided.name, format!("a right wheel's largest change of g in a tick {fall:.4} m; roll {left:.2}° to {right:.2}°"));

        let run = lab.run(&braking, line);
        let front = |t: usize| run.at(t).pose * run.car.front();
        let crosses = (0..run.len()).find(|&t| front(t).z < FACE);
        let before: Vec<usize> = (0..crosses.unwrap_or(run.len())).collect();
        let lowest = before.iter().map(|&t| front(t).y).fold(f32::MAX, f32::min);
        let at = crosses.map_or("never".into(), |t| format!("at {:.2} km/h, pitch {:.2}°, {:.4} m up", run.at(t).speed() * 3.6, run.at(t).pitch(), front(t).y));
        let body_at = run.body_contact().map_or("no".into(), |t| format!("at tick {t}"));
        lab.recorded("B", who, &braking.name, format!("the front edge's lowest height before the face {lowest:.4} m; it crosses the face {at}; the body touches: {body_at}"));

        let run = lab.run(&body, line);
        let past = (0..=run.len()).map(|t| FACE - (run.at(t).pose * run.car.front()).z).fold(f32::MIN, f32::max);
        let body_at = run.body_contact().map_or("no".into(), |t| format!("at tick {t}"));
        lab.recorded("B1", who, &body.name, format!("the body touches: {body_at}; first touch {:?}; wheel-ticks standing {}; the body's front goes {past:.4} m past the face",
            run.first_touch(), run.standing_ticks(&[0, 1, 2, 3])));

        let run = lab.run(&e3(), line);
        let gap = (0..=run.len())
            .filter(|&t| (run.at(t).pose * run.car.front()).z < FACE)
            .map(|t| {
                let under = |z: f32| (run.at(t).pose * Vector::new(0.0, run.car.front().y, z)).y - 0.12;
                let back = run.car.body_centre.z + run.car.body_half.z;
                under(run.car.front().z).min(under(back).max(under(run.car.front().z)))
            })
            .fold(f32::MAX, f32::min);
        lab.recorded("B1", who, "E3: the body's front edge above the 12 cm kerb, at the least",
            format!("{gap:.4} m; the body touches: {:?}", run.body_contact()));
    }
}

/// The research note's claims, measured with W1.
fn the_notes_claims(lab: &mut Lab) {
    heading("the research note's claims, measured with W1 (borders.md:314-322)");
    for m in [e1(0.12), e2(0.12)] {
        let run = lab.run(&m, Line::W1);
        match (0..run.len()).find(|&t| run.has_standing(t, 1)) {
            Some(t) => {
                let axle = run.axle(t).z - FACE;
                let (before, after) = (run.after(t.saturating_sub(1), 1).force, run.after(t, 1).force);
                lab.recorded("note", "W1", &format!("{}: where the axle is when the wheel's support changes; the force's step", m.name),
                    format!("{axle:+.4} m before the face; {before:.0} N to {after:.0} N"));
            }
            None => lab.recorded("note", "W1", &format!("{}: the wheel's support", m.name), "never changes"),
        }
        let stands = run.standing_ticks(&[0, 1]);
        lab.recorded("note", "W1", &format!("{}: ticks a front wheel stands", m.name), stands);
    }
    let run = lab.run(&f1(), Line::W1);
    let jump = (0..run.len()).find(|&t| run.has_standing(t, 1));
    let overlap = jump.and_then(|t| run.overlap(t.saturating_sub(1), 1));
    lab.recorded("note", "W1", "F1: the overlap in the tick before the right front wheel jumps", format!("{overlap:?} m, tick {jump:?}"));
    let run = lab.run(&d1(), Line::W1);
    let apart: Vec<usize> = (0..4).map(|w| (0..run.len()).filter(|&t| !run.after(t, w).contact).count()).collect();
    lab.recorded("note", "W1", "D1: ticks without contact, by wheel", format!("{apart:?}"));
}

/// K0-4, K0-8 and U1, over every run; and the marks that were not passed.
fn close(lab: &mut Lab) {
    heading("over every run");
    lab.recorded("K0-4", "all", "runs made; ticks that used plates", format!("{}; {}", lab.made, lab.plated));
    let [length, point, normal] = lab.worst;
    lab.mark("K0-4", "all", "a length from the one asked, clamped", length as f64, "m", AtMost(0.0002));
    lab.mark("K0-4", "all", "a contact point from its place", point as f64, "m", AtMost(0.0002));
    lab.mark("K0-4", "all", "a normal from the plate's", normal as f64, "", AtMost(0.0001));
    lab.mark("K0-4", "all", "plates the library's ray missed", lab.misses as f64, "", AtMost(0.0));
    let back = lab.back.clone();
    lab.recorded("K0-4", "all", "ticks given back, by run and reason", format!("{back:?}"));
    lab.mark("K0-8", "all", "runs that did not start as written", lab.off.len() as f64, "runs", AtMost(0.0));
    if !lab.off.is_empty() {
        println!("  off: {:?}", lab.off);
    }
    lab.mark("U1", "all", "runs with a number that is not finite", lab.not_finite.len() as f64, "runs", AtMost(0.0));
    for line in OPTIONS {
        let lean = lab.leaning.get(line.name()).copied().unwrap_or(f32::NAN);
        lab.mark("U1", line.name(), "the largest pitch or roll of a run of a gate or a mark", lean as f64, "°", AtMost(20.0));
    }
    heading("not passed");
    let mut bad: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (id, who, result) in lab.results.iter().filter(|(_, _, result)| *result != "ok") {
        let said = format!("{id}{}", if *result == "FAIL" { "" } else { " (not reached)" });
        let of = bad.entry(who).or_default();
        if !of.contains(&said) {
            of.push(said);
        }
    }
    for (who, ids) in bad {
        println!("  {who:<5}: {}", ids.join(", "));
    }
    println!("  {} marks printed", lab.results.len());
}

// --------------------------------------------------------------------------------------------- sixty ticks in full

fn v3(v: Vector) -> String {
    format!("{:.4},{:.4},{:.4}", v.x, v.y, v.z)
}

/// Sixty ticks of a run in full, from the tick before its first touch.
fn in_full(m: &Manoeuvre) {
    for line in OPTIONS {
        let run = m.make(line, Way::Recorded, true);
        println!("\n{}", run.head());
        let from = run.first_touch().unwrap_or(0).saturating_sub(1);
        print_ticks(&run, from..(from + 60).min(run.len()));
    }
}

fn print_ticks(run: &Run, ticks: std::ops::Range<usize>) {
    for t in ticks {
        let (tick, at) = (&run.ticks[t], run.at(t));
        let note = tick.note.as_ref().unwrap();
        println!(
            "t{t} at {} v {} w {} fwd {:.3} hd {:.2} pt {:.2} rl {:.2} E {:.1} w' {} {:016x}{}{}",
            v3(at.pose.translation),
            v3(at.v),
            v3(at.w),
            at.speed(),
            at.heading(),
            at.pitch(),
            at.roll(),
            run.energy(t),
            note.rate_after.map_or("-".into(), v3),
            tick.hash,
            if tick.touched { " BODY" } else { "" },
            match (note.plates, note.back) {
                (true, _) => " plates".into(),
                (_, Some(back)) => format!(" back:{back:?}"),
                _ => String::new(),
            },
        );
        for w in 0..run.wheels() {
            let (wheel, after) = (run.note(t, w), run.after(t, w));
            let mut text = format!(
                " {w} L {:.4}{} g {:.4} F {:.0} q {} n {}",
                after.length,
                if after.contact { "" } else { "!" },
                run.g(t, w),
                after.force,
                v3(after.q),
                v3(after.n),
            );
            text += &wheel.met.ray.map_or(" ray -".into(), |ray| format!(" ray {:.4}", ray.s));
            if let Some(sweep) = wheel.met.sweep {
                let (index, _) = sweep.collider.into_raw_parts();
                text += &format!(" sw {:.4} p {} n {} c{index} u {:.3}", sweep.s, v3(sweep.p), v3(sweep.n), sweep.n.dot(-wheel.hung.d));
            }
            if let Some(lift) = run.lift_asked(t, w) {
                text += &format!(" ask {lift:.4}");
            }
            text += &format!(" {:?}", wheel.rule);
            if wheel.torque != Vector::ZERO {
                text += &format!(" T {}", v3(wheel.torque));
            }
            if let Some(face) = wheel.face {
                text += &format!(" J {:.2}{} left {:.4}", face.impulse, if face.capped { " cap" } else { "" }, face.left);
            }
            if let Some(edge) = wheel.fact.edge {
                text += &format!(" EDGE {}:{} {:.3}", edge.border.source, edge.border.number, edge.speed);
            }
            if let Some(border) = wheel.fact.standing {
                text += &format!(" STAND {}:{}", border.source, border.number);
            }
            if let Some((_, height)) = run.side.filter(|_| w % 2 == 1) {
                text += &run.overlap(t, w).map_or(format!(" over none({height})"), |o| format!(" over {o:.4}"));
            }
            println!("{text}");
        }
    }
}

#[test]
fn ticks1() {
    release();
    in_full(&e2(0.12));
    in_full(&e1(0.12));
}

#[test]
fn ticks2() {
    release();
    in_full(&e5(30.0, KMH_15));
    in_full(&f1());
}

#[test]
fn ticks3() {
    release();
    in_full(&n(1, 50.0, 0, 8));
    in_full(&d1());
}

// ------------------------------------------------------------ where the failures come from (README.md, "Added")

/// Median, 95th centile and largest.
fn centiles(mut values: Vec<f64>) -> String {
    if values.is_empty() {
        return "none".into();
    }
    values.sort_by(f64::total_cmp);
    let at = |share: f64| values[((values.len() - 1) as f64 * share) as usize];
    format!("{:.6} {:.6} {:.6}", at(0.5), at(0.95), at(1.0))
}

#[test]
fn cast() {
    release();
    let mut lab = Lab::default();
    heading("the reference against plain points");
    let (edges, faces) = poses();
    let block = |along: f32, deep: f32| Solid::new((-along / 2.0, along / 2.0), 0.12, (-deep, 0.0));
    let side = |along: f32, deep: f32| Solid::new((0.0, deep), 0.12, (-40.0 - along / 2.0, -40.0 + along / 2.0));
    let circle: Vec<(f64, f64)> = (0..200_000).map(|k| (k as f64 / 200_000.0 * std::f64::consts::TAU).sin_cos()).collect();
    for (name, poses, solid) in [("an edge", &edges, block(40.0, 40.0)), ("a face", &faces, side(120.0, 4.0))] {
        let world = world_of(&[solid]);
        let (_, collider) = world.colliders.iter().find(|(_, c)| border_of(c).is_some()).unwrap();
        let solid = WideBox::of(collider);
        let off: Vec<f64> = poses[..100]
            .iter()
            .filter_map(|wheel| {
                let (s, _) = solid.first_contact(wheel);
                (s <= wheel.rest as f64).then(|| (solid.by_points(wheel, &circle) - s).abs())
            })
            .collect();
        let worst = off.iter().copied().fold(0.0, f64::max);
        lab.recorded("CAST", "all", &format!("{name}: contacts compared; the reference from the points, the largest"),
            format!("{}; {worst:.7} m: {}", off.len(), if worst <= 0.0001 { "within 0.1 mm" } else { "NOT WITHIN 0.1 mm" }));
    }
    heading("the library's sweep against the reference, P5's poses, one solid");
    for (along, deep) in [(120.0, 4.0), (40.0, 40.0), (40.0, 4.0), (12.0, 4.0), (4.0, 4.0), (1.2, 4.0), (1.2, 1.2)] {
        for (name, poses, solid) in [("an edge", &edges, block(along, deep)), ("a face", &faces, side(along, deep))] {
            let what = format!("{name}, {along} x {deep} m");
            against_reference(&mut lab, &what, poses, &world_of(&[solid]), library_sweep);
        }
    }
    looks(&mut lab);
}

/// How far a way to find the sweep's contact is from the reference, over some poses.
fn against_reference(lab: &mut Lab, what: &str, poses: &[Hung], world: &PhysicsWorld, by: Sweeping) {
    let (mut alone, mut only_reference, mut early) = (0, 0, 0);
    let (mut s_off, mut turned, mut p_off) = (Vec::new(), Vec::new(), Vec::new());
    for wheel in poses {
        match (by(wheel, world), reference_sweep(wheel, world)) {
            (Some(one), Some(two)) => {
                s_off.push((one.s - two.s).abs() as f64);
                early += (one.s < two.s - 0.0005) as usize;
                turned.push((one.n.cross(two.n).length().atan2(one.n.dot(two.n)) / DEGREE) as f64);
                let off = nearest_in_centre_plane(wheel, &one) - nearest_in_centre_plane(wheel, &two);
                p_off.push(off.length() as f64);
            }
            (Some(_), None) => alone += 1,
            (None, Some(_)) => only_reference += 1,
            (None, None) => {}
        }
    }
    let above = |limit: f64| s_off.iter().filter(|off| **off > limit).count();
    lab.recorded("CAST", "all", &format!("{what}: both; it alone; the reference alone"),
        format!("{}; {alone}; {only_reference}", s_off.len()));
    lab.recorded("CAST", "all", &format!("{what}: s_sw above 0.0005 m off, of those too early; above EPS"),
        format!("{}, {early}; {}", above(0.0005), above(EPS as f64)));
    lab.recorded("CAST", "all", &format!("{what}: s_sw's difference, median 95th largest, m"), centiles(s_off));
    lab.recorded("CAST", "all", &format!("{what}: the normals' angle, median 95th largest, °"), centiles(turned));
    lab.recorded("CAST", "all", &format!("{what}: p_c's difference, median 95th largest, m"), centiles(p_off));
}

#[test]
fn near() {
    release();
    println!("DIAGNOSTIC: the library's cast, against the part of each box near the wheel. These are the results of no option.");
    FOUND_BY.set(near_sweep);
    let mut lab = Lab::default();
    every_mark(&mut lab);
    looks(&mut lab);
}

#[test]
fn pace() {
    release();
    let mut lab = Lab::default();
    let (edges, faces) = poses();
    let families = [
        ("an edge, 40 x 40 m", edges, world_of(&[Solid::new((-20.0, 20.0), 0.12, (-40.0, 0.0))])),
        ("a face, 120 x 4 m", faces, world_of(&[Solid::new((0.0, 4.0), 0.12, (-100.0, 20.0))])),
    ];
    heading("against the reference, P5's poses");
    for (name, poses, world) in &families {
        against_reference(&mut lab, &format!("the quick arithmetic, {name}"), poses, world, quick_sweep);
        against_reference(&mut lab, &format!("the cut box, {name}"), poses, world, near_sweep);
    }
    heading("the time of one sweep, µs: the median, the least and the most of nine passes");
    let ways: [(&str, Sweeping); 3] =
        [("the plan's, the library's cast", library_sweep), ("the cut box", near_sweep), ("the quick arithmetic", quick_sweep)];
    for (name, poses, world) in &families {
        let mut times: [Vec<f64>; 3] = Default::default();
        for round in 0..9 {
            for k in 0..3 {
                let turn = (k + round) % 3;
                let begun = Instant::now();
                for wheel in poses {
                    black_box(ways[turn].1(black_box(wheel), world));
                }
                times[turn].push(begun.elapsed().as_secs_f64() * 1e6 / poses.len() as f64);
            }
        }
        for ((way, _), times) in ways.iter().zip(times) {
            let Spread { min, median, max } = spread(times);
            lab.recorded("PACE", "all", &format!("{name}: {way}"), format!("{median:.3} {min:.3} {max:.3}"));
        }
    }
}

#[test]
fn exact() {
    release();
    println!("DIAGNOSTIC: the sweep is the reference's, not the library's. These are the results of no option.");
    FOUND_BY.set(reference_sweep);
    let mut lab = Lab::default();
    every_mark(&mut lab);
    looks(&mut lab);
}

/// EN's largest rise read three ways (README.md, "Added").
#[test]
fn energy() {
    release();
    let ways: [(&str, Sweeping); 2] = [("the library's cast", library_sweep), ("the reference", reference_sweep)];
    for (name, by) in ways {
        FOUND_BY.set(by);
        let mut lab = Lab::default();
        heading(&format!("EN read three ways, with {name}: as written; from the tick after first touch; with the speed halfway"));
        for line in OPTIONS {
            for m in &en_runs() {
                let run = lab.run(m, line);
                let Some(touch) = run.first_touch() else {
                    lab.recorded("EN3", line.name(), &m.name, "no touch");
                    continue;
                };
                let before = touch.saturating_sub(1);
                let most = |from: usize, energy: &dyn Fn(usize) -> f64| {
                    (from..run.len()).map(|t| energy(t) - energy(before)).fold(f64::MIN, f64::max)
                };
                let (start, halfway) = (|t: usize| run.energy(t), |t: usize| run.energy_halfway(t));
                lab.recorded("EN3", line.name(), &m.name,
                    format!("{:+.1}; {:+.1}; {:+.1} J", most(touch, &start), most(touch + 1, &start), most(touch, &halfway)));
            }
        }
    }
}

/// The runs EN is read from.
fn en_runs() -> [Manoeuvre; 9] {
    [e1(0.08), e1(0.12), e2(0.08), e2(0.12), e5(45.0, 2.0), e5(45.0, 15.0), e5(30.0, 2.0), e5(30.0, 15.0), f1()]
}

/// EN by the tick, and the wheel that rises in F1.
fn looks(lab: &mut Lab) {
    heading("EN by the tick");
    let runs = en_runs();
    for line in OPTIONS {
        for m in &runs {
            let run = lab.run(m, line);
            let what = format!("{}: by the tick", m.name);
            let Some(touch) = run.first_touch() else {
                lab.recorded("EN", line.name(), &what, "no touch");
                continue;
            };
            let before = run.energy(touch.saturating_sub(1));
            let most_from = |first: usize| {
                (first..run.len())
                    .map(|t| (run.energy(t) - before, t))
                    .fold((f64::MIN, 0), |best, here| if here.0 > best.0 { here } else { best })
            };
            let ((most, at), (later, later_at)) = (most_from(touch), most_from(touch + 1));
            lab.recorded("EN", line.name(), &what, format!(
                "most {most:+.1} J, {} ticks after first touch; from the next tick on {later:+.1} J, {} ticks after; at the end {:+.1} J",
                at - touch, later_at - touch, run.energy(run.len() - 1) - before));
        }
    }
    heading("F1 under W3, where a right wheel is highest");
    let run = lab.run(&f1(), Line::W3);
    let (t, w) = (0..run.len())
        .flat_map(|t| [(t, 1), (t, 3)])
        .fold((0, 1), |best, here| if run.g(here.0, here.1) > run.g(best.0, best.1) { here } else { best });
    lab.recorded("F1", "W3", "the highest g of a right wheel: the wheel and the tick", format!("{:.4} m, wheel {w}, tick {t}", run.g(t, w)));
    print_ticks(&run, t.saturating_sub(6)..(t + 4).min(run.len()));
}

// -------------------------------------------------------------------------------------------------- the costs (6.4)

/// Min, median and max of some times, in microseconds.
#[derive(Clone, Copy)]
struct Spread {
    min: f64,
    median: f64,
    max: f64,
}

fn spread(mut times: Vec<f64>) -> Spread {
    times.sort_by(f64::total_cmp);
    Spread { min: times[0], median: times[times.len() / 2], max: times[times.len() - 1] }
}

/// A drive of so many ticks, timed whole: microseconds a tick, and the largest sideways offset.
fn timed(m: &Manoeuvre, line: Line, ticks: usize) -> (f64, f32) {
    set(line, Way::Timed, true);
    let mut warm = m.begin();
    for t in 0..2000 {
        let input = m.input(&warm, t);
        warm.step(input);
    }
    let mut sim = m.begin();
    let mut aside = 0.0f32;
    let start = Instant::now();
    for t in 0..ticks {
        let input = m.input(&sim, t);
        sim.step(input);
        aside = aside.max(sim.vehicle().position[0].abs());
    }
    (start.elapsed().as_secs_f64() * 1e6 / ticks as f64, aside)
}

/// A drive, each tick timed by itself: microseconds.
fn timed_each(m: &Manoeuvre, line: Line) -> (Vec<f64>, usize) {
    set(line, Way::Timed, true);
    let mut sim = m.begin();
    let times = (0..m.ticks)
        .map(|t| {
            let input = m.input(&sim, t);
            let start = Instant::now();
            sim.step(input);
            start.elapsed().as_secs_f64() * 1e6
        })
        .collect();
    (times, sim.state.physics.colliders.len())
}

/// The lines in the order of a round: moved on by one each round.
fn in_turn(lines: &[Line], round: usize) -> Vec<Line> {
    let mut lines = lines.to_vec();
    let by = round % lines.len();
    lines.rotate_left(by);
    lines
}

/// U1 for a cost run: an untimed pass, every number finite and the car upright; and, for C3, the ticks with an edge.
fn pass(lab: &mut Lab, m: &Manoeuvre, line: Line, ticks: usize) -> Vec<bool> {
    set(line, Way::Plain, true);
    let mut sim = m.begin();
    let mut edge = Vec::new();
    let (mut finite, mut lean) = (true, 0.0f32);
    for t in 0..ticks {
        let input = m.input(&sim, t);
        NOTE.set(None);
        sim.step(input);
        let now = Motion::of(&sim.state.physics.bodies[sim.state.vehicle.chassis]);
        finite &= now.is_finite();
        lean = lean.max(now.pitch().abs()).max(now.roll().abs());
        edge.push(NOTE.take().is_some_and(|note| note.wheels.iter().any(|w| w.fact.edge.is_some())));
    }
    lab.mark("U1", line.name(), &format!("{}: every number finite", m.name), finite as u8 as f64, "", AtLeast(1.0));
    lab.mark("U1", line.name(), &format!("{}: the largest pitch or roll", m.name), lean as f64, "°", AtMost(20.0));
    edge
}

#[test]
fn cost() {
    release();
    let mut lab = Lab::default();
    let flat = Manoeuvre { z: 450.0, named: Named::Centre(0.0, 450.0), ..Manoeuvre::new("C1 flat").kmh(10.0).pedals(Pedals::Held(10.0)) };
    let street = {
        let mut solids = row_of(0.12, 950, 1.0, RIGHT, 0.0);
        solids.extend(row_of(0.12, 950, 1.0, (-3.0, -1.5), 0.0));
        solids.extend(row_of(0.12, 950, 1.0, (2.0, 3.5), 0.0));
        Manoeuvre::row("C5 Street", solids)
    };
    let washboard = {
        let first = WHEEL_AT.1 - 20.0;
        let solids = (0..200).map(|k| { let z = first - 0.5 * k as f32; Solid::new((-20.0, 20.0), 0.025, (z - 0.05, z)) });
        let m = Manoeuvre { point: Point::FrontAxle, z: WHEEL_AT.1, solids: solids.collect(), named: Named::AxleToFace(20.0), ..Manoeuvre::new("C3 Washboard") };
        m.kmh(30.0).pedals(Pedals::Held(30.0)).ticks(720)
    };
    let row = Manoeuvre { name: "C2 Row".into(), ..row() };
    let fl4 = fl4(&district());

    heading("U1, untimed passes of the cost runs");
    let mut edge_ticks: BTreeMap<Line, Vec<bool>> = BTreeMap::new();
    for line in OPTIONS {
        for (m, ticks) in [(&flat, 20_000), (&row, 20_000), (&fl4, fl4.ticks)] {
            pass(&mut lab, m, line, ticks);
        }
        edge_ticks.insert(line, pass(&mut lab, &washboard, line, washboard.ticks));
    }

    heading("C1, C2, C4, C5: microseconds a tick, whole drives");
    let whole = |name: &str, m: &Manoeuvre, rounds: usize, ticks: usize| -> BTreeMap<Line, Spread> {
        let mut times: BTreeMap<Line, Vec<f64>> = BTreeMap::new();
        let mut aside = 0.0f32;
        for round in 0..rounds {
            for line in in_turn(&FIVE, round) {
                let (time, off) = timed(m, line, ticks);
                times.entry(line).or_default().push(time);
                aside = aside.max(off);
            }
        }
        let spreads: BTreeMap<Line, Spread> = times.into_iter().map(|(line, times)| (line, spread(times))).collect();
        for (line, s) in &spreads {
            println!("  {name:<5}| {:<5}| {rounds} rounds of {ticks} ticks, min median max | {:.3} {:.3} {:.3} µs | - | recorded", line.name(), s.min, s.median, s.max);
        }
        println!("  {name:<5}| all  | the largest sideways offset | {aside:.4} m | - | recorded");
        spreads
    };
    let c1 = whole("C1", &flat, 7, 20_000);
    let c2 = whole("C2", &row, 7, 20_000);
    let rows: Vec<_> = [1usize, 2, 4, 8]
        .iter()
        .map(|&count| {
            let solids = (0..count).flat_map(|k| row_of(0.12, 95, 10.0, RIGHT, 10.0 * k as f32 / count as f32)).collect();
            whole(&format!("C4/{count}"), &Manoeuvre::row(format!("C4 {count} Rows"), solids), 3, 5_000)
        })
        .collect();
    let c5 = whole("C5", &street, 3, 5_000);
    black_box((&rows, &c5));
    for line in OPTIONS {
        lab.mark("C1", line.name(), "the median above today's lines", c1[&line].median - c1[&Line::Today].median, "µs", AtMost(5.0));
        lab.mark("C2", line.name(), "the median on the Row", c2[&line].median, "µs", AtMost(50.0));
    }

    heading("C3: the Washboard, each tick by itself");
    let mut times: BTreeMap<Line, Vec<f64>> = BTreeMap::new();
    for round in 0..7 {
        for line in in_turn(&OPTIONS, round) {
            let edges = &edge_ticks[&line];
            let (each, _) = timed_each(&washboard, line);
            times.entry(line).or_default().extend(each.iter().zip(edges).filter(|(_, edge)| **edge).map(|(time, _)| *time));
        }
    }
    for line in OPTIONS {
        let share = edge_ticks[&line].iter().filter(|edge| **edge).count() as f64 / washboard.ticks as f64;
        lab.mark("C3", line.name(), "the share of ticks with an edge fact", share, "", AtLeast(1.0 / 3.0));
        let s = spread(times[&line].clone());
        lab.mark("C3", line.name(), "the median of those ticks", s.median, "µs", AtMost(50.0));
        lab.recorded("C3", line.name(), "min and max of those ticks", format!("{:.3} {:.3} µs", s.min, s.max));
    }

    heading("C7: the district with its traffic, each tick by itself");
    let mut best: BTreeMap<Line, Vec<f64>> = BTreeMap::new();
    let mut colliders = 0;
    for round in 0..7 {
        for line in in_turn(&FIVE, round) {
            let (each, count) = timed_each(&fl4, line);
            colliders = count;
            let least = best.entry(line).or_insert_with(|| vec![f64::INFINITY; each.len()]);
            for (least, time) in least.iter_mut().zip(each) {
                *least = least.min(time);
            }
        }
    }
    let today = best[&Line::Today].clone();
    lab.recorded("C7", "today", "the median tick; the colliders in the world at the end", format!("{:.3} µs; {colliders}", spread(today.clone()).median));
    for line in OPTIONS {
        let mut more: Vec<f64> = best[&line].iter().zip(&today).map(|(time, today)| time - today).collect();
        more.sort_by(f64::total_cmp);
        lab.mark("C7", line.name(), "the median tick above today's lines", more[more.len() / 2], "µs", AtMost(5.0));
        lab.recorded("C7", line.name(), "the 95th centile of that; min and max", format!("{:.3}; {:.3} {:.3} µs", more[more.len() * 95 / 100], more[0], more[more.len() - 1]));
    }

    heading("C6: the parts");
    set(Line::W3, Way::Plain, true);
    let sim = row.begin();
    let (vehicle, physics) = (&sim.state.vehicle, &sim.state.physics);
    let pose = *physics.bodies[vehicle.chassis].position();
    let wheels: Vec<Hung> = vehicle.controller.wheels().iter().map(|w| Hung::of(w, &pose, 0.105)).collect();
    let part = |name: &str, repeats: usize, work: &dyn Fn()| {
        let rounds = (0..7).map(|_| {
            let start = Instant::now();
            for _ in 0..repeats {
                work();
            }
            start.elapsed().as_secs_f64() * 1e6 / repeats as f64
        });
        let s = spread(rounds.collect());
        println!("  C6   | -    | {name}, {repeats} repeats, 7 rounds, min median max | {:.4} {:.4} {:.4} µs | - | recorded", s.min, s.median, s.max);
    };
    part("a wheel's sweep on the Row", 200_000, &|| { black_box(sweep(black_box(&wheels[1]), physics)); });
    part("a wheel's ray on the Row", 200_000, &|| { black_box(own_ray(black_box(&wheels[1]), physics, Some(vehicle.chassis))); });
    part("a wheel's sweep off the Row", 200_000, &|| { black_box(sweep(black_box(&wheels[0]), physics)); });
    for count in [4usize, 20] {
        part(&format!("{count} plates and their tree"), 20_000, &|| {
            let (mut set, mut tree) = (ColliderSet::new(), BroadPhaseBvh::new());
            for k in 0..count {
                let handle = set.insert(plate(&wheels[k % 4], 0.1 + 0.001 * k as f32, Vector::Y));
                tree.set_aabb(&physics.integration_parameters, handle, set[handle].compute_aabb());
            }
            black_box((&set, &tree));
        });
    }
    for line in FIVE {
        let run = row_300(line);
        lab.recorded("C", line.name(), "the snapshot's length after 300 ticks on the Row", format!("{run} bytes"));
    }
}

fn row_300(line: Line) -> usize {
    row().ticks(300).make(line, Way::Plain, true).snapshot.len()
}
