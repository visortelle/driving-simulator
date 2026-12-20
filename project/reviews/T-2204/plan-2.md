# T-2204, plan 2: the drivetrain is state, with a manual gearbox

Planner: Claude Fable 5.2 (max), 2026-12-10, after the review of plan 1 (verdict: revise). Builder: Claude Opus 5.5.
Reviewer of this plan: Codex gpt-6-astra. What changed since plan 1 is the last section.

**Paths.** Everything is relative to the repository's root. A path that starts with `crates/`, `data/` or `game/` is
under `driving-simulator/`. "The spec" is `project/specs/SPEC-sim-vehicles.md`. "Rapier" is the pinned
`rapier3d-0.36.1/src/control/ray_cast_vehicle_controller.rs` in the cargo registry, and "Rapier's queries" is
`rapier3d-0.36.1/src/pipeline/query_pipeline.rs` beside it. "The brief" is the lane's brief for this task, a scratch
file the reviewer does not have: where it decides something, its sentence is quoted here.

**Facts.** Each fact is followed by the file and line it was read at in this session (2026-12-09 and 2026-12-10).
Other work moves these files, so the builder finds each again by its text before the first edit (section 11). Since
plan 1 was written, T-2181 landed: `crates/sim-core/src/replay.rs`, `crates/sim-server/src/host.rs`, `tcp.rs` and
`docs/driving-simulator/sim-core/README.md` changed, and `crates/sim-server/src/host_tests.rs`,
`crates/sim-server/tests/recording.rs` and `docs/driving-simulator/sim-core/recording.md` are new. T-2231 added
`data/settings/controls.csv`. A scratch file is named by its file name only.

## 0. Is the task still worth doing as written

**Still needed, as written.** Nothing has delivered it, and no decision or amendment has overtaken it.

- The car's state has no engine speed, no clutch and no gear: `Vehicle` holds `chassis`, `controller`, `selector`,
  `steering`, `brake_lamps`, `handbrake` (`crates/sim-core/src/vehicle/mod.rs:80-89`).
- The only scheme is `automatic_v0` (`crates/sim-core/src/vehicle/params.rs:192-196`), and the drive force is one
  expression in the vehicle module (`vehicle/mod.rs:276-292`).
- Nothing reads the clutch, the lever, gear up or gear down. The test of the unread controls says who will: "the manual
  gearbox (T-2204) reads the clutch, the lever and gear up and down" (`crates/sim-core/tests/input.rs:52-56`).
- The criterion is open in the spec (`:690-703`). The two before it are ticked: the input's new controls (T-2202,
  `:676-681`) and the vehicle's file (T-2203, `:682-689`). So the input's side and the file's shape exist.
- Size: **m**, at its upper end. One new module of about 600 production lines, about 125 new and 75 removed lines in
  the vehicle module, one scenario key, four recorded drives, one new page. The review of plan 1 added about 90
  production lines (the numerical limits, the tick split at the clutch's meeting, this tick's contacts) and four
  groups of tests. If the build finds it l, the builder stops, as its rules say.

## 1. What is asked

The criterion (spec `:690-703`), in short: ignition, engine, clutch and gearbox as *The drivetrain* says, in a module
that knows no physics type; the `manual` scheme; stalling; each wheel's engine force and brake by the table of *Forces
at the wheels*; `automatic_v0` gives the force of today; a drive's configuration says whether the engine runs at the
start. The builder takes the full text from `track context T-2204`, not from this plan.

The evidence it names, and where this plan puts each:

| The criterion's evidence | Where |
|---|---|
| Recorded drives of a vehicle with a manual gearbox: moving off; a stall with the clutch let in too fast; up through every gear and down again; braking to a stand in gear | four new files under `data/scenarios/` (step 6). `every_recorded_drive_raises_exactly_its_faults_through_sim_headless` runs every `.toml` directly under that folder (`crates/sim-server/tests/scenarios.rs:19-27`, `:53-71`), so it runs them with no edit. What each drive shows is asserted in the new `crates/sim-server/tests/drivetrain_drives.rs` |
| A restored snapshot that continues the same in each | the same new test file: in each drive, snapshots taken at named ticks are restored and run beside the drive to its end, byte for byte |
| A test of each row of the table, forwards and mirrored, with the criterion's numbers (−960 N; no engine force and 2,000 N × Δt; the holding force and the service brake add) | `crates/sim-core/src/vehicle/force_tests.rs` (new), on one pure function |
| A hair backwards in a forward gear: 1,400 N for one tick, 600 N from the next, moves off; reversed, moves off backwards | `force_tests.rs`, with the physics, through a seam of `apply_input` |
| A stalled engine in gear holds a vehicle that would roll either way and never pushes it | `force_tests.rs`, with the physics and the manual test vehicle |
| The sedan's two rows give today's values to the bit | the existing `the_sedans_numbers_are_those_of_before_to_the_bit` (`vehicle/wheel_tests.rs:195`), whose `mod before` (from `:51`) stays byte for byte |
| The engine's arithmetic: 10 N·m on 1 kg·m² gives 1/6 rad/s in a tick; 10 m/s, 0.5 m, ratio 10 gives 200 rad/s | `crates/sim-core/src/drivetrain/tests.rs` (new), on two pure functions |
| The baseline compare | section 8 |

## 2. What is true today (the facts the design stands on)

**The tick's order.** `Sim::step`: a reset (`crates/sim-core/src/lib.rs:361-367`), `controls.apply` (`:368`),
`vehicle.apply_input(&input, &config.vehicle, physics, events)` (`:369`), `controls.self_cancel` (`:370`),
`vehicle.update` (`:371`), the traffic (`:374-397`), `physics.step()` (`:404`), then the view (`:406`) and the fault
engine. Between `apply_input` and `update` nothing touches the physics: `self_cancel` takes the steering angle and the
vehicle's control values (`:370`).

**`apply_input` today** (`vehicle/mod.rs:237-342`). It takes the physics by a shared reference (`:242`).

- the forward speed, read before the wheels act (`:245`);
- the selector's presses with their two events (`:248-272`); the limits are `STOPPED_SPEED` 0.3 m/s and
  `PEDAL_PRESSED` 0.1 (`:28-31`);
- the direction from the selector, then the traction: `direction.abs() * throttle * max_force_n.min(max_power_kw *
  1000.0 / speed_along.max(1.0))`, set to `0.0` with any brake or past the reverse limit (`:276-292`);
- the service brake, the handbrake's share, rolling resistance, the park lock (`:294-310`); the steering (`:312-319`);
- the wheel loop: `engine_force = direction * traction / driven_count` on a driven axle, else `0.0`; `brake =
  (axle_brake + rolling + lock) * DT` (`:321-341`).

**The library's wheel rule.** A wheel on the ground with `engine_force != 0.0` gets `engine_force * dt`, and its brake
is not read; otherwise its `brake` is the largest impulse that may stop it (Rapier `:613-635`).

**The library's ray, and when it is cast.** `update_vehicle` first places each wheel: it clears `is_in_contact`, and
sets the ray's start to `chassis_transform * chassis_connection_point_cs` and its direction to
`chassis_transform.rotation * direction_cs` (Rapier `:322-331`, called at `:413-415`). Then it casts each wheel's ray:
`Ray::new(source, direction * (suspension_rest_length + radius))`, `queries.cast_ray_and_get_normal(&ray, 1.0, true)`
(`:334-341`, called at `:429-431`). A hit, and only a hit, sets `is_in_contact` and `ground_object` (`:343-345`,
`:364-365`), and the library gives a wheel its force only when it has a `ground_object` (`:613`, `:642`): so "on the
ground" is, to the library, that this cast hit. `ray_cast` is private, and the controller
has no public call that casts without applying the forces: its public methods are `new`, `add_wheel`,
`update_vehicle`, `wheels` and `wheels_mut` (a search of the file for `pub fn`, this session). The four fields the ray
is made of are public (`:122`, `:126`, `:130`, `:134`). The car calls `update_vehicle` in `Vehicle::update`
(`vehicle/mod.rs:352`), after `apply_input` has set the forces (`lib.rs:369-371`), with a query pipeline that excludes
its own body (`vehicle/mod.rs:346-351`). A shared-reference pipeline over the same tree exists:
`BroadPhaseBvh::as_query_pipeline` (Rapier's queries `:135-149`), and the mutable one's `as_ref` gives exactly it
(`:77-85`); `cast_ray_and_get_normal` is public (`:256-265`). A wheel's `raycast_info` is serialised with the wheel and
starts `false` (Rapier `:111-115`, `:181`, `:236-251`).

**The sedan to the bit.** `the_sedans_numbers_are_those_of_before_to_the_bit` compares the bits of each wheel's engine
force and brake with a copy of the old expressions, in twelve situations (`wheel_tests.rs:195` on). One of them,
"R past its limit" (`:303`), has no drive in R: its engine force is `-1.0 * 0.0 / 2.0`, a negative zero. So the last
row of the table must hand the wheel the drive's own zero, sign included. The test steps no physics: it sets the
selector through the private field (`:347`) and calls `apply_input` alone (`:23-25`).

**The file.** `VehicleParams` refuses unknown keys and holds `drivetrain: Drivetrain` (`params.rs:19-30`). The table is
`scheme` and three numbers (`:198-205`), checked by `positive("drivetrain.", …)` (`:653-664`). A variant brings whole
`steering` and `drivetrain` tables (`:268-276`), checked with the prefix `variant {key}: ` (`:356-360`). A refusal reads
`{entry}{name} must {rule}, found {value}` (`:847-857`); the helpers are private to that file (`:817-857`).

**What the file's checks bound today.** An axle's `radius_m` is positive and not above the centre of mass's height
(`params.rs:716-743`): it has no smallest value. `brakes.max_force_n` is positive and `handbrake_force_n` zero or more
(`:401-403`): neither has a largest value, and nor has the body's mass. A vehicle has at least one driven axle
(`:395-397`), so at least two driven wheels.

**What a restore checks.** `State::check` runs the description's own check again (`lib.rs:147-148`), so every limit of
a vehicle's file holds for a restored description too, and then the car's (`:159`). The car's check asks of the body's
velocity only that it is finite (`vehicle/mod.rs:147-154`). So a restored body may move at any finite speed.

**A word the configuration gives, not the file.** `chosen_variant` is a field of `VehicleParams` with the comment "The
configuration chooses it; a file never gives it" (`params.rs:41-44`). `from_toml` refuses a file that gives it:
"chosen_variant is the configuration's to give, not the file's" (`:285-289`).

**Readers of the table's numbers outside the vehicle module.** Three, all of `max_power_kw` as a plain number:
`crates/godot-bridge/src/lib.rs:941` (the vehicle list's power), `crates/sim-server/tests/axles.rs:111` and
`crates/sim-server/tests/replay.rs:298` (both assign it). No file constructs the table by a literal: the type's name
appears only in `params.rs` (`:30`, `:200`, `:275`, `:653`) and `Scheme::` once in `params_tests.rs:153`.

**`SimConfig`** has four fields (`lib.rs:70-79`) and is written with all four in seventeen places (`rg "SimConfig \{$"
driving-simulator/crates`, each read with the lines after it; T-2181 added one). Two are in files the brief gives this
lane: `crates/sim-core/src/lib.rs:605` and `crates/sim-server/src/scenario.rs:158`. Fifteen are not:

- `crates/sim-core/src/replay.rs:450`, `crates/sim-server/src/host_tests.rs:33`, and the server's tests
  `tests/replay.rs:14`, `recording.rs:32`, `server.rs:18`, `thread_loop.rs:14`, `timeline.rs:32` and `axles.rs:17`;
- `tests/traffic_choice.rs:127` and `traffic_messages.rs:53`, the traffic session's;
- the two recording examples (`examples/record_district.rs:883`, `record_slalom.rs:85`), the bridge
  (`crates/godot-bridge/src/lib.rs:1165`), `crates/sim-server/src/tcp.rs:171`, and the core's shared test helper
  (`crates/sim-core/tests/common/mod.rs:61`).

**The input.** `clutch: u16`, `lever: Lever` (`crates/sim-core/src/input.rs:19`, `:30`); `Lever` is none, neutral,
slots 1 to 8, reverse (`:78` on); `GEAR_UP`, `GEAR_DOWN` (`:122-123`). There is `throttle_fraction` and
`brake_fraction` (`:187-193`) and no `clutch_fraction`. The file's own tests call `postcard` (`:325`).

**A scenario.** `Scenario` refuses unknown keys (`crates/sim-server/src/scenario.rs:22-23`). `load` reads the vehicle
relative to the scenario's folder and builds the `SimConfig` (`:118`, `:134`, `:158-163`). An entry is the whole held
input from its tick to the next entry; a control it leaves out is at rest (`:169` on).

**The fault engine and a manual's drives.** Moving off and reversing are judged from the body's speed, not from the
selector (`crates/sim-core/src/judge.rs:412-457`). A movement counts once the car is 0.3 m from where it stood, and its
looks must lie within 3 s before it began (`data/rules/presets/default.toml:24`, `:27`, `:37`). The `free` exercise
has a limit of 50 km/h and nothing to finish (`data/exercises/free.toml:1`, `:11`). The selector is read in one
place: a parking goal is judged only once the car has moved and its selector is in P (`judge.rs:652`; the fault
engine is given the view's selector at `lib.rs:421`).

**The formats, checked in the code.** Snapshot 9 (`crates/sim-core/src/snapshot.rs:18`), protocol 11
(`crates/sim-protocol/src/codec.rs:17`), replay 6 (`crates/sim-core/src/replay.rs:32`), checkpoint 3
(`crates/sim-server/src/checkpoint.rs:14`). A snapshot of another format is refused before its build is read
(`snapshot.rs:105-110`), then one of another build. A checkpoint holds a snapshot's bytes, an `Input` and the host's
schedule; a replay holds key frames, which are snapshots, and inputs. `replay.rs` moved twice while this task was
planned: its version stood at `:19-23`, then `:30`, now `:32`.

**What a build is.** The build id hashes every `.rs` file under the `src/` of sim-core and of the road network, their
manifests, the workspace's manifest and lock file, the build script and the compiler's version
(`crates/sim-core/build.rs:1-7`, `:37-66`). This change adds files under sim-core's `src/`, so it is a new build.

**A drive's recording (T-2181).** A recording holds every tick's input and a key frame, a whole snapshot, at its start
and every 300 ticks (`replay.rs:25`; `docs/driving-simulator/sim-core/recording.md:28-29`). The server holds it within
32 MiB, counted in bytes: the key frames' bytes plus 24 for each input in memory (`crates/sim-server/src/host.rs:28-34`;
`replay.rs:148-150`). The page gives an input as 24 bytes in memory, 16 in the file and 26 at its largest
(`recording.md:29-32`), and `the_file_of_a_recording_within_the_bound_fits_one_frame_whatever_its_inputs` holds the
last figure (`crates/sim-server/src/tcp.rs:134-167`). The page's measured figures come from the ignored test
`what_a_recording_costs` (`crates/sim-server/tests/recording.rs:216-243`), which prints the build, the bytes a minute,
an hour's file, the tick at which the bound first forgets, and the times.

**The module's size, counted on 2026-12-09.** With the repository's counter (`tools/module-graph.py`, its
`count(code_only(src))`, loaded by path with `python3 -B`): `vehicle/mod.rs` 485 production lines and 91 of tests,
`vehicle/params.rs` 857 and 0. The vehicle module is **1,342** production lines, against a guide of 1,500 and a
trigger of 2,500 (`docs/driving-simulator/modules.md:28-30`). Neither file has changed since (read again on
2026-12-10).

## 3. The design

### 3.1 The module, and which way it depends

**New: `crates/sim-core/src/drivetrain/`**, a directory, as the spec's Boundaries note names it (`:799-802`).

| File | Holds |
|---|---|
| `mod.rs` | the state `Drivetrain`; `Selector` (moved from `vehicle/mod.rs:37-45`); `Gear`; the tick (`step`); `Push`, what a tick gives the vehicle; the view; the check of a restored state |
| `params.rs` | the `[drivetrain]` table of a vehicle's file: `Scheme`, `DrivetrainParams`, its tables `Engine`, `Clutch`, `Gearbox`, their checks and limits, the table lookup; `EngineAtStart` |
| `tests.rs`, `params_tests.rs` | their tests, each declared with `#[cfg(test)]` |

**Its layer.** The modules page draws no layer table for the simulator (`modules.md:140-141`). The direction this
change draws is: `input` ← `drivetrain` ← `vehicle` ← the step in `lib.rs`.

- **It may import:** `crate::{DT, Input, Lever, Presses}` and `serde`. In its tests also `toml` and `postcard`.
- **It never imports:** `rapier3d`, `crate::vehicle`, `crate::Event`, `crate::fmath`, the fault engine, the rules, the
  road, the traffic, the snapshot. It needs no angle function: its arithmetic is the four operations, `min`, `max`,
  `clamp`, `abs` and comparisons, and 2π/60 is `std::f32::consts::TAU / 60.0`.
- **What imports it:** `vehicle` (the state, the tick, the table's types) and `lib.rs` (re-exports). Nothing else.
- **Enforced by the compiler:** a new test crate `crates/sim-core/tests/drivetrain_alone.rs`, in the form of
  `tests/traffic_data_alone.rs` (`:7-48`, with its `#![allow(dead_code)]`). It compiles `src/input.rs` and the
  drivetrain's files as a crate of its own, by `#[path]`. Their own tests compile and run there too, so the
  drivetrain's two test files are on its list of files, and they read no file by `include_str!`. It hides
  `district_gen`, `libm`, `rapier3d`, `road_network` and `sim_core` with `extern crate self as` lines and
  `alone::hidden!`. It keeps `postcard`, `serde` and `toml`: `input.rs`'s own tests need `postcard` (`input.rs:325`).
  It restates `DT` as `traffic_map_alone.rs:28` does, and brings `Input`, `Lever` and `Presses` to its root with a
  `use`. Its two tests are `alone::read_exactly` with its own list of files and `alone::kept_or_hidden`
  (`tests/alone/mod.rs:29-46`, `:60-95`). `tests/alone/mod.rs` and `tests/traffic_modules.rs` are the traffic
  session's: used as they are, never edited.
- **Enforced by a reading of the text,** in a third test of the same file. The compile above holds only the
  configuration the tests build, so what a release build or another target could bring in is held by words. The test
  reads the drivetrain's two production files (`mod.rs`, `params.rs`). Of each line it takes what stands before a
  `//`, so that a comment may use any word, and splits it into words as `tests/traffic_modules.rs:19-21` does. It
  fails on:
  - `extern`;
  - a floating function beyond the four operations, `min`, `max`, `clamp` and `abs`: `sin`, `cos`, `tan`, `asin`,
    `acos`, `atan`, `atan2`, `sin_cos`, `sinh`, `cosh`, `tanh`, `asinh`, `acosh`, `atanh`, `exp`, `exp2`, `exp_m1`,
    `ln`, `ln_1p`, `log`, `log2`, `log10`, `powf`, `powi`, `sqrt`, `cbrt`, `hypot`, `mul_add`. Most of them a
    platform may round its own way, and the drivetrain needs none;
  - a clock or a source of chance: `Instant`, `SystemTime`, `time`, `rand`, `random`, `thread_rng`, `HashMap`,
    `HashSet`, `env`;
  - code a build could leave out or change: `unsafe`, `debug_assert`, `debug_assert_eq`, `debug_assert_ne`,
    `cfg_attr`, and `cfg` on any line that is not exactly `#[cfg(test)]`.
  In the drivetrain's two test files it fails on `extern` alone, as the traffic's test does: their seeded cases need
  a small generator of their own (step 2). `input.rs` is not read by this test: it is the input's file, and only its
  place in the compile above concerns the drivetrain.
- **What the reviewer of the build reads, since no test can:** that the drivetrain has no whole-number arithmetic that
  can pass its type's end (a step along the row of gears is written with comparisons against the two ends, so a debug
  build and a release build cannot part at an overflow), and no `as` from a floating number to a whole one.

**Where the table's types live** (accepted in round 1). The brief says: "what the drivetrain reads from the file is
first added to `vehicle/params.rs`, with its checks and its refusals named by value", and the spec's Boundaries note
gives the description to `vehicle/params`. This plan puts the types of the `[drivetrain]` table and their checks in
`drivetrain/params.rs`, one module down, and keeps in `vehicle/params.rs` what makes them part of the file:

- the fields `VehicleParams.drivetrain` and `Variant.drivetrain` (`params.rs:30`, `:275`), now of the type
  `DrivetrainParams`;
- the calls of its check at the two places of today (`:356-360`, `:400`), with the prefixes of today;
- the two relations that need the axles (3.2, the last check);
- `pub use crate::drivetrain::{DrivetrainParams, EngineAtStart, Scheme}`, so that `use super::params::*` in
  `params_tests.rs` still finds `Scheme`.

The reason is the direction. The tick reads the table. If the table's types stayed in the vehicle module, the
drivetrain would import the vehicle while the vehicle imports the drivetrain: a cycle, and a module that "knows no
physics type" compiled only together with the one module that knows Rapier. With the types below, the order is one
way, and the compiler holds it. The file's form is unchanged for a reader: one reader, `VehicleParams::from_toml`,
unknown keys refused, every refusal named by key and value. The vehicle module stays near its 1,342 lines (about
1,390 after this change); with the table's types, checks and lookup, about 270 lines, it would pass its guide of
1,500. The drivetrain's page documents the table; `description.md` links to it.

The cost: the refusal helpers of `vehicle/params.rs:817-857` are private there and may not be imported. The
drivetrain writes its own `refuse` of the same message form, about 25 lines said twice.

### 3.2 The `[drivetrain]` table

The sedan's table keeps its shape, as the spec's sketch has it (`:138-142`). A manual's table has three sub-tables.

```toml
[drivetrain]
scheme = "manual"

[drivetrain.engine]
idle_rpm = 800.0
stall_rpm = 400.0
max_rpm = 6000.0                      # above it the full torque is cut
inertia_kgm2 = 0.20
governor_nm_per_rad_s = 5.0           # what the idle governor adds for each rad/s below idle
governor_max_nm = 60.0
full_torque_nm = [[800.0, 120.0], [2000.0, 170.0], [4000.0, 180.0], [6000.0, 140.0]]    # [rpm, N·m]
holding_torque_nm = [[0.0, 15.0], [800.0, 20.0], [3000.0, 40.0], [6000.0, 70.0]]

[drivetrain.clutch]
max_torque_nm = 300.0
bite_range = [0.35, 0.65]             # pedal travel: at 0.35 and below the largest torque, at 0.65 and above none

[drivetrain.gearbox]
ratios = [3.6, 2.1, 1.4, 1.0, 0.78]   # slot 1 first; one to eight
reverse_ratio = 3.4
final_drive = 4.4
efficiency = 0.92
window_rpm = 150.0                    # a slot is taken without the clutch when the speeds fit within this
```

The units are the spec's (`:333-341`): speeds in the file in revolutions a minute, `ω = rpm × 2π / 60`; torques in
N·m; the governor in N·m for each rad/s; the inertia in kg·m². The numbers above are the proposal for the test
vehicle (step 6), not a real vehicle's.

**The struct.**

```rust
pub enum Scheme { AutomaticV0, Manual }            // rename_all = "snake_case", as today

#[serde(deny_unknown_fields)]
pub struct DrivetrainParams {
    pub scheme: Scheme,
    #[serde(default)] pub max_force_n: f32,
    #[serde(default)] pub max_power_kw: f32,
    #[serde(default)] pub reverse_max_speed_kmh: f32,
    #[serde(default)] pub engine: Option<Engine>,
    #[serde(default)] pub clutch: Option<Clutch>,
    #[serde(default)] pub gearbox: Option<Gearbox>,
}
```

- The three numbers of `automatic_v0` stay plain `f32` fields under their names. Three files outside this lane read or
  assign `max_power_kw` so (section 2), and `mod before` of the wheel tests reads all three and must not change. A
  table per scheme as an enum with data would break all of them.
- No internally tagged enum and no `skip_serializing_if`: the table is saved in every snapshot by postcard, which
  writes fields by position.
- `Engine`, `Clutch`, `Gearbox`: `deny_unknown_fields`, the keys above, `Vec<[f32; 2]>` for the two torque tables,
  `[f32; 2]` for the bite range, `Vec<f32>` for the ratios.

**The checks, each a refusal that names the key and the value** (message form of `params.rs:853-855`; a variant's
keep the prefix `variant {key}: `). The limits are named constants of `drivetrain/params.rs`, each used by the check
and by the page.

| What | Refusal, for example |
|---|---|
| `automatic_v0`: the three numbers above 0, as today, with no new limit | `drivetrain.max_power_kw must be a positive number, found 0` (the test of today expects `drivetrain.max_power_kw` and `found 0`, `params_tests.rs:372-377`) |
| `automatic_v0` with a sub-table | `drivetrain.engine is the scheme manual's, found with the scheme automatic_v0` |
| `manual` without a sub-table | `drivetrain.clutch must be given with the scheme manual, found none` |
| `manual` with one of the three numbers not 0 | `drivetrain.max_force_n is the scheme automatic_v0's, found 5000 with the scheme manual` |
| engine: `stall_rpm`, `idle_rpm`, `max_rpm` above 0 and at most 100,000 | `drivetrain.engine.max_rpm must be above 0 and at most 100000, found 250000` |
| engine: stall below idle below the largest | `drivetrain.engine.stall_rpm must be below idle_rpm, found 900 against 800` |
| engine: `inertia_kgm2` from 0.001 to 1,000 | `drivetrain.engine.inertia_kgm2 must be from 0.001 to 1000, found 0` |
| engine: `governor_nm_per_rad_s` and `governor_max_nm` from 0 to 100,000 | `drivetrain.engine.governor_max_nm must be from 0 to 100000, found -1` |
| a torque table: 1 to 32 points; each speed from 0 to 100,000 and above the one before; each torque from 0 to 100,000 | `drivetrain.engine.full_torque_nm point 3: its speed must be above the point before, found 2000 after 2000` |
| clutch: `max_torque_nm` above 0 and at most 100,000; the bite range two rising travels within 0 to 1 | `drivetrain.clutch.bite_range must be two rising pedal travels from 0 to 1, found [0.7, 0.3]` |
| gearbox: 1 to 8 ratios; each ratio, `reverse_ratio` and `final_drive` from 0.01 to 100; `efficiency` above 0 and at most 1; `window_rpm` from 0 to 100,000 | `drivetrain.gearbox.ratios must have 1 to 8 gears, found 9` |
| in `vehicle/params.rs`, for a scheme with an engine: every driven axle has the same `radius_m`, and it is at least 0.05 m | `drivetrain: the driven axles must have wheels of one radius with the scheme manual, found 0.48 and 0.5` |

- Every comparison is written so that NaN and an infinite value fail, as the helpers of today are (`params.rs:817-822`).
- The caps (32 points, 8 ratios) bound what a tick costs with an edited file or snapshot. Eight is the lever's slots
  (`input.rs:78` on).
- The last check is why the vehicle keeps a small `check_drivetrain(&self, table)`: the table's own check, then the
  two relations with the axles. It is called for the vehicle's table and for each variant's, where
  `drivetrain.check()` is called today (`params.rs:356-360`, `:400`). The gearbox's side of the clutch turns at
  `v / r × i` (spec `:321-322`), which needs one `r`, and one that is not next to nothing.
- **A named wart:** under `manual`, a file that writes one of the three numbers as `0.0` reads as not having given it.
- **Not checked, and said on the page:** an engine tuned badly (one that cannot hold its idle against its own holding
  torque, or a governor too strong for its inertia). Such an engine stalls in its first ticks, which its first
  recorded drive shows. Every state it reaches is still a valid one (below). T-2210 writes the real files.

**What the limits are for: every number the drivetrain works out is finite.** They are guards, not vehicle data. They
lie far outside the spec's four vehicles, whose largest engine is 340 kW (`:415`); T-2210, which writes those files,
widens one if a real number needs it. With them, and with the two limits the tick itself keeps (3.4), the largest
value each step of the arithmetic can reach is:

| Value | At most | From |
|---|---|---|
| an engine speed, in the file or in the state | 10,472 rad/s (100,000 rpm) | the file's limit; the tick's ceiling |
| a gear's ratio times the final drive, `i` | from 0.0001 to 10,000 in size, never 0 in a gear | the two limits of 0.01 and 100 |
| the engine's torque `T` | 200,000 N·m above 0, 100,000 below | full torque plus the governor; the holding torque |
| what the clutch passes, `C` | 100,000 N·m | its limit |
| the change of the engine's speed in a tick, before the ceiling | 5,000,000 rad/s | `(T ∓ C) / J × Δt` with J at least 0.001 |
| a force the drivetrain gives the vehicle | 4 × 10¹⁰ N | `200,000 × 10,000 × 1 / 0.05` |

A 32-bit number holds 3.4 × 10³⁸. No step divides by anything but the inertia, the radius, a bite range's width (used
only strictly inside the range, where the quotient lies between 0 and 1), the width of a table's step (the same) and
a slip step that the meeting test has shown to be at least the gap (3.4). So no step gives an infinite or undefined
number for any accepted file, any input and any finite speed of the body. The tests of step 2 run the corners of
these limits.

`automatic_v0` keeps today's checks and today's expression: its drive is at most the file's `max_force_n`, since
`max_force_n.min(…)` is taken last (`vehicle/mod.rs:283-287`), and its engine speed is always 0.

**What a manual's table does not give.** The vehicle list reads `max_power_kw` (`godot-bridge/src/lib.rs:941`), which
is 0 for a manual. No file in `data/vehicles/` has the scheme until T-2210, which is told so (section 12).

### 3.3 The state

```rust
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Drivetrain {
    ignition: bool,
    running: bool,
    engine_speed: f32,          // rad/s; 0 while the engine is stopped, and always 0 for automatic_v0
    held: bool,                 // the clutch held as the last tick ended; always false for automatic_v0
    gearbox: GearboxState,
}
enum GearboxState { Selector(Selector), Lever { taken: Gear, asked: Gear } }
pub enum Gear { Neutral, Forward(u8), Reverse }   // Forward(1) is the first gear
```

- It is a field of `Vehicle`, in the place of `selector` (`vehicle/mod.rs:84`). So the signatures of `Vehicle::new`,
  `reset`, `apply_input`, `update`, `view` and `check` stay, and `lib.rs` changes only where section 5 says.
- **At the start and after a reset** (`Vehicle::new`, `vehicle/mod.rs:125-132`; `reset`, `:225-235`): the selector in
  P, or the lever's gear neutral and nothing asked; the clutch not held. The engine as the configuration says (3.6):
  running, with the ignition on and, for a manual, at its idle speed; or off, with the ignition off and the speed 0.
  A reset is "a new attempt" (`input.rs:38`), so it puts a stalled engine back to the configuration's word.
- **What T-2204 does with the ignition:** it is state, set at the start, and a stall leaves it on (spec `:343-344`).
  Nothing here reads the ignition's press or the starter; they are T-2205's (spec `:704-707`).
- **Why `held` is state.** The spec gives a held clutch a rule of its own: "the engine's speed is then set each tick
  from the body's forward speed, `ω = v / r × i`, and the torque passed is the engine's" (`:323-325`), and "The
  inertia of the engine is not added to the vehicle's mass" (`:330-331`). The body's speed changes in the physics
  step, after the drivetrain, so a held engine finds itself a little off the gearbox's side at the next tick. Without
  the flag, that tick could only slip toward it again, and the torque that turns the engine faster would be taken off
  the wheels in every tick: the engine's inertia added to the vehicle's, which the spec rules out. With the flag, the
  tick that begins held sets the speed as the spec says, and a tick that begins slipping is split in time at the
  meeting (3.4). The spec's list of the state names no clutch for a manual (`:305-312`): this flag is a reading, one
  byte, named in section 13.
- **The engine's speed has a ceiling: 100,000 rpm**, the limit of every speed in the file (3.2). A held clutch sets
  the engine's speed from the wheels, however fast they turn, and a restored body may move at any finite speed
  (section 2), so the tick keeps the gearbox's side and the engine's speed within the ceiling (3.4). No drive
  reaches it: in the test vehicle's first gear it is 760 km/h. Over-revving below it does no damage; both are stated
  limits on the page.
- **The check of a restored state** (the spec's Authorization note, `:792-794`: "every value finite, the gear one the
  gearbox has, the engine's speed within its limits"), called from `Vehicle::check` (`vehicle/mod.rs:139-206`) with a
  message that names the value:
  - the gearbox's state is the scheme's: a selector for `automatic_v0`, a lever for `manual`;
  - a forward gear, taken or asked, is from 1 to the number of the file's ratios;
  - the engine's speed is exactly 0 while the engine is stopped and for `automatic_v0`; a manual's running engine is
    from its stall speed to the ceiling, both included, which a NaN or an infinite number fails;
  - a running engine has its ignition on;
  - a held clutch belongs to a manual whose engine runs and whose gear taken is not neutral.
- **Every state a tick leaves passes this check.** The tick ends with the ceiling and then the stall test, so a
  running engine is never below its stall speed or above the ceiling, a stopped one is at 0, and a stall or a gear
  left clears `held` (3.4). The tests of step 2 hold it for the corners of the limits, and step 5 holds it through a
  snapshot of a whole simulation.

### 3.4 A tick of the drivetrain

```rust
pub struct Push { pub direction: f32, pub drive_n: f32, pub holding_n: f32, pub park_lock: bool }

impl Drivetrain {
    pub fn new(params: &DrivetrainParams, at_start: EngineAtStart) -> Drivetrain;
    pub fn step(&mut self, params: &DrivetrainParams, radius_m: f32, input: &Input, speed: f32,
                events: &mut Vec<Event>) -> Push;       // `Event` is the drivetrain's own, below
    pub fn view(&self) -> DrivetrainView;
    pub fn check(&self, params: &DrivetrainParams) -> Result<(), String>;
}
```

Names may differ; what goes in and out may not. `speed` is the body's forward speed as the tick begins; `radius_m` is
the driven wheels' radius, a plain number the vehicle passes. `drive_n` and `holding_n` are finite and never
negative, and at most one of them is above 0: which one is said by the drivetrain from the way the torque passed
through the clutch in the tick, never worked out by the vehicle from a sign (spec `:229-236`). `direction` is 1, −1
or 0, the gear's after this tick's change of gear, as today's direction follows the selector's move in the same tick
(`vehicle/mod.rs:248-280`).

**`automatic_v0`: the code of today, moved.** The selector's loop (`vehicle/mod.rs:248-272`) and the traction
(`:276-292`) move into the drivetrain with their constants (`STOPPED_SPEED`, `PEDAL_PRESSED`; `KMH` is stated again,
`1.0 / 3.6`, since the vehicle keeps its own for the steering, `:34`, `:315`). Every expression keeps its operands and
their order: an expression that is equal in algebra and differs in its last bit moves a recorded drive. One line is
new: no traction while the engine is not running (spec `:352`). It returns `direction`, `drive_n = traction`,
`holding_n = 0.0`, `park_lock = selector is P`. The selector's two events are given in the drivetrain's own small
type, and the vehicle turns them into `Event::SelectorMoved` and `Event::SelectorRefused`, the same events in the
same order as today.

**`manual`.** With `a` the accelerator and `c` the clutch's travel, both 0 to 1 (`Input::clutch_fraction` is new,
beside `throttle_fraction`, `input.rs:187-189`); ω the engine's speed; J its inertia; `i` the gear's ratio times the
final drive, negative in reverse, 0 in neutral; η the efficiency; r the radius; Δt the tick.

1. **The slot asked for.**
   - With a lever (`input.lever` is not `Lever::None`): neutral, the slot, or reverse, as the lever stands. A slot the
     gearbox does not have asks for neutral: the lever is in none of its slots.
   - Without one: gear up moves the slot asked for one step up the row R, N, 1 … n, and gear down one step down; at
     an end it stays; both in one tick change nothing.
2. **Taking it**, when the slot asked for is not the gear taken:
   - the gear taken becomes neutral at once, and the clutch is no longer held: the lever has left its slot, and
     "neutral is always taken" (spec `:353`);
   - a forward slot is taken when the clutch is pressed past the bite (`c` at the bite range's upper end or beyond),
     or when the engine's speed fits it: `|ω − ω_g|` within `window_rpm × 2π / 60`, with `ω_g` of that slot as
     step 5 works it out;
   - reverse is taken under the same condition, and only at a stand: `|v|` below 0.3 m/s, the selector's limit of
     today;
   - a slot not taken yet is taken in the first tick in which that holds (spec `:353`).
3. **What the clutch can pass, `C`:** the largest torque at and below the bite range's lower end, nothing at and
   above its upper end, and `max_torque_nm × (hi − c) / (hi − lo)` strictly between them; 0 in neutral. It is written
   with those three comparisons, so the division happens only where its result lies between 0 and 1.
4. **An engine that is not running** keeps its speed 0 and gives only the holding force (spec `:329-330`,
   `:343-346`): `holding_n = min(C, holding(0)) × |i| × η / r`, where `holding(0)` is the holding table read at the
   engine's own speed, 0.
5. **A running engine.**
   - **The gearbox's side:** `ω_g = v / r × i`, positive when the vehicle rolls with its gear. The speed is first
     kept within ±1,000,000 m/s and the result within ± the ceiling of 3.3, so no step of it is infinite.
   - **Its torque** (spec `:314-318`): `T = a × full(ω) − (1 − a) × holding(ω) + governor`. The two tables are read
     by straight lines between their points and held at their ends; `full` is 0 above `max_rpm`; `governor =
     (k × (ω_idle − ω))` kept from 0 to `governor_max_nm`. `T` is read once a tick and holds for all of it: at the
     engine's speed as the tick begins, or, for a tick that begins held, at the speed just set from the body.
   - **Clutch open or neutral** (`C` is 0): `ω += T / J × Δt`; no force; not held.
   - **A tick that begins held** (the flag of 3.3, and `C` above 0): `ω = ω_g` first, as the spec's rule for a held
     clutch says, and `T` is read at that speed. Then the rest of the tick, below, lasts the whole tick.
   - **A tick that begins slipping** has a first part. The clutch passes `C` toward the slower side (spec
     `:322-323`), so the engine's speed changes at the rate `(T − C) / J` when it is the faster and `(T + C) / J`
     when it is the slower. Let `gap = ω_g − ω`, and `step` what a whole tick at that rate changes. The two sides
     **meet** in this tick when `step` has the gap's sign and is at least as large. If they do not meet, the tick is
     all slip: `ω += step`, and the torque passed is `C`, toward the wheels when the engine is the faster and toward
     the engine when it is the slower. If they meet, the first part lasts the share `x = gap / step` of the tick,
     from above 0 to 1, and the rest of the tick the share `1 − x`. A tick that begins with the two speeds equal has
     no first part: `x` is 0.
   - **The rest of the tick, from the meeting**, for the share `1 − x`:
     - `|T| ≤ C`: the clutch **holds**. The engine's speed ends at `ω_g`, the torque passed is the engine's, `T`
       (toward the wheels when positive, toward the engine when negative), and the tick ends held.
     - `T > C`: it cannot hold, and the engine runs ahead: `ω = ω_g + (T − C) / J × Δt × (1 − x)`, passing `C` toward
       the wheels; not held.
     - `T < −C`: the engine falls behind: `ω = ω_g + (T + C) / J × Δt × (1 − x)`, passing `C` toward the engine; not
       held.
   - **The force is the tick's mean.** With the torque passed counted positive toward the wheels, `M = m₁ × x + m₂ ×
     (1 − x)`, `m₁` the first part's and `m₂` the rest's. `drive_n = M × |i| × η / r` when `M` is above 0;
     `holding_n = −M × |i| × η / r` when it is below (spec `:325-329`). So the engine's speed and the wheels' force
     come from one history of the torque: in every branch, `J × (ω after − ω before) = (T − M) × Δt`, where a held
     tick's "before" is the speed just set from the body. A test of step 2 holds that equation.
6. **The ceiling, then the stall test, last.** The engine's speed is kept at or below the ceiling. Then a running
   engine below `stall_rpm` stops: its speed is 0, the ignition stays on, the clutch is not held. **The tick in which
   it stalls gives the force already worked out**, from the torque the engine passed while it still ran in that tick.
   From the next tick on, step 4 gives the stopped engine's holding force and no drive.

The reviewer's case of round 1, as this tick works it: ω = 100 and ω_g = 100.5 rad/s, T = 20 and C = 10 N·m, J = 1,
not held. The engine is the slower, so its rate is 30 rad/s², `step` is 0.5 and equals the gap: they meet as the tick
ends, `x` is 1. The engine ends at 100.5 rad/s and the tick's force is the holding force of 10 N·m. In the next tick
the speeds are equal and T is above C, so the engine runs ahead to 100.5 + 10/60 rad/s, and that tick's force is the
drive of 10 N·m.

What follows from the six steps, each a test of step 2 below:

- moving off: the engine's side is the faster and the clutch's share drives; let in slowly, the two meet above the
  stall speed and the clutch holds; let in at once with too little accelerator, the engine falls below its stall
  speed first, and stalls, and the tick of the stall still drives;
- a change up under power: the driver presses the clutch while the engine pulls; `C` falls below `T`, and the tick
  that began held runs ahead and still drives, with no tick of holding force in between;
- braking to a stand in gear: the held engine follows the wheels down and stalls;
- rolling against the gear, `ω_g` is negative: the engine's side is the faster, so the clutch's share is a drive
  along the gear, against the motion, as rows 4 and 5 of the table expect;
- a stalled engine gives a holding force and no drive, in every tick after the one it stalled in.

The two pure functions of the criterion's arithmetic are `ω + net / J × Δt` and `v / r × i`, written once and used by
the steps above.

### 3.5 The forces at the wheels, in the vehicle module

`apply_input` keeps its order (`vehicle/mod.rs:245-341`) "with the drivetrain in the place of the traction expression"
(spec `:226-227`). It becomes two parts, so that a test can give the second a drive of its own making:

1. the speed (`:245`); `let push = self.drivetrain.step(…)`, with the events turned into the simulation's; the brake
   lamps and the handbrake's flag (`:273-274`);
2. a private `fn drive_wheels(&mut self, input, params, physics, speed, push)`: the service brake, the handbrake,
   rolling resistance and the park lock as today (`:294-310`, the lock now from `push.park_lock`), the steering as
   today (`:312-319`), and the wheel loop.

**The wheel loop.** For each wheel, with today's expressions for `s` (the `axle_brake` of `:331-335`), `r` (`rolling`,
`:304`) and `l` (`lock`, `:338`):

- **`automatic_v0`:** a driven wheel's `f = push.direction * push.drive_n / driven_count`, today's expression with
  today's `driven_count` (`:321-322`, `:327`); `h = 0.0`. It shares "among all its driven wheels, as today" (spec
  `:238`), and casts no ray of its own.
- **A scheme with an engine:** the drive and the holding force are shared equally among the driven wheels that are on
  the ground this tick, and among all driven wheels when none is (spec `:237-238`). A driven wheel off the ground,
  while another is on it, gets `f = 0.0` and `h = 0.0`.
- **A wheel that is not driven:** `f = 0.0`, `h = 0.0`.

**"On the ground this tick" is this tick's ray.** The library casts each wheel's ray inside `update_vehicle`, after
the forces are set, and offers no call that casts alone (section 2). So for a scheme with an engine the vehicle casts
the same ray itself, before it shares the forces: a private `fn on_the_ground_now(&self, physics: &PhysicsWorld)` in
`vehicle/mod.rs`, for the driven wheels.

- The pipeline is `physics.broad_phase.as_query_pipeline(physics.narrow_phase.query_dispatcher(), &physics.bodies,
  &physics.colliders, QueryFilter::new().exclude_rigid_body(self.chassis))`: the tree, the dispatcher and the filter
  of `update` (`vehicle/mod.rs:346-351`), by shared reference, which `apply_input` has (`:242`).
- The ray is the library's, term for term (Rapier `:328-329`, `:336-341`): from `pose * wheel.chassis_connection_point_cs`,
  along `pose.rotation * wheel.direction_cs`, of the length `wheel.suspension_rest_length + wheel.radius`, with
  `pose` the body's `position()`; the call is `cast_ray_and_get_normal(&ray, 1.0, true)`, and a wheel is on the
  ground when it returns a hit.
- It is this tick's answer: nothing moves the body, the colliders or the tree between `apply_input` and `update`
  (section 2), so the library's own cast a moment later finds the same. A test of step 3 holds the two equal, wheel
  by wheel, through a wheel leaving the ground as another lands.
- It reads no flag of an earlier tick. So the first tick of a vehicle, the tick after a reset and the tick after a
  restore share as any other, from the body's pose alone, which is state.
- The answers are kept in an array of the unit's most wheels, ten (`MAX_AXLES`, `params.rs:14`): no allocation.
- **`update` is not touched** (`vehicle/mod.rs:344-361`): the wheel's contact stays where it is. What T-2242 will
  meet is in section 10.

Then one pure function, with no physics type in its signature, gives the wheel its engine force and its brake by the
table (spec `:254-261`); `d` is `push.direction`, `v` the speed of `:245`:

| Row | When | Engine force | Brake |
|---|---|---|---|
| 6 | `f == 0.0` | `f` itself | `(s + r + l + h) * DT` |
| 1 | `f != 0.0`, `s == 0.0` | `f` | `(s + r + l) * DT` |
| 2 | `v * d >= 0.0`, `f.abs() > s` | `f - d * s` | `(r + l) * DT` |
| 3 | `v * d >= 0.0`, `f.abs() <= s` | `0.0` | `(s - f.abs() + r + l) * DT` |
| 4 | `v * d < 0.0`, `f.abs() > s` | `f + d * s` | `(r + l) * DT` |
| 5 | `v * d < 0.0`, `f.abs() <= s` | `0.0` | `(s + f.abs() + r + l) * DT` |

```rust
fn wheel_force(f: f32, h: f32, s: f32, r: f32, l: f32, d: f32, v: f32) -> (f32, f32) {
    if f == 0.0 { return (f, (s + r + l + h) * DT); }          // row 6: f itself, so -0.0 keeps its bits
    if s == 0.0 { return (f, (s + r + l) * DT); }              // row 1
    let against = v * d < 0.0;
    if f.abs() > s { (if against { f + d * s } else { f - d * s }, (r + l) * DT) }       // rows 4, 2
    else { (0.0, (if against { s + f.abs() } else { s - f.abs() } + r + l) * DT) }      // rows 5, 3
}
```

**The sedan's bits.** Row 6 hands back `f` itself, so the negative zero of R with no drive stays (section 2), and adds
`h`, a positive zero, last: `s + r + l` ends with `+ l`, which is a positive zero or more, so the sum is never a
negative zero and adding `0.0` changes no bit. Row 1 is today's expression. The sedan reaches no other row: its
pedal cuts its drive and its handbrake is on the axle that does not drive (spec `:273-278`). The rows' sums are
written in the order shown and in no other.

**What is finite at a wheel.** The engine force is finite for every accepted file. A manual's share is at most
4 × 10¹⁰ N (3.2), and rows 2 and 4 add at most a brake smaller than it. An automatic's share is at most half the
file's `max_force_n`, since a vehicle has two driven wheels at least (section 2), so row 4's sum of a share and a
smaller brake stays below the largest number. The brake is never negative, and finite whenever today's sum
`s + r + l` is. **What stays as it is today:** the brakes' two forces and the body's mass have no largest value
(section 2), so a file with such numbers can give a wheel an infinite brake today (`vehicle/mod.rs:295-310`, `:332`,
`:339`), and still can after this change. By the reads it does none of the harm an infinite engine speed would:

- the library reads a wheel's brake only as the limit of the impulse that stops the wheel (Rapier `:618-633`,
  `:771-772`), so an infinite brake stops the wheel as any brake large enough does;
- the car's check on restore reads no wheel's force or brake (`vehicle/mod.rs:139-206`), so no restore fails from it;
- an infinite `s` goes through rows 3, 5 and 6 as an infinite brake, never as an undefined number (a test of
  step 3).

This plan adds no limit to those keys: they are the description's, not the drivetrain's, and rows 6 and 1 stay
today's expressions to the bit. It is named to the coordinator (section 14).

**One rule for every scheme: a change to name.** An `automatic_v0` vehicle with the handbrake on a driven axle, such
as `crates/sim-core/tests/vehicles/three-axle.toml` (`:62`, `:72`), is today given its whole drive while the handbrake
is on, since the library ignores a driving wheel's brake. By the table it now nets the two (rows 2 to 5). No test of
today drives one with the accelerator and the handbrake together: the wheel tests use the accelerator alone
(`wheel_tests.rs:455`) or the brakes alone, and neither `tests/axles.rs` sets the handbrake
(`crates/sim-core/tests/axles.rs:45`, `:57`, `:75-76`, `:89`, `:192`; `crates/sim-server/tests/axles.rs:70`). The
game's wheels check drives with `"handbrake": false` (`game/tests/wheels.gd:86`). The sedan is not such a vehicle: its
handbrake is on its rear axle, which does not drive (`data/vehicles/sedan.toml:43`, `:70`). A test of step 3 now
states the new behaviour.

### 3.6 Whether the engine runs at the start

- `pub enum EngineAtStart { Running, Off }`, with `Running` the default and the words `running` and `off` (spec
  `:390-391`).
- **In the configuration:** `VehicleParams` gains `#[serde(default)] pub engine_at_start: Option<EngineAtStart>`, beside
  `chosen_variant` and by its rule (`params.rs:41-44`). `None` means the configuration does not say: running.
  `from_toml` refuses a file that gives it, in the words of `:285-289`: "engine_at_start is the configuration's to
  give, not the file's, found …". `with_variant` keeps it, by its `..self.clone()` (`:299-307`).
- **In a scenario:** `Scenario` gains `#[serde(default)] pub engine: EngineAtStart` (`scenario.rs:22-23` on), and
  `load` sets it into the vehicle it has read (`:134`, before `:158-163`). A scenario that does not say is `running`,
  so no recorded drive changes (spec `:390-391`).
- **In the game:** nothing. T-2205 makes the game's modes say `off` (spec `:704-705`), in the bridge.

**Why not a field of `SimConfig`** (accepted in round 1). The spec says "the drive's configuration", and `SimConfig`
is it. But the word then needs a new line in seventeen places, fifteen of them in files of other sessions or outside
the brief (section 2). The vehicle's description already carries one word that the configuration gives and a file may
not, `chosen_variant`; this is a second, and it travels inside `SimConfig` as that one does, so a snapshot and a
replay say how the drive began. Not chosen either: a field of the start pose, which an exercise's file could then
set; a setter on `Sim`, which the snapshot would not hold.

### 3.7 The view, the selector's word, the events

- `VehicleView` gains `pub drivetrain: DrivetrainView` (`vehicle/mod.rs:47-67`; it is built in one place, `:392-402`):
  the ignition, whether the engine runs, its speed in rad/s, the direction, whether the clutch held as the tick
  ended, and for a lever the gear taken and the slot asked for. It is what the tests read, and what T-2206 will send.
- `VehicleView.selector` stays. For `automatic_v0` it is the selector. For a lever it is the gear's direction in the
  selector's words: N, D or R, never P. **A named interim**, until T-2206 sends the gear: the state message's selector
  (`crates/sim-server/src/convert.rs:145`) and the column `sim-headless` prints show a manual's direction.
- **No new variant of `sim_core::Event`, and no change to the protocol.** `convert.rs` matches the events without a
  catch-all (`:341-354`), and so does the bridge (`godot-bridge/src/lib.rs:257-267`): a new event is a new message,
  a new protocol version and an edit of the bridge. The spec lists "a gear taken or refused, the engine started or
  stalled" under *What the game is sent* (`:605-606`), which the brief gives to a later criterion ("What the game is
  sent of the drivetrain is a later criterion (T-2206)"). Here a test reads a stall and a gear from the view.

### 3.8 The formats

| Format | Today | After | Why |
|---|---|---|---|
| snapshot | 9 (`snapshot.rs:18`) | **10**, once | the vehicle's state holds the drivetrain; the description holds the new tables and the engine's word |
| replay | 6 (`replay.rs:32`) | 6 | its own layout does not change: key frames are bytes, and `Input` is the same |
| checkpoint | 3 (`checkpoint.rs:14`) | 3 | the same |
| protocol | 11 (`codec.rs:17`) | 11 | no message changes (3.7) |

The history comment above `FORMAT_VERSION` gains its entry for 10 (`snapshot.rs:10-17`). If the number is no longer 9
when the build starts, the builder takes the next free one, once.

**`Input` does not change**: it gains the method `clutch_fraction` and no field. So an input's 24 bytes in memory, 16
in the file and 26 at its largest stay (`recording.md:29-32`), and so does the test that holds the last figure
(`tcp.rs:134-167`).

**What refuses an old recording.** A snapshot of format 9 by its format (`snapshot.rs:105-110`). Every snapshot,
checkpoint and replay of an earlier build also by its build id: this change adds files under sim-core's `src/`, which
the build id hashes (`crates/sim-core/build.rs:37-66`). Nothing is converted (spec `:609-611`).

### 3.9 Determinism, cost, who can reach it

- **Rule 4.** The drivetrain is driven only by the tick's input and the speed the last step left; it holds no clock
  and draws no random number, and the sharing reads the body's pose, which is state. Its arithmetic is exact in the
  sense of 3.1, and the text test of 3.1 holds the words that would break it. Tests: two runs of a manual drive give
  equal bytes; a restored snapshot continues the same, in each recorded drive; a manual drive plays again through a
  replay and a take-over (step 6).
- **What a tick costs.** The spec expects "a handful of arithmetic a tick and two table lookups; it is not measured
  apart" (`:779`). A scheme with an engine also casts one ray for each driven wheel, two for a car, beside the
  library's one for each wheel. This plan measures it once, since rule 12 of the system model asks for measured
  claims:
  - `an_axle_costs` is run again (`crates/sim-core/tests/axles.rs:170-228`); its row for two axles and its snapshot
    sizes replace the table on `description.md:139-152`, which the drivetrain's bytes make untrue;
  - a new ignored measurement in the same form, `a_manual_gearbox_costs`, in the new `tests/drivetrain.rs`: the manual
    test vehicle and the sedan, which differ in their drivetrain only (step 6), by turns, the middle of 21 runs of
    3,000 ticks in a release build. Its figure goes on the drivetrain's page with the command, the machine and the
    date.
- **Scale.** One drivetrain for the one driven vehicle; no allocation in a tick without an event; a lookup walks at
  most 32 points; a manual casts two to ten rays more a tick.
- **What a recording takes.** A key frame is a whole snapshot, so each grows by what the state and the description
  gain: for the sedan about a dozen bytes on about 2,640 (`recording.md:94`), measured in step 7. The bound stays
  32 MiB, counted in bytes; how long it holds moves by that share. The page's figures are renewed (section 7).
- **Authorization.** One player on one machine (spec `:786-787`). A vehicle's file is data, checked whole and refused
  by the name of its first wrong value. A restored state is checked (3.3), and its description is checked again
  (`lib.rs:147-148`), so the limits of 3.2 hold for an edited snapshot too. The caps of 3.2 keep an edited file from
  making a tick slow, and its limits keep every number of the drivetrain finite. No personal data, no new way in.

## 4. The steps, in order

A test is written and seen to fail before the code that makes it pass. A test that cannot compile yet is red by the
compiler's message, which the builder notes. After each step: the crate's tests, and
`the_sedans_numbers_are_those_of_before_to_the_bit` among them.

**Step 0, before any edit.** The lane's hold is lifted. Read again what section 11 names. Count the vehicle module
(section 2's way). Take phase B of the baseline (section 8).

**Step 1: the table.** Tests first.

- `drivetrain/params_tests.rs`: the sedan's `[drivetrain]` text parses to `automatic_v0` with its three numbers; the
  manual's text of 3.2 parses; each refusal of 3.2's table by key and value, with a NaN and an infinite number among
  the values; each limit from both sides (the value at the limit accepted, the next one refused), among them the
  reviewer's `inertia_kgm2 = 1e-40`; a table of 33 points and one of 9 ratios; the lookup at a point, between two,
  below the first and above the last, with one point, and with two points a hair apart.
- `vehicle/params_tests.rs`, added: a file that gives `engine_at_start` is refused in the words of 3.6; a manual
  vehicle whose driven axles differ in radius is refused; one whose driven wheels' radius is 0.04 m is refused; the
  manual test vehicle's file is read and checked.
- The manual test vehicle's file is written in this step, in the form step 6 gives: the tests of steps 3 and 5 read
  it. Its numbers are tuned when the drives are written.
- Then the code: `drivetrain/params.rs`; `mod drivetrain;` in `lib.rs`; in `vehicle/params.rs` the two fields' type,
  the `pub use`, `check_drivetrain`, `engine_at_start`; out of it `Scheme`, the old struct and its `impl`
  (`:192-205`, `:653-664`).
- `tests/drivetrain_alone.rs`, with the list of files as they then are, and its text test.

**Step 2: the state and the tick, with no vehicle.** Tests first, in `drivetrain/tests.rs`, on a table parsed from a
text in the test:

- the two numbers of the criterion's arithmetic;
- the clutch: nothing at and above the bite's upper end, the largest at and below the lower, half in the middle, and
  a bite range a hair wide;
- `automatic_v0`: the selector's four rules and its two events; the traction of today at three speeds; no traction
  with the engine off;
- the slot asked for: by the lever; by gear up and down along R, N, 1 … n, with both ends; a lever's slot the gearbox
  lacks; a lever present makes the presses count for nothing;
- taking a slot: with the clutch past the bite; without it when the speeds fit, and not when they do not; neutral at
  once on leaving a slot, and the clutch then not held; reverse only below 0.3 m/s; a slot asked for is taken in the
  first tick in which it may be;
- **the clutch's meeting, by hand.** With J = 1 kg·m² and C = 10 N·m, each case names the engine's speed after the
  tick, the torque passed as the tick's mean (positive toward the wheels) and whether the tick ends held:

  | Begins | ω | ω_g | T | Ends at | Mean passed | Held |
  |---|---|---|---|---|---|---|
  | slipping, the engine slower, meeting as the tick ends (the reviewer's) | 100 | 100.5 | 20 | 100.5 | −10 | no |
  | the tick after it | 100.5 | 100.5 | 20 | 100.5 + 10/60 | +10 | no |
  | slipping, the engine slower, meeting at half the tick, then holding | 100 | 100.125 | 5 | 100.125 | −2.5 | yes |
  | slipping, the engine faster, meeting at half the tick, then holding | 100 | 99.875 | −5 | 99.875 | +2.5 | yes |
  | slipping, the engine slower, meeting at half the tick, then running ahead | 100 | 100.25 | 20 | 100.25 + 10/120 | 0 | no |
  | slipping, the engine faster, meeting at half the tick, then falling behind | 100 | 99.75 | −20 | 99.75 − 10/120 | 0 | no |
  | equal as the tick begins, the torque within the clutch | 100 | 100 | 5, then −5 | 100 | +5, then −5 | yes |
  | equal as the tick begins, the torque beyond the clutch | 100 | 100 | 20, then −20 | 100 ± 10/60 | +10, then −10 | no |
  | slipping and not meeting, either side | 100 | 110, then 90 | 0 | 100 + 10/60, then 100 − 10/60 | −10, then +10 | no |
  | held as the tick begins, the body a little faster | 100, flag set | 101 | 5 | 101 | +5 | yes |
  | held as the tick begins, the torque beyond the clutch | 100, flag set | 101 | 20 | 101 + 10/60 | +10 | no |

  The test fixes `T` by a table that gives it at every speed, so the numbers are the table's. A tolerance of one part
  in 100,000 allows for the tick's length not being a binary fraction;
- **the clutch's meeting, by seed.** Ten thousand cases from a small generator in the test file with a fixed seed:
  speeds, gaps of both signs from nothing to twice a tick's step, torques of both signs within and beyond the clutch,
  inertias from 0.05 to 2. For each, the tick's result is compared with a reference written another way: the same
  tick walked in 4,096 sub-steps in 64-bit numbers, each sub-step slipping toward the other side, landing on it when
  it would pass it, and from then holding or slipping by the torque's sign. The engine's speed and the mean torque
  passed agree within one part in a thousand of the tick's largest torque and step. In every case the tick also
  keeps `J × (ω after − ω before) = (T − M) × Δt` within rounding, and gives at most one force;
- **the stall's tick:** a slipping engine that ends a tick below its stall speed gives that tick the drive it had
  worked out, and is stopped with its speed 0, the ignition on and the clutch not held; the next tick gives the
  holding force `min(C, holding(0)) × |i| × η / r` and no drive. The same for a held engine that the body's speed
  takes below the stall speed: that tick passes the engine's torque, the next only holds;
- stalling otherwise: let in at once at a stand; after it, only a holding force, at most what the clutch passes,
  none in neutral or with the clutch pressed, and no drive with the accelerator down;
- **every accepted table keeps the numbers finite.** For each limit of 3.2 at its smallest and at its largest, all
  together and one at a time with the others at the test vehicle's values, and a seeded thousand of mixtures: 240
  ticks with the accelerator at 0 and at 1, the clutch pressed, half way and released, the lever in neutral, first,
  the top gear and reverse, and the body's speed at 0, ±0.001, ±30 and ± the largest finite number, alone and
  changing from one to another between ticks. After every tick: the engine's speed and both forces are finite, no
  force is negative, at most one is above 0, the state passes its own check, and the state written by postcard and
  read back is equal and passes it too;
- the start: running at idle with the ignition on; off;
- the check: each refusal of 3.3, among them a running engine above the ceiling, an infinite speed and a held clutch
  in neutral;
- the state in postcard, there and back.

Then `drivetrain/mod.rs`, and `Input::clutch_fraction`.

**Step 3: the vehicle uses it, and the snapshot's format goes up in the same step.** Tests first.

- `vehicle/force_tests.rs` (new, declared beside `wheel_tests` at `vehicle/mod.rs:12-13`):
  - each row of 3.5's table on the pure function, forwards and mirrored, with the criterion's numbers: row 2 mirrored
    gives −960 N from −1,000 N and 40 N; row 5 gives no engine force and 2,000 N × Δt from 1,000 N and 1,000 N at
    −1 m/s; row 4 gives 1,400 N with 400 N; row 6 adds a holding force of 300 N to a brake of 400 N, and hands back a
    negative zero as it came; an infinite brake gives an infinite brake and no undefined number in rows 3, 5 and 6;
  - through `drive_wheels`, with the physics, built and stepped as `wheel_tests.rs` does it (`built`, `:15-21`; a tick
    is `apply_input`, `update`, `physics.step()`, `:664-668`), on a car that has first stood for two seconds: the
    sedan's values with both axles' `brake_share` at 0.5 and `brakes.max_force_n` at 1,600, so that a full pedal is
    exactly 400 N at a wheel; a push of 2,000 N forwards on its two driven wheels; the body at −0.001 m/s. The driven
    wheels are given 1,400 N in the first tick and 600 N from the second, and the car moves off forwards. All of it
    reversed: −1,400 N, then −600 N, and it moves off backwards;
  - **the wheels on the ground, with the physics.** The manual test vehicle, given a drive of 2,000 N of the test's
    making through `drive_wheels`, each time followed by `update` and by no physics step, so that the body stands
    where the test puts it (`set_position`, as `reset` does, `vehicle/mod.rs:228`). The poses, one after another:
    standing; rolled about its forward axis and raised so that its left driven wheel hangs; rolled the other way, so
    that the left lands as the right leaves; lifted clear of the ground; standing again. After each `update` the
    library's own flags (`raycast_info().is_in_contact`) are read, and they must be what the pose was made for. The
    forces set before that cast must fit them: 1,000 N each; all 2,000 N on the right; all on the left; 1,000 N each
    ("all driven wheels, when none is"); 1,000 N each. With last tick's flags the third pose would give the hanging
    wheel all of it;
  - the first tick: a vehicle just built, put into the rolled pose before its first update, has every flag false
    (Rapier `:181`), and its first `drive_wheels` still gives the whole drive to the wheel that is down;
  - a reset: from the rolled pose, `reset` (`vehicle/mod.rs:225-235`), and the next `drive_wheels` shares 1,000 N
    each, though the flags still say what the last cast found;
  - the sharing's arithmetic, on a small pure helper with made-up flags: the holding force is shared as the drive is;
  - the manual test vehicle, stalled in first by its own inputs: pushed to 1 m/s forwards, and again backwards, it
    comes to rest and stays; its speed never passes to the other side; no wheel is given an engine force in any tick;
    in neutral the same push rolls it at least three times as far;
  - **`automatic_v0` with the handbrake on a driven axle**, through `apply_input`: the three-axle test vehicle at a
    stand in D with the accelerator down. Without the handbrake its four driven wheels are each given a quarter of
    its drive, as today. With it, the two front wheels still are, and the two rear wheels, which have the handbrake,
    are given no engine force and a brake of their handbrake's share less that quarter, plus rolling resistance,
    times Δt (row 3). The same in R with the signs turned. The expected numbers are worked out in the test from the
    file's values, not written as literals.
- `lib.rs`, in the list of damaged states (`:730`): an automatic's engine given a speed; a lever's state in an
  automatic. Refused on restore, the running simulation kept.
- `lib.rs`, a restore in the middle of a change of contact: a simulation of the manual test vehicle with the clutch
  slipping in first, its body put into the rolled pose of the test above through the test's access to the state (as
  `lib.rs:617` reaches the random source), one step, then `Sim::from_snapshot(&sim.snapshot())`. Both run 120 ticks
  with the same inputs while the car falls back onto its wheels, and their snapshots are equal after every tick.
- Then the code: `Vehicle` holds the drivetrain; `new`, `reset`, `apply_input` in its two parts, `view`, `check`;
  `on_the_ground_now`, the sharing and the pure function; `pub use crate::drivetrain::Selector` in `vehicle/mod.rs`,
  so `lib.rs:47-50` and the event's own import stay as they are; a `#[cfg(test)]` way for a test to set the selector
  and to damage the drivetrain, as `remove_wheels` is (`vehicle/mod.rs:219-223`); `FORMAT_VERSION` 10 with its
  comment.
- In `wheel_tests.rs`, four lines change and no other: the three that set `car.selector` (`:347`, `:450`, `:524`) and
  the one that reads it (`:675`). `mod before` (from `:51`) stays byte for byte.

**Step 4: the engine at the start.** Tests first.

- In `crates/sim-server/src/scenario.rs`'s tests (from `:233`): a scenario with `engine = "off"`, one without the key,
  one with another word, refused.
- In the new `crates/sim-core/tests/drivetrain.rs`: the sedan with the engine off stays where it is in D with the
  accelerator down; a manual with the engine off is stopped with the ignition off; a reset of a stalled engine puts it
  back to the configuration's word.
- Then `Scenario.engine` and the line in `load`.

**Step 5: a manual vehicle through the simulation.** In `tests/drivetrain.rs`, on the test vehicle of step 6, in the
form of `crates/sim-core/tests/axles.rs:12-17`:

- it moves off in first with the clutch let in slowly: the clutch first slips, with the engine's side the faster, for
  at least one tick, and then holds;
- **a held engine's speed, compared with the right speed.** The view after a tick holds the body's speed as the
  physics step left it (`vehicle/mod.rs:396`, after `lib.rs:404`), which is the speed the next tick's drivetrain
  reads (`vehicle/mod.rs:245`), since nothing but a reset moves the body in between. So the test keeps the view of
  the tick before, and for every tick whose view says the clutch held, the engine's speed equals `v / r × i` with
  `v` the forward speed of the view before, by the drivetrain's own function. It asserts nothing of the kind for a
  tick that slipped, and there is at least a second of held ticks;
- it stalls with the clutch let in at once, and the tick of the stall is the last that drives;
- it stalls when braked to a stand in gear;
- a snapshot taken while the clutch slips restores with its view and goes on the same, as
  `crates/sim-core/tests/axles.rs:71-94` does; so does one taken while it holds;
- **every state it reaches restores.** The test vehicle with its inertia at the smallest accepted value, revved in
  neutral and driven through a start and a stall: after every tick, `Sim::from_snapshot(&sim.snapshot())` succeeds
  and every number of the view is finite. The forces at the wheels stay the test vehicle's, so the physics is not
  what is tested;
- two runs of one drive give equal bytes; the ignored measurement.

**Step 6: the test vehicle's numbers and the four recorded drives.**

- **`crates/sim-core/tests/vehicles/manual.toml`** (written in step 1). A test file, never in `data/vehicles/`, so the
  picker does not list it; the criterion asks for recorded drives of "a vehicle with a manual gearbox", not for a
  vehicle a player picks, and the brief says: "A file that exists for tests and recorded drives lives in a test
  folder, as `crates/sim-core/tests/vehicles/three-axle.toml` does."
  - Its header follows `three-axle.toml:1-9`: what it is for, who reads it, and the four labels `Source:`,
    `Licence:`, `Date:` and `Grade:`.
  - Its body, axles, shape, tyres, brakes, steering, aero and controls are the sedan's numbers of that day, copied,
    so that the two differ in their drivetrain only: the ride is one already known to stand, and the cost measurement
    compares like with like. The header says so in plain words: those numbers are `data/vehicles/sedan.toml`'s as of
    its date, with their sources and grades there; the drivetrain's are invented for the tests and copy no vehicle
    (grade D).
  - Its drivetrain is 3.2's proposal. No variant. On the sedan's wheels of 0.32 m (`data/vehicles/sedan.toml:46`),
    fifth turns the engine at about 1,280 rpm at 45 km/h: above its idle, and under the ground's limit of 50
    (`data/exercises/free.toml:11`).
  - The provenance test reads five folders under `data/`, and neither `data/scenarios` nor a test folder
    (`crates/sim-core/tests/data_provenance.rs:10`).
- **Four scenarios** in `data/scenarios/`, on the exercise `free`, with `traffic = "none"`, `expect_faults = []`,
  `expect_finished = false`, and `vehicle = "../../crates/sim-core/tests/vehicles/manual.toml"`. Each begins with the
  looks of `data/scenarios/free-speeding.toml:15-24` (the centre mirror, then over a shoulder, within 3 s before the
  car rolls), so that moving off raises no observation fault. Each entry is the whole held input (section 2), so the
  clutch and the lever are said again in every entry. Each has a header that says what it shows and how to run it.

| File | Gears by | What it shows |
|---|---|---|
| `manual-move-off.toml` | gear up and down | clutch down, first, the clutch let in through the bite with some accelerator; it drives in first; clutch down, the brake, neutral; it stands with the engine running |
| `manual-stall.toml` | the lever | clutch down, first, the clutch let go at once with no accelerator; the engine stalls and the car comes to rest less than a metre from its start; the accelerator pressed later does nothing |
| `manual-gears.toml` | gear up and down | up through every gear to fifth and down again to first, each change with the clutch, never above 45 km/h; clutch down, to a stand; longer than 300 ticks, so that its recording has a key frame after the first |
| `manual-brake-to-stand.toml` | the lever | off in first, second, then the brake with the clutch left alone; the engine stalls as the car comes to a stand, and holds it |

- **`crates/sim-server/tests/drivetrain_drives.rs`** (new). It loads each drive as `sim-headless` does
  (`Scenario::load`, `Sim::new_on`, `inputs()`), steps it, and reads the drivetrain's view at every tick:
  - `manual-move-off`: first is taken; the engine never stops; the clutch slips, then holds; at every held tick the
    engine's speed is `v / r × i` of the view before (step 5's rule), and there are at least 60 such ticks;
  - `manual-stall`: the engine runs, then is stopped with the ignition on; the car is at rest at the end, less than
    a metre from its start; the engine stays stopped, with the accelerator down too;
  - `manual-gears`: the forward gears taken, neutral left out, are 1, 2, 3, 4, 5, 4, 3, 2, 1; the engine never stops;
    the speed stays below 50 km/h; the held ticks keep step 5's rule in every gear;
  - `manual-brake-to-stand`: at the end the car is at rest, a gear is taken, and the engine is stopped;
  - in each, at two or three ticks named in the test (the clutch slipping, a slot asked for and not yet taken, the
    clutch held, the tick after a stall), `Sim::from_snapshot(&sim.snapshot())` runs beside the drive with the same
    inputs, and the two snapshots are equal at the drive's end;
  - **`manual-gears` through a replay and a take-over.** The drive runs through a server that records it, as
    `crates/sim-server/tests/scenarios.rs:156-164` does, and the test keeps the state's hash at two ticks that are no
    key frames: one with the clutch slipping in a change of gear, one with it held (`host.sim().state_hash()`, as
    `:216-217`). `Control::PlayFrom` at each puts the replay at that tick with the drive's hash (as `:235-250`).
    `Control::TakeOver` at the first, then the drive's own inputs from there to its end, gives the drive's last hash
    (as `crates/sim-server/tests/replay.rs:142-153`). So a manual's state comes back through a key frame and the
    inputs after it, and goes on.
- The drives are written by hand. The entries' ticks and pedal values are the builder's to tune until each drive
  shows what its header says, and so are the test vehicle's numbers, within the limits of 3.2. The handoff names
  every number that differs from 3.2.

**Step 7: the measurements**, in a release build, on a quiet machine, with their commands: `an_axle_costs` and
`a_manual_gearbox_costs` (3.9); `what_a_recording_costs`, twice, with the command on `recording.md:78-81`
(section 7). The module's count, for the vehicle and the drivetrain.

**Step 8: the pages** (section 7).

**Step 9: the gates**, each as the builder's rules give its command: the workspace's tests by crate; `cargo fmt
--check`; clippy over all targets with warnings denied; every recorded drive with `--check`; the game's checks
without a screen; the texts' test and the data's provenance test; the docs lint; phase A of the baseline; `track
check --no-git`. No game check runs while a capture runs: a start of the game writes the district's pack again
(`driving-simulator/run.sh:21-23`).

**After every fix a review asks for**, the gates of step 9 run again in full, and so does phase A: a line reference,
a format number, a measurement and a compare taken before the fix say nothing of the tree after it.

## 5. The files

**Created**

- `crates/sim-core/src/drivetrain/mod.rs`, `params.rs`, `tests.rs`, `params_tests.rs`
- `crates/sim-core/src/vehicle/force_tests.rs`
- `crates/sim-core/tests/drivetrain_alone.rs`, `crates/sim-core/tests/drivetrain.rs`
- `crates/sim-core/tests/vehicles/manual.toml`
- `crates/sim-server/tests/drivetrain_drives.rs`
- `data/scenarios/manual-move-off.toml`, `manual-stall.toml`, `manual-gears.toml`, `manual-brake-to-stand.toml`
- `docs/driving-simulator/sim-vehicles/drivetrain.md`, by `track docs new`

**Changed**

| File | What |
|---|---|
| `crates/sim-core/src/vehicle/mod.rs` | the drivetrain in the place of the selector and of the traction; `apply_input` in two parts; `on_the_ground_now`, the sharing and the table's function; `view`, `check`, `new`, `reset`; the test-only hooks; the module's first comment where it becomes untrue (`:1-4`) |
| `crates/sim-core/src/vehicle/params.rs` | the fields' type and the `pub use`; `check_drivetrain`; `engine_at_start` and its refusal; the old table and its check go |
| `crates/sim-core/src/vehicle/params_tests.rs`, `wheel_tests.rs` | the added tests; the four lines |
| `crates/sim-core/src/lib.rs` | `mod drivetrain;`; the re-exports (`DrivetrainView`, `EngineAtStart`, `Gear`, with the vehicle's at `:47-50`); the two damaged states; the restore in a change of contact |
| `crates/sim-core/src/input.rs` | `clutch_fraction` |
| `crates/sim-core/src/snapshot.rs` | 10, and the comment |
| `crates/sim-server/src/scenario.rs` | `engine`, its line in `load`, its tests, the file's first comment |
| the pages of section 7 | |

**Not touched, though near**

- `crates/sim-core/src/controls.rs`: nothing of it follows.
- `crates/sim-core/src/replay.rs`, `crates/sim-server/src/host.rs`, `host_tests.rs`, `tcp.rs` and the tests of
  `crates/sim-server/` that exist: T-2181's and the traffic session's. None needs an edit, since `SimConfig` keeps its
  four fields and `Input` its layout. `tests/recording.rs` is run, not edited.
- `crates/sim-protocol/`, `crates/sim-server/src/convert.rs`, `crates/godot-bridge/`, `game/`, `data/settings/`,
  `data/text/`: no message changes, and no control is declared (section 9).
- `crates/sim-core/tests/input.rs`: its test drives the sedan (`:79-99`), whose scheme reads none of the controls, so
  it passes as it is and says more than before. Its comment's sentence about T-2204 (`:52-56`) is then a little off.
  The file is not on the builder's list: the comment is named to the coordinator, not edited.
- `crates/sim-core/tests/alone/mod.rs`, whose first comment says "the two crates" (`:1-2`): the same.
- `docs/driving-simulator/sim-rules/README.md`, which counts "34 recorded drives, 24 with faults and 10 clean"
  (`:96`): 38 and 14 after the four clean drives. The page is not on the builder's list: the same.
- `project/module-sizes.yaml`: the same (section 7).
- every existing file under `data/`.

## 6. The module boundaries

- **Adds** one module, `sim-core/drivetrain`, below `sim-core/vehicle`, with its direction held by the compiler.
- **Stays inside** `sim-core/vehicle` for the forces at the wheels and for which wheels are on the ground, and inside
  `sim-server`'s scenario for the configuration's word.
- **Moves down**, from the vehicle into the drivetrain: `Selector`, the selector's rules, the traction of
  `automatic_v0` and the `[drivetrain]` table's types. Every path that named them still does, through re-exports.
- **Crosses** nothing else: the protocol, the server's messages, the bridge and the game are as they were.

The handoff's sentence: the change adds the module `sim-core/drivetrain` below `sim-core/vehicle`, moves the selector
and the `[drivetrain]` table's types into it, stays inside the vehicle module and the server's scenario otherwise, and
crosses no other boundary; it was built by Claude Opus 5.5 with Codex gpt-6-astra as reviewer.

## 7. The documentation

Each page is touched with `track docs touch T-2204 tech <page>`, and the docs lint runs after each.

- **New: `docs/driving-simulator/sim-vehicles/drivetrain.md`**, a topic page as `description.md` is
  (`docs/driving-simulator/sim-vehicles/description.md:4`). It holds: the state; the `[drivetrain]` table, key by key,
  with units, limits and refusals; what the limits bound (3.2's second table); a tick of each scheme, with the
  clutch's meeting and the stall's tick; the table of the forces at the wheels and the sharing by this tick's ray;
  the engine at the start; the readings of section 13 as stated limits; the measured cost; the tests. The vehicles
  page is near its size limit, so the detail lives here.
- **`docs/driving-simulator/sim-vehicles/README.md`**, where it becomes untrue, found by text. The page was read
  for this plan on 2026-12-09 and its lines checked again on 2026-12-10:
  - rule 21, that nothing in the simulation reads the controls to come (`:68`), and the two sentences that say the
    same (`:175`, `:205`): a manual gearbox reads the clutch, the lever, gear up and gear down, and the sedan's
    scheme reads none of them;
  - *What exists* (`:99-110`): the car is "three modules"; `vehicle/mod.rs` holds "the drive, the selector" (`:101`);
    "The car has no engine speed and no gears" (`:108-110`);
  - *Drive, brakes and the selector* (around `:137`): the drive and the selector are now the drivetrain's, and "any
    pressure on the brake cuts the drive" is the automatic's alone. Rules 1 to 5 speak of the sedan and stay true
    (`:39-43`);
  - the Boundaries (`:225`): the selector is the drivetrain's, a module below, and "a reset to the start in P" is the
    automatic's;
  - the Known gaps: the first (`:232`), which this closes in the simulation and leaves open in the game, and the last
    (`:242`), whose promise section 9 is about;
  - the line on `tests/input.rs` under *Where* (`:252`); the `code:` list in its header.

  The page's rules under *How it behaves* gain a short group for the drivetrain, marked with this task. The detail
  goes to the new page.
- **`docs/driving-simulator/sim-vehicles/description.md`:** the `[drivetrain]` row (`:45`), "Its drive" (`:74`), the
  configuration's words (`:118-120`, now two: the variant's key and the engine at the start), the list of what is
  refused (`:122-137`), the cost table (`:139-152`), the tests (`:154-161`).
- **`docs/driving-simulator/sim-core/README.md`**, as T-2181 left it: "34 recorded drives" (`:102`), and "19 of the
  34" with the drives written by hand (`:217`), now 38, 19 and 19; "the format version 9" (`:149`); the state's check
  of the car (`:155`), which now names the drivetrain; what a scenario file names (`:207`), with `engine`; and how
  long the recording's bound holds (`:82-83`), if the renewed figures below no longer round to it. T-2181's session
  edits this page too: each sentence is found by its text.
- **`docs/driving-simulator/sim-core/recording.md`** (T-2181's page, new since the brief). The coordinator's note of
  2026-12-09, about 23:05Z, says: "A task corrects the pages its change makes untrue (D-0151): plan that correction,
  with the measurement that renews it."
  - **What becomes untrue.** A key frame is a whole snapshot (`:28-29`), and every snapshot grows by about a dozen
    bytes. So these move, to the byte: the table of bytes a minute and an hour (`:83-86`); a key frame's size
    (`:94-95`); the tick and the minutes at which the bound first forgets, and the bytes then held and filed
    (`:97-101`); and with them "90 minutes … and 4 hours 44 minutes" (`:41-42`), if the renewed minutes no longer
    round to those words. The build the page names (`:73`) is no longer the measured one.
  - **What stays true.** An input's 24, 16 and 26 bytes (`:29-32`, `:36-37`) and the test that holds them, since
    `Input` gains no field (3.8); the bound of 32 MiB and that it is counted in bytes (`:34`, `:42-43`); "key frames
    of 3 to 25 kB" (`:54`), which a dozen bytes do not leave; everything the page says of what the bound does.
  - **The measurement that renews them** is the page's own: the ignored test `what_a_recording_costs`
    (`crates/sim-server/tests/recording.rs:216-243`), with the page's command (`:78-81`), in a release build on a
    quiet machine, twice, as the page did (`:88-92`). The builder replaces every figure that run prints, bytes,
    ticks, minutes and the times of the same runs, with the date, the machine and the build the test prints
    (`recording.rs:224-232`), and says which run the page holds.
  - **The debug paragraph** (`:108-115`) holds times only. The same test without `--release` renews it if it ends
    within the builder's limit for one command; by the page's own figures its four loads alone take about 157 s. If
    it does not end in time, the paragraph keeps its figures and gains its own date and build, 2026-12-09 and the
    build the page names today, so that it no longer reads as measured with the renewed ones.
  - **While T-2181 is in review, its page is another session's.** The builder reads the coordinator's notes. If
    T-2181 is not approved when step 8 comes, the edit of this page is a question to the coordinator first, with the
    measured figures ready; the builder does not edit it on its own word.
- **`docs/driving-simulator/sim-core/messages.md`:** the controls "which nothing reads yet" (`:52`); the state's
  selector (`:62`), which for a manual is its direction. The version stays 11 (`:40`).
- **`docs/driving-simulator/modules.md`:**
  - a hand-written "Contract — sim-core/drivetrain" in the six parts of the two that stand there (`:99-130`): Owns,
    Exposes, Depends on, Must never know, How it is replaced, Enforced by, from 3.1 and the spec's Boundaries note
    (`:811-812`);
  - the three sentences of *The exceptions in force* that become untrue (`:137-144`): `vehicle` is no longer the only
    module with a directory; the order is now held at the drivetrain's boundary too; three contracts are written by
    hand.
  - **Its row.** The brief asks for "its row on the modules page". The page's table holds every file of 750
    production lines or more, and `track build` writes it from `project/module-sizes.yaml`: "change the data, not
    this table" (`modules.md:39-44`). No file of the drivetrain is expected to reach 750, so it gets no row; one that
    does is a size to report. The data file is outside the builder's folders. `vehicle/params.rs`, at 857 lines, is
    over the mark and has no row today (`project/module-sizes.yaml:172-185`, `modules.md:47-57`), as T-2203's builder
    reported in its `last-finish.md`. The builder gives the counted figures in the handoff; the coordinator changes
    the data.
- **`driving-simulator/README.md`:** the sentence that the game has no rev counter "because the simulation does not
  model the engine's speed or gears yet" (`:102-103`) is false in its reason; it is corrected, and nothing else there.
  `driving-simulator/docs/architecture.md:83-84` says the same of "the car", an automatic, and stays true. The
  comment at `game/instruments.gd:5-6` says it too; it is a game script, outside this lane, and is named to the
  coordinator (section 14).

## 8. The baseline gate

As T-2203 did it (`project/reviews/T-2203/plan-4.md:819-880`; its result, `project/work/T-2203.md:569`). The tools are
`project/reviews/T-2151/baseline/baseline.py` and `added-T-2202/added.py`, with their READMEs. The brief: "Before the
first edit the builder captures every recorded drive as the tree stands. After the last edit the same compare must
hold."

**One tool of the builder's own** in its scratch directory, run with `python3 -B`, writing only there, with T-2203's
commands: `manifest` (the hashes of every file under `crates`, `data`, `Cargo.toml` and `Cargo.lock`, the figure of
`baseline/README.md:14-18`), `exe` (the hash of `target/debug/sim-headless` and its build id), `pack` (the hash of
`local/worlds/district.network`), `drives <before> <after>` (each drive's ticks, path hash, fault count and fault
hash by `baseline.py`'s own `read`, and the first tick where two outputs part), `lines`, `size`.

**One bracket, the same in both phases:** `manifest`; the build and the pack as `baseline/README.md:23-24` give them;
`pack`; `exe`; `baseline.py capture` into a folder of the scratch directory; `exe` and `pack` again, the same;
`manifest` again, the same. A difference means the bracket is taken again; after three tries the tree is too busy,
and the builder stops with a report.

**Phase B, right before the first edit.** The bracket. Then `added.py compare` on the capture, kept whole. Against
the tables of 2026-12-06, T-2203 found seven lines that differ, "all T-2183's and T-2229's" (`project/work/T-2203.md:569`).
Each line of the builder's output is explained by name from the records of approved work; a line that nothing
explains stops the builder before the first edit. These lines say how the tree stood, not what this change did.
Until the first edit outside test code, a change by another task to a file of the manifest means the bracket is
taken again.

**Phase A, after the last edit, and again after every review fix.** The bracket; the pack's fingerprint as in phase
B; `added.py compare`; `drives before after`; the two manifests compared line by line.

**The bar, with no exception:**

- each of the 34 drives of phase B has, in phase A, the same ticks, path hash, fault count and fault hash, and no
  other printed line differs but the last, whose state hash moves with the build;
- `added.py compare` gives phase B's lines and four more, the new drives, each "in neither table (a new drive)";
- every file that differs between the manifests is on section 5's lists, or the handoff names it and whose it is.

No drive is recorded again or edited to make the compare pass. A drive's own `--check` is never offered as evidence
for it: it compares the kinds of the faults and whether the drive finished, not the path
(`crates/sim-server/src/bin/sim-headless.rs:87-103`). If a drive of the 34 differs and only this change's files
moved, the cause is in this change: it is found and fixed, and phase A is taken again. If another task's file moved
in between, the compare no longer isolates this change: the builder writes its question and stops.

## 9. What a player sees, and the keys

**A player sees nothing new.** The picker lists the files of `data/vehicles/`, which holds the sedan alone, and the
sedan drives as before. No screen, key, setting or text changes, and no picture is owed. The handoff's first part
says so; its third part lists what follows.

**What still has no screen, no key or no setting:**

| What | State | Who brings it |
|---|---|---|
| the engine off at the start | a scenario's key only; the game's modes do not say it | T-2205 (spec `:704-705`) |
| the ignition and the starter | not read | T-2205 |
| the rev counter, the gear, the lamps | the view holds the engine's speed and the gear; nothing is sent | T-2206 |
| a vehicle with a manual gearbox to pick | none in `data/vehicles/` | T-2210 |
| the clutch, the lever, gear up and gear down | **nobody**, see below | |

**A note to the coordinator: no criterion gives the player the clutch and the gears, and one page promises them from
this task. It is a gap in the design.**

The brief asks "which criterion gives the player the clutch and the gear lever in the game", and adds: "If no
criterion does, say so in the plan as a note to the coordinator. It is then a gap in the design, and nothing is added
quietly." From the reads:

- **The spec names none.**
  - It leaves the bindings to "the game's, T-2149 and T-2150" (`:359-360`). Both are done, and neither binds a
    clutch or a gear (`track show`, this session).
  - This criterion has no evidence in the game (`:693-703`).
  - T-2205's "keys bound and shown in the game's help" (`:705-706`) stand in a criterion about the ignition and the
    starter.
  - T-2206 asks for "the game's check without a screen for each scheme" (`:710`), which cannot drive a manual
    without them.
- **The game declares none.** T-2231's list of controls now exists. Its group `gears` holds `selector_up` and
  `selector_down` and no other row (`data/settings/controls.csv:35-36`); no row is a clutch, a lever, a gear up or
  down, an ignition or a starter (a search of the file, this session). The only clutch under `game/` is a probe row
  that a check adds to a copy of the list, to show that a new control is one row and its text
  (`game/tests/controls.gd:1621-1634`). The instrument cluster's first comment mentions gears only to say that there
  is no rev counter (`game/instruments.gd:5-6`). The bridge's `send_input` carries no clutch and no lever
  (`godot-bridge/src/lib.rs:128`), though its `press` already takes `gear_up` and `gear_down` by name (`:152-154`).
- **Two texts expect them from the task that reads them, which is this one.**
  - The vehicles page's last known gap: "Each gets its key with the task that reads it"
    (`docs/driving-simulator/sim-vehicles/README.md:242`).
  - T-2231: "The vehicles' work gives the game many new controls (a clutch, a gear lever, …)"; its page has a group
    "gears and engine"; an analog control takes an axis, "the clutch once the task that reads it has landed"
    (`project/tasks/T-2231.md:59`, `:62`, `:64`).
- **This plan does not follow that sentence, for three reasons.**
  - The brief keeps out of this lane "the game's scripts, menu, settings and texts apart from what the criterion
    itself needs", and the bridge is not on its list. A key for the clutch needs both: a row in the list "and the
    code that reads its action" (`controls.csv:22-23`), and a clutch in the bridge's input. A key or a trigger must
    also move the clutch "at the game's rate" (spec `:365`).
  - A player has nothing to work with them. The picker holds the sedan alone until T-2210, and the sedan's scheme
    reads none of them. A declared action with nothing behind it is a row on the controls page that does nothing.
  - The criterion is at the upper end of its size without them.

**Recommended:** a task of its own under the vehicles' work, after T-2231 and before T-2206, whose check needs the
keys; or the same words added to T-2205's criterion. It is the owner's or the coordinator's to choose. **T-2204 adds
nothing to the game** and declares no action.

**What the builder writes on the page meanwhile.** The gap at `:242` must be true after this change. If the
coordinator's notes name the task that brings the keys, the gap names it. If they do not, the builder asks before it
writes that line. It never names a task of its own choosing, and it does not leave the sentence as it stands.

## 10. What the neighbours meet

- **T-2231:** no code file in common, and three pages: `sim-vehicles/README.md`, `modules.md` and `system-model.md`.
  The brief: "Your build starts after its approval." The builder finds its sentences by text. This plan changes
  nothing on `system-model.md`, and nothing in `data/settings/` or `data/text/`.
- **T-2181** (the recording's bound; in review on 2026-12-09): none of its code files is edited. A snapshot grows by
  the drivetrain's state, the table's three empty places and the engine's word, so every key frame does, and a
  manual's by its tables too. Its page's figures and two sentences of `sim-core/README.md` are renewed by its own
  measurement (section 7). Both tasks edit `sim-core/README.md`.
- **The traffic session:** none of its files is edited. Two of its test files are used as they are (3.1).
- **T-2242** (a wheel on a kerb): `Vehicle::update` and its ray filter are not touched. It will meet **a second
  statement of the wheel's ray**: `on_the_ground_now` in `vehicle/mod.rs`, which casts the library's own ray with
  `update`'s filter, for the driven wheels of a vehicle with an engine, before the forces are set (3.5). Whatever
  changes how a wheel finds the ground, another filter, more rays or a shape, must change that function with it.
  The test of step 3 compares its answer with the library's flag of the same tick and fails when the two part.
- **T-2247** (a restored wheel's roll and spring length): `Vehicle::check` gains one line here, the drivetrain's
  check, beside where its checks will go.
- **T-2205:** finds the ignition and the engine in the state, `EngineAtStart` with `off` working end to end, and the
  place for the starter (the engine's state has two values today; "turning on the starter" is its third).
- **T-2206:** finds `VehicleView.drivetrain`, and the interim word in `VehicleView.selector` to replace.
- **T-2207, T-2208:** a scheme is a value of `Scheme`, a state of `GearboxState` and a branch of `step`; the clutch's
  tick of 3.4 is theirs to use.
- **T-2210:** the file's form and limits of 3.2; the list's power for a manual (3.2); that an exercise whose goal is
  parking cannot be ended by a manual, which has no P (section 12).

## 11. What the builder reads again before the first edit

By their text; a line number here only says where it was on 2026-12-10.

1. `track context T-2204`, and the spec's *What the physics library does*, *Forces at the wheels*, *The drivetrain*,
   the criterion, the Performance, Authorization and Boundaries notes.
2. `vehicle/mod.rs`: the struct `Vehicle`; `new`, `reset`, `check`, `view`; all of `apply_input`, from "Turns the
   driver's input into wheel forces" to the end of the wheel loop, and that it still takes `physics: &PhysicsWorld`.
   That `update` still builds its pipeline with `QueryFilter::new().exclude_rigid_body(self.chassis)` and calls
   `self.controller.update_vehicle(DT, queries)`. Whether `check` has gained a wheel's roll and spring length
   (T-2247), and whether anything now changes how a wheel finds the ground (T-2242).
3. `vehicle/params.rs`: `VehicleParams` and the comment on `chosen_variant`; its refusal in `from_toml`; `Scheme`,
   `struct Drivetrain` and `impl Drivetrain`; `check_variants`, `check_unit`, `check_axles`; `MAX_AXLES`; the helpers
   from `positive` to `refuse`.
4. `vehicle/wheel_tests.rs`: `mod before` and its `forces`; the four lines with `car.selector`; that no test presses
   the accelerator with the handbrake on a driven axle.
5. `lib.rs`: `SimConfig`'s fields; the order of `step`, and that nothing touches the physics between `apply_input`
   and `vehicle.update`; `State::check`; `let cases: [Damage; …]`.
6. The four formats' numbers: `const FORMAT_VERSION` in `snapshot.rs`, in `replay.rs` and in
   `crates/sim-server/src/checkpoint.rs`; `PROTOCOL_VERSION` in `crates/sim-protocol/src/codec.rs`.
7. `input.rs`: `Input`, `Lever`, `GEAR_UP`, `GEAR_DOWN`, `throttle_fraction`; that its tests still call `postcard`.
8. `crates/sim-server/src/scenario.rs`: `Scenario`, `Entry`, `load`, `inputs`.
9. `tests/alone/mod.rs`, `tests/traffic_data_alone.rs`, `tests/traffic_map_alone.rs`, `tests/traffic_modules.rs`: the
   form to follow.
10. Rapier, as pinned: "if wheel.engine_force != 0.0" with its two branches; `update_wheel_transforms_ws` and
    `ray_cast`, term for term, for the ray of 3.5; where `update_vehicle` casts the rays; that `RayCastInfo`'s
    `is_in_contact` is public. Rapier's queries: `as_query_pipeline` and `cast_ray_and_get_normal`.
11. The readers of the table outside the lane: `rg "drivetrain\." driving-simulator/crates` and `rg "SimConfig \{"`.
12. `data/scenarios/`: the number of `.toml` files directly in it, 34 today; `free-speeding.toml` for the looks;
    `data/exercises/free.toml`; the `[observation]` table and the two tolerances of
    `data/rules/presets/default.toml`; `data/vehicles/sedan.toml`, whose numbers the test vehicle copies.
13. T-2181's delivery: `recording.md` whole; `what_a_recording_costs` and what it prints; `RECORDING_BYTES`;
    `Replay::held_bytes`; the server's tests that drive a replay and a take-over (`tests/scenarios.rs`,
    `tests/replay.rs`), for the form of step 6; whether T-2181 is approved.
14. The pages of section 7, each sentence by its words, after T-2231's and T-2181's edits; and
    `data/settings/controls.csv`, for section 9.
15. T-2203's notes for the tasks after it, in its `last-finish.md` (the brief says where), under "For later tasks".

## 12. What is left out, and why

- **Starting with a key** (the ignition's press, the starter, the three locks, the wait lamp, the lamps, `off` in the
  game's modes): T-2205. Until then a drive that starts `off` cannot be started, and a stalled engine runs again only
  after a reset.
- **What the game is sent** (the drivetrain in the state message, the scheme and the gears in the welcome), **the
  instruments**, and **the new events** (a gear taken or refused, the engine started or stalled): later criteria, with
  the protocol's change. Which criterion brings the events is not said in so many words: named to the coordinator.
- **The other schemes** (sequential, automated: T-2207; range and splitter: T-2208); the keys they add to the table.
- **The four vehicles** (T-2210), and with them: the list's power for a vehicle with an engine; a manual in the
  picker. A vehicle with a manual gearbox enters `data/vehicles/` only when its keys, its list power, its instruments
  and the end of a parking exercise each have a task (section 14).
- **Ending a parking exercise with a manual.** The goal reads the selector's P (`judge.rs:652`), which a manual never
  shows. The design does not say what ends it for a manual. Not built, not decided: named to the coordinator, for the
  rules by class (T-2214, named at `docs/driving-simulator/sim-vehicles/README.md:234`) or T-2210.
- **A check of an engine tuned badly**, and **damage from over-revving** (3.2, 3.3).
- **A largest value for the brakes' forces and the body's mass** (3.5): today's exposure, named.
- **Slopes.** The table's stated limits on a slope (spec `:291-301`) stay worked out, not measured: no world has one.
- **The engine's inertia in the vehicle's mass, wheelspin:** the spec's own simplifications (`:220`, `:330-331`).
- **Skipping the ray while there is no force to share:** a saving to take if the measured cost asks for it.
- **A key, a screen or a setting in the game** (section 9).

## 13. What the builder does not decide by itself

Each of these is a question (the builder's rules say how to ask), not a choice made in passing.

1. **The readings this plan makes where the design is silent.** They become behaviour and the page's stated limits:

   | Reading | Where | The other way |
   |---|---|---|
   | gear up and down walk R, N, 1 … n, so a keyboard reaches reverse (spec `:367`, `:374`) | 3.4, 1 | reverse above the top gear |
   | a slot left is neutral at once, until the slot asked for may be taken | 3.4, 2 | the old gear stays until the new one is taken |
   | a lever's slot the gearbox lacks asks for neutral | 3.4, 1 | it is ignored |
   | a stopped engine's holding torque is its table's at speed 0 | 3.4, 4 | at the speed the wheels would turn it |
   | whether the clutch held is one flag of the state; a tick that begins slipping is split in time at the meeting | 3.3, 3.4 | no flag, and the engine's inertia taken off the wheels while held |
   | a tick's force is the mean of the torque passed in it, a drive when the mean goes to the wheels | 3.4, 5 | the force of the tick's larger part |
   | the tick of a stall gives the force it had worked out | 3.4, 6 | the stopped engine's holding force at once |
   | the engine's speed has a ceiling of 100,000 rpm, and the file's values the limits of 3.2 | 3.2, 3.3 | no limit, and numbers that may pass the largest |
   | "on the ground this tick" is the library's own ray, cast by the vehicle before the forces | 3.5 | the last tick's flag, with an amendment of the spec |
   | a manual's selector word is its direction | 3.7 | always N |

2. **Where the table's types live** (3.1) and **where the engine's word lives** (3.6), both accepted in round 1. The
   types in `vehicle/params.rs`, or the word in `SimConfig`, would be a new plan: the second needs one line in
   fifteen places outside this lane.
3. **The file's keys, their names and their limits** (3.2), and the scenario's key `engine` (3.6): they become the
   form of T-2210's files and of every later recorded drive.
4. **Any new event, any change under `crates/sim-protocol/`, in `convert.rs`, the bridge or the game.**
5. **Any edit of a file that section 5 lists as not touched**, a comment included; any file of the traffic session or
   of T-2181's code; `recording.md` while T-2181 is in review; `project/module-sizes.yaml`.
6. **Any existing recorded drive:** never edited, never recorded again. A sedan's drive that differs stops the work.
7. **The test vehicle's place:** never `data/vehicles/`.
8. **The scope:** nothing of section 12 is built because it turned out to be near. A size beyond m stops the work.
9. **A new dependency, pin or tool:** never.
10. **An edit of `Vehicle::update`**, or of today's expressions for the sedan's two rows, their operands or their
    order.

## 14. For the coordinator, in one place

The planner writes no registry line and gives no task an owner. Each item below needs one before the handoff: the
builder reads the coordinator's notes for it, asks for each that has none, and lists every item in the handoff's
third part with the owner it was given, or with the words "no owner named".

| # | What | Proposed owner | What the builder does meanwhile |
|---|---|---|---|
| 1 | **A gap in the design, and a promise on a page:** no criterion gives the player the clutch, the lever and the gears in the game, while the vehicles page says each control gets its key "with the task that reads it" (section 9) | a task of its own after T-2231 and before T-2206, or the words added to T-2205 | needs that task's name for the page's gap line, and asks before writing it |
| 2 | Which criterion sends the events of a gear and of a stall (section 12) | T-2206, with the protocol's change | sends none |
| 3 | A parking exercise cannot be ended by a manual (section 12) | T-2214 or T-2210 | names it on the page as a limit |
| 4 | The vehicle list's power is 0 for a vehicle with an engine (3.2) | T-2210 | names it |
| 5 | `project/module-sizes.yaml` has no row for `vehicle/params.rs` at 857 lines, and gets the drivetrain's only if a file of it reaches 750 (section 7) | the coordinator | gives the counted figures |
| 6 | Four texts in files not on the builder's list become a little off: the comment in `crates/sim-core/tests/input.rs` (what T-2204 "removes"), the comment in `crates/sim-core/tests/alone/mod.rs` ("the two crates"), the count of recorded drives on `docs/driving-simulator/sim-rules/README.md`, and the comment in `game/instruments.gd` on why there is no rev counter | one word from the coordinator lets the builder correct the first three; the fourth is the game's | leaves them and names them |
| 7 | The brakes' forces and the body's mass have no largest value, so a file can give a wheel an infinite brake, today and after this change; it stops the wheel and fails no restore (3.5) | whoever next changes the description's limits; nothing is owed now | adds no limit, and tests that no undefined number comes of it |
| 8 | `recording.md` is T-2181's page, in review; this change makes its measured figures untrue (section 7) | the coordinator says when the builder may edit it | measures, and asks if T-2181 is still open |
| 9 | T-2242 will meet a second statement of the wheel's ray (section 10) | T-2242's brief | writes the test that holds the two equal |
| 10 | A vehicle with a manual gearbox stays out of `data/vehicles/` until items 1, 3 and 4 and the instruments (T-2206) have their tasks | T-2210's brief | keeps the test vehicle in the test folder |
| 11 | One change of behaviour outside the manual: an `automatic_v0` vehicle with the handbrake on a driven axle now nets its drive against it, by the table (3.5). The sedan is not one; the three-axle test vehicle is | nobody: the spec's rule, now with a test | states it in the handoff |
| 12 | The readings of section 13 add to the spec's words: its list of the drivetrain's state names no flag for a held clutch, and its Authorization note names limits without their values | the coordinator, if the spec is to gain the lines: the builder cannot edit the registry | states each on the drivetrain's page as a rule or a stated limit |

**Five points the reviewer is asked to rule on in this round:** the flag `held` as state the spec's list does not
name (3.3); the mean of the torque passed as what decides a tick's force (3.4); the stall's tick (3.4); the limits'
values and the ceiling (3.2, 3.3); the vehicle's own cast of the library's ray (3.5).

## 15. Changes since round 1

The reviewer's answer is `project/reviews/T-2204/plan-1.answer.json`. Each of its points was read again against the
repository before this plan was written.

**The three disagreements: all three hold, and all three are adopted.**

1. **Numerical safety (3.2, 3.3).** The reviewer is right: plan 1 asked only that the inertia be positive, so
   `inertia_kgm2 = 1e-40` passed and `T / J` was infinite. The restore asks only that the body's velocity be finite
   (`crates/sim-core/src/vehicle/mod.rs:147-154`), and a wheel's radius has no smallest value
   (`crates/sim-core/src/vehicle/params.rs:716-743`), so `v / r × i` could pass the largest number too. New: a limit
   for every value of the table and for the driven wheels' radius, each a refusal by key and value; a ceiling on the
   engine's speed, kept by the tick and checked on restore, which turns plan 1's reading "no upper limit" around;
   the gearbox's side kept within the ceiling; the bite's and the table's divisions written so that they happen only
   where the quotient lies between 0 and 1; a table of what each step can reach; tests of the limits' corners with a
   restore after every tick (steps 2 and 5). The limits hold for a restored description because the restore runs the
   description's check again (`crates/sim-core/src/lib.rs:147-148`).
2. **The clutch's meeting (3.4).** The reviewer is right, and its numbers are worked through in 3.4: plan 1's branch
   ran a whole tick past the meeting and gave a drive for a tick in which the torque went to the engine. New: a tick
   that begins slipping is split at the meeting, the first share slipping and the rest holding or slipping on by the
   torque's sign; the force is the mean of the torque passed; the engine's speed and that mean satisfy one equation,
   which a test holds. **One thing more than the reviewer asked:** a flag in the state for a held clutch (3.3). The
   spec sets a held engine's speed from the body and passes the engine's torque
   (`project/specs/SPEC-sim-vehicles.md:323-325`) and keeps the engine's inertia out of the vehicle's mass
   (`:330-331`); a tick split in time with no flag would take that inertia off the wheels in every held tick. The
   flag is put to the reviewer (section 14).
3. **"On the ground this tick" (3.5).** The reviewer is right that plan 1 put last tick's flag in the place of the
   spec's words (`project/specs/SPEC-sim-vehicles.md:237`). Read again: the library casts its rays inside
   `update_vehicle` and offers no call that casts alone, but the ray's four terms are public and a shared-reference
   pipeline over the same tree exists (section 2). So the vehicle casts the library's own ray before it shares the
   forces, and no amendment of the spec is needed. `Vehicle::update` stays untouched, as the brief asks ("Keep the
   wheel's contact where it is"); what T-2242 meets is in section 10.

**The seven missing points.**

- 1, tests of accepted combinations with a restore: step 2 ("every accepted table keeps the numbers finite") and
  step 5 ("every state it reaches restores").
- 2, seeded tests of the meeting with an independent calculation: step 2, by hand (eleven cases with their numbers)
  and by seed (ten thousand cases against a reference in sub-steps).
- 3, contact changes with the physics, the first update, a reset and a snapshot: step 3.
- 4, the held engine's assertions: steps 5 and 6 now compare with the speed entering the tick, which is the view
  before (`crates/sim-core/src/vehicle/mod.rs:245`, `:396`), and only at ticks the view says were held; moving off
  must first slip.
- 5, the stall's tick: specified in 3.4, 6, and tested in step 2, for a slipping and for a held engine.
- 6, the changed `automatic_v0` case and a manual through a replay and a take-over: steps 3 and 6.
- 7, owners for the follow-ups. **Adopted as far as a planner can.** The planner "writes no registry line" and gives
  no task an owner, so section 14 lists every follow-up with a proposed owner and makes an owner for each a thing
  the builder reads or asks for before the handoff. On the reviewer's note that the brief cannot be checked from the
  repository: the brief is a scratch file, so each of its sentences that decides something is now quoted in the plan
  (3.1, 3.7, step 6, and sections 7 to 10).

**The four risks.** 1: the gates and phase A run again after every review fix (step 9, section 8). 2: the text test
of 3.1 now also holds the words for a clock, a source of chance, and code a build could leave out, reads the code
without its comments so that a comment may use any word, and names what only a reading can check. 3: section 12 and item 10 of section 14 say what must have a task before a manual enters
the picker. 4: 3.4 and 3.5 say that the sedan's expressions keep their operands and order, and section 13 makes any
change to them a question.

**One point not adopted in full, and why.** The reviewer asks that "wheel forces" be finite "for every accepted
parameter combination". The engine force at a wheel is (3.5), and so is every number the drivetrain works out. The
brake at a wheel is finite whenever today's sum of the service brake, rolling resistance and the lock is, and no
further: `brakes.max_force_n`, `handbrake_force_n` and the body's mass have no largest value today
(`crates/sim-core/src/vehicle/params.rs:401-403`), and their sum can pass the largest number
(`crates/sim-core/src/vehicle/mod.rs:295-310`, `:332`, `:339`). Read again, it does none of the harm of the
reviewer's case. The library uses a wheel's brake only as a limit (Rapier `:618-633`, `:771-772`). The car's check
on restore reads no wheel's brake (`crates/sim-core/src/vehicle/mod.rs:139-206`). The table's rows turn an infinite
brake into an infinite brake, never into an undefined number (a test of step 3), and the two rows the sedan reaches
stay today's expressions, as the criterion asks (`project/specs/SPEC-sim-vehicles.md:273-278`, `:701`). A largest
value for those keys would be a change to the description T-2203 delivered, which this criterion does not ask for.
So it is named (item 7 of section 14) and not built here.

**One claim the reviewer marked false, corrected.** "No game script names a clutch, a gear or a lever" was too wide.
Read again: the instrument cluster's comment mentions gears (`driving-simulator/game/instruments.gd:5-6`), a check
of the controls page adds a probe clutch to a copy of the list
(`driving-simulator/game/tests/controls.gd:1621-1634`), and T-2231's list now exists with a group `gears` that holds
the selector's two rows only (`driving-simulator/data/settings/controls.csv:35-36`). Section 9 now says exactly
that: nothing declares or reads a clutch, a lever or a change of gear.

**What changed for other reasons.**

- **T-2181 landed** (the coordinator's note of 2026-12-09, about 23:05Z). `SimConfig` is now written in full in
  seventeen places, fifteen outside the lane (`crates/sim-server/src/host_tests.rs:33` is new). The replay's version
  is at `crates/sim-core/src/replay.rs:32`. `Input` gains no field, so the page's 24, 16 and 26 bytes and the test in
  `crates/sim-server/src/tcp.rs:134-167` stay true (3.8). A key frame is a whole snapshot, so
  `docs/driving-simulator/sim-core/recording.md` and two lines of `sim-core/README.md` are renewed by the page's own
  measurement (section 7, step 7), with a question first while T-2181 is in review.
- **T-2231's list exists**, so section 9 reads it and no longer says that it does not.
- **`manual-stall`'s bound** is a metre, where plan 1 had 0.3 m: the tick of a stall still drives (3.4), so the car
  lurches before the stopped engine holds it. The figure is the test's own, not the criterion's.
- **Line references** in files that moved are given as read on 2026-12-10: `sim-core/README.md`, `replay.rs`,
  `tcp.rs`, `wheel_tests.rs`, `scenario.rs`, `snapshot.rs`.
- **The size's estimate** rose from about 550 to about 600 production lines for the new module, and the vehicle
  module's from about 1,342 to about 1,390 (section 0, 3.1).
- **The build id** is quoted nowhere as a fixed value: it moves with every byte under sim-core's `src/`
  (`driving-simulator/crates/sim-core/build.rs:37-66`).
