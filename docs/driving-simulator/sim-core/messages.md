---
id: 01a2516d-7d8b-7601-adc4-d5886155fb68
title: The messages and the server
type: topic
visibility: internal
status: current
updated: 2026-12-14T01:28Z
rev: cb055619033addefab855db66998382a687cf82f
tasks:
  - T-2091
  - T-2098
  - T-2202
  - T-2203
  - T-2204
  - T-2251
  - T-2181
  - T-2209
  - T-2277
  - T-2259
  - T-2205
spec: []
code:
  - driving-simulator/crates/sim-protocol/src
  - driving-simulator/crates/sim-server/src
---
# The messages and the server

## In short

The game and the simulation talk only in messages. The client sends a hello, an input frame for each tick and
controls. The server answers with a welcome, a state after every tick and the answers to the controls. Every message
is the protocol's version followed by the message, and a client of another version is refused. The server paces the
ticks in real time for the game, or one tick per input frame for tests. Every change of the timeline is answered at
once, and every message of the server carries the epoch it was produced in, so a client never acts on what a change
replaced. This page gives the detail behind [the simulation's page](README.md).

## The detail

### The wire types

The protocol has its own types, not the simulation's. A change on the wire is then a deliberate change in
`sim-protocol` and a new protocol version, never a side effect of a change inside the simulation. The server translates
between the two in `convert.rs`, press bit by press bit, look by look and lever level by level; bits no press stands
for are ignored.

Every message is the protocol version followed by the message, both in postcard. `codec.rs` is the only file that
knows the format, so replacing postcard changes it alone. Protocol 15 sends the class and mirrors in the welcome with
[what the vehicle's file draws](../sim-vehicles/description.md#what-is-drawn). A row of the fault list has a control of
its own, `PlayMoment`. The state carries as many wheels as the vehicle has. The input frame
carries the controls of the vehicles to come. The state carries
[the road users near the player's car](../sim-traffic/messages.md) and a contact's two speeds in its fault, and the
welcome the traffic's kinds of vehicle.

Bytes of another version are refused before they are read. Bytes that do not decode, or bytes left over after the
message, are answered with an error.

### The messages

From the client:

- `Hello` gives the client's protocol version and a name for its build. The server answers `Welcome`, or `Refused` for another version.
- `Input` is an input frame: the tick it is for, the pedals, the steering, the handbrake, the horn, the look and the presses as bits. It also carries the clutch and the lever's level, which only a manual gearbox reads. The ignition toggles on a press of bit 13. The starter stays active while held. The wheel flag and both tipping controls remain unread.
- `Control` is one of `Pause`, `Resume`, `Reset`, `Snapshot`, `Restore`, `GetReplay`, `PlayReplay`, `PlayFrom`, `PlayMoment` and `TakeOver`.

From the server, each with its epoch:

- `Welcome`: the protocol version, the simulation's build id, the ticks a second and the tick it is at. It gives the name, class, outline and drawing. The eye stays in `VehicleInfo`. Its `CabInfo` holds up to three mirrors with look, placed centre, original normal, width and height in file order. The exercise geometry, preset name and traffic kinds follow. The road network comes with its fingerprint and its rules profile.
- `State`: the state after a tick, with that tick's events, or the state a change led to, with none.
- `Snapshot`, a checkpoint's bytes with its tick and state hash; `Replay`, a replay's bytes.
- `Declined`, a change of the timeline not carried out, naming it; `Refused`, a message of another protocol version; `Error`, a message that could not be used.

The state carries the applied look without repeating the class or cab. <!-- T-2259 -->

A state holds the tick, the car's position, rotation, speed and selector, the switches, the tick's events and a
replay's progress. It holds every wheel the car has, axle by axle from the front, left then right. It also holds the
attempt with its faults, the speed limit where the car is, every signal group's light, the route's progress and the
road users near the car. For [a manual gearbox](../sim-vehicles/drivetrain.md) the selector still gives the direction
of the gear taken, N, D or R. It carries neither the gear number nor the engine speed.

`DrivetrainState` gives the ignition, the engine phase (`Stopped`, `Turning` or `Running`) and four lamps for the
battery, oil, engine and diesel wait. The server sends these readings even when there are no events.
`EngineStarted` marks the firing tick. `StarterRefused` gives one reason, `IgnitionOff`, `Running`, `Selector`,
`Clutch` or `Neutral`. The [drivetrain](../sim-vehicles/drivetrain.md) defines when these events occur.

The readings take six bytes in every state message. A start adds one event byte and a refusal takes two,
including the reason. The input and welcome layouts are unchanged. Measured on an Apple M4 Pro (12 cores, 24 GB, macOS 26.5.2) with Rust 1.98.1 on 2026-12-14 from the repository root.

```sh
nix develop --command cargo test --locked --manifest-path driving-simulator/Cargo.toml -p sim-server \
  --test axles state_update_bytes -- --ignored --nocapture
```

### Two pacings

The host owns the simulation and handles messages and time, but takes the current time as an argument and never
waits. A thread wraps it with the system's clock, and no test sleeps: the real-time tests drive it with made-up times.
The thread waits for a message or for the next tick, whichever comes first. It then reads every message already
waiting before it runs the ticks due, so each tick uses the newest controls.

- Real time, for the game: a tick is due every 1/60 s, counted from a start instant so nothing drifts. Each tick uses the newest frame's held controls. A frame's presses wait for the next live tick, which applies them once and records them, so a frame held over several ticks never repeats a press.
- Lockstep, for tests and automation: one tick per input frame, at once. A frame for any tick but the one the simulation is at is refused.

In real time at most 6 overdue ticks run at once, and after a longer stall the missed time is dropped. Pause stops the
clock and resume does not burst. A replay held at its end asks for no wake-ups.

### Checkpoints

The `Snapshot` control returns a checkpoint, the server's own record. It holds the simulation's snapshot and what the
server has accepted for the coming ticks: the held controls, a pending reset and presses not yet applied. It also
holds the real-time schedule. Its format follows the snapshots': `DCHK`, version 3, a checksum over the whole body,
then postcard.

A host that restores a checkpoint on the same clock goes on exactly like the one that took it, if that one was
driving live and both are paused alike. A checkpoint holds neither the pause nor a replay being played: the
restoring host keeps its own pause and drives live input from the restored state. A schedule from another
clock is dropped, and ticks start afresh. A restore starts a new recording from the restored state. A replay, a
take-over or playing from a tick replaces the state and drops a pending reset and waiting presses.

### The timeline rule

Six controls change the timeline: `Reset`, `Restore`, `PlayReplay`, `PlayFrom`, `PlayMoment` and `TakeOver`. The two
that play from a tick are one kind of change, and a refusal of either names that kind. The server counts the
changes it carries out, its epoch, and every message it sends carries the epoch it was produced in. The epoch belongs
to the connection, so a checkpoint does not hold it. The server answers each change at once:

- carried out, with a state of the new epoch and no events, since a jump in time is no tick; a reset still acts with the next live tick;
- refused, with `Declined`, which names the change and keeps the epoch.

The client's side is `Timeline`, plain Rust with no input or output. It shows the newest state of its epoch and drops
anything older. While a change it asked for waits for its answer, it releases no event to act on, because the change
may replace them. On the answer it drops what the change replaced, or, on a refusal, releases everything in order, as if
the change had never been asked for. Every change is answered, so nothing waits for what cannot come.

A seeded test walks 160 sequences of 400 steps of controls, ticks and deliveries through a real host, and checks the
rule after every step.

A row of the fault list belongs to one recording, by rule 17 of
[the system model](../system-model.md#the-road-network). Choosing a row sends `PlayMoment` with the epoch its list
was read in. In any other epoch the server declines, and the client leaves things as they were. The seeded walk
chooses rows too.

`PlayMoment` carries the fault's tick and the requested start, up to three seconds earlier within the same attempt.
The server decides when the request arrives, since only it knows what it holds then. A drive's recording
[forgets its oldest part](recording.md) and starts afresh at a restored checkpoint, and a replay file can start
after a fault it lists. A fault still held plays from the tick asked for, or from the first tick held when that is
later. A fault no longer held is declined with `that moment is no longer recorded: the recording starts after it`,
and nothing changes. `PlayFrom` stays strict: a tick outside the recording is declined with the range it covers.

### The transports

The in-memory channel carries encoded bytes, not typed values, so every message goes through the codec in every test.
Dropping the client's end stops the server and waits for its thread.

Over the Transmission Control Protocol (TCP), each message goes as its length, four bytes little-endian, then its bytes.
Either side refuses a length over 64 MiB, so a damaged length cannot make it allocate without bound. The socket is
pumped into the same server loop as the channel. The server serves one client and closes the connection when a reply
cannot be sent, since the client would otherwise wait for it for ever.

### The runner without a screen

`sim-headless <scenario.toml> [--tcp] [--check] [--worlds <folder>]` runs a scenario in lockstep, in memory, or over TCP
on 127.0.0.1 with `--tcp`; the output is the same. It prints the car's path in comma-separated values with a heading,
one row a tick. A comment line follows for each fault, then the finish and stop-signal ticks, and last
`# final_tick=N state_hash=…`. With `--check` it fails unless the drive raised exactly the scenario's faults and
finished as the scenario says. A scenario on the streets reads its network's pack from `--worlds`, by default
`local/worlds`.
