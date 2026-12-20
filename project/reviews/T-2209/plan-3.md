# T-2209, plan 3: the game draws a vehicle from its description

Planner: Claude Fable 5.2, 2026-12-10, round 3, after the plan reviewer's second `revise`
(`project/reviews/T-2209/plan-2.answer.json`). This plan is whole: plans 1 and 2 are not needed beside it. Every
fact was read in this session and is quoted as file:line. Paths are relative to the repository's root; `crates/`,
`game/` and `data/` stand under `driving-simulator/`. The tree moved during this round: T-2204 is being built
(`project/tasks/T-2204.md:6`) and so is T-2251 (`project/tasks/T-2251.md:6`), whose protocol number came into the
tree while this plan was written (`crates/sim-protocol/src/codec.rs:18` reads 12; its page still says 11,
`docs/driving-simulator/sim-core/messages.md:41`). The lines of its files were read last. A line number says where
a thing stood then, and the builder finds each by its text (section 12).

## 0. Is the task still worth doing as written

**Still needed.** One part is delivered: T-2203 sent each axle's wheel size and drew one wheel for each of the
simulation's (`crates/sim-protocol/src/lib.rs:295-300`, `game/car_model.gd:40-44`). The rest is open:

- the body's form, the cabin and the lamps are formulas in the game's script, such as
  `belt := bottom + 0.45 * (roof - bottom)` and lamps at `0.62` of the half width (`game/car_model.gd:32-57`);
- the driver's eye is a constant of the sedan (`game/main.gd:594`): "The driver's eye sits where it sits in the
  sedan, whatever the vehicle." (`docs/driving-simulator/sim-game/README.md:90`);
- "The game draws every vehicle's body in the sedan's form, and twin tyres as one wheel. <!-- T-2209 -->"
  (`docs/driving-simulator/sim-vehicles/README.md:261`);
- a file may not say what is drawn: "`[cab]` (T-2222), `[[draw]]` (T-2209)" are refused
  (`docs/driving-simulator/sim-vehicles/description.md:65`), since `VehicleParams` refuses unknown keys
  (`crates/sim-core/src/vehicle/params.rs:24-25`).

No decision or amendment has overtaken the criterion (`project/specs/SPEC-sim-vehicles.md:716-718`). Two of its
words, "every unit", reach further than the simulation does today: 2.6.

## 1. What the plan decides, in short

1. A vehicle's file gains `[[draw]]` (the parts), `[lamps]` (two heights) and `[cab]` (the driver's eye), given
   together or not at all. The sedan's file gets the numbers the game's formulas gave.
2. A new leaf module of sim-core, `drawn`, holds their types, their checks and the placing. A test crate compiles
   it alone. The checks run on the file's numbers and again on the description as placed.
3. The welcome carries the whole description in the model's frame, and the game computes no place and no size of
   a vehicle. `Host::same_setup` compares all of it (rule 5). The protocol and the snapshot each go up once.
4. Evidence: a new check without a screen, `game/tests/vehicle_model.tscn`, beside `wheels.tscn`, which stays; and
   pictures: the sedan before and after, and two of the tests' three-axle vehicle.
5. Named and not built: a trailer's drawing, the variant's key, the steering wheel's turns (2.6, section 9).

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

The tables are not required because the vehicle texts written inside tests give none
(`crates/sim-core/src/vehicle/wheel_tests.rs:572`, `:622`; `crates/sim-core/tests/axles.rs:98`, `:138`; T-2204's
`crates/sim-core/tests/vehicles/manual.toml`), and none of those files is the builder's. A test holds the shipped
data instead: every file under `data/vehicles/` gives its drawing.

**The sedan's numbers** are today's formulas worked out for its file (4.70 by 1.80 by 1.45 m, clearance 0.15, centre
of mass 0.55 high, wheels of 0.32, one shape from `[-0.90, 0.15, -2.35]` to `[0.90, 1.45, 2.35]`), to the
millimetre:

| What | From (`game/car_model.gd`, `game/main.gd`) | In the unit's frame |
|---|---|---|
| body part | `bottom` = floor + 0.85 × 0.32 (`:32`); `belt` = bottom + 0.45 × (roof − bottom) (`:33`) | `[-0.90, 0.422, -2.35]` to `[0.90, 0.885, 2.35]` |
| glass part | 1.8 × half width, 1.05 × half length, 0.08 × half length back (`:37-38`) | `[-0.81, 0.885, -1.046]` to `[0.81, 1.45, 1.422]` |
| lamps' height | bottom + 0.7 × (belt − bottom) (`:46`) | 0.746, front and rear |
| eye | `Vector3(-0.37, 0.62, 0.55)` from the centre of mass (`main.gd:594`) | `[-0.37, 1.17, 0.28]` |

The frame's origin is 0.27 m behind the sedan's centre of mass (wheelbase 2.70, share 0.60; `params.rs:507-510`), so
the eye sent comes out at today's (−0.37, 0.62, 0.55). Unrounded, the values are 0.8846, 0.74582, −1.04575 and
1.42175: the new drawing differs from the old by under a millimetre, and the tests compare with 1 mm. The new values
are grade D, a design choice (the sedan as the game drew it), said in a comment at the head of each table, as rule 8
allows (`docs/driving-simulator/system-model.md:147`).

**The tests' three-axle file** (`crates/sim-core/tests/vehicles/three-axle.toml`) gains the three tables; no second
test file is added and nothing goes under `data/vehicles/`. It has two axles in its front group and one in its rear
group (`:24`, `:41`, `:58`), the third with twin tyres 0.32 wide (`:63`, `:66`); its body is 8.00 by 2.40 by 3.00 m,
clearance 0.40, centre of mass 1.00 high (`:14-21`); its first shape starts at z −4.30 (`:77-79`):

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

The file has five readers: `src/vehicle/force_tests.rs:9` (forces, `:464`), `src/vehicle/wheel_tests.rs:9`,
sim-core's `tests/axles.rs:9`, sim-server's `tests/axles.rs:9`, whose welcome step 2 rewrites, and
`game/tests/wheels.gd:12`. None asserts what these tables change. Its header names four (`:2-3`): the sentence is
written again with `force_tests.rs` and this build's readers.

### 2.2 The checks

They run in `check_unit`, after `check_shapes` (`params.rs:362`, `:394`), so a shape's refusal stays the first
message: the vehicle's tests edit the sedan's text wherever a needle stands (`vehicle/params_tests.rs:64-67`), and
`from_m = [-0.90,` (`:322`) will stand in the body part too. Checks 0 to 6 run in the unit's frame, on the file's
own numbers; check 7 runs on the description as placed. Each refusal names the first wrong value, as the others do:

0. all three tables or none ("draw, lamps and cab are given together or not at all: found …, not …");
1. at most 32 parts ("draw: a unit has 32 parts at most, found 33"): the bound on what an edited file or snapshot can
   make the game build;
2. each part's `from_m` and `to_m` as a shape's are checked (`params.rs:798-819`): finite, `to` more than `from` on
   every axis, a finite size; the entry is "draw 2: ";
3. each inset finite and zero or more; front plus rear less than the part's length, and twice the sides less than
   its width, so the top face keeps a size;
4. **the cover**: the parts' ground plans together cover the outline's rectangle, within 1 mm. The outline is "the
   rectangle of the body's length and width, placed as the first shape is" (`SPEC-sim-vehicles.md:175-176`;
   `params.rs:523-525`, `:644`). The test cuts the rectangle along every part's edges and asks of each cell's middle
   whether a part holds it: at most 65 by 65 cells and 32 parts, at loading only. The refusal names the place bare;
5. `lamps.front_m` and `lamps.rear_m` finite, from the body's floor to its roof;
6. the eye finite, in the outline's box with its faces, and strictly inside no part but a `glass` one. The spec
   gives glass that meaning: "the cabin, which the driver's camera does not draw" (`:183-184`). The game's material
   draws both faces (`game/training_ground.gd:198-202`), so an eye inside a body part would look at its walls. The
   test is exact for a part with insets. The made eye lies on the made part's top face, the same number on both
   sides of the compare, so a file without tables passes for every outline;
7. **as placed**: every number of the description as it will be sent is finite: each part's centre, half extents
   and insets, each axle's middle, track, wheel size and tyres, each lamp's centre and size, the eye. Finite numbers
   in a file can still be placed past every number. The frame's origin follows the axles (`params.rs:479-483`,
   `:507-510`) and nothing bounds an axle's distance (`:747-770`), so a part's middle or the eye can overflow when
   the origin moves it; and a face of the outline, its centre plus its half length, can overflow where both are
   finite. `check_shapes` refuses that for a shape and the body (`:797`, `:820-828`); the drawing gets the same, in
   its words ("draw 3: its place is not a finite number").

Every compare of checks 1 to 6 is written so that a NaN or an infinite number between its steps refuses, as the
helpers of `params.rs` are ("written so that NaN fails too", `:832-833`): a value passes because a compare holds,
never because one fails.

**Who runs them.** `VehicleParams::check` runs on a file read (`from_toml`), on every new simulation
(`crates/sim-core/src/lib.rs:248-249`) and on every restored state (`:149-150`), so all eight hold for an edited
snapshot as for a file. A `VehicleInfo` is made in two places only, both from a simulation's configuration
(`crates/sim-server/src/host.rs:131`, `:345`), so none is made from a description the check has not passed. No
rule asks that a wheel stand inside the outline, for one tyre or two (`params.rs:722`), and none is added.

### 2.3 Where it is worked out: the module `sim-core/drawn`

A new file `crates/sim-core/src/drawn.rs` with `drawn_tests.rs` beside it, private to the crate, a leaf. It holds:

- the file's types `Part`, `Role` and `Lamps` (serde, unknown keys refused);
- checks 0 to 6, given the parts, the lamps and the eye as the file gave them or absent, and the outline's box;
- the made description of 2.1, and the placing into the model's frame (origin at the centre of mass, +x right, +y
  up, −z forward, in the form of `Shape::placed`, `params.rs:659-671`): the parts, the ten lamps, the eye;
- the tyres of a wheel: one at 0 for a single tyre; for twin, two at ∓0.575 of one tyre's width from the wheel's
  centre (centre to centre 1.15 of a width);
- what comes out: `Drawn { parts, axles, lamps, eye }` with `DrawnPart`, `DrawnAxle`, `DrawnLamp` and `LampKind`;
- check 7, a function of a whole `Drawn`. So the module is given plain numbers only: an outline, the centre of
  mass's height, the origin's shift, and a finished description.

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
- `pub fn drawn(&self) -> Drawn`: the outline and the frame's place handed to `drawn`, and the axles filled in from
  `self.axle`. An axle's middle at rest is (0, `radius_m` − `centre_of_mass_height_m`, `axle_place`)
  (`params.rs:486-493`), with its `track_m`, `radius_m`, `width_m` (one tyre's) and its tyres;
- in `check_unit`, after `check_shapes`: checks 0 to 6, then check 7 on `self.drawn()`.

`crates/sim-core/src/lib.rs` gains `mod drawn;` (list at `:6-25`) and one re-export of what comes out, which the
conversion and the tests name: `Drawn`, `DrawnAxle`, `DrawnLamp`, `DrawnPart`, `LampKind`, `Role`.

**`Cab`, `Part` and `Lamps` are not exported, and `vehicle/mod.rs` is not edited.** The module `params` is private
and the vehicle's facade exports four of its types (`crates/sim-core/src/vehicle/mod.rs:11`, `:18`), so a root
export of `Cab` would need a line there. Nothing needs it. `Body`, `Axle` and `Shape` are public types of the same
private module, fields of `VehicleParams` and exported nowhere (`params.rs:119`, `:160`, `:188`), and a test outside
the crate changes them through the field (`crates/sim-server/tests/replay.rs:276`). The new tests do the same:
`vehicle.cab = None`, `vehicle.draw[1].to_m[1] -= 0.05`, `vehicle.lamps.as_mut().unwrap().rear_m += 0.05`.

**Held by the compiler and by a text test**, as shared module rule 15 asks (`docs/awsmdb/modules.md:238`).
`crates/sim-core/tests/drawn_alone.rs` follows T-2204's `tests/drivetrain_alone.rs`:

- it takes the names `district_gen`, `libm`, `postcard`, `rapier3d`, `road_network` and `sim_core` as its own (the
  form of `drivetrain_alone.rs:12-20`), so a path to any of them finds nothing, and includes `../src/drawn.rs`;
- `KEPT` is `serde` and `toml`. toml cannot be hidden: the shared helper parses sim-core's manifest with it
  (`tests/alone/mod.rs:61-64`). So the compiler alone does not prove that `drawn.rs` uses no toml;
- `read_exactly` lists `tests/drawn_alone.rs`, `tests/alone/mod.rs`, `src/drawn.rs` and `src/drawn_tests.rs`: a
  module's tests are compiled in a test crate too (`drivetrain_alone.rs:40-48`);
- a text test of its own, in the form of `drivetrain_alone.rs:105-137`, closes the rest. In `drawn.rs`, outside
  comments, no word is `toml` or one of the drivetrain's list as it stands at build time (`:58-103`: `extern`, the
  float functions from `sin` to `mul_add`, `HashMap`, `HashSet`, the clocks and the rest), and `cfg` stands only in
  the line `#[cfg(test)]`; in `drawn_tests.rs` no word is `extern`. The words are copied into the new file.
  `tests/alone/mod.rs` and `tests/traffic_modules.rs` are not edited.

`drawn_tests.rs` is declared in `drawn.rs` (`#[cfg(test)] #[path = "drawn_tests.rs"] mod tests;`, the form of
`crates/sim-core/src/judge.rs:809-811`), builds its values in code and uses `super::*` only. So the contract can
say: no other module of the crate; of sim-core's crates, serde alone in its code; and its arithmetic is the four
operations and compares, so a file is taken or refused the same on every machine (rule 3,
`system-model.md:89-98`; "No lint holds the forbidden list: the review does", `:96-97`).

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
- `glass` is drawn on `CABIN_LAYER`, which the driver's camera leaves out (`car_model.gd:16`, `:39`; `main.gd:595`);
- a lamp's colour by kind and its glow by the state (`car_model.gd:11-14`, `:77-88`), unchanged;
- how a tyre is made: 24 segments (`:124`) and the light bar that shows its turning, sized from the tyre sent.

**Not moved, and named:** the chase camera's place, 7.0 m behind and 2.6 m up (`main.gd:629`), and `LOOK_ANGLES`
(`main.gd:64`). They are sized for a car; a vehicle 8 m long needs them from somewhere, and no task says so
(section 13). The two cameras of the new pictures are the picture's, as the district's are (`main.gd:1020-1032`).

### 2.5 What is sent

`VehicleInfo` and `AxleInfo` (`crates/sim-protocol/src/lib.rs:284-300`) become, every place in the model's frame:

| Field | Holds | From |
|---|---|---|
| `name` | as today | the file |
| `body_center`, `body_half_extents` | **kept**: the outline the simulation judges; no longer "for building its model" | `sim_core::body_box` (`convert.rs:325`) |
| `axles: Vec<AxleInfo>` | `wheel_radius`, `wheel_width` (one tyre's) as today; new: `center` (the axle's middle at rest), `track`, `tyres: Vec<f32>` (each wheel's tyres, sideways from the wheel's centre) | `drawn()` |
| `parts: Vec<PartInfo>` | `role`, `center`, `half_extents`, `inset_front`, `inset_rear`, `inset_sides` | `drawn()` |
| `lamps: Vec<LampInfo>` | `kind`, `center`, `half_extents` | `drawn()` |
| `eye` | the driver's eye | `drawn()` |

with the enums `PartRole` (six roles) and `LampKind` (head, brake, reversing, left, right). `AxleInfo` loses `Copy`
(`:296`), having a list.

- **Single or twin is sent as the tyres' places**, not as a word, so the script holds no rule of what twin means.
- **The outline stays in the welcome.** Nothing in the game reads it after this change; `same_setup` and a server
  test do (`crates/sim-server/tests/server.rs:128`), and the box the judges use is a fair thing for a client to know.
- `convert::vehicle_info` (`convert.rs:324-339`) copies `params.drawn()` field by field; the enums are matched
  without a catch-all.

**Rule 5, and it is part of this build.** A recording "whose car has other drawn dimensions" is refused
(`system-model.md:112`), because "the client builds the car's model and the ground once, from the welcome"
(`crates/sim-server/src/host.rs:339-340`). `same_setup` compares the outline and the axles today (`:343-347`). The
closure `size` becomes the whole `VehicleInfo` with its name emptied, so parts, lamps, the eye, the tyres and any
field added later are compared; the name is left out as today. The refusal's words stay ("its car has other
dimensions than the car being drawn", `:350`), and the comment above says what is compared: the description as
sent. Two files that give the same description under two names play each other's recordings. A file without the
tables and one with them do not, even for one outline: no lamp against ten. Tests: step 2.

### 2.6 How far "every unit" goes

**What is true.** The simulation has one unit. A trailer's description is "read and checked, and driven by nothing
yet" (`params.rs:55`); a configuration holds one vehicle (`crates/sim-core/src/lib.rs:69-81`) and the welcome one
`VehicleInfo` (`crates/sim-protocol/src/lib.rs:239`). The first task that puts a trailer into a simulation is
T-2211, not started, behind T-2210 (`project/tasks/T-2211.md:6`, `:13-14`). Its criterion couples a trailer and
proves it by measurements; it says nothing of a trailer in the welcome, in an update or in the game (`:60`).

**What the criterion says.** "every unit's parts, its axles … and its lamps" (`SPEC-sim-vehicles.md:716`), and the
spec sends them "for each unit" (`:598`, `:602`). So a trailer drawn is inside this criterion's words.

**What this build proves:** the criterion for every unit a simulation has, the driven vehicle, with three axles in
two groups and twin tyres on the third. `drawn`'s functions take an outline and a frame, not a vehicle, so a
trailer's parts and lamps need no change there.

**What it does not build:** a trailer's `[[draw]]` and `[lamps]`, a second unit in the welcome and in each update,
the trailer's model and its picture. No simulation holds a trailer, so nothing could read them and no check could
drive them. A trailer's file with `[[draw]]` stays refused, as every part of the design is "until the task that
reads" it (`description.md:65`).

**What the coordinator settles before the build** (section 13, point 1). Either:

- (a) the criterion's words are amended: it covers the units a simulation has when it is built, and the trailer's
  drawing (its file's tables, the second unit sent, its model, its picture) is written into the trailer's criterion
  or a new one, with its task. This plan's recommendation; the amendment is the approving session's; or
- (b) nothing is amended: the build is the same, its handoff says "partly: the driven vehicle", the task's item
  stays unticked and the task stays open until a trailer is drawn.

(b) holds until (a) is done. The builder does not choose, and ticks the item only when the criterion in the tree
reads as amended and the trailer's drawing stands in a criterion with a task the note names.

### 2.7 The formats

| Format | Today | After | Why |
|---|---|---|---|
| protocol | 12 (`crates/sim-protocol/src/codec.rs:18`), T-2251's, which is still being built | the next free, once: 13 if nothing else moves | the welcome changes |
| snapshot | 10 (`crates/sim-core/src/snapshot.rs:19`, T-2204's) | the next free, once: 11 | `VehicleParams` is in `SimConfig`, "Saved inside every snapshot" (`crates/sim-core/src/lib.rs:69-81`) |
| replay | 6 (`crates/sim-core/src/replay.rs:32`) | 6 | key frames are snapshots as bytes |
| checkpoint | 3 (`crates/sim-server/src/checkpoint.rs:14`) | 3 | the same |

**What refuses an old client:** the codec refuses a message of another version (`codec.rs:51`); the host answers
it, and a `Hello` of another version, with `Refused` and both numbers. **What refuses an old recording:** a
snapshot's format, and the build id of every snapshot, checkpoint and replay, which this change moves by adding
files under sim-core's `src/`. Nothing is converted (`SPEC-sim-vehicles.md:609-611`). The comments above both
numbers gain their entry (`codec.rs:8`, `snapshot.rs:10`), and so does the literal "this side speaks version 12"
(`crates/sim-protocol/src/lib.rs:802`). Each number is read again at build time and raised once.

### 2.8 The bridge and the game

**The bridge** (`crates/godot-bridge/src/lib.rs`) gains four accessors, in the form of `vehicle_files`, which
returns a `VarArray` of `VarDictionary` (`:935`):

- `vehicle_parts()`: each `{role: String, center: Vector3, half: Vector3, inset_front, inset_rear, inset_sides}`;
- `vehicle_axles()`: each `{center: Vector3, track, radius, width, tyres: PackedFloat32Array}`;
- `vehicle_lamps()`: each `{kind: String, center: Vector3, half: Vector3}`, the kinds in the words the model's lamps
  are keyed by today: head, brake, reversing, left, right (`game/car_model.gd:51-57`);
- `driver_eye() -> Vector3`.

It loses `body_center`, `body_half_extents`, `wheel_width` and `wheel_sizes` (`:437`, `:444`, `:458`, `:464`), whose
one reader is `main.gd:284`. `wheel_radius` stays (`:452`): the menu's check reads it (`game/tests/menu.gd:572`,
`:587`).

**`game/car_model.gd`** is written again around `build(parts: Array, axles: Array, lamps: Array)`:

- a part without insets is a `BoxMesh`, as `_add_box` makes it today (`:104`), so the sedan's two parts are the
  meshes they were. A part with an inset is one mesh of its eight corners: six flat faces of two triangles, each
  with its own normal, built with a `SurfaceTool` as `game/streets.gd` builds its prisms (`:535-559`). The role
  gives the material, and the layer for glass;
- a wheel keeps its steering pivot and its spinner; under the spinner stands one tyre for each place sent, the
  first tyre the spinner's first child. `wheels.gd` reads exactly that: `car._steer_pivots[i]`, `car._spinners[i]`
  and `spinner.get_child(0).mesh` as a `CylinderMesh` of the axle's radius and width (`game/tests/wheels.gd:128-130`).
  Each pivot stands at its axle's rest place until the first state moves it;
- a lamp is a box of the size sent at the place sent, lit by `set_lamps` as today; a kind no lamp has is lit without
  an error (today `_lamps[kind]` would fail, `:88`);
- `wheel_count`, `set_wheel`, `set_lamps`, `CABIN_LAYER` and the eight colour constants keep their names.

**`game/vehicle_box.gd` needs nothing:** the two colour constants it takes stay (`:9-10`). Its first comment, lamps
"as on the player's car (game/car_model.gd)" (`:2-3`), is the traffic session's to correct: the player's lamps are
now placed by the simulation.

**`game/main.gd`**, three places:

- `_match_car_model` (`:283-298`) reads the four accessors, keeps the model while the whole description is the same
  and builds a new one when anything in it differs, the eye included. It sets the driver's camera to the eye after
  the camera has moved into a new model;
- `_build_cameras` places the driver's camera at `sim.driver_eye()` where the constant stands (`:594`);
- `_take_screenshots` gains the two pictures of section 8 after the menus' pictures and `_menu.close()` (`:994`),
  before the loop over the modes' exercises (`:996`). Until then the run has pictured only the menus, over the
  drive the game starts with (`:968-993`). Every picture after it follows a start of its own (`:998`, `:1017`,
  `:1051`) and a view of its own (`:1001`, `:1010`, `:1040`, `:1058`, `:1062`, or the district's own camera,
  `:1020-1026`). So the sedan's views, `instruments.png` and the window's read-back with
  `settings-full-screen.png` (`:1075`, `:1123-1124`) are taken as today. The part leaves `vehicle_file` as it found
  it and `_shot_camera` empty.

Whether `==` compares two arrays of dictionaries by value in this Godot was not read in this session. The check's
part D holds both directions with vehicles that differ in one thing, so a wrong guess is a red check, not a hidden
fault.

### 2.9 The cost, and rule 4

**At the start**, for each model built (a vehicle of another description):

| | Nodes | Mesh instances |
|---|---|---|
| the sedan today: 2 boxes, 4 wheels of 4 nodes, 10 lamps (`car_model.gd:27-57`, `:115-139`) | 29 | 20 |
| the sedan after: 2 parts, 4 wheels with one tyre, 10 lamps | 29 | 20 |
| five axles, the first single and four twin, 6 parts, 10 lamps | 73 | 52 |
| the most a file can ask: five twin axles (`params.rs:18`), 32 parts, 10 lamps | 103 | 82 |

A wheel is a pivot, a spinner and two meshes a tyre. The welcome's vehicle grows from 54 to 434 bytes for the sedan
(two parts of 37 bytes, 21 more for each axle, ten lamps of 25, the eye), once a connection. The geometry of the
largest description takes 1,638 bytes: the outline 24, five twin axles 166, 32 parts 1,185, the lamps 251, the eye
12. The name comes on top, and no rule bounds a name's length, today as after; with the sedan's name the largest
is 1,651 bytes. A test measures both (step 2), and the check the largest model's nodes, mesh instances and build
time (step 4).

**Each frame.** The script's work does not change: one `set_wheel` for each wheel, at most ten (`main.gd:334`); a
twin tyre rides on its wheel's spinner; the lamps are lit as today. The renderer draws more for the driven vehicle:
20 mesh instances for the sedan as before, up to 82 for the largest description. **That time is not measured:** it
needs a window, and the picture run reads no frame time. The handoff says so. The traffic's vehicles are not
changed.

**In the simulation:** nothing in a tick. The checks run when a description is loaded or restored. A key frame is a
whole snapshot, and each grows by the description's new bytes: 97 for the sedan (one count, two parts of 37, the
lamps 9, the cab 13), 3 for a vehicle that gives none. The recording's bound counts the key frames and the inputs at
24 bytes each (`crates/sim-core/src/replay.rs:148`; `docs/driving-simulator/sim-core/recording.md:30-31`). A minute
holds twelve key frames (`replay.rs:25`) and 86,400 bytes of inputs: 118,223 to 120,752 bytes held without traffic
and 357,167 to 390,571 with the shipped traffic (`recording.md:86-87`, `:95-96`). So 1,164 more bytes a minute
shorten the bounded drive by about 1 % of its 283.6 minutes without traffic and 0.3 % of its 90.3 with it (`:99`).
The handoff gives three measured figures apart: the configuration's bytes, a snapshot's, and the recording's
minutes (step 5).

**Rule 4** ("The same inputs give the same states", `system-model.md:99`) is not touched: what is drawn is part of
the description, saved in the snapshot and so the same in a replay; no tick reads it; the game sends nothing new. A
test drives the sedan with and without its three tables and compares the vehicle's view tick for tick.

**Who can reach it.** One player, one machine: a file "names no other file: the parts to draw are shapes given in
the file" (`SPEC-sim-vehicles.md:790`). The parts are bounded in number, and every number sent is checked finite
after it is placed, from a file and from a restored state alike. No personal data, no new way in.

## 3. The steps, in order

A test is written and seen to fail before the code that makes it pass; one that cannot compile yet is red by the
compiler's message, which the builder notes. After each step the crate's tests run.

**Step 0, before any edit.** Read the coordinator's note for this build in the task's work log
(`project/work/T-2209.md`; its three entries of today, `:5`, `:8`, `:11`, are not it): which of 2.6's (a) and (b)
holds, the grants of section 4 by number, the tasks named for the gaps (section 6). Without it there, stop with a
question. Read again what section 12 names. Set the task's `links.code` and `links.tests`, empty today
(`project/tasks/T-2209.md:22-23`), to the files of section 4 that exist; each new file is added when it exists, and
none while a review round runs. Count `vehicle/` and the touched files the way the modules page counts
(`docs/driving-simulator/modules.md:45-48`). Take the builder's own capture of the recorded drives
(`project/reviews/T-2151/baseline/README.md:25-26`). Take the pictures of before (section 8).

**Step 1: sim-core, the description and the module.** Tests first.

- `drawn_tests.rs`: each refusal of 2.2 by its words, with NaN and an infinite number among the values; each limit
  from both sides (32 parts and 33; insets a hair under and at the part's size; a height at the floor and a hair
  below). The cover: one part equal to the outline, two that meet, a gap of 2 mm refused with a place inside it
  named, a gap of half a millimetre taken, a bare corner refused. The eye: outside the outline, inside a body part,
  inside a glass part, in the wedge an inset cuts away, on a body part's face. **The eight ways to give or leave
  out the three tables: all and none are taken, each of the other six refused by its words.** The made
  description, checked as sent, for three outlines (the sedan's, the three-axle's, one off the middle line). The
  placing of a part with insets, of the ten lamps on a given outline; the tyres of a single and a twin wheel.
- `drawn_tests.rs`, **finite numbers that overflow**, the class and not one case, each refused and none with a
  panic. In the unit's frame: a part from −3e38 to 3e38 (its size, as `vehicle/params_tests.rs:332-340` has it for
  a shape); insets of 3e38 and 3e38 on a part 1e38 long; an outline 1e30 wide whose parts leave a gap of 1e29; an
  eye whose wedge test multiplies past every number. As placed, check 7, each naming what it is: a part whose
  middle lies at 2.5e38 on a frame whose origin is 1e38; an outline whose centre and half length are finite and
  whose rear face is not, by its lamps; the eye moved past every number by the origin; an axle's middle.
- `vehicle/params_tests.rs`, added: the sedan's file drawn as 2.1's table says, each number written out with its
  old formula beside it and compared within 1 mm, and its axles (middles 1.08 m ahead and 1.62 m behind, 0.23 m
  below the centre of mass, track 1.56, one tyre at 0); each new refusal through `from_toml` on the sedan's text;
  an unknown role, and an unknown key in each new table, `mirrors` in `[cab]` among them; a trailer's text with
  `[[draw]]` refused. **Check 7 through the parser:** the sedan's text with its rear axle 2.5e38 behind, a front
  share of 0.9 (an origin near 1e38) and a `trim` part from z 2e38 to 3e38, refused with `draw 3` and `finite`. The
  case must pass every earlier check, so its words name the drawing; if an earlier check refuses that vehicle, the
  builder finds values that reach check 7 through a file, and if none can, the handoff names the check that stands
  in the way. The tests of today pass unedited; where a needle now also stands in a new table and changes what its
  test reads, the needle is narrowed and the handoff says so.
- `vehicle/params_tests.rs`, **a damaged restored state**, in the form of
  `a_snapshot_the_simulation_cannot_run_is_refused` (`crates/sim-core/src/lib.rs:768`: a good snapshot, a function
  that damages `state.config.vehicle`, the bytes offered again). Cases: 33 parts; a NaN corner; a negative inset and
  one as long as its part; a part shortened so the outline is bare; the eye outside the outline; the eye inside the
  body part; a NaN lamp height; one table taken away; **and the vehicle of check 7 above, made by the same three
  changes in code.** Each gives `SnapshotError::Corrupt` from `Sim::from_snapshot`, and a running simulation that
  is offered it keeps its state to the byte.
- `crates/sim-core/tests/drawn.rs`, new: the sedan with and without its three tables gives the same vehicle view
  for 600 ticks of the same inputs; a snapshot restores the same drawn description; the three-axle file gives four
  parts, axles at 2.87 and 1.27 m ahead and 2.53 m behind, tyres at ∓0.184 on the third, the eye at
  (−0.55, 1.30, −3.17); a configuration whose body is wider than its parts is refused by `Sim::new`, naming `draw`;
  every file under `data/vehicles/` gives the three tables.
- `crates/sim-core/tests/drawn_alone.rs`, new, as 2.3 says. Its text test is seen red once, with a refused word
  put into `drawn.rs` and taken out again.
- Then the code: `drawn.rs`; the two lines of `lib.rs`; `vehicle/params.rs` as 2.3 says; the snapshot's number and
  comment; the tables in `data/vehicles/sedan.toml` and in the tests' three-axle file, with its header's readers.
- Then: sim-core's tests; every drive under `data/scenarios/` with `--check`; a second capture, compared with step
  0's: every path and every fault the same, exactly; the state hashes not ("the state hash may change with the
  state's shape", `baseline/README.md:5`).

**Step 2: the wire, the conversion and the host.** Tests first.

- sim-protocol: `messages_round_trip_through_the_codec` builds the new `VehicleInfo` (`lib.rs:523`, `:652`); the
  version's literal (`:802`).
- `convert.rs`, in its own tests (`:361`): the sedan's welcome holds `drawn()` field by field, each role and kind by
  its own word. **The sizes:** the sedan's `VehicleInfo` in postcard is 434 bytes; the largest description (five
  twin axles, 32 parts, the sedan's name) is 1,651, of which the name takes 13. Both are printed.
- `crates/sim-server/tests/axles.rs`: the three-axle welcome gives each axle's place, track and tyres, two on the
  third (`:51`, `:61`). **Rule 5**, beside `a_replay_or_checkpoint_of_a_vehicle_on_other_wheels_is_refused` (`:87`)
  and with its helpers: a replay and a checkpoint are refused with "dimensions" (`:102`), and the host's state is
  unchanged, for a vehicle that differs from the host's only in one part's corner, in one inset, in a lamp height,
  in the eye, in the third axle's tyres (single for twin), and in having no tables at all. With another engine
  they are still taken.
- Then the code: the types, the version, `convert::vehicle_info`, `same_setup`; the literals in `tests/server.rs`
  (`:123-128`, where `[axle, axle]` needs `Copy`) and `tests/axles.rs` (`:61`), each keeping what it held;
  `tests/replay.rs` (`:274-277`): the widened sedan gives up its three tables, since its parts no longer cover its
  outline (`wide.vehicle.draw.clear(); wide.vehicle.lamps = None; wide.vehicle.cab = None;`), and is drawn as its
  outline's box.
- Then: the tests of sim-protocol and sim-server; the recorded drives with `--check` again.

**Step 3: the bridge.** Not before the pictures of before exist or the coordinator has said they are not owed
(section 8). The four accessors; the four that go. Its crate's tests and clippy. No game check passes between this
step and the next: `main.gd` still calls what went.

**Step 4: the game.** The check first, `game/tests/vehicle_model.gd` with its scene, written whole and run red (the
model's `build` does not take a description yet). It takes the tests' vehicle as `wheels.gd` does (`:11-12`, `:50`),
and a folder of its own with `-- --run-dir=`, as the menu's check does (`game/tests/menu.gd:26-29`, `:65-68`), for
the files it writes. It prints `VEHICLE MODEL OK …` or `VEHICLE MODEL FAIL …`:

- **A, a description of the check's own**, no simulation: every role, a part with all three insets, an axle of
  three tyres, one lamp. The model then holds exactly that: one mesh for each part at its box with its role's
  colour, glass alone on the cabin's layer; a tyre at each place under each of the two wheels, of the radius and
  width given; the lamp of its kind at its place; and no other mesh. This is what holds "no shape of a vehicle is
  in the game's scripts": a shape the script brought of its own would be a node too many or a node moved.
  **The inset part's surface is read back from the engine**, as the streets' check without a screen reads a mesh's
  (`game/tests/street_drawing.gd:181`): twelve triangles; every corner one of the eight the numbers give; each of
  the six faces there as two triangles in its plane; every normal the one of its triangle and pointing away from
  the part's middle. A surface that cannot be read is a failure of the check, not a line in its report.
- **A2, the most a file can ask:** five twin axles, 32 parts, 10 lamps: 103 nodes and 82 mesh instances, and the
  time `build` took, printed.
- **B, the three-axle file**, through the real bridge and server as `wheels.gd` drives it (`:76`): the model holds
  what the bridge gives, part by part, tyre by tyre, lamp by lamp. Against the file: four parts; one tyre a wheel
  on the first two axles and two on the third, 0.184 m either side; ten lamps; the driver's camera at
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
`driving-simulator/README.md:117-175`, `wheels.tscn` unedited among them. A check counts by its printed `OK` line,
never by its exit: "A scene that never reaches its end exits 0 at `--quit-after`" (`:184`). The menu's check has
two known races by timing (`project/tasks/T-2246.md:76`, `:86`): in part F `_in_view` asks before the menu has
scrolled (`menu.gd:1129`), and in part D `_key` waits two physics frames that can fall inside one drawn frame
(`:1162`). A failure is set aside only when its line is one of those two symptoms; any other is this change's until
shown otherwise. Neither race is repaired.

**Step 5: the measurements and the pages.** `an_axle_costs` (`crates/sim-core/tests/axles.rs:175`; its command on
`description.md:158`) and `what_a_recording_costs` (`crates/sim-server/tests/recording.rs:222`; its command on
`recording.md:80-81`) are run again, with the machine and the date. Then the pages, the docs lint after each.

**Step 6: the pictures of after, and the gates** (sections 7 and 8).

## 4. The files

The lane's brief gives the builder: `crates/sim-protocol/` and `crates/sim-server/src/convert.rs`;
`crates/godot-bridge/`; `game/car_model.gd` and what builds the car in `game/main.gd`; the new check and its scene;
`crates/sim-core/src/vehicle/params.rs` and its tests if the description must gain something named in the plan; the
pages `sim-game/README.md`, `sim-core/messages.md`, `sim-vehicles/README.md` and the modules page's rows. A plan
may narrow that, not widen it. The brief is the lane's file, outside the repository: the coordinator's note
confirms this list where a reviewer can read it (section 13, point 1).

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
| 1 | `crates/sim-core/src/drawn.rs`, `drawn_tests.rs`, `tests/drawn.rs`, `tests/drawn_alone.rs`; two lines in `src/lib.rs` | the new module, its `mod` line and one re-export of six types. In `vehicle/params.rs` instead it would take the vehicle module from 1,418 lines today (546 and 872, counted this round) to about 1,790, past the guide of 1,500 |
| 2 | `crates/sim-core/src/snapshot.rs` | the number and one line of its comment: "Bumped whenever the layout of the saved state changes" (`:10`) |
| 3 | `data/vehicles/sedan.toml`; `crates/sim-core/tests/vehicles/three-axle.toml` | the tables of 2.1, and the test file's list of readers. The sedan's shape has to stand somewhere once it leaves the script |
| 4 | `crates/sim-server/tests/server.rs`, `tests/axles.rs`, `tests/replay.rs` | step 2: two literals that no longer compile, one fixture that no longer passes the check, and the new cases |
| 5 | `crates/sim-server/src/host.rs`, `same_setup` | 2.5: the closure and its comment, about five lines. T-2251 edits the same file first |
| 6 | `game/main.gd`, `_take_screenshots` | section 8: about twenty lines for two pictures, before the loop over the exercises. The guarded script runs only this run |
| 7 | `docs/driving-simulator/sim-vehicles/description.md`, `sim-core/recording.md`, `sim-core/README.md`; `driving-simulator/README.md` | section 6: sentences this change makes untrue (D-0151), and the new check's command |
| 8 | `project/module-sizes.yaml` | two rows (`:180-185`): the bridge's figure (1,185 there, 1,218 counted at this round's end), and a row for `sim-core/src/vehicle/params.rs`, which is over the table's mark of 750 and has none. The handoff gives the counted figures; the edit is the coordinator's |

**Not touched, though near:** `crates/sim-core/src/vehicle/mod.rs`, `force_tests.rs` and `wheel_tests.rs` (its
outline case calls `body_box` and no check, `:498-500`); `replay.rs` and `checkpoint.rs`; the files of the other
alone crates; T-2204's `tests/vehicles/manual.toml` (no tables: drawn as its outline's box, section 13); the
traffic's files; the instruments and the controls; `game/tests/wheels.gd`, `menu.gd` (it writes its test vehicles
from the sedan's text by replacing words, `:506`, `:514`, so the tables travel with it) and every other check;
every file under `data/scenarios/`; `driving-simulator/overview.md`.

## 5. The module boundaries

Layers by `docs/driving-simulator/modules.md`: the simulator "has no layer table yet", and its order is "enforced
only at two boundaries, the traffic's and the drivetrain's" (`:165-166`).

- **Adds** `sim-core/drawn`, below `sim-core/vehicle`, a leaf, held as 2.3 says. About 320 production lines.
- **Stays inside** `sim-core/vehicle` for the description's fields, the cab and the call of the checks: about 50
  lines, so about 1,470 with today's count. If the count at the handoff passes 1,500, the placing of the axles
  moves into `drawn` as a function of plain numbers, and the handoff says so.
- **Crosses**, in the direction the data already flows: `sim-protocol` (517 lines at this round's end, about 575),
  `sim-server`'s conversion (360, about 405) and its host (514, the same), `godot-bridge` (1,218, about 1,265: four
  accessors of some 75 lines in, four of some 30 out), the game's car model. No dependency points another way:
  sim-core knows neither the protocol nor Godot (`system-model.md:78-85`).
- **Moves** the vehicle's shape out of the game: after it, `game/car_model.gd` knows roles, kinds and how to make
  a mesh; `game/main.gd` knows no seat.

The handoff's sentence says exactly that: one module added below `sim-core/vehicle`; the welcome widened, and with
it the conversion, the host's compare, the bridge's accessors and the game's car model; no other boundary crossed.

## 6. The documentation

Each page is touched with `track docs touch T-2209 tech <page>`, and the docs lint runs after each. Every sentence
is found by its words. No new page. A page stays within 20,000 characters, counted without its generated blocks
and its references' paths; the check that says so is `docs.size` (`docs/tooling/documentation-rules.md:51-52`).
`sim-vehicles/README.md`, `sim-game/README.md` and `sim-core/README.md` are long pages: on them a sentence is
replaced, not added to, the detail goes to `description.md`, and `track check` is read after each for `docs.size`.

**Gaps and limits.** "Each *Known gaps* bullet is missing work and ends with the task that closes it"
(`documentation-rules.md:53-54`). So the builder writes a gap only with a task the coordinator's note names. What
has no task is said as the page's current state and named in the handoff's third part.

- **`docs/driving-simulator/sim-vehicles/description.md`** (grant 7) gains the description of what is drawn: the
  three tables key by key, their units, that they come together or not at all, what sim-core makes without them,
  the refusals, check 7 among them; the lamps' rule; a twin wheel's two tyres; the line of 2.4; what the welcome
  carries. Untrue after the change: the table of what a file holds (`:39-51`); "an axle's `tyres`, single or twin,
  for the drawing (T-2209)" under what nothing reads (`:62`); "`[cab]` (T-2222), `[[draw]]` (T-2209)" under what is
  refused (`:65`), where `[cab]` now gives the eye and its mirrors wait for T-2222; the list of refusals
  (`:127-143`); the snapshot sizes of the cost table (`:145-158`), renewed by `an_axle_costs`; the tests (`:160`).
- **`docs/driving-simulator/sim-game/README.md`:** under *Limits*, the driver's eye (`:90`) goes, and one sentence
  comes: the camera behind the car and the angles of the looks are a car's, whatever the vehicle's length (a gap
  with its task instead, if the note names one). The model's paragraph (`:213-214`) becomes what the game draws
  from: parts by role, tyres, lamps, the eye, what stays the game's look, and the new check. Its *Where* list
  (`:240`).
- **`docs/driving-simulator/sim-core/messages.md`:** the version's sentence (`:41-42`) and the `Welcome` line
  (`:58`), each as T-2251 leaves it.
- **`docs/driving-simulator/sim-vehicles/README.md`:** the welcome's sentence (`:223-225`); rule 5's sentence
  (`:227-229`), which now names parts, tyres, lamps and the eye; the gap this closes (`:261`) is taken out and its
  state said in the text. The bullets of T-2211 (`:258`) and T-2215 (`:257`) gain the trailer's drawing and the
  variant's key only if the note gives those tasks that work; T-2152's (`:260`) already holds the steering wheel's
  turns. Its *Where* list (`:265`).
- **`docs/driving-simulator/modules.md`:** a contract for `sim-core/drawn`, written by hand after the drivetrain's
  and in its form (`:138-155`): owns, exposes, depends on (no other module of the crate; `serde`), must never know
  (the vehicle's state, the physics, the tick, the protocol), how it is replaced, enforced by
  (`tests/drawn_alone.rs`: its compile, its list of files, its text test). With it three sentences count one more:
  the page's opening (`:35-36`), "enforced only at two boundaries" (`:165-167`) and "The three contracts above"
  (`:168`). The table's rows are written from the registry (`:45`, `:50`): grant 8.
- **`docs/driving-simulator/sim-core/recording.md`** (grant 7): the table, a key frame's size and the minutes that
  follow (`:42-43`, `:84-87`, `:95-102`), renewed by `what_a_recording_costs`, after T-2251's edit of the page.
- **`docs/driving-simulator/sim-core/README.md`** (grant 7): the snapshot's format number (`:150`).
- **`driving-simulator/README.md`** (grant 7): the new check's lines after the wheels' (`:172-175`), with its folder
  as the menu's has (`:158`); the screenshot run's words, which list its pictures (`:176-180`), gain the two.
- Not edited: `docs/driving-simulator/system-model.md`. Rule 5's sentence (`:112`) stays true.

## 7. The gates

Each as the builders' rules give its command: the Rust tests by crate (sim-core, sim-protocol, sim-server,
godot-bridge); `cargo fmt --check`; clippy with warnings denied; every recorded drive with `--check`; the texts'
test and the data's provenance test (the sedan's first comment keeps its four labels, `system-model.md:142-147`);
every check without a screen, each by its `OK` line; the docs lint; the compare with the baseline of 2026-12-06 and
with step 0's capture; `track check --no-git`. No game check runs while a capture runs: the game's start writes
the district's pack again (`driving-simulator/run.sh:20-23`). After every fix a review asks for, the gates run
again in full. At the handoff the task's links hold every file of section 4.

## 8. What a player sees, and the pictures

**What a player sees.** The driven vehicle, in the three views, is built from its file. The sedan looks as it did,
and the driver's seat is where it was. A file under `data/vehicles/` with other parts, another eye or a twin axle
is drawn so when it is chosen on the menu's vehicle step. No action is added, so the controls page gains no row.

**The pictures**, all by the guarded script of the builders' rules. It takes a folder's plain name under
`driving-simulator/local/` and runs only the screenshot run
(`.git/claude-handover-2026-12-06/driving-simulator/lanes/bin/shots.sh:2`, `:11`, `:23`).

| Run | When | Folder | Looked at |
|---|---|---|---|
| before | step 0, before any edit | `t2209-before` | `view-behind.png`, `view-driver.png`, `view-above.png`, `exercise-free-start.png` |
| after | step 6 | `t2209-after` | the same four, and the two new ones |

- **The sedan's four, before against after, by eye:** the same body, cabin and lamps (the lights and the left
  indicator are on in the views, `main.gd:1054-1055`) and the same view from the driver's seat. The earlier task
  kept no picture from the driver's seat (`project/reviews/T-2203/pictures/README.md:9-12`), so "before" is this
  task's own. The views are taken while the car drives on a timer (`main.gd:1053-1059`), so they are not equal byte
  for byte.
- **`vehicle-three-axle-side.png`**, new: the tests' vehicle standing, from its right side, whole: three wheels,
  the cab with its windscreen sloped back, the cargo box, the frame under both. The camera starts 7.5 m to the
  right of the middle line and 1.5 m above the ground, at the model's (7.5, 0.5, 0), looking at (0, 0.5, 0).
- **`vehicle-three-axle-rear.png`**, new: from behind its rear right corner, low: the two tyres of each rear wheel
  told apart, and the lamps on the rear face at the file's height. The camera starts at the model's
  (2.6, −0.4, 8.5) with a field of view of 35 degrees, looking at the right rear wheel, (0.9, −0.5, 2.5).

**The run's part**, where 2.8 places it. The tests' file is found as `wheels.gd` finds it (`:11-12`, `:50`); where
it is not there, the run prints that the two pictures are not taken and goes on. `vehicle_file` (`main.gd:87`) is
set to it and free driving started on the training ground (`start_exercise("free")`, `data/modes/modes.csv:2`).
Once the model is shown and the vehicle has stood a second, the run's own camera (`_shot_camera`, as at
`main.gd:1020-1026`) takes the two pictures and is freed (as `:1034-1035`), and `vehicle_file` is the sedan's
again. The loop's first exercise then starts the sedan as today (`:998-1001`). The run's other pictures keep their
names and their conditions.

**What counts as taken.** The script's exit 0 says only that some pictures newer than its start exist
(`shots.sh:32-35`). So the after run counts when both new files are in its folder, the folder holds two pictures
more than the before run's, and the run's log has the read-back's `SETTINGS SCREEN` lines as the before run's has
(`main.gd:1120`) and no script error that one lacks. The script stops a run at 200 s unless given another limit
(`shots.sh:2`, `:10`, `:25-29`) and prints the time a run took (`:35`): if the before run took more than 170 s, the
after run is given 300. The builder moves the two cameras only where a picture does not show what is said above,
looks at every picture named here, and says in the handoff when each was taken and what is seen in it. The
pictures looked at are kept in `project/reviews/T-2209/pictures/` with a README, as T-2203's are; the builder
writes the README's text, and the copy is the coordinator's unless its note gives it.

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

The work log's note of 2026-12-09 is right (`project/work/T-2209.md:8`): the spec's *What the game is sent* lists
"the variant's key" and "the turns of the steering wheel" at the start (`SPEC-sim-vehicles.md:599-601`), and no
criterion names either. This plan sends neither: nothing in the game reads them, and the brief says to add nothing
quietly.

- **The variant's key:** the nearest criterion is T-2215's, "the menu lists variants" (`:743`), the first place the
  game shows a variant; its words do not say the key is sent.
- **The steering wheel's turns:** the vehicles page gives the gap to T-2152 (`sim-vehicles/README.md:260`), the
  controllers' task; T-2206's criterion draws no steering wheel.

Each needs a criterion the spec lacks, or words in the task named; amending a live spec is the approving session's.

## 10. What is left out, and why

- A trailer's tables, a second unit sent, the trailer's model: 2.6. The variant's key and the steering wheel's
  turns: section 9.
- The mirrors in `[cab]`: T-2222. The instruments: T-2206. The four vehicles and their look: T-2210. A side
  picture of the sedan: T-2248.
- The chase camera and the looks' angles by vehicle; a setting or a screen for colours: no task; named (8, 13).
- A body that tips and an axle that lifts: their own criteria; a part has no motion here. Doors and a drawn
  steering wheel: no criterion of the spec names either, so they are out of scope, not put off.
- A bound on a vehicle's name: none exists today, and the welcome already carries the name (2.9).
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
  `vehicle/mod.rs` (so no export of `Cab`, `Part` or `Lamps`), `host.rs` beyond `same_setup`, `snapshot.rs` beyond
  its number, `tests/alone/mod.rs`, `manual.toml`, `vehicle_box.gd`, `wheels.gd`, `menu.gd`.
- A gap's task: a *Known gaps* bullet is written only with a task the coordinator's note names.
- Sending the variant's key, the steering wheel's turns or a second unit; a table in a trailer's file.
- Repairing the menu check's races, or any failing check that this change did not break.
- A new page, a new dependency, a picture beyond the two of section 8, another name for a picture of today,
  another place in the run for the two.
- If a format's number at build time is not the one 2.7 expects: take the next free one, once, and say so.
- If a check or a test of another session fails because the sedan's file gained tables, or because a vehicle
  without tables no longer plays a sedan's recording (2.5): stop and ask; do not edit it and do not move the tables.

## 12. What the builder reads again before the first edit

By their text; a line number here says where it stood on 2026-12-10, with T-2204 and T-2251 half built.

1. `track context T-2209`; the coordinator's note in the work log; the spec's *The description of a unit* (*Shapes
   and outline*, *How it is drawn*), *What the game is sent*, the criterion and its three notes.
2. `vehicle/params.rs`: `VehicleParams` and its attributes; `from_toml`, `check`, `check_unit`; `check_shapes`
   whole; `Size::placed`, `Shape::placed`, `group_distances`, `origin`, `axle_place`, `body_box`; `AxleTyres`;
   `MAX_AXLES`; the refusal helpers from `positive` to `refuse`, still private (`drawn` writes its own).
   `vehicle/mod.rs`: its facade.
3. `vehicle/params_tests.rs`: `edited`, `with_axle`, `refused`, and each needle of the tests that edit the sedan's
   text, against the new text: every needle still stands, and the refusal it reads is still the first.
4. `crates/sim-core/src/lib.rs`: the module list, the re-exports, `SimConfig`, `State::check`, `Sim::new_on`, and
   the test `a_snapshot_the_simulation_cannot_run_is_refused` with how its configuration is made. `snapshot.rs`:
   `FORMAT_VERSION` and its comment.
5. `tests/alone/mod.rs`, `tests/drivetrain_alone.rs` and `tests/traffic_modules.rs`, whole: the form, and the
   list of words as it stands.
6. `crates/sim-protocol/src/lib.rs`: `Welcome`, `VehicleInfo`, `AxleInfo`, the two tests of step 2. `codec.rs`.
7. `crates/sim-server/src/convert.rs`: `vehicle_info` and its tests. `host.rs`: `same_setup` and where the welcome
   is made. `tests/axles.rs`, `tests/replay.rs`, `tests/server.rs`: the tests of step 2 and their helpers. Then
   `rg "AxleInfo|VehicleInfo|body_half_extents|body_center" driving-simulator/crates`: today the bridge, the
   protocol, the conversion, the host and those two tests; a reader may have come.
8. `crates/godot-bridge/src/lib.rs`: `vehicle_files`; the accessors from `wheel_center` to `wheel_sizes`.
9. `game/car_model.gd` whole. `game/main.gd`: `_match_car_model`, `_build_cameras`, where a new state sets the
   wheels, `start_exercise`, `drive_off`, `_take_screenshots` whole with `_screen_read_back` and `_save_picture`,
   and `rg "body_center|body_half_extents|wheel_sizes|wheel_width|_car_size|CarModel\." driving-simulator/game`.
10. `game/tests/wheels.gd` whole; `game/tests/menu.gd`: its folder, its part F, `_in_view`, `_key`;
    `game/tests/street_drawing.gd`, where it reads a surface; `game/streets.gd`, `_prism` and `_flat`;
    `game/training_ground.gd`, `flat_material`.
11. `data/vehicles/sedan.toml` and every file under `crates/sim-core/tests/vehicles/`, whole, with the readers
    each header names; every reader of `manual.toml`, for one that plays its drive into a sedan's host.
12. The pages of section 6, by their words; `project/reviews/T-2203/pictures/README.md`; `project/tasks/T-2246.md`
    and `T-2248.md`; the guarded script, whole.

## 13. For the coordinator

1. **The note for the build, recorded in the task's work log before the build starts**, so the builder and the
   reviewer of the build find it in the repository. It says: (i) "every unit" (2.6): (a) the criterion amended and
   the trailer's drawing given a criterion and a task, or (b) left as it is and this task kept open after the
   build; recommended: (a); (ii) the grants of section 4, by number, 8 being the coordinator's own edit; (iii) the
   tasks for the gaps (section 6): the trailer's drawing, the variant's key in the welcome, the chase camera and
   the looks' angles for a long vehicle; a gap without a task is not written as a gap; (iv) that section 4's first
   paragraph gives the lane's list as the brief has it.
2. **The pictures of before** (section 8): the builder takes them in step 0; if the coordinator takes them first,
   the note says where they are kept.
3. **T-2248:** this build's side picture shows the tests' vehicle; say whether T-2248 still owes the sedan's.
4. **The spec:** two things no criterion names, the variant's key and the steering wheel's turns in the welcome
   (section 9); and this plan's `[lamps]`, `eye_m`, `role`, the three `inset_*_m` keys and "together or not at
   all", which the spec's file shape does not have yet (2.1).
5. **For the traffic session:** the first comment of `game/vehicle_box.gd` (2.8). No code of theirs changes.
6. **For T-2204's session:** `tests/vehicles/manual.toml` gives no drawing, so it is drawn as its outline's box
   without lamps, and a sedan's host now refuses its recordings as drawn otherwise, where the outline and the
   wheels alone let them play (2.5). The readers read this round play neither into the other's host
   (`crates/sim-core/src/lib.rs:616-622`, `crates/sim-server/tests/drivetrain_drives.rs:216-218`); sim-server's
   `tests/scenarios.rs` was not read, and T-2204 is still being built. The tables are a copy of the sedan's if
   its owner wants them.
7. **The description is saved in every snapshot**, so a recording's bounded length falls by about 1 % (2.9). Kept
   outside `SimConfig`, the drawing would need the file parsed twice and the host's start changed, and a recording
   would no longer say how its vehicle was drawn. Not planned.

## 14. Changes since round 2

Each claim the reviewer refuted was read again in the repository, and it was right on all ten. Both disagreements
are adopted, each in one of the forms the reviewer offered.

**Changed:**

1. **The description is checked as placed** (the first disagreement). Plan 2 checked the file's numbers in the
   unit's frame only. The origin follows the axles and nothing bounds their distance
   (`crates/sim-core/src/vehicle/params.rs:479-483`, `:507-510`, `:747-770`), and `check_shapes` already refuses a
   shape and a body placed past every number (`:820-828`). Now check 7 of 2.2, a function of the finished `Drawn`
   in the leaf (2.3), run from `check_unit` for a file and a restored state alike
   (`crates/sim-core/src/lib.rs:149-150`, `:248-249`), before any `VehicleInfo` is made
   (`crates/sim-server/src/host.rs:131`, `:345`).
2. **Tests of the arithmetic class** (the first missing point): finite values that overflow in each check of the
   unit's frame and in each kind of thing placed, at the leaf, through the parser and as a damaged restored state
   (step 1), beside the form the shapes' tests have (`crates/sim-core/src/vehicle/params_tests.rs:332-359`).
3. **No export of `Cab`** (the second disagreement). `params` is private and the facade exports four types
   (`crates/sim-core/src/vehicle/mod.rs:11`, `:18`), so plan 2's root export could not compile with that file
   unedited. Now `lib.rs` exports what comes out of `drawn` only, and no caller names `Cab`, `Part` or `Lamps` (2.3).
4. **The two pictures come before the loop over the exercises** (the second missing point). Plan 2 took them after
   `instruments.png`, ahead of `settings-full-screen.png` (`driving-simulator/game/main.gd:1073-1075`,
   `:1123-1124`), which then showed another drive. Now after `_menu.close()` (`:994`) and before the loop (`:996`):
   every later picture follows a start and a view of its own (2.8, section 8, grant 6).
5. **A file without tables against one with them** (2.5): plan 2 said they play each other's recordings. They do
   not: no lamp against ten (2.1). The sentence is corrected, the case is in step 2's tests, and T-2204's
   `manual.toml` is named for its session (13.6).
6. **The welcome's bound** (2.9, step 2): 1,638 bytes of geometry at most, and the name on top, which nothing
   bounds (`crates/sim-protocol/src/lib.rs:287`); 1,651 with the sedan's name. Plan 2 said "under 2 kB".
7. **Five readers of the three-axle file**, not four: `crates/sim-core/src/vehicle/force_tests.rs:9`, `:464`. Its
   header's list is brought up to date (2.1, grant 3).
8. **T-2251 is being built** (`project/tasks/T-2251.md:6`), not "not begun": its number came into the tree during
   this round (`crates/sim-protocol/src/codec.rs:18`), and the lines of the protocol, the host, the bridge and
   `main.gd` are the ones read after it. Header, 2.7, section 12.
9. **The recording's figures** are today's: 118,223 to 120,752 and 357,167 to 390,571 bytes a minute
   (`docs/driving-simulator/sim-core/recording.md:86-87`); the estimate stays about 1 % and 0.3 % (2.9).
10. **The pages' budget** is counted in characters without generated blocks and references' paths
    (`docs/tooling/documentation-rules.md:51`). Plan 2's byte counts are gone; `docs.size` is read after each
    page (section 6).
11. **Doors and a drawn steering wheel** have no criterion: out of scope, not "later criteria" (section 10).
12. **The coordinator's note is recorded in the work log** (the fourth missing point), where step 0 reads it and a
    reviewer can corroborate the scope, the grants and the lane's list (`project/work/T-2209.md:5`, `:8`, `:11`
    hold none today). **The links are set in step 0**, not at the handoff (`project/tasks/T-2209.md:22-23`).
13. **The risks.** The inset part's surface must be read back, with no way round it: a check without a screen
    already reads one (`driving-simulator/game/tests/street_drawing.gd:181`). A check counts by its `OK` line
    (`driving-simulator/README.md:184`), and the after run by both new files, the count and the log (section 8;
    `.git/claude-handover-2026-12-06/driving-simulator/lanes/bin/shots.sh:32-35`). The unmeasured drawing time is
    said in bold and in the handoff (2.9). The acceptance item is ticked only when the criterion in the tree reads
    as amended (2.6).
14. **Moved by the tree:** the modules page now holds the drivetrain's contract and counts two boundaries
    (`docs/driving-simulator/modules.md:138-168`), so the new contract moves three sentences (section 6); the
    counted sizes of the protocol, the host and the bridge (section 5).

**Not adopted, or adopted in another form:**

1. **A re-export of `Cab` from the vehicle's facade.** The reviewer offered it or dropping the root export; the
   second is taken. `vehicle/mod.rs` is T-2204's file while it is built, and no caller needs the name: the
   conversion reads the placed description (`crates/sim-server/src/convert.rs:324-339`), and tests change a
   description's parts through its fields, as they do for `Body`, which the facade does not export either
   (`crates/sim-core/src/vehicle/params.rs:119`; `crates/sim-server/tests/replay.rs:276`).
2. **The new pictures after `_screen_read_back`.** The reviewer offered that or restoring the capture's
   conditions. The read-back changes the window's mode and size and prints when they did not come back
   (`driving-simulator/game/main.gd:1107-1112`, `:1150-1155`), so a picture there has no promised size. Before the
   loop nothing has to be restored but the vehicle file.
3. **The note and the links written by this plan.** The planner writes no registry line. The plan asks the
   coordinator for the note in the work log (13.1) and has the builder stop without it and set the links before
   its first edit (step 0).
4. **The lane's brief corroborated from the repository.** It is the lane's file outside the repository, and no
   tracked file may hold its path. Section 4 restates its list, and the coordinator's note confirms it (13.1, iv).
5. **The drawing time of the added meshes, measured.** Still given as counts, 20 mesh instances to at most 82: a
   frame's time needs a window, and the picture run reads none (`shots.sh:3-6`). The check measures the model's
   build time (step 4, A2).
