//! Exercises as data: each file under `data/exercises/` gives an exercise's geometry (painted lines, cones,
//! parked cars, drawn-only markings), its start pose, its goal and its limits. sim-core parses the text (it reads
//! no files), puts the cones and parked cars into the physics world as fixed obstacles, and judges the drive
//! against the same geometry the game draws. A file also says which other drivers its drive has, its `traffic`
//! (`TrafficChoice`, read by `traffic_of`), which is no part of the exercise: a drive's traffic is its world's.
//!
//! Ground coordinates: x to the east (right), z to the south; a heading of 0 faces north (-z) and positive
//! headings turn to the right. Rectangles are axis-aligned, in metres.

use rapier3d::prelude::*;
use serde::{Deserialize, Serialize};

use crate::StartPose;

/// Height of the cones' colliders (and drawing), metres: a standard 0.7 m traffic cone.
pub const CONE_HEIGHT: f32 = 0.7;
/// Height of the parked cars' colliders (and drawing), metres.
pub const PARKED_CAR_HEIGHT: f32 = 1.45;

/// An axis-aligned rectangle on the ground: x from `x0` to `x1`, z from `z0` to `z1`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rect {
    pub x0: f32,
    pub z0: f32,
    pub x1: f32,
    pub z1: f32,
}

/// A traffic cone standing at (x, z) with base radius `r`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cone {
    pub x: f32,
    pub z: f32,
    pub r: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Left,
    Right,
}

/// The side of a cone the car's centre must pass, seen on the map.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Compass {
    West,
    East,
}

/// What finishes the exercise, and what is judged at the finish.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Goal {
    /// Free driving: no finish.
    Free,
    /// Park in `bay`: finished when the selector is put into P after the car has moved; the whole outline must
    /// then lie inside the bay; with a kerb, its nearest corner within the kerb's `max_distance_m` of it; with a
    /// facing, the car turned no further than its tolerance from its heading.
    Park {
        bay: Rect,
        #[serde(default)]
        kerb: Option<Kerb>,
        #[serde(default)]
        facing: Option<Facing>,
    },
    /// Stop with the car in `zone` (just before `line`) without touching the line: finished when the car has
    /// stood still there, or, once it has touched the line, wherever it stands still.
    StopLine { line: Rect, zone: Rect },
    /// Pass each cone (in the order of `Exercise::cones`, driving along z) on the given side, then cross
    /// `finish`.
    Slalom { pass: Vec<Compass>, finish: Rect },
    /// Reach `target_speed_kmh`; a stop signal comes a random delay later (between the two delays, drawn from
    /// the simulation's random source); then stop. The reaction (signal to brake pedal) and the stopping
    /// distance (signal to standstill) have limits.
    EmergencyStop {
        target_speed_kmh: f32,
        signal_delay_min_s: f32,
        signal_delay_max_s: f32,
        max_reaction_s: f32,
        max_stopping_distance_m: f32,
    },
    /// Follow the road network's route `name` (only with a world): finished when the car stands still near its
    /// end (within `route::FINISH_ZONE_M`), in its last lane or one beside it. Leaving the route is no fault.
    Route { name: String },
}

/// A kerb along the side of a parking space: touching it is a fault, and so is finishing further from it than
/// `max_distance_m`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kerb {
    pub rect: Rect,
    pub max_distance_m: f32,
}

/// The way a parked car must face: nose in or nose out of a bay, parallel to a kerb.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Facing {
    /// 0 faces north, positive turns to the right.
    pub heading_deg: f32,
    /// How far, either way, the car may be turned from it.
    pub tolerance_deg: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exercise {
    /// A stable name: the game finds the exercise's texts under it (`exercise.<key>.name`, `.goal`).
    pub key: String,
    pub start: StartPose,
    /// The ground's speed limit.
    pub speed_limit_kmh: f32,
    /// Painted lines; touching one is a fault.
    #[serde(default)]
    pub lines: Vec<Rect>,
    /// Cones: fixed obstacles; touching one is a fault.
    #[serde(default)]
    pub cones: Vec<Cone>,
    /// Parked cars: fixed obstacles; touching one is a fault.
    #[serde(default)]
    pub parked_cars: Vec<Rect>,
    /// Paint drawn for orientation (lane edges, a start box) and never judged.
    #[serde(default)]
    pub markings: Vec<Rect>,
    pub goal: Goal,
    /// Moving off needs this indicator (pulling out from a kerb), if set.
    #[serde(default)]
    pub move_off_signal: Option<Side>,
    /// Turning needs the indicator toward the turn.
    #[serde(default)]
    pub signal_turns: bool,
    /// Turning needs a look in the matching mirror (`Rules::observation`).
    #[serde(default)]
    pub observe_turns: bool,
}

impl Exercise {
    /// Parses and checks an exercise file's text. Its `traffic` is left out (`traffic_of` reads it); every other key
    /// must be one of the exercise's.
    pub fn from_toml(text: &str) -> Result<Exercise, String> {
        let mut file = toml::de::DeTable::parse(text).map_err(|e| e.to_string())?;
        file.get_mut().remove("traffic");
        let exercise =
            Exercise::deserialize(toml::de::Deserializer::from(file)).map_err(|mut e| {
                // What `toml::from_str` shows: the error's place in the text.
                e.set_input(Some(text));
                e.to_string()
            })?;
        exercise.check()?;
        Ok(exercise)
    }

    /// Refuses geometry and limits the simulation could not judge: values undefined or out of range,
    /// rectangles turned inside out, a slalom whose sides do not match its cones.
    pub fn check(&self) -> Result<(), String> {
        let start = &self.start;
        if ![start.x_m, start.z_m, start.heading_deg]
            .iter()
            .all(|v| v.is_finite())
        {
            return Err("the start pose must be finite".to_string());
        }
        positive("speed_limit_kmh", self.speed_limit_kmh)?;
        let rects = self
            .lines
            .iter()
            .chain(&self.parked_cars)
            .chain(&self.markings)
            .chain(self.goal_rects());
        for rect in rects {
            check_rect(rect)?;
        }
        for cone in &self.cones {
            if !(cone.x.is_finite() && cone.z.is_finite()) {
                return Err("a cone's position must be finite".to_string());
            }
            positive("a cone's r", cone.r)?;
        }
        match &self.goal {
            Goal::Free | Goal::StopLine { .. } => {}
            Goal::Route { name } => {
                if name.is_empty() {
                    return Err("a route goal needs the route's name".to_string());
                }
            }
            Goal::Park { kerb, facing, .. } => {
                if let Some(kerb) = kerb {
                    positive("kerb.max_distance_m", kerb.max_distance_m)?;
                }
                if let Some(facing) = facing
                    && !(facing.heading_deg.is_finite()
                        && facing.tolerance_deg > 0.0
                        && facing.tolerance_deg < 180.0)
                {
                    return Err(
                        "facing needs a finite heading and a tolerance between 0 and 180 degrees"
                            .to_string(),
                    );
                }
            }
            Goal::Slalom { pass, .. } => {
                if pass.len() != self.cones.len() {
                    return Err(format!(
                        "the slalom names {} sides for {} cones",
                        pass.len(),
                        self.cones.len()
                    ));
                }
            }
            Goal::EmergencyStop {
                target_speed_kmh,
                signal_delay_min_s,
                signal_delay_max_s,
                max_reaction_s,
                max_stopping_distance_m,
            } => {
                positive("target_speed_kmh", *target_speed_kmh)?;
                positive("max_reaction_s", *max_reaction_s)?;
                positive("max_stopping_distance_m", *max_stopping_distance_m)?;
                if !(0.0 <= *signal_delay_min_s
                    && signal_delay_min_s <= signal_delay_max_s
                    && *signal_delay_max_s <= 60.0)
                {
                    return Err(
                        "the signal delays must satisfy 0 <= min <= max <= 60 seconds".to_string(),
                    );
                }
            }
        }
        Ok(())
    }

    /// The goal's rectangles: the bay, the kerb, the stop line and its zone, the finish.
    pub fn goal_rects(&self) -> Vec<&Rect> {
        match &self.goal {
            Goal::Free | Goal::EmergencyStop { .. } | Goal::Route { .. } => Vec::new(),
            Goal::Park { bay, kerb, .. } => std::iter::once(bay)
                .chain(kerb.iter().map(|kerb| &kerb.rect))
                .collect(),
            Goal::Slalom { finish, .. } => vec![finish],
            Goal::StopLine { line, zone } => vec![line, zone],
        }
    }

    /// Puts the cones and the parked cars into the physics world as fixed colliders, in the file's order.
    pub fn add_obstacles(&self, physics: &mut PhysicsWorld) {
        for cone in &self.cones {
            physics.insert_collider(
                ColliderBuilder::cylinder(CONE_HEIGHT / 2.0, cone.r)
                    .translation(Vector::new(cone.x, CONE_HEIGHT / 2.0, cone.z))
                    .friction(0.5),
                None,
            );
        }
        for car in &self.parked_cars {
            physics.insert_collider(
                ColliderBuilder::cuboid(
                    (car.x1 - car.x0) / 2.0,
                    PARKED_CAR_HEIGHT / 2.0,
                    (car.z1 - car.z0) / 2.0,
                )
                .translation(Vector::new(
                    (car.x0 + car.x1) / 2.0,
                    PARKED_CAR_HEIGHT / 2.0,
                    (car.z0 + car.z1) / 2.0,
                ))
                .friction(0.5),
                None,
            );
        }
    }
}

/// Which other drivers a drive has (slice 4): none, or those of a traffic data file with the drive's traffic seed.
/// An exercise file says it for the game (`traffic_of`), a scenario file for its recorded drive, as
/// `traffic = "none"` or `traffic = { data = "../traffic/default.toml", seed = 1 }`, the data file relative to the
/// file that says it. Not a field of `Exercise`: the drive's traffic is its world's (`WorldConfig::traffic`), and
/// sim-core reads no file.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "toml::Value")]
pub enum TrafficChoice {
    None,
    Data { data: String, seed: u64 },
}

/// What a file may say for its traffic, in the refusals.
const TRAFFIC_SHAPES: &str = "`traffic` is \"none\" or { data = \"<file>\", seed = <number> }";

impl TryFrom<toml::Value> for TrafficChoice {
    type Error = String;

    /// `"none"`, or a table of exactly a data file and a seed; anything else is refused with what it may be.
    fn try_from(value: toml::Value) -> Result<TrafficChoice, String> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Data {
            data: String,
            seed: u64,
        }
        match value {
            toml::Value::String(word) if word == "none" => Ok(TrafficChoice::None),
            toml::Value::Table(table) => {
                let Data { data, seed } = table
                    .try_into()
                    .map_err(|e| format!("{TRAFFIC_SHAPES}: {e}"))?;
                Ok(TrafficChoice::Data { data, seed })
            }
            other => Err(format!("{TRAFFIC_SHAPES}, not {other}")),
        }
    }
}

/// The traffic an exercise file's text says, its `traffic`, which `Exercise::from_toml` leaves out; a file that does
/// not say is refused.
pub fn traffic_of(text: &str) -> Result<TrafficChoice, String> {
    #[derive(Deserialize)]
    struct Said {
        traffic: Option<TrafficChoice>,
    }
    let said: Said = toml::from_str(text).map_err(|e| e.to_string())?;
    said.traffic
        .ok_or_else(|| format!("the file does not say its traffic: {TRAFFIC_SHAPES}"))
}

fn positive(name: &str, value: f32) -> Result<(), String> {
    // Written so that NaN fails too.
    if value > 0.0 && value.is_finite() {
        Ok(())
    } else {
        Err(format!("{name} must be a positive number, found {value}"))
    }
}

fn check_rect(rect: &Rect) -> Result<(), String> {
    let finite = [rect.x0, rect.z0, rect.x1, rect.z1]
        .iter()
        .all(|v| v.is_finite());
    if finite && rect.x0 < rect.x1 && rect.z0 < rect.z1 {
        Ok(())
    } else {
        Err(format!("the rectangle {rect:?} is undefined or inside out"))
    }
}

impl Rect {
    /// The rectangle grown by `margin` on every side.
    pub fn grown(&self, margin: f32) -> Rect {
        Rect {
            x0: self.x0 - margin,
            z0: self.z0 - margin,
            x1: self.x1 + margin,
            z1: self.z1 + margin,
        }
    }

    pub fn contains_point(&self, [x, z]: [f32; 2]) -> bool {
        x >= self.x0 && x <= self.x1 && z >= self.z0 && z <= self.z1
    }

    /// Distance from a point to the rectangle (0 inside it).
    pub fn distance_to(&self, [x, z]: [f32; 2]) -> f32 {
        let dx = (self.x0 - x).max(0.0).max(x - self.x1);
        let dz = (self.z0 - z).max(0.0).max(z - self.z1);
        (dx * dx + dz * dz).sqrt()
    }
}

/// Whether the outline (four corners in order around it) lies wholly inside `rect`.
pub fn contains(rect: &Rect, outline: &[[f32; 2]; 4]) -> bool {
    outline.iter().all(|corner| rect.contains_point(*corner))
}

/// Whether a convex quadrilateral and a rectangle overlap: they do unless one of the four candidate axes (the
/// rectangle's two, the quadrilateral's two edge normals) separates them.
pub fn overlaps(outline: &[[f32; 2]; 4], rect: &Rect) -> bool {
    let corners = [
        [rect.x0, rect.z0],
        [rect.x1, rect.z0],
        [rect.x1, rect.z1],
        [rect.x0, rect.z1],
    ];
    let edge = |a: [f32; 2], b: [f32; 2]| [b[0] - a[0], b[1] - a[1]];
    let e0 = edge(outline[0], outline[1]);
    let e1 = edge(outline[1], outline[2]);
    let axes = [[1.0, 0.0], [0.0, 1.0], [-e0[1], e0[0]], [-e1[1], e1[0]]];
    axes.iter().all(|axis| {
        let span = |points: &[[f32; 2]; 4]| {
            points
                .iter()
                .map(|p| p[0] * axis[0] + p[1] * axis[1])
                .fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)))
        };
        let (a_lo, a_hi) = span(outline);
        let (b_lo, b_hi) = span(&corners);
        a_lo <= b_hi && b_lo <= a_hi
    })
}

/// Whether the outline comes within `reach` of the point (x, z): the point inside the outline, or nearer than
/// `reach` to one of its edges.
pub fn near_point(outline: &[[f32; 2]; 4], [x, z]: [f32; 2], reach: f32) -> bool {
    let (mut left_of_all, mut right_of_all) = (true, true);
    for i in 0..4 {
        let a = outline[i];
        let b = outline[(i + 1) % 4];
        let (ex, ez) = (b[0] - a[0], b[1] - a[1]);
        let (px, pz) = (x - a[0], z - a[1]);
        let length2 = ex * ex + ez * ez;
        let t = if length2 > 0.0 {
            ((px * ex + pz * ez) / length2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let (dx, dz) = (px - t * ex, pz - t * ez);
        if dx * dx + dz * dz <= reach * reach {
            return true;
        }
        // The same side of every edge (either winding): inside the convex outline.
        let cross = ex * pz - ez * px;
        left_of_all &= cross >= 0.0;
        right_of_all &= cross <= 0.0;
    }
    left_of_all || right_of_all
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A car-sized outline (1.8 by 4.7 m) centred at (x, z), straight or turned 45 degrees.
    pub fn outline(x: f32, z: f32, diagonal: bool) -> [[f32; 2]; 4] {
        let (hw, hl) = (0.9, 2.35);
        let local = [[-hw, -hl], [hw, -hl], [hw, hl], [-hw, hl]];
        let (c, s) = if diagonal {
            (0.70710677, 0.70710677)
        } else {
            (1.0, 0.0)
        };
        local.map(|[a, b]| [x + a * c - b * s, z + a * s + b * c])
    }

    #[test]
    fn overlap_containment_and_nearness_see_turned_outlines() {
        let bay = Rect {
            x0: 0.0,
            z0: 0.0,
            x1: 2.35,
            z1: 5.0,
        };
        let line = Rect {
            x0: 2.35,
            z0: 0.0,
            x1: 2.5,
            z1: 5.0,
        };
        assert!(contains(&bay, &outline(1.175, 2.5, false)));
        let turned = outline(1.175, 2.5, true);
        assert!(!contains(&bay, &turned));
        assert!(overlaps(&turned, &line));
        assert!(!overlaps(&outline(1.175, 2.5, false), &line));
        assert!(overlaps(&outline(1.775, 2.5, false), &line));
        // A turned outline near a rectangle but past its corner is separated by its own edge normal.
        assert!(!overlaps(&outline(-2.2, -2.2, true), &line));
        // A cone 0.05 m beyond the car's side: near within 0.1, not within 0.02; a cone under the car is near.
        let side = [0.9 + 0.05, 0.0];
        assert!(near_point(&outline(0.0, 0.0, false), side, 0.1));
        assert!(!near_point(&outline(0.0, 0.0, false), side, 0.02));
        assert!(near_point(&outline(0.0, 0.0, false), [0.3, 1.0], 0.0));
        assert!(near_point(&outline(0.0, 0.0, true), [0.0, 0.0], 0.0));
    }

    #[test]
    fn files_with_inside_out_rectangles_or_mismatched_sides_are_refused() {
        let base = "key = \"t\"\nspeed_limit_kmh = 10.0\nstart = { x_m = 0.0, z_m = 0.0, heading_deg = 0.0 }\n";
        assert!(Exercise::from_toml(&format!("{base}goal = \"free\"\n")).is_ok());
        let inside_out = format!(
            "{base}lines = [{{ x0 = 1.0, z0 = 0.0, x1 = 0.0, z1 = 1.0 }}]\ngoal = \"free\"\n"
        );
        assert!(Exercise::from_toml(&inside_out).is_err());
        let slalom = format!(
            "{base}cones = [{{ x = 0.0, z = -10.0, r = 0.2 }}]\n\
             [goal.slalom]\npass = [\"west\", \"east\"]\nfinish = {{ x0 = -5.0, z0 = -30.0, x1 = 5.0, z1 = -29.7 }}\n"
        );
        assert!(Exercise::from_toml(&slalom).unwrap_err().contains("sides"));
        assert!(Exercise::from_toml(&format!("{base}goal = \"free\"\nspeed = 3\n")).is_err());
    }

    /// T-2101: a file says its traffic as "none" or as a data file and a seed; anything else is refused with what it
    /// may be.
    #[test]
    fn a_file_says_its_traffic_as_none_or_a_data_file_and_a_seed_and_anything_else_is_refused() {
        let base = "key = \"t\"\nspeed_limit_kmh = 10.0\nstart = { x_m = 0.0, z_m = 0.0, heading_deg = 0.0 }\n\
                    goal = \"free\"\n";
        assert_eq!(
            traffic_of(&format!("{base}traffic = \"none\"\n")),
            Ok(TrafficChoice::None)
        );
        assert_eq!(
            traffic_of(&format!(
                "{base}traffic = {{ data = \"../traffic/default.toml\", seed = 7 }}\n"
            )),
            Ok(TrafficChoice::Data {
                data: "../traffic/default.toml".to_string(),
                seed: 7
            })
        );
        let shape = "{ data = \"<file>\", seed = <number> }";
        for (said, why) in [
            ("", "does not say"),
            ("traffic = \"some\"\n", "\"some\""),
            ("traffic = { data = \"x.toml\" }\n", "seed"),
            (
                "traffic = { data = \"x.toml\", seed = 7, density = 2 }\n",
                "density",
            ),
        ] {
            let refused = traffic_of(&format!("{base}{said}")).unwrap_err();
            assert!(
                refused.contains(why) && refused.contains("\"none\"") && refused.contains(shape),
                "{said:?}: {refused}"
            );
        }
    }

    /// T-2101: the exercise read from a file is the same with and without its `traffic`, and every other key is still
    /// held to the exercise's fields.
    #[test]
    fn an_exercise_is_the_same_with_and_without_its_traffic() {
        let base = "key = \"t\"\nspeed_limit_kmh = 10.0\nstart = { x_m = 0.0, z_m = 0.0, heading_deg = 0.0 }\n";
        let goal = "[goal.slalom]\npass = [\"west\"]\nfinish = { x0 = -5.0, z0 = -30.0, x1 = 5.0, z1 = -29.7 }\n";
        let cones = "cones = [{ x = 0.0, z = -10.0, r = 0.2 }]\n";
        let without = Exercise::from_toml(&format!("{base}{cones}{goal}")).unwrap();
        for traffic in [
            "traffic = \"none\"\n",
            "traffic = { data = \"../traffic/default.toml\", seed = 1 }\n",
        ] {
            assert_eq!(
                Exercise::from_toml(&format!("{base}{traffic}{cones}{goal}")),
                Ok(without.clone()),
                "{traffic}"
            );
        }
        let unknown = format!("{base}traffic = \"none\"\nspeed = 3\n{cones}{goal}");
        assert!(Exercise::from_toml(&unknown).unwrap_err().contains("speed"));
    }
}
