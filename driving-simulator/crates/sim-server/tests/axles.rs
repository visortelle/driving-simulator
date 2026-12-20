//! A vehicle of three axles through the server: the welcome says each axle's wheel size, place and tyres and every
//! state has all six wheels, and a recording of a vehicle on other wheels or drawn otherwise, which the client would
//! draw wrongly, is refused.

use sim_core::{Exercise, Input, Rules, Sim, SimConfig, VehicleParams};
use sim_protocol::{ClientMessage, Control, PROTOCOL_VERSION, ServerMessage};
use sim_server::{Host, Mode};

#[path = "../../sim-core/tests/common/shoulders.rs"]
mod shoulders;

const SEDAN: &str = include_str!("../../../data/vehicles/sedan.toml");
const THREE_AXLES: &str = include_str!("../../sim-core/tests/vehicles/three-axle.toml");

fn three_axles() -> VehicleParams {
    VehicleParams::from_toml(THREE_AXLES).unwrap()
}

/// A lockstep host whose simulation drives `vehicle` freely.
fn host(vehicle: VehicleParams) -> Host {
    host_with(vehicle, shoulders::rules())
}

fn host_with(vehicle: VehicleParams, rules: Rules) -> Host {
    let config = SimConfig {
        vehicle,
        exercise: Exercise::from_toml(include_str!("../../../data/exercises/free.toml")).unwrap(),
        rules,
        world: None,
    };
    Host::new(Sim::new(config, 1).unwrap(), Mode::Lockstep)
}

fn control(host: &mut Host, control: Control) -> Vec<ServerMessage> {
    host.handle(ClientMessage::Control(control))
}

/// What a client could offer a host later: the replay of 30 ticks of `vehicle`, and the checkpoint at their end.
fn recorded(vehicle: VehicleParams) -> [Control; 2] {
    let mut host = host(vehicle);
    for tick in 0..30 {
        host.handle(ClientMessage::Input(sim_server::frame(
            tick,
            &Input::default(),
        )));
    }
    let replay = match control(&mut host, Control::GetReplay).as_slice() {
        [ServerMessage::Replay { bytes, .. }] => Control::PlayReplay(bytes.clone()),
        other => panic!("expected the replay, got {other:?}"),
    };
    let checkpoint = match control(&mut host, Control::Snapshot).as_slice() {
        [ServerMessage::Snapshot { bytes, .. }] => Control::Restore(bytes.clone()),
        other => panic!("expected a checkpoint, got {other:?}"),
    };
    [replay, checkpoint]
}

#[test]
fn the_welcome_gives_each_axles_wheels_and_a_state_every_wheel() {
    let mut host = host(three_axles());
    let hello = ClientMessage::Hello {
        protocol_version: PROTOCOL_VERSION,
        build_id: "test".to_string(),
    };
    let replies = host.handle(hello);
    let [ServerMessage::Welcome(welcome)] = replies.as_slice() else {
        panic!("{replies:?}")
    };
    // Each axle's tyre and track, and its middle at rest: one tyre a wheel on the first two axles and two on the
    // third, either side of its wheel's middle (`sim-core/tests/drawn.rs` has these numbers from the file).
    let axles = &welcome.vehicle.axles;
    let sizes: Vec<[f32; 3]> = axles
        .iter()
        .map(|axle| [axle.wheel_radius, axle.wheel_width, axle.track])
        .collect();
    assert_eq!(
        sizes,
        [[0.48, 0.30, 2.00], [0.46, 0.28, 1.96], [0.50, 0.32, 1.80]]
    );
    let near = |found: &[f32], expected: &[f32]| {
        found.len() == expected.len()
            && found
                .iter()
                .zip(expected)
                .all(|(f, e)| (f - e).abs() < 1e-5)
    };
    let places = [[0.0, -0.52, -2.87], [0.0, -0.54, -1.27], [0.0, -0.50, 2.53]];
    let tyres = [vec![0.0], vec![0.0], vec![-0.184, 0.184]];
    for ((axle, place), tyres) in axles.iter().zip(places).zip(tyres) {
        assert!(
            near(&axle.center, &place) && near(&axle.tyres, &tyres),
            "{axle:?}"
        );
    }

    let turn = Input::from_fractions(0.0, 1.0, 1.0, false);
    let replies = host.handle(ClientMessage::Input(sim_server::frame(0, &turn)));
    let [ServerMessage::State(state)] = replies.as_slice() else {
        panic!("{replies:?}")
    };
    // Axle by axle from the front, left then right.
    let wheels = &state.wheels;
    assert_eq!(wheels.len(), 6);
    let side = |wheel: usize| wheels[wheel].center[0];
    assert!((0..6).all(|wheel| (side(wheel) < 0.0) == (wheel % 2 == 0)));
    assert!(wheels[0].center[2] < wheels[2].center[2] && wheels[2].center[2] < wheels[4].center[2]);
    assert!(wheels[1].steer > 0.0);
    assert!(wheels[3].steer > 0.0 && wheels[3].steer < wheels[1].steer);
    assert_eq!(wheels[5].steer, 0.0);
}

#[test]
fn a_replay_or_checkpoint_of_a_vehicle_on_other_wheels_is_refused() {
    let mut radius = three_axles();
    radius.axle[2].radius_m = 0.52;
    let mut width = three_axles();
    width.axle[2].width_m = 0.36;
    let mut ours = host(three_axles());
    let before = ours.sim().snapshot();
    for (what, other) in [
        ("the sedan", VehicleParams::from_toml(SEDAN).unwrap()),
        ("its last axle's wheels larger", radius),
        ("its last axle's wheels wider", width),
    ] {
        for offered in recorded(other) {
            let replies = control(&mut ours, offered);
            assert!(
                matches!(replies.as_slice(), [ServerMessage::Declined { reason, .. }] if reason.contains("dimensions")),
                "{what}: {replies:?}"
            );
            assert_eq!(ours.sim().snapshot(), before, "{what}");
        }
    }

    // With the same wheels and body and another engine it is taken: only the drawing needs the same size.
    let mut stronger = three_axles();
    stronger.variant[0].drivetrain.max_power_kw = 180.0;
    let stronger = stronger.with_variant("standard").unwrap();
    for offered in recorded(stronger) {
        let replies = control(&mut ours, offered);
        assert_eq!(ours.sim().config().vehicle.drivetrain.max_power_kw, 180.0);
        assert!(
            matches!(replies.as_slice(), [ServerMessage::State(state)] if state.wheels.len() == 6),
            "{replies:?}"
        );
    }
}

/// The client builds the vehicle's model once, from the welcome's description (T-2209), so a recording of a vehicle
/// drawn otherwise in any one thing is refused, and the drive goes on; with another engine it is still taken.
#[test]
fn a_replay_or_checkpoint_of_a_vehicle_drawn_otherwise_is_refused() {
    type Edit = fn(&mut VehicleParams);
    let others: [(&str, Edit); 6] = [
        ("one part's corner", |vehicle| {
            vehicle.draw[1].to_m[1] -= 0.05
        }),
        ("one inset", |vehicle| vehicle.draw[2].inset_front_m = 0.40),
        ("a lamp's height", |vehicle| {
            vehicle.lamps.as_mut().unwrap().rear_m += 0.05;
        }),
        ("the eye", |vehicle| {
            vehicle.cab.as_mut().unwrap().eye_m[1] += 0.05;
        }),
        ("the third axle on single tyres", |vehicle| {
            vehicle.axle[2].tyres = vehicle.axle[0].tyres;
        }),
        ("no drawing, so drawn as its outline's box", |vehicle| {
            vehicle.draw.clear();
            vehicle.lamps = None;
            vehicle.cab = None;
        }),
    ];
    let mut ours = host(three_axles());
    let before = ours.sim().snapshot();
    for (what, edit) in others {
        let mut other = three_axles();
        edit(&mut other);
        assert_ne!(other, three_axles(), "{what}");
        for offered in recorded(other) {
            let replies = control(&mut ours, offered);
            assert!(
                matches!(replies.as_slice(), [ServerMessage::Declined { reason, .. }] if reason.contains("dimensions")),
                "{what}: {replies:?}"
            );
            assert_eq!(ours.sim().snapshot(), before, "{what}");
        }
    }

    let mut stronger = three_axles();
    stronger.variant[0].drivetrain.max_power_kw = 180.0;
    let stronger = stronger.with_variant("standard").unwrap();
    for offered in recorded(stronger) {
        let replies = control(&mut ours, offered);
        assert_eq!(ours.sim().config().vehicle.drivetrain.max_power_kw, 180.0);
        assert!(
            matches!(replies.as_slice(), [ServerMessage::State(state)] if state.wheels.len() == 6),
            "{replies:?}"
        );
    }
}

/// Keep the entire state message including its tag and epoch. Only the protocol prefix
/// differs across a change to the welcome.
fn state_payloads(vehicle: VehicleParams) -> Vec<Vec<u8>> {
    let mut server = host_with(
        vehicle,
        Rules::from_toml(include_str!("../../../data/rules/presets/default.toml")).unwrap(),
    );
    std::iter::once(sim_core::Look::Ahead)
        .chain(sim_core::Look::AWAY)
        .enumerate()
        .map(|(tick, look)| {
            let input = Input {
                look,
                ..Input::default()
            };
            let replies =
                server.handle(ClientMessage::Input(sim_server::frame(tick as u64, &input)));
            let [ServerMessage::State(state)] = replies.as_slice() else {
                panic!("expected state for {look:?}")
            };
            assert_eq!((state.tick, state.epoch), (tick as u64 + 1, 0));
            let bytes = sim_protocol::encode(&replies[0]);
            let (version, payload) = postcard::take_from_bytes::<u16>(&bytes).unwrap();
            assert_eq!(version, PROTOCOL_VERSION);
            payload.to_vec()
        })
        .collect()
}

#[test]
#[ignore = "compare encoded state messages across builds with --nocapture"]
fn state_update_bytes() {
    println!(
        "build {} protocol {PROTOCOL_VERSION}",
        sim_core::SIM_BUILD_ID
    );
    for payload in state_payloads(VehicleParams::from_toml(SEDAN).unwrap()) {
        println!("payload {} {payload:02x?}", payload.len());
    }
}

#[test]
#[ignore = "measure the starting lamps and events on the wire with --nocapture"]
fn state_update_bytes_during_a_start() {
    use sim_protocol::{EnginePhase, Event, StarterRefusal};
    let mut vehicle = VehicleParams::from_toml(SEDAN).unwrap();
    vehicle.engine_at_start = Some(sim_core::EngineAtStart::Off);
    let mut server = host(vehicle);
    for tick in 0..=50 {
        let input = Input {
            starter: tick != 0,
            presses: if tick == 2 {
                sim_core::Presses::IGNITION
            } else {
                sim_core::Presses::NONE
            },
            ..Input::default()
        };
        let mut replies = server.handle(ClientMessage::Input(sim_server::frame(tick, &input)));
        let [ServerMessage::State(state)] = replies.as_mut_slice() else {
            panic!("expected a state at tick {tick}")
        };
        let (what, phase, events) = match tick {
            0 => ("off", EnginePhase::Stopped, vec![]),
            1 => (
                "refused",
                EnginePhase::Stopped,
                vec![Event::StarterRefused(StarterRefusal::IgnitionOff)],
            ),
            2 => ("turning", EnginePhase::Turning, vec![]),
            49 => ("firing", EnginePhase::Running, vec![Event::EngineStarted]),
            50 => ("running", EnginePhase::Running, vec![]),
            _ => continue,
        };
        assert_eq!(state.drivetrain.engine, phase);
        assert_eq!(state.events, events);
        assert!(state.vehicles_near.is_empty());
        let fixed = postcard::to_stdvec(&state.drivetrain).unwrap().len();
        let total = sim_protocol::encode(&ServerMessage::State(state.clone())).len();
        state.events.clear();
        let extra = total - sim_protocol::encode(&replies[0]).len();
        println!(
            "{what}: {total} bytes including {fixed} for the drivetrain and {extra} for events"
        );
    }
}

#[test]
fn the_hello_before_the_cab_is_refused() {
    old_hello(13);
}

#[test]
fn the_hello_before_the_starter_is_refused() {
    old_hello(14);
}

fn old_hello(protocol_version: u16) {
    let mut server = host(three_axles());
    let hello = ClientMessage::Hello {
        protocol_version,
        build_id: "previous".into(),
    };
    let replies = server.handle_bytes(&sim_protocol::encode(&hello));
    assert_eq!(
        replies,
        [ServerMessage::Refused {
            reason: format!("client speaks protocol {protocol_version}, server speaks 15"),
            epoch: 0,
        }]
    );
}

fn welcome(vehicle: VehicleParams) -> sim_protocol::VehicleInfo {
    let hello = ClientMessage::Hello {
        protocol_version: PROTOCOL_VERSION,
        build_id: "test".into(),
    };
    let replies = host(vehicle).handle_bytes(&sim_protocol::encode(&hello));
    let [reply] = replies.as_slice() else {
        panic!("expected one welcome")
    };
    let decoded = sim_protocol::decode(&sim_protocol::encode(reply)).unwrap();
    assert_eq!(reply, &decoded);
    let ServerMessage::Welcome(welcome) = decoded else {
        panic!("expected a welcome")
    };
    assert_eq!(welcome.protocol_version, PROTOCOL_VERSION);
    welcome.vehicle
}

#[test]
fn class_and_mirrors_travel_once_in_the_welcome() {
    let sedan = VehicleParams::from_toml(SEDAN).unwrap();
    let description = welcome(sedan.clone());
    let payloads = state_payloads(sedan.clone());
    let mut van = sedan.clone();
    van.class = sim_core::VehicleClass::Van;
    assert_ne!(
        description,
        welcome(van.clone()),
        "class absent from welcome"
    );
    assert_eq!(payloads, state_payloads(van));
    let mut other = sedan;
    other.cab.as_mut().unwrap().mirror[0].width_m += 0.01;
    assert_ne!(
        description,
        welcome(other.clone()),
        "mirrors absent from welcome"
    );
    assert_eq!(payloads, state_payloads(other));
}

#[test]
fn the_two_side_mirrors_do_not_make_a_tractor_a_truck() {
    let mut tractor = three_axles();
    tractor.class = sim_core::VehicleClass::TractorUnit;
    let mut ours = host(three_axles());
    control(&mut ours, Control::Reset);
    let before = ours.sim().snapshot();
    for offered in recorded(tractor) {
        let expected = offered.change().unwrap();
        let replies = control(&mut ours, offered);
        assert!(
            matches!(replies.as_slice(), [ServerMessage::Declined { change, reason, epoch: 1 }]
            if *change == expected && reason.contains("class") && !reason.contains("dimensions") && !reason.contains("mirrors"))
        );
        assert_eq!(ours.sim().snapshot(), before);
        assert_eq!(ours.epoch(), 1);
    }
}

#[test]
fn the_welcome_carries_all_four_classes_and_only_the_fitted_mirrors() {
    use sim_core::VehicleClass as Class;
    use sim_protocol::{Look::*, VehicleClass as Wire};
    let sedan = VehicleParams::from_toml(SEDAN).unwrap();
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
    let near = |a: [f32; 3], b: [f32; 3]| (0..3).all(|i| (a[i] - b[i]).abs() < 1e-5);
    for (class, wire) in [
        (Class::Car, Wire::Car),
        (Class::Van, Wire::Van),
        (Class::Truck, Wire::Truck),
        (Class::TractorUnit, Wire::TractorUnit),
    ] {
        for (mut vehicle, eye, expected) in [
            (sedan.clone(), [-0.37, 0.62, 0.55], &car[..]),
            (three_axles(), [-0.55, 1.30, -3.17], &truck[..]),
        ] {
            vehicle.class = class;
            for count in 0..=expected.len() {
                let mut v = vehicle.clone();
                v.cab.as_mut().unwrap().mirror.truncate(count);
                let info = welcome(v);
                assert_eq!(info.class, wire);
                assert!(near(info.eye, eye));
                assert_eq!(info.cab.mirrors.len(), count);
                for (m, &(look, center, normal, width, height)) in
                    info.cab.mirrors.iter().zip(expected)
                {
                    assert!(near(m.center, center));
                    assert_eq!(
                        (m.look, m.normal, m.width, m.height),
                        (look, normal, width, height)
                    );
                }
            }
        }
    }
}
