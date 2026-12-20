---
id: 01a25bc4-2cf9-727d-9f96-13c3f11da4c8
title: A vehicle's file
type: topic
visibility: internal
status: current
updated: 2026-12-14T03:36Z
rev: cb055619033addefab855db66998382a687cf82f
tasks:
  - T-2203
  - T-2204
  - T-2209
  - T-2259
  - T-2205
  - T-2222
spec:
  - SPEC-sim-vehicles
code:
  - driving-simulator/crates/sim-core/src/vehicle
  - driving-simulator/crates/sim-core/src/drawn.rs
  - driving-simulator/data/vehicles
---
# A vehicle's file

## In short

One file describes a vehicle: its body, its axles, what collides, its brakes, its steering, its drivetrain and what
the game draws. The simulation, the messages to the game and the game's model of the vehicle take any number of axles
from it, so a new vehicle is a new file. A trailer has a file of its own form, which is read and checked, and nothing tows it yet. This page says what a
file holds, what the simulation makes of it and what it refuses. The rules are on
[the vehicles page](README.md#a-vehicles-file).

## The detail

A vehicle and a trailer are each a **unit**: one body on its axles. The reader of their files is
`crates/sim-core/src/vehicle/params.rs`, and `mod.rs` beside it builds the car from what was read. Paths are under
`driving-simulator/`.

### What a file holds

A vehicle's file is in `data/vehicles/`. Units are in the names of the keys, and each value has its source and grade
beside it.

| Part | What it gives |
|---|---|
| `name`, `class` | The name and the class that selects the [required looks](../sim-rules/faults.md#required-looks). Classes are `car`, `van`, `truck` and `tractor_unit`. |
| `[body]` | The mass, length, width, height and ground clearance, the height of the centre of mass, and the front axles' share of the weight. |
| `[[axle]]` | An axle with a wheel at each end: one such table for each axle, from the front. |
| `[[shape]]` | A box that collides: one such table for each. |
| `[[draw]]`, `[lamps]`, `[cab]` | [What the game draws](#what-is-drawn): the parts, lamp heights, driver's eye and mirrors. |
| `[tyres]` | The tyres' friction and rolling resistance. |
| `[drivetrain]` | The scheme, `automatic_v0` or `manual`, and [the keys of that scheme](drivetrain.md#the-table-in-a-vehicles-file). |
| `[brakes]` | The largest force of the service brake and of the handbrake. |
| `[steering]` | The lock, the steering wheel's turns, the speed that halves the lock, and how fast the road wheels turn. |
| `[aero]`, `[controls]` | The drag area; how often the indicators flash, and the angles that cancel them. |
| `[[hitch]]` | A place it can tow from: the kind of coupling, how far back and how high it is, and the heaviest trailer and nose load. |
| `[[variant]]` | The same vehicle with another steering and drivetrain. |

A vehicle needs no hitch and no variant. A trailer's file has the name, the class, the body, the axles, the shapes and
the tyres too. Its class is `light_trailer`, `trailer` or `semi_trailer`, and its body gives the share of the weight
that its coupling carries. Its own table, `[coupling]`, gives the kind, how far ahead of the axles and how high it is,
and the largest angle.

Some of a file is read and checked, and nothing uses it yet:

- the steering wheel's turns, `turns_lock_to_lock` (T-2152);
- an axle's `liftable` (T-2212);
- a hitch, and the whole of a trailer's file (T-2211).

Limits by class follow in T-2214. A trailer's `[brakes]` (T-2211) and `[[control]]` (T-2212)
are still refused. A trailer's file draws nothing yet: its reader knows no `[[draw]]`,
`[lamps]` or `[cab]` and refuses them, and no simulation holds a trailer to draw.

### The axles

The wheels are in one order everywhere: axle by axle from the front, the left wheel first. Twin tyres are one wheel to
the simulation.

- **Its place.** `behind_first_m` places an axle behind the first one. An axle is in the group `front` or `rear`, and a group's axles share its load equally, as a bogie's do. The wheelbase is between the middles of the two groups, and the front group's share of the weight says where between them the centre of mass is.
- **Its steering.** `steer` is the share of the steering angle its wheels turn by, from 0 to 1.
- **Its drive.** The wheels of the driven axles [share the drive](drivetrain.md#the-forces-at-the-wheels), and P locks them. A vehicle with an engine drives wheels of one radius.
- **Its brakes.** `brake_share` is its share of the service brake, and the axles' shares sum to 1. The axles with the handbrake share its force equally.
- **Its wheels.** The spring, the dampers and the travel are each wheel's own. An axle may give its tyres their own friction, in place of the unit's.

### Pushed sideways

Rapier's vehicle controller works out each wheel's sideways push as if the other wheels gave none. On more than four
wheels, the pushes together would throw a sliding body back the other way. So each of a unit's N wheels gives
`min(1, 4 / N)` of its push, and together they push as four wheels do.

A test pushes units on six, eight and ten wheels sideways, and measures their speed at the ground. It holds them to at
most 2 % of the push the other way, and to less than 1 % of it from the sixth tick on, a tenth of a second after the
push. Measured on 2026-12-09:

| Wheels | The push, m/s | Most the other way | The last tick at 1 % or more |
|---:|---:|---:|---:|
| 6 | 0.5 | 0.09 % | 3 |
| 6 | 0.1 | 1.03 % | 2 |
| 8 | 0.5 | 0.12 % | 4 |
| 8 | 0.1 | 0.12 % | 2 |
| 10 | 0.5 | 0.06 % | 3 |
| 10 | 0.1 | 0.78 % | none |

On twelve wheels, T-2151 measured 12.7 % of the smaller push the other way. That is why a unit has ten wheels at most.

### What collides, and the outline

A shape is a box between two corners in the unit's frame: x to the right from the middle line, y up from the ground and
z backwards. A vehicle's z begins midway between the middles of its two groups of axles, and a trailer's at the middle
of its axles. Every shape collides.

The first shape also places the outline, the rectangle on the ground that the fault engine judges. The outline has the
body's length and width, and it starts at that shape's front, on that shape's middle line. So a truck whose first shape
is its cab is judged by its whole length.

The body's inertia is that of a uniform box as long and as wide as the body. The box is as high as the body is from its
floor to its roof: `height_m` less `ground_clearance_m`, which is 1.30 m for the sedan.

### What is drawn

A file gives `[cab]`, `[lamps]` and `[[draw]]` together or leaves all three out. The optional mirror entries
belong to the cab. Each position uses the unit's frame, as the shapes do.

| Table | Key | What it gives |
|---|---|---|
| `[cab]` | `eye_m` | The driver's eye, where the driver's camera stands. |
| `[[cab.mirror]]` | `look`, `centre_m`, `normal`, `width_m`, `height_m` | One reflecting rectangle per fitted mirror. The normal points towards the eye. |
| `[lamps]` | `front_m`, `rear_m` | The lamps' height above the ground, on the outline's front face and on its rear face. |
| `[[draw]]` | `role` | What a part is: `body`, `glass`, `cargo`, `bed`, `frame` or `trim`. One table for each part, 32 at most. |
| | `from_m`, `to_m` | Its box, between two corners as a shape's is. |
| | `inset_front_m`, `inset_rear_m`, `inset_sides_m` | How far its top face is set in at the front, at the rear and at each side, so a windscreen can slope; 0 when absent. |

The parts cover the outline on the ground. The camera looks through glass. Without a drawing, the game gets
the outline's box, an eye at the middle of its top face and no lamps or mirrors.
The default preset refuses this setup because no mirror can satisfy its first group for moving off. <!-- T-2222 -->

**Mirrors.** The cab lists up to three in file order. Each of `left_mirror`, `centre_mirror` and `right_mirror`
may occur once. `VehicleParams::has_check` reads mirror availability directly from these entries. Both shoulders remain available even with no cab.
The sedan and manual share the grade D drawing and all three mirrors. The manual keeps its own drivetrain. The three-axle fixture has only the sides.
Steering and drivetrain variants keep the same cab. <!-- T-2259 -->

`drawn::point` places the eye and each centre once. It subtracts the centre of mass's height from y and adds the
file origin's distance behind the centre of mass to z. Directions and sizes stay unchanged.
Side mirrors can extend beyond the body. The game receives the rectangles without drawing reflections yet. <!-- T-2259 -->

**The lamps** stand by one rule for every vehicle. Each is 1 cm proud of the outline's front or rear face, at the
file's height for that face, and across by a share of the outline's half width:

| Kind | Face | Across | Size, m |
|---|---|---|---|
| head | front | ±0.62 | 0.32 × 0.12 × 0.04 |
| brake | rear | ±0.62 | 0.30 × 0.12 × 0.04 |
| reversing | rear | ±0.30 | 0.12 × 0.10 × 0.04 |
| left, right | front and rear | −0.92, +0.92 | 0.12 × 0.10 × 0.05 |

**Twin tyres.** A wheel on a single tyre has it at its middle. A twin wheel has two tyres of the axle's width, each
0.575 of that width to one side, so their middles are 1.15 widths apart. They stay one wheel to the simulation.

**The shape is the file's, the look the game's.** The file gives where each thing is and how large: the parts, the
tyres, lamps, eye and mirrors. The game gives each role its colour and material, and each lamp its colour by kind and
its glow by the state. It draws each tyre with the bar that shows it turning, and holds no size of a vehicle. The
roles' colours are constants of `game/car_model.gd`, with no setting.

**What the game is sent.** The server's welcome carries the description placed in the model's frame, whose origin is
the centre of mass, with x to the right, y up and z backwards. For each part it holds the role, the centre, the half
sizes and the insets. For each axle it holds the middle at rest, the track, the wheel's radius, one tyre's width and
where each tyre stands. It holds each lamp's kind, centre and size, the eye, and the outline the fault engine judges.

The welcome carries the vehicle class and the placed mirrors alongside the eye. The host compares these fields
and the rest of the drawing before loading a checkpoint or replay. It ignores the name. A class change alone
causes refusal, even when the required checks match. Reordering mirrors or multiplying a normal by a positive
factor other than one changes the description too. A refusal names the class or mirrors when they differ and
says “other dimensions” for any drawing change. The drive continues unchanged. <!-- T-2259 -->

**Cost.** The server sends the description once. Each mirror adds 33 bytes. With the sedan's 13-byte encoded
name, `VehicleInfo` takes 535 bytes for the sedan and 1,752 for five twin axles, 32 parts, ten lamps and three
mirrors. The name can be longer. The sedan's drawing takes 197 bytes in a snapshot body, against three without
a drawing. See [recording costs](../sim-core/recording.md). <!-- T-2259 -->

`crates/sim-core/src/drawn.rs` [checks and places the drawing](../modules.md#contract--sim-coredrawn).
The sedan drives the same with or without a drawing when both runs use a shoulder-only test preset. No tick calls the drawing code. Setup and restoration check up to 32 placed parts and twelve mirror corners in each frame.
A tick sends the applied look without repeating the geometry. <!-- T-2259 -->

### Variants

A variant has a key, a name, and whole `[variant.steering]` and `[variant.drivetrain]` tables. Nothing else can differ:
with another body or another axle it is another vehicle. Reading a file gives the vehicle as its first variant, and
`with_variant` gives it as another.

The configuration holds the vehicle with that variant's tables in force and its key in `chosen_variant`. So a snapshot
and a replay say which variant was driven. A restored vehicle whose tables are not those of the variant it names is
refused.

Beside it stands a second word of the configuration, `engine_at_start`:
[whether the engine runs at the start](drivetrain.md#the-engine-at-the-start). A file that gives either word itself is
refused.

### The starter

Every vehicle needs a `[drivetrain.starter]` table. Each variant needs its own
`[variant.drivetrain.starter]` table, including the first one. Older custom files without them fail to load.
Give the lock and start duration, plus starter speed on a manual. A diesel adds the wait and its factor together.
[The keys and limits](drivetrain.md#the-table-in-a-vehicles-file) apply to the base and every variant. <!-- T-2205 -->

The menu and drive setup use the same reader. A missing table gives
`drivetrain.starter must be given, found none`. A bad variant's message begins with its key.
Restoring a drive checks its saved parameters and the
[engine, gearbox and attempt age](drivetrain.md#what-a-restored-start-must-satisfy). <!-- T-2205 -->

### What is refused

A refusal names the value and what was found, such as `axle 2: brake_share must be from 0 to 1, found -0.3`. These are
refused, in a file and in the vehicle a snapshot or a replay brings:

- a key that is missing, and a key, a table or a word the reader does not know;
- a number that is not finite, and one that is zero or negative where it must not be;
- a share out of its bounds, brake shares whose sum is more than 0.001 away from 1, and a handbrake's force with no axle to take it;
- a centre of mass not between the ground clearance and the roof, and a wheel's radius greater than its height;
- no axle, or more than five; a first axle not at 0, and one not behind the axle ahead of it;
- on a vehicle, a group with no axle, a front axle behind a rear one, no steered axle, and no driven axle;
- on a trailer, an axle in front, a steered one and a driven one;
- no shape, a shape with no size, and one whose size or place is not finite;
- one or two of the drawing's three tables without the rest, and more than 32 parts;
- a part that is not a box of a finite size, and an inset that is negative or leaves the part's top face no length or width;
- parts that leave a gap of more than a millimetre in the outline on the ground, and a lamp's height below the body's floor or above its roof;
- an eye outside the outline or inside an opaque part, accounting for insets both in the file and after rounding the placed boxes. An eye on a face is allowed.
- an unknown or repeated mirror look, a fourth mirror, a separate `mirrors` list or extra fields such as angles.
- a zero or vertical normal, a nonpositive size, a mirror wider than the body or a rectangle whose rounded corners collapse or reverse their order.
- an eye on or behind the mirror plane in either frame. The side check uses the original normal. Only the corner calculation uses unit directions.
- a part, an axle, a lamp or an eye whose place in the model's frame is not a finite number, since that frame follows the axles and nothing bounds how far apart they are;
- a lock of 60 degrees or more, a flash rate outside 60 to 120 a minute, and self-cancel angles not in the order release, arm, lock;
- a drivetrain's key that its scheme does not have, a value outside [its limits](drivetrain.md#the-table-in-a-vehicles-file), and, with an engine, driven wheels of two radii or of less than 5 cm;
- a hitch not behind the first axle, a coupling not ahead of the trailer's axles, and one that turns 180 degrees or more;
- a variant with no key or no name, with another's key, or whose vehicle these checks refuse.

### What one more axle costs

These vehicles have no drawing. The test preset asks only for shoulders and has no class overrides. Each extra axle adds about 440 bytes. <!-- T-2222 -->

| Axles | A tick | A snapshot |
|---:|---:|---:|
| 2 | 1.35 µs | 2,454 bytes |
| 3 | 1.50 µs | 2,895 bytes |
| 4 | 1.67 µs | 3,338 bytes |
| 5 | 1.83 µs | 3,780 bytes |

On 2026-12-14 an Apple M4 Pro Mac ran this measurement from the repository root.

```sh
nix develop --command cargo test --locked --release --manifest-path driving-simulator/Cargo.toml -p sim-core --test axles an_axle_costs -- --ignored --nocapture
```

Each time in microseconds (µs) is the middle of three measurements on the training ground.
Each measurement uses the middle of 21 runs of 3,000 ticks. <!-- T-2205 -->

### The tests

- `crates/sim-core/src/vehicle/params_tests.rs` reads the sedan's file, refuses each wrong value by its name, and applies variants. It also takes the sedan with a ball and a caravan with its coupling, as T-2151 measured them. The drivetrain's table has [tests of its own](drivetrain.md#the-tests).
- The same file holds the sedan's drawing to the formulas the game drew it by, within a millimetre, and refuses each wrong drawing in a file and in a restored state.
- `crates/sim-core/src/drawn_tests.rs` refuses each wrong drawing at the module, the overflows of the model's frame among them, and places the parts, the ten lamps, the tyres and the eye.
- `crates/sim-core/tests/drawn.rs` finds the drawing in every file under `data/vehicles/` and draws the three-axle file as its numbers say. It compares the sedan with and without a drawing under one preset requiring only shoulders. It checks placement, restore and saved bytes.
- `the_cab_boundary_walk_names_the_first_bad_value` uses seed 2259. It checks all sixteen ordered sets of fitted mirrors and both sides of the numerical limits.
- `crates/sim-server/tests/replay.rs` checks that class and mirror refusals preserve the drive, its recording and the next tick's controls.
- `crates/sim-core/tests/drawn_alone.rs` compiles the module alone, as its contract asks.
- `crates/sim-core/src/vehicle/wheel_tests.rs` holds the sedan's numbers and forces, to the bit, to the code's before a vehicle took any number of axles. It also checks each axle's own numbers on three axles, and the sideways push.
- `crates/sim-core/tests/axles.rs` drives a vehicle of three axles from its file, `tests/vehicles/three-axle.toml`, and goes on from its snapshot.
- `crates/sim-core/tests/variants.rs` reads a file of 2,000 variants, and holds the memory it takes in proportion to them.
- `crates/sim-server/tests/axles.rs` gives that vehicle to the server: the welcome with its drawing, a state, and recordings refused whose vehicle has other wheels or is drawn otherwise.
- `crates/sim-server/src/convert.rs` sends the sedan's drawing in the welcome as the simulation places it, and measures the welcome's vehicle.
- `game/tests/wheels.tscn`, the wheels check, drives that vehicle and the sedan in the game without a screen. It compares every drawn wheel's size, place and turn with the simulation's. Its last drive is drawn at five frames a second, as on a slow machine.
- `game/tests/vehicle_model.tscn`, the vehicle model check, builds the model from the description without a screen. Each part, tyre and lamp, and the driver's camera, must stand as sent, and the sedan as the game drew it before.
- The same check reads an inset part's surface back from the engine and builds the largest model a file can ask. It checks each bridge field, model reuse, replacement and the camera transfer.

The wheels check runs from `driving-simulator/`:

```sh
./run.sh --headless --log-file "$PWD/local/logs/wheels.log" res://tests/wheels.tscn --quit-after 2400
```

The vehicle model check writes vehicle files, so it takes a folder of its own, from `driving-simulator/` too:

```sh
mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/vehicle_model.XXXXXX")" && ./run.sh --headless --log-file "$run/vehicle_model.log" res://tests/vehicle_model.tscn --quit-after 3000 -- --run-dir="$run"
```
