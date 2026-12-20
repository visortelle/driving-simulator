# T-2203: plan, round 4

**The task:** SPEC-sim-vehicles, criterion 2, "A unit is described by its file" (`project/specs/SPEC-sim-vehicles.md:682-689`).

- **Builder:** Claude Opus 5.5, effort max. **Plan reviewer:** Codex gpt-6-astra.
- **Base:** cb055619, with the working tree as read on 2026-12-08, other lanes' uncommitted work included.
- **Line numbers:** every file:line below was read in this session. Paths are under `driving-simulator/` unless they start with `project/`, `docs/`, `tools/` or `.git/`.
  - T-2150 is editing four files now, so their lines move: `game/main.gd`, `game/tests/menu.gd`, `data/text/texts.csv` and `crates/sim-core/tests/texts.rs`.
  - Their numbers below are as read at about 16:00Z. Every edit in them is found by its text.
- **This round** answers the plan review of round 3 (`project/reviews/T-2203/plan-3.answer.json`, verdict revise): one disagreement, two missing points and five risks.
  - Section 10 says what changed, point by point, and what was not adopted and why.
  - The changes of earlier rounds are in `plan-2.md` and `plan-3.md`, each in its section 10.
- **The question this round raised,** the order of T-2203's and T-2229's builds, was answered by the coordinator at 16:09Z. The order is a precondition of this plan, which the coordinator enforces (4.3, step 1). The coordinator also says that round 4 is the last plan round of this lane.

**Coordination this plan keeps:**

- **02:21Z:** the menu check's line is mine, made in the same change as the new `sedan.toml`.
- **02:28Z:**
  - `main.gd`'s three lines are the game's last step, behind awsmdb-0f's word, with no fallback;
  - my lines in the bridge are additions of my own, kept apart from T-2100's and T-2101's, and named in the handoff.
- **02:32Z and 02:33Z** (`notes-plan-2.md`):
  - awsmdb-0f gave its word for the three lines of `main.gd`;
  - the drives are 34;
  - a manifest is taken before the first edit and after the last, and the handoff names every file outside my list that changed in between.
- **03:32Z, the coordinator** (`notes-plan-3.md`):
  - T-2183 has been in review since 03:15Z;
  - the snapshot is at 8, and the next task to raise it takes 9;
  - T-2183's rows in `texts.csv` are lines 61 to 64;
  - `cargo test -p sim-server` now runs the district recorder's three tests;
  - the sim-rules page has no room left;
  - after T-2183's approval, T-2229 will change `traffic.rs` and record `district-contact.toml` and `district-route-traffic-clean.toml` again.
- **15:28Z, the coordinator's answer to the question of round 3:**
  - **the label:** yes, with my wording, after `menu.vehicle.drive.all`, and its key in `MENU_KEYS`, both in step 15. They are found by their text after T-2150's approval, since T-2150 adds rows and keys to the same two files;
  - **the gate:** the rule covers the whole file. My step-15 lines in `snapshot.rs`, the sim-core page and `texts.csv` are made only if `project/tasks/T-2183.md` says `status: done` when I reach step 15. Otherwise: the baseline compare on what is built, QUESTION.md, and a stop with no handoff;
  - **`main.gd`:** T-2101 is done, so `game/main.gd` stays under T-2100 alone, and the word of 02:33Z stands;
  - **T-2229:** go on, without waiting for it before my "before" capture. That answer was given while plan 3's exception for T-2229's two drives stood. Round 3's review removed the exception, and the answer of 16:09Z replaces this one;
  - **the follow-up** on a restored wheel's spin and suspension length: noted for the owner, and left out of this task.
- **T-2229's own records, 15:17Z to 15:39Z** (`project/work/T-2229.md:11-40`):
  - its plan has its build verdict (`:32-33`), and its build starts once T-2183 is approved (`:40`);
  - its change is to the traffic's routes and tables and its data (`:34-38`). In its scratch copy, the contact drive still meets the standing car, at tick 4089 instead of 4087 (`:30`);
  - it takes its own fresh capture of all 34 drives before its first edit, and compares two fresh captures on the path and fault columns (`:29`, `:35`).
- **16:09Z, the coordinator's answer to the question of round 4** (`answer-plan-4-1.md`): the order is my suggestion.
  - Whichever of T-2203 and T-2229 reaches its first edit under `driving-simulator/crates/` or `driving-simulator/data/` first keeps its window. The other's first edit waits until that task is approved.
  - My build starts only when T-2150 is approved and T-2229 has no open build window (not started, or approved). If T-2229 starts first, my "before" is taken after its approval and includes its change. If I start first, T-2229's first edit waits until T-2203 is approved. The build turn's notes say which happened.
  - The coordinator enforces it through HOLD-BUILD. The strict gate stays, and the chain of short brackets is not planned.
- **16:10Z** (`notes.md`): T-2229's session agreed to the order. The coordinator lists the files T-2229 will change, so that my manifests can name them if they move inside my window (4.3). None is in `game/`, the bridge or the vehicle.

## 0. Verdict and size

- **Verdict: still needed** (work log, 02:09Z; the reviewer verified it again in round 3). The description is four-wheeled in every layer:
  - the file's form, `crates/sim-core/src/vehicle/params.rs:8-19` and `:59-67`;
  - the vehicle module, `crates/sim-core/src/vehicle/mod.rs:109` and `:154-157`;
  - the view, `mod.rs:60`;
  - the protocol, `crates/sim-protocol/src/lib.rs:305`;
  - the bridge's two sizes, `crates/godot-bridge/src/lib.rs:434-446`;
  - the game, `game/car_model.gd:38-39` and `game/main.gd:357`.
- **Size: m, unchanged.** Round 4 makes the baseline gate stricter, adds a few checks after step 15, and changes how the size is counted. No code is added beyond plan 3's. The work is still one module made general, with small edits in four other layers, and no new crate, module or dependency. If the build shows it is l, I stop and say so.

## 1. What the criterion asks, and the evidence for each part

| The criterion says | Built | Evidence |
|---|---|---|
| The description (spec `:90-206`) is parsed and checked: axles, groups, shapes, class, variants, hitch and coupling | `vehicle/params.rs` in the new form; a vehicle's file and a trailer's file each parsed and checked whole; the first variant applied and its key kept (spec `:190-193`) | `vehicle/params_tests.rs`: the sedan in the new shape; a table of refusals, each naming its key or entry and the value found; variants applied and refused; the drive's four summaries; the sedan with its ball and the caravan with its coupling, as measured, accepted |
| The vehicle module, the view, the protocol and the drawing of wheels take any number of wheels | `vehicle/mod.rs`: two wheels per axle, the view a list; the protocol's state a list and the welcome one size per axle; the bridge's sizes per wheel; the car model one wheel per size | `tests/axles.rs` with `tests/vehicles/three-axle.toml` (sim-core): the file drives with no change to the code, and restores with an equal view and its variant's key at once; `vehicle/wheel_tests.rs`: each axle's own numbers and forces; `crates/sim-server/tests/axles.rs`: three axles in the welcome, six wheels in the state, other axles refused; `game/tests/wheels.tscn`: six wheels built and moved, the sedan and back rebuilt, the drive's label |
| Each wheel's sideways share is as *What the physics library does* says | `side_friction_stiffness = min(1, 4 / N)`, N the unit's wheels (spec `:215`) | `wheel_tests.rs`: W1 on 6, 8 and 10 wheels pushed to 0.5 and to 0.1 m/s; each wheel's share asserted |
| The sedan's file is written in the new shape | `data/vehicles/sedan.toml`, with a grade and a date for every value it adds (3.1.1) | `wheel_tests.rs`: every derived number, force, wheel angle and view value equals today's to the bit; the baseline compare |
| The baseline compare | — | Section 4.3: all 34 drives give exactly the same path and faults after the change as right before it, with no exception. Each capture is bracketed by the sources, the executable and the pack, and the 31 drives of the two tables are checked against them as well |

## 2. Facts this plan rests on, as read

### The current vehicle (`crates/sim-core/src/vehicle/mod.rs`)

- **The frame,** `:6-7`: origin at the centre of mass, +x right, +y up, -z forward. Wheels are front left, front right, rear left, rear right.
- **The view,** `:43-72`: `VehicleView` derives `PartialEq` (`:43`) and holds `wheels: [WheelView; 4]` (`:60`).
  - `view(&self, physics)` (`:356-381`) gives each wheel `center = chassis_connection_point_cs + direction_cs * raycast_info().suspension_length` (`:361-362`), `steer: if index < 2 { self.steering } else { 0.0 }` (`:365`), `spin: wheel.rotation` (`:366`) and `in_contact` (`:367`).
- **The unit's state,** `:74-83`: the chassis, the controller, the selector, `steering`, the brake lamps and the handbrake. A new car's `steering` is 0.0 (`:125`).
- **`Vehicle::new`,** `:87-129`:
  - the inertia, `:92-96`: `body.mass_kg / 12.0 * (full.y * full.y + full.z * full.z)` and the two like it, with `full = box_half * 2.0` (`:90`);
  - one cuboid of `box_half` at `box_center`, density 0, friction 0.5 (`:102-105`), inserted by `physics.insert(rigid_body, collider)` (`:106`);
  - `for wheel in 0..4` adds each wheel with `params.wheels.radius_m` (`:109-120`).
- **The restored car's check,** `:131-187`:
  - its rule, `:131-134`: it refuses what "would stop or derail the next tick";
  - the pose and velocities finite (`:143-150`); four wheels (`:154-157`), each as built: its hard point, direction, axle, rest length, radius and tuning (`:158-177`);
  - `self.steering` finite and within the lock plus 1e-3 (`:178-185`).
  - **It reads no wheel's `steering`, `rotation` or `raycast_info()`.**
- **`reset`,** `:206-216`: `self.steering = 0.0` (`:213`).
- **`apply_input`,** `:218-325`:
  - traction, `:263-273`;
  - the brakes, `:275-284`: `front_brake = service * brakes.front_share / 2.0` (`:282`), `rear_brake = (service * (1.0 - brakes.front_share) + handbrake) / 2.0` (`:283`), `rolling = … / 4.0` (`:284`);
  - the park lock, `:285-290`;
  - the steering, `:292-299`: `self.steering += (target - self.steering).clamp(-max_turn, max_turn)` (`:299`);
  - `driven_count` 4.0 or 2.0, `:301-304`;
  - the wheel loop, `:305-324`: the engine force on driven wheels (`:313-317`), the brake with the park lock on driven wheels (`:320-321`), and `wheel.steering = if front { -self.steering } else { 0.0 }` (`:323`). Every wheel's angle is written on every tick, before `update` (`:327-344`) runs the controller.
- **Rays,** `:333`: `exclude_rigid_body(self.chassis)`.
- **`outline(&self, params, physics)`,** `:346-354`: the four corners of `center + (±half.x, 0, ±half.z)` through the pose. It already takes the description.
- **`body_box`,** `:384-388`: public, called by `crates/sim-server/src/convert.rs:321`, `crates/sim-core/tests/exercise.rs:134` and `crates/sim-server/examples/record_district.rs:894` (T-2183's). Its signature stays.
- **The body box,** `:390-404`: `box_height = height - clearance`; the centre `(0.0, clearance + box_height / 2.0 - com, (to_rear - to_front) / 2.0)`, "Centred between the axles, so both overhangs are equal" (`:397`); the half sizes `(width / 2.0, box_height / 2.0, length / 2.0)`.
- **The axle distances,** `:406-411`: `(wheelbase * (1.0 - front_share), wheelbase * front_share)`.
- **Each wheel's spring,** `:413-457`:
  - `static_load = mass * G * axle_share / 2.0`; `sag = static_load / stiffness`; `static_length = travel + BUMP_STOP_LENGTH`;
  - the hard point `(±track / 2.0, -com + radius + static_length, -to_front or to_rear)`;
  - the tuning, with `side_friction_stiffness: 1.0` (`:447`), `friction_slip: params.tyres.friction` (`:448`) and `max_suspension_force: mass * G` (`:450`);
  - `rest_length = static_length + sag`.
- **Its tests,** `:473-546`: `car.view(&physics)` at `:486`, `:493`, `:500` and `:508`; a table of damaged cars, `:527-536`.

### Where sim-core calls the vehicle (`crates/sim-core/src/lib.rs`)

- `:23`: `mod vehicle;` is private. `:47-49` export `ControlParams, Drive, Selector, VehicleParams, VehicleView, WheelView, body_box`.
- `:343-356`: the step takes `config` and `vehicle` out of the state. Then a reset (`:360-366`), `apply_input` (`:368`), `update` (`:370`), `vehicle.outline(&config.vehicle, physics)` (`:381`, `:410`), `physics.step()` (`:403`) and `let view = vehicle.view(physics);` (`:405`).
- `:482-484`: `Sim::vehicle()` is `self.state.vehicle.view(&self.state.physics)`.
- **The description is checked at both doors:**
  - a new simulation runs `config.vehicle.check()?` first (`Sim::new_on`, `:245-248`);
  - a restored state runs `State::check`, which checks the description and then the car (`:146-149`, `:158`; called at `:329-331`).
- `:66-78` and `:122-125`: `SimConfig` holds `vehicle: VehicleParams` and is saved in every snapshot.

### What reads the description outside my files

From a search of `driving-simulator/crates` for `VehicleParams`, `SimConfig {` and the description's field names:

- **Every other caller uses only `VehicleParams::from_toml`:**
  - the bridge (`godot-bridge/src/lib.rs:922`, `:1118`);
  - `sim-server/src/scenario.rs:134`;
  - the recorders, `examples/record_district.rs:884` and `examples/record_slalom.rs:86`;
  - the tests.

  `body_box` has the three callers above. None of these reads a field I rename.
- **A field is read only in my own files:**
  - the bridge's `vehicle_files` (`:927-933`);
  - `convert.rs:326-327`;
  - `sim-server/tests/replay.rs:298`;
  - `vehicle/`.
- **`SimConfig` is written out as a struct literal 18 times in 14 files** (the reviewer counted them again in round 3):
  - in sim-core: `src/lib.rs:602`, `:652`, `:684`; `src/replay.rs:396`; `tests/common/mod.rs:61`, `:77`;
  - in sim-server: `examples/record_district.rs:883` (T-2183's) and `examples/record_slalom.rs:85`; `src/scenario.rs:158` and `src/tcp.rs:136`; `tests/replay.rs:14`, `:486`, `tests/server.rs:18`, `tests/thread_loop.rs:14`, `tests/timeline.rs:32`, `tests/traffic_choice.rs:127` and `tests/traffic_messages.rs:53`;
  - in the bridge: `src/lib.rs:1148`.
- **sim-server's manifest** runs the recorder's tests under `cargo test` (`crates/sim-server/Cargo.toml:25-27`). The recorder compiles unchanged, since it calls only `from_toml` and `body_box`.
- **sim-headless's code:** of the workspace's crates, sim-server depends on sim-core and sim-protocol only, beside postcard, serde and toml (`crates/sim-server/Cargo.toml:9-14`); district-gen is a dependency of its tests alone (`:16-18`). So the bridge and the game are not compiled into it. No file under `crates/` includes `texts.csv` but the texts test (`crates/sim-core/tests/texts.rs:16`).

### A restore at the server

- `crates/sim-server/src/host.rs:183-206`: Restore decodes the checkpoint, builds the simulation with `Sim::from_snapshot_on`, checks `same_setup` and calls `restart` (`:198`). `restart` (`:364-369`) calls `changed` (`:374-379`), which sends `update()` (`:382-387`). The restored view goes to the game with no tick between.
- `same_setup`, `:299-362`: the size key `(body_center, body_half_extents, wheel_radius, wheel_width)` (`:304-312`), and "its car has other dimensions than the car being drawn" (`:314-316`).
- `crates/sim-server/tests/replay.rs:296-304`: a car with the same dimensions and another engine is restored. The test sets `stronger.vehicle.engine.max_power_kw = 120.0` on a parsed description (`:297-298`) and builds it with `Sim::new` (`:299`).

### Rapier's wheel and world

From rapier3d-0.36.1:

- `src/control/ray_cast_vehicle_controller.rs:111-114`: `Wheel` derives `Serialize, Deserialize` whole, so a snapshot keeps `steering` (`:164-165`), `rotation` and `raycast_info`;
- `:195`: `Wheel::new` sets `steering: 0.0`;
- `src/pipeline/physics_world.rs:214-224` and `:310-320`: `insert` and `insert_collider` both attach a collider by `insert_with_parent`.

Between ticks each wheel holds the angle the last `apply_input` wrote, or +0.0 on a new car. `self.steering` starts at +0.0 (`mod.rs:125`, `:213`) and changes only by `+=` (`:299`), so it is never −0.0 in a run. A snapshot is decoded, not run, so it may hold anything.

### The file's form and checks (`params.rs`)

- Every table has `#[serde(deny_unknown_fields)]` (`:7`, `:23`, `:40`, `:60`, `:70`, `:79`, `:86`, `:94`, `:102`, `:110`).
- **The form:**
  - `VehicleParams { name, body, wheels, suspension, tyres, engine, brakes, steering, aero, controls }` (`:8-19`); `Drive { Front, Rear, All }` (`:51-57`);
  - `Wheels { wheelbase_m, track_m, radius_m, width_m, drive }` (`:61-67`); `Brakes { max_force_n, front_share, handbrake_force_n }` (`:95-99`);
  - `Steering { max_angle_deg, half_angle_speed_kmh, rate_deg_per_s }` (`:103-107`).
- **The checks,** `:124-232`, name the first wrong value:
  - "{name} must be a positive number, found {value}", written so that NaN fails too (`:170-175`);
  - "must be zero or more" (`:182-186`); "must be between 0 and 1" (`:187-197`), which NaN fails as well;
  - the lock below 60 (`:198-203`); the centre of mass between floor and roof (`:204-211`); the radius not above it (`:212-214`); the flash rate (`:215-222`); release below arm below lock (`:223-230`).
  - Every helper refuses a value that is not finite. Today's file has no signed coordinate.
- **The tests,** `:235-265`.

### The sedan's file (`data/vehicles/sedan.toml`)

- **The grades,** `:5-8`: B is a typical published value for the class, rounded, from the cited source; C is an estimate, or tuned in a slice to meet the brief's targets. "Each value's grade is beside it, a B with its source's tag."
- **The sources and the licence,** `:9-21`: [saloons], [tyre], [TRL], [Crr] and [R48].
- **The dates,** `:21-23`: "Date: 2026-11-15 for every value but those under [controls], 2026-11-16 …; the values then graded B checked against the sources 2026-12-07."
- **The values the derivations use:**
  - mass 1450.0 (`:28`), length 4.70 (`:29`), width 1.80 (`:30`), height 1.45 (`:31`);
  - clearance 0.15 (`:32`), centre of mass 0.55 (`:33`), front axle load share 0.60 (`:34`);
  - wheelbase 2.70 (`:37`), track 1.56 (`:38`), radius 0.32 (`:39`), width 0.21 (`:40`), `drive = "front"` (`:41`, B [saloons]);
  - the brakes' `front_share = 0.70` (`:60`, C), and the handbrake's 3000.0, "C: rear wheels only" (`:61`);
  - the steering's lock 35.0 (`:64`, C).

### Tests and code that read vehicle files

- **Provenance,** `crates/sim-core/tests/data_provenance.rs`:
  - every .toml under `data/vehicles`, at any depth (`:10`, `:74-85`), opens with `Source:`, `Licence:`, `Date:` (a YYYY-MM-DD date right after it) and `Grade:` or `Grades:` (`:13-18`, `:87-138`);
  - it checks the header only, not whether each value's grade is right.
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
- **No test names the snapshot's, the replay's or the checkpoint's number by its value.** A search of `driving-simulator/` for `FORMAT_VERSION` and "reads format" finds only the constants' own uses and a test that adds 1 to the constant (`snapshot.rs:178-184`). No snapshot, replay or checkpoint file is stored in the repository. The protocol's versions test does name its numbers (`crates/sim-protocol/src/lib.rs:763`), and section 5 changes it.

### The wire types (`crates/sim-protocol/src/lib.rs`)

- `:6-7`: "Wheels are ordered front left, front right, rear left, rear right."
- `:272-281`: `VehicleInfo { name, body_center, body_half_extents, wheel_radius, wheel_width }`.
- `:305`: `wheels: [WheelState; 4]`.
- The round-trip values, `:548-553` and `:625-631`.
- The versions test, `:744-764`: a client of version 9 is refused with "message of protocol version 9, this side speaks version 10" (`:763`). Any other version's refusal is tested at `:745-751`.
- `crates/sim-protocol/src/timeline.rs:124-129`: `wheels: [WheelState { … }; 4]`.

### The server and the bridge

- `crates/sim-server/src/convert.rs:172-177`: `wheels: view.wheels.map(…)`. `:320-329`: `vehicle_info` reads `params.wheels.radius_m` and `width_m`.
- **The server tests:**
  - `tests/server.rs:123` reads `welcome.vehicle.wheel_radius`;
  - `tests/replay.rs:271-305` refuses a car with other dimensions (`:276`, `width_m = 2.2`) and plays one with another engine (`:296-304`).
- **The bridge,** `crates/godot-bridge/src/lib.rs` (read again at about 16:00Z; unchanged):
  - `:395`: "Wheel `index` (0 front left, 1 front right, 2 rear left, 3 rear right)", in the doc;
  - `:434-446`: `wheel_radius()` and `wheel_width()` read the welcome, with defaults 0.3 and 0.2;
  - `:902-942`: `vehicle_files`. Its doc, `:905-906`, names the keys and the drive's words, "front", "rear" or "all".
    - In its `Ok(params)` arm (`:924-936`), `file.set("name", params.name)` (`:926`) moves the name out of `params`.
    - Then `:927` reads `params.body.mass_kg`, `:928` `params.wheels.wheelbase_m` and `:929` `params.engine.max_power_kw`. `:930-934` is `let drive = match params.wheels.drive { … }`.
    - Those are field reads, which a partial move allows. A method called on `params` after `:926` does not compile.
  - `:1101-1104`: `wheel(index)` reads `state.wheels.get(index)`, which works for a list.

### The game

- **The car model,** `game/car_model.gd`:
  - the header says "four wheels" (`:1-3`);
  - `build(body_center, body_half, wheel_radius, wheel_width)` (`:26`);
  - the drawn bottom is `body_center.y - body_half.y + 0.85 * wheel_radius` (`:30`);
  - `for i in 4: _add_wheel(wheel_radius, wheel_width)` (`:38-39`);
  - `set_wheel(index, center, steer, spin)` (`:57-63`): `pivot.position = center`, `pivot.rotation = Vector3(0.0, -steer, 0.0)` and the spinner's `rotation = Vector3(-spin, 0.0, 0.0)`;
  - each wheel is a pivot and a spinner holding the tyre's mesh (`:105-129`).
- **The main script,** `game/main.gd`, as read at about 16:00Z:
  - `:26` `DEFAULT_VEHICLE_FILE`, `res://../data/vehicles/sedan.toml`; `:119` `vehicle_file`, the absolute path `ProjectSettings.globalize_path` makes of it;
  - `:238` `start_exercise(key, …)`, which passes `vehicle_file` on as it is (`:246`); `:987` `drive_off()`;
  - the menu's choice sets `vehicle_file` to the entry's path and starts the mode's first exercise (`:847-849`); `_to_main_menu` puts the sedan back (`:894-896`);
  - `_match_car_model`, `:306-321`: `:307` builds the size key, and `:311` calls `model.build(size[0], size[1], size[2], size[3])`;
  - in `_process` (`:334`): T-2100's glide clock (`:346-355`, its comment naming T-2100 at `:348`), then `:356` `_car.visible = true`, then `:357-358`, `for i in 4:` and `_car.set_wheel(i, …)`;
  - **the vehicle step,** `:793-800`: each entry of `sim.vehicle_files(…)` is shown with `texts.text("menu.vehicle.drive." + entry["drive"])` (`:800`).
- **The texts:**
  - `data/text/texts.csv` has one language (`:1`, `key,en`). T-2183's four rows are `:61-64`, after `fault.signal_turning.why` (`:60`);
  - the drive's three labels, `:101-103`: "front-wheel drive", "rear-wheel drive", "all-wheel drive";
  - `game/texts.gd:51-52`: a missing text is shown as its key;
  - `crates/sim-core/tests/texts.rs`: `CLAIMS` are the words no text may hold (`:21`); `MENU_KEYS: [&str; 18]` lists the menu's keys, the three drive keys among them (`:23-42`, `:34-36`); each must have a text, "no text for {key}" (`:145-147`).
- **The game's checks without a screen,** `driving-simulator/README.md:109-158`:
  - eleven commands, each `./run.sh --headless … res://tests/<name>.tscn` (`:114-151`);
  - `:151`, the menu check's, is a chain of three commands;
  - `:158`: "A scene that never reaches its end exits 0 at `--quit-after`, so read the printed `OK` line."
  - The traffic checks are not in that list; `driving-simulator/docs/architecture.md:113-115` describes them.
- **`run.sh` regenerates the district's pack on every start** (`run.sh:22-23`). `district-gen` writes it with `std::fs::write` (`crates/district-gen/src/main.rs:20`) and prints its fingerprint (`:26-34`).
- **A check's shape,** `game/tests/drawing.gd` and `drawing.tscn`:
  - the scene holds one node with the script;
  - the script instantiates `main.tscn`, starts "free" and drives off;
  - it reads `_main._car`, runs after the main scene (`process_priority = 100`, `drawing.gd:32`), and prints `DRAWING OK` or `DRAWING FAIL` (`:71`).
- **The menu check,** `game/tests/menu.gd` (T-2149's, done; T-2150 builds in it), as read at about 16:00Z:
  - part F, `:498-508`, makes a test vehicle by four text replacements:
    - `:502`, the name;
    - `:503`, the mass and `["radius_m = 0.32", "radius_m = 0.34"]`;
    - `:504`, `["drive = \"front\"", "drive = \"rear\""]]:`.
  - each replacement must change the text (`:505-507`). `String.replace` replaces every occurrence;
  - `:561-562`: the test vehicle's line holds "1600", "2.70", "85" and the rear-wheel text;
  - `:571` and `:586`: `_main.sim.wheel_radius()` is about 0.34, then about 0.32.

### The registry

| Task | Status | What this plan writes in its files |
|---|---|---|
| T-2100 | review (`project/tasks/T-2100.md:6`) | `game/main.gd` and `crates/godot-bridge/src/lib.rs` |
| T-2101 | done (`project/tasks/T-2101.md:6`) | `main.gd` (`:27`), the bridge (`:26`), `crates/sim-core/src/lib.rs` (`:22`), the sim-core page (`:43`) |
| T-2183 | **review** since 03:15Z (`project/tasks/T-2183.md:6`), awsmdb-0f's | `snapshot.rs` (`:23`), `data/text/texts.csv` (`:25`) and the sim-core page (`:43`) |
| T-2149 | done (`project/tasks/T-2149.md:6`) | `main.gd` (`:22`), `texts.csv` (`:29`), `game/tests/menu.gd` (`:34`), `crates/sim-core/tests/texts.rs` (`:37`) |
| T-2150 | in progress (`project/tasks/T-2150.md:6`) | it builds in `main.gd`, `menu.gd`, `texts.csv` and `texts.rs` first; its texts acceptance is `:70` |
| T-2229 | in progress (`project/tasks/T-2229.md:6`), awsmdb-0f's next; plan approved for the build at 15:39Z (`project/work/T-2229.md:32-33`); its build and mine never overlap (16:09Z, 4.3) | nothing of mine; its edits change the traffic of the two drives with traffic (`:30`, `:34-38`) |

- **The tasks that could still write under `crates/` or `data/`,** read at about 16:15Z, are T-2100, T-2150, T-2183 and T-2229 of this table. Of every task in progress or in review numbered after the simulator's root, T-2085, the only other one besides T-2203 itself is T-2223, a tracker task (`project/tasks/T-2223.md:6`, `:8`, parent T-0875).

- **The coordinator's rule of 02:21Z** keeps another task out of a file of a task in review. Today it binds:
  - T-2100's `main.gd` and bridge, which the words of 02:28Z, 02:33Z and 15:28Z cover;
  - T-2183's `snapshot.rs`, `texts.csv` (the whole file) and the sim-core page. My lines there are made in step 15, only if T-2183's task file says `status: done` by then.
- **T-2183's records** say the 31 earlier drives keep their paths and faults, the two route drives included, and that only its three drives are new (`project/work/T-2183.md:35`, `:57`; the reviewer's run, `:50`).
- **Variants in the registry:**
  - T-2215, the catalogue and the menu's trailer step, depends on T-2149, T-2210 and T-2213 (`project/tasks/T-2215.md:13-16`). Its menu "lists variants" (`:4`, `:62`);
  - T-2210, the four vehicles "with their variants", depends on T-2208, T-2209 and T-2222 (`project/tasks/T-2210.md:13-16`, `:4`, `:62`);
  - T-2204, T-2209 and T-2222 each depend on T-2203 (`T-2204.md:14`, `T-2209.md:14`, `T-2222.md:14`). So T-2203 comes before T-2210.
- **The steering wheel's turns:**
  - the owner asked that each vehicle need its own number of turns (`project/tasks/T-2112.md:59`);
  - the design holds them in the file (`T-2151.md:82`);
  - the steering wheels' design reads them from the file (`T-2153.md:67`, `:77`).

  None of these says which task sends them in the welcome for the instruments (spec `:600-601`).
- `.git/claude-handover-2026-12-06/sim-extra/reviewed-state-0230/` holds `main.gd`, the bridge's `lib.rs` and `docs/architecture.md` as reviewed (the notes of 02:32Z).

### The pages

- **`docs/driving-simulator/sim-core/README.md`:**
  - `:137` says "the format version 8";
  - `:143`, "a car whose body, wheels or steering do not fit its values", stays true;
  - `:181`, the replay "`DREP`, format 6", stays true.
- **`docs/driving-simulator/sim-vehicles/README.md`:**
  - the frontmatter, `:1-20`, with `spec: []` (`:13`);
  - How it behaves (`:32`), Limits (`:67`);
  - the car model (`:99`), and drive and brakes (`:113`), where `:119` says "70 % to the front wheels … the handbrake adds to the rear wheels";
  - the sedan's numbers (`:143`), and T-2202's measured sizes (`:169-173`);
  - Who can reach it (`:189`), Known gaps (`:216`).
- **`docs/driving-simulator/sim-core/messages.md`:** `:39`, the protocol at version 10; `:54`, the welcome; `:59`, the state's wheels.
- **The size guide,** `docs/driving-simulator/modules.md`:
  - about 1,500 production lines as a guide, and above 2,500 a split plan or a written exception (`:26-28`);
  - the count leaves out the test files (`tests.rs`, `*_tests.rs` and the `tests/` folders) and inline test code, and counts comments and blank lines (`:34-37`);
  - the table lists the files of 750 lines or more, "Measured 2026-12-07 by `tools/module-graph.py`" (`:40-50`); `vehicle` is the one module with a directory (`:132-134`).
- **Pages that stay true:**
  - `docs/driving-simulator/sim-game/README.md:37` and `:142-143`;
  - `driving-simulator/README.md` and `driving-simulator/docs/architecture.md`, where no sentence becomes false.

### The spec

- **The form,** `:95-162`. **Where files go,** `:92`.
- **The rules,** `:164-206`:
  - axles and groups (`:166-171`); the centre of mass (`:172-174`); shapes and the outline (`:175-180`); the drawing (`:181-188`); the class (`:189`);
  - **variants** (`:190-193`): "a key, a name, and whole `[steering]` and `[drivetrain]` tables that replace the vehicle's own. Nothing else can differ … The first variant is the default. … the simulation is given the description with the variant applied, and its key." The configuration names the variant chosen, inside `SimConfig` (`:86-88`);
  - the checks (`:194-198`);
  - **the sedan's bar** (`:199-206`): "every recorded drive gives the same path and the same faults as its baseline, and a value that differs in its last bit moves a path". Drives added since the 2026-12-06 baseline "are captured with the folder's command from the code as it is right before the first change".
- **The acceptance's bar,** `:671-674`: a criterion that changes the simulation "carries the sedan's bar … with the compare's output as evidence".
- **Trailers,** `:423-453`:
  - `[coupling]` with `kind`, `ahead_of_axles_m`, `height_m` and `max_angle_deg`;
  - `[brakes]` with `kind` and `max_force_n`, and `[[control]]`;
  - a hitch's keys, `:446-453`.
- **The physics,** `:215` (`min(1, 4 / N)`, ten wheels at most), `:217` and `:222`. **The forces,** `:237-241`.
- **What the game is sent,** `:596-611`: the welcome's axles, "where, track, wheel size, single or twin", and "the variant's key"; for the instruments, "the turns of the steering wheel" (`:599-601`); each version goes "to the next free number in the criterion that changes what they hold" (`:609`).
- **Steering from a wheel,** `:372`: the road wheels follow the wheel "by the vehicle's turns".
- **An axle's cost,** `:766-769`. **The honest limits,** `:780-782`.
- **A restored snapshot,** `:792-794`: checked "for every unit, wheel and joint … every value finite … An edited file cannot put the simulation where its own code never goes."
- **Boundaries,** `:797-822`. **T-2209's criterion,** `:716-718`.

### W1, as measured

- **The procedure,** `project/reviews/T-2151/measurements/hitch_diag.rs:199-241`, `push()`:
  1. 120 ticks at rest;
  2. `set_linvel((speed, 0, 0))` (`:208`);
  3. 60 ticks, each sampling `velocity_at_point(pose * (0, -com, rear_middle)) · right / speed` (`:216`).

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

  The last sample at or above 1 % is at most the fourth (0.067 s). The criterion wants every sample from the sixth (0.1 s) below it. These are the spike's numbers; the real code must meet the marks on its own (section 5).

### The baseline's tools and provenance

- **`project/reviews/T-2151/baseline/baseline.py`:**
  - `capture` (`:29-39`) runs the binary `target/debug/sim-headless data/scenarios/<n>.toml --check` from `driving-simulator/`, for every top-level `.toml` that `scenarios()` lists (`:24-26`). It writes each drive's whole output to a file, and exits 1 if one fails its own check (`:36-39`). It runs the binary as it finds it and builds nothing;
  - `read` (`:47-64`) hashes the six path columns (`:42`), and the faults by their fields: a fault's tick, kind, x, z, tier and points, and the finish's and the stop signal's ticks (`:43-44`). The state hash is not compared.
- **A drive's own `--check`** compares only the list of its faults' kinds and whether it finished with what the scenario expects (`crates/sim-server/src/bin/sim-headless.rs:87-102`). It does not compare the path, a fault's tick, place, tier or points, or the finish's tick.
- **`added-T-2202/added.py compare`** (`:34-50`) compares a capture with both tables, 27 drives and 4. A drive in neither is "in neither table (a new drive)" and makes the exit 1 (`:40`).
- **`data/scenarios/`** holds 34 top-level drives today, T-2183's three among them (`district-lane-change-clean`, `-no-indicator` and `-no-mirror`). `data/scenarios/starts/` holds eight start files, which `capture` does not run.
- **A capture's provenance, as the two READMEs record it:**
  - the files under `crates/` and `data/` with `Cargo.toml` and `Cargo.lock`, hashed in `driving-simulator/` by `find crates data Cargo.toml Cargo.lock -type f | LC_ALL=C sort | xargs shasum -a 256 | shasum -a 256`, the first 16 hex digits written down (`baseline/README.md:14-18`: 120 files, `38659b7a06ee2856`; T-2202's 135 files, `added-T-2202/README.md:5-7`);
  - the district pack generated the same minute, by the command at `baseline/README.md:24`, with fingerprint `c8d40bfd0edbb880` (`:17-18`, `added-T-2202/README.md:7`).

### The size tool (`tools/module-graph.py`)

- `code_only(src)` blanks strings, chars and comments to spaces, newlines kept (`:247-290`).
- `lines_by_kind(src)` marks an inline `#[cfg(test)]` item and its body as test code (`:293-343`).
- `count(src)` gives the production and test physical lines, comments and blanks included (`:346-354`). Its counters take `code_only` output (`:744`).
- Its report runs only as the main program (`:1159-1160`), and reads AwsmDB's server, not the simulator (`:34-37`, `:1138`).
- At import it only defines constants and functions. It adds `tools/` to the path and imports `project_record` (`:30-31`), whose own imports at that time are `functools`, `os` and `sys` (`tools/project_record.py:15-17`). That module's bridge to the projects record is imported inside a function (`project_record.py:55-56`), and of the size tool only `default_root` calls `project_record` (`module-graph.py:36`).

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
- `#[serde(default)] hitch: Vec<Hitch>`; `#[serde(default)] variant: Vec<Variant>`;
- `#[serde(default)] chosen_variant: Option<String>`: the key of the variant applied. The configuration chooses it; a file never gives it.

**`Axle`:** `group` (`front | rear`), `behind_first_m`, `track_m`, `steer` (0 to 1), `driven`, `tyres` (`single | twin`), `liftable`, `radius_m`, `width_m`, `stiffness_n_per_m`, `damping_compression_ns_per_m`, `damping_rebound_ns_per_m`, `travel_m`, `brake_share`, `handbrake`, and `friction: Option<f32>`, the axle's own friction if given (spec `:166-167`; the key's name is mine, flagged).

**The other tables:**

- `Shape { from_m: [f32; 3], to_m: [f32; 3] }`.
- `Hitch { kind (ball | drawbar | fifth_wheel), behind_first_axle_m, height_m, max_trailer_mass_kg, max_nose_load_kg }`.
- `Variant { key, name, steering: Steering, drivetrain: Drivetrain }`. Both tables are required and whole, as the spec's words say (`:190-191`).
- `TrailerParams { name, class (light_trailer | trailer | semi_trailer), body: TrailerBody, axle, shape, tyres, coupling: Coupling }`:
  - `TrailerBody` is `Body` with `nose_load_share` in place of `front_axle_load_share` (spec `:430`);
  - `Coupling { kind, ahead_of_axles_m, height_m, max_angle_deg }`;
  - a trailer has `[[shape]]` and `[tyres]` as a vehicle has, since it collides and rolls. That reads "as a vehicle's" (spec `:430-431`) and is flagged.

**Reading a file, and applying its variant.** This is the non-graphical half of variants, put before T-2210. The menu's choice and the catalogue stay T-2215's.

- `VehicleParams::from_toml(text)`:
  1. parses the text;
  2. refuses a file that gives `chosen_variant`: "chosen_variant is chosen by the configuration, not by the file, found \"…\"";
  3. checks the unit and each variant (below);
  4. if the file has variants, applies the first, which is the default (spec `:192`).

  It returns the description the simulation is given: the first variant's two tables in place of the vehicle's own, and that variant's key in `chosen_variant`. A file without variants comes back as written, with `chosen_variant` empty.
- `with_variant(key) -> Result<VehicleParams, String>`, public: a copy with that variant's `[steering]` and `[drivetrain]` in place, and `chosen_variant` set to the key. Every other field is unchanged, the variant list included. An unknown key is refused by name.
  - Every variant gives both tables whole, so applying a variant to a description that already has one applied gives the same as applying it to the file's own. T-2215's menu calls `from_toml(text)?.with_variant(key)`.
- **The configuration's identity:** `SimConfig` holds the description (`lib.rs:70-71`), so the chosen key is inside `SimConfig` and in every snapshot and replay key frame, as spec `:86-88` asks. No `SimConfig` literal changes (18 in 14 files, section 2).

**Derived:**

- `wheelbase_m()`: the distance between the two groups' middles (the sedan's 2.70);
- `drive() -> Drive`: a summary for the menu, with four values:
  - `All`, every axle driven;
  - else `Front`, every driven axle in the front group;
  - else `Rear`, every driven axle in the rear group;
  - else `Mixed`, driven axles in both groups but not every axle.

  The sedan gives `Front`, part F's test vehicle `Rear`. The simulation's forces read each axle's `driven`, never this summary;
- two functions of the description, in `[f32; 3]` and with no physics type: each collider's centre and half sizes, and the body box, in the unit's frame from its centre of mass. `Vehicle::new`, `outline`, `body_box` and the checks all use them.

**postcard:** no `#[serde(tag = …)]` enum anywhere, since postcard is not self-describing; the scheme is a plain enum in a flat struct. `#[serde(default)]` only matters to TOML. No `skip_serializing_if`.

**The checks.** As today, the first wrong value is named, with what was found. An entry is counted from 1: for example "axle 2: radius_m must be a positive number, found 0". There are three functions:

- **`check_unit()`:** everything below but the variants and `chosen_variant`.
- **`check_variants()`:**
  - each key is unique and not empty, and each name is not empty;
  - then `with_variant(key)?.check_unit()` for each, its message starting "variant <key>: ".

  It never looks at its own result's variants, so it cannot recurse.
- **`check()`:** `check_unit()`, then `check_variants()`, then the applied variant:
  - with variants, `chosen_variant` names one of them, and the description's two tables are that variant's;
  - without, `chosen_variant` is empty.

  `from_toml` returns only what passes `check()`. A new simulation and a restored state run it too (`lib.rs:245-248`, `:146-149`). So neither a configuration nor an edited snapshot can hold a key that is not its tables', nor drive a vehicle's own tables when it has variants: both are states the code never makes (spec `:793-794`).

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
- **Shapes:**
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
  4. a coupling's `max_angle_deg` of 180 or more;
  5. a variant whose name is empty.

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

**What a file holds now, and what waits.** With `deny_unknown_fields`, a section this version does not read is refused by name until its criterion lands. The page and the tests say "the sections this version reads", never the complete form.

| In a vehicle's file | Here | Later |
|---|---|---|
| `name`, `class` | read and checked; nothing reads the class yet | rules by class: T-2214, T-2222 |
| `[body]`, `[tyres]`, `[aero]`, `[controls]` | read, checked and used as today | — |
| `[[axle]]` | every key read and checked; each used but `tyres` and `liftable` | twin tyres drawn: T-2209; lifting an axle: T-2212 |
| `[[shape]]` | read and checked; the colliders and the outline | — |
| `[drivetrain]` | `automatic_v0` only, with today's three numbers | other schemes and the drivetrain's state: T-2204, T-2207, T-2208 |
| `[brakes]` | read, and shared by axle | — |
| `[steering]` | read and checked; nothing reads `turns_lock_to_lock` | steering from a real wheel: T-2152 (spec `:372`); the turns in the welcome (spec `:600-601`): no task says (9.3) |
| `[[hitch]]` | read and checked | towing: T-2211 |
| `[[variant]]` | read and checked; the first applied, its key kept in the description; `with_variant` | the menu's choice, the catalogue's list, the welcome's key (spec `:599`): T-2215; a recorded drive of another variant: the task that first records one (T-2210 or T-2215) |
| `[cab]` | refused as an unknown field | T-2222 |
| `[[draw]]` | refused as an unknown field | T-2209 |

| In a trailer's file | Here | Later |
|---|---|---|
| `name`, `class`, `[body]` with `nose_load_share`, `[[axle]]`, `[[shape]]`, `[tyres]`, `[coupling]` | read and checked, in tests | a trailer in the configuration, the joint: T-2211 |
| `[brakes]` (`kind`, `max_force_n`), `[[control]]` | refused as unknown fields | T-2211, T-2212 |
| files under `data/trailers/` | none | T-2213 |

### 3.1.1 The sedan's file in the new form, and each new value's grade

- **Kept as written:**
  - every value the file has today keeps its number, its grade and its comment, moved into its new table;
  - each of the axles' suspension values is written once per axle, with today's comment;
  - the header's sources stay.
- **The Date sentence** (`:21-23`) gains one clause, keeping the YYYY-MM-DD right after `Date:`: "the file written in the description's new form 2026-12-08: every value above kept with its grade, and the values the form adds graded beside them".
- **The words** (`class`, `group`, `tyres`, `liftable`, `scheme`) are not numbers and take a plain comment, as the spec's bar is about numbers (`:199-206`).
- **The grades on the bar's lines** use the scale of `:5-8`.

| New value | Comment beside it |
|---|---|
| `class = "car"` | the class the rules read: a passenger car |
| front `behind_first_m = 0.0` | the first axle: zero by definition |
| rear `behind_first_m = 2.70` | C: class wheelbase; shorter than the saloons read, 2.79 to 2.83 m (today's `wheelbase_m`, `:37`) |
| `track_m = 1.56`, `radius_m = 0.32`, `width_m = 0.21` on each axle | today's comments and grades (`:38-40`) |
| front `steer = 1.0`, rear `steer = 0.0` | C: the front wheels steer and the rear do not, as the car did before; no source read |
| front `driven = true`, rear `driven = false` | B [saloons]: each front-wheel drive in its base form (today's `drive`, `:41`) |
| `tyres = "single"`, `liftable = false` | plain words |
| front `brake_share = 0.70` | C: front brake bias of front-drive cars, 0.65 to 0.75; no source read (today's `front_share`, `:60`) |
| rear `brake_share = 0.30` | C: the rest of the front bias |
| front `handbrake = false`, rear `handbrake = true` | C: the handbrake works on the rear wheels only (today's `:61`) |
| `[[shape]] from_m = [-0.90, 0.15, -2.35]`, `to_m = [0.90, 1.45, 2.35]` | the body of before: half the width (C), the ground clearance (C), the height (B [saloons]) and half the length (C), from the values under `[body]` |
| `scheme = "automatic_v0"` | the drive of before: a force and a power at the wheels, no gears |
| `turns_lock_to_lock = 2.8` | C: from the lock and a steering ratio near 14.4 to 1, 2 × 35 × 14.4 / 360 = 2.8; no source read for the ratio; read by nothing yet |

If a source read during the build supports a B for the turns, it gets its tag in the header's list instead, and the handoff says so. A value nobody reads gets no B without a source.

### 3.2 The unit (`vehicle/mod.rs`): general formulas that reduce to today's for the sedan

The bar is the spec's own (`:199-206`): for two groups of one axle each and four wheels, every value is computed by the same expressions in the same order as at the base.

**Notation:** s is `front_axle_load_share`; F and R are the front and rear groups; b is an axle's `behind_first_m`.

1. **Group middles:** mF and mR, each the plain sum of its group's b divided by its count. The sum is a loop from the first element, not `Iterator::sum`, whose neutral element is −0.0 (the reviewer read it in the installed library's `accum.rs:156-186`). For the sedan: 0.0 / 1.0 = 0.0 and 2.70 / 1.0 = 2.70, both exact.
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
    - The first goes in by `physics.insert(rigid_body, collider)`, as today. Any further one goes in by `physics.insert_collider(collider, Some(chassis))`, the same insertion path (Rapier's `src/pipeline/physics_world.rs:214-224` and `:310-320`), with density 0 and friction 0.5.
11. **The wheels:** for each axle in file order, left then right. For the sedan: front left, front right, rear left, rear right.
12. **The forces** (`apply_input`), in today's order (spec `:237-241`):
    - `driven_count = (2 * driven_axles) as f32`: 2.0 for the sedan (`:301-304`). Each driven axle's wheels get `direction * traction / driven_count`, and only they take the park lock (`:313-321`). For a mixed layout, front and one rear axle driven and one rear axle not, `driven_count` is 4.0 and the undriven axle gets neither;
    - `rolling = params.tyres.rolling_resistance * params.body.mass_kg * GRAVITY / wheels as f32`: today's `:284`, with the wheels' count in place of 4.0;
    - **each axle's brake,** in today's two forms (`:276-283`; spec `:239-240`):
      - an axle without the handbrake: `service * axle.brake_share / 2.0`, today's front expression (`:282`);
      - an axle with it: `(service * axle.brake_share + hb) / 2.0`, today's rear expression (`:283`). hb is `brakes.handbrake_force_n / n_handbrake_axles as f32` while the handbrake is pulled, and 0.0 otherwise, as today's `:277-281`. The handbrake shared by its axles is flagged;
      - for the sedan both are today's to the bit. The front has no handbrake. The rear's share f32(0.30) equals today's 1.0f32 − f32(0.70) exactly (the reviewer confirmed it), and hb is 3000.0 / 1.0 or 0.0. No step rests on the sign of a zero service force;
    - each wheel's brake is `(axle_brake + rolling + lock) * DT` (`:321`);
    - **each wheel's angle:** `wheel_angle(self.steering, axle.steer)`, which is `if share == 0.0 { 0.0 } else { -(steering * share) }`. A share of 1.0 gives today's `-self.steering` exactly. A wheel that does not steer gets a literal 0.0, never `-(s * 0.0)`, which can be −0.0;
    - traction, the selector and the steering target stay unchanged (`:226-299`).
13. **The view:** `view(&self, params, physics)`, as `outline` already is (`mod.rs:347`), with `wheels: Vec<WheelView>`.
    - Each wheel's steer is `if axle.steer == 0.0 { 0.0 } else { self.steering * axle.steer }`. For the sedan it is today's `:365` to the bit, signed zero included: x × 1.0 = x for every finite x.
    - **The steer reads only checked values:** `self.steering`, checked at `mod.rs:178-185`, and the share, from the checked description.
    - **The rest of each wheel's view reads two restored values that no check looks at, today as after this task:** its spin, `wheel.rotation` (`:366`), and its suspension length, `raycast_info().suspension_length` (`:361-362`). Until the next tick they only place and turn the drawn wheel. This task does not audit the snapshot, and the steering check is not described as one. The page's Known gaps names this; the follow-up is noted for the owner (15:28Z).
    - So `lib.rs:405` becomes `let view = vehicle.view(&config.vehicle, physics);`, and `lib.rs:483` becomes `self.state.vehicle.view(&self.state.config.vehicle, &self.state.physics)`. T-2101, whose file it is, is done, and the brief names the view as mine.
14. **The restored car's check,** which is spec `:792-794` for the wheels' build and angles:
    - the wheel count is 2 × the axles: "the car has {n} wheels, not {2 × axles}";
    - each wheel is compared with its axle's spring, radius and tuning, as `:158-177` does now;
    - after `self.steering` is found finite and within the lock (`:178-185`), **each wheel's angle must be the one `apply_input` gives it**: `wheel.steering == wheel_angle(self.steering, axle.steer)`, or the state is refused with "wheel {n}: steering angle {x} rad, not the {y} rad its axle's share of the steering gives".
    - `==` handles the legitimate zero. A new car's wheels hold +0.0 (Rapier `:195`), while `-(0.0 * 1.0)` is −0.0, and the two are equal. NaN equals nothing, so it is refused.
    - The car's own code writes exactly this angle on every tick (`:305-324`), so no state of a run is refused. The doc comment at `:131-134` changes from "not four of them" to the axles' count.
15. **The outline:** four corners, from the body box of item 9 (`mod.rs:347-354`, unchanged).
16. **Rays:** still `exclude_rigid_body(self.chassis)` (`mod.rs:333`). Leaving out the combination is T-2211's.

The proof is in two layers. `wheel_tests.rs` re-computes the sedan's values with today's expressions, copied from the base, and compares bits (section 5). Then the baseline compare (4.3).

### 3.3 Formats

- **Snapshot: 8 → 9.** The state holds `SimConfig`, which holds `VehicleParams` (`lib.rs:66-78`, `:122-125`), whose layout changes.
  - 8 is T-2183's, read at `snapshot.rs:17`. The coordinator's note of 03:32Z: "A task that raises it next takes 9."
  - I read it again before the edit. If it is still 8, mine is 9. At any other number I take the next free one and tell awsmdb-0f.
  - My words follow T-2183's in the history: at `:16`, "…, T-2183)." becomes "…, T-2183; 9 the description of a unit with any number of axles and its variant's key, T-2203).".
  - **These two lines are gated.** `snapshot.rs` is in the code of T-2183, in review (`project/tasks/T-2183.md:6`, `:23`). They are made in step 15 with the sim-core page's sentence, and only if `project/tasks/T-2183.md` says `status: done` when I reach that step (15:28Z).
  - **Waiting costs no test,** since no test names the snapshot's number by its value and no recording is stored (section 2, Formats). The tests of the final format run after the edit, in step 15's final checks.
- **Protocol: 10 → 11.** `VehicleInfo` and `StateUpdate` change. One phrase joins the history (`codec.rs:8-15`).
- **Replay: stays 6. Checkpoint: stays `DCHK` 3.** Neither's own fields change. Their key frames and simulation are snapshot bytes, which carry format 9. The reviewer found this consistent.
- **Old recordings:** every replay, checkpoint and snapshot made before is refused. The build id changes (`snapshot.rs:19-28`), and an old snapshot says 8. The handoff and the pages say so.

### 3.4 Protocol, server, bridge and game

**sim-protocol `lib.rs`:**

- `VehicleInfo { name, body_center, body_half_extents, axles: Vec<AxleInfo> }`, with `AxleInfo { wheel_radius, wheel_width }` deriving `PartialEq`;
- `StateUpdate.wheels: Vec<WheelState>`;
- the doc's wheel order becomes "axle by axle from the front, left then right";
- `PROTOCOL_VERSION = 11`.

The welcome's other axle facts (where, track, single or twin; spec `:598-599`) are T-2209's drawing, and the variant's key is T-2215's (3.1). Every state already carries each wheel's centre.

**sim-server:**

- `convert.rs:172-177` maps the list;
- `convert.rs:320-329` gives each axle's wheel size;
- `host.rs:304-312`: the size key becomes `(body_center, body_half_extents, axles)`. A replay or checkpoint of a unit with other axles, or with the same count and any axle's size changed, is refused as "other dimensions".

**godot-bridge `lib.rs`** (T-2100's, in review; T-2101's, done). My lines are additions or replacements of my own, kept apart from T-2100's and T-2101's and named in the handoff (02:28Z). Before the first edit I compare the file with its reviewed copy (step 2). The lines:

- `:395`: the doc's wheel order, false for more axles.
- `:434-446`: `wheel_radius()` and `wheel_width()` keep their names and take no argument, now giving the first axle's (defaults 0.3 and 0.2). Only their bodies change, and `menu.gd:571` and `:586` stay true.
- A new `#[func] fn wheel_sizes() -> PackedVector2Array` after `:446`: one (radius, width) per wheel in the state's order, so each axle's size comes twice.
- `vehicle_files`:
  - `:905-906`: the doc's drive words gain "mixed";
  - one added line after `Ok(params) => {` (`:924`): `let (wheelbase_m, summary) = (params.wheelbase_m(), params.drive());`, taken before `:926` moves the name. `:926` and `:927` stay as they are;
  - `:928` sets `wheelbase_m`, `:929` reads `params.drivetrain.max_power_kw`, and `:930` becomes `let drive = match summary {`;
  - one added arm after `:933`: `Drive::Mixed => "mixed",`.

**`game/car_model.gd`** (in no task's code; the brief names the drawing of wheels as mine). It must keep working with `main.gd` as it is until `main.gd`'s step lands:

- `build(body_center, body_half, wheel_radius, wheel_width, wheel_sizes: PackedVector2Array = PackedVector2Array())`;
- with no sizes it builds four wheels of `wheel_radius` by `wheel_width`. That is today's model, from today's four-argument call (`main.gd:311`), driven by today's `for i in 4:`;
- with sizes it builds one wheel per entry, each with its own radius and width;
- the drawn bottom keeps `0.85 * wheel_radius`, the first axle's, so the sedan is drawn as today either way;
- a new `wheel_count()`; the header comment no longer says "four wheels".

**`game/main.gd`: three exact one-line replacements, found by their text, made together as the LAST step of the game's part.** awsmdb-0f's word of 02:33Z: "T-2203's three replacements (a, b, c): agreed. T-2203's builder makes them, found by their text, as the last step of its game part. Its handoff names them as lines in files of T-2100 and T-2101. None touches the glide clock (main.gd:308-313); c only changes how many wheels the loop sets." The glide clock it names is `:346-355` now. The 15:28Z answer confirms the word stands.

- (a) `:307` today, one tab: `var size := [sim.body_center(), sim.body_half_extents(), sim.wheel_radius(), sim.wheel_width()]` becomes `var size := [sim.body_center(), sim.body_half_extents(), sim.wheel_radius(), sim.wheel_width(), sim.wheel_sizes()]`. A vehicle with other wheels gets a new model; Godot compares the packed array inside the array by value.
- (b) `:311` today, one tab: `model.build(size[0], size[1], size[2], size[3])` becomes `model.build(size[0], size[1], size[2], size[3], size[4])`.
- (c) `:357` today, two tabs: `for i in 4:` becomes `for i in _car.wheel_count():`.
- Before the handoff I compare `main.gd` and the bridge's `lib.rs` with the reviewed copies. Every difference is one of my lines here or another task's, and the handoff says which.
- If the build turn's notes withdraw the word, I do everything else, then write QUESTION.md at this step and stop with no handoff. No fallback is planned (02:28Z).

**`game/tests/menu.gd`: one exact one-line replacement, mine by the word of 02:21Z,** made in the same change as the new `sedan.toml`:

- it is found by its text, `["drive = \"front\"", "drive = \"rear\""]]:` (`:504` today);
- it becomes `["driven = true", "driven = swap"], ["driven = false", "driven = true"], ["driven = swap", "driven = false"]]:`;
- **why:** the new sedan has no `drive` key, so part F's own check that each replacement changes the text (`:505-507`) would fail.
  - The new sedan holds exactly one `driven = true` and one `driven = false`, written with one space each side, and no comment holds either. The three steps swap them, so the test vehicle drives its rear wheels: `drive()` gives `Rear`, the line part F expects (`:561-562`).
  - `radius_m = 0.32` stands on both axles, so `:503`'s replacement changes both, and `wheel_radius()`, the first axle's, gives 0.34 (`:571`). The wheelbase stays 2.70 and the power 85 (`:561-562`).
- Before relying on that, I read part F again as T-2150 left it. The handoff names the line and its reason.

**The menu's label for a mixed drive (approved by the coordinator at 15:28Z, with this wording).**

- The vehicle step shows `texts.text("menu.vehicle.drive." + entry["drive"])` (`main.gd:800`), and a missing text is shown as its key (`texts.gd:51-52`). So the word "mixed" needs a text.
- Two edits outside my files. T-2150 adds rows and keys to the same two files first, so each is found by its text after T-2150's approval:
  - `data/text/texts.csv`: after `menu.vehicle.drive.all,"all-wheel drive"` (`:103` today), the line `menu.vehicle.drive.mixed,"front and rear drive, not on every axle"`. T-2183's rows (`:61-64`) are not touched. The text holds none of `CLAIMS` (`texts.rs:21`);
  - `crates/sim-core/tests/texts.rs`: in `MENU_KEYS` (`:23`), `"menu.vehicle.drive.mixed",` after `"menu.vehicle.drive.all",` (`:36` today), and the array's length one more than I find then. It is 18 today.
- **Both in step 15, together, and only if T-2183's task file says `status: done`:**
  - the rule covers all of `texts.csv` (15:28Z);
  - the key cannot go in alone, since the test fails on a key with no text (`texts.rs:145-147`).

**A new game check without a screen: `game/tests/wheels.tscn` and `wheels.gd`.** They are mine, new files under `driving-simulator/`, shaped like `drawing.tscn` and `drawing.gd`: one node with the script, which instantiates `main.tscn` and runs after it (`process_priority = 100`). The script:

- sets `_main.vehicle_file` (`main.gd:119`) to `ProjectSettings.globalize_path("res://../crates/sim-core/tests/vehicles/three-axle.toml")`, an absolute path as the menu's choice gives (`:847`). It then starts "free" and drives off with some throttle and steer;
- **every frame after the first state:**
  - `_car.wheel_count()` is 6, and each tyre's radius and width are its axle's numbers from the file, within 1e-6;
  - for i from 0 to 5, each wheel's pivot is within 1e-4 m of `sim.wheel_center(i)`;
  - each pivot's rotation is within 1e-4 rad of `Quaternion(Vector3.UP, -sim.wheel_steer(i))`, and each spinner's within 1e-4 rad of `Quaternion(Vector3.RIGHT, -sim.wheel_spin(i))`, both by `Quaternion.angle_to`.

  Godot may give a turn back as other Euler angles: a spin past a quarter turn reads as a smaller x with y and z at π. So the check compares rotations, not angles, and ordinary rounding fits inside the tolerances;
- **after two seconds:**
  - `sim.wheel_spin(4)` is not 0, so the wheels turn;
  - `sim.wheel_steer(0)` is not 0, `sim.wheel_steer(2)` is within 1e-6 of 0.7 × `sim.wheel_steer(0)`, and `sim.wheel_steer(4)` is 0. The axles' shares are compared on the simulation's values, and the drawing on the rotations above;
- **the drive's label:** in `_main.sim.vehicle_files(<the test folder>)`, the entry of `three-axle.toml` has "drive" equal to "mixed", and `_main.texts.text("menu.vehicle.drive.mixed")` is a text, not the key;
- **then the sedan,** started as the menu's choice starts a vehicle, `vehicle_file` set and then `start_exercise` (`main.gd:847-849`, `:238`): four wheels of 0.32 by 0.21, all four following the simulation. Then the three-axle file again: six wheels again;
- it prints `WHEELS OK …` or `WHEELS FAIL …` and exits 0 or 1. The command: `./run.sh --headless --log-file "$PWD/local/logs/wheels.log" res://tests/wheels.tscn --quit-after 2400`.
- **A run passes only with its printed `WHEELS OK` line,** since a scene that never reaches its end exits 0 at `--quit-after` (`README.md:158`). The same holds for every game check this plan runs: each counts by its OK line, never by the exit code alone.
- The vehicles page documents it with its command, as `docs/architecture.md:113-115` documents the traffic checks.
- T-2209's check (spec `:716-718`) stays its own: parts, twin tyres and lamps drawn from the description.

### 3.5 What the player sees; menus and settings

This criterion adds no menu screen and no setting, and the handoff says so (the owner's reminder of 2026-12-07). What the player sees:

- the sedan as before, with its four wheels and its line in the vehicle step;
- a vehicle file with more axles, put in `data/vehicles/`, listed with its numbers and drawn with all its wheels, each at its own size;
- a vehicle driven at both ends but not on every axle, listed with the new label (approved at 15:28Z);
- a vehicle with variants, driven as its first.

**What still has no screen:**

- choosing a variant (T-2215);
- choosing a trailer (T-2215);
- a unit's own controls (T-2212, and the controls page T-2231);
- the class, which the rules will read (T-2214, T-2222).

## 4. Order of work in the BUILD stage

Every command runs through `nix develop --command …` from the root, one per call, and never longer than nine minutes; a narrower one otherwise.

1. **Wait for the word.** HOLD-BUILD, as the coordinator rewrote it after 16:09Z: "the build waits for: (1) T-2150 APPROVED; (2) T-2229 with no open build window (not started, or approved). Agreed order (16:1xZ): first to its first edit keeps its window."
   - I check `project/tasks/T-2150.md` and `project/tasks/T-2229.md`, and read the build turn's notes, which say which of the two orders happened (16:09Z).
   - Before the first edit I tell awsmdb-0f what HOLD-BUILD asks: "T-2203 starts now; T-2229's first edit waits until T-2203 is approved".
   - I did not create HOLD-BUILD, so I delete it only if the build turn tells me to.
2. **Read the shared files as they are then.**
   - The statuses of T-2100, T-2183 and T-2229, and their work logs since this plan. If T-2229 went first, it is approved and its files are as its approval left them. I also read the versions (the snapshot's 8, the protocol's 10, the replay's 6) and count the drives (34).
   - `git diff` on the bridge's `lib.rs`, `main.gd`, `crates/sim-core/src/lib.rs`, `snapshot.rs`, `menu.gd`, `texts.csv` and `texts.rs`, to place my replacements away from other hunks, T-2150's new rows and keys in the last two among them.
   - `main.gd` and the bridge against their reviewed copies, with `t2203.py lines` (4.3). Every line that differs before my first edit is then known to be another task's.
3. **The baseline's "before," the last thing before the first edit** (4.3, phase B). Anything unexplained stops me here, before any edit, with a report.
4. **Tests first, failing** (section 5). They are written against the new API, so each crate's tests fail, to compile at first. I log that. Until my first edit outside test code, a change by another task to a file of the manifest means phase B is taken again (4.3).
5. **`params.rs`, the new `sedan.toml` and the menu check's one line,** in one change. I read part F again first. Then `params_tests.rs` passes.
6. **`vehicle/mod.rs`.** Then `wheel_tests.rs`, the module's own tests and `tests/axles.rs` pass.
7. **sim-core's other files:**
   - `lib.rs`:
     - one added line, `pub use vehicle::TrailerParams;`, just above `pub use vehicle::{` (`:47`), by an exact replacement of that one line with itself and mine. rustfmt orders a plain path ahead of a braced list, and `cargo fmt --check` confirms it. A trailer's description is used by no code of the crate yet, so without the export clippy's `dead_code` fails under `-D warnings`;
     - the two view lines, `:405` and `:483` (3.2, item 13);
   - the existing tests that read the old keys;
   - `snapshot.rs` waits for step 15 (3.3).
8. **sim-protocol:** `lib.rs` (the types, the doc, the tests), `codec.rs` (11), and `timeline.rs`'s test helper.
9. **sim-server:** `convert.rs` and `host.rs`; `tests/server.rs:123` and `tests/replay.rs:298`; the new `tests/axles.rs`.
10. **godot-bridge:** the lines of 3.4.
11. **`car_model.gd` and the new wheels check.** The check fails at its six-wheel step, since `main.gd` still builds four, and at the label, since the text is not there yet. I log both as its failing first.
12. **Checks, with `main.gd` untouched:**
    - `cargo fmt --check`;
    - `cargo clippy --all-targets -- -D warnings` on sim-core, sim-protocol, sim-server and godot-bridge;
    - `cargo test` for sim-core, sim-protocol and sim-server, by crate, or by test target if a crate runs past nine minutes. They include every recorded drive through `sim-headless --check`, the texts test, the provenance test and, under sim-server, the recorder's three tests;
    - the game's checks without a screen, each counted by its printed OK line:
      - the eleven of `README.md:114-151`: the menu check goes through its new line, and the sedan through the compatible model. The menu check's command is a chain (`README.md:151`), so I run its parts one per call: the folder, then the run directory, then `run.sh` with that directory;
      - the traffic check of `docs/architecture.md:113-115`, whose step B2 at 120 frames a second is a known defect of another task;
    - no game check runs while a baseline capture runs, since each start of `run.sh` writes the pack again (`run.sh:22-23`).
13. **The axle's cost and the module's size** (4.1, 4.2).
14. **The pages,** the vehicles page and the messages page, then `track docs touch T-2203 tech <page>` for each, then the docs lint. The sim-core page's sentence waits for step 15.
15. **The gated last steps,** each made by exact replacement, found by its text:
    - (a) **`main.gd`'s three lines** (3.4), by awsmdb-0f's word of 02:33Z, which stands (15:28Z);
    - (b) **`snapshot.rs`'s two lines and the sim-core page's sentence** (3.3, 6), only if `project/tasks/T-2183.md` says `status: done` when I reach this step (15:28Z). The page then gets `track docs touch T-2203 tech docs/driving-simulator/sim-core/README.md` and the docs lint;
    - (c) **the label's two lines,** in `texts.csv` and `texts.rs` (3.4), approved at 15:28Z, made together and under (b)'s condition.

    **Then the final checks of what step 15 changed** (round 4), since step 12 ran before these lines existed:
    - `cargo fmt --check`, and `cargo clippy --all-targets -- -D warnings` on sim-core;
    - `cargo test -p sim-core`, whole if it runs under nine minutes; otherwise its library tests, which hold the snapshot's own tests (`snapshot.rs:178-184`), with `--test texts` and `--test axles`;
    - the sim-server tests that encode or decode snapshots, replays and checkpoints: `cargo test -p sim-server`, whole if it runs under nine minutes; otherwise its library tests, which hold the checkpoint's, with `--test replay`, `--test axles`, `--test timeline` and `--test server`.

    If T-2183's task file does not say `status: done`, or the build turn's notes withdraw the word for (a):
    - I make none of the lines that condition holds back;
    - I run the baseline compare on what is built;
    - I write QUESTION.md and stop with no handoff. The coordinator then gets the word (15:28Z);
    - I never make such an edit on my own. I never hand off a vehicle whose wheels past the fourth stand still, a snapshot whose layout changed under its old number, or a menu line that shows a key.
16. **After the last change:**
    - every game check without a screen again, the wheels check among them, which now passes with its OK line;
    - pictures through the guarded script, at most three runs. Exit 3 means the owner is at the machine: no picture is taken or claimed. I look at the sedan's four wheels and at every changed picture.
17. **The baseline's "after," after the last edit** (4.3, phase A). Any difference blocks the handoff, as 4.3 says. No message is sent here: under the order, T-2229's first edit waits for T-2203's approval, not for this capture.
18. **Evidence and handoff:**
    - `track set T-2203 links.code=… links.tests=…`, with paths only; `track tick` only with evidence; `track check --no-git`;
    - then the three-part handoff. It names:
      - every line I changed or added in `main.gd`, in the bridge's `lib.rs`, in `texts.csv` and `texts.rs`, from the comparison with the reviewed copies and `git diff`, with the word that allowed each;
      - the menu check's line and its reason;
      - the snapshot's and the protocol's new numbers, and that recordings made before are refused;
      - the module boundaries kept: the description and the unit stay in `vehicle/`; the view and the protocol carry lists; no new module, crate or dependency;
      - the baseline's provenance and results (4.3): T-2183's three drives named, and every file outside my list that changed between the manifests, with whose it is;
      - what an axle costs, how it was measured, and the module's size against the guide;
      - that no menu screen or setting was added, and what still has no screen (3.5);
      - that it was built by Claude Opus 5.5, with Codex gpt-6-astra as reviewer.

### 4.1 What an axle costs, and how it is measured

`tests/axles.rs` gets one `#[ignore]`d test, `an_axle_costs`, which does not run in the suite. It builds units of two to five axles, alike but for the axles, from one generator.

- **Time:** `Sim::step` over 3,000 ticks, five runs each, in a release build, driving free on the training ground. That is a whole tick, not the vehicle alone as H11 timed. It prints microseconds a tick, and microseconds per axle by least squares.
- **Size:** the snapshot's bytes for each count, exact. The difference per axle is the controller's two wheels plus the axle's description in the configuration.
- **Command:** `cargo test --release --manifest-path driving-simulator/Cargo.toml -p sim-core --test axles an_axle_costs -- --ignored --nocapture`.
- **Recorded:** on the vehicles page, with the machine, the OS and the date, as T-2202 recorded the input's sizes (`sim-vehicles/README.md:169-173`).
- These are this build's own numbers. H11's 0.15 µs and 396 bytes (spec `:766-769`) measured another scope, and are quoted only as that.

### 4.2 The vehicle module against the size guide

- **What is counted:** after the last change, the production lines of `vehicle/params.rs` and `vehicle/mod.rs`, by the page's rule (`modules.md:34-37`):
  - `params_tests.rs` and `wheel_tests.rs` are left out by name;
  - inline test code is left out; comments and blank lines count.
- **How (round 4):** with the repository's own counter, not one of mine. `t2203.py size` loads `tools/module-graph.py` by its path and calls its `count(code_only(src))` on each file, taking the production figure (section 2, the size tool).
  - It runs with `python3 -B`, so no cache is written beside the tool.
  - Its report, which reads AwsmDB's server, is not run.
  - The page's own figures come from the same counter (`modules.md:40`).
- **Where:** the handoff gives each file's count and the module's, against 1,500 and 2,500 (`:26-28`).
- A file of 750 lines or more belongs in the page's table, whose data is `project/module-sizes.yaml`, written by `track build`. That is not mine to change, so the handoff names it to the planning session. I expect neither file to reach 750.

### 4.3 The baseline gate (strict since round 4)

**The tool:** one script of mine in the scratch directory, `t2203.py`. It runs with `python3 -B`, so no cache is written beside any file of the repository, and writes only into the scratch directory. Its commands:

- `manifest <out>`: in `driving-simulator/`, every file that `find crates data Cargo.toml Cargo.lock -type f` lists, sorted bytewise, each written as a line the way `shasum -a 256` writes it. It prints the count and the first 16 hex digits of those lines' sha256: the figure of `baseline/README.md:14-18`, made one command per call;
- `exe <out>`: the sha256 of `target/debug/sim-headless`, and the build id inside it, `sim-core/<version>+<16 hex>` (`snapshot.rs:23-28`, `build.rs:32`);
- `pack <out>`: the sha256 of `local/worlds/district.network`, read only;
- `drives <before> <after>`: each drive's ticks, path hash, fault count and fault hash, read by `baseline.py`'s own `read()` (`:47-64`), the same in both captures, with every drive on both sides. It exits 1 otherwise. For each drive that differs it prints the first tick where the two outputs part. It also lists the drives whose other printed lines differ, beyond the `# final_tick` line that holds the state hash;
- `lines <a> <b>`: a unified diff of two files;
- `size <file>…`: the count of 4.2.

**One bracket, the same in both phases:**

1. `manifest` to `<phase>-m1.txt`.
2. `cargo build --manifest-path driving-simulator/Cargo.toml -p sim-server -p district-gen`.
3. **The pack:** the generator, as `baseline/README.md:24` gives it. It writes the pack again, as every start of `run.sh` does (`run.sh:22-23`), and prints its fingerprint, which I keep (`district-gen/src/main.rs:26-34`). Then `pack` to `<phase>-p1.txt`.
4. `exe` to `<phase>-e1.txt`.
5. `python3 -B project/reviews/T-2151/baseline/baseline.py capture <scratch>/baseline-<phase>`: every drive's own `--check` passes. Every Python run of this gate takes `-B`.
6. `exe` to `<phase>-e2.txt` and `pack` to `<phase>-p2.txt`: the executable and the pack are the same as in 4 and 3. So the binary that ran is the one the bracket built, all through the capture.
7. `manifest` to `<phase>-m2.txt`: the same as 1, so the sources did not move between the manifest, the build and the capture.

If 6 or 7 finds a difference, the whole bracket runs again from 1, building and capturing again. After three tries the shared tree is too busy: in phase B I stop with a report; in phase A I write QUESTION.md and stop.

**Phase B, right before my first edit (step 3):**

- the bracket, labelled `before`;
- **the fingerprint** printed in step 3 is compared with `c8d40bfd0edbb880`, the tables' pack (`baseline/README.md:17-18`). If it differs, B's compare below says whether any district drive moved, and the handoff names the new fingerprint;
- `python3 -B project/reviews/T-2151/baseline/added-T-2202/added.py compare <scratch>/baseline-before`, kept whole as `added-before.txt`. Each line must be explained by name:
  - **T-2183's three new drives,** "in neither table (a new drive)", and nothing else from it. Its records say the 31 earlier drives keep their paths and faults, the two route drives included (`project/work/T-2183.md:35`, `:57`);
  - if T-2229 went first, its approved change is in the tree: the drives its records say it recorded again, `district-contact` and `district-route-traffic-clean` by the list of 16:10Z, and only those;
  - any other line stops me before the first edit.

  These lines describe the tree before my change against the tables of 2026-12-06. They are not evidence about my change: that evidence is phase B against phase A.
- **Until my first edit outside test code (step 5),** a change by another task to a file of the manifest means the bracket is taken again. My test files are then in the tree, and sim-headless compiles none of them. Test code here means files in a `tests/` folder, files named `*_tests.rs`, the `#[cfg(test)]` lines that declare them, and `game/tests/`.

**Phase A, after the last edit (step 17):**

- the bracket, labelled `after`. The build id is new, since the sources changed;
- the fingerprint the same as phase B's;
- `added.py compare <scratch>/baseline-after`, kept as `added-after.txt`;
- `t2203.py drives baseline-before baseline-after`;
- `before-m1.txt` compared with `after-m1.txt`, line by line: every changed file is on my list (section 7), or the handoff names it and whose it is.

**The bar, with no exception (round 4):**

- every drive of phase A has phase B's ticks, path hash, fault count and fault hash;
- `added-after.txt` is the same as `added-before.txt`, line for line;
- the pack's fingerprint and bytes are the same in both phases.

The faults are compared by `baseline.py`'s fields: a fault's tick, kind, place, tier and points, and the finish's and the stop signal's ticks (`baseline.py:43-44`). A drive's own `--check` reads only the faults' kinds and whether it finished (`sim-headless.rs:87-102`), so it is never offered as evidence for a drive. No drive is recorded again to make the compare pass.

**When a drive differs:**

- `t2203.py drives` names it and the first tick where the two outputs part, and the manifests' line-by-line compare names every file that changed in between.
- **If no file outside my list changed:** the difference is my change's. I find its cause in my code, fix it, and take phase A again. A difference I cannot remove stops the handoff, with QUESTION.md.
- **If another task's file changed in between:** the compare no longer isolates my change, whatever that task's records say. I write QUESTION.md with each drive, the first tick where it parts and the other task's files, and stop with no handoff.
- **Not offered as evidence for a changed drive:** another task's records, the manifests or `--check`.

**When every drive is the same and another task's file changed in between** (a reading, flagged), for example a text, a setting or a file the binary does not compile:

- the bar is met, since every path and every fault is the same;
- the handoff names each such file and whose it is (the note of 02:32Z).

The reviewer's objection was to accepting changed outputs (`plan-3.answer.json`, its disagreement). Here no output changed, and nothing is accepted on anyone's word.

**Keeping the window clean: a precondition the coordinator enforces (16:09Z).**

- **The window** runs from phase B, right before my first edit, to my last phase A. A fix after the external review changes my files again and takes phase A again, so in practice the window lasts until my approval.
- **T-2229 cannot edit inside it.** The order, given at 16:09Z and agreed by T-2229's session at 16:10Z: whichever of T-2203 and T-2229 makes its first edit under `driving-simulator/crates/` or `driving-simulator/data/` first keeps its window, and the other's first edit waits until that task is approved. The coordinator enforces it through HOLD-BUILD (step 1).
  - If I start first, T-2229's first edit waits until T-2203 is approved.
  - If T-2229 starts first, my phase B is taken after its approval, and its change is in both captures.
  - The build turn's notes say which happened.
- **T-2229's files,** as the coordinator lists them (16:10Z):
  - `crates/sim-core/src/traffic.rs`, `traffic_map.rs` and `traffic_tests.rs`, and `crates/sim-core/tests/traffic_replay.rs`;
  - `data/traffic/default.toml`, and `data/scenarios/district-contact.toml` and `district-route-traffic-clean.toml`;
  - the contact drive's comment in `crates/sim-server/examples/record_district.rs`.

  The order keeps them out of my window. If one moved inside it anyway, my manifests would name it.
- **The other tasks that could still write under `crates/` or `data/`** are those of section 2's registry:
  - T-2150's build is over before mine starts, since HOLD-BUILD's first condition is its approval;
  - T-2100's file there is the bridge's `lib.rs`, which sim-headless does not compile (section 2). A fix to it in T-2100's review changes no drive, and the handoff names it;
  - T-2183 is in review now. If it is not approved before my build starts, a fix in its review could land inside my window. That is the one way left for another task's change to reach a file sim-headless compiles (`rules.rs`, `street.rs`, `snapshot.rs`) or a drive (`data/scenarios/`). If one lands and every drive is the same, the handoff names its files. If a drive differs, I stop with QUESTION.md and no handoff, as above. My step 15 needs T-2183 done in any case (15:28Z).
- **Why the order is needed:** once two changes are in the checkout, neither task can make a clean compare again without undoing the other's files. AGENTS.md rules out a stash or a worktree, and my brief rules out copies of the tree outside the repository. T-2229's own captures, before its first edit and after its last (`project/work/T-2229.md:29`, `:35`), need the same.

A "before" cannot be taken again after my first edit outside test code, since AGENTS.md forbids a stash or a worktree. So a difference that is not allowed is not explained away.

## 5. Tests, written failing first

### New files

**`crates/sim-core/src/vehicle/params_tests.rs`** (`#[cfg(test)] mod params_tests;` in `mod.rs`, like `street_tests.rs`):

- **`the_sedan_file_parses_in_the_new_shape`:**
  - class car; two axles, the front steered (1.0) and driven, the rear with the handbrake;
  - brake shares 0.70 and 0.30; one shape; scheme `automatic_v0`;
  - `wheelbase_m()` = 2.70 and `drive()` = Front; no hitch, no variant, no chosen variant.
- **`each_wrong_value_is_refused_by_its_name_and_value`:** a table of edits to the sedan's text, each with the words its refusal must hold (the key or entry, and the value found):
  - the rear axle removed; an unknown group word; shares summing to 0.9;
  - no driven axle; no steered axle; axles out of order; the first axle not at 0; six axles, 12 wheels;
  - `steer = 1.5`; `steer = nan`;
  - no shape; a shape with `to_m[2] = inf`; a shape with `from_m[0] = nan`; a shape with no depth; a shape from −3e38 to 3e38 along z;
  - a radius above the centre of mass; an unknown class word;
  - an unknown key, `wheelbase_m` at the top; `[cab]`, a later section;
  - a hitch at 0;
  - a variant key named twice; an empty variant key; an empty variant name; a variant without its `[drivetrain]`; a variant whose lock is 70, refused as "variant <key>: steering.max_angle_deg must be below 60, found 70";
  - a file that gives `chosen_variant`;
  - a handbrake force with no handbrake axle;
  - a trailer's coupling at 0; a trailer's axle driven; a trailer with a front group; a trailer's `[brakes]`, a later section.
- **`the_first_variant_is_applied_and_a_variant_replaces_its_two_tables_and_nothing_else`:** the sedan's text with two variants, each with both tables.
  - `from_toml` gives the first variant's `[steering]` and `[drivetrain]` and `chosen_variant` its key. Every other field equals the sedan's without variants, the variant list aside.
  - `with_variant` of the second gives that one's two tables and key, and nothing else changes. Applied to the first's result, it gives the same as applied to the second.
  - An unknown key is refused by name.
- **`a_restored_description_must_be_its_chosen_variants`.** `check()` refuses each of these, taken from `from_toml`'s result:
  - a key that names no variant;
  - tables changed from the chosen variant's, for example the applied `drivetrain.max_power_kw` alone;
  - a vehicle with variants and no chosen key;
  - a chosen key on a vehicle without variants.

  The results of `from_toml` and `with_variant` are accepted, and so is a variant whose own table was changed and then applied again with `with_variant`.
- **`the_drive_is_summed_up_in_four_words`:**
  - the sedan gives Front;
  - part F's test vehicle, made by the menu check's three replacements on the sedan's text, gives Rear;
  - every axle driven gives All;
  - the reviewer's case, a driven front axle, a driven rear axle and an undriven rear axle, gives Mixed.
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
- **`a_unit_takes_each_axles_own_numbers`,** on the three-axle file:
  - six wheels; each wheel's radius is its axle's; each hard point at its axle's half track and at the z of 3.2, items 4 and 6; each static load its group's share over its axles;
  - `friction_slip` 0.9 on the twin axle's wheels and the file's own on the others; `side_friction_stiffness` 4/6 on all;
  - two colliders on the chassis, with the half sizes and centres of 3.2, item 10;
  - the outline's corners by the reading: the front edge at the first shape's front, centred on its centre line;
  - after steering ticks: wheels 0 and 1 hold −s, wheels 2 and 3 −(s × 0.7), wheels 4 and 5 0.0; the view's steer is s, s × 0.7 and 0.0;
  - **its forces, a mixed drive:** the engine force on wheels 0, 1, 4 and 5 only, each `traction / 4`; the park lock on those four only; each axle's brake by its share; the handbrake only on axle 3.
  - Also a generated unit whose first shape is off the centre line (x from −0.8 to 1.0): its outline is centred at x = 0.1.
- **`the_reviewers_mixed_layout_drives_the_axles_it_names`:** a generated unit, a driven front axle, a driven rear axle and an undriven rear axle. The engine force goes on wheels 0 to 3, each `traction / 4`, and wheels 4 and 5 get none and no park lock; `drive()` gives Mixed.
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
    - |v| < 0.01 for every sample from the sixth on. The sixth is taken after tick 6, which is 0.1 s.
  - **If the real code misses a mark:** the measurement ran on the spike's rig, not on `Vehicle::new`. So I first compare the generated unit with `rigid()` number by number. If the code is what misses, I stop and write QUESTION.md with the samples. The marks are the criterion's and not mine to loosen.
- **The module's own test of damaged cars** (`mod.rs:511-545`) gains, in its table:
  - a front wheel turned 0.3 rad while the steering is 0;
  - a rear wheel turned 0.1 rad;
  - a wheel whose angle is NaN;
  - on the three-axle unit after steering, a wheel of the 0.7 axle given the whole angle.

  Each must be refused. A new car, and the three-axle unit after steering, are accepted.

**`crates/sim-core/tests/vehicles/three-axle.toml`.** A test folder, never `data/vehicles/`; it holds the sections this version reads.

- **Its axles:**
  - a front group of two axles: axle 1 steered by 1.0 and driven, axle 2 steered by 0.7 and not driven;
  - a rear group of one driven axle, with twin tyres, its own `friction = 0.9` and the handbrake.
- **Three wheel sizes,** one per axle, for example 0.48 × 0.30, 0.46 × 0.28 and 0.50 × 0.32.
- **Two shapes:** a cab as the first, shorter than the body and at its front; a box behind it.
- **Two variants,** "standard" and "slow", each with both tables; "slow" has a lower steering rate.
- **A header** in the provenance test's format, saying its numbers are the test's own and copy no vehicle.

**`crates/sim-core/tests/axles.rs`:**

- **`a_three_axle_vehicle_file_drives_with_no_change_to_the_code`.** It builds a `Sim` from `SimConfig { vehicle, ..common::sedan() }` with the file's vehicle. Then:
  1. the configuration holds the "standard" variant's tables and key;
  2. six wheels in the view, all on the ground after a second in P, standing (|v| < 0.01 m/s);
  3. D with the brake;
  4. full throttle for 10 s: above 20 km/h;
  5. full right lock for 3 s: the heading changed by more than 30 degrees;
  6. full brake: standing within 6 s;
  7. P.

  The numbers are mine, set now, with margin for a heavy unit.
- **`a_three_axle_snapshot_restores_with_its_view_and_goes_on_the_same`:**
  - drive with the wheel turned, so the 0.7 axle holds a non-zero angle; snapshot; restore;
  - the restored simulation's `vehicle()` equals the original's at once, before any tick, the six wheels' steer included, and its configuration keeps the chosen key;
  - then both take the same 120 inputs, and their snapshots are equal.
- **`an_axle_costs`,** `#[ignore]`, as 4.1 says.

**`crates/sim-server/tests/axles.rs`:**

- a host with the three-axle vehicle: the welcome has three axles with the file's sizes, and a lockstep state has six wheels;
- offered to that host, and refused for "dimensions": a replay and a checkpoint of the sedan; of the same unit with axle 3's radius changed; of the same unit with axle 3's width changed;
- **the same unit with another engine is restored,** as `tests/replay.rs:296-304` does for the sedan, made so that its description stays its variant's (round 4):
  - the chosen variant's own `drivetrain.max_power_kw` is changed in the variant list, then applied again with `with_variant("standard")`;
  - `Sim::new` checks the description first (`lib.rs:245-248`). Changing only the applied table would be refused there, before any drawing check, which `a_restored_description_must_be_its_chosen_variants` tests;
  - the restored checkpoint is accepted, since only the drawing needs the same sizes.

**`game/tests/wheels.tscn` and `wheels.gd`:** as 3.4 says. Godot adds `wheels.gd.uid` when `run.sh` imports the project.

### Existing tests that change

- `params.rs`'s tests: moved, as above.
- `vehicle/mod.rs`'s tests: `car.view(&physics)` becomes `car.view(&params, &physics)` (`:486`, `:493`, `:500`, `:508`); the damages table grows, as above.
- `crates/sim-protocol/src/lib.rs`:
  - the round-trip values at `:548-553` and `:625-631`;
  - in the versions test (`:744`), only the expected message at `:763` changes, to "this side speaks version 11". Its client of version 9 stays, since the comment at `:752-753` is still true of it. The refusal of any other version is already tested at `:745-751`.
- `timeline.rs:124-129`: `vec![…; 4]`.
- `crates/sim-server/tests/server.rs:123`: the welcome's two axles of 0.32 by 0.21.
- `crates/sim-server/tests/replay.rs:298`: `drivetrain.max_power_kw`. The sedan has no variants, so changing the applied table alone stays valid there.
- `crates/sim-core/tests/texts.rs`: the one key of 3.4, approved at 15:28Z, made in step 15 with its row.

## 6. Documentation

**`docs/driving-simulator/sim-vehicles/README.md`:**

- **Frontmatter:** `spec:` lists `SPEC-sim-vehicles`, which settles `spec.page` for it; T-2203 joins `tasks`.
- **In short:** a vehicle is described by its file.
- **New rules under How it behaves,** marked T-2203:
  - the file's form, and its refusals by name and value;
  - one to five axles of two wheels each, and as many wheels in the view, the protocol and the drawing;
  - the sideways share, and W1's result;
  - variants: each gives both tables, the first drives unless another is chosen, and its key is in the configuration;
  - the drive's four summaries in the vehicle step;
  - a trailer's file is read and checked, and not yet driven.
- **The staged form** (3.1): the sections this version reads, and that `[cab]`, `[[draw]]`, a trailer's `[brakes]` and `[[control]]` are refused until their criteria.
- **Limits:** ten wheels at most.
- **The car model:** groups, shapes, the unit's frame, the outline, and each wheel's angle as its axle's share.
- **Drive and brakes:** brake shares by axle; the handbrake on the axles that have it; the engine force on the driven axles.
- **The sedan's numbers and the file's checks:** the new form, the new refusals, and the grades of the values the form adds.
- **A new section:** what an axle costs, with the measurement's command, machine and date.
- **Who can reach it:**
  - the welcome carries each axle's wheel size, and other axles are other dimensions;
  - a restored car's every wheel angle is checked, and so is its chosen variant;
  - its wheels' spin and suspension length are not, the gap below. The page makes no claim of a full audit.
- **What exists and Where:** the new tests, and the wheels check with its command.
- **Known gaps,** each with its task:
  - the class (T-2214, T-2222);
  - choosing a variant, listing variants, and the welcome's key (T-2215);
  - the hitch and the coupling (T-2211);
  - `liftable` (T-2212);
  - the steering wheel's turns, read by nothing yet (steering from a real wheel, T-2152);
  - twin tyres drawn, parts and lamps (T-2209);
  - a restored car's wheel spin and suspension length, unchecked; noted for the owner, no task yet.

**`docs/driving-simulator/sim-core/README.md`** (named in my brief; T-2101's page, done; T-2183's, in review): one sentence. At `:137`, "the format version 8" becomes 9. I find it by its text, in step 15 under its gate (3.3).

**`docs/driving-simulator/sim-core/messages.md`:**

- `:39`: version 11, and why;
- `:54`: the welcome gives each axle's wheel size;
- `:59`: the state's wheels are a list, as many as the vehicle has.

**Pages that stay as they are:**

- `driving-simulator/README.md` and `driving-simulator/docs/architecture.md`, where no sentence becomes false;
- `docs/driving-simulator/sim-game/README.md:37` and `:142-143`;
- `docs/driving-simulator/sim-rules/README.md`, which has no room left (03:32Z) and which this task does not need.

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
- `driving-simulator/crates/sim-core/src/lib.rs`: one added line, and `:405` and `:483` replaced (T-2101's file, done)
- `driving-simulator/crates/sim-core/src/snapshot.rs`: `FORMAT_VERSION` and my words in its history (T-2183's file, in review: step 15's gate)
- `driving-simulator/crates/sim-protocol/src/lib.rs` and `codec.rs`, and `timeline.rs`'s test helper
- `driving-simulator/crates/sim-server/src/convert.rs` and `host.rs`; `tests/server.rs` and `tests/replay.rs`, one line each
- `driving-simulator/crates/godot-bridge/src/lib.rs`: `:395`, `:434-446`, `:905-906`, `:924-934` (two lines added, three replaced) and one new function. My own lines, by the word of 02:28Z.
- `driving-simulator/game/car_model.gd`
- `driving-simulator/game/tests/menu.gd`: one line, by the word of 02:21Z
- `driving-simulator/game/main.gd`: three lines, by the word of 02:33Z
- `driving-simulator/data/text/texts.csv`: one line, and `driving-simulator/crates/sim-core/tests/texts.rs`: one key and the array's length. Approved at 15:28Z; both in step 15, under its gate.
- `docs/driving-simulator/sim-vehicles/README.md`; `docs/driving-simulator/sim-core/README.md` (one sentence, behind step 15's gate); `docs/driving-simulator/sim-core/messages.md`
- `project/tasks/T-2203.md` and `project/work/T-2203.md`, through the tracker only

**Not touched:**

- the traffic files, `traffic.rs` among them (T-2229's);
- `scenario.rs`, `tests/exercise.rs`, `examples/record_*.rs`, `tests/traffic_choice.rs` and `tests/scenarios.rs`: they call only `from_toml` and `body_box`, whose signatures stay;
- every recorded drive, and `data/scenarios/`;
- T-2183's other files: `rules.rs`, `data/rules/presets/default.toml`, `street.rs`, `street_tests.rs`, and its rows of `texts.csv`;
- the scripts under `project/reviews/T-2151/baseline/`, and `tools/module-graph.py`, which I only run or load;
- the settings script; `driving-simulator/README.md`; the sim-rules page; the spec.

## 8. Left out or deferred, and why

| Left out | Why | Whose |
|---|---|---|
| `[cab]` (the eye point, the mirrors) | Not in the criterion's list; refused as unknown until then | T-2222 |
| `[[draw]]` parts, lamps from the file, twin tyres drawn as two | The game drawing a vehicle from its description is its own criterion; `[[draw]]` refused until then | T-2209 |
| The welcome's axle place, track, and single or twin | Only the drawing of parts needs them; every state carries the wheels' centres | T-2209 |
| Any scheme but `automatic_v0`; the drivetrain's state; the table of forces | Later criteria. Here the forces keep today's rule, made general over axles | T-2204, T-2207, T-2208 |
| `turns_lock_to_lock` read by anything | Steering from a real wheel (spec `:372`); the welcome's turns for the instruments (spec `:600-601`) | T-2152; the welcome's turns: no task says (9.3) |
| A trailer's `[brakes]` and `[[control]]`; a trailer in the configuration; the joint; the hitch load in each spring's cap; rays that leave the combination out | *Trailers*, not *The description of a unit*; the two sections refused until then | T-2211, T-2212 |
| Trailer files under `data/trailers/` | The caravan here is a test's text | T-2213 |
| Choosing another variant in the menu; the catalogue's list of variants; the welcome's variant key (spec `:599`) | The screens and the catalogue. The non-graphical half is here (3.1): the first variant applied, its key in the configuration, `with_variant` | T-2215 |
| A recorded drive that names a variant | A scenario's key, in `scenario.rs`, which is not mine; no drive of a variant exists before the four vehicles | The task that first records one (T-2210 or T-2215) |
| Lifting an axle: `liftable` read, and N counting the axles down | A unit's own controls. Here every axle is down | T-2212 |
| The class read by the rules | Rules by class | T-2214, T-2222 |
| The game drawing parts, twin tyres and lamps from a three-axle file | T-2209's named evidence (spec `:716-718`). The wheels' number and sizes, and the drive's label, are checked here by `game/tests/wheels.tscn` | T-2209 |
| A restored car's wheel spin and suspension length checked | A gap of today's check that this task does not widen (3.2, item 13) | No task yet; noted for the owner (15:28Z) |
| The spec's stale numbers at `:598`, `:602-603` and `:607-608` (versions 9, 6 and 5; old line numbers) | The spec is the coordinator's to amend | The planning session |

## 9. For the planning session

1. **Answered at 16:09Z: the order of T-2203's and T-2229's builds** (the question of round 4, `QUESTION-plan-4-1.md`).
   - The order is my suggestion: whichever reaches its first edit under `crates/` or `data/` first keeps its window until its approval. It is enforced through HOLD-BUILD and agreed by T-2229's session (16:10Z). The plan names it as a precondition (4.3, step 1).
   - The strict gate stays, and the chain of short brackets is not planned.
   - **For your information, not a question:** if T-2183 is still in review when my build starts, a fix in its review is the one way left for another task's change to fall inside my window (4.3). If you want T-2183's fixes held while my window is open, or my start to wait for its approval, the build turn's notes can say so. Without either, a fix that moves a drive stops me with no handoff.
2. **Answered at 15:28Z:**
   - **the label:** yes, with my wording, both lines in step 15 (3.4);
   - **the gate:** only on `status: done` in T-2183's task file (3.3, step 15);
   - **the follow-up** on a restored wheel's spin and suspension length: noted for the owner, out of this task.
3. **For the record:**
   - **The turns in the welcome:** the owner asked for each vehicle's own steering-wheel turns (`T-2112.md:59`), and T-2151 and T-2153 hold them in the file (`T-2151.md:82`, `T-2153.md:67`, `:77`). No task says which one sends them in the welcome for the instruments (spec `:600-601`).
   - **The module's size:** if a vehicle file reaches 750 production lines, the page's table needs its row (4.2).
4. **Readings, flagged:**
   - **The variant's key** lives in the description that `SimConfig` holds, not in a field of its own (3.1).
   - **Each variant gives both tables,** as the spec's words say (`:190-191`).
   - **A phase A equal to phase B on every drive passes,** and the handoff names any other task's file that changed in between (4.3).
   - **The new game check** is documented on the vehicles page, not in `driving-simulator/README.md`.
   - **Kept from earlier rounds:** the axle's own `friction` key; the shapes' frame; the outline's placement; the handbrake shared by its axles; the replay's and the checkpoint's versions kept; the five added checks; a trailer's `[[shape]]` and `[tyres]`.
5. **No pictures are owed in this stage.** They come after the last change in the build: the sedan's four wheels.

## 10. Changes since round 3

The reviewer's answer is `project/reviews/T-2203/plan-3.answer.json`. Each point was checked against the repository in this session before it was taken.

### The disagreement: the baseline exception

**Adopted:** the exception is removed (4.3).

**The reviewer is right.** Plan 3 accepted a changed drive on three grounds (`plan-3.md:821-829`):
- another task's records;
- its files in the manifests;
- the drive's own `--check`.

That check reads only the faults' kinds and whether the drive finished (`sim-headless.rs:87-102`, read again in this session). It does not read the path or a fault's tick, place, tier or points, all of which `baseline.py` compares (`:42-44`). So a vehicle regression on those drives could have passed.

**Now:**
- every drive must match phase B, by `baseline.py`'s fields, with no exception;
- a difference with no other task's file changed is mine to fix, and is never re-recorded;
- a difference with another task's file changed stops the handoff, with QUESTION.md.

**With no other task's file changed inside my window, phase B against phase A is the comparison that isolates my change with the same inputs on both sides. When another task's file changes inside it, no such comparison can be made in this checkout,** so the reviewer's other branch applies: stop without handoff. Why it cannot be made another way:
- after my first edit, the tree without my change but with T-2229's could only be made by undoing files, which AGENTS.md's no-stash, no-worktree rule forbids;
- a copy of the tree in the scratch directory is ruled out by my brief: "Plans, round files and notes go there, nothing else outside the repo";
- running the old and new vehicle code side by side through the whole simulation would need a seam in sim-core for a second vehicle implementation, a production change beyond this task;
- a chain of short brackets, one around each part of my change, would let T-2229's edits fall between them. Each link would compare equal inputs, but the vehicle change would then be measured on the traffic before T-2229's change, not in the tree it ships in, while the spec's bar is a capture of the code right before the first change (spec `:199-206`). The coordinator declined it at 16:09Z, and it is not planned.

**To keep that stop from happening, the two builds never overlap.** The coordinator's order of 16:09Z, agreed by T-2229's session at 16:10Z and enforced through HOLD-BUILD, is a precondition of the plan (4.3, step 1). It answers the question this round raised: T-2229's build was to start on T-2183's approval (`project/work/T-2229.md:40`), the same event my step 15 waits for, and its own captures would have seen my edits too (`:29`, `:35`). The one way left for another task's change to reach my window is a fix in T-2183's review, and the rule above stops me if it moves a drive (4.3, 9.1).

**One reading added, flagged:** phase A equal to phase B on every drive passes even when another task's file changed in between. The handoff names each such file. No output changed, so nothing is accepted on a record.

**Also:** until my first edit outside test code, phase B can be taken again when another task's file changes (4.3). This shortens the time in which a confounding change can land, at no cost to the evidence.

### Missing points

1. **Final checks after step 15.** Adopted (step 15).
   - The reviewer is right: step 12 runs before the gated lines in `snapshot.rs`, `texts.csv` and `texts.rs` exist. Steps 16 and 17 run the game and the drives, not the format's tests or the texts test.
   - Now, after step 15: `cargo fmt --check`, clippy on sim-core, sim-core's tests (the snapshot's own at `snapshot.rs:178-184`, the texts test, `tests/axles.rs`) and sim-server's snapshot, replay and checkpoint tests. Each crate runs whole if under nine minutes, otherwise by target.
2. **The size counter.** Adopted (4.2, section 2, the size tool).
   - The reviewer is right that my brief does not forbid `tools/module-graph.py`; it only does not list it.
   - Its report reads AwsmDB's server, not the simulator (`module-graph.py:34-37`, `:1138`), so I do not run it as a program. `t2203.py size` loads it by path and calls its own `code_only` and `count` (`:247-290`, `:346-354`), the counter behind the page's figures (`modules.md:40`).
   - Loading it runs no report (`:1159-1160`). It only defines constants and functions, and loads `project_record`, whose imports at that time are `functools`, `os` and `sys` (`tools/project_record.py:15-17`). Only `default_root` calls that module (`module-graph.py:36`), and `t2203.py` never calls `default_root`.

### Risks

1. **Shared files are moving.** Kept and refreshed.
   - The lines of `main.gd`, `menu.gd`, `texts.csv` and `texts.gd` were read again at about 16:00Z, and every citation is updated. The reviewer saw them moved: `main.gd:307-311`, `:346-358`, `:795-800`; `menu.gd:498-508`, `:561-562`, `:570-571`, `:585-586`; `texts.csv:101-103`; `texts.gd:51-52`.
   - Every edit there is found by its text. The versions and statuses are read again before the first edit (step 2), and the capture provenance is complete (4.3).
2. **Signed zero, order and collider order.** Kept: the bit-for-bit test, the first collider by today's call, and all 34 drives compared on path and faults, with no exception and no drive recorded again (3.2, 4.3, 5).
3. **The three-axle file's restore test with another engine.** Adopted (section 5, `crates/sim-server/tests/axles.rs`).
   - The reviewer is right: `Sim::new` checks the description first (`lib.rs:245-248`), so changing only the applied `drivetrain.max_power_kw` would be refused before the drawing check.
   - The test now changes the chosen variant's own table and applies it again with `with_variant`. The refusal of the applied table alone is tested in `params_tests.rs`. The sedan's test, `tests/replay.rs:296-304`, stays valid, since the sedan has no variants.
4. **W1 described the spike.** Kept: W1 measured afresh through `Vehicle::new` with the criterion's marks, which are not loosened, and the axle's cost measured afresh (4.1, 5).
5. **The staged parser, and the steering check's reach.** Kept: the page and the tests speak of the sections this version reads. The steering check is not described as an audit of restored wheel state (3.2, item 13; 6).

### Not adopted

No point is refused or narrowed.

### Other changes of my own

- **The bridge's added line** names its binding `summary`, so `:930` reads `let drive = match summary {` without shadowing a value of the same name (3.4).
- **The coordinator's answer of 15:28Z** stands, but not for T-2229: its premise changed, the question went back, and the answer of 16:09Z replaces it (9.1).
- **The order of 16:09Z is written in as a precondition:**
  - the header;
  - section 2's registry, with the tasks that could still write under `crates/` or `data/`;
  - step 1's two conditions and its message, and step 2;
  - step 17, where no message is sent;
  - phase B's explanation;
  - 4.3's window, which names T-2229's files and the one way left, a fix in T-2183's review.
- **The brakes** are written in today's two forms, one for an axle without the handbrake and one for an axle with it (`mod.rs:276-283`). So the sedan's bits no longer rest on the premise that the service force is never −0.0 (3.2, item 12).
- **Facts added or made exact on reading again:**
  - no test names the snapshot's, the replay's or the checkpoint's number, while the protocol's versions test names its own (section 2, Formats; 3.3);
  - sim-server's dependencies (`crates/sim-server/Cargo.toml:9-18`);
  - what loading the size tool runs (`tools/project_record.py:55-56`);
  - in this section, that phase B against phase A is the isolating comparison whenever no other task's file changes inside the window.
- **T-2229's records of 15:17Z to 15:39Z** are added to the coordination list and to section 2's registry.
