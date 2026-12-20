//! The drawing's own checks and placing (`drawn.rs`), on descriptions made here: each refusal by its words, each
//! limit from both sides, the description made for a file that gives none, the placing in the model's frame, and
//! finite numbers that overflow, each refused and none with a panic.

use super::*;

/// The sedan's outline: 1.80 by 4.70 m, from 0.15 to 1.45 m above the ground, on its middle line.
const SEDAN: Outline = Outline {
    from_m: [-0.90, 0.15, -2.35],
    to_m: [0.90, 1.45, 2.35],
};

/// The tests' three-axle vehicle's: 2.40 by 8.00 m, from 0.40 to 3.00 m, its front 4.30 m ahead of the frame's origin.
const THREE_AXLE: Outline = Outline {
    from_m: [-1.20, 0.40, -4.30],
    to_m: [1.20, 3.00, 3.70],
};

/// One whose first shape stands right of the middle line.
const OFF_THE_MIDDLE: Outline = Outline {
    from_m: [0.20, 0.30, -1.00],
    to_m: [2.00, 2.10, 3.00],
};

fn part(role: Role, from_m: [f32; 3], to_m: [f32; 3]) -> Part {
    Part {
        role,
        from_m,
        to_m,
        inset_front_m: 0.0,
        inset_rear_m: 0.0,
        inset_sides_m: 0.0,
    }
}

/// The sedan's description as its file gives it: a body part, the glass, the lamps' heights and the eye.
fn sedan() -> Description {
    Description {
        parts: vec![
            part(Role::Body, [-0.90, 0.422, -2.35], [0.90, 0.885, 2.35]),
            part(Role::Glass, [-0.81, 0.885, -1.046], [0.81, 1.45, 1.422]),
        ],
        lamps: Some(Lamps {
            front_m: 0.746,
            rear_m: 0.746,
        }),
        eye: [-0.37, 1.17, 0.28],
    }
}

/// The sedan's description changed by `change`.
fn sedan_with(change: impl FnOnce(&mut Description)) -> Description {
    let mut description = sedan();
    change(&mut description);
    description
}

/// The sedan's description with its glass part changed by `change`.
fn glass(change: impl FnOnce(&mut Part)) -> Description {
    sedan_with(|description| change(&mut description.parts[1]))
}

/// `result`'s refusal, which must hold every one of `words`.
#[track_caller]
fn refused(what: &str, result: Result<(), String>, words: &[&str]) -> String {
    let Err(refusal) = result else {
        panic!("accepted {what}");
    };
    for word in words {
        assert!(
            refusal.contains(word),
            "the refusal of {what} does not say {word:?}: {refusal}"
        );
    }
    refusal
}

/// Each of `found` within a hundredth of a millimetre of `expected`.
#[track_caller]
fn near(found: [f32; 3], expected: [f32; 3]) {
    let close = (0..3).all(|axis| (found[axis] - expected[axis]).abs() < 1e-5);
    assert!(close, "found {found:?}, expected {expected:?}");
}

/// The place a refusal of the cover names, in the unit's frame.
fn bare(refusal: &str) -> (f32, f32) {
    let (_, place) = refusal.split_once("no part stands at x ").unwrap();
    let (x, z) = place.split_once(", z ").unwrap();
    (x.parse().unwrap(), z.parse().unwrap())
}

#[test]
fn the_sedans_description_is_taken() {
    assert_eq!(check(&sedan(), &SEDAN), Ok(()));
}

/// The eight ways to give or leave out the three tables.
#[test]
fn the_three_tables_are_given_together_or_not_at_all() {
    assert_eq!(check_given(true, true, true), Ok(()));
    assert_eq!(check_given(false, false, false), Ok(()));
    let rule = "draw, lamps and cab are given together or not at all: ";
    for (draw, lamps, cab, found) in [
        (true, false, false, "found draw, not lamps and cab"),
        (false, true, false, "found lamps, not draw and cab"),
        (false, false, true, "found cab, not draw and lamps"),
        (true, true, false, "found draw and lamps, not cab"),
        (true, false, true, "found draw and cab, not lamps"),
        (false, true, true, "found lamps and cab, not draw"),
    ] {
        let refusal = refused(found, check_given(draw, lamps, cab), &[rule, found]);
        assert_eq!(refusal, format!("{rule}{found}"));
    }
}

#[test]
fn a_unit_draws_32_parts_at_most() {
    let body = sedan().parts[0].clone();
    let parts = |count| sedan_with(|description| description.parts = vec![body.clone(); count]);
    assert_eq!(check(&parts(32), &SEDAN), Ok(()));
    refused(
        "33 parts",
        check(&parts(33), &SEDAN),
        &["draw: a unit has 32 parts at most, found 33"],
    );
}

#[test]
fn each_part_is_a_box_of_a_finite_size() {
    refused(
        "a corner that is no number",
        check(&glass(|part| part.from_m[0] = f32::NAN), &SEDAN),
        &["draw 2: from_m[0] must be a finite number, found NaN"],
    );
    refused(
        "a part without end",
        check(&glass(|part| part.to_m[2] = f32::INFINITY), &SEDAN),
        &["draw 2: to_m[2] must be a finite number, found inf"],
    );
    refused(
        "a part of no height",
        check(&glass(|part| part.to_m[1] = part.from_m[1]), &SEDAN),
        &["draw 2: to_m[1] must be more than from_m[1], found 0.885 and 0.885"],
    );
    refused(
        "a part inside out",
        check(&glass(|part| part.to_m[0] = -1.0), &SEDAN),
        &["draw 2: to_m[0] must be more than from_m[0], found -1 and -0.81"],
    );
    // Finite corners whose distance is past every number.
    let endless = sedan_with(|description| {
        let trim = part(Role::Trim, [-0.5, 0.5, -3e38], [0.5, 0.6, 3e38]);
        description.parts.push(trim);
    });
    refused(
        "a part longer than any number",
        check(&endless, &SEDAN),
        &["draw 3: its size, to_m[2] - from_m[2], is not a finite number"],
    );
}

#[test]
fn the_insets_leave_the_top_face_a_size() {
    refused(
        "a negative inset",
        check(&glass(|part| part.inset_front_m = -0.1), &SEDAN),
        &["draw 2: inset_front_m must be zero or more, found -0.1"],
    );
    refused(
        "an inset that is no number",
        check(&glass(|part| part.inset_sides_m = f32::NAN), &SEDAN),
        &["draw 2: inset_sides_m must be zero or more, found NaN"],
    );
    refused(
        "an endless inset",
        check(&glass(|part| part.inset_rear_m = f32::INFINITY), &SEDAN),
        &["draw 2: inset_rear_m must be zero or more, found inf"],
    );
    // A hair under the part's length and width, and at them: the glass is 2.468 m long and 1.62 m wide.
    let length = |part: &Part| part.to_m[2] - part.from_m[2];
    let width = |part: &Part| part.to_m[0] - part.from_m[0];
    let ends = |hair: f32| {
        glass(|part| {
            part.inset_front_m = length(part) / 2.0;
            part.inset_rear_m = length(part) / 2.0 - hair;
        })
    };
    let sides = |hair: f32| glass(|part| part.inset_sides_m = width(part) / 2.0 - hair);
    assert_eq!(check(&ends(0.0001), &SEDAN), Ok(()));
    assert_eq!(check(&sides(0.0001), &SEDAN), Ok(()));
    refused(
        "insets as long as their part",
        check(&ends(0.0), &SEDAN),
        &[
            "draw 2: inset_front_m and inset_rear_m must be less than the part's length together, found ",
        ],
    );
    refused(
        "insets as wide as their part",
        check(&sides(0.0), &SEDAN),
        &["draw 2: inset_sides_m must be less than half the part's width, found 0.81"],
    );
    // Two insets whose sum is past every number, on a part 1e38 m long.
    let long = sedan_with(|description| {
        let mut trim = part(Role::Trim, [-0.5, 0.5, -5e37], [0.5, 0.6, 5e37]);
        trim.inset_front_m = 3e38;
        trim.inset_rear_m = 3e38;
        description.parts.push(trim);
    });
    refused(
        "insets past every number",
        check(&long, &SEDAN),
        &["draw 3: inset_front_m and inset_rear_m must be less than the part's length together"],
    );
}

#[test]
fn the_parts_cover_the_outline_on_the_ground_but_for_a_millimetre() {
    // The eye stands above every part here.
    let parts = |parts: Vec<Part>| Description {
        parts,
        lamps: None,
        eye: [-0.37, 1.17, 0.28],
    };
    let body =
        |[x0, x1]: [f32; 2], [z0, z1]: [f32; 2]| part(Role::Body, [x0, 0.422, z0], [x1, 0.885, z1]);
    let (width, length) = ([-0.90, 0.90], [-2.35, 2.35]);
    let cover = |description: Description| check(&description, &SEDAN);
    // One part as large as the outline; two that meet; two half a millimetre apart; a front half a millimetre short.
    assert_eq!(cover(parts(vec![body(width, length)])), Ok(()));
    let halves = vec![body([-0.90, 0.0], length), body([0.0, 0.90], length)];
    assert_eq!(cover(parts(halves)), Ok(()));
    let apart = vec![
        body([-0.90, -0.00025], length),
        body([0.00025, 0.90], length),
    ];
    assert_eq!(cover(parts(apart)), Ok(()));
    assert_eq!(cover(parts(vec![body(width, [-2.3495, 2.35])])), Ok(()));

    // Two millimetres apart, or short: refused, naming a place in the gap.
    let words = ["draw: the parts must cover the outline on the ground: no part stands at x "];
    let apart = vec![body([-0.90, -0.001], length), body([0.001, 0.90], length)];
    let gap = refused("a gap of 2 mm", cover(parts(apart)), &words);
    let (x, z) = bare(&gap);
    assert!(-0.001 < x && x < 0.001 && -2.35 < z && z < 2.35, "{gap}");
    let short = vec![body(width, [-2.348, 2.35])];
    let short = refused("a front 2 mm short", cover(parts(short)), &words);
    let (x, z) = bare(&short);
    assert!(-0.90 < x && x < 0.90 && -2.35 < z && z < -2.348, "{short}");

    // A corner no part stands on.
    let corner = vec![body(width, [-2.35, 0.0]), body([-0.90, 0.0], [0.0, 2.35])];
    let corner = refused("a bare corner", cover(parts(corner)), &words);
    let (x, z) = bare(&corner);
    assert!(0.0 < x && x < 0.90 && 0.0 < z && z < 2.35, "{corner}");

    // An outline 1e30 m wide whose two parts leave 1e29 m between them: refused, and no number on the way passes
    // every other.
    let wide = Outline {
        from_m: [-5e29, 0.15, -2.35],
        to_m: [5e29, 1.45, 2.35],
    };
    let apart = vec![body([-5e29, -5e28], length), body([5e28, 5e29], length)];
    let far = refused("a gap of 1e29 m", check(&parts(apart), &wide), &words);
    let (x, _) = bare(&far);
    assert!(-5e28 < x && x < 5e28, "{far}");
}

#[test]
fn the_lamps_stand_from_the_floor_to_the_roof() {
    let lamps = |front_m: f32, rear_m: f32| {
        sedan_with(|description| description.lamps = Some(Lamps { front_m, rear_m }))
    };
    assert_eq!(check(&lamps(0.15, 1.45), &SEDAN), Ok(()));
    let rule = "must lie between the body's floor and its roof, found ";
    refused(
        "a front lamp under the floor",
        check(&lamps(0.1499, 1.45), &SEDAN),
        &["lamps.front_m ", rule, "0.1499"],
    );
    refused(
        "a rear lamp over the roof",
        check(&lamps(0.15, 1.4501), &SEDAN),
        &["lamps.rear_m ", rule, "1.4501"],
    );
    refused(
        "a height that is no number",
        check(&lamps(f32::NAN, 0.746), &SEDAN),
        &["lamps.front_m ", rule, "NaN"],
    );
    refused(
        "an endless height",
        check(&lamps(0.746, f32::INFINITY), &SEDAN),
        &["lamps.rear_m ", rule, "inf"],
    );
}

#[test]
fn the_eye_lies_in_the_outline_and_inside_no_part_but_a_glass_one() {
    let eye = |eye: [f32; 3]| sedan_with(|description| description.eye = eye);
    // Inside the glass part, as the sedan's; on the outline's side; on the body part's top face.
    for taken in [
        [-0.37, 1.17, 0.28],
        [0.90, 1.17, 0.28],
        [-0.37, 0.885, 0.28],
    ] {
        assert_eq!(check(&eye(taken), &SEDAN), Ok(()), "{taken:?}");
    }
    refused(
        "an eye outside the outline",
        check(&eye([0.91, 1.17, 0.28]), &SEDAN),
        &[
            "cab.eye_m must lie in the outline's box",
            "found [0.91, 1.17, 0.28]",
        ],
    );
    refused(
        "an eye inside the body part",
        check(&eye([-0.37, 0.80, 0.28]), &SEDAN),
        &["cab.eye_m must lie inside no part but a glass one, found inside draw 1, a body part"],
    );
    refused(
        "an eye that is no number",
        check(&eye([-0.37, f32::NAN, 0.28]), &SEDAN),
        &["cab.eye_m[1] must be a finite number, found NaN"],
    );

    // A cargo box behind the cabin, its front face sloped back 0.50 m at its top. At the eye's height, (1.17 - 0.885)
    // / (1.45 - 0.885) of the way up, that face stands 1.752 m behind the frame's origin.
    let sloped = |z: f32| {
        sedan_with(|description| {
            let mut cargo = part(Role::Cargo, [-0.90, 0.885, 1.50], [0.90, 1.45, 2.35]);
            cargo.inset_front_m = 0.50;
            description.parts.push(cargo);
            description.eye = [-0.37, 1.17, z];
        })
    };
    assert_eq!(check(&sloped(1.74), &SEDAN), Ok(()));
    refused(
        "an eye inside a sloped part",
        check(&sloped(1.77), &SEDAN),
        &["found inside draw 3, a cargo part"],
    );

    // The same at a scale where the product of two of the part's numbers is past every number.
    let huge = Outline {
        from_m: [-1.5e38, 0.0, -1.5e38],
        to_m: [1.5e38, 3e38, 1.5e38],
    };
    let wedge = |x: f32| {
        let mut body = part(Role::Body, huge.from_m, huge.to_m);
        body.inset_sides_m = 1e38;
        Description {
            parts: vec![body],
            lamps: None,
            eye: [x, 1.5e38, 0.0],
        }
    };
    assert_eq!(check(&wedge(1.4e38), &huge), Ok(()));
    refused(
        "an eye inside a part 3e38 m wide",
        check(&wedge(0.5e38), &huge),
        &["found inside draw 1, a body part"],
    );
}

#[test]
fn a_file_without_the_tables_is_drawn_as_its_outlines_box() {
    for (outline, eye) in [
        (SEDAN, [0.0, 1.45, 0.0]),
        (THREE_AXLE, [0.0, 3.00, -0.30]),
        (OFF_THE_MIDDLE, [1.10, 2.10, 1.00]),
    ] {
        let made = described(&[], None, None, &outline);
        let body = part(Role::Body, outline.from_m, outline.to_m);
        assert_eq!(made.parts, [body], "{outline:?}");
        assert_eq!(made.lamps, None);
        near(made.eye, eye);
        assert_eq!(check(&made, &outline), Ok(()), "{outline:?}");
    }
    // A file's own three tables are sent as it gives them.
    let given = sedan();
    let eye = Some(given.eye);
    assert_eq!(
        described(&given.parts, given.lamps.as_ref(), eye, &SEDAN),
        given
    );
}

#[test]
fn a_part_is_placed_in_the_models_frame_with_its_insets() {
    // The three-axle vehicle's glass, its frame's origin 0.23 m behind the centre of mass, which is 1.00 m up.
    let mut cabin = part(Role::Glass, [-1.15, 1.90, -4.30], [1.15, 2.90, -2.50]);
    cabin.inset_front_m = 0.35;
    cabin.inset_sides_m = 0.05;
    let description = Description {
        parts: vec![cabin],
        lamps: None,
        eye: [-0.55, 2.30, -3.40],
    };
    let drawn = placed(&description, &THREE_AXLE, 0.23, 1.00, Vec::new());
    let [sent] = drawn.parts.as_slice() else {
        panic!("{:?}", drawn.parts);
    };
    let insets = (sent.inset_front, sent.inset_rear, sent.inset_sides);
    assert_eq!((sent.role, insets), (Role::Glass, (0.35, 0.0, 0.05)));
    near(sent.center, [0.0, 1.40, -3.17]);
    near(sent.half_extents, [1.15, 0.50, 0.90]);
    near(drawn.eye, [-0.55, 1.30, -3.17]);
    assert!(drawn.axles.is_empty() && drawn.lamps.is_empty());
}

#[test]
fn the_ten_lamps_stand_on_the_outlines_faces_at_the_files_heights() {
    let description = sedan_with(|description| {
        description.lamps = Some(Lamps {
            front_m: 0.70,
            rear_m: 0.80,
        })
    });
    // The sedan's frame: its origin 0.27 m behind the centre of mass, which is 0.55 m up.
    let lamps = placed(&description, &SEDAN, 0.27, 0.55, Vec::new()).lamps;
    let (front, rear) = (0.27 - 2.35 - 0.01, 0.27 + 2.35 + 0.01);
    let (low, high) = (0.70 - 0.55, 0.80 - 0.55);
    let head = [0.16, 0.06, 0.02];
    let brake = [0.15, 0.06, 0.02];
    let reversing = [0.06, 0.05, 0.02];
    let indicator = [0.06, 0.05, 0.025];
    let expected = [
        (LampKind::Head, [-0.62 * 0.90, low, front], head),
        (LampKind::Brake, [-0.62 * 0.90, high, rear], brake),
        (LampKind::Reversing, [-0.30 * 0.90, high, rear], reversing),
        (LampKind::Left, [-0.92 * 0.90, low, front], indicator),
        (LampKind::Left, [-0.92 * 0.90, high, rear], indicator),
        (LampKind::Head, [0.62 * 0.90, low, front], head),
        (LampKind::Brake, [0.62 * 0.90, high, rear], brake),
        (LampKind::Reversing, [0.30 * 0.90, high, rear], reversing),
        (LampKind::Right, [0.92 * 0.90, low, front], indicator),
        (LampKind::Right, [0.92 * 0.90, high, rear], indicator),
    ];
    assert_eq!(lamps.len(), expected.len());
    for (lamp, (kind, center, half)) in lamps.iter().zip(expected) {
        assert_eq!(lamp.kind, kind);
        near(lamp.center, center);
        near(lamp.half_extents, half);
    }
    // Off the middle line, they keep to the outline.
    let off = placed(&description, &OFF_THE_MIDDLE, 0.0, 1.0, Vec::new()).lamps;
    near(
        off[0].center,
        [1.10 - 0.62 * 0.90, 0.70 - 1.0, -1.00 - 0.01],
    );
    // A description without lamps has none.
    let made = described(&[], None, None, &SEDAN);
    assert!(
        placed(&made, &SEDAN, 0.27, 0.55, Vec::new())
            .lamps
            .is_empty()
    );
}

#[test]
fn a_twin_wheels_tyres_stand_either_side_of_its_middle() {
    assert_eq!(tyres(false, 0.21), [0.0]);
    let twin = tyres(true, 0.32);
    let either_side = (twin[0] + 0.184).abs() < 1e-6 && (twin[1] - 0.184).abs() < 1e-6;
    assert!(twin.len() == 2 && either_side, "{twin:?}");
}

#[test]
fn finite_numbers_placed_past_every_number_are_refused() {
    let axle = |z: f32| DrawnAxle {
        center: [0.0, -0.23, z],
        track: 1.56,
        radius: 0.32,
        width: 0.21,
        tyres: vec![0.0],
    };
    let axles = || vec![axle(-1.08), axle(1.62)];
    let on_sedan = |description: &Description, origin: f32| {
        check_placed(&placed(description, &SEDAN, origin, 0.55, axles()))
    };
    assert_eq!(on_sedan(&sedan(), 0.27), Ok(()));

    // A part whose middle lies 2.5e38 m behind the frame's origin, which is 1e38 m behind the centre of mass: the
    // file's numbers pass every check, and its place does not.
    let far = sedan_with(|description| {
        let trim = part(Role::Trim, [-0.90, 0.20, 2e38], [0.90, 0.30, 3e38]);
        description.parts.push(trim);
    });
    assert_eq!(check(&far, &SEDAN), Ok(()));
    refused(
        "a part placed past every number",
        on_sedan(&far, 1e38),
        &["draw 3: its place is not a finite number"],
    );

    // An outline whose middle and half length are finite and whose rear face, where the rear lamps stand, is not.
    let long = Outline {
        from_m: [-0.90, 0.15, 1e38],
        to_m: [0.90, 1.45, 3.3e38],
    };
    let on_long = |eye_z: f32| Description {
        parts: vec![part(Role::Body, long.from_m, [0.90, 0.885, 3.3e38])],
        lamps: Some(Lamps {
            front_m: 0.746,
            rear_m: 0.746,
        }),
        eye: [-0.37, 1.17, eye_z],
    };
    let long_placed =
        |description: &Description| check_placed(&placed(description, &long, 1e38, 0.55, axles()));
    assert_eq!(check(&on_long(1.5e38), &long), Ok(()));
    refused(
        "lamps placed past every number",
        long_placed(&on_long(1.5e38)),
        &["lamps: their place is not a finite number"],
    );

    // The eye moved past every number by the frame's origin.
    assert_eq!(check(&on_long(3e38), &long), Ok(()));
    refused(
        "an eye placed past every number",
        long_placed(&on_long(3e38)),
        &["cab.eye_m: its place is not a finite number"],
    );

    // An axle's middle.
    let past = 3e38_f32;
    let drawn = placed(
        &sedan(),
        &SEDAN,
        0.27,
        0.55,
        vec![axle(-1.08), axle(past + past)],
    );
    refused(
        "an axle placed past every number",
        check_placed(&drawn),
        &["axle 2: its place is not a finite number"],
    );
}
