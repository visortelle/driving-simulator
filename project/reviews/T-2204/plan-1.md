# T-2204, plan 1: the drivetrain is state, with a manual gearbox

Planner: Claude Fable 5.2 (max), 2026-12-09. Builder: Claude Opus 5.5. Reviewer of this plan: Codex gpt-6-astra.

**Paths.** Everything is relative to the repository's root. A path that starts with `crates/`, `data/` or `game/` is
under `driving-simulator/`. "The spec" is `project/specs/SPEC-sim-vehicles.md`. "Rapier" is the pinned
`rapier3d-0.36.1/src/control/ray_cast_vehicle_controller.rs` in the cargo registry.

**Facts.** Each fact is followed by the file and line it was read at in this session (2026-12-09). Other work moves
these files, so the builder finds each again by its text before the first edit (section 11). Between two reads of
this session, `crates/sim-core/src/replay.rs`, `crates/sim-server/src/tcp.rs` and
`docs/driving-simulator/sim-core/README.md` changed, and `crates/sim-server/tests/recording.rs` appeared. A scratch
file is named by its file name only.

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
- Size: **m**, at its upper end. One new module of about 550 production lines, about 150 changed lines in the vehicle
  module, one scenario key, four recorded drives, one new page. If the build finds it l, the builder stops, as its
  rules say.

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
| The sedan's two rows give today's values to the bit | the existing `the_sedans_numbers_are_those_of_before_to_the_bit` (`vehicle/wheel_tests.rs:194-370`), whose `mod before` stays byte for byte |
| The engine's arithmetic: 10 N·m on 1 kg·m² gives 1/6 rad/s in a tick; 10 m/s, 0.5 m, ratio 10 gives 200 rad/s | `crates/sim-core/src/drivetrain/tests.rs` (new), on two pure functions |
| The baseline compare | section 8 |

## 2. What is true today (the facts the design stands on)

**The tick's order.** `Sim::step`: a reset, `controls.apply`, `vehicle.apply_input(&input, &config.vehicle, physics,
events)`, `controls.self_cancel`, `vehicle.update`, the traffic, `physics.step()`, then the view and the fault engine
(`crates/sim-core/src/lib.rs:361-441`).

**`apply_input` today** (`vehicle/mod.rs:238-342`):

- the forward speed, read before the wheels act (`:245`);
- the selector's presses with their two events (`:250-272`); the limits are `STOPPED_SPEED` 0.3 m/s and
  `PEDAL_PRESSED` 0.1 (`:28-31`);
- the direction from the selector, then the traction: `direction.abs() * throttle * max_force_n.min(max_power_kw *
  1000.0 / speed_along.max(1.0))`, set to `0.0` with any brake or past the reverse limit (`:276-292`);
- the service brake, the handbrake's share, rolling resistance, the park lock (`:294-310`); the steering (`:314-319`);
- the wheel loop: `engine_force = direction * traction / driven_count` on a driven axle, else `0.0`; `brake =
  (axle_brake + rolling + lock) * DT` (`:321-341`).

**The library.** A wheel on the ground with `engine_force != 0.0` gets `engine_force * dt`, and its brake is not
read; otherwise its `brake` is the largest impulse that may stop it (Rapier `:613-634`). The rays are cast inside
`update_vehicle` (Rapier `:429-431`), which the car calls after the forces are set (`vehicle/mod.rs:352`,
`lib.rs:369-371`). A wheel's `raycast_info` holds `is_in_contact`, is serialised with the wheel, and starts `false`
(Rapier `:111-115`, `:181`, `:236-248`).

**The sedan to the bit.** `the_sedans_numbers_are_those_of_before_to_the_bit` compares the bits of each wheel's engine
force and brake with a copy of the old expressions, in twelve situations (`wheel_tests.rs:255-369`). One of them,
"R past its limit" (`:303-308`), has no drive in R: its engine force is `-1.0 * 0.0 / 2.0`, a negative zero. So the
last row of the table must hand the wheel the drive's own zero, sign included. The test steps no physics: it sets the
selector through the private field (`:347`) and calls `apply_input` alone (`:23-25`, `:349-351`).

**The file.** `VehicleParams` refuses unknown keys and holds `drivetrain: Drivetrain` (`params.rs:19-30`). The table is
`scheme` and three numbers (`:198-205`), checked by `positive("drivetrain.", …)` (`:653-664`). A variant brings whole
`steering` and `drivetrain` tables (`:268-276`), checked with the prefix `variant {key}: ` (`:356-360`). A refusal reads
`{entry}{name} must {rule}, found {value}` (`:847-857`); the helpers are private to that file (`:817-857`).

**A word the configuration gives, not the file.** `chosen_variant` is a field of `VehicleParams` with the comment "The
configuration chooses it; a file never gives it" (`params.rs:41-44`). `from_toml` refuses a file that gives it:
"chosen_variant is the configuration's to give, not the file's" (`:285-289`).

**Readers of the table's numbers outside the vehicle module.** Three, all of `max_power_kw` as a plain number:
`crates/godot-bridge/src/lib.rs:941` (the vehicle list's power), `crates/sim-server/tests/axles.rs:111` and
`crates/sim-server/tests/replay.rs:298` (both assign it). No file constructs the table by a literal: the type's name
appears only in `params.rs` (`:30`, `:200`, `:275`, `:653`) and `Scheme::` once in `params_tests.rs:153`.

**`SimConfig`** has four fields (`lib.rs:71-79`) and is written with all four in sixteen places (`rg "SimConfig \{$"
driving-simulator/crates`, each read with the lines after it). Two are in files the brief gives this lane:
`crates/sim-core/src/lib.rs:605` and `crates/sim-server/src/scenario.rs:158`. Fourteen are not:

- `crates/sim-core/src/replay.rs:446` and the server's tests `tests/replay.rs:14`, `recording.rs:35`, `server.rs:18`,
  `thread_loop.rs:14`, `timeline.rs:32` and `axles.rs:17`, where the brief places T-2181's session;
- `tests/traffic_choice.rs:127` and `traffic_messages.rs:53`, the traffic session's;
- the two recording examples (`examples/record_district.rs:883`, `record_slalom.rs:85`), the bridge
  (`crates/godot-bridge/src/lib.rs:1165`), `crates/sim-server/src/tcp.rs:169`, and the core's shared test helper
  (`crates/sim-core/tests/common/mod.rs:61`).

**The input.** `clutch: u16`, `lever: Lever` (`crates/sim-core/src/input.rs:19`, `:30`); `Lever` is none, neutral,
slots 1 to 8, reverse (`:76-99`); `GEAR_UP`, `GEAR_DOWN` (`:122-123`). There is `throttle_fraction` and
`brake_fraction` (`:187-193`) and no `clutch_fraction`. The file's own tests call `postcard` (`:325`).

**A scenario.** `Scenario` refuses unknown keys (`crates/sim-server/src/scenario.rs:21-46`). `load` reads the vehicle
relative to the scenario's folder and builds the `SimConfig` (`:127-134`, `:158-163`). An entry is the whole held input
from its tick to the next entry; a control it leaves out is at rest (`:168-202`).

**The fault engine and a manual's drives.** Moving off and reversing are judged from the body's speed, not from the
selector (`crates/sim-core/src/judge.rs:412-457`, `:419`). A movement counts once the car is 0.3 m from where it
stood, and its looks must lie within 3 s before it began (`data/rules/presets/default.toml:24`, `:27`, `:37-39`).
The `free` exercise has a limit of 50 km/h and no finish (`data/exercises/free.toml:11-13`). The selector is read in
one place: a parking goal is judged only once the car has moved and its selector is in P (`judge.rs:650-654`).

**The formats, checked in the code.** Snapshot 9 (`crates/sim-core/src/snapshot.rs:18`), protocol 11
(`crates/sim-protocol/src/codec.rs:17`), replay 6 (`crates/sim-core/src/replay.rs:30`), checkpoint 3
(`crates/sim-server/src/checkpoint.rs:14`). A snapshot of another format is refused before its build is read
(`snapshot.rs:104-110`), then one of another build (`:111-117`). A checkpoint holds a snapshot's bytes, an `Input` and
the host's schedule (`checkpoint.rs:16-25`); a replay holds key frames, which are snapshots, and inputs
(`replay.rs:32-48`). `replay.rs` moved while this plan was written: its version stood at `:19-23` at the first read.

**The module's size, counted now.** With the repository's counter (`tools/module-graph.py`, its
`count(code_only(src))`, loaded by path with `python3 -B`): `vehicle/mod.rs` 485 production lines and 91 of tests,
`vehicle/params.rs` 857 and 0. The vehicle module is **1,342** production lines, against a guide of 1,500 and a
trigger of 2,500 (`docs/driving-simulator/modules.md:28-30`).

## 3. The design

### 3.1 The module, and which way it depends

**New: `crates/sim-core/src/drivetrain/`**, a directory, as the spec's Boundaries note names it (`:799-802`).

| File | Holds |
|---|---|
| `mod.rs` | the state `Drivetrain`; `Selector` (moved from `vehicle/mod.rs:37-45`); `Gear`; the tick (`step`); `Push`, what a tick gives the vehicle; the view; the check of a restored state |
| `params.rs` | the `[drivetrain]` table of a vehicle's file: `Scheme`, `DrivetrainParams`, its tables `Engine`, `Clutch`, `Gearbox`, their checks, the table lookup; `EngineAtStart` |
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
  drivetrain's two test files are on its list of files, and they read no file by `include_str!`. It hides `district_gen`, `libm`, `rapier3d`, `road_network` and `sim_core` with `extern crate
  self as` lines and `alone::hidden!`. It keeps `postcard`, `serde` and `toml`: `input.rs`'s own tests need `postcard`
  (`input.rs:325`). It restates `DT` as `traffic_map_alone.rs:28` does, and brings `Input`, `Lever` and `Presses` to
  its root with a `use`. Its two tests are `alone::read_exactly` with its own list of files and
  `alone::kept_or_hidden` (`tests/alone/mod.rs:29-46`, `:60-95`). A third test in the same file reads the
  drivetrain's files and `input.rs` as text and fails on the word `extern`, as `tests/traffic_modules.rs:13-27` does
  for the traffic, and on a name of a function a platform may round its own way (`sin`, `cos`, `tan`, `asin`, `acos`,
  `atan`, `atan2`, `powf`, `powi`, `exp`, `ln`).
  `tests/alone/mod.rs` and `tests/traffic_modules.rs` are the traffic session's: used as they are, never edited.

**Where the table's types live: a point for the reviewer.** The brief says the file's new parts are "first added to
`vehicle/params.rs`", and the spec's Boundaries note gives the description to `vehicle/params`. This plan puts the
types of the `[drivetrain]` table and their checks in `drivetrain/params.rs`, one module down, and keeps in
`vehicle/params.rs` what makes them part of the file:

- the fields `VehicleParams.drivetrain` and `Variant.drivetrain` (`params.rs:30`, `:275`), now of the type
  `DrivetrainParams`;
- the calls of its check at the two places of today (`:356-360`, `:400`), with the prefixes of today;
- the one relation that needs the axles (3.2, the last check);
- `pub use crate::drivetrain::{DrivetrainParams, EngineAtStart, Scheme}`, so that `use super::params::*` in
  `params_tests.rs` still finds `Scheme`.

The reason is the direction. The tick reads the table. If the table's types stayed in the vehicle module, the
drivetrain would import the vehicle while the vehicle imports the drivetrain: a cycle, and a module that "knows no
physics type" compiled only together with the one module that knows Rapier. With the types below, the order is one
way, and the compiler holds it. The file's form is unchanged for a reader: one reader, `VehicleParams::from_toml`,
unknown keys refused, every refusal named by key and value. The vehicle module stays near its 1,342 lines; with the
table's types, checks and lookup, about 200 lines, it would pass its guide of 1,500. The drivetrain's page documents
the table; `description.md` links to it.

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
  assign `max_power_kw` so (section 2), and `mod before` of the wheel tests reads all three (`wheel_tests.rs:150-157`)
  and must not change. A table per scheme as an enum with data would break all of them.
- No internally tagged enum and no `skip_serializing_if`: the table is saved in every snapshot by postcard, which
  writes fields by position.
- `Engine`, `Clutch`, `Gearbox`: `deny_unknown_fields`, the keys above, `Vec<[f32; 2]>` for the two torque tables,
  `[f32; 2]` for the bite range, `Vec<f32>` for the ratios.

**The checks, each a refusal that names the key and the value** (message form of `params.rs:853-855`; a variant's
keep the prefix `variant {key}: `):

| What | Refusal, for example |
|---|---|
| `automatic_v0`: the three numbers above 0, as today | `drivetrain.max_power_kw must be a positive number, found 0` (the test of today expects `drivetrain.max_power_kw` and `found 0`, `params_tests.rs:372-377`) |
| `automatic_v0` with a sub-table | `drivetrain.engine is the scheme manual's, found with the scheme automatic_v0` |
| `manual` without a sub-table | `drivetrain.clutch must be given with the scheme manual, found none` |
| `manual` with one of the three numbers not 0 | `drivetrain.max_force_n is the scheme automatic_v0's, found 5000 with the scheme manual` |
| engine: `stall_rpm`, `idle_rpm`, `max_rpm`, `inertia_kgm2` positive and finite; the governor's two zero or more | `drivetrain.engine.inertia_kgm2 must be a positive number, found 0` |
| engine: stall below idle below the largest | `drivetrain.engine.stall_rpm must be below idle_rpm, found 900 against 800` |
| a torque table: 1 to 32 points; each speed zero or more, finite and above the one before; each torque zero or more and finite | `drivetrain.engine.full_torque_nm point 3: its speed must be above the point before, found 2000 after 2000` |
| clutch: the largest torque positive; the bite range two rising travels within 0 to 1 | `drivetrain.clutch.bite_range must be two rising pedal travels from 0 to 1, found [0.7, 0.3]` |
| gearbox: 1 to 8 ratios, each positive; `reverse_ratio`, `final_drive` positive; `efficiency` above 0 and at most 1; `window_rpm` zero or more | `drivetrain.gearbox.ratios must have 1 to 8 gears, found 9` |
| in `vehicle/params.rs`, for a scheme with an engine: every driven axle has the same `radius_m` | `drivetrain: the driven axles must have wheels of one radius with the scheme manual, found 0.48 and 0.5` |

- Every comparison is written so that NaN fails, as the helpers of today are (`params.rs:817-822`).
- The caps (32 points, 8 ratios) bound what a tick costs with an edited file or snapshot. Eight is the lever's slots
  (`input.rs:82-97`).
- The last check is why the vehicle keeps a small `check_drivetrain(&self, table)`: the table's own check, then the
  radius relation. It is called for the vehicle's table and for each variant's, where `drivetrain.check()` is called
  today (`params.rs:356-360`, `:400`). The gearbox's side of the clutch turns at `v / r × i` (spec `:321-322`), which
  needs one `r`.
- **A named wart:** under `manual`, a file that writes one of the three numbers as `0.0` reads as not having given it.
- **Not checked, and said on the page:** an engine tuned badly (one that cannot hold its idle against its own holding
  torque, or a governor too strong for its inertia). Such an engine stalls in its first ticks, which its first
  recorded drive shows. Every state it reaches is still a valid one (3.3). T-2210 writes the real files.

**What a manual's table does not give.** The vehicle list reads `max_power_kw` (`godot-bridge/src/lib.rs:941`), which
is 0 for a manual. No file in `data/vehicles/` has the scheme until T-2210, which is told so (section 12).

### 3.3 The state

```rust
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Drivetrain {
    ignition: bool,
    running: bool,
    engine_speed: f32,          // rad/s; 0 while the engine is stopped, and always 0 for automatic_v0
    gearbox: GearboxState,
}
enum GearboxState { Selector(Selector), Lever { taken: Gear, asked: Gear } }
pub enum Gear { Neutral, Forward(u8), Reverse }   // Forward(1) is the first gear
```

- It is a field of `Vehicle`, in the place of `selector` (`vehicle/mod.rs:84`). So the signatures of `Vehicle::new`,
  `reset`, `apply_input`, `update`, `view` and `check` stay, and `lib.rs` changes only where section 5 says.
- **At the start and after a reset** (`Vehicle::new`, `vehicle/mod.rs:125-132`; `reset`, `:226-235`): the selector in
  P, or the lever's gear neutral and nothing asked. The engine as the configuration says (3.6): running, with the
  ignition on and, for a manual, at its idle speed; or off, with the ignition off and the speed 0. A reset is "a new
  attempt" (`input.rs:38`), so it puts a stalled engine back to the configuration's word.
- **What T-2204 does with the ignition:** it is state, set at the start, and a stall leaves it on (spec `:343-344`).
  Nothing here reads the ignition's press or the starter; they are T-2205's (spec `:704-707`).
- **The check of a restored state** (the spec's Authorization note, `:792-794`), called from `Vehicle::check`
  (`vehicle/mod.rs:139-206`) with a message that names the value:
  - the gearbox's state is the scheme's: a selector for `automatic_v0`, a lever for `manual`;
  - a forward gear, taken or asked, is from 1 to the number of the file's ratios;
  - the engine's speed is finite and not negative; it is 0 while the engine is stopped and for `automatic_v0`; a
    manual's running engine is at its stall speed or above;
  - a running engine has its ignition on.
- **"The engine's speed within its limits": a reading.** The tick ends with the stall test, so a running engine is
  never below its stall speed, and a stopped one is at 0. Above, the design gives no limit of its own: a held clutch
  sets the engine's speed from the wheels (spec `:323-325`), however fast they turn. This plan adds no ceiling. A
  restored speed that is finite and at or above the stall speed is one the code can reach, and any such speed is
  safe: the tick's steps are bounded, and the tables are held at their ends. Over-revving does no damage; that is a
  stated limit on the page.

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
the driven wheels' radius, a plain number the vehicle passes. `drive_n` and `holding_n` are never negative, and at
most one of them is above 0: which one is said by the drivetrain, never worked out from a sign (spec `:229-236`).
`direction` is 1, −1 or 0, the gear's after this tick's change of gear, as today's direction follows the selector's
move in the same tick (`vehicle/mod.rs:250-280`).

**`automatic_v0`: the code of today, moved.** The selector's loop (`vehicle/mod.rs:250-272`) and the traction
(`:276-292`) move into the drivetrain with their constants (`STOPPED_SPEED`, `PEDAL_PRESSED`; `KMH` is stated again,
`1.0 / 3.6`, since the vehicle keeps its own for the steering, `:315`). Every expression keeps its operands and their
order. One line is new: no traction while the engine is not running (spec `:352`). It returns `direction`, `drive_n =
traction`, `holding_n = 0.0`, `park_lock = selector is P`. The selector's two events are given in the drivetrain's
own small type, and the vehicle turns them into `Event::SelectorMoved` and `Event::SelectorRefused`, the same events in
the same order as today.

**`manual`.** With `a` the accelerator and `c` the clutch's travel, both 0 to 1 (`Input::clutch_fraction` is new,
beside `throttle_fraction`, `input.rs:187-189`); ω the engine's speed; J its inertia; `i` the gear's ratio times the
final drive, negative in reverse, 0 in neutral; η the efficiency; r the radius; Δt the tick.

1. **The slot asked for.**
   - With a lever (`input.lever` is not `Lever::None`): neutral, the slot, or reverse, as the lever stands. A slot the
     gearbox does not have asks for neutral: the lever is in none of its slots.
   - Without one: gear up moves the slot asked for one step up the row R, N, 1 … n, and gear down one step down; at
     an end it stays; both in one tick change nothing.
2. **Taking it**, when the slot asked for is not the gear taken:
   - the gear taken becomes neutral at once: the lever has left its slot, and "neutral is always taken" (spec `:353`);
   - a forward slot is taken when the clutch is pressed past the bite (`c` at the bite range's upper end or beyond),
     or when the engine's speed fits it: `|ω − v / r × i|` within `window_rpm × 2π / 60`;
   - reverse is taken under the same condition, and only at a stand: `|v|` below 0.3 m/s, the selector's limit of
     today;
   - a slot not taken yet is taken in the first tick in which that holds (spec `:353`).
3. **What the clutch can pass:** `C = max_torque_nm × clamp((hi − c) / (hi − lo), 0, 1)` with `[lo, hi]` the bite
   range; 0 in neutral.
4. **An engine that is not running** keeps its speed 0 and gives only the holding force (spec `:329-330`,
   `:343-346`): `holding_n = min(C, holding(0)) × |i| × η / r`, where `holding(0)` is the holding table read at the
   engine's own speed, 0.
5. **A running engine.** Its torque (spec `:314-318`): `T = a × full(ω) − (1 − a) × holding(ω) + governor`, where the
   two tables are read by straight lines between their points and held at their ends; `full` is 0 above `max_rpm`;
   `governor = clamp(k × (ω_idle − ω), 0, governor_max_nm)`.
   - **Clutch open or neutral** (`C` is 0): `ω += T / J × Δt`, and no force.
   - **Otherwise**, with `ω_g = v / r × i` the gearbox's side (positive when the vehicle rolls with its gear):
     - the engine's side is **the faster** when `ω > ω_g`, or when they are equal and `T > 0`;
     - a tick of slipping takes `C` from the faster side: `ω_slip = ω + (T − C) / J × Δt` when the engine is the
       faster, `ω + (T + C) / J × Δt` when it is the slower;
     - the two sides **meet** in this tick when that step reaches or passes `ω_g`;
     - **met, and `|T| ≤ C`: the clutch holds.** `ω = ω_g`, and the torque passed is the engine's: `drive_n = T × |i| ×
       η / r` when `T ≥ 0`, `holding_n = −T × |i| × η / r` when `T < 0`;
     - **met, and `|T| > C`:** the clutch cannot keep them together, and the engine's torque says which way it slips
       on: `ω = ω_g + (T ∓ C) / J × Δt`, and `C × |i| × η / r` is the drive when `T > 0`, the holding force when `T < 0`;
     - **not met: it slips.** `ω = ω_slip`, and `C × |i| × η / r` is the drive when the engine's side is the faster,
       the holding force when it is the slower (spec `:325-329`).
6. **The stall test, last:** a running engine below `stall_rpm` stops; its speed is 0; the ignition stays on.

Why "met" is worked out each tick and not kept as a flag: the body's speed changes in the physics step, after the
drivetrain, so a held engine finds itself a little off `ω_g` at the next tick. The step toward `ω_g` then closes that
gap whenever the clutch can still pass the engine's torque, so the hold goes on with no state for it. And why the
branch "met, and `|T| > C`" exists: at every change up under power, the driver presses the clutch while the vehicle
still gains speed. Without that branch the wheels would be given one tick of holding force in the place of a drive.

What follows from the six steps, each a test of step 2 below:

- moving off: the engine's side is the faster and the clutch's share drives; let in slowly, the two meet above the
  stall speed and the clutch holds; let in at once with too little accelerator, the engine falls below its stall
  speed first, and stalls;
- braking to a stand in gear: the held engine follows the wheels down and stalls;
- rolling against the gear, `ω_g` is negative: the engine's side is the faster, so the clutch's share is a drive
  along the gear, against the motion, as rows 4 and 5 of the table expect;
- a stalled engine gives a holding force and no drive, in every tick.

The two pure functions of the criterion's arithmetic are `ω + net / J × Δt` and `v / r × i`, written once and used by
the steps above.

### 3.5 The forces at the wheels, in the vehicle module

`apply_input` keeps its order (`vehicle/mod.rs:245-341`) "with the drivetrain in the place of the traction expression"
(spec `:226-227`). It becomes two parts, so that a test can give the second a drive of its own making:

1. the speed (`:245`); `let push = self.drivetrain.step(…)`, with the events turned into the simulation's; the brake
   lamps and the handbrake's flag (`:273-274`);
2. a private `fn drive_wheels(&mut self, input, params, speed, push)`: the service brake, the handbrake, rolling
   resistance and the park lock as today (`:294-310`, the lock now from `push.park_lock`), the steering as today
   (`:314-319`), and the wheel loop.

**The wheel loop.** For each wheel, with today's expressions for `s` (the `axle_brake` of `:331-335`), `r` (`rolling`,
`:304`) and `l` (`lock`, `:338`):

- **`automatic_v0`:** a driven wheel's `f = push.direction * push.drive_n / driven_count`, today's expression with
  today's `driven_count` (`:321-322`, `:327`); `h = 0.0`.
- **A scheme with an engine:** the drive and the holding force are shared equally among the driven wheels whose
  `raycast_info().is_in_contact` is set, and among all driven wheels when none is (spec `:237-238`). A driven wheel
  off the ground, while another is on it, gets `f = 0.0` and `h = 0.0`.
- **A wheel that is not driven:** `f = 0.0`, `h = 0.0`.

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

**The sedan's bits.** Row 6 hands back `f` itself, so the negative zero of R with no drive stays (section 2), and adds
`h`, a positive zero, last: `s + r + l` ends with `+ l`, which is a positive zero or more, so the sum is never a
negative zero and adding `0.0` changes no bit. Row 1 is today's expression. The sedan reaches no other row: its
pedal cuts its drive and its handbrake is on the axle that does not drive (spec `:273-278`).

**"On the ground this tick": a reading.** The flag is the last ray cast's, one tick old, since the rays are cast
after the forces are set (section 2). It is `false` on every wheel before the first cast, which is the case "all
driven wheels, when none is". It is saved with the wheel, so a restored vehicle shares as the one that went on.

**One rule for every scheme: a change to name.** An `automatic_v0` vehicle with the handbrake on a driven axle, such
as `tests/vehicles/three-axle.toml` (`:62`, `:72`), is today given its whole drive while the handbrake is on, since the
library ignores a driving wheel's brake. By the table it now nets the two (rows 2 to 5). No test of today drives one
with the accelerator and the handbrake together: the wheel tests use the accelerator alone (`wheel_tests.rs:455`,
`:529`) or the brakes alone (`:487`), and `tests/axles.rs` never sets the handbrake
(`crates/sim-core/tests/axles.rs:45`, `:57`, `:75-76`, `:89`, `:192`). The game's wheels check drives with
`"handbrake": false` (`game/tests/wheels.gd:86`). The sedan is not such a vehicle: its handbrake is on its rear axle,
which does not drive (`data/vehicles/sedan.toml:43`, `:70`).

**`update` is not touched** (`vehicle/mod.rs:345-361`): the wheel's contact stays where it is.

### 3.6 Whether the engine runs at the start

- `pub enum EngineAtStart { Running, Off }`, with `Running` the default and the words `running` and `off` (spec
  `:390-391`).
- **In the configuration:** `VehicleParams` gains `#[serde(default)] pub engine_at_start: Option<EngineAtStart>`, beside
  `chosen_variant` and by its rule (`params.rs:41-44`). `None` means the configuration does not say: running.
  `from_toml` refuses a file that gives it, in the words of `:285-289`: "engine_at_start is the configuration's to
  give, not the file's, found …". `with_variant` keeps it, by its `..self.clone()` (`:301-306`).
- **In a scenario:** `Scenario` gains `#[serde(default)] pub engine: EngineAtStart` (`scenario.rs:21-46`), and `load`
  sets it into the vehicle it has read (`:133-134`, before `:158-163`). A scenario that does not say is `running`, so
  no recorded drive changes (spec `:390-391`).
- **In the game:** nothing. T-2205 makes the game's modes say `off` (spec `:704-705`), in the bridge.

**Why not a field of `SimConfig`: a point for the reviewer.** The spec says "the drive's configuration", and
`SimConfig` is it. But the word then needs a new line in sixteen places, fourteen of them in files of other
sessions or outside the brief (section 2). The vehicle's description already carries one word that the configuration
gives and a file may not, `chosen_variant`; this is a second, and it travels inside `SimConfig` as that one does, so a
snapshot and a replay say how the drive began. Not chosen either: a field of the start pose, which an exercise's file
could then set (`crates/sim-core/src/exercise.rs:115`); a setter on `Sim`, which the snapshot would not hold.

### 3.7 The view, the selector's word, the events

- `VehicleView` gains `pub drivetrain: DrivetrainView` (`vehicle/mod.rs:47-67`; it is built in one place, `:392-402`):
  the ignition, whether the engine runs, its speed in rad/s, the direction, and for a lever the gear taken and the
  slot asked for. It is what the tests read, and what T-2206 will send.
- `VehicleView.selector` stays. For `automatic_v0` it is the selector. For a lever it is the gear's direction in the
  selector's words: N, D or R, never P. **A named interim**, until T-2206 sends the gear: the state message's selector
  (`crates/sim-server/src/convert.rs:145`) and the column `sim-headless` prints show a manual's direction.
- **No new variant of `sim_core::Event`, and no change to the protocol.** `convert.rs` matches the events without a
  catch-all (`:350-359`), and so does the bridge (`godot-bridge/src/lib.rs:260-275`): a new event is a new message,
  a new protocol version and an edit of the bridge. The spec lists "a gear taken or refused, the engine started or
  stalled" under *What the game is sent* (`:605-606`), which the brief gives to a later criterion. Here a test reads a
  stall and a gear from the view.

### 3.8 The formats

| Format | Today | After | Why |
|---|---|---|---|
| snapshot | 9 (`snapshot.rs:18`) | **10**, once | the vehicle's state holds the drivetrain; the description holds the new tables and the engine's word |
| replay | 6 (`replay.rs:30`) | 6 | its own layout does not change: key frames are bytes, and `Input` is the same |
| checkpoint | 3 (`checkpoint.rs:14`) | 3 | the same (`checkpoint.rs:16-25`) |
| protocol | 11 (`codec.rs:17`) | 11 | no message changes (3.7) |

The history comment above `FORMAT_VERSION` gains its entry for 10 (`snapshot.rs:10-17`). If the number is no longer 9
when the build starts, the builder takes the next free one, once.

**What refuses an old recording.** A snapshot of format 9 by its format (`snapshot.rs:104-110`). Every snapshot,
checkpoint and replay of an earlier build also by its build id (`:111-117`): any changed byte under sim-core's `src/`
gives a new build (`docs/driving-simulator/sim-core/README.md:72-75`), and this change adds files there. Nothing is
converted (spec `:609-611`).

### 3.9 Determinism, cost, who can reach it

- **Rule 4.** The drivetrain is driven only by the tick's input and the speed the last step left; it holds no clock
  and draws no random number. Its arithmetic is exact in the sense of 3.1. Tests: two runs of a manual drive give
  equal bytes; a restored snapshot continues the same, in each recorded drive.
- **What a tick costs.** The spec expects "a handful of arithmetic a tick and two table lookups; it is not measured
  apart" (`:779`). This plan measures it once all the same, since rule 12 of the system model asks for measured
  claims:
  - `an_axle_costs` is run again (`crates/sim-core/tests/axles.rs:170-228`); its row for two axles and its snapshot
    sizes replace the table on `description.md:141-152`, which the drivetrain's bytes make untrue;
  - a new ignored measurement in the same form, `a_manual_gearbox_costs`, in the new `tests/drivetrain.rs`: the manual
    test vehicle and the sedan, which differ in their drivetrain only (step 6), by turns, the middle of 21 runs of
    3,000 ticks in a release build. Its figure goes on the drivetrain's page with the command, the machine and the
    date.
- **Scale.** One drivetrain for the one driven vehicle; no allocation in a tick without an event; a lookup walks at
  most 32 points.
- **Authorization.** One player on one machine (spec `:786-787`). A vehicle's file is data, checked whole and refused
  by the name of its first wrong value. A restored state is checked (3.3). The caps of 3.2 keep an edited file from
  making a tick slow. No personal data, no new way in.

## 4. The steps, in order

A test is written and seen to fail before the code that makes it pass. A test that cannot compile yet is red by the
compiler's message, which the builder notes. After each step: the crate's tests, and
`the_sedans_numbers_are_those_of_before_to_the_bit` among them.

**Step 0, before any edit.** The lane's hold is lifted. Read again what section 11 names. Count the vehicle module
(section 2's way). Take phase B of the baseline (section 8).

**Step 1: the table.** Tests first.

- `drivetrain/params_tests.rs`: the sedan's `[drivetrain]` text parses to `automatic_v0` with its three numbers; the
  manual's text of 3.2 parses; each refusal of 3.2's table by key and value, NaN among the values; a table of 33
  points and one of 9 ratios; the lookup at a point, between two, below the first and above the last, with one point.
- `vehicle/params_tests.rs`, added: a file that gives `engine_at_start` is refused in the words of 3.6; a manual
  vehicle whose driven axles differ in radius is refused; the manual test vehicle's file is read and checked.
- The manual test vehicle's file is written in this step, in the form step 6 gives: the tests of steps 3 and 5 read
  it. Its numbers are tuned when the drives are written.
- Then the code: `drivetrain/params.rs`; `mod drivetrain;` in `lib.rs`; in `vehicle/params.rs` the two fields' type,
  the `pub use`, `check_drivetrain`, `engine_at_start`; out of it `Scheme`, the old struct and its `impl`
  (`:192-205`, `:653-664`).
- `tests/drivetrain_alone.rs`, with the list of files as they then are.

**Step 2: the state and the tick, with no vehicle.** Tests first, in `drivetrain/tests.rs`, on a table parsed from a
text in the test:

- the two numbers of the criterion's arithmetic;
- the clutch: nothing at and above the bite's upper end, the largest at and below the lower, half in the middle;
- `automatic_v0`: the selector's four rules and its two events; the traction of today at three speeds; no traction
  with the engine off;
- the slot asked for: by the lever; by gear up and down along R, N, 1 … n, with both ends; a lever's slot the gearbox
  lacks; a lever present makes the presses count for nothing;
- taking a slot: with the clutch past the bite; without it when the speeds fit, and not when they do not; neutral at
  once on leaving a slot; reverse only below 0.3 m/s; a slot asked for is taken in the first tick in which it may be;
- the six cases of 3.4, each with numbers: free; slipping with the engine faster; slipping with it slower; meeting
  and holding with a positive and with a negative torque; meeting with more torque than the clutch passes, both
  ways; rolling against the gear;
- stalling: let in at once at a stand; a held engine taken below its stall speed; after it, only a holding force, at
  most what the clutch passes, none in neutral or with the clutch pressed, and no drive with the accelerator down;
- the start: running at idle with the ignition on; off;
- the check: each refusal of 3.3;
- the state in postcard, there and back.

Then `drivetrain/mod.rs`, and `Input::clutch_fraction`.

**Step 3: the vehicle uses it, and the snapshot's format goes up in the same step.** Tests first.

- `vehicle/force_tests.rs` (new, declared beside `wheel_tests` at `vehicle/mod.rs:12-13`):
  - each row of 3.5's table on the pure function, forwards and mirrored, with the criterion's numbers: row 2 mirrored
    gives −960 N from −1,000 N and 40 N; row 5 gives no engine force and 2,000 N × Δt from 1,000 N and 1,000 N at
    −1 m/s; row 4 gives 1,400 N with 400 N; row 6 adds a holding force of 300 N to a brake of 400 N, and hands back a
    negative zero as it came;
  - through `drive_wheels`, with the physics, built and stepped as `wheel_tests.rs` does it (`built`, `:15-21`; a tick
    is `apply_input`, `update`, `physics.step()`, `:664-668`), on a car that has first stood for two seconds: the
    sedan's values with both axles' `brake_share` at 0.5 and
    `brakes.max_force_n` at 1,600, so that a full pedal is exactly 400 N at a wheel; a push of 2,000 N forwards on its
    two driven wheels; the body at −0.001 m/s. The driven wheels are given 1,400 N in the first tick and 600 N from
    the second, and the car moves off forwards. All of it reversed: −1,400 N, then −600 N, and it moves off backwards;
  - the sharing: with made-up flags on a small pure helper, the driven wheels on the ground share, and all driven
    wheels when none is; a vehicle built and not yet stepped shares among all;
  - the manual test vehicle, stalled in first by its own inputs: pushed to 1 m/s forwards, and again backwards, it
    comes to rest and stays; its speed never passes to the other side; no wheel is given an engine force in any tick;
    in neutral the same push rolls it at least three times as far.
- `lib.rs`, in the list of damaged states (`:730`): an automatic's engine given a speed; a lever's state in an
  automatic. Refused on restore, the running simulation kept.
- Then the code: `Vehicle` holds the drivetrain; `new`, `reset`, `apply_input` in its two parts, `view`, `check`; the
  pure function and the sharing; `pub use crate::drivetrain::Selector` in `vehicle/mod.rs`, so `lib.rs:47-50` and
  `crates/sim-core/src/event.rs:6` stay as they are; a `#[cfg(test)]` way for a test to set the selector and to
  damage the drivetrain, as `remove_wheels` is (`vehicle/mod.rs:219-223`); `FORMAT_VERSION` 10 with its comment.
- In `wheel_tests.rs`, four lines change and no other: the three that set `car.selector` (`:347`, `:450`, `:524`) and
  the one that reads it (`:675`). `mod before` (`:49-192`) stays byte for byte.

**Step 4: the engine at the start.** Tests first.

- In `crates/sim-server/src/scenario.rs`'s tests (`:232-393`): a scenario with `engine = "off"`, one without the key,
  one with another word, refused.
- In the new `crates/sim-core/tests/drivetrain.rs`: the sedan with the engine off stays where it is in D with the
  accelerator down; a manual with the engine off is stopped with the ignition off; a reset of a stalled engine puts it
  back to the configuration's word.
- Then `Scenario.engine` and the line in `load`.

**Step 5: a manual vehicle through the simulation.** In `tests/drivetrain.rs`, on the test vehicle of step 6, in the
form of `tests/axles.rs:12-17`: it moves off in first with the clutch let in slowly, and the engine's speed is then
`v / r × i`; it stalls with the clutch let in at once; it stalls when braked to a stand in gear; a snapshot taken
while the clutch slips restores with its view and goes on the same, as `tests/axles.rs:72-94` does; two runs of one
drive give equal bytes; the ignored measurement.

**Step 6: the test vehicle's numbers and the four recorded drives.**

- **`crates/sim-core/tests/vehicles/manual.toml`** (written in step 1). A test file, never in `data/vehicles/`, so the
  picker does not list it; the criterion asks for recorded drives of "a vehicle with a manual gearbox", not for a
  vehicle a player picks.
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
| `manual-stall.toml` | the lever | clutch down, first, the clutch let go at once with no accelerator; the engine stalls and the car stands, less than 0.3 m from its start; the accelerator pressed later does nothing |
| `manual-gears.toml` | gear up and down | up through every gear to fifth and down again to first, each change with the clutch, never above 45 km/h; clutch down, to a stand |
| `manual-brake-to-stand.toml` | the lever | off in first, second, then the brake with the clutch left alone; the engine stalls as the car comes to a stand, and holds it |

- **`crates/sim-server/tests/drivetrain_drives.rs`** (new). It loads each drive as `sim-headless` does
  (`Scenario::load`, `Sim::new_on`, `inputs()`), steps it, and reads the drivetrain's view at every tick:
  - `manual-move-off`: first is taken; the engine never stops; while it drives, the engine's speed is `v / r × i`;
  - `manual-stall`: the engine runs, then is stopped with the ignition on; the car is within 0.3 m of its start at
    the end and at rest; the engine stays stopped;
  - `manual-gears`: the forward gears taken, neutral left out, are 1, 2, 3, 4, 5, 4, 3, 2, 1; the engine never stops;
    the speed stays below 50 km/h;
  - `manual-brake-to-stand`: at the end the car is at rest, a gear is taken, and the engine is stopped;
  - in each, at two or three ticks named in the test (the clutch slipping, a slot asked for and not yet taken, the
    tick after a stall), `Sim::from_snapshot(&sim.snapshot())` runs beside the drive with the same inputs, and the two
    snapshots are equal at the drive's end.
- The drives are written by hand. The entries' ticks and pedal values are the builder's to tune until each drive
  shows what its header says, and so are the test vehicle's numbers. The handoff names every number that differs from
  3.2.

**Step 7: the measurements** of 3.9, in a release build, on a quiet machine, with their commands. The module's count,
for the vehicle and the drivetrain.

**Step 8: the pages** (section 7).

**Step 9: the gates**, each as the builder's rules give its command: the workspace's tests by crate; `cargo fmt
--check`; clippy over all targets with warnings denied; every recorded drive with `--check`; the game's checks
without a screen; the texts' test and the data's provenance test; the docs lint; phase A of the baseline; `track
check --no-git`. No game check runs while a capture runs: a start of the game writes the district's pack again.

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
| `crates/sim-core/src/vehicle/mod.rs` | the drivetrain in the place of the selector and of the traction; `apply_input` in two parts; the table's function and the sharing; `view`, `check`, `new`, `reset`; the test-only hooks; the module's first comment where it becomes untrue (`:1-4`) |
| `crates/sim-core/src/vehicle/params.rs` | the fields' type and the `pub use`; `check_drivetrain`; `engine_at_start` and its refusal; the old table and its check go |
| `crates/sim-core/src/vehicle/params_tests.rs`, `wheel_tests.rs` | the added tests; the four lines |
| `crates/sim-core/src/lib.rs` | `mod drivetrain;`; the re-exports (`DrivetrainView`, `EngineAtStart`, `Gear`, with the vehicle's at `:47-50`); the two damaged states |
| `crates/sim-core/src/input.rs` | `clutch_fraction` |
| `crates/sim-core/src/snapshot.rs` | 10, and the comment |
| `crates/sim-server/src/scenario.rs` | `engine`, its line in `load`, its tests, the file's first comment |
| the pages of section 7 | |

**Not touched, though near**

- `crates/sim-core/src/controls.rs`: nothing of it follows.
- `crates/sim-core/src/replay.rs` and the tests of `crates/sim-server/` that exist: T-2181's and the traffic
  session's. None needs an edit, since `SimConfig` keeps its four fields.
- `crates/sim-protocol/`, `crates/sim-server/src/convert.rs`, `crates/godot-bridge/`, `game/`: no message changes.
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
- **Stays inside** `sim-core/vehicle` for the forces at the wheels, and inside `sim-server`'s scenario for the
  configuration's word.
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
  with units and refusals; a tick of each scheme; the table of the forces at the wheels and the sharing; the engine
  at the start; the readings of section 13 as stated limits; the measured cost; the tests. The vehicles page is near
  its size limit, so the detail lives here.
- **`docs/driving-simulator/sim-vehicles/README.md`**, where it becomes untrue, found by text. The page was read
  whole for this plan, as updated on 2026-12-09 at 17:11Z (`:6`):
  - rule 21, that nothing in the simulation reads the controls to come (`:68`), and the two sentences that say the
    same (`:174-176`, `:205`): a manual gearbox reads the clutch, the lever, gear up and gear down, and the sedan's
    scheme reads none of them;
  - *What exists* (`:99-110`): the car is "three modules"; `vehicle/mod.rs` holds "the drive, the selector" (`:101`);
    "The car has no engine speed and no gears" (`:108-110`);
  - *The car model* (`:118-119`) and *Drive, brakes and the selector* (`:129-139`): the drive and the selector are now
    the drivetrain's, and "any pressure on the brake cuts the drive" is the automatic's alone;
  - the Boundaries (`:216-228`): the selector is the drivetrain's, a module below, and "a reset to the start in P"
    (`:225`) is the automatic's;
  - the Known gaps: the first (`:232`), which this closes in the simulation and leaves open in the game, and the last
    (`:242`), whose promise section 9 is about;
  - the line on `tests/input.rs` under *Where* (`:252`); the `code:` list in its header (`:16-21`).

  The page's rules under *How it behaves* gain a short group for the drivetrain, marked with this task. The detail
  goes to the new page.
- **`docs/driving-simulator/sim-vehicles/description.md`:** the `[drivetrain]` row (`:45`), "Its drive" (`:74`), the
  configuration's words (`:118-120`, now two: the variant's key and the engine at the start), the list of what is
  refused (`:122-137`), the cost table (`:141-152`), the tests (`:154-161`).
- **`docs/driving-simulator/sim-core/README.md`:** "34 recorded drives" (`:99`), and "19 of the 34" with the drives
  written by hand (`:214-218`), now 38, 19 and 19; "the format version 9" (`:146`); the state's check of the car
  (`:152`); what a scenario file names (`:204`), with `engine`. T-2181's session edits this page too, and these lines
  moved by eight while this plan was written: each sentence is found by its text.
- **`docs/driving-simulator/sim-core/messages.md`:** the controls "which nothing reads yet" (`:52`); the state's
  selector (`:62`), which for a manual is its direction. The version stays 11 (`:40`).
- **`docs/driving-simulator/modules.md`:**
  - a hand-written "Contract — sim-core/drivetrain" in the six parts of the two that stand there (`:99-130`): Owns,
    Exposes, Depends on, Must never know, How it is replaced, Enforced by, from 3.1 and the spec's Boundaries note
    (`:811-812`);
  - the three sentences of *The exceptions in force* that become untrue (`:137-144`): `vehicle` is no longer the only
    module with a directory; the order is now held at the drivetrain's boundary too; three contracts are written by
    hand.
  - **Its row.** The page's table holds every file of 750 production lines or more, and `track build` writes it from
    `project/module-sizes.yaml`: "change the data, not this table" (`modules.md:39-44`). No file of the drivetrain is
    expected to reach 750, so it gets no row; one that does is a size to report. The data file is outside the
    builder's folders. `vehicle/params.rs`, at 857 lines, is over the mark and has no row today
    (`project/module-sizes.yaml:172-185`, `modules.md:47-57`), as T-2203's builder reported in its `last-finish.md`.
    The builder gives the counted figures in the handoff; the coordinator changes the data.
- **`driving-simulator/README.md`:** the sentence that the game has no rev counter "because the simulation does not
  model the engine's speed or gears yet" (`:102-103`) is false in its reason; it is corrected, and nothing else there.
  `driving-simulator/docs/architecture.md:83-84` says the same of "the car", an automatic, and stays true.

## 8. The baseline gate

As T-2203 did it (`project/reviews/T-2203/plan-4.md:819-880`; its result, `project/work/T-2203.md:569`). The tools are
`project/reviews/T-2151/baseline/baseline.py` and `added-T-2202/added.py`, with their READMEs.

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

**Phase A, after the last edit.** The bracket; the pack's fingerprint as in phase B; `added.py compare`; `drives
before after`; the two manifests compared line by line.

**The bar, with no exception:**

- each of the 34 drives of phase B has, in phase A, the same ticks, path hash, fault count and fault hash, and no
  other printed line differs but the last, whose state hash moves with the build;
- `added.py compare` gives phase B's lines and four more, the new drives, each "in neither table (a new drive)";
- every file that differs between the manifests is on section 5's lists, or the handoff names it and whose it is.

No drive is recorded again or edited to make the compare pass. A drive's own `--check` is never offered as evidence
for it. If a drive of the 34 differs and only this change's files moved, the cause is in this change: it is found and
fixed, and phase A is taken again. If another task's file moved in between, the compare no longer isolates this
change: the builder writes its question and stops.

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

The brief asks which criterion gives the player the clutch and the gear lever in the game. From the reads:

- **The spec names none.**
  - It leaves the bindings to "the game's, T-2149 and T-2150" (`:359-360`). Both are done, and neither binds a
    clutch or a gear (`track show`, this session). No script under `game/` names a clutch, a gear or a lever (a
    search of `game/*.gd`, this session).
  - This criterion has no evidence in the game (`:693-703`).
  - T-2205's "keys bound and shown in the game's help" (`:705-706`) stand in a criterion about the ignition and the
    starter.
  - T-2206 asks for "the game's check without a screen for each scheme" (`:710`), which cannot drive a manual
    without them.
- **Two texts expect them from the task that reads them, which is this one.**
  - The vehicles page's last known gap: "Each gets its key with the task that reads it"
    (`docs/driving-simulator/sim-vehicles/README.md:242`).
  - T-2231: "The vehicles' work gives the game many new controls (a clutch, a gear lever, …)"; its page has a group
    "gears and engine"; an analog control takes an axis, "the clutch once the task that reads it has landed"
    (`project/tasks/T-2231.md:59`, `:62`, `:64`).
- **This plan does not follow that sentence, for three reasons.**
  - The brief keeps the game's scripts, menu, settings and texts out of this lane, and the bridge is not on its
    list. A key for the clutch needs both. The bridge's `send_input` carries no clutch and no lever
    (`godot-bridge/src/lib.rs:127-149`), though its `press` already takes `gear_up` and `gear_down` by name
    (`:151-162`). A key or a trigger must move the clutch "at the game's rate" (spec `:365`). The actions are
    declared in T-2231's list, `data/settings/controls.csv`, which does not exist yet: the folder holds
    `settings.csv` alone (a listing, this session).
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

- **T-2231** (builds now): no file in common but three pages, `sim-vehicles/README.md`, `modules.md` and
  `system-model.md`. The build starts after its approval, and finds its sentences by text. This plan changes nothing
  on `system-model.md`.
- **T-2181** (the recording's bound): `replay.rs` is not edited, and neither is any test of the server that exists. A
  snapshot grows by the drivetrain's state, the table's three empty places and the engine's word: about a dozen
  bytes on the sedan's 2,426 (`description.md:145`), in every key frame, and more for a manual with its tables. The
  handoff gives the measured sizes, so that whichever of the two lands second corrects its figures. Both edit
  `sim-core/README.md`.
- **The traffic session:** none of its files is edited. Two of its test files are used as they are (3.1).
- **T-2242** (a wheel on a kerb): `Vehicle::update` and its ray filter are not touched. It will meet one new reader of
  a wheel's contact: the sharing of 3.5 reads each driven wheel's `is_in_contact` before the forces are set. Whatever
  finds the ground then must keep that flag true of the wheel.
- **T-2247** (a restored wheel's roll and spring length): `Vehicle::check` gains one line here, the drivetrain's
  check, beside where its checks will go.
- **T-2205:** finds the ignition and the engine in the state, `EngineAtStart` with `off` working end to end, and the
  place for the starter (the engine's state has two values today; "turning on the starter" is its third).
- **T-2206:** finds `VehicleView.drivetrain`, and the interim word in `VehicleView.selector` to replace.
- **T-2207, T-2208:** a scheme is a value of `Scheme`, a state of `GearboxState` and a branch of `step`.
- **T-2210:** the file's form of 3.2; the list's power for a manual (3.2); that an exercise whose goal is parking
  cannot be ended by a manual, which has no P (section 12).

## 11. What the builder reads again before the first edit

By their text; a line number here only says where it was on 2026-12-09.

1. `track context T-2204`, and the spec's *Forces at the wheels*, *The drivetrain*, the criterion, the Performance,
   Authorization and Boundaries notes.
2. `vehicle/mod.rs`: the struct `Vehicle`; `new`, `reset`, `check`, `view`; all of `apply_input`, from "Turns the
   driver's input into wheel forces" to the end of the wheel loop. That `update` still calls
   `self.controller.update_vehicle(DT, queries)` with `QueryFilter::new().exclude_rigid_body(self.chassis)`. Whether
   `check` has gained a wheel's roll and spring length (T-2247).
3. `vehicle/params.rs`: `VehicleParams` and the comment on `chosen_variant`; its refusal in `from_toml`; `Scheme`,
   `struct Drivetrain` and `impl Drivetrain`; `check_variants`, `check_unit`; the helpers from `positive` to `refuse`.
4. `vehicle/wheel_tests.rs`: `mod before` and its `forces`; the four lines with `car.selector`; that no test presses
   the accelerator with the handbrake on a driven axle.
5. `lib.rs`: `SimConfig`'s fields; the order of `step`; `State::check`; `let cases: [Damage; …]`.
6. The four formats' numbers: `const FORMAT_VERSION` in `snapshot.rs`, in `replay.rs` and in
   `crates/sim-server/src/checkpoint.rs`; `PROTOCOL_VERSION` in `crates/sim-protocol/src/codec.rs`.
7. `input.rs`: `Input`, `Lever`, `GEAR_UP`, `GEAR_DOWN`, `throttle_fraction`; that its tests still call `postcard`.
8. `crates/sim-server/src/scenario.rs`: `Scenario`, `Entry`, `load`, `inputs`.
9. `tests/alone/mod.rs`, `tests/traffic_data_alone.rs`, `tests/traffic_map_alone.rs`, `tests/traffic_modules.rs`: the
   form to follow.
10. Rapier, as pinned: "if wheel.engine_force != 0.0" with its two branches; where `update_vehicle` casts the rays;
    that `RayCastInfo` is serialised and its `is_in_contact` public.
11. The readers of the table outside the lane: `rg "drivetrain\." driving-simulator/crates` and `rg "SimConfig \{"`.
12. `data/scenarios/`: the number of `.toml` files directly in it, 34 today; `free-speeding.toml` for the looks;
    `data/exercises/free.toml`; the `[observation]` table and the three tolerances of
    `data/rules/presets/default.toml`; `data/vehicles/sedan.toml`, whose numbers the test vehicle copies.
13. The pages of section 7, each sentence by its words, after T-2231's and T-2181's edits.
14. T-2203's notes for the tasks after it, in its `last-finish.md` (the brief says where), under "For later tasks".

## 12. What is left out, and why

- **Starting with a key** (the ignition's press, the starter, the three locks, the wait lamp, the lamps, `off` in the
  game's modes): T-2205. Until then a drive that starts `off` cannot be started, and a stalled engine runs again only
  after a reset.
- **What the game is sent** (the drivetrain in the state message, the scheme and the gears in the welcome), **the
  instruments**, and **the new events** (a gear taken or refused, the engine started or stalled): later criteria, with
  the protocol's change. Which criterion brings the events is not said in so many words: named to the coordinator.
- **The other schemes** (sequential, automated: T-2207; range and splitter: T-2208); the keys they add to the table.
- **The four vehicles** (T-2210), and with them: the list's power for a vehicle with an engine; a manual in the
  picker.
- **Ending a parking exercise with a manual.** The goal reads the selector's P (`judge.rs:650-654`), which a manual
  never shows. The design does not say what ends it for a manual. Not built, not decided: named to the coordinator, for
  the rules by class (T-2214, named at `docs/driving-simulator/sim-vehicles/README.md:234`) or T-2210.
- **A check of an engine tuned badly**, and **a limit on over-revving** (3.2, 3.3).
- **Slopes.** The table's stated limits on a slope (spec `:291-301`) stay worked out, not measured: no world has one.
- **The engine's inertia in the vehicle's mass, wheelspin:** the spec's own simplifications (`:220`, `:330-331`).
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
   | the two sides "meet" by a step that reaches the other; a met clutch with more torque than it passes slips on by the torque's sign | 3.4, 5 | a kept flag |
   | no upper limit on the engine's speed | 3.3 | a ceiling in the tick, and a check against it |
   | "on the ground this tick" is the last cast's flag | 3.5 | nothing else is known before the forces are set |
   | a manual's selector word is its direction | 3.7 | always N |

2. **Where the table's types live** (3.1) and **where the engine's word lives** (3.6). If the review wants the types
   in `vehicle/params.rs`, or the word in `SimConfig`, that is a new plan: the second needs one line in fourteen
   places outside this lane.
3. **The file's keys and their names** (3.2), and the scenario's key `engine` (3.6): they become the form of T-2210's
   files and of every later recorded drive.
4. **Any new event, any change under `crates/sim-protocol/`, in `convert.rs`, the bridge or the game.**
5. **Any edit of a file that section 5 lists as not touched**, a comment included; any file of the traffic session or
   of T-2181; `project/module-sizes.yaml`.
6. **Any existing recorded drive:** never edited, never recorded again. A sedan's drive that differs stops the work.
7. **The test vehicle's place:** never `data/vehicles/`.
8. **The scope:** nothing of section 12 is built because it turned out to be near. A size beyond m stops the work.
9. **A new dependency, pin or tool:** never.

## 14. For the coordinator, in one place

1. **A gap in the design, and a promise on a page:** no criterion gives the player the clutch, the lever and the gears
   in the game, while the vehicles page says each control gets its key "with the task that reads it" (section 9).
   Recommended: a task of its own after T-2231 and before T-2206, or the words added to T-2205. The builder needs
   that task's name for the page's gap line.
2. **Which criterion sends the events** of a gear and of a stall is not said (section 12).
3. **A parking exercise cannot be ended by a manual** (section 12).
4. **`project/module-sizes.yaml`** has no row for `vehicle/params.rs` at 857 lines, and gets the drivetrain's only if
   a file of it reaches 750 (section 7).
5. **Three texts in files not on the builder's list** become a little off: the comment in
   `crates/sim-core/tests/input.rs` (what T-2204 "removes"), the comment in `crates/sim-core/tests/alone/mod.rs`
   ("the two crates"), and the count of recorded drives on `docs/driving-simulator/sim-rules/README.md` (section 5).
   One word from the coordinator lets the builder correct them; without it they are left and named in the handoff.
6. **Two points the reviewer is asked to rule on:** the table's types one module below the vehicle, against the
   brief's letter (3.1); the engine's word in the vehicle's description, not in `SimConfig` (3.6).
7. **One change of behaviour outside the manual:** an `automatic_v0` vehicle with the handbrake on a driven axle now
   nets its drive against it, by the table (3.5). The sedan is not one; the three-axle test vehicle is.
