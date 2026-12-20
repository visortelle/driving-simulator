//! What a vehicle's file draws, through sim-core's interface (T-2209): every shipped vehicle gives its drawing; the
//! tests' three-axle file is drawn as its numbers say; a drawing that leaves its body bare is refused when a
//! simulation is made; and nothing drawn is read by the simulation, so the sedan drives the same with its drawing and
//! without it, the drawing's bytes being all a snapshot gains, and a snapshot gives back the drawing it was taken with.

mod common;
#[path = "common/shoulders.rs"]
mod shoulders;

use sim_core::{Input, LampKind, Presses, Role, Sim, SimConfig, VehicleParams};

const THREE_AXLE: &str = include_str!("vehicles/three-axle.toml");

/// Each of `found` within a hundredth of a millimetre of `expected`.
#[track_caller]
fn near(found: [f32; 3], expected: [f32; 3]) {
    let close = (0..3).all(|axis| (found[axis] - expected[axis]).abs() < 1e-5);
    assert!(close, "found {found:?}, expected {expected:?}");
}

#[test]
fn every_shipped_vehicle_gives_its_drawing() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/vehicles");
    let mut read = 0;
    for entry in std::fs::read_dir(&folder).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "toml") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let params =
            VehicleParams::from_toml(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert!(
            !params.draw.is_empty() && params.lamps.is_some() && params.cab.is_some(),
            "{} gives no drawing, and is drawn as its outline's box",
            path.display()
        );
        read += 1;
    }
    assert!(read > 0, "no vehicle file under {}", folder.display());
}

#[test]
fn the_three_axle_vehicle_is_drawn_as_its_numbers_say() {
    let drawn = VehicleParams::from_toml(THREE_AXLE).unwrap().drawn();
    let roles: Vec<Role> = drawn.parts.iter().map(|part| part.role).collect();
    assert_eq!(roles, [Role::Frame, Role::Body, Role::Glass, Role::Cargo]);
    // The cab's windows, 1.90 to 2.90 m up: the frame's origin is 0.23 m behind the centre of mass, 1.00 m up.
    let glass = &drawn.parts[2];
    let insets = (glass.inset_front, glass.inset_rear, glass.inset_sides);
    assert_eq!(insets, (0.35, 0.0, 0.05));
    near(glass.center, [0.0, 1.40, -3.17]);
    near(glass.half_extents, [1.15, 0.50, 0.90]);

    // Two axles 2.87 and 1.27 m ahead of the centre of mass and one 2.53 m behind it, on twin tyres.
    let places = [[0.0, -0.52, -2.87], [0.0, -0.54, -1.27], [0.0, -0.50, 2.53]];
    assert_eq!(drawn.axles.len(), places.len());
    for (axle, place) in drawn.axles.iter().zip(places) {
        near(axle.center, place);
    }
    let sizes: Vec<[f32; 3]> = drawn
        .axles
        .iter()
        .map(|axle| [axle.track, axle.radius, axle.width])
        .collect();
    assert_eq!(
        sizes,
        [[2.00, 0.48, 0.30], [1.96, 0.46, 0.28], [1.80, 0.50, 0.32]]
    );
    assert_eq!(
        (drawn.axles[0].tyres.len(), drawn.axles[1].tyres.len()),
        (1, 1)
    );
    assert_eq!(
        (drawn.axles[0].tyres[0], drawn.axles[1].tyres[0]),
        (0.0, 0.0)
    );
    let twin = drawn.axles[2].tyres.as_slice();
    assert_eq!(twin.len(), 2);
    near([twin[0], twin[1], 0.0], [-0.184, 0.184, 0.0]);

    // Ten lamps at the file's two heights, 0.90 m at the front and 1.10 m at the rear, on the outline's faces: the
    // head lamps and the first indicator of each side at the front.
    use LampKind::{Brake, Head, Left, Reversing, Right};
    let kinds: Vec<LampKind> = drawn.lamps.iter().map(|lamp| lamp.kind).collect();
    let expected = [
        Head, Brake, Reversing, Left, Left, Head, Brake, Reversing, Right, Right,
    ];
    assert_eq!(kinds, expected);
    for (index, lamp) in drawn.lamps.iter().enumerate() {
        let front = [0, 3, 5, 8].contains(&index);
        let [y, z] = if front { [-0.10, -4.08] } else { [0.10, 3.94] };
        let placed = (lamp.center[1] - y).abs() < 1e-5 && (lamp.center[2] - z).abs() < 1e-5;
        assert!(placed, "lamp {index}: {lamp:?}");
    }
    near(drawn.eye, [-0.55, 1.30, -3.17]);
}

#[test]
fn a_drawing_that_leaves_its_body_bare_is_refused_when_a_simulation_is_made() {
    let mut config = common::sedan();
    config.vehicle.body.width_m = 2.2;
    let refusal = Sim::new(config, 1)
        .err()
        .expect("a body wider than its parts was taken");
    assert!(refusal.contains("draw"), "{refusal}");
}

/// Nothing drawn is read by the simulation (SPEC-sim-vehicles): the sedan without its three tables, drawn as its
/// outline's box, drives the same for 600 ticks of the same inputs.
#[test]
fn nothing_drawn_is_read_by_the_simulation() {
    let config = SimConfig {
        rules: shoulders::rules(),
        ..common::sedan()
    };
    let mut plain = config.clone();
    plain.vehicle.draw.clear();
    plain.vehicle.lamps = None;
    plain.vehicle.cab = None;
    let made = plain.vehicle.drawn();
    assert_eq!((made.parts.len(), made.lamps.len()), (1, 0));
    assert_ne!(made, common::sedan().vehicle.drawn());

    assert!(plain.vehicle.placed_mirrors().next().is_none());
    for look in sim_core::Look::AWAY {
        assert_eq!(
            plain.vehicle.has_check(look),
            matches!(
                look,
                sim_core::Look::LeftShoulder | sim_core::Look::RightShoulder
            )
        );
    }
    let mut drawn = Sim::new(config, 1).unwrap();
    let mut plain = Sim::new(plain, 1).unwrap();
    let start = drawn.vehicle().position;
    common::select(&mut drawn, Presses::DRIVE);
    common::select(&mut plain, Presses::DRIVE);
    for tick in 0..600 {
        let input = drive_input(tick);
        drawn.step(input);
        plain.step(input);
        assert_eq!(drawn.vehicle(), plain.vehicle(), "tick {tick}");
        assert_eq!(drawn.controls(), plain.controls(), "tick {tick}");
        assert_eq!(drawn.events(), plain.events(), "tick {tick}");
        assert_eq!(drawn.faults(), plain.faults(), "tick {tick}");
        assert_eq!(drawn.attempt(), plain.attempt(), "tick {tick}");
    }
    let moved = common::horizontal_distance(start, drawn.vehicle().position);
    assert!(moved > 10.0, "the car moved {moved} m");

    // Compare the body separately: the variable-length checksum can change the total.
    let with = drawn.snapshot();
    let without = plain.snapshot();
    let body = payload("drawn", &with) - payload("plain", &without);
    assert_eq!(body, 194);
    assert_eq!(
        body,
        drawing_bytes(&drawn.config().vehicle) - drawing_bytes(&plain.config().vehicle)
    );
}

/// A snapshot gives back the drawing it was taken with: the three-axle vehicle's, with its twin tyres and insets.
#[test]
fn a_snapshot_gives_back_the_same_drawing() {
    let config = SimConfig {
        vehicle: VehicleParams::from_toml(THREE_AXLE).unwrap(),
        ..common::sedan()
    };
    let mut sim = Sim::new(config, 1).unwrap();
    common::hold(&mut sim, Input::default(), 30);
    let restored = Sim::from_snapshot(&sim.snapshot()).unwrap();
    assert_eq!(
        restored.config().vehicle.drawn(),
        sim.config().vehicle.drawn()
    );
}

/// Snapshot and replay envelopes both contain a variable-length checksum and body length.
fn payload(label: &str, bytes: &[u8]) -> usize {
    type Envelope<'a> = ([u8; 4], u16, &'a str, (&'a str, Option<u64>), u64, &'a [u8]);
    let ((magic, version, build, setup, checksum, body), rest) =
        postcard::take_from_bytes::<Envelope>(bytes).unwrap();
    assert!(rest.is_empty());
    assert!(magic == *b"DSIM" || magic == *b"DREP");
    assert_eq!(build, sim_core::SIM_BUILD_ID);
    assert_eq!(checksum, sim_core::fnv1a64(body));
    let checksum = postcard::to_stdvec(&checksum).unwrap().len();
    let length = postcard::to_stdvec(&body.len()).unwrap().len();
    let header = postcard::to_stdvec(&(magic, version, build, setup))
        .unwrap()
        .len();
    assert_eq!(bytes.len(), header + length + checksum + body.len());
    println!(
        "{label} v{version} {build}: body {} checksum {checksum} length {length} header {header} total {}",
        body.len(),
        bytes.len()
    );
    body.len()
}

fn drawing_bytes(vehicle: &VehicleParams) -> usize {
    postcard::to_stdvec(&(&vehicle.cab, &vehicle.lamps, &vehicle.draw))
        .unwrap()
        .len()
}

fn drive_input(tick: u64) -> Input {
    match tick {
        0..200 => Input::from_fractions(0.8, 0.0, 0.0, false),
        200..400 => Input::from_fractions(0.5, 0.0, 0.6, false),
        _ => Input::from_fractions(0.0, 0.7, -0.3, false),
    }
}

#[test]
#[ignore = "measure the saved drawing, key frames and recording with --nocapture"]
fn cab_layout_bytes() {
    for text in [
        common::SEDAN,
        include_str!("vehicles/manual.toml"),
        THREE_AXLE,
    ] {
        let v = VehicleParams::from_toml(text).unwrap();
        println!(
            "{}: cab {} drawing {}",
            v.name,
            postcard::to_stdvec(&v.cab).unwrap().len(),
            drawing_bytes(&v)
        );
    }
    for (ordinary, rules) in [(true, common::sedan().rules), (false, shoulders::rules())] {
        for plain in [false, true] {
            let mut config = common::sedan();
            config.rules = rules.clone();
            if plain {
                config.vehicle.draw.clear();
                config.vehicle.cab = None;
                config.vehicle.lamps = None;
                if ordinary {
                    let why = Sim::new(config, 1)
                        .err()
                        .expect("a plain car has no mirror");
                    assert!(
                        why.contains("observation.moving_off, group 1 has no available look"),
                        "{why}"
                    );
                    continue;
                }
            }
            let mut sim = Sim::new(config, 1).unwrap();
            common::select(&mut sim, Presses::DRIVE);
            for tick in 0..600 {
                sim.step(drive_input(tick));
            }
            assert_eq!(sim.tick(), 601);
            payload(if plain { "plain" } else { "drawn" }, &sim.snapshot());
        }
    }

    let mut sim = common::new_sim(3);
    let input = Input::from_fractions(0.4, 0.0, 0.2, false);
    common::hold(&mut sim, input, 49);
    let mut recorder = sim_core::Recorder::start(&sim);
    let first = sim.snapshot();
    for _ in 0..400 {
        sim.step(input);
        recorder.record(input, &sim);
    }
    let replay = recorder.replay();
    assert_eq!((replay.start_tick(), replay.end_tick()), (50, 450));
    assert_eq!(first, replay.state_at(50).unwrap().snapshot());
    assert_eq!(replay.truncated(50).held_bytes(), first.len());
    let second = replay.state_at(350).unwrap().snapshot();
    assert_eq!(
        replay.held_bytes(),
        first.len() + second.len() + 400 * size_of::<Input>()
    );
    assert_eq!(replay.state_at(450).unwrap().snapshot(), sim.snapshot());
    payload("tick 50", &first);
    payload("tick 350", &second);
    let body = payload("400 ticks", &replay.to_bytes());
    let input_bytes = postcard::to_stdvec(&input).unwrap().len();
    let mut inputs = 0;
    for (start, end) in [(50, 350), (350, 450)] {
        for tick in start..end {
            assert_eq!(replay.input_at(tick), Some(input));
        }
        let count = (end - start) as usize;
        let bytes = count * input_bytes;
        inputs += bytes;
        println!("tick {start}: {count} inputs of {input_bytes} bytes, {bytes} bytes in all");
    }
    println!(
        "replay body other than snapshots and inputs: {}",
        body - first.len() - second.len() - inputs
    );
}

#[test]
fn the_cab_is_placed_in_the_same_frame_as_the_eye() {
    use sim_core::Look::{CentreMirror, LeftMirror, RightMirror};
    let sedan = common::sedan().vehicle;
    let manual = VehicleParams::from_toml(include_str!("vehicles/manual.toml")).unwrap();
    assert!(manual.drivetrain.has_engine() && !sedan.drivetrain.has_engine());
    assert_eq!(manual.drawn(), sedan.drawn());
    assert_eq!(manual.cab, sedan.cab);
    let three = VehicleParams::from_toml(THREE_AXLE).unwrap();
    let car = [
        (
            LeftMirror,
            [-1.01, 0.51, -0.22],
            [0.301, 0.018, 0.953],
            0.18,
            0.11,
        ),
        (
            CentreMirror,
            [0.0, 0.77, -0.28],
            [-0.186, -0.130, 0.974],
            0.24,
            0.07,
        ),
        (
            RightMirror,
            [1.01, 0.51, -0.22],
            [-0.472, -0.005, 0.882],
            0.18,
            0.11,
        ),
    ];
    let truck = [
        (
            LeftMirror,
            [-1.34, 1.18, -3.64],
            [0.465, -0.012, 0.886],
            0.24,
            0.42,
        ),
        (
            RightMirror,
            [1.34, 1.18, -3.64],
            [-0.590, -0.058, 0.806],
            0.24,
            0.42,
        ),
    ];
    for (vehicle, eye, mirrors) in [
        (sedan, [-0.37, 0.62, 0.55], &car[..]),
        (manual, [-0.37, 0.62, 0.55], &car[..]),
        (three, [-0.55, 1.30, -3.17], &truck[..]),
    ] {
        near(vehicle.drawn().eye, eye);
        let placed: Vec<_> = vehicle.placed_mirrors().collect();
        assert_eq!(placed.len(), mirrors.len());
        for (m, &(look, centre, normal, width, height)) in placed.iter().zip(mirrors) {
            near(m.centre_m, centre);
            assert_eq!(
                (m.look, m.normal, m.width_m, m.height_m),
                (look, normal, width, height)
            );
        }
        let config = SimConfig {
            vehicle,
            rules: shoulders::rules(),
            ..common::sedan()
        };
        let snapshot = Sim::new(config.clone(), 1).unwrap().snapshot();
        let mut restored = common::new_sim(2);
        restored.restore(&snapshot).unwrap();
        let actual = &restored.config().vehicle;
        assert_eq!(actual.cab, config.vehicle.cab);
        assert_eq!(actual.class, config.vehicle.class);
        assert_eq!(actual.placed_mirrors().collect::<Vec<_>>(), placed);
    }
}
