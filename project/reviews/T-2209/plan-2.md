# T-2209, plan 2: the game draws a vehicle from its description

Planner: Claude Fable 5.2, 2026-12-10, round 2, after the plan reviewer's `revise`
(`project/reviews/T-2209/plan-1.answer.json`). This plan is whole: plan 1 is not needed beside it. Every fact was
read in this session and is quoted as file:line. Paths are relative to the repository's root; `crates/`, `game/`
and `data/` stand under `driving-simulator/`. The tree moves before the build: T-2204 is being built (the snapshot
already reads 10, `crates/sim-core/src/snapshot.rs:19`) and T-2251 follows it. So a line number says where a thing
stood on 2026-12-10, and the builder finds each by its text (section 12).

## 0. Is the task still worth doing as written

**Still needed.** One part is delivered: T-2203 sent each axle's wheel size and drew one wheel for each of the
simulation's (`crates/sim-protocol/src/lib.rs:285-290`, `game/car_model.gd:40-44`). The rest is open:

- the body's form, the cabin and the lamps are formulas in the game's script, such as
  `belt := bottom + 0.45 * (roof - bottom)` and lamps at `0.62` of the half width (`game/car_model.gd:32-57`);
- the driver's eye is a constant of the sedan, `driver.position = Vector3(-0.37, 0.62, 0.55)` (`game/main.gd:593`):
  "The driver's eye sits where it sits in the sedan, whatever the vehicle."
  (`docs/driving-simulator/sim-game/README.md:90`);
- twin tyres are one wheel: "The game draws every vehicle's body in the sedan's form, and twin tyres as one wheel.
  <!-- T-2209 -->" (`docs/driving-simulator/sim-vehicles/README.md:260`);
- a file may not say what is drawn: "`[cab]` (T-2222), `[[draw]]` (T-2209)" are refused
  (`docs/driving-simulator/sim-vehicles/description.md:64`), since `VehicleParams` refuses unknown keys
  (`crates/sim-core/src/vehicle/params.rs:24-25`).

No decision or amendment has overtaken the criterion (`project/specs/SPEC-sim-vehicles.md:716-718`). Two of its
words, "every unit", reach further than the simulation does today: 2.6 says what this build proves and what the
coordinator settles before it starts.

## 1. What the plan decides, in short

1. A vehicle's file gains three tables, `[[draw]]` (the parts), `[lamps]` (two heights) and `[cab]` (the driver's
   eye), given together or not at all. The sedan's file gets the numbers the game's formulas gave.
2. A new module of sim-core, `drawn`, below `vehicle`, holds their types, their checks and the rules that turn
   them into what is sent. A test crate compiles it alone, and a text test closes what that leaves open.
3. The welcome carries the whole drawn description in the model's frame: parts, axles (where, track, wheel size,
   each wheel's tyres), lamps and the eye. The game computes no place and no size of a vehicle.
4. `game/car_model.gd` builds what it is given; `game/main.gd` puts the driver's camera at the eye sent.
5. `Host::same_setup` compares everything drawn, so a recording of a vehicle drawn otherwise is refused (rule 5).
6. The protocol goes up once, and the snapshot once (a description is saved in every snapshot).
7. Evidence: a new check without a screen, `game/tests/vehicle_model.tscn`, beside `wheels.tscn`, which stays; and
   pictures: the sedan before and after, and two of the tests' three-axle vehicle.
8. Named and not built: a trailer's drawing, the variant's key, the steering wheel's turns (2.6, section 9).

## 2. The design

### 2.1 What a file gains

Only a vehicle's file (a trailer's: 2.6). The spec gives the meaning (`SPEC-sim-vehicles.md:181-188`): a part is "a
box in the unit's frame with a role and, optionally, how far its top face is set in at the front, the rear and the
sides"; the roles are `body`, `glass`, `cargo`, `bed`, `frame` and `trim`; lamps stand "on the front and rear faces
of the outline at the heights the file gives". The spec names `[cab]` and `[[draw]]` (`:158-159`), no key inside
them and no table for the lamps' heights. The keys are this plan's, inside the spec's words:

```toml
[cab]
eye_m = [-0.37, 1.17, 0.28]      # the driver's eye, in the unit's frame

[lamps]
front_m = 0.746                  # height above the ground of the lamps on the outline's front face
rear_m = 0.746                   # and on its rear face

[[draw]]
role = "body"                    # body, glass, cargo, bed, frame or trim
from_m = [-0.90, 0.422, -2.35]   # as a shape's: the corner nearest the left, the ground and the front
to_m = [0.90, 0.885, 2.35]
inset_front_m = 0.0              # optional, 0 when absent: how far the top face is set in at the front,
inset_rear_m = 0.0               # at the rear,
inset_sides_m = 0.0              # and at each side
```

The unit's frame is the shapes': "x to the right from the unit's middle line, y up from the ground, z backwards
from midway between the middles of a vehicle's two groups of axles" (`params.rs:5-7`).

**Together or not at all.** A file gives all three tables or none. One or two of them is refused, naming what is
given and what is missing. With none, sim-core makes the description itself:

- one `body` part, the outline's box (the spec's "inside what is drawn or equal to it", `:187-188`);
- no lamp;
- the eye at the middle of the outline's top face.

So the game is always sent a whole description and branches on nothing, and no pair of a given table with a made
one exists to go wrong. The checks of 2.2 run on the description as it will be sent, given or made.

Why the tables are not required: the vehicle texts written inside tests give none
(`crates/sim-core/src/vehicle/wheel_tests.rs:564-640`, `crates/sim-core/tests/axles.rs:97-167`, and T-2204's
`crates/sim-core/tests/vehicles/manual.toml`), and none of those files is the builder's. A test holds the shipped
data instead: every file under `data/vehicles/` gives its drawing.

**The sedan's numbers** are today's formulas worked out for its file (`data/vehicles/sedan.toml:29-36`: 4.70 by 1.80
by 1.45 m, clearance 0.15, centre of mass 0.55 high; wheels of 0.32, `:46`, `:63`; shape `:74-76`), to the
millimetre:

| What | From (`game/car_model.gd`, `game/main.gd`) | In the unit's frame |
|---|---|---|
| body part | `bottom` = floor + 0.85 × 0.32 (`:32`); `belt` = bottom + 0.45 × (roof − bottom) (`:33`) | `[-0.90, 0.422, -2.35]` to `[0.90, 0.885, 2.35]` |
| glass part | 1.8 × half width, 1.05 × half length, 0.08 × half length back (`:37-38`) | `[-0.81, 0.885, -1.046]` to `[0.81, 1.45, 1.422]` |
| lamps' height | bottom + 0.7 × (belt − bottom) (`:46`) | 0.746, front and rear |
| eye | `Vector3(-0.37, 0.62, 0.55)` from the centre of mass (`main.gd:593`) | `[-0.37, 1.17, 0.28]` |

The frame's origin is 0.27 m behind the sedan's centre of mass (wheelbase 2.70, share 0.60; `params.rs:507`), so the
eye sent comes out at today's (−0.37, 0.62, 0.55). Unrounded, the values are 0.8846, 0.74582, −1.04575 and 1.42175
(`plan-1.answer.json:64`): the new drawing differs from the old by under a millimetre, and the tests compare with
1 mm. The new values are grade D, a design choice (the sedan as the game drew it), said in a comment at the head of
each table, as rule 8 allows (`docs/driving-simulator/system-model.md:146-148`).

**The tests' three-axle file** (`crates/sim-core/tests/vehicles/three-axle.toml`) gains the three tables; no second
test file is added and nothing goes under `data/vehicles/`. It has two axles in its front group and one in its rear
group (`:24`, `:41`, `:58`), the third with twin tyres (`:63`); its body is 8.00 by 2.40 by 3.00 m, clearance 0.40
(`:14-21`), its first shape starts at z −4.30 (`:77-79`):

```toml
[cab]
eye_m = [-0.55, 2.30, -3.40]

[lamps]
front_m = 0.90
rear_m = 1.10

[[draw]]                         # the frame: the whole outline, under the cab and the box
role = "frame"
from_m = [-1.20, 0.75, -4.30]
to_m = [1.20, 0.90, 3.70]

[[draw]]                         # the cab below its windows
role = "body"
from_m = [-1.15, 0.90, -4.30]
to_m = [1.15, 1.90, -2.50]

[[draw]]                         # the cab's windows, the windscreen sloped
role = "glass"
from_m = [-1.15, 1.90, -4.30]
to_m = [1.15, 2.90, -2.50]
inset_front_m = 0.35
inset_sides_m = 0.05

[[draw]]
role = "cargo"
from_m = [-1.20, 0.90, -2.40]
to_m = [1.20, 3.00, 3.70]
```

Its four readers assert nothing these tables change (the file's header lists them, `:1-3`).

### 2.2 The checks

They run in `check_unit`, after `check_shapes` (`params.rs:394`), so a shape's refusal stays the first message: the
vehicle's tests edit the sedan's text wherever a needle stands (`vehicle/params_tests.rs:63-67`), and
`from_m = [-0.90,` (`:322`) will stand in the body part too. They run in the unit's frame, on the file's own
numbers, before anything is placed. Each refusal names the first wrong value, as the others do:

0. all three tables or none ("draw, lamps and cab are given together or not at all: found …, not …");
1. at most 32 parts ("draw: a unit has 32 parts at most, found 33"): the bound on what an edited file or snapshot can
   make the game build;
2. each part's `from_m` and `to_m` as a shape's are checked (`params.rs:793`): finite, `to` more than `from` on
   every axis, a finite size; the entry is "draw 2: ";
3. each inset finite and zero or more; front plus rear less than the part's length, and twice the sides less than
   its width, so the top face keeps a size;
4. **the cover**: the parts' ground plans together cover the outline's rectangle, within 1 mm. The outline is "the
   rectangle of the body's length and width, placed as the first shape is" (`SPEC-sim-vehicles.md:175-176`;
   `params.rs:523-524`, `:644`). The test cuts the rectangle along every part's edges and asks of each cell's middle
   whether a part holds it: at most 65 by 65 cells and 32 parts, at loading only. The refusal names the place bare;
5. `lamps.front_m` and `lamps.rear_m` finite, from the body's floor to its roof;
6. the eye finite, in the outline's box with its faces, and strictly inside no part but a `glass` one. The spec
   gives glass that meaning: "the cabin, which the driver's camera does not draw" (`:183-184`). The game's material
   draws both faces (`game/training_ground.gd:198-203`), so an eye inside a body part would look at its walls. The
   test is exact for a part with insets. The made eye lies on the made part's top face, the same number on both
   sides of the compare, so a file without tables passes for every outline.

`State::check` runs the description's check on every restored state (`crates/sim-core/src/lib.rs:149-150`), and
`Sim::new_on` on every new one (`:248-249`), so all seven hold for an edited snapshot as for a file. No rule asks
that a wheel stand inside the outline, for one tyre or two (`params.rs:722`), and none is added.

### 2.3 Where it is worked out: the module `sim-core/drawn`

A new file `crates/sim-core/src/drawn.rs` with `drawn_tests.rs` beside it, private to the crate, a leaf. It holds:

- the file's types `Part`, `Role` and `Lamps` (serde, unknown keys refused);
- the checks of 2.2, given the parts, the lamps and the eye as the file gave them or absent, and the outline's box;
- the made description of 2.1, and the placing into the model's frame (origin at the centre of mass, +x right, +y
  up, −z forward, as `Shape::placed` does it, `params.rs:659`): the parts, the ten lamps, the eye;
- the tyres of a wheel: one at 0 for a single tyre; for twin, two at ∓0.575 of one tyre's width from the wheel's
  centre (centre to centre 1.15 of a width);
- what comes out: `Drawn { parts, axles, lamps, eye }` with `DrawnPart`, `DrawnAxle`, `DrawnLamp` and `LampKind`.

**The lamps' rule** is the game's of today, moved as it is (`game/car_model.gd:51-57`), the same for every vehicle.
On the outline's box, 1 cm proud of its front and rear faces, at the file's height, by share of the half width:

| Kind | Face | Sideways | Size (m) |
|---|---|---|---|
| head | front | ±0.62 | 0.32 × 0.12 × 0.04 |
| brake | rear | ±0.62 | 0.30 × 0.12 × 0.04 |
| reversing | rear | ±0.30 | 0.12 × 0.10 × 0.04 |
| left, right | front and rear | −0.92, +0.92 | 0.12 × 0.10 × 0.05 |

`vehicle/params.rs` keeps what only it knows:

- three fields of `VehicleParams`, each `#[serde(default)]`: `draw: Vec<Part>`, `lamps: Option<Lamps>`,
  `cab: Option<Cab>`;
- the type `Cab { eye_m }`, unknown keys refused. It stays here because T-2222 adds the mirrors to it, which the
  rules read (`SPEC-sim-vehicles.md:158`, `:557`); a `mirrors` key is refused until then;
- the call of the check from `check_unit`;
- `pub fn drawn(&self) -> Drawn`: the outline and the frame's place handed to `drawn`, and the axles filled in from
  `self.axle`. An axle's middle at rest is (0, `radius_m` − `centre_of_mass_height_m`, `axle_place`)
  (`params.rs:486`), with its `track_m`, `radius_m`, `width_m` (one tyre's) and its tyres.

`crates/sim-core/src/lib.rs` gains `mod drawn;` (list at `:6-25`) and the re-export of what the conversion and the
tests name (`Drawn`, `DrawnAxle`, `DrawnLamp`, `DrawnPart`, `LampKind`, `Role`, `Part`, `Lamps`, and `Cab` beside
the vehicle's, `:49-50`). `vehicle/mod.rs` is not edited.

**Held by the compiler and by a text test**, as shared module rule 15 asks (`docs/awsmdb/modules.md:238`).
`crates/sim-core/tests/drawn_alone.rs` follows T-2204's `tests/drivetrain_alone.rs`:

- it takes the names `district_gen`, `libm`, `postcard`, `rapier3d`, `road_network` and `sim_core` as its own (as
  `drivetrain_alone.rs:12-20`), so a path to any of them finds nothing, and includes `../src/drawn.rs` by path;
- `KEPT` is `serde` and `toml`. toml cannot be hidden: the shared helper parses sim-core's manifest with it
  (`tests/alone/mod.rs:63-64`). So the compiler alone does not prove that `drawn.rs` uses no toml;
- `read_exactly` lists `tests/drawn_alone.rs`, `tests/alone/mod.rs`, `src/drawn.rs` and `src/drawn_tests.rs`: a
  module's tests are compiled in a test crate too (`drivetrain_alone.rs:40-48`);
- a text test of its own, in the form of `drivetrain_alone.rs:105-137`, closes the rest. In `drawn.rs`, outside
  comments, no word is `extern`, `toml`, `HashMap`, `HashSet` or a float function of the drivetrain's list (`sin`
  to `mul_add`, `:61-88`), and `cfg` stands only in the line `#[cfg(test)]`; in `drawn_tests.rs` no word is
  `extern`. The words are copied into the new file. `tests/alone/mod.rs` and `tests/traffic_modules.rs`, which
  scans three named files only (`:11`), are not edited.

`drawn_tests.rs` is declared in `drawn.rs` (`#[cfg(test)] #[path = "drawn_tests.rs"] mod tests;`, the form of
`crates/sim-core/src/judge.rs:809-811`), builds its values in code and uses `super::*` only. So the contract can
say: no other module of the crate; of sim-core's crates, serde alone in its code; and its arithmetic is the four
operations and compares, so a file is taken or refused the same on every machine (rule 3,
`system-model.md:92-94`).

**Nothing drawn is read by the simulation** (`SPEC-sim-vehicles.md:186-187`): `drawn` is called from the
description's check and from `drawn()` only, never from a tick. A test holds it (step 1).

### 2.4 The line between shape and look

**The simulation's (shape):** where a thing is and how large. The parts' boxes and insets; each wheel's tyres and
their places; the lamps' kinds, places and sizes; the eye. After this change the game's scripts hold no number in
metres about a vehicle.

**The game's (look)**, by role and kind, "so every vehicle takes the same light" (`SPEC-sim-vehicles.md:186`):

- a role's colour and material: `body` and `glass` keep `BODY_COLOR` and `GLASS_COLOR` (`game/car_model.gd:7-8`);
  four new constants, this plan's choice until the owner sees a truck: cargo `#e6e8eb`, bed `#6b7178`, frame
  `#33383e`, trim `#1f2327`;
- `glass` is drawn on `CABIN_LAYER`, which the driver's camera leaves out (`car_model.gd:16`, `:39`; `main.gd:594`);
- a lamp's colour by kind and its glow by the state (`car_model.gd:11-14`, `:77-90`), unchanged;
- how a tyre is made: 24 segments (`:124`) and the light bar that shows its turning, sized from the tyre sent.

**Not moved, and named:** the chase camera's place, 7.0 m behind and 2.6 m up (`main.gd:628`), and `LOOK_ANGLES`
(`main.gd:64`). They are sized for a car; a vehicle 8 m long needs them from somewhere, and no task says so
(section 13). The two cameras of the new pictures are the picture's, as the district's are (`main.gd:1024-1031`).

### 2.5 What is sent

`VehicleInfo` and `AxleInfo` (`crates/sim-protocol/src/lib.rs:274-290`) become, every place in the model's frame:

| Field | Holds | From |
|---|---|---|
| `name` | as today | the file |
| `body_center`, `body_half_extents` | **kept**: the outline the simulation judges; no longer "for building its model" | `sim_core::body_box` (`convert.rs:325`) |
| `axles: Vec<AxleInfo>` | `wheel_radius`, `wheel_width` (one tyre's) as today; new: `center` (the axle's middle at rest), `track`, `tyres: Vec<f32>` (each wheel's tyres, sideways from the wheel's centre) | `drawn()` |
| `parts: Vec<PartInfo>` | `role`, `center`, `half_extents`, `inset_front`, `inset_rear`, `inset_sides` | `drawn()` |
| `lamps: Vec<LampInfo>` | `kind`, `center`, `half_extents` | `drawn()` |
| `eye` | the driver's eye | `drawn()` |

with the enums `PartRole` (six roles) and `LampKind` (head, brake, reversing, left, right). `AxleInfo` loses `Copy`
(`:286`), having a list.

- **Single or twin is sent as the tyres' places**, not as a word, so the script holds no rule of what twin means.
- **The outline stays in the welcome.** Nothing in the game reads it after this change; `same_setup` and a server
  test do (`crates/sim-server/tests/server.rs:128`), and the box the judges use is a fair thing for a client to know.
- `convert::vehicle_info` (`convert.rs:324-339`) copies `params.drawn()` field by field; the enums are matched
  without a catch-all.

**Rule 5, and it is part of this build.** A recording "whose car has other drawn dimensions" is refused
(`system-model.md:112`), because "the client builds the car's model and the ground once, from the welcome"
(`crates/sim-server/src/host.rs:317-318`). `same_setup` compares the outline and the axles today (`:321-325`). The
closure `size` becomes the whole `VehicleInfo` with its name emptied, so parts, lamps, the eye, the tyres and any
field added later are compared; the name is left out as today. The refusal's words stay ("its car has other
dimensions than the car being drawn", `:328`), and the comment above says what is compared: the description as
sent, so a file without tables and one that writes out the made description play each other's recordings. Tests:
step 2.

### 2.6 How far "every unit" goes

**What is true.** The simulation has one unit. A trailer's description is "read and checked, and driven by nothing
yet" (`params.rs:55`); a configuration holds one vehicle (`crates/sim-core/src/lib.rs:69-73`) and the welcome one
`VehicleInfo` (`crates/sim-protocol/src/lib.rs:229`). The first task that puts a trailer into a simulation is
T-2211, not started, behind T-2210 (`project/tasks/T-2211.md:6`, `:13-14`). Its criterion couples a trailer and
proves it by measurements; it says nothing of a trailer in the welcome, in an update or in the game (`:60`).

**What the criterion says.** "every unit's parts, its axles … and its lamps" (`SPEC-sim-vehicles.md:716-717`), and
the spec sends them "for each unit" (`:598`, `:602`). So a trailer drawn is inside this criterion's words.

**What this build proves:** the criterion for every unit a simulation has, the driven vehicle, with three axles in
two groups and twin tyres on the third. `drawn`'s functions take an outline and a frame, not a vehicle, so a
trailer's parts and lamps need no change there.

**What it does not build, and why:** a trailer's `[[draw]]` and `[lamps]`, a second unit in the welcome and in each
update, the trailer's model and its picture. No simulation holds a trailer, so nothing could read them and no
check could drive them. `TrailerParams` gains nothing, and a trailer's file with `[[draw]]` stays refused, as
every part of the design is "until the task that reads" it (`description.md:64`).

**What the coordinator settles before the build** (section 13, point 1). Either:

- (a) the criterion's words are amended: it covers the units a simulation has when it is built, and the trailer's
  drawing (its file's tables, the second unit sent, its model, its picture) is written into the trailer's criterion
  or a new one, with its task. This plan's recommendation; the amendment is the approving session's; or
- (b) nothing is amended: the build is the same, its handoff says "partly: the driven vehicle", the task's item
  stays unticked and the task stays open until a trailer is drawn.

The builder does not choose between them, and ticks the item only under (a).

### 2.7 The formats

| Format | Today | After | Why |
|---|---|---|---|
| protocol | 11 (`crates/sim-protocol/src/codec.rs:17`); T-2251 takes 12 before this build (the coordinator's note of 2026-12-10) | the next free, once: 13 if nothing else moves | the welcome changes |
| snapshot | 10 (`crates/sim-core/src/snapshot.rs:19`, T-2204's) | the next free, once: 11 | `VehicleParams` is in `SimConfig`, "Saved inside every snapshot" (`crates/sim-core/src/lib.rs:69-73`) |
| replay | 6 (`crates/sim-core/src/replay.rs:32`) | 6 | key frames are snapshots as bytes |
| checkpoint | 3 (`crates/sim-server/src/checkpoint.rs:14`) | 3 | the same |

**What refuses an old client:** the codec refuses a message of another version (`codec.rs:50`); the host answers
it, and a `Hello` of another version, with `Refused` and both numbers. **What refuses an old recording:** a
snapshot's format, and the build id of every snapshot, checkpoint and replay, which this change moves by adding
files under sim-core's `src/`. Nothing is converted (`SPEC-sim-vehicles.md:609-611`). The comments above both
numbers gain their entry (`codec.rs:8`, `snapshot.rs:10`), and so does the literal "this side speaks version 11"
(`crates/sim-protocol/src/lib.rs:779`).

### 2.8 The bridge and the game

**The bridge** (`crates/godot-bridge/src/lib.rs`) gains four accessors, in the form of `vehicle_files`, which
returns a `VarArray` of `VarDictionary` (`:919-930`):

- `vehicle_parts()`: each `{role: String, center: Vector3, half: Vector3, inset_front, inset_rear, inset_sides}`;
- `vehicle_axles()`: each `{center: Vector3, track, radius, width, tyres: PackedFloat32Array}`;
- `vehicle_lamps()`: each `{kind: String, center: Vector3, half: Vector3}`, the kinds in the words the model's lamps
  are keyed by today: head, brake, reversing, left, right (`game/car_model.gd:51-57`);
- `driver_eye() -> Vector3`.

It loses `body_center`, `body_half_extents`, `wheel_width` and `wheel_sizes` (`:421-456`), whose one reader is
`main.gd:284`. `wheel_radius` stays (`:436`): the menu's check reads it (`game/tests/menu.gd:572`, `:587`).

**`game/car_model.gd`** is written again around `build(parts: Array, axles: Array, lamps: Array)`:

- a part without insets is a `BoxMesh`, as `_add_box` makes it today (`:104`), so the sedan's two parts are the
  meshes they were. A part with an inset is one mesh of its eight corners: six flat faces of two triangles, each
  with its own normal, built with a `SurfaceTool` as `game/streets.gd` builds its prisms (`:535-554`). The role
  gives the material, and the layer for glass;
- a wheel keeps its steering pivot and its spinner; under the spinner stands one tyre for each place sent, the
  first tyre the spinner's first child. `wheels.gd` reads exactly that: `car._steer_pivots[i]`, `car._spinners[i]`
  and `spinner.get_child(0).mesh` as a `CylinderMesh` of the axle's radius and width (`game/tests/wheels.gd:128-131`).
  Each pivot stands at its axle's rest place until the first state moves it;
- a lamp is a box of the size sent at the place sent, lit by `set_lamps` as today; a kind no lamp has is lit without
  an error (today `_lamps[kind]` would fail, `:88`);
- `wheel_count`, `set_wheel`, `set_lamps`, `CABIN_LAYER` and the eight colour constants keep their names.

**`game/vehicle_box.gd` needs nothing:** the two colour constants it takes stay (`:9-10`). Its first comment, lamps
"as on the player's car (game/car_model.gd)" (`:3`), is the traffic session's to correct: the player's lamps are
now placed by the simulation.

**`game/main.gd`**, three places:

- `_match_car_model` (`:283-296`) reads the four accessors, keeps the model while the whole description is the same
  and builds a new one when anything in it differs, the eye included. It sets the driver's camera to the eye after
  the camera has moved into a new model;
- `_build_cameras` places the driver's camera at `sim.driver_eye()` where the constant stands (`:593`);
- `_take_screenshots` gains the two pictures of section 8, after its last picture today (`instruments.png`,
  `:1072-1073`) and before the window's read-back (`:1074`), so every picture of today is taken as it was.

Whether `==` compares two arrays of dictionaries by value in this Godot (4.7.2, `driving-simulator/README.md:48-49`)
was not read in this session. The check's part D holds both directions with vehicles that differ in one thing, so
a wrong guess is a red check, not a hidden fault.

### 2.9 The cost, and rule 4

**At the start**, for each model built (a vehicle of another description):

| | Nodes | Mesh instances |
|---|---|---|
| the sedan today: 2 boxes, 4 wheels of 4 nodes, 10 lamps (`car_model.gd:27-57`, `:115-139`) | 29 | 20 |
| the sedan after: 2 parts, 4 wheels with one tyre, 10 lamps | 29 | 20 |
| five axles, the first single and four twin, 6 parts, 10 lamps | 73 | 52 |
| the most a file can ask: five twin axles (`params.rs:18`), 32 parts, 10 lamps | 103 | 82 |

A wheel is a pivot, a spinner and two meshes a tyre. The welcome's vehicle grows from 54 to 434 bytes for the sedan
(two parts of 37 bytes, 21 more for each axle, ten lamps of 25, the eye), once a connection; at the most a file can
ask it stays under 2 kB. Both sizes are measured by a test (step 2), and the largest model's nodes, mesh instances
and build time by the check (step 4).

**Each frame.** The script's work does not change: one `set_wheel` for each wheel, at most ten (`main.gd:334`); a
twin tyre rides on its wheel's spinner; the lamps are lit as today. The renderer draws more for the driven vehicle:
20 mesh instances for the sedan as before, up to 82 for the largest description. That time is not measured: it
needs a window, and the picture run reads no frame time. The traffic's vehicles are not changed.

**In the simulation:** nothing in a tick. The checks run when a description is loaded or restored. A key frame is a
whole snapshot, and each grows by the description's new bytes: 97 for the sedan (one count, two parts of 37, the
lamps 9, the cab 13), 3 for a vehicle that gives none. The recording's bound counts the key frames and the inputs at
24 bytes each (`crates/sim-core/src/replay.rs:146-151`); a minute holds twelve key frames (`:25`) and 86,400 bytes
of inputs, 118,077 to 120,597 bytes without traffic and 357,024 to 390,430 with the shipped traffic
(`docs/driving-simulator/sim-core/recording.md:83-86`, `:94-95`). So 1,164 more bytes a minute shorten the bounded
drive by about 1 % without traffic and 0.3 % with it. The handoff gives three measured figures apart: the
configuration's bytes, a snapshot's, and the recording's minutes (step 5); a checksum's length can move a file by a
byte (`recording.md:89-90`).

**Rule 4** ("The same inputs give the same states", `system-model.md:99`) is not touched: what is drawn is part of
the description, saved in the snapshot and so the same in a replay; no tick reads it; the game sends nothing new. A
test drives the sedan with and without its three tables and compares the vehicle's view tick for tick.

**Who can reach it.** One player, one machine: a file "names no other file: the parts to draw are shapes given in
the file" (`SPEC-sim-vehicles.md:790`). The parts are bounded in number and checked for finite numbers before the
game is sent them, from a file and from a restored state alike. No personal data, no new way in.

## 3. The steps, in order

A test is written and seen to fail before the code that makes it pass; one that cannot compile yet is red by the
compiler's message, which the builder notes. After each step the crate's tests run.

**Step 0, before any edit.** Read the coordinator's note for this build: which of 2.6's (a) and (b) holds, the
grants of section 4, the tasks named for the gaps (section 6). Without the note, stop with a question. Read again
what section 12 names. Count `vehicle/` and the touched files the way the modules page counts
(`docs/driving-simulator/modules.md:41-44`, `tools/module-graph.py`'s `count`). Take the builder's own capture of
the recorded drives (`project/reviews/T-2151/baseline/README.md:22-27`). Take the pictures of before (section 8).

**Step 1: sim-core, the description and the module.** Tests first.

- `drawn_tests.rs`: each refusal of 2.2 by its words, with NaN and an infinite number among the values; each limit
  from both sides (32 parts and 33; insets a hair under and at the part's size; a height at the floor and a hair
  below). The cover: one part equal to the outline, two that meet, a gap of 2 mm refused with a place inside it
  named, a gap of half a millimetre taken, a bare corner refused. The eye: outside the outline, inside a body part,
  inside a glass part, in the wedge an inset cuts away, on a body part's face. **The eight ways to give or leave
  out the three tables: all and none are taken, each of the other six refused by its words.** The made
  description, checked as sent, for three outlines (the sedan's, the three-axle's, one off the middle line). The
  placing of a part with insets, of the ten lamps on a given outline; the tyres of a single and a twin wheel.
- `vehicle/params_tests.rs`, added: the sedan's file drawn as 2.1's table says, each number written out with its
  old formula beside it and compared within 1 mm, and its axles (middles 1.08 m ahead and 1.62 m behind, 0.23 m
  below the centre of mass, track 1.56, one tyre at 0); each new refusal through `from_toml` on the sedan's text;
  an unknown role, and an unknown key in each new table, `mirrors` in `[cab]` among them; a trailer's text with
  `[[draw]]` refused. The tests of today pass unedited; where a needle now also stands in a new table and changes
  what its test reads, the needle is narrowed and the handoff says so.
- `vehicle/params_tests.rs`, **a damaged restored state**, in the form of
  `a_snapshot_the_simulation_cannot_run_is_refused` (`crates/sim-core/src/lib.rs:768-831`: a good snapshot, a
  function that damages `state.config.vehicle`, the bytes offered again). Cases: 33 parts; a NaN corner; a negative
  inset and one as long as its part; a part shortened so the outline is bare; the eye outside the outline; the eye
  inside the body part; a NaN lamp height; one table taken away. Each gives `SnapshotError::Corrupt` from
  `Sim::from_snapshot`, and a running simulation that is offered it keeps its state to the byte.
- `crates/sim-core/tests/drawn.rs`, new: the sedan with and without its three tables gives the same vehicle view
  for 600 ticks of the same inputs; a snapshot restores the same drawn description; the three-axle file gives four
  parts, axles at 2.87 and 1.27 m ahead and 2.53 m behind, tyres at ∓0.184 on the third, the eye at
  (−0.55, 1.30, −3.17); a configuration whose body is wider than its parts is refused by `Sim::new`, naming `draw`;
  every file under `data/vehicles/` gives the three tables.
- `crates/sim-core/tests/drawn_alone.rs`, new, as 2.3 says. Its text test is seen red once, with a refused word
  put into `drawn.rs` and taken out again.
- Then the code: `drawn.rs`; the lines of `lib.rs`; `vehicle/params.rs` as 2.3 says; the snapshot's number and
  comment; the tables in `data/vehicles/sedan.toml` and in the tests' three-axle file.
- Then: sim-core's tests; every drive under `data/scenarios/` with `--check`; a second capture, compared with step
  0's: every path and every fault the same, the state hashes not ("the state hash may change with the state's
  shape", `baseline/README.md:4-5`).

**Step 2: the wire, the conversion and the host.** Tests first.

- sim-protocol: `messages_round_trip_through_the_codec` builds the new `VehicleInfo` (`lib.rs:637-647`); the
  version's literal (`:779`).
- `convert.rs`, in its own tests (`:361`): the sedan's welcome holds `drawn()` field by field, each role and kind by
  its own word. **The sizes:** the sedan's `VehicleInfo` in postcard is 434 bytes; the largest description (five
  twin axles, 32 parts) is under 2,048. Both are printed.
- `crates/sim-server/tests/axles.rs`: the three-axle welcome gives each axle's place, track and tyres, two on the
  third (`:51-68`). **Rule 5**, beside `a_replay_or_checkpoint_of_a_vehicle_on_other_wheels_is_refused` (`:87-120`)
  and with its helpers: a replay and a checkpoint are refused with "dimensions", and the host's state is unchanged,
  for a vehicle that differs from the host's only in one part's corner, in one inset, in a lamp height, in the eye,
  and in the third axle's tyres (single for twin). With another engine they are still taken (`:109-119`).
- Then the code: the types, the version, `convert::vehicle_info`, `same_setup`; the literals in `tests/server.rs`
  (`:123-128`, where `[axle, axle]` needs `Copy`) and `tests/axles.rs` (`:61-68`), each keeping what it held;
  `tests/replay.rs` (`:274-277`): the widened sedan gives up its three tables, since its parts no longer cover its
  outline (`wide.vehicle.draw.clear(); wide.vehicle.lamps = None; wide.vehicle.cab = None;`), and is drawn as its
  outline's box.
- Then: the tests of sim-protocol and sim-server; the recorded drives with `--check` again.

**Step 3: the bridge.** Not before the pictures of before exist or the coordinator has said they are not owed
(section 8). The four accessors; the four that go. Its crate's tests and clippy. No game check passes between this
step and the next: `main.gd` still calls what went.

**Step 4: the game.** The check first, `game/tests/vehicle_model.gd` with its scene, written whole and run red (the
model's `build` does not take a description yet). It takes the tests' vehicle as `wheels.gd` does (`:11-12`), and a
folder of its own with `-- --run-dir=`, as the menu's check does (`game/tests/menu.gd:26-29`, `:65-68`), for the
files it writes. It prints `VEHICLE MODEL OK …` or `VEHICLE MODEL FAIL …`:

- **A, a description of the check's own**, no simulation: every role, a part with all three insets, an axle of
  three tyres, one lamp. The model then holds exactly that: one mesh for each part at its box with its role's
  colour, glass alone on the cabin's layer; a tyre at each place under each of the two wheels, of the radius and
  width given; the lamp of its kind at its place; and no other mesh. This is what holds "no shape of a vehicle is
  in the game's scripts": a shape the script brought of its own would be a node too many or a node moved.
  **The inset part's surface is read back from the engine:** twelve triangles; every corner one of the eight the
  numbers give; each of the six faces there as two triangles in its plane; every normal the one of its triangle
  and pointing away from the part's middle. If the engine without a screen gives no surface, the check says so in
  its line and compares the eight corners the model built from; the pictures then carry the faces.
- **A2, the most a file can ask:** five twin axles, 32 parts, 10 lamps: 103 nodes and 82 mesh instances, and the
  time `build` took, printed.
- **B, the three-axle file**, through the real bridge and server as `wheels.gd` drives it (`:76-103`): the model
  holds what the bridge gives, part by part, tyre by tyre, lamp by lamp. Against the file: four parts; one tyre a
  wheel on the first two axles and two on the third, 0.184 m either side; ten lamps; the driver's camera at
  (−0.55, 1.30, −3.17) in the model. Before the first state each wheel stands at its axle's rest place. The lamps
  light with the state: head lamps with the lights, brake lamps with the brake, an indicator's with its flash.
- **C, the sedan:** two parts, body and glass; four wheels of one tyre; ten lamps; the camera at
  (−0.37, 0.62, 0.55), where it was. Places within 0.1 mm of what the bridge gives, and 1 mm of the old formulas.
- **D, the model kept or built anew.** The check writes five files from the sedan's text into its folder and
  starts free driving in each after the sedan: a copy under another file name keeps the model (the same node); one
  with the glass part's `to_m` lowered, one with `front_m` raised, one with `eye_m` raised and one with
  `tyres = "twin"` on its rear axle each get a new model that holds the new description, the camera at the new
  eye. Each edit must find its words in the sedan's text, or the check fails saying which.

Then `car_model.gd` and the three places in `main.gd`. Then every check without a screen of
`driving-simulator/README.md:120-175`, `wheels.tscn` unedited among them. The menu's check has two known races by
timing (`project/tasks/T-2246.md:76`): in part F `_in_view` asks before the menu has scrolled, and in part D `_key`
waits two physics frames that can fall inside one drawn frame. A failure is set aside only when its line is one of
those two; any other is this change's until shown otherwise. Neither race is repaired.

**Step 5: the measurements and the pages.** `an_axle_costs` (`crates/sim-core/tests/axles.rs:175`; its command on
`description.md:152`) and `what_a_recording_costs` (`crates/sim-server/tests/recording.rs:222`; its command on
`recording.md:78-81`) are run again, with the machine and the date. Then the pages, the docs lint after each.

**Step 6: the pictures of after, and the gates** (sections 7 and 8).

## 4. The files

The lane's brief (`brief.md`, "What the builder owns") gives the builder: `crates/sim-protocol/` and
`crates/sim-server/src/convert.rs`; `crates/godot-bridge/`; `game/car_model.gd` and what builds the car in
`game/main.gd`; the new check and its scene; `crates/sim-core/src/vehicle/params.rs` and its tests if the
description must gain something named in the plan; the pages `sim-game/README.md`, `sim-core/messages.md`,
`sim-vehicles/README.md` and the modules page's rows. A plan may narrow that, not widen it.

**Created:** `crates/sim-core/src/drawn.rs`, `drawn_tests.rs`; `crates/sim-core/tests/drawn.rs`,
`tests/drawn_alone.rs`; `game/tests/vehicle_model.gd`, `vehicle_model.tscn` (Godot adds a `.uid` beside the script).

**Changed, inside the brief's list:** `crates/sim-protocol/src/lib.rs`, `codec.rs`;
`crates/sim-server/src/convert.rs`; `crates/godot-bridge/src/lib.rs`; `game/car_model.gd`; `game/main.gd`
(`_match_car_model`, the driver's camera in `_build_cameras`, the variable that keeps the description);
`crates/sim-core/src/vehicle/params.rs`, `params_tests.rs`; the pages of section 6.

**Outside the brief's list:** each waits for the coordinator's word, given in its note before the build. Grants 1
to 5 are needed for the criterion and for rule 5; 6 for the pictures the criterion's evidence asks; 7 and 8 keep
pages and a registry file true.

| # | File | What, and why |
|---|---|---|
| 1 | `crates/sim-core/src/drawn.rs`, `drawn_tests.rs`, `tests/drawn.rs`, `tests/drawn_alone.rs`; the lines in `src/lib.rs` | the new module. In `vehicle/params.rs` instead it would take the vehicle module from 1,418 lines today (546 and 872, T-2204 not yet finished) to about 1,770, past the guide of 1,500 |
| 2 | `crates/sim-core/src/snapshot.rs` | the number and one line of its comment: "Bumped whenever the layout of the saved state changes" (`:10`) |
| 3 | `data/vehicles/sedan.toml`; `crates/sim-core/tests/vehicles/three-axle.toml` | the tables of 2.1. The sedan's shape has to stand somewhere once it leaves the script |
| 4 | `crates/sim-server/tests/server.rs`, `tests/axles.rs`, `tests/replay.rs` | step 2: two literals that no longer compile, one fixture that no longer passes the check, and the new cases |
| 5 | `crates/sim-server/src/host.rs`, `same_setup` | 2.5: the closure and its comment, about five lines. T-2251 edits the same file first |
| 6 | `game/main.gd`, `_take_screenshots` | section 8: about twenty lines for two pictures. The guarded script runs only this run |
| 7 | `docs/driving-simulator/sim-vehicles/description.md`, `sim-core/recording.md`, `sim-core/README.md`; `driving-simulator/README.md` | section 6: sentences this change makes untrue (D-0151), and the new check's command |
| 8 | `project/module-sizes.yaml` | two rows (`:180-185`): the bridge's figure, and a row for `sim-core/src/vehicle/params.rs`, which is over the table's mark of 750 and has none. The handoff gives the counted figures; the edit is the coordinator's, as for T-2204 (`project/reviews/T-2204/plan-2.md:1308`) |

**Not touched, though near:** `crates/sim-core/src/vehicle/mod.rs` and `wheel_tests.rs` (its outline case calls
`body_box` and no check, `:496-501`); `replay.rs` and `checkpoint.rs`; the three files of the other alone crates;
T-2204's `tests/vehicles/manual.toml` (no tables: drawn as its outline's box); the traffic's files; the instruments
and the controls; `game/tests/wheels.gd`, `menu.gd` (it writes its test vehicles from the sedan's text by replacing
a name, a mass, a radius and the driven axles, `:506`, `:514`, so the tables travel with it) and every other
check; every file under `data/scenarios/`; `driving-simulator/overview.md`.

## 5. The module boundaries

Layers by `docs/driving-simulator/modules.md`: the simulator "has no layer table yet", and its order is "enforced
only at the traffic's boundary" (`:142-143`); T-2204 adds the drivetrain's.

- **Adds** `sim-core/drawn`, below `sim-core/vehicle`, a leaf, held as 2.3 says. About 300 production lines.
- **Stays inside** `sim-core/vehicle` for the description's fields, the cab and the call of the check: about 50
  lines, so about 1,470 with today's count. If the count at the handoff passes 1,500, the placing of the axles
  moves into `drawn` as a function of plain numbers, and the handoff says so.
- **Crosses**, in the direction the data already flows: `sim-protocol` (507 lines today, about 565), `sim-server`'s
  conversion (360, about 405) and its host (492, the same), `godot-bridge` (1,202, about 1,250: four accessors of
  some 75 lines in, four of some 30 out), the game's car model. No dependency points another way: sim-core knows
  neither the protocol nor Godot (`system-model.md:80-82`).
- **Moves** the vehicle's shape out of the game: after it, `game/car_model.gd` knows roles, kinds and how to make
  a mesh; `game/main.gd` knows no seat.

The handoff's sentence says exactly that: one module added below `sim-core/vehicle`; the welcome widened, and with
it the conversion, the host's compare, the bridge's accessors and the game's car model; no other boundary crossed.

## 6. The documentation

Each page is touched with `track docs touch T-2209 tech <page>`, and the docs lint runs after each. Every sentence
is found by its words. No new page. Three pages are near the budget of 20,000 characters
(`docs/tooling/documentation-rules.md:51-52`): `sim-vehicles/README.md`, `sim-game/README.md` and
`sim-core/README.md` hold 22,244, 22,414 and 21,033 bytes with their generated blocks. On them a sentence is
replaced, not added to; the detail goes to `description.md` (10,284 bytes).

**Gaps and limits.** "Each *Known gaps* bullet is missing work and ends with the task that closes it"
(`documentation-rules.md:53-54`). So the builder writes a gap only with a task the coordinator's note names. What
has no task is said as the page's current state and named in the handoff's third part.

- **`docs/driving-simulator/sim-vehicles/description.md`** (grant 7) gains the description of what is drawn: the
  three tables key by key, their units, that they come together or not at all, what sim-core makes without them,
  the refusals; the lamps' rule; a twin wheel's two tyres; the line of 2.4; what the welcome carries. Untrue after
  the change: the table of what a file holds (from `:33`); "an axle's `tyres`, single or twin, for the drawing
  (T-2209)" under what nothing reads (`:61`); "`[cab]` (T-2222), `[[draw]]` (T-2209)" under what is refused (`:64`),
  where `[cab]` now gives the eye and its mirrors wait for T-2222; the list of refusals (`:122`); the snapshot
  sizes of the cost table (`:139-152`), renewed by `an_axle_costs`; the tests (`:154`).
- **`docs/driving-simulator/sim-game/README.md`:** under *Limits*, the driver's eye (`:90`) goes, and one sentence
  comes: the camera behind the car and the angles of the looks are a car's, whatever the vehicle's length (a gap
  with its task instead, if the note names one). The model's paragraph (`:213-214`) becomes what the game draws
  from: parts by role, tyres, lamps, the eye, what stays the game's look, and the new check. Its *Where* list.
- **`docs/driving-simulator/sim-core/messages.md`:** the version's sentence (`:40`) and the `Welcome` line (`:57`).
- **`docs/driving-simulator/sim-vehicles/README.md`:** the welcome's sentence (`:222-223`); rule 5's sentence
  (`:226-227`), which now names parts, tyres, lamps and the eye; the gap this closes (`:260`) is taken out and its
  state said in the text. The bullets of T-2211 (`:257`) and T-2215 (`:256`) gain the trailer's drawing and the
  variant's key only if the note gives those tasks that work; T-2152's (`:259`) already holds the steering wheel's
  turns. Its *Where* list.
- **`docs/driving-simulator/modules.md`:** a contract for `sim-core/drawn`, written by hand in the form of the two
  there (`:101-132`): owns, exposes, depends on (no other module of the crate; `serde`), must never know (the
  vehicle's state, the physics, the tick, the protocol), how it is replaced, enforced by (`tests/drawn_alone.rs`,
  its compile and its text test). The paragraphs on the alone crates (`:80-96`) and the sentence on where the order
  is held (`:142-143`), as T-2204 leaves them. The table's rows are written from the registry (`:41`): grant 8.
- **`docs/driving-simulator/sim-core/recording.md`** (grant 7): a key frame's size and the minutes that follow
  (`:94-98`, `:41-42`), renewed by `what_a_recording_costs`.
- **`docs/driving-simulator/sim-core/README.md`** (grant 7): the snapshot's format number (`:149`).
- **`driving-simulator/README.md`** (grant 7): the new check's lines after the wheels' (`:175`), with its folder as
  the menu's has (`:158`); the screenshot run's words if they list its pictures (`:181`).
- Not edited: `docs/driving-simulator/system-model.md`. Rule 5's sentence (`:112`) stays true.

## 7. The gates

Each as the builders' rules give its command: the Rust tests by crate (sim-core, sim-protocol, sim-server,
godot-bridge); `cargo fmt --check`; clippy with warnings denied; every recorded drive with `--check`; the texts'
test and the data's provenance test (the sedan's first comment keeps its four labels, `system-model.md:145-146`);
every check without a screen; the docs lint; the compare with the baseline of 2026-12-06 and with step 0's capture;
`track check --no-git`. No game check runs while a capture runs: the game's start writes the district's pack again
(`driving-simulator/run.sh:20-23`). After every fix a review asks for, the gates run again in full. At the handoff
`links.code` and `links.tests`, empty today (`project/tasks/T-2209.md:22-23`), are set once with every file of
section 4.

## 8. What a player sees, and the pictures

**What a player sees.** The driven vehicle, in the three views, is built from its file. The sedan looks as it did,
and the driver's seat is where it was. A file under `data/vehicles/` with other parts, another eye or a twin axle
is drawn so when it is chosen on the menu's vehicle step. No action is added, so the controls page gains no row.

**The pictures**, all by the guarded script of the builders' rules. It takes a folder's plain name under
`driving-simulator/local/` and runs only the screenshot run
(`.git/claude-handover-2026-12-06/driving-simulator/lanes/bin/shots.sh:2`, `:10-11`, `:23`).

| Run | When | Folder | Looked at |
|---|---|---|---|
| before | step 0, before any edit | `t2209-before` | `view-behind.png`, `view-driver.png`, `view-above.png`, `exercise-free-start.png` |
| after | step 6 | `t2209-after` | the same four, and the two new ones |

- **The sedan's four, before against after, by eye:** the same body, cabin and lamps (the lights and the left
  indicator are on in the views, `main.gd:1053-1054`) and the same view from the driver's seat. The earlier task
  kept no picture from the driver's seat (`project/reviews/T-2203/pictures/README.md:9-12`), so "before" is this
  task's own. The views are taken while the car drives on a timer (`main.gd:1052-1058`), so they are not equal byte
  for byte.
- **`vehicle-three-axle-side.png`**, new: the tests' vehicle standing, from its right side, whole: three wheels,
  the cab with its windscreen sloped back, the cargo box, the frame under both. The camera starts 7.5 m to the
  right of the middle line and 1.5 m above the ground, at the model's (7.5, 0.5, 0), looking at (0, 0.5, 0).
- **`vehicle-three-axle-rear.png`**, new: from behind its rear right corner, low: the two tyres of each rear wheel
  told apart, and the lamps on the rear face at the file's height. The camera starts at the model's
  (2.6, −0.4, 8.5) with a field of view of 35 degrees, looking at the right rear wheel, (0.9, −0.5, 2.5).

The run's part: the tests' file is found as `wheels.gd` finds it (`:11-12`); where it is not there, the run prints
that the two pictures are not taken and goes on. Free driving is started in it, the camera is the run's own
(`_shot_camera`, as at `main.gd:1019-1025`), and the vehicle file is the sedan's again afterwards. The run's other
pictures keep their names and their conditions. The builder moves the two cameras only where a picture does not
show what is said above, looks at every picture named here, and says in the handoff when each was taken and what
is seen in it. The pictures looked at are kept in `project/reviews/T-2209/pictures/` with a README, as T-2203's
are; the builder writes the README's text, and the copy is the coordinator's unless its note gives it.

**Where the script gives no pictures** (exit 3, the owner at the machine). Before: steps 1 and 2 change nothing the
game draws, so the run is tried once more before step 3; without pictures then, the builder stops with a question
(the coordinator takes them from the tree as it stands, or says they are not owed). After: the run's part and the
check are built, the pictures' item stays unticked, and the handoff says the pictures are owed. At most three
picture runs a turn.

**T-2248** asks for one picture of the driven vehicle from the side with every wheel of that side
(`project/tasks/T-2248.md:62`). The side picture here is one, of the tests' vehicle. Whether T-2248 is then
delivered or still owes the sedan's side is the coordinator's.

**What still has no screen or setting:** no screen shows a vehicle before it is chosen (the vehicle step lists a
name and numbers; the picker is not this task's); the paint and the other roles' colours are constants, with no
setting; the chase camera's distance has no setting and does not follow the vehicle's length.

## 9. The variant's key and the steering wheel's turns

The work log's note of 2026-12-09 is right: the spec's *What the game is sent* lists "the variant's key" and "the
turns of the steering wheel" at the start (`SPEC-sim-vehicles.md:599-601`), and no criterion names either. This
plan sends neither: nothing in the game reads them, and the brief says to add nothing quietly.

- **The variant's key:** the nearest criterion is T-2215's, "the menu lists variants" (`:743`), the first place the
  game shows a variant; its words do not say the key is sent.
- **The steering wheel's turns:** the vehicles page gives the gap to T-2152 (`sim-vehicles/README.md:259`), the
  controllers' task; T-2206's criterion draws no steering wheel.

Each needs a criterion the spec lacks, or words in the task named; amending a live spec is the approving session's.

## 10. What is left out, and why

- A trailer's tables, a second unit sent, the trailer's model: 2.6. The variant's key and the steering wheel's
  turns: section 9.
- The mirrors in `[cab]`: T-2222. The instruments: T-2206. The four vehicles and their look: T-2210. A side
  picture of the sedan: T-2248.
- The chase camera and the looks' angles by vehicle; a setting or a screen for colours: no task; named (8, 13).
- A body that tips, an axle that lifts, doors, a steering wheel drawn: later criteria; a part has no motion here.
- A rule that the wheels stand inside the outline: none exists for one tyre today.
- One shared material a role: no need at 82 meshes at most. A frame's drawing time, measured: 2.9.

## 11. What the builder must not decide by itself

- The keys of 2.1, their meaning, that they come together or not at all, what is made without them; the sedan's
  and the test file's numbers.
- The numbers of the rules: the lamps' shares and sizes, 1.15 widths between a twin's tyres, 32 parts, 1 mm.
- The fields of 2.5, that the outline stays in the welcome, and what `same_setup` compares.
- The four colours of 2.4.
- Which of 2.6's (a) and (b) holds, and with it whether the task's item is ticked.
- Any edit of a file in section 4's table without its grant, and any file outside that table. In particular
  `host.rs` beyond `same_setup`, `snapshot.rs` beyond its number, `tests/alone/mod.rs`, `vehicle_box.gd`,
  `wheels.gd`, `menu.gd`.
- A gap's task: a *Known gaps* bullet is written only with a task the coordinator's note names.
- Sending the variant's key, the steering wheel's turns or a second unit; a table in a trailer's file.
- Repairing the menu check's races, or any failing check that this change did not break.
- A new page, a new dependency, a picture beyond the two of section 8, another name for a picture of today.
- If a format's number at build time is not the one 2.7 expects: take the next free one, once, and say so.
- If a check or a test of another session fails because the sedan's file gained tables: stop and ask; do not edit
  it and do not move the tables.

## 12. What the builder reads again before the first edit

By their text; a line number here says where it stood on 2026-12-10, with T-2204 half built and T-2251 not begun.

1. `track context T-2209`; the coordinator's note; the spec's *The description of a unit* (*Shapes and outline*,
   *How it is drawn*), *What the game is sent*, the criterion and its three notes.
2. `vehicle/params.rs`: `VehicleParams` and its attributes; `from_toml`, `check`, `check_unit` and where
   `check_shapes` is called; `Size::placed`, `Shape::placed`, `origin`, `axle_place`, `body_box`; `AxleTyres`;
   `MAX_AXLES`; the refusal helpers from `positive` to `refuse`, still private (`drawn` writes its own).
3. `vehicle/params_tests.rs`: `edited`, `with_axle`, `refused`, and each needle of the tests that edit the sedan's
   text, against the new text: every needle still stands, and the refusal it reads is still the first.
4. `crates/sim-core/src/lib.rs`: the module list, the re-exports, `SimConfig`, `State::check`, `Sim::new_on`, and
   the test `a_snapshot_the_simulation_cannot_run_is_refused` with how its configuration is made. `snapshot.rs`:
   `FORMAT_VERSION` and its comment.
5. `tests/alone/mod.rs`, `tests/drivetrain_alone.rs` and `tests/traffic_modules.rs`, whole: the form, and the
   list of words as it stands.
6. `crates/sim-protocol/src/lib.rs`: `Welcome`, `VehicleInfo`, `AxleInfo`, the two tests of step 2. `codec.rs`
   after T-2251.
7. `crates/sim-server/src/convert.rs`: `vehicle_info` and its tests. `host.rs`: `same_setup`, after T-2251.
   `tests/axles.rs`, `tests/replay.rs`, `tests/server.rs`: the tests of step 2 and their helpers. Then
   `rg "AxleInfo|VehicleInfo|body_half_extents|body_center" driving-simulator/crates`: a reader may have come.
8. `crates/godot-bridge/src/lib.rs`: `vehicle_files`; the accessors from `wheel_center` to `wheel_sizes`.
9. `game/car_model.gd` whole. `game/main.gd`: `_match_car_model`, `_build_cameras`, where a new state sets the
   wheels, `start_exercise`, `drive_off`, `_take_screenshots` whole with `_save_picture`, what T-2251 added, and
   `rg "body_center|body_half_extents|wheel_sizes|wheel_width|_car_size|CarModel\." driving-simulator/game`.
10. `game/tests/wheels.gd` whole; `game/tests/menu.gd`: its folder, its part F, `_in_view`, `_key`;
    `game/streets.gd`, `_prism` and `_flat`; `game/training_ground.gd`, `flat_material`.
11. `data/vehicles/sedan.toml` and every file under `crates/sim-core/tests/vehicles/`, whole.
12. The pages of section 6, by their words; `project/reviews/T-2203/pictures/README.md`; `project/tasks/T-2246.md`
    and `T-2248.md`; the guarded script's first lines.

## 13. For the coordinator

1. **"Every unit"** (2.6): (a) amend the criterion and give the trailer's drawing a criterion and a task, or (b)
   leave it and keep this task open after the build. The note for the build says which. Recommended: (a).
2. **The grants of section 4**, 1 to 8, in the same note; 8 is the coordinator's own edit.
3. **The tasks for the gaps** (section 6): the trailer's drawing, the variant's key in the welcome, the chase
   camera and the looks' angles for a long vehicle. A gap without a task is not written as a gap.
4. **The pictures of before** (section 8): the builder takes them in step 0; if the coordinator takes them first,
   the note says where they are kept.
5. **T-2248:** this build's side picture shows the tests' vehicle; say whether T-2248 still owes the sedan's.
6. **The spec:** two things no criterion names, the variant's key and the steering wheel's turns in the welcome
   (section 9); and this plan's `[lamps]`, `eye_m`, `role`, the three `inset_*_m` keys and "together or not at
   all", which the spec's file shape does not have yet (2.1).
7. **For the traffic session:** the first comment of `game/vehicle_box.gd` (2.8). No code of theirs changes.
8. **The description is saved in every snapshot**, so a recording's bounded length falls by about 1 % (2.9). Kept
   outside `SimConfig`, the drawing would need the file parsed twice and the host's start changed, and a recording
   would no longer say how its vehicle was drawn. Not planned.

## 14. Changes since round 1

Each point of the reviewer's answer was read again in the repository. It was right on all eight claims it refuted.

**Changed:**

1. **The host's compare is part of the build** (the first disagreement). Plan 1 let it be left out and written as
   a gap; rule 5 forbids that (`docs/driving-simulator/system-model.md:112`;
   `crates/sim-server/src/host.rs:317-328`). Now 2.5, step 2 and grant 5.
2. **Defaults and the eye** (the second). Plan 1 let each table be left out alone and repaired the widened sedan
   (`crates/sim-server/tests/replay.rs:276-277`) by emptying `draw` only; its kept eye would lie inside the made
   box. Now: together or not at all, the checks on the description as sent, the eight combinations tested, the
   fixture without all three (2.1, 2.2, steps 1 and 2).
3. **The alone crate** (the third). The helper needs toml (`crates/sim-core/tests/alone/mod.rs:63-64`) and
   `tests/traffic_modules.rs` scans three named files (`:11`). Now toml is kept, and a text test of the new crate
   refuses `extern`, `toml` and the float functions in `drawn.rs` (2.3).
4. **"Every unit"** (the fourth). Plan 1 said a trailer drawn has no criterion; the criterion says "every unit"
   (`project/specs/SPEC-sim-vehicles.md:716-717`). Now 2.6 and 13.1: what is proved, and the coordinator's choice.
5. **Pictures of the new drawing** (the fifth): two of the three-axle vehicle from the screenshot run (section 8,
   grant 6), and the inset part's surface read back in the check (step 4, A).
6. **The three-axle file's groups:** two axles in front and one in the rear
   (`crates/sim-core/tests/vehicles/three-axle.toml:24`, `:41`, `:58`).
7. **The recording:** about 1 %, not 4 %; the bound counts the inputs too
   (`crates/sim-core/src/replay.rs:146-151`; `docs/driving-simulator/sim-core/recording.md:83-86`).
8. **The driver's view before:** none is kept (`project/reviews/T-2203/pictures/README.md:9-12`); step 0 takes it.
9. **Known gaps** only with a closing task (`docs/tooling/documentation-rules.md:53-54`): section 6, 13.3.
10. **Tests and measurements added:** damaged restored states (step 1, the form of
    `crates/sim-core/src/lib.rs:768-831`); the model kept or built anew for one difference (step 4, D); the
    welcome's sizes and the largest model (steps 2 and 4); the module-size row of `vehicle/params.rs` (grant 8).
11. **The risks:** 1 mm said where the sedan is compared; a menu failure set aside only as one of T-2246's two
    (`project/tasks/T-2246.md:76`); the three costs reported apart (2.9).
12. **Moved by the tree:** today's line numbers; T-2251 before this build, so protocol 13 and snapshot 11 (2.7).

**Not adopted, or adopted in another form:**

1. **A follow-up acceptance for the trailer, assigned by this plan.** The planner writes no registry line and
   amends no spec: the plan asks the coordinator (13.1) and says what it must cover (2.6). It builds no table for
   a trailer's file either: no simulation holds a trailer (`crates/sim-core/src/vehicle/params.rs:55`;
   `crates/sim-core/src/lib.rs:69-73`; `crates/sim-protocol/src/lib.rs:229`), so nothing could read or check one.
2. **The new test scene as a way to take pictures.** A check without a screen draws none, and the one allowed
   window runs the screenshot run only
   (`.git/claude-handover-2026-12-06/driving-simulator/lanes/bin/shots.sh:23`). So the pictures come from
   `_take_screenshots` (`driving-simulator/game/main.gd:965`), under a grant.
3. **The drawing cost of the added meshes as a measured time.** Given as counts, 20 mesh instances to at most 82,
   apart from the script's unchanged work (2.9): a frame's time needs a window, and the picture run reads none
   (`shots.sh:3-6`). The check measures the model's build time.
4. **A link to the brief.** It is the lane's file outside the repository, and no tracked file may hold its path;
   section 4 restates its list.
5. **The task's links, filled now.** They are empty (`project/tasks/T-2209.md:22-23`) and are the builder's to
   set at the handoff; the planner writes no registry line.
6. **The module-size registry, edited by this build.** The handoff gives the figures; the edit stays the
   coordinator's, as in T-2204's plan (`project/reviews/T-2204/plan-2.md:1308`).
