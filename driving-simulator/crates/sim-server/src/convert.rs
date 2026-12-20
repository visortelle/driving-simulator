//! Translation between sim-core's types and the wire types of sim-protocol, so neither crate depends on the
//! other.

use std::cmp::Ordering;

use sim_core::{
    Exercise, Goal, Input, Presses, Rect, Replay, Sim, SimConfig, TrafficView, VehicleParams,
};
use sim_protocol::{
    AxleInfo, CabInfo, ControlsState, DrivetrainState, EngineLamps, EnginePhase, Event,
    ExerciseInfo, ExerciseState, Fault, Indicator, InputFrame, LampInfo, LampKind, Lever, Light,
    Lights, Look, MirrorInfo, NearVehicle, PartInfo, PartRole, ReplayProgress, RouteProgress,
    Selector, StarterRefusal, StateUpdate, Tier, VehicleClass, VehicleInfo, VehicleKind,
    WheelState, Wipers, presses,
};

/// Each wire bit of `InputFrame::presses` and the press it stands for.
const PRESS_BITS: [(u32, Presses); 17] = [
    (presses::INDICATE_LEFT, Presses::INDICATE_LEFT),
    (presses::INDICATE_RIGHT, Presses::INDICATE_RIGHT),
    (presses::HAZARD, Presses::HAZARD),
    (presses::LIGHTS, Presses::LIGHTS),
    (presses::WIPERS, Presses::WIPERS),
    (presses::PARK, Presses::PARK),
    (presses::REVERSE, Presses::REVERSE),
    (presses::NEUTRAL, Presses::NEUTRAL),
    (presses::DRIVE, Presses::DRIVE),
    (presses::GEAR_UP, Presses::GEAR_UP),
    (presses::GEAR_DOWN, Presses::GEAR_DOWN),
    (presses::RANGE, Presses::RANGE),
    (presses::SPLIT, Presses::SPLIT),
    (presses::IGNITION, Presses::IGNITION),
    (presses::COUPLING, Presses::COUPLING),
    (presses::SUPPORTS, Presses::SUPPORTS),
    (presses::LIFT_AXLE, Presses::LIFT_AXLE),
];

/// Each wire look and the simulation's.
const LOOKS: [(Look, sim_core::Look); 6] = [
    (Look::Ahead, sim_core::Look::Ahead),
    (Look::LeftShoulder, sim_core::Look::LeftShoulder),
    (Look::LeftMirror, sim_core::Look::LeftMirror),
    (Look::CentreMirror, sim_core::Look::CentreMirror),
    (Look::RightMirror, sim_core::Look::RightMirror),
    (Look::RightShoulder, sim_core::Look::RightShoulder),
];

/// The frame's controls as the simulation's input; bits no press stands for are ignored.
pub fn input(frame: &InputFrame) -> Input {
    let presses = PRESS_BITS
        .iter()
        .filter(|(bit, _)| frame.presses & bit != 0)
        .fold(Presses::NONE, |all, (_, press)| all.with(*press));
    let look = LOOKS
        .iter()
        .find(|(wire, _)| *wire == frame.look)
        .map_or(sim_core::Look::Ahead, |(_, look)| *look);
    Input {
        throttle: frame.throttle,
        brake: frame.brake,
        clutch: frame.clutch,
        steer: frame.steer,
        steer_from_wheel: frame.steer_from_wheel,
        handbrake: frame.handbrake,
        horn: frame.horn,
        starter: frame.starter,
        lever: sim_lever(frame.lever),
        tipping_up: frame.tipping_up,
        tipping_down: frame.tipping_down,
        look,
        presses,
        reset: false,
    }
}

fn wire_look(look: sim_core::Look) -> Look {
    LOOKS
        .iter()
        .find(|(_, core)| *core == look)
        .map_or(Look::Ahead, |(wire, _)| *wire)
}

pub fn frame(tick: u64, input: &Input) -> InputFrame {
    let presses = PRESS_BITS
        .iter()
        .filter(|(_, press)| input.presses.contains(*press))
        .fold(0, |all, (bit, _)| all | bit);
    let look = wire_look(input.look);
    InputFrame {
        tick,
        throttle: input.throttle,
        brake: input.brake,
        clutch: input.clutch,
        steer: input.steer,
        steer_from_wheel: input.steer_from_wheel,
        handbrake: input.handbrake,
        horn: input.horn,
        starter: input.starter,
        lever: wire_lever(input.lever),
        tipping_up: input.tipping_up,
        tipping_down: input.tipping_down,
        look,
        presses,
    }
}

/// The lever's level from the wire. Both directions name every level, so a level added on either side does not
/// compile until the other places it.
fn sim_lever(lever: Lever) -> sim_core::Lever {
    match lever {
        Lever::None => sim_core::Lever::None,
        Lever::Neutral => sim_core::Lever::Neutral,
        Lever::Slot1 => sim_core::Lever::Slot1,
        Lever::Slot2 => sim_core::Lever::Slot2,
        Lever::Slot3 => sim_core::Lever::Slot3,
        Lever::Slot4 => sim_core::Lever::Slot4,
        Lever::Slot5 => sim_core::Lever::Slot5,
        Lever::Slot6 => sim_core::Lever::Slot6,
        Lever::Slot7 => sim_core::Lever::Slot7,
        Lever::Slot8 => sim_core::Lever::Slot8,
        Lever::Reverse => sim_core::Lever::Reverse,
    }
}

fn wire_lever(lever: sim_core::Lever) -> Lever {
    match lever {
        sim_core::Lever::None => Lever::None,
        sim_core::Lever::Neutral => Lever::Neutral,
        sim_core::Lever::Slot1 => Lever::Slot1,
        sim_core::Lever::Slot2 => Lever::Slot2,
        sim_core::Lever::Slot3 => Lever::Slot3,
        sim_core::Lever::Slot4 => Lever::Slot4,
        sim_core::Lever::Slot5 => Lever::Slot5,
        sim_core::Lever::Slot6 => Lever::Slot6,
        sim_core::Lever::Slot7 => Lever::Slot7,
        sim_core::Lever::Slot8 => Lever::Slot8,
        sim_core::Lever::Reverse => Lever::Reverse,
    }
}

/// The state for drawing; `playing` is the replay being played, if any. The epoch is the connection's, not the
/// simulation's: 0 here, and the host fills it in.
pub fn state_update(sim: &Sim, playing: Option<&Replay>) -> StateUpdate {
    let view = sim.vehicle();
    let engine = view.drivetrain;
    let controls = sim.controls();
    StateUpdate {
        tick: sim.tick(),
        position: view.position,
        rotation: view.rotation,
        speed_kmh: view.forward_speed * 3.6,
        selector: selector(view.selector),
        drivetrain: DrivetrainState {
            ignition: engine.ignition,
            engine: if engine.running {
                EnginePhase::Running
            } else if engine.turning {
                EnginePhase::Turning
            } else {
                EnginePhase::Stopped
            },
            lamps: EngineLamps {
                battery: engine.lamps.battery,
                oil: engine.lamps.oil,
                engine: engine.lamps.engine,
                wait: engine.lamps.wait,
            },
        },
        controls: ControlsState {
            indicator: match controls.indicator {
                sim_core::Indicator::Off => Indicator::Off,
                sim_core::Indicator::Left => Indicator::Left,
                sim_core::Indicator::Right => Indicator::Right,
            },
            hazard: controls.hazard,
            flash_on: controls.flash_on,
            lights: match controls.lights {
                sim_core::Lights::Off => Lights::Off,
                sim_core::Lights::Dipped => Lights::Dipped,
                sim_core::Lights::Main => Lights::Main,
            },
            wipers: match controls.wipers {
                sim_core::Wipers::Off => Wipers::Off,
                sim_core::Wipers::Slow => Wipers::Slow,
                sim_core::Wipers::Fast => Wipers::Fast,
            },
            horn: controls.horn,
            look: wire_look(controls.look),
            brake_lamps: view.brake_lamps,
            handbrake: view.handbrake,
        },
        wheels: view
            .wheels
            .iter()
            .map(|wheel| WheelState {
                center: wheel.center,
                steer: wheel.steer,
                spin: wheel.spin,
                in_contact: wheel.in_contact,
            })
            .collect(),
        events: sim.events().iter().map(event).collect(),
        replay: playing.map(|replay| ReplayProgress {
            start_tick: replay.start_tick(),
            end_tick: replay.end_tick(),
        }),
        exercise: {
            let attempt = sim.attempt();
            ExerciseState {
                started_at: attempt.started_at,
                faults: sim.faults().iter().map(fault).collect(),
                finished_at: attempt.finished_at,
                stop_signal_at: attempt.stop_signal_at,
            }
        },
        speed_limit_kmh: sim.speed_limit_kmh(),
        lights: sim
            .lights()
            .into_iter()
            .map(|light| match light {
                sim_core::Light::Red => Light::Red,
                sim_core::Light::RedAmber => Light::RedAmber,
                sim_core::Light::Green => Light::Green,
                sim_core::Light::Amber => Light::Amber,
            })
            .collect(),
        route: sim.route().map(|route| RouteProgress {
            step: route.step as u32,
            off_route: route.off_route,
        }),
        vehicles_near: vehicles_near(&sim.traffic_view()),
        epoch: 0,
    }
}

/// The vehicles near the player's car as the wire carries them, in the simulation's order: nearest first, ties by
/// identity (`Sim::traffic_view`).
pub fn vehicles_near(views: &[TrafficView]) -> Vec<NearVehicle> {
    views
        .iter()
        .map(|view| NearVehicle {
            id: [(view.identity >> 32) as u32, view.identity as u32],
            kind: view.kind,
            colour: view.colour,
            position: view.centre,
            heading: view.heading,
            speed_mps: view.speed,
            braking: view.braking,
            indicator: match view.indicator.cmp(&0) {
                Ordering::Less => Indicator::Left,
                Ordering::Equal => Indicator::Off,
                Ordering::Greater => Indicator::Right,
            },
            parked: view.parked,
        })
        .collect()
}

/// The traffic's kinds of vehicle, for the welcome, in the order of its data (`NearVehicle::kind`); none without
/// traffic.
pub fn vehicle_kinds(config: &SimConfig) -> Vec<VehicleKind> {
    let traffic = config
        .world
        .as_ref()
        .and_then(|world| world.traffic.as_ref());
    traffic.map_or(Vec::new(), |setup| {
        setup
            .config
            .kinds
            .iter()
            .map(|kind| VehicleKind {
                name: kind.name.clone(),
                size: [
                    kind.width_m as f32,
                    kind.height_m as f32,
                    kind.length_m as f32,
                ],
            })
            .collect()
    })
}

/// The car's heading from its orientation (x, y, z, w): 0 faces north (-z), positive to the right (east), in
/// degrees from -180 to 180. For reading paths (sim-headless); nothing judged depends on it.
pub fn heading_deg([x, y, z, w]: [f32; 4]) -> f32 {
    let yaw = (2.0 * (w * y + x * z)).atan2(1.0 - 2.0 * (x * x + y * y));
    -yaw.to_degrees()
}

pub fn exercise_info(exercise: &Exercise) -> ExerciseInfo {
    let corners = |rect: &Rect| [rect.x0, rect.z0, rect.x1, rect.z1];
    let all = |rects: &[Rect]| rects.iter().map(corners).collect();
    let (mut bay, mut kerb, mut stop_line, mut stop_zone, mut finish, mut route) =
        (None, None, None, None, None, None);
    match &exercise.goal {
        Goal::Free | Goal::EmergencyStop { .. } => {}
        Goal::Route { name } => route = Some(name.clone()),
        Goal::Park {
            bay: rect, kerb: k, ..
        } => {
            bay = Some(corners(rect));
            kerb = k.map(|k| corners(&k.rect));
        }
        Goal::Slalom { finish: rect, .. } => finish = Some(corners(rect)),
        Goal::StopLine { line, zone } => {
            stop_line = Some(corners(line));
            stop_zone = Some(corners(zone));
        }
    }
    ExerciseInfo {
        key: exercise.key.clone(),
        speed_limit_kmh: exercise.speed_limit_kmh,
        lines: all(&exercise.lines),
        cones: exercise
            .cones
            .iter()
            .map(|cone| [cone.x, cone.z, cone.r])
            .collect(),
        parked_cars: all(&exercise.parked_cars),
        markings: all(&exercise.markings),
        bay,
        kerb,
        stop_line,
        stop_zone,
        finish,
        route,
    }
}

fn fault(fault: &sim_core::Fault) -> Fault {
    Fault {
        tick: fault.tick,
        kind: fault.kind.key().to_string(),
        position: fault.position,
        tier: match fault.tier {
            sim_core::Tier::Yellow => Tier::Yellow,
            sim_core::Tier::Red => Tier::Red,
        },
        points: fault.points,
        speeds_kmh: fault.speeds_kmh,
    }
}

/// The vehicle as the welcome describes it: the outline's box the simulation judges by, and what its file draws
/// (`VehicleParams::drawn`), field by field.
pub fn vehicle_info(params: &VehicleParams) -> VehicleInfo {
    let (body_center, body_half_extents) = sim_core::body_box(params);
    let sim_core::Drawn {
        parts,
        axles,
        lamps,
        eye,
    } = params.drawn();
    VehicleInfo {
        name: params.name.clone(),
        class: match params.class {
            sim_core::VehicleClass::Car => VehicleClass::Car,
            sim_core::VehicleClass::Van => VehicleClass::Van,
            sim_core::VehicleClass::Truck => VehicleClass::Truck,
            sim_core::VehicleClass::TractorUnit => VehicleClass::TractorUnit,
        },
        cab: CabInfo {
            mirrors: params
                .placed_mirrors()
                .map(|mirror| MirrorInfo {
                    look: wire_look(mirror.look),
                    center: mirror.centre_m,
                    normal: mirror.normal,
                    width: mirror.width_m,
                    height: mirror.height_m,
                })
                .collect(),
        },
        body_center,
        body_half_extents,
        axles: axles
            .into_iter()
            .map(|axle| AxleInfo {
                wheel_radius: axle.radius,
                wheel_width: axle.width,
                center: axle.center,
                track: axle.track,
                tyres: axle.tyres,
            })
            .collect(),
        parts: parts
            .into_iter()
            .map(|part| PartInfo {
                role: part_role(part.role),
                center: part.center,
                half_extents: part.half_extents,
                inset_front: part.inset_front,
                inset_rear: part.inset_rear,
                inset_sides: part.inset_sides,
            })
            .collect(),
        lamps: lamps
            .into_iter()
            .map(|lamp| LampInfo {
                kind: lamp_kind(lamp.kind),
                center: lamp.center,
                half_extents: lamp.half_extents,
            })
            .collect(),
        eye,
    }
}

fn part_role(role: sim_core::Role) -> PartRole {
    match role {
        sim_core::Role::Body => PartRole::Body,
        sim_core::Role::Glass => PartRole::Glass,
        sim_core::Role::Cargo => PartRole::Cargo,
        sim_core::Role::Bed => PartRole::Bed,
        sim_core::Role::Frame => PartRole::Frame,
        sim_core::Role::Trim => PartRole::Trim,
    }
}

fn lamp_kind(kind: sim_core::LampKind) -> LampKind {
    match kind {
        sim_core::LampKind::Head => LampKind::Head,
        sim_core::LampKind::Brake => LampKind::Brake,
        sim_core::LampKind::Reversing => LampKind::Reversing,
        sim_core::LampKind::Left => LampKind::Left,
        sim_core::LampKind::Right => LampKind::Right,
    }
}

fn selector(selector: sim_core::Selector) -> Selector {
    match selector {
        sim_core::Selector::Park => Selector::Park,
        sim_core::Selector::Reverse => Selector::Reverse,
        sim_core::Selector::Neutral => Selector::Neutral,
        sim_core::Selector::Drive => Selector::Drive,
    }
}

fn event(event: &sim_core::Event) -> Event {
    match event {
        sim_core::Event::Reset => Event::Reset,
        sim_core::Event::SelectorMoved(to) => Event::SelectorMoved(selector(*to)),
        sim_core::Event::SelectorRefused(to) => Event::SelectorRefused(selector(*to)),
        sim_core::Event::Fault(kind) => Event::Fault(kind.key().to_string()),
        sim_core::Event::StopSignal => Event::StopSignal,
        sim_core::Event::Finished => Event::Finished,
        sim_core::Event::EngineStarted => Event::EngineStarted,
        sim_core::Event::StarterRefused(reason) => Event::StarterRefused(match reason {
            sim_core::StarterRefusal::IgnitionOff => StarterRefusal::IgnitionOff,
            sim_core::StarterRefusal::Running => StarterRefusal::Running,
            sim_core::StarterRefusal::Selector => StarterRefusal::Selector,
            sim_core::StarterRefusal::Clutch => StarterRefusal::Clutch,
            sim_core::StarterRefusal::Neutral => StarterRefusal::Neutral,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each look of the simulation and of the wire, written out here rather than taken from the code's table.
    const WIRE_LOOKS: [(sim_core::Look, Look); 6] = [
        (sim_core::Look::Ahead, Look::Ahead),
        (sim_core::Look::LeftShoulder, Look::LeftShoulder),
        (sim_core::Look::LeftMirror, Look::LeftMirror),
        (sim_core::Look::CentreMirror, Look::CentreMirror),
        (sim_core::Look::RightMirror, Look::RightMirror),
        (sim_core::Look::RightShoulder, Look::RightShoulder),
    ];

    /// Each level of the lever, of the simulation and of the wire.
    const WIRE_LEVERS: [(sim_core::Lever, Lever); 11] = [
        (sim_core::Lever::None, Lever::None),
        (sim_core::Lever::Neutral, Lever::Neutral),
        (sim_core::Lever::Slot1, Lever::Slot1),
        (sim_core::Lever::Slot2, Lever::Slot2),
        (sim_core::Lever::Slot3, Lever::Slot3),
        (sim_core::Lever::Slot4, Lever::Slot4),
        (sim_core::Lever::Slot5, Lever::Slot5),
        (sim_core::Lever::Slot6, Lever::Slot6),
        (sim_core::Lever::Slot7, Lever::Slot7),
        (sim_core::Lever::Slot8, Lever::Slot8),
        (sim_core::Lever::Reverse, Lever::Reverse),
    ];

    #[test]
    fn the_start_control_and_every_starter_refusal_have_their_own_wire_values() {
        use sim_core::StarterRefusal as Core;
        use sim_protocol::{EnginePhase, StarterRefusal as Wire};

        for (reason, expected) in [
            (Core::IgnitionOff, Wire::IgnitionOff),
            (Core::Running, Wire::Running),
            (Core::Selector, Wire::Selector),
            (Core::Clutch, Wire::Clutch),
            (Core::Neutral, Wire::Neutral),
        ] {
            assert_eq!(
                event(&sim_core::Event::StarterRefused(reason)),
                Event::StarterRefused(expected)
            );
        }
        assert_eq!(event(&sim_core::Event::EngineStarted), Event::EngineStarted);
        let mut vehicle =
            VehicleParams::from_toml(include_str!("../../../data/vehicles/sedan.toml")).unwrap();
        vehicle.engine_at_start = Some(sim_core::EngineAtStart::Off);
        let setup = SimConfig {
            vehicle,
            exercise: Exercise::from_toml(include_str!("../../../data/exercises/free.toml"))
                .unwrap(),
            rules: sim_core::Rules::from_toml(include_str!(
                "../../../data/rules/presets/default.toml"
            ))
            .unwrap(),
            world: None,
        };
        let mut sim = Sim::new(setup, 1).unwrap();
        let start = Input {
            starter: true,
            presses: Presses::IGNITION.with(Presses::REVERSE),
            brake: sim_core::PEDAL_FULL,
            handbrake: true,
            look: sim_core::Look::RightMirror,
            ..Input::default()
        };
        let wire = frame(0, &start);
        assert!(wire.starter);
        assert_eq!(wire.presses, presses::IGNITION | presses::REVERSE);
        sim.step(input(&wire));
        let state = state_update(&sim, None);
        assert_eq!(state.selector, Selector::Reverse);
        assert_eq!(state.controls.look, Look::RightMirror);
        assert!(state.controls.brake_lamps && state.controls.handbrake);
        assert!(state.drivetrain.ignition);
        assert_eq!(state.drivetrain.engine, EnginePhase::Stopped);
        assert_eq!(
            state.events,
            [
                Event::SelectorMoved(Selector::Reverse),
                Event::StarterRefused(Wire::Selector),
            ]
        );
    }

    #[test]
    fn every_control_crosses_the_wire_and_back() {
        // The wire's bits are the simulation's, for good: row i is bit i and the press of bit i.
        assert_eq!(PRESS_BITS.len(), Presses::NAMED.len());
        for (bit, ((wire, press), (name, named))) in
            PRESS_BITS.iter().zip(Presses::NAMED).enumerate()
        {
            assert_eq!(u64::from(*wire), 1u64 << bit, "{name}: its wire bit");
            assert_eq!(*press, named, "{name}: the press of wire bit {bit}");
        }
        let rest = Input::default();
        // Each flag alone reaches its own field of the frame, and comes back.
        let alone = [
            Input {
                handbrake: true,
                ..rest
            },
            Input { horn: true, ..rest },
            Input {
                starter: true,
                ..rest
            },
            Input {
                steer_from_wheel: true,
                ..rest
            },
            Input {
                tipping_up: true,
                ..rest
            },
            Input {
                tipping_down: true,
                ..rest
            },
        ];
        for (flag, input) in alone.iter().enumerate() {
            let wire = frame(3, input);
            let fields = [
                wire.handbrake,
                wire.horn,
                wire.starter,
                wire.steer_from_wheel,
                wire.tipping_up,
                wire.tipping_down,
            ];
            let on: Vec<usize> = (0..fields.len()).filter(|i| fields[*i]).collect();
            assert_eq!(on, [flag], "flag {flag} set the wire's fields {on:?}");
            assert_eq!(super::input(&wire), *input);
        }
        // The pedals and the steering, each with a value of its own.
        let pedals = Input {
            throttle: 9,
            brake: 8,
            clutch: 6,
            steer: -7,
            ..rest
        };
        let wire = frame(3, &pedals);
        assert_eq!(
            (
                wire.tick,
                wire.throttle,
                wire.brake,
                wire.clutch,
                wire.steer
            ),
            (3, 9, 8, 6, -7)
        );
        assert_eq!(super::input(&wire), pedals);
        // Every press with every look and every level of the lever.
        for (bit, (name, press)) in Presses::NAMED.iter().enumerate() {
            for (look, wire_look) in WIRE_LOOKS {
                for (lever, wire_lever) in WIRE_LEVERS {
                    let input = Input {
                        look,
                        lever,
                        presses: *press,
                        ..pedals
                    };
                    let wire = frame(3, &input);
                    assert_eq!(
                        (u64::from(wire.presses), wire.look, wire.lever),
                        (1u64 << bit, wire_look, wire_lever),
                        "{name}, {look:?}, {lever:?}"
                    );
                    assert_eq!(super::input(&wire), input);
                }
            }
        }
        // Every press at once; a bit no press stands for is ignored.
        let all = Presses::NAMED
            .iter()
            .fold(Presses::NONE, |all, (_, press)| all.with(*press));
        let every = Input {
            presses: all,
            ..rest
        };
        let wire = frame(3, &every);
        assert_eq!(u64::from(wire.presses), (1u64 << Presses::NAMED.len()) - 1);
        assert_eq!(super::input(&wire).presses, all);
        let unknown = InputFrame {
            presses: presses::LIFT_AXLE | 1 << 31,
            ..InputFrame::default()
        };
        assert_eq!(super::input(&unknown).presses, Presses::LIFT_AXLE);
    }

    /// Each role of a part and each kind of lamp, of the simulation and of the wire.
    const WIRE_ROLES: [(sim_core::Role, PartRole); 6] = [
        (sim_core::Role::Body, PartRole::Body),
        (sim_core::Role::Glass, PartRole::Glass),
        (sim_core::Role::Cargo, PartRole::Cargo),
        (sim_core::Role::Bed, PartRole::Bed),
        (sim_core::Role::Frame, PartRole::Frame),
        (sim_core::Role::Trim, PartRole::Trim),
    ];
    const WIRE_LAMPS: [(sim_core::LampKind, LampKind); 5] = [
        (sim_core::LampKind::Head, LampKind::Head),
        (sim_core::LampKind::Brake, LampKind::Brake),
        (sim_core::LampKind::Reversing, LampKind::Reversing),
        (sim_core::LampKind::Left, LampKind::Left),
        (sim_core::LampKind::Right, LampKind::Right),
    ];

    /// The welcome sends what the vehicle's file draws, field by field (T-2209); its size on the wire is printed, the
    /// sedan's and the largest a file can ask.
    #[test]
    fn the_welcome_sends_what_the_vehicle_draws() {
        for (role, wire) in WIRE_ROLES {
            assert_eq!(part_role(role), wire, "{role:?}");
        }
        for (kind, wire) in WIRE_LAMPS {
            assert_eq!(lamp_kind(kind), wire, "{kind:?}");
        }
        let sedan =
            VehicleParams::from_toml(include_str!("../../../data/vehicles/sedan.toml")).unwrap();
        let (info, drawn) = (vehicle_info(&sedan), sedan.drawn());
        let axles: Vec<_> = info
            .axles
            .iter()
            .map(|axle| {
                let tyres = axle.tyres.clone();
                (
                    axle.center,
                    axle.track,
                    axle.wheel_radius,
                    axle.wheel_width,
                    tyres,
                )
            })
            .collect();
        let drawn_axles: Vec<_> = drawn
            .axles
            .iter()
            .map(|axle| {
                (
                    axle.center,
                    axle.track,
                    axle.radius,
                    axle.width,
                    axle.tyres.clone(),
                )
            })
            .collect();
        assert_eq!(axles, drawn_axles);
        let parts: Vec<_> = info
            .parts
            .iter()
            .map(|part| {
                let insets = [part.inset_front, part.inset_rear, part.inset_sides];
                (part.role, part.center, part.half_extents, insets)
            })
            .collect();
        let drawn_parts: Vec<_> = drawn
            .parts
            .iter()
            .map(|part| {
                let insets = [part.inset_front, part.inset_rear, part.inset_sides];
                (part_role(part.role), part.center, part.half_extents, insets)
            })
            .collect();
        assert_eq!(parts, drawn_parts);
        let lamps: Vec<_> = info
            .lamps
            .iter()
            .map(|lamp| (lamp.kind, lamp.center, lamp.half_extents))
            .collect();
        let drawn_lamps: Vec<_> = drawn
            .lamps
            .iter()
            .map(|lamp| (lamp_kind(lamp.kind), lamp.center, lamp.half_extents))
            .collect();
        assert_eq!(lamps, drawn_lamps);
        assert_eq!(info.eye, drawn.eye);
        for (class, wire) in [
            (sim_core::VehicleClass::Car, VehicleClass::Car),
            (sim_core::VehicleClass::Van, VehicleClass::Van),
            (sim_core::VehicleClass::Truck, VehicleClass::Truck),
            (
                sim_core::VehicleClass::TractorUnit,
                VehicleClass::TractorUnit,
            ),
        ] {
            let mut vehicle = sedan.clone();
            vehicle.class = class;
            for count in (0..=3).rev() {
                vehicle.cab.as_mut().unwrap().mirror.truncate(count);
                let info = vehicle_info(&vehicle);
                assert_eq!(info.class, wire);
                assert_eq!(info.eye, drawn.eye);
                assert_eq!(info.cab.mirrors.len(), count);
                for (i, (mirror, m)) in info
                    .cab
                    .mirrors
                    .iter()
                    .zip(vehicle.placed_mirrors())
                    .enumerate()
                {
                    assert_eq!(
                        mirror.look,
                        [Look::LeftMirror, Look::CentreMirror, Look::RightMirror][i]
                    );
                    assert_eq!(
                        (mirror.center, mirror.normal, mirror.width, mirror.height),
                        (m.centre_m, m.normal, m.width_m, m.height_m)
                    );
                }
            }
        }
        assert_eq!((info.parts.len(), info.lamps.len()), (2, 10));

        // The largest a file can ask: five axles (`params.rs`, `MAX_AXLES`) of twin tyres and 32 parts (`drawn.rs`,
        // `MAX_PARTS`), with the ten lamps and the sedan's name. The welcome is one message, sent once.
        let largest = VehicleInfo {
            axles: vec![
                AxleInfo {
                    tyres: vec![-0.184, 0.184],
                    ..info.axles[0].clone()
                };
                5
            ],
            parts: vec![info.parts[0].clone(); 32],
            ..info.clone()
        };
        let bytes = |info: &VehicleInfo| postcard::to_stdvec(info).unwrap().len();
        let name = postcard::to_stdvec(&info.name).unwrap().len();
        println!(
            "the vehicle in the welcome: the sedan's {} bytes, the largest {} bytes, of which the name takes {name}",
            bytes(&info),
            bytes(&largest)
        );
        assert_eq!((bytes(&info), bytes(&largest), name), (535, 1_752, 13));
    }
}
