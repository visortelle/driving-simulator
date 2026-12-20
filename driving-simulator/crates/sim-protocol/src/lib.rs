//! sim-protocol: the messages between a client (the game, a test, an automation script) and the simulation
//! server. The types here are the wire contract and are independent of sim-core's internals: a change on the
//! wire is a change in this crate and a new `PROTOCOL_VERSION`. Encoding lives in `codec`; the client's side of
//! the timeline rule (see `ServerMessage`) in `timeline`.
//!
//! Units: metres, seconds, radians. Frames: +x right, +y up, -z forward (Godot's convention). Wheels are
//! ordered axle by axle from the front, left then right.

mod codec;
pub mod timeline;

use serde::{Deserialize, Serialize};

pub use codec::{DecodeError, PROTOCOL_VERSION, decode, encode};

/// From the client to the server.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ClientMessage {
    /// The first message: who the client is. The server answers `Welcome`.
    Hello {
        protocol_version: u16,
        build_id: String,
    },
    Input(InputFrame),
    Control(Control),
}

/// The driver's controls for one tick. Pedals 0 (released) to 65535 (pressed); steering -32767 (full left) to
/// 32767 (full right).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputFrame {
    /// The tick these controls are for. A lockstep server requires its next tick and applies the frame to it; a
    /// real-time server holds the frame's held controls for every tick until another frame arrives, and applies
    /// its presses once, to the next tick.
    pub tick: u64,
    pub throttle: u16,
    pub brake: u16,
    /// The clutch pedal, 0 (released) to 65535 (pressed).
    pub clutch: u16,
    pub steer: i16,
    /// The steering comes from a wheel; off for a keyboard and a gamepad.
    pub steer_from_wheel: bool,
    pub handbrake: bool,
    pub horn: bool,
    /// The starter, held to turn the engine.
    pub starter: bool,
    /// Where a shifter's lever is; `Lever::None` without one.
    pub lever: Lever,
    /// The tipping body's two held controls: raise it, lower it.
    pub tipping_up: bool,
    pub tipping_down: bool,
    pub look: Look,
    /// Switches pressed since the last frame, as bits of `presses`; each acts once.
    pub presses: u32,
}

/// The bits of `InputFrame::presses`.
pub mod presses {
    pub const INDICATE_LEFT: u32 = 1 << 0;
    pub const INDICATE_RIGHT: u32 = 1 << 1;
    pub const HAZARD: u32 = 1 << 2;
    /// One step of the light switch: off, dipped, main beam, off.
    pub const LIGHTS: u32 = 1 << 3;
    /// One step of the wiper switch: off, slow, fast, off.
    pub const WIPERS: u32 = 1 << 4;
    pub const PARK: u32 = 1 << 5;
    pub const REVERSE: u32 = 1 << 6;
    pub const NEUTRAL: u32 = 1 << 7;
    pub const DRIVE: u32 = 1 << 8;
    /// The lever one slot or one gear up, and down.
    pub const GEAR_UP: u32 = 1 << 9;
    pub const GEAR_DOWN: u32 = 1 << 10;
    /// The range switch and the splitter's: each switches the one chosen ahead.
    pub const RANGE: u32 = 1 << 11;
    pub const SPLIT: u32 = 1 << 12;
    /// The ignition: on or off.
    pub const IGNITION: u32 = 1 << 13;
    /// A unit's own controls, acting on every unit that declares them: couple or uncouple, lower or raise the
    /// supports, lift or lower the liftable axles.
    pub const COUPLING: u32 = 1 << 14;
    pub const SUPPORTS: u32 = 1 << 15;
    pub const LIFT_AXLE: u32 = 1 << 16;
}

/// Where a shifter's lever is: no lever, neutral, a slot 1 to 8, or R.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lever {
    #[default]
    None,
    Neutral,
    Slot1,
    Slot2,
    Slot3,
    Slot4,
    Slot5,
    Slot6,
    Slot7,
    Slot8,
    Reverse,
}

/// Where the driver looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Look {
    #[default]
    Ahead,
    LeftShoulder,
    LeftMirror,
    CentreMirror,
    RightMirror,
    RightShoulder,
}

/// What the client asks of the server besides driving. Six of them change the timeline (`Control::change`); the
/// server answers each of those at once, with a `State` of the new epoch or with `Declined` (see `ServerMessage`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Control {
    /// Stops the real-time clock; no ticks run until `Resume`.
    Pause,
    Resume,
    /// Starts a new attempt: the car goes back to its start at the next live tick. Declined while a replay plays.
    Reset,
    /// Asks for a checkpoint: the simulation's complete state, the driver's controls the server has accepted for
    /// the coming ticks (the held controls, a pending reset) and when those ticks fall due on its clock; the bytes
    /// are checksummed. The server answers `Snapshot`.
    Snapshot,
    /// Replaces the state, the accepted controls and the tick timing with a checkpoint's bytes (from a `Snapshot`
    /// answer); timing from another clock is dropped and ticks start afresh. Recording starts afresh from the
    /// restored state.
    Restore(Vec<u8>),
    /// Asks for the replay recorded so far (or the one playing); the server answers `Replay`.
    GetReplay,
    /// Plays a replay file's bytes from its start; recorded inputs replace live input until a take-over.
    PlayReplay(Vec<u8>),
    /// Plays the replay playing, or the drive recorded so far when none plays, from its `tick` (the nearest key
    /// frame at or before it restored and the recorded inputs re-run up to it); recorded inputs replace live
    /// input until a take-over. `epoch`: the epoch in which the tick was read (a row of the fault list belongs to
    /// one recording): in any other epoch the server declines, and nothing changes (review of slice 3, round 5,
    /// rule 5).
    PlayFrom {
        tick: u64,
        epoch: u64,
    },
    /// Plays as `PlayFrom` does, for a moment the client wants to watch, a row of the fault list: from `from`, or
    /// from the first tick the replay playing or the drive's recording still holds when `from` is before it. A
    /// drive's recording forgets its oldest part past its bound and starts afresh at a restored checkpoint, and
    /// only the server knows where it starts when the request arrives. Declined, with nothing changed, when
    /// `moment` itself is before what is held, and in any epoch but `epoch`, as `PlayFrom` is.
    PlayMoment {
        from: u64,
        moment: u64,
        epoch: u64,
    },
    /// Continues with live input from `tick` of the replay playing, or of the recording so far when none plays:
    /// the nearest key frame before it is restored and the recorded inputs re-run up to it.
    TakeOver {
        tick: u64,
    },
}

/// The changes of the timeline, five of them for the six controls that ask for one: a refusal names one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Change {
    Reset,
    Restore,
    PlayReplay,
    PlayFrom,
    TakeOver,
}

impl Control {
    /// The change of the timeline this control asks for, if any: a restart, a restored checkpoint, a replay,
    /// playing from a tick, a take-over.
    pub fn change(&self) -> Option<Change> {
        match self {
            Control::Reset => Some(Change::Reset),
            Control::Restore(_) => Some(Change::Restore),
            Control::PlayReplay(_) => Some(Change::PlayReplay),
            Control::PlayFrom { .. } | Control::PlayMoment { .. } => Some(Change::PlayFrom),
            Control::TakeOver { .. } => Some(Change::TakeOver),
            Control::Pause | Control::Resume | Control::Snapshot | Control::GetReplay => None,
        }
    }
}

/// From the server to the client. The timeline rule: the server counts the changes of the timeline it has carried
/// out (`Control::change`), and every message carries that count, its epoch, as it was when the message was
/// produced. A change carried out is answered at once with a `State` of the new epoch (with no events: a jump in
/// time is no tick); a change refused is answered with `Declined`, which names it and leaves the epoch as it was.
/// So a client can drop all that a change replaced (whatever is of an older epoch), keep all that a refused change
/// did not, and never waits for an answer that does not come (`timeline::Timeline` does this).
// The welcome, the largest, comes once a connection: a box for it would save nothing.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ServerMessage {
    Welcome(Welcome),
    /// The client's hello, or a message, was refused (another protocol version); the server ignores it.
    Refused {
        reason: String,
        epoch: u64,
    },
    /// The state after a tick, for drawing, with that tick's events; or, answering a change of the timeline, the
    /// state it led to, with no events.
    State(StateUpdate),
    /// A change of the timeline the server did not carry out, and why (for people); the epoch is unchanged.
    Declined {
        change: Change,
        reason: String,
        epoch: u64,
    },
    /// A checkpoint (bytes the client keeps and may give back to `Restore`), the tick it was taken at, and the
    /// hash of the simulation's state.
    Snapshot {
        tick: u64,
        state_hash: u64,
        bytes: Vec<u8>,
        epoch: u64,
    },
    /// A replay file's bytes.
    Replay {
        bytes: Vec<u8>,
        epoch: u64,
    },
    /// A message could not be used; the reason is for people.
    Error {
        message: String,
        epoch: u64,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Welcome {
    pub protocol_version: u16,
    /// The simulation's build: snapshots and replays only restore into the same build.
    pub build_id: String,
    pub ticks_per_second: u32,
    /// The tick the simulation is at.
    pub tick: u64,
    pub vehicle: VehicleInfo,
    pub exercise: ExerciseInfo,
    /// The rules preset the drive is judged with, as "<name> v<version>".
    pub rules: String,
    /// The streets driven on, if any.
    pub world: Option<WorldInfo>,
    /// The traffic's kinds of vehicle, in the order `NearVehicle::kind` counts them; empty without traffic.
    pub vehicle_kinds: Vec<VehicleKind>,
    /// The epoch the session starts in (see `ServerMessage`).
    pub epoch: u64,
}

/// The road network driven on, by name and content fingerprint (a client draws it from the same pack, and can check
/// it has that one), and the country's rules profile as "<name> v<version>".
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorldInfo {
    pub network: String,
    pub fingerprint: u64,
    pub profile: String,
}

/// The exercise as the simulation judges it, for drawing it exactly: rectangles as [x0, z0, x1, z1] on the
/// ground (x east, z south), cones as [x, z, radius].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExerciseInfo {
    /// The exercise's stable name: its texts are found under it.
    pub key: String,
    pub speed_limit_kmh: f32,
    /// Painted lines; touching one is a fault.
    pub lines: Vec<[f32; 4]>,
    pub cones: Vec<[f32; 3]>,
    pub parked_cars: Vec<[f32; 4]>,
    /// Paint for orientation, never judged.
    pub markings: Vec<[f32; 4]>,
    /// The bay or space to park in.
    pub bay: Option<[f32; 4]>,
    pub kerb: Option<[f32; 4]>,
    pub stop_line: Option<[f32; 4]>,
    /// Where the car must stop, just before the stop line.
    pub stop_zone: Option<[f32; 4]>,
    pub finish: Option<[f32; 4]>,
    /// The road network's route the exercise follows, by name.
    pub route: Option<String>,
}

/// The car as its file describes it, every place in the car's frame (x right, y up, z backwards, the origin at the
/// centre of mass): the box the simulation judges by, and what the client draws.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VehicleInfo {
    pub name: String,
    pub class: VehicleClass,
    pub cab: CabInfo,
    /// Centre of the outline's box, the box the simulation judges by.
    pub body_center: [f32; 3],
    pub body_half_extents: [f32; 3],
    /// From the front to the rear, two wheels each: the wheels of `StateUpdate::wheels`.
    pub axles: Vec<AxleInfo>,
    /// The parts to draw, at most 32.
    pub parts: Vec<PartInfo>,
    /// The ten lamps: on each side a head lamp, a brake lamp, a reversing lamp and two indicators.
    pub lamps: Vec<LampInfo>,
    /// The driver's eye.
    pub eye: [f32; 3],
}

/// Class of the driven vehicle, independent of the kinds used for traffic.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VehicleClass {
    Car,
    Van,
    Truck,
    TractorUnit,
}

/// Static cab geometry in the model's frame. The eye stays in VehicleInfo.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CabInfo {
    #[serde(deserialize_with = "read_mirrors")]
    pub mirrors: Vec<MirrorInfo>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct MirrorInfo {
    pub look: Look,
    pub center: [f32; 3],
    pub normal: [f32; 3],
    pub width: f32,
    pub height: f32,
}

/// Bound the sequence before reserving space, even for an edited message. With no
/// reliable count, refuse the fourth entry before attempting to decode its fields.
fn read_mirrors<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<MirrorInfo>, D::Error> {
    use serde::de::{DeserializeSeed, Error, SeqAccess, Visitor};

    struct Mirrors;
    impl<'de> Visitor<'de> for Mirrors {
        type Value = Vec<MirrorInfo>;

        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            write!(f, "at most three cab.mirrors entries")
        }

        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            if let Some(n) = seq.size_hint().filter(|&n| n > 3) {
                return Err(A::Error::invalid_length(n, &self));
            }
            let mut mirrors = Vec::new();
            while mirrors.len() < 3 {
                let Some(mirror) = seq.next_element()? else {
                    return Ok(mirrors);
                };
                mirrors.push(mirror);
            }
            seq.next_element_seed(self)?;
            Ok(mirrors)
        }
    }
    impl<'de> DeserializeSeed<'de> for Mirrors {
        type Value = ();

        fn deserialize<T: serde::Deserializer<'de>>(self, _: T) -> Result<(), T::Error> {
            Err(T::Error::invalid_length(4, &self))
        }
    }
    d.deserialize_seq(Mirrors)
}

/// An axle's two wheels.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AxleInfo {
    /// One tyre's radius and width.
    pub wheel_radius: f32,
    pub wheel_width: f32,
    /// The axle's middle at rest.
    pub center: [f32; 3],
    /// From one wheel's middle to the other's.
    pub track: f32,
    /// Each wheel's tyres, sideways from the wheel's middle: one place for a wheel of one tyre, two for twin tyres.
    pub tyres: Vec<f32>,
}

/// A part of the car to draw: a box from `center - half_extents` to `center + half_extents` whose top face is
/// narrowed by the insets, so a windscreen or a bonnet slopes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PartInfo {
    pub role: PartRole,
    pub center: [f32; 3],
    pub half_extents: [f32; 3],
    pub inset_front: f32,
    pub inset_rear: f32,
    pub inset_sides: f32,
}

/// What a part is, which gives it its look; glass alone is seen through from the driver's seat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PartRole {
    Body,
    Glass,
    Cargo,
    Bed,
    Frame,
    Trim,
}

/// A lamp: a box at its place, which the client lights from the state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LampInfo {
    pub kind: LampKind,
    pub center: [f32; 3],
    pub half_extents: [f32; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LampKind {
    Head,
    Brake,
    Reversing,
    /// The indicators of each side.
    Left,
    Right,
}

/// A kind of vehicle of the traffic (a car, a van), sent once, in the welcome: a kind's size never changes, so no
/// state repeats it (see `NearVehicle`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VehicleKind {
    /// The traffic data's name for it, for choosing its model.
    pub name: String,
    /// Its box in metres: width (across its heading), height and length (along its heading).
    pub size: [f32; 3],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StateUpdate {
    /// Ticks done; this is the state after tick `tick - 1`.
    pub tick: u64,
    /// Centre of mass in the world.
    pub position: [f32; 3],
    /// Orientation as a quaternion (x, y, z, w).
    pub rotation: [f32; 4],
    /// Speed along the car's forward axis in km/h; negative when rolling backwards.
    pub speed_kmh: f32,
    pub selector: Selector,
    pub drivetrain: DrivetrainState,
    pub controls: ControlsState,
    pub wheels: Vec<WheelState>,
    /// What happened during this tick.
    pub events: Vec<Event>,
    /// Set while a replay plays: the ticks it covers.
    pub replay: Option<ReplayProgress>,
    pub exercise: ExerciseState,
    /// The speed limit where the car is (on the streets its lane's, else the exercise's), km/h.
    pub speed_limit_kmh: f32,
    /// On the streets: every signal group's light, in the order of the network's groups.
    pub lights: Vec<Light>,
    /// On a route: how far along it the car is.
    pub route: Option<RouteProgress>,
    /// The other road users within the simulation's drawing radius of the player's car, driving and parked, nearest
    /// first and ties by identity, so the order never depends on how the simulation stores them (see
    /// `NearVehicle`); empty without traffic.
    pub vehicles_near: Vec<NearVehicle>,
    /// The epoch the update was produced in (see `ServerMessage`).
    pub epoch: u64,
}

/// The instruments read the simulation's engine and lamps, including during replay.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DrivetrainState {
    pub ignition: bool,
    pub engine: EnginePhase,
    pub lamps: EngineLamps,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EnginePhase {
    Stopped,
    Turning,
    Running,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineLamps {
    pub battery: bool,
    pub oil: bool,
    pub engine: bool,
    pub wait: bool,
}

/// A road user near the player's car, a driving vehicle or a parked car, for drawing. The game keeps one drawn
/// vehicle per road user by its `id` and glides it between two states, as it does the player's car.
///
/// Every byte of it is sent sixty times a second for every vehicle near, on every platform, so it is the smallest
/// record that lets the game draw without guessing: on the district 29 bytes for a driving vehicle and 33 for a
/// parked car, a byte or two more where the numbers in its identity pass 127
/// (`crates/sim-server/tests/traffic_messages.rs` measures them). How:
/// - The identity is in every record. The list is nearest first, so a road user's place in it changes; and a client
///   keeps only the newest state of an epoch (`timeline`), so anything sent only once per vehicle could be lost
///   with a state it never read.
/// - The identity goes as its high and low 32 bits, each a varint: on the district 2 bytes for a driving vehicle and
///   6 for a parked car, where one u64 takes 5 or 6 for a vehicle of any entry but the first (the simulation keeps
///   the entry in the high bits) and 10 for a parked car (its mark fills them). Each half is a number the game reads
///   exactly.
/// - The size is its kind's, sent once in `Welcome::vehicle_kinds`: 12 bytes a record less. A kind's size never
///   changes, and a replay or checkpoint of another world, its traffic included, is refused, so the table holds
///   for the whole connection.
/// - The colour goes as its red, green and blue: an index into its kind's colours would save 2 bytes, but needs
///   the colours in the welcome and an index the simulation's view does not give.
/// - The indicator gives its side only. The simulation decides when a vehicle indicates, not the rhythm of its lamp,
///   which the game flashes from the state's tick; nothing judged depends on it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct NearVehicle {
    /// The simulation's identity of the road user, high 32 bits first: unique among the road users while it is on
    /// the road. A key, nothing else.
    pub id: [u32; 2],
    /// An index into `Welcome::vehicle_kinds`.
    pub kind: u8,
    /// Red, green, blue.
    pub colour: [u8; 3],
    /// The centre of its box on the ground, [x, z].
    pub position: [f32; 2],
    /// The way its front faces, a unit vector on the ground, [x, z].
    pub heading: [f32; 2],
    /// Its speed along its heading in m/s (the other drivers do not reverse).
    pub speed_mps: f32,
    /// Its brake lamps are lit.
    pub braking: bool,
    pub indicator: Indicator,
    /// A parked car, which never moves; otherwise a driving vehicle.
    pub parked: bool,
}

/// A traffic light.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Light {
    Red,
    RedAmber,
    Green,
    Amber,
}

/// Progress along a route: the step (an index into the route's lanes, junction paths left out) and whether the car
/// is off the route now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouteProgress {
    pub step: u32,
    pub off_route: bool,
}

/// The current attempt at the exercise.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExerciseState {
    /// The tick the attempt began at (the start, or the last reset).
    pub started_at: u64,
    /// The faults of the attempt, in the order they were raised.
    pub faults: Vec<Fault>,
    /// The tick the exercise was finished at, once finished.
    pub finished_at: Option<u64>,
    /// The emergency stop's signal: the tick it came, once it has.
    pub stop_signal_at: Option<u64>,
}

/// One fault: when, what, where, how serious.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fault {
    /// The tick it happened at: for moving off, reversing and a turn in the first 0.3 m of a movement, where that
    /// began (the fault is raised once the movement is confirmed); otherwise the state in which it was raised.
    pub tick: u64,
    /// The kind's stable key, also the key of its explanation (`fault.<kind>.what`, `fault.<kind>.why`).
    pub kind: String,
    /// Where the car's centre was on the ground, [x, z].
    pub position: [f32; 2],
    pub tier: Tier,
    pub points: u32,
    /// For a contact with another vehicle: the player's speed and the other's then, km/h.
    pub speeds_kmh: Option<[f32; 2]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tier {
    Yellow,
    Red,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplayProgress {
    pub start_tick: u64,
    pub end_tick: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WheelState {
    /// Wheel centre in the car's frame.
    pub center: [f32; 3],
    /// Steering angle, positive to the right.
    pub steer: f32,
    /// Rotation about the axle in [0, 2π), growing while rolling forward.
    pub spin: f32,
    pub in_contact: bool,
}

/// The automatic selector's positions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Selector {
    Park,
    Reverse,
    Neutral,
    Drive,
}

/// The switchgear and the driver's gaze, as the simulation holds them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControlsState {
    pub indicator: Indicator,
    pub hazard: bool,
    /// Whether the flashing lamps (the indicator's, or all four with the hazard lights) are lit at this tick.
    pub flash_on: bool,
    pub lights: Lights,
    pub wipers: Wipers,
    pub horn: bool,
    pub look: Look,
    /// The brake pedal was pressed during the tick.
    pub brake_lamps: bool,
    /// The handbrake was applied during the tick.
    pub handbrake: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Indicator {
    Off,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lights {
    Off,
    Dipped,
    Main,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Wipers {
    Off,
    Slow,
    Fast,
}

/// Why a starter press was refused or a turn was interrupted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StarterRefusal {
    IgnitionOff,
    Running,
    Selector,
    Clutch,
    Neutral,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    Reset,
    SelectorMoved(Selector),
    /// The selector was pressed toward this position, but the car did not allow it (moving, or the brake not
    /// pressed to leave P).
    SelectorRefused(Selector),
    /// A fault of this kind (its key) was raised; the fault itself is in `ExerciseState::faults`.
    Fault(String),
    /// The emergency stop's signal: stop now.
    StopSignal,
    /// The exercise is finished.
    Finished,
    EngineStarted,
    StarterRefused(StarterRefusal),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn welcome() -> ServerMessage {
        ServerMessage::Welcome(Welcome {
            protocol_version: PROTOCOL_VERSION,
            build_id: "test".to_string(),
            ticks_per_second: 60,
            tick: 0,
            vehicle: VehicleInfo {
                name: "sedan".to_string(),
                class: VehicleClass::Car,
                cab: CabInfo {
                    mirrors: vec![MirrorInfo {
                        look: Look::LeftMirror,
                        center: [-1.01, 0.51, -0.22],
                        normal: [0.301, 0.018, 0.953],
                        width: 0.18,
                        height: 0.11,
                    }],
                },
                body_center: [0.0, 0.1, 0.05],
                body_half_extents: [0.9, 0.65, 2.35],
                axles: [(0.48, 0.3, -2.87), (0.46, 0.28, -1.27), (0.5, 0.32, 2.53)]
                    .map(|(wheel_radius, wheel_width, z)| AxleInfo {
                        wheel_radius,
                        wheel_width,
                        center: [0.0, wheel_radius - 1.0, z],
                        track: 1.9,
                        tyres: if z > 0.0 {
                            vec![-0.184, 0.184]
                        } else {
                            vec![0.0]
                        },
                    })
                    .to_vec(),
                // Every role and every kind of lamp once, so each word goes through the codec.
                parts: [
                    PartRole::Body,
                    PartRole::Glass,
                    PartRole::Cargo,
                    PartRole::Bed,
                    PartRole::Frame,
                    PartRole::Trim,
                ]
                .map(|role| PartInfo {
                    role,
                    center: [0.0, 0.3, -0.2],
                    half_extents: [0.9, 0.25, 2.35],
                    inset_front: 0.35,
                    inset_rear: 0.0,
                    inset_sides: 0.05,
                })
                .to_vec(),
                lamps: [
                    LampKind::Head,
                    LampKind::Brake,
                    LampKind::Reversing,
                    LampKind::Left,
                    LampKind::Right,
                ]
                .map(|kind| LampInfo {
                    kind,
                    center: [-0.56, -0.04, -2.36],
                    half_extents: [0.16, 0.06, 0.02],
                })
                .to_vec(),
                eye: [-0.37, 0.62, 0.55],
            },
            exercise: ExerciseInfo {
                key: "district".to_string(),
                speed_limit_kmh: 50.0,
                lines: Vec::new(),
                cones: Vec::new(),
                parked_cars: Vec::new(),
                markings: Vec::new(),
                bay: None,
                kerb: None,
                stop_line: None,
                stop_zone: None,
                finish: None,
                route: None,
            },
            rules: "default v5".to_string(),
            world: Some(WorldInfo {
                network: "district".to_string(),
                fingerprint: 0xc8d4_0bfd_0edb_b880,
                profile: "generic right v1".to_string(),
            }),
            vehicle_kinds: vec![
                VehicleKind {
                    name: "car".to_string(),
                    size: [1.8, 1.45, 4.4],
                },
                VehicleKind {
                    name: "van".to_string(),
                    size: [2.0, 2.2, 5.4],
                },
            ],
            epoch: 0,
        })
    }

    #[test]
    fn the_welcome_decoder_refuses_a_fourth_mirror_and_an_oversized_count() {
        let ServerMessage::Welcome(mut w) = welcome() else {
            unreachable!()
        };
        let mirrors = &mut w.vehicle.cab.mirrors;
        mirrors.resize(4, mirrors[0]);
        let encoded = postcard::to_stdvec(mirrors).unwrap();
        let four = encode(&ServerMessage::Welcome(w));
        let at = four
            .windows(encoded.len())
            .position(|b| b == encoded)
            .unwrap();
        let mut huge = four.clone();
        huge.splice(at..at + 1, postcard::to_stdvec(&usize::MAX).unwrap());
        for malformed in [four, huge] {
            assert!(matches!(
                decode::<ServerMessage>(&malformed),
                Err(DecodeError::Malformed(_))
            ));
        }
    }

    #[test]
    fn messages_round_trip_through_the_codec() {
        let messages = [
            ClientMessage::Hello {
                protocol_version: PROTOCOL_VERSION,
                build_id: "test".into(),
            },
            ClientMessage::Input(InputFrame {
                tick: 7,
                throttle: 65535,
                brake: 0,
                clutch: 40_000,
                steer: -32767,
                steer_from_wheel: true,
                handbrake: true,
                horn: true,
                starter: true,
                lever: Lever::Slot5,
                tipping_up: true,
                tipping_down: true,
                look: Look::RightShoulder,
                presses: presses::INDICATE_LEFT | presses::DRIVE | presses::LIFT_AXLE,
            }),
            ClientMessage::Control(Control::Restore(vec![1, 2, 3])),
            ClientMessage::Control(Control::PlayMoment {
                from: 1_320,
                moment: 1_500,
                epoch: 3,
            }),
        ];
        for message in messages {
            assert_eq!(decode::<ClientMessage>(&encode(&message)), Ok(message));
        }
        let update = ServerMessage::State(state());
        let welcome = welcome();
        let declined = ServerMessage::Declined {
            change: Change::PlayReplay,
            reason: "replay refused: not a replay file".to_string(),
            epoch: 2,
        };
        for message in [update, welcome, declined] {
            assert_eq!(decode::<ServerMessage>(&encode(&message)), Ok(message));
        }
    }

    fn state() -> StateUpdate {
        StateUpdate {
            tick: 3,
            position: [1.0, 0.5, -2.0],
            rotation: [0.0, 0.0, 0.0, 1.0],
            speed_kmh: 12.5,
            selector: Selector::Reverse,
            drivetrain: DrivetrainState {
                ignition: true,
                engine: EnginePhase::Running,
                lamps: EngineLamps {
                    battery: false,
                    oil: false,
                    engine: false,
                    wait: false,
                },
            },
            controls: ControlsState {
                indicator: Indicator::Left,
                hazard: false,
                flash_on: true,
                lights: Lights::Main,
                wipers: Wipers::Slow,
                horn: false,
                look: Look::CentreMirror,
                brake_lamps: true,
                handbrake: true,
            },
            wheels: vec![
                WheelState {
                    center: [0.8, -0.2, -1.1],
                    steer: 0.1,
                    spin: 3.0,
                    in_contact: true,
                };
                6
            ],
            events: vec![
                Event::SelectorMoved(Selector::Reverse),
                Event::Fault("line_touched".to_string()),
                Event::Finished,
            ],
            replay: Some(ReplayProgress {
                start_tick: 0,
                end_tick: 600,
            }),
            exercise: ExerciseState {
                started_at: 0,
                // A fault without speeds, and a contact with both: the player's and the other's.
                faults: vec![
                    Fault {
                        tick: 2,
                        kind: "line_touched".to_string(),
                        position: [10.5, -3.25],
                        tier: Tier::Yellow,
                        points: 1,
                        speeds_kmh: None,
                    },
                    Fault {
                        tick: 3,
                        kind: "vehicle_contact".to_string(),
                        position: [10.75, -4.5],
                        tier: Tier::Red,
                        points: 1,
                        speeds_kmh: Some([38.5, 12.25]),
                    },
                ],
                finished_at: Some(3),
                stop_signal_at: None,
            },
            speed_limit_kmh: 50.0,
            lights: vec![Light::Red, Light::RedAmber, Light::Green, Light::Amber],
            route: Some(RouteProgress {
                step: 4,
                off_route: true,
            }),
            // A driving vehicle braking with its right indicator on, and a parked car.
            vehicles_near: vec![
                NearVehicle {
                    id: [3, 41],
                    kind: 1,
                    colour: [70, 110, 70],
                    position: [1.625, -380.25],
                    heading: [0.6, -0.8],
                    speed_mps: 8.75,
                    braking: true,
                    indicator: Indicator::Right,
                    parked: false,
                },
                NearVehicle {
                    id: [u32::MAX, 17],
                    kind: 0,
                    colour: [176, 32, 32],
                    position: [-48.5, -204.75],
                    heading: [1.0, 0.0],
                    speed_mps: 0.0,
                    braking: false,
                    indicator: Indicator::Off,
                    parked: true,
                },
            ],
            epoch: 2,
        }
    }

    #[test]
    fn the_starting_lamps_phases_and_events_cross_the_wire() {
        let mut update = state();
        update.events = vec![Event::SelectorMoved(Selector::Reverse)];
        for reason in [
            StarterRefusal::IgnitionOff,
            StarterRefusal::Running,
            StarterRefusal::Selector,
            StarterRefusal::Clutch,
            StarterRefusal::Neutral,
        ] {
            update.events.push(Event::StarterRefused(reason));
        }
        update.events.push(Event::EngineStarted);
        // The codec carries each bit independently, even lamps which the simulation always lights together.
        for engine in [
            EnginePhase::Stopped,
            EnginePhase::Turning,
            EnginePhase::Running,
        ] {
            for bits in 0..32 {
                update.drivetrain = DrivetrainState {
                    ignition: bits & 1 != 0,
                    engine,
                    lamps: EngineLamps {
                        battery: bits & 2 != 0,
                        oil: bits & 4 != 0,
                        engine: bits & 8 != 0,
                        wait: bits & 16 != 0,
                    },
                };
                let message = ServerMessage::State(update.clone());
                assert_eq!(decode::<ServerMessage>(&encode(&message)), Ok(message));
            }
        }
        for invalid in [3_u8, 127] {
            assert!(matches!(
                decode::<EnginePhase>(&encode(&invalid)),
                Err(DecodeError::Malformed(_))
            ));
        }
    }

    /// The size of an input message at tick 0, as the game sends one every tick: every control at rest, and only the
    /// new controls at their widest (the clutch fully pressed, the lever in R, the four flags on, the eight new
    /// presses).
    #[test]
    fn an_input_message_takes_16_bytes_at_rest_and_20_with_only_the_new_controls_at_their_widest() {
        let rest = InputFrame::default();
        let widest = InputFrame {
            clutch: u16::MAX,
            steer_from_wheel: true,
            starter: true,
            lever: Lever::Reverse,
            tipping_up: true,
            tipping_down: true,
            presses: presses::GEAR_UP
                | presses::GEAR_DOWN
                | presses::RANGE
                | presses::SPLIT
                | presses::IGNITION
                | presses::COUPLING
                | presses::SUPPORTS
                | presses::LIFT_AXLE,
            ..rest
        };
        let cases = [
            ("every control at rest", rest, 16),
            ("only the new controls at their widest", widest, 20),
        ];
        for (what, frame, bytes) in cases {
            let size = encode(&ClientMessage::Input(frame)).len();
            println!("an input message at tick 0 with {what}: {size} bytes");
            assert_eq!(
                size, bytes,
                "an input message with {what}: its form changed, so PROTOCOL_VERSION goes up"
            );
        }
    }

    #[test]
    fn exactly_the_six_timeline_controls_are_changes() {
        let changes: Vec<Option<Change>> = [
            Control::Pause,
            Control::Resume,
            Control::Reset,
            Control::Snapshot,
            Control::Restore(vec![]),
            Control::GetReplay,
            Control::PlayReplay(vec![]),
            Control::PlayFrom { tick: 1, epoch: 0 },
            Control::PlayMoment {
                from: 1,
                moment: 2,
                epoch: 0,
            },
            Control::TakeOver { tick: 1 },
        ]
        .iter()
        .map(Control::change)
        .collect();
        // Playing from a tick and playing a moment are the same change of the timeline, so a client's `Timeline`
        // and a refusal's name need nothing new.
        assert_eq!(
            changes,
            [
                None,
                None,
                Some(Change::Reset),
                None,
                Some(Change::Restore),
                None,
                Some(Change::PlayReplay),
                Some(Change::PlayFrom),
                Some(Change::PlayFrom),
                Some(Change::TakeOver)
            ]
        );
    }

    #[test]
    fn other_versions_and_damaged_bytes_are_refused() {
        for found in [14_u16, 13] {
            let previous = postcard::to_stdvec(&(found, Control::Pause)).unwrap();
            assert_eq!(
                decode::<Control>(&previous),
                Err(DecodeError::Version { found })
            );
        }
        let other = postcard::to_stdvec(&(PROTOCOL_VERSION + 1, Control::Pause)).unwrap();
        assert_eq!(
            decode::<Control>(&other),
            Err(DecodeError::Version {
                found: PROTOCOL_VERSION + 1
            })
        );
        // A client of version 9, whose input frames carry none of the vehicles' new controls, is refused from its
        // hello on, and the reason names both versions.
        let older_hello = ClientMessage::Hello {
            protocol_version: 9,
            build_id: "an older game".to_string(),
        };
        let older = postcard::to_stdvec(&(9u16, older_hello)).unwrap();
        let refused = decode::<ClientMessage>(&older).unwrap_err();
        assert_eq!(refused, DecodeError::Version { found: 9 });
        assert_eq!(
            refused.to_string(),
            "message of protocol version 9, this side speaks version 15"
        );
        let mut long = encode(&Control::Pause);
        long.push(0);
        assert!(matches!(
            decode::<Control>(&long),
            Err(DecodeError::Malformed(_))
        ));
        assert!(matches!(
            decode::<Control>(&[]),
            Err(DecodeError::Malformed(_))
        ));
    }
}
