//! What a unit's file draws (SPEC-sim-vehicles, T-2209): its parts, its lamps' heights and its driver's eye as the
//! file gives them, or made from its outline when it gives none; what is refused; and the whole description placed in
//! the model's frame, as the server sends it to the game.
//!
//! A leaf: it is given plain numbers (the outline's box, the centre of mass's height, the frame's origin, the axles as
//! placed) and names no other module of the crate. Its arithmetic is the four operations and compares, so a file is
//! taken or refused the same on every machine. No tick reads it: the description's check calls it, and so does
//! `VehicleParams::drawn`.
//!
//! The unit's frame, in which a file gives its parts and its eye: x to the right from the unit's middle line, y up from
//! the ground, z backwards from midway between the middles of a vehicle's two groups of axles. The model's frame, in
//! which the description is sent: its origin at the centre of mass, x to the right, y up, z backwards.

use serde::{Deserialize, Serialize};

/// The most parts a unit draws: the bound on what an edited file or snapshot can make the game build.
const MAX_PARTS: usize = 32;

/// How much of the outline the parts may leave bare on the ground, between them or at its edges.
const COVER_M: f32 = 0.001;

/// How far a lamp stands proud of the outline's face.
const PROUD_M: f32 = 0.01;

/// A twin tyre's middle from its wheel's, in one tyre's widths: the two stand 1.15 widths apart.
const TWIN_APART: f32 = 0.575;

/// The ten lamps, as the game placed them before T-2209 (`game/car_model.gd`): their kind, whether they stand on the
/// outline's front face or on its rear one, how far to the side as a share of its half width, and their size in metres.
const LAMPS: [(LampKind, bool, f32, [f32; 3]); 10] = [
    (LampKind::Head, true, -0.62, [0.32, 0.12, 0.04]),
    (LampKind::Brake, false, -0.62, [0.30, 0.12, 0.04]),
    (LampKind::Reversing, false, -0.30, [0.12, 0.10, 0.04]),
    (LampKind::Left, true, -0.92, [0.12, 0.10, 0.05]),
    (LampKind::Left, false, -0.92, [0.12, 0.10, 0.05]),
    (LampKind::Head, true, 0.62, [0.32, 0.12, 0.04]),
    (LampKind::Brake, false, 0.62, [0.30, 0.12, 0.04]),
    (LampKind::Reversing, false, 0.30, [0.12, 0.10, 0.04]),
    (LampKind::Right, true, 0.92, [0.12, 0.10, 0.05]),
    (LampKind::Right, false, 0.92, [0.12, 0.10, 0.05]),
];

/// What a part is, which decides how the game draws it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Body,
    /// The cabin, which the driver's camera does not draw: the one part the driver's eye may be inside.
    Glass,
    Cargo,
    Bed,
    Frame,
    Trim,
}

/// A part to draw, as a file gives it: a box in the unit's frame between the corner nearest the left, the ground and
/// the front and the one across it, its top face set in by the insets.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub role: Role,
    pub from_m: [f32; 3],
    pub to_m: [f32; 3],
    /// How far the top face is set in at the front, at the rear and at each side; 0 when the file says nothing.
    #[serde(default)]
    pub inset_front_m: f32,
    #[serde(default)]
    pub inset_rear_m: f32,
    #[serde(default)]
    pub inset_sides_m: f32,
}

/// The lamps' heights above the ground, on the outline's front face and on its rear one.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lamps {
    pub front_m: f32,
    pub rear_m: f32,
}

/// The outline's box in the unit's frame: the body's length and width placed as the first shape is, from the body's
/// floor to its roof.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Outline {
    pub(crate) from_m: [f32; 3],
    pub(crate) to_m: [f32; 3],
}

/// A whole description in the unit's frame: the file's, or the one made for a file that gives none.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Description {
    parts: Vec<Part>,
    lamps: Option<Lamps>,
    eye: [f32; 3],
}

/// What a unit draws, in its model's frame: what the server sends.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawn {
    pub parts: Vec<DrawnPart>,
    /// From the front, each where its wheels stand at rest.
    pub axles: Vec<DrawnAxle>,
    /// Empty when the file gives no drawing.
    pub lamps: Vec<DrawnLamp>,
    /// The driver's eye.
    pub eye: [f32; 3],
}

/// A part's box, its centre and half sizes, and how far its top face is set in.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawnPart {
    pub role: Role,
    pub center: [f32; 3],
    pub half_extents: [f32; 3],
    pub inset_front: f32,
    pub inset_rear: f32,
    pub inset_sides: f32,
}

/// An axle's two wheels.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawnAxle {
    /// Midway between its wheels' centres, at rest.
    pub center: [f32; 3],
    /// From one wheel's centre to the other's.
    pub track: f32,
    pub radius: f32,
    /// One tyre's.
    pub width: f32,
    /// Each tyre's middle across from its wheel's centre: one, or a twin wheel's two.
    pub tyres: Vec<f32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LampKind {
    Head,
    Brake,
    Reversing,
    /// The indicators of each side.
    Left,
    Right,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DrawnLamp {
    pub kind: LampKind,
    pub center: [f32; 3],
    pub half_extents: [f32; 3],
}

/// Check 0: a file gives its parts, its lamps and its cab together, or none of them.
pub(crate) fn check_given(draw: bool, lamps: bool, cab: bool) -> Result<(), String> {
    let tables = [("draw", draw), ("lamps", lamps), ("cab", cab)];
    if tables.iter().all(|(_, given)| *given == draw) {
        return Ok(());
    }
    let names = |given: bool| {
        let names: Vec<&str> = tables
            .iter()
            .filter(|table| table.1 == given)
            .map(|table| table.0)
            .collect();
        names.join(" and ")
    };
    Err(format!(
        "draw, lamps and cab are given together or not at all: found {}, not {}",
        names(true),
        names(false)
    ))
}

/// The description sent: the file's own when it gives the three tables, else one body part as the outline's box, no
/// lamp, and the eye in the middle of the outline's top face.
pub(crate) fn described(
    parts: &[Part],
    lamps: Option<&Lamps>,
    eye: Option<[f32; 3]>,
    outline: &Outline,
) -> Description {
    if let (false, Some(lamps), Some(eye)) = (parts.is_empty(), lamps, eye) {
        return Description {
            parts: parts.to_vec(),
            lamps: Some(*lamps),
            eye,
        };
    }
    let (from, to) = (outline.from_m, outline.to_m);
    let body = Part {
        role: Role::Body,
        from_m: from,
        to_m: to,
        inset_front_m: 0.0,
        inset_rear_m: 0.0,
        inset_sides_m: 0.0,
    };
    Description {
        parts: vec![body],
        lamps: None,
        eye: [
            from[0] / 2.0 + to[0] / 2.0,
            to[1],
            from[2] / 2.0 + to[2] / 2.0,
        ],
    }
}

/// Checks 1 to 6, on the description as it will be sent and in the unit's frame, naming the first wrong value. Each
/// compare is written so that NaN, or a number past every other on the way, refuses: a value passes because a compare
/// holds.
pub(crate) fn check(description: &Description, outline: &Outline) -> Result<(), String> {
    let parts = &description.parts;
    if parts.len() > MAX_PARTS {
        return Err(format!(
            "draw: a unit has {MAX_PARTS} parts at most, found {}",
            parts.len()
        ));
    }
    for (index, part) in parts.iter().enumerate() {
        check_part(part).map_err(|e| format!("draw {}: {e}", index + 1))?;
    }
    check_cover(parts, outline)?;
    let (floor, roof) = (outline.from_m[1], outline.to_m[1]);
    if let Some(lamps) = &description.lamps {
        for (name, height) in [("front_m", lamps.front_m), ("rear_m", lamps.rear_m)] {
            if !(floor <= height && height <= roof) {
                return Err(format!(
                    "lamps.{name} must lie between the body's floor and its roof, found {height}"
                ));
            }
        }
    }
    check_eye(description, outline)
}

fn check_box(from_m: [f32; 3], to_m: [f32; 3]) -> Result<(), String> {
    for axis in 0..3 {
        let (from, to) = (from_m[axis], to_m[axis]);
        for (name, value) in [("from_m", from), ("to_m", to)] {
            if !value.is_finite() {
                return Err(format!(
                    "{name}[{axis}] must be a finite number, found {value}"
                ));
            }
        }
        if to <= from {
            return Err(format!(
                "to_m[{axis}] must be more than from_m[{axis}], found {to} and {from}"
            ));
        }
        if !(to - from).is_finite() {
            return Err(format!(
                "its size, to_m[{axis}] - from_m[{axis}], is not a finite number"
            ));
        }
    }
    Ok(())
}

/// Checks 2 and 3, of one part: a box of a finite size, whose insets leave its top face a length and a width.
fn check_part(part: &Part) -> Result<(), String> {
    check_box(part.from_m, part.to_m)?;
    let (front, rear, sides) = (part.inset_front_m, part.inset_rear_m, part.inset_sides_m);
    for (name, value) in [
        ("inset_front_m", front),
        ("inset_rear_m", rear),
        ("inset_sides_m", sides),
    ] {
        if !(value >= 0.0 && value.is_finite()) {
            return Err(format!("{name} must be zero or more, found {value}"));
        }
    }
    let leaves = |insets: f32, size: f32| insets < size;
    let length = part.to_m[2] - part.from_m[2];
    if !leaves(front + rear, length) {
        return Err(format!(
            "inset_front_m and inset_rear_m must be less than the part's length together, found {front} and {rear} \
             on {length}"
        ));
    }
    let width = part.to_m[0] - part.from_m[0];
    if !leaves(2.0 * sides, width) {
        return Err(format!(
            "inset_sides_m must be less than half the part's width, found {sides} on {width}"
        ));
    }
    Ok(())
}

/// Check 4: the parts' ground plans together cover the outline's rectangle, but for gaps of `COVER_M` at most. Each
/// plan is widened by half of it and the outline narrowed by half; the rectangle is cut along every widened edge inside
/// it, and a cell is covered when a part holds its middle, since a part that holds a cell's middle holds the whole
/// cell. At most 65 by 65 cells and 32 parts, when a description is loaded.
fn check_cover(parts: &[Part], outline: &Outline) -> Result<(), String> {
    let half = COVER_M / 2.0;
    let plans: Vec<[f32; 4]> = parts
        .iter()
        .map(|part| {
            let ([left, _, front], [right, _, rear]) = (part.from_m, part.to_m);
            [left - half, right + half, front - half, rear + half]
        })
        .collect();
    // Along an axis of the outline, the cuts at the plans' two edges `edges` that lie inside it.
    let cuts = |axis: usize, edges: [usize; 2]| {
        let (low, high) = (outline.from_m[axis] + half, outline.to_m[axis] - half);
        let mut cuts = vec![low, high];
        for plan in &plans {
            let inside = edges.map(|edge| plan[edge]);
            cuts.extend(inside.into_iter().filter(|cut| low < *cut && *cut < high));
        }
        cuts.sort_by(f32::total_cmp);
        cuts
    };
    let (across, along) = (cuts(0, [0, 1]), cuts(2, [2, 3]));
    for x in across.windows(2) {
        let middle_x = x[0] / 2.0 + x[1] / 2.0;
        for z in along.windows(2) {
            let middle_z = z[0] / 2.0 + z[1] / 2.0;
            let holds = |plan: &[f32; 4]| {
                plan[0] <= middle_x
                    && middle_x <= plan[1]
                    && plan[2] <= middle_z
                    && middle_z <= plan[3]
            };
            if !plans.iter().any(holds) {
                return Err(format!(
                    "draw: the parts must cover the outline on the ground: no part stands at x {middle_x}, z \
                     {middle_z}"
                ));
            }
        }
    }
    Ok(())
}

/// Check 6: the eye finite, in the outline's box or on its faces, and strictly inside no part but a glass one.
fn check_eye(description: &Description, outline: &Outline) -> Result<(), String> {
    check_inside(description.eye, outline)?;
    for (index, part) in description.parts.iter().enumerate() {
        check_outside(description.eye, index, part)?;
    }
    Ok(())
}

fn check_inside(eye: [f32; 3], outline: &Outline) -> Result<(), String> {
    for (axis, value) in eye.iter().enumerate() {
        if !value.is_finite() {
            return Err(format!(
                "cab.eye_m[{axis}] must be a finite number, found {value}"
            ));
        }
    }
    let (from, to) = (outline.from_m, outline.to_m);
    if !(0..3).all(|axis| from[axis] <= eye[axis] && eye[axis] <= to[axis]) {
        return Err(format!(
            "cab.eye_m must lie in the outline's box, from {from:?} to {to:?}, found {eye:?}"
        ));
    }
    Ok(())
}

fn check_outside(eye: [f32; 3], index: usize, part: &Part) -> Result<(), String> {
    if part.role != Role::Glass && !outside(part, eye) {
        let role = format!("{:?}", part.role).to_lowercase();
        return Err(format!(
            "cab.eye_m must lie inside no part but a glass one, found inside draw {}, a {role} part at {eye:?}",
            index + 1
        ));
    }
    Ok(())
}

/// Check the eye against the actual boxes the game reconstructs. Translating an
/// eye and a face by the same amount can round them to opposite sides of one another.
pub(crate) fn check_clearance(
    drawn: &Drawn,
    (center, half): ([f32; 3], [f32; 3]),
) -> Result<(), String> {
    let bounds = |center: [f32; 3], half: [f32; 3]| Outline {
        from_m: std::array::from_fn(|i| center[i] - half[i]),
        to_m: std::array::from_fn(|i| center[i] + half[i]),
    };
    let outline = bounds(center, half);
    check_box(outline.from_m, outline.to_m).map_err(|e| format!("outline: {e}"))?;
    check_inside(drawn.eye, &outline)?;
    for (index, placed) in drawn.parts.iter().enumerate() {
        let Outline { from_m, to_m } = bounds(placed.center, placed.half_extents);
        let part = Part {
            role: placed.role,
            from_m,
            to_m,
            inset_front_m: placed.inset_front,
            inset_rear_m: placed.inset_rear,
            inset_sides_m: placed.inset_sides,
        };
        check_part(&part).map_err(|e| format!("draw {}: {e}", index + 1))?;
        check_outside(drawn.eye, index, &part)?;
    }
    Ok(())
}

/// Whether `eye` lies outside `part` or on its faces. A part with insets narrows toward its top face: at a share `up`
/// of its height, its sides stand `up` times their insets in. The share is a quotient of the part's own finite numbers,
/// from 0 to 1, so no product here passes every number.
fn outside(part: &Part, eye: [f32; 3]) -> bool {
    let ([x0, y0, z0], [x1, y1, z1]) = (part.from_m, part.to_m);
    let [x, y, z] = eye;
    if y <= y0 || y >= y1 {
        return true;
    }
    let up = (y - y0) / (y1 - y0);
    let (sides, front, rear) = (
        up * part.inset_sides_m,
        up * part.inset_front_m,
        up * part.inset_rear_m,
    );
    x <= x0 + sides || x >= x1 - sides || z <= z0 + front || z >= z1 - rear
}

/// A cab point in the model's frame. The eye and each mirror centre start in the file's frame.
pub(crate) fn point([x, y, z]: [f32; 3], origin: f32, height: f32) -> [f32; 3] {
    [x, y - height, origin + z]
}

/// The description placed in the model's frame: the frame's origin `origin` behind the centre of mass, which stands
/// `height` above the ground; the axles as the caller placed them.
pub(crate) fn placed(
    description: &Description,
    outline: &Outline,
    origin: f32,
    height: f32,
    axles: Vec<DrawnAxle>,
) -> Drawn {
    let place = |from: [f32; 3], to: [f32; 3]| {
        let half: [f32; 3] = std::array::from_fn(|axis| (to[axis] - from[axis]) / 2.0);
        let [left, floor, front] = from;
        let center = [
            left + half[0],
            floor + half[1] - height,
            origin + (front + half[2]),
        ];
        (center, half)
    };
    let parts = description.parts.iter().map(|part| {
        let (center, half_extents) = place(part.from_m, part.to_m);
        DrawnPart {
            role: part.role,
            center,
            half_extents,
            inset_front: part.inset_front_m,
            inset_rear: part.inset_rear_m,
            inset_sides: part.inset_sides_m,
        }
    });
    let (center, half) = place(outline.from_m, outline.to_m);
    let lamps = description.lamps.iter().flat_map(|lamps| {
        LAMPS.map(|(kind, on_front, share, size)| {
            let (lamp_height, z) = if on_front {
                (lamps.front_m, center[2] - half[2] - PROUD_M)
            } else {
                (lamps.rear_m, center[2] + half[2] + PROUD_M)
            };
            DrawnLamp {
                kind,
                center: [center[0] + share * half[0], lamp_height - height, z],
                half_extents: size.map(|size| size / 2.0),
            }
        })
    });
    Drawn {
        parts: parts.collect(),
        axles,
        lamps: lamps.collect(),
        eye: point(description.eye, origin, height),
    }
}

/// The middles of a wheel's tyres across from its centre: one in the middle, or a twin wheel's two either side.
pub(crate) fn tyres(twin: bool, width: f32) -> Vec<f32> {
    if twin {
        vec![-TWIN_APART * width, TWIN_APART * width]
    } else {
        vec![0.0]
    }
}

/// Check 7: every number of the description as placed is finite. A file's finite numbers can still be placed past
/// every number, by the frame's origin or at a face of the outline.
pub(crate) fn check_placed(drawn: &Drawn) -> Result<(), String> {
    if !finite(&drawn.eye) {
        return Err("cab.eye_m: its place is not a finite number".to_string());
    }
    for (index, part) in drawn.parts.iter().enumerate() {
        let insets = [part.inset_front, part.inset_rear, part.inset_sides];
        if !(finite(&part.center) && finite(&part.half_extents) && finite(&insets)) {
            return Err(format!(
                "draw {}: its place is not a finite number",
                index + 1
            ));
        }
    }
    for (index, axle) in drawn.axles.iter().enumerate() {
        let sizes = [axle.track, axle.radius, axle.width];
        if !(finite(&axle.center) && finite(&sizes) && finite(&axle.tyres)) {
            return Err(format!(
                "axle {}: its place is not a finite number",
                index + 1
            ));
        }
    }
    let lamp = |lamp: &DrawnLamp| finite(&lamp.center) && finite(&lamp.half_extents);
    if !drawn.lamps.iter().all(lamp) {
        return Err("lamps: their place is not a finite number".to_string());
    }
    Ok(())
}

fn finite(values: &[f32]) -> bool {
    values.iter().all(|value| value.is_finite())
}

#[cfg(test)]
#[path = "drawn_tests.rs"]
mod tests;
