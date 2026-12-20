//! The `[drivetrain]` table (`params.rs`): the sedan's and a manual's read, each wrong value refused by its name and what
//! was found, each limit held from both sides, and a torque table read between its points.

use super::params::*;

/// The sedan's table, as its file has it.
pub(super) const AUTOMATIC: &str = r#"
[drivetrain]
scheme = "automatic_v0"
max_force_n = 5000.0
max_power_kw = 85.0
reverse_max_speed_kmh = 20.0

[drivetrain.starter]
lock = "park_or_neutral"
time_s = 0.8
"#;

/// A manual's table: the test vehicle's.
const MANUAL: &str = r#"
[drivetrain]
scheme = "manual"

[drivetrain.engine]
idle_rpm = 800.0
stall_rpm = 400.0
max_rpm = 6000.0
inertia_kgm2 = 0.20
governor_nm_per_rad_s = 5.0
governor_max_nm = 60.0
full_torque_nm = [[800.0, 120.0], [2000.0, 170.0], [4000.0, 180.0], [6000.0, 140.0]]
holding_torque_nm = [[0.0, 15.0], [800.0, 20.0], [3000.0, 40.0], [6000.0, 70.0]]

[drivetrain.clutch]
max_torque_nm = 300.0
bite_range = [0.35, 0.65]

[drivetrain.gearbox]
ratios = [3.6, 2.1, 1.4, 1.0, 0.78]
reverse_ratio = 3.4
final_drive = 4.4
efficiency = 0.92
window_rpm = 150.0

[drivetrain.starter]
lock = "clutch"
time_s = 1.0
speed_rpm = 250.0
wait_s = 3.0
wait_factor = 3.0
"#;

/// The largest speed and the largest torque of a file.
const LIMIT: f32 = 100_000.0;

#[derive(serde::Deserialize)]
struct File {
    drivetrain: DrivetrainParams,
}

/// A file's table, read and checked.
pub(super) fn read(text: &str) -> Result<DrivetrainParams, String> {
    let file: File = toml::from_str(text).map_err(|e| e.to_string())?;
    file.drivetrain.check()?;
    Ok(file.drivetrain)
}

pub(super) fn manual() -> DrivetrainParams {
    read(MANUAL).unwrap()
}

pub(super) fn engine(table: &mut DrivetrainParams) -> &mut Engine {
    table.engine.as_mut().unwrap()
}

pub(super) fn clutch(table: &mut DrivetrainParams) -> &mut Clutch {
    table.clutch.as_mut().unwrap()
}

pub(super) fn gearbox(table: &mut DrivetrainParams) -> &mut Gearbox {
    table.gearbox.as_mut().unwrap()
}

/// `result`'s refusal, which must hold every one of `words`.
fn refused<T>(what: &str, result: Result<T, String>, words: &[&str]) {
    let Err(refusal) = result else {
        panic!("accepted a table with {what}");
    };
    for word in words {
        assert!(
            refusal.contains(word),
            "the refusal of {what} does not say {word:?}: {refusal}"
        );
    }
}

/// The manual's table without one of its nested tables.
fn without(name: &str) -> String {
    let heading = format!("[drivetrain.{name}]");
    let start = MANUAL.find(&heading).unwrap();
    let after = start + heading.len();
    let end = MANUAL[after..]
        .find("[drivetrain.")
        .map_or(MANUAL.len(), |next| after + next);
    format!("{}{}", &MANUAL[..start], &MANUAL[end..])
}

#[test]
fn the_sedans_table_and_a_manuals_are_read() {
    let sedan = read(AUTOMATIC).unwrap();
    assert_eq!(sedan.scheme, Scheme::AutomaticV0);
    assert_eq!(
        (
            sedan.max_force_n,
            sedan.max_power_kw,
            sedan.reverse_max_speed_kmh
        ),
        (5000.0, 85.0, 20.0)
    );
    assert!(!sedan.has_engine());

    let mut manual = manual();
    assert_eq!(manual.scheme, Scheme::Manual);
    assert!(manual.has_engine());
    let engine = engine(&mut manual);
    assert_eq!(
        (engine.idle_rpm, engine.stall_rpm, engine.max_rpm),
        (800.0, 400.0, 6000.0)
    );
    assert_eq!(engine.inertia_kgm2, 0.2);
    assert_eq!(
        (engine.governor_nm_per_rad_s, engine.governor_max_nm),
        (5.0, 60.0)
    );
    assert_eq!(engine.full_torque_nm[2], [4000.0, 180.0]);
    assert_eq!(engine.holding_torque_nm[0], [0.0, 15.0]);
    let clutch = clutch(&mut manual);
    assert_eq!(
        (clutch.max_torque_nm, clutch.bite_range),
        (300.0, [0.35, 0.65])
    );
    let gearbox = gearbox(&mut manual);
    assert_eq!(gearbox.ratios, [3.6, 2.1, 1.4, 1.0, 0.78]);
    assert_eq!((gearbox.reverse_ratio, gearbox.final_drive), (3.4, 4.4));
    assert_eq!((gearbox.efficiency, gearbox.window_rpm), (0.92, 150.0));
}

#[test]
fn a_scheme_takes_its_own_keys_and_no_others() {
    for name in ["engine", "clutch", "gearbox"] {
        let start = MANUAL.find("[drivetrain.engine]").unwrap();
        let tables = &MANUAL[start..];
        let others = |text: &str| -> String {
            // Of the three tables, only `name`'s.
            text.split("\n\n")
                .filter(|part| part.trim().starts_with(&format!("[drivetrain.{name}]")))
                .collect()
        };
        refused(
            &format!("an automatic's {name}"),
            read(&format!("{AUTOMATIC}\n{}", others(tables))),
            &[&format!(
                "drivetrain.{name} is the scheme manual's, found with the scheme automatic_v0"
            )],
        );
        refused(
            &format!("a manual's missing {name}"),
            read(&without(name)),
            &[&format!(
                "drivetrain.{name} must be given with the scheme manual, found none"
            )],
        );
    }
    for name in ["max_force_n", "max_power_kw", "reverse_max_speed_kmh"] {
        let scheme = r#"scheme = "manual""#;
        refused(
            &format!("a manual's {name}"),
            read(&MANUAL.replace(scheme, &format!("{scheme}\n{name} = 5000.0"))),
            &[&format!(
                "drivetrain.{name} is the scheme automatic_v0's, found 5000 with the scheme manual"
            )],
        );
        // A number left out reads as 0.
        let line = AUTOMATIC.lines().find(|line| line.starts_with(name));
        refused(
            &format!("an automatic without {name}"),
            read(&AUTOMATIC.replace(line.unwrap(), "")),
            &[&format!("drivetrain.{name} must be"), "found 0"],
        );
    }
    refused(
        "a scheme there is not",
        read(&MANUAL.replace("\"manual\"", "\"steam\"")),
        &["steam"],
    );
    for (what, from, to) in [
        (
            "an engine's key there is not",
            "max_rpm",
            "turbo = 1.0\nmax_rpm",
        ),
        ("a clutch's", "bite_range", "bite = 1.0\nbite_range"),
        ("a gearbox's", "final_drive", "diff = 1.0\nfinal_drive"),
        (
            "an extra table",
            "[drivetrain.clutch]",
            "[drivetrain.turbo]\n[drivetrain.clutch]",
        ),
    ] {
        let key = to.split([' ', ']']).next().unwrap();
        let key = key.trim_start_matches("[drivetrain.");
        refused(what, read(&MANUAL.replacen(from, to, 1)), &[key]);
    }
}

type Field = fn(&mut DrivetrainParams) -> &mut f32;

#[test]
fn each_number_is_held_to_its_limits_from_both_sides() {
    let least = f32::from_bits(1);
    let too_much = LIMIT.next_up();
    // Its name, the values at its limits, and the next ones past them.
    let numbers: [(&str, Field, Vec<f32>, Vec<f32>); 15] = [
        (
            "drivetrain.engine.idle_rpm",
            |t| &mut engine(t).idle_rpm,
            vec![],
            vec![0.0, -800.0, too_much],
        ),
        (
            "drivetrain.engine.stall_rpm",
            |t| &mut engine(t).stall_rpm,
            vec![],
            vec![0.0, -400.0, too_much],
        ),
        (
            "drivetrain.engine.max_rpm",
            |t| &mut engine(t).max_rpm,
            vec![LIMIT],
            vec![0.0, -1.0, 250_000.0, too_much],
        ),
        (
            "drivetrain.engine.inertia_kgm2",
            |t| &mut engine(t).inertia_kgm2,
            vec![0.001, 1000.0],
            // The reviewer's 1e-40: a number so small that a torque over it is infinite.
            vec![
                0.0,
                -0.2,
                1e-40,
                0.001_f32.next_down(),
                1000.0_f32.next_up(),
            ],
        ),
        (
            "drivetrain.engine.governor_nm_per_rad_s",
            |t| &mut engine(t).governor_nm_per_rad_s,
            vec![0.0, LIMIT],
            vec![-least, too_much],
        ),
        (
            "drivetrain.engine.governor_max_nm",
            |t| &mut engine(t).governor_max_nm,
            vec![0.0, LIMIT],
            vec![-1.0, -least, too_much],
        ),
        (
            "drivetrain.clutch.max_torque_nm",
            |t| &mut clutch(t).max_torque_nm,
            vec![least, LIMIT],
            vec![0.0, -300.0, too_much],
        ),
        (
            "drivetrain.gearbox.ratios: gear 1",
            |t| &mut gearbox(t).ratios[0],
            vec![0.01, 100.0],
            vec![0.0, -3.6, 0.01_f32.next_down(), 100.0_f32.next_up()],
        ),
        (
            "drivetrain.gearbox.ratios: gear 5",
            |t| &mut gearbox(t).ratios[4],
            vec![0.01, 100.0],
            vec![0.0, -0.78, 0.01_f32.next_down(), 100.0_f32.next_up()],
        ),
        (
            "drivetrain.gearbox.reverse_ratio",
            |t| &mut gearbox(t).reverse_ratio,
            vec![0.01, 100.0],
            vec![0.0, -3.4, 0.01_f32.next_down(), 100.0_f32.next_up()],
        ),
        (
            "drivetrain.gearbox.final_drive",
            |t| &mut gearbox(t).final_drive,
            vec![0.01, 100.0],
            vec![0.0, -4.4, 0.01_f32.next_down(), 100.0_f32.next_up()],
        ),
        (
            "drivetrain.gearbox.efficiency",
            |t| &mut gearbox(t).efficiency,
            vec![least, 1.0],
            vec![0.0, -0.92, 1.0_f32.next_up()],
        ),
        (
            "drivetrain.gearbox.window_rpm",
            |t| &mut gearbox(t).window_rpm,
            vec![0.0, LIMIT],
            vec![-least, too_much],
        ),
        (
            "drivetrain.engine.full_torque_nm point 2: its speed",
            |t| &mut engine(t).full_torque_nm[1][0],
            vec![],
            vec![-1.0, too_much],
        ),
        (
            "drivetrain.engine.holding_torque_nm point 4: its torque",
            |t| &mut engine(t).holding_torque_nm[3][1],
            vec![0.0, LIMIT],
            vec![-least, too_much],
        ),
    ];
    for (name, field, accepted, past) in numbers {
        for value in accepted {
            let mut table = manual();
            *field(&mut table) = value;
            assert_eq!(table.check(), Ok(()), "{name} of {value:e}");
        }
        for value in past
            .into_iter()
            .chain([f32::NAN, f32::INFINITY, f32::NEG_INFINITY])
        {
            let mut table = manual();
            *field(&mut table) = value;
            refused(
                &format!("{name} of {value:e}"),
                table.check(),
                &[name, "must be", &format!("found {value}")],
            );
        }
    }

    // The automatic's three, as before: above zero, and no largest value but a finite one.
    let automatic: [(&str, Field); 3] = [
        ("max_force_n", |t| &mut t.max_force_n),
        ("max_power_kw", |t| &mut t.max_power_kw),
        ("reverse_max_speed_kmh", |t| &mut t.reverse_max_speed_kmh),
    ];
    for (name, field) in automatic {
        for value in [least, f32::MAX] {
            let mut table = read(AUTOMATIC).unwrap();
            *field(&mut table) = value;
            assert_eq!(table.check(), Ok(()), "{name} of {value:e}");
        }
        for value in [0.0, -1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let mut table = read(AUTOMATIC).unwrap();
            *field(&mut table) = value;
            refused(
                &format!("{name} of {value:e}"),
                table.check(),
                &[&format!(
                    "drivetrain.{name} must be a positive number, found {value}"
                )],
            );
        }
    }
}

#[test]
fn an_engines_three_speeds_rise_from_stall_to_idle_to_the_largest() {
    let speeds = |stall: f32, idle: f32, max: f32| {
        let mut table = manual();
        let engine = engine(&mut table);
        (engine.stall_rpm, engine.idle_rpm, engine.max_rpm) = (stall, idle, max);
        table.check()
    };
    assert_eq!(speeds(400.0, 800.0, 6000.0), Ok(()));
    assert_eq!(speeds(800.0_f32.next_down(), 800.0, 6000.0), Ok(()));
    for stall in [900.0, 800.0] {
        refused(
            "an engine that stalls at its idle or above it",
            speeds(stall, 800.0, 6000.0),
            &[&format!(
                "drivetrain.engine.stall_rpm must be below idle_rpm, found {stall} against 800"
            )],
        );
    }
    for max in [700.0, 800.0] {
        refused(
            "an engine that idles at its largest speed or above it",
            speeds(400.0, 800.0, max),
            &[&format!(
                "drivetrain.engine.idle_rpm must be below max_rpm, found 800 against {max}"
            )],
        );
    }
}

type Points = fn(&mut DrivetrainParams) -> &mut Vec<[f32; 2]>;

#[test]
fn a_torque_table_has_up_to_32_points_whose_speeds_rise() {
    let tables: [(&str, Points); 2] = [
        ("full_torque_nm", |t| &mut engine(t).full_torque_nm),
        ("holding_torque_nm", |t| &mut engine(t).holding_torque_nm),
    ];
    for (name, points) in tables {
        let with = |new: Vec<[f32; 2]>| {
            let mut table = manual();
            *points(&mut table) = new;
            table.check()
        };
        let row = |count: u8| (0..count).map(|i| [f32::from(i), 1.0]).collect();
        for accepted in [
            row(1),
            row(32),
            vec![[0.0, 0.0], [LIMIT, LIMIT]],
            vec![[1000.0, 1.0], [1000.0_f32.next_up(), 2.0]],
        ] {
            assert_eq!(with(accepted.clone()), Ok(()), "{name} {accepted:?}");
        }
        for count in [0, 33] {
            refused(
                &format!("{count} points"),
                with(row(count)),
                &[&format!(
                    "drivetrain.engine.{name} must have 1 to 32 points, found {count}"
                )],
            );
        }
        for third in [2000.0, 1999.0] {
            refused(
                "a speed that does not rise",
                with(vec![[0.0, 1.0], [2000.0, 1.0], [third, 1.0]]),
                &[&format!(
                    "drivetrain.engine.{name} point 3: its speed must be above the point before, found {third} \
                     after 2000"
                )],
            );
        }
    }
}

#[test]
fn a_clutch_bites_over_two_rising_travels_and_a_gearbox_has_up_to_8_gears() {
    let bite = |range: [f32; 2]| {
        let mut table = manual();
        clutch(&mut table).bite_range = range;
        table.check()
    };
    for range in [[0.0, 1.0], [0.5, 0.5_f32.next_up()]] {
        assert_eq!(bite(range), Ok(()), "{range:?}");
    }
    for range in [
        [0.7, 0.3],
        [0.5, 0.5],
        [-0.1, 0.5],
        [0.5, 1.0_f32.next_up()],
        [f32::NAN, 0.5],
        [0.5, f32::NAN],
        [f32::NEG_INFINITY, f32::INFINITY],
    ] {
        refused(
            &format!("a bite range of {range:?}"),
            bite(range),
            &[&format!(
                "drivetrain.clutch.bite_range must be two rising pedal travels from 0 to 1, found {range:?}"
            )],
        );
    }
    let gears = |count: usize| {
        let mut table = manual();
        gearbox(&mut table).ratios = vec![1.0; count];
        table.check()
    };
    for count in [1, 8] {
        assert_eq!(gears(count), Ok(()), "{count} gears");
    }
    for count in [0, 9] {
        refused(
            &format!("{count} gears"),
            gears(count),
            &[&format!(
                "drivetrain.gearbox.ratios must have 1 to 8 gears, found {count}"
            )],
        );
    }
}

#[test]
fn a_torque_table_is_read_by_straight_lines_and_held_at_its_ends() {
    let table = [[800.0, 120.0], [2000.0, 170.0], [4000.0, 150.0]];
    for (what, rpm, torque) in [
        ("at its first point", 800.0, 120.0),
        ("at its second", 2000.0, 170.0),
        ("at its last", 4000.0, 150.0),
        ("half way up", 1400.0, 145.0),
        ("a quarter of the way down", 2500.0, 165.0),
        ("below the first", 0.0, 120.0),
        ("far below it", -1e6, 120.0),
        ("above the last", 4000.5, 150.0),
        ("far above it", 1e30, 150.0),
    ] {
        assert_eq!(torque_at(&table, rpm), torque, "{what}");
    }
    // One point gives its torque at every speed.
    for rpm in [-1.0, 0.0, 999.0, 1000.0, 1001.0] {
        assert_eq!(torque_at(&[[1000.0, 50.0]], rpm), 50.0);
    }
    // Two points a hair apart: a step.
    let step = [[1000.0, 10.0], [1000.0_f32.next_up(), 20.0]];
    assert_eq!(torque_at(&step, 1000.0_f32.next_down()), 10.0);
    assert_eq!(torque_at(&step, 1000.0), 10.0);
    assert_eq!(torque_at(&step, 1000.0_f32.next_up()), 20.0);
    // Between two points a torque never leaves theirs.
    let steep = [[0.0, LIMIT], [1.0, 0.0], [LIMIT, LIMIT]];
    for i in 0..=1000_u16 {
        for rpm in [
            f32::from(i) / 1000.0,
            1.0 + f32::from(i) * (LIMIT - 1.0) / 1000.0,
        ] {
            let torque = torque_at(&steep, rpm);
            assert!((0.0..=LIMIT).contains(&torque), "{torque} at {rpm}");
        }
    }
}

#[test]
fn a_starter_belongs_to_every_drivetrain() {
    let absent = "drivetrain.starter must be given, found none";
    for table in [AUTOMATIC, MANUAL] {
        let no_starter = table.split("[drivetrain.starter]").next().unwrap();
        assert_eq!(read(no_starter).unwrap_err(), absent);
    }
    let automatic = AUTOMATIC.split("[drivetrain.starter]").next().unwrap();
    let automatic =
        format!("{automatic}[drivetrain.starter]\nlock = \"park_or_neutral\"\ntime_s = 0.8\n");
    assert!(read(&automatic).is_ok());
    let manual = MANUAL.split("[drivetrain.starter]").next().unwrap();
    let manual = format!(
        "{manual}[drivetrain.starter]\nlock = \"clutch\"\ntime_s = 1.0\nspeed_rpm = 250.0\n"
    );
    assert!(read(&manual).is_ok());
    assert!(read(&manual.replace("\"clutch\"", "\"neutral\"")).is_ok());
    for lock in ["clutch", "neutral"] {
        assert_eq!(
            read(&automatic.replace("park_or_neutral", lock)).unwrap_err(),
            format!(
                "drivetrain.starter.lock must be park_or_neutral with the scheme automatic_v0, found {lock}"
            )
        );
    }
    assert_eq!(
        read(&manual.replace("\"clutch\"", "\"park_or_neutral\"")).unwrap_err(),
        "drivetrain.starter.lock must be clutch or neutral with the scheme manual, found park_or_neutral"
    );
    for (text, reason) in [
        (
            format!("{automatic}speed_rpm = 100.0"),
            "drivetrain.starter.speed_rpm",
        ),
        (
            manual.replace("speed_rpm = 250.0", ""),
            "drivetrain.starter.speed_rpm",
        ),
        (
            manual.replace("250.0", "400.0"),
            "must be below stall_rpm, found 400 against 400",
        ),
        (
            manual.replace("250.0", "401.0"),
            "must be below stall_rpm, found 401 against 400",
        ),
        (
            format!("{manual}wait_s = 2.0"),
            "drivetrain.starter.wait_factor",
        ),
        (
            format!("{manual}wait_factor = 2.0"),
            "drivetrain.starter.wait_s",
        ),
        (format!("{manual}heat = 2.0"), "unknown field `heat`"),
        (
            manual.replace("\"clutch\"", "\"automatic\""),
            "unknown variant `automatic`",
        ),
        (manual.replace("time_s = 1.0", ""), "missing field `time_s`"),
        (
            manual.replace("lock = \"clutch\"", ""),
            "missing field `lock`",
        ),
    ] {
        refused("a bad starter", read(&text), &[reason]);
    }
}

#[test]
fn starter_times_are_rounded_once() {
    let least = f32::from_bits(1);
    let mut table = manual();
    for (time_s, wait_s, factor, n, l, w) in [
        (least, None, None, 1, 1, 0),
        (0.125, None, None, 8, 8, 0),
        (0.1, Some(least), Some(1.25), 6, 8, 1),
        (0.01, Some(0.125), Some(3.0), 1, 2, 8),
        (60.0, Some(60.0), Some(10.0), 3600, 36000, 3600),
    ] {
        let starter = table.starter.as_mut().unwrap();
        (starter.time_s, starter.wait_s, starter.wait_factor) = (time_s, wait_s, factor);
        assert_eq!(
            (
                starter.duration(false),
                starter.duration(true),
                starter.wait()
            ),
            (n, l, w)
        );
        assert_eq!(table.check(), Ok(()));
    }
    for (time_s, factor, ticks) in [(0.125, 1.04, 8), (0.01, 2.0, 1)] {
        let starter = table.starter.as_mut().unwrap();
        starter.time_s = time_s;
        starter.wait_factor = Some(factor);
        assert_eq!(
            table.check().unwrap_err(),
            format!(
                "drivetrain.starter.wait_factor must lengthen the start, found {ticks} ticks against {ticks}"
            )
        );
    }
    for value in [
        0.0,
        -least,
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        60.0_f32.next_up(),
    ] {
        for name in ["time_s", "wait_s", "speed_rpm", "wait_factor"] {
            if name == "speed_rpm" && value > 0.0 && value.is_finite() {
                continue;
            }
            let mut table = manual();
            let starter = table.starter.as_mut().unwrap();
            match name {
                "time_s" => starter.time_s = value,
                "wait_s" => starter.wait_s = Some(value),
                "speed_rpm" => starter.speed_rpm = Some(value),
                _ => starter.wait_factor = Some(value),
            }
            refused(name, table.check(), &[name, &format!("found {value}")]);
        }
    }
    for factor in [1.0, 10.0_f32.next_up()] {
        let mut table = manual();
        table.starter.as_mut().unwrap().wait_factor = Some(factor);
        refused(
            "factor",
            table.check(),
            &["wait_factor", &format!("found {factor}")],
        );
    }

    let mut table = manual();
    engine(&mut table).stall_rpm = least;
    table.starter.as_mut().unwrap().speed_rpm = Some(least);
    refused(
        "equal smallest speeds",
        table.check(),
        &["starter.speed_rpm must be below stall_rpm"],
    );
    engine(&mut table).stall_rpm = f32::from_bits(2);
    assert_eq!(table.check(), Ok(()));
}
