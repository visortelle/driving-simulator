# T-2203: plan, round 2

**The task:** SPEC-sim-vehicles, criterion 2, "A unit is described by its file" (`project/specs/SPEC-sim-vehicles.md:682-689`).

- **Builder:** Claude Opus 5.5, effort max. **Plan reviewer:** Codex gpt-6-astra.
- **Base:** cb055619, with the working tree as read on 2026-12-08, other lanes' uncommitted work included.
- **Line numbers:** every file:line below was read in this session. Paths are under `driving-simulator/` unless they start with `project/`, `docs/` or `.git/`.
- **This round** answers the plan review of round 1 (`project/reviews/T-2203/plan-1.answer.json`, verdict revise). Section 10 says what changed, and which points were not adopted as written, and why.
- **Coordination this plan keeps:**
  - 02:21Z: the menu check's line is mine, made in the same change as the new `sedan.toml`.
  - 02:28Z: `main.gd`'s three lines are the game's last step, behind awsmdb-0f's word, with no fallback. My lines in the bridge are additions of my own, kept apart from T-2100's and T-2101's, and named in the handoff.
  - The notes of 02:32Z (`notes.md`): awsmdb-0f gave its word at 02:33Z; T-2183 raises the snapshot to 8, so mine is 9; the drives are 34; a manifest is taken before the first edit and after the last.
  - 02:36Z: T-2101 was approved (`project/tasks/T-2101.md:6`, `:57-59`).
  - Since the notes of 02:32Z, T-2183 has gone to review (`project/tasks/T-2183.md:6`). My lines in its two files, `snapshot.rs` and the sim-core page, are therefore a gated last step, as `main.gd`'s are (3.3, step 15, 9.2).

## 0. Verdict and size

- **Verdict: still needed** (work log, 02:09Z). No other work has delivered a part of the criterion. The description is four-wheeled in every layer:
  - the file's form, `crates/sim-core/src/vehicle/params.rs:8-19` and `:59-67`;
  - the vehicle module, `crates/sim-core/src/vehicle/mod.rs:109` and `:154-157`;
  - the view, `mod.rs:60`;
  - the protocol, `crates/sim-protocol/src/lib.rs:305`;
  - the bridge's two sizes, `crates/godot-bridge/src/lib.rs:434-446`;
  - the game, `game/car_model.gd:38-39` and `game/main.gd:315`.
- **Size: m, unchanged.**
  - Round 2 adds a game check without a screen, more unit tests, a check of every wheel's angle on restore, and the baseline's provenance.
  - The work is still one module made general, with small edits in four other layers, and no new crate, module or dependency.
  - If the build shows it is l, I stop and say so.

## 1. What the criterion asks, and the evidence for each part

| The criterion says | Built | Evidence |
|---|---|---|
| The description (spec `:90-206`) is parsed and checked: axles, groups, shapes, class, variants, hitch and coupling | `vehicle/params.rs` in the new form; a vehicle's file and a trailer's file each parsed and checked whole | `vehicle/params_tests.rs`: the sedan in the new shape; a table of refusals, each naming its key or entry and the value found, the shapes' finiteness among them; a variant applied; the sedan with its ball and the caravan with its coupling, as measured, accepted |
| The vehicle module, the view, the protocol and the drawing of wheels take any number of wheels | `vehicle/mod.rs`: two wheels per axle and the view a list; the protocol's state a list and the welcome one size per axle; the bridge's sizes per wheel; the car model one wheel per size | `tests/axles.rs` with `tests/vehicles/three-axle.toml` (sim-core): the file drives with no change to the code and restores with an equal view at once; `vehicle/wheel_tests.rs`: each axle's own numbers; `crates/sim-server/tests/axles.rs`: three axles in the welcome, six wheels in the state, other axles refused, the same count included; `game/tests/wheels.tscn`: six wheels built and moved, the sedan and back rebuilt |
| Each wheel's sideways share is as *What the physics library does* says | `side_friction_stiffness = min(1, 4 / N)`, N the unit's wheels (spec `:215`) | `wheel_tests.rs`: W1 on 6, 8 and 10 wheels pushed to 0.5 and to 0.1 m/s; each wheel's share asserted |
| The sedan's file is written in the new shape | `data/vehicles/sedan.toml` | `wheel_tests.rs`: every derived number, force, wheel angle and view value equals today's to the bit; the baseline compare |
| The baseline compare | — | Section 4.2: the 31 drives of the two tables, and all 34 drives the same before and after |

## 2. Facts this plan rests on, as read

### The current vehicle (`crates/sim-core/src/vehicle/mod.rs`)

- **The frame,** `:6-7`: origin at the centre of mass, +x right, +y up, -z forward. Wheels are front left, front right, rear left, rear right.
- **The view,** `:43-72`: `VehicleView` derives `PartialEq` (`:43`) and holds `wheels: [WheelView; 4]` (`:60`). `view(&self, physics)` (`:356-381`) gives `steer: if index < 2 { self.steering } else { 0.0 }` (`:365`).
- **The unit's state,** `:74-83`: the chassis, the controller, the selector, `steering`, the brake lamps and the handbrake. A new car's `steering` is 0.0 (`:125`).
- **`Vehicle::new`,** `:87-129`:
  - the inertia, `:92-96`: `body.mass_kg / 12.0 * (full.y * full.y + full.z * full.z)` and the two like it, with `full = box_half * 2.0` (`:90`);
  - one cuboid of `box_half` at `box_center`, density 0, friction 0.5 (`:102-105`), inserted by `physics.insert(rigid_body, collider)` (`:106`);
  - `for wheel in 0..4` adds each wheel with `params.wheels.radius_m` (`:109-120`).
- **The restored car's check,** `:131-187`:
  - its rule, `:131-134`: it refuses what "would stop or derail the next tick";
  - four wheels (`:154-157`), each as built (`:158-177`);
  - `self.steering` finite and within the lock plus 1e-3 (`:178-185`).
  - **It reads no wheel's `steering`.**
- **`reset`,** `:206-216`: `self.steering = 0.0` (`:213`).
- **`apply_input`,** `:218-325`:
  - traction, `:263-273`; the brakes, `:275-284` (`front_brake` `:282`, `rear_brake` `:283`, `rolling` with `/ 4.0` `:284`); the park lock, `:285-290`;
  - the steering, `:292-299`: `self.steering += (target - self.steering).clamp(-max_turn, max_turn)` (`:299`);
  - `driven_count` 4.0 or 2.0, `:301-304`;
  - the wheel loop, `:305-324`, ends with `wheel.steering = if front { -self.steering } else { 0.0 }` (`:323`). Every wheel's angle is written on every tick, before `update` (`:327-344`) runs the controller.
- **Rays,** `:333`: `exclude_rigid_body(self.chassis)`.
- **`outline(&self, params, physics)`,** `:346-354`: the four corners of `center + (±half.x, 0, ±half.z)` through the pose. It already takes the description.
- **`body_box`,** `:384-388`: public, called by `crates/sim-server/src/convert.rs:321`, `crates/sim-core/tests/exercise.rs:134` and `crates/sim-server/examples/record_district.rs:894` (T-2183's). Its signature stays.
- **The body box,** `:390-404`: `box_height = height - clearance`; the centre `(0.0, clearance + box_height / 2.0 - com, (to_rear - to_front) / 2.0)`, "Centred between the axles, so both overhangs are equal" (`:397`); the half sizes `(width / 2.0, box_height / 2.0, length / 2.0)`.
- **The axle distances,** `:406-411`: `(wheelbase * (1.0 - front_share), wheelbase * front_share)`.
- **Each wheel's spring,** `:413-457`: `static_load = mass * G * axle_share / 2.0`; `sag = static_load / stiffness`; `static_length = travel + BUMP_STOP_LENGTH`; the hard point `(±track / 2.0, -com + radius + static_length, -to_front or to_rear)`; the tuning, with `side_friction_stiffness: 1.0` (`:447`), `friction_slip: params.tyres.friction` (`:448`) and `max_suspension_force: mass * G` (`:450`); `rest_length = static_length + sag`.
- **Its tests,** `:473-546`: `car.view(&physics)` at `:486`, `:493`, `:500` and `:508`; a table of damaged cars, `:527-536`.

### Where sim-core calls the vehicle (`crates/sim-core/src/lib.rs`)

- `:23`: `mod vehicle;` is private. `:47-49` export `ControlParams, Drive, Selector, VehicleParams, VehicleView, WheelView, body_box`.
- `:343-356`: the step takes `config` and `vehicle` out of the state. Then a reset (`:360-366`), `apply_input` (`:368`), `update` (`:370`), `vehicle.outline(&config.vehicle, physics)` (`:381`, `:410`), `physics.step()` (`:403`) and `let view = vehicle.view(physics);` (`:405`).
- `:482-484`: `Sim::vehicle()` is `self.state.vehicle.view(&self.state.physics)`.
- `:329-331`: a restored state runs `State::check`, which checks the description and then the car (`:146-147`, `:158`).
- `:66-78` and `:122-125`: `SimConfig` holds `vehicle: VehicleParams` and is saved in every snapshot.

### A restore at the server

- `crates/sim-server/src/host.rs:183-206`: Restore decodes the checkpoint, builds the simulation with `Sim::from_snapshot_on`, checks `same_setup` and calls `restart` (`:198`). `restart` (`:364-369`) calls `changed` (`:374-379`), which sends `update()` (`:382-387`). The restored view goes to the game with no tick between.
- `same_setup`, `:299-362`: the size key `(body_center, body_half_extents, wheel_radius, wheel_width)` (`:304-312`), and "its car has other dimensions than the car being drawn" (`:314-316`).

### Rapier's wheel

From rapier3d-0.36.1, `src/control/ray_cast_vehicle_controller.rs`:

- `:111-114`: `Wheel` derives `Serialize, Deserialize` whole, so a snapshot keeps `steering` (`:164-165`);
- `:195`: `Wheel::new` sets `steering: 0.0`.

So between ticks each wheel holds the angle the last `apply_input` wrote, or +0.0 on a new car. `self.steering` starts at +0.0 (`mod.rs:125`, `:213`) and changes only by `+=` (`:299`), so it is never −0.0 in a run. A snapshot is decoded, not run, so it may hold anything.

### The file's form and checks (`params.rs`)

- Every table has `#[serde(deny_unknown_fields)]` (`:7`, `:23`, `:40`, `:60`, `:70`, `:79`, `:86`, `:94`, `:102`, `:110`).
- **The form:** `VehicleParams { name, body, wheels, suspension, tyres, engine, brakes, steering, aero, controls }` (`:8-19`); `Drive { Front, Rear, All }` (`:51-57`); `Wheels { wheelbase_m, track_m, radius_m, width_m, drive }` (`:61-67`); `Brakes { max_force_n, front_share, handbrake_force_n }` (`:95-99`); `Steering { max_angle_deg, half_angle_speed_kmh, rate_deg_per_s }` (`:103-107`).
- **The checks,** `:124-232`, name the first wrong value:
  - "{name} must be a positive number, found {value}", written so that NaN fails too (`:170-175`);
  - "must be zero or more" (`:182-186`); "must be between 0 and 1" (`:187-197`), which NaN fails as well;
  - the lock below 60 (`:198-203`); the centre of mass between floor and roof (`:204-211`); the radius not above it (`:212-214`); the flash rate (`:215-222`); release below arm below lock (`:223-230`).
  - Every helper refuses a value that is not finite. Today's file has no signed coordinate.
- **The tests,** `:235-265`.

### The sedan's file (`data/vehicles/sedan.toml`)

- **The header,** `:1-23`: grades B and C with their sources. `:21-23`: "Date: 2026-11-15 for every value but those under [controls], 2026-11-16 …; the values then graded B checked against the sources 2026-12-07."
- **Every value carries its grade beside it** (`:28-76`). The ones the derivations use:
  - mass 1450.0 (`:28`), length 4.70 (`:29`), width 1.80 (`:30`), height 1.45 (`:31`);
  - clearance 0.15 (`:32`), centre of mass 0.55 (`:33`), front axle load share 0.60 (`:34`);
  - wheelbase 2.70 (`:37`), track 1.56 (`:38`), radius 0.32 (`:39`), width 0.21 (`:40`), `drive = "front"` (`:41`);
  - the brakes' `front_share = 0.70` (`:60`), and the handbrake's 3000.0 on the "rear wheels only" (`:61`).

### Tests and code that read vehicle files

- **Provenance,** `crates/sim-core/tests/data_provenance.rs`: every .toml under `data/vehicles` at any depth (`:10`, `:74-85`) opens with `Source:`, `Licence:`, `Date:` (a YYYY-MM-DD date right after it) and `Grade:` or `Grades:` (`:13-18`, `:87-128`). It checks the header only.
- **Texts,** `crates/sim-core/tests/texts.rs:262-289`: every file directly in `data/vehicles` parses, and its name makes no claim.
- **Scenarios,** `crates/sim-server/src/scenario.rs:133-134`: a scenario names its vehicle file by path, parsed by `VehicleParams::from_toml`. Every recorded drive names the sedan, for example `data/scenarios/bay_forwards-clean.toml:8`.
- **sim-core's test helpers,** `crates/sim-core/tests/common/mod.rs`: `sedan()` is the sedan driving free (`:54-57`); `config(exercise)` needs an exercise's text (`:59-67`).

### Formats

| Format | Where | Now | Holds |
|---|---|---|---|
| Snapshot | `crates/sim-core/src/snapshot.rs:17` | **8**, raised by T-2183 (history `:10-16`) | the whole state |
| Replay | `crates/sim-core/src/replay.rs:19-23` | 6 | key frames that are snapshot bytes, and inputs (`:25-39`) |
| Checkpoint | `crates/sim-server/src/checkpoint.rs:11-14` | `DCHK` 3 | a snapshot's bytes and the host's controls (`:16-25`) |
| Protocol | `crates/sim-protocol/src/codec.rs:8-16` | 10 | — |

- **The build id,** `snapshot.rs:19-28`: `sim-core/<version>+<hash>`.
  - `build.rs` makes the hash of sim-core's and the road network's sources and manifests, the workspace manifest and lock file, the build script and the compiler's version (`build.rs:37-65`).
  - It is written as 16 hex digits (`build.rs:32`).
  - A snapshot only restores into its build.

### The wire types (`crates/sim-protocol/src/lib.rs`)

- `:6-7`: "Wheels are ordered front left, front right, rear left, rear right."
- `:272-281`: `VehicleInfo { name, body_center, body_half_extents, wheel_radius, wheel_width }`.
- `:305`: `wheels: [WheelState; 4]`.
- The round-trip values, `:548-553` and `:625-631`. The versions test, `:752-764`: "message of protocol version 9, this side speaks version 10".
- `crates/sim-protocol/src/timeline.rs:124-129`: `wheels: [WheelState { … }; 4]`.

### The server and the bridge

- `crates/sim-server/src/convert.rs:172-177`: `wheels: view.wheels.map(…)`. `:320-329`: `vehicle_info` reads `params.wheels.radius_m` and `width_m`.
- **The server tests:**
  - `tests/server.rs:123` reads `welcome.vehicle.wheel_radius`;
  - `tests/replay.rs:271-305` refuses a car with other dimensions (`:276`, `width_m = 2.2`) and plays one with another engine (`:296-304`; `:298`, `engine.max_power_kw = 120.0`).
- **The bridge,** `crates/godot-bridge/src/lib.rs`:
  - `:395`: the wheel indices 0 to 3, in the doc;
  - `:434-446`: `wheel_radius()` and `wheel_width()` read the welcome;
  - `:902-942`: `vehicle_files`. In its `Ok(params)` arm (`:924-936`), `file.set("name", params.name)` (`:926`) moves the name out of `params`.
    - `:928` then reads `params.wheels.wheelbase_m`, `:929` `params.engine.max_power_kw`, and `:930` matches `params.wheels.drive`.
    - Those are field reads, which a partial move allows. A method called on `params` after `:926` does not compile.
  - `:1101-1104`: `wheel(index)` reads `state.wheels.get(index)`, which works for a list.

### The game

- **The car model,** `game/car_model.gd`:
  - the header says "four wheels" (`:1-3`);
  - `build(body_center, body_half, wheel_radius, wheel_width)` (`:26`);
  - the drawn bottom is `body_center.y - body_half.y + 0.85 * wheel_radius` (`:30`);
  - `for i in 4: _add_wheel(wheel_radius, wheel_width)` (`:38-39`);
  - `set_wheel(index, …)` (`:57-63`);
  - each wheel is a pivot and a spinner holding the tyre's mesh (`:105-129`).
- **The main script,** `game/main.gd`:
  - `:19` `DEFAULT_VEHICLE_FILE`; `:111` `vehicle_file`, which a check may set; `:200` `start_exercise(key, …)`; `:854-857` `drive_off()`;
  - `_match_car_model`, `:262-279`: `:265` builds the size key, and `:269` calls `model.build(size[0], size[1], size[2], size[3])`;
  - `:315-316`: `for i in 4:` and `_car.set_wheel(i, …)`, in `_process` (`:292`), two lines below T-2100's glide clock (`:308-313`).
- **The game's checks without a screen,** `driving-simulator/README.md:109-158`: eleven commands, each `./run.sh --headless … res://tests/<name>.tscn`. The traffic checks are not in that list; `driving-simulator/docs/architecture.md:113-115` describes them.
- **A check's shape,** `game/tests/drawing.gd` and `drawing.tscn`:
  - the scene holds one node with the script;
  - the script instantiates `main.tscn`, starts "free" and drives off;
  - it reads `_main._car`, runs after the main scene (`process_priority = 100`, `drawing.gd:31-32`), and prints `DRAWING OK` or `DRAWING FAIL`.
- **The menu check,** `game/tests/menu.gd` (T-2149's, done; T-2150 builds in it first):
  - part F, `:416-426`, makes a test vehicle by four text replacements. Each must change the text (`:423-425`):
    - `:420`, the name;
    - `:421`, the mass and `["radius_m = 0.32", "radius_m = 0.34"]`;
    - `:422`, `["drive = \"front\"", "drive = \"rear\""]]:`.
  - `:489` and `:504`: `_main.sim.wheel_radius()` is about 0.34, then about 0.32.

### The registry: whose files these are

| Task | Status | Lists what this plan writes |
|---|---|---|
| T-2100 | review (`project/tasks/T-2100.md:6`; no verdict, `:57`) | `game/main.gd`, `crates/godot-bridge/src/lib.rs` |
| T-2101 | done, approved 02:36Z (`project/tasks/T-2101.md:6`, `:57-59`) | `main.gd` (`:27`), the bridge (`:26`), `crates/sim-core/src/lib.rs` (`:22`), the sim-core page (`:43`) |
| T-2183 | **review** (`project/tasks/T-2183.md:6`), awsmdb-0f's | `snapshot.rs` (`:23`) and the sim-core page (`:43`); its three new drives (`:31-33`) and the two route drives (`:34-35`) |
| T-2149 | done (`project/tasks/T-2149.md:6`) | `main.gd` (`:22`), `game/tests/menu.gd` (`:34`) |
| T-2150 | in progress (`project/tasks/T-2150.md:6`), no code listed yet | it builds in `menu.gd` first (02:21Z) |

- Every other file this plan writes is listed only by done tasks (T-2091, T-2092, T-2098, T-2099, T-2106, T-2184, T-2186, T-2187, T-2188, T-2202, T-2230), or by none: `game/car_model.gd` and `vehicle/` are in no task's code.
- The coordinator's rule of 02:21Z keeps another task out of a file of a task in review. Today it binds:
  - T-2100's `main.gd` and bridge, which the words of 02:28Z and 02:33Z cover;
  - T-2183's `snapshot.rs` and the sim-core page, which no word covers yet. My lines there are a gated last step (3.3, step 15, 9.2).
- `.git/claude-handover-2026-12-06/sim-extra/reviewed-state-0230/` holds `main.gd`, the bridge's `lib.rs` and `docs/architecture.md` as reviewed (the notes of 02:32Z).

### The pages

- **`docs/driving-simulator/sim-core/README.md`:**
  - `:137` says "the format version 8": T-2183 has corrected it;
  - `:143`, "a car whose body, wheels or steering do not fit its values", stays true;
  - `:181`, the replay "`DREP`, format 6", stays true.
- **`docs/driving-simulator/sim-vehicles/README.md`:**
  - the frontmatter, `:1-20`, with `spec: []` (`:13`);
  - How it behaves (`:32`), Limits (`:67`);
  - the car model (`:99`), and drive and brakes (`:113`), where `:119` says "70 % to the front wheels … the handbrake adds to the rear wheels";
  - the sedan's numbers (`:143`), and T-2202's measured sizes (`:169-173`);
  - Who can reach it (`:189`), Known gaps (`:216`).
- **`docs/driving-simulator/sim-core/messages.md`:** `:39`, the protocol at version 10; `:54`, the welcome; `:59`, the state's wheels.
- **Pages that stay true:**
  - `docs/driving-simulator/sim-game/README.md:142-143`: "The car's model is built from the simulation's sizes of the vehicle".
  - `driving-simulator/README.md` and `driving-simulator/docs/architecture.md` hold no sentence this makes false. `README.md:32` names `sedan.toml`, and neither page says "wheel".

### The spec

- **The form,** `:95-162`. **Where files go,** `:92`.
- **The rules,** `:164-206`:
  - axles and groups (`:166-171`); the centre of mass (`:172-174`); shapes and the outline (`:175-180`); the drawing (`:181-188`); the class (`:189`);
  - variants (`:190-193`): whole `[steering]` and `[drivetrain]` tables, and nothing else can differ. The first variant is the default. The simulation is given the description with the variant applied, and its key; the configuration names it (`:86-88`);
  - the checks (`:194-198`);
  - the sedan's bar (`:199-206`), which also says drives added after the baseline "are captured with the folder's command from the code as it is right before the first change".
- **Trailers,** `:423-453`:
  - `[coupling]` with `kind`, `ahead_of_axles_m`, `height_m` and `max_angle_deg`;
  - `[brakes]` with `kind` and `max_force_n`, and `[[control]]`;
  - a hitch's keys, `:446-453`.
- **The physics,** `:215` (`min(1, 4 / N)`, ten wheels at most), `:217` and `:222`. **The forces,** `:237-241`. **The sedan's rows,** `:273-278`.
- **What the game is sent,** `:596-611`: the welcome's axles, "where, track, wheel size, single or twin"; for the instruments, "the turns of the steering wheel" (`:600`); each version goes "to the next free number in the criterion that changes what they hold".
- **Steering from a wheel,** `:372`: the road wheels follow the wheel "by the vehicle's turns".
- **An axle's cost,** `:766-769`. **The honest limits,** `:780-782`.
- **A restored snapshot,** `:792-794`: checked "for every unit, wheel and joint … every value finite … An edited file cannot put the simulation where its own code never goes."
- **Boundaries,** `:797-822`. **T-2209's criterion and evidence,** `:716-718`.

### W1, as measured

- **The procedure,** `project/reviews/T-2151/measurements/hitch_diag.rs:199-241`, `push()`:
  1. 120 ticks at rest;
  2. `set_linvel((speed, 0, 0))`;
  3. 60 ticks, each sampling `velocity_at_point(pose * (0, -com, rear_middle)) · right / speed`.

  "The other way at most" is max(−v). "Settled" is (the last index with |v| ≥ 0.01, plus 1) × DT.
- **The layouts,** `:305-307`, as axle z from the centre of mass:
  - 6 wheels: front `[-3.2]`, rear `[1.4, 2.75]`;
  - 8 wheels: front `[-3.6, -1.9]`, rear `[1.6, 2.95]`;
  - 10 wheels: front `[-3.6, -1.9]`, rear `[1.0, 2.3, 3.6]`.
- **The unit,** `hitch_spike.rs:752-777`, `rigid()`:
  - springs `[400000, 18000, 28000, 0.10]`, half track 1.02, radius 0.50;
  - body z from −4.9 to 4.6 and y from 0.4 to 3.6;
  - 6,000 kg an axle, width 2.55, centre of mass 1.5 m;
  - friction 0.8, rolling resistance 0.006, drag 5.0, lock 42.
- **The caravan,** `hitch_spike.rs:729-749`:
  - 1,300 kg, width 2.30, body z from −2.40 to 2.80 and y from 0.40 to 2.60, centre of mass 0.95;
  - one axle at z 0.20 (half track 1.05, radius 0.31, springs `[80000, 3000, 5000, 0.07]`);
  - the ball at z −3.70, 0.42 m high;
  - friction 1.0, rolling resistance 0.012, drag 2.4.
- **Results with the share 4/n** (`measurements/README.md:313-318`; `hitch-12.out:386-426`):

  | Wheels | 0.5 m/s: back, settled | 0.1 m/s: back, settled |
  |---|---|---|
  | 6 | 0.0009, 0.050 s | 0.0103, 0.033 s |
  | 8 | 0.0012, 0.067 s | 0.0012, 0.033 s |
  | 10 | 0.0006, 0.050 s | 0.0078, 0.000 s |

  The last sample at or above 1 % is at most the fourth (0.067 s). The criterion wants every sample from the sixth (0.1 s) below it.

### The baseline's tools and provenance

- **`project/reviews/T-2151/baseline/baseline.py`:**
  - `capture` (`:29`) runs `target/debug/sim-headless data/scenarios/<n>.toml --check` from `driving-simulator/` for every top-level `.toml` that `scenarios()` lists (`:24`), and exits 1 if one fails its own check (`:37`);
  - `read` (`:47`) hashes the six path columns and the faults' named fields. The state hash is not compared.
- **`added-T-2202/added.py compare`** (`:34-50`) compares a capture with both tables, 27 drives and 4. A drive in neither is "in neither table (a new drive)" and makes the exit 1 (`:39-41`).
- **`data/scenarios/`** holds 34 top-level drives today, T-2183's three among them (`district-lane-change-clean`, `-no-indicator` and `-no-mirror`). `data/scenarios/starts/` holds eight start files, which `capture` does not run.
- **A capture's provenance, as the two READMEs record it:**
  - the files under `crates/` and `data/` with `Cargo.toml` and `Cargo.lock`, hashed in `driving-simulator/` by `find crates data Cargo.toml Cargo.lock -type f | LC_ALL=C sort | xargs shasum -a 256 | shasum -a 256` (`baseline/README.md:14-18`; T-2202's 135 files, `added-T-2202/README.md:5-7`);
  - the district pack's fingerprint (`added-T-2202/README.md:7`).

## 3. The design

### 3.1 The description (`vehicle/params.rs`)

Every table keeps `#[serde(deny_unknown_fields)]`. Field names follow the spec's keys; an array of tables `[[axle]]` maps to a field `axle`.

**`VehicleParams`:**

- `name`; `class`, one of `car | van | truck | tractor_unit`;
- `body`, today's table with `front_axle_load_share`;
- `axle: Vec<Axle>`; `shape: Vec<Shape>`;
- `tyres`, as today;
- `drivetrain { scheme, max_force_n, max_power_kw, reverse_max_speed_kmh }`, where `scheme` is an enum whose one value is `automatic_v0`;
- `brakes { max_force_n, handbrake_force_n }`;
- `steering { max_angle_deg, turns_lock_to_lock, half_angle_speed_kmh, rate_deg_per_s }`;
- `aero` and `controls`, as today;
- `#[serde(default)] hitch: Vec<Hitch>`; `#[serde(default)] variant: Vec<Variant>`.

**`Axle`:** `group` (`front | rear`), `behind_first_m`, `track_m`, `steer` (0 to 1), `driven`, `tyres` (`single | twin`), `liftable`, `radius_m`, `width_m`, `stiffness_n_per_m`, `damping_compression_ns_per_m`, `damping_rebound_ns_per_m`, `travel_m`, `brake_share`, `handbrake`, and `friction: Option<f32>`, the axle's own friction if given (spec `:166-167`; the key's name is mine, flagged).

**The other tables:**

- `Shape { from_m: [f32; 3], to_m: [f32; 3] }`.
- `Hitch { kind (ball | drawbar | fifth_wheel), behind_first_axle_m, height_m, max_trailer_mass_kg, max_nose_load_kg }`.
- `Variant { key, name, steering: Option<Steering>, drivetrain: Option<Drivetrain> }`. A table that is given is whole: serde requires each of its keys.
- `TrailerParams { name, class (light_trailer | trailer | semi_trailer), body: TrailerBody, axle, shape, tyres, coupling: Coupling }`:
  - `TrailerBody` is `Body` with `nose_load_share` in place of `front_axle_load_share` (spec `:430`);
  - `Coupling { kind, ahead_of_axles_m, height_m, max_angle_deg }`;
  - a trailer has `[[shape]]` and `[tyres]` as a vehicle has, since it collides and rolls. That reads "as a vehicle's" (spec `:430-431`) and is flagged.

**Derived:**

- `wheelbase_m()`: the distance between the two groups' middles (the sedan's 2.70);
- `drive() -> Drive`: Front, Rear or All, by which groups have a driven axle; a summary for the menu;
- `with_variant(key) -> Result<VehicleParams, String>`: a copy with the variant's given tables in place of the vehicle's own, and every other field unchanged, the variant list included. An unknown key is refused by name;
- two functions of the description, in `[f32; 3]` and with no physics type: each collider's centre and half sizes, and the body box, in the unit's frame from its centre of mass. `Vehicle::new`, `outline`, `body_box` and the checks all use them.

**postcard:** no `#[serde(tag = …)]` enum anywhere, since postcard is not self-describing; the scheme is a plain enum in a flat struct. `#[serde(default)]` only matters to TOML. No `skip_serializing_if`.

**The checks.** As today, the first wrong value is named, with what was found. An entry is counted from 1: for example "axle 2: radius_m must be a positive number, found 0". The checks are two functions (round 2):

- `check_unit()`: everything below but the variants;
- `check()`: `check_unit()`; then each variant's key is unique and not empty; then `with_variant(key)?.check_unit()` for each, its message starting "variant <key>: ". `check_unit` never looks at the variant list, so a variant's check cannot recurse.

What `check_unit` refuses:

- **Not positive:**
  - every mass, length, rate and force;
  - each axle's `track_m`, `radius_m`, `width_m`, stiffness, both dampings and `travel_m`, and its `friction` when given;
  - `turns_lock_to_lock`;
  - a hitch's `height_m`, `max_trailer_mass_kg` and `max_nose_load_kg`; a coupling's `height_m` and `max_angle_deg`.

  These are written as today, so NaN and infinity fail.
- **Below zero:** today's four, and each axle's `behind_first_m`.
- **Outside 0 to 1, inclusive:** `steer` and `brake_share`, written so that NaN fails.
- **Outside 0 to 1, exclusive:** `front_axle_load_share` and `nose_load_share`.
- **Places along the unit:**
  - the first axle's `behind_first_m` is 0;
  - each later axle stands strictly behind the one before;
  - a hitch's `behind_first_axle_m` and a coupling's `ahead_of_axles_m` are above 0 (spec `:197-198`).
- **Groups** (spec `:168-171`): a vehicle has a front group and a rear group, with no front axle behind a rear one; a trailer has one group, rear.
- **Brake shares** that do not sum to 1 within 0.001. The spec, `:196`, gives no tolerance; flagged.
- **No steered axle or no driven axle** on a vehicle (spec `:196-197`).
- **More than ten wheels,** that is five axles (spec `:215`, `:780-781`). Fewer than two axles on a vehicle, or than one on a trailer.
- **Shapes** (round 2):
  - no `[[shape]]` at all;
  - a coordinate that is not a finite number: "shape 2: to_m[1] must be a finite number, found inf". TOML writes `inf` and `nan`;
  - a corner not beyond the other: "shape 1: to_m[2] must be greater than from_m[2], found -2.35 and -2.35";
  - a size that overflows: "shape 1: its size along z, to_m[2] − from_m[2], is not a finite number";
  - a collider's or the body box's centre or half size that is not finite, computed by the same functions `Vehicle::new` uses: "shape 1: its box is not a finite size or place".
- **Today's checks, kept:** the lock below 60; the centre of mass between floor and roof; each axle's radius not above it; the flash rate; release below arm below lock.
- **Added checks, flagged.** The spec names none of these. Each refuses a file the simulation could not mean, and any of them goes if the reviewer says so:
  1. more than ten wheels, which the spec states as a limit but not as a check;
  2. a handbrake force above 0 with no axle that has a handbrake;
  3. a trailer axle that steers or is driven;
  4. a coupling's `max_angle_deg` of 180 or more.

**The unit's frame for the shapes (a reading, flagged).**

- The spec's sedan shape is `[-0.90, 0.15, -2.35]` to `[0.90, 1.45, 2.35]` (`:131-132`), "the body of today" (`:130`), whose box is "Centred between the axles" (`mod.rs:397`).
- Only one frame makes those numbers today's box: x from the centre line, y up from the ground, z backwards from the point midway between the two groups' middles.
- A trailer's point is its group's middle, from which `ahead_of_axles_m` is measured (spec `:434`).
- The page states the frame.

**The outline (a reading, flagged).** The spec says "the rectangle of the body's length and width, placed as the first shape is" (`:175-176`). The plan reads it as:

- centred on the first shape's centre line;
- its front edge at the first shape's front;
- its height from `[body]`.

For the sedan it is today's box to the bit (3.2, item 9).

**What a file holds now, and what waits.** With `deny_unknown_fields`, a section this version does not read is refused by name until its criterion lands. The page and the tests say "the sections this version reads", never the complete form (round 2).

| In a vehicle's file | Here | Later |
|---|---|---|
| `name`, `class` | read and checked; nothing reads the class yet | rules by class: T-2214, T-2222 |
| `[body]`, `[tyres]`, `[aero]`, `[controls]` | read, checked and used as today | — |
| `[[axle]]` | every key read and checked; each used but `tyres` and `liftable` | twin tyres drawn: T-2209; lifting an axle: T-2212 |
| `[[shape]]` | read and checked; the colliders and the outline | — |
| `[drivetrain]` | `automatic_v0` only, with today's three numbers | other schemes and the drivetrain's state: T-2204, T-2207, T-2208 |
| `[brakes]` | read, and shared by axle | — |
| `[steering]` | read and checked; nothing reads `turns_lock_to_lock` | steering from a real wheel: T-2152 (spec `:372`); the turns in the welcome for the instruments (spec `:600`): no task names it (9.3) |
| `[[hitch]]` | read and checked | towing: T-2211 |
| `[[variant]]` | read and checked; `with_variant` | the key in `SimConfig`, the first variant as the default, the catalogue's listing: T-2215 |
| `[cab]` | refused as an unknown field | T-2222 |
| `[[draw]]` | refused as an unknown field | T-2209 |

| In a trailer's file | Here | Later |
|---|---|---|
| `name`, `class`, `[body]` with `nose_load_share`, `[[axle]]`, `[[shape]]`, `[tyres]`, `[coupling]` | read and checked, in tests | a trailer in the configuration, the joint: T-2211 |
| `[brakes]` (`kind`, `max_force_n`), `[[control]]` | refused as unknown fields | T-2211, T-2212 |
| files under `data/trailers/` | none | T-2213 |

Until T-2215, a drive is given the file's own `[steering]` and `[drivetrain]`. No file under `data/vehicles/` has a variant (the sedan has none), so no drive is affected. A file with variants shipped before T-2215 would drive its own tables, not its first variant's (section 8).

### 3.2 The unit (`vehicle/mod.rs`): general formulas that reduce to today's for the sedan

The bar is the spec's own (`:199-206`): for two groups of one axle each and four wheels, every value is computed by the same expressions in the same order as at the base.

**Notation:** s is `front_axle_load_share`; F and R are the front and rear groups; b is an axle's `behind_first_m`.

1. **Group middles:** mF and mR, each the plain sum of its group's b divided by its count. The sum is a loop from the first element, not `Iterator::sum`, whose neutral element is −0.0 in recent Rust. For the sedan: 0.0 / 1.0 = 0.0 and 2.70 / 1.0 = 2.70, both exact.
2. **L = mR − mF.** For the sedan, 2.70 − 0.0 = 2.70: the same f32 as today's `wheelbase_m`.
3. **To the groups:** `to_front = L * (1.0 - s)` and `to_rear = L * s`, as today's `mod.rs:410`.
4. **An axle's z from the centre of mass:** `-to_front + (b - mF)` in F, and `to_rear + (b - mR)` in R. For the sedan the bracket is +0.0, and x + 0.0 = x for x ≠ 0, so the result is today's (`mod.rs:439`).
5. **The frame's origin:** `z_o = (to_rear - to_front) / 2.0`, today's box centre (`mod.rs:398`).
6. **Each axle's load:** `group_share / n_group as f32`; for the sedan, x / 1.0 = x. Then, in today's order (`mod.rs:432-455`):
   - `static_load`, `sag` and `static_length`;
   - `half_track = axle.track_m / 2.0`, and the hard point `(±half_track, -com + axle.radius_m + static_length, z)`;
   - the tuning and `rest_length`.
7. **The tuning's three new readings:**
   - `side_friction_stiffness = (4.0 / wheels as f32).min(1.0)`; 4.0 / 4.0 = 1.0 for the sedan, today's `:447`;
   - `friction_slip = axle.friction.unwrap_or(params.tyres.friction)`, today's `:448` for the sedan;
   - `max_suspension_force = mass * G`, as `:450`. The hitch load is T-2211's.
8. **The inertia:** unchanged, from `[body]` (`mod.rs:92-96`), in a function the test can call.
9. **The body box:**
   - box_height = height − clearance;
   - the centre is `(cx0, clearance + box_height / 2.0 - com, z_o + (shape0.from_m[2] + length / 2.0))`, with `cx0 = shape0.from_m[0] + (shape0.to_m[0] - shape0.from_m[0]) / 2.0`;
   - the half sizes are today's.

   For the sedan: cx0 = −0.9 + 1.8 / 2 = +0.0. The z bracket is −2.35 + f32(4.70) / 2 = +0.0, since 2·f32(2.35) = f32(4.70). The y term is today's.
10. **The colliders:** one cuboid per shape.
    - Half sizes: `(to - from) / 2.0` on each axis.
    - Centre: `(from.x + half.x, from.y + (to.y - from.y) / 2.0 - com, z_o + (from.z + half.z))`.
    - For the sedan's one shape: half.x = f32(1.80) / 2, since 2·f32(0.9) = f32(1.80); half.y = (1.45 − 0.15) / 2; half.z = f32(4.70) / 2; the centre is (+0.0, today's y, z_o).
    - The first goes in by `physics.insert(rigid_body, collider)`, as today. Any further one goes in by `physics.insert_collider(collider, Some(chassis))`, the same insertion path (Rapier's `physics_world.rs:214-224` and `:310-320`), with density 0 and friction 0.5.
11. **The wheels:** for each axle in file order, left then right. For the sedan: front left, front right, rear left, rear right.
12. **The forces** (`apply_input`), in today's order (spec `:237-241`):
    - `driven_count = (2 * driven_axles) as f32`: 2.0 for the sedan (`:301-304`);
    - `rolling = crr * mass * G / wheels as f32`: the sedan's `/ 4.0` (`:284`);
    - **each axle's brake:** `(service * axle.brake_share + hb) / 2.0`. hb is `handbrake_force_n / n_handbrake_axles as f32` when the handbrake is pulled on an axle that has one, and 0.0 otherwise (spec `:239-240`; flagged). For the sedan:
      - the front gives `(service * 0.70 + 0.0) / 2.0`, today's `:282`, since service ≥ 0 and x + 0.0 = x;
      - the rear gives `(service * 0.30 + hb) / 2.0`, today's `:283`, since f32(0.30) = 1.0f32 − f32(0.70) exactly (Sterbenz; 5033165·2⁻²⁴), and hb is 3000.0 / 1.0 or 0.0;
    - each wheel's brake, `(axle_brake + rolling + lock) * DT` (`:321`); the engine force, `direction * traction / driven_count` on driven wheels (`:313-317`);
    - **each wheel's angle:** `wheel_angle(self.steering, axle.steer)`, which is `if share == 0.0 { 0.0 } else { -(steering * share) }`. A share of 1.0 gives today's `-self.steering` exactly. A wheel that does not steer gets a literal 0.0, never `-(s * 0.0)`, which can be −0.0;
    - traction, the selector and the steering target stay unchanged (`:226-299`).
13. **The view (changed in round 2):** `view(&self, params, physics)`, as `outline` already is (`mod.rs:347`), with `wheels: Vec<WheelView>`. Each wheel's steer is `if axle.steer == 0.0 { 0.0 } else { self.steering * axle.steer }`.
    - The view reads no field a restored state could hold unchecked. `self.steering` is checked (`mod.rs:178-185`), and the share comes from the checked description.
    - For the sedan it is today's `:365` to the bit, signed zero included: x × 1.0 = x for every finite x.
    - So `lib.rs:405` becomes `let view = vehicle.view(&config.vehicle, physics);`, and `lib.rs:483` becomes `self.state.vehicle.view(&self.state.config.vehicle, &self.state.physics)`. T-2101, whose file it is, is approved, and the brief names the view as mine.
14. **The restored car's check (changed in round 2),** which is spec `:792-794` for one unit:
    - the wheel count is 2 × the axles: "the car has {n} wheels, not {2 × axles}";
    - each wheel is compared with its axle's spring, radius and tuning, as `:158-177` does now;
    - after `self.steering` is found finite and within the lock (`:178-185`), **each wheel's angle must be the one `apply_input` gives it**: `wheel.steering == wheel_angle(self.steering, axle.steer)`, or the state is refused with "wheel {n}: steering angle {x} rad, not the {y} rad its axle's share of the steering gives".
    - `==` handles the legitimate zero. A new car's wheels hold +0.0 (Rapier `:195`), while `-(0.0 * 1.0)` is −0.0, and the two are equal. NaN equals nothing, so it is refused.
    - The car's own code writes exactly this angle on every tick (`:305-324`), so no state of a run is refused.
15. **The outline:** four corners, from the body box of item 9 (`mod.rs:347-354`, unchanged).
16. **Rays:** still `exclude_rigid_body(self.chassis)` (`mod.rs:333`). Leaving out the combination is T-2211's.

The proof is in two layers. `wheel_tests.rs` re-computes the sedan's values with today's expressions, copied from the base, and compares bits (section 5). Then the baseline compare (4.2).

### 3.3 Formats

- **Snapshot: 8 → 9.** The state holds `SimConfig`, which holds `VehicleParams` (`lib.rs:66-78`, `:122-125`), whose layout changes.
  - 8 is T-2183's, read at `snapshot.rs:17`. The notes of 02:32Z give me 9.
  - I read it again before the edit. If it is still 8, mine is 9. At any other number I take the next free one and tell awsmdb-0f.
  - My words follow T-2183's in the history: at `:16`, "…, T-2183)." becomes "…, T-2183; 9 the description of a unit with any number of axles, T-2203).".
  - **These two lines are gated (round 2).** `snapshot.rs` is in the code of T-2183, in review now (`project/tasks/T-2183.md:6`, `:23`). So the two lines are made in step 15, together with the sim-core page's sentence. The condition: T-2183 is approved by then, or the build turn's notes carry awsmdb-0f's word for them.
  - **Waiting costs no test.** No test names the number: a search of `driving-simulator/` for `FORMAT_VERSION` and "reads format" finds the constant's own uses and one test, which adds 1 to it (`snapshot.rs:178`). No snapshot, replay or checkpoint file is stored in the repository. Every test passes with 8 or with 9.
- **Protocol: 10 → 11.** `VehicleInfo` and `StateUpdate` change. One phrase joins the history (`codec.rs:8-15`).
- **Replay: stays 6. Checkpoint: stays `DCHK` 3.** Neither's own fields change. Their key frames and simulation are snapshot bytes, which carry format 9. This was flagged in round 1, and the reviewer found it consistent with their unchanged layouts.
- **Old recordings:** every replay, checkpoint and snapshot made before is refused. The build id changes (`snapshot.rs:19-28`), and an old snapshot says 8. The handoff and the pages say so.

### 3.4 Protocol, server, bridge and game

**sim-protocol `lib.rs`:**

- `VehicleInfo { name, body_center, body_half_extents, axles: Vec<AxleInfo> }`, with `AxleInfo { wheel_radius, wheel_width }` deriving `PartialEq`;
- `StateUpdate.wheels: Vec<WheelState>`;
- the doc's wheel order becomes "axle by axle from the front, left then right";
- `PROTOCOL_VERSION = 11`.

The welcome's other axle facts (where, track, single or twin; spec `:598-599`) are T-2209's drawing. Every state already carries each wheel's centre.

**sim-server:**

- `convert.rs:172-177` maps the list;
- `convert.rs:320-329` gives each axle's wheel size;
- `host.rs:304-312`: the size key becomes `(body_center, body_half_extents, axles)`. A replay or checkpoint of a unit with other axles, or with the same count and any axle's size changed, is refused as "other dimensions".

**godot-bridge `lib.rs`** (T-2100's, in review; T-2101's, approved). My lines are additions or replacements of my own, kept apart from T-2100's and T-2101's and named in the handoff (02:28Z). Before the first edit I compare the file with its reviewed copy (step 2). The lines:

- `:395`: the doc's wheel order, false for more axles.
- `:434-446`: `wheel_radius()` and `wheel_width()` keep their names and take no argument, now giving the first axle's (defaults 0.3 and 0.2). Only their bodies change, and `menu.gd:489` and `:504` stay true.
- A new `#[func] fn wheel_sizes() -> PackedVector2Array` after `:446`: one (radius, width) per wheel in the state's order, so each axle's size comes twice.
- `vehicle_files`, `:924-930` (round 2):
  - one added line after `Ok(params) => {` (`:924`): `let (wheelbase_m, drive) = (params.wheelbase_m(), params.drive());`, taken before `:926` moves the name;
  - `:928` then sets `wheelbase_m`, `:929` reads `params.drivetrain.max_power_kw`, and `:930` matches `drive`;
  - `:926` stays as it is.

**`game/car_model.gd`** (in no task's code; the brief names the drawing of wheels as mine). It must keep working with `main.gd` as it is until `main.gd`'s step lands:

- `build(body_center, body_half, wheel_radius, wheel_width, wheel_sizes: PackedVector2Array = PackedVector2Array())`;
- with no sizes it builds four wheels of `wheel_radius` by `wheel_width`. That is today's model, from today's four-argument call (`main.gd:269`), driven by today's `for i in 4:`;
- with sizes it builds one wheel per entry, each with its own radius and width;
- the drawn bottom keeps `0.85 * wheel_radius`, the first axle's, so the sedan is drawn as today either way;
- a new `wheel_count()`; the header comment no longer says "four wheels".

**`game/main.gd`: three exact one-line replacements, found by their text, made together as the LAST step of the game's part.** awsmdb-0f's word of 02:33Z: "T-2203's three replacements (a, b, c): agreed. T-2203's builder makes them, found by their text, as the last step of its game part. Its handoff names them as lines in files of T-2100 and T-2101. None touches the glide clock (main.gd:308-313); c only changes how many wheels the loop sets."

- (a) `:265`, one tab: `var size := [sim.body_center(), sim.body_half_extents(), sim.wheel_radius(), sim.wheel_width()]` becomes `var size := [sim.body_center(), sim.body_half_extents(), sim.wheel_radius(), sim.wheel_width(), sim.wheel_sizes()]`. A vehicle with other wheels gets a new model; Godot compares the packed array inside the array by value.
- (b) `:269`, one tab: `model.build(size[0], size[1], size[2], size[3])` becomes `model.build(size[0], size[1], size[2], size[3], size[4])`.
- (c) `:315`, two tabs: `for i in 4:` becomes `for i in _car.wheel_count():`.
- Before the handoff I compare `main.gd` and the bridge's `lib.rs` with the reviewed copies. Every difference is one of my lines here or another task's, and the handoff says which.
- If the build turn's notes withdraw the word, I do everything else, then write QUESTION.md at this step and stop with no handoff. No fallback is planned (02:28Z).

**`game/tests/menu.gd`: one exact one-line replacement, mine by the word of 02:21Z,** made in the same change as the new `sedan.toml`:

- it is found by its text, `["drive = \"front\"", "drive = \"rear\""]]:` (`:422` today);
- it becomes `["driven = true", "driven = swap"], ["driven = false", "driven = true"], ["driven = swap", "driven = false"]]:`;
- **why:** the new sedan has no `drive` key, so part F's own check that each replacement changes the text (`:423-425`) would fail.
  - The new sedan holds exactly one `driven = true` and one `driven = false`, written with one space each side, so the three steps swap them. The test vehicle then drives its rear wheels, as part F's detail expects.
  - `radius_m = 0.32` stands on both axles, so `:421`'s replacement changes both, and `wheel_radius()`, the first axle's, gives 0.34 (`:489`).
- Before relying on that, I read part F again as T-2150 left it. The handoff names the line and its reason.

**A new game check without a screen: `game/tests/wheels.tscn` and `wheels.gd`** (round 2). They are mine, new files under `driving-simulator/`:

- shaped like `drawing.tscn` and `drawing.gd`: one node with the script, which instantiates `main.tscn` and runs after it (`process_priority = 100`);
- it sets `_main.vehicle_file` (`main.gd:111`) to `crates/sim-core/tests/vehicles/three-axle.toml`, whose three axles have three wheel sizes, starts "free" and drives off with some throttle and steer;
- every frame after the first state:
  - `_car.wheel_count()` is 6, and each tyre's radius and width are its axle's numbers from the file;
  - each wheel's pivot is at `sim.wheel_center(i)` and turned by `-sim.wheel_steer(i)`, and its spinner by `-sim.wheel_spin(i)`, for i from 0 to 5;
- after two seconds, wheels 4 and 5 have spun and moved from where they were built, so main's loop reached them; and wheel 2's angle is 0.7 of wheel 0's;
- then the sedan (`DEFAULT_VEHICLE_FILE`, `main.gd:19`): four wheels of 0.32 by 0.21, all four moving. Then the three-axle file again: six wheels again;
- it prints `WHEELS OK …` or `WHEELS FAIL …` and exits 0 or 1. The command: `./run.sh --headless --log-file "$PWD/local/logs/wheels.log" res://tests/wheels.tscn --quit-after 2400`.
- The vehicles page documents it with its command, as `docs/architecture.md:113-115` documents the traffic checks, which are not in the README's list (`README.md:109-158`). The README is not edited: this run lets me correct only false sentences there, and its list claims no completeness.
- T-2209's check (spec `:716-718`) stays its own: parts, twin tyres and lamps drawn from the description.

### 3.5 What the player sees; menus and settings

This criterion adds no menu and no setting, and the handoff says so (the owner's reminder of 2026-12-07). What the player sees:

- the sedan as before, with its four wheels;
- a vehicle file with more axles, put in `data/vehicles/`, listed with its numbers and drawn with all its wheels, each at its own size.

**What still has no screen:**

- choosing a variant (T-2215);
- choosing a trailer (T-2215);
- a unit's own controls (T-2212, and the controls page T-2231);
- the class, which the rules will read (T-2214, T-2222).

## 4. Order of work in the BUILD stage

Every command runs through `nix develop --command …` from the root, one per call, and never longer than nine minutes; a narrower one otherwise.

1. **Wait for the word.** HOLD-BUILD: "the build waits until T-2150 is APPROVED by the coordinating session (not only handed off: its files stay untouched until then)".
   - I check `project/tasks/T-2150.md`.
   - Before the first edit I tell awsmdb-0f "T-2203 starts now", as HOLD-BUILD asks.
   - I did not create HOLD-BUILD, so I delete it only if the build turn tells me to.
2. **Read the shared files as they are then.**
   - The statuses of T-2100 and T-2183, and T-2183's handoff if it has one.
   - `git diff` on the bridge's `lib.rs`, `main.gd`, `crates/sim-core/src/lib.rs`, `snapshot.rs` and `menu.gd`, to place my replacements away from other hunks.
   - `main.gd` and the bridge against their reviewed copies, with `t2203.py lines` (4.2), since `git diff --no-index` asked for approval in this session. Every line that differs before my first edit is then known to be another task's.
3. **The provenance and the baseline, before any edit** (4.2, B1 to B8). Anything unexplained stops me here, before any edit, with a report.
4. **Tests first, failing** (section 5). They are written against the new API, so each crate's tests fail, to compile at first. I log that.
5. **`params.rs`, the new `sedan.toml` and the menu check's one line,** in one change. I read part F again first. Then `params_tests.rs` passes.
6. **`vehicle/mod.rs`.** Then `wheel_tests.rs`, the module's own tests and `tests/axles.rs` pass.
7. **sim-core's other files:**
   - `lib.rs`:
     - one added line, `pub use vehicle::TrailerParams;`, just above `pub use vehicle::{` (`:47`), by an exact replacement of that one line with itself and mine. rustfmt orders a plain path ahead of a braced list, and `cargo fmt --check` confirms it. A trailer's description is used by no code of the crate yet, so without the export clippy's `dead_code` fails under `-D warnings`;
     - the two view lines, `:405` and `:483` (3.2, item 13);
   - the existing tests that read the old keys.
   - `snapshot.rs` waits for step 15 (3.3).
8. **sim-protocol:** `lib.rs` (the types, the doc, the tests), `codec.rs` (11), and `timeline.rs`'s test helper.
9. **sim-server:** `convert.rs` and `host.rs`; `tests/server.rs:123` and `tests/replay.rs:298`; the new `tests/axles.rs`.
10. **godot-bridge:** the lines of 3.4.
11. **`car_model.gd` and the new wheels check.** The check fails at its six-wheel step, since `main.gd` still builds four. I log that as its failing first.
12. **Checks, with `main.gd` untouched:**
    - `cargo fmt --check`;
    - `cargo clippy --all-targets -- -D warnings` on sim-core, sim-protocol, sim-server and godot-bridge;
    - `cargo test` for sim-core, sim-protocol and sim-server, by crate, or by test file if a crate runs past nine minutes. They include every recorded drive through `sim-headless --check`, the texts test and the provenance test;
    - the game's checks without a screen:
      - the eleven of `README.md:114-151`: the menu check goes through its new line, and the sedan through the compatible model. The menu check's command is a chain (`README.md:151`), so I run its parts one per call: the folder, then the run directory, then `run.sh` with that directory;
      - the traffic check of `docs/architecture.md:113-115`, whose step B2 at 120 frames a second is a known defect of another task.
13. **The axle's cost** (4.1).
14. **The pages,** the vehicles page and the messages page, then `track docs touch T-2203 tech <page>` for each, then the docs lint. The sim-core page's sentence waits for step 15.
15. **The gated last steps,** each made by exact replacement, found by its text:
    - (a) **`main.gd`'s three lines** (3.4), by awsmdb-0f's word of 02:33Z;
    - (b) **`snapshot.rs`'s two lines and the sim-core page's sentence** (3.3, 6). The condition: T-2183 is approved by then (its task file says so), or the build turn's notes carry awsmdb-0f's word for these three lines. The page then gets `track docs touch T-2203 tech docs/driving-simulator/sim-core/README.md` and the docs lint.

    If a condition fails, or the build turn's notes withdraw the word for (a):
    - I run the baseline compare on what is built;
    - I write QUESTION.md and stop with no handoff;
    - I never make the edit on my own. I never hand off a vehicle whose wheels past the fourth stand still, nor a snapshot whose layout changed under its old number.
16. **After the last change:**
    - every game check without a screen again, the wheels check among them, which now passes;
    - pictures through the guarded script, at most three runs. Exit 3 means the owner is at the machine: no picture is taken or claimed. I look at the sedan's four wheels and at every changed picture.
17. **The baseline and the provenance, after the last edit** (4.2, A1 to A7). Any difference blocks the handoff.
18. **Evidence and handoff:**
    - `track set T-2203 links.code=… links.tests=…`, with paths only; `track tick` only with evidence; `track check --no-git`;
    - then the three-part handoff. It names:
      - every line I changed or added in `main.gd` and in the bridge's `lib.rs`, from the comparison with the reviewed copies, with the word that allowed each;
      - the menu check's line and its reason;
      - the snapshot's and the protocol's new numbers, and that recordings made before are refused;
      - the module boundaries kept: the description and the unit stay in `vehicle/`; the view and the protocol carry lists; no new module, crate or dependency;
      - the baseline's provenance and results, with T-2183's three drives named, and every file outside my list that changed between the manifests;
      - what an axle costs, and how it was measured;
      - that no menu or setting was added, and what still has no screen (3.5);
      - that it was built by Claude Opus 5.5, with Codex gpt-6-astra as reviewer.

### 4.1 What an axle costs, and how it is measured

`tests/axles.rs` gets one `#[ignore]`d test, `an_axle_costs`, which does not run in the suite. It builds units of two to five axles, alike but for the axles, from one generator.

- **Time:** `Sim::step` over 3,000 ticks, five runs each, in a release build, driving free on the training ground. That is a whole tick, not the vehicle alone as H11 timed. It prints microseconds a tick, and microseconds per axle by least squares.
- **Size:** the snapshot's bytes for each count, exact. The difference per axle is the controller's two wheels plus the axle's description in the configuration.
- **Command:** `cargo test --release --manifest-path driving-simulator/Cargo.toml -p sim-core --test axles an_axle_costs -- --ignored --nocapture`.
- **Recorded:** on the vehicles page, with the machine, the OS and the date, as T-2202 recorded the input's sizes (`sim-vehicles/README.md:169-173`).
- These are this build's own numbers. H11's 0.15 µs and 396 bytes (spec `:766-769`) measured another scope, and are quoted only as that.

### 4.2 The baseline gate

**The tool:** one script of mine in the scratch directory, `t2203.py`. It runs with `python3 -B`, so no cache is written beside any file of the repository, and writes only into the scratch directory. Its commands:

- `manifest <out>`: in `driving-simulator/`, every file that `find crates data Cargo.toml Cargo.lock -type f` lists, sorted bytewise, each written as a line the way `shasum -a 256` writes it. It prints the count and the first 16 hex digits of those lines' sha256: the figure of `baseline/README.md:14-18` and `added-T-2202/README.md:5-7`, made one command per call;
- `pack <out>`: the sha256 of `local/worlds/district.network`, read only;
- `build-id <out>`: the string `sim-core/<version>+<16 hex>`, found in `target/debug/sim-headless` (`snapshot.rs:23-28`, `build.rs:32`);
- `drives <before> <after>`: each drive's ticks, path hash, fault count and fault hash, read by `baseline.py`'s own `read()` (`:47`), must be the same in both captures, with every drive on both sides; exit 1 otherwise. It also lists the drives whose other printed lines differ, beyond the `# final_tick` line that holds the state hash;
- `lines <a> <b>`: a unified diff of two files.

**Before the first edit (step 3):**

- B1. `t2203.py manifest manifest-before-1.txt`.
- B2. I read the versions again (the snapshot's 8 at `snapshot.rs:17`, the protocol's 10, the replay's 6) and count the drives (34).
- B3. `cargo build --manifest-path driving-simulator/Cargo.toml -p sim-server -p district-gen`.
- B4. The district pack:
  - if `local/worlds/district.network` is missing, I generate it with the command of `baseline/README.md:24`;
  - an existing pack is not generated again, since nothing under `local/` is deleted or overwritten;
  - then `t2203.py pack pack-before.txt`.

  The tables were taken on the pack with fingerprint `c8d40bfd0edbb880` (`baseline/README.md:17-18`, `added-T-2202/README.md:7`). Another pack would show at B8 as differences on the district's drives.
- B5. `t2203.py build-id build-before.txt`.
- B6. `python3 -B project/reviews/T-2151/baseline/baseline.py capture <scratch>/baseline-before`: every drive's own `--check` passes.
- B7. `t2203.py manifest manifest-before-2.txt`: the same as B1, or a file changed during the capture and B6 is taken again.
- B8. `python3 -B project/reviews/T-2151/baseline/added-T-2202/added.py compare <scratch>/baseline-before`, its output kept whole as `added-before.txt`.
  - Each line must be explained, one by one: T-2183's three new drives by name (`project/tasks/T-2183.md:31-33`), or a difference T-2183's records state for its two route drives (`:34-35`).
  - Any other line stops me before the first edit.

**After the last edit (step 17):**

- A1. Rebuild sim-server; `t2203.py build-id build-after.txt`. The id is new, since the sources changed.
- A2. `t2203.py manifest manifest-after-1.txt`.
- A3. `baseline.py capture <scratch>/baseline-after`: every drive's own `--check` passes.
- A4. `t2203.py manifest manifest-after-2.txt`: the same as A2, or A3 is taken again.
- A5. `added.py compare <scratch>/baseline-after`, kept as `added-after.txt`: line for line the same as `added-before.txt`.
- A6. `t2203.py drives baseline-before baseline-after`: all 34 drives have the same path and the same faults.
- A7. `t2203.py pack pack-after.txt`: the pack is unchanged. B1's manifest compared with A2's: every changed file is on my list (section 7), or the handoff names it and whose it is.

**What blocks the handoff:**

- any difference A6 reports, whoever caused it;
- an `added.py` line that was not there before;
- a changed pack.

A "before" cannot be taken again after my first edit, since AGENTS.md forbids a stash or a worktree. So if another lane changed a file the drives read between B6 and A3, and A6 finds a difference, it is not explained away: I write QUESTION.md with the drives, the diagnostics and the other lane's changed files, and stop. No drive is recorded again to make a compare pass.

## 5. Tests, written failing first

### New files

**`crates/sim-core/src/vehicle/params_tests.rs`** (`#[cfg(test)] mod params_tests;` in `mod.rs`, like `street_tests.rs`):

- **`the_sedan_file_parses_in_the_new_shape`:**
  - class car; two axles, the front steered (1.0) and driven, the rear with the handbrake;
  - brake shares 0.70 and 0.30; one shape; scheme `automatic_v0`;
  - `wheelbase_m()` = 2.70 and `drive()` = Front; no hitch, no variant.
- **`each_wrong_value_is_refused_by_its_name_and_value`:** a table of edits to the sedan's text, each with the words its refusal must hold (the key or entry, and the value found):
  - the rear axle removed; an unknown group word; shares summing to 0.9;
  - no driven axle; no steered axle; axles out of order; the first axle not at 0; six axles, 12 wheels;
  - `steer = 1.5`; `steer = nan`;
  - no shape; a shape with `to_m[2] = inf`; a shape with `from_m[0] = nan`; a shape with no depth; a shape from −3e38 to 3e38 along z;
  - a radius above the centre of mass; an unknown class word;
  - an unknown key, `wheelbase_m` at the top; `[cab]`, a later section;
  - a hitch at 0;
  - a variant key named twice; an empty variant key; a variant whose lock is 70, refused as "variant <key>: steering.max_angle_deg must be below 60, found 70";
  - a handbrake force with no handbrake axle;
  - a trailer's coupling at 0; a trailer's axle driven; a trailer with a front group; a trailer's `[brakes]`, a later section.
- **`a_variant_replaces_its_whole_tables_and_nothing_else`** (round 2): the sedan's text with one variant that gives `[steering]` only and one that gives `[drivetrain]` only.
  - `with_variant` of each equals the sedan with that one table replaced, every other field unchanged, the variant list included.
  - An unknown key is refused by name.
- **`the_sedan_with_its_ball_and_the_caravan_with_its_coupling_as_measured_are_accepted`.** Both are written in the test, not under `data/`; trailer files are T-2213's.
  - **The sedan:** its text plus `[[hitch]]` with `kind = "ball"`, `behind_first_axle_m = 3.75` (2.70 + 1.05) and `height_m = 0.42`. The two limits are the test's own.
  - **The caravan, as measured:**
    - class `trailer`, 1,300 kg, length 5.20, width 2.30, height 2.60, clearance 0.40, centre of mass 0.95;
    - `nose_load_share` 0.20 / 3.90;
    - one rear axle at 0: track 2.10, radius 0.31, springs 80000, 3000, 5000 and 0.07, `brake_share` 1.0, no steer, not driven;
    - its shape from z −2.60 to 2.60, from the axle;
    - `[coupling]` with `kind = "ball"`, `ahead_of_axles_m = 3.90` and `height_m = 0.42`;
    - friction 1.0, rolling resistance 0.012;
    - the tyre width (0.185) and `max_angle_deg` are the test's own.
- **The existing tests of `params.rs`** (`:241-264`) move here with the new keys; `front_share` becomes the axle's `brake_share`.

**`crates/sim-core/src/vehicle/wheel_tests.rs`** (a child of `vehicle`, so it reaches the controller and the chassis):

- **`the_sedans_numbers_are_todays_to_the_bit`.** Today's expressions are copied from the base (`mod.rs:90-96`, `:282-284`, `:301-323`, `:365`, `:390-457`) and fed from the new sedan. It compares `to_bits()` of:
  - the body box, the inertia, the collider's half sizes and translation, the outline;
  - each wheel's hard point, rest length, radius and tuning;
  - each wheel's engine force, brake and angle, and the view's steer, in ten situations:
    1. P at rest;
    2. D, throttle 0.6 at 10 m/s;
    3. D, throttle 1.0 at 0.5 m/s;
    4. D, brake 0.4 at 10 m/s;
    5. R, throttle at −3 m/s;
    6. R, past its limit at −6 m/s;
    7. N with the handbrake at 2 m/s;
    8. N with the handbrake and full brake;
    9. full right lock after 30 ticks;
    10. straight ahead from rest, where the angle is zero.
- **`a_unit_takes_each_axles_own_numbers`** (round 2), on the three-axle file:
  - six wheels; each wheel's radius is its axle's; each hard point at its axle's half track and at the z of 3.2, items 4 and 6; each static load its group's share over its axles;
  - `friction_slip` 0.9 on the twin axle's wheels and the file's own on the others; `side_friction_stiffness` 4/6 on all;
  - two colliders on the chassis, with the half sizes and centres of 3.2, item 10;
  - the outline's corners by the reading: the front edge at the first shape's front, centred on its centre line;
  - after steering ticks: wheels 0 and 1 hold −s, wheels 2 and 3 −(s × 0.7), wheels 4 and 5 0.0; the view's steer is s, s × 0.7 and 0.0;
  - the engine force on the driven axle's wheels only, with `driven_count` 2; each axle's brake by its share; the handbrake only on the axle that has it.
  - Also a generated unit whose first shape is off the centre line (x from −0.8 to 1.0): its outline is centred at x = 0.1.
- **`units_on_six_eight_and_ten_wheels_settle_when_pushed_sideways`.** This is W1 through the real code: `Vehicle::new`, then each tick `apply_input`, `update` and `physics.step`, on the flat ground of `world::new_physics()`.
  - **The units:** W1's layouts with `rigid()`'s numbers, written as vehicle files by a generator in the test:
    - `behind_first_m` is z minus the first axle's z;
    - `front_axle_load_share` is zR / L;
    - the shape is moved into the unit's frame;
    - the first axle is steered and one rear axle driven, to pass the checks. In N nothing drives.
  - **The steps:**
    1. One tick with the brake and N pressed.
    2. 120 ticks at rest.
    3. All wheels touch the ground, and pitch and roll are below 0.002 rad. This mark is mine, set now.
    4. Each wheel's share is 4/N.
    5. A push to (0.5 or 0.1, 0, 0) m/s, then 60 ticks, each sampled at the ground under the rear group's middle as `push()` does.
  - **The marks, the criterion's:**
    - max(−v) ≤ 0.02;
    - |v| < 0.01 for every sample from the sixth on. The sixth is taken after tick 6, which is 0.1 s (round 2: round 1's seventh sample was 0.117 s).
  - **If the real code misses a mark:** the measurement ran on the spike's rig, not on `Vehicle::new`. So I first compare the generated unit with `rigid()` number by number. If the code is what misses, I stop and write QUESTION.md with the samples. The marks are the criterion's and not mine to loosen.
- **The module's own test of damaged cars** (`mod.rs:511-545`) gains, in its table (round 2):
  - a front wheel turned 0.3 rad while the steering is 0;
  - a rear wheel turned 0.1 rad;
  - a wheel whose angle is NaN;
  - on the three-axle unit after steering, a wheel of the 0.7 axle given the whole angle.

  Each must be refused. A new car, and the three-axle unit after steering, are accepted.

**`crates/sim-core/tests/vehicles/three-axle.toml`.** A test folder, never `data/vehicles/`; it holds the sections this version reads.

- A twin-steer six-wheeler: a front group of two axles, the first steered by 1.0 and the second by 0.7; a rear group of one driven axle with twin tyres, its own `friction = 0.9` and the handbrake.
- Three different wheel sizes, one per axle, for example 0.48 × 0.30, 0.46 × 0.28 and 0.50 × 0.32.
- Two shapes: a cab as the first, shorter than the body and at its front; a box behind it.
- A header in the provenance test's format, saying its numbers are the test's own and copy no vehicle.

**`crates/sim-core/tests/axles.rs`:**

- **`a_three_axle_vehicle_file_drives_with_no_change_to_the_code`.** It builds a `Sim` from `SimConfig { vehicle, ..common::sedan() }` with the file's vehicle (round 2: `config()` needs an exercise's text). Then:
  1. six wheels in the view, all on the ground after a second in P, standing (|v| < 0.01 m/s);
  2. D with the brake;
  3. full throttle for 10 s: above 20 km/h;
  4. full right lock for 3 s: the heading changed by more than 30 degrees;
  5. full brake: standing within 6 s;
  6. P.

  The numbers are mine, set now, with margin for a heavy unit.
- **`a_three_axle_snapshot_restores_with_its_view_and_goes_on_the_same`** (round 2):
  - drive with the wheel turned, so the 0.7 axle holds a non-zero angle; snapshot; restore;
  - the restored simulation's `vehicle()` equals the original's at once, before any tick, the six wheels' steer included;
  - then both take the same 120 inputs, and their snapshots are equal.
- **`an_axle_costs`,** `#[ignore]`, as 4.1 says.

**`crates/sim-server/tests/axles.rs`:**

- a host with the three-axle vehicle: the welcome has three axles with the file's sizes, and a lockstep state has six wheels;
- offered to that host, and refused for "dimensions": a replay and a checkpoint of the sedan; of the same unit with axle 3's radius changed; of the same unit with axle 3's width changed (round 2: the same count, a later axle's size);
- the same unit with another `max_power_kw` is restored, as `tests/replay.rs:296-304` does for the sedan.

**`game/tests/wheels.tscn` and `wheels.gd`:** as 3.4 says. Godot adds `wheels.gd.uid` when `run.sh` imports the project.

### Existing tests that change

- `params.rs`'s tests: moved, as above.
- `vehicle/mod.rs`'s tests: `car.view(&physics)` becomes `car.view(&params, &physics)` (`:486`, `:493`, `:500`, `:508`); the damages table grows, as above.
- `crates/sim-protocol/src/lib.rs`:
  - the round-trip values at `:548-553` and `:625-631`;
  - in the versions test (`:744`), only the expected message at `:763` changes, to "this side speaks version 11". Its client of version 9 stays, since the comment at `:752-753` is still true of it. The refusal of any other version is already tested at `:745-751`.
- `timeline.rs:124-129`: `vec![…; 4]`.
- `crates/sim-server/tests/server.rs:123`: the welcome's two axles of 0.32 by 0.21.
- `crates/sim-server/tests/replay.rs:298`: `drivetrain.max_power_kw`.

## 6. Documentation

**`docs/driving-simulator/sim-vehicles/README.md`:**

- **Frontmatter:** `spec:` lists `SPEC-sim-vehicles`, which settles `spec.page` for it; T-2203 joins `tasks`.
- **In short:** a vehicle is described by its file.
- **New rules under How it behaves,** marked T-2203:
  - the file's form, and its refusals by name and value;
  - one to five axles of two wheels each, and as many wheels in the view, the protocol and the drawing;
  - the sideways share, and W1's result;
  - a trailer's file is read and checked, and not yet driven.
- **The staged form** (3.1): the sections this version reads, and that `[cab]`, `[[draw]]`, a trailer's `[brakes]` and `[[control]]` are refused until their criteria.
- **Limits:** ten wheels at most.
- **The car model:** groups, shapes, the unit's frame, the outline, and each wheel's angle as its axle's share.
- **Drive and brakes:** brake shares by axle; the handbrake on the axles that have it.
- **The sedan's numbers and the file's checks:** the new form and the new refusals.
- **A new section:** what an axle costs, with the measurement's command, machine and date.
- **Who can reach it:** the welcome carries each axle's wheel size; other axles are other dimensions; a restored car's every wheel angle is checked.
- **What exists and Where:** the new tests, and the wheels check with its command.
- **Known gaps,** each with its task:
  - the class (T-2214, T-2222);
  - variants in the configuration and the default variant (T-2215);
  - the hitch and the coupling (T-2211);
  - `liftable` (T-2212);
  - the steering wheel's turns, read by nothing yet (steering from a real wheel, T-2152);
  - twin tyres drawn, parts and lamps (T-2209).

**`docs/driving-simulator/sim-core/README.md`** (named in my brief; T-2101's page, approved; T-2183's, in review): one sentence. At `:137`, "the format version 8" becomes 9. I find it by its text, in step 15 under its gate (3.3).

**`docs/driving-simulator/sim-core/messages.md`:**

- `:39`: version 11, and why;
- `:54`: the welcome gives each axle's wheel size;
- `:59`: the state's wheels are a list, as many as the vehicle has.

**Pages that stay as they are:** `driving-simulator/README.md` and `driving-simulator/docs/architecture.md`, where no sentence becomes false; `docs/driving-simulator/sim-game/README.md:37` and `:142-143`.

Every page gets `track docs touch T-2203 tech <page>`, then the docs lint.

## 7. Files

**Created** (all mine):

- `driving-simulator/crates/sim-core/src/vehicle/params_tests.rs`
- `driving-simulator/crates/sim-core/src/vehicle/wheel_tests.rs`
- `driving-simulator/crates/sim-core/tests/axles.rs`
- `driving-simulator/crates/sim-core/tests/vehicles/three-axle.toml`
- `driving-simulator/crates/sim-server/tests/axles.rs`
- `driving-simulator/game/tests/wheels.tscn` and `wheels.gd`, and the `wheels.gd.uid` that Godot writes

**Changed:**

- `driving-simulator/crates/sim-core/src/vehicle/params.rs` and `vehicle/mod.rs`
- `driving-simulator/data/vehicles/sedan.toml`
- `driving-simulator/crates/sim-core/src/lib.rs`: one added line, and `:405` and `:483` replaced (T-2101's file, approved)
- `driving-simulator/crates/sim-core/src/snapshot.rs`: `FORMAT_VERSION` and my words in its history (T-2183's file, in review: step 15's gate)
- `driving-simulator/crates/sim-protocol/src/lib.rs` and `codec.rs`, and `timeline.rs`'s test helper
- `driving-simulator/crates/sim-server/src/convert.rs` and `host.rs`; `tests/server.rs` and `tests/replay.rs`, one line each
- `driving-simulator/crates/godot-bridge/src/lib.rs`: `:395`, `:434-446`, `:924-930` (one line added, three replaced) and one new function. My own lines, by the word of 02:28Z.
- `driving-simulator/game/car_model.gd`
- `driving-simulator/game/tests/menu.gd`: one line, by the word of 02:21Z
- `driving-simulator/game/main.gd`: three lines, by the word of 02:33Z
- `docs/driving-simulator/sim-vehicles/README.md`; `docs/driving-simulator/sim-core/README.md` (one sentence, behind step 15's gate); `docs/driving-simulator/sim-core/messages.md`
- `project/tasks/T-2203.md` and `project/work/T-2203.md`, through the tracker only

**Not touched:**

- the traffic files;
- `scenario.rs`, `tests/exercise.rs`, `examples/record_*.rs`, `tests/traffic_choice.rs` and `tests/scenarios.rs`: they call only `from_toml` and `body_box`, whose signatures stay;
- every recorded drive, and `data/scenarios/`;
- T-2183's other files: `rules.rs`, `data/rules/presets/default.toml`, `data/text/texts.csv`, `street.rs` and `street_tests.rs`;
- the scripts under `project/reviews/T-2151/baseline/`, which I only run;
- the settings script;
- `driving-simulator/README.md`;
- the spec.

## 8. Left out or deferred, and why

| Left out | Why | Whose |
|---|---|---|
| `[cab]` (the eye point, the mirrors) | Not in the criterion's list; refused as unknown until then | T-2222 |
| `[[draw]]` parts, lamps from the file, twin tyres drawn as two | The game drawing a vehicle from its description is its own criterion; `[[draw]]` refused until then | T-2209 |
| The welcome's axle place, track, and single or twin | Only the drawing of parts needs them; every state carries the wheels' centres | T-2209 |
| Any scheme but `automatic_v0`; the drivetrain's state; the table of forces | Later criteria. Here the forces keep today's rule, made general over axles | T-2204, T-2207, T-2208 |
| `turns_lock_to_lock` read by anything | Steering from a real wheel (spec `:372`); the welcome's turns for the instruments (spec `:600`) | T-2152; the welcome's turns: no task (9.3) |
| A trailer's `[brakes]` and `[[control]]`; a trailer in the configuration; the joint; the hitch load in each spring's cap; rays that leave the combination out | *Trailers*, not *The description of a unit*; the two sections refused until then | T-2211, T-2212 |
| Trailer files under `data/trailers/` | The caravan here is a test's text | T-2213 |
| The variant's key in `SimConfig`; the first variant applied as the default; the catalogue listing variants | No drive chooses a variant before then. Until T-2215 a drive is given the file's own tables; no shipped file has a variant | T-2215 (before T-2210 ships variants) |
| Lifting an axle: `liftable` read, and N counting the axles down | A unit's own controls. Here every axle is down | T-2212 |
| The class read by the rules | Rules by class | T-2214, T-2222 |
| The game drawing parts, twin tyres and lamps from a three-axle file | T-2209's named evidence (spec `:716-718`). The wheels' number and sizes are checked here, by `game/tests/wheels.tscn` | T-2209 |
| The spec's stale numbers at `:598`, `:602-603` and `:607-608` (versions 9, 6 and 5; old line numbers) | The spec is the coordinator's to amend | The planning session |

## 9. For the planning session

1. **Answered, and in the plan:**
   - 02:21Z: the menu check's line is mine;
   - 02:28Z: `main.gd`'s three lines, behind awsmdb-0f's word, with no fallback; my bridge lines kept apart;
   - the notes of 02:32Z: the word, given at 02:33Z; the snapshot's 9; the 34 drives; the manifest;
   - 02:36Z: T-2101 approved.
2. **No question is open. Readings flagged:**
   - **The view (changed in round 2):** it is computed from `self.steering` and the axle's share, as `outline` is, so `lib.rs:405` and `:483` change. Round 1 read each wheel's angle back to leave those lines alone while T-2101 was in review; it is approved now, and the brief names the view as mine.
   - **T-2183 is in review** (`project/tasks/T-2183.md:6`), and it lists `snapshot.rs` (`:23`) and the sim-core page (`:43`). The notes of 02:32Z give me the number 9 but no word to write in a file of a task in review. So my three lines there wait for step 15: `FORMAT_VERSION`, my words in its history, and the page's "8" made 9 at `:137`. They are made if T-2183 is approved by then, or if the build turn's notes carry awsmdb-0f's word for them. Otherwise it is QUESTION.md and no handoff. **Asked of the planning session:** say in the build turn's notes which of the two holds.
   - **The new game check** is documented on the vehicles page, not in `driving-simulator/README.md`.
   - Round 1's readings, kept: the axle's own `friction` key; the shapes' frame; the outline's placement; the handbrake shared by its axles; the replay's and the checkpoint's versions kept; the four added checks; the variant's key and default left to T-2215; a trailer's `[[shape]]` and `[tyres]`.
   - **The baseline with 34 drives:** the bar is `added.py`'s 31 with each other line explained by name, plus all 34 the same before and after (4.2).
3. **For the record:**
   - The welcome's "turns of the steering wheel" for the instruments (spec `:600`) is held by no task: a search of `project/tasks/` for the turns finds only T-2202's flag.
   - A file with variants shipped before T-2215 would drive its own tables, not its first variant's: T-2215 before T-2210's variants.
4. **No pictures are owed in this stage.** They come after the last change in the build: the sedan's four wheels.

## 10. Changes since round 1

The reviewer's answer is `project/reviews/T-2203/plan-1.answer.json`. Each point was checked against the repository in this session before it was taken.

### Disagreements

1. **Restore must check each wheel's angle.** Adopted, in a different form.
   - The reviewer is right that `Vehicle::check` reads no wheel's angle (`mod.rs:131-187`), and that a restore sends its view with no tick between (`host.rs:183-206`, `:364-387`).
   - **Not adopted as written:** keeping round 1's view, which read each wheel's angle back. The view is now computed from `self.steering`, checked at `mod.rs:178-185`, and the share in the checked description, as `outline(&self, params, physics)` already is (`mod.rs:347`). So the view never depends on the stored field (3.2, item 13).
     - That costs two replaced lines in `lib.rs` (`:405`, `:483`). This was not possible in round 1, when T-2101 was in review; it was approved at 02:36Z (`project/tasks/T-2101.md:57-59`).
   - **Adopted anyway:** the check also refuses a wheel whose angle is not the one `apply_input` writes, compared by `==` so a new car's +0.0 passes (Rapier `:195`; `mod.rs:125`, `:213`, `:299`), since spec `:792-794` asks that every wheel's values be checked (3.2, item 14).
   - Tests: the damages table (four new rows, the 0.7 axle among them), and an immediate equal view after restoring a three-axle unit with a turned 0.7 axle.
2. **Shapes need finiteness.** Adopted. Finite coordinates, finite positive sizes, and finite centres and half sizes computed by the functions `Vehicle::new` uses, refused by shape, coordinate and value (3.1). The helpers at `params.rs:170-197` already refuse non-finite values; shapes are the file's first signed coordinates.
3. **`vehicle_files` does not compile as listed.** Adopted. `:926` moves `params.name`, so the wheelbase and the drive are taken in one added line before it, and `:926` stays (3.4).
4. **Test the drawing of more than four wheels now.** Adopted: `game/tests/wheels.tscn` and `wheels.gd`, six wheels of three sizes built and moved, and the sedan and back rebuilt (3.4).
   - **Not adopted as written:** listing it in `driving-simulator/README.md`. This run lets me correct only false sentences there, and its list (`README.md:109-158`) claims no completeness: the traffic checks are documented in `docs/architecture.md:113-115` instead. Mine goes on the vehicles page.
5. **W1's deadline.** Adopted. Every sample from the sixth, taken after tick 6 at 0.1 s, must be below 1 %; round 1's seventh was 0.117 s. The measured runs pass with a sample to spare (2, W1).

### Missing points

1. **Multiple shapes, an offset first shape, the outline, per-axle radius, friction and a fractional share.** Adopted: `a_unit_takes_each_axles_own_numbers`. The three-axle file is now a twin-steer six-wheeler: three sizes, a share of 0.7, a twin axle with its own friction, and a cab as a shorter first shape. A generated unit's first shape is off the centre line.
2. **Variant application, apart from the variants' own check.** Adopted: `check_unit()` and `check()` (3.1), and `a_variant_replaces_its_whole_tables_and_nothing_else`.
3. **The same wheel count with a later axle's size changed.** Adopted: axle 3's radius, then its width, refused for "dimensions" (5, `crates/sim-server/tests/axles.rs`).
4. **`common::config()` needs an exercise's text** (`tests/common/mod.rs:59-67`). Adopted: `SimConfig { vehicle, ..common::sedan() }` (`:54-57`).
5. **The baseline's provenance.**
   - Adopted: the manifest now covers `Cargo.toml` and `Cargo.lock`, as both READMEs did (`baseline/README.md:14-18`, `added-T-2202/README.md:5-7`). Each capture also records the compiled build id. `added.py`'s output is kept whole and explained line by line, and an unexplained difference blocks the handoff (4.2).
   - **Not adopted as written:** the pack's identity is its file's sha256, not the fingerprint `district-gen` prints. The pack is generated only if missing, and nothing under `local/` is overwritten, so I do not generate it again just to read a fingerprint.
6. **Stale snapshot numbers, and the deferrals.** Adopted. The snapshot is 8 now (`snapshot.rs:17`), so mine is 9, and the sim-core page already says 8 (`:137`). The two tables of 3.1 say which sections are read and which are refused until when, and what of the variants waits for T-2215.

### Risks

1. **Concurrent edits.** Adopted: the hold stays, and I read the versions and the shared files again just before the edits (steps 1 and 2). A capture is taken again if the manifest changed during it (B7, A4).
   - **The limit:** a "before" cannot be taken again after my first edit (AGENTS.md: no stash, no worktree). So a difference after another lane's change blocks the handoff with QUESTION.md, and is not explained away (4.2).
2. **`added.py`'s exit 1.** Adopted: no blanket acceptance. Each line is named, the after-run must match the before-run line for line, and all 34 drives must compare (4.2).
3. **Signed zero, order of operations, collider order.** Adopted: the bit-for-bit test covers the view's steer and the wheels' angles too, the first collider goes in by today's call, and no drive is recorded again (3.2, 4.2).
4. **W1 and H11 apply to their configurations.** Adopted: the ten-wheel cap stays, W1 is measured afresh by the test, and the cost is this build's own, with H11 quoted only as another scope (4.1).
5. **The staged parser.** Adopted: the page and the test names speak of the sections this version reads, and a later section is refused by name, which the refusal table shows (3.1, 5, 6).

### Other changes of my own

- **The steering wheel's turns:** round 1 gave this gap to T-2206. A search of `project/tasks/` finds the turns nowhere but T-2202's flag; T-2152 holds steering wheels. The gap now names T-2152, and section 9.3 records that the welcome's turns have no task.
- **The registry and the pages, read again:**
  - T-2183 is in review now (`T-2183.md:6`). It lists the sim-core page (`:43`) and `snapshot.rs` (`:23`), and its three drives are in the tree (34 drives);
  - so my lines in those two files are gated as `main.gd`'s are, in step 15 (3.3, 9.2). Round 1 made the raise in step 7;
  - the sim-core page's sentence is at `:137` and says 8;
  - the vehicles page's `spec:` is empty (`:13`).
- **Facts corrected after the plan was first written, by a second read** (they were not reviewer points):
  - `record_district.rs` calls `body_box` at `:894` now, not `:819`;
  - the district pack is generated only if missing. That is my rule, not `baseline/README.md:24`'s, which always generates it (B4);
  - the protocol's versions test changes by one expected message only (`sim-protocol/src/lib.rs:763`). Round 1 changed its client to version 10;
  - the W1 test says what happens if the real code misses a mark (5).
- **The bit-for-bit test's tenth situation** is now straight ahead from rest, where the angle is zero. Round 1's "the view's steer at that lock" is covered in every situation, since the view's steer is now compared in all ten.
