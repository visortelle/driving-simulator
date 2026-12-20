//! godot-bridge: the GDExtension library the game loads. One node class, `SimBridge`, starts the simulation
//! server on its own thread, sends the driver's input, and exposes the newest state to GDScript. No game logic,
//! and no timeline decision: which state to show and which events to act on is `sim_protocol::timeline`'s, which
//! the bridge only feeds and reads.
//!
//! Threads: the server thread owns the simulation and never touches Godot; this node lives on Godot's main
//! thread and only exchanges encoded messages with the server through channels. On the streets the bridge loads
//! the network's pack once, gives it to the simulation, and keeps it to answer the game's drawing questions.

mod cab;
mod route_work;
mod streets;

use std::path::Path;
use std::sync::Arc;

use godot::prelude::*;
use route_work::{Branch, RouteWork};
use sim_core::route::RoutePlan;
use sim_core::{
    Drive, EngineAtStart, Exercise, Input, Look, Presses, Profile, RoadMap, Sim, SimConfig,
    TrafficChoice, VehicleParams, WorldConfig, traffic_of,
};
use sim_protocol::timeline::Timeline;
use sim_protocol::{
    ClientMessage, Control, EnginePhase, Event, Indicator, LampKind, Light, Lights,
    PROTOCOL_VERSION, PartRole, Selector, ServerMessage, StarterRefusal, StateUpdate, Tier,
    Welcome, Wipers,
};
use sim_server::scenario::traffic_setup;
use sim_server::{Client, ConnectionError, Pacing, SystemClock};

/// The looks as GDScript numbers them, 0 to 5, from ahead to the right shoulder.
const LOOKS: [Look; 6] = [
    Look::Ahead,
    Look::LeftShoulder,
    Look::LeftMirror,
    Look::CentreMirror,
    Look::RightMirror,
    Look::RightShoulder,
];
const WIRE_LOOKS: [sim_protocol::Look; 6] = [
    sim_protocol::Look::Ahead,
    sim_protocol::Look::LeftShoulder,
    sim_protocol::Look::LeftMirror,
    sim_protocol::Look::CentreMirror,
    sim_protocol::Look::RightMirror,
    sim_protocol::Look::RightShoulder,
];

struct DrivingSimulator;

#[gdextension]
unsafe impl ExtensionLibrary for DrivingSimulator {}

#[derive(GodotClass)]
#[class(base = Node, init)]
pub struct SimBridge {
    client: Option<Client>,
    welcome: Option<Welcome>,
    /// What to show and which events to act on, from every control sent and every state or refusal received.
    timeline: Timeline,
    /// Presses since the last `send_input`, sent with the next one.
    presses: Presses,
    error: String,
    /// The road network driven on, if any: the one the simulation was given.
    road: Option<Arc<RoadMap>>,
    /// The route the welcome names on this road. Built at start and dropped with the road.
    route: Option<RoutePlan>,
    route_work: RouteWork,
    base: Base<Node>,
}

#[godot_api]
impl INode for SimBridge {
    fn exit_tree(&mut self) {
        self.stop();
    }
}

#[godot_api]
impl SimBridge {
    /// Starts a real-time simulation of the vehicle, exercise and rules preset described by the files at the
    /// given file system paths; the car stands at the exercise's start. Returns an empty string, or what went
    /// wrong.
    #[func]
    fn start(
        &mut self,
        vehicle_path: GString,
        exercise_path: GString,
        rules_path: GString,
        seed: i64,
    ) -> GString {
        let paths = [vehicle_path, exercise_path, rules_path].map(|path| path.to_string());
        self.start_with(&paths, None, seed)
    }

    /// Starts like `start`, on the road network in the pack at `pack_path` (written by the district generator)
    /// under the rules profile at `profile_path`.
    #[func]
    fn start_world(
        &mut self,
        vehicle_path: GString,
        exercise_path: GString,
        rules_path: GString,
        pack_path: GString,
        profile_path: GString,
        seed: i64,
    ) -> GString {
        let paths = [vehicle_path, exercise_path, rules_path].map(|path| path.to_string());
        let world = [pack_path, profile_path].map(|path| path.to_string());
        self.start_with(&paths, Some(world), seed)
    }

    /// Stops the server and waits for its thread, and drops what belonged to that simulation: its welcome, its
    /// timeline (states, events not yet taken, changes waiting) and presses not yet sent, so none of them reaches
    /// the next one.
    #[func]
    fn stop(&mut self) {
        self.client = None;
        self.welcome = None;
        self.timeline = Timeline::default();
        self.presses = Presses::NONE;
        self.road = None;
        self.route = None;
    }

    #[func]
    fn is_running(&self) -> bool {
        self.client.is_some()
    }

    /// The driver's held controls, used for every tick until the next call: pedals 0 to 1, steering -1 (left) to
    /// 1 (right), the handbrake, horn, look (0 ahead, 1 left shoulder, 2 left mirror, 3 centre mirror, 4 right
    /// mirror, 5 right shoulder) and starter. The presses since the last call go with it.
    #[func]
    #[allow(clippy::too_many_arguments)] // One script argument per held control.
    fn send_input(
        &mut self,
        throttle: f32,
        brake: f32,
        steer: f32,
        handbrake: bool,
        horn: bool,
        look: i32,
        starter: bool,
    ) {
        let look = usize::try_from(look)
            .ok()
            .and_then(|index| LOOKS.get(index).copied())
            .unwrap_or(Look::Ahead);
        let input = Input {
            horn,
            look,
            starter,
            presses: std::mem::take(&mut self.presses),
            ..Input::from_fractions(throttle, brake, steer, handbrake)
        };
        let tick = self.state().map_or(0, |state| state.tick);
        self.send(ClientMessage::Input(sim_server::frame(tick, &input)));
    }

    /// A switch pressed once, sent with the next `send_input`, by its name in `Presses::NAMED` ("indicate_left",
    /// "hazard", "drive", "gear_up", "ignition", "coupling" and the others). Returns false for another name.
    #[func]
    fn press(&mut self, name: GString) -> bool {
        match Presses::from_name(&name.to_string()) {
            Some(press) => {
                self.presses = self.presses.with(press);
                true
            }
            None => false,
        }
    }

    #[func]
    fn reset(&mut self) {
        self.send(ClientMessage::Control(Control::Reset));
    }

    #[func]
    fn pause(&mut self) {
        self.send(ClientMessage::Control(Control::Pause));
    }

    #[func]
    fn resume(&mut self) {
        self.send(ClientMessage::Control(Control::Resume));
    }

    /// Reads every message that has arrived and gives it to the timeline. Returns true when what is shown changed.
    #[func]
    fn poll(&mut self) -> bool {
        let mut newer = false;
        loop {
            let Some(client) = &self.client else {
                return newer;
            };
            match client.try_recv() {
                Ok(Some(message)) => newer |= self.accept(message),
                Ok(None) => return newer,
                Err(error) => {
                    self.lose_server(error);
                    return newer;
                }
            }
        }
    }

    /// The newest error since the last call, or an empty string; reading it clears it. When the simulation has
    /// stopped, `is_running` is false as well.
    #[func]
    fn take_error(&mut self) -> GString {
        GString::from(std::mem::take(&mut self.error).as_str())
    }

    /// Saves the replay recorded so far (or the one playing) to the file `path`, creating its folder. Waits for
    /// the server's answer (under one tick). Returns an empty string, or what went wrong.
    #[func]
    fn save_replay(&mut self, path: GString) -> GString {
        let path = path.to_string();
        let saved = self.request_replay().and_then(|bytes| {
            if let Some(folder) = std::path::Path::new(&path).parent() {
                std::fs::create_dir_all(folder)
                    .map_err(|e| format!("cannot create {}: {e}", folder.display()))?;
            }
            std::fs::write(&path, bytes).map_err(|e| format!("cannot write {path}: {e}"))
        });
        GString::from(saved.err().unwrap_or_default().as_str())
    }

    /// Plays the replay in the file `path` from its start. Returns an empty string, or what went wrong reading
    /// the file. The server checks the replay (which runs it once) on its own thread and reports a refusal
    /// through `take_error`.
    #[func]
    fn play_replay(&mut self, path: GString) -> GString {
        let path = path.to_string();
        match std::fs::read(&path) {
            Ok(bytes) => {
                self.send(ClientMessage::Control(Control::PlayReplay(bytes)));
                GString::new()
            }
            Err(e) => GString::from(format!("cannot read {path}: {e}").as_str()),
        }
    }

    /// Continues with live input from the tick on screen: of the replay playing, or of the drive so far when
    /// none plays (a rewind).
    #[func]
    fn take_over(&mut self) {
        let tick = self.state().map_or(0, |state| state.tick);
        self.send(ClientMessage::Control(Control::TakeOver { tick }));
    }

    /// While a replay plays: its first tick; otherwise -1.
    #[func]
    fn replay_start(&self) -> i64 {
        self.replay_progress()
            .map_or(-1, |progress| progress.start_tick as i64)
    }

    /// While a replay plays: the tick it ends at; otherwise -1.
    #[func]
    fn replay_end(&self) -> i64 {
        self.replay_progress()
            .map_or(-1, |progress| progress.end_tick as i64)
    }

    /// The events to act on since the last call, as text: "Reset", "SelectorMoved:<P|R|N|D>",
    /// "SelectorRefused:<P|R|N|D>", "EngineStarted", "StarterRefused:<reason>", "Fault:<kind>", "StopSignal",
    /// "Finished". Only those of the timeline shown, and none while a change waits for its answer.
    #[func]
    fn take_events(&mut self) -> PackedStringArray {
        let mut names = PackedStringArray::new();
        for event in self.timeline.take_events() {
            let name = match event {
                Event::Reset => "Reset".to_string(),
                Event::SelectorMoved(to) => format!("SelectorMoved:{}", selector_letter(to)),
                Event::SelectorRefused(to) => format!("SelectorRefused:{}", selector_letter(to)),
                Event::EngineStarted => "EngineStarted".to_string(),
                Event::StarterRefused(reason) => {
                    let key = match reason {
                        StarterRefusal::IgnitionOff => "ignition_off",
                        StarterRefusal::Running => "running",
                        StarterRefusal::Selector => "selector",
                        StarterRefusal::Clutch => "clutch",
                        StarterRefusal::Neutral => "neutral",
                    };
                    format!("StarterRefused:{key}")
                }
                Event::Fault(kind) => format!("Fault:{kind}"),
                Event::StopSignal => "StopSignal".to_string(),
                Event::Finished => "Finished".to_string(),
            };
            names.push(&GString::from(name.as_str()));
        }
        names
    }

    /// Plays the drive recorded so far (or the replay playing) from its tick `tick`, read in epoch `epoch` (the
    /// fault list's); T takes over from there. The server refuses a tick of another epoch (review of slice 3, round
    /// 5, F2) and reports a refusal through `take_error`.
    #[func]
    fn play_from(&mut self, tick: i64, epoch: i64) {
        let tick = u64::try_from(tick).unwrap_or(0);
        let epoch = u64::try_from(epoch).unwrap_or(0);
        self.send(ClientMessage::Control(Control::PlayFrom { tick, epoch }));
    }

    /// Plays the moment `moment` the client wants to watch, a row of the fault list, from the tick `from`: both
    /// read in epoch `epoch` (the list's). The server plays from the first tick it still holds when `from` lies
    /// before it, since only it knows where its recording starts; a moment the recording no longer holds, and a
    /// row of another epoch, are refused, and the refusal comes through `take_error`.
    #[func]
    fn play_moment(&mut self, from: i64, moment: i64, epoch: i64) {
        let from = u64::try_from(from).unwrap_or(0);
        let moment = u64::try_from(moment).unwrap_or(0);
        let epoch = u64::try_from(epoch).unwrap_or(0);
        self.send(ClientMessage::Control(Control::PlayMoment {
            from,
            moment,
            epoch,
        }));
    }

    /// Ticks done by the simulation (0 before the first state arrives).
    #[func]
    fn tick(&self) -> i64 {
        self.state().map_or(0, |state| state.tick as i64)
    }

    /// The car's centre of mass in the world.
    #[func]
    fn car_position(&self) -> Vector3 {
        self.state()
            .map_or(Vector3::ZERO, |state| vector(state.position))
    }

    #[func]
    fn car_rotation(&self) -> Quaternion {
        self.state().map_or(Quaternion::IDENTITY, |state| {
            let [x, y, z, w] = state.rotation;
            Quaternion::new(x, y, z, w)
        })
    }

    /// Speed along the car's axis in km/h, negative when rolling backwards.
    #[func]
    fn speed_kmh(&self) -> f32 {
        self.state().map_or(0.0, |state| state.speed_kmh)
    }

    /// The selector: "P", "R", "N" or "D".
    #[func]
    fn selector(&self) -> GString {
        let selector = self.state().map_or(Selector::Park, |state| state.selector);
        GString::from(selector_letter(selector))
    }

    #[func]
    fn ignition(&self) -> bool {
        self.state().is_some_and(|state| state.drivetrain.ignition)
    }

    #[func]
    fn engine_phase(&self) -> GString {
        let phase = self
            .state()
            .map_or(EnginePhase::Stopped, |state| state.drivetrain.engine);
        GString::from(match phase {
            EnginePhase::Stopped => "stopped",
            EnginePhase::Turning => "turning",
            EnginePhase::Running => "running",
        })
    }

    /// The lit warning lamps, in dashboard order.
    #[func]
    fn engine_lamps(&self) -> PackedStringArray {
        let mut names = PackedStringArray::new();
        if let Some(state) = self.state() {
            let lamps = state.drivetrain.lamps;
            for (lit, name) in [
                (lamps.battery, "battery"),
                (lamps.oil, "oil"),
                (lamps.engine, "engine"),
                (lamps.wait, "wait"),
            ] {
                if lit {
                    names.push(&GString::from(name));
                }
            }
        }
        names
    }

    /// The indicator: "off", "left" or "right".
    #[func]
    fn indicator(&self) -> GString {
        let indicator = self
            .state()
            .map_or(Indicator::Off, |state| state.controls.indicator);
        GString::from(match indicator {
            Indicator::Off => "off",
            Indicator::Left => "left",
            Indicator::Right => "right",
        })
    }

    #[func]
    fn hazard(&self) -> bool {
        self.state().is_some_and(|state| state.controls.hazard)
    }

    /// Whether the flashing lamps (the indicator's, or all four with the hazard lights) are lit at this tick.
    #[func]
    fn flash_on(&self) -> bool {
        self.state().is_some_and(|state| state.controls.flash_on)
    }

    /// The headlights: "off", "dipped" or "main".
    #[func]
    fn lights(&self) -> GString {
        let lights = self
            .state()
            .map_or(Lights::Off, |state| state.controls.lights);
        GString::from(match lights {
            Lights::Off => "off",
            Lights::Dipped => "dipped",
            Lights::Main => "main",
        })
    }

    /// The wipers: "off", "slow" or "fast".
    #[func]
    fn wipers(&self) -> GString {
        let wipers = self
            .state()
            .map_or(Wipers::Off, |state| state.controls.wipers);
        GString::from(match wipers {
            Wipers::Off => "off",
            Wipers::Slow => "slow",
            Wipers::Fast => "fast",
        })
    }

    #[func]
    fn horn(&self) -> bool {
        self.state().is_some_and(|state| state.controls.horn)
    }

    /// Where the driver looks, as `send_input` numbers it (0 ahead to 5 right shoulder).
    #[func]
    fn look(&self) -> i32 {
        let look = self.state().map(|state| state.controls.look);
        let index = WIRE_LOOKS.iter().position(|wire| Some(*wire) == look);
        index.map_or(0, |index| index as i32)
    }

    #[func]
    fn brake_lamps(&self) -> bool {
        self.state().is_some_and(|state| state.controls.brake_lamps)
    }

    /// Whether the handbrake was applied during the tick shown.
    #[func]
    fn handbrake(&self) -> bool {
        self.state().is_some_and(|state| state.controls.handbrake)
    }

    /// Wheel `index`, counted axle by axle from the front, left then right: centre in the car's frame.
    #[func]
    fn wheel_center(&self, index: i32) -> Vector3 {
        self.wheel(index)
            .map_or(Vector3::ZERO, |wheel| vector(wheel.center))
    }

    /// Steering angle in radians, positive to the right.
    #[func]
    fn wheel_steer(&self, index: i32) -> f32 {
        self.wheel(index).map_or(0.0, |wheel| wheel.steer)
    }

    /// Rotation about the axle in radians, growing while rolling forward.
    #[func]
    fn wheel_spin(&self, index: i32) -> f32 {
        self.wheel(index).map_or(0.0, |wheel| wheel.spin)
    }

    #[func]
    fn wheel_in_contact(&self, index: i32) -> bool {
        self.wheel(index).is_some_and(|wheel| wheel.in_contact)
    }

    /// The parts the vehicle's file draws, each `{role, center, half, inset_front, inset_rear, inset_sides}` in the
    /// car's frame (origin at the centre of mass): a box whose top face is narrowed by the insets. The role is one
    /// of body, glass, cargo, bed, frame and trim.
    #[func]
    fn vehicle_parts(&self) -> VarArray {
        let mut parts = VarArray::new();
        for part in self.welcome.iter().flat_map(|w| &w.vehicle.parts) {
            let role = match part.role {
                PartRole::Body => "body",
                PartRole::Glass => "glass",
                PartRole::Cargo => "cargo",
                PartRole::Bed => "bed",
                PartRole::Frame => "frame",
                PartRole::Trim => "trim",
            };
            let mut entry = VarDictionary::new();
            entry.set("role", role);
            entry.set("center", vector(part.center));
            entry.set("half", vector(part.half_extents));
            entry.set("inset_front", part.inset_front);
            entry.set("inset_rear", part.inset_rear);
            entry.set("inset_sides", part.inset_sides);
            parts.push(&entry.to_variant());
        }
        parts
    }

    /// The axles from the front, each `{center, track, radius, width, tyres}`: the axle's middle at rest, from one
    /// wheel's middle to the other's, one tyre's radius and width, and each wheel's tyres sideways from its middle.
    #[func]
    fn vehicle_axles(&self) -> VarArray {
        let mut axles = VarArray::new();
        for axle in self.welcome.iter().flat_map(|w| &w.vehicle.axles) {
            let mut entry = VarDictionary::new();
            entry.set("center", vector(axle.center));
            entry.set("track", axle.track);
            entry.set("radius", axle.wheel_radius);
            entry.set("width", axle.wheel_width);
            let tyres: PackedFloat32Array = axle.tyres.iter().copied().collect();
            entry.set("tyres", &tyres);
            axles.push(&entry.to_variant());
        }
        axles
    }

    /// The lamps, each `{kind, center, half}`; the kind is the word the model lights it by, one of head, brake,
    /// reversing, left and right.
    #[func]
    fn vehicle_lamps(&self) -> VarArray {
        let mut lamps = VarArray::new();
        for lamp in self.welcome.iter().flat_map(|w| &w.vehicle.lamps) {
            let kind = match lamp.kind {
                LampKind::Head => "head",
                LampKind::Brake => "brake",
                LampKind::Reversing => "reversing",
                LampKind::Left => "left",
                LampKind::Right => "right",
            };
            let mut entry = VarDictionary::new();
            entry.set("kind", kind);
            entry.set("center", vector(lamp.center));
            entry.set("half", vector(lamp.half_extents));
            lamps.push(&entry.to_variant());
        }
        lamps
    }

    #[func]
    fn vehicle_class(&self) -> GString {
        self.welcome
            .as_ref()
            .map(cab::vehicle_class)
            .unwrap_or_default()
    }

    /// The mirrors in file order, with centres in the same frame as the driver's eye.
    #[func]
    fn vehicle_mirrors(&self) -> VarArray {
        self.welcome.as_ref().map(cab::mirrors).unwrap_or_default()
    }

    /// The driver's eye in the car's frame.
    #[func]
    fn driver_eye(&self) -> Vector3 {
        self.welcome
            .as_ref()
            .map_or(Vector3::ZERO, |welcome| vector(welcome.vehicle.eye))
    }

    /// The radius of the first axle's wheels.
    #[func]
    fn wheel_radius(&self) -> f32 {
        self.first_axle().map_or(0.3, |axle| axle.wheel_radius)
    }

    /// The exercise's stable name (its texts are found under it).
    #[func]
    fn exercise_key(&self) -> GString {
        GString::from(
            self.welcome
                .as_ref()
                .map_or("", |welcome| welcome.exercise.key.as_str()),
        )
    }

    /// The speed limit where the car is: on the streets its lane's, otherwise the exercise's.
    #[func]
    fn speed_limit_kmh(&self) -> f32 {
        match self.state() {
            Some(state) => state.speed_limit_kmh,
            None => self
                .welcome
                .as_ref()
                .map_or(0.0, |welcome| welcome.exercise.speed_limit_kmh),
        }
    }

    /// The exercise's rectangles of one kind, on the ground (x, z, width along x, depth along z): "lines",
    /// "parked_cars", "markings", or one of "bay", "kerb", "stop_line", "stop_zone", "finish" (none or one).
    #[func]
    fn exercise_rects(&self, kind: GString) -> Array<Rect2> {
        let mut rects = Array::new();
        let Some(exercise) = self.welcome.as_ref().map(|welcome| &welcome.exercise) else {
            return rects;
        };
        let one = |rect: &Option<[f32; 4]>| rect.iter().copied().collect::<Vec<_>>();
        let chosen: Vec<[f32; 4]> = match kind.to_string().as_str() {
            "lines" => exercise.lines.clone(),
            "parked_cars" => exercise.parked_cars.clone(),
            "markings" => exercise.markings.clone(),
            "bay" => one(&exercise.bay),
            "kerb" => one(&exercise.kerb),
            "stop_line" => one(&exercise.stop_line),
            "stop_zone" => one(&exercise.stop_zone),
            "finish" => one(&exercise.finish),
            _ => Vec::new(),
        };
        for [x0, z0, x1, z1] in chosen {
            rects.push(Rect2::new(
                Vector2::new(x0, z0),
                Vector2::new(x1 - x0, z1 - z0),
            ));
        }
        rects
    }

    /// The exercise's cones, each as (x, z, base radius).
    #[func]
    fn cones(&self) -> PackedVector3Array {
        let mut cones = PackedVector3Array::new();
        if let Some(welcome) = &self.welcome {
            for [x, z, r] in &welcome.exercise.cones {
                cones.push(Vector3::new(*x, *z, *r));
            }
        }
        cones
    }

    /// The rules preset the drive is judged with, as "<name> v<version>".
    #[func]
    fn rules_id(&self) -> GString {
        GString::from(
            self.welcome
                .as_ref()
                .map_or("", |welcome| welcome.rules.as_str()),
        )
    }

    /// The number of faults in the current attempt; each is read by its index, from 0 in the order raised.
    #[func]
    fn fault_count(&self) -> i32 {
        self.faults().map_or(0, |faults| faults.len() as i32)
    }

    /// The tick of fault `index`, or -1.
    #[func]
    fn fault_tick(&self, index: i32) -> i64 {
        self.fault(index).map_or(-1, |fault| fault.tick as i64)
    }

    /// The kind of fault `index` (the key of its texts), or "".
    #[func]
    fn fault_kind(&self, index: i32) -> GString {
        GString::from(self.fault(index).map_or("", |fault| fault.kind.as_str()))
    }

    /// Where the car's centre was at fault `index`: (x, z) on the ground.
    #[func]
    fn fault_position(&self, index: i32) -> Vector2 {
        self.fault(index).map_or(Vector2::ZERO, |fault| {
            Vector2::new(fault.position[0], fault.position[1])
        })
    }

    /// "yellow" or "red", or "".
    #[func]
    fn fault_tier(&self, index: i32) -> GString {
        GString::from(self.fault(index).map_or("", |fault| match fault.tier {
            Tier::Yellow => "yellow",
            Tier::Red => "red",
        }))
    }

    #[func]
    fn fault_points(&self, index: i32) -> i32 {
        self.fault(index).map_or(0, |fault| fault.points as i32)
    }

    /// Recorded contact speeds in km/h, player's car first, then the other vehicle (0 if parked).
    /// Empty for any other fault or an index out of range.
    #[func]
    fn fault_speeds_kmh(&self, index: i32) -> PackedFloat32Array {
        self.fault(index)
            .and_then(|fault| fault.speeds_kmh)
            .map(|pair| PackedFloat32Array::from(&pair[..]))
            .unwrap_or_default()
    }

    /// The tick the current attempt began at (the start, or the last reset).
    #[func]
    fn attempt_started_at(&self) -> i64 {
        self.state()
            .map_or(0, |state| state.exercise.started_at as i64)
    }

    /// The tick the exercise was finished at, or -1 while it is not.
    #[func]
    fn finished_at(&self) -> i64 {
        self.state()
            .and_then(|state| state.exercise.finished_at)
            .map_or(-1, |tick| tick as i64)
    }

    /// The tick the emergency stop's signal came at, or -1.
    #[func]
    fn stop_signal_at(&self) -> i64 {
        self.state()
            .and_then(|state| state.exercise.stop_signal_at)
            .map_or(-1, |tick| tick as i64)
    }

    /// The epoch of the timeline shown: it changes with every restart, replay, rewind or take-over carried out.
    #[func]
    fn epoch(&self) -> i64 {
        self.timeline.epoch() as i64
    }

    /// The road network's name, or "" off the streets.
    #[func]
    fn world_name(&self) -> GString {
        let world = self.welcome.as_ref().and_then(|w| w.world.as_ref());
        GString::from(world.map_or("", |world| world.network.as_str()))
    }

    /// The rules profile, as "<name> v<version>", or "" off the streets.
    #[func]
    fn profile_id(&self) -> GString {
        let world = self.welcome.as_ref().and_then(|w| w.world.as_ref());
        GString::from(world.map_or("", |world| world.profile.as_str()))
    }

    /// The number of lanes; each is read by its index. All places are on the ground: (x, z) in metres.
    #[func]
    fn lane_count(&self) -> i32 {
        self.road
            .as_ref()
            .map_or(0, |map| map.network().lanes.len() as i32)
    }

    /// A lane's centre line, in its direction of travel.
    #[func]
    fn lane_centre(&self, lane: i32) -> PackedVector2Array {
        self.lane(lane).map_or(PackedVector2Array::new(), |lane| {
            streets::points(&lane.centre)
        })
    }

    #[func]
    fn lane_width(&self, lane: i32) -> f32 {
        self.lane(lane).map_or(0.0, |lane| lane.width)
    }

    /// What lies on the lane's side `side` ("left" or "right", as its driver sees them): "kerb", "lane" (going the
    /// same way), "opposite" or "median".
    #[func]
    fn lane_beyond(&self, lane: i32, side: GString) -> GString {
        GString::from(self.side(lane, &side).map_or("", |(beyond, _)| beyond))
    }

    /// The lane beyond the lane's side `side` ("left" or "right"), or -1 where there is none (a kerb, a median).
    #[func]
    fn lane_neighbour(&self, lane: i32, side: GString) -> i32 {
        let Some(lane) = self.lane(lane) else {
            return -1;
        };
        let side = match side.to_string().as_str() {
            "left" => lane.left,
            "right" => lane.right,
            _ => return -1,
        };
        match side.beyond {
            sim_core::road_network::Beyond::Lane { lane, .. } => lane as i32,
            _ => -1,
        }
    }

    /// The line painted on that side: "none", "broken" or "solid".
    #[func]
    fn lane_line(&self, lane: i32, side: GString) -> GString {
        GString::from(self.side(lane, &side).map_or("", |(_, line)| line))
    }

    /// The polygons of one kind: "junction", "crossing", "bay", "pavement", "block", "median", "training_ground".
    #[func]
    fn polygons(&self, kind: GString) -> Array<PackedVector2Array> {
        self.road.as_ref().map_or(Array::new(), |map| {
            streets::polygons(map, &kind.to_string())
        })
    }

    #[func]
    fn stop_line_count(&self) -> i32 {
        self.road
            .as_ref()
            .map_or(0, |map| map.network().stop_lines.len() as i32)
    }

    /// A stop or give-way line's two ends.
    #[func]
    fn stop_line_ends(&self, index: i32) -> PackedVector2Array {
        self.stop_line(index)
            .map_or(PackedVector2Array::new(), |line| {
                streets::points(&line.ends)
            })
    }

    /// "signal", "stop" or "give_way".
    #[func]
    fn stop_line_kind(&self, index: i32) -> GString {
        GString::from(
            self.stop_line(index)
                .map_or("", |line| streets::stop_kind(line.kind)),
        )
    }

    /// A signal line's group, whose light `light` reads; -1 for a stop or give-way line.
    #[func]
    fn stop_line_group(&self, index: i32) -> i32 {
        match self.stop_line(index).map(|line| line.kind) {
            Some(sim_core::road_network::StopKind::Signal(group)) => group as i32,
            _ => -1,
        }
    }

    #[func]
    fn head_count(&self) -> i32 {
        self.road
            .as_ref()
            .map_or(0, |map| map.network().heads.len() as i32)
    }

    #[func]
    fn head_position(&self, index: i32) -> Vector2 {
        self.head(index)
            .map_or(Vector2::ZERO, |head| streets::point(head.at))
    }

    /// The way a signal head's lamps face (toward the drivers it is for), a unit vector.
    #[func]
    fn head_facing(&self, index: i32) -> Vector2 {
        self.head(index)
            .map_or(Vector2::ZERO, |head| streets::point(head.facing))
    }

    /// The signal group a head shows.
    #[func]
    fn head_group(&self, index: i32) -> i32 {
        self.head(index).map_or(-1, |head| head.group as i32)
    }

    /// The light of signal group `group` in the state shown: "red", "red_amber", "green", "amber", or "".
    #[func]
    fn light(&self, group: i32) -> GString {
        let light = usize::try_from(group)
            .ok()
            .and_then(|group| self.state()?.lights.get(group).copied());
        GString::from(match light {
            Some(Light::Red) => "red",
            Some(Light::RedAmber) => "red_amber",
            Some(Light::Green) => "green",
            Some(Light::Amber) => "amber",
            None => "",
        })
    }

    #[func]
    fn sign_count(&self) -> i32 {
        self.road
            .as_ref()
            .map_or(0, |map| map.network().signs.len() as i32)
    }

    /// "stop", "give_way", "priority_road", "speed_limit", "no_entry", "one_way" or "pedestrian_crossing".
    #[func]
    fn sign_kind(&self, index: i32) -> GString {
        GString::from(
            self.sign(index)
                .map_or("", |sign| streets::sign_kind(sign.kind).0),
        )
    }

    /// The speed a limit sign shows, km/h; 0 for the other kinds.
    #[func]
    fn sign_limit(&self, index: i32) -> i32 {
        self.sign(index)
            .map_or(0, |sign| streets::sign_kind(sign.kind).1)
    }

    #[func]
    fn sign_position(&self, index: i32) -> Vector2 {
        self.sign(index)
            .map_or(Vector2::ZERO, |sign| streets::point(sign.at))
    }

    /// The way a sign's face is turned (toward the drivers it is for), a unit vector.
    #[func]
    fn sign_facing(&self, index: i32) -> Vector2 {
        self.sign(index)
            .map_or(Vector2::ZERO, |sign| streets::point(sign.facing))
    }

    #[func]
    fn street_count(&self) -> i32 {
        self.road
            .as_ref()
            .map_or(0, |map| map.network().streets.len() as i32)
    }

    #[func]
    fn street_name(&self, index: i32) -> GString {
        let name = self.road.as_ref().and_then(|map| {
            let index = usize::try_from(index).ok()?;
            map.network().streets.get(index).cloned()
        });
        GString::from(name.unwrap_or_default().as_str())
    }

    /// Where the map writes a street's name, and along which direction: (x, z, direction x, direction z).
    #[func]
    fn street_label(&self, index: i32) -> Vector4 {
        match (self.road.as_ref(), usize::try_from(index)) {
            (Some(map), Ok(index)) if index < map.network().streets.len() => {
                streets::street_label(map, index)
            }
            _ => Vector4::ZERO,
        }
    }

    /// The route's centre line from start to end, for the map; empty when the exercise follows none.
    #[func]
    fn route_points(&self) -> PackedVector2Array {
        match (self.road.as_ref(), self.route_name()) {
            (Some(map), Some(name)) => streets::route_points(map, name),
            _ => PackedVector2Array::new(),
        }
    }

    /// The next instruction's text key and distance in metres for the state shown.
    #[func]
    fn route_next(&self) -> VarDictionary {
        let (key, distance) = self.instruction();
        let mut answer = VarDictionary::new();
        answer.set("key", key.as_str());
        answer.set("distance_m", distance);
        answer
    }

    /// Check the kept plan against fresh plans at points along and beyond each lane.
    #[cfg(feature = "test-support")]
    #[func]
    fn route_sweep(&self) -> VarDictionary {
        match (self.road.as_ref(), self.route_name(), self.route.as_ref()) {
            (Some(map), Some(name), Some(plan)) => {
                route_work::sweep(map, name, plan, &self.route_work)
            }
            _ => VarDictionary::new(),
        }
    }

    /// Plans built and queries by branch since this node was made.
    #[cfg(feature = "test-support")]
    #[func]
    fn route_work(&self) -> VarDictionary {
        self.route_work.counts()
    }

    /// The key of the words of the route's next instruction ("route.left.signal", ...; "route.end" for the last
    /// stretch), "route.off" while the car is off the route, or "" without a route.
    #[func]
    fn route_instruction(&self) -> GString {
        GString::from(self.instruction().0.as_str())
    }

    /// How far ahead the next instruction's junction, or the route's end, is (metres); -1 without one.
    #[func]
    fn route_distance_m(&self) -> f32 {
        self.instruction().1
    }

    /// The other road users near the car in the state shown (`StateUpdate::vehicles_near`): the driving vehicles and
    /// parked cars within the simulation's drawing radius, nearest first; empty without traffic. Fifteen numbers per
    /// vehicle, in this order:
    /// - 0, 1: its identity's high and low 32 bits. Together, `(int(a[i]) << 32) | int(a[i + 1])`, they are the key
    ///   that keeps one drawn vehicle per road user from state to state, since its place in the list changes;
    /// - 2: its kind, an index into the traffic's kinds;
    /// - 3: its colour as 0xRRGGBB;
    /// - 4, 5: the centre of its box on the ground, x and z (m);
    /// - 6, 7: the way its front faces, a unit vector on the ground, x and z;
    /// - 8, 9, 10: its box's width, height and length (m), its kind's;
    /// - 11: its speed (m/s);
    /// - 12: 1 while its brake lamps are lit, else 0;
    /// - 13: its indicator, -1 left, 1 right, 0 none. The side only: the simulation decides when a vehicle
    ///   indicates, not the rhythm of its lamp, which the game flashes from the state's tick;
    /// - 14: 1 for a parked car, 0 for a driving vehicle.
    ///
    /// One packed array rather than a dictionary per vehicle, so that GDScript reads 200 of them every frame by
    /// index. Doubles, because a float holds an integer exactly only up to 24 bits, and each half of an identity has
    /// 32 (a parked car's high half is 0xFFFFFFFF). The bridge only copies what the server sent; a kind's size comes
    /// from the welcome, where the server sends it once, so that no state repeats it.
    #[func]
    fn vehicles_near(&self) -> PackedFloat64Array {
        let mut packed = PackedFloat64Array::new();
        let (Some(state), Some(welcome)) = (self.state(), self.welcome.as_ref()) else {
            return packed;
        };
        for vehicle in &state.vehicles_near {
            let size = welcome
                .vehicle_kinds
                .get(usize::from(vehicle.kind))
                .map_or([0.0; 3], |kind| kind.size);
            let [red, green, blue] = vehicle.colour;
            let indicator = match vehicle.indicator {
                Indicator::Left => -1.0,
                Indicator::Off => 0.0,
                Indicator::Right => 1.0,
            };
            packed.extend([
                f64::from(vehicle.id[0]),
                f64::from(vehicle.id[1]),
                f64::from(vehicle.kind),
                f64::from(u32::from_be_bytes([0, red, green, blue])),
                f64::from(vehicle.position[0]),
                f64::from(vehicle.position[1]),
                f64::from(vehicle.heading[0]),
                f64::from(vehicle.heading[1]),
                f64::from(size[0]),
                f64::from(size[1]),
                f64::from(size[2]),
                f64::from(vehicle.speed_mps),
                f64::from(u8::from(vehicle.braking)),
                indicator,
                f64::from(u8::from(vehicle.parked)),
            ]);
        }
        packed
    }

    /// The simulation's build id, for display and bug reports.
    #[func]
    fn build_id(&self) -> GString {
        GString::from(
            self.welcome
                .as_ref()
                .map_or("", |welcome| welcome.build_id.as_str()),
        )
    }

    /// Whether the exercise file at `exercise_path` has other drivers on the road, as it says (its `traffic`), for the
    /// menu; false when it says none or cannot be read. Reads the file the simulation starts from; it starts
    /// nothing and changes nothing.
    #[func]
    fn exercise_has_traffic(&self, exercise_path: GString) -> bool {
        std::fs::read_to_string(exercise_path.to_string())
            .ok()
            .and_then(|text| traffic_of(&text).ok())
            .is_some_and(|choice| choice != TrafficChoice::None)
    }

    /// The vehicle files directly in the folder at the file system path `folder`, for the menu: every file whose name
    /// ends in ".toml", in the order of their paths, each read and checked by the simulation's own parser (as `start`
    /// does). One dictionary a file: "file" (its path), "error" ("" or why the simulation cannot use it), and, for a
    /// file without an error, "name", "mass_kg", "wheelbase_m", "power_kw" (at the wheels) and "drive" ("front",
    /// "rear", "all" or "mixed"). A folder that cannot be read gives an empty list. It starts nothing and changes
    /// nothing.
    #[func]
    fn vehicle_files(&self, folder: GString) -> VarArray {
        let mut paths: Vec<_> = std::fs::read_dir(folder.to_string())
            .into_iter()
            .flatten()
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "toml"))
            .collect();
        paths.sort();
        let mut files = VarArray::new();
        for path in paths {
            let mut file = VarDictionary::new();
            file.set("file", path.display().to_string());
            let params = std::fs::read_to_string(&path)
                .map_err(|e| e.to_string())
                .and_then(|text| VehicleParams::from_toml(&text));
            match params {
                Ok(params) => {
                    let (wheelbase_m, summary) = (params.wheelbase_m(), params.drive());
                    file.set("error", "");
                    file.set("name", params.name);
                    file.set("mass_kg", params.body.mass_kg);
                    file.set("wheelbase_m", wheelbase_m);
                    file.set("power_kw", params.drivetrain.max_power_kw);
                    let drive = match summary {
                        Drive::Front => "front",
                        Drive::Rear => "rear",
                        Drive::All => "all",
                        Drive::Mixed => "mixed",
                    };
                    file.set("drive", drive);
                }
                Err(error) => file.set("error", error),
            }
            files.push(&file.to_variant());
        }
        files
    }
}

impl SimBridge {
    /// Stops the simulation running, if any, and starts a new one; returns an empty string or what went wrong.
    fn start_with(
        &mut self,
        paths: &[String; 3],
        world: Option<[String; 2]>,
        seed: i64,
    ) -> GString {
        self.stop();
        match start_server(paths, world, seed as u64) {
            Ok((client, welcome, road)) => {
                self.client = Some(client);
                self.timeline = Timeline::starting_at(welcome.epoch);
                self.welcome = Some(welcome);
                self.road = road;
                self.route = match (self.road.as_ref(), self.route_name()) {
                    (Some(map), Some(name)) => streets::plan(map, name, &self.route_work),
                    _ => None,
                };
                self.error.clear();
            }
            Err(error) => self.error = error,
        }
        GString::from(self.error.as_str())
    }

    fn lane(&self, lane: i32) -> Option<&sim_core::road_network::Lane> {
        let map = self.road.as_ref()?;
        map.network().lanes.get(usize::try_from(lane).ok()?)
    }

    fn side(&self, lane: i32, side: &GString) -> Option<(&'static str, &'static str)> {
        let right = match side.to_string().as_str() {
            "right" => true,
            "left" => false,
            _ => return None,
        };
        streets::side(self.road.as_ref()?, usize::try_from(lane).ok()?, right)
    }

    fn stop_line(&self, index: i32) -> Option<&sim_core::road_network::StopLine> {
        let map = self.road.as_ref()?;
        map.network().stop_lines.get(usize::try_from(index).ok()?)
    }

    fn head(&self, index: i32) -> Option<&sim_core::road_network::SignalHead> {
        let map = self.road.as_ref()?;
        map.network().heads.get(usize::try_from(index).ok()?)
    }

    fn sign(&self, index: i32) -> Option<&sim_core::road_network::Sign> {
        let map = self.road.as_ref()?;
        map.network().signs.get(usize::try_from(index).ok()?)
    }

    fn route_name(&self) -> Option<&str> {
        self.welcome.as_ref()?.exercise.route.as_deref()
    }

    /// The route's next instruction for the state shown: the key of its words and its distance.
    fn instruction(&self) -> (String, f32) {
        let (Some(map), Some(_)) = (self.road.as_ref(), self.route_name()) else {
            self.route_work.count(Branch::NoRoute);
            return (String::new(), -1.0);
        };
        let Some(state) = self.state() else {
            self.route_work.count(Branch::NoState);
            return (String::new(), -1.0);
        };
        let Some(progress) = state.route else {
            self.route_work.count(Branch::NoProgress);
            return (String::new(), -1.0);
        };
        let [x, _, z] = state.position;
        streets::instruction(
            map,
            self.route.as_ref(),
            progress.step as usize,
            progress.off_route,
            [x, z],
            &self.route_work,
        )
    }

    fn send(&mut self, message: ClientMessage) {
        let Some(client) = &self.client else { return };
        if let ClientMessage::Control(control) = &message {
            self.timeline.sent(control);
        }
        if let Err(error) = client.send(&message) {
            self.lose_server(error);
        }
    }

    /// The newest state to show.
    fn state(&self) -> Option<&StateUpdate> {
        self.timeline.shown()
    }

    /// Takes one message from the server; true when what is shown changed.
    fn accept(&mut self, message: ServerMessage) -> bool {
        match message {
            ServerMessage::State(state) => self.timeline.received(state),
            ServerMessage::Declined {
                change,
                reason,
                epoch,
            } => {
                godot_warn!("simulation: {reason}");
                self.error = reason;
                self.timeline.declined(change, epoch);
                false
            }
            ServerMessage::Error { message, .. }
            | ServerMessage::Refused {
                reason: message, ..
            } => {
                godot_warn!("simulation: {message}");
                self.error = message;
                false
            }
            ServerMessage::Welcome(_)
            | ServerMessage::Snapshot { .. }
            | ServerMessage::Replay { .. } => false,
        }
    }

    /// Asks for the replay and waits for it, taking the state updates that arrive meanwhile.
    fn request_replay(&mut self) -> Result<Vec<u8>, String> {
        self.send(ClientMessage::Control(Control::GetReplay));
        loop {
            let Some(client) = &self.client else {
                return Err("the simulation is not running".to_string());
            };
            match client.recv() {
                Ok(ServerMessage::Replay { bytes, .. }) => return Ok(bytes),
                Ok(other) => {
                    self.accept(other);
                }
                Err(error) => {
                    self.lose_server(error);
                    return Err(self.error.clone());
                }
            }
        }
    }

    fn replay_progress(&self) -> Option<sim_protocol::ReplayProgress> {
        self.state().and_then(|state| state.replay)
    }

    fn faults(&self) -> Option<&Vec<sim_protocol::Fault>> {
        self.state().map(|state| &state.exercise.faults)
    }

    fn fault(&self, index: i32) -> Option<&sim_protocol::Fault> {
        self.faults()?.get(usize::try_from(index).ok()?)
    }

    fn lose_server(&mut self, error: ConnectionError) {
        self.error = format!("the simulation stopped ({error:?})");
        godot_error!("{}", self.error);
        self.client = None;
    }

    fn wheel(&self, index: i32) -> Option<&sim_protocol::WheelState> {
        self.state()
            .and_then(|state| state.wheels.get(usize::try_from(index).ok()?))
    }

    fn first_axle(&self) -> Option<&sim_protocol::AxleInfo> {
        self.welcome.as_ref()?.vehicle.axles.first()
    }
}

/// Reads the vehicle, exercise and rules files (and on the streets the network's pack, the rules profile and the
/// traffic the exercise says), builds the simulation, starts a real-time server and greets it. Returns the network
/// too, for drawing.
fn start_server(
    [vehicle_path, exercise_path, rules_path]: &[String; 3],
    world: Option<[String; 2]>,
    seed: u64,
) -> Result<(Client, Welcome, Option<Arc<RoadMap>>), String> {
    let read = |path: &String| {
        std::fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))
    };
    let mut vehicle = VehicleParams::from_toml(&read(vehicle_path)?)
        .map_err(|e| format!("{vehicle_path}: {e}"))?;
    // All game modes start with the key off. Recordings bring their own start setting.
    vehicle.engine_at_start = Some(EngineAtStart::Off);
    let exercise_text = read(exercise_path)?;
    let exercise =
        Exercise::from_toml(&exercise_text).map_err(|e| format!("{exercise_path}: {e}"))?;
    // Which other drivers the drive has is the exercise's to say; nothing the game sets changes it (rules 18, 24).
    let traffic = traffic_of(&exercise_text).map_err(|e| format!("{exercise_path}: {e}"))?;
    let rules = SimConfig::rules_from_toml(&vehicle, &read(rules_path)?)
        .map_err(|e| format!("{rules_path}: {e}"))?;
    let (world, road) = match world {
        None if traffic != TrafficChoice::None => {
            return Err(format!(
                "{exercise_path}: the traffic drives on a road network, and the exercise was started without one"
            ));
        }
        None => (None, None),
        Some([pack_path, profile_path]) => {
            let bytes =
                std::fs::read(&pack_path).map_err(|e| format!("cannot read {pack_path}: {e}"))?;
            let map = sim_core::road_network::pack::unpack(&bytes)
                .map_err(|e| format!("{pack_path}: {e}"))?;
            let profile = Profile::from_toml(&read(&profile_path)?)
                .map_err(|e| format!("{profile_path}: {e}"))?;
            let folder = Path::new(exercise_path).parent().unwrap_or(Path::new("."));
            let world = WorldConfig {
                traffic: traffic_setup(&traffic, folder)?,
                ..WorldConfig::new(&map, profile)
            };
            (Some(world), Some(Arc::new(map)))
        }
    };
    let config = SimConfig {
        vehicle,
        exercise,
        rules,
        world,
    };
    let sim = Sim::new_on(config, seed, road.clone())?;
    let client = sim_server::spawn(sim, Pacing::RealTime(Box::new(SystemClock::new())));
    let hello = ClientMessage::Hello {
        protocol_version: PROTOCOL_VERSION,
        build_id: "godot-bridge".to_string(),
    };
    client
        .send(&hello)
        .map_err(|e| format!("the simulation did not start: {e:?}"))?;
    loop {
        match client.recv() {
            Ok(ServerMessage::Welcome(welcome)) => return Ok((client, welcome, road)),
            // A first tick may come before the welcome if this thread was slow; the next update replaces it.
            Ok(ServerMessage::State(_)) => continue,
            Ok(other) => return Err(format!("the simulation answered the hello with {other:?}")),
            Err(error) => return Err(format!("the simulation did not answer: {error:?}")),
        }
    }
}

fn vector([x, y, z]: [f32; 3]) -> Vector3 {
    Vector3::new(x, y, z)
}

fn selector_letter(selector: Selector) -> &'static str {
    match selector {
        Selector::Park => "P",
        Selector::Reverse => "R",
        Selector::Neutral => "N",
        Selector::Drive => "D",
    }
}
