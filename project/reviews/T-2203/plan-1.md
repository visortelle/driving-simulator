# T-2203: plan, round 1

**The task:** SPEC-sim-vehicles, criterion 2, "A unit is described by its file".

- **Builder:** Claude Opus 5.5, effort max.
- **Base:** cb055619 (the working tree as it is on 2026-12-08).
- **Line numbers:** every file:line below was read in this session. Paths are under `driving-simulator/` unless they start with `project/` or `docs/`.
- **Revised before review, for the coordinator's answers of 02:21Z and 02:28Z:**
  - the menu check's line is mine, made in the same change as the new `sedan.toml`;
  - `main.gd`'s three lines are the game's last step, made only with awsmdb-0f's word;
  - `car_model.gd` keeps today's loop working for the sedan until then;
  - the bridge's lines are my own, kept apart from T-2100's and T-2101's;
  - the view reads each wheel's angle back, so `sim-core/src/lib.rs` takes one added line only.
- **And for the coordinator's notes of 02:32Z (`notes.md`):**
  - awsmdb-0f gave its word at 02:33Z for `main.gd`'s three lines;
  - T-2183 builds beside me and raises the snapshot to 8, so mine is then 9;
  - its three new drives make 34;
  - a manifest of file hashes is taken before the first edit and after the last.
- **And for T-2101's approval at 02:36Z** (`project/tasks/T-2101.md:6`, `:57-59`):
  - the two files of mine that it lists, `crates/sim-core/src/lib.rs` and the sim-core page, are now in no task in review;
  - so the question I had drafted about them is not needed, and `QUESTION.md` is not written.

  Sections 2, 3.2, 3.3, 3.4, 4, 5, 6, 7 and 9 changed. No question is open.

## 0. Verdict and size

- **Verdict: still needed.** It is logged in the work log at 02:09Z.
  - Nothing else has delivered any part of this criterion.
  - The description is four-wheeled in every layer:
    - the file's form, `crates/sim-core/src/vehicle/params.rs:8-19` and `:59-67`;
    - the vehicle module, `mod.rs:109` and `:155-157`;
    - the view, `mod.rs:60`;
    - the protocol, `crates/sim-protocol/src/lib.rs:305`;
    - the bridge's two sizes, `crates/godot-bridge/src/lib.rs:434-446`;
    - the game, `game/car_model.gd:38-39` and `game/main.gd:315`.
- **Size: m, unchanged.**
  - The work is one module made general: the description and the unit.
  - The other layers get small edits: three format numbers, the wire types, the conversion, the bridge's getters and the car model's wheel loop.
  - Then four new test files.
  - Nothing that makes it l is in scope:
    - no drivetrain;
    - no joint;
    - no trailer in the configuration;
    - no parts drawn from the file;
    - no new crate, module or dependency.

## 1. What the criterion asks, and the evidence for each part

The criterion is `project/specs/SPEC-sim-vehicles.md:682-689`.

| The criterion says | Built | Evidence |
|---|---|---|
| The description of *The description of a unit* (spec `:90-206`) is parsed and checked: axles, groups, shapes, class, variants, hitch and coupling | `vehicle/params.rs`, in the new form. A vehicle's file and a trailer's file are both parsed and checked whole. | `vehicle/params_tests.rs`: the sedan in the new shape; a table of refusals, each naming its key and the value found; the sedan with its ball and the caravan with its coupling, as measured, accepted |
| The vehicle module, the view, the protocol and the drawing of wheels take any number of wheels | `vehicle/mod.rs`: one wheel per end of each axle; the view a list; the protocol's state a list; the welcome one wheel size per axle; the bridge's sizes per wheel; the car model one wheel per entry | `tests/axles.rs` and `tests/vehicles/three-axle.toml` (sim-core); `crates/sim-server/tests/axles.rs` (the welcome with 3 axles, the state with 6 wheels) |
| Each wheel's sideways share is as *What the physics library does* says | `side_friction_stiffness = min(1, 4 / N)`, N being the unit's wheels (spec `:215`) | `vehicle/wheel_tests.rs`: W1 on 6, 8 and 10 wheels, pushed to 0.5 and to 0.1 m/s, held to the criterion's marks; each wheel's share asserted |
| The sedan's file is written in the new shape | `data/vehicles/sedan.toml` | The same values, the same paths: `wheel_tests.rs` (every derived number equals today's to the bit) and the baseline compare (31 drives in the tables, and every drive before and after) |
| The baseline compare | — | Run before the first edit and after the last (steps 3 and 17) |

## 2. Facts this plan rests on, as read

### The current vehicle

- **The frame,** `mod.rs:6-7`: the origin is at the centre of mass, +x right, +y up, -z forward. Wheels are always front left, front right, rear left, rear right.
- **The view,** `mod.rs:60`: `pub wheels: [WheelView; 4]`. `mod.rs:365`: `steer: if index < 2 { self.steering } else { 0.0 }`.
- **The inertia,** `mod.rs:92-96`: `body.mass_kg / 12.0 * (full.y * full.y + full.z * full.z)`, and the two like it, with `full = box_half * 2.0` (`mod.rs:90`).
- **The collider,** `mod.rs:102-106`: one cuboid of `box_half` at `box_center`, density 0, friction 0.5, inserted by `physics.insert(rigid_body, collider)`.
- **The wheels,** `mod.rs:109-120`: `for wheel in 0..4` calls `add_wheel(hard_point, -Y, X, rest_length, params.wheels.radius_m, &tuning)`.
- **The restored state's check,** `mod.rs:155-157`: `if wheels.len() != 4` refuses with "the car has {} wheels, not 4". `mod.rs:158-176` compares each wheel with `wheel_suspension(params, index)` for indices `0..4`.
- **The forces,** `mod.rs:264-273`: `traction = direction.abs() * throttle * engine.max_force_n.min(engine.max_power_kw * 1000.0 / speed_along.max(1.0))`. It is cut by the brake or past the reverse limit.
- **The brakes,** `mod.rs:282-284`:
  - `front_brake = service * brakes.front_share / 2.0`;
  - `rear_brake = (service * (1.0 - brakes.front_share) + handbrake) / 2.0`;
  - `rolling = params.tyres.rolling_resistance * params.body.mass_kg * GRAVITY / 4.0`.
- **The wheel loop,** `mod.rs:301-324`:
  - `driven_count` is 4.0 or 2.0;
  - `engine_force = direction * traction / driven_count` on driven wheels;
  - `brake = ((front_brake or rear_brake) + rolling + lock) * DT`;
  - `steering = if front { -self.steering } else { 0.0 }`.
- **The outline,** `mod.rs:347-354`: the four corners of `center + (±half.x, 0, ±half.z)`, through the pose.
- **`body_box`,** `mod.rs:385-388`: a public function used by:
  - `crates/sim-server/src/convert.rs:321`;
  - `crates/sim-core/tests/exercise.rs:134` (awsmdb-0f's file);
  - `crates/sim-server/examples/record_district.rs:819` (awsmdb-0f's file).

  So its signature stays.
- **The body box,** `mod.rs:390-404`: `box_height = height - clearance`, and the centre is `(0.0, clearance + box_height / 2.0 - com, (to_rear - to_front) / 2.0)`. Its comment reads "Centred between the axles, so both overhangs are equal". The half sizes are `(width / 2.0, box_height / 2.0, length / 2.0)`.
- **The axle distances,** `mod.rs:407-411`: `(wheelbase * (1.0 - front_share), wheelbase * front_share)`.
- **Each wheel's spring,** `mod.rs:422-457`:
  - `axle_share` is the front share or `1.0 - share`;
  - `static_load = mass * G * axle_share / 2.0`;
  - `sag = static_load / stiffness`;
  - `static_length = travel + BUMP_STOP_LENGTH`;
  - the hard point is `(±track / 2.0, -com + radius + static_length, -to_front or to_rear)`;
  - the tuning is three per-kilogram rates, `sag + travel`, `side_friction_stiffness: 1.0` (`:447`), `friction_slip: params.tyres.friction` (`:448`) and `max_suspension_force: mass * G` (`:450`);
  - `rest_length = static_length + sag`.
- **The tick,** `crates/sim-core/src/lib.rs:368-370` and `:403`: `apply_input`, then `update`, then `physics.step()`.
- **The view's callers:** `lib.rs:405` (`vehicle.view(physics)`) and `lib.rs:483`.
- **The vehicle's exports,** `lib.rs:47-49`: `ControlParams, Drive, Selector, VehicleParams, VehicleView, WheelView, body_box`.
- **What the snapshot holds,** `lib.rs:66-78`: `SimConfig` holds `vehicle: VehicleParams` and is "Saved inside every snapshot". `lib.rs:122-142`: `State`, the whole snapshot, holds `config: SimConfig`. `lib.rs:146-147` and `:158`: `State::check` checks the vehicle's description, then the restored car.

### The file's form and checks

- **The form,** `params.rs:8-19`: `VehicleParams { name, body, wheels, suspension, tyres, engine, brakes, steering, aero, controls }`. `params.rs:51-57`: `Drive { Front, Rear, All }`. `params.rs:59-67`: `Wheels { wheelbase_m, track_m, radius_m, width_m, drive }`. `params.rs:93-99`: `Brakes { max_force_n, front_share, handbrake_force_n }`.
- **The checks,** `params.rs:124-232`. They name the first wrong value: `"{name} must be a positive number, found {value}"` (`:173`), "must be zero or more" (`:184`) and "must be between 0 and 1" (`:195`). Then the lock below 60, the centre of mass between floor and roof, the radius not above the centre of mass, the flash rate from 60 to 120, and release below arm below lock.

### The sedan's file

- **The header,** `data/vehicles/sedan.toml:1-23`. `:21` reads "Date: 2026-11-15 for every value but…".
- **The values,** `:25-76`. The ones the derivations use:
  - `mass_kg = 1450.0` (`:28`) and `length_m = 4.70` (`:29`);
  - `width_m = 1.80` (`:30`) and `height_m = 1.45` (`:31`);
  - `ground_clearance_m = 0.15` (`:32`) and `centre_of_mass_height_m = 0.55` (`:33`);
  - `front_axle_load_share = 0.60` (`:34`);
  - `wheelbase_m = 2.70` (`:37`), `track_m = 1.56` (`:38`) and `radius_m = 0.32` (`:39`);
  - `drive = "front"` (`:41`);
  - `front_share = 0.70` (`:60`).

### The tests that read the vehicle files

- **Provenance,** `crates/sim-core/tests/data_provenance.rs:13-18` and `:126`. Every .toml under `data/vehicles` at any depth needs `Source:`, `Licence:`, `Date:` (followed at once by YYYY-MM-DD) and `Grade:` or `Grades:` in its first comment.
- **The texts test,** `crates/sim-core/tests/texts.rs:260-287`. Every vehicle file parses, and its name makes no claim.
- **The scenarios,** `crates/sim-server/src/scenario.rs:133-134`. A scenario names its vehicle file by path and parses it with `VehicleParams::from_toml`. Every recorded drive names `../vehicles/sedan.toml`, for example `data/scenarios/bay_forwards-clean.toml:8`. No scenario sets a vehicle key.

### Formats

| Format | Where | Today | What it holds |
|---|---|---|---|
| Snapshot | `crates/sim-core/src/snapshot.rs:10-16` | 7 | The whole state |
| Replay | `crates/sim-core/src/replay.rs:19-23` | 6 | `rules`, `world`, `start_tick`, key frames that are snapshot bytes, and inputs (`replay.rs:25-39`) |
| Protocol | `crates/sim-protocol/src/codec.rs:8-16` | 10 | — |

- **The build id,** `snapshot.rs:18-27`: `SIM_BUILD_ID` hashes sim-core's sources. A snapshot only restores into its build.
- **The replay's own check,** `replay.rs:5-7`: a replay only restores into the build that recorded it.

### The wire types

- **The order,** `sim-protocol/src/lib.rs:6-7`: "Wheels are ordered front left, front right, rear left, rear right."
- **`VehicleInfo`,** `:272-281`: `{ name, body_center, body_half_extents, wheel_radius, wheel_width }`.
- **The state's wheels,** `:305`: `wheels: [WheelState; 4]`.
- **The versions test,** `:752-764`. It expects "message of protocol version 9, this side speaks version 10".
- **The timeline's test helper,** `crates/sim-protocol/src/timeline.rs:124-129`: `wheels: [WheelState { … }; 4]`.

### The server and the bridge

- **The state's wheels,** `crates/sim-server/src/convert.rs:172-177`: `wheels: view.wheels.map(…)`.
- **The welcome's car,** `convert.rs:320-329`: `vehicle_info` takes `params.wheels.radius_m` and `params.wheels.width_m`.
- **The size check,** `crates/sim-server/src/host.rs:303-316`. `same_setup` compares `(body_center, body_half_extents, wheel_radius, wheel_width)` and refuses with "its car has other dimensions than the car being drawn".
- **The server tests:**
  - `crates/sim-server/tests/server.rs:123`: `assert_eq!(welcome.vehicle.wheel_radius, 0.32)`;
  - `crates/sim-server/tests/replay.rs:276`: `wide.vehicle.body.width_m = 2.2`, which stays valid;
  - `crates/sim-server/tests/replay.rs:298`: `stronger.vehicle.engine.max_power_kw = 120.0`.
- **The bridge,** `crates/godot-bridge/src/lib.rs`:
  - `:395` documents the wheel indices as 0 to 3;
  - `:434-446`: `wheel_radius()` and `wheel_width()` take no argument and read the welcome;
  - `:902-942`: `vehicle_files` sets `"wheelbase_m"` from `params.wheels.wheelbase_m` (`:928`), `"power_kw"` from `params.engine.max_power_kw` (`:929`) and `"drive"` from `params.wheels.drive` (`:930-935`);
  - `:1101-1104`: `wheel(index)` reads `state.wheels.get(index)`, which already works for a list.

### The game

- **The car model,** `game/car_model.gd`:
  - `:1-3`, the header, says "four wheels";
  - `:26`: `build(body_center, body_half, wheel_radius, wheel_width)`;
  - `:30`: the drawn body's bottom is `body_center.y - body_half.y + 0.85 * wheel_radius`;
  - `:38-39`: `for i in 4: _add_wheel(wheel_radius, wheel_width)`;
  - `:57-63`: `set_wheel(index, …)`.
- **The main script,** `game/main.gd`:
  - `:264-280`: `_match_car_model` (`:265` builds the size key, `:269` calls `model.build(size[0], size[1], size[2], size[3])`);
  - `:315-316`: `for i in 4:` and `_car.set_wheel(i, …)`. Both lie inside awsmdb-0f's glide region, `:293-327`.
- **The menu check,** `game/tests/menu.gd` (the T-2149/T-2150 lane's, untracked):
  - `:420-426`: part F makes a test vehicle by replacing texts and expects each replacement to change the text;
  - `:422`: `["drive = \"front\"", "drive = \"rear\""]`;
  - `:477-481`: the detail must show "1600", "2.70", "85" and the text of `menu.vehicle.drive.rear`;
  - `:488-491` and `:503-506`: `_main.sim.wheel_radius()` is about 0.34, then about 0.32.

### The registry: whose files these are

| Task | Status | Lists in its code |
|---|---|---|
| T-2202 | done (`project/tasks/T-2202.md:6`) | — |
| T-2100 | review (`project/tasks/T-2100.md:6`; no verdict, `:57`) | `game/main.gd` (`:25`), `crates/godot-bridge/src/lib.rs` (`:26`) |
| T-2101 | done, approved at 02:36Z (`project/tasks/T-2101.md:6`, `:57-59`) | `game/main.gd` (`:27`), `crates/godot-bridge/src/lib.rs` (`:26`), `crates/sim-core/src/lib.rs` (`:22`), `docs/driving-simulator/sim-core/README.md` (`:43`) |
| T-2183 | in progress (`project/tasks/T-2183.md:6`), claimed by claude at 01:36Z (`track show T-2183`) | `crates/sim-core/src/snapshot.rs` (`:23`) |
| T-2149 | done (`project/tasks/T-2149.md:6`) | `game/main.gd` (`:22`) and `game/tests/menu.gd` (`:34`) |
| T-2150 | in progress (`project/tasks/T-2150.md:6`) | — |

- **T-2101 lists two more of my files.** `crates/sim-core/src/lib.rs` is in its code (`project/tasks/T-2101.md:22`), and `docs/driving-simulator/sim-core/README.md` is in its pages (`:43`).
  - T-2101 was approved at 02:36Z, so neither is in a task in review now.
  - A search of `project/tasks/` finds `crates/sim-core/src/lib.rs` in T-2098, T-2101, T-2106, T-2202 and T-2230, all done.
  - It finds the sim-core page in T-2091, T-2101, T-2184, T-2186 and T-2202, all done; T-2183 lists neither.
  - The coordinator's rule on files of tasks in review now binds only T-2100's two files, `main.gd` and the bridge's `lib.rs`. The words of 02:28Z and 02:33Z cover both.
- **T-2183 is being built now by awsmdb-0f** (`notes.md`, 02:32Z). It writes:
  - `rules.rs`, `data/rules/presets/default.toml` (version 6) and four rows of `data/text/texts.csv`;
  - `street.rs` and `street_tests.rs`;
  - `snapshot.rs`, raising `FORMAT_VERSION` from 7 to 8;
  - `crates/sim-server/examples/record_district.rs` and `crates/sim-server/tests/scenarios.rs`;
  - `data/scenarios/`: three new recorded drives, and the two route drives recorded again with their paths unchanged.

  The recorded drives become 34. The scenario files are left to it. If T-2203 changed how the sedan drives, every drive would have to be recorded again, so the sedan must drive exactly as today.
- Every other file this plan writes is listed only by done tasks:
  - T-2091, T-2092, T-2098, T-2099, T-2106 and T-2184;
  - T-2186, T-2187, T-2188, T-2202 and T-2230.
- `game/car_model.gd` and `crates/sim-core/src/vehicle/` are in no task's code. Only T-2156's text names the car model (`project/tasks/T-2156.md:60`, a task to do).

### Rapier's wheel keeps its steering angle

Read in this session from rapier3d-0.36.1's `src/control/ray_cast_vehicle_controller.rs`:

- `:111-114`: `Wheel` derives `Serialize, Deserialize` whole, with no field skipped;
- `:164-165`: `pub steering: Real`, "The steering angle for this wheel".

So a snapshot keeps each wheel's angle.

### The sim-core page

Of `docs/driving-simulator/sim-core/README.md`, only one sentence becomes false:

- **`:136`, "the format version 7".** It becomes false.
- **`:142`, "a car whose body, wheels or steering do not fit its values".** It stays true.
- **`:171-172`, "a car with other drawn dimensions".** It stays true.
- **`:180`, the replay "`DREP`, format 6".** It stays true.

### The spec

- **Where the files go,** `:92`: one file a vehicle under `data/vehicles/`, one file a trailer under `data/trailers/`.
- **The form,** `:95-162`.
- **The rules,** `:166-206`:
  - axles and groups, `:166-171`;
  - where the centre of mass is, `:172-174`;
  - the outline is "the rectangle of the body's length and width, placed as the first shape is", `:175-180`;
  - the class, `:189`;
  - the variants, `:190-193`;
  - the checks, `:194-198`;
  - the sedan's bar is today's arithmetic to the last bit, `:199-206`.
- **The physics library,** `:215`: "Each wheel's `side_friction_stiffness` is `min(1, 4 / N)` … so a unit has ten wheels at most." `:217`: the cap of each wheel is its unit's weight, plus the hitch load (T-2211). `:222`: the rays leave out the combination (T-2211).
- **The forces at the wheels,** `:237-241`:
  - the drive is shared among the driven wheels;
  - "The service brake's force is shared by `brake_share` and halved a wheel; the handbrake adds its force on the axles that have it";
  - rolling resistance is shared equally among the wheels.
- **The sedan's two rows,** `:273-278`: today's expressions, in the same order.
- **Trailers,** `:425-442`: a trailer's form (`[coupling]` with `kind`, `ahead_of_axles_m`, `height_m` and `max_angle_deg`; then `[brakes]` and `[[control]]`). `:446-453`: a hitch's form.
- **What the game is sent,** `:596-611`. The welcome sends each unit's axles: where, track, wheel size, single or twin. The state sends each unit's wheels as a list. Each version goes up to the next free number in the criterion that changes what it holds.
- **What an axle costs,** `:766-769`. H11 measured 0.15 µs a tick and 396 bytes of state.
- **The limits,** `:780-781`: more than ten wheels is outside W1.
- **A restored state,** `:792-794`: it is checked "for every unit, wheel and joint".
- **Boundaries,** `:797-822`.
- **T-2209,** `:716-718`: the game's check with a three-axle file is T-2209's evidence.

### W1, as measured

- **`project/reviews/T-2151/measurements/hitch_diag.rs:199-241`,** `push()`:
  1. 120 ticks at rest;
  2. `set_linvel((speed, 0, 0))`;
  3. 60 ticks, each recording `velocity_at_point(pose * (0, -com_height, rear_middle)) · right / speed`.

  Two numbers come out:
  - "the other way at most" = max(−v);
  - "settled" = (the last index with |v| ≥ 0.01, plus 1) × DT.
- **The layouts,** `:303-309`: z of the axles from the centre of mass, front then rear.

  | Wheels | Front axles | Rear axles |
  |---|---|---|
  | 6 | `[-3.2]` | `[1.4, 2.75]` |
  | 8 | `[-3.6, -1.9]` | `[1.6, 2.95]` |
  | 10 | `[-3.6, -1.9]` | `[1.0, 2.3, 3.6]` |

- **The unit,** `hitch_spike.rs:752-777`, `rigid()`:
  - springs `[400000, 18000, 28000, 0.10]`;
  - half track 1.02 and radius 0.50;
  - body z from −4.9 to 4.6, y from 0.4 to 3.6;
  - 6,000 kg an axle, width 2.55, centre of mass at 1.5 m;
  - friction 0.8, rolling resistance 0.006, drag 5.0, lock 42.
- **The caravan,** `hitch_spike.rs:729-749`:
  - 1,300 kg, width 2.30;
  - body z from −2.40 to 2.80 and y from 0.40 to 2.60, centre of mass at 0.95 m;
  - one axle at z 0.20 (half track 1.05, radius 0.31, springs `[80000, 3000, 5000, 0.07]`);
  - the ball at z −3.70, 0.42 m high;
  - friction 1.0, rolling resistance 0.012, drag 2.4.
- **Results with the share 4/n,** from `project/reviews/T-2151/measurements/README.md:307-324` and `hitch-12.out:380-432`:

  | Wheels | At 0.5 m/s: back, settled | At 0.1 m/s: back, settled |
  |---|---|---|
  | 6 | 0.0009, 0.050 s | 0.0103, 0.033 s |
  | 8 | 0.0012, 0.067 s | 0.0012, 0.033 s |
  | 10 | 0.0006, 0.050 s | 0.0078, 0.000 s |

## 3. The design

### 3.1 The description (`vehicle/params.rs`)

Every table keeps `#[serde(deny_unknown_fields)]`. Field names follow the spec's keys; an array of tables `[[axle]]` maps to a field `axle`.

**`VehicleParams`:**

- `name`;
- `class: VehicleClass`, one of `car | van | truck | tractor_unit`;
- `body: Body`, today's table: `front_axle_load_share` stays;
- `axle: Vec<Axle>`;
- `shape: Vec<Shape>`;
- `tyres: Tyres`, as today;
- `drivetrain: Drivetrain { scheme, max_force_n, max_power_kw, reverse_max_speed_kmh }`. `scheme` is an enum whose only value today is `automatic_v0`;
- `brakes: Brakes { max_force_n, handbrake_force_n }`. `front_share` moves to the axles;
- `steering: Steering { max_angle_deg, turns_lock_to_lock, half_angle_speed_kmh, rate_deg_per_s }`;
- `aero`, as today;
- `controls`, as today;
- `#[serde(default)] hitch: Vec<Hitch>`;
- `#[serde(default)] variant: Vec<Variant>`.

**`Axle`:**

- `group`, one of `front | rear`;
- `behind_first_m`;
- `track_m`;
- `steer`, the share of the steering angle, from 0 to 1;
- `driven`;
- `tyres`, one of `single | twin`;
- `liftable`;
- `radius_m`;
- `width_m`;
- `stiffness_n_per_m`;
- `damping_compression_ns_per_m`;
- `damping_rebound_ns_per_m`;
- `travel_m`;
- `brake_share`;
- `handbrake`;
- `friction: Option<f32>`, the twin tyres' own friction, if given (spec `:166-167`).

**The other tables:**

- `Shape { from_m: [f32; 3], to_m: [f32; 3] }`.
- `Hitch { kind: ball | drawbar | fifth_wheel, behind_first_axle_m, height_m, max_trailer_mass_kg, max_nose_load_kg }`.
- `Variant { key, name, steering: Option<Steering>, drivetrain: Option<Drivetrain> }`. A table that is given is whole, and serde enforces every key.
- `TrailerParams { name, class: light_trailer | trailer | semi_trailer, body: TrailerBody, axle: Vec<Axle>, shape: Vec<Shape>, tyres: Tyres, coupling: Coupling }`.
  - `TrailerBody` is `Body` with `nose_load_share` in place of `front_axle_load_share` (spec `:430`).
  - `Coupling` is `{ kind, ahead_of_axles_m, height_m, max_angle_deg }`.
  - Both kinds have `from_toml` and `check`.
- **Derived:**
  - `VehicleParams::wheelbase_m()`: the distance between the two groups' middles (the sedan's 2.70);
  - `VehicleParams::drive() -> Drive`: Front, Rear or All, by which groups have a driven axle. `Drive` stays as a summary for the menu.
  - `VehicleParams::with_variant(key) -> Result<VehicleParams, String>`: the file with that variant's tables in place of its own. The checks run each variant through it.

**Why a flat `Drivetrain` and no tagged enum:** postcard is not self-describing, so `#[serde(tag = …)]` enums do not round-trip through a snapshot. A flat struct with a `scheme` word does, and T-2204 is free to reshape it.

**postcard and `default`:** `#[serde(default)]` on `hitch` and `variant` only matters to TOML. postcard always writes and reads every field. No `skip_serializing_if` anywhere.

**The checks.** As today, the first wrong value is named, with what was found. Arrays name their entry as a person counts, from 1: for example "axle 2: radius_m must be a positive number, found 0".

- **Positive:**
  - every mass, length, rate and force;
  - each axle's `track_m`, `radius_m`, `width_m`, stiffness, two dampings and `travel_m`;
  - `friction`, when given;
  - `steering.turns_lock_to_lock`;
  - a hitch's `height_m`, `max_trailer_mass_kg` and `max_nose_load_kg`;
  - a coupling's `height_m` and `max_angle_deg`.
- **Zero or more:** today's four, and each axle's `behind_first_m`.
- **Between 0 and 1 (inclusive):** `steer` and `brake_share`.
- **Strictly between 0 and 1:** `front_axle_load_share` and `nose_load_share`.
- **Places along the unit:**
  - the first axle's `behind_first_m` is 0;
  - each later axle lies strictly behind the one before it;
  - a hitch's `behind_first_axle_m` and a coupling's `ahead_of_axles_m` are more than 0 (spec `:197-198`).
- **Groups (spec `:168-171`):**
  - a vehicle has both a front group and a rear group, and no front axle stands behind a rear one;
  - a trailer has one group, rear, and no axle that steers or is driven *(an added check, flagged below)*.
- **Brake shares sum to 1,** within 0.001 (a share written to three decimals). The spec, `:196`, gives no tolerance.
- **A vehicle has a steered axle and a driven axle** (spec `:196-197`).
- **At most ten wheels,** that is five axles (spec `:215` and `:780-781`). At least two axles for a vehicle and one for a trailer.
- **Shapes:** at least one, and each one's `to_m` beyond its `from_m` on every axis.
- **Variants:** each key is unique (spec `:198`) and not empty, and the file with each variant applied passes every check. The message names the variant: "variant manual: steering.max_angle_deg must be below 60, found 70".
- **Today's checks, kept:** the lock below 60, the centre of mass between floor and roof, each axle's radius not above the centre of mass, the flash rate, release below arm below lock.
- **Added checks, flagged for the reviewer.** The spec does not name these. Each refuses a file the simulation could not mean:
  1. at most ten wheels, which the spec states as a limit (`:215`) but not as a check;
  2. a handbrake force above 0 with no axle that has a handbrake;
  3. a trailer axle that steers or is driven;
  4. a coupling's `max_angle_deg` of 180 or more.

  Any of them goes if the reviewer says so.

**The unit's frame for the shapes (a reading, flagged).** The spec's sedan has `from_m = [-0.90, 0.15, -2.35]` and `to_m = [0.90, 1.45, 2.35]` (`:131-132`). It calls that "the body of today" (`:130`), whose box is "Centred between the axles" (`mod.rs:397`). Only one frame makes those numbers today's box:

- x from the centre line;
- y up from the ground;
- z backwards from the point midway between the two groups' middles. For a trailer, which has one group, that point is the group's middle, the point its `ahead_of_axles_m` is measured from (spec `:434`).

The page will state this frame.

**The outline (a reading, flagged).** The spec says "the rectangle of the body's length and width, placed as the first shape is" (`:175-176`). The plan reads it as follows:

- the rectangle is centred on the first shape's centre line;
- its front edge is at the first shape's front, so a cab drawn as a shorter first shape still gives the whole footprint behind it;
- its height comes from `[body]`, as today.

For the sedan it is today's box to the bit (3.3).

**Variants in the configuration (left to later work).** The spec, `:86-88` and `:190-193`, says the configuration names the variant chosen, and that the first variant is the default. No criterion before T-2210 and T-2215 drives a variant:

- the sedan has none;
- the picker and the scenarios choose none.

So here the simulation is given the file's own tables, and a file's variants are parsed and checked whole, with `with_variant` for the task that lets a drive choose one. The variant's key enters `SimConfig` with that task. Flagged: the reviewer may ask for the key now. That adds one field to `SimConfig` (scenario.rs is awsmdb-0f's).

### 3.2 The unit (`vehicle/mod.rs`): general formulas that reduce to today's for the sedan

The bar is the spec's own (`:199-206`). For two groups of one axle each and four wheels, every value is computed by the same expressions in the same order as at the base.

**Notation:** s is `front_axle_load_share`; F and R are the front and rear groups; b is an axle's `behind_first_m`.

1. **Group middles:** mF and mR are each the plain sum of the group's b divided by its count. The sum is written as a loop from the first element, not with `Iterator::sum`, whose neutral element changed to −0.0 in recent Rust. For the sedan: mF = 0.0 / 1.0 = 0.0 and mR = 2.70 / 1.0 = 2.70, both exact.
2. **L = mR − mF.** For the sedan, 2.70 − 0.0 = 2.70: the same f32 as today's `wheelbase_m = 2.70`.
3. **To the groups:** `to_front = L * (1.0 - s)` and `to_rear = L * s`. These are today's `mod.rs:410`.
4. **An axle's z from the centre of mass:** `-to_front + (b - mF)` in F and `to_rear + (b - mR)` in R. For the sedan the bracket is +0.0, and x + 0.0 = x for a non-zero x, so the result is `-to_front` and `to_rear` exactly (today's `mod.rs:439`).
5. **The frame's origin:** `z_o = (to_rear - to_front) / 2.0`. This is today's box centre, `mod.rs:398`.
6. **Each axle's load:** `group_share / n_group as f32`, where `group_share` is s or `1.0 - s`. For the sedan, n = 1, and x / 1.0 = x exactly. Then today's `static_load = mass * G * axle_share / 2.0`, `sag`, `static_length`, `half_track = axle.track_m / 2.0`, the hard point `(±half_track, -com + axle.radius_m + static_length, z)`, the tuning and `rest_length`, all in today's order (`mod.rs:432-455`).
7. **The tuning's three new readings:**
   - `side_friction_stiffness = (4.0 / wheels as f32).min(1.0)`. For four wheels, 4.0 / 4.0 = 1.0 and the minimum is 1.0, today's `:447`;
   - `friction_slip = axle.friction.unwrap_or(params.tyres.friction)`. The sedan gives none, so it is today's `:448`;
   - `max_suspension_force = mass * G`, as `:450`. The hitch load is T-2211's.
8. **The inertia:** unchanged. The box is the body's length, width and `height - clearance`, from `[body]` (`mod.rs:92-96`). Moved into a function so the test can read it.
9. **The body box** (`body_box_vectors`, which feeds the outline and `body_box`):
   - box_height = height − clearance;
   - the centre is `(cx0, clearance + box_height / 2.0 - com, z_o + (shape0.from_m[2] + length / 2.0))`, where `cx0 = shape0.from_m[0] + (shape0.to_m[0] - shape0.from_m[0]) / 2.0`;
   - the half sizes are today's.

   For the sedan:
   - cx0 = −0.9 + 1.8 / 2 = −0.9 + 0.9 = +0.0;
   - the bracket in z is −2.35 + f32(4.70) / 2. Since 2·f32(2.35) = f32(4.70), that is −2.35 + 2.35 = +0.0, so z = z_o;
   - the y term is today's expression.
10. **The colliders:** one cuboid per shape.
    - Half sizes: `(to - from) / 2.0` on each axis.
    - Centre: `(from.x + half.x, from.y + (to.y - from.y) / 2.0 - com, z_o + (from.z + half.z))`.

    For the sedan's one shape:
    - half.x = (0.90 + 0.90) / 2 = f32(1.80) / 2, since 2·f32(0.9) = f32(1.80). That equals today's width / 2;
    - half.y = (1.45 − 0.15) / 2, today's box_height / 2;
    - half.z = 2·f32(2.35) / 2 = f32(4.70) / 2;
    - the centre is (+0.0, today's y, z_o).

    The first shape goes in by `physics.insert(rigid_body, collider)`, as today, so the sedan takes today's path. Any further shape goes in by `physics.insert_collider(collider, Some(chassis))`. Both take the same insertion path (Rapier 0.36.1's `physics_world.rs:214-224` and `310-320`, read in this session from the cargo registry). Further shapes also have density 0 and friction 0.5.
11. **The wheels:** in `Vehicle::new`, for each axle in file order, left then right. For the sedan that is today's order: front left, front right, rear left, rear right.
12. **The forces** (`apply_input`), in today's order (spec `:237-241`).
    - **Shared expressions:**
      - `driven_count = (2 * driven_axles) as f32`, 2.0 for the sedan (`:301-304`);
      - `rolling = crr * mass * G / wheels as f32`, the same `/ 4.0` for the sedan (`:284`).
    - **Each axle's brake:** `(service * axle.brake_share + hb) / 2.0`. hb is `handbrake_force_n / n_handbrake_axles as f32` when the handbrake is pulled and the axle has one, and 0.0 otherwise. The handbrake's force is shared by the axles that have it (a reading of spec `:239-240`, flagged).

      For the sedan:
      - the front axle gives `(service * 0.70 + 0.0) / 2.0`. service is never negative (pedal fraction times a positive force), so x + 0.0 = x, which is today's `:282`;
      - the rear axle gives `(service * 0.30 + hb) / 2.0`. f32(0.30) = 1.0f32 − f32(0.70) exactly (Sterbenz; checked by hand: 5033165·2⁻²⁴), and hb is 3000.0 / 1.0 = 3000.0 or 0.0. That is today's `:283`.
    - **Each wheel's brake:** `(axle_brake + rolling + lock) * DT` (`:321`).
    - **The engine force:** `direction * traction / driven_count` on driven wheels (`:313-317`).
    - **Steering:** `if axle.steer == 0.0 { 0.0 } else { -(self.steering * axle.steer) }`. For a steer share of 1.0, s · 1.0 = s exactly, so it gives today's `-self.steering`. A wheel that does not steer gets a literal 0.0, never `-(s * 0.0)`, which can be −0.0.
    - **Traction, the selector and the steering target:** unchanged (`mod.rs:226-299`).
13. **The view:** `wheels: Vec<WheelView>`, one per wheel, and `view(&self, physics)` keeps its signature. So `lib.rs:405` and `:483`, in T-2101's file, stay as they are.
    - Each wheel's steer is the angle the wheel was given, read back from the controller: `if wheel.steering == 0.0 { 0.0 } else { -wheel.steering }`.
    - **For the sedan this is today's `:365` to the bit.**
      - A front wheel was given `-self.steering`, and negating twice is exact.
      - When `self.steering` is +0.0, the wheel holds −0.0 and the guard gives +0.0, as today.
      - A rear wheel holds a literal 0.0.
    - **When the view is read, the wheel's angle is today's value.**
      - The view is read after a tick's `apply_input` (`lib.rs:368` before `:405`).
      - A reset is followed by `apply_input` in the same step (`lib.rs:360-368`).
      - A new car's wheels hold 0.0.
      - A restored car's wheels hold the angle of the snapshot's last tick: Rapier saves the field, as section 2 shows.
    - For a share below 1 the angle is `self.steering × steer`, which is what the physics used.
14. **The restored state's check:** the wheel count is 2 × the axles, and the message reads "the car has {n} wheels, not {2 × axles}". Each wheel is compared with its axle's spring, radius and tuning. This is spec `:792-794` for one unit.
15. **The outline:** still four corners, from the body box of item 9 (`mod.rs:347-354`, unchanged).
16. **Rays:** still `exclude_rigid_body(self.chassis)` (`mod.rs:333`). Leaving out the combination is T-2211's.

The proof is in two layers:

- **`wheel_tests.rs`** re-computes each of these sedan values with today's expressions, copied from the base, and compares bits:
  - the body box, the inertia, the collider, the outline;
  - every wheel's hard point, rest length, radius and the seven tuning fields;
  - each wheel's engine force, brake and steering in ten situations.
- **The baseline compare:** the 31 drives of the two tables, and every drive, T-2183's three included, the same before and after (steps 3 and 17).

### 3.3 Formats

- **Snapshot: up once, to the next free number at my build.** The state holds `SimConfig`, which holds `VehicleParams` (`lib.rs:66-78` and `:122-125`), whose layout changes.
  - The spec's rule is "the next free number" (`:607-609`).
  - T-2183 raises 7 to 8 (`notes.md`, 02:32Z), so after it my number is 9, as the coordinator says. It is 8 only if T-2183 has not landed when I build.
  - I read `snapshot.rs` again before the edit and add my own sentence to its history, apart from T-2183's.
- **Protocol: 10 → 11.** `VehicleInfo` and `StateUpdate` change.
- **Replay: stays 6. Checkpoint: stays `DCHK` version 3.** Neither file's own fields change. A replay's key frames and a checkpoint's simulation are snapshot bytes, which carry their own format 8. Flagged.

  The spec's rule is "the criterion that changes what they hold" (`:607-609`). The plan reads it as the file's own layout. If the reviewer reads it as the bytes inside, both go up by one in this task.
- **Old recordings:** every replay, checkpoint and snapshot made before is refused. The build id changes (`snapshot.rs:18-27`), and a snapshot's format says 7. That is said in the handoff and on the pages, as T-2202 did.

### 3.4 Protocol, server, bridge and game

- **sim-protocol `lib.rs`:**
  - `VehicleInfo { name, body_center, body_half_extents, axles: Vec<AxleInfo> }`, with `AxleInfo { wheel_radius, wheel_width }`;
  - `StateUpdate.wheels: Vec<WheelState>`;
  - the doc's wheel order becomes "axle by axle from the front, left then right";
  - `PROTOCOL_VERSION = 11`, with its history sentence.

  The welcome's other axle facts (where, track, single or twin, spec `:598-599`) are T-2209's drawing. Positions already come with every state's wheel centres.
- **sim-server:**
  - `convert.rs:172-177` maps the list;
  - `convert.rs:320-329` gives the axles' wheel sizes;
  - `host.rs:304-312`: the size key becomes `(body_center, body_half_extents, axles)`. A replay of a unit with other axles is refused as "other dimensions".
- **godot-bridge `lib.rs`** is in the code of T-2100, in review, and of T-2101, approved at 02:36Z (section 2). By the coordinator's word of 02:28Z my lines there are additions of my own, kept apart from those tasks' lines and named in the handoff. The notes of the build turn say whether T-2100 is approved by then.

  Before the first edit I read T-2100's and T-2101's changes to the file (their handoffs and `git diff`) to confirm that none of the lines below is theirs. The lines:
  - `:395`: the doc's wheel order, now false for more axles.
  - `:434-446`: `wheel_radius()` and `wheel_width()` keep their names and take no argument, now meaning the first axle's (defaults 0.3 and 0.2).
    - Only their bodies change, since the welcome's field moved into `axles`.
    - This keeps `game/tests/menu.gd`'s two readings of `wheel_radius()` true without an edit.
  - A new `#[func] wheel_sizes() -> PackedVector2Array`: one (radius, width) per wheel, in the state's order. It goes next to the two getters.
  - `:928-934`, in `vehicle_files` (T-2149's, done): `params.wheelbase_m()`, `params.drivetrain.max_power_kw` and `params.drive()`.
- **`game/car_model.gd`** (in no task's code, and the brief names the drawing of wheels as mine). It must work with `main.gd` exactly as it is until `main.gd`'s step lands: the coordinator's condition.
  - The signature becomes `build(body_center, body_half, wheel_radius, wheel_width, wheel_sizes := PackedVector2Array())`.
  - With no sizes it builds four wheels of `wheel_radius` by `wheel_width`: today's model, built from today's four-argument call at `main.gd:269`, and driven by today's `for i in 4:`.
  - With sizes it builds one wheel per entry.
  - The drawn bottom keeps `0.85 * wheel_radius`, the first axle's, so the sedan is drawn as today either way.
  - A new `wheel_count()` returns the wheels built.
  - The header comment changes from "four wheels".
- **`game/main.gd`: three exact one-line replacements, found by their text, made together as the LAST step of the game's part.**
  - `main.gd` is in the code of T-2100, in review, and of T-2101, approved at 02:36Z.
  - awsmdb-0f's word, given at 02:33Z (`notes.md`): "T-2203's three replacements (a, b, c): agreed. T-2203's builder makes them, found by their text, as the last step of its game part. Its handoff names them as lines in files of T-2100 and T-2101. None touches the glide clock (main.gd:308-313); c only changes how many wheels the loop sets."
  - That session saved `main.gd`, the bridge's `lib.rs` and `docs/architecture.md` as reviewed, in `.git/claude-handover-2026-12-06/sim-extra/reviewed-state-0230/`. Before the handoff I compare both files with those copies: every difference is either one of my lines listed here or another task's, and the handoff says which.
  - The handoff lists every line I change or add in `main.gd` and in the bridge's `lib.rs`.
  - If the notes of the build turn withdraw the word, everything else is done; at this step I write QUESTION.md and stop, with no handoff.
  - The three lines (tabs as in the file):
    - `:265`, one tab: `var size := [sim.body_center(), sim.body_half_extents(), sim.wheel_radius(), sim.wheel_width()]` becomes `var size := [sim.body_center(), sim.body_half_extents(), sim.wheel_radius(), sim.wheel_width(), sim.wheel_sizes()]`. The model is then rebuilt when the wheels differ, and Godot compares the PackedVector2Array inside the Array by value.
    - `:269`, one tab: `model.build(size[0], size[1], size[2], size[3])` becomes `model.build(size[0], size[1], size[2], size[3], size[4])`.
    - `:315`, two tabs: `for i in 4:` becomes `for i in _car.wheel_count():`. This is the line already asked of awsmdb-0f at 02:21Z.

  No fallback is planned: the coordinator ruled out a one-line variant with a model that grows wheels in `set_wheel`.
- **`game/tests/menu.gd`: one exact one-line replacement, mine by the coordinator's word.**
  - It is made in the same change as the new `sedan.toml`.
  - The line is found by its text, `["drive = \"front\"", "drive = \"rear\""]]:` (at `:422` today; T-2150 builds in the file first).
  - It becomes `["driven = true", "driven = swap"], ["driven = false", "driven = true"], ["driven = swap", "driven = false"]]:`.
  - **Why:** the new sedan has no `drive` key, so part F's own check, "the test vehicle's text changes", would fail. The new sedan holds exactly one `driven = true` and one `driven = false`, so the three steps swap them, and the test vehicle drives its rear wheels as part F's detail expects.
  - Before relying on what stays true without an edit (the radius on both axles, `wheel_radius()` as the first axle's, the name and mass texts), I read part F again as T-2150 left it.
  - The handoff names the line and its reason.

### 3.5 What the player sees; menus and settings

This criterion adds no menu and no setting, and the handoff says so (the owner's reminder of 2026-12-07). What the player sees:

- the sedan as before, with its four wheels;
- a vehicle file with more axles, put in the picker's folder, listed with its numbers and drawn with all its wheels, each at its own size.

**What still has no screen:**

- choosing a variant (T-2215);
- choosing a trailer (T-2215);
- a unit's own controls (T-2212, and the controls page T-2231);
- the class, which the rules will read (T-2214, T-2222).

## 4. Order of work in the BUILD stage

1. **Wait for the word.** HOLD-BUILD says: "the build waits until T-2150 is APPROVED by the coordinating session (not only handed off: its files stay untouched until then)". I check that `project/tasks/T-2150.md` shows it approved. Before the first edit I tell awsmdb-0f "T-2203 starts now", as HOLD-BUILD asks. I did not create HOLD-BUILD, so I delete it only if the build turn tells me to.
2. **Read the shared files as they are then.**
   - `git diff` on `crates/godot-bridge/src/lib.rs`, `game/main.gd`, `crates/sim-core/src/lib.rs`, `crates/sim-core/src/snapshot.rs` and `game/tests/menu.gd`, to place my exact replacements away from the other lanes' hunks.
   - `git diff --no-index` of `main.gd` and the bridge's `lib.rs` against the copies in `reviewed-state-0230/`, so every line that differs before my first edit is known to be another task's.
3. **The manifest and the baseline, before any edit.** Each command runs through `nix develop --command` from the root, one per call.
   1. Two short scripts of mine go into the scratch directory, never the repository:
      - `manifest.py take <file>` writes one sha256 and path for every file under `driving-simulator/crates/` and `driving-simulator/data/`, with the count and one hash of the whole list, as T-2202's builder did;
      - `manifest.py compare <before> <after>` prints every path added, removed or changed.
      - `same.py <before> <after>` reads two captures with `baseline.py`'s own `read()` (`baseline.py:47-64`). It compares every drive's ticks, path hash, fault count and fault hash, T-2183's new drives included, and exits 1 on any difference or on a drive found on one side only. It also counts the drives whose printed lines differ beyond the `# final_tick` line, which carries the state hash.
      - Both run with `python3 -B`, so no cache is written beside `baseline.py` in the repository.
   2. `python3 -B <scratch>/manifest.py take <scratch>/manifest-before.txt`.
   3. I read the versions again: `FORMAT_VERSION` in `snapshot.rs` (7 at `:10-16` today, 8 once T-2183's change is in), the protocol's 10 (`codec.rs:8-16`) and the replay's 6 (`replay.rs:19-23`). I also count the files in `data/scenarios/`: 31 today, 34 once T-2183's three are in.
   4. `cargo build --manifest-path driving-simulator/Cargo.toml -p sim-server -p district-gen`.
   5. The district pack: only if `local/worlds/district.network` is missing, `cargo run … -p district-gen -- driving-simulator/data/worlds/district.toml driving-simulator/local/worlds/district.network`. Nothing under `local/` is deleted or overwritten.
   6. `python3 -B project/reviews/T-2151/baseline/baseline.py capture <scratch>/baseline-before`. Every drive's own `--check` must pass: `capture` lists a failed one and exits 1 (`baseline.py:33-39`).
   7. `python3 -B project/reviews/T-2151/baseline/added-T-2202/added.py compare <scratch>/baseline-before`.
      - The 31 drives of the two tables must have their paths and faults.
      - T-2183's three new drives are reported as "in neither table (a new drive)" (`added.py:39-41`), which makes the exit 1. That is expected, and the handoff names them.
      - A fault difference in T-2183's two route drives, recorded again, is T-2183's too; it says their paths stay.
      - Any other difference stops me before the first edit, with a report: the tree is then not the baseline's.
4. **Tests first, failing** (section 5). Write them against the new API and run each crate's tests: they fail, to compile at first. I record that in the work log.
5. **`params.rs`, the new `sedan.toml` and the menu check's one line,** in one change (3.4). I read part F again first. Then `params_tests.rs` passes.
6. **`vehicle/mod.rs`.** Then `wheel_tests.rs` and `tests/axles.rs` pass.
7. **sim-core's other files:**
   - `lib.rs`: one new line of my own, `pub use vehicle::TrailerParams;`.
     - `mod vehicle;` is private (`lib.rs:23`), and the export block `:47-49` names `ControlParams, Drive, Selector, VehicleParams, VehicleView, WheelView, body_box`. A trailer's description is used by no code of the crate yet, so without the export clippy's `dead_code` fails under `-D warnings`.
     - The line goes just above `pub use vehicle::{` (`:47`), by an exact replacement of that one line with itself and mine. rustfmt orders a plain path ahead of a braced list, and `cargo fmt --check` confirms it.
     - T-2101, whose file it is, was approved at 02:36Z, and no task in review lists the file (section 2).
   - `snapshot.rs`: `FORMAT_VERSION` goes up once.
     - I read it first. If it is 8, T-2183's raise, mine is 9, as the notes of 02:32Z say.
     - If it is still 7, I take 8 and tell awsmdb-0f at once that its number becomes 9.
     - My history sentence is a line of my own, apart from T-2183's;
   - the existing tests that read the old keys.
8. **sim-protocol:** `lib.rs` (types, doc, tests), `codec.rs` (11) and `timeline.rs`'s test helper.
9. **sim-server:** `convert.rs` and `host.rs`; `tests/server.rs:123` and `tests/replay.rs:298`; the new `tests/axles.rs`.
10. **godot-bridge,** with the new `wheel_sizes()`.
11. **`car_model.gd`,** compatible with `main.gd` as it is (3.4).
12. **Checks, with `main.gd` untouched:**
    - `cargo fmt --check`;
    - `cargo clippy --all-targets -- -D warnings` on sim-core, sim-protocol, sim-server and godot-bridge;
    - `cargo test` for sim-core, sim-protocol and sim-server; these include every recorded drive through `sim-headless --check`;
    - the game's checks without a screen (`driving-simulator/README.md:114-151`). The sedan goes through the compatible model and the menu check through its new line.
13. **The axle's cost** (4.1).
14. **The pages,** then `track docs touch` for each, then the docs lint. The pages describe the game drawing every wheel; if step 15 cannot be made, that sentence waits with it.
15. **The game's last step: `main.gd`'s three lines** (3.4), with awsmdb-0f's word, given at 02:33Z (`notes.md`), each found by its text. If the notes of the build turn withdraw the word:
    - run the baseline compare on what is built, so the stop reports a checked tree;
    - write QUESTION.md and stop the stage, with no handoff;
    - never make the edit on my own, and never hand off a vehicle whose wheels past the fourth are not drawn.
16. **After the last change:**
    - the game's checks without a screen again;
    - pictures through the guarded script; I look at the sedan's four wheels and at every changed picture.
17. **The baseline and the manifest, after the last edit.**
    1. Rebuild sim-server, then `baseline.py capture <scratch>/baseline-after`: every drive's own `--check` passes.
    2. `added.py compare <scratch>/baseline-after` shows exactly the differences of step 3, and no other.
    3. `same.py <scratch>/baseline-before <scratch>/baseline-after`: every drive, 34 if T-2183's three are in, has the same path and the same faults before and after my change.
    4. `manifest.py take <scratch>/manifest-after.txt`, then `manifest.py compare` with the one from before.
    5. If the manifest shows that another lane changed a file the drives read between the two captures (under `data/scenarios/`, `data/rules/` or sim-core's rules and streets), I say so. A drive that `same.py` then finds changed is not claimed as mine or as theirs without a check. Points 1 and 2 stay the bar, together with the bit-for-bit test of the sedan (section 5).
18. **Evidence:** `track set` (links.code, links.tests), `track tick` with evidence, `track check --no-git`, then the three-part handoff. The handoff names:
    - every line I changed or added in `main.gd` and in the bridge's `lib.rs`, from the comparison with the reviewed copies, with the word that allowed each;
    - the menu check's line and its reason;
    - the snapshot's and the protocol's new numbers, and that recordings made before them are refused;
    - every file outside my list that changed between the two manifests;
    - the results of `added.py` and `same.py`, T-2183's drives named;
    - what an axle costs and how it was measured;
    - that no menu or setting was added, and what still has no screen (3.5).

### 4.1 What an axle costs, and how it is measured

`tests/axles.rs` gets one `#[ignore]`d test, `an_axle_costs`. It does not run in the suite. It builds units of two to five axles, alike but for the axles, from one generator. The generator makes the same family as the three-axle file: a steered front axle and one to four rear axles, the brake shares summing to 1.

- **Time:** it times `Sim::step` over 3,000 ticks, five runs each, in a release build. That is a whole tick of the simulation on the training ground, not the vehicle alone as H11 timed. It prints microseconds a tick, and microseconds per axle by least squares.
- **Size:** it prints the snapshot's bytes for each count, exact. The difference per axle is the controller's two wheels, H11's 396 bytes, plus the axle's description in the configuration.
- **Command:** `cargo test --release --manifest-path driving-simulator/Cargo.toml -p sim-core --test axles an_axle_costs -- --ignored --nocapture`.
- **Recorded:** on the vehicles' page with the machine, the OS and the date, as T-2202 recorded the input's sizes (`docs/driving-simulator/sim-vehicles/README.md:169-173`).

## 5. Tests, written failing first

### New files

**`crates/sim-core/src/vehicle/params_tests.rs`** (a child of `vehicle`, `#[cfg(test)] mod params_tests;` in `mod.rs`):

- **`the_sedan_file_parses_in_the_new_shape`:**
  - class car, two axles, the front steered (1.0) and driven, the rear with the handbrake;
  - brake shares 0.70 and 0.30;
  - one shape;
  - scheme `automatic_v0`;
  - `wheelbase_m()` = 2.70 and `drive()` = Front;
  - no hitch, no variant.
- **`each_wrong_value_is_refused_by_its_name_and_value`:** a table of edits to the sedan's text, each with the words its refusal must contain (the key or entry, and the value found).
  - the rear axle removed;
  - an unknown group word;
  - shares summing to 0.9;
  - no driven axle;
  - no steered axle;
  - axles out of order;
  - the first axle not at 0;
  - six axles, 12 wheels;
  - `steer = 1.5`;
  - a shape with no depth;
  - a radius above the centre of mass;
  - an unknown class word;
  - an unknown key such as `wheelbase_m` at the top;
  - a hitch at 0;
  - a variant key named twice;
  - a variant whose lock is 70;
  - a handbrake force with no handbrake axle;
  - a trailer's coupling at 0;
  - a trailer's axle driven;
  - a trailer with a front group.
- **`the_sedan_with_its_ball_and_the_caravan_with_its_coupling_as_measured_are_accepted`.** Both are written in the test, not under `data/`; trailer files are T-2213's.
  - **The sedan:** its text plus `[[hitch]]` with `kind = "ball"`, `behind_first_axle_m = 3.75` (2.70 + 1.05) and `height_m = 0.42`. The two limits are the test's own, since the measurement did not need them.
  - **The caravan, as measured:**
    - class `trailer`, 1,300 kg, length 5.20, width 2.30, height 2.60, clearance 0.40, centre of mass 0.95;
    - `nose_load_share` 0.20 / 3.90;
    - one rear axle at `behind_first_m` 0: track 2.10, radius 0.31, springs 80000, 3000, 5000 and 0.07, `brake_share` 1.0, no steer, not driven;
    - its shape from z −2.60 to 2.60, from the axle;
    - `[coupling]` with `kind = "ball"`, `ahead_of_axles_m = 3.90` and `height_m = 0.42`;
    - friction 1.0, rolling resistance 0.012;
    - the tyre width (0.185) and `max_angle_deg` are the test's own.
- **The existing `params.rs` tests,** `:241-264`, move here with the new keys. "front_share" becomes the axle's `brake_share`.

**`crates/sim-core/src/vehicle/wheel_tests.rs`** (a child of `vehicle`, so it can reach the controller and the chassis):

- **`the_sedans_numbers_are_todays_to_the_bit`.** Today's expressions are copied from the base (`mod.rs:90-96`, `:282-284`, `:301-323`, `:365`, `:390-457`) and fed from the sedan's new params. It compares `to_bits()` of:
  - the body box, the inertia, the collider's half sizes and translation, the outline;
  - each of the four wheels' hard point, rest length, radius and tuning;
  - each wheel's engine force, brake and steering in ten situations:
    1. P at rest;
    2. D, throttle 0.6 at 10 m/s;
    3. D, throttle 1.0 at 0.5 m/s;
    4. D, brake 0.4 at 10 m/s;
    5. R, throttle at −3 m/s;
    6. R, past its limit at −6 m/s;
    7. N with the handbrake at 2 m/s;
    8. N with the handbrake and full brake;
    9. full right lock after 30 ticks;
    10. the view's steer at that lock.

  The selector is set on the struct; the speed by `set_linvel`.
- **`units_on_six_eight_and_ten_wheels_settle_when_pushed_sideways`.** This is W1 as a test, through the real code: `Vehicle::new`, then each tick `apply_input`, `update` and `physics.step`, on the flat ground of `world::new_physics()`.
  - **The units** are W1's layouts and `rigid()`'s numbers, written as vehicle files by a generator in the test:
    - `behind_first_m` is z minus the first axle's z;
    - `front_axle_load_share` = zR / L, about 0.393 for 6 wheels, 0.453 for 8 and 0.455 for 10;
    - the shape is moved into the unit's frame;
    - one rear axle is driven, to pass the check. In N it is given nothing, as W1's unit drove none.
  - **The steps:**
    1. One tick, brake pressed and N pressed.
    2. 120 ticks at rest.
    3. Assert all wheels touch the ground, and pitch and roll are below 0.002 rad: the group loads stand the unit level. This is my own mark, written now, before any build.
    4. Assert each wheel's `side_friction_stiffness` is 4/N.
    5. Push to (0.5 or 0.1, 0, 0) m/s, then 60 ticks. Each tick, measure at the ground under the rear group's middle as `push()` does.
  - **The marks, the criterion's:**
    - max(−v) ≤ 0.02;
    - every value from the seventh tick on (after 0.1 s) is below 0.01 in size.

**`crates/sim-core/tests/vehicles/three-axle.toml`.** A test folder, never `data/vehicles/`.

- A three-axle rigid unit: a steered front axle and a rear tandem, the first rear axle driven.
- A provenance header that says its numbers are the test's own and copy no vehicle. It is written to the format of `data_provenance.rs` anyway.

**`crates/sim-core/tests/axles.rs`:**

- **`a_three_axle_vehicle_file_drives_with_no_change_to_the_code`.** It parses the file and builds a `Sim` from `common::config()` with this vehicle. Then:
  1. six wheels in the view, all on the ground, after a second in P, standing (|v| < 0.01 m/s);
  2. D with the brake;
  3. full throttle for 10 s: forward speed above 20 km/h;
  4. full right lock for 3 s: heading changed by more than 30 degrees;
  5. full brake: stands within 6 s;
  6. P.

  The numbers are mine, set before the build, with margin for a heavy unit. If the exercise of `common::config()` puts an obstacle in the way, the test drives on the free training ground.
- **`a_three_axle_snapshot_restores_and_goes_on_the_same`.** Snapshot mid-drive, restore, and give both the same 120 inputs: the snapshots are equal.
- **`an_axle_costs`,** `#[ignore]`, as 4.1 says.

**`crates/sim-server/tests/axles.rs`:**

- a host with the three-axle vehicle: the welcome has 3 axles with the file's sizes, and a lockstep state has 6 wheels;
- a replay of the sedan offered to it is declined for "dimensions".

### Existing tests that change

- `params.rs`'s tests: moved, as above.
- `crates/sim-protocol/src/lib.rs`:
  - the round-trip values at `:548-553` and `:625-631`;
  - the versions test at `:752-764`: a client of version 10, and "this side speaks version 11".
- `timeline.rs:124-129`: `vec![…; 4]`.
- `crates/sim-server/tests/server.rs:123`: the welcome's two axles of 0.32 by 0.21.
- `crates/sim-server/tests/replay.rs:298`: `drivetrain.max_power_kw`.

## 6. Documentation

**`docs/driving-simulator/sim-vehicles/README.md`:**

- **Frontmatter:** `spec: [SPEC-sim-vehicles]`, which settles `spec.page` for it, and T-2203 in `tasks`.
- **In short:** a vehicle is described by its file.
- **New rules under How it behaves,** marked T-2203:
  - the file's form and its refusals by name and value;
  - one to five axles, two wheels each, as many wheels in the view, the protocol and the drawing;
  - the sideways share, and W1's result;
  - a trailer's file is read and checked and not yet driven.
- **Limits:** ten wheels at most.
- **What exists and Where:** the new test files.
- **The car model:** rewritten for groups, shapes, the unit's frame and the outline.
- **Drive and brakes:** brake shares by axle, the handbrake on the axles that have it.
- **The sedan's numbers and the file's checks:** the new form and the new refusals.
- **A new section:** what an axle costs, with the measurement's command, machine and date.
- **Who can reach it:** the welcome carries each axle's wheel size, and other axles are other dimensions.
- **Known gaps,** each with its task:
  - the class (T-2214, T-2222);
  - variants in the configuration (T-2215);
  - the hitch and the coupling (T-2211);
  - `liftable` (T-2212);
  - the turns of the steering wheel (T-2206);
  - twin tyres drawn, parts and lamps (T-2209).

**`docs/driving-simulator/sim-core/README.md`** (named in my brief; T-2101's page too, approved at 02:36Z): one sentence, the only one made false (section 2).

- `:136`, "the format version 7", becomes my number, with "the vehicle's description in the configuration" as the reason.
- T-2183 makes that sentence false too, and lists no page yet. If it has corrected the sentence to 8 by then, I change 8 to 9 and add my reason beside its own.
- I re-read the page in the build and find the sentence by its text.

**`docs/driving-simulator/sim-core/messages.md`:**

- `:39`: "The protocol is at version 10" becomes version 11, and why;
- `:54`: the welcome gives each axle's wheel size;
- `:59`: the state's wheels are a list, as many as the vehicle has.

**Pages that stay as they are:**

- `driving-simulator/README.md` and `driving-simulator/docs/architecture.md`: no sentence becomes false. Their only matches for the words are `README.md:32`, which says `sedan.toml` (still true), and `architecture.md:108`, about the traffic's lamps.
- `docs/driving-simulator/sim-game/README.md:37`: the picker shows the wheelbase, which stays true.

Every page gets `track docs touch T-2203 tech <page>`, then the docs lint.

## 7. Files

**Created** (all mine):

- `driving-simulator/crates/sim-core/src/vehicle/params_tests.rs`
- `driving-simulator/crates/sim-core/src/vehicle/wheel_tests.rs`
- `driving-simulator/crates/sim-core/tests/axles.rs`
- `driving-simulator/crates/sim-core/tests/vehicles/three-axle.toml`
- `driving-simulator/crates/sim-server/tests/axles.rs`

**Changed:**

- `driving-simulator/crates/sim-core/src/vehicle/params.rs`
- `driving-simulator/crates/sim-core/src/vehicle/mod.rs`
- `driving-simulator/data/vehicles/sedan.toml`
- `driving-simulator/crates/sim-core/src/lib.rs`: one added line, `pub use vehicle::TrailerParams;` (T-2101's file, approved at 02:36Z). No other line, T-2230's included.
- `driving-simulator/crates/sim-core/src/snapshot.rs`: `FORMAT_VERSION` and a history sentence of my own (T-2183's file too): 9 after T-2183's 8, by the notes of 02:32Z
- `driving-simulator/crates/sim-protocol/src/lib.rs`
- `driving-simulator/crates/sim-protocol/src/codec.rs`
- `driving-simulator/crates/sim-protocol/src/timeline.rs`, its test helper only
- `driving-simulator/crates/sim-server/src/convert.rs`
- `driving-simulator/crates/sim-server/src/host.rs`
- `driving-simulator/crates/sim-server/tests/server.rs`, one line
- `driving-simulator/crates/sim-server/tests/replay.rs`, one line
- `driving-simulator/crates/godot-bridge/src/lib.rs`: exact replacements at `:395`, `:434-446` and `:928-934`, and one new function. These are my own lines, kept apart from T-2100's and T-2101's, by the word of 02:28Z.
- `driving-simulator/game/car_model.gd`
- `driving-simulator/game/tests/menu.gd`: one line, found by its text, by the coordinator's word of 02:21Z
- `driving-simulator/game/main.gd`: three lines (`:265`, `:269`, `:315` today), found by their text, only with awsmdb-0f's word
- `docs/driving-simulator/sim-vehicles/README.md`
- `docs/driving-simulator/sim-core/README.md`: one sentence (named in my brief; T-2101's page, approved at 02:36Z)
- `docs/driving-simulator/sim-core/messages.md`
- `project/tasks/T-2203.md` and `project/work/T-2203.md`, through the tracker only

**Not touched:**

- the traffic files;
- `scenario.rs`, `tests/exercise.rs`, `examples/record_*.rs`, `tests/traffic_choice.rs` and `tests/scenarios.rs`: they only call `from_toml` and `body_box`, which keep their signatures;
- every recorded drive, and `data/scenarios/` as a whole;
- T-2183's other files (section 2): `rules.rs`, `data/rules/presets/default.toml`, `data/text/texts.csv`, `street.rs` and `street_tests.rs`. Of `snapshot.rs` I write only the two lines of step 7;
- the scripts under `project/reviews/T-2151/baseline/`, which I only run;
- the menu's and the settings' scripts;
- the spec.

## 8. Left out, and why

| Left out | Why | Whose |
|---|---|---|
| `[cab]` (eye point, mirrors) | Not in the criterion's list. The looks a vehicle has are read by the class rules. | T-2222 |
| `[[draw]]` parts, lamps from the file, twin tyres drawn as two | The game drawing a vehicle from its description is its own criterion. | T-2209 |
| The welcome's axle place, track and single or twin | Only the drawing of parts needs them; the wheels' places come with every state. | T-2209 |
| Any scheme but `automatic_v0`; drivetrain state; the table of forces | Later criteria. Here the forces keep today's rule, made general over axles. | T-2204 and after |
| A trailer's `[brakes]` and `[[control]]`; a trailer in the configuration; the joint; the hitch load in each spring's cap; rays that leave the combination out | *Trailers*, not *The description of a unit*. | T-2211, T-2212 |
| Trailer files under `data/trailers/` | The caravan here is a test's text. | T-2213 |
| The variant's key in `SimConfig`, and the default variant | No drive chooses a variant before then (3.1). | T-2215 (T-2210) |
| Lifting an axle: `liftable` read, N counting the axles down | A unit's own controls. Here every axle is down. | T-2212 |
| The class read by the rules | Rules by class. | T-2214, T-2222 |
| A game check with a three-axle file | T-2209's named evidence. The rule for this run lets me only correct false sentences in `driving-simulator/README.md`, so a new check would be unlisted. The six-wheel path is proven at the protocol and the server, and the GDScript loop is exercised by every existing check through the sedan. | T-2209 |
| The spec's stale numbers at `:598`, `:602-603` and `:607-608` (versions 9, 6 and 5; old line numbers) | The spec is the coordinator's to amend. | The planning session |

## 9. For the planning session

1. **Answered, and now in the plan:**
   - at 02:21Z, the menu check's line is mine, made with the new `sedan.toml`;
   - at 02:28Z, `main.gd`'s three lines are the game's last step, behind awsmdb-0f's word, which the coordinator asked for, with no fallback;
   - at 02:28Z, the bridge's lines are my own additions, kept apart from T-2100's and T-2101's;
   - in the notes of 02:32Z: awsmdb-0f's word for `main.gd`'s three lines (02:33Z), the snapshot's number 9 after T-2183's 8, the 34 drives, and the manifest (steps 3, 7, 15 and 17).
2. **No question is open, and `QUESTION.md` is not written.** The three files I was about to ask about are settled:
   - `crates/sim-core/src/lib.rs` (one added line) and the sim-core page (one sentence): T-2101 was approved at 02:36Z, and no task in review lists either (section 2);
   - `crates/sim-core/src/snapshot.rs`: the notes give my number. One case they leave open: if T-2183 has not raised it by my step 7, I take 8 and tell awsmdb-0f that its number becomes 9.
3. **T-2202 and T-2101 are done** (`project/tasks/T-2202.md:6`, `project/tasks/T-2101.md:6`), so the files I share with them are free. Of my files, only T-2100's two (`main.gd` and the bridge's `lib.rs`) are in a task in review, and the words above cover them.
4. **The baseline with T-2183's drives** (steps 3 and 17): `added.py` knows 31 drives and fails on a new one. So its exit is 1 once T-2183's three are in, and the bar is its 31 plus my own compare of before and after over every drive (`same.py`). I read this as within the brief's "all 31 must match"; say if the reviewer wants it otherwise.
5. **Readings flagged for the reviewer:**
   - the view's wheel angle read back from the controller instead of from the description (3.2, item 13), which keeps `view`'s signature and `lib.rs`'s lines;
   - "what of sim-core must follow" read as covering `lib.rs`'s one export line;
   - the axle's own friction key, named `friction` (spec `:166-167` gives it no name);
   - the shapes' frame;
   - the outline's placement;
   - the handbrake shared by its axles;
   - the replay's and the checkpoint's versions kept;
   - the four added checks;
   - the variant key left to T-2215.
6. **No pictures are owed in this stage.** They come after the last change in the build: the sedan's four wheels.
