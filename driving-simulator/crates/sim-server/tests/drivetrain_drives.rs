//! The recorded drives of a vehicle with a manual gearbox (`data/scenarios/manual-*.toml`), read tick by tick; and a
//! scenario that says whether the engine runs at the start (SPEC-sim-vehicles, criterion 3).

use sim_core::{
    DrivetrainView, EngineAtStart, Gear, Input, KEY_FRAME_INTERVAL, Presses, Sim, SimConfig,
    VehicleParams, VehicleView,
};
use sim_protocol::{ClientMessage, Control, ServerMessage, StateUpdate};
use sim_server::scenario::Scenario;
use sim_server::{Host, Mode};
use std::path::Path;

const DATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");

/// A drive of the manual's, as `sim-headless` loads it: its inputs, and the simulation at its start.
fn load(name: &str) -> (Vec<Input>, Sim) {
    let file = Path::new(DATA).join(format!("scenarios/manual-{name}.toml"));
    let (scenario, config, road) = Scenario::load(&file, Path::new("")).unwrap();
    let sim = Sim::new_on(config, scenario.seed, road).unwrap();
    (scenario.inputs(), sim)
}

/// The state of a drive after each of its ticks, each of which was found to keep the rule of a held clutch: the engine
/// turns as the wheels turn it at the speed the car had as the tick began, which is the one of the view before.
fn drive(name: &str) -> Vec<VehicleView> {
    let (inputs, mut sim) = load(name);
    let vehicle = sim.config().vehicle.clone();
    let mut views = Vec::new();
    for (tick, input) in inputs.into_iter().enumerate() {
        let speed = sim.vehicle().forward_speed;
        sim.step(input);
        let view = sim.vehicle();
        if view.drivetrain.held {
            let side = turned(&vehicle, &view.drivetrain, speed);
            assert_eq!(view.drivetrain.engine_speed, side, "{name}, tick {tick}");
        }
        views.push(view);
    }
    views
}

/// How fast the wheels turn the engine in its forward gear at `speed`, in radians a second.
fn turned(vehicle: &VehicleParams, view: &DrivetrainView, speed: f32) -> f32 {
    let gearbox = vehicle.drivetrain.gearbox.as_ref().unwrap();
    let ratio = gearbox.ratios[usize::from(forward_gear(view).unwrap()) - 1];
    speed / vehicle.axle[0].radius_m * (ratio * gearbox.final_drive)
}

fn forward_gear(view: &DrivetrainView) -> Option<u8> {
    match view.taken {
        Some(Gear::Forward(slot)) => Some(slot),
        _ => None,
    }
}

/// How far the car is from where its drive began, in metres.
fn from_start(view: &VehicleView) -> f32 {
    let [x, _, z] = view.position;
    (x * x + z * z).sqrt()
}

fn at_rest(view: &VehicleView) -> bool {
    view.forward_speed.abs() < 0.005
}

#[test]
fn the_manual_moves_off_and_stops_with_its_engine_running() {
    let views = drive("move-off");
    assert!(views.iter().all(|view| view.drivetrain.running));
    assert_eq!(forward_gear(&views[0].drivetrain), Some(1));

    // The clutch is let in from tick 80: it slips, with the engine the faster, and the car moves; then it holds.
    let first_held = views.iter().position(|view| view.drivetrain.held);
    let first_held = first_held.expect("the clutch holds");
    assert!(first_held > 90, "it holds from tick {first_held}");
    let vehicle = load("move-off").1.config().vehicle.clone();
    for tick in 80..first_held {
        let view = &views[tick];
        let side = turned(&vehicle, &view.drivetrain, views[tick - 1].forward_speed);
        assert!(view.drivetrain.engine_speed > side, "tick {tick}");
        assert!(view.forward_speed > 0.0, "tick {tick}");
    }
    let held = views.iter().filter(|view| view.drivetrain.held).count();
    assert!(held >= 60, "held for {held} ticks");

    let last = views.last().unwrap();
    assert_eq!(last.drivetrain.taken, Some(Gear::Neutral));
    assert!(at_rest(last) && from_start(last) > 5.0);
}

#[test]
fn the_manual_stalls_with_its_clutch_let_in_too_fast() {
    let views = drive("stall");
    let stall = views.iter().position(|view| !view.drivetrain.running);
    let stall = stall.expect("the engine stalls");
    assert!((80..90).contains(&stall), "it stalls in tick {stall}");
    for view in &views[stall..] {
        assert!(view.drivetrain.ignition && !view.drivetrain.running);
    }
    let last = views.last().unwrap();
    assert!(at_rest(last) && from_start(last) < 1.0);
    // The accelerator, from tick 240, does nothing.
    let pressed = from_start(&views[240]);
    assert!((from_start(last) - pressed).abs() < 0.005);
}

#[test]
fn the_manual_goes_up_through_every_gear_and_down_again() {
    let views = drive("gears");
    assert!(views.iter().all(|view| view.drivetrain.running));
    let fastest = views.iter().map(|view| view.forward_speed * 3.6);
    let fastest = fastest.fold(0.0, f32::max);
    assert!((40.0..45.0).contains(&fastest), "{fastest} km/h");

    // The gears taken, and those in which the clutch held.
    let in_order = |views: &mut dyn Iterator<Item = &VehicleView>| {
        let mut gears: Vec<u8> = views
            .filter_map(|view| forward_gear(&view.drivetrain))
            .collect();
        gears.dedup();
        gears
    };
    let up_and_down = [1, 2, 3, 4, 5, 4, 3, 2, 1];
    assert_eq!(in_order(&mut views.iter()), up_and_down);
    let mut held = views.iter().filter(|view| view.drivetrain.held);
    assert_eq!(in_order(&mut held), up_and_down);
    assert!(at_rest(views.last().unwrap()));
}

#[test]
fn the_manual_braked_to_a_stand_in_gear_stalls_and_stays() {
    let views = drive("brake-to-stand");
    let stall = views.iter().position(|view| !view.drivetrain.running);
    let stall = stall.expect("the engine stalls");
    // It stalls under the brake, which is pressed from tick 510 and released from tick 690.
    assert!((510..690).contains(&stall), "it stalls in tick {stall}");
    assert!(views[stall - 1].drivetrain.held);
    let last = views.last().unwrap();
    assert!(last.drivetrain.ignition && !last.drivetrain.running);
    assert_eq!(forward_gear(&last.drivetrain), Some(2));
    assert!(at_rest(last));
    assert!((from_start(last) - from_start(&views[690])).abs() < 0.005);
}

/// What a manual's drivetrain was doing in a tick with the input `input`.
fn doing(view: &DrivetrainView, input: &Input, config: &SimConfig) -> &'static str {
    let clutch = config.vehicle.drivetrain.clutch.as_ref().unwrap();
    let passes = input.clutch_fraction() < clutch.bite_range[1];
    if !view.running {
        "stalled"
    } else if view.asked != view.taken {
        "waits for its slot"
    } else if view.held {
        "held"
    } else if passes && forward_gear(view).is_some() {
        "slips"
    } else {
        "turns alone"
    }
}

/// The tick each drive is restored at, and what its drivetrain was doing in the tick before.
const RESTORED: [(&str, &[(usize, &str)]); 4] = [
    ("move-off", &[(120, "slips"), (300, "held")]),
    ("stall", &[(60, "turns alone"), (82, "stalled")]),
    (
        "gears",
        &[(310, "slips"), (452, "waits for its slot"), (700, "held")],
    ),
    (
        "brake-to-stand",
        &[(120, "slips"), (550, "held"), (603, "stalled")],
    ),
];

#[test]
fn each_drive_goes_on_the_same_from_a_restored_snapshot() {
    for (name, restored_at) in RESTORED {
        let (inputs, mut sim) = load(name);
        let mut restored = Vec::new();
        for (tick, input) in inputs.iter().enumerate() {
            if let Some((_, expected)) = restored_at.iter().find(|(at, _)| *at == tick) {
                let view = sim.vehicle();
                let found = doing(&view.drivetrain, &inputs[tick - 1], sim.config());
                assert_eq!(found, *expected, "{name}, tick {tick}");
                let copy = Sim::from_snapshot(&sim.snapshot()).unwrap();
                assert_eq!(copy.vehicle(), view, "{name}, tick {tick}");
                restored.push((tick, copy));
            }
            sim.step(*input);
            for (_, copy) in &mut restored {
                copy.step(*input);
            }
        }
        assert_eq!(restored.len(), restored_at.len(), "{name}");
        for (tick, copy) in restored {
            assert!(
                copy.snapshot() == sim.snapshot(),
                "{name}, restored at tick {tick}"
            );
        }
    }
}

/// A manual's state comes back through a key frame and the inputs after it, and goes on: the drive through the gears is
/// driven on a server, which records it; played from two ticks that are no key frames, in one the clutch slips and in
/// one it holds; taken over at the first; and driven to its end again.
#[test]
fn the_manuals_drive_plays_in_the_replay_and_goes_on_from_a_take_over() {
    let state = |replies: Vec<ServerMessage>| -> StateUpdate {
        match replies.as_slice() {
            [ServerMessage::State(state)] => state.clone(),
            other => panic!("expected one state, got {other:?}"),
        }
    };
    let (inputs, sim) = load("gears");
    let config = sim.config().clone();
    let mut host = Host::new(sim, Mode::Lockstep);
    let frame = |tick: usize| ClientMessage::Input(sim_server::frame(tick as u64, &inputs[tick]));
    let mut hashes = vec![host.sim().state_hash()];
    for (tick, input) in inputs.iter().enumerate() {
        state(host.handle(frame(tick)));
        hashes.push(host.sim().state_hash());
        let found = doing(&host.sim().vehicle().drivetrain, input, &config);
        for (at, expected) in [(310, "slips"), (700, "held")] {
            assert!(tick + 1 != at || found == expected, "tick {at}: it {found}");
        }
    }

    for at in [310, 700] {
        assert_ne!(at as u64 % KEY_FRAME_INTERVAL, 0);
        let epoch = host.epoch();
        let from = Control::PlayFrom {
            tick: at as u64,
            epoch,
        };
        let shown = state(host.handle(ClientMessage::Control(from)));
        assert!(shown.replay.is_some());
        assert_eq!(shown.tick, at as u64);
        assert_eq!(host.sim().state_hash(), hashes[at], "played from tick {at}");
    }
    let taken = Control::TakeOver { tick: 310 };
    let taken = state(host.handle(ClientMessage::Control(taken)));
    assert_eq!((taken.tick, taken.replay), (310, None));
    for tick in 310..inputs.len() {
        state(host.handle(frame(tick)));
    }
    assert_eq!(host.sim().state_hash(), hashes[inputs.len()]);
}

/// The word reaches the simulation through a scenario's file.
#[test]
fn a_scenario_starts_its_drive_with_the_engine_as_it_says() {
    for (line, at_start) in [
        ("engine = \"off\"", EngineAtStart::Off),
        ("engine = \"running\"", EngineAtStart::Running),
        ("", EngineAtStart::Running),
    ] {
        let name = format!("engine-at-the-start-{}.toml", std::process::id());
        let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        std::fs::write(
            &file,
            format!(
                "seed = 1\nvehicle = \"{DATA}/vehicles/sedan.toml\"\nexercise = \"{DATA}/exercises/free.toml\"\n\
                 rules = \"{DATA}/rules/presets/default.toml\"\ntraffic = \"none\"\nticks = 1\nexpect_faults = []\n\
                 expect_finished = false\n{line}\n"
            ),
        )
        .unwrap();
        let loaded = Scenario::load(&file, Path::new(""));
        std::fs::remove_file(&file).unwrap();
        let (scenario, config, road) = loaded.unwrap();
        let mut sim = Sim::new_on(config, scenario.seed, road).unwrap();
        sim.step(Input {
            presses: Presses::DRIVE,
            ..Input::from_fractions(0.0, 1.0, 0.0, false)
        });
        for _ in 0..120 {
            sim.step(Input::from_fractions(1.0, 0.0, 0.0, false));
        }
        let view = sim.vehicle();
        let runs = at_start == EngineAtStart::Running;
        let found = (view.drivetrain.ignition, view.drivetrain.running);
        assert_eq!(found, (runs, runs), "{line:?}");
        assert_eq!(
            view.forward_speed > 1.0,
            runs,
            "{line:?}: {} m/s",
            view.forward_speed
        );
    }
}
