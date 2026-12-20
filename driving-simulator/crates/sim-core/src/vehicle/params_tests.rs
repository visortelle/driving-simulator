//! The description of a unit (`params.rs`): the sedan's file in its form, each wrong value refused by its name and
//! what was found, a variant applied, the menu's summary of the drive, and the sedan with its ball and the caravan
//! with its coupling, as T-2151 measured them; what the sedan draws, and a drawing refused in a file and in a restored
//! state (T-2209), and the cab and its mirrors in both frames (T-2259).

use super::params::*;
use crate::drivetrain::Scheme;

const SEDAN: &str = include_str!("../../../../data/vehicles/sedan.toml");
const MANUAL: &str = include_str!("../../tests/vehicles/manual.toml");

/// The caravan T-2151 measured (`project/reviews/T-2151/measurements/hitch_spike.rs`, its `rig_caravan`), as a
/// trailer's file: its one axle's place is the frame's origin, and its ball stands 3.90 m ahead of it. The tyre's
/// width and the largest angle are this test's own.
const CARAVAN: &str = r#"
name = "Caravan"
class = "trailer"

[body]
mass_kg = 1300.0
length_m = 5.20
width_m = 2.30
height_m = 2.60
ground_clearance_m = 0.40
centre_of_mass_height_m = 0.95
nose_load_share = 0.0512820513        # 0.20 m ahead of the axle, of the 3.90 m to the ball

[[axle]]
group = "rear"
behind_first_m = 0.0
track_m = 2.10
steer = 0.0
driven = false
tyres = "single"
liftable = false
radius_m = 0.31
width_m = 0.185
stiffness_n_per_m = 80000.0
damping_compression_ns_per_m = 3000.0
damping_rebound_ns_per_m = 5000.0
travel_m = 0.07
brake_share = 1.0
handbrake = false

[[shape]]
from_m = [-1.15, 0.40, -2.60]
to_m = [1.15, 2.60, 2.60]

[tyres]
friction = 1.0
rolling_resistance = 0.012

[coupling]
kind = "ball"
ahead_of_axles_m = 3.90
height_m = 0.42
max_angle_deg = 80.0
"#;

fn sedan() -> VehicleParams {
    VehicleParams::from_toml(SEDAN).unwrap()
}

/// `text` with `from` written as `to`, wherever it stands; it must stand somewhere, or the test edits nothing.
fn edited(text: &str, from: &str, to: &str) -> String {
    assert!(text.contains(from), "nothing to edit: {from}");
    text.replace(from, to)
}

/// `text` with `extra` before its first shape, where an axle goes.
fn with_axle(text: &str, extra: &str) -> String {
    edited(text, "[[shape]]", &format!("{extra}\n[[shape]]"))
}

/// An axle of the sedan's wheels.
fn axle(group: &str, behind_first_m: f32, driven: bool) -> String {
    format!(
        r#"
[[axle]]
group = "{group}"
behind_first_m = {behind_first_m:?}
track_m = 1.56
steer = 0.0
driven = {driven}
tyres = "single"
liftable = false
radius_m = 0.32
width_m = 0.21
stiffness_n_per_m = 30000.0
damping_compression_ns_per_m = 2500.0
damping_rebound_ns_per_m = 4000.0
travel_m = 0.08
brake_share = 0.0
handbrake = false
"#
    )
}

/// A variant with both its tables, at the end of a file.
fn variant(key: &str, name: &str, lock_deg: f32, power_kw: f32) -> String {
    format!(
        r#"
[[variant]]
key = "{key}"
name = "{name}"
[variant.steering]
max_angle_deg = {lock_deg:?}
turns_lock_to_lock = 2.5
half_angle_speed_kmh = 45.0
rate_deg_per_s = 80.0
[variant.drivetrain]
scheme = "automatic_v0"
max_force_n = 4500.0
max_power_kw = {power_kw:?}
reverse_max_speed_kmh = 15.0
[variant.drivetrain.starter]
lock = "park_or_neutral"
time_s = 1.0
"#
    )
}

/// The sedan's file with two variants, "quick" the first.
fn with_variants() -> String {
    format!(
        "{SEDAN}{}{}",
        variant("quick", "Quick", 30.0, 120.0),
        variant("town", "Town", 40.0, 60.0)
    )
}

/// `text` without every table `header` opens, each up to the next table's header.
fn without(text: &str, header: &str) -> String {
    let mut text = if header == "[cab]" {
        without(text, "[[cab.mirror]]")
    } else {
        text.to_string()
    };
    while let Some(at) = text.find(header) {
        let after = at + header.len();
        let end = text[after..]
            .find("\n[")
            .map_or(text.len(), |next| after + next + 1);
        text.replace_range(at..end, "");
    }
    text
}

/// `result`'s refusal, which must hold every one of `words`.
fn refused<T>(what: &str, result: Result<T, String>, words: &[&str]) {
    let Err(refusal) = result else {
        panic!("accepted a file with {what}");
    };
    for word in words {
        assert!(
            refusal.contains(word),
            "the refusal of {what} does not say {word:?}: {refusal}"
        );
    }
}

#[test]
fn the_sedan_file_parses_in_the_new_shape() {
    let params = sedan();
    assert_eq!(params.class, VehicleClass::Car);
    assert_eq!(params.body.mass_kg, 1450.0);
    let [front, rear] = params.axle.as_slice() else {
        panic!("{} axles, not 2", params.axle.len());
    };
    assert_eq!((front.group, rear.group), (Group::Front, Group::Rear));
    assert_eq!((front.steer, rear.steer), (1.0, 0.0));
    assert_eq!((front.driven, rear.driven), (true, false));
    assert_eq!((front.brake_share, rear.brake_share), (0.70, 0.30));
    assert_eq!((front.handbrake, rear.handbrake), (false, true));
    assert_eq!(params.shape.len(), 1);
    assert_eq!(params.drivetrain.scheme, Scheme::AutomaticV0);
    assert_eq!(params.wheelbase_m(), 2.70);
    assert_eq!(params.drive(), Drive::Front);
    assert!(params.hitch.is_empty() && params.variant.is_empty());
    assert_eq!(params.chosen_variant, None);
}

#[test]
fn each_wrong_value_is_refused_by_its_name_and_value() {
    let vehicle = |what: &str, text: String, words: &[&str]| {
        refused(what, VehicleParams::from_toml(&text), words);
    };
    let sedan = |what: &str, from: &str, to: &str, words: &[&str]| {
        vehicle(what, edited(SEDAN, from, to), words);
    };

    // The body.
    sedan("a typo in a key", "mass_kg", "mass_kgs", &["mass_kgs"]);
    sedan(
        "a negative mass",
        "mass_kg = 1450.0",
        "mass_kg = -1.0",
        &["body.mass_kg", "positive", "-1"],
    );
    sedan(
        "a load share over one",
        "front_axle_load_share = 0.60",
        "front_axle_load_share = 1.5",
        &["body.front_axle_load_share", "1.5"],
    );
    sedan(
        "a centre of mass above the roof",
        "centre_of_mass_height_m = 0.55",
        "centre_of_mass_height_m = 1.50",
        &["body.centre_of_mass_height_m", "1.5"],
    );
    sedan("a class of no vehicle", r#""car""#, r#""boat""#, &["boat"]);

    // The axles: their groups, their places, their numbers.
    let second = SEDAN.match_indices("[[axle]]").nth(1).unwrap().0;
    let shapes = SEDAN.find("[[shape]]").unwrap();
    let no_rear = format!("{}{}", &SEDAN[..second], &SEDAN[shapes..]);
    vehicle("no rear axle", no_rear, &["1 front", "0 rear"]);
    sedan(
        "a group of no axle",
        r#"group = "rear""#,
        r#"group = "middle""#,
        &["middle"],
    );
    vehicle(
        "a front axle behind a rear one",
        with_axle(SEDAN, &axle("front", 3.5, false)),
        &["axle 3", "front"],
    );
    sedan(
        "a first axle not at 0",
        "behind_first_m = 0.0",
        "behind_first_m = 0.5",
        &["axle 1", "behind_first_m", "0.5"],
    );
    sedan(
        "an axle ahead of the first",
        "behind_first_m = 2.70",
        "behind_first_m = -1.0",
        &["axle 2", "behind_first_m", "-1"],
    );
    sedan(
        "two axles at one place",
        "behind_first_m = 2.70",
        "behind_first_m = 0.0",
        &["axle 2", "behind_first_m", "0 and 0"],
    );
    let six: String = [3.0, 3.3, 3.6, 3.9]
        .iter()
        .map(|at| axle("rear", *at, false))
        .collect();
    vehicle("twelve wheels", with_axle(SEDAN, &six), &["ten", "12"]);
    for (key, value) in [
        ("track_m", "1.56"),
        ("radius_m", "0.32"),
        ("width_m", "0.21"),
        ("stiffness_n_per_m", "30000.0"),
        ("damping_compression_ns_per_m", "2500.0"),
        ("damping_rebound_ns_per_m", "4000.0"),
        ("travel_m", "0.08"),
    ] {
        for wrong in ["0.0", "-0.1", "nan", "inf"] {
            sedan(
                &format!("an axle's {key} of {wrong}"),
                &format!("\n{key} = {value}"),
                &format!("\n{key} = {wrong}"),
                &["axle 1", key, "positive"],
            );
        }
    }
    sedan(
        "an axle's friction of 0",
        "\nliftable = false",
        "\nliftable = false\nfriction = 0.0",
        &["axle 1", "friction", "found 0"],
    );
    sedan(
        "a wheel higher than the centre of mass",
        "radius_m = 0.32",
        "radius_m = 0.60",
        &["axle 1", "radius_m", "0.6"],
    );
    sedan(
        "a steer share over one",
        "steer = 1.0",
        "steer = 1.5",
        &["axle 1", "steer", "1.5"],
    );
    sedan(
        "a steer share that is no number",
        "steer = 1.0",
        "steer = nan",
        &["axle 1", "steer", "NaN"],
    );
    sedan(
        "a negative brake share",
        "brake_share = 0.30",
        "brake_share = -0.30",
        &["axle 2", "brake_share", "-0.3"],
    );
    sedan(
        "brake shares that sum to 0.9",
        "brake_share = 0.30",
        "brake_share = 0.20",
        &["brake_share", "sum to 1", "0.9"],
    );
    sedan(
        "no steered axle",
        "steer = 1.0",
        "steer = 0.0",
        &["steer", "0 on every axle"],
    );
    sedan(
        "no driven axle",
        "driven = true",
        "driven = false",
        &["driven", "false on every axle"],
    );
    sedan(
        "a handbrake on no axle",
        "handbrake = true",
        "handbrake = false",
        &["brakes.handbrake_force_n", "3000"],
    );

    // The shapes.
    let tyres = SEDAN.find("[tyres]").unwrap();
    let no_shape = format!("{}{}", &SEDAN[..shapes], &SEDAN[tyres..]);
    vehicle("no shape", no_shape.clone(), &["shape"]);
    vehicle(
        "an empty list of shapes",
        edited(&no_shape, "name =", "shape = []\nname ="),
        &["shape", "none"],
    );
    sedan(
        "a shape without end",
        "to_m = [0.90, 1.45, 2.35]",
        "to_m = [0.90, 1.45, inf]",
        &["shape 1", "to_m[2]", "inf"],
    );
    sedan(
        "a shape from no number",
        "from_m = [-0.90,",
        "from_m = [nan,",
        &["shape 1", "from_m[0]", "NaN"],
    );
    sedan(
        "a shape of no depth",
        "to_m = [0.90, 1.45, 2.35]",
        "to_m = [0.90, 1.45, -2.35]",
        &["shape 1", "to_m[2]", "-2.35 and -2.35"],
    );
    vehicle(
        "a shape longer than any number",
        edited(
            &edited(SEDAN, "0.15, -2.35]", "0.15, -3e38]"),
            "1.45, 2.35]",
            "1.45, 3e38]",
        ),
        &["shape 1", "to_m[2]", "from_m[2]", "finite"],
    );
    vehicle(
        "a second shape inside out",
        edited(
            SEDAN,
            "[tyres]",
            "[[shape]]\nfrom_m = [0.5, 1.0, 0.0]\nto_m = [-0.5, 1.2, 1.0]\n\n[tyres]",
        ),
        &["shape 2", "to_m[0]", "-0.5 and 0.5"],
    );
    vehicle(
        "a body placed past every number",
        edited(
            &edited(SEDAN, "length_m = 4.70", "length_m = 3.4e38"),
            "0.15, -2.35]",
            "0.15, 3.3e38]",
        )
        .replace("1.45, 2.35]", "1.45, 3.35e38]"),
        &["body", "finite"],
    );

    // The rest of the car.
    sedan(
        "a lock of 60 degrees",
        "max_angle_deg = 35.0",
        "max_angle_deg = 60.0",
        &["steering.max_angle_deg", "below 60", "60"],
    );
    sedan(
        "a steering wheel that does not turn",
        "turns_lock_to_lock = 2.8",
        "turns_lock_to_lock = 0.0",
        &["steering.turns_lock_to_lock", "found 0"],
    );
    sedan(
        "no power",
        "max_power_kw = 85.0",
        "max_power_kw = 0.0",
        &["drivetrain.max_power_kw", "found 0"],
    );
    sedan(
        "a scheme of no drivetrain",
        r#""automatic_v0""#,
        r#""steam""#,
        &["steam"],
    );
    sedan(
        "a flash rate of 30 a minute",
        "indicator_flashes_per_minute = 90.0",
        "indicator_flashes_per_minute = 30.0",
        &["controls.indicator_flashes_per_minute", "30"],
    );
    sedan(
        "an indicator armed past the lock",
        "indicator_cancel_arm_deg = 5.0",
        "indicator_cancel_arm_deg = 36.0",
        &["release", "36"],
    );

    // Keys and sections this version does not read.
    sedan(
        "the wheelbase of the form before",
        "name =",
        "wheelbase_m = 2.70\nname =",
        &["wheelbase_m"],
    );
    sedan(
        "a second list of mirrors",
        "[cab]\n",
        "[cab]\nmirrors = []\n",
        &["mirrors"],
    );

    // Where it tows.
    let hitch = |key: &str, value: &str| {
        let hitch = "\n[[hitch]]\nkind = \"ball\"\nbehind_first_axle_m = 3.75\nheight_m = 0.42\n\
                     max_trailer_mass_kg = 1500.0\nmax_nose_load_kg = 75.0\n";
        let line = hitch.lines().find(|line| line.starts_with(key)).unwrap();
        format!(
            "{SEDAN}{}",
            edited(hitch, line, &format!("{key} = {value}"))
        )
    };
    for key in [
        "behind_first_axle_m",
        "height_m",
        "max_trailer_mass_kg",
        "max_nose_load_kg",
    ] {
        vehicle(
            &format!("a hitch whose {key} is 0"),
            hitch(key, "0.0"),
            &["hitch 1", key, "found 0"],
        );
    }
    vehicle("a hitch of no kind", hitch("kind", "\"rope\""), &["rope"]);

    // Its variants.
    let quick = variant("quick", "Quick", 30.0, 120.0);
    vehicle(
        "a variant's key named twice",
        format!("{SEDAN}{quick}{}", variant("quick", "Again", 30.0, 90.0)),
        &["variant 2", "quick"],
    );
    vehicle(
        "a variant with no key",
        format!("{SEDAN}{}", variant("", "Quick", 30.0, 120.0)),
        &["variant 1", "key"],
    );
    vehicle(
        "a variant with no name",
        format!("{SEDAN}{}", variant("quick", "", 30.0, 120.0)),
        &["variant 1", "name"],
    );
    vehicle(
        "a variant with no drivetrain",
        format!(
            "{SEDAN}{}",
            &quick[..quick.find("[variant.drivetrain]").unwrap()]
        ),
        &["drivetrain"],
    );
    vehicle(
        "a variant whose lock is 70 degrees",
        format!("{SEDAN}{quick}{}", variant("wide", "Wide", 70.0, 85.0)),
        &["variant wide", "steering.max_angle_deg", "below 60", "70"],
    );
    vehicle(
        "a variant chosen by the file",
        edited(
            &format!("{SEDAN}{quick}"),
            "name = \"Family",
            "chosen_variant = \"quick\"\nname = \"Family",
        ),
        &["chosen_variant", "quick"],
    );

    // A trailer.
    let caravan = |what: &str, from: &str, to: &str, words: &[&str]| {
        refused(
            what,
            TrailerParams::from_toml(&edited(CARAVAN, from, to)),
            words,
        );
    };
    caravan(
        "a coupling at its axles",
        "ahead_of_axles_m = 3.90",
        "ahead_of_axles_m = 0.0",
        &["coupling.ahead_of_axles_m", "found 0"],
    );
    caravan(
        "a coupling on the ground",
        "height_m = 0.42",
        "height_m = 0.0",
        &["coupling.height_m", "found 0"],
    );
    caravan(
        "a coupling that folds back",
        "max_angle_deg = 80.0",
        "max_angle_deg = 180.0",
        &["coupling.max_angle_deg", "180"],
    );
    caravan(
        "a driven trailer",
        "driven = false",
        "driven = true",
        &["axle 1", "driven"],
    );
    caravan(
        "a steered trailer",
        "steer = 0.0",
        "steer = 0.5",
        &["axle 1", "steer", "0.5"],
    );
    caravan(
        "a trailer's front axle",
        r#"group = "rear""#,
        r#"group = "front""#,
        &["axle 1", "front"],
    );
    caravan(
        "a nose that carries everything",
        "nose_load_share = 0.0512820513",
        "nose_load_share = 1.0",
        &["body.nose_load_share", "1"],
    );
    caravan(
        "half the brakes",
        "brake_share = 1.0",
        "brake_share = 0.5",
        &["brake_share", "sum to 1", "0.5"],
    );
    caravan(
        "brakes of its own",
        "[coupling]",
        "[brakes]\nkind = \"none\"\nmax_force_n = 0.0\n\n[coupling]",
        &["brakes"],
    );
}

/// Each rule of the drawing (T-2209), through the parser, on the sedan's text: by its name and what was found.
#[test]
fn each_wrong_drawing_is_refused_by_its_name_and_value() {
    let vehicle = |what: &str, text: String, words: &[&str]| {
        refused(what, VehicleParams::from_toml(&text), words);
    };
    let sedan = |what: &str, from: &str, to: &str, words: &[&str]| {
        vehicle(what, edited(SEDAN, from, to), words);
    };

    // A table left out, or all three.
    let together = "draw, lamps and cab are given together or not at all: ";
    let only = |found: &'static str| [together, found];
    vehicle(
        "no cab",
        without(SEDAN, "[cab]"),
        &only("found draw and lamps, not cab"),
    );
    vehicle(
        "no lamps",
        without(SEDAN, "[lamps]"),
        &only("found draw and cab, not lamps"),
    );
    vehicle(
        "no part",
        without(SEDAN, "[[draw]]"),
        &only("found lamps and cab, not draw"),
    );
    let none = without(&without(&without(SEDAN, "[cab]"), "[lamps]"), "[[draw]]");
    let plain = VehicleParams::from_toml(&none).unwrap();
    assert!(plain.draw.is_empty() && plain.lamps.is_none() && plain.cab.is_none());

    // The count, each part's box and insets, the cover, the lamps and the eye.
    let body =
        "\n[[draw]]\nrole = \"body\"\nfrom_m = [-0.90, 0.422, -2.35]\nto_m = [0.90, 0.885, 2.35]\n";
    assert!(VehicleParams::from_toml(&format!("{SEDAN}{}", body.repeat(30))).is_ok());
    vehicle(
        "33 parts",
        format!("{SEDAN}{}", body.repeat(31)),
        &["draw: a unit has 32 parts at most, found 33"],
    );
    let glass_end = "to_m = [0.81, 1.45, 1.422]";
    sedan(
        "a corner that is no number",
        glass_end,
        "to_m = [0.81, nan, 1.422]",
        &["draw 2: to_m[1] must be a finite number, found NaN"],
    );
    sedan(
        "a negative inset",
        glass_end,
        &format!("{glass_end}\ninset_front_m = -0.1"),
        &["draw 2: inset_front_m must be zero or more, found -0.1"],
    );
    sedan(
        "insets longer than their part",
        glass_end,
        &format!("{glass_end}\ninset_front_m = 1.3\ninset_rear_m = 1.3"),
        &[
            "draw 2: inset_front_m and inset_rear_m must be less than the part's length together",
            "found 1.3 and 1.3",
        ],
    );
    sedan(
        "a body part that leaves the outline's front bare",
        "from_m = [-0.90, 0.422, -2.35]",
        "from_m = [-0.90, 0.422, -2.30]",
        &["draw: the parts must cover the outline on the ground: no part stands at x "],
    );
    sedan(
        "a lamp under the floor",
        "front_m = 0.746",
        "front_m = 0.10",
        &["lamps.front_m must lie between the body's floor and its roof, found 0.1"],
    );
    let eye = "eye_m = [-0.37, 1.17, 0.28]";
    sedan(
        "an eye behind the outline",
        eye,
        "eye_m = [-0.37, 1.17, 2.40]",
        &[
            "cab.eye_m must lie in the outline's box",
            "found [-0.37, 1.17, 2.4]",
        ],
    );
    sedan(
        "an eye inside the body",
        eye,
        "eye_m = [-0.37, 0.60, 0.28]",
        &["cab.eye_m must lie inside no part but a glass one, found inside draw 1, a body part"],
    );

    // What no file writes: a role of no part, and a key no table has (the cab's mirrors are in the test above).
    sedan(
        "a role of no part",
        "role = \"glass\"",
        "role = \"wing\"",
        &["wing"],
    );
    let side = "front_m = 0.746\nside_m = 0.5";
    sedan("a lamp of no face", "front_m = 0.746", side, &["side_m"]);
    let colour = format!("{glass_end}\ncolour = \"red\"");
    sedan("a part's colour", glass_end, &colour, &["colour"]);
    sedan(
        "a seat",
        "eye_m = [",
        "seat_m = 0.5\neye_m = [",
        &["seat_m"],
    );

    // A trailer draws nothing yet.
    let part =
        "\n[[draw]]\nrole = \"body\"\nfrom_m = [-1.15, 0.40, -2.60]\nto_m = [1.15, 2.60, 2.60]\n";
    let lamps = "\n[lamps]\nfront_m = 0.9\nrear_m = 0.9\n";
    for (what, table) in [("draw", part), ("lamps", lamps)] {
        let text = format!("{CARAVAN}{table}");
        refused(what, TrailerParams::from_toml(&text), &[what]);
    }

    // A part placed past every number, its file's numbers passing every other check: the rear axle 2.5e38 m behind
    // the front one and 0.9 of the weight on the front put the frame's origin 1e38 m behind the centre of mass, and
    // the trim's middle lies 2.5e38 m behind that.
    let far = edited(SEDAN, "behind_first_m = 2.70", "behind_first_m = 2.5e38");
    let far = edited(
        &far,
        "front_axle_load_share = 0.60",
        "front_axle_load_share = 0.9",
    );
    let trim =
        "\n[[draw]]\nrole = \"trim\"\nfrom_m = [-0.90, 0.20, 2e38]\nto_m = [0.90, 0.30, 3e38]\n";
    vehicle(
        "a part placed past every number",
        format!("{far}{trim}"),
        &["draw 3: its place is not a finite number"],
    );
}

/// External review of T-2209, round 1, finding F1: the parts may leave a gap of a millimetre in the outline, and no
/// more. The sedan's body cut in two along its middle line, through the parser: halves 1 mm apart are taken, halves
/// 2 mm apart are refused.
#[test]
fn finding_f1_a_gap_of_a_millimetre_is_taken_and_one_of_two_is_refused() {
    let body = "from_m = [-0.90, 0.422, -2.35]\nto_m = [0.90, 0.885, 2.35]";
    let halves = |half_gap: &str| {
        let cut = format!(
            "from_m = [-0.90, 0.422, -2.35]\nto_m = [-{half_gap}, 0.885, 2.35]\n\n[[draw]]\nrole = \"body\"\n\
             from_m = [{half_gap}, 0.422, -2.35]\nto_m = [0.90, 0.885, 2.35]"
        );
        VehicleParams::from_toml(&edited(SEDAN, body, &cut))
    };
    let taken = halves("0.0005").map(|halves| halves.draw.len());
    assert_eq!(taken, Ok(3), "halves 1 mm apart");
    let words = ["draw: the parts must cover the outline on the ground: no part stands at x "];
    refused("halves 2 mm apart", halves("0.001"), &words);
}

/// The sedan's three tables (T-2209) hold the drawing the game made of every vehicle before: each number of the old
/// formulas (`game/car_model.gd`, and the driver's camera in `game/main.gd`, before T-2209) is written out here, and
/// the drawing is held to it within a millimetre, in the model's frame.
#[test]
fn the_sedan_is_drawn_as_the_game_drew_it() {
    let drawn = sedan().drawn();
    // The old formulas, from the body's box (1.80 by 4.70 m, from 0.15 to 1.45 m up) and the wheels' radius.
    let (floor, roof, radius, half_width, half_length) = (0.15, 1.45, 0.32, 0.90, 2.35);
    let bottom = floor + 0.85 * radius;
    let belt = bottom + 0.45 * (roof - bottom);
    let lamp_y = bottom + 0.7 * (belt - bottom);
    // The centre of mass is 0.55 m up and 0.27 m ahead of the frame's origin.
    let (height, origin) = (0.55, 0.27);
    let near = |found: [f32; 3], expected: [f32; 3], what: &str| {
        let close = (0..3).all(|axis| (found[axis] - expected[axis]).abs() < 0.001);
        assert!(close, "{what}: found {found:?}, expected {expected:?}");
    };

    let [body, glass] = drawn.parts.as_slice() else {
        panic!("{:?}", drawn.parts);
    };
    assert_eq!(
        (body.role, glass.role),
        (crate::Role::Body, crate::Role::Glass)
    );
    let body_y = (bottom + belt) / 2.0 - height;
    near(body.center, [0.0, body_y, origin], "the body's centre");
    let body_half = [half_width, (belt - bottom) / 2.0, half_length];
    near(body.half_extents, body_half, "the body's size");
    let glass_y = (belt + roof) / 2.0 - height;
    let glass_z = origin + 0.08 * half_length;
    near(glass.center, [0.0, glass_y, glass_z], "the cabin's centre");
    let glass_half = [
        1.8 * half_width / 2.0,
        (roof - belt) / 2.0,
        1.05 * half_length / 2.0,
    ];
    near(glass.half_extents, glass_half, "the cabin's size");
    for part in [body, glass] {
        let insets = (part.inset_front, part.inset_rear, part.inset_sides);
        assert_eq!(insets, (0.0, 0.0, 0.0));
    }

    // The lamps, side by side as the game placed them: head, brake and reversing lamps, and the side's indicators.
    let (front_z, rear_z) = (origin - half_length - 0.01, origin + half_length + 0.01);
    let mut places = Vec::new();
    for side in [-1.0, 1.0] {
        for (share, z) in [
            (0.62, front_z),
            (0.62, rear_z),
            (0.30, rear_z),
            (0.92, front_z),
            (0.92, rear_z),
        ] {
            places.push([side * share * half_width, lamp_y - height, z]);
        }
    }
    assert_eq!(drawn.lamps.len(), places.len());
    for (lamp, place) in drawn.lamps.iter().zip(places) {
        near(lamp.center, place, "a lamp");
    }
    near(drawn.eye, [-0.37, 0.62, 0.55], "the driver's eye");

    // Its axles: 1.08 m ahead of the centre of mass and 1.62 m behind it, 0.23 m below it, one tyre to a wheel.
    let [front, rear] = drawn.axles.as_slice() else {
        panic!("{:?}", drawn.axles);
    };
    near(front.center, [0.0, -0.23, -1.08], "the front axle");
    near(rear.center, [0.0, -0.23, 1.62], "the rear axle");
    for axle in [front, rear] {
        let sizes = (axle.track, axle.radius, axle.width);
        assert_eq!(
            (sizes, axle.tyres.as_slice()),
            ((1.56, 0.32, 0.21), [0.0].as_slice())
        );
    }
}

fn drawing_config(vehicle: VehicleParams) -> crate::SimConfig {
    crate::SimConfig {
        vehicle,
        exercise: crate::Exercise::from_toml(include_str!("../../../../data/exercises/free.toml"))
            .unwrap(),
        rules: crate::Rules::from_toml(include_str!("../../../../data/rules/presets/default.toml"))
            .unwrap(),
        world: None,
    }
}

/// A restored state whose drawing breaks a rule is refused as a file is (T-2209), and the running simulation it is
/// offered to keeps its state: the form of `a_snapshot_the_simulation_cannot_run_is_refused` (`lib.rs`).
#[test]
fn a_restored_state_with_a_wrong_drawing_is_refused() {
    /// What a damage is called, a word of its refusal, and the damage.
    type Damage = (&'static str, &'static str, fn(&mut VehicleParams));
    let config = drawing_config(sedan());
    let good = crate::Sim::new(config, 1).unwrap().snapshot();
    let damaged = |damage: fn(&mut VehicleParams)| {
        let mut sim = crate::Sim::from_snapshot(&good).unwrap();
        damage(&mut sim.state.config.vehicle);
        sim.snapshot()
    };
    let cases: [Damage; 10] = [
        ("33 parts", "draw: a unit has 32 parts at most", |vehicle| {
            vehicle.draw.resize(33, vehicle.draw[0].clone());
        }),
        (
            "a corner that is no number",
            "draw 2: from_m[0]",
            |vehicle| {
                vehicle.draw[1].from_m[0] = f32::NAN;
            },
        ),
        ("a negative inset", "draw 2: inset_sides_m", |vehicle| {
            vehicle.draw[1].inset_sides_m = -0.01;
        }),
        (
            "an inset as long as its part",
            "draw 2: inset_front_m and inset_rear_m",
            |vehicle| {
                let glass = &mut vehicle.draw[1];
                glass.inset_front_m = glass.to_m[2] - glass.from_m[2];
            },
        ),
        (
            "a part shortened so the outline is bare",
            "draw: the parts must cover",
            |vehicle| {
                vehicle.draw[0].to_m[2] = 2.30;
            },
        ),
        (
            "the eye outside the outline",
            "cab.eye_m must lie in the outline's box",
            |vehicle| {
                vehicle.cab.as_mut().unwrap().eye_m[0] = 1.0;
            },
        ),
        (
            "the eye inside the body part",
            "found inside draw 1, a body part",
            |vehicle| {
                vehicle.cab.as_mut().unwrap().eye_m[1] = 0.60;
            },
        ),
        (
            "a lamp's height that is no number",
            "lamps.rear_m",
            |vehicle| {
                vehicle.lamps.as_mut().unwrap().rear_m = f32::NAN;
            },
        ),
        (
            "one table taken away",
            "found draw and cab, not lamps",
            |vehicle| {
                vehicle.lamps = None;
            },
        ),
        (
            "a part placed past every number",
            "draw 3: its place",
            |vehicle| {
                vehicle.axle[1].behind_first_m = 2.5e38;
                vehicle.body.front_axle_load_share = 0.9;
                let mut trim = vehicle.draw[0].clone();
                trim.role = crate::Role::Trim;
                (trim.from_m[2], trim.to_m[2]) = (2e38, 3e38);
                vehicle.draw.push(trim);
            },
        ),
    ];
    for (what, word, damage) in cases {
        let bytes = damaged(damage);
        match crate::Sim::from_snapshot(&bytes) {
            Err(crate::SnapshotError::Corrupt(refusal)) => {
                assert!(refusal.contains(word), "{what}: {refusal}");
            }
            Err(other) => panic!("{what}: {other:?}"),
            Ok(_) => panic!("accepted a snapshot with {what}"),
        }
        let mut running = crate::Sim::from_snapshot(&good).unwrap();
        assert!(running.restore(&bytes).is_err());
        assert_eq!(
            running.snapshot(),
            good,
            "restoring {what} changed the state"
        );
    }
}

#[test]
fn the_first_variant_is_applied_and_a_variant_replaces_its_two_tables_and_nothing_else() {
    let plain = sedan();
    let quick = VehicleParams::from_toml(&with_variants()).unwrap();
    // The first is the default: its two tables, and its key.
    assert_eq!(quick.chosen_variant.as_deref(), Some("quick"));
    assert_eq!(quick.steering, quick.variant[0].steering);
    assert_eq!(quick.drivetrain, quick.variant[0].drivetrain);
    assert_eq!(
        (quick.steering.max_angle_deg, quick.drivetrain.max_power_kw),
        (30.0, 120.0)
    );
    // Nothing else differs from the vehicle without variants.
    let otherwise = |params: &VehicleParams| VehicleParams {
        steering: plain.steering.clone(),
        drivetrain: plain.drivetrain.clone(),
        variant: Vec::new(),
        chosen_variant: None,
        ..params.clone()
    };
    assert_eq!(otherwise(&quick), plain);

    // The second, by its key, from either.
    let town = quick.with_variant("town").unwrap();
    assert_eq!(town.chosen_variant.as_deref(), Some("town"));
    assert_eq!(
        (town.steering.max_angle_deg, town.drivetrain.max_power_kw),
        (40.0, 60.0)
    );
    assert_eq!(otherwise(&town), plain);
    assert_eq!(town.variant, quick.variant);
    assert_eq!(town.with_variant("quick").unwrap(), quick);
    assert_eq!(town.with_variant("town").unwrap(), town);

    refused(
        "a variant it has not",
        quick.with_variant("sport"),
        &["sport"],
    );
    refused("a variant of none", plain.with_variant("quick"), &["quick"]);
}

/// The description inside a snapshot: only what `from_toml` and `with_variant` give is accepted, so an edited file
/// can name no variant it does not drive as.
#[test]
fn a_restored_description_must_be_its_chosen_variants() {
    let quick = VehicleParams::from_toml(&with_variants()).unwrap();
    assert_eq!(sedan().check(), Ok(()));
    assert_eq!(quick.check(), Ok(()));
    assert_eq!(quick.with_variant("town").unwrap().check(), Ok(()));

    let mut unknown = quick.clone();
    unknown.chosen_variant = Some("sport".to_string());
    refused("a key of no variant", unknown.check(), &["sport"]);
    let mut stronger = quick.clone();
    stronger.drivetrain.max_power_kw = 200.0;
    refused(
        "another engine",
        stronger.check(),
        &["chosen_variant", "quick"],
    );
    let mut sharper = quick.clone();
    sharper.steering.rate_deg_per_s = 120.0;
    refused(
        "another steering",
        sharper.check(),
        &["chosen_variant", "quick"],
    );
    let mut none = quick.clone();
    none.chosen_variant = None;
    refused("no key", none.check(), &["chosen_variant"]);
    let mut of_none = sedan();
    of_none.chosen_variant = Some("quick".to_string());
    refused(
        "a key of none",
        of_none.check(),
        &["chosen_variant", "quick"],
    );

    // A variant changed in the list and applied again is a vehicle of its own.
    let mut changed = quick.clone();
    changed.variant[0].drivetrain.max_power_kw = 130.0;
    refused(
        "a variant changed and not applied",
        changed.check(),
        &["quick"],
    );
    let changed = changed.with_variant("quick").unwrap();
    assert_eq!(changed.check(), Ok(()));
    assert_eq!(changed.drivetrain.max_power_kw, 130.0);
}

#[test]
fn a_vehicle_with_an_engine_is_read_and_its_driven_wheels_must_be_of_one_radius() {
    let manual = VehicleParams::from_toml(MANUAL).unwrap();
    assert_eq!(manual.drivetrain.scheme, Scheme::Manual);
    assert_eq!(manual.drivetrain.gearbox.as_ref().unwrap().ratios.len(), 5);
    assert_eq!(manual.check(), Ok(()));

    // Both axles driven, the rear one's wheels of `radius_m`.
    let both_driven = |text: &str, radius_m: &str| {
        let (front, rear) = text.split_at(text.match_indices("[[axle]]").nth(1).unwrap().0);
        let rear = edited(rear, "driven = false", "driven = true");
        let rear = edited(&rear, "radius_m = 0.32", &format!("radius_m = {radius_m}"));
        VehicleParams::from_toml(&format!("{front}{rear}"))
    };
    let two_radii = [
        "drivetrain: the driven axles must have wheels of one radius with the scheme manual",
        "found 0.32 and 0.3",
    ];
    assert!(both_driven(MANUAL, "0.32").is_ok());
    refused(
        "driven wheels of two radii",
        both_driven(MANUAL, "0.30"),
        &two_radii,
    );
    assert!(both_driven(SEDAN, "0.30").is_ok());

    // The smallest wheel an engine may turn; the automatic's have the limits they had.
    let radius = |text, radius_m| VehicleParams::from_toml(&edited(text, "0.32", radius_m));
    assert!(radius(MANUAL, "0.05").is_ok());
    refused(
        "driven wheels next to nothing",
        radius(MANUAL, "0.04"),
        &[
            "drivetrain: the driven axles must have wheels of a radius of 0.05 m or more with the scheme manual",
            "found 0.04",
        ],
    );
    assert!(radius(SEDAN, "0.04").is_ok());

    // A variant's drivetrain is held to the same.
    let [engine, brakes] = ["[drivetrain.engine]", "[brakes]"].map(|at| MANUAL.find(at).unwrap());
    let tables = MANUAL[engine..brakes].replace("[drivetrain.", "[variant.drivetrain.");
    let shifted = variant("shifted", "Shifted", 30.0, 60.0);
    let up_to_its_scheme = &shifted[..shifted.find("max_force_n").unwrap()];
    let scheme = edited(up_to_its_scheme, "automatic_v0", "manual");
    let shifted = format!("{SEDAN}{scheme}{tables}");
    assert!(both_driven(&shifted, "0.32").is_ok());
    refused(
        "a variant whose driven wheels have two radii",
        both_driven(&shifted, "0.30"),
        &["variant shifted: ", two_radii[0], two_radii[1]],
    );
    refused(
        "a variant whose engine stalls above its idle",
        VehicleParams::from_toml(&edited(&shifted, "stall_rpm = 400.0", "stall_rpm = 900.0")),
        &["variant shifted: drivetrain.engine.stall_rpm", "found 900"],
    );
}

#[test]
fn whether_the_engine_runs_at_the_start_is_the_configurations_to_say() {
    assert_eq!(sedan().engine_at_start, None);
    for (word, found) in [("off", "found Off"), ("running", "found Running")] {
        let line = format!("engine_at_start = \"{word}\"\nname = \"Family");
        refused(
            "the engine's word",
            VehicleParams::from_toml(&edited(SEDAN, "name = \"Family", &line)),
            &[
                "engine_at_start is the configuration's to give, not the file's",
                found,
            ],
        );
    }
    // A variant chosen afterwards keeps it, and so does the check.
    let mut quick = VehicleParams::from_toml(&with_variants()).unwrap();
    quick.engine_at_start = Some(EngineAtStart::Off);
    assert_eq!(quick.check(), Ok(()));
    let town = quick.with_variant("town").unwrap();
    assert_eq!(town.engine_at_start, Some(EngineAtStart::Off));
}

#[test]
fn the_drive_is_summed_up_in_four_words() {
    let drive = |text: &str| VehicleParams::from_toml(text).unwrap().drive();
    assert_eq!(drive(SEDAN), Drive::Front);
    // The menu check's test vehicle (`game/tests/menu.gd`, part F): the two axles' drive changed over.
    let mut rear = SEDAN.to_string();
    for (from, to) in [
        ("driven = true", "driven = swap"),
        ("driven = false", "driven = true"),
        ("driven = swap", "driven = false"),
    ] {
        assert_eq!(rear.matches(from).count(), 1, "{from}");
        rear = rear.replace(from, to);
    }
    assert_eq!(drive(&rear), Drive::Rear);
    let every = edited(SEDAN, "driven = false", "driven = true");
    assert_eq!(drive(&every), Drive::All);
    // Driven at both ends, with an undriven axle: neither all-wheel drive nor of one end.
    let mixed = with_axle(&every, &axle("rear", 3.9, false));
    assert_eq!(drive(&mixed), Drive::Mixed);
    let mixed = VehicleParams::from_toml(&mixed).unwrap();
    // The wheelbase runs to the middle of the rear group: (2.70 + 3.90) / 2.
    assert!((mixed.wheelbase_m() - 3.30).abs() < 1e-6);
}

#[test]
fn the_sedan_with_its_ball_and_the_caravan_with_its_coupling_as_measured_are_accepted() {
    // The ball stands 1.05 m behind the rear axle, 0.42 m high (`hitch_spike.rs:724`); the two limits are this
    // test's own.
    let towing = format!(
        "{SEDAN}\n[[hitch]]\nkind = \"ball\"\nbehind_first_axle_m = 3.75\nheight_m = 0.42\n\
         max_trailer_mass_kg = 1500.0\nmax_nose_load_kg = 75.0\n"
    );
    let sedan = VehicleParams::from_toml(&towing).unwrap();
    let caravan = TrailerParams::from_toml(CARAVAN).unwrap();
    let (hitch, coupling) = (&sedan.hitch[0], &caravan.coupling);
    assert_eq!(hitch.kind, coupling.kind);
    assert_eq!(hitch.height_m, coupling.height_m);
    assert!(caravan.body.mass_kg <= hitch.max_trailer_mass_kg);
    let nose_kg = caravan.body.mass_kg * caravan.body.nose_load_share;
    assert!(nose_kg <= hitch.max_nose_load_kg, "{nose_kg} kg");
    assert_eq!(caravan.class, TrailerClass::Trailer);
    assert_eq!(caravan.axle.len(), 1);
    assert_eq!(caravan.check(), Ok(()));
}

const MIRROR: &str = r#"
[[cab.mirror]]
look = "left_mirror"
centre_m = [-1.0, 1.0, -0.5]
normal = [0.0, 0.0, 1.0]
width_m = 0.2
height_m = 0.1
"#;

fn one_mirror() -> String {
    without(SEDAN, "[[cab.mirror]]") + MIRROR
}

#[test]
fn a_cab_refuses_the_first_bad_field_by_name() {
    let text = one_mirror();
    VehicleParams::from_toml(&text).expect("one complete mirror");
    let bad = |from: &str, to: &str, words: &[&str]| {
        let mirror = edited(MIRROR, from, to);
        let file = without(SEDAN, "[[cab.mirror]]") + &mirror;
        refused(to, VehicleParams::from_toml(&file), words);
    };
    for key in ["look", "centre_m", "normal", "width_m", "height_m"] {
        let line = MIRROR.lines().find(|line| line.starts_with(key)).unwrap();
        bad(line, "", &["missing field", key]);
    }
    bad("width_m =", "angle = 6\nwidth_m =", &["angle"]);
    bad("left_mirror", "roof", &["look", "roof"]);
    bad("1.0, -0.5", "1.0", &["centre_m"]);
    bad("0.0, 1.0]", "0.0, 1.0, 0.0]", &["normal"]);
    for look in ["ahead", "left_shoulder", "right_shoulder"] {
        bad("left_mirror", look, &["cab.mirror 1", "look", look]);
    }
    bad(
        "1.0, -0.5",
        "nan, inf",
        &["cab.mirror 1", "centre_m[1]", "NaN"],
    );
    bad("0.0, 0.0, 1.0", "0.0, 1.0, 0.0", &["normal", "1.0"]);
    bad("0.2", "1.81", &["width_m", "1.81"]);
    bad("height_m = 0.1", "height_m = -inf", &["height_m", "-inf"]);
    let duplicate = text.clone() + &MIRROR.replace("0.2", "-1.0");
    refused(
        "duplicate before negative width",
        VehicleParams::from_toml(&duplicate),
        &["cab.mirror 2", "look", "left_mirror"],
    );
    refused(
        "four mirrors",
        VehicleParams::from_toml(&(text + &MIRROR.repeat(3))),
        &["cab.mirror", "4"],
    );
}

/// Check the same refusal on disk, at setup, and in an otherwise valid snapshot with a fresh checksum.
#[track_caller]
fn bad_cab(text: &str, words: &[&str]) {
    refused("cab", VehicleParams::from_toml(text), words);
    let config = drawing_config(sedan());
    let mut running = crate::Sim::new(config.clone(), 2259).unwrap();
    running.step(crate::Input::default());
    let before = running.snapshot();
    let mut edited = crate::Sim::new(config, 1).unwrap();
    edited.state.config.vehicle = toml::from_str(text).unwrap();
    refused(
        "setup",
        crate::Sim::new_on(edited.config().clone(), 1, None),
        words,
    );
    let bytes = edited.snapshot();
    refused(
        "snapshot",
        crate::Sim::from_snapshot(&bytes).map_err(|e| e.to_string()),
        words,
    );
    assert!(running.restore(&bytes).is_err());
    assert_eq!(running.snapshot(), before);
}

#[test]
fn the_placed_eye_must_clear_the_actual_opaque_parts() {
    // At the rear face the original z clears the part. Rounding the placed box puts the eye inside.
    let trim = r#"
[[draw]]
role = "trim"
from_m = [-0.5, 1.0, -1.93]
to_m = [-0.3, 1.3, 0.27999997]
"#;
    let text = format!("{SEDAN}{trim}");
    bad_cab(&text, &["placed", "cab.eye_m", "draw 3", "0.55"]);
    VehicleParams::from_toml(&text.replace("trim", "glass")).unwrap();
    VehicleParams::from_toml(&(text + "inset_rear_m = 0.01\n")).unwrap();
    // A one-eighth metre box ends exactly at the eye in x, in both frames.
    let face = trim.replace("-0.5,", "-0.495,").replace("-0.3,", "-0.37,");
    VehicleParams::from_toml(&format!("{SEDAN}{face}")).unwrap();
}

#[test]
fn the_placed_eye_must_fit_the_actual_outline() {
    let text = edited(
        SEDAN,
        "ground_clearance_m = 0.15",
        "ground_clearance_m = 0.18",
    );
    let roof = edited(&text, "1.17, 0.28", "1.45, 0.28");
    bad_cab(&roof, &["placed", "cab.eye_m", "outline", "0.9"]);
    let inside = format!("{:?}, 0.28", 1.45_f32.next_down());
    VehicleParams::from_toml(&edited(&text, "1.17, 0.28", &inside)).unwrap();
}

#[test]
fn the_placed_eye_must_still_be_on_the_reflecting_side() {
    let file = edited(&one_mirror(), "1.0, -0.5]", "1.0, 0.27999997]");
    bad_cab(
        &file,
        &["placed cab.mirror 1", "normal", "centre_m", "cab.eye_m"],
    );
    let good = edited(&file, "0.27999997", "0.2799999");
    VehicleParams::from_toml(&good).unwrap();
    let behind = edited(&file, "0.27999997", "0.28000003");
    bad_cab(&behind, &["cab.mirror 1", "normal", "0.28000003"]);
}

#[test]
fn the_cab_boundary_walk_names_the_first_bad_value() {
    use crate::Look::*;
    const SEED: u64 = 2259;
    let mut rng = crate::Rng::new(SEED);
    let mut v = VehicleParams::from_toml(&one_mirror()).unwrap();
    let good = v.cab.as_ref().unwrap().mirror[0];
    let mut walk = |case: &str, m: Mirror, problem: Option<&str>| {
        v.cab.as_mut().unwrap().mirror[0] = m;
        let result = v.check();
        let correct = match (&result, problem) {
            (Ok(()), None) => true,
            (Err(e), Some(field)) => e.contains("cab.mirror 1") && e.contains(field),
            _ => false,
        };
        assert!(
            correct,
            "seed {SEED}, {case} {m:?}: expected {problem:?}, got {result:?}"
        );
    };
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        for axis in 0..3 {
            let mut m = good;
            m.centre_m[axis] = value;
            m.normal[axis] = value;
            walk("two bad fields", m, Some(&format!("centre_m[{axis}]")));
            m.centre_m = good.centre_m;
            walk("bad direction", m, Some(&format!("normal[{axis}]")));
        }
    }
    for value in [
        0.0,
        -0.0,
        -1.0,
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::from_bits(1),
    ] {
        walk(
            "width",
            Mirror {
                width_m: value,
                ..good
            },
            Some("width_m"),
        );
        walk(
            "height",
            Mirror {
                height_m: value,
                ..good
            },
            Some("height_m"),
        );
    }
    let width = sedan().body.width_m;
    walk(
        "full width",
        Mirror {
            width_m: width,
            ..good
        },
        None,
    );
    walk(
        "too wide",
        Mirror {
            width_m: width.next_up(),
            height_m: -1.0,
            ..good
        },
        Some("width_m"),
    );
    for normal in [[0.0; 3], [-0.0, -1.0, 0.0], [0.0, 0.0, -1.0]] {
        walk("direction", Mirror { normal, ..good }, Some("normal"));
    }
    for z in [
        f32::from_bits(1),
        f32::MIN_POSITIVE,
        0.5,
        1.0,
        2.0,
        f32::MAX,
    ] {
        walk(
            "rescaled",
            Mirror {
                normal: [0.0, 0.0, z],
                ..good
            },
            None,
        );
        walk(
            "near vertical",
            Mirror {
                normal: [0.0, f32::MAX, z],
                ..good
            },
            None,
        );
    }
    for case in 0..96 {
        let mut m = good;
        let axis = rng.below(3) as usize;
        m.normal[axis] = (rng.below(101) as f32 - 50.0) / 1000.0 + good.normal[axis];
        m.centre_m[axis] += rng.below(50) as f32 / 100.0;
        m.width_m = width * (1 + rng.below(100)) as f32 / 100.0;
        m.height_m = (1 + rng.below(100)) as f32 / 100.0;
        walk(&format!("case {case}"), m, None);
        m.centre_m[0] = f32::MAX;
        m.normal = good.normal;
        walk("rounded corners coincide", m, Some("centre_m"));
    }
    walk(
        "overflowing corners",
        Mirror {
            centre_m: [0.0, f32::MAX, 0.0],
            height_m: f32::MAX,
            ..good
        },
        Some("height_m"),
    );

    // All 16 ordered subsets, including a cab without any mirror.
    let looks = [LeftMirror, CentreMirror, RightMirror];
    let mut count = 0;
    for n in 0..=3 {
        for mut code in 0..3_usize.pow(n) {
            let order: Vec<_> = (0..n)
                .map(|_| {
                    let i = code % 3;
                    code /= 3;
                    looks[i]
                })
                .collect();
            let repeated = order
                .iter()
                .enumerate()
                .any(|(i, look)| order[..i].contains(look));
            v.cab.as_mut().unwrap().mirror =
                order.iter().map(|&look| Mirror { look, ..good }).collect();
            let text = toml::to_string(&v).unwrap();
            let result = VehicleParams::from_toml(&text);
            if repeated {
                refused("seed 2259: repeated look", result, &["look"]);
                continue;
            }
            count += 1;
            let file = result.unwrap_or_else(|e| panic!("seed {SEED}, {order:?}: {e}"));
            assert_eq!(file.cab, v.cab, "seed {SEED}: {order:?}");
            for look in looks {
                assert_eq!(
                    file.has_check(look),
                    order.contains(&look),
                    "seed {SEED}: {order:?}"
                );
            }
            assert!(file.has_check(LeftShoulder) && file.has_check(RightShoulder));
            assert!(!file.has_check(Ahead));
        }
    }
    assert_eq!(count, 16);
}

#[test]
fn variants_keep_the_same_cab() {
    for (text, count) in [
        (with_variants(), 3),
        (
            include_str!("../../tests/vehicles/three-axle.toml").to_string(),
            2,
        ),
    ] {
        let first = VehicleParams::from_toml(&text).unwrap();
        let mirrors = |v: &VehicleParams| v.placed_mirrors().collect::<Vec<_>>();
        assert_eq!(mirrors(&first).len(), count);
        assert_eq!(first.variant.len(), 2);
        for variant in &first.variant {
            let selected = first.with_variant(&variant.key).unwrap();
            assert_eq!(selected.cab, first.cab);
            assert_eq!(mirrors(&selected), mirrors(&first));
            assert_eq!(selected.drawn().eye, first.drawn().eye);
        }
    }
}

#[test]
fn an_oversized_cab_is_refused_in_memory_and_in_a_checksummed_snapshot() {
    let mut config = drawing_config(sedan());
    let mut sim = crate::Sim::new(config.clone(), 2259).unwrap();
    let current = sim.snapshot();
    let cab = config.vehicle.cab.as_mut().unwrap();
    let encoded = postcard::to_stdvec(&cab).unwrap();
    let eye_bytes = postcard::to_stdvec(&cab.eye_m).unwrap().len();
    cab.mirror.resize(4, cab.mirror[0]);
    let four = postcard::to_stdvec(&cab).unwrap();
    let reason = crate::Sim::new(config, 0)
        .err()
        .expect("accepted four mirrors");
    assert!(
        reason.contains("cab.mirror") && reason.contains('4'),
        "{reason}"
    );

    type Envelope = ([u8; 4], u16, String, (String, Option<u64>), u64, Vec<u8>);
    let (magic, version, build, setup, _, body) =
        postcard::from_bytes::<Envelope>(&current).unwrap();
    let mut hits = body
        .windows(encoded.len())
        .enumerate()
        .filter(|(_, b)| *b == encoded);
    let at = hits.next().unwrap().0;
    assert!(hits.next().is_none());
    let mut huge = encoded[..eye_bytes].to_vec();
    huge.extend(postcard::to_stdvec(&usize::MAX).unwrap());
    for bytes in [four, huge] {
        let mut edited = body.clone();
        edited.splice(at..at + encoded.len(), bytes);
        let damaged = postcard::to_stdvec(&(
            magic,
            version,
            &build,
            &setup,
            crate::fnv1a64(&edited),
            edited,
        ))
        .unwrap();
        assert!(matches!(
            sim.restore(&damaged),
            Err(crate::SnapshotError::Corrupt(_))
        ));
        assert_eq!(sim.snapshot(), current);
    }
}

#[test]
fn the_starter_is_checked_even_on_an_unused_base_and_unchosen_variant() {
    let text = include_str!("../../tests/vehicles/three-axle.toml");
    let missing = "drivetrain.starter must be given, found none";
    let normal = "lock = \"park_or_neutral\"\ntime_s = 1.0";
    let base = format!("[drivetrain.starter]\n{normal}");
    assert_eq!(
        VehicleParams::from_toml(&text.replace(&base, "")).unwrap_err(),
        missing
    );
    let at = text.rfind("[variant.drivetrain.starter]").unwrap();
    let standard = text.find("[variant.drivetrain.starter]").unwrap();
    let mut distinct = text.to_string();
    for (offset, duration) in [(at, "3.0"), (standard, "2.0")] {
        let pos = offset + text[offset..].find("1.0").unwrap();
        distinct.replace_range(pos..pos + 3, duration);
    }
    let chosen = VehicleParams::from_toml(&distinct).unwrap();
    assert_eq!(chosen.drivetrain.starter.unwrap().time_s, 2.0);
    let chosen = VehicleParams::from_toml(&distinct)
        .unwrap()
        .with_variant("slow")
        .unwrap();
    assert_eq!(chosen.drivetrain.starter.unwrap().time_s, 3.0);
    let (others, slow) = text.split_at(at);
    assert_eq!(
        VehicleParams::from_toml(others).unwrap_err(),
        format!("variant slow: {missing}")
    );
    assert_eq!(
        VehicleParams::from_toml(&format!(
            "{others}{}",
            edited(slow, "park_or_neutral", "clutch")
        ))
        .unwrap_err(),
        "variant slow: drivetrain.starter.lock must be park_or_neutral with the scheme automatic_v0, found clutch"
    );
}
