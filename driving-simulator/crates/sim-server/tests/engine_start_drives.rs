//! Starting from the key in the four recorded drives. Ticks here are input ticks, numbered from zero.

use sim_core::{Gear, Input, Sim, VehicleView};
use sim_protocol::{
    ClientMessage, EnginePhase, Event, ServerMessage, StarterRefusal, decode, encode,
};
use sim_server::scenario::Scenario;
use sim_server::{Host, Mode};
use std::path::Path;

/// Compare the direct run with the server and its encoded state at every tick. Also resume either side
/// of every change of phase, including preheat expiry while the starter is still turning.
fn drive(name: &str, fires: &[usize], refusals: &[usize]) -> Vec<VehicleView> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../../data/scenarios/engine-{name}.toml"));
    let (scenario, config, road) = Scenario::load(&path, Path::new("")).unwrap();
    let mut sim = Sim::new_on(config.clone(), scenario.seed, road.clone()).unwrap();
    let mut host = Host::new(
        Sim::new_on(config, scenario.seed, road).unwrap(),
        Mode::Lockstep,
    );
    let inputs = scenario.inputs();
    let mut views = Vec::new();
    let mut saves = vec![sim.snapshot()];
    let mut starts = Vec::new();
    for (tick, &input) in inputs.iter().enumerate() {
        let frame = ClientMessage::Input(sim_server::frame(tick as u64, &input));
        let replies = host.handle_bytes(&encode(&frame));
        assert_eq!(replies.len(), 1);
        let ServerMessage::State(state) = decode(&encode(&replies[0])).unwrap() else {
            panic!("expected state at {tick}")
        };
        sim.step(input);
        let view = sim.vehicle();
        let d = view.drivetrain;
        let phase = match (d.running, d.turning) {
            (false, false) => EnginePhase::Stopped,
            (false, true) => EnginePhase::Turning,
            (true, false) => EnginePhase::Running,
            (true, true) => panic!("running on the starter at {tick}"),
        };
        assert_eq!(state.tick, sim.tick());
        assert_eq!(state.drivetrain.engine, phase, "{name} tick {tick}");
        assert_eq!(state.drivetrain.ignition, d.ignition);
        let lit = d.ignition && !d.running;
        let lamps = state.drivetrain.lamps;
        assert_eq!([lamps.battery, lamps.oil, lamps.engine], [lit; 3]);
        assert_eq!([d.lamps.battery, d.lamps.oil, d.lamps.engine], [lit; 3]);
        assert_eq!(lamps.wait, d.lamps.wait);
        let was_running = views
            .last()
            .is_some_and(|v: &VehicleView| v.drivetrain.running);
        let expected = if d.running && !was_running {
            starts.push(tick);
            Some(Event::EngineStarted)
        } else if refusals.contains(&tick) {
            Some(Event::StarterRefused(StarterRefusal::Clutch))
        } else {
            None
        };
        let mut events = state
            .events
            .iter()
            .filter(|e| matches!(e, Event::EngineStarted | Event::StarterRefused(_)));
        assert_eq!(events.next(), expected.as_ref(), "{name} tick {tick}");
        assert!(events.next().is_none());
        let bytes = sim.snapshot();
        assert!(host.sim().snapshot() == bytes, "{name} tick {tick}");
        saves.push(bytes);
        views.push(view);
    }
    assert_eq!(starts, fires, "{name} firing ticks");
    assert!(sim.faults().is_empty());
    assert_eq!(sim.attempt().finished_at, None);
    resume_starts(&inputs, &saves, &views);
    views
}

fn resume_starts(inputs: &[Input], saves: &[Vec<u8>], views: &[VehicleView]) {
    let phase = |v: &VehicleView| {
        let d = v.drivetrain;
        (d.ignition, d.turning, d.running, d.lamps)
    };
    let mut restored = Sim::from_snapshot(&saves[0]).unwrap();
    for (tick, pair) in views.windows(2).enumerate() {
        if phase(&pair[0]) == phase(&pair[1]) {
            continue;
        }
        // pair[1] follows input tick + 1 and is saved at index tick + 2.
        for at in tick + 1..=tick + 3 {
            let mut copy = Sim::from_snapshot(&saves[at]).unwrap();
            restored.restore(&saves[at]).unwrap();
            assert!(copy.snapshot() == saves[at] && restored.snapshot() == saves[at]);
            for i in at..inputs.len() {
                copy.step(inputs[i]);
                restored.step(inputs[i]);
                // The bytes include pose, drivetrain, events and the fault history.
                assert!(
                    copy.snapshot() == saves[i + 1] && restored.snapshot() == saves[i + 1],
                    "resumed at {at}, tick {i}"
                );
            }
        }
    }
}

/// Each interval ends at the firing tick, which already shows a running engine.
fn phases(views: &[VehicleView], turns: &[(usize, usize)], waits: &[(usize, usize)]) {
    for (tick, v) in views.iter().enumerate() {
        let d = v.drivetrain;
        let within =
            |ranges: &[(usize, usize)]| ranges.iter().any(|&(from, to)| (from..to).contains(&tick));
        assert_eq!(d.turning, within(turns), "starter at {tick}");
        assert_eq!(d.lamps.wait, within(waits), "wait lamp at {tick}");
        if d.taken.is_none() || (!d.running && !d.turning) {
            assert_eq!(d.engine_speed, 0.0);
        } else if d.turning {
            assert_eq!(d.engine_speed, 250.0 * (std::f32::consts::TAU / 60.0));
        } else {
            assert!(d.engine_speed >= 400.0 * (std::f32::consts::TAU / 60.0));
        }
    }
}

fn stands(v: &VehicleView) -> bool {
    v.forward_speed.abs() < 0.005 && v.position[0].abs() < 0.005 && v.position[2].abs() < 0.005
}

#[test]
fn engine_start_in_park_then_drive() {
    let views = drive("start", &[107], &[]);
    phases(&views, &[(60, 107)], &[]);
    assert!(views[..200].iter().all(stands));
    assert!(views[379].forward_speed > 2.0);
    assert!(views[599].position[2] < -5.0);
}

#[test]
fn engine_refused_in_gear_until_the_clutch_is_down() {
    let views = drive("refused-in-gear", &[419], &[240]);
    phases(&views, &[(360, 419)], &[(30, 210)]);
    assert!(views.iter().all(stands));
    assert!(
        views
            .iter()
            .all(|v| v.drivetrain.taken == Some(Gear::Forward(1)))
    );
}

#[test]
fn engine_wait_lamp_changes_the_duration() {
    let views = drive("wait-lamp", &[239, 689], &[]);
    phases(&views, &[(60, 239), (630, 689)], &[(30, 210), (420, 600)]);
    assert!(views.iter().all(stands));
    assert!(views[360..420].iter().all(|v| !v.drivetrain.ignition));
}

#[test]
fn engine_stall_and_start_without_switching_off() {
    let views = drive("stall-and-start", &[299, 569], &[]);
    phases(&views, &[(240, 299), (510, 569)], &[(30, 210)]);
    assert!(views[30..].iter().all(|v| v.drivetrain.ignition));
    assert!(
        views[330..]
            .iter()
            .all(|v| v.drivetrain.taken == Some(Gear::Forward(1)))
    );
    let stall = (410..420).find(|&t| !views[t].drivetrain.running).unwrap();
    assert!(views[stall..569].iter().all(|v| !v.drivetrain.running));
    assert!(views[569..].iter().all(|v| v.drivetrain.running));
}
