# SPEC-sim-vehicles — Vehicles, variants, gearboxes and trailers as data

<!-- track:begin status (written by `track build` from project/tasks; change the tasks, not this block) -->
> **6 of 16 criteria done** · 1 in progress · 9 to do. Not certified. Delivery task: [T-2201](../tasks/T-2201.md). Decisions: [D-0163](../decisions/D-0163.md), [D-0164](../decisions/D-0164.md), [D-0170](../decisions/D-0170.md), [D-0185](../decisions/D-0185.md), [D-0190](../decisions/D-0190.md).
<!-- track:end -->

- **Status:** live
- **Phase:** —
- **Depends on:** —

## Goal

Any vehicle the game offers is described by data: a car, a van, a truck, a tractor unit, and the trailers they tow.
Each has an engine that is started with a key, a clutch and a gearbox where the real vehicle has them, a steering
wheel with its own number of turns, and the rules its class is judged by. A new vehicle, a new variant of one or a
new trailer is a new file, never a change to the code. The sedan of today keeps driving exactly as it does: its
recorded drives give the same path and the same faults after every step of this spec.

## Scope

In:

- The description of a vehicle and of a trailer as data: body, axles (any number), class, drivetrain, steering,
  brakes, how it is drawn, and its variants.
- The driver's cabin and the mirrors available for observation in each powered vehicle.
- The drivetrain as state of the simulation: ignition, starter, engine speed, clutch, gearbox, with five gear
  schemes as data.
- Four more vehicles (a small hatchback, a delivery van, a rigid truck, a tractor unit) and their variants, as
  targets; their files are written by the criteria, each number with its source and grade.
- Trailers: a second body on a hitch, coupling and uncoupling, the trailer's own controls, which vehicle tows which.
- What the fault engine and the other drivers read of a vehicle with several units, and the rules that differ by
  class, with placeholder values.
- The catalogue the menu reads: vehicles, variants, trailers, and which mode admits which.
- What the game is sent to draw a vehicle and its instruments.

Out (each named where it would go later):

- Sounds (the owner, 2026-12-06: not now).
- Steering wheels, pedals and shifters as devices, their mapping and force feedback: the controllers' spec
  (T-2152). This spec gives them what they need from the simulation: the steering wheel's turns, a clutch pedal, a
  lever with slots, and an input that says the steering comes from a wheel.
- A geared automatic for the sedan. It keeps the drive of today (below, "the automatic of today"); giving it gears
  means recording every one of its drives again, a task of its own.
- A tyre model with slip, a body that can tip over, a trailer with a steered front axle on a turntable (two
  joints), air brakes with their own pressure, loads that shift. Each is named with its limit under Design.
- A country's real limits for each class: placeholders until the first country is chosen (D-0164).
- Exercises laid out for a truck or a trailer (the training ground's are the car's), and a district with corners a
  long vehicle can take in free driving: tasks of their own, named under *Rules by class*.
- Hand-made 3D models. Every vehicle is drawn from simple shapes given in its file, as the car is drawn from its
  numbers today (`game/car_model.gd:26`); the game holds no model file, texture or sound. A file may later name a
  model for the vehicle's look: the simulation would not read it, and what collides and what is judged would stay
  the file's shapes and outline. Names and shapes of the cars are the owner's decision (the plan's decision 17).

## Design

Paths in this spec are relative to `driving-simulator/` unless they begin with `project/` or `docs/`. A number
after a path is a line. The original references use the code of 2026-12-07 and the cabin references use the
code of 2026-12-13. Numbers alone in the table of the physics library are lines of its vehicle controller.

### What is true today

- The vehicle's description is `VehicleParams` (`crates/sim-core/src/vehicle/params.rs:6`): one body, one
  `wheels` table with a wheelbase and a track, one engine given as a largest force and a largest power, and
  `deny_unknown_fields`, so a file with a key the code does not know is refused.
- The car has four wheels by construction: the loop that adds them (`crates/sim-core/src/vehicle/mod.rs:109`),
  the view (`crates/sim-core/src/vehicle/mod.rs:60`), the check of a restored state (`crates/sim-core/src/vehicle/mod.rs:155`) and the protocol's state update
  (`crates/sim-protocol/src/lib.rs:264`) all say four.
- There is no engine speed, clutch or gear in the state. The drive force is the accelerator times the smaller of
  the largest force and the power divided by the speed (`crates/sim-core/src/vehicle/mod.rs:264`), cut to nothing while the brake is pressed
  (`crates/sim-core/src/vehicle/mod.rs:272`); the selector P, R, N, D only gives its direction.
- A tick's input (`crates/sim-core/src/input.rs:10`) holds two pedals, the steering, the handbrake, the horn, the
  look and nine presses in sixteen bits (`crates/sim-core/src/input.rs:61`, `crates/sim-core/src/input.rs:81`).
- The fault engine and the other drivers read one outline of four corners (`crates/sim-core/src/lib.rs:379`,
  `crates/sim-core/src/lib.rs:408`); the game is sent one box and one wheel size to draw
  (`crates/sim-protocol/src/lib.rs:233`).
- The physics runs one solver step a tick (`crates/sim-core/src/world.rs:21`), and the vehicle controller is
  Rapier's ray-cast one (`=0.36.1`), whose limits this design works inside (below, *What the physics library
  does*).

### A unit, a vehicle, a combination

A **unit** is one rigid body with its axles: a powered vehicle or a trailer. A **vehicle** is a powered unit with a
drivetrain and a driver's seat. A **combination** is a vehicle with, at most, one trailer coupled to it. (A second
trailer behind the first is not in this version; nothing in the state forbids adding it later, since the units are
a list.)

The simulation's configuration names the vehicle's description, the variant chosen, and the trailer's description
if one is taken. All three are inside `SimConfig`, so a snapshot restores on its own as today
(`crates/sim-core/src/lib.rs:68`), and a replay names them by being a replay of that configuration.

### The description of a unit

One file a vehicle under `data/vehicles/`, one file a trailer under `data/trailers/`. The shape, with the sedan's
own numbers as the example (every number keeps its source and grade as a comment, as today):

```toml
name = "Family sedan"
class = "car"                         # car, van, truck or tractor_unit; a trailer: light_trailer, trailer or semi_trailer

[body]
mass_kg = 1450.0
length_m = 4.70
width_m = 1.80
height_m = 1.45
ground_clearance_m = 0.15
centre_of_mass_height_m = 0.55
front_axle_load_share = 0.60          # where the centre of mass is, between the first axle group and the last

[[axle]]
group = "front"                       # axles of one group share its load equally
behind_first_m = 0.0
track_m = 1.56
steer = 1.0                           # share of the steering angle this axle takes; 0 for none
driven = true
tyres = "single"                      # single or twin
liftable = false
radius_m = 0.32
width_m = 0.21
stiffness_n_per_m = 30000.0           # per wheel
damping_compression_ns_per_m = 2500.0
damping_rebound_ns_per_m = 4000.0
travel_m = 0.08
brake_share = 0.70                    # share of the service brake's force; the shares sum to 1
handbrake = false

[[axle]]
group = "rear"
behind_first_m = 2.70
# ... the same keys

[[shape]]                             # what collides: boxes in the unit's frame; the first is the body of today
from_m = [-0.90, 0.15, -2.35]         # corner nearest the left, the ground and the front
to_m = [0.90, 1.45, 2.35]

[tyres]
friction = 1.0
rolling_resistance = 0.012

[drivetrain]
scheme = "automatic_v0"               # the automatic of today; the other schemes are below
max_force_n = 5000.0
max_power_kw = 85.0
reverse_max_speed_kmh = 20.0

[brakes]
max_force_n = 14000.0
handbrake_force_n = 3000.0

[steering]
max_angle_deg = 35.0
turns_lock_to_lock = 2.8
half_angle_speed_kmh = 40.0
rate_deg_per_s = 90.0

[aero]
drag_area_m2 = 0.62

[controls]                            # as today
[cab]                                 # the driver's cabin, expanded below
[lamps]                               # front and rear heights
[[draw]]                              # the parts the game draws: simple shapes with a role (below)
[[hitch]]                             # where it can tow, with what kind of coupling and up to what mass
[[variant]]                           # another steering or another drivetrain under the same name
```

Rules of the description:

- **Axles.** Any number from one (a trailer) up. Each axle has two wheels in the simulation; `tyres = "twin"` is
  drawn as two tyres a side and carries the same wheel in the physics, with its own friction if the file gives one.
  An axle names its **group**; a vehicle has two groups, a trailer one. The axles of a group share the group's
  static load equally, as a bogie does. The groups' loads follow from where the centre of mass is, and from the
  hitch load when a trailer is coupled. A file with more groups is refused: the load between three groups depends
  on the springs alone, and this version does not solve it.
- **Where the centre of mass is.** `front_axle_load_share` is the share of the unit's own weight the front group
  carries; the distances to the groups' middles follow from it. A trailer gives `nose_load_share` instead: the
  share its coupling carries.
- **Shapes and outline.** `[[shape]]` is what collides. The **outline** the fault engine judges is the rectangle
  of the body's length and width, placed as the first shape is, so a cab on a low frame is still judged by its
  whole footprint. The sedan's one shape and its outline are the box of today (`crates/sim-core/src/vehicle/mod.rs:390`).
  A tow ball or a drawbar may stand outside the body (the caravan measured has its coupling 1.30 m ahead of its
  body, the sedan its ball 0.05 m behind its own); it is part of no outline, so the judges and the other drivers
  see each unit's body rectangle and nothing between two units (*Rules by class*).
- **How it is drawn.** `[[draw]]` lists parts. A part is a box in the unit's frame with a role and, optionally,
  how far its top face is set in at the front, the rear and the sides, so one kind of shape gives a flat bed, a
  cargo box and a cabin with a sloped windscreen. The roles are `body` (the vehicle's paint), `glass` (the cabin,
  which the driver's camera does not draw, as today), `cargo`, `bed`, `frame` and `trim`. Wheels are drawn from
  the axles (two tyres a side for `twin`), and lamps on the front and rear faces of the outline at the heights the
  file gives. Colours and materials are the game's, by role, so every vehicle takes the same light.
  The exterior parts together cover the outline on the ground. Drawing geometry never changes physics or a
  verdict. The rules read which mirrors the vehicle has from [the cabin](#the-drivers-cabin).
- **Class.** One word the rules read (below, *Rules by class*). It is the file's, never derived from mass.
- **Variants.** A `[[variant]]` has a key, a name, and whole `[steering]` and `[drivetrain]` tables that replace
  the vehicle's own. Nothing else can differ: another body or another axle is another vehicle. The first variant
  is the default. The catalogue lists a vehicle once with its variants; the simulation is given the description
  with the variant applied, and its key.
- **Checks.** A file is refused with the name of the first wrong value, as today (`crates/sim-core/src/vehicle/params.rs:126`): a mass, a
  length or a rate that is not positive (a place along a unit, such as an axle's `behind_first_m`, may be zero);
  brake shares that do not sum to one; no steered axle or no driven axle on
  a vehicle; a hitch that is not behind the vehicle's first axle or a coupling that is not ahead of the trailer's
  axles (`behind_first_axle_m` or `ahead_of_axles_m` zero or less); a variant that names a key twice.
- **The sedan.** Its file is written again in this shape with the numbers it has. The code derives from them with
  the arithmetic of today: the general formulas are written so that, for two groups of one axle and four wheels,
  each value is computed by the same expression in the same order as at the baseline (`crates/sim-core/src/vehicle/mod.rs:422` to `457` for
  the springs, `crates/sim-core/src/vehicle/mod.rs:92` to `96` for the inertia, `crates/sim-core/src/vehicle/mod.rs:264` to `324` for the forces). The bar is not "close":
  every recorded drive gives the same path and the same faults as its baseline, and a value that differs in its
  last bit moves a path. The baseline (`project/reviews/T-2151/baseline/`) holds the 27 drives of 2026-12-06; the
  two drives the traffic tasks added since, and any added later, are captured with the folder's command from the
  code as it is right before the first change.

### The driver's cabin

Every powered vehicle offered to the player supplies `[[draw]]`, `[lamps]` and `[cab]` together. One builder
draws the cabin from the file. Steering and drivetrain variants share it unchanged. A different body needs
another file. A trailer has no driver's seat. <!-- T-2259 --> <!-- T-2260 -->

**One frame.** In the file, x runs right from the centre line, y up from the ground and z backwards from
midway between the two axle groups' centres. The eye and every cab point use the same placement function
in `crates/sim-core/src/drawn.rs`, once. In the model, relative to the centre of mass, that gives
`[x, y − centre_of_mass_height_m, origin + z]`. Here `origin` is the file origin's distance behind the centre
of mass. Directions, travel and sizes stay unchanged. The sedan's eye goes from `[-0.37, 1.17, 0.28]` to
`[-0.37, 0.62, 0.55]` m. <!-- T-2259 -->

**The seat and the openings.** A complete cab requires the eye, four travel limits, interior parts, one
panel and one steering wheel. All positions are triples in metres. <!-- T-2260 -->

| Table | What the file gives |
|---|---|
| `[cab]` | The default `eye_m` and four non-negative limits from it. Add a y offset from `-seat_down_m` to `seat_up_m` and a z offset from `-seat_forward_m` to `seat_back_m`. Keep x fixed. |
| `[[cab.part]]` | An opaque box from `from_m` to `to_m`, with the exterior's optional `inset_front_m`, `inset_rear_m` and `inset_sides_m` on its top face. Omitted insets are zero. |
| `[cab.panel]` | The instrument panel's `centre_m`, `width_m` and `tilt_deg`. The instruments keep their aspect ratio. |
| `[cab.wheel]` | The steering wheel's `centre_m`, `radius_m` and `tilt_deg`. Both tilts start upright, facing the driver, with positive tilt taking the top towards the front. |

Each part's `role` is `dashboard`, `pillar`, `roof`, `door`, `seat`, `rear_wall` or `trim`. The gaps between
parts are the window openings. The driver looks through the windscreen and side openings, and through the
rear opening where there is one. The driver's view hides the exterior `glass` shell. Pillars, bodywork,
the rear wall, cargo and any trailer still block the view wherever they stand. <!-- T-2286 -->

**The mirrors.** Only `[[cab.mirror]]` declares a mirror. Each entry has exactly five fields. Its `look`
is one of `left_mirror`, `centre_mirror` and `right_mirror`, once each at most. The reflecting rectangle has
a `centre_m`, a dimensionless three-component `normal` facing the driver, a `width_m` and a `height_m`.
No entries means no mirrors. Reject a separate `mirrors` list. Neither the class nor the game supplies
extra mirrors. <!-- T-2259 -->

The glass is flat. Use the direction of the normal, independent of its length. Project the vehicle's up
direction onto the glass to find the upright direction. The width runs perpendicular to it in the plane.
Reflect the actual eye across the plane and look through the four corners, with the near plane at the glass.
This fixes both fields of view. There is no angle to supply or check. Moving the eye changes the reflection.
Turning the head at a fixed eye leaves the reflected road in place. <!-- T-2287 -->

Of the mirrors, only the centre mirror hides exterior glass so it can see through the rear window. Side
mirrors show the flank and its windows. All keep real obstructions and exclude other reflections, map marks
and screen overlays. On medium and high every visible mirror is live. At the lowest detail only the checked
mirror is live. The rest show plain, labelled glass and never a frozen road (D-0185). <!-- T-2288 -->

**What is refused.** Check the file and the placed description, including on restore. Name the first bad
field and its value. Refuse unknown keys or roles, more than three mirrors, unknown or repeated mirror
looks and more than 32 interior parts, counted separately from the 32 exterior parts. All numbers and
derived positions must be finite. Box corners must increase on every axis. Insets must be non-negative
and leave the top face positive in both directions. Widths, heights and radii must be positive. <!-- T-2259 --> <!-- T-2260 -->

The panel, wheel and interior must fit the body. Side mirrors can stand outside it. Reject implausible
geometry such as a mirror wider than the vehicle, a zero or vertical normal, or a degenerate rectangle.
Throughout the permitted seat travel, including combined extremes, the eye must stay inside the outline's
box, clear of opaque parts and strictly on the reflecting side of every mirror. Check this with deterministic
arithmetic. <!-- T-2259 --> <!-- T-2260 -->

**Sources and grades.** The two examples below replace only the cab tables. They keep the grade D eyes
from `data/vehicles/sedan.toml` and `crates/sim-core/tests/vehicles/three-axle.toml`. All other values in
these examples are placeholder geometry invented for this project on 2026-12-13 (grade D). Each vehicle
file gives the source, licence, date and grade for every number, including estimates (C) and drawing
choices (D). <!-- T-2258 -->

#### Sedan

The sedan has a low dashboard, a rear window above the parcel shelf and three mirrors. Give it a lower,
sloping generic bonnet and measure the first visible ground before and after. Keep the eye, outline and
physics unchanged (D-0185). <!-- T-2272 -->

```toml
[cab]
eye_m = [-0.37, 1.17, 0.28]
seat_up_m = 0.06
seat_down_m = 0.06
seat_forward_m = 0.10
seat_back_m = 0.08

[[cab.part]]
role = "dashboard"
from_m = [-0.78, 0.74, -1.01]
to_m = [0.78, 0.95, -0.39]

[[cab.part]]
role = "roof"
from_m = [-0.81, 1.40, -1.04]
to_m = [0.81, 1.45, 1.42]

[[cab.part]]
role = "pillar"
from_m = [-0.81, 0.88, -1.04]
to_m = [-0.75, 1.40, -0.96]

[[cab.part]]
role = "pillar"
from_m = [0.75, 0.88, -1.04]
to_m = [0.81, 1.40, -0.96]

[[cab.part]]
role = "pillar"
from_m = [-0.81, 0.88, 1.26]
to_m = [-0.70, 1.40, 1.42]

[[cab.part]]
role = "pillar"
from_m = [0.70, 0.88, 1.26]
to_m = [0.81, 1.40, 1.42]

[[cab.part]]
role = "door"
from_m = [-0.81, 0.43, -0.96]
to_m = [-0.75, 0.90, 1.26]

[[cab.part]]
role = "door"
from_m = [0.75, 0.43, -0.96]
to_m = [0.81, 0.90, 1.26]

[[cab.part]]
role = "seat"
from_m = [-0.61, 0.58, 0.50]
to_m = [-0.13, 1.10, 0.61]

[[cab.part]]
role = "trim"
from_m = [-0.75, 0.88, 1.04]
to_m = [0.75, 0.94, 1.42]

[cab.panel]
centre_m = [-0.37, 0.91, -0.38]
width_m = 0.30
tilt_deg = 10.0

[cab.wheel]
centre_m = [-0.37, 0.92, -0.14]
radius_m = 0.17
tilt_deg = 20.0

[[cab.mirror]]
look = "left_mirror"
centre_m = [-1.01, 1.06, -0.49]
normal = [0.301, 0.018, 0.953]
width_m = 0.18
height_m = 0.11

[[cab.mirror]]
look = "centre_mirror"
centre_m = [0.00, 1.32, -0.55]
normal = [-0.186, -0.130, 0.974]
width_m = 0.24
height_m = 0.07

[[cab.mirror]]
look = "right_mirror"
centre_m = [1.01, 1.06, -0.49]
normal = [-0.472, -0.005, 0.882]
width_m = 0.18
height_m = 0.11
```

#### Three-axle test truck

The higher eye looks through a taller windscreen. The rear wall and cargo box close the view straight
back. This cab has only the two side mirrors. <!-- T-2259 --> <!-- T-2260 -->

```toml
[cab]
eye_m = [-0.55, 2.30, -3.40]
seat_up_m = 0.12
seat_down_m = 0.08
seat_forward_m = 0.08
seat_back_m = 0.12

[[cab.part]]
role = "dashboard"
from_m = [-1.08, 1.72, -4.25]
to_m = [1.08, 1.98, -3.91]

[[cab.part]]
role = "roof"
from_m = [-1.10, 2.83, -3.95]
to_m = [1.10, 2.90, -2.50]

[[cab.part]]
role = "pillar"
from_m = [-1.10, 1.90, -4.30]
to_m = [-1.01, 2.83, -3.86]
inset_front_m = 0.33

[[cab.part]]
role = "pillar"
from_m = [1.01, 1.90, -4.30]
to_m = [1.10, 2.83, -3.86]
inset_front_m = 0.33

[[cab.part]]
role = "door"
from_m = [-1.10, 0.91, -3.86]
to_m = [-1.01, 1.92, -2.50]

[[cab.part]]
role = "door"
from_m = [1.01, 0.91, -3.86]
to_m = [1.10, 1.92, -2.50]

[[cab.part]]
role = "seat"
from_m = [-0.82, 1.42, -3.15]
to_m = [-0.28, 2.20, -3.02]

[[cab.part]]
role = "rear_wall"
from_m = [-1.10, 0.90, -2.58]
to_m = [1.10, 2.83, -2.50]

[cab.panel]
centre_m = [-0.55, 1.96, -3.90]
width_m = 0.40
tilt_deg = 15.0

[cab.wheel]
centre_m = [-0.55, 1.99, -3.70]
radius_m = 0.22
tilt_deg = 40.0

[[cab.mirror]]
look = "left_mirror"
centre_m = [-1.34, 2.18, -3.87]
normal = [0.465, -0.012, 0.886]
width_m = 0.24
height_m = 0.42

[[cab.mirror]]
look = "right_mirror"
centre_m = [1.34, 2.18, -3.87]
normal = [-0.590, -0.058, 0.806]
width_m = 0.24
height_m = 0.42
```

#### Fixtures and files without a drawing

For physics tests a file may omit all three drawing tables. Refuse a partial set. The fallback draws the
outline's box with the eye at the middle of its top face and no lamps. No cab means no mirrors. Both
shoulder looks remain available. A preset requiring a mirror still refuses this vehicle. <!-- T-2222 -->

| Fixture | What changes |
|---|---|
| `crates/sim-core/tests/vehicles/manual.toml` | Give it the sedan's drawing, lamps and cab. Keep its drivetrain and recorded inputs, including the centre look in `data/scenarios/manual-move-off.toml`. |
| `crates/sim-core/tests/vehicles/three-axle.toml` | Keep its own eye and fit the two side mirrors above. |
| `crates/sim-core/tests/drawn.rs:110` | Compare driving with and without the drawing under the same test preset that both can satisfy. |
| `crates/sim-server/tests/replay.rs:273` | Use that preset on both sides of the wide car's refusal, including the stronger engine control case. |
| `crates/sim-server/tests/axles.rs:160` | Use it on both sides of the truck's no-drawing case so the mismatch still tests the drawing. |

Keep the ordinary preset's refusal of an impossible group as a separate test. <!-- T-2222 -->

### What the physics library does, and what the design does about it

Read in `rapier3d-0.36.1`, `src/control/ray_cast_vehicle_controller.rs` (line numbers of that file):

| The library | The design |
|---|---|
| A controller takes any number of wheels on one body. | One controller a unit, one wheel for each end of each axle. |
| Each wheel's sideways impulse is worked out for that wheel alone, from the body's sideways speed at its contact (807 to 821, 597), so the wheels of one body together can ask for more than stops it. Measured at the ground (W1): a body on four wheels settles; on six it swings back once (6 % of a push of 0.5 m/s, 48 % of a push of 0.1 m/s); on eight it changes direction every tick for up to half a second; on ten or twelve it does not settle. | Each wheel's `side_friction_stiffness` is `min(1, 4 / N)` for the N wheels of the unit's axles that are down, so the unit as a whole asks for what four wheels ask for today. For the sedan it is 1, as at `crates/sim-core/src/vehicle/mod.rs:447`. Measured with it: six, eight and ten wheels settle as four do (at most 1 % of the push the other way, within 0.07 s); twelve swing once (1.6 %, and 12.7 % of the small push), so a unit has ten wheels at most. |
| A controller reads its unit's springs and works out its wheels' friction in one call (409), from the body's velocity as it is between the two; a joint acts later, in the world's step. A unit that carries a load on a hitch is out of balance at that moment, and its wheels push: a coupled pair creeps at 35 mm/s (a tractor unit with a laden semi-trailer) or 8 mm/s (the sedan with a caravan) for as long as it stands (H1). | While a unit is coupled, the simulation gives it the up-and-down force of its hitch before the call and works out its dampers itself (below, *Trailers*). A vehicle alone is not touched. |
| The spring's force is scaled by the body's mass (531), capped at `max_suspension_force` when applied (449), and the grip limit is taken from the force before the cap (643). | The cap of each wheel is what its unit carries: its weight plus the hitch load on it. For the sedan that is its weight, as at `crates/sim-core/src/vehicle/mod.rs:450`. |
| A wheel with an engine force gets that force and its brake is ignored (614, 615). | A wheel's engine force and brake are set by one rule with their directions (below, *Forces at the wheels*): a drive and a service or hand brake at one wheel are netted while the vehicle rolls with its gear and add when it rolls against it, the engine holding the vehicle back is given as a brake, and rolling resistance stays a brake that the library ignores while the wheel drives, as today. |
| The friction test weighs the forward impulse at half (603). | Kept, and stated as a limit: a wheel holds twice as much along as across. The weather's design (T-2158) reads it. |
| A wheel has no speed of its own. | The engine's speed is state of the drivetrain, tied to the vehicle's speed when the clutch is closed (below). Wheelspin is not modelled. |
| The sideways force acts near the height of the centre of mass (`roll_influence`, 155, private). | A tall vehicle cannot tip over. Stated as a limit; the truck's rules do not judge it. |
| A wheel's ray is cast with the filter the caller gives; the car excludes its own body (`crates/sim-core/src/vehicle/mod.rs:333`). | A unit's rays exclude every body of its combination, or a tractor's rear wheels would stand on its trailer. |

### Forces at the wheels

For each tick, in this order (the order of today, `crates/sim-core/src/vehicle/mod.rs:219` to `324`, with the drivetrain in the place of the
traction expression):

1. The drivetrain gives the vehicle one of two forces in a tick, each in newtons and never negative, and its view
   gives the **direction** d of the gear it is in: 1 for a forward gear or D, −1 for a reverse gear or R, 0 for
   neutral or P, where both forces are 0. The **drive force** D is there when the engine turns the wheels: it acts
   along the gear, d × D along the vehicle's forward axis, whichever way the vehicle rolls. The **holding force** H
   is there when the wheels turn the engine (the engine braking) or a stalled engine in gear holds them: it opposes
   the wheels' motion, whichever way they roll, and never pushes. Which of the two a tick has is said by the
   drivetrain from the way the torque passes through the clutch (*The drivetrain*), never worked out from a sign.
   `automatic_v0` gives the drive of today and no holding force.
2. Each is shared equally among the driven wheels that are on the ground this tick (all driven wheels, when none
   is); `automatic_v0` shares its drive among all its driven wheels, as today (`crates/sim-core/src/vehicle/mod.rs:301` to `304`).
3. The service brake's force is shared by `brake_share` and halved a wheel; the handbrake adds its force on the
   axles that have it; rolling resistance is the unit's weight times the coefficient, shared equally among the
   wheels; P adds its lock on the driven wheels, as today.
4. Each wheel is given an engine force and a brake by the one rule below. A brake is what the library takes it
   for: the largest impulse in the tick that may stop the wheel's forward motion, a force times the tick Δt of
   1/60 s; the library ignores it while the wheel has an engine force (its lines 614 and 615, above).
5. A trailer's wheels take the trailer's share of the service brake (below, *Trailers*).

For a wheel, f is its share of the drive, d × D shared as step 2 says (positive forwards, negative backwards, 0 on a
wheel that is not driven), h its share of the holding force (0 on a wheel that is not driven), s its service and
hand brake, r its rolling resistance and l its parking lock (step 3), all in newtons; v is the vehicle's forward
speed as the tick begins: the body's velocity along its forward axis as the last step left it, read before the
wheels act (`crates/sim-core/src/vehicle/mod.rs:226`; the step comes after them, `crates/sim-core/src/lib.rs:366` to `401`). The vehicle rolls
with its gear when v × d > 0 and against it when v × d < 0.

| Case | When | Engine force | Brake, an impulse a tick |
|---|---|---|---|
| A drive and no service or hand brake at the wheel, forwards or backwards, however the vehicle rolls | f ≠ 0, s = 0 | f | (s + r + l) × Δt, which the library ignores |
| A drive and a brake, the vehicle standing or rolling with its gear, the drive larger | f ≠ 0, s > 0, v × d ≥ 0, \|f\| > s | f − d × s | (r + l) × Δt, which the library ignores |
| A drive and a brake, the vehicle standing or rolling with its gear, the brake as large or larger | f ≠ 0, s > 0, v × d ≥ 0, \|f\| ≤ s | 0 | (s − \|f\| + r + l) × Δt |
| A drive and a brake, the vehicle rolling against its gear, the drive larger | f ≠ 0, s > 0, v × d < 0, \|f\| > s | f + d × s | (r + l) × Δt, which the library ignores |
| A drive and a brake, the vehicle rolling against its gear, the brake as large or larger | f ≠ 0, s > 0, v × d < 0, \|f\| ≤ s | 0 | (s + \|f\| + r + l) × Δt |
| No drive: coasting, the service brake, the handbrake, the engine holding back, the parking lock | f = 0 | 0 | (s + r + l + h) × Δt |

The handbrake's force is part of s on the axles that have it. In P, d is 0, so f is 0, and l is the unit's weight on
each driven wheel.

So a drive and a brake at one wheel are netted with their directions while the vehicle stands or rolls with its
gear (a reverse drive of 1,000 N against a service brake of 40 N leaves −960 N). When it rolls against its gear,
the drive and the brake both act against the motion, and they add: as an engine force along the gear while the
drive is the larger, and as a brake, which stops the wheel and no more, while the brake is as large or larger. A
vehicle rolling backwards at 1 m/s in a forward gear, with a drive of 1,000 N and a service brake of 1,000 N at a
wheel, is given no engine force there and a brake of 2,000 N × Δt, 33.3 N·s; with a service brake of 400 N, an
engine force of 1,400 N. The holding force and the service brake add. Rolling resistance is a brake that the library
does not apply to a wheel while it drives, as today: it is never taken off the drive. The sedan reaches the first
row and the last: a drive with no brake at the wheel, forwards and backwards (its pedal cuts its drive,
`crates/sim-core/src/vehicle/mod.rs:271`, and its handbrake is on its rear axle, which does not drive), and no drive (coasting, the service
brake, the handbrake, the parking lock), where its h is 0. In both the engine force is today's `direction ×
traction / driven_count` and the brake today's `(the axle's brake + rolling + lock) × DT` (`crates/sim-core/src/vehicle/mod.rs:313` to `321`): the
same expressions in the same order, with a zero added last in the last row, so its numbers do not change.

Checked against a drive along the gear and a brake that only opposes motion and holds a stand up to its force,
rolling resistance aside: the two rows with the brake as large or larger are exact when the vehicle rolls with its
gear or against it and when it stands, on the flat or on a slope either way, since they hold it whenever the true
brake would, and only then, and give the true forces when it would not. The two rows with the drive larger are
exact while the vehicle rolls and when it moves off from a speed of 0. In a tick in which the vehicle comes to a
stand, the one of the two it began the tick in is wrong for the rest of that tick by up to 2 × s, an impulse of at
most 2 × s × Δt: too much against the gear, too little with it, which only a pull back harder than |f| − s, as a
slope's, can cause. A vehicle at a stand can be such a case, since it need not read a speed of exactly 0: rounding
can leave a hair on the flat, and on a slope that falls toward its back it starts every tick at the speed the
slope's pull gave it in the last step. So a vehicle a hair backwards in a forward gear, with a drive of 1,000 N and
a brake of 400 N at a wheel, is given 1,400 N there for one tick and 600 N from the next, too much by 13.3 N·s
once; with every direction reversed, it is given an engine force of −1,400 N and then of −600 N. A stated limit: a
vehicle that truly stands with a drive larger than the brake at its driven wheels, on a slope whose pull lies
between their difference and their sum, does not stand. It changes between the two rows with the drive larger,
and its speed settles within 2 × S × Δt / m of rest, S being the brake at its driven wheels together and m its
mass: 10 mm/s for the van with 400 N at each of its two. No rule within what the library takes does better:
whether such a vehicle moves off or stands depends on what the step brings, the slope's pull and a trailer's,
which reach the body after the wheels act; a brake cannot move it off, and an engine force cannot hold it against
a pull not yet known. For the same reason every brake, with a drive or without, meets a slope's pull a step late:
a vehicle held on a slope creeps at about the speed the pull gives it in a step, g × the slope's sine × Δt (16 mm/s
on a slope of one in ten), and faster where not every wheel brakes. That is worked out from the tick's order,
not measured: no world of today has a slope. The task that adds slopes revisits both.

### The drivetrain

State of the simulation, in the snapshot, driven only by the tick's input:

- `ignition`: off or on.
- `engine`: stopped, turning on the starter (with the ticks it has turned), or running; and its speed.
- `preheat`: the ticks left until a diesel's wait lamp goes out.
- `gear`: neutral, a forward gear or a reverse gear; for the trucks also the range (low or high) and the split
  (low or high), each with the one the driver has chosen ahead.
- for an automated gearbox: the selector's position, the change in progress and how far the clutch is closed.

**The engine.** Its largest torque at each speed and its holding-back torque with the accelerator released are
tables in the file, read by straight lines between their points. Between them the accelerator mixes: `torque =
accelerator × full(speed) − (1 − accelerator) × holding(speed)`. Below the idle speed an idle governor adds torque
in proportion to the shortfall, up to a limit in the file; above the largest speed the torque is cut. While the
clutch slips or is open, the engine's own speed changes in a tick by `(torque − clutch torque) / inertia × Δt`.

**The clutch.** The pedal's travel (a new analog control, 0 released, 1 pressed) is mapped by the file's bite
range to how much torque the clutch can pass, from nothing to its largest. The gearbox's side of the clutch turns
at `v / r × i`. With the engine and the gearbox at different speeds the clutch **slips**: it passes that much
torque toward the slower side. When the two speeds meet and the torque to keep them together is within what it can
pass, it **holds**: the engine's speed is then set each tick from the body's forward speed, `ω = v / r × i`, and
the torque passed is the engine's. The force at the wheels is the torque passed times the size of the ratio and the
efficiency over the wheel's radius, `torque × |i| × η / r`. It is the **drive force** when the torque passes from
the engine to the wheels (a slipping clutch with the engine's side the faster one, or a held clutch with the
engine's torque positive), and the **holding force** when it passes from the wheels to the engine (a slipping
clutch with the engine's side the slower one, or a held clutch with the engine's torque negative). An engine that
is not running gives only the holding force, as *Stalling* says. The inertia of the engine is not added to the
vehicle's mass (a stated simplification).

**Units.** Torques (the engine's tables, the governor's limit, the clutch's largest) are in newton metres; the
engine's speed ω is in radians a second, and every engine speed the file gives (its tables, idle, stall, largest,
the starter's, a gear's window) is in revolutions a minute, `ω = rpm × 2π / 60`; the governor adds newton metres for
each radian a second short; the inertia is in kilogram square metres; the accelerator and the clutch pedal run from
0 to 1; v is the body's forward speed in metres a second, r the driven wheels' radius in metres, i the gear's ratio
times the final drive's (negative in a reverse gear) and η the efficiency, both plain numbers, and the two forces are in newtons;
the file's times (the starter's, the wait lamp's, a gear change's) are in seconds; Δt is the tick, 1/60 s. So a net
10 N·m on 1 kg·m² raises ω by 1/6 rad/s in a tick, and at 10 m/s on wheels of 0.5 m through a total ratio of 10 a
held engine turns at 200 rad/s.

**Stalling.** A running engine stops when its speed falls below the file's stall speed: the clutch let in with too
little accelerator, or the vehicle braked to a stand in gear. The ignition stays on, the lamps light, and a stalled
engine in gear holds the vehicle: its holding-back torque, as far as the clutch passes it, is the holding force,
whichever way the vehicle would roll. It is started again with the starter.

**The gear schemes**, each a value of `scheme` with its own keys:

| Scheme | The driver has | The gearbox does |
|---|---|---|
| `automatic_v0` | the selector P, R, N, D | The automatic of today: no gears and no engine speed in the forces; the drive force is the expression at `crates/sim-core/src/vehicle/mod.rs:264`, unchanged, and nothing while the engine is not running. |
| `manual` | a clutch pedal and a lever with slots: neutral, 1 to n, R | A slot is taken when the clutch is pressed past the bite, or when the engine's speed already fits the gear within the file's window; neutral is always taken; R only at a stand. A slot asked for that is not taken yet is taken as soon as that holds. |
| `sequential` | a lever that steps up and down, a clutch pedal for moving off | One gear a step; the file says whether a step needs the clutch. |
| `automated` | the selector R, N, D and steps up and down; no clutch pedal | The gearbox works its own clutch and lever: it lets the clutch in as the brake is released (the vehicle creeps), changes up and down at speeds the file gives by the accelerator's position, and takes the file's time for a change, with no drive in between. |
| `manual` with `range` | a switch on the lever | The slots are used twice. The range chosen ahead is taken as the lever passes neutral; low is refused above the file's speed. |
| `manual` with `splitter` | a second switch | Each gear has a low and a high half. The half chosen ahead is taken the next time the clutch is pressed. With both, four slots give sixteen gears: the owner's "odd and even gears". |

**From a keyboard and a gamepad** (the bindings are the game's, T-2149 and T-2150; these are the controls the
simulation takes):

| Control | Kind | Keyboard and gamepad | A wheel, pedals and a shifter (T-2152) |
|---|---|---|---|
| accelerator, brake | analog | as today | pedals |
| clutch | analog, new | a key or a trigger, moved at the game's rate | the pedal |
| lever | a level, new: no lever, neutral, a slot 1 to 8, R | not used | the shifter's slot, held as long as the lever is in it |
| gear up, gear down | presses, new | move the lever one slot (manual), one gear (sequential, automated in its manual mode) | paddles |
| P, R, N, D | presses, as today | as today | as bound |
| range, split | presses, new | switch the one chosen ahead | buttons on the lever |
| ignition | a press, new | on or off | as bound |
| starter | held, new | held to turn the engine | as bound |
| steering from a wheel | a flag in the input, new | off | on: the road wheels follow the wheel's angle by the vehicle's turns, without the keyboard's limit by speed (`crates/sim-core/src/vehicle/mod.rs:292` to `299`) |

A vehicle is drivable from a keyboard in every scheme. A player who does not want a clutch picks a variant without
one: that is what the owner's variants are for, and the simulation has no aid that works the clutch for the player.

**Starting the engine**, on the owner's words of 2026-12-06 ("a key pair for engine start. It should be realistic.
Don't forget about some indication"):

- The **ignition** is a press: off to on, on to off. Turning it on lights the warning lamps (battery, oil pressure,
  and the engine lamp as a bulb check) and, on a diesel, starts the wait lamp's time. Turning it off stops the
  engine.
- The **starter** is held. It turns the engine only with the ignition on, the engine stopped, and the vehicle's
  lock satisfied, which the file names: the selector in P or N (an automatic), the clutch pressed (a manual that
  has the lock), or the gearbox in neutral. Otherwise the press is refused with an event the game can show.
- The engine turns at the starter's speed and fires after the file's time, longer by the file's factor if a
  diesel's wait lamp was still lit. Let go before that, it stops. Once it runs, the battery and oil lamps go out
  and the rev counter rises to idle.
- A stalled engine is started the same way.
- **At the start of a drive** the engine is as the drive's configuration says: `running` or `off`. A recorded
  drive that does not say is `running`, so the drives recorded today do not change; the game's modes say `off`.

**What the instrument cluster is sent**: the engine's speed and its red line; the gear (the selector's letter, the
lever's slot, the automated gearbox's gear) and, for the trucks, the range and the split, each as taken and as
chosen ahead; the clutch's travel; the lamps: battery, oil, engine, wait, handbrake, and the ones of today
(`game/instruments.gd:1`). All of it is the simulation's state, so a replay shows the same lamps.

**The sedan's rev counter.** The automatic of today has no engine speed in its forces. It gets the ignition, the
starter and the lamps as every vehicle does, and no rev counter: a needle that is not the simulation's would be
decoration. It gets one with a geared automatic (out of scope above).

### The four vehicles, as targets

Grade C until the criterion that writes each file gives every number its source. No real make or model; the
plan's decision on names and shapes stays the owner's.

| | Small hatchback | Delivery van | Rigid truck | Tractor unit |
|---|---|---|---|---|
| Class | car | van | truck | tractor_unit |
| Length × width × height, m | 3.90 × 1.70 × 1.48 | 5.95 × 2.05 × 2.60 | 9.00 × 2.55 × 3.60 | 6.00 × 2.55 × 3.80 |
| Mass as driven, kg | 1,050 | 2,600 (3,500 allowed) | 9,000 (12,000 allowed) | 7,500 |
| Axles | 2, front driven | 2, rear driven | 2, rear driven on twin tyres | 2, rear driven on twin tyres |
| Wheelbase, m | 2.50 | 3.65 | 5.00 | 3.70 |
| Steering lock, turns lock to lock | 38°, 2.9 | 40°, 3.6 | 42°, 4.6 | 45°, 5.0 |
| Engine | petrol, 55 kW | diesel, 100 kW | diesel, 180 kW | diesel, 340 kW |
| Variants (the first is the default) | manual 5; automated 5 | manual 6; automated 6 | manual 6; range change 8 | range and splitter 16; automated 12 |
| Driver's view | Short cabin, nearer rear window | Higher eye, taller windscreen, closed rear | High forward seat, large windscreen, cargo behind | High cab, rear wall, view down both sides |
| Mirrors | Left, centre, right | Left and right | Left and right | Left and right |
| Tows | a light trailer | a light trailer, a caravan | a drawbar trailer | a semi-trailer |

What sets them apart for the driver: the hatchback is light and short and stalls easily; the van is long behind
its rear axle and has no centre mirror; the truck's front swings wide and its rear cuts in; the tractor unit is
short alone and long with its trailer, and is driven through sixteen gears.

### Trailers

A trailer is a unit with one axle group, a `[coupling]` and its own brakes and controls:

```toml
name = "Box semi-trailer"
class = "semi_trailer"
[body]                                # as a vehicle's, with nose_load_share in place of front_axle_load_share
[[axle]]                              # as a vehicle's; group = "rear"
[coupling]
kind = "fifth_wheel"                  # ball, drawbar or fifth_wheel
ahead_of_axles_m = 7.70               # from the middle of the axle group to the coupling
height_m = 1.15
max_angle_deg = 90.0                  # how far it can turn against the towing vehicle before the two meet
[brakes]
kind = "service"                      # none, overrun or service
max_force_n = 200000.0
[[control]]
kind = "supports"                     # coupling, supports, lift_axle or tipping_body
```

and a vehicle that can tow says where and what:

```toml
[[hitch]]
kind = "fifth_wheel"
behind_first_axle_m = 3.10
height_m = 1.15
max_trailer_mass_kg = 36000.0
max_nose_load_kg = 12000.0
```

- **Which vehicle tows which trailer** follows from the two files: the same kind of coupling, the trailer's mass
  and its nose load within the hitch's limits. There is no list kept by hand that could disagree with the files.
- **The joint.** A ball and a drawbar's eye hold the two points together and leave every turn free. A fifth wheel
  also keeps the two units from rolling against each other, and lets the trailer turn and pitch. Contacts between
  coupled units are off (the trailer's front lies over the tractor's frame); in their place the coupling's
  `max_angle_deg` is a stop of the joint, and reaching it is a fault of its own, since a trailer folded against
  its vehicle is what a learner must not do in reverse. Measured (H1 to H9): at one solver step a tick the joint
  holds the two points within 0.25 mm in every manoeuvre, braking in a curve included.
- **Standing still: what the simulation adds to the joint.** With the joint alone a coupled pair never stands (the
  table above). Two additions cure it, and both act only while a unit is coupled:
  1. *The hitch's force is given first.* Before a combination's wheels are worked out, the up-and-down part of the
     force its hitch carried in the tick before is given to both units at their hitch points, down on the one and
     up on the other, so that each unit's wheels meet a body in balance. After the step that force is brought up
     to date by what the joint added: the joint's own impulse of the step along its up-and-down row, which the
     library keeps after each step (`ImpulseJoint::impulses`, its second number, along the towing unit's up axis as
     the step began; the trailer receives minus it). Nothing else that touches the trailer is read as the hitch
     (H10: a trailer resting on a box). It is one number of state for a hitch, nothing while uncoupled, and starts
     at nothing when a trailer is coupled.
  2. *A coupled unit's dampers are the simulation's.* The library's dampers read the body's velocity at the start
     of the call and would take the force just given for a fall of the body (measured: the tractor unit then rides
     14 mm off and the pair still creeps at 0.5 mm/s). So a coupled unit's dampers are worked out by the
     simulation, from the velocities the last step left and before the hitch's force is given, with the file's two
     damper values, and the library's are set to nothing; uncoupling gives the library's back.

  Measured with both (H1, H2, H2c; run 12, and run 11 with the force brought up to date from the trailer's change
  of momentum, the same marks passed): the pair stands as a vehicle alone does (0.003 mm/s against 0.001), with the
  brake held too, and comes to rest from 80 km/h. Only the up-and-down part is given first: with the whole force
  (along and across the road too) the wheels answer the trailer's sideways push in the same tick, and the trailer
  then cuts a corner less than plain geometry, which no trailer does.
- **Stated limits of the two additions.** The joint's impulse is the step's whole impulse at one solver step a
  tick (`crates/sim-core/src/world.rs:21`); at more steps the library would keep the last one's only, so a change
  of that setting measures the hitch again. The solver makes the joint's row along the road orthogonal to its
  up-and-down row in its own measure of mass, so the row read misses a part of the hitch's up-and-down force: 3 to
  6 % of its force along the road, nothing at a stand. A unit that something touches while it stands (a cone, a
  parked car) creeps, whatever the hitch does, and so does a vehicle alone: the contact acts in the step, after its
  wheels' friction is worked out (H10: up to 5.4 mm/s for a tractor unit whose semi-trailer rests on a box, 1.7
  mm/s for the tractor unit alone on one). The friction
  limit of a coupled unit's wheel follows its spring, not spring and damper as for a vehicle alone (no difference
  in the braking distances measured: 41.208 m and 41.206 m from 80 km/h). The dampers take a wheel's contact from
  the tick before; on today's flat ground that is the point under its hard point.
- **How a trailer turns.** In a steady circle the hitch's angle is what geometry gives from the points the two
  units really turn about, to 0.15 degrees (H3). Those points are the library's tyres': a vehicle alone turns on a
  circle 3 % wider than its steering angle gives, and a semi-trailer's three axles, which cannot turn without
  scrubbing, push the tractor unit's rear axle outward by about 0.3 m. So the semi-trailer cuts a corner about a
  tenth more than plain geometry (50.4 degrees at the hitch where geometry gives 45.7, at 10 km/h with the road
  wheels at 20 degrees). It is kept and stated: a tyre with slip is out of scope. Backwards, the hitch's angle
  changes as geometry says within 15 % (the semi-trailer) and 2 % (the caravan) (H4).
- **A stated limit:** the fifth wheel's "no roll between the units" is exact on flat ground, which is every world
  of today (`crates/sim-core/src/world.rs:14`). On a slope across the combination it would add a false roll of
  about the pitch times the sine of half the angle between the units; the task that adds slopes revisits it.
- **Loads.** The nose load is the trailer's weight times `nose_load_share`. Coupled, it presses on the hitch: the
  vehicle's two groups carry its own weight and that load by the lever rule, and each wheel's spring is given the
  free length that puts the unit at its drawn height under the load it now carries, as a levelling suspension
  does. The lengths are set again when a trailer is coupled or uncoupled and when an axle is lifted or lowered,
  never during driving.
- **Brakes.** `service`: the trailer's wheels take the brake pedal's position times the trailer's own largest
  force. `overrun`: the same, a simplification of a brake worked by the trailer pushing on its coupling. `none`: a
  light trailer rolls and is braked by its vehicle. An uncoupled trailer holds itself.
- **Coupled or not is state.** A drive's configuration says how it starts: coupled, or the trailer standing at a
  place of its own (for an exercise in coupling).
- **A unit's own controls.** The simulation knows four kinds; a file declares the ones the unit has, and the game
  shows those and no others while the modifier key is held:

  | Kind | Input | What it does | Refused when |
  |---|---|---|---|
  | `coupling` | a press | couples when the hitch and the coupling are within the file's reach; uncouples | moving; uncoupling with the supports up |
  | `supports` | a press | lowers or raises the legs or the jockey wheel, over the file's time; lowered, they carry the nose | moving |
  | `lift_axle` | a press | lifts or lowers the liftable axles; the springs are set again | above the file's speed |
  | `tipping_body` | two held controls, up and down | moves the body's angle, which is drawn and judged (driving on with it raised) | never |

  A press acts on every unit of the combination that declares that kind. The modifier key is the game's: the
  simulation sees presses, recorded like any other, so a replay couples where the drive did. A vehicle's own
  liftable axle or tipping body uses the same kinds.
- **A stated limit:** the tipping body and a lifted axle do not move the centre of mass in this version.

### Rules by class

- **Limits.** The country's profile gives limits by class and with a trailer (D-0163, T-2111). A missing
  class table uses the car's limits. Each new limit is marked as a placeholder equal to the car's until
  the first country is chosen (D-0164). The lower of the road's and the class's limits applies. <!-- T-2214 -->

  ```toml
  # data/rules/countries/<country>.toml
  [class.truck]
  speed_kmh = { main = 50.0, side = 30.0, access = 30.0 }
  with_trailer_kmh = { main = 50.0, side = 30.0, access = 30.0 }
  ```

- **Six manoeuvres.** The preset keeps the six fields of `[observation]` as its required car table.
  These are the groups in `data/rules/presets/default.toml:36–43` (version 6), in the order of
  `Observation` in `crates/sim-core/src/rules.rs:161–172`. The default gives `van`, `truck` and
  `tractor_unit` separate complete tables, each as shown for the truck. Mark each table as a
  country-neutral placeholder. Only the mirror alternatives for moving off and reversing differ. <!-- T-2222 -->

  ```toml
  [observation]                         # car, unchanged placeholder
  moving_off = [["centre_mirror", "left_mirror", "right_mirror"], ["left_shoulder", "right_shoulder"]]
  reversing = [["centre_mirror"], ["left_shoulder", "right_shoulder"]]
  turning_left = [["left_mirror"]]
  turning_right = [["right_mirror"]]
  changing_lane_left = [["left_mirror"]]
  changing_lane_right = [["right_mirror"]]

  [observation.truck]                   # placeholder, also used in full for van and tractor_unit
  moving_off = [["left_mirror", "right_mirror"], ["left_shoulder", "right_shoulder"]]
  reversing = [["left_mirror", "right_mirror"], ["left_shoulder", "right_shoulder"]]
  turning_left = [["left_mirror"]]
  turning_right = [["right_mirror"]]
  changing_lane_left = [["left_mirror"]]
  changing_lane_right = [["right_mirror"]]
  ```

- **Which looks count.** Select the driven vehicle's class table. Only an absent table falls back to the
  whole car table. Reject any partial table. For each manoeuvre, every group needs one recent member.
  Intersect each group with the two shoulders and the `look` values of `[[cab.mirror]]`. Compute these groups
  on demand without caching them. Use the same result on the training ground and the streets. <!-- T-2222 -->
- **Impossible groups.** `Sim::new_on` and `State::check` share one configuration check for all six
  manoeuvres. If any group is empty before or after filtering, refuse setup or restoration. Name the preset, the
  vehicle class, the manoeuvre and the group. For example, a van missing its table falls back to the car's
  centre-only reversing group. With only side mirrors it cannot start under that preset. <!-- T-2222 -->
- **Explicit checks only** (D-0185). Keep the six `Look` values. Apply and record the incoming look
  unchanged, even if a client names an absent mirror. A held check updates its direction's memory each
  tick. One tick counts. A press that misses every tick earns nothing. No filtered group reads an absent
  mirror's memory, so that input earns nothing in live driving, scenarios or replays. `Ahead` earns
  nothing and clears no memory. <!-- T-2222 -->
- **Looking around.** The game offers the same explicit checks on keys, gamepad and future touch controls.
  Free looking, including looking straight back, sends `Ahead` unless the player makes an explicit check.
  The screen explains that looking around earns no check. The view, head movement, seat choice, mirror
  geometry, image age, visibility and detail never decide credit. <!-- T-2289 --> <!-- T-2290 -->
- **Timing and faults stay the same.** The default window is three seconds inclusive. A look at tick 100
  counts at 280 and expires at 281. Judge moving off and reversing at the first roll, confirmed after
  more than 0.3 m. Looking later is too late. Keep the exemption for subsequent forward starts in traffic.
  The first departure and starts from bays still need checks. Reversing faults stay red and the other
  observation faults yellow. <!-- T-2222 -->
- **Turns and lane changes.** Keep the exercise's turn requirements and test at the start of the turn,
  or at junction entry for a street turn. A forward change into a lane going the same way accepts a
  recent check at first line contact or when the middle crosses. Preserve the line tolerance, the
  exclusions for junctions and opposing lanes, and the indicator rules. <!-- T-2222 -->
- **Assessed towing requires a separate amendment** (D-0185). With towing, an obstructed centre mirror
  requires usable side-mirror checks. Keep the shoulder check. Refuse an assessed exercise if the
  combination cannot provide its required views. Specify the combination's usable views and groups before
  offering scored towing. The simulation decides from the combination, independently of the picture. <!-- T-2214 -->
- **Every unit's outline is judged.** Each fault that reads the outline (`crates/sim-core/src/street.rs:295` to
  `428`, and the exercises' lines, cones, kerbs and bays) reads the corners of every unit. A unit's corners are
  measured against the lanes around that unit's own middle. A line crossed by the vehicle and then by its trailer
  in one movement is one crossing and one fault, as two corners of one car are today.
- **The other drivers see every unit.** They are given the outlines of all units where they are given the car's
  (`crates/sim-core/src/lib.rs:379`), and a contact with any unit is the fault of today.
- **Which vehicle a mode offers** is data in the modes' description, which the menu's task creates (T-2149): for
  each mode the classes it admits and whether it takes a trailer. The data follows evidence, never a guess: a
  vehicle, alone or with a trailer, is offered in a mode only when a recorded drive of that mode by it raises no
  fault, and that drive is kept with the recorded drives; a test compares what the catalogue offers with the
  drives that exist.
- **What today's worlds can take** (the second measurement: outlines at walking pace, wheels that do not slip, all
  62 paths through the district's junctions). The hatchback, the van, the tractor unit alone and the sedan with a
  caravan take every path with no fault of their outline. The rigid truck takes 61 of them, 33 only by crossing a
  broken line with a corner, and the tractor unit with a semi-trailer 56, 34 of them so; both take the ten paths
  of the district's route. That is a sieve and not the evidence the rule asks for: the search does not see the
  judge's other faults (more than 10 m against the direction of a lane, `crates/sim-core/src/street.rs:481`; the
  wrong lane for a turn, `crates/sim-core/src/street.rs:574`), the ways it found put the long vehicles up to 3.5 m
  to the side of their lane, and the simulated semi-trailer cuts in a tenth more than its geometry. So: free
  driving in the district does not offer the rigid truck or the semi-trailer until the district has corners they
  can take, which is a change to the district and a task of its own; the district's route offers each of them
  only with its recorded drive. The training ground's exercises are laid out for a car (bays of 2.85 by 5.35 m,
  cones 12 m apart, `data/exercises/`); free driving on the training ground takes every vehicle and trailer, and
  exercises laid out for a truck or a trailer are a task of their own.

### The catalogue

One function in `sim-server` reads the three folders and gives the menu what it shows: the vehicles with their
variants; for each vehicle, the trailers that fit it; for each mode, the classes it admits and whether it takes a
trailer. The menu's step that picks a trailer is shown only when the mode takes one and at least one fits the
vehicle picked. A file that fails its check is left out and named in the game's log; it never stops the menu.
What a mode offers follows *Rules by class*: a test compares it with the recorded drives that exist.

### What the game is sent

- At the start, `Welcome` gives each unit's parts and roles, axles with their positions, tracks, wheel sizes
  and single or twin tyres, and lamps. It gives the variant key, scheme, gear count, idle speed, red line
  and steering wheel turns.
- `Welcome.vehicle` carries the driven vehicle's class and one placed eye in `VehicleInfo`. Its cabin
  description gives the checked mirrors, seat limits, parts with roles and insets, panel and steering wheel.
  Positions are in the model frame. The server sends metres and converts degrees to radians. The bridge's
  `driver_eye()` reads that same eye. A new drawing replaces the old model and its mirror views, freeing
  their resources. A name change alone keeps them. <!-- T-2259 --> <!-- T-2260 -->
- The welcome also carries the effective groups of logical looks for each manoeuvre, selected by the
  simulation. The game formats them for the fault list. For example, reversing calls for the centre mirror
  in the sedan and either side mirror in the van. Both need a shoulder check. <!-- T-2261 -->
- Each `StateUpdate` carries the applied look, switches, nearby traffic, each unit's pose and wheels, the
  drivetrain state the instruments read and the trailer's coupling, supports, lifted axle and body angle.
  No update repeats the cabin or observation tables. Camera motion and drawing settings stay in the game.
- New events: a gear taken or refused, the engine started or stalled, the starter refused, coupled, uncoupled, a
  unit's control refused.

#### Recording compatibility

The client builds from one welcome. Before replacing a drive from a replay or checkpoint, `Host::same_setup`
compares the recorded vehicle description with that welcome, ignoring the name. Keep the build, exercise,
full rules preset and world checks. Refuse changes to the drawing, including the bonnet, eye, interior,
seat limits and mirror arrangement. A new interior therefore invalidates older recordings of that vehicle.
Local seat position, camera field, view and mirror detail are outside the comparison. <!-- T-2260 -->

**Class refusal requires a reviewed technical decision and an amendment to rule 5 before T-2259.** The proposed
comparison includes the vehicle class even when the drawing matches, since the class selects the checks.
Name a class or mirror mismatch explicitly. Keep “other dimensions” for drawing mismatches, including
those accompanied by a class change. Refusal leaves the current drive intact. Other vehicle values, such
as engine power, still restore from the recording.

Take the next free version at each change of a serialised layout. Check the numbers again at implementation.
The starting versions below are those of the drawing in T-2209. <!-- T-2259 -->

| Format | Starting version | When it changes |
|---|---|---|
| Protocol | 13 | Each change to the welcome, including class and mirrors, the interior and the effective groups. |
| Snapshot | 11 | Each change to the saved cab or the preset's stored class tables. |
| Default preset | 6 | Adding the class tables or changing any value. |
| Replay | 6 | A change to its own layout, including recorded inputs. |
| Checkpoint | 3 | A change to its own layout, including held inputs. |

Replays and checkpoints embed snapshot bytes. A new snapshot layout alone leaves both outer versions
unchanged. Refuse incompatible files without migration. Keep the scenario files and their input defaults.
<!-- T-2259 -->

### The two measurements

Both were asked for by the task and run on a copy of the game's code outside its folder, with pass marks written
before either program was compiled. No mark was changed afterwards, and a mark that proved badly chosen is said so
beside its result. The questions, the marks, the programs as run, every run's output and the results are kept in
`project/reviews/T-2151/measurements/` (start at its `README.md`).

- **Does a hitch hold at one solver step a tick?** Two combinations (a tractor unit with a laden semi-trailer of
  32.5 t; the sedan with a caravan), eleven manoeuvres. The joint holds the hitch; the pair does not stand still.
  The library's warm start for joints and more of the solver's work change nothing, and more steps a tick is the
  false velocity `crates/sim-core/src/world.rs:18` to `21` already avoids. With the two additions of *Trailers*,
  64 of 71 marks pass. The seven that do not are marks badly chosen, none a fault of the hitch: one manoeuvre's
  window (its replacement, written before it was run, passes), the steady circle compared with wheels that do not
  slip (two), and the sideways push measured at the height where the body's roll shows (four). What it changed
  here: the two additions; the wheels' sideways share as measured at the ground and the limit of ten wheels; the
  statement that how far a trailer cuts in is the tyres'; the tests of the criterion *A trailer on a hitch*. After
  the design's first review, two manoeuvres more, written before they were run: H10, a trailer resting on a fixed
  box, where the hitch's force brought up to date from the trailer's change of momentum took the box's force for
  the hitch's, so the design reads the joint's own impulse (run 12 passes the same 64 marks); and H11, the cost of
  an axle (*Performance notes*).
- **Can a long vehicle drive the present district without faults of its outline?** Seven vehicles, 62 paths, the
  judge's own two outline tests, calibrated on the twelve recorded drives of the district (the same faults at the
  same ticks, and no other). The result is under *Rules by class*. What it changed here: a mode offers a vehicle
  by a recorded drive and not by its class alone; no free driving in the district for the two long vehicles; the
  two tasks named there.

### Alternatives rejected

- **A slip-based tyre and wheels with their own speed**, so the clutch works against a real wheel: the honest
  model, and a different vehicle controller. It would move every recorded drive and is a project of its own.
- **Trailers as Rapier multibody links** instead of a joint between two bodies: the vehicle controller changes
  its body's velocity directly, which a multibody link does not take.
- **The simulation's own copy of the library's vehicle controller** (823 lines, Apache-2.0) with its two stages
  apart, so that the hitch's force is given between them and the dampers stay the library's: one form of dampers
  in place of two, at the price of owning the library's vehicle code. Not measured. It is the way to go if the
  two forms of dampers ever show in a drive.
- **The hitch's standing load from the units' statics**, given first in place of the force of the tick before:
  measured, and the same in every manoeuvre to the third figure. It needs the statics worked out again at every
  change of the load on the hitch (an axle lifted, a slope), and an error of 1 % is a creep of 0.35 mm/s; the
  force of the tick before follows by itself.
- **The hitch's whole force given first**, along and across the road too: measured; the pair stands, and the
  trailer then cuts a corner less than geometry (41.0 degrees where geometry gives 45.7).
- **The hitch's force brought up to date from the trailer's change of momentum**, less gravity (run 11's form):
  it reads anything that touches the trailer in the step as the hitch. Measured (H10): with the trailer resting on
  a box, the force given first holds the box's force too, and the joint takes it back in every step.
- **More solver steps a tick for a world that holds a trailer**: measured; a vehicle alone then moves at 61 mm/s
  while standing.
- **An aid that works the clutch**: it would be a setting that changes a drive's result. The owner's variants
  already give the choice (a variant without a clutch).
- **A list of which vehicle tows which trailer**: a second place to keep in step with the files.
- **Hand-made 3D models for the four vehicles now**: each needs an artist's work or a licence, heavy files in
  the repository (Git LFS is not set up, the plan's note 5) and a second source for where the wheels and the
  corners are. Shapes from the file keep the picture and the simulation in one place and make a new vehicle a
  file; a model for the look can be added on top later.
- **A rev counter for the automatic of today** computed from speed: a needle the simulation does not own.

## Acceptance criteria

Each is one working session. A criterion that changes the simulation carries the sedan's bar: every recorded drive
gives the same path and the same faults as its baseline, with the compare's output as evidence. The baseline is
`project/reviews/T-2151/baseline/` (its README has the two commands), which holds the 27 drives of 2026-12-06; a
drive added since is captured with its command from the code as it is right before the first change (*The sedan*).

**AC15 (T-2222) requires the unit description (T-2203), the cabin contract (T-2258) and the checked mirrors
(T-2259).** Compare all six [manoeuvres](#rules-by-class) with the car preset, exercise whole-table
fallback and reject partial tables. Drive the three-axle truck and copies classed as van and tractor unit.
Record clean starts and reverses with either side mirror and either shoulder, then faults when either group
is missed. Prove refusal of impossible groups at setup and restore, and zero credit for an absent mirror
sent directly. Retain the 180/181-tick boundary, late reverse, turn, both lane-change windows and the
[no-drawing cases](#fixtures-and-files-without-a-drawing).

**AC9 (T-2210) requires the gearboxes (T-2208), drawing (T-2209), class checks (T-2222), checked mirrors
(T-2259) and interior (T-2260).** Each of the four files must supply a complete graded [cab](#the-drivers-cabin)
with its own eye and window openings. Check the descriptions and their sources across variants. Require three
mirrors on the hatchback and only left and right on the van, rigid truck and tractor unit. The fault list must
explain the selected groups (T-2261) before the van is offered. Pictures follow separately in T-2291.

- [x] **The input takes its new controls:** `Input`, a scenario's entry and the protocol's input frame gain the <!-- T-2202 -->
  clutch, the lever's level, gear up and down, range, split, the ignition, the held starter, the flag for steering
  from a wheel, and the units' controls (coupling, supports, lift axle, tipping up and down), each with a default
  that is the input of today; nothing reads them yet. The snapshot's, the replay's and the protocol's versions go
  up. Evidence: a test that every new press has its own bit and name; the baseline compare; the game's checks
  without a screen.
- [x] **A unit is described by its file:** the description of *The description of a unit* is parsed and checked <!-- T-2203 -->
  (axles, groups, shapes, class, variants, hitch and coupling); the vehicle module, the view, the protocol and the
  drawing of wheels take any number of wheels; each wheel's sideways share is as *What the physics library does*
  says; the sedan's file is written in the new shape. Evidence: a test that adds a three-axle vehicle file and
  drives it with no change to the code; W1 as a test taken at the ground (units on six, eight and ten wheels
  pushed sideways to 0.5 and to 0.1 m/s: at most 2 % of the push the other way, and below 1 % of it within a
  tenth of a second); refusals named by value; a test that the sedan with its ball and the caravan with its
  coupling, as measured, are accepted; the baseline compare.
- [x] **The drivetrain is state, with a manual gearbox:** ignition, engine, clutch and gearbox as *The <!-- T-2204 -->
  drivetrain* says, in a module that knows no physics type; the `manual` scheme; stalling; each wheel's engine
  force and brake as the table of *Forces at the wheels* says; `automatic_v0` gives the force of today; a drive's
  configuration says whether the engine runs at the start. Evidence: recorded drives of a vehicle with a manual
  gearbox (moving off; a stall with the clutch let in too fast; up through every gear and down again; braking to a
  stand in gear), a restored snapshot that continues the same in each; a test of each row of the table, forwards
  and mirrored (among them: a reverse drive of 1,000 N against a service brake of 40 N gives −960 N; a vehicle
  rolling backwards at 1 m/s in a forward gear with a drive of 1,000 N and a service brake of 1,000 N at a wheel
  is given no engine force and a brake of 2,000 N × Δt; a vehicle a hair backwards in a forward gear with a drive
  of 1,000 N and a brake of 400 N at a wheel moves off, given 1,400 N for one tick and 600 N from the next, and all
  of it reversed moves off backwards; the holding force and the service brake add; a stalled engine in gear holds
  a vehicle that would roll either way and never pushes it; the sedan's two rows give today's values to the bit);
  tests of the engine's arithmetic (a net 10 N·m on 1 kg·m² raises its speed by 1/6 rad/s in a tick; at 10 m/s on
  wheels of 0.5 m through a total ratio of 10 a held engine turns at 200 rad/s); the baseline compare.
- [x] **The engine is started with a key:** the ignition, the starter, the three locks, a diesel's wait lamp, the <!-- T-2205 -->
  lamps as state and in the protocol; the game's modes start with the engine off, with keys bound and shown in
  the game's help. Evidence: recorded drives (a start; a start refused in gear; a diesel started before and after
  its lamp went out; a stall and a new start); the game's check without a screen; the baseline compare.
- [ ] **The instrument cluster shows the drivetrain:** the rev counter with its red line, the gear, the range and <!-- T-2206 -->
  the split as taken and as chosen ahead, and the lamps, drawn from the simulation's state only; none for the
  automatic of today. Evidence: the game's check without a screen for each scheme; pictures.
- [ ] **Sequential and automated gearboxes:** the two schemes as the table says. Evidence: recorded drives (the <!-- T-2207 -->
  automated gearbox creeps, changes up under the accelerator and down under the brake, and stands in D without
  stalling; a sequential lever through its gears); the baseline compare.
- [ ] **Range change and splitter:** the two switches as the table says, chosen ahead and taken at their moments. <!-- T-2208 -->
  Evidence: a recorded drive through all sixteen gears; a low range refused at speed; the baseline compare.
- [x] **The game draws a vehicle from its description:** the driven vehicle's parts, its axles with single or twin tyres <!-- T-2209 -->
  and its lamps, from what the simulation sends; no shape of a vehicle is in the game's scripts. A trailer is
  drawn by its own criterion, after the trailers (D-0190). Evidence: the game's check without a screen with a
  three-axle file; pictures.
- [ ] **The four vehicles:** the files of the hatchback, the van, the rigid truck and the tractor unit with their <!-- T-2210 -->
  variants, every number with its source and grade. Evidence: a recorded drive of each on the training ground;
  the files' checks; the district measurement's rows repeated for the files' own numbers; for each mode of the
  district that offers a vehicle, its recorded drive of that mode with no fault.
- [ ] **A trailer on a hitch:** the configuration takes a trailer; the joint, the hitch's force given first and a <!-- T-2211 -->
  coupled unit's own dampers, the loads and the springs' lengths, the rays that leave the combination out, the
  trailer's brakes and the stop at `max_angle_deg`, as *Trailers* says; a restored state is checked for every
  unit, wheel and joint and for the hitch's force. Evidence: the measurement's manoeuvres as tests with their
  marks, on the files' numbers, for a tractor unit with a semi-trailer and a car with a caravan: H1, H2, H2b (the
  caravan), H2c (the semi-trailer), H5, H6, H7 and H9 as written; H3 against geometry from where each unit really
  turns (0.5 degrees); H4 with 0.2 for the semi-trailer (measured 0.146) and 0.15 for the caravan; H10 as written
  (a trailer resting on a fixed box: the joint's own up-and-down impulse at most 0.05 of the box's); a pair
  standing for a minute, with the brake held and released, moves less than 1 mm; the baseline compare.
- [ ] **Coupling, supports, a lifted axle, a tipping body:** the four kinds of a unit's own control with their <!-- T-2212 -->
  refusals, as state. Evidence: recorded drives (uncouple, drive away, come back, couple; an axle lifted and
  lowered; a body raised and lowered), a restored snapshot in the middle of each.
- [ ] **The trailers:** the files of a light trailer, a caravan, a drawbar trailer with its axles in the middle, <!-- T-2213 -->
  a box semi-trailer and a tipping semi-trailer, every number with its source and grade. Evidence: the files'
  checks; a recorded drive of each behind a vehicle that tows it.
- [ ] **The game draws a trailer:** a trailer's file gives its parts and its lamps as a vehicle's file does; the <!-- T-2329 -->
  simulation sends each unit at the start and each unit's place and turn in every update; the game builds a
  trailer's model from what it is sent and moves it with its joint; no shape of a trailer is in the game's scripts
  (D-0190). Evidence: the game's check without a screen with a trailer's file; pictures of a car with a caravan and
  of a tractor unit with a semi-trailer.
- [ ] **Rules by class, and every unit judged:** the profile's limits by class and with a trailer, each marked as <!-- T-2214 -->
  a placeholder; every unit's outline judged and seen by the other drivers; the fault at the joint's stop.
  Evidence: tests of each limit with a class that differs; a recorded drive where the trailer alone crosses a
  line; the other drivers' tests of today with a trailer behind the car.
- [ ] **The catalogue, and the menu's trailer step:** the function of *The catalogue*; what each mode admits and <!-- T-2215 -->
  whether it takes a trailer, in the modes' description; the menu lists variants, and the start message carries the
  variant's key (D-0190); the menu shows the trailer step only where one fits. Evidence: a test with a folder of files, one of them broken; a test that what the catalogue
  offers in each mode is what has a recorded drive with no fault; the game's check without a screen.
- [x] **The looks a class must take:** the preset's looks by class, each table whole and marked as a placeholder, <!-- T-2222 -->
  read by the class of the vehicle that is driven; the default preset's tables for the van, the truck and the
  tractor unit; a drive refused when it is set up if a group of its class's looks holds no look its vehicle has;
  all as *Rules by class* says. It is built before the four vehicles, whose drives need it. Evidence: a test that
  under the default preset a drive of a vehicle with no centre mirror is set up, and that it moves off and
  reverses with no observation fault after a look in a side mirror and a look over a shoulder; a test that a
  preset whose reversing for the van holds a group of the centre mirror alone is refused, by a message that names
  the preset, the class, the manoeuvre and the group; a test that the car's looks are those of today; the
  baseline compare.

## Performance notes

- **The cabin** adds at most 32 interior parts and three mirrors to the description. Build them only when
  the drawing changes. Reuse the same road users in each view. Each live mirror can cost another render
  of the visible world. Measure frame cost, delay to the first fresh image and image age at each detail
  level before claiming phone support. <!-- T-2288 --> <!-- T-2292 -->
- **The description** travels once per welcome and is saved in each snapshot. A recording takes a
  snapshot at the start and every 300 ticks. Remeasure the sedan's 434-byte `VehicleInfo` and 94-byte snapshot
  difference in `crates/sim-server/src/convert.rs:658` and `crates/sim-core/tests/drawn.rs:141`.
  Report the largest description, key-frame growth and how much history fits in the recorder's 32 MiB
  budget after each change. <!-- T-2259 --> <!-- T-2260 -->
- **Observation** costs a scan of the requested groups and their alternatives. The default has six
  manoeuvres, at most two groups each and at most three alternatives per group. No tick reads the
  cabin geometry, builds a mirror view or sends the static description. <!-- T-2222 -->

Measured (H8: a release build on the owner's laptop, with other work running beside it, eleven runs): a tick of
the tractor unit alone costs 1.40 to 1.48 microseconds and with its semi-trailer 2.53 to 2.84; the sedan alone 1.28
to 1.35 and with a caravan 1.96 to 2.24. A trailer adds less than its towing vehicle costs (0.51 to 0.95 of it);
the two additions for a coupled unit are about 0.2 microseconds of that. A tick lasts 16,667 microseconds, so the
vehicle is not where the time goes. The state of the physics and the wheels: the sedan alone 1,903 bytes and with
a caravan 3,291; the tractor unit alone 2,095 and with a three-axle semi-trailer 4,275; the hitch's force adds
four.

What an axle costs (H11: the same program, build and machine as H8, runs 12 and 13 on 2026-12-07; one unit of
24,000 kg on one steered axle and one to four more, otherwise alike, each timed five times): one more axle adds
0.15 microseconds a tick by least squares (0.136 to 0.161 between two counts of axles) and 396 bytes to the state,
exactly. Two axles cost 1.29 to 1.31 microseconds a tick and five 1.75 to 1.76, a third more.

- **A tick's input** grows by the clutch (one to three bytes), the lever (one), the starter, the tipping body's two
  controls and the flag for steering from a wheel (one each), and the presses, which take one to three bytes where
  today's take one or two: six bytes at rest and at most ten, on the eight of today at rest
  (`an_input_takes_14_bytes_at_rest_and_18_with_only_the_new_controls_at_their_widest`), 60 times a second. Ten
  minutes of driving add 216 to 360 kB to a replay before its key frames.
- **A key frame** is a whole snapshot every 300 ticks (`crates/sim-core/src/replay.rs:16`), so the state's growth
  is the replay's: a trailer adds 1.4 to 2.2 kB to each key frame, which over ten minutes of driving is 170 to
  260 kB, and an axle 396 bytes, 48 kB over ten minutes.
- **The drivetrain** is a handful of arithmetic a tick and two table lookups; it is not measured apart.
- **The honest limits:** a unit with more than ten wheels is outside what W1 measured as settling, even with the
  shares (twelve swing once); one trailer, not two; the cost was measured with other work running on the machine,
  and its slowest run is 17 times under the mark set for it (50 microseconds).

## Authorization notes

One player, one machine: no account, no network beyond the socket between the game and its own server
(`crates/sim-server/src/tcp.rs`), no personal data. What crosses into the simulation is files and saved states:

- A vehicle's, a trailer's or a mode's file is data. It is checked whole before use and refused by the name of its
  first wrong value. Nothing in it is run, and it names no other file: the parts to draw are shapes given in the
  file, not models loaded from a path.
- A restored snapshot is checked against its own description as today (`crates/sim-core/src/vehicle/mod.rs:136`),
  now for every unit, wheel and joint and for the drivetrain: every value finite, the gear one the gearbox has,
  the engine's speed within its limits. A restored drivetrain must satisfy the documented invariants for its saved
  vehicle description. Construction and reset satisfy those invariants. Given valid step arguments, every drivetrain
  step from an admitted state completes without panic, produces finite valid outputs and leaves a state satisfying
  the same invariants. Admission does not certify that a particular input history exists.
- A catalogue built from a folder never fails the menu on one bad file.
- Check the cabin and its counts before the game builds any objects. It supplies no asset paths, textures
  or scripts. Validate the preset and possible looks again on restore before accepting the drive. <!-- T-2222 -->
- Only the recorded logical look can earn observation credit. Raw pointer, stick and head movements for
  looking around stay local and out of recordings. A player can declare a check without studying the
  picture. The simulation makes no claim about what the player saw. <!-- T-2290 -->

## Boundaries note

- **Cabin and checks.** In `sim-core`, `vehicle` owns the cab schema, validation and available looks.
  It uses `drawn.rs` for placement. That leaf takes plain numbers and knows nothing of vehicle state,
  rules or the game. `rules.rs` owns the preset tables without importing `VehicleClass`. At the
  configuration boundary, select by class and filter by available looks for both `judge` and `street`.
  A replacement must produce the same placed description, groups and refusals. <!-- T-2222 -->
- **From the simulation to the seat.** `sim-protocol` owns the plain `VehicleInfo` and `CabInfo` in
  `Welcome`. `sim-server` converts the description, checks compatibility and records applied input.
  A `godot-bridge` submodule exposes the checked values read-only. The game builds the interior, projects
  the mirrors and explains the groups. Any replacement must take the same welcome and send only the
  existing logical looks, leaving verdicts to the simulation (D-0185). <!-- T-2259 --> <!-- T-2260 --> <!-- T-2261 -->
- **Owns:** in `sim-core`, `vehicle/` (a unit: body, axles, wheels, springs, steering, brakes, shapes, outline)
  with `vehicle/params` (the description, its variants and checks); a new `drivetrain/` (ignition, starter,
  engine, clutch, gearbox schemes), which takes the tick's input and the vehicle's forward speed and gives a
  drive force or a holding force, events and a view, and knows no physics type; a new `combination/` (the joint, coupled or not, the
  hitch's force given first and a coupled unit's dampers, the loads between units, the units' own controls). In `sim-server`, the catalogue. In the game, the vehicle's model
  built from what it is sent, and the instrument cluster.
- **Consumes:** `Input` (widened here, once); Rapier's world, ray-cast vehicle controller and impulse joints,
  pinned at `=0.36.1`; the rules preset and the profile, read by class; the modes' description (the menu's).
- **What another implementation must provide:** for another physics library, a body's pose and velocity, wheels
  that take a drive force, a brake and a steering angle each tick, rays that can leave bodies out, and a joint
  with locked directions and a stop, and, where it works out its wheels' friction before its joints act, a place
  between a unit's springs and its wheels' friction to give the hitch's force (the two additions of *Trailers* are
  this library's form of it); the drivetrain does not change. For another drivetrain, a drive force or a holding
  force from its state, the input and the speed, a state that serialises, and the view the instruments read.
- **Data that would have to migrate:** the vehicle files (the sedan's is written once in the new shape). No saved
  state migrates: snapshots and replays belong to the build that wrote them. Scenario files gain keys whose
  defaults are today's.
- **Blast radius:** in `sim-core` the vehicle module, the tick (`crates/sim-core/src/lib.rs:341`), what the fault engine and the
  other drivers are given of the vehicle, and the snapshot's checks; `sim-protocol`; in `sim-server` the
  conversion, the scenarios and the catalogue; `godot-bridge`; the game's scripts for the car and the instruments.
  Specs that read this one: the menu's (T-2148), the controllers' (T-2152), the packs' (T-2110), the weather's
  (T-2157).
- **Decisions that fixed the seam:** D-0163 (a country or a city is data), D-0164 (the first country is not
  chosen), D-0170 and decision 0171 of the AwsmDB repository (the order of the work).

## Verification

The recorded drives are the tests: every criterion that changes the simulation names the drives it adds, and all
of them, with those of today, run without a screen (`sim-headless <scenario> --check`). The two measurements are
kept with their programs, their pass marks and their output under `project/reviews/T-2151/measurements/`.
Each criterion's task brings the vehicle's page, `docs/driving-simulator/sim-vehicles/README.md`, up to what it
built; this spec stays the design.
