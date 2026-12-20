---
id: 01a2516d-795d-791b-affc-08a83d61790e
title: The simulation and its server
visibility: internal
status: current
updated: 2026-12-14T03:36Z
rev: cb055619033addefab855db66998382a687cf82f
tasks:
  - T-2091
  - T-2101
  - T-2186
  - T-2184
  - T-2202
  - T-2183
  - T-2203
  - T-2181
  - T-2204
  - T-2251
  - T-2209
  - T-2096
  - T-2259
  - T-2205
  - T-2222
spec: []
code:
  - driving-simulator/crates/sim-core/src/lib.rs
  - driving-simulator/crates/sim-core/src/snapshot.rs
  - driving-simulator/crates/sim-core/src/replay.rs
  - driving-simulator/crates/sim-core/src/rng.rs
  - driving-simulator/crates/sim-core/src/fmath.rs
  - driving-simulator/crates/sim-core/build.rs
  - driving-simulator/crates/sim-protocol/src
  - driving-simulator/crates/sim-server/src
  - driving-simulator/data/scenarios
---
# The simulation and its server

## In short

The simulation is the Rust library that runs a drive. It advances in fixed ticks of 1/60 s and keeps its whole state,
the car, the switches, the fault engine, the road and the other drivers, in one value. A snapshot saves that value
whole. A replay is the input of every tick with a snapshot every 5 s, so any moment it holds can be watched again or
taken over. A server hosts one simulation on its own thread and talks to its client only in encoded messages. The rule
everyone must know is rule 4 of [the system model](../system-model.md#the-simulation): the same inputs give the same
states.

## How it behaves

### The clock and the state

1. The simulation advances only in ticks of 1/60 s, and the tick counter is its only time. <!-- T-2087 -->
2. A tick's whole input, a reset and the presses included, is the argument of its step, so recording it is enough to replay the tick. <!-- T-2087 -->
3. Two runs from the same seed with the same inputs give byte-equal states. <!-- T-2087 -->
4. A snapshot holds the whole state, the configuration included, and a run resumed from it equals the run that was never interrupted. <!-- T-2087 -->
5. A snapshot that is damaged, of another format or build, or holding values the simulation cannot run, is refused, and the running simulation stays as it was. <!-- T-2087 -->
6. A snapshot or a replay restores only in the build that made it, on the road network it was driven on. <!-- T-2087 -->

### Replays

7. The server records every tick driven live, and a replay holds the input of every tick it covers with a key frame every 5 s. <!-- T-2087 -->
8. A replay plays with its own inputs, and taking over at a tick continues from exactly the state the drive had there. <!-- T-2087 -->
9. A replay whose inputs do not lead to its key frames, byte for byte, is refused when it is loaded. <!-- T-2087 -->
10. Playback holds at the end of the replay until the client takes over. <!-- T-2087 -->

### The server

11. A client that speaks another protocol version is refused. <!-- T-2087 -->
12. In real time a tick falls due every 1/60 s counted from a start, so nothing drifts, and a stall of more than 6 ticks is dropped rather than raced through. <!-- T-2087 -->
13. In lockstep the server runs one tick per input frame and refuses a frame for any tick but the next. <!-- T-2087 -->
14. A press is applied once, by the next live tick, however long its frame is held. <!-- T-2087 -->
15. Every change of the timeline is answered at once, with the state it led to or with a refusal that names it. <!-- T-2087 -->
16. A checkpoint holds the simulation and what the server has accepted for the coming ticks. A host restored from it on the same clock goes on as the one that took it did while driving live. It holds no pause and no replay being played: the restored host keeps its own pause and plays nothing. <!-- T-2087 -->
17. A row of the fault list plays only in the epoch its list was read in, as rule 17 of [the system model](../system-model.md#the-road-network) asks. <!-- T-2087 -->
18. Every recorded drive in `data/scenarios/` runs through `sim-headless --check`, which fails unless the drive raises exactly the faults the file lists and finishes as it says. <!-- T-2087 -->
19. A drive's recording is held within 32 MiB, and a drive past that keeps driving while its recording forgets its oldest five seconds. Its newest key frame and the inputs after it are kept whatever they take. <!-- T-2181 -->
20. A row of the fault list plays whenever its fault is still recorded, from the tick asked for or from the recording's first tick when that is later. A row whose fault is no longer recorded is declined in plain words. The server decides when the request arrives. <!-- T-2251 -->

## Limits

What counts as a new build is deliberately coarse. Any changed byte of the simulation's or the road network's code
gives a new build, a comment or a test inside their `src/` included. So does any crate version in the lock file, any
edit of the build script or another version of the compiler. No tool can tell a harmless edit from one that changes
results. A replay refused is a nuisance, while a replay played wrongly would show faults that never happened.

A recording needs the same build, rules preset, exercise, road network, vehicle class and drawing.
The drawing includes the eye and the ordered mirrors.

A drive longer than the recording's bound loses its oldest part. A moment before what the recording still covers
can be neither watched again nor taken over, and the refusal names the ticks it does cover. The game's fault list
still offers a fault from the part that was lost, and marks no such row. Choosing it is answered that the moment is
no longer recorded. See [how long a recording lasts](recording.md) for measurements with and without traffic.

A state larger than the bound is still recorded, as its newest key frame and the inputs after it. The recording then
holds more than the bound: that key frame, and up to five seconds of inputs.

In real time a stall of more than 6 ticks, from a debugger or a sleeping laptop, loses that time instead of racing
through it.

The transport over the Transmission Control Protocol (TCP) serves one client on the same machine and asks for no
credentials.

## What exists

Three crates of the workspace, with their tests. Paths are under `driving-simulator/crates/`.

- `sim-core`, the simulation: `src/lib.rs` the state and the step, `snapshot.rs` the snapshot format and the build id, `replay.rs` the replays, `rng.rs` the random source, `fmath.rs` the sine and cosine; `build.rs` makes the build id.
- `sim-protocol`, the messages: `src/lib.rs` the wire types, `codec.rs` their encoding, `timeline.rs` the client's side of the timeline rule.
- `sim-server`: `src/host.rs` the host, `lib.rs` its thread and the in-memory channel, `tcp.rs` the loopback transport, `checkpoint.rs`, `convert.rs`, `scenario.rs`, and `bin/sim-headless.rs` the runner without a screen; `examples/` holds two scripted drivers and the writer of the replay that a game check loads.

`data/scenarios/` holds 42 recorded drives and 8 start files. [The messages and the server](messages.md) describes the
protocol, the pacing, the checkpoints and the timeline rule.

## How it works

### The pieces

`sim-core` is the simulation and nothing else: no Godot, no input or output, no threads, no wall clock and no global
state. It parses the data files' text but never reads a file. `sim-protocol` is the wire contract, its own types and
their encoding. `sim-server` hosts one simulation on its own thread and talks to its client only in encoded messages.
`sim-headless` is the same server driven by a scenario file. The road network and the district
generator have [their own page](../sim-world/README.md); the game's bridge is described on
[the game's drive page](../sim-game/drive.md#the-bridge).

```mermaid
flowchart LR
    game["the game, through its bridge"] -- "encoded messages, in memory" --> host["sim-server: the host"]
    headless["sim-headless and the tests"] -- "the same messages, in memory or over loopback TCP" --> host
    host --> core["sim-core: the simulation"]
    core --> network["road-network"]
```

### The clock

The simulation runs 60 ticks a simulated second. Rapier's default step is 1/60 s, and the car's suspension, set for a
ride of 1.3 to 1.6 Hz, and the controller's tyre impulses are stable at that step. The recorded drives give their inputs
by tick, so another rate would mean recording them again. No tick may pass 2^62, over two billion years of driving, so
no sum of ticks can overflow.

Everything that decides a result is exact. Inputs are whole numbers. The one random source, SplitMix64, is seeded from
the run's seed and kept in the state. It draws only the emergency stop's signal delay; the other drivers draw from their
own keys, by rule 19 of [the system model](../system-model.md#the-traffic). Sine and cosine come from `libm`, in
`fmath.rs`. Rapier is built with `enhanced-determinism`, and `sim-core` holds no `HashMap`, so everything iterates in a
fixed order.

### The state and snapshots

The state is one value: the configuration, the seed, the tick, the random source, the last tick's events and Rapier's
physics world. It also holds the car, the switches and the look memory, the fault engine's attempt, the car's place on
the road with the signals' clocks, and the other drivers. The other drivers are state like the rest, by rule 18 of
[the system model](../system-model.md#the-traffic), so a snapshot holds them and a replay simulates them again.

The configuration holds the vehicle's values, the exercise, the rules preset and the world, so a snapshot restores on
its own. The road network is too large to repeat: the world names it by its fingerprint, and it is given beside the
snapshot. Rapier's world is saved whole but for its pipelines and its solver for continuous collision detection, which
hold only workspace.

A snapshot is a header and the state in postcard. The header holds `DSIM`, the format version 14, the build id, the rules
preset's name and version, the road network's fingerprint and a 64-bit `FNV-1a` checksum of the body. Restoring checks
the magic, the format, the build and the checksum, then that the header's preset and network are the state's and the
network given is the one named. Last, the state's own check refuses values the simulation cannot run:

- bad vehicle, exercise or rules values, a tick past the limit, or another step length;
- an empty observation group or an impossible [check for the driven class](../sim-rules/faults.md#required-looks), using the same validation as setup. <!-- T-2222 -->
- a car whose body, wheels, steering or drivetrain do not fit its values, or a switch or look dated after the tick;
- memories of the fault engine, the road or the other drivers that do not fit.

The [drivetrain](../sim-vehicles/drivetrain.md) checks the engine and starter against the saved vehicle and the
steps since the attempt began. The reset tick counts as one step. These checks hold after each valid input.
They do not prove that a particular pedal sequence led to the saved state.

The checksum stops accidental damage anywhere, even inside Rapier's structures. The checks stop a file that decodes but
holds values this project's own code cannot run.

The state hash is the 64-bit `FNV-1a` hash of the snapshot's bytes, which no platform or Rust release changes. It
includes the header, so two hashes compare only within one build. Events are those of the last tick, cleared as each
tick starts, so the state does not depend on when a host reads them.

### What counts as a new build

The build id is `sim-core/<version>+<hash>`. The hash is the 64-bit `FNV-1a` hash of every `.rs` file under the `src/`
of `sim-core` and `road-network`, both crates' manifests, the workspace's manifest and lock file, the build script
itself and the compiler's version. Each file counts under its name relative to the workspace, so where the folder lies
does not matter. The road network's code counts because lane matching and the signal plans run in every tick. The
workspace's manifest pins Rapier, postcard and libm exactly, and the lock file holds every crate version.

The compiler counts by its release, commit and date as `rustc -V` prints them, not by the machine it runs on: a build
for a phone made by the same compiler keeps the id. The build script names everything it hashed in `SIM_BUILD_INPUTS`,
and `the_build_id_covers_the_build_script_and_the_compilers_version` (`crates/sim-core/tests/build_id.rs`) asks that
the build script and the compiler are among them. Beside it,
`a_new_build_script_or_compiler_gives_a_new_build_id_and_old_snapshots_are_refused` runs the build script's own
computation on a workspace of its own. One byte more in the script, or another compiler, gives another id, and a
snapshot carrying such an id is refused. The data files are not part of the build, since they travel inside every
snapshot; nor are the protocol, the server, the bridge or the game.

Every snapshot, checkpoint and replay carries the build id and the preset: a checkpoint holds a snapshot, and a replay's
key frames are snapshots. They store every supplied class table, including unused ones. The server compares the
entire preset, even when its name and version match. The welcome and state updates carry no groups. <!-- T-2222 -->

A file of another build is refused before anything of it is used, with a message naming both
builds. The server also names differences in preset, exercise, road network, vehicle class, mirrors or other
drawn dimensions, by rule 5 of [the system model](../system-model.md#the-simulation).

### Replays

A replay is the input of every tick and a key frame, a whole snapshot, at its start and every 300 ticks. Taking over at
tick T restores the nearest key frame at or before T and re-runs at most 299 ticks of recorded input. That is exact
because the simulation is deterministic and its snapshots are complete.

The file is `DREP`, format 6, with the build id, the rules preset and the road network in its header. Loading checks the
checksum, the header against the recording, that it lies within the tick limit and that its key frames rise from the
start. It then runs the recording once, on the server's thread, and refuses it unless its inputs lead to every key frame
byte for byte. So playing and taking over agree at every tick.

The server records whatever is driven live, every input and a key frame every 300 ticks. A restore starts a new
recording, and a take-over keeps the history up to its tick. It keeps at most 32 MiB of a recording, and always its
newest key frame and the inputs after it. At the first key frame past that figure the oldest whole interval is
forgotten, so a long drive keeps its newest part. A moment before what the recording still covers is then refused like
any other moment outside it.

Only a row of the fault list is held to the recording's first tick instead, by rule 20.
[What a drive's recording costs](recording.md) gives the measured sizes, the cost of loading and the reasons for the
figure.

### Recorded drives

A scenario file names a seed, the vehicle, exercise and rules files, and for the streets a network pack and a rules
profile. Every scenario says its traffic, `traffic = "none"` or the traffic's data file and the drive's traffic seed,
which needs a network; a recorded drive keeps the traffic it was recorded in, whatever its exercise says. A scenario
may say with `engine = "off"` that the engine does not run at the start, as it does otherwise. It also gives a length
in ticks, the inputs, and the outcome: the faults in order and whether the exercise finishes.

An entry's held controls hold until the next entry, and its presses and reset act at its tick. A control an entry
leaves out is at rest, so the vehicles' new controls change no drive recorded before them. A test runs every drive
through `sim-headless --check`, with network packs it generates from `data/worlds/`.

Two scripted drivers wrote 19 of the 42 drives. `record_slalom.rs` wrote the three slalom drives. `record_district.rs`
wrote 16 of the 17 district drives, or only those named on its command line. It follows a planned path by pure
pursuit, slows for turns, and stops at stop signs, at red lights and at the end. It signals and looks except for the
one mistake the drive is made for, and refuses to write a drive that raises anything else. The other 23 drives were
written by hand.

Two of the scripted district drives are in traffic. In the contact drive the driver sees none of it and runs into the
queue at the red light, then stops and backs off. In the clean drive of the route in traffic the driver watches the
other drivers. It keeps a gap to the vehicle ahead on its path and stands at the stop sign until the junction is clear.
That drive is recorded with the first traffic seed from 1 up with which it drives clean and finishes. The district's fault drives start near their place, from the start files in
`data/scenarios/starts/`. Which faults the drives cover is on [the fault engine's page](../sim-rules/README.md).

### The messages and the server

The client sends a hello, an input frame for each tick and controls; the server answers with a welcome, a state after
every tick and the answers to the controls. Every message carries the protocol's version, and the server's messages
carry the epoch, the count of timeline changes it has carried out. The game's server runs in real time; `sim-headless`
and the tests use lockstep. [The messages and the server](messages.md) gives the detail.

### Who can reach it

The simulation is a library: a program that links it can create one, step it and restore any bytes into it. The server
is reached through two transports.

- The in-memory channel serves only the process that started the server and holds its client end: the game, through its bridge, in real time; `sim-headless` without `--tcp`, in lockstep; and the tests.
- Outside its own tests, loopback TCP is opened only by `sim-headless --tcp`. It listens on 127.0.0.1, on a port the system picks, and serves the first process that connects and no other. Any process of the same machine that connects first gets the server; no other machine can reach it.

A connected process needs no hello, and the build it names is not read; only another protocol version is refused. It may
send every input and every control: pause, reset, take checkpoints and the recording, and restore or play any bytes, up
to 64 MiB a frame over TCP. Those bytes are checked as files are: the format, the build, the checksum, the setup and the
state's own check. A replay is also run once, so a long one holds the server's thread for that run. Nothing a client
sends reaches beyond the simulation and its recording: the server reads no file and opens nothing.

### Boundaries

The simulation owns the clock, the state and its checks, snapshots, the build id and replays. It reads the configuration
and the road network it is given, and nothing else. It gives the step, the views of the car, the switches, the attempt,
the route, the lights and the traffic, the snapshot and the state hash.

`sim-protocol` owns the wire types and their encoding. Only `codec.rs` knows the format, so replacing postcard changes
one file. `sim-server` owns the pacing, the recording, the checkpoints and the timeline rule, and translates between the
simulation's types and the wire's in `convert.rs`, so neither crate depends on the other. A transport only moves bytes:
the in-memory channel and TCP share one server loop. Another simulation would have to give the same step, snapshot and
checks, and another client would speak the same messages.

## Known gaps

- Determinism across platforms is designed for, with `libm`, Rapier's `enhanced-determinism` and whole-number inputs, but every check has run on one Apple Silicon Mac. <!-- T-2113 -->
- A file crafted to pass the checksum and the checks, with impossible values inside Rapier's own structures, is not detected. <!-- T-2182 -->

## Where

- `driving-simulator/crates/sim-core/src/lib.rs`, `snapshot.rs`, `replay.rs`, `rng.rs`, `fmath.rs` and `build.rs`: the simulation.
- `driving-simulator/crates/sim-core/tests/determinism.rs` and `tests/replay.rs`: equal runs, snapshots and take-overs.
- `driving-simulator/crates/sim-protocol/src/`: the messages, the codec and the timeline.
- `driving-simulator/crates/sim-server/src/`: the host, the transports, checkpoints, scenarios and `bin/sim-headless.rs`.
- `driving-simulator/crates/sim-server/tests/`: the server, replays, the timeline walk, the scenarios and `sim-headless`.
- `driving-simulator/crates/sim-server/src/host_tests.rs` and `tests/recording.rs`: the bound on a drive's recording, a row of the fault list past it, and what one costs.
- `driving-simulator/data/scenarios/`: the recorded drives.

## Open work

<!-- track:begin open-work -->
7 open tasks for this page: 1 in review · 6 to do. The most urgent first:

- 👀 [T-2096](../../../project/tasks/T-2096.md) The game\'s page\: the bridge\, the views\, the instrument cluster and the checks without a screen · p2
- ☐ [T-2113](../../../project/tasks/T-2113.md) Measured on real devices\: the bridge\, the fixed step and a whole frame\, on phones\, tablets\, Windows and the web · p1
- ☐ [T-2089](../../../project/tasks/T-2089.md) The Driving Simulator\'s pages\: the rules every task keeps\, and one page per capability · p2
- ☐ [T-2242](../../../project/tasks/T-2242.md) Pavements\, blocks and islands are raised ground\: every street kerb is a step the wheels feel\, in every replay · p2
- ☐ [T-2283](../../../project/tasks/T-2283.md) The exercise kerb has the same edge and height on screen\, under the wheels and in replay · p2
- ☐ [T-2182](../../../project/tasks/T-2182.md) A snapshot\, checkpoint or replay crafted to pass the checksum and the checks cannot make the simulation panic or loop · p3
- ☐ [T-2185](../../../project/tasks/T-2185.md) A struck cone moves and keeps its position and orientation in replay · p3
<!-- track:end -->
