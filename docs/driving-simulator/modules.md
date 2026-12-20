---
id: 01a2525e-e06a-72cc-8410-3f6dcbdc8a64
title: The driving simulator's modules against the size guide
type: reference
visibility: internal
status: current
updated: 2026-12-14T03:36Z
rev: cb055619033addefab855db66998382a687cf82f
tasks:
  - T-2191
  - T-2230
  - T-2150
  - T-2229
  - T-2231
  - T-2204
  - T-2209
  - T-2254
  - T-2280
  - T-2259
  - T-2205
  - T-2222
spec: []
code:
  - driving-simulator/crates/sim-core/src/traffic.rs
  - driving-simulator/crates/sim-core/src/traffic_data.rs
  - driving-simulator/crates/sim-core/src/traffic_map.rs
  - driving-simulator/crates/sim-core/src/drivetrain
  - driving-simulator/crates/sim-core/tests/drivetrain_alone.rs
  - driving-simulator/crates/sim-core/src/drawn.rs
  - driving-simulator/crates/sim-core/tests/drawn_alone.rs
  - driving-simulator/crates/sim-core/tests/traffic_modules.rs
  - driving-simulator/crates/sim-core/tests/traffic_data_alone.rs
  - driving-simulator/crates/sim-core/tests/traffic_map_alone.rs
  - driving-simulator/crates/sim-core/tests/alone/mod.rs
---
# The driving simulator's modules against the size guide

## What it covers

How large each module of the driving simulator's code is against the size guide of the shared coding guidelines
(section 7 of `AGENTS.md`, decision 0096 of the AwsmDB repository). A module should be short enough to read to the end: about 1,500 production lines
as a guide, and above 2,500 a split plan or a written exception. This page holds the measurement and the
dispositions, the traffic's split, and the shared module rules the simulator keeps only in part. It also holds five
contracts covering the two modules the split made, the drivetrain, the drawing and the bridge. The rules every task keeps are on
[the system model](system-model.md).

The game's scripts under `driving-simulator/game/` are not measured here. The contracts of its settings modules, the
store, the engine's side and the screens, are on [the settings page](sim-game/settings.md#the-module-contracts), and
those of its controls modules on [the controls page](sim-game/controls.md#the-module-contracts).

## Reference

The table is written by `track build` from `project/module-sizes.yaml`, which keeps the figures. It lists files
of 750 production lines or more at the date shown, and the two files split from traffic. The count leaves out the test files
(`tests.rs`, `*_tests.rs` and the `tests/` folders) and inline test code, and it counts comments and blank lines, as a
reader reads them.

<!-- track:begin module-sizes:driving-simulator (written by `track build` from project/module-sizes.yaml; change the data, not this table) -->
Measured 2026-12-10 by `tools/module-graph.py`, its count over every source file under `driving-simulator/crates/` (49 files).

| file | production | disposition |
|---|---:|---|
| `sim-core/src/traffic.rs` | 2,006 | over the guide, under the trigger: the step and the drivers' decisions, which stay together |
| `sim-server/examples/record_district.rs` | 1,365 | under the guide: the program that records the district drives |
| `godot-bridge/src/lib.rs` | 1,218 | under the guide |
| `sim-core/src/vehicle/params.rs` | 872 | under the guide: a unit's description, what follows from it and what is refused |
| `sim-core/src/street.rs` | 817 | under the guide: the fault engine on the streets |
| `sim-core/src/judge.rs` | 804 | under the guide |
| `sim-core/src/traffic_map.rs` | 507 | under the guide: the traffic's map, out of `traffic.rs` since T-2230 |
| `sim-core/src/traffic_data.rs` | 185 | under the guide: the traffic's data, out of `traffic.rs` since T-2230 |
<!-- track:end -->

After adding the starter, the same count on 2026-12-14 gave 800 lines for `sim-core/src/drivetrain/mod.rs` and
424 for its `params.rs`. The bridge's `lib.rs` had 1,384. Both the drivetrain and the bridge file stay under the guide.

`traffic.rs` stays over the guide and under the trigger. What is left in it is the step and the drivers' decisions,
and they stay together: the decisions read the snapshot the step builds, and the step calls them. Splitting them
apart would first need the snapshot's types in a module below both.

### The traffic's split

Two parts of the traffic are built before its first step and only read by the steps. T-2230 moved them unchanged
out of `crates/sim-core/src/traffic.rs` into modules of their own, below it:

- `traffic_data.rs`, the traffic's data: `TrafficConfig` and its parts (`DriverRanges`, `Gaps`, `Arrivals`, `Turns`,
  `Parking`, `KindSpec`), read from `data/traffic/default.toml` and checked;
- `traffic_map.rs`, the traffic's map, built once per network: `TrafficMap`, the give-way table (`GiveWay`, `Yield`),
  the room after every junction and crossing, and `Footprint`, the box on the ground the step measures with too. The
  predicate `may_stop_any_time` moved with them, since the room check and the step both call it.

Both modules are private to the crate. `traffic.rs` re-exports their public types, so every path that named them
before still does, such as `sim_core::traffic::TrafficMap` and `sim_core::TrafficConfig`. Ten parts that the step or
its tests read became `pub(crate)`, and nothing else changed.

The compiler enforces the direction. Two test crates compile the files alone, each as a crate of its own.
`crates/sim-core/tests/traffic_data_alone.rs` holds the data only. `crates/sim-core/tests/traffic_map_alone.rs` holds
the map with the rules' profile, the data and `DT`. So the build fails when either takes anything else from sim-core:
a path to the step, a macro, code a serde attribute names, or a method or trait impl written in another file. The
map's crate compiles the profile too, so what the profile uses is held as well. Each crate also checks the list of
files the compiler read for it, which Cargo has written beside the test binary, so a module or an `include!` that
brings in another file fails.

Cargo gives every test crate of sim-core all of sim-core's dependencies, and sim-core itself. So each of the two crates
takes the names of those its files may not use as names of its own, and a path to one of them finds nothing. The
data's crate leaves it serde and toml. The map's crate leaves it the road network, and serde and toml, which the
profile and the data use. The build fails unless each name taken is the crate's own, and the crate's test fails while
a crate in sim-core's manifest is neither left nor taken. Their shared code is `crates/sim-core/tests/alone/mod.rs`.

One way past those names is an `extern crate`, which loads a crate by its own name.
`crates/sim-core/tests/traffic_modules.rs` fails when a file the two crates compile has one. Code under a condition
the test build does not meet, such as code for release builds only, is not compiled there.

The split changed no behaviour. The 31 recorded drives kept every line but their final state hash, which moves with
the build id, as with any change to sim-core's sources.

### Contract — sim-core/traffic_data

- **Owns:** `crates/sim-core/src/traffic_data.rs`, the traffic's data (rule 6 of the traffic's design): `TrafficConfig`
  and its parts, read from `data/traffic/*.toml` and checked before a drive.
- **Exposes:** the seven types with their public fields, and `TrafficConfig::from_toml`, `id` and `check`. The module
  is private: its paths are the re-exports, `sim_core::traffic::TrafficConfig` and the others, and
  `sim_core::TrafficConfig`.
- **Depends on:** no other module of the crate; `serde` and `toml`.
- **Must never know:** the step, the drivers and their decisions, the vehicles, the snapshot, the physics or the road
  network.
- **How it is replaced:** by any other source of the data that gives a `TrafficConfig` with the same fields and the
  same checks. The map and the step read the fields directly.
- **Enforced by:** `crates/sim-core/tests/traffic_data_alone.rs`, which compiles it alone, with `serde` and `toml` the
  only crates of sim-core's it can name, and `tests/traffic_modules.rs`.

### Contract — sim-core/traffic_map

- **Owns:** `crates/sim-core/src/traffic_map.rs`, what the traffic works out once from the road network, the rules'
  profile and its data. That is `TrafficMap`, the give-way table, `Footprint` and `may_stop_any_time`, and the room
  after every junction and crossing, whose lack refuses the world when it is loaded.
- **Exposes:** publicly, through the re-exports of `traffic.rs`: `Footprint` (`corners`, `new`, `overlaps`), `Yield`,
  `GiveWay` (`new`, `conflicts`) and `TrafficMap` (`giveway`, `new`). To the crate only, for the step and its tests:
  the fields `entries`, `candidates`, `entry_candidates`, `entry_of`, `to_exit`, `limit`, `curve`, `amber_s` and
  `crossings` of `TrafficMap`, `Footprint::middle` and `Footprint::samples`, `may_stop_any_time` and `ROUNDING_M`.
- **Depends on:** the road network; `crate::profile` (`Profile`, `DrivingSide`); `crate::traffic_data`
  (`TrafficConfig`); and `crate::DT`, the step's length, for the amber times.
- **Must never know:** the step, the drivers and their decisions, the vehicles, the snapshot or the physics.
- **How it is replaced:** by another builder that gives the step the same tables and the give-way table with its
  `conflicts`, and refuses the same worlds.
- **Enforced by:** `crates/sim-core/tests/traffic_map_alone.rs`, which compiles it with the profile, the data and `DT`
  only, with the road network, `serde` and `toml` the only crates of sim-core's it can name, and
  `tests/traffic_modules.rs`.

### Contract — sim-core/drivetrain

- **Owns:** `crates/sim-core/src/drivetrain/`, [the drivetrain](sim-vehicles/drivetrain.md): the ignition, the engine,
  the starter, the clutch and the gearbox, their state and what a tick gives, and the `[drivetrain]` table of a vehicle's file with
  its checks.
- **Exposes** `Drivetrain` (`new`, `step`, `selector`, `view`, `check`, `check_steps`) to the vehicle, what a step gives
  (`Push`, `DrivetrainEvent`), and the table (`DrivetrainParams` with `has_engine` and `check`, `Scheme`, `MIN_RADIUS_M`).
  The vehicle checks the saved state against the table, then supplies the configured start and the attempt's age in
  steps to `check_steps`. Public re-exports include `DrivetrainView`, `EngineAtStart`, `EngineLamps`, `Gear`, `Selector`
  and `StarterRefusal`.
- **Depends on:** the input (`crate::Input`, `Lever`, `Presses`), and `crate::DT`, the step's length; `serde`.
- **Must never know:** the physics, the vehicle, its body and its wheels, the simulation's events, the fault engine, the
  rules, the road or the traffic. It takes the forward speed and the driven wheels' radius as plain numbers.
- **How it is replaced:** by another drivetrain that takes a tick's input and those two numbers and gives the same
  `Push`. That is a direction, a drive or a holding force that is never below zero, and the lock of P. It keeps the
  view, the check of a restored state and the table. A new gear scheme is a value of `Scheme`, with its keys and a
  branch of the step.
- **Enforced by:** `crates/sim-core/tests/drivetrain_alone.rs`, which compiles it with the input and `DT` only. `serde`,
  `postcard` and `toml` are the only crates of sim-core's it can name, the last two for its tests. The same file refuses
  words in its code that could make two builds differ, such as a clock, a source of chance or a square root.

### Contract — sim-core/drawn

- **Owns:** `crates/sim-core/src/drawn.rs`, [what a vehicle's file draws](sim-vehicles/description.md#what-is-drawn):
  the `[[draw]]` and `[lamps]` tables, the drawing made for a file that gives none, and its checks. It also holds the
  lamps' rule, a wheel's tyres and the placement of points in the model's frame.
- **Exposes:** to the vehicle: `Part` and `Lamps`, the tables a file gives; `check_given`, `described`, `check`,
  `point`, `placed`, `tyres`, `check_placed` and `check_clearance`; and `Outline` and `Description`, which it passes them. Publicly, by
  re-exports: `Drawn`, `DrawnAxle`, `DrawnLamp`, `DrawnPart`, `LampKind` and `Role`.
- **Depends on:** no other module of the crate; `serde`.
- **Must never know:** the vehicle's state, the physics, the tick, the protocol or the game. It takes the outline's
  box, the centre of mass's height, the frame's origin and the axles as placed, all as plain numbers.
- **How it is replaced:** by another that takes and refuses the same tables and gives the same `Drawn`. The vehicle
  owns `Cab`, checks each `Mirror` and fills in the axles. It uses `point` for the mirror centres just as the drawing
  does for the eye. The drawing checks the eye against the placed boxes. <!-- T-2259 -->
- **Enforced by:** `crates/sim-core/tests/drawn_alone.rs`, which compiles it with its tests only. `serde` is the only
  crate of sim-core's it can name, besides `toml`, which the shared helper needs. The same file refuses `toml` and the
  drivetrain's words in its code, so it is exact in every build. Nothing in a tick calls it, and
  `crates/sim-core/tests/drawn.rs` compares the sedan with and without its drawing under a preset both can satisfy. <!-- T-2222 -->

### Contract — godot-bridge

- **Owns** `crates/godot-bridge/` and [the bridge](sim-game/drive.md#the-bridge), the node class `SimBridge`.
  It starts the server on its own thread, sends the driver's input and requests to change the timeline, and reads
  the timeline for what to draw. Its `streets.rs` turns the road network into Godot's types and answers route
  questions. Its `route_work.rs` names the branches of that work and counts them only with `test-support`.
- **Exposes** the following methods and readings to the scripts under `game/`.
  - The controls are `start`, `start_world`, `stop`, `is_running`, `send_input`, `press`, `reset`, `pause`, `resume`,
    `play_replay`, `play_from`, `play_moment`, `take_over`, `save_replay`, `poll`, `take_events` and `take_error`.
  - The bridge starts each new drive with the engine off. The ignition goes through `press`. The last argument of
    `send_input` says whether the starter is held. The bridge reads `ignition`, `engine_phase` and `engine_lamps` from
    the server's state. `take_events` includes starts and refusals with their reasons.
  - The state shown supplies the car, wheels, lamps, cluster, faults with both contact speeds
    (`fault_speeds_kmh`), lights, other road users and [route instruction](sim-game/drive.md#the-routes-answers).
    The game asks `route_next` once per state it draws. A pause or refusal that leaves that state unchanged adds
    no query. The two parts remain available as `route_instruction` and `route_distance_m`.
  - The welcome supplies the vehicle's drawing, the exercise's shapes, the rules, the world and the build.
    `cab.rs` converts the driven vehicle's class and mirrors for `vehicle_class` and `vehicle_mirrors`. <!-- T-2259 -->
  - The road network supplies lanes, areas, stop lines, signal heads, signs, streets and the route's line (`route_points`).
  - The menu reads files with `exercise_has_traffic` and `vehicle_files` without starting a drive.
  - Only with `test-support`, `route_work` counts plans built and queries by branch since the node was made.
    `route_sweep` compares the answers against fresh plans.
- **Depends on** `godot`, sim-core for the configuration, network and `route::RoutePlan`, sim-protocol for messages
  and the timeline, and sim-server for the real-time server and traffic setup.
- **Must never know** how to decide faults, progress, the finish or changes of the timeline
  ([rule 2](system-model.md#the-game)). The bridge reads setup and menu files, converts control fractions and look
  values, and buffers presses until the next input. The scripts own the input map, cameras, words, units and screens.
  The bridge gives the vehicle and preset text to `SimConfig::rules_from_toml`. The simulation selects and filters
  the required looks. The bridge returns any refusal to the caller. <!-- T-2222 -->
- **How it is replaced** — another engine binding must give the same answers from the same protocol. It builds
  the plan once from the road and the welcome's route. If it cannot locate the car on its step's lane, it measures
  distance from the end of that lane.
- **Enforced by** Cargo for crate dependencies. The bridge builds only a `cdylib`, so no crate imports it.
  The [route check](sim-game/checks.md#the-checks-without-a-screen) verifies that the ordinary debug library
  registers `route_next` and neither test getter. Review covers the remaining rules.

### The exceptions in force

The shared module rules (`docs/awsmdb/modules.md`) hold here too. Four of them are kept only in part, each for its
reason:

- **The single-file modules have no directory of their own** (rules 1 and 13). Every module of the simulator's crates
  but sim-core's `vehicle` and `drivetrain` is one file, with its tests beside it. As in the tracker's web package, a
  module that grows beyond two files gets a directory.
- **The layer order is enforced only at three boundaries, the traffic's, the drivetrain's and the drawing's** (rule
  15). The simulator has no layer table yet, so the three traffic tests, the drivetrain's and the drawing's hold the
  three directions this page draws, and review keeps the rest.
- **The five contracts above are written here by hand** (rule 1), not generated from `project/module-contracts.yaml`.
  That file holds only contracts shown on AwsmDB's module map or the tracker's module pages. Since task 2253 of the AwsmDB repository the projects
  record names this page as the simulator's module page, so a review of a task under `driving-simulator/` is handed
  it whole, with the five contracts. A file's path does not lead to a contract yet: the record names no layered tree
  for the simulator, so a task's context lists every path under `driving-simulator/` as outside the layered trees.
- **The build command enables the bridge's test getters directly** (rule 9). Godot loads the library made by
  `cargo build`, which leaves out dev-dependencies. Only [the route check](sim-game/checks.md#the-checks-without-a-screen)
  needs `BRIDGE_FEATURES=test-support ./run.sh`.

A tooling task would end the first three exceptions by putting the simulator's crates in the module graph and
its contracts in the shared data, and giving it a layer table. It is proposed to the owner, not yet filed. Task 2228 of the AwsmDB repository lets the contracts' data read the module
page of another project, which that task would build on.
