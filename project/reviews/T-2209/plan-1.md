# T-2209, plan 1: the game draws a vehicle from its description

Planner: Claude Fable 5.2, 2026-12-10. Every fact below was read in this session and is quoted as file:line. Paths
are relative to the repository's root; `crates/`, `game/` and `data/` stand under `driving-simulator/`. The build
comes after T-2231 and T-2204, so a line number says only where a thing stood on 2026-12-10: the builder finds each
by its text (section 12).

## 0. Is the task still worth doing as written

**Still needed, as written.** One part of it is delivered: T-2203 sent each axle's wheel size and drew one wheel for
each of the simulation's (`crates/sim-protocol/src/lib.rs:281-290`, `game/car_model.gd:40-44`). The rest is open:

- the body's form, the cabin and the lamps are formulas in the game's script: `bottom := … + 0.85 * wheel_radius`,
  `belt := bottom + 0.45 * (roof - bottom)`, a cabin `1.8 * body_half.x` wide, lamps at `0.62`, `0.30` and `0.92` of
  the half width (`game/car_model.gd:27-57`);
- the driver's eye is a constant of the sedan, `driver.position = Vector3(-0.37, 0.62, 0.55)` (`game/main.gd:593`),
  and the page says so: "The driver's eye sits where it sits in the sedan, whatever the vehicle."
  (`docs/driving-simulator/sim-game/README.md:90`);
- twin tyres are one wheel in the drawing: "The game draws every vehicle's body in the sedan's form, and twin tyres
  as one wheel. <!-- T-2209 -->" (`docs/driving-simulator/sim-vehicles/README.md:241`);
- a file may not say what is drawn: "`[cab]` (T-2222), `[[draw]]` (T-2209)" are refused
  (`docs/driving-simulator/sim-vehicles/description.md:64`), since `VehicleParams` refuses unknown keys
  (`crates/sim-core/src/vehicle/params.rs:19-21`).

No decision or amendment has overtaken the criterion (`project/specs/SPEC-sim-vehicles.md:716-718`).

## 1. What the plan decides, in short

1. A vehicle's file gains three tables: `[[draw]]` (the parts), `[lamps]` (two heights) and `[cab]` (the driver's
   eye). A new module of sim-core, `drawn`, below `vehicle`, holds the parts' and lamps' types, their checks and the
   rules that turn them into what is sent. The sedan's file gets the numbers the game's formulas gave, so the
   sedan's picture stays.
2. The welcome carries the whole drawn description in the model's frame: parts, axles (where, track, wheel size,
   each wheel's tyres), lamps and the eye. The game computes no place and no size of a vehicle.
3. `game/car_model.gd` builds what it is given: a box or a box with its top set in for a part, a tyre for each tyre
   sent, a lamp for each lamp sent. `game/main.gd` puts the driver's camera at the eye sent.
4. The protocol goes up once, and the snapshot once (a description is saved in every snapshot).
5. A new check without a screen, `game/tests/vehicle_model.tscn`, beside `wheels.tscn`, which stays as it is.
6. Trailers, the variant's key, the steering wheel's turns and new pictures are left out and named (sections 9, 10).

## 2. The design

### 2.1 What a file gains

Only a vehicle's file; a trailer's gains nothing (2.6). The spec gives the meaning (`SPEC-sim-vehicles.md:181-188`):
a part is "a box in the unit's frame with a role and, optionally, how far its top face is set in at the front, the
rear and the sides"; the roles are `body`, `glass`, `cargo`, `bed`, `frame` and `trim`; lamps stand "on the front and
rear faces of the outline at the heights the file gives". The spec names `[cab]` and `[[draw]]` (`:158-159`) and no
key inside them; it names no table for the lamps' heights. The keys below are this plan's, inside the spec's words:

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

The unit's frame is the one shapes use: "x to the right from the unit's middle line, y up from the ground, z
backwards from midway between the middles of a vehicle's two groups of axles" (`params.rs:5-7`).

**All three are optional in a file**, and sim-core works out what a file leaves out, so the game is always sent a
whole description and branches on nothing:

- no `[[draw]]`: one `body` part, the outline's box (the spec's "inside what is drawn or equal to it", `:187-188`);
- no `[lamps]`: no lamp;
- no `[cab]`: the eye at the middle of the outline's top face.

Why optional: the vehicle texts written inside tests give none of the three (`vehicle/wheel_tests.rs:564-629`,
`crates/sim-core/tests/axles.rs:97-168`, and T-2204's new `tests/vehicles/manual.toml`,
`project/reviews/T-2204/plan-2.md:946`), and none of those files is the builder's. A test holds the shipped data
instead: every file under `data/vehicles/` gives all three.

**The sedan's numbers** are today's formulas worked out for its file (`data/vehicles/sedan.toml:29-36`: 4.70 by 1.80
by 1.45 m, clearance 0.15, centre of mass 0.55 high; wheels of 0.32, `:38-70`; shape `:74-76`), to the millimetre:

| What | From (`game/car_model.gd`, `game/main.gd`) | In the unit's frame |
|---|---|---|
| body part | `bottom` = floor + 0.85 × 0.32 (`:32`); `belt` = bottom + 0.45 × (roof − bottom) (`:33`) | `[-0.90, 0.422, -2.35]` to `[0.90, 0.885, 2.35]` |
| glass part | 1.8 × half width, 1.05 × half length, 0.08 × half length back (`:37-38`) | `[-0.81, 0.885, -1.046]` to `[0.81, 1.45, 1.422]` |
| lamps' height | bottom + 0.7 × (belt − bottom) (`:46`) | 0.746, front and rear |
| eye | `Vector3(-0.37, 0.62, 0.55)` from the centre of mass (`main.gd:593`) | `[-0.37, 1.17, 0.28]` |

The frame's origin is 0.27 m behind the sedan's centre of mass (`params.rs:478-482`, wheelbase 2.70, share 0.60), so
the eye sent comes out at today's (−0.37, 0.62, 0.55) again. The new values are grade D (a design choice: the
sedan as the game drew it until now), said in a comment at the head of each table, as rule 8 asks
(`docs/driving-simulator/system-model.md:142-151`).

**The tests' three-axle file** (`crates/sim-core/tests/vehicles/three-axle.toml`) gains the three tables too; no
second test file is added, and nothing goes under `data/vehicles/`. Its body is 8.00 by 2.40 by 3.00 m, clearance
0.40 (`:14-21`), its first shape starts at z −4.30 (`:77-83`), its third axle is twin (`:63`):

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

Its four readers assert nothing these tables change (`crates/sim-core/tests/axles.rs`, `vehicle/wheel_tests.rs`,
`crates/sim-server/tests/axles.rs`, `game/tests/wheels.gd`; the file's own header lists them, `:1-9`).

### 2.2 The checks

In `check_unit`, after `check_shapes` (`params.rs:398`), so every shape's refusal stays the first message (the
tests at `vehicle/params_tests.rs:303-338` edit the sedan's text and read those). Each refusal names the first wrong
value, as the others do (`params.rs:316-317`):

1. at most 32 parts ("draw: a unit has 32 parts at most, found 33"): the bound on what an edited file or snapshot can
   make the game build;
2. each part's `from_m` and `to_m` as a shape's are checked (`params.rs:783-808`): finite, `to` more than `from` on
   every axis, a finite size, a finite place; the entry is "draw 2: ";
3. each inset finite and zero or more; front plus rear less than the part's length, and twice the sides less than
   its width, so the top face keeps a size;
4. **the cover**: when parts are given, their ground plans together cover the outline's rectangle, within 1 mm.
   The outline is "the rectangle of the body's length and width, placed as the first shape is"
   (`SPEC-sim-vehicles.md:175-177`; `params.rs:614-626`). The test cuts the rectangle along every part's edges and
   asks of each cell's middle whether a part holds it: at most 65 by 65 cells and 32 parts, at loading only. The
   refusal names the place found bare;
5. `lamps.front_m` and `lamps.rear_m` finite, from the body's floor to its roof;
6. the eye (given, or the default) finite, inside the outline's box, and inside no part but a `glass` one. The
   spec gives glass that meaning: "the cabin, which the driver's camera does not draw" (`:183-184`). The game's
   material draws both faces (`game/training_ground.gd:198-203`, `cull_mode = CULL_DISABLED`), so an eye inside a
   body part would look at its walls. The test is exact for a part with insets.

`State::check` runs the description's check on every restored state (`crates/sim-core/src/lib.rs:147-148`), and
`Sim::new_on` on every new one (`:246-250`), so all six hold for an edited snapshot as for a file. No rule asks
that a wheel stand inside the outline, for one tyre or two (`params.rs:707-762`), and none is added.

### 2.3 Where it is worked out: the module `sim-core/drawn`

A new file `crates/sim-core/src/drawn.rs` with `drawn_tests.rs` beside it, private to the crate, a leaf: it uses
serde and no other module of sim-core. It holds:

- the file's types `Part`, `Role` and `Lamps` (serde, unknown keys refused);
- the checks of 2.2, given the parts, the lamps, the eye and the outline's box in the unit's frame;
- the placing into the model's frame (origin at the centre of mass, +x right, +y up, −z forward, as
  `Shape::placed` does it, `params.rs:629-643`): the parts, the ten lamps, the eye, and the defaults of 2.1;
- the tyres of a wheel: one at 0 for a single tyre; for twin, two at ∓0.575 of one tyre's width from the wheel's
  centre (centre to centre 1.15 of a width);
- what comes out: `Drawn { parts, axles, lamps, eye }` with `DrawnPart`, `DrawnAxle`, `DrawnLamp` and `LampKind`.

**The lamps' rule** is the game's of today, moved as it is (`game/car_model.gd:46-57`), the same for every vehicle.
On the outline's box, 1 cm proud of its front and rear faces, at the file's height, by share of the half width:

| Kind | Face | Sideways | Size (m) |
|---|---|---|---|
| head | front | ±0.62 | 0.32 × 0.12 × 0.04 |
| brake | rear | ±0.62 | 0.30 × 0.12 × 0.04 |
| reversing | rear | ±0.30 | 0.12 × 0.10 × 0.04 |
| left, right | front and rear | −0.92, +0.92 | 0.12 × 0.10 × 0.05 |

`vehicle/params.rs` keeps what only it knows:

- the three fields of `VehicleParams`, each `#[serde(default)]`: `draw: Vec<Part>`, `lamps: Option<Lamps>`,
  `cab: Option<Cab>`;
- the type `Cab { eye_m }`, unknown keys refused. It stays here and not in `drawn`, because T-2222 adds the mirrors
  to it, which the rules read (`SPEC-sim-vehicles.md:158`, `:746-749`); a `mirrors` key is refused until then;
- the call of the check from `check_unit`;
- `pub fn drawn(&self) -> Drawn`: the outline and the frame's place handed to `drawn`, and the axles filled in from
  `self.axle`. An axle's middle at rest is (0, `radius_m` − `centre_of_mass_height_m`, `axle_place`)
  (`params.rs:457-465`), with its `track_m`, `radius_m`, `width_m` (one tyre's) and its tyres.

`crates/sim-core/src/lib.rs` gains two lines: `mod drawn;` and the re-export of what the conversion must name
(`Drawn`, `DrawnAxle`, `DrawnLamp`, `DrawnPart`, `LampKind`, `Role`), beside the vehicle's (`:47-50`).
`vehicle/mod.rs` is not edited.

**Nothing drawn is read by the simulation** (`SPEC-sim-vehicles.md:186-187`): `drawn` is called from the
description's check and from `drawn()` only, never from a tick. A test holds it (step 1), and a test crate compiles
`drawn.rs` alone, as the traffic's two modules are held (`docs/driving-simulator/modules.md:80-92`).

### 2.4 The line between shape and look

**The simulation's (shape):** where a thing is and how large. The parts' boxes and insets; each wheel's tyres and
their places; the lamps' kinds, places and sizes; the eye. After this change the game's scripts hold no number in
metres about a vehicle.

**The game's (look)**, by role and kind, "so every vehicle takes the same light" (`SPEC-sim-vehicles.md:186`):

- a role's colour and material: `body` and `glass` keep `BODY_COLOR` and `GLASS_COLOR` (`game/car_model.gd:7-8`);
  four new constants, this plan's choice until the owner sees a truck: cargo `#e6e8eb`, bed `#6b7178`, frame
  `#33383e`, trim `#1f2327`;
- `glass` is drawn on `CABIN_LAYER`, which the driver's camera leaves out (`car_model.gd:15-16`, `main.gd:594`);
- a lamp's colour by kind and its glow by the state (`car_model.gd:11-14`, `:77-90`), unchanged;
- how a tyre is made: 24 segments, and the light bar that shows its turning, sized from the tyre sent (`:120-137`).

**Not moved, and named:** the chase camera's place, 7.0 m behind and 2.6 m up (`main.gd:628-630`), and
`LOOK_ANGLES` with "The car is left-hand drive" (`main.gd:62-65`). They are the camera's and the looks', sized for a
car; a long vehicle needs them from somewhere, and no task says so (section 13).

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
(`crates/sim-protocol/src/lib.rs:286`), having a list.

- **Single or twin is sent as the tyres' places**, not as a word, so the script holds no rule of what twin means.
- **The outline stays in the welcome.** Nothing in the game reads it after this change. `Host::same_setup` reads the
  two fields (`crates/sim-server/src/host.rs:322-325`) and so does a server test (`tests/server.rs:128`); neither
  file is the builder's, and the box the judges use is a fair thing for a client to be told.
- `convert::vehicle_info` (`convert.rs:324-339`) copies `params.drawn()` field by field; the enums are matched
  without a catch-all, as the events are (`project/reviews/T-2204/plan-2.md:652-654`).

**Rule 5.** A recording "whose car has other drawn dimensions" is refused (`system-model.md:109-113`).
`same_setup` compares the outline and the axles today (`host.rs:317-329`). Unedited, it still compiles and then
compares the axles with their new fields too, so other wheels, places or tyres are refused. Parts, lamps and the eye
need three lines there (section 4, grant 5).

### 2.6 How far "every unit" goes

One unit. A trailer's description is "read and checked, and driven by nothing yet" (`params.rs:47`); the
configuration takes none and the welcome has one vehicle (`sim-protocol/src/lib.rs:229`). T-2211's criterion
couples a trailer and says nothing of drawing it (`SPEC-sim-vehicles.md:723-731`). So:

- this criterion is proved for the driven vehicle, with one axle group of three axles and a twin axle;
- `TrailerParams` gains nothing, and a trailer's file with `[[draw]]` stays refused, as every part of the design is
  "until the task that reads" it (`description.md:64`);
- `drawn`'s functions take an outline and a frame, not a vehicle, so a trailer's parts and lamps are a call away;
- a second unit in the welcome and in each update has no criterion (section 9).

### 2.7 The formats

| Format | At build time | After | Why |
|---|---|---|---|
| protocol | 11 (`crates/sim-protocol/src/codec.rs:17`) unless a neighbour took a number | the next free, once | the welcome changes |
| snapshot | 10 after T-2204 (`project/reviews/T-2204/plan-2.md:662`; 9 today, `crates/sim-core/src/snapshot.rs:18`) | the next free, once | `VehicleParams` is in `SimConfig`, "Saved inside every snapshot" (`crates/sim-core/src/lib.rs:67-79`) |
| replay | 6 (`crates/sim-core/src/replay.rs:32`) | 6 | key frames are snapshots as bytes (`replay.rs:42`) |
| checkpoint | 3 (`crates/sim-server/src/checkpoint.rs:14`) | 3 | the same |

**What refuses an old client:** the codec refuses a message of another version (`codec.rs:48-52`); the host answers
it, and a `Hello` of another version, with `Refused` and both numbers (`host.rs:103-125`). The bridge and the server
are built from one workspace, so an old client is an old build. **What refuses an old recording:** a snapshot by its
format, and every snapshot, checkpoint and replay by its build id, which this change moves by adding files under
sim-core's `src/` (`project/reviews/T-2204/plan-2.md:674-676`). Nothing is converted
(`SPEC-sim-vehicles.md:609-611`). The comments above both numbers gain their entry (`codec.rs:8-16`,
`snapshot.rs:10-17`), and so does the literal "this side speaks version 11" in the protocol's test
(`crates/sim-protocol/src/lib.rs:779`).

### 2.8 The bridge and the game

**The bridge** (`crates/godot-bridge/src/lib.rs`) gains four accessors, in the form of `vehicle_files`, which
returns a `VarArray` of `VarDictionary` (`:919-930`):

- `vehicle_parts()`: each `{role: String, center: Vector3, half: Vector3, inset_front, inset_rear, inset_sides}`;
- `vehicle_axles()`: each `{center: Vector3, track, radius, width, tyres: PackedFloat32Array}`;
- `vehicle_lamps()`: each `{kind: String, center: Vector3, half: Vector3}`, the kinds in the words the model's lamps
  are keyed by today: head, brake, reversing, left, right (`game/car_model.gd:20`);
- `driver_eye() -> Vector3`.

It loses `body_center`, `body_half_extents`, `wheel_width` and `wheel_sizes` (`:419-456`), whose one reader is
`main.gd:284`. `wheel_radius` stays: the menu's check reads it (`game/tests/menu.gd:572`, `:587`).

**`game/car_model.gd`** is written again around `build(parts: Array, axles: Array, lamps: Array)`:

- a part without insets is a `BoxMesh`, as `_add_box` makes it today (`:104-112`), so the sedan's two parts are the
  meshes they were. A part with an inset is a mesh of its eight corners, six flat faces with their normals set, in
  the way `game/streets.gd` builds its prisms (`:535-554`). The role gives the material, and the layer for glass;
- a wheel keeps its steering pivot and its spinner; under the spinner stands one tyre for each place sent, the
  first tyre the spinner's first child. `wheels.gd` reads exactly that: `car._steer_pivots[i]`, `car._spinners[i]`
  and `spinner.get_child(0).mesh` as a `CylinderMesh` of the axle's radius and width (`game/tests/wheels.gd:128-133`).
  Each pivot stands at its axle's rest place until the first state moves it;
- a lamp is a box of the size sent at the place sent, lit by `set_lamps` as today; a kind no lamp has is lit without
  an error (today `_lamps[kind]` would fail, `:88`);
- `wheel_count`, `set_wheel`, `set_lamps`, `CABIN_LAYER` and the eight colour constants keep their names.

**`game/vehicle_box.gd` needs nothing.** It takes two constants, `CarModel.BRAKE_COLOR` and
`CarModel.INDICATOR_COLOR` (`:9-10`), which stay, and places its own lamps (`:51-58`). Its first comment says its
lamps are "placed as on the player's car (game/car_model.gd)" (`:3`): the player's lamps are now placed by the
simulation. That sentence is the traffic session's to correct; no code of theirs changes.

**`game/main.gd`**, only what builds the car:

- `_match_car_model` (`:281-298`) reads the four accessors, keeps the model while the description is the same and
  builds a new one when it differs, as today. It sets the driver's camera to the eye after the camera has moved
  into a new model;
- `_build_cameras` places the driver's camera at `sim.driver_eye()` where the constant stands (`:591-593`).

Whether `==` compares two arrays of dictionaries by value in this Godot (4.7.2, `driving-simulator/README.md:49`)
was not read in this session. The new check holds both directions (the same vehicle again keeps its model; another
gets a new one), so a wrong guess is a red check, not a hidden fault.

### 2.9 The cost, and rule 4

**At the start**, for each model built (a vehicle of another description; `main.gd:283-298`):

| | Nodes | Meshes and materials |
|---|---|---|
| the sedan today: 2 boxes, 4 wheels of 4 nodes, 10 lamps (`car_model.gd:27-57`, `:115-139`) | 29 | 20 |
| the sedan after: 2 parts, 4 wheels with one tyre, 10 lamps | 29 | 20 |
| five axles, the first single and four twin, 6 parts, 10 lamps | 73 | 52 |
| the most a file can ask: five twin axles (`params.rs:14`), 32 parts, 10 lamps | 103 | 82 |

A wheel is a pivot, a spinner and two meshes a tyre. The welcome grows by about 380 bytes for the sedan (two parts
of 37 bytes, 21 more for each axle, ten lamps of 25, the eye), once a connection; at the cap of 32 parts by about
1.5 kB.

**Each frame:** one `set_wheel` for each wheel, at most ten (`main.gd:333-334`), as today; a twin tyre rides on its
wheel's spinner and costs nothing more; the lamps are lit as today (`main.gd:556-569`). No part and no tyre is
touched after the model is built. The other road users are drawn by other files and are not changed.

**In the simulation:** nothing in a tick. The checks run when a description is loaded or restored. A key frame is a
whole snapshot, and each grows by the description's new bytes: 97 for the sedan (one count, two parts of 37, the
lamps 9, the cab 13), 3 for a vehicle that gives none, on about 2,640 today
(`project/reviews/T-2204/plan-2.md:697-698`). The recording's bound of 32 MiB then holds about 4 % less driving. It
is measured, not claimed (step 5): rule 12 (`system-model.md:173-176`).

**Rule 4** ("The same inputs give the same states", `system-model.md:99-101`) is not touched: what is drawn is part
of the description, saved in the snapshot and so the same in a replay; no tick reads it; the game sends nothing
new. A test drives the sedan with and without its three tables and compares the vehicle's view tick for tick.

**Who can reach it.** One player, one machine (`SPEC-sim-vehicles.md:786-791`): a file "names no other file: the
parts to draw are shapes given in the file, not models loaded from a path". The file's parts are bounded in number
and checked for finite numbers before the game is sent them, from a file and from a restored state alike. No
personal data, no new way in.

## 3. The steps, in order

A test is written and seen to fail before the code that makes it pass; one that cannot compile yet is red by the
compiler's message, which the builder notes. After each step the crate's tests run.

**Step 0, before any edit.** Read again what section 12 names. Count `vehicle/` and the touched files the way the
modules page counts (`docs/driving-simulator/modules.md:42-44`, `tools/module-graph.py`'s `count`). Take the
builder's own capture of the recorded drives (`project/reviews/T-2151/baseline/README.md:22-25`). Confirm the grants
of section 4; without grants 1 to 4 stop with a question, since nothing can be built.

**Step 1: sim-core, the description and the module.** Tests first.

- `drawn_tests.rs`: each refusal of 2.2 by its words, with NaN and an infinite number among the values; each limit
  from both sides (32 parts and 33; insets a hair under and at the part's size; a height at the floor and a hair
  below). The cover: one part equal to the outline, two that meet, a gap of 2 mm refused with a place inside it
  named, a gap of half a millimetre taken, a bare corner refused, no parts taken. The eye: outside the outline,
  inside a body part, inside a glass part, in the wedge an inset cuts away. The placing of a part with insets, of
  the ten lamps on a given outline, of the defaults; the tyres of a single and a twin wheel.
- `vehicle/params_tests.rs`, added: the sedan's file drawn as 2.1's table says, each number written out with its
  old formula beside it, and its axles (middles 1.08 m ahead and 1.62 m behind, 0.23 m below the centre of mass,
  track 1.56, one tyre at 0); each new refusal through `from_toml` on the sedan's text; an unknown role, and an
  unknown key in each new table, `mirrors` in `[cab]` among them; a trailer's text with `[[draw]]` refused; every
  file under `data/vehicles/` gives the three tables. The tests of today pass unedited.
- `crates/sim-core/tests/drawn.rs`, new: the sedan with and without its three tables gives the same vehicle view
  for 600 ticks of the same inputs; a snapshot restores the same drawn description; the three-axle file gives four
  parts, axles at 2.87 and 1.27 m ahead and 2.53 m behind, tyres at ∓0.184 on the third, the eye at
  (−0.55, 1.30, −3.17); a configuration whose body is wider than its parts is refused by `Sim::new`, naming `draw`.
- `crates/sim-core/tests/drawn_alone.rs`, new, in the form of `tests/traffic_data_alone.rs` (and of T-2204's
  `tests/drivetrain_alone.rs`, which will exist): `drawn.rs` compiled alone, serde the only crate left to it.
  `tests/alone/mod.rs` and `tests/traffic_modules.rs` are used as they are, never edited.
- Then the code: `drawn.rs`; the two lines of `lib.rs`; `vehicle/params.rs` as 2.3 says; the snapshot's number and
  comment; the tables in `data/vehicles/sedan.toml` and in the tests' three-axle file.
- Then: sim-core's tests; every drive under `data/scenarios/` with `--check`; a second capture, compared with step
  0's: every path and every fault the same, the state hashes not ("the state hash may change with the state's
  shape", `baseline/README.md:4-5`).

**Step 2: the wire and the conversion.** Tests first.

- sim-protocol: `messages_round_trip_through_the_codec` builds the new `VehicleInfo` (`lib.rs:637-647`); the
  version's literal (`:779`).
- `convert.rs`, in its own tests: the sedan's welcome holds `drawn()` field by field, each role and kind by its own
  word.
- `crates/sim-server/tests/axles.rs` (grant 4): the three-axle welcome gives each axle's place, track and tyres,
  two on the third; a replay or a checkpoint is refused, with "dimensions", for a vehicle whose third axle is
  single, and, with grant 5, for one with another part, another lamp height or another eye.
- Then the code: the types, the version, `convert::vehicle_info`; with their grants the literals in
  `tests/server.rs` and `tests/axles.rs`, the line in `tests/replay.rs`, and `same_setup`.
- Then: the tests of sim-protocol and sim-server; the recorded drives with `--check` again.

**Step 3: the bridge.** The four accessors; the four that go. Its crate's tests and clippy. No game check passes
between this step and the next: `main.gd` still calls what went.

**Step 4: the game.** The check first, `game/tests/vehicle_model.gd` with its scene, written whole and run red (the
model's `build` does not take a description yet). It prints `VEHICLE MODEL OK` or `VEHICLE MODEL FAIL`:

- **A, a description of the check's own**, no simulation: every role, a part with all three insets, an axle of
  three tyres, one lamp. The model then holds exactly that: one mesh for each part at its box with its role's
  colour, glass alone on the cabin's layer; the inset part's top corners where the numbers put them; a tyre at each
  place under each of the two wheels, of the radius and width given; the lamp of its kind at its place; and no
  other mesh. This is what holds "no shape of a vehicle is in the game's scripts": a shape the script brought of
  its own would be a node too many or a node moved.
- **B, the three-axle file**, through the real bridge and server as `wheels.gd` drives it (`:76-103`): the model
  holds what the bridge gives, part by part, tyre by tyre, lamp by lamp. Against the file: four parts; one tyre a
  wheel on the first two axles and two on the third, 0.184 m either side; ten lamps; the driver's camera at
  (−0.55, 1.30, −3.17) in the model. Before the first state each wheel stands at its axle's rest place. The lamps
  light with the state: head lamps with the lights, brake lamps with the brake, an indicator's with its flash.
- **C, the sedan:** two parts, body and glass; four wheels of one tyre; ten lamps; the camera at
  (−0.37, 0.62, 0.55), where it was.
- **D:** the same vehicle started again keeps its model; the other vehicle gets a new one with the camera in it.

For the inset part the check reads the mesh's corners back from the engine. If the engine without a screen gives
none, the check compares the eight corners the model built the mesh from, which the model then offers, with its own
arithmetic, and the mesh's box; the handoff says which it was.

Then `car_model.gd` and the two places in `main.gd`. Then every check without a screen of
`driving-simulator/README.md:115-175`, `wheels.tscn` unedited among them. The menu's check has two known races by
timing (T-2246): a failure of that kind is reported, never repaired.

**Step 5: the measurements and the pages.** `an_axle_costs` and T-2181's `what_a_recording_costs` are run again
(T-2204's plan places them: `project/reviews/T-2204/plan-2.md:689`, `:1233`), each as its page gives the command,
for the figures of section 6, with the machine and the date. Then the pages, the docs lint after each.

**Step 6: the pictures and the gates** (sections 7 and 8).

## 4. The files

**Created:** `crates/sim-core/src/drawn.rs`, `drawn_tests.rs`; `crates/sim-core/tests/drawn.rs`,
`tests/drawn_alone.rs`; `game/tests/vehicle_model.gd`, `vehicle_model.tscn` (Godot adds a `.uid` beside the script).

**Changed, inside the brief's list:** `crates/sim-protocol/src/lib.rs`, `codec.rs`;
`crates/sim-server/src/convert.rs`; `crates/godot-bridge/src/lib.rs`; `game/car_model.gd`; `game/main.gd`
(`_match_car_model`, the driver's camera in `_build_cameras`, the variable that keeps the description);
`crates/sim-core/src/vehicle/params.rs`, `params_tests.rs`; the pages of section 6.

**Outside the brief's list.** The brief lets a plan narrow the list, not widen it, so each of these waits for the
coordinator's word. The build cannot be done without the first four.

| # | File | What, and why |
|---|---|---|
| 1 | `crates/sim-core/src/drawn.rs`, `drawn_tests.rs`, `tests/drawn.rs`, `tests/drawn_alone.rs`; two lines in `src/lib.rs` | the new module. In `vehicle/params.rs` instead it would take the vehicle module from 1,342 lines (about 1,390 after T-2204, `project/reviews/T-2204/plan-2.md:242-243`) to about 1,700, past the guide of 1,500 |
| 2 | `crates/sim-core/src/snapshot.rs` | the number and one line of its comment: "Bumped whenever the layout of the saved state changes" (`:10`) |
| 3 | `data/vehicles/sedan.toml`; `crates/sim-core/tests/vehicles/three-axle.toml` | the tables of 2.1. The sedan's shape has to stand somewhere once it leaves the script |
| 4 | `crates/sim-server/tests/server.rs`, `tests/axles.rs`, `tests/replay.rs` | `AxleInfo` gains fields, so its two literals no longer compile (`server.rs:123-127`, `axles.rs:61-64`): the first becomes a compare of each axle's radius and width, the second gains the fields. `replay.rs:276` widens the sedan's body to 2.2 m and builds a `Sim` (`:277`); its parts then no longer cover its outline, so one line after it empties them: `wide.vehicle.draw.clear();`. The new cases of step 2 go into `tests/axles.rs`, T-2203's file |
| 5 | `crates/sim-server/src/host.rs`, `same_setup` | the closure `size` (`:322-325`) returns the whole `VehicleInfo` with its name emptied, in place of the three fields; the refusal's words stay. Without it the build still passes, and rule 5 holds for the outline and the axles only: the page then says that a recording of a vehicle with other parts, lamps or eye is played on the drawn one |
| 6 | `docs/driving-simulator/sim-vehicles/description.md`, `sim-core/recording.md`, `sim-core/README.md`; `driving-simulator/README.md` | section 6: sentences this change makes untrue (D-0151), and the new check's command in the list of checks |
| 7 | `project/module-sizes.yaml` | the bridge's row (`:172-185`; the page's table is written from it). The handoff gives the figure; the edit is the coordinator's |

**Not touched, though near:** `crates/sim-core/src/vehicle/mod.rs` and `wheel_tests.rs`; `replay.rs` and
`checkpoint.rs`; `game/vehicle_box.gd`, `game/traffic_view.gd`, `crates/sim-core/src/traffic*.rs`; the instruments
and the controls; `game/tests/wheels.gd`, `menu.gd` (it writes its test vehicles from the sedan's text by
replacing a name, a mass, a radius and the driven axles, `:501-509`, so the new tables travel with it) and every
other check; `_take_screenshots`; every file under `data/scenarios/`; `driving-simulator/overview.md`.

## 5. The module boundaries

Layers by `docs/driving-simulator/modules.md`: the simulator "has no layer table yet" and its direction is held
"only at the traffic's boundary" (`:142-143`); T-2204 adds the drivetrain's.

- **Adds** `sim-core/drawn`, below `sim-core/vehicle`, a leaf; its direction is held by the compiler
  (`tests/drawn_alone.rs`). About 250 production lines.
- **Stays inside** `sim-core/vehicle` for the description's fields and their check: about 1,455 lines after this
  and T-2204, counted as the page counts. If the count passes 1,500, the placing of the axles moves into `drawn` as
  a function of plain numbers, and the handoff says so.
- **Crosses**, in the direction the data already flows: `sim-protocol` (the welcome; 507 lines today, about 565),
  `sim-server`'s conversion (360, about 405), `godot-bridge` (1,202 today, about 1,250: four accessors of some 75
  lines in, four of some 30 out; under the guide, and its row in the table moves), the game's car model. No
  dependency points another way: sim-core knows neither the protocol nor Godot (`system-model.md:80-82`).
- **Moves** the vehicle's shape out of the game: after it, `game/car_model.gd` knows roles, kinds and how to make
  a mesh; `game/main.gd` knows no seat.

The handoff's sentence: the change adds the module `sim-core/drawn` below `sim-core/vehicle`, widens the welcome in
`sim-protocol` and with it the conversion, the bridge's accessors and the game's car model, and crosses no other
boundary; it was built by Claude Opus 5.5 with Codex gpt-6-astra as reviewer.

## 6. The documentation

Each page is touched with `track docs touch T-2209 tech <page>`, and the docs lint runs after each. Every sentence
is found by its words; the lines are those of 2026-12-10. No new page.

- **`docs/driving-simulator/sim-vehicles/description.md`** (grant 6) gains the description of what is drawn: a
  section with the three tables key by key, their units, defaults and refusals; the lamps' rule; a twin wheel's two
  tyres; the line of 2.4; what the welcome carries. Untrue after the change: the table of what a file holds
  (`:38-50`); "an axle's `tyres`, single or twin, for the drawing (T-2209)" under what nothing reads (`:61`);
  "`[cab]` (T-2222), `[[draw]]` (T-2209)" under what is refused (`:64`), where `[cab]` now gives the eye and its
  mirrors wait for T-2222; the list of refusals (`:122-137`); the snapshot sizes of the cost table (`:139-152`),
  renewed by `an_axle_costs` with its command, machine and date; the tests (`:154-167`).
- **`docs/driving-simulator/sim-game/README.md`:** the driver's eye (`:90`); the model's paragraph (`:213-214`),
  which becomes what the game draws from: parts by role, tyres, lamps, the eye, what stays the game's look, and the
  new check. Its list of code and checks where it has one.
- **`docs/driving-simulator/sim-core/messages.md`:** the version's sentence (`:40-41`) and the `Welcome` line
  (`:57`).
- **`docs/driving-simulator/sim-vehicles/README.md`:** the welcome's sentence under who can reach it (`:209`); the
  gap this closes (`:241`); new gaps: the trailer is not drawn, the chase camera and the looks' angles are a car's,
  the variant's key and the steering wheel's turns are not sent (the last stays T-2152's, `:240`). A short group of
  rules for what is drawn, marked with this task; the detail is on the description's page, since this page is near
  its size limit (`project/reviews/T-2204/plan-2.md:1002-1003`). Its `code:` list.
- **`docs/driving-simulator/modules.md`:** a contract for `sim-core/drawn`, written by hand in the form of the two
  there (`:101-132`): owns, exposes, depends on (serde alone), must never know (the vehicle's state, the physics,
  the tick, the protocol), how it is replaced, enforced by. The sentence on where the order is held (`:142-143`),
  as T-2204 leaves it. The table's rows are tool-written from the registry (`:41`, `:46`): grant 7.
- **`docs/driving-simulator/sim-core/recording.md`** (grant 6): a key frame's size and what follows from it, as
  T-2204 leaves them (`project/reviews/T-2204/plan-2.md:1030-1037`), renewed by `what_a_recording_costs`.
- **`docs/driving-simulator/sim-core/README.md`** (grant 6): the snapshot's format number (`:149`).
- **`driving-simulator/README.md`** (grant 6): the new check's lines after the wheels' (`:172-175`).
- Not edited: `docs/driving-simulator/system-model.md`. Rule 5's sentence stays true with grant 5; without it the
  builder asks before the handoff, since the rule's page is not theirs.

## 7. The gates

Each as the builders' rules give its command: the Rust tests by crate (sim-core, sim-protocol, sim-server,
godot-bridge); `cargo fmt --check`; clippy with warnings denied; every recorded drive with `--check`; the texts'
test and the data's provenance test (`crates/sim-core/tests/data_provenance.rs:20-53` reads the sedan's first
comment, which keeps its four labels); every check without a screen; the docs lint; the compare with the baseline
of 2026-12-06 and with step 0's capture; `track check --no-git`. No game check runs while a capture runs
(`project/reviews/T-2204/plan-2.md:932-934`). After every fix a review asks for, the gates run again in full.

## 8. What a player sees, and the pictures

**What a player sees.** The driven vehicle, in the three views, is built from its file. The sedan looks as it did,
and the driver's seat is where it was. A file under `data/vehicles/` with other parts, another eye or a twin axle
is drawn so when it is chosen on the menu's vehicle step. No action is added, so the controls page gains no row.

**The pictures of this task:** the guarded screenshot run, once after step 4 and at most twice more. It draws the
sedan only, from behind, from the driver's seat and from above (`game/main.gd:990-1005`, `:1045-1053`). Compared
with T-2203's pictures they prove two things: the sedan drawn from its file's parts and lamps is the sedan of
before, its lamps lit (`view-behind.png`, taken with the lights and the left indicator on, `:1048-1053`); and the
driver's view from the file's eye is the view of before (`view-driver.png`).

**Pictures owed, and by whom.** No picture of this run shows a wheel from the side, a twin tyre, a part with a
sloped top or a role beyond body and glass; the check without a screen is their only evidence here.

- A side view with every wheel of that side: T-2248. It then shows the sedan's single tyres.
- A twin tyre, three axles, a cargo box and a sloped windscreen in a picture: when a truck stands under
  `data/vehicles/`, T-2210, in T-2248's view.
- Not planned: a picture of the tests' three-axle vehicle. It would put a tests' file into the screenshot run of
  `main.gd`, which is not the builder's part of that file. If the owner wants that picture before T-2210, it is
  about ten lines there and the coordinator's to give.

**What still has no screen or setting:** no screen shows a vehicle before it is chosen (the vehicle step lists a
name and numbers; the picker is not this task's); the paint and the other roles' colours are constants, with no
setting; the chase camera's distance has no setting and does not follow the vehicle's length.

## 9. The variant's key, the steering wheel's turns, the trailer drawn

The work log's note of 2026-12-09 is right: the spec's *What the game is sent* lists, at the start, "the variant's
key" and "the turns of the steering wheel" (`SPEC-sim-vehicles.md:599-601`), and no criterion names either. This
plan sends neither: nothing in the game reads them, and the brief says to add nothing quietly.

- **The variant's key.** The nearest criterion is T-2215's, "the menu lists variants" (`:742-745`), the first place
  the game shows a variant. Its words do not say the key is sent. A criterion the spec lacks, or words for T-2215.
- **The steering wheel's turns.** The vehicles page gives the gap to T-2152 (`sim-vehicles/README.md:240`), the
  controllers' spec, which the vehicles' spec names as a reader (`SPEC-sim-vehicles.md:819-820`). T-2206's
  criterion draws the rev counter, the gear and the lamps, not a steering wheel (`:708-710`). A criterion the spec
  lacks, or T-2152's.
- **The trailer drawn.** "For each unit" (`:598`, `:602`), while the criterion of T-2211 couples a trailer and
  proves it by measurements (`:723-731`). The second unit in the welcome and in each update, and its model, have
  no criterion. Words for T-2211, or a criterion the spec lacks.

Amending a live spec is the approving session's. The builder writes the three as gaps on the vehicles page without
naming a task of its own choosing, except T-2152, which the page already names.

## 10. What is left out, and why

- A trailer's `[[draw]]` and lamps, a second unit sent, the trailer's model: 2.6 and section 9.
- The mirrors in `[cab]`: T-2222. The instruments: T-2206. The four vehicles and their look: T-2210.
- The variant's key and the steering wheel's turns: section 9.
- The chase camera and the looks' angles by vehicle: no task; named (section 13).
- A body that tips, an axle that lifts, doors, a steering wheel drawn: later criteria (`:732-734`); a part has no
  motion here.
- A rule that the wheels stand inside the outline: none exists for one tyre today; a file's own numbers.
- One material a role, shared: no need at 82 meshes at most.
- A setting or a screen for colours: not asked; named in section 8.
- A picture of a twin tyre: section 8.

## 11. What the builder must not decide by itself

- The keys of 2.1, their meaning, their defaults and that they are optional; the sedan's and the test file's numbers.
- The numbers of the rules: the lamps' shares and sizes, 1.15 widths between a twin's tyres, 32 parts, 1 mm.
- The fields of 2.5, and that the outline stays in the welcome.
- The four colours of 2.4.
- Any edit of a file in section 4's table without its grant, and any file outside that table. In particular
  `host.rs`, `snapshot.rs`, `tests/server.rs`, `tests/replay.rs`, `_take_screenshots`, `vehicle_box.gd`,
  `wheels.gd`, `menu.gd`.
- Sending the variant's key, the steering wheel's turns or a second unit.
- Repairing the menu check's races, or any failing check that this change did not break.
- A new page, a new dependency, a new picture in the screenshot run.
- If a format's number at build time is not the one section 2.7 expects: take the next free one, once, and say so.
- If a check or a test of another session fails because the sedan's file gained tables: stop and ask; do not edit
  it and do not move the tables.

## 12. What the builder reads again before the first edit

By their text; a line number here says where it stood on 2026-12-10.

1. `track context T-2209`; the spec's *The description of a unit* (the rules *Shapes and outline* and *How it is
   drawn*), *What the game is sent*, the criterion, and the Performance, Authorization and Boundaries notes.
2. `vehicle/params.rs` after T-2204: `VehicleParams` and its attributes; `from_toml`, `check`, `check_unit` and
   where `check_shapes` is called; `Size::placed`, `Shape::placed`, `origin`, `axle_place`, `body_box`; `AxleTyres`;
   `MAX_AXLES`; that the refusal helpers from `positive` to `refuse` are still private (`drawn` writes its own).
3. `vehicle/params_tests.rs`: `edited`, `with_axle`, and each needle of the tests under "The shapes", against the
   new text of the sedan's file: every needle must still stand, and stand where the test means it.
4. `crates/sim-core/src/lib.rs`: the module list and the re-exports; `SimConfig`; `State::check`; `Sim::new_on`.
   `snapshot.rs`: `FORMAT_VERSION` and its comment.
5. `tests/alone/mod.rs`, `tests/traffic_data_alone.rs`, T-2204's `tests/drivetrain_alone.rs`,
   `tests/traffic_modules.rs`: the form to follow.
6. `crates/sim-protocol/src/lib.rs`: `Welcome`, `VehicleInfo`, `AxleInfo`; the two tests named in step 2.
   `codec.rs`: `PROTOCOL_VERSION` and its comment.
7. `crates/sim-server/src/convert.rs`: `vehicle_info` and the file's tests. `host.rs`: `same_setup`, and whether
   T-2181 is approved. `rg "AxleInfo|VehicleInfo|body_half_extents|body_center" driving-simulator/crates`: every
   reader, since a new one may have come.
8. `crates/godot-bridge/src/lib.rs`: `vehicle_files` for the form; the accessors from `wheel_center` to
   `wheel_sizes`; `first_axle`.
9. `game/car_model.gd` whole. `game/main.gd`: `_match_car_model`, `_build_cameras`, `_show_switches`, where a new
   state sets the wheels, `_take_screenshots` (what T-2231 added), and `rg "body_center|body_half_extents|
   wheel_sizes|wheel_width|_car_size|CarModel\." driving-simulator/game`.
10. `game/tests/wheels.gd` whole (what it reads of the model, how it drives two vehicles); `game/tests/menu.gd`,
    its part F; `game/vehicle_box.gd`, its first lines; `game/streets.gd`, `_prism` and `_flat`;
    `game/training_ground.gd`, `flat_material`.
11. `data/vehicles/sedan.toml` and `crates/sim-core/tests/vehicles/three-axle.toml` whole, and any vehicle file
    T-2204 added.
12. The pages of section 6, each sentence by its words, after T-2231's, T-2204's and T-2181's edits; T-2203's notes
    "For later tasks" in its last finish; `project/reviews/T-2203/pictures/`.

## 13. For the coordinator

1. **The grants of section 4**, 1 to 7. Without 1 to 4 the build cannot start. 5 is three lines in T-2181's
   `host.rs`; without it a named gap. 6 and 7 are pages and a registry file this change makes untrue.
2. **Three things the spec's criteria do not name** (section 9): the variant's key in the welcome, the steering
   wheel's turns in the welcome, the trailer drawn. Each needs a criterion or words in an existing one.
3. **The spec's file shape** names `[cab]` and `[[draw]]` and no key in them, and no table for the lamps' heights.
   This plan's `[lamps]`, `eye_m`, `role` and the three `inset_*_m` keys are for the spec's next amendment.
4. **Named, with no task:** the chase camera's place and the looks' angles are a car's (2.4). A vehicle 8 m long
   needs them from its description or from a setting.
5. **For the traffic session:** the first comment of `game/vehicle_box.gd` (2.8). No code of theirs changes.
6. **Pictures:** this task's show the sedan unchanged; a wheel from the side waits for T-2248 and a twin tyre for
   T-2210 (section 8).
7. **The description is saved in every snapshot**, so every key frame grows by its drawing: 97 bytes for the
   sedan, about 4 % (2.9). The other way, a description of the drawing kept outside `SimConfig`, would need the
   file parsed twice and the host's start changed, and a recording would no longer say how its vehicle was drawn.
   Not planned; said here because it costs recording time.
