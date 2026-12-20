//! Two side mirrors, no centre mirror. Drive both ways through the real selector and brakes.
use super::*;
use sim_core::{FaultKind, Replay, Selector, Tier, VehicleClass};
use sim_server::scenario::Scenario;

const TRUCK: &str = include_str!("../../../sim-core/tests/vehicles/three-axle.toml");
const CLASSES: [VehicleClass; 3] = [
    VehicleClass::Van,
    VehicleClass::Truck,
    VehicleClass::TractorUnit,
];
const CLEAN: [&str; 2] = ["left_mirror", "right_shoulder"];

fn truck(class: VehicleClass) -> SimConfig {
    let mut vehicle = VehicleParams::from_toml(TRUCK).unwrap();
    vehicle.engine_at_start = Some(sim_core::EngineAtStart::Running);
    vehicle.class = class;
    SimConfig {
        vehicle,
        ..config()
    }
}

// A held mirror, a single shoulder tick, then ahead. The first pair expires long before R.
fn drive(forward: [&str; 2], reverse: [&str; 2]) -> Vec<Input> {
    let scenario = Scenario::parse(&format!(
        r#"
        vehicle = "unit.toml"
        exercise = "free.toml"
        rules = "rules.toml"
        engine = "running"
        seed = 2222
        traffic = "none"
        ticks = 540
        expect_finished = false
        expect_faults = []
        [[input]]
        tick = 0
        brake = 1.0
        press = ["drive"]
        [[input]]
        tick = 5
        brake = 1.0
        look = "{}"
        [[input]]
        tick = 9
        brake = 1.0
        look = "{}"
        [[input]]
        tick = 10
        brake = 1.0
        [[input]]
        tick = 20
        throttle = 0.6
        [[input]]
        tick = 150
        brake = 1.0
        [[input]]
        tick = 395
        press = ["reverse"]
        brake = 1.0
        [[input]]
        tick = 400
        brake = 1.0
        look = "{}"
        [[input]]
        tick = 404
        brake = 1.0
        look = "{}"
        [[input]]
        tick = 405
        brake = 1.0
        [[input]]
        tick = 410
        throttle = 0.6
    "#,
        forward[0], forward[1], reverse[0], reverse[1]
    ))
    .unwrap();
    scenario.inputs()
}

#[track_caller]
fn check_drive(setup: SimConfig, forward: [&str; 2], reverse: [&str; 2], missing: [bool; 2]) {
    let class = setup.vehicle.class;
    let case = format!("{class:?} {forward:?} {reverse:?}");
    let mut sim = Sim::new(setup, 2222).unwrap();
    let mut expected = Vec::new();
    let mut stopped = 0.0;
    for input in drive(forward, reverse) {
        sim.step(input);
        assert_eq!(sim.controls().look, input.look, "{case}");
        match sim.tick() {
            21 | 411 => {
                let v = sim.vehicle();
                let backwards = sim.tick() == 411;
                let (kind, tier) = if backwards {
                    assert_eq!(v.selector, Selector::Reverse, "{case}");
                    assert!(v.forward_speed < -0.005, "{case}");
                    (FaultKind::ObservationReversing, Tier::Red)
                } else {
                    assert_eq!(v.selector, Selector::Drive, "{case}");
                    assert!(v.forward_speed > 0.005, "{case}");
                    (FaultKind::ObservationMovingOff, Tier::Yellow)
                };
                if missing[usize::from(backwards)] {
                    expected.push((kind, tier, 1, sim.tick(), [v.position[0], v.position[2]]));
                }
            }
            395 => {
                stopped = sim.vehicle().position[2];
                assert!(
                    stopped < -0.3 && sim.vehicle().forward_speed.abs() < 0.005,
                    "{case}"
                );
            }
            _ => {}
        }
    }
    assert!(sim.vehicle().position[2] > stopped + 0.3, "{case}");
    let faults: Vec<_> = sim
        .faults()
        .iter()
        .map(|f| (f.kind, f.tier, f.points, f.tick, f.position))
        .collect();
    assert_eq!(faults, expected, "{case}");
}

#[test]
fn a_side_mirror_and_a_shoulder_start_and_reverse_each_class() {
    for class in CLASSES {
        for mirror in ["left_mirror", "right_mirror"] {
            for shoulder in ["left_shoulder", "right_shoulder"] {
                let pair = [mirror, shoulder];
                check_drive(truck(class), pair, pair, [false, false]);
            }
        }
    }
}

#[test]
fn missing_either_group_faults_in_each_class() {
    for class in CLASSES {
        for missed in [
            ["left_mirror", "ahead"],
            ["ahead", "right_shoulder"],
            ["ahead", "ahead"],
        ] {
            check_drive(truck(class), missed, CLEAN, [true, false]);
            check_drive(truck(class), CLEAN, missed, [false, true]);
        }
    }
}

fn mixed(override_van: bool) -> SimConfig {
    let mut setup = truck(VehicleClass::Van);
    let o = &mut setup.rules.observation;
    let groups = vec![
        vec![Look::CentreMirror, Look::LeftMirror],
        vec![Look::LeftShoulder, Look::RightShoulder],
    ];
    if override_van {
        let van = o.van.as_mut().unwrap();
        van.moving_off = groups.clone();
        van.reversing = groups;
    } else {
        o.van = None;
        o.truck = None;
        o.tractor_unit = None;
        o.moving_off = groups.clone();
        o.reversing = groups;
    }
    setup
}

#[test]
fn an_absent_mirror_earns_no_credit() {
    let setup = mixed(false);
    for config in [setup.clone(), mixed(true)] {
        let sim = Sim::new(config.clone(), 2222).unwrap();
        use Look::{LeftMirror, LeftShoulder, RightMirror, RightShoulder};
        let both = vec![vec![LeftMirror], vec![LeftShoulder, RightShoulder]];
        let left = vec![vec![LeftMirror]];
        let right = vec![vec![RightMirror]];
        let expected = [both.clone(), both, left.clone(), right.clone(), left, right];
        assert_eq!(
            sim_core::Manoeuvre::ALL.map(|m| sim.observation_groups(m)),
            expected
        );
        for (mirror, misses) in [
            ("centre_mirror", true),
            ("left_mirror", false),
            ("right_mirror", true),
        ] {
            let pair = [mirror, "right_shoulder"];
            check_drive(config.clone(), pair, pair, [misses; 2]);
        }
    }
    let mut fitted = setup;
    fitted.vehicle = config().vehicle;
    fitted.vehicle.class = VehicleClass::Van;
    let centre = ["centre_mirror", "left_shoulder"];
    check_drive(fitted, centre, centre, [false; 2]);
}

#[test]
fn class_checks_survive_a_replay_and_take_over() {
    let setup = mixed(true);
    let host = || Host::new(Sim::new(setup.clone(), 2222).unwrap(), Mode::Lockstep);
    let mut live = host();
    let inputs = drive(["centre_mirror", "left_shoulder"], CLEAN);
    let mut checkpoints = Vec::new();
    // Reset and repeat so the second set of looks spans another key frame.
    for i in 0..2 {
        if i == 1 {
            single_state(control(&mut live, Control::Reset));
        }
        for input in &inputs {
            let tick = live.sim().tick();
            let sent = sim_server::frame(tick, input);
            let state = single_state(live.handle(ClientMessage::Input(sent)));
            assert_eq!(state.tick, tick + 1);
            assert_eq!(state.controls.look, sent.look);
            assert_eq!(live.sim().controls().look, input.look);
            if [10, 300, 550, 900].contains(&state.tick) {
                checkpoints.push((
                    state.tick,
                    checkpoint_bytes(control(&mut live, Control::Snapshot)),
                    live.sim().snapshot(),
                ));
            }
        }
        let faults = live.sim().faults();
        assert_eq!(faults.len(), 1);
        assert_eq!(
            (faults[0].kind, faults[0].tick),
            (FaultKind::ObservationMovingOff, i * 540 + 21)
        );
    }
    let bytes = replay_bytes(control(&mut live, Control::GetReplay));
    let replay = Replay::from_bytes(&bytes).unwrap();
    let mut player = host();
    single_state(control(&mut player, Control::PlayReplay(bytes.clone())));
    for tick in 0..1080 {
        let mut input = inputs[tick as usize % 540];
        input.reset = tick == 540;
        assert_eq!(replay.input_at(tick), Some(input));
        let shown = single_state(player.handle(frame(tick, &other_input(tick))));
        assert_eq!(shown.controls.look, sim_server::frame(tick, &input).look);
    }
    assert_eq!(player.sim().snapshot(), live.sim().snapshot());
    for (tick, checkpoint, snapshot) in checkpoints {
        let mut restored = host();
        single_state(control(&mut restored, Control::Restore(checkpoint)));
        let mut player = host();
        single_state(control(&mut player, Control::PlayReplay(bytes.clone())));
        single_state(control(&mut player, Control::TakeOver { tick }));
        for mut continued in [player, restored] {
            assert_eq!(continued.sim().snapshot(), snapshot);
            for t in tick..1080 {
                if t == 540 {
                    single_state(control(&mut continued, Control::Reset));
                }
                single_state(continued.handle(frame(t, &inputs[t as usize % 540])));
                if t == 149 || t == 689 {
                    assert_eq!(
                        continued.sim().faults()[0].kind,
                        FaultKind::ObservationMovingOff
                    );
                }
            }
            assert_eq!(continued.sim().snapshot(), live.sim().snapshot());
        }
    }
}

#[test]
fn a_look_replaced_before_a_tick_earns_nothing() {
    let mut host = Host::new(
        Sim::new(truck(VehicleClass::Van), 2222).unwrap(),
        Mode::RealTime,
    );
    assert!(host.advance_to(Duration::ZERO).is_empty());
    for (t, input) in drive(["ahead", "left_shoulder"], CLEAN).iter().enumerate() {
        let tick = t as u64;
        if t == 5 {
            let check = Input {
                look: Look::LeftMirror,
                ..*input
            };
            assert!(host.handle(frame(tick, &check)).is_empty());
        }
        assert!(host.handle(frame(tick, input)).is_empty());
        single_state(host.advance_to(Duration::from_nanos(
            ((tick + 1) * 1_000_000_000).div_ceil(60),
        )));
    }
    assert_eq!(host.sim().faults().len(), 1, "{:?}", host.sim().faults());
    assert_eq!(host.sim().faults()[0].kind, FaultKind::ObservationMovingOff);
    let replay = Replay::from_bytes(&replay_bytes(control(&mut host, Control::GetReplay))).unwrap();
    assert_eq!(replay.input_at(5).unwrap().look, Look::Ahead);
}

#[test]
fn the_saved_preset_includes_unused_class_tables() {
    let ours = config();
    let mut other = ours.clone();
    let truck = other.rules.observation.truck.as_mut().unwrap();
    truck.turning_right = vec![vec![Look::RightShoulder]];
    assert_eq!(ours.rules.id(), other.rules.id());
    refuses_both(&ours, other, &["holding other values"]);
}
