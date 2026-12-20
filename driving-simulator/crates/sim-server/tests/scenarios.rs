//! Recorded drives as tests: every scenario under `data/scenarios/` runs through the sim-headless binary with
//! `--check`, which fails unless the drive raises exactly the faults the file lists (in order) and finishes the
//! exercise as it says; and every exercise of the brief has a clean drive that finishes with no fault. Drives on
//! the district read its network pack, which the test generates from `data/worlds/` as `./run.sh` does.

use sim_core::road_network::{RoadMap, transform};
use sim_core::{
    FaultKind, Input, Sim, SimConfig, TrafficChoice, TrafficConfig, TrafficSetup, WorldConfig,
};
use sim_protocol::{ClientMessage, Control, ServerMessage};
use sim_server::scenario::Scenario;
use sim_server::{Host, Mode};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, OnceLock};

const DATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");

fn scenario_files() -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(format!("{DATA}/scenarios"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "toml"))
        .collect();
    files.sort();
    files
}

/// The folder of network packs, generated once per test process from every description in `data/worlds/`. Each
/// pack is written under a name of this process and then renamed, so a reader never sees half a file.
fn worlds() -> &'static Path {
    static WORLDS: OnceLock<PathBuf> = OnceLock::new();
    WORLDS.get_or_init(|| {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("worlds");
        std::fs::create_dir_all(&folder).unwrap();
        for entry in std::fs::read_dir(format!("{DATA}/worlds")).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|ext| ext != "toml") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            let network = district_gen::generate_from_toml(&text)
                .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            let partial = folder.join(format!("{name}.network.{}", std::process::id()));
            std::fs::write(&partial, sim_core::road_network::pack::pack(&network)).unwrap();
            std::fs::rename(&partial, folder.join(format!("{name}.network"))).unwrap();
        }
        folder
    })
}

#[test]
fn an_inherited_empty_group_names_the_driven_class() {
    // All paths are neutral. Only the diagnostic can supply the preset, class and group.
    let folder = (0..)
        .find_map(|n| {
            let path = std::env::temp_dir().join(format!("sim-{}-{n}", std::process::id()));
            match std::fs::create_dir(&path) {
                Ok(()) => Some(path),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => None,
                Err(e) => panic!("{e}"),
            }
        })
        .unwrap();
    let unit = include_str!("../../sim-core/tests/vehicles/three-axle.toml")
        .replace("class = \"truck\"", "class = \"van\"");
    std::fs::write(folder.join("unit.toml"), unit).unwrap();
    std::fs::write(
        folder.join("exercise.toml"),
        include_str!("../../../data/exercises/free.toml"),
    )
    .unwrap();
    let drive = folder.join("drive.toml");
    std::fs::write(
        &drive,
        r#"
        seed = 2222
        vehicle = "unit.toml"
        exercise = "exercise.toml"
        rules = "rules.toml"
        traffic = "none"
        ticks = 1
        expect_faults = []
        expect_finished = false
    "#,
    )
    .unwrap();
    let mut preset: toml::Value =
        toml::from_str(include_str!("../../../data/rules/presets/default.toml")).unwrap();
    preset["name"] = "probe".into();
    preset["version"] = 7.into();
    let car = preset["observation"].as_table_mut().unwrap();
    for key in ["van", "truck", "tractor_unit"] {
        car.remove(key);
    }
    car["reversing"] = toml::Value::try_from([["left_mirror"]]).unwrap();
    let run = |groups: &str, override_van: bool| {
        let mut rules = preset.clone();
        let change: toml::Table = toml::from_str(&format!("reversing = {groups}")).unwrap();
        let mut bad = rules["observation"].clone();
        bad["reversing"] = change["reversing"].clone();
        if override_van {
            rules["observation"]
                .as_table_mut()
                .unwrap()
                .insert("van".into(), bad);
        } else {
            rules["observation"] = bad;
        }
        std::fs::write(folder.join("rules.toml"), toml::to_string(&rules).unwrap()).unwrap();
        Command::new(env!("CARGO_BIN_EXE_sim-headless"))
            .arg(&drive)
            .arg("--check")
            .output()
            .unwrap()
    };
    let good = run("[[\"left_mirror\"]]", false);
    assert!(
        good.status.success(),
        "{}",
        String::from_utf8_lossy(&good.stderr)
    );
    for (groups, child, reason) in [
        ("[[]]", false, "group 1 is empty"),
        ("[[\"left_shoulder\"], []]", false, "group 2 is empty"),
        (
            "[[\"centre_mirror\"]]",
            false,
            "group 1 has no available look",
        ),
        (
            "[[\"centre_mirror\"]]",
            true,
            "group 1 has no available look",
        ),
    ] {
        let output = run(groups, child);
        let error = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{error}");
        assert!(output.stdout.is_empty());
        for part in ["probe v7", "driven class van", "reversing", reason] {
            assert!(error.contains(part), "{error}");
        }
        if groups.contains("[]") {
            assert!(error.contains("rules.toml"), "{error}");
        }
    }
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn every_recorded_drive_raises_exactly_its_faults_through_sim_headless() {
    let files = scenario_files();
    let mut failures = Vec::new();
    for file in &files {
        let output = Command::new(env!("CARGO_BIN_EXE_sim-headless"))
            .arg(file)
            .arg("--check")
            .arg("--worlds")
            .arg(worlds())
            .output()
            .unwrap();
        if !output.status.success() {
            failures.push(String::from_utf8_lossy(&output.stderr).into_owned());
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    println!("{} recorded drives checked", files.len());
}

/// T-2184: every kind of fault the simulation knows is in the list of at least one recorded drive, which the test
/// above holds the drive to, so a change to an exercise or to the fault engine cannot break a kind unseen.
#[test]
fn every_kind_of_fault_has_a_recorded_drive_that_raises_it() {
    let listed: Vec<String> = scenario_files()
        .iter()
        .flat_map(|file| {
            let text = std::fs::read_to_string(file).unwrap();
            Scenario::parse(&text)
                .unwrap_or_else(|e| panic!("{}: {e}", file.display()))
                .expect_faults
        })
        .collect();
    let unraised: Vec<&str> = FaultKind::ALL
        .into_iter()
        .map(FaultKind::key)
        .filter(|key| !listed.iter().any(|listed| listed == key))
        .collect();
    assert!(
        unraised.is_empty(),
        "no recorded drive under data/scenarios/ raises {unraised:?}"
    );
}

/// Slice 3: every fault of the streets has a drive through the district that raises it and nothing else, and the
/// route has a clean drive that finishes; T-2101: in traffic as well; T-2183: the lane change's two faults too.
#[test]
fn every_street_fault_has_its_own_district_drive_and_the_route_a_clean_one() {
    let drives: Vec<(Scenario, String)> = scenario_files()
        .iter()
        .map(|file| Scenario::load(Path::new(file), worlds()).unwrap())
        .filter(|(scenario, _, _)| scenario.world.as_deref() == Some("district"))
        .map(|(scenario, config, _)| (scenario, config.exercise.key))
        .collect();
    for kind in [
        "red_light",
        "stop_sign_not_stopped",
        "speeding",
        "solid_line_crossed",
        "wrong_way",
        "no_entry",
        "left_carriageway",
        "wrong_lane_for_turn",
        "signal_turning",
        "observation_turning",
        "signal_lane_change",
        "observation_lane_change",
    ] {
        assert!(
            drives
                .iter()
                .any(|(scenario, _)| scenario.expect_faults == [kind]),
            "no district drive raises only {kind}"
        );
    }
    assert!(drives.iter().any(|(scenario, key)| key == "district_route"
        && scenario.expect_faults.is_empty()
        && scenario.expect_finished));
    assert!(
        drives.iter().any(|(scenario, key)| key == "district_route"
            && scenario.traffic != TrafficChoice::None
            && scenario.expect_faults.is_empty()
            && scenario.expect_finished),
        "no clean, finished drive of the route in traffic"
    );
}

/// Slice 3: every fault of the district's recorded drives opens in the replay. Each drive runs through a server that
/// records it, as the game's does; then, for each of its faults, playing the drive from 3 s before it (what choosing
/// it in the fault list asks for) reaches the same fault: the same kind, tick and place. A turn's faults are dated
/// where the car left its lane and raised as it comes out of the junction, so the replay plays on until then.
#[test]
fn every_street_fault_of_the_recorded_drives_opens_in_the_replay() {
    let state = |replies: Vec<ServerMessage>| match replies.as_slice() {
        [ServerMessage::State(state)] => state.clone(),
        other => panic!("expected one state, got {other:?}"),
    };
    let mut opened = Vec::new();
    for file in scenario_files() {
        let (scenario, config, road) = Scenario::load(&file, worlds()).unwrap();
        if scenario.world.is_none() || scenario.expect_faults.is_empty() {
            continue;
        }
        let mut host = Host::new(
            Sim::new_on(config, scenario.seed, road).unwrap(),
            Mode::Lockstep,
        );
        let mut last = None;
        for (tick, input) in scenario.inputs().iter().enumerate() {
            let frame = ClientMessage::Input(sim_server::frame(tick as u64, input));
            last = Some(state(host.handle(frame)));
        }
        let faults = last.unwrap().exercise.faults;
        for fault in &faults {
            let from = fault.tick.saturating_sub(180);
            let epoch = host.epoch();
            let mut shown = state(host.handle(ClientMessage::Control(Control::PlayFrom {
                tick: from,
                epoch,
            })));
            let end = shown.replay.expect("a replay plays").end_tick;
            assert!(shown.tick <= fault.tick);
            while !shown.exercise.faults.contains(fault) && shown.tick < end {
                let frame = ClientMessage::Input(sim_server::frame(shown.tick, &Input::default()));
                shown = state(host.handle(frame));
            }
            assert!(
                shown.exercise.faults.contains(fault),
                "{}: {fault:?} not in the replay from tick {from}: {:?}",
                file.display(),
                shown.exercise.faults
            );
            opened.push(fault.kind.clone());
        }
    }
    opened.sort();
    opened.dedup();
    assert!(opened.len() >= 10, "opened {opened:?}");
}

/// T-2098: the contact drive opens in the replay with the same traffic. It runs through a server that records it, as
/// the game's does; choosing its contact in the fault list (playing from the contact's tick, in the epoch the list was
/// read in) puts the replay at that tick in the state the drive had there: the same state hash. The state holds the
/// traffic, so the same vehicles stand in the same places.
#[test]
fn the_contact_opens_in_the_replay_with_the_same_vehicles_in_the_same_places() {
    let state = |replies: Vec<ServerMessage>| match replies.as_slice() {
        [ServerMessage::State(state)] => state.clone(),
        other => panic!("expected one state, got {other:?}"),
    };
    let file = Path::new(DATA).join("scenarios/district-contact.toml");
    let (scenario, config, road) = Scenario::load(&file, worlds()).unwrap();
    let mut host = Host::new(
        Sim::new_on(config, scenario.seed, road).unwrap(),
        Mode::Lockstep,
    );
    // The drive's tick, state hash and traffic when the first fault appeared in the list.
    let mut first_fault = None;
    let mut last = None;
    for (tick, input) in scenario.inputs().iter().enumerate() {
        let frame = ClientMessage::Input(sim_server::frame(tick as u64, input));
        let shown = state(host.handle(frame));
        if first_fault.is_none() && !shown.exercise.faults.is_empty() {
            let sim = host.sim();
            first_fault = Some((shown.tick, sim.state_hash(), sim.traffic().cloned()));
        }
        last = Some(shown);
    }
    let list = last.unwrap();
    let [contact] = list.exercise.faults.as_slice() else {
        panic!("the fault list: {:?}", list.exercise.faults)
    };
    assert_eq!(contact.kind, "vehicle_contact");
    let (tick, hash, traffic) = first_fault.unwrap();
    assert_eq!(
        contact.tick, tick,
        "the contact is listed in the tick it is dated"
    );
    assert!(
        traffic.as_ref().is_some_and(|traffic| !traffic.is_empty()),
        "no vehicles driving at the contact"
    );
    let shown = state(host.handle(ClientMessage::Control(Control::PlayFrom {
        tick: contact.tick,
        epoch: list.epoch,
    })));
    assert!(shown.replay.is_some(), "a replay plays");
    assert_eq!(shown.tick, contact.tick);
    assert_eq!(shown.exercise.faults, std::slice::from_ref(contact));
    assert!(
        host.sim().traffic() == traffic.as_ref(),
        "tick {tick}: the replay's traffic is not the drive's"
    );
    assert_eq!(
        host.sim().state_hash(),
        hash,
        "tick {tick}: the replay's state is not the drive's"
    );
}

/// T-2098: the fault list a client reads carries a contact's two speeds. The contact drive runs through a server in
/// lockstep, and its list is read as `every_street_fault_of_the_recorded_drives_opens_in_the_replay` reads it: under
/// the shipped preset, where the contact ends the drive, and with the contact's `ends_drive` off (changed here, never
/// in its file), where the backing off after it is judged too. Each time the list holds the simulation's faults in
/// order; the contact carries the simulation's two speeds, bit for bit, and every other fault none.
#[test]
fn the_fault_list_a_client_reads_carries_the_contacts_two_speeds_and_none_for_other_faults() {
    let state = |replies: Vec<ServerMessage>| match replies.as_slice() {
        [ServerMessage::State(state)] => state.clone(),
        other => panic!("expected one state, got {other:?}"),
    };
    let file = Path::new(DATA).join("scenarios/district-contact.toml");
    let (scenario, config, road) = Scenario::load(&file, worlds()).unwrap();
    let mut going_on = config.clone();
    going_on.rules.faults.vehicle_contact.ends_drive = false;
    let bits = |speeds: Option<[f32; 2]>| speeds.map(|pair| pair.map(f32::to_bits));
    for (preset, config, kinds) in [
        ("the shipped preset", config, &["vehicle_contact"][..]),
        (
            "ends_drive off",
            going_on,
            &["vehicle_contact", "observation_reversing"][..],
        ),
    ] {
        let mut host = Host::new(
            Sim::new_on(config, scenario.seed, road.clone()).unwrap(),
            Mode::Lockstep,
        );
        let mut list = Vec::new();
        for (tick, input) in scenario.inputs().iter().enumerate() {
            let frame = ClientMessage::Input(sim_server::frame(tick as u64, input));
            list = state(host.handle(frame)).exercise.faults;
        }
        let read: Vec<&str> = list.iter().map(|fault| fault.kind.as_str()).collect();
        assert_eq!(read, kinds, "{preset}: the fault list");
        let simulated = host.sim().faults();
        assert_eq!(list.len(), simulated.len(), "{preset}: {simulated:?}");
        for (read, simulated) in list.iter().zip(simulated) {
            assert_eq!(
                (read.tick, read.kind.as_str(), bits(read.speeds_kmh)),
                (
                    simulated.tick,
                    simulated.kind.key(),
                    bits(simulated.speeds_kmh)
                ),
                "{preset}: the client read {read:?}, the simulation has {simulated:?}"
            );
        }
        let (contact, others) = list.split_first().unwrap();
        assert!(
            contact.speeds_kmh.is_some(),
            "{preset}: the contact without its speeds"
        );
        assert!(
            others.iter().all(|fault| fault.speeds_kmh.is_none()),
            "{preset}: {others:?}"
        );
    }
}

/// T-2098: the contact ends the drive as the preset says. The contact drive runs through the whole simulation. Under
/// the shipped preset the contact ends the drive: the attempt finishes at the contact's tick, and nothing after it is
/// judged, not even the driver backing off without a look behind. With the same preset read with `ends_drive = false`
/// for the contact (changed here, never in its file), the same contact is raised at the same tick and the drive goes
/// on: the attempt does not finish, and the backing off is judged.
#[test]
fn a_contact_ends_the_drive_as_the_preset_says_and_the_drive_goes_on_when_it_does_not() {
    let file = Path::new(DATA).join("scenarios/district-contact.toml");
    let (scenario, config, road) = Scenario::load(&file, worlds()).unwrap();
    // The scenario's traffic reaches the world: the shipped data, with the drive's seed.
    let data = std::fs::read_to_string(format!("{DATA}/traffic/default.toml")).unwrap();
    let TrafficChoice::Data { seed, .. } = scenario.traffic else {
        panic!("the contact drive has no traffic")
    };
    assert_eq!(
        config.world.as_ref().unwrap().traffic,
        Some(TrafficSetup {
            config: TrafficConfig::from_toml(&data).unwrap(),
            seed
        })
    );
    assert!(config.rules.faults.vehicle_contact.ends_drive);
    let drive = |config: SimConfig| {
        let mut sim = Sim::new_on(config, scenario.seed, road.clone()).unwrap();
        // The car's speed at the start of the tick in which the first fault is raised, km/h.
        let mut came_in_at = None;
        for input in scenario.inputs() {
            let before = sim.vehicle().forward_speed * 3.6;
            sim.step(input);
            if came_in_at.is_none() && !sim.faults().is_empty() {
                came_in_at = Some(before);
            }
        }
        (sim.faults().to_vec(), sim.attempt().finished_at, came_in_at)
    };

    let (faults, finished_at, came_in_at) = drive(config.clone());
    let [contact] = faults.as_slice() else {
        panic!("the shipped preset judged {faults:?}")
    };
    assert_eq!(contact.kind, FaultKind::VehicleContact);
    // Its place, between the two cars in the main road's outer northbound lane, short of the lights at Cross street;
    // and the other's speed: it stands in the queue.
    let [x, z] = contact.position;
    assert!(
        (x - 4.875).abs() < 0.5 && (z + 370.6).abs() < 1.0,
        "the contact at {:?}",
        contact.position
    );
    let [mine, other] = contact.speeds_kmh.expect("a contact without its speeds");
    assert!(other.abs() < 0.1, "the other vehicle at {other} km/h");
    // The player's speed is the one the car came into the contact with, before the physics' step that met the
    // other vehicle absorbed the impact (read after it, a hit at 40 km/h was recorded at about 0.9 km/h).
    let came_in_at = came_in_at.unwrap();
    assert!(
        came_in_at > 30.0 && (mine - came_in_at).abs() < 0.5,
        "the player's speed {mine} km/h; the car came in at {came_in_at} km/h"
    );
    assert_eq!(
        finished_at,
        Some(contact.tick),
        "the contact ends the drive"
    );

    let mut going_on = config;
    going_on.rules.faults.vehicle_contact.ends_drive = false;
    let (faults, finished_at, _) = drive(going_on);
    assert_eq!(faults.first(), Some(contact), "not the same contact");
    assert_eq!(finished_at, None, "the drive ended");
    let after: Vec<(FaultKind, bool)> = faults[1..]
        .iter()
        .map(|fault| (fault.kind, fault.tick > contact.tick))
        .collect();
    assert_eq!(
        after,
        [(FaultKind::ObservationReversing, true)],
        "the faults after the contact"
    );
}

/// T-2322, exercise rule 4. Cross one extra stripe on the recorded approach to the stop line.
#[test]
fn a_marking_is_clean_but_the_same_stripe_as_a_line_scores() {
    let file = Path::new(DATA).join("scenarios/stop_line-clean.toml");
    let (scenario, config, road) = Scenario::load(&file, worlds()).unwrap();
    let stripe = sim_core::Rect {
        x0: -59.0,
        x1: -56.0,
        z0: 85.0,
        z1: 85.15,
    };
    let mut marking = config.clone();
    marking.exercise.markings.push(stripe);
    let mut line = config;
    line.exercise.lines.push(stripe);

    let drive = |config| {
        let mut sim = Sim::new_on(config, scenario.seed, road.clone()).unwrap();
        for input in scenario.inputs() {
            sim.step(input);
        }
        let faults: Vec<_> = sim
            .faults()
            .iter()
            .map(|f| (f.kind.key(), f.tick))
            .collect();
        (faults, sim.attempt().finished_at)
    };
    let (marking, line) = (drive(marking), drive(line));
    println!(
        "seed {}, marking {marking:?}, scored line {line:?}",
        scenario.seed
    );
    assert_eq!(marking, (vec![], Some(955)));
    assert_eq!(line, (vec![("line_touched", 387)], Some(955)));
}

#[test]
fn every_exercise_of_the_brief_has_a_clean_drive_that_finishes() {
    let clean: Vec<String> = scenario_files()
        .iter()
        .map(|file| Scenario::load(Path::new(file), worlds()).unwrap())
        .filter(|(scenario, _, _)| scenario.expect_faults.is_empty() && scenario.expect_finished)
        .map(|(_, config, _)| config.exercise.key)
        .collect();
    for exercise in [
        "bay_forwards",
        "bay_reverse",
        "parallel",
        "slalom",
        "emergency_stop",
        "stop_line",
    ] {
        assert!(
            clean.iter().any(|key| key == exercise),
            "no clean drive of {exercise}"
        );
    }
}

/// Rule 1 of the review of slice 3, round 5: every recorded district drive, driven again on the district given with a
/// point every metre along its lines, and cut across the road at seeded places as well (pieces down to a metre),
/// raises the same faults at the same ticks and places, and starts and finishes its attempt when it did.
#[test]
fn every_district_drive_is_judged_the_same_however_the_lines_are_cut() {
    let seed = 0x5EED_0501u64;
    let mut driven = 0;
    for file in scenario_files() {
        let (scenario, config, road) = Scenario::load(&file, worlds()).unwrap();
        let Some(road) = road else {
            continue;
        };
        let inputs = scenario.inputs();
        let drive = |config: SimConfig, road: Arc<RoadMap>| {
            let mut sim = Sim::new_on(config, scenario.seed, Some(road)).unwrap();
            for input in &inputs {
                sim.step(*input);
            }
            let faults: Vec<String> = sim
                .faults()
                .iter()
                .map(|fault| format!("{:?} at {} {:?}", fault.kind, fault.tick, fault.position))
                .collect();
            (faults, format!("{:?}", sim.attempt()))
        };
        let expected = drive(config.clone(), road.clone());
        let network = road.network().clone();
        let cuts = transform::seeded_cuts(&network, seed, 60);
        for (name, changed) in [
            ("a point every metre", transform::densify(&network, 1.0)),
            (
                "cut across the road",
                transform::densify(&transform::cut_across(&network, &cuts), 1.0),
            ),
        ] {
            let map = Arc::new(RoadMap::new(changed).unwrap());
            let mut config = config.clone();
            // The same profile and the same traffic, on the network given otherwise.
            let world = config.world.take().unwrap();
            config.world = Some(WorldConfig {
                traffic: world.traffic,
                ..WorldConfig::new(&map, world.profile)
            });
            assert_eq!(
                drive(config, map),
                expected,
                "seed {seed:#x}, {name}: {}",
                file.display()
            );
        }
        driven += 1;
    }
    assert!(driven >= 11, "{driven} district drives");
}

/// The extended route for the display check must still give the same judgements at every tick.
/// Compare membership, not the step index, which counts the pieces of the route.
#[test]
fn the_quiet_route_drive_is_judged_the_same_on_600_cuts() {
    const SEED: u64 = 0x5EED_2280;
    const DRIVE: &str = "district-route-clean.toml";

    #[derive(Debug, PartialEq)]
    enum Answer {
        Membership(Option<bool>),
        Faults(Vec<sim_core::Fault>),
        Attempt(sim_core::AttemptView),
    }
    fn answers(sim: &Sim) -> [Answer; 3] {
        [
            Answer::Membership(sim.route().map(|r| r.off_route)),
            Answer::Faults(sim.faults().to_vec()),
            Answer::Attempt(sim.attempt()),
        ]
    }
    #[derive(Debug, PartialEq)]
    struct Run {
        first: u64,
        last: u64,
        plain: Answer,
        cut: Answer,
    }
    // D-0184: no numerical differences are pinned. A structural failure always fails the test.
    const PINNED: &[Run] = &[];

    let file = Path::new(DATA).join("scenarios").join(DRIVE);
    let (scenario, mut config, road) = Scenario::load(&file, worlds()).unwrap();
    let mut plain = Sim::new_on(config.clone(), scenario.seed, road.clone()).unwrap();
    let network = road.as_ref().unwrap().network();
    let cuts = transform::seeded_cuts(network, SEED, 600);
    let changed = transform::densify(&transform::cut_across(network, &cuts), 1.0);
    let map = Arc::new(
        RoadMap::new(changed)
            .unwrap_or_else(|e| panic!("{DRIVE}, seed {SEED:#x}, before tick zero: {e}")),
    );
    let world = config.world.take().unwrap();
    config.world = Some(WorldConfig {
        traffic: world.traffic,
        ..WorldConfig::new(&map, world.profile)
    });
    let mut cut = Sim::new_on(config, scenario.seed, Some(map)).unwrap();

    let mut runs: [Vec<Run>; 3] = Default::default();
    let mut inputs = scenario.inputs().into_iter();
    for tick in 0..=scenario.ticks {
        if tick > 0 {
            let input = inputs.next().unwrap();
            plain.step(input);
            cut.step(input);
        }
        for (history, (a, b)) in runs
            .iter_mut()
            .zip(answers(&plain).into_iter().zip(answers(&cut)))
        {
            if a == b {
                continue;
            }
            if let Some(run) = history.last_mut()
                && run.last + 1 == tick
                && run.plain == a
                && run.cut == b
            {
                run.last = tick;
            } else {
                history.push(Run {
                    first: tick,
                    last: tick,
                    plain: a,
                    cut: b,
                });
            }
        }
    }
    let observed: Vec<_> = runs.into_iter().flatten().collect();
    let unlisted: Vec<_> = observed.iter().filter(|r| !PINNED.contains(r)).collect();
    let gone: Vec<_> = PINNED.iter().filter(|r| !observed.contains(r)).collect();
    assert!(
        unlisted.is_empty() && gone.is_empty(),
        "{DRIVE}, seed {SEED:#x}: unlisted {unlisted:?}, gone {gone:?}"
    );
}
