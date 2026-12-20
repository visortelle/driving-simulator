//! A unit's description, in physical units: a vehicle's, as written in `data/vehicles/*.toml`, and a trailer's; what
//! follows from it (where its axles stand, what collides) and what is refused. Parsing a string is all this module
//! does; reading the file is the caller's job (sim-core does no input or output).
//!
//! The unit's frame, in which a file gives its shapes: x to the right from the unit's middle line, y up from the
//! ground, z backwards from midway between the middles of a vehicle's two groups of axles, or from the middle of a
//! trailer's axles.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

pub use crate::drivetrain::{DrivetrainParams, EngineAtStart};

use crate::Look;
use crate::drawn::{self, Description, Drawn, DrawnAxle, Lamps, Outline, Part};
use crate::drivetrain::MIN_RADIUS_M;

/// Ten wheels: the most on which a unit was measured to settle when pushed sideways (SPEC-sim-vehicles, W1).
pub(super) const MAX_AXLES: usize = 5;

/// How far the axles' shares of the service brake may be from 1, all together.
const SHARES_TOLERANCE: f32 = 0.001;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VehicleParams {
    pub name: String,
    pub class: VehicleClass,
    pub body: Body,
    /// From the front to the rear, two wheels each.
    pub axle: Vec<Axle>,
    /// What collides; the first also places the outline.
    pub shape: Vec<Shape>,
    pub tyres: Tyres,
    pub drivetrain: DrivetrainParams,
    pub brakes: Brakes,
    pub steering: Steering,
    pub aero: Aero,
    pub controls: ControlParams,
    /// The driver's place. With the lamps and the parts to draw, or none of the three: then it is drawn as its
    /// outline's box (`drawn.rs`).
    #[serde(default)]
    pub cab: Option<Cab>,
    #[serde(default)]
    pub lamps: Option<Lamps>,
    #[serde(default)]
    pub draw: Vec<Part>,
    /// Where it can tow.
    #[serde(default)]
    pub hitch: Vec<Hitch>,
    /// The first is the default.
    #[serde(default)]
    pub variant: Vec<Variant>,
    /// The key of the variant whose steering and drivetrain the two tables above hold. The configuration chooses it;
    /// a file never gives it.
    #[serde(default)]
    pub chosen_variant: Option<String>,
    /// Whether the engine runs when the drive starts: it does when this says nothing. The configuration says it; a
    /// file never does.
    #[serde(default)]
    pub engine_at_start: Option<EngineAtStart>,
}

/// A trailer's description: read and checked, and driven by nothing yet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrailerParams {
    pub name: String,
    pub class: TrailerClass,
    pub body: TrailerBody,
    pub axle: Vec<Axle>,
    pub shape: Vec<Shape>,
    pub tyres: Tyres,
    pub coupling: Coupling,
}

/// What the rules will judge a vehicle as.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VehicleClass {
    Car,
    Van,
    Truck,
    TractorUnit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrailerClass {
    LightTrailer,
    Trailer,
    SemiTrailer,
}

/// The switchgear: how the indicators flash and when the steering column cancels them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ControlParams {
    pub indicator_flashes_per_minute: f32,
    /// Road-wheel angle toward the indicated side that arms the self-cancel.
    pub indicator_cancel_arm_deg: f32,
    /// Road-wheel angle toward the indicated side below which an armed indicator cancels.
    pub indicator_cancel_release_deg: f32,
}

impl ControlParams {
    /// Ticks the flashing lamps stay lit, and then dark, in one flash.
    pub fn flash_half_period_ticks(&self) -> u64 {
        (30.0 * crate::TICKS_PER_SECOND as f32 / self.indicator_flashes_per_minute).round() as u64
    }

    fn check(&self) -> Result<(), String> {
        let release = self.indicator_cancel_release_deg;
        positive("controls.", &[("indicator_cancel_release_deg", release)])?;
        // UN Regulation No. 48 allows 60 to 120 flashes a minute.
        let flashes = self.indicator_flashes_per_minute;
        if !(60.0..=120.0).contains(&flashes) {
            return Err(format!(
                "controls.indicator_flashes_per_minute must be between 60 and 120, found {flashes}"
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Body {
    pub mass_kg: f32,
    pub length_m: f32,
    pub width_m: f32,
    pub height_m: f32,
    pub ground_clearance_m: f32,
    pub centre_of_mass_height_m: f32,
    /// The front group's share of the weight: the centre of mass follows from it.
    pub front_axle_load_share: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrailerBody {
    pub mass_kg: f32,
    pub length_m: f32,
    pub width_m: f32,
    pub height_m: f32,
    pub ground_clearance_m: f32,
    pub centre_of_mass_height_m: f32,
    /// The coupling's share of the weight: the centre of mass follows from it.
    pub nose_load_share: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Group {
    Front,
    Rear,
}

/// The tyres at each end of an axle. Twin tyres are one wheel in the simulation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AxleTyres {
    Single,
    Twin,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Axle {
    /// The axles of a group share its load equally.
    pub group: Group,
    pub behind_first_m: f32,
    pub track_m: f32,
    /// The share of the steering angle its wheels take: 0 for none.
    pub steer: f32,
    pub driven: bool,
    pub tyres: AxleTyres,
    pub liftable: bool,
    pub radius_m: f32,
    pub width_m: f32,
    /// Per wheel, as the dampings and the travel are.
    pub stiffness_n_per_m: f32,
    pub damping_compression_ns_per_m: f32,
    pub damping_rebound_ns_per_m: f32,
    pub travel_m: f32,
    /// Its share of the service brake's force.
    pub brake_share: f32,
    pub handbrake: bool,
    /// Its tyres' friction, where it is not the unit's.
    #[serde(default)]
    pub friction: Option<f32>,
}

/// Where the driver sits and the mirrors fitted to the vehicle, in the file's frame.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cab {
    pub eye_m: [f32; 3],
    #[serde(default, deserialize_with = "read_mirrors")]
    pub mirror: Vec<Mirror>,
}

/// A flat mirror. Only the centre moves when placed. The normal points towards the driver.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mirror {
    pub look: Look,
    #[serde(deserialize_with = "mirror_triple")]
    pub centre_m: [f32; 3],
    #[serde(deserialize_with = "mirror_triple")]
    pub normal: [f32; 3],
    pub width_m: f32,
    pub height_m: f32,
}

/// TOML can leave a fourth component unread when deserialising a fixed array.
/// Keep the same three floats, without a length prefix, in a snapshot.
fn mirror_triple<'de, D: serde::Deserializer<'de>>(d: D) -> Result<[f32; 3], D::Error> {
    use serde::de::{Error, IgnoredAny, SeqAccess, Visitor};
    struct Triple;
    impl<'de> Visitor<'de> for Triple {
        type Value = [f32; 3];

        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            write!(f, "three coordinates")
        }

        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            let mut xyz = [0.0; 3];
            for (i, value) in xyz.iter_mut().enumerate() {
                *value = seq
                    .next_element()?
                    .ok_or_else(|| A::Error::invalid_length(i, &self))?;
            }
            if seq.next_element::<IgnoredAny>()?.is_some() {
                return Err(A::Error::invalid_length(4, &self));
            }
            Ok(xyz)
        }
    }
    d.deserialize_tuple(3, Triple)
}

/// Bound the sequence before reserving space, even for an edited snapshot. With no
/// reliable count, refuse the fourth entry before attempting to decode its fields.
fn read_mirrors<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<Mirror>, D::Error> {
    use serde::de::{DeserializeSeed, Error, SeqAccess, Visitor};

    struct Mirrors;
    impl<'de> Visitor<'de> for Mirrors {
        type Value = Vec<Mirror>;

        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            write!(f, "at most three cab.mirror entries")
        }

        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            if let Some(n) = seq.size_hint().filter(|&n| n > 3) {
                return Err(A::Error::invalid_length(n, &self));
            }
            let mut mirrors = Vec::new();
            while mirrors.len() < 3 {
                let Some(mirror) = seq.next_element()? else {
                    return Ok(mirrors);
                };
                mirrors.push(mirror);
            }
            seq.next_element_seed(self)?;
            Ok(mirrors)
        }
    }
    impl<'de> DeserializeSeed<'de> for Mirrors {
        type Value = ();

        fn deserialize<T: serde::Deserializer<'de>>(self, _: T) -> Result<(), T::Error> {
            Err(T::Error::invalid_length(4, &self))
        }
    }
    d.deserialize_seq(Mirrors)
}

impl Mirror {
    /// Check the rectangle in each frame. Widen *before* arithmetic: even a very
    /// small or large finite f32 direction can be squared and normalised in f64.
    fn check(&self, eye: [f32; 3], width: f32) -> Result<(), String> {
        for (field, values) in [("centre_m", self.centre_m), ("normal", self.normal)] {
            for (axis, value) in values.into_iter().enumerate() {
                if !value.is_finite() {
                    return Err(format!("{field}[{axis}] must be finite, found {value}"));
                }
            }
        }
        let n = self.normal.map(f64::from);
        if n[0] == 0.0 && n[2] == 0.0 {
            return Err(format!(
                "normal must be nonzero and not vertical, found {:?}",
                self.normal
            ));
        }
        if !(self.width_m > 0.0 && self.width_m <= width) {
            return Err(format!(
                "width_m must be positive and at most {width}, found {}",
                self.width_m
            ));
        }
        positive("", &[("height_m", self.height_m)])?;

        let c = self.centre_m.map(f64::from);
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let cross = |[x, y, z]: [f64; 3], [u, v, w]: [f64; 3]| {
            [y * w - z * v, z * u - x * w, x * v - y * u]
        };
        let minus = |a: [f64; 3], b: [f64; 3]| std::array::from_fn(|i| a[i] - b[i]);
        let unit = |v: [f64; 3]| {
            let length = dot(v, v).sqrt();
            v.map(|x| x / length)
        };
        // Across the glass, then the projection of vehicle-up onto it. Check the
        // rounded corners in winding order, including both possible diagonals.
        let across = unit([n[2], 0.0, -n[0]]);
        let up = cross(unit(n), across);
        let half_w = f64::from(self.width_m) / 2.0;
        let half_h = f64::from(self.height_m) / 2.0;
        let corners: [[f64; 3]; 4] = [
            (-half_w, -half_h),
            (half_w, -half_h),
            (half_w, half_h),
            (-half_w, half_h),
        ]
        .map(|(x, y)| {
            std::array::from_fn(|i| f64::from((c[i] + x * across[i] + y * up[i]) as f32))
        });
        for i in 0..4 {
            let a = corners[i];
            let b = corners[(i + 1) % 4];
            let d = corners[(i + 3) % 4];
            if !(a.iter().all(|v| v.is_finite()) && dot(cross(minus(b, a), minus(d, a)), n) > 0.0) {
                return Err(format!(
                    "centre_m {:?}, normal {:?}, width_m {} and height_m {} must give a finite rectangle with four distinct corners",
                    self.centre_m, self.normal, self.width_m, self.height_m
                ));
            }
        }
        if dot(minus(eye.map(f64::from), c), n) <= 0.0 {
            return Err(format!(
                "normal {:?} at centre_m {:?} must face cab.eye_m {eye:?}",
                self.normal, self.centre_m
            ));
        }
        Ok(())
    }
}

/// A box in the unit's frame, between the corner nearest the left, the ground and the front and the one across it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shape {
    pub from_m: [f32; 3],
    pub to_m: [f32; 3],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tyres {
    pub friction: f32,
    pub rolling_resistance: f32,
}

/// Which axles drive, in a word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drive {
    Front,
    Rear,
    All,
    /// Axles at both ends, and not every axle.
    Mixed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Brakes {
    pub max_force_n: f32,
    pub handbrake_force_n: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Steering {
    pub max_angle_deg: f32,
    /// The steering wheel's turns.
    pub turns_lock_to_lock: f32,
    pub half_angle_speed_kmh: f32,
    pub rate_deg_per_s: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Aero {
    pub drag_area_m2: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CouplingKind {
    Ball,
    Drawbar,
    FifthWheel,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hitch {
    pub kind: CouplingKind,
    pub behind_first_axle_m: f32,
    pub height_m: f32,
    pub max_trailer_mass_kg: f32,
    pub max_nose_load_kg: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Coupling {
    pub kind: CouplingKind,
    /// Ahead of the middle of the trailer's axles.
    pub ahead_of_axles_m: f32,
    pub height_m: f32,
    pub max_angle_deg: f32,
}

/// The same vehicle with another steering and another drivetrain.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Variant {
    pub key: String,
    pub name: String,
    pub steering: Steering,
    pub drivetrain: DrivetrainParams,
}

/// A box placed from the unit's centre of mass: its centre and its half sizes, in metres.
type PlacedBox = ([f32; 3], [f32; 3]);

impl VehicleParams {
    /// Parses and checks a vehicle file's text; a vehicle with variants comes as its first.
    pub fn from_toml(text: &str) -> Result<VehicleParams, String> {
        let params: VehicleParams = toml::from_str(text).map_err(|e| e.to_string())?;
        if let Some(key) = &params.chosen_variant {
            return Err(format!(
                "chosen_variant is the configuration's to give, not the file's, found {key:?}"
            ));
        }
        if let Some(word) = &params.engine_at_start {
            return Err(format!(
                "engine_at_start is the configuration's to give, not the file's, found {word:?}"
            ));
        }
        params.check_unit()?;
        params.check_variants()?;
        match params.variant.first() {
            Some(first) => params.with_variant(&first.key),
            None => Ok(params),
        }
    }

    /// The same vehicle as its variant `key`: that variant's steering and drivetrain, and nothing else changed.
    pub fn with_variant(&self, key: &str) -> Result<VehicleParams, String> {
        let variant = self.find_variant(key)?;
        Ok(VehicleParams {
            steering: variant.steering.clone(),
            drivetrain: variant.drivetrain.clone(),
            chosen_variant: Some(key.to_string()),
            ..self.clone()
        })
    }

    fn find_variant(&self, key: &str) -> Result<&Variant, String> {
        self.variant
            .iter()
            .find(|variant| variant.key == key)
            .ok_or_else(|| format!("{:?} has no variant {key:?}", self.name))
    }

    /// Refuses values that would make the vehicle unstable or meaningless, naming the first wrong value, and a
    /// vehicle whose steering and drivetrain are not its chosen variant's.
    pub fn check(&self) -> Result<(), String> {
        self.check_unit()?;
        self.check_variants()?;
        let Some(key) = &self.chosen_variant else {
            return if self.variant.is_empty() {
                Ok(())
            } else {
                Err(
                    "chosen_variant must name one of the vehicle's variants, found none"
                        .to_string(),
                )
            };
        };
        let chosen = self
            .find_variant(key)
            .map_err(|e| format!("chosen_variant: {e}"))?;
        if self.steering != chosen.steering || self.drivetrain != chosen.drivetrain {
            return Err(format!(
                "the steering and the drivetrain must be those of the chosen_variant, {key:?}"
            ));
        }
        Ok(())
    }

    /// Of the vehicle as each variant, only the two tables the variant replaces are checked: the rest is the vehicle's.
    fn check_variants(&self) -> Result<(), String> {
        let mut keys = BTreeSet::new();
        for (index, variant) in self.variant.iter().enumerate() {
            let entry = format!("variant {}", index + 1);
            for (name, word) in [("key", &variant.key), ("name", &variant.name)] {
                if word.trim().is_empty() {
                    return Err(format!("{entry}: {name} must not be empty, found {word:?}"));
                }
            }
            let key = &variant.key;
            if !keys.insert(key) {
                return Err(format!("{entry}: key {key:?} is already another's"));
            }
            self.check_drivetrain(&variant.drivetrain)
                .and_then(|()| variant.steering.check(&self.controls))
                .map_err(|e| format!("variant {key}: {e}"))?;
        }
        Ok(())
    }

    /// Everything but the variants.
    fn check_unit(&self) -> Result<(), String> {
        let body = Size::from(&self.body);
        body.check()?;
        let front_share = self.body.front_axle_load_share;
        between("body.", &[("front_axle_load_share", front_share)])?;
        check_axles(&self.axle, &body)?;
        let of_group = |group: Group| self.axle.iter().filter(move |axle| axle.group == group);
        let (front, rear) = (
            of_group(Group::Front).count(),
            of_group(Group::Rear).count(),
        );
        if front == 0 || rear == 0 {
            return Err(format!(
                "a vehicle has a front group of axles and a rear one, found {front} front and {rear} rear"
            ));
        }
        if let Some(index) = self.axle[front..]
            .iter()
            .position(|axle| axle.group == Group::Front)
        {
            return Err(format!(
                "axle {}: a front axle must stand ahead of every rear one",
                front + index + 1
            ));
        }
        check_brake_shares(&self.axle)?;
        if self.axle.iter().all(|axle| axle.steer == 0.0) {
            return Err("steer must be above 0 on an axle, found 0 on every axle".to_string());
        }
        if !self.axle.iter().any(|axle| axle.driven) {
            return Err("driven must be true on an axle, found false on every axle".to_string());
        }
        check_shapes(&self.shape, &body, self.origin())?;
        self.check_drawn()?;
        self.tyres.check()?;
        self.check_drivetrain(&self.drivetrain)?;
        positive("brakes.", &[("max_force_n", self.brakes.max_force_n)])?;
        let handbrake = self.brakes.handbrake_force_n;
        not_negative("brakes.", &[("handbrake_force_n", handbrake)])?;
        if handbrake > 0.0 && !self.axle.iter().any(|axle| axle.handbrake) {
            return Err(format!(
                "brakes.handbrake_force_n must be 0 when no axle has the handbrake, found {handbrake}"
            ));
        }
        not_negative("aero.", &[("drag_area_m2", self.aero.drag_area_m2)])?;
        self.controls.check()?;
        self.steering.check(&self.controls)?;
        for (index, hitch) in self.hitch.iter().enumerate() {
            positive(
                &format!("hitch {}: ", index + 1),
                &[
                    ("behind_first_axle_m", hitch.behind_first_axle_m),
                    ("height_m", hitch.height_m),
                    ("max_trailer_mass_kg", hitch.max_trailer_mass_kg),
                    ("max_nose_load_kg", hitch.max_nose_load_kg),
                ],
            )?;
        }
        Ok(())
    }

    /// A drivetrain's table, the vehicle's or a variant's, and what it asks of the axles: an engine turns wheels of
    /// one radius, and not of next to none.
    fn check_drivetrain(&self, table: &DrivetrainParams) -> Result<(), String> {
        table.check()?;
        if !table.has_engine() {
            return Ok(());
        }
        let radius = self.driven_radius_m();
        for axle in self.axle.iter().filter(|axle| axle.driven) {
            if axle.radius_m != radius {
                return Err(format!(
                    "drivetrain: the driven axles must have wheels of one radius with the scheme manual, found \
                     {radius} and {}",
                    axle.radius_m
                ));
            }
        }
        if radius < MIN_RADIUS_M {
            return Err(format!(
                "drivetrain: the driven axles must have wheels of a radius of {MIN_RADIUS_M} m or more with the \
                 scheme manual, found {radius}"
            ));
        }
        Ok(())
    }

    /// The driven wheels' radius: of the first driven axle, whose the others share where an engine turns them.
    pub(super) fn driven_radius_m(&self) -> f32 {
        let driven = self.axle.iter().find(|axle| axle.driven);
        driven.map_or(0.0, |axle| axle.radius_m)
    }

    /// Which axles drive, for a list of vehicles. The simulation reads each axle's own `driven`.
    pub fn drive(&self) -> Drive {
        let drives = |group| {
            self.axle
                .iter()
                .any(|axle| axle.group == group && axle.driven)
        };
        if self.axle.iter().all(|axle| axle.driven) {
            Drive::All
        } else if !drives(Group::Rear) {
            Drive::Front
        } else if !drives(Group::Front) {
            Drive::Rear
        } else {
            Drive::Mixed
        }
    }

    /// From the middle of the front axles to the middle of the rear ones.
    pub fn wheelbase_m(&self) -> f32 {
        middle(&self.axle, Group::Rear) - middle(&self.axle, Group::Front)
    }

    /// From the centre of mass to the middle of the front axles, ahead, and to that of the rear ones, behind: from
    /// the loads they carry.
    fn group_distances(&self) -> (f32, f32) {
        let wheelbase = self.wheelbase_m();
        let front_share = self.body.front_axle_load_share;
        (wheelbase * (1.0 - front_share), wheelbase * front_share)
    }

    /// Where `axle` stands behind the centre of mass; below zero, ahead of it.
    pub(super) fn axle_place(&self, axle: &Axle) -> f32 {
        let (to_front, to_rear) = self.group_distances();
        let in_group = axle.behind_first_m - middle(&self.axle, axle.group);
        match axle.group {
            Group::Front => -to_front + in_group,
            Group::Rear => to_rear + in_group,
        }
    }

    /// The share of the weight `axle` carries.
    pub(super) fn axle_load_share(&self, axle: &Axle) -> f32 {
        let front_share = self.body.front_axle_load_share;
        let group_share = match axle.group {
            Group::Front => front_share,
            Group::Rear => 1.0 - front_share,
        };
        let others = self.axle.iter().filter(|other| other.group == axle.group);
        group_share / others.count() as f32
    }

    /// The frame's origin, behind the centre of mass.
    fn origin(&self) -> f32 {
        let (to_front, to_rear) = self.group_distances();
        (to_rear - to_front) / 2.0
    }

    /// What collides.
    pub(super) fn colliders(&self) -> Vec<PlacedBox> {
        let origin = self.origin();
        let height = self.body.centre_of_mass_height_m;
        self.shape
            .iter()
            .map(|shape| shape.placed(origin, height))
            .collect()
    }

    /// The body as one box, placed as the first shape is.
    pub(super) fn body_box(&self) -> PlacedBox {
        Size::from(&self.body).placed(&self.shape[0], self.origin())
    }

    /// What the vehicle draws, in its model's frame: its parts, its axles at rest, its lamps and its driver's eye.
    pub fn drawn(&self) -> Drawn {
        let outline = self.outline();
        let height = self.body.centre_of_mass_height_m;
        let axles = self.axle.iter().map(|axle| DrawnAxle {
            center: [0.0, axle.radius_m - height, self.axle_place(axle)],
            track: axle.track_m,
            radius: axle.radius_m,
            width: axle.width_m,
            tyres: drawn::tyres(axle.tyres == AxleTyres::Twin, axle.width_m),
        });
        let description = self.description(&outline);
        drawn::placed(
            &description,
            &outline,
            self.origin(),
            height,
            axles.collect(),
        )
    }

    /// The checks the vehicle allows. Both shoulders are available even without a cab.
    pub fn has_check(&self, look: Look) -> bool {
        match look {
            Look::Ahead => false,
            Look::LeftShoulder | Look::RightShoulder => true,
            _ => self
                .cab
                .as_ref()
                .is_some_and(|cab| cab.mirror.iter().any(|m| m.look == look)),
        }
    }

    /// The fitted mirrors in declaration order, in the same frame as the drawn eye.
    pub fn placed_mirrors(&self) -> impl Iterator<Item = Mirror> {
        let origin = self.origin();
        let height = self.body.centre_of_mass_height_m;
        self.cab
            .iter()
            .flat_map(|cab| &cab.mirror)
            .map(move |mirror| Mirror {
                centre_m: drawn::point(mirror.centre_m, origin, height),
                ..*mirror
            })
    }

    /// The drawing's checks: the three tables together or none, the description in the unit's frame, and as placed.
    fn check_drawn(&self) -> Result<(), String> {
        let (draw, lamps, cab) = (
            !self.draw.is_empty(),
            self.lamps.is_some(),
            self.cab.is_some(),
        );
        drawn::check_given(draw, lamps, cab)?;
        let outline = self.outline();
        drawn::check(&self.description(&outline), &outline)?;
        let placed = self.drawn();
        drawn::check_placed(&placed)?;
        let Some(cab) = &self.cab else { return Ok(()) };
        drawn::check_clearance(&placed, self.body_box()).map_err(|e| format!("placed {e}"))?;
        if cab.mirror.len() > 3 {
            return Err(format!(
                "cab.mirror: at most three entries, found {}",
                cab.mirror.len()
            ));
        }
        for (i, (mirror, in_model)) in cab.mirror.iter().zip(self.placed_mirrors()).enumerate() {
            let name = match mirror.look {
                Look::LeftMirror => "left_mirror",
                Look::CentreMirror => "centre_mirror",
                Look::RightMirror => "right_mirror",
                Look::LeftShoulder => "left_shoulder",
                Look::RightShoulder => "right_shoulder",
                Look::Ahead => "ahead",
            };
            let entry = i + 1;
            if matches!(
                mirror.look,
                Look::Ahead | Look::LeftShoulder | Look::RightShoulder
            ) {
                return Err(format!(
                    "cab.mirror {entry}: look must name a mirror, found {name}"
                ));
            }
            if cab.mirror[..i].iter().any(|m| m.look == mirror.look) {
                return Err(format!("cab.mirror {entry}: repeated look {name}"));
            }
            mirror
                .check(cab.eye_m, self.body.width_m)
                .map_err(|e| format!("cab.mirror {entry}: {e}"))?;
            in_model
                .check(placed.eye, self.body.width_m)
                .map_err(|e| format!("placed cab.mirror {entry}: {e}"))?;
        }
        Ok(())
    }

    fn description(&self, outline: &Outline) -> Description {
        let eye = self.cab.as_ref().map(|cab| cab.eye_m);
        drawn::described(&self.draw, self.lamps.as_ref(), eye, outline)
    }

    /// The outline's box in the unit's frame: the body's length and width placed as the first shape is, from the
    /// body's floor to its roof.
    fn outline(&self) -> Outline {
        let (first, body) = (&self.shape[0], &self.body);
        let middle = first.from_m[0] + (first.to_m[0] - first.from_m[0]) / 2.0;
        let half = body.width_m / 2.0;
        Outline {
            from_m: [middle - half, body.ground_clearance_m, first.from_m[2]],
            to_m: [
                middle + half,
                body.height_m,
                first.from_m[2] + body.length_m,
            ],
        }
    }
}

impl TrailerParams {
    /// Parses and checks a trailer file's text.
    pub fn from_toml(text: &str) -> Result<TrailerParams, String> {
        let params: TrailerParams = toml::from_str(text).map_err(|e| e.to_string())?;
        params.check()?;
        Ok(params)
    }

    /// Refuses values that would make the trailer meaningless, naming the first wrong value.
    pub(super) fn check(&self) -> Result<(), String> {
        let body = Size::from(&self.body);
        body.check()?;
        let nose_share = self.body.nose_load_share;
        between("body.", &[("nose_load_share", nose_share)])?;
        check_axles(&self.axle, &body)?;
        for (index, axle) in self.axle.iter().enumerate() {
            let entry = format!("axle {}: ", index + 1);
            if axle.group != Group::Rear {
                return Err(format!(
                    "{entry}group must be rear on a trailer, found front"
                ));
            }
            if axle.steer != 0.0 {
                let steer = axle.steer;
                return Err(format!(
                    "{entry}steer must be 0 on a trailer, found {steer}"
                ));
            }
            if axle.driven {
                return Err(format!(
                    "{entry}driven must be false on a trailer, found true"
                ));
            }
        }
        check_brake_shares(&self.axle)?;
        self.tyres.check()?;
        let coupling = &self.coupling;
        positive(
            "coupling.",
            &[
                ("ahead_of_axles_m", coupling.ahead_of_axles_m),
                ("height_m", coupling.height_m),
                ("max_angle_deg", coupling.max_angle_deg),
            ],
        )?;
        if coupling.max_angle_deg >= 180.0 {
            return Err(format!(
                "coupling.max_angle_deg must be below 180, found {}",
                coupling.max_angle_deg
            ));
        }
        // The weight's lever about the axles is the nose's share of the coupling's.
        check_shapes(&self.shape, &body, nose_share * coupling.ahead_of_axles_m)
    }
}

/// What a vehicle's body and a trailer's have in common.
struct Size {
    mass_kg: f32,
    length_m: f32,
    width_m: f32,
    height_m: f32,
    ground_clearance_m: f32,
    centre_of_mass_height_m: f32,
}

impl From<&Body> for Size {
    fn from(body: &Body) -> Size {
        Size {
            mass_kg: body.mass_kg,
            length_m: body.length_m,
            width_m: body.width_m,
            height_m: body.height_m,
            ground_clearance_m: body.ground_clearance_m,
            centre_of_mass_height_m: body.centre_of_mass_height_m,
        }
    }
}

impl From<&TrailerBody> for Size {
    fn from(body: &TrailerBody) -> Size {
        Size {
            mass_kg: body.mass_kg,
            length_m: body.length_m,
            width_m: body.width_m,
            height_m: body.height_m,
            ground_clearance_m: body.ground_clearance_m,
            centre_of_mass_height_m: body.centre_of_mass_height_m,
        }
    }
}

impl Size {
    fn check(&self) -> Result<(), String> {
        positive(
            "body.",
            &[
                ("mass_kg", self.mass_kg),
                ("length_m", self.length_m),
                ("width_m", self.width_m),
                ("height_m", self.height_m),
                ("centre_of_mass_height_m", self.centre_of_mass_height_m),
            ],
        )?;
        not_negative("body.", &[("ground_clearance_m", self.ground_clearance_m)])?;
        let height = self.centre_of_mass_height_m;
        if !(self.ground_clearance_m < height && height < self.height_m) {
            return Err(format!(
                "body.centre_of_mass_height_m must lie between the body's floor and its roof, found {height}"
            ));
        }
        Ok(())
    }

    /// The box of the body's length and width, from its floor to its roof, from `first`'s front edge and on its middle
    /// line, the frame's origin being `origin` behind the centre of mass.
    fn placed(&self, first: &Shape, origin: f32) -> PlacedBox {
        let box_height = self.height_m - self.ground_clearance_m;
        (
            [
                first.from_m[0] + (first.to_m[0] - first.from_m[0]) / 2.0,
                self.ground_clearance_m + box_height / 2.0 - self.centre_of_mass_height_m,
                origin + (first.from_m[2] + self.length_m / 2.0),
            ],
            [self.width_m / 2.0, box_height / 2.0, self.length_m / 2.0],
        )
    }
}

impl Shape {
    /// Its box, the frame's origin being `origin` behind the centre of mass, which is `height` above the ground.
    fn placed(&self, origin: f32, height: f32) -> PlacedBox {
        let half: [f32; 3] =
            std::array::from_fn(|axis| (self.to_m[axis] - self.from_m[axis]) / 2.0);
        let [left, floor, front] = self.from_m;
        (
            [
                left + half[0],
                floor + half[1] - height,
                origin + (front + half[2]),
            ],
            half,
        )
    }
}

impl Tyres {
    fn check(&self) -> Result<(), String> {
        positive("tyres.", &[("friction", self.friction)])?;
        not_negative("tyres.", &[("rolling_resistance", self.rolling_resistance)])
    }
}

impl Steering {
    /// With the indicator's angles, which must lie within the lock.
    fn check(&self, controls: &ControlParams) -> Result<(), String> {
        let lock = self.max_angle_deg;
        positive(
            "steering.",
            &[
                ("max_angle_deg", lock),
                ("turns_lock_to_lock", self.turns_lock_to_lock),
                ("half_angle_speed_kmh", self.half_angle_speed_kmh),
                ("rate_deg_per_s", self.rate_deg_per_s),
            ],
        )?;
        if lock >= 60.0 {
            return Err(format!(
                "steering.max_angle_deg must be below 60, found {lock}"
            ));
        }
        let arm = controls.indicator_cancel_arm_deg;
        let release = controls.indicator_cancel_release_deg;
        if !(release < arm && arm < lock) {
            return Err(format!(
                "the indicator's release angle must be below its arm angle, and that below the steering lock, found \
                 {release}, {arm} and {lock}"
            ));
        }
        Ok(())
    }
}

/// The middle of a group's axles, behind the first axle.
fn middle(axles: &[Axle], group: Group) -> f32 {
    let (mut places, mut count) = (0.0, 0.0);
    for axle in axles.iter().filter(|axle| axle.group == group) {
        places += axle.behind_first_m;
        count += 1.0;
    }
    places / count
}

/// What holds of every unit's axles: how many they are, each one's numbers, and the order they stand in.
fn check_axles(axles: &[Axle], body: &Size) -> Result<(), String> {
    if !(1..=MAX_AXLES).contains(&axles.len()) {
        return Err(format!(
            "a unit has two to ten wheels, two on each axle, found {}",
            2 * axles.len()
        ));
    }
    for (index, axle) in axles.iter().enumerate() {
        let entry = format!("axle {}: ", index + 1);
        positive(
            &entry,
            &[
                ("track_m", axle.track_m),
                ("radius_m", axle.radius_m),
                ("width_m", axle.width_m),
                ("stiffness_n_per_m", axle.stiffness_n_per_m),
                (
                    "damping_compression_ns_per_m",
                    axle.damping_compression_ns_per_m,
                ),
                ("damping_rebound_ns_per_m", axle.damping_rebound_ns_per_m),
                ("travel_m", axle.travel_m),
                ("friction", axle.friction.unwrap_or(1.0)),
            ],
        )?;
        let place = axle.behind_first_m;
        not_negative(&entry, &[("behind_first_m", place)])?;
        within(
            &entry,
            &[("steer", axle.steer), ("brake_share", axle.brake_share)],
        )?;
        if axle.radius_m > body.centre_of_mass_height_m {
            return Err(format!(
                "{entry}radius_m must not exceed the centre of mass height, found {}",
                axle.radius_m
            ));
        }
        match index
            .checked_sub(1)
            .map(|ahead| axles[ahead].behind_first_m)
        {
            None if place != 0.0 => {
                return Err(format!(
                    "{entry}behind_first_m must be 0 on the first axle, found {place}"
                ));
            }
            Some(ahead) if place <= ahead => {
                return Err(format!(
                    "{entry}behind_first_m must be more than the axle's ahead of it, found {place} and {ahead}"
                ));
            }
            _ => {}
        }
    }
    Ok(())
}

fn check_brake_shares(axles: &[Axle]) -> Result<(), String> {
    let mut shares = 0.0;
    for axle in axles {
        shares += axle.brake_share;
    }
    if (shares - 1.0).abs() > SHARES_TOLERANCE {
        return Err(format!(
            "the axles' brake_share must sum to 1, found {shares}"
        ));
    }
    Ok(())
}

/// What holds of every unit's shapes: one at least, each a box of a finite size in a finite place, and so the body.
fn check_shapes(shapes: &[Shape], body: &Size, origin: f32) -> Result<(), String> {
    let Some(first) = shapes.first() else {
        return Err("shape: a unit has one at least, found none".to_string());
    };
    let finite = |(centre, half): PlacedBox| centre.iter().chain(&half).all(|v| v.is_finite());
    for (index, shape) in shapes.iter().enumerate() {
        let entry = format!("shape {}: ", index + 1);
        for axis in 0..3 {
            let (from, to) = (shape.from_m[axis], shape.to_m[axis]);
            for (name, value) in [("from_m", from), ("to_m", to)] {
                if !value.is_finite() {
                    return Err(format!(
                        "{entry}{name}[{axis}] must be a finite number, found {value}"
                    ));
                }
            }
            if to <= from {
                return Err(format!(
                    "{entry}to_m[{axis}] must be more than from_m[{axis}], found {to} and {from}"
                ));
            }
            if !(to - from).is_finite() {
                return Err(format!(
                    "{entry}its size, to_m[{axis}] - from_m[{axis}], is not a finite number"
                ));
            }
        }
        if !finite(shape.placed(origin, body.centre_of_mass_height_m)) {
            return Err(format!("{entry}its place is not a finite number"));
        }
    }
    if !finite(body.placed(first, origin)) {
        return Err(
            "body: its place, from the first shape's front, is not a finite number".to_string(),
        );
    }
    Ok(())
}

/// Refuses the first of `values`, named after `entry`, that is not above zero. Like the three below, it is written so
/// that NaN fails too.
fn positive(entry: &str, values: &[(&str, f32)]) -> Result<(), String> {
    let holds = |value: f32| value > 0.0 && value.is_finite();
    refuse(entry, values, holds, "be a positive number")
}

fn not_negative(entry: &str, values: &[(&str, f32)]) -> Result<(), String> {
    let holds = |value: f32| value >= 0.0 && value.is_finite();
    refuse(entry, values, holds, "be zero or more")
}

fn within(entry: &str, values: &[(&str, f32)]) -> Result<(), String> {
    refuse(
        entry,
        values,
        |value| (0.0..=1.0).contains(&value),
        "be from 0 to 1",
    )
}

fn between(entry: &str, values: &[(&str, f32)]) -> Result<(), String> {
    refuse(
        entry,
        values,
        |value| value > 0.0 && value < 1.0,
        "be between 0 and 1",
    )
}

fn refuse(
    entry: &str,
    values: &[(&str, f32)],
    holds: impl Fn(f32) -> bool,
    rule: &str,
) -> Result<(), String> {
    match values.iter().find(|(_, value)| !holds(*value)) {
        Some((name, value)) => Err(format!("{entry}{name} must {rule}, found {value}")),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::de::{SeqAccess, value::SeqDeserializer};

    #[test]
    fn a_fourth_entry_is_refused_before_decoding_even_without_a_count() {
        let mirror = Mirror {
            look: Look::LeftMirror,
            centre_m: [0.0; 3],
            normal: [0.0, 0.0, 1.0],
            width_m: 0.3,
            height_m: 0.1,
        };
        let entry = toml::Value::try_from(mirror).unwrap();
        let bad = toml::Value::Boolean(false);
        // An exact count of four must fail even before the first malformed entry.
        let four = SeqDeserializer::<_, toml::de::Error>::new(vec![bad.clone(); 4].into_iter());
        assert_eq!(four.size_hint(), Some(4));
        assert!(
            read_mirrors(four)
                .unwrap_err()
                .to_string()
                .contains("cab.mirror")
        );
        let values = [entry.clone(), entry.clone(), entry, bad]
            .into_iter()
            .filter(|_| true);
        let uncounted = SeqDeserializer::<_, toml::de::Error>::new(values);
        assert_eq!(uncounted.size_hint(), None);
        let reason = read_mirrors(uncounted).unwrap_err().to_string();
        assert!(
            reason.contains("cab.mirror") && reason.contains('4'),
            "{reason}"
        );
    }
}
