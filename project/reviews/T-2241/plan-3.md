# Plan 3 of T-2241: how a wheel meets a kerb (its edge, its face and narrow strips): the design

Planner: Claude Fable 5.2, 2026-12-09, after the review of plan 2 (`project/reviews/T-2241/plan-2.answer.json`,
verdict revise). This is the whole plan, not a patch; section 14 says what changed since round 2. Every fact below
was read in this session and is given as file:line. A figure I worked out myself is marked "calc."; it is a claim
until the build measures it. The task: [T-2241](http://127.0.0.1:4400/t/T-2241).

Paths. Repository paths are from the repository's root. `<copy>` is `measure/` in the lane's scratch directory: the
frozen copy of the game that the measurements run on. The copy and the live code are not the same (2.5), so a line
number says which it means: `<copy>/…` for the copy, the repository path for the live file. Short names, all in the
cargo registry of the pinned library (`<copy>/Cargo.toml:29` pins `rapier3d = "=0.36.1"` with
`enhanced-determinism` and `serde-serialize`; `<copy>/Cargo.lock:457-458` has parry3d 0.31.1):
"controller" is `rapier3d-0.36.1/src/control/ray_cast_vehicle_controller.rs`, "queries" is
`rapier3d-0.36.1/src/pipeline/query_pipeline.rs`, "rigid_body.rs" is `rapier3d-0.36.1/src/dynamics/rigid_body.rs`,
"cast over many" is `parry3d-0.31.1/src/query/shape_cast/shape_cast_composite_shape_shape.rs`.
"copy mod.rs" is `<copy>/crates/sim-core/src/vehicle/mod.rs`; "live mod.rs" is
`driving-simulator/crates/sim-core/src/vehicle/mod.rs`.

## 0. Is the task still worth doing as written?

**Still needed, as written. Nothing of it is delivered, and no decision or spec amendment overtakes it.**

- The wheel is still one ray with no shape. Live mod.rs `:112-124` adds each wheel to the library's ray-cast
  controller, and `:345-352` runs it with a query that leaves out only the car's own body (copy mod.rs `:108-120`,
  `:328-335`).
- No design text exists: a glob for `project/specs/SPEC-sim-*.md` returns only `SPEC-sim-vehicles.md` (run again
  in this round). `project/reviews/T-2241/` holds plans 1 and 2, each with its context, the reviewer's answer and
  log; nothing of the design.
- The city plan still gives the choice as provisional and hands its review to this task
  (`driving-simulator/city-plan.md:175-183`).
- The tasks that wait on it are filed and not started: T-2242 depends on T-2241 (`project/tasks/T-2242.md:6`,
  `:13-14`); T-2243 and T-2185 are todo (`project/tasks/T-2243.md:6`, `project/tasks/T-2185.md:6`). The roads'
  design, T-2234, is todo too (`project/tasks/T-2234.md:6`).
- T-2203 is in progress (`project/tasks/T-2203.md:6`) and has changed the live vehicle module since plan 1 (2.5).
  It changed how the wheels are built from the description, not how a wheel meets the ground: `update` has the
  same statements in both (copy mod.rs `:328-344`, live mod.rs `:345-361`).

One thing the plan adds to the task's three options, as the brief allows: a fourth, which the library's own
arithmetic shows (section 3, W2n). The task's text is not amended by it.

## 1. What this task makes, and what it does not

It makes two things and changes no file of the game:

1. `project/specs/SPEC-sim-kerbs.md`, a **draft** spec, started with
   `track specs new sim-kerbs --title "How a wheel meets a kerb: its edge, its face and narrow strips" --parent T-2233 --area sim-vehicles --priority p2`.
   I keep the brief's slug, title and home: the design is one capability of the vehicle module, and neither `docs/`
   nor the live SPEC-sim-vehicles may hold it. The template writes `- **Status:** draft`
   (`project-tracker/packages/core/src/specs.ts:127`).
2. `project/reviews/T-2241/measurements/`, the evidence, in the form of `project/reviews/T-2151/measurements/`, with
   two additions that form does not have: a manifest and an archive of the copy (2.5), and a fuller head and foot
   on every output, with the machine and the toolchain (6.1).

It does not run `track specs sync`, `track build` or `track specs status`, does not write to T-2242, T-2243, T-2185
or T-2234, and writes nothing under `driving-simulator/` or `docs/`.

## 2. The facts the design stands on

### 2.1 Today's wheel

The library is the same for the copy and the live code. Where a row cites the game, the copy's line is given first
and the live line in brackets.

| Fact | Where |
|---|---|
| Each wheel is a ray from a hard point down the body's −y, the axle along +x (the car's right); radius from the vehicle's file | copy mod.rs `:109-120` [live `:113-124`] |
| The ray sees every collider but the car's own body | copy mod.rs `:329-334` [live `:346-351`] |
| The ray's length is rest length + radius; the suspension length is hit distance − radius, clamped to rest ± travel; the contact point stays the ray's hit point also when the length was clamped | controller `:336`, `:367-377` |
| A ray that starts inside a collider (impact at 0) takes its normal from a second ray cast upward | controller `:346-361` |
| Every impulse of a wheel is applied at that contact point, which lies on the suspension's line: the suspension's along the contact's normal, the drive's and brake's along the contact's tangent, the side one at that point moved nine tenths of the way to the height of the centre of mass | controller `:453-454`, `:682-689`, `:691-700` (`roll_influence` 0.1, `:200`) |
| The spring force is multiplied by 1/(−normal · suspension direction); beyond a tilt of 84.3° (dot ≥ −0.1) the factor is 10 and the damper sees nothing | controller `:379-397`, `:512-514` |
| The damper acts on the body's speed at the contact point along the normal, times that factor | controller `:383-396`, `:519-527` |
| The suspension's impulse is capped at `max_suspension_force`; the friction's limit uses the force before the cap, so the cap bounds the suspension's impulse and nothing else | controller `:447-451`, `:531`, `:643` |
| The rolling direction is normal × axle | controller `:472-476`, `:569-575` |
| The friction is worked out after the suspension's impulses, in the same update, from the body's motion at the contact point as it is then. Each wheel's two friction impulses are public values (`forward_impulse`, `side_impulse`), and so are the axle and the suspension's force | controller `:160`, `:162`, `:174`, `:229-231`, `:539-711` |
| The cap is the whole car's weight per wheel (1450 × 9.81 = 14,224 N, calc.) | copy mod.rs `:449-450` [live `:470-471`]; `<copy>/data/vehicles/sedan.toml:28` |
| The wheel's contact is private to the library: only its own ray sets it; the caller reads it | controller `:115`, `:214-216`, `:334-405` |
| The contact names the collider the ray hit (`ground_object`). It is set anew in every update, is part of the serialized controller, and is read only inside the same update, twice. The side friction looks for a **dynamic** body under the wheel and works against it; under anything else it works against the car's own motion alone. The rolling and braking friction takes the velocity, at the contact point, of **whatever body** that collider has, dynamic, kinematic or fixed, and zero when it has none | controller `:236-251`, `:343`, `:365`, `:553`, `:566`, `:577-595`, `:609`, `:623-631`, `:758-768` |
| Nothing of the game reads `ground_object`: the only use of the wheel's contact is the view's, for the suspension length and the contact flag | copy mod.rs `:360-367` [live `:378-389`]; a search of `<copy>/crates` and of `driving-simulator/crates` in this session |
| No body but the player's is dynamic today. The ground, the cones, the exercise's parked cars and the traffic's parked vehicles are colliders with no body. The traffic's moving vehicles are kinematic bodies, moved by position | `driving-simulator/crates/sim-core/src/world.rs:22-31`; `…/exercise.rs:250-276`; `…/traffic.rs:276-285`, `:1116-1132` (`:1122`); live mod.rs `:95` |
| A body says what it is: dynamic, kinematic, either of the two, or fixed | rigid_body.rs `:769-771`, `:776-778`, `:784-786`, `:804-806` |
| What the caller controls: the query pipeline it hands over, all of whose fields are public | queries `:62-73`, `:152-166`; controller `:409-431` |
| The library offers a shape cast over the same pipeline; its hit carries the point and normal on the hit collider in world space; by default it stops at a penetration and gives the geometry there | queries `:457-459`, `:489-504`; `parry3d-0.31.1/src/query/shape_cast/shape_cast.rs:129-146`, `:164-166` |
| A query can be filtered by groups, one collider, one body or a predicate over the collider | queries `:678-707` |
| A cast walks the one tree that holds every collider of the world; the filter is asked at each leaf the walk reaches, and a leaf it refuses costs that test and no cast | queries `:118-130` (`:125`); cast over many `:28-62` |
| A collider carries 128 bits of the user's own (`user_data`), a public field, so part of the serialized physics | `rapier3d-0.36.1/src/geometry/collider.rs:65-66`, `:1208-1209` |
| For two convex shapes the cast is iterative and falls back on a contact computation when it starts touching | `parry3d-0.31.1/src/query/shape_cast/shape_cast_support_map_support_map.rs:31-64` |
| An impulse at a point changes the linear velocity by impulse × inverse mass and the turning rate by the world inverse inertia × (arm × impulse); a torque impulse changes the turning rate alone; both at once, before the step | rigid_body.rs `:1451-1459`, `:1482-1490`, `:1512-1516`; `rapier3d-0.36.1/src/dynamics/rigid_body_components.rs:325-334` |
| The ground is one box, 1000 m half side, top at y = 0, friction 1.0; gravity −9.81; one solver iteration per tick | `…/sim-core/src/world.rs:10-11`, `:14-33` |
| The tick: input, `vehicle.update`, traffic, `physics.step()`, judge | `<copy>/crates/sim-core/src/lib.rs:343-441` (`:370`, `:403`, `:414`, `:433`) |
| The state is one struct, serialised whole; the physics, the vehicle with its controller and the fault engine are in it | `<copy>/crates/sim-core/src/lib.rs:122-142` (`:131`, `:132`, `:136`) |
| What a restored state must satisfy: the vehicle's body and wheels as its parameters give them, the controls, the road state, the fault engine's memory, the traffic. Nothing checks a fixed collider or what it stands for | `<copy>/crates/sim-core/src/lib.rs:146-187`; copy mod.rs `:135-177` |
| The fault engine keeps what it needs between ticks in its own state (one flag per thing that can be touched), judges a new contact once, and the restore refuses a memory that does not fit the exercise | `driving-simulator/crates/sim-core/src/judge.rs:174-175`, `:267-270`, `:543-560` |
| With no pedal pressed nothing drives the car; rolling resistance is a small brake on every wheel | copy mod.rs `:264-268`, `:284`, `:321` |
| No collider of the game carries user data or a collision group today | a search of `<copy>/crates` and of `driving-simulator/crates` in this session finds neither |

### 2.2 The sedan's figures

From `<copy>/data/vehicles/sedan.toml`: mass 1450 kg (`:28`), length 4.70 (`:29`), width 1.80 (`:30`), height 1.45
(`:31`), clearance 0.15 (`:32`), centre of mass 0.55 m up (`:33`), front axle load share 0.60 (`:34`), wheelbase
2.70 (`:37`), track 1.56 (`:38`), wheel radius r = 0.32 (`:39`), tyre width 0.21 "drawing only" (`:40`), spring
30,000 N/m (`:44`), dampers 2,500 in and 4,000 out (`:45-46`), bump travel 0.08 (`:47`), tyre friction 1.0
(`:50`), rolling resistance 0.012 (`:51`), largest drive force 5,000 N (`:54`), largest brake force 14,000 N with
0.70 of it in front (`:59-60`), steering to 35° at 90° a second (`:64`, `:66`). The live file gives the same
values in T-2203's layout (`driving-simulator/data/vehicles/sedan.toml:30-36`, `:41`, `:46-51`, `:57`, `:79-80`,
`:84`, `:88-90`, `:93`, `:96`). It is the only vehicle file in the copy and in the live tree (a glob of both
`data/vehicles/` in this session). The live tree's tests also hold a three-axle description,
`driving-simulator/crates/sim-core/tests/vehicles/three-axle.toml`: a fixture of T-2203's tests, not a vehicle the
game ships, and not in the copy.

Calc. from copy mod.rs `:422-457`: standing load per front wheel 4,267 N and per rear wheel 2,845 N; sag 0.1422 m
front and 0.0948 m rear; the standing suspension length is 0.13 m (travel 0.08 + bump stop 0.05, `:434`); the
shortest is 0.05 m (`:446`; controller `:371`); the hard point stands 0.45 m above the road. The front axle is
1.08 m ahead of the centre of mass (`:407-411`). The body is one box from the clearance up, with equal overhangs of
1.00 m (`:390-404`); its side is 0.015 m outside the tyre's side (0.90 against 0.78 + 0.105). Its inertia is a
uniform box's (`:91-96`): 2,873 kg m² in pitch, 3,061 in yaw, 596 in roll. Rolling resistance slows a coasting car
by 0.118 m/s², so a car coasting from 3 km/h stops within 2.95 m and one from 2 km/h within 1.31 m. A front
wheel's standing load is 0.30 of its cap and a rear wheel's 0.20.

### 2.3 A rigid wheel on a kerb's edge (calc., the yardstick of the marks)

A wheel of radius r whose centre is x before a kerb's face of height h first touches the edge at
x0 = sqrt(2rh − h²). From there its lift is δ(x) = h + sqrt(r² − x²) − r, and the contact's normal leans back by θ
with sin θ = x / r. Rolling off an edge follows the same curve. The design takes a contact only once its lift is
more than EPS = 0.005 m (7.2), which is at x_e = sqrt(r² − (r − h + EPS)²).

| h (m) | 0.025 | 0.05 | 0.08 | 0.11 | 0.12 | 0.15 |
|---|---|---|---|---|---|---|
| x0 (m) | 0.1240 | 0.1718 | 0.2117 | 0.2415 | 0.2498 | 0.2711 |
| x_e (m) | 0.1114 | 0.1636 | 0.2059 | 0.2370 | 0.2457 | 0.2679 |
| lean at first touch | 22.8° | 32.5° | 41.4° | 49.0° | 51.3° | 57.9° |
| energy to stand the front axle on it: 0.6 m g h (J) | 213 | 427 | 683 | 939 | 1,024 | 1,280 |

One front wheel alone standing on a kerb h costs at least 4,267 h + 3,750 h² J (the body tilts, the four springs
share the twist): 566 J at 0.12, and 515 J to bring it within 0.01 m of the top.

The car's energy of motion is 725 v² J: 224 J at 2 km/h, 503 J at 3 km/h, 1,399 J at 5 km/h, 12,587 J at 15 km/h.
One tick at 50 km/h is 0.2315 m of travel.

A spring along the suspension and a frictionless rigid wheel give the library's formula for the size of the force:
the force along the normal is the spring's force divided by the cosine of the lean. So a normal that leans back
pushes the car back with spring force × tan θ, and the work it takes from the car's motion is the work that
compresses the spring and lifts the body. At a 12 cm kerb met square that push is 2 × 4,267 × 1.25 = 10.7 kN
standing, against the sedan's 5,000 N of drive.

**Where that force acts.** On a rigid wheel that turns freely the kerb's force passes through the contact point on
the rim and, for a contact in the wheel's plane, through the wheel's centre. The library applies it at its own
contact point, on the suspension's line one radius beyond the centre (2.1). The two lines of action are r × sin θ
apart: for a normal that leans back, the library's point adds a torque of impulse × r × sin θ that pushes the nose
down, as if the kerb's push came from the road's surface (where a brake's force acts) and not from the wheel's
centre. For the push that stops the car in E1 (1450 × 0.83 = 1,208 N s) that is 664 N m s about the centre of mass
in place of 278: 2.4 times the pitching. Section 7.2 removes the difference for the suspension's impulse.

**Where the friction acts, by the same measure.** At a 12 cm kerb's first touch the true contact is 0.2498 m ahead
of the library's point and 0.12 m above it. A rolling or braking force along the contact's tangent then acts on a
line r × (1 − cos θ) = 0.12 m from the true one, and a side force at a point 0.28 m from the true one. Under full
braking that is up to 4,900 N × 0.12 m = 588 N m a front wheel, against the 1,705 N m that the suspension's
standing force is off by at the same moment (6,827 N × 0.2498 m). Section 7.2 leaves this one in, and says so.

When the edge is met at an angle φ between the car's path and the kerb's line, the first touch is between the
rim of the tyre's side and the kerb's edge, and the normal is square to both. Its upward part is
u = 1 / sqrt(1 + (tan α / sin φ)²), α being the lean of the rim's touching point (at first touch: the lean the same
kerb gives met square). For 12 cm at first touch: u = 0.62 square, 0.49 at 45°, 0.37 at 30°, 0.14 at 10°, 0.07 at
5°, 0.02 at 1.4°. The touching point runs back along the rim at the car's own speed, the lift grows along δ, and u
grows to 1.

When the ray crosses a 12 cm face, the ray's wheel is asked to shorten by 0.12 m at once and the library clamps it
at the bump travel: the spring's stored energy jumps by 4,267 × 0.08 + 15,000 × 0.08² = 437 J a wheel, 875 J for the
two front wheels, which the car's motion has not paid.

### 2.4 What the research note calculated (claims to be measured)

`driving-simulator/research_notes/city-design/borders.md:290-322` read the code without running it: the ray meets a
kerb about 0.25 m late (`:314`), the climb adds 2.4 kN at any speed (`:315`), the wheel climbs at once (`:316`), a
0.21 m tyre runs 0.105 m into the face before its ray crosses the edge (`:318`), a rear wheel loses contact for a
moment when dropping off 12 cm (`:320`), and a tick at 50 km/h is 0.23 m (`:322`). Under braking at 1 g the note
has the nose **drop by about 0.08 m** (2.9 kN of load moved forward, 0.048 m of front compression, 2° of pitch),
so that the body's front edge sits **about 0.07 m above the road** (`:321`): below a 12 cm kerb's top. Each claim
is measured with W1 in section 6 and recorded beside it.

### 2.5 The copy and the live code

- The copy: `<copy>/IDENTITY:1` says `7357ba527f29af4b over 143 files, copied 2026-12-09T15:28Z from the working
  tree of driving-simulator/`, after another session's patch for T-2229. It is a working tree's state, not a
  commit: the last commit holds no `driving-simulator/` at all (`git ls-tree -d HEAD driving-simulator` printed
  nothing in this session). So the hash names the copy and cannot bring it back.
- **Nobody but this lane can see the copy.** It lies in the lane's scratch directory, so the plan's reviewer could
  not check its identity, and said so. The plan's word for it is therefore unchecked until the build's first
  command establishes it: the hash over the 143 files, a manifest of every file, and an archive of the files
  themselves, which is kept with the evidence (6.1, 13.2). In this session the copy's files were listed
  (`find <copy> -type f`), and the comparison below was run again in this round with the same result.
- What differs today between the copy and the working tree (`diff -rq` of both `crates/` and `data/`): in sim-core
  `src/lib.rs`, `src/snapshot.rs`, `src/vehicle/mod.rs`, `src/vehicle/params.rs`, `tests/exercise.rs`,
  `tests/texts.rs`, with `src/vehicle/params_tests.rs`, `src/vehicle/wheel_tests.rs`, `tests/axles.rs` and
  `tests/vehicles/` new in the live tree; files of godot-bridge, sim-protocol and sim-server;
  `data/text/texts.csv` and `data/vehicles/sedan.toml`. The road network's crate and sim-core's `world.rs`,
  `judge.rs`, `exercise.rs` and `traffic.rs` are the same bytes in both.
- What the change is, where the design meets it: the live module builds two wheels for each axle of the
  description (live mod.rs `:113-124`, `:159-160`), where the copy builds four (copy mod.rs `:109-120`, `:155-156`);
  each wheel's spring, cap and travel come from the same arithmetic (copy `:432-454`, live `:450-475`), and the
  sedan's values are the same (2.2). The live module adds `side_friction_stiffness = min(1, 4 / wheels)` (live
  `:468`), which is 1 for the sedan as in the copy (copy `:447`).
- What follows. The measurements belong to the copy: the sedan of 2026-12-09T15:28Z, four wheels. They are never
  moved to the live code by line number. T-2242 builds the chosen option on the code as it stands then and runs
  the marks again on what it built, the cost marks included (section 8, criterion 1). The spec cites behaviour
  and the measured numbers, and names `Vehicle::update` as the place, not its lines.

### 2.6 What is raised today, and what is drawn

- The network's areas have a kind and a polygon, no height and no flag (`driving-simulator/crates/road-network/src/lib.rs:245-249`).
  The kinds: the training ground, "Paved, with no lanes: the training ground. Part of the carriageway." (`:235-236`); a median, "A
  painted median between the two directions: paved, part of the carriageway, not a lane" (`:237-238`); pavement
  (`:239-240`); block (`:241-242`). There is no island kind.
- The game draws medians as asphalt with the carriageway (`driving-simulator/game/streets.gd:89-90`, `:107`),
  pavements and blocks 0.12 m high (`:20`, `:120-122`), and kerb stones 0.13 m high (`:119`): strips 0.18 m wide
  along the carriageway's edge on the side away from it, worked out by the game from the carriageway's polygons
  and not held by the network (`:113-118`, `:206-226`).
- The network's fingerprint is a hash of the network's serialized bytes, and its pack carries a format version
  "Bumped whenever the network's layout changes" (`driving-simulator/crates/road-network/src/pack.rs:10-12`,
  `:36-39`). Nothing under the fingerprint says raised or flat today.
- **An exercise's kerb is a rectangle and a distance, with no height.** The parking goal may carry one kerb
  (`driving-simulator/crates/sim-core/src/exercise.rs:63-69`); its type has two fields, `rect` and
  `max_distance_m`, and refuses any other (`:91-98`, `deny_unknown_fields` at `:94`). The shipped one is 0.3 m
  wide and 60 m long (`driving-simulator/data/exercises/parallel.toml:32`). It is no collider: the exercise puts
  only cones and parked cars into the physics (`exercise.rs:250-276`). The fault "touched the kerb" is read from
  the body's outline over that rectangle (`driving-simulator/crates/sim-core/src/judge.rs:583-588`). Three
  recorded drives use the exercise (`driving-simulator/data/scenarios/parallel-clean.toml:10`,
  `parallel-far.toml:9`, `parallel-faults.toml:9`), and one of them swings its rear "onto the kerb" and ends with
  its right side over it, expecting `kerb_touched` (`parallel-faults.toml:2-3`, `:13`).

## 3. The options

| | What it is | How it is built on the pinned library |
|---|---|---|
| **W1** | Today's ray | copy mod.rs `:328-335`, unchanged |
| **W2** | The wheel's shape swept down its travel sets the suspension's length only (the city plan's W2: "A sweep still sets only the suspension", `borders.md:335`; `city-plan.md:177-180`) | One shape cast per wheel; the library is given the swept distance with the suspension's own axis as the normal |
| **W2n** | The same sweep; its contact's normal goes where the ray's goes today, and the suspension's impulse acts at the swept contact, in the tyre's centre plane. Added by this plan: it is what the library's arithmetic already does with a normal (2.1) | As W2, with the swept contact's normal, and one torque impulse per wheel that moves the impulse's line of action (7.2, step 7) |
| **W3** | W2n, and a contact too steep for the suspension to carry is a kerb's face: it stops the wheel without bounce, and the wheel is not lifted while the face holds (the city plan's W3, `city-plan.md:180-181`) | As W2n, plus section 7.4 |

**How the library is given a contact, and what that is and is not.** The library's controller casts its own ray
into whatever pipeline the caller hands it (controller `:409-431`). For a tick in which a sweep answers, the
simulation hands it a pipeline over a small set of its own: one thin plate per wheel, placed where that wheel's ray
must hit and facing along the wanted normal. The plate is a **stand-in, not the contact**: it gives the library the
contact's distance and its normal, and with them the library's spring, damper, cap and friction run as they are.
It does not give the library the contact's point: the library goes on applying every impulse of that wheel at its
own point on the suspension's line (2.1), and it names the plate, not the kerb, as what the wheel stands on. The
design answers each of those:

- **The suspension's impulse** is moved to the swept contact by a torque impulse of the design's own (7.2,
  step 7), and a check of the program compares the turning the car really got with what that line of action gives
  (K0-6).
- **The friction's impulses and the damper's speed stay at the library's point.** This is a choice, not a wall.
  The two friction impulses' sizes are public, and their directions can be worked out again from the public axle
  and the contact's normal by the library's own formula (2.1), so their line of action could be moved as step 7
  moves the suspension's. It is not done, for two reasons. Their sizes, and the damper's force, were worked out
  inside the library from the body's motion at its own point (controller `:383-396`, `:623-631`, `:758-773`):
  moving the line afterwards would not make them the friction of the true contact, and working them out at the
  true contact is owning the tyre's friction, the alternative set aside below. And the side impulse's point is
  already a construction of the library's and not the contact (`:691-700`). What stays is stated in the spec with
  its size (2.3, section 8).
- **The order inside a tick.** The library works out a wheel's friction after the suspension's impulses and
  before step 7 (2.1). So a tick's friction is taken at the library's point and from the turning rate the body
  had before that tick's correction (about 0.02 rad/s a tick in E2 at first touch, calc.). Step 7 does not work
  the friction out again. K0-6, EN, the recorded pitch and roll and the runs without step 7 measure what comes
  of it.
- **Which kerb a wheel touches or stands on** is told from the real colliders the sweep and the wheel's own ray
  hit, never from the library's `ground_object` (7.5).
- **A body that can move under a wheel.** A tick in which a wheel's ray hits a collider whose body is dynamic or
  kinematic is given back to today's lines whole (7.2, step 5), so the library's friction against a moving body
  stays as it is. In such a tick no sweep is used.

Weighed and not measured, each with the reason that goes into the spec:

- **The simulation's own copy of the controller**, with the ray replaced. Possible (the body's mass properties are
  public, rigid_body.rs `:360`), and it would put every impulse at the real contact. But it is the alternative the
  live vehicles spec set aside unmeasured (`project/specs/SPEC-sim-vehicles.md:645-648`), it makes the tyre's
  friction the simulation's own, and its sameness with today on flat ground would have to be proven for every
  recorded drive. It comes back only through a QUESTION.md.
- **The ray kept, a larger radius for the lift and own impulses for the lean.** The radius is public (controller
  `:134`), but the library's damper would not see the edge, and the vehicle's check compares the radius with the
  file's (copy mod.rs `:166`; live `:174`).
- **A fan of rays in the wheel's plane.** No width, so no tyre side; a lift in steps; the lean must be invented.
- **A real collider per wheel on joints.** Another vehicle model at one solver iteration (`world.rs:18-21`); every
  recorded drive changes.
- **The kerb as data, not a collider** (the lift by plain arithmetic from border lines). The border data does not
  exist (T-2234), and wheel stops and exercise kerbs are outside the network. The seam of section 8 lets it come
  later: the suspension asks one question and does not care who answers.
- **A guard collider per wheel with the engine's contact** for the face, filtered by a contact hook
  (`rapier3d-0.36.1/src/pipeline/physics_hooks.rs:236-322`). It does what 7.4 does with the engine's solver, but
  adds colliders and bytes to every world's state, needs its pose set every tick and a hook object in the step
  (`<copy>/crates/sim-core/src/lib.rs:403` calls `physics.step()`, which is `step_with_events(&(), &())`,
  `rapier3d-0.36.1/src/pipeline/physics_world.rs:130-132`). W3's impulse keeps nothing between ticks.

## 4. What each option is judged by

1. **One fixed step; the same inputs give the same states; a snapshot restores and continues the same; a fault is
   judged the same in every replay** (`docs/driving-simulator/system-model.md:88-97`, `:98-107`, `:108-122`,
   `:123-129`). The sweep is the library's, built with `enhanced-determinism`
   (`rapier3d-0.36.1/Cargo.toml:73-76`), as the ray and the solver are. What the design adds itself is plain
   arithmetic: sums, products, quotients, square roots, and sine and cosine only from the crate's `fmath` (copy
   mod.rs `:462`), as rule 3 asks of every float function whose result depends on the platform
   (`system-model.md:91-93`). **What the wheel computes is a function of the tick's state alone**: it keeps
   nothing of its own between ticks, and the snapshot's layout does not change. Two things are said beside that,
   not hidden under it: what needs memory (a touch that began, a distance driven mounted) is the fault engine's
   and lives in its state (7.5); and the library's cached contact, which the snapshot does hold, names a plate
   after such a tick and must never be read (7.5). Measured by the gates FL and SA.
2. **Rule 6: the recorded drives keep their paths and faults** (`system-model.md:123-129`). An option must add
   exactly nothing where nothing is raised. Measured by FL; decided for the drives in section 11.
3. **The three things in the title.** The edge: marks E1 to E5 and EN. The face: F1 to F6. Strips narrower than a
   tick's travel: N1 to N3.
4. **The borders of the research** (`borders.md:275-286`, the bands against the sedan). Marks are set at 0.08 m
   (parking strips, `:138`) and 0.12 m (the common upstand, `:131`, `:138`, `:144`). Recorded without a mark:
   0.025 (crossovers, `:135`), 0.05 (entrances, `:170`) and 0.15 m (`:157`, `:167`; the sedan's underside is at that
   height, so the body takes part). The body is measured at 0.20 m (`:160`). Strips: the car-park wheel stop's
   section, 0.11 high and 0.16 deep (`:232`), a low separator 0.05 high (`:231`) and a 25 mm upstand (`:135`).
5. **What the tests judge** (`borders.md:253-254`, `:262`, `:268`, `:270`): touching a kerb, mounting it, and in
   Japan the distance driven while mounted or after dropping off. So the physics must give the fault engine, per
   wheel and tick, two facts that do not depend on which rule answered for the suspension: the wheel touches a
   border's edge or face, and the wheel stands on raised ground, each with the border's identity (7.5). A wheel
   stopped square against a kerb is a touch and not a mount: mark T3. T-2243 judges.
6. **The cost per step**, against the mark the vehicles' measurement used, 50 microseconds
   (`project/reviews/T-2151/measurements/hitch_spike.rs:1113`; `SPEC-sim-vehicles.md:780-782`). Marks C1 to C3 and
   C7; C4 to C6 record what the cost grows with. C7 is the district with its traffic: the world the player
   drives in, where the tree a sweep walks holds every other collider too.
7. **What the traffic's vehicles keep**: their boxes, placed on their lanes by plain arithmetic
   (`driving-simulator/crates/sim-core/src/traffic.rs:439-441`, `:1104-1132`), parked ones as fixed boxes
   (`:276-285`). No option gives them wheels; they never mount kerbs (`city-plan.md:183`). The sweep and the face
   take only raised ground (the roles of 7.1), so **no cast is made against a traffic box**. That is not the same
   as costing nothing: a sweep walks the tree that holds every collider, and each leaf it reaches that is not
   raised ground costs a test of the filter (2.1). The ground's box is such a leaf for every sweep, and a traffic
   box is one whenever the swept wheel's box overlaps its box. C1 measures the walk with the ground alone and C7
   with the district's traffic.
8. **More axles and trailers.** A unit has ten wheels at most, and a combination is a towing unit and at most one
   trailer, so twenty wheels (`SPEC-sim-vehicles.md:215`, `:780-781`); twin tyres are one wheel in the physics
   (`:166-171`); a unit's rays leave out every body of its combination (`:222`); a wheel's cap is what its unit
   carries (`:217`). Every option is written per wheel, with no four in it. **But only the sedan is measured**: it
   is the only vehicle the copy holds and the live tree ships (2.2). The constant U of 7.4 is the sedan's; the behaviour
   marks are the sedan's; the cost is the sedan's four wheels. The spec says so in its scope and limits. The cost
   of twenty wheels is a calculation from measured parts (C6): evidence of another kind, and the spec keeps the
   two apart wherever it gives a number.
9. **The body as a second way to meet a kerb, and dropping off.** The box starts at 0.15 m (copy mod.rs
   `:390-404`, `sedan.toml:32`), so a kerb above that meets the body through the engine's ordinary contact, the
   same under every option. Recorded as B1; dropping off is mark D1.

## 5. The choice, and the rule that decides it

**Provisional choice: W3**, the city plan's, in the form of section 7. Reasons: the tests judge touching and
mounting apart (`borders.md:254`, `:270`), so a kerb must hold a slow wheel and let a fast one up. By calculation
W1 and W2 lift a wheel with no force against the motion (2.3). W2n is right while the suspension can carry the
contact and wrong where the library's factor of 10 and its cap take over (2.1), which is the tyre's side at a
shallow angle. W3 hands exactly those contacts to a stop without bounce. All of this is expectation; the runs
decide.

**The rule.**

- **The program's own checks** are K0-1 to K0-4, K0-4b, K0-6, K0-8 and IC1 to IC7 (6.4). A failure is looked for
  in the program first; the fault is fixed, the failed run is kept, and the run is repeated. At most two repairs
  for one check. A check that still fails then, or whose failure the builder traces to the library doing
  something other than this plan says, is a QUESTION.md: it is never repaired by changing the check.
- **K0-5 and K0-7** check the library against what this plan read in it. A failure is a QUESTION.md at once.
- **A void mark.** A mark is void only when the instrument check that guards it failed (6.5). A void mark is
  neither passed nor failed, and the build stops with a QUESTION.md.
- **A mark not reached.** A run that is meant to touch a kerb and prints `no touch` for an option leaves every
  mark read from it `not reached` for that option (6.4, 6.5). That is no fault of an instrument and voids
  nothing. In the table below it counts as not passed.
- **The gates** are FL1 to FL4, SA1, SA2, C1, C2, C3, C7, U1, T1, T2, P1 to P5, MG1 and MG2. **The behaviour
  marks** are E1 to E5, EN, F1 to F6, N1 to N3, D1 and T3.
- An option's result on a mark is what the run printed. A mark an option passes is passed, also where the
  calculation expected it to fail; a mark an option fails is failed, also where the calculation expected it to
  pass. Either surprise is written into FINDINGS.md and changes nothing in the rule.

| Result | The spec's choice |
|---|---|
| One or more options pass every gate and every behaviour mark | The first of them in the order W1, W2, W2n, W3: the simplest that does the job. If that is W1 or W2, the spec says the research's calculation did not hold and gives the numbers. If it is W2n, the spec says a face needs no rule of its own |
| No option passes everything (a mark failed or not reached, for each) | No choice: QUESTION.md with the results table. The spec is not written |
| A void mark; K0-5 or K0-7 failed; a check not repaired in two tries | QUESTION.md, as said above |
| Anything else (a run that cannot be made as written, a result the rows do not cover) | QUESTION.md |

The builder never changes an option's rule or constant to make a mark pass. An API call that gives the same
quantity by another name may be used and is said in FINDINGS.md; a quantity that cannot be had is a QUESTION.md.

## 6. The measurements, declared first

This section is the text of `measurements/README.md`, in substance; the builder writes it there before any program
is compiled and copies it to `README.as-written-before-any-run.md`.

### 6.1 The harness

- The programs run on `<copy>`, which holds `crates/`, `data/`, `Cargo.toml`, `Cargo.lock` and `IDENTITY`. The
  first command of the build is the runner's mode `check`, on the untouched copy:
  1. the copy hashes to `7357ba527f29af4b` over 143 files by the command of
     `project/reviews/T-2151/measurements/run.sh:21`, with nothing left out, since nothing was added yet;
  2. `cargo build -p sim-core --release` passes with `CARGO_TARGET_DIR=<copy>/target`, run the way
     `run.sh:36-41` runs cargo (from the repository's root, inside its shell);
  3. it writes `copy-manifest.tsv`: one line for each of the 143 files with its path, bytes and sha256, and
     whether the working tree's file of that path has the same bytes at that moment (`same`, `differs`, `absent`);
  4. it writes `copy-source.tar.gz`: the 143 files and `IDENTITY`, packed by a script kept in the folder that
     sets every entry's owner to 0 with no owner's name and the copy's time. The script then lists the archive
     and stops if an entry carries a name of this machine or if the unpacked bytes hold the home folder's name;
     and it unpacks the archive into a new folder of the scratch directory and stops unless every unpacked file
     has the bytes and the sha256 of its manifest line;
  5. it copies the untouched `crates/sim-core/src/vehicle/mod.rs` to `<copy>/mod.rs.as-copied`.
  A failure of 1 or 2 is a QUESTION.md. Every later mode first checks every file of the manifest but that
  `mod.rs` against its line, and `mod.rs.as-copied` against the line of `mod.rs`.
- **The archive is part of the evidence, not an extra.** The copy is a working tree's state that no commit holds
  (2.5), so the archive is the only thing that can bring its files back, and the only way anyone but this lane
  can check what the runs ran on. It is handed over and committed with the rest. Only on the coordinator's word
  that the folder may hold no archive does the same script write the same 143 files and `IDENTITY` as a plain
  tree, `copy-source/`, checked against the manifest in the same way. One of the two is always in the folder: the
  manifest alone names every file and brings none back.
- One program, `kerb_spike.rs`, copied to `<copy>/crates/sim-core/src/vehicle/kerb_spike.rs`. The runner writes
  the copy's `vehicle/mod.rs` from `mod.rs.as-copied` with two additions: the lines `#[cfg(test)]` and
  `mod kerb_spike;` at the end, as `run.sh:34` of T-2151 did, and, right after the one line that opens
  `pub fn update(` (copy mod.rs `:328`), these lines:
  `#[cfg(test)]` / `let handled = kerb_spike::update(self, params, physics);` / `#[cfg(not(test))]` /
  `let handled = false;` / `if handled { return; }`.
  The runner stops if the opening line is not found exactly once. Another form that compiles and does the same
  may be used and is said in FINDINGS.md.
- `kerb_spike::update` returns false for W1, and for every other option in every tick that 7.2 gives back to
  today's lines, so those ticks run the copy's own statements. In every other tick it does the whole of copy
  mod.rs `:329-343` itself in the option's way and returns true. Before either, under every option, W1 included,
  it casts the sweeps and rays of steps 2 and 3 of 7.2 and works out the facts of 7.5: the facts are part of
  every candidate, so their casts are in every candidate's cost. Steps 2 and 3 are one function of a wheel's
  pose, its size and reach, and the world's colliders, so that P5 can call it with no car. In the `cost` test
  nothing is recorded, and a fifth line is timed in turn with the four options: today's lines alone, with no cast
  added. The option and the tick's notes are `thread_local` values of the program: scaffolding of a measurement,
  not a design.
- So every run is the real `Sim` (`<copy>/crates/sim-core/src/lib.rs:245-292`, `:343-441`): the real input, tick
  order, state hash and snapshot. A world gets its raised ground by inserting fixed boxes into the simulation's
  physics after `Sim::new`, then one `detect_collisions` (the game's own order, `lib.rs:252-254`), before the first
  tick. Each raised box carries in its `user_data` (collider.rs `:65-66`) the mark of section 8: the role of
  raised ground, the world as its source, and a border's number; boxes that stand for one border carry the same
  number. A body that a fixture names (the Slab's) goes in at the same moment.
- Each manoeuvre's exercise is a text the program writes in the form of `<copy>/data/exercises/free.toml:10-15`,
  with the start it needs, the sedan and the default rules as `<copy>/crates/sim-core/tests/common/mod.rs:60-67`
  builds them.
- A car is moved from P to D with the brake pressed (`tests/common/mod.rs:91-97`) and settled 120 ticks with the
  brake. Then, between two ticks, its place along and across its path and its heading are set to the start's (its
  height, pitch and roll are kept), and it is given its speed along its heading by setting the body's velocity.
  "Coasting" is every pedal released from then on: nothing drives the car then (copy mod.rs `:264-268`). A run's
  named speed is the speed given; rolling resistance takes a little of it before the kerb, and the speed at first
  touch is recorded.
- Two tests: `marks` (everything but cost) and `cost`. The runner's modes are `check`, `build`, `marks` and `cost`,
  each called as `run.sh <mode> <copy>`; `build` compiles the tests and runs none, so that no run's nine minutes are
  spent compiling. Every command is to end within nine minutes; a mode that would not is split by a filter on the
  test's name, and FINDINGS.md says so. Each output is `<copy>/check-<n>.out`, `build-<n>.out`, `marks-<n>.out` or
  `cost-<n>.out`. The command is
  `cargo test --manifest-path <copy>/Cargo.toml -p sim-core --release --lib kerb_spike::<test> -- --nocapture`.
- **Every output says where and with what it was made.** T-2151's runner keeps cargo's whole output and writes
  `exit=<code>` as the last line, and records no date, machine or toolchain (`run.sh:37-45`). This runner does
  the same and adds a head and a foot, because a measurement counts with its command, its machine and its date
  (`docs/driving-simulator/system-model.md:170-174`). The head: `date -u`; `uname -srm`; the processor's model and
  count as the system reports them (`sysctl -n machdep.cpu.brand_string hw.ncpu`) and the system's version
  (`sw_vers -productVersion`); `rustc -Vv` and `cargo -V` from the shell the command runs in; `uptime`; the
  copy's identity line; the sha256 of the program and of the written `mod.rs`. The foot: `uptime` again, then the
  exit line. A line the system cannot give is printed as `unknown` and named in FINDINGS.md. The machine's name
  is written nowhere: `uname` is called without `-n`, and the script that copies the outputs into the folder
  stops if a file holds the output of `hostname -s`.
- Marks print as T-2151's did: an id, what is measured, the value, the unit, the mark and `ok` or `FAIL`; a value
  with no mark prints `(recorded)` (`hitch_spike.rs:782-806`); a mark not reached prints `not reached`. A build
  that is not a release build says so and its numbers do not count (`hitch_spike.rs:1118-1121`).
- What is the builder's: how the program is organised, and any detail of the harness that changes no manoeuvre, no
  recorded quantity and no mark. Such a detail is said in FINDINGS.md.

Declared now, used only as written:

1. SA2 goes through the public `Sim::from_snapshot` (`<copy>/crates/sim-core/src/lib.rs:296-339`), which checks the
   header, the world and the whole state (`:146-187`). If it refuses a state, its message is printed, **SA2 is
   failed** for that option, and no other way of restoring counts for the gate. A restore of the state struct
   through `postcard` directly may then be run and printed as a diagnostic, marked as such.
2. If the library's ray misses a plate (K0-4 counts it), the plate's half sides may be raised from 0.05 to 0.10 m,
   once. Still missing: QUESTION.md.
3. If the shape cast is refused for a cylinder against a box, or panics: QUESTION.md.

### 6.2 The course

World axes: y up; heading 0 faces −z and positive headings turn right (copy mod.rs `:459-460`); +x is the car's
right. All raised boxes are fixed, friction 1.0 like the ground (`world.rs:22-31`), and one border unless said.

- **Block(h, φ)**: a box 40 × h × 40 m with one face toward the car. φ is the angle between the car's path and that
  face's line; 90° is square. For φ below 90° the box is turned about a vertical line so that the right front wheel
  meets it first. The car starts with the centre of the wheel that meets the face first 0.6 m before the face,
  measured along its path. (Its body then reaches over the box: the underside is 0.15 m up.)
- **Side(h)**: a box 4 × h × 120 m whose left face is a plane x = X, running from 20 m behind the car to 100 m
  ahead. The car starts with heading φ to the right and a gap of 0.15 m between the face and the nearest corner of
  the right front wheel's footprint (a rectangle 0.21 across the axle and 0.64 long under the wheel's centre).
- **Strip(h, d)**: a box 40 × h × d across the path, square to it. The car is given its speed with its front axle
  5 m before the strip's near face, coasting. A set of phases is the strip moved along the path in equal steps
  that add up to one tick's travel at the given speed: eight phases at 50 km/h are k × 0.0289 m for k = 0 to 7.
- **Top(h)**: the car starts standing on a box 40 × h × 40 m whose far edge is 3 m ahead of the front axle, and
  drives off it square.
- **Row(h)**: 95 boxes 1.2 × h × 10 m laid end to end along the path from z = +460 to z = −490, centred at x = 1.0,
  under the right wheels of a car that starts at (0, +450) heading 0.
- **Washboard**: 200 boxes 40 × 0.025 × 0.05 m across the path, one every 0.5 m, the first 20 m ahead of the car.
- **Street**: the Row cut into 950 boxes of 1 m, with two more lines of 950 boxes 1.5 × 0.12 × 1 m that no wheel
  reaches: one centred at x = −2.25 (0.6 m from the car's left side) and one at x = 2.75.
- **Slab**: a box 3 × 0.02 × 3 m lying on the road, with no mark and a friction of 0, carried by a body of its
  own: kinematic and velocity-based in MG1 (rigid_body.rs `:1773-1775`), dynamic with a mass of 500 kg in MG2,
  fixed in the controls of both.

Where a run that is recorded only starts otherwise than its fixture says, 6.4 says so with the run.

### 6.3 What is recorded every tick

For the car: the tick; position, velocity and turning rate of the body; forward speed; heading, pitch and roll;
the state hash; whether the body's collider is in contact with a raised box
(`rapier3d-0.36.1/src/pipeline/physics_world.rs:796-810`); the mechanical energy (½ m v², the turning energy from
the body's inertia, m g y, and ½ k (rest − length)² for each wheel); the turning rate before and after the
vehicle's update; whether the tick was given back to today's lines, and for which reason of 7.2.

For each wheel: the suspension length and contact flag after the update (copy mod.rs `:356-368`); g, the height
above y = 0 of the wheel's lowest point as that length places it; the library's `wheel_suspension_force` and its
contact point and normal; the own ray's length; the sweep's length, point, normal and collider when it hit; the
upward part u of that normal; the lift asked, which is the height above y = 0 of the lowest point of the wheel
placed at the answering contact, before the library's clamp; which rule answered (ray, sweep, face held, face gave
way); the torque impulse of 7.2 step 7; the face impulse in N s, whether it was at its cap, and the speed into
the face that is left after it (the body's velocity at the contact along the normal, with the tick's gravity
counted, after the impulse); the two facts of 7.5 with the border's number.

For Side runs: the overlap, which is the larger of the distances beyond the face plane of the two points where the
rim of the tyre's outer side is at the kerb's height.

For every run, in its head: its start as K0-8 reads it; its first-touch tick, or `no touch`; the first tick at
which the body touched a raised box, or `no body contact`. Neither `no touch` nor `no body contact` is a fault of
the program or of an option: it is what the run did.

The program reduces these to the marks. For six runs it also prints 60 ticks in full, from the tick before first
touch: E2 and E1 at 12 cm, E5 at 30° and 15 km/h, F1, N1 phase 0 and D1, for every option.

### 6.4 The marks

"Stands on the kerb" (the instrument, not the design's fact) means: g ≥ h − 0.01 m while the centre of the wheel's
footprint is beyond the face. "First touch" is the first tick in which a wheel's sweep is shorter than its ray by
more than 0.001 m (the same for every option, from the record). It is read only in runs that drive at a kerb, not
on the Row, where a leaning wheel's shoulder is that much below its ray all the time (K0-5). "A tick in which a
sweep answers" is as 7.2 says. "Expected to fail" names the options the calculation expects not to pass; it is a
diagnostic and decides nothing (6.5). Whether the body touched a box is printed beside every mark of the run.

**Runs that are meant to touch.** The runs of E1 to E5, EN and F1 to F3 drive a wheel at a kerb, and by the
arithmetic of 2.2 and 6.2 each reaches it. Up to its first touch a run is today's tick under every option (7.2,
step 4), so it reaches the kerb under every option or under none. If such a run prints `no touch` for an option,
every mark read from it is `not reached` for that option: not passed, and not void. A run that is recorded only,
and B1, may print `no touch`; a reduction of it that needs a touch then prints `not reached`, and that is its
result.

**K0, the program's own checks** (every `marks` run begins with them)

| # | Check | Pass |
|---|---|---|
| K0-1 | At rest on flat ground after 120 ticks | every suspension length within 1 mm of 0.13 m; hard points 0.45 ± 0.002 m up |
| K0-2 | A ray straight down, 1 m behind a block's face | hits at h ± 0.0001 m |
| K0-3 | The swept cylinder's axis against the library's axle after the update (controller `:229-231`), at full lock while turning | each component within 0.00001 |
| K0-4 | In every tick that used plates, for each wheel with a plate: the library's suspension length after the update against clamp(asked, rest − travel, rest + travel), which is the library's own clamp (controller `:371-376`); its contact point against hard point + direction × (asked + radius); its normal against the plate's | lengths and points within 0.0002 m, each component of the normal within 0.0001; misses 0. The ticks given back by step 5 of 7.2 are counted by reason and printed (expected: 0 in every marked run but MG1 and MG2) |
| K0-4b | The clamp, on purpose: a car at rest on the flat, one tick in which the right front wheel gets a plate at an asked length of 0.01 m with the suspension's own axis as normal | the length after the update is 0.05 m ± 0.0002 (the sedan's least); the contact point is at the plate ± 0.0002. (E2 at 12 cm asks for less than the least by itself, and K0-4 covers it there) |
| K0-5 | A flat top is the ray's. 300 ticks coasting from 10 km/h on top of a block, 5 m from any edge, W2n; and 600 ticks of the Row drive of C2, in which the body leans about 4° toward the road, W2n | ticks in which a sweep answered: 0 in both; the largest (ray − sweep) is printed for each (expected under 0.001 m on the block, and about 0.007 m on the Row: the shoulder of a leaning wheel, which step 3 of 7.2 leaves to the ray) |
| K0-6 | The moment. E2 at 12 cm under W2n and W3, every tick from first touch until both front wheels stand on the kerb, or for 60 ticks if they never do: the change of the body's turning rate across the vehicle's update, against (world inverse inertia) × the sum over the wheels of (point − centre of mass) × (normal × impulse). The impulse is min(`wheel_suspension_force`, `max_suspension_force`) × DT and the normal the library's; the point is the point of 7.2 step 7 for a wheel whose sweep answered and the library's contact point for the others | the difference is at most 0.0025 rad/s at every such tick (the rolling resistance's four impulses, which the sum leaves out, give about 0.0006 on the flat and about 0.0009 with the front wheels on the edge, calc. from copy mod.rs `:284`, `:321`). Control: the same sum with the library's contact point for every wheel must differ from the measured change by 0.007 rad/s or more at the first tick in which a sweep answers (calc. 0.018 or more); if it does not, K0-6 shows nothing and is failed |
| K0-7 | The normal. E2 at 12 cm, front left wheel, every tick in which its sweep answers: the angle between the sweep's normal and the line from the sweep's point to the nearest point of the wheel's axle. F1, right front wheel, the same ticks: the normal's part along the kerb's line, and its part along the rim's tangent at the sweep's point | the angle at most 1°; each part at most 0.02 |
| K0-8 | Every run's start. At the tick its speed is given, or for a run that starts at rest the tick of its placing: the distance or gap that its fixture and its row name, the heading and the speed, read from the body's pose, the wheels' places and the boxes the program placed | within 0.001 m, 0.01° and 0.001 m/s of what is written. Judged from this record alone, never from what the run did afterwards |

**IC, the instruments' checks** (each says which marks it guards)

| # | Check | Pass | Guards |
|---|---|---|---|
| IC1 | g at rest on the flat and at rest on Top(0.12) | 0 ± 0.002 m and 0.12 ± 0.002 m | every mark that reads g |
| IC2 | "Stands on the kerb" at rest on Top(0.12) and at rest on the flat | true for all four wheels; false for all four | E1, E2, E5 |
| IC3 | The mechanical energy over 300 ticks of coasting from 10 km/h on the flat | never above its first value by more than 1 J; its fall is 0.90 to 1.15 times 170.7 N × the distance driven | EN, F4 |
| IC4 | The speed cost between two flat runs that are the same | exactly 0 | E2 |
| IC5 | The overlap of a car placed as F4 places it, but 0.010 m beyond the face, read at the tick of the placing | 0.010 ± 0.001 m | F2, F4, F5 |
| IC6 | The N marks' measure with no strip on the path | under 0.002 m | N1 to N3 |
| IC7 | The detector of a first touch, on runs whose answer is known beforehand. With a touch: E2 at 12 cm, against the first tick at which plain arithmetic from the recorded hard points puts a front wheel's centre nearer the face than 0.2490 m (sqrt(r² − (r − h + 0.001)²), the place where the lift of 2.3 passes 0.001 m); and the placing of F4, where the sweep is 0.056 m shorter than the ray (calc.). With none: FL1, and K0-5's block | E2: the printed first-touch tick is that tick, the one before or the one after. F4: the tick of the placing. FL1 and the block: `no touch` | the marks read from a first touch: E2, E3, E5, EN, F3, K0-6 |

IC7 checks the detector, not the candidates. That a run of an option prints `no touch` is a result (6.3), never a
failure of IC7.

**Gates**

| # | Manoeuvre | Pass mark | Expected to fail |
|---|---|---|---|
| FL1 | The scripted drive of `<copy>/crates/sim-core/tests/determinism.rs:12-49` (seed 11, 1,200 ticks, the free exercise), no raised box; once as today's lines alone, once as each of the four options | every tick's state hash and the last snapshot's bytes equal those of today's lines | none; control FLc |
| FL2 | The slalom exercise, whose first cone stands 14 m straight ahead of the start (`<copy>/data/exercises/slalom.toml:14`, `:20`): D, accelerator 0.3, no steering, 600 ticks; no raised box | as FL1 | none |
| FL3 | FL1 with one raised box 40 × 0.12 × 40 m whose nearest face is 50 m beyond the largest x the car reaches in FL1, compared with today's lines in that same world | as FL1 | none |
| FL4 | The district with the shipped traffic, built as `<copy>/crates/sim-core/tests/traffic_replay.rs:30-40` builds it (seed 11, arrivals × 1), driven by that file's `drive` (`:45-64`) for 4,800 ticks; no raised box | as FL1 | none |
| FLc | Control: FL1 with Block(0.12, 90°) across the path, its near face at z = −10 | W2, W2n and W3 each differ from W1 at some tick. If one does not, the comparison shows nothing and FL1 to FL4 are failed for it | |
| SA1 | Each of these twice, for each option: E2 at 12 cm, E5 at 30° and 15 km/h, D1, F1, N1 phase 0, the FLc drive, and the Row drive of C2 for 1,200 ticks | the two give the same state hash at every tick and the same last snapshot. Control: E2 once more with the speed raised by 0.001 m/s must differ | none |
| SA2 | A snapshot taken and restored into a new simulation by `Sim::from_snapshot`, for each option: in E2 at the first tick a sweep answers and at the first tick a front wheel stands on the kerb; in D1 at the first tick a front wheel's g falls; in F1 at the first tick a sweep answers; in the FLc drive at ticks 50, 115, 590, 655 and 899 (the ticks of `determinism.rs:123-141`); in the Row drive at the first tick a right wheel's contact is within 0.05 m of a joint. For W1 the ticks are W3's | every tick after each restore, to the run's end, has the state hash of the unbroken run, and the facts of 7.5 are the same at every tick | none |
| C1 | 20,000 ticks held at 10 km/h (accelerator 0.3 below it, none above), no raised box, the whole of `Sim::step` timed; seven rounds, the four options and today's lines alone in turns, the order moved on by one each round | for each option, W1 with its facts' casts included: its median − the median of today's lines alone ≤ 5 microseconds a tick | none |
| C2 | The same with the right wheels on Row(0.12), steering by 0.5 per metre of sideways offset, at most 0.1, back toward the start line | median ≤ 50 microseconds a tick, the mark of T-2151's H8 | none |
| C3 | The Washboard at 30 km/h (held as in C1) for 720 ticks, every tick timed by itself; seven rounds, the options in turns | for each option: the median over its ticks in which some wheel had the edge fact ≤ 50 microseconds, and those ticks are more than a third of all | none |
| C7 | The district with its traffic. The FL4 drive, every tick timed by itself; seven rounds, the four options and today's lines alone in turns, the order moved on by one each round; for each line and tick, the least of its seven times | for each option: the median over the 4,800 ticks of (its time − that of today's lines alone) ≤ 5 microseconds, C1's allowance. Printed too: the 95th centile of those differences, the median tick of today's lines, and the number of colliders in the world at the drive's end | none |
| U1 | Every run | every number finite. In every run of a gate or of a behaviour mark also: pitch and roll within 20°. A run that is recorded only prints its largest pitch and roll | none |
| T1 | The standing fact. E1, E2, D1 and the Row drive, every wheel and tick, against plain arithmetic from the box the program placed: the point where the wheel's suspension line meets the plane of the box's top lies on the top, within the ray's reach | the fact is true exactly then, and names the box's border; ticks in which that point is within 0.002 m of the top's outline are left out | none |
| T2 | The edge fact. E1 and E2 at 12 cm and D1, the front wheels, every tick, against plain arithmetic from the box the program placed and the wheel's hard point and suspension direction (so that the body's pitch is in it): s_e is the suspension length at which a circle of the wheel's radius, its centre on the suspension's line, first touches the edge's line coming from above; s_r is the length the wheel's own ray gives on the surface the suspension's line meets, the road or the box's top (the distance along the line, less the radius) | where the suspension's line meets the road: true at every tick with s_e < s_r − EPS − 0.002, false at every tick with s_e > s_r − EPS + 0.002 or with no s_e within the wheel's reach; where it meets the top more than 0.002 m inside the top's outline: false. Where true it names the box's border | none |
| P1 | Pieces under the wheels. The Row drive of C2 for 1,200 ticks on Row(0.12) and on one box 1.2 × 0.12 × 950 m in its place | at every tick the position within 0.001 m and the heading within 0.01°; the facts the same at every tick; no edge fact in either | none |
| P2 | Order. The Row's 95 boxes put into the world from the far end first, against the near end first | as P1. Whether the body's pose and velocity were the same bit for bit is recorded (expected: yes) | none |
| P3 | An edge at a joint. E2 at 12 cm with the block made of two boxes that meet on the plane x = 0.78 (through the right front wheel's centre), one border, against the one box | at every tick of 120 the position within 0.005 m and the heading within 0.05°; each front wheel first stands on the kerb within one tick of the other world's; the facts name the same border | none |
| P4 | A face across joints. F1 with the Side made of 100 boxes of 1.2 m along z, one border, against the one box | at every tick of 240 the position within 0.005 m and the heading within 0.05°; each right wheel's edge fact begins within one tick of the other world's and names the same border; no wheel has the standing fact in either | none |
| P5 | Seeded cases at the thresholds and across joints, with no car: 2,000 wheel poses, each asked of one solid and of the same solid in pieces (below) | below | none |
| MG1 | A body that can move under the rear wheels while a front wheel is on an edge: kinematic (below) | below | none |
| MG2 | The same with a dynamic body | as MG1 | none |

FL1, FL2 and FL4 pass by construction if the casts change nothing in the world. They are run because rule 6 rests
on that "if". T1 and T2 are the same arithmetic under every option; they are gates because the fault engine's
whole view of a kerb rests on them. P1 to P4 are set as closeness, not as equal bits: a ray or a sweep against a
box works in that box's own frame, so two boxes that describe one surface need not round alike. P4 asks nothing of
the overlap: that is F2's, in the one world F2 is set in.

**The seeded cases (P5).** A handful of drives over pieces can miss a change of a fact that happens only near a
threshold. So the function of steps 2 and 3 (6.1) is asked directly, for the sedan's front wheel (radius 0.32,
half width 0.105, hard point 0.45 m above the road, the front suspension's reach), with poses from a generator
written in the program and seeded with 2241; the README gives its lines, and no dependency is added.

- Family 1, an edge at a joint: Block(0.12, 90°) as one box, and as two boxes that meet on a plane along the
  path, one border. 1,000 poses: the hard point before the face by 0.2357 to 0.2598 m (within 0.01 m of x_e or of
  x0); the wheel's centre plane within 0.15 m of the joint's plane; the axle turned about the vertical by up to
  5° either way; the suspension's line leaned sideways by up to 5° either way.
- Family 2, a face at a joint: Side(0.12) as one box, and as P4's 100 boxes. 1,000 poses: the suspension's line
  upright; the heading 1° to 10° toward the face; the wheel placed across the path so that, standing on the road,
  the forward point of its outer rim at the kerb's height is within 0.01 m of the face's plane, on either side of
  it; the hard point within 0.15 m of a joint, measured along the face.

For each pose and each of its two worlds: whether the sweep hit, s_sw, n, the point p_c of step 7, s_ray, which of
the two answers, and the two facts with their border. A pose is **at a threshold** when, in either world,
s_ray − s_sw is within 0.0005 m of EPS, or (p − q_r) · n_r is within 0.0005 m of EPS, or n · (−d) is within 0.0005
of 0.02.

Pass: in every pose not at a threshold, the same answer and the same facts with the same border in both worlds;
and in every pose in which the sweep answers in both, s_sw within 0.0005 m, p_c within 0.001 m and each component
of n within 0.002. Control: against the same solid made 0.001 m higher, s_sw differs by more than 0.0005 m in at
least nine tenths of the poses in which the sweep answers in both; if not, the comparison shows nothing and P5 is
failed. Printed: the largest of each difference; the number of poses at a threshold, and how many of those differ
in the answer or in a fact.

**The moving-ground runs (MG1, MG2).** The world is the flat with Block(0.12, 90°) and a Slab whose centre lies on
the car's path 2.90 m before the block's face. A car is settled at rest with the brake, its front axle 10 m before
the face. Then, between two ticks, its body is moved along its path (its position set and nothing else) until the
front wheels' centres are 0.20 m before the face, which puts the rear axle over the slab's centre; the slab's body
is given 1 m/s along the car's heading (rigid_body.rs `:1016`); every pedal is released; 30 ticks follow. At that
place a front wheel's sweep is 0.050 m shorter than its ray (δ of 2.3 at 0.20 m, calc.), so a sweep answers for
both front wheels, and the rear wheels' rays hit the slab. The slab stays under the rear wheels and behind the
front ones for the 30 ticks (it travels 0.5 m, calc.). Each run is made as today's lines alone and as each option,
with the slab on its moving body, and again with the slab on a fixed body.

Pass, with the moving slab, for every option: every tick's state hash equals that of today's lines; both front
wheels have the edge fact at the tick of the placing. For W2, W2n and W3 also: no tick used plates, and the ticks
given back for the reason "a body that can move" are exactly the ticks in which a sweep answered, the tick of the
placing among them. Two controls; if either shows no difference the gate shows nothing and is failed. With the
fixed slab, W2, W2n and W3 each differ from today's lines at some tick: a fixed body under a wheel does not give
the tick back. And today's lines with the moving slab differ at some tick from today's lines with the fixed one:
the library does read the body under the wheel.

Recorded with the costs: C5, the drive of C2 in the Street (the cost with thousands of pieces beside the path); C4,
the Row drive with 1, 2, 4 and 8 Rows laid in the same place, each moved along the path by 10 m divided by their
number, so that every wheel has that many boxes under it (the cost for each box a sweep must try); C6, 200,000
repeats of one wheel's sweep and ray at the right front wheel's place on the Row, and 20,000 builds of the plates'
set and tree for 4 and for 20 plates (the parts from which the cost of twenty wheels is calculated); the
snapshot's length for each option (it must not differ; a difference is reported); min, median and max of every
timing; the largest sideways offset in C2.

**The edge**

| # | Manoeuvre | Recorded reductions | Pass mark | Expected to fail |
|---|---|---|---|---|
| E1 | Block(h, 90°), h = 0.08 and 0.12; 3 km/h, coasting; 300 ticks | where the front axle ends; g of the front wheels | no front wheel ever stands on the kerb (503 J cannot pay 683 J or more) | W1, W2 |
| E2 | Block(h, 90°), h = 0.08 and 0.12; 15 km/h, coasting; and the same drive with no block | forward speed when the front axle is 1.5 m past the face plane, with and without the block | both front wheels stand on the kerb within 60 ticks of first touch; the block costs at least 0.10 m/s at 0.08 and 0.15 m/s at 0.12 (the energy's least is 0.115 and 0.173; calc. about 0.5) and at most 1.05 m/s (four ticks of the cap on two wheels at the steepest lean) | W1, W2 (the cost is below the least) |
| E3 | Block(0.12, 90°), 5 km/h, coasting | the largest loss of forward speed in one tick, as m/s², in the 30 ticks from first touch | between 5.0 and 15.5 m/s² (7.1 is the standing push with no damper at the first tick; 15.3 is the cap on two wheels) | W1, W2 |
| E4 | The E2 and E1 runs at 12 cm, front left wheel, every tick in which the wheel's centre, placed at the asked length, is before the face by less than x0 | the lift asked, against δ of that centre's own distance from the face (2.3) | within 0.007 m at every such tick (EPS, which a ray's answer may leave unasked, and 0.002) | W1 |
| E5 | Block(0.12, 45°) and Block(0.12, 30°): at 2 km/h and at 15 km/h, coasting | g of the right front wheel | at 2 km/h it never stands on the kerb (224 J cannot pay 515 J); at 15 km/h it stands on it within 60 ticks of first touch | W1, W2 (2 km/h) |
| EN | The E1, E2, E5 and F1 runs | the largest rise of mechanical energy above its value at the tick before first touch | at most 100 J. A wheel's lift is taken up only above EPS, which leaves up to 21 J a front wheel unpaid at that tick, and one tick's step adds about as much at walking pace (calc.); the ray's jump on two wheels is 875 J and on one 437 J (2.3) | W1, W2 |

Recorded only: the E1 drive at 0.025, 0.05 and 0.15 m, and at 5 km/h for all five heights (mounted or not, the
speed after; at 0.15 the body's underside is at the kerb's height, so those runs start as B1 starts, with the
body's front 0.5 m before the face, and what the body does is part of the record); from rest with the front wheels
0.05 m before first touch and the accelerator fully pressed for 300 ticks, at 0.08 and 0.12 m (mounted or not: by
calculation the sedan's 5,000 N cannot pass the 10.7 kN of 2.3 from rest); the speed of every E run at first
touch; the residual rocking after E1; the largest nose-down and nose-up pitch and the largest roll of every E run;
for every run that mounts, the mechanical energy 1.5 m past the face against its value before first touch (above
the bump travel the wheel is drawn sunk and the spring lifts the body with work the car's motion has not paid:
this number says how much). And **E1, E2 and E5 at 30° and 15 km/h, all at 12 cm, once more under W2n and W3
without step 7 of 7.2** (the suspension's impulse left at the library's point): mounted or not, the speed cost,
the pitch and roll as above, and whether the body touched the block. This is the size of what step 7 changes; it
decides nothing.

**The face**

| # | Manoeuvre | Recorded reductions | Pass mark | Expected to fail |
|---|---|---|---|---|
| F1 | Side(0.12), heading 5°, 8 km/h, coasting, 240 ticks | g of the right wheels | no right wheel's g ever exceeds 0.03 m: a tyre's side on a face is not lifted (the sideways energy is below 30 J) | W1, W2; W2n may |
| F2 | The F1 run | the overlap of 6.3, for both right wheels, at every tick | at most 0.02 m | W1 (0.105 by `borders.md:318`), W2 |
| F3 | The F1 run | the right front hard point's speed away from the face in the 60 ticks after first touch, against its speed toward it at the tick before | never more than that speed + 0.02 m/s: a kerb does not throw a wheel back faster than it came | none; W2n may |
| F4 | Resting overlap. A car settled 120 ticks at rest with the brake beside Side(0.12), heading 5°, clear of it. Then, between two ticks, its body is moved straight sideways (its position set and nothing else) until the forward rim point of its right front wheel, at the kerb's height, is 0.005 m beyond the face, and every pedal is released for 240 ticks | the speed; the mechanical energy against its value at the tick before the move; the overlap | the speed never above 0.01 m/s; the energy never more than 1 J above; the overlap never grows by more than 0.001 m | W2n (it pushes a standing car), W2 (it lifts one: the sweep there is 0.056 m shorter than the ray, calc.) |
| F5 | Parting overlap. The same placing; at the move the body is also given 0.2 m/s straight away from the face | the right front hard point's speed away from the face; the sum of the face's impulses; the overlap | that speed never above 0.21 m/s: a wheel that is leaving is not pushed; the overlap never grows by more than 0.001 m | W2n |
| F6 | The runs of E1, E2, E3, E5 and F1 | the largest change of the body's velocity in one tick | at most 0.66 m/s (what four wheels at their cap give in one tick, 4 g / 60; a limit this plan sets, since the tyre's friction and the body's own contacts are not under that cap) | none; W2n may |

F4 and F5 place the car only after it has settled, so that no option can push itself clear of the face while the
brake still holds the car.

Recorded only: the F1 drive at 2°, 10°, 15° and 20°, each at 3, 8 and 15 km/h, with for each the ticks a face held,
the ticks it gave way, the ticks in which the face's impulse was at its cap with the largest speed into the face
left after such a tick, the largest overlap, and whether a wheel stood on the kerb at the end (the limits of 7.4
by calculation: a face holds up to 14, 7, 5 and 4 km/h at 5°, 10°, 15° and 20°; it can be passed in one tick above
35, 20, 9 and 2 km/h; above 22° a 12 cm kerb is an edge from the first tick). The three runs at 2° start with a
gap of 0.05 m and last 360 ticks: from 0.15 m a car coasting from 3 km/h never arrives (it needs 4.30 m and stops
within 2.95, calc. from 2.2). Also: the F1 drive at 60 km/h and 5°; the effective inverse mass w at the F1
contact (calc. 0.0015 per kg); the F1 drive against Side(0.20), where the body's side is the first to meet the
face; a car at rest with the brake, parallel to Side(0.12) with its right tyres' sides 0.05 m from the face,
steered to full lock toward it and held for 240 ticks (the front rim reaches the face's plane at about 12° of lock
and would stand 0.074 m past it at full lock, calc.); a car placed parallel to Side(0.12) with its right tyres'
sides 0.003 m from the face and given 0.5 m/s straight sideways into it (from further off the tyres' grip stops it
within about 0.013 m, calc.; a sweep down the suspension meets such a face along a whole chord of the rim at once:
the spec states the limit with this result); the heading after 240 ticks.

**Strips, dropping off, the judged cases**

| # | Manoeuvre | Recorded reductions | Pass mark | Expected to fail |
|---|---|---|---|---|
| N1 | Strip(0.11, 0.16) at 50 km/h, eight phases | for each front wheel, the shortest suspension length while the axle is within 0.5 m of the strip, against its length before | at least 0.01 m shorter, in 8 of 8 phases | W1 (the strip is 0.16 of 0.2315 m) |
| N2 | Strip(0.05, 0.10), the same | the same | the same | W1 |
| N3 | Strip(0.025, 0.05), the same | the same | at least 0.005 m shorter, in 8 of 8 (0.012 in the worst phase, calc.) | W1 |
| D1 | Top(0.12), driving off at 10 km/h, coasting | the largest change of g of a front wheel in one tick; ticks without contact per wheel | at most 0.07 m (the curve of 2.3 gives at most 0.050 at this speed) | W1 (0.12 at once) |
| T3 | The judged cases, from the facts of 7.5: the E1 run at 12 cm; the E2 run at 12 cm; the F1 run; FL1 | which facts each wheel had | E1: each front wheel has the edge fact at some tick and no wheel ever has the standing fact (a touch that is not a mount). E2: each front wheel has the edge fact and later the standing fact. F1: the right front wheel has the edge fact and no wheel ever has the standing fact. FL1: no wheel ever has either | W1, W2 (E1, F1) |

Recorded only: N3 at 56 and at 62 km/h over 32 phases each, with the count of phases in which a front wheel was
not shortened by 0.005 m and the count in which the strip was not met at all, neither by a sweep that answers nor
by a ray on its top (a strip of height h and depth d is met in every phase below 60 × (2 x_e + d) m/s: 58.9 km/h
for this strip, so none unmet is expected at 56 and one or two of 32 at 62, calc.); the largest upward speed
change of the body in each N run; Top(0.12) left with one side's wheels only at 30 km/h. **Braking at a kerb**:
30 km/h toward Block(0.12, 90°), the brake fully pressed from the tick the speed is given, the body's front then
3.0 m before the face. The body's front reaches the face still braking, at about 12 km/h (calc. from 2.2); the
front wheels are a metre behind it and may never reach the kerb. Printed: the lowest height of the body's front
lower edge before the face, the speed and the pitch as the front crosses the face's plane, and whether the body
touches the block. **B1, the body**: Block(0.20, 90°) at 5 km/h, coasting, the body's front starting 0.5 m before
the face: whether the body is in contact, whether a wheel stands on the kerb, how far the body's front goes past
the face plane (expected: contact, no wheel and no first touch, less than 0.05 m, the figure the car's page gives
for an obstacle, `docs/driving-simulator/sim-vehicles/README.md:47`); and in the E3 run whether the body ever
touches the 12 cm block, with its least gap. B1 is the same under every option and so is no mark.

**The research note's claims, measured with W1 and recorded beside each** (`borders.md:314-322`): where the axle is
when the wheel's support changes on Block(0.12, 90°) at 3 and at 15 km/h; the step of the suspension's force there;
whether W1 mounts at 3 km/h; the overlap in F1 when the wheel jumps; the rear wheels' ticks without contact in D1;
the nose's drop under full braking and the height of the body's front lower edge then, from the braking run above
(the note: about 0.08 m and about 0.07 m).

### 6.5 How a mark stays honest

1. Every pass mark is set against a figure worked out beforehand from something other than the options (the
   energy, the cap, the circle of 2.3, the box the program placed), never against another option's output.
2. Every mark names the instrument check that guards it. The check reads the instrument on a case whose answer is
   known. A mark is **void** only when its instrument check failed: then the number means nothing, for any
   option.
3. What the calculation expects of each option is written beside the mark and decides nothing. A run that
   refutes an expectation is a finding: the mark still counts as run, and FINDINGS.md says which expectation
   failed and by how much. This is what lets the rule of section 5 choose W1 or W2 if the research's calculation
   does not hold.
4. A mark must be able to fail. The results table says, for every gate and behaviour mark, which option or which
   control run failed it. A mark that nothing failed is listed as "not shown to tell options apart": it still
   counts as passed, and the spec may not give it as a reason for choosing one option over another. This is the
   fault the vehicles' marks were amended for before their first run: a mark that could pass whatever happened
   (`project/reviews/T-2151/measurements/README.as-written-before-any-run.md:5-7`).
5. A value with no mark decides nothing.
6. The README is frozen before the program compiles. A later addition is written in first, under a heading with
   the time from `date -u`. No mark and no result is edited; a mark that proves badly chosen is said so beside its
   result.
7. Every run is kept whole, the failed ones and the ones a program fault spoiled. The table of marks is made from
   the outputs by a script kept in the folder.
8. The constants of section 7 are part of what is measured. They are not tuned between runs.
9. A mark is read only from a run that reached what it measures. A run that is meant to touch a kerb and does
   not leaves its marks `not reached`: never passed by default, since "the wheel never stood on the kerb" is true
   of a car that never arrived; and never void, since no instrument failed. Whether a run started as written is
   checked from the start's own record (K0-8), and the detector of a touch on runs whose answer is known (IC7).
   Neither looks at what an option did.

## 7. The options as the program builds them

Per tick, in `kerb_spike::update`, for an option other than W1. Wheels are taken in the controller's order.

### 7.1 Roles of colliders

- **The ray** sees what it sees today: everything but the car's own body (copy mod.rs `:333`).
- **The sweep and the face** take raised ground only: a predicate over the collider's own mark (queries `:688-690`,
  `:697-707`; the mark's layout is in section 8). Flat ground is never swept, for rule 6: where nothing is raised
  no sweep can hit, so the tick is today's by construction and not by a tolerance. It is also cheaper: a collider
  that is not raised ground costs a sweep the walk to its leaf and the test of the filter, and no cast (2.1).

### 7.2 Giving the library a contact

1. For each wheel: the hard point `hp` = body pose × `chassis_connection_point_cs`, the suspension's direction
   `d` = body rotation × `direction_cs` (controller `:326-330`), and this tick's axle `a` by the library's own
   formula (`:316-317`; the built code takes its sine and cosine from `fmath`).
2. **The sweep**, cast in every tick for every wheel, whether or not the world holds raised ground: a cylinder of
   half the tyre's width and the wheel's radius (`parry3d-0.31.1/src/shape/cylinder.rs:87`, `:115`: half height
   first; its axis is its own y, turned onto `a`). It starts with its centre one radius above the hard point (so a
   kerb higher than the wheel can reach is still met from above) and is cast along `d` for at most rest length +
   radius, with the library's defaults (2.1). A hit gives s_sw = the distance − radius (the suspension length at
   which the wheel touches), the point p and the normal n on the collider. A hit whose normal is level or nearly
   so (n · (−`d`) ≤ 0.02) is no hit: such a normal carries no weight, and a plate that stood within about a degree
   of the wheel's ray could be missed by it.
3. For each wheel whose sweep met a raised solid, counted as a hit or not, the wheel's own ray is cast, the
   library's query exactly (controller `:336-341`), giving s_ray = its distance − radius, its point q_r, its
   normal n_r and its collider, or nothing. **The sweep answers for that wheel** when it hit and the ray did not;
   or when it hit and both of these hold, with EPS = 0.005 m:
   s_sw < s_ray − EPS (the wheel at its ray's length would stand more than EPS inside the solid), and
   (p − q_r) · n_r > EPS (the sweep's point stands more than EPS above the surface the ray stands on). Otherwise
   the ray answers. The second condition leaves every flat surface to the ray, raised or not. A wheel leans with
   the body, and with two wheels on a 12 cm pavement the sedan leans about 4°: the tyre's shoulder then meets the
   flat top 0.007 m before the ray does (half the tyre's width × the tangent of the lean, calc.). That is no edge,
   and it is not what a wheel on flat ground does today.
4. **If a sweep answers for no wheel, the tick is today's**: the function returns false and copy mod.rs
   `:329-343` runs as it is. This keeps a world with no kerb, and a car in the middle of a pavement, bit for bit.
5. Otherwise the remaining wheels' own rays are cast. **The whole tick is given back to today's lines**, and
   counted by its reason (K0-4), in three cases:
   - a wheel's ray starts inside a collider (impact at 0);
   - a sweep starts in touch (distance 0);
   - a wheel's ray hits a collider whose **body can move**: one that is dynamic or kinematic (rigid_body.rs
     `:784-786`). The library works out the rolling and braking friction against the velocity of whatever body
     the wheel stands on, and the side friction against a dynamic one (controller `:577-588`, `:623-631`,
     `:758-768`). A plate has no body, so with plates that response would be lost; given back, it stays the
     library's. A collider with no body, or with a fixed one, is plain ground and gives nothing back: the
     velocity the library takes from it is zero either way (`:763-766`).

   In a tick given back no sweep is used, for any wheel: a wheel on an edge is then today's ray for that tick.
   The facts of 7.5 are given all the same. MG1 and MG2 measure this for a kinematic and for a dynamic body, each
   with a fixed body as the control.
6. Each wheel gets its answer, a length s and a normal m: its ray's, or its sweep's as the option says (7.3, 7.4).
   **If no wheel takes its sweep's answer** (under W3, when every sweep that answered met a face that holds), the
   library runs on the real world, as copy mod.rs `:329-335`. Otherwise each wheel that has an answer gets a
   plate: a box of half sides 0.05 × 0.005 × 0.05 whose top face has its centre at `hp` + `d` × (s + radius) and
   faces along m. The plates go into a fresh collider set and a fresh broad phase
   (`rapier3d-0.36.1/src/geometry/broad_phase_bvh/mod.rs:181-183`, `:235`), and the library is handed a pipeline
   over them with the real bodies (queries `:152-166`). A wheel with no answer gets no plate. A plate has no body,
   as the ground has none (`world.rs:22-31`).
7. **The suspension's impulse is moved to the contact.** After the library's update, for each wheel that took its
   sweep's answer with a normal other than the suspension's own axis: c = `hp` + `d` × s_sw is the wheel's centre
   against the kerb; p_c = p − ((p − c) · `a`) `a` is the point of the tyre's centre plane nearest the sweep's
   point; q is the library's contact point for the wheel and J = min(`wheel_suspension_force`,
   `max_suspension_force`) × DT (controller `:447-454`). The body gets the torque impulse
   T = (p_c − q) × (m × J) (rigid_body.rs `:1482-1490`). The impulse the library applied at q then acts as if
   applied at p_c: for a contact in the wheel's plane, along the line through the wheel's centre, as on a rigid
   wheel (2.3). The centre plane is taken, not p itself, because a cylinder's rim meets an edge it strikes square
   along a line across the tyre, and the library's point on that line is not a property of the kerb: p_c is the
   same wherever on that line p falls, and whichever of two joined boxes gave it (P3, P5). What that leaves out
   is the tyre's half width as a lever (0.105 m). **The friction is not worked out again**: the library took it
   in this same update, at q and from the turning rate before this correction (section 3). Step 7 moves the
   suspension's impulse and nothing else.
8. W3's face impulses (7.4), wheel after wheel in the controller's order.
9. Then the spin wrap and the drag, as copy mod.rs `:336-343`.

### 7.3 W2 and W2n

- **W2**: where the sweep answers, m is −`d` (the suspension's own axis): the lift alone. Step 7 does nothing.
- **W2n**: where the sweep answers, m is n, with step 7.

### 7.4 W3

Where the sweep answers, let u = n · (−`d`), and U = 0.30.

- **u ≥ U, an edge**: as W2n.
- **u < U, a face.** Let w = Σ n_k² × (inverse mass)_k + (r × n) · (I⁻¹ (r × n)), with r from the body's centre of
  mass to p and I⁻¹ the world inverse inertia (`rigid_body_components.rs:327-332`), and v0 the body's velocity at
  p along n before the library's update (rigid_body.rs `:1577`; negative: approaching). cap is the wheel's own
  `max_suspension_force`.
  - **max(0, −v0) / w ≤ cap × DT: the face holds.** The wheel takes its ray's answer, so it is not lifted. After
    the library's update (step 8), v1 is the body's velocity at p along n with this tick's gravity counted:
    (velocity at p + gravity × DT) · n. The body gets the impulse J = min(max(0, −v1) / w, cap × DT) along n at p
    (rigid_body.rs `:1512-1516`).
  - **Otherwise the face gives way.** No impulse; the wheel takes its sweep's answer with the normal turned toward
    −`d` until its upward part is U: m = U × (−`d`) + sqrt(1 − U²) × (the unit vector of n's part square to `d`),
    with step 7.

Why it is built so:

- **No pushing out.** Plan 1 added a fifth of the remaining overlap to the impulse each tick. That term gives an
  impulse to a car at rest, which adds energy, and it is gone. The face only takes away speed into it, so an
  overlap, once there, is never removed. **How large it gets is measured, not promised.** An impulse below its
  cap leaves no speed into the face, and the overlap is then what the approach made before the face was first
  seen: at most one tick's travel into it, under 6 mm at the 0.35 m/s a face can hold (calc.). But the cap does
  not make that a rule. The choice of holding is made from v0, the speed before the library's update, and the
  impulse is sized from v1, the speed after it, and the library's drive, brake and friction lie between the two.
  So an impulse can reach its cap and leave speed into the face, and the overlap then grows on, until the speed
  is gone or the next tick's v0 is too large for the face to hold. The program records for every tick whether
  the impulse was at its cap and the speed into the face left after it (6.3). F2 and F4 are the marks, and the
  spec gives the measured largest overlap and the count of capped ticks, not the 6 mm.
- **It cannot add energy.** The step adds the tick's gravity to the body's velocity once (one sub-step a tick,
  `driving-simulator/crates/sim-core/src/world.rs:18-21`; gravity is a force of the step,
  `rapier3d-0.36.1/src/dynamics/rigid_body_components.rs:1054-1055`), and an impulse and that addition can be taken
  in either order. So an impulse given before the step acts as one given on the velocity with gravity counted. On
  that velocity the body's speed into the face is v1, and an impulse J with 0 ≤ J ≤ −v1 / w changes the energy of
  motion by J × (v1 + J × w / 2), which is never above zero. A wheel that is not approaching gets none (F5).
- **After the library, with gravity counted.** After the library's update a standing car carries its
  suspension's upward push for the tick and not yet the tick's gravity (0.16 m/s upward, calc.). Read without
  gravity, a face whose normal has an upward part would see a wheel leaving it that is in truth pressing into it
  at up to u × 0.16 m/s, and the tyre's grip could walk the wheel into the kerb at that speed.
- **The choice of holds or gives way is made before the library's update**, from the car's true velocity, because
  it decides which answer the wheel takes into the library.
- **U** is the sedan's front wheel's standing load over its cap (2.2): below it the capped force cannot carry even
  the standing load along that normal. The rear wheel's ratio is 0.20, so 0.30 is no less than the ratio of any
  wheel of the sedan. For a vehicle with another ratio U is not known: section 4, point 8.

By calculation (to be read against the recorded F runs): a 12 cm kerb met below about 22° begins as a face for a
front wheel; the face holds while the speed into it is below cap × DT × w (0.35 m/s: 14 km/h at 5°, 7 at 10°,
5 at 15°, 4 at 20°); the stretch of rim on which the contact is a face is x_e − x_U long, where
sin²α_U = sin²φ (1 − U²) / (sin²φ + U² cos²φ) and x_U = r sin α_U, and the car passes it in one tick above
60 × (x_e − x_U) m/s (35 km/h at 5°, 20 at 10°, 9 at 15°, 2 at 20°). So below about 18° a face that would hold
is never passed unseen; between about 18° and 22° it can be, at 1 to 4 km/h, and the wheel is then carried as an
edge with u just above U.

### 7.5 What a wheel tells the fault engine

Two facts for each wheel, each tick, worked out from this tick's sweep and own ray before the library runs, **the
same way under every option, and in every tick**: also in a tick that is given back to today's lines (7.2, steps 4
and 5). What answers for the suspension does not change what the wheel touches.

- **Edge**: the wheel touches a border's edge or face. True exactly when the sweep answers for the wheel by step 3
  of 7.2. With it: the border's identity from the mark of the collider the sweep hit (its source and its number,
  section 8), the upward part u of the contact's normal, and the body's speed at the contact along the normal.
  Under W3 also: whether a face held or gave way, and the face's impulse.
- **Standing**: the wheel stands on raised ground. True when the wheel's own ray hit a raised collider within its
  reach. With it: the border's identity from that collider's mark.

A wheel climbing an edge has the first and not the second; a wheel on a pavement has the second and not the first;
a wheel rolling off has the first again. A wheel on a low pavement that touches a higher one has both, for two
borders.

What the facts are not:

- **Not events.** A fact holds for one tick and needs no memory. That a touch began, that it ended, how far the
  car drove mounted: that is judging, and it needs the tick before. It is the fault engine's, kept in the fault
  engine's state, which the snapshot holds and the restore checks, as its touch memory is today
  (`judge.rs:174-175`, `:267-270`, `:543-560`). The spec's second criterion asks T-2243 for the tests: a run
  resumed during a touch raises no second fault, a distance driven mounted goes on from where it was, a reset
  clears both.
- **Not the library's `ground_object`.** After a tick that used plates it names a plate of a set that no longer
  exists, and the snapshot holds that value (controller `:236-251`). The library itself reads it only inside the
  update that set it (2.1), so a restored run goes on the same (SA2 restores at such a tick). The spec forbids
  reading it; nothing reads it today (2.1).
- **Not a collider's handle.** A border is named by the number its colliders carry, the same on every piece of one
  border, so that how a border is cut into solids cannot change what is judged (P3, P4, P5).

### 7.6 The constants

They are the design's own and go into the spec with these reasons: EPS 0.005 m, used twice in step 3 of 7.2 (it
is far above the sweep's rounding, which K0-5 and P5 measure; its price is the limits of section 8 that carry
x_e); U 0.30 (7.4); the least upward part of a normal that counts as a hit, 0.02 (step 2 of 7.2); the plate's
sizes (a detail of the method, K0-4); the mark's layout (section 8). Plan 1's 0.2 is gone with the pushing out.

## 8. The spec's outline

Sections as the template writes them (`project-tracker/packages/core/src/specs.ts:124-139`) and as
`SPEC-sim-vehicles.md` fills them:

- **Goal**: a kerb is felt at its edge, held at its face and not missed when narrow, the same in every replay.
- **Scope.** In: the wheels of the player's sedan against raised ground; what each wheel tells the fault engine;
  the mark a raised solid carries. Out: the traffic's vehicles (boxes, section 4, point 7); a vehicle other than
  the sedan on raised ground, until the marks were run with it; damage; the borders' kinds and heights as data;
  the height of an exercise's kerb as data; the judging and its memory; slopes; sounds and screens (named in
  section 12).
- **Design**: the chosen option as section 7 gives it, with its constants and their reasons; the plate as a
  stand-in and what the design does about each thing it does not carry (section 3), the friction's place and the
  order inside a tick among them; the roles of 7.1; the mark; the tyre's width becomes a value the physics reads
  (the live file says "drawing only" at `driving-simulator/data/vehicles/sedan.toml:47`; a twin tyre's width is
  the pair's, which SPEC-sim-vehicles' file must then give: named, not decided); the facts of 7.5 and what they
  are not; the limits, each with its measured number; the alternatives of section 3 with the reasons; the
  research's claims as measured.
- **The mark** (part of the Design). Role and identity are written on the collider itself, in the 128 bits of its
  `user_data`, so that they are in the state, the hash and the snapshot (2.1). A collision group would say
  raised or not, and could not say which border; no collider of the game uses either today (2.1). The layout:
  bits 0 to 7, the role (0 none, as every collider has today; 1 raised ground); bits 8 to 15, where the border
  comes from (1 the world's network, 2 the exercise); bits 16 to 47, the border's number within that source;
  every other bit zero. One border has one number, on every solid that stands for it. Until T-2234 gives the
  borders identities of their own, a network border's number is its area's index in the network's list of areas,
  and the one kerb an exercise can have is number 0. The numbers are fixed by the world and the exercise, which
  a snapshot and a replay already name, so they are the same in every run.
- **Limits the spec states, each with its number from the runs**:
  - a rigid wheel is harder than a tyre (no source for the difference: the research found thin evidence,
    `borders.md:337-350`); the sedan mounts a 12 cm kerb only with a run-up (the recorded runs from rest and at
    5 km/h give the threshold);
  - above the bump travel the wheel is drawn sunk and energy is not kept;
  - above 60 × x_e m/s (53 km/h at 12 cm) a kerb met square can be mounted in one tick with no tick of edge
    contact between;
  - a strip of height h above EPS and depth d has an answer in every phase below 60 × (2 x_e + d) m/s, for a
    strip met square on a level road at a steady speed; a rise of 5 mm or less has no edge and is taken by the
    ray as a step, as today;
  - a face: seen below about 22°, held below the speed of 7.4, passed unseen between about 18° and 22° at 1 to
    4 km/h; not seen while its normal is within about a degree of level, which lets the rim's tip about a
    millimetre into a kerb met at under 1.4° (calc.); no friction along a face; a wheel carried straight
    sideways, or steered into a face at rest, as the recorded runs show;
  - an overlap with a face is never pushed out: the measured largest, in F1 and in the recorded F runs, with the
    count of ticks in which the face's impulse was at its cap and the speed into the face left then;
  - on a flat surface, raised or not, a wheel is its ray: the shoulder of a wheel that leans with the body is not
    felt (0.007 m with two wheels on a 12 cm pavement, calc.);
  - in a tick in which a sweep answers, the tyre's friction and the damper's speed are taken at the library's
    point and before the suspension's impulse is moved: at a 12 cm kerb's first touch a rolling or braking force
    acts 0.12 m, and a side force 0.28 m, from where the contact is (calc., 2.3), and the tyre's half width is no
    lever;
  - a tick in which a wheel's ray meets a body that can move, dynamic or kinematic (a knocked cone, a traffic
    vehicle), is today's tick: no sweep is used in it for any wheel, and the facts are still given;
  - every face is as its collider is;
  - measured for the sedan only: U, the behaviour marks and the measured cost are the sedan's.
- **Acceptance criteria**: three, one per filed task (one task may track one criterion only, section 9). Each
  criterion's first line ends with its task's id as a comment; continuation lines are indented two spaces:
  1. **The wheels meet raised ground** `<!-- T-2242 -->`: raised ground is built from the network by one
     construction: the same network gives the same solids, in the same order, with the same marks, and each
     border keeps one number on all its solids. Until the border data of T-2234 says otherwise that is the
     pavements and the blocks at 0.12 m, and painted medians and the training ground stay flat (2.6). The flat
     district and the raised district are two worlds with two fingerprints, and a snapshot or replay of one is
     refused on the other; a restored state whose raised solids or their marks are not the ones its world builds
     is refused (evidence: `crates/sim-core/tests/world.rs`). Every wheel of the sedan meets raised ground by the
     chosen option, and the marks of `project/reviews/T-2241/measurements/README.md` hold on the built code: the
     behaviour marks, T1 to T3, P1 to P5 with the seeded cases drawn across the joints of the built solids, and
     MG1 and MG2 (evidence: a new `crates/sim-core/tests/kerb.rs`). The cost marks C1, C2, C3 and C7 hold on the
     built code, measured in the same form: the command, the machine, the toolchain, the date and the load
     beside each run (evidence: the measurement's outputs, kept as this task keeps its own). Two runs over a
     kerb are equal tick by tick, and a run resumed from a snapshot taken on a kerb equals the unbroken run
     (evidence: `two_runs_over_a_kerb_are_equal` and `a_run_resumed_on_a_kerb_equals_the_continuous_run` in
     `crates/sim-core/tests/determinism.rs`, in the form of its `:79-87` and `:123-141`). A world with no raised
     ground steps bit for bit as before (evidence: the compare of `project/reviews/T-2151/baseline/README.md`).
     Each wheel's two facts are in what the tick gives the fault engine, and nothing reads the library's cached
     ground object.
  2. **Kerbs are judged from the wheels** `<!-- T-2243 -->`: "Touched the kerb" from a wheel's edge fact on any
     kerb, "Mounted the pavement" from a wheel's standing fact, with the distance driven so. A wheel stopped
     square against a kerb is a touch and not a mount. What the judging remembers between ticks is in the fault
     engine's state: a run resumed from a snapshot taken during a touch or while mounted raises no second fault
     and continues the distance, a reset clears both, and a restored memory that does not fit the world is
     refused (evidence: the fault engine's tests and a recorded drive).
  3. **An exercise's kerb is raised ground too** `<!-- T-2185 -->`: the kerb of a parking exercise gets a height
     as data of the exercise, with its source and grade; a kerb with no height stays paint, as today. A kerb
     with a height is one solid, built at a fixed place in the exercise's order of obstacles, with the mark of
     raised ground, the exercise as its source and its own number. A restored state whose kerb solid or mark is
     not the one its exercise builds is refused. A wheel driven onto the kerb lifts the car, the same in a
     replay (evidence: `crates/sim-core/tests/exercise.rs`).
- **Performance notes**: the measured cost per tick of every option in C1, C2, C3 and C7 and in the Street. Each
  number stands with its command, its machine (the processor's model and count and the system's version, as the
  runner's head prints them), its toolchain, its date (`system-model.md:170-174`) and the load beside the run;
  and the snapshot's size. The cost model, with no promise it does not measure. For each wheel of the player's
  combination: one walk of the tree that holds every collider of the world; a test of the filter for every leaf
  the walk reaches (the ground's box always; a traffic vehicle's or an obstacle's box when the swept wheel's box
  overlaps it); one iterative cast for every raised solid among those leaves (C4 gives the cost of each); then
  one ray when the sweep hit. In a tick in which a sweep answers also: a ray for every wheel, the plates and
  their tree, and the library's update (C3, C6). No cast is made against a traffic vehicle, but the walk is
  longer in a world with more colliders, and C7 gives what that costs in the district with its traffic. Two
  kinds of evidence, kept apart wherever a number is given: measured, the sedan's four wheels; calculated from
  C6's parts and not measured, twenty wheels, the most a combination has. The honest limits above.
- **Authorization notes**, in the form of `SPEC-sim-vehicles.md:784-795`: one player, one machine, no account and
  no personal data. Nothing a client sends selects the wheel's rule or a kerb's height: both are the build's and
  the world's data, so a device setting cannot change what is judged (`system-model.md:130-138`). A snapshot is
  input from outside: the design adds no state of the wheel's own, but it adds meaning to fixed colliders (raised
  or not, which border), and today's restore checks none of them (2.1). So the restore must refuse a state whose
  raised solids or marks are not what its world and its exercise build (criteria 1 and 3), and the fault
  engine's new memory is checked as its touch memory is (criterion 2).
- **Boundaries note**, in the form of `SPEC-sim-vehicles.md:797-822`. Owns: the wheel's contact and its two facts,
  in sim-core's `vehicle/` (the one module with a directory, `docs/driving-simulator/modules.md:137-139`), and
  the mark's layout. Consumes: the physics world's colliders through the library's query pipeline, with the mark
  on the collider; nothing of the road network's types and nothing of the exercise's. Raised ground reaches the
  wheel only as colliders. The world's builder makes them from the network's areas
  (`driving-simulator/crates/road-network/src/lib.rs:233-249`) in a fixed order: that builder is T-2242's, and
  the border data it will read is T-2234's. The exercise makes its kerb's solid where it makes its other
  obstacles (`driving-simulator/crates/sim-core/src/exercise.rs:250-276`): that is T-2185's. Gives: the two
  facts, through the tick, to the fault engine, which owns every memory of them. What another implementation
  must provide: for a wheel's pose, shape and reach, at most one contact (a length along the suspension, a unit
  normal, a point, the surface's identity), the same bits in every run, with no state or with state in the
  snapshot, under the cost marks; the two facts; and the mark. Data that would migrate: none of the wheel's; the
  world's data gains raised or flat under its fingerprint, and an exercise's kerb gains a height (section 10).
  Blast radius: `Vehicle::update`, the world's builder, the exercise's obstacles, the restore's checks, what the
  tick gives the fault engine. Decisions that fixed the seam: none recorded; the choice is this spec's, reviewed
  as T-2241.
- **Verification**: the measurements' folder; the tests each criterion names; the recorded drives of section 11.

## 9. The tracker question: a criterion tracked by a task that exists

The tracker has a way, and it needs no sync:

- A criterion's task is read from a comment at the end of its line: `<!-- T-2242 -->`
  (`project-tracker/packages/core/src/specs.ts:30`, `:145-189`; the documented form is
  `docs/tooling/specs-and-designs.md:36-41`).
- For a criterion that names a task, the sync takes its first branch and returns before the code that creates a
  task (`specs.ts:495-513` against `:514-529`). So a later `track specs sync` creates no second task.
- What that later sync will still write: it sets the criterion's text as a quote in the named task's body when the
  task's first quoted line differs or is missing, and logs a system line (`specs.ts:503-510`, `:450-454`). None of
  T-2242, T-2243 and T-2185 has a line starting with `> ` today, so the quote is added to each body.
- One task may be named by one criterion only: a second naming is reported, stops certification and is an error of
  `track check` (`specs.ts:497`, `:316`, `:443-447`; `project-tracker/packages/core/src/check.ts:269`). Hence three
  criteria.
- To count at certification each task must also link the spec (`specs.ts:317`;
  `docs/tooling/specs-and-designs.md:49-53`). T-2242 and T-2185 link none today (`project/tasks/T-2242.md:19-20`,
  `project/tasks/T-2185.md:17-18`), and the sync does not add a missing link.

**What the coordinator does after a clean review, in this order; the builder does none of it** (it may not write
under `docs/`, to another task, or run the sync):

1. list `SPEC-sim-kerbs` under `spec:` of the capability's page, which lists only `SPEC-sim-vehicles` today
   (`docs/driving-simulator/sim-vehicles/README.md:14-15`), or write the planned page the check asks for;
2. put the spec into `links.spec` of T-2242, T-2243 and T-2185;
3. `track specs sync SPEC-sim-kerbs`, which writes the three quotes and creates no task;
4. `track build`, which writes the views;
5. `track specs status SPEC-sim-kerbs live` (`docs/tooling/specs-and-designs.md:54-56`), before T-2242 starts.
   Each of the commands of steps 3 to 5 writes the spec's status block and the index again by itself
   (`project-tracker/packages/cli/src/program.ts:1340`, `:1548`, `:1287-1288`;
   `project-tracker/packages/core/src/specs.ts:342-361`, `:395-410`), so the block is right after the last of
   them, and `track check` is run then;
6. **record what T-2242 waits on.** Today it depends on this task alone (`project/tasks/T-2242.md:13-14`). Its
   way of keeping the recorded drives (section 11) needs raised or flat to be world data under the fingerprint,
   and where that data sits is the roads' design, T-2234 (section 10), which is not started and depends on
   nothing (`project/tasks/T-2234.md:6`, `:13`). So one of three is recorded before T-2242's district part
   starts. T-2234 becomes a dependency of T-2242. Or T-2242 is split: the wheel's contact and its facts are
   tested on solids the tests place and change no shipped world, so they can start at once, and the district's
   raised ground waits for T-2234. Or an interim form of the data is decided, as a technical design decision.
   The planner's recommendation: the dependency; and the split if kerbs under the wheels are wanted before the
   roads' design is done;
7. **record what T-2185's kerb half waits on.** T-2185 depends on nothing today
   (`project/tasks/T-2185.md:13`). Its cone half needs nothing of this design but step 5 of 7.2. Its kerb half
   (criterion 3) needs the wheel's contact that T-2242 builds: T-2242 becomes its dependency, or the task is
   split.

What `track check --no-git` is expected to show after the build; the builder reports whatever it shows:

- `spec.page` for SPEC-sim-kerbs: a draft whose work is in a milestone and which no capability page lists
  (`check.ts:284-304`). T-2185 is in milestone sim-slice (`project/tasks/T-2185.md:10`).
- `spec.stale` for it: the status block under the title is written by the commands of steps 3 to 5, none of which
  the builder runs, and the builder does not write it by hand (`check.ts:271`; `specs.ts:342-361`).
- Not expected: `spec.untracked`, `spec.unknown`, `spec.duplicate` (`check.ts:266-269`), and `spec.draft-work`
  (`:279`; it will appear if T-2242 starts while the spec is a draft: the reason for step 5).
- This list is what the code read here gives; a new delivery task can leave other tool-written blocks behind the
  registry, and such a line is reported too, not explained away.

## 10. What the design needs from work not yet done, and what is not its to settle

- **Borders as data (T-2234).** The design needs, for each raised area: that it is raised, its height and its
  outline, as convex solids (a mesh's inner edges would give leaning normals on a flat top; K0-5's check is
  repeated on T-2242's colliders); the same identity on every piece of one border (7.5; P3, P4 and P5 measure
  that a joint changes nothing); for a face that is not vertical (battered kerbs, `borders.md:133`; droppers,
  `:132`), a solid with that shape, which the sweep takes as it is.
- **Raised or flat under the fingerprint (T-2234 designs it, T-2242 builds it; a condition of section 11's
  way).** Today an area has a kind and a polygon and nothing else, and the fingerprint is a hash of the network's
  bytes (2.6). Before T-2242 keeps a flat world for the recorded drives, whether an area is raised, and how high,
  must be data that the fingerprint covers, with the pack's format version raised as its comment asks
  (`pack.rs:10-12`), so that the flat district and the raised district are two worlds a snapshot can tell apart
  (rule 5, `system-model.md:108-122`). Where that data sits is T-2234's design. Criterion 1 holds the check, and
  **the order of the work is the coordinator's step 6 of section 9**: T-2242 names only this task as what it
  waits on, and this design cannot give it that data.
- **What T-2242 may assume until T-2234 decides.** Raised: the areas of kind pavement and block, by the 0.12 m
  they are drawn at, with a vertical face at the area's edge and no dropped kerbs. Flat: medians, which are
  painted carriageway and drawn as asphalt, and the training ground (2.6). T-2242's first item also names
  islands (`project/tasks/T-2242.md:61`); the network has no such kind today, so there is none to raise. A stated
  limit of that build. A border's number, until T-2234 gives it one: its area's index in the network's list
  (section 8).
- **The drawn kerb stone.** The game draws a stone 0.13 m high and 0.18 m wide along a pavement's edge, 0.01 m
  above the pavement, from its own arithmetic and not from the network (2.6). With the physics' edge at 0.12 m a
  wheel on the stone is drawn 0.01 m into it. Either the stone is drawn at the pavement's height, or the border's
  data gives the stone as a solid of its own at 0.13 m: the design takes every solid as it is and works with both.
  Which, is T-2234's (the border's height as data) and T-2242's (what is built and drawn). Named, not decided.
- **An exercise's kerb (T-2185).** Today it is a rectangle and a distance: no height, no solid, no identity, and
  its type refuses any other field (2.6). So it does not "have a height" that the physics could use, as plan 2's
  criterion read. The design needs three things of it, and criterion 3 asks T-2185 for them. A height, as data of
  the exercise, with its source and grade as every number has (`system-model.md:139-149`). One solid with the
  mark of section 8, built at a fixed place in the exercise's order of obstacles (`exercise.rs:250-276`). And a
  restore that refuses a kerb solid or mark that is not the exercise's. Raised or flat is then the exercise's own
  data: a kerb with no height stays paint. The height's value is not this design's: the research's common upstand
  is 0.12 m (`borders.md:131`); named, not decided. Rule 6 meets this too. Three recorded drives use the exercise
  with a kerb, two of them among the baseline's 27 (`project/reviews/T-2151/baseline/drives.tsv:22-23`;
  `baseline/added-T-2202/drives.tsv:4`), and `parallel-faults` drives onto the kerb (2.6): its path changes once
  that kerb is a step. Whether those drives keep a kerb with no height or are recorded again is T-2185's question
  and, where a drive must change, the owner's: the same question as section 11's for the district.
- **The judging (T-2243)**: thresholds, countries' rules, the allowed cases and every memory between ticks are its
  own; the design gives the two facts of 7.5. Today's "touched the kerb" is read from the body's outline over the
  kerb's rectangle (2.6); what becomes of that reading beside the wheels' facts is T-2243's.
- **Slopes (T-2238)**: the seam of section 8 is where a ground from data would answer for the ray. A normal that
  leans on a slope meets the same point-of-action question as 2.3; step 7 of 7.2 is written for a sweep's answer
  only, so today's ray on today's flat ground is untouched.
- **Solid things (T-2244)**: buildings, posts and barriers stop the body; they are not raised ground in the sense
  of 7.1.
- **Cones that move (T-2185), and anything else that moves.** A wheel whose ray meets a dynamic or a kinematic
  body gives the tick back to today's lines (7.2, step 5; MG1, MG2). No body but the player's is dynamic today,
  and the traffic's moving vehicles are kinematic (2.1), so the rule matters today only where a wheel's ray could
  meet a traffic vehicle, and first matters for cones when T-2185 builds.
- **Other vehicles.** A vehicle other than the sedan on raised ground needs the marks run with it and a U of its
  own (section 4, point 8). No task for it is filed here; it is named in the handoff.
- **Damage after a hard strike**: the owner's open decision (`city-plan.md:191-193`). Assumed: none, as today. If
  damage is wanted, the facts of 7.5 already carry what a rule would read (the wheel, the speed along the normal,
  the impulse, the kerb), and the damaged state would be new state in the vehicle, with the snapshot and the
  checks that follow. If not, nothing is added.
- **Countries' heights and which borders a street has**: data, T-2234. **Which country's test is first**: D-0164.
- **No live spec changes.** The tyre's width for twin tyres is named in section 8 for SPEC-sim-vehicles' owner.
- **T-2203 and T-2242 touch the same function.** T-2203 has changed the module already (2.5); T-2242 builds on
  what stands when it starts, and runs the marks on that.

## 11. Recorded drives

This task changes no drive. For the 27 of `project/reviews/T-2151/baseline/` (rule 6, `system-model.md:123-129`;
`project/reviews/T-2151/baseline/README.md:3-5`): every option adds nothing where nothing is raised (7.2, step 4),
and FL1 to FL4 measure it; the baseline compare itself is T-2242's evidence, on the built code.

`district-kerb` drifts until the car's right side is over the kerb and expects only `left_carriageway`
(`driving-simulator/data/scenarios/district-kerb.toml:1`, `:14`). With raised pavements its right wheels meet a
face at a shallow angle, so its path is expected to change under any option but W1; which options change it is a
measurement of T-2242's, not a result of this plan.

**Recommendation: the first of the two ways T-2242's third item allows, a world without the change**
(`project/tasks/T-2242.md:63`). A recording belongs to its build and its world (`system-model.md:108-122`), and a
snapshot or replay names its road network and plays only on it (`<copy>/crates/sim-core/src/lib.rs:208-235`,
`:312-328`; `<copy>/crates/sim-core/tests/world.rs:93-152`). The drives name their world in their own file
(`district-kerb.toml:10`). If raised ground is world data under the fingerprint, the 27 keep a flat world by data,
not by a switch; `district-kerb` goes on testing what it tests, the fault of leaving the carriageway; and the new
behaviour gets drives of its own, kept in a table of their own as `baseline/added-T-2202/` is. The other way bends
rule 6 for one drive and waits on a decision of the owner's before T-2242 can finish.

The condition, said in section 10 and held by criterion 1: raised or flat must be data under the fingerprint
before this way is used, and that data's form is T-2234's (section 9, step 6). Its cost: a flat district lives
beside the raised one until someone decides to record the old drives again.

The drives on the exercise with a kerb are a second place where rule 6 meets a raised kerb. They are T-2185's
(section 10), not T-2242's: the district's raised ground does not touch an exercise's kerb.

## 12. A screen and a setting for everything

- **Sees**: the wheel rising along the edge and the body leaning, drawn from the wheel centres the view already
  carries (live mod.rs `:374-403`); the fault lines "Touched the kerb" and "Mounted the pavement" with their colour
  (T-2243's second item).
- **Hears**: nothing yet. A strike, a scrub and a drop would hang on the facts of 7.5 and the fault engine's
  memory of them; sound is the whole city's work (`project/tasks/T-2116.md:3`). The spec names the facts; no task
  for the sound is filed here.
- **Sets**: nothing. The wheel's rule and a kerb's height are not settings: a setting that changed them would
  change what the simulation computes, which rule 7 forbids for a device setting (`system-model.md:130-138`). A
  display aid (for instance the distance to the kerb in a parking view) would be a display setting of a later
  task and is not designed here.

## 13. The build

### 13.1 Order of work

1. Start the task as the builders' rules say; log the plan review's verdict before the first edit.
2. Read `project/reviews/T-2151/measurements/README.md`, `ABOUT-THIS-COPY.md` and `run.sh`.
3. Write `run.sh` with its head and foot, its mode `check` and the packing script, and run `run.sh check <copy>`
   (6.1): identity, build, manifest, archive with its unpacking check, the untouched `mod.rs`. A failed identity
   or build is a QUESTION.md.
4. Write `measurements/README.md` from section 6 (with 2.2, 2.3, 5 and 7), copy it to
   `README.as-written-before-any-run.md`, with the time from `date -u`. Nothing but the check has compiled yet.
5. Write `kerb_spike.rs` and the runner's other modes. Keep the program as run beside each run whose program
   differed (`kerb_spike.as-run-<n>.rs`).
6. `run.sh build <copy>`, `run.sh marks <copy>`, then `run.sh cost <copy>` when no other build is seen running.
   The program's own checks are handled as section 5 says: at most two repairs for one check, every output kept.
7. Make `results-table.md` by script, with the column of 6.5, point 4, and `not reached` where a run did not
   arrive; add the results to the README under a dated heading; write `FINDINGS.md`, with every expectation the
   runs refuted.
8. Apply section 5's rule. A row that says QUESTION.md ends the build there: the question, the results table and
   every output are in place, and no spec is written.
9. `track specs new sim-kerbs …` (section 1), then write the spec by section 8, with the measured numbers, each
   cost with its machine, toolchain, date and load.
10. Copy the outputs into the folder by script, with `<copy>`, `<repository>` and `<home>` for the machine's
    paths (`project/reviews/T-2151/measurements/ABOUT-THIS-COPY.md:10-15`); the script stops if a copied file
    holds the machine's name (6.1). Write `ABOUT-THIS-COPY.md`: the table of bytes, hashes and changed lines
    (`:17-46` there); the copy's identity line; the manifest's and the archive's bytes and sha256; the list of
    the copy's files that differ from the working tree, from the manifest; and the sentence of 2.5 on what the
    measurements belong to.
11. T-2241's records: `docs.tech` not-needed with the reason; items 1 to 3 ticked where true; item 4 is the lane's.
12. `track check --no-git` (section 9 says what it may show), the lint on the spec's sentences, the handoff, review.

### 13.2 Files

Created, all under the builder's ownership: `project/specs/SPEC-sim-kerbs.md` and its delivery task (by the one
command); in `project/reviews/T-2241/measurements/`: `README.md`, `README.as-written-before-any-run.md`, `run.sh`,
the packing script, `kerb_spike.rs` and its as-run forms, the table's script, `results-table.md`, `FINDINGS.md`,
`ABOUT-THIS-COPY.md`, `copy-manifest.tsv`, `copy-source.tar.gz`, every `check-<n>.out`, `build-<n>.out`,
`marks-<n>.out` and `cost-<n>.out`. Changed through `track` only: T-2241's task file and work log. In the scratch
directory only: the copy's written `mod.rs`, `mod.rs.as-copied`, the program's copy, the build folder, the folder
the archive is unpacked into for its check, the raw outputs, QUESTION.md.

The archive is the one file here that is not text: the copy's source is about 2.1 MB (a `du` of this session), so
the archive is some hundreds of kilobytes. It is kept: it is the only thing that can bring the copy's files back
once the working tree has moved on, and the only way a reader outside this lane can check what the runs ran on
(6.1). The review folders hold other files that are not text already (pictures, in T-2224's and T-2150's, by a
search of this session). The handoff names the archive with its size and sha256. If the coordinator says the
folder may hold no archive, the plain tree `copy-source/` takes its place, never nothing.

Tests, failing first: this task builds no code of the game, so its tests are the marks, written before the
program, with the options and control runs that fail them. Documentation: the spec is the product; no page changes
(`docs.tech` not-needed).

### 13.3 Module boundaries

The task crosses none: it writes a spec and evidence. The design keeps the wheel's contact inside sim-core's
vehicle module, makes the world's builder the only reader of the network's areas, and gives the fault engine facts
through the tick, as the body's contacts reach it today (`<copy>/crates/sim-core/src/lib.rs:406-424`). It adds no
module.

### 13.4 Left out, and why

- The 27 drives through the baseline tool with an option on: it needs sim-server and the pack, and belongs to the
  built code (T-2242). FL1 to FL4 measure the same property inside sim-core.
- A guard collider per wheel, and the simulation's own controller: section 3. Either comes back only through a
  QUESTION.md.
- Trucks and trailers on the course: no such vehicle exists in the copy, and the live tree ships none (2.2). The
  spec is scoped to the sedan.
- The friction's impulses moved to the swept contact. Their line of action could be moved (the sizes are public
  and the directions can be worked out again, 2.1); it is not, because their sizes would still be those of the
  library's point, and working them out at the true contact is owning the tyre's friction (section 3). Stated as
  a limit with its size.
- The library's response to a moving body kept inside a tick with plates. A plate could carry a body only by
  being attached to it, and attaching writes into the real set of bodies
  (`rapier3d-0.36.1/src/geometry/collider_set.rs:169-182`, `:202-224`), which is state. So such a tick is given
  back whole (7.2, step 5).
- Tyre softness, kerb profiles other than vertical, damage: sections 8 and 10.

### 13.5 What the builder must not decide

An option's rule or constant; the mark's layout; a mark, its number or its meaning; whether a failed check of the
program is the check's fault; whether a run that did not arrive counts; the choice, beyond section 5's table; the
mapping of criteria to tasks; whether to sync, build or set the spec live (never); a write to another task; a
page; a dependency or a pin; refreshing the copy; leaving the archive out; anything of section 10. Each of these
is a QUESTION.md.

### 13.6 The handoff

Verified names every run by its file, with its exit code, its machine and toolchain lines and its load, and lists
every mark that failed, every mark that was not reached and every mark that was void, for every option; every
expectation the runs refuted; and every mark not shown to tell options apart. Skipped names: item 4 (the lane's
review); the coordinator's seven steps of section 9, with steps 6 and 7 said in words (T-2242 must not start its
district part before raised or flat is world data, which is T-2234's; T-2185's kerb half needs T-2242); the
`spec.page` and `spec.stale` warnings and who clears them; that T-2242 runs the marks again on the live code, the
cost marks included; that no vehicle but the sedan is covered, and that the cost of twenty wheels is a
calculation; the archive, with its size and sha256, as part of the evidence; any head line that printed
`unknown`. After the plan's review the build waits for the coordinator (HOLD-BUILD).

## 14. Changes since round 2

Every disagreement, missing point, risk and refuted claim of `project/reviews/T-2241/plan-2.answer.json` was read
against the repository again, not defended from plan 2. The reviewer was right on each fact it refuted. Plan 2's
own section of changes since round 1 is not repeated: it is in `project/reviews/T-2241/plan-2.md:1057-1146`.

### 14.1 What changed, by the reviewer's point

| The reviewer's point | What I read again | What the plan does now |
|---|---|---|
| Disagreement 1 (high): IC7 took a run that does not touch for a broken instrument | plan 2 `:473`, `:549-556`, `:573-577`; `<copy>/data/vehicles/sedan.toml:51` (0.012 × 9.81 = 0.118 m/s²: from 3 km/h a car stops within 2.95 m, and at 2° that is 0.103 m sideways, short of the 0.15 m gap, as the reviewer worked out) | IC7 checks the detector only, on runs whose answer is known, with and without a touch. Every run prints its first-touch tick or `no touch`, and the body's first contact or none; neither is a fault (6.3). A run that is meant to touch and does not leaves its marks `not reached`, which is not passed and not void (section 5; 6.4; 6.5, point 9). K0-8 checks each run's start from the start's own record. B1 expects `no touch` |
| Disagreement 2 (medium): the fallback for moving ground left out kinematic bodies | controller `:553`, `:566`, `:577-595` (the side friction filters on `is_dynamic`), `:609`, `:623-631` and `:758-768` (the rolling friction takes any parent body's velocity, with no filter); rigid_body.rs `:769-806`; `driving-simulator/crates/sim-core/src/traffic.rs:276-285`, `:1116-1132` | 2.1's two rows say what the library reads and what the traffic's bodies are. Step 5 of 7.2 gives the tick back for a body that is dynamic or kinematic, and not for a fixed one. MG1 and MG2 are gates: a kinematic and a dynamic body under the rear wheels with a front wheel on an edge, each with two controls on a fixed body. The limit is stated (section 8) |
| Missing 1: how an exercise's kerb gets a sourced height, a raised or flat form and a stable identity, and whose that is | `driving-simulator/crates/sim-core/src/exercise.rs:63-69`, `:91-98`, `:250-276`; `data/exercises/parallel.toml:32`; `judge.rs:583-588`; `data/scenarios/parallel-faults.toml:2-3`, `:13`; `project/reviews/T-2151/baseline/drives.tsv:22-23`; `project/tasks/T-2185.md:59` | 2.6 says what the kerb is today. Criterion 3 names T-2185 as the owner and asks for the height as data with its source, one solid with the mark, and the restore's check. Section 8 fixes the mark's layout, with the exercise as a source of its own and its kerb as number 0. Section 10 names the height's value and the three recorded drives as not this design's |
| Missing 2: the fingerprinted world data as a prerequisite in the coordinator's handoff and schedule | `project/tasks/T-2242.md:13-14`; `project/tasks/T-2234.md:6`, `:13`; `project/tasks/T-2185.md:13` | Section 9, steps 6 and 7, with three ways and a recommendation; section 10 points at them; the handoff's Skipped says both in words (13.6) |
| Missing 3: the hardware's model and the toolchain beside each cost | `project/reviews/T-2151/measurements/run.sh:37-45` (it records none); `docs/driving-simulator/system-model.md:170-174` | 6.1: the runner's head prints the processor's model and count, the system's version, `rustc -Vv` and `cargo -V`, and never the machine's name. The Performance note and criterion 1 ask for them beside each number |
| Missing 4: the cost marks run again on what is built | plan 2 `:808-809` (criterion 1 listed the behaviour marks, T1 to T3 and P1 to P4 only) | Criterion 1: C1, C2, C3 and C7 hold on the built code, in the same form |
| Missing 5a: the research note's nose drop | `driving-simulator/research_notes/city-design/borders.md:321` | 2.4: the nose drops about 0.08 m, so the front edge sits about 0.07 m up. The braking run now starts before the block and prints both |
| Missing 5b: the friction's impulses are not out of reach | controller `:160`, `:162`, `:229-231`, `:569-575`, `:691-700` | Section 3 and 13.4: the claim is withdrawn. Their line of action could be moved; it is not, with the two reasons, and 2.3 gives the size of what stays |
| Missing 5c: no cast per traffic vehicle is not no cost from traffic | queries `:118-130`; cast over many `:28-62` | 2.1, section 4 point 7, 7.1 and the Performance note say what a sweep pays for a collider that is not raised ground. C7, a gate, measures it in the district with its traffic |
| Risk 1: the correction comes after the friction was worked out | controller `:447-454`, `:539-711` | Said in 2.1, section 3 and step 7 of 7.2, with its size; K0-6, EN, the recorded pitch and roll and the runs without step 7 stay |
| Risk 2: the 6 mm is no consequence of the cap | plan 2 `:694-697`; 7.4's own order (the choice from v0, the impulse from v1) | 7.4 says so and why; 6.3 records, for every tick, whether the impulse was at its cap and the speed into the face left; the recorded F runs count such ticks; the spec gives the measured overlap |
| Risk 3: the archive is the only source that can be brought back | plan 2 `:1013-1016`; `git ls-tree -d HEAD driving-simulator` (nothing) | 6.1 and 13.2: the archive is part of the evidence and is checked by unpacking it; a plain tree replaces it only on the coordinator's word; the manifest alone is never all |
| Risk 4: tolerances and a few fixed cases can hide a change of a fact near a threshold | plan 2 `:492-500` | P5: 2,000 seeded poses near x_e, x0 and the level-normal floor, across joints, with a control. Criterion 1 asks T-2242 for one construction, one number for each border and the seeded cases on its own solids |
| Risk 5: the sedan's measurements and the figure for twenty wheels are evidence of two kinds | `project/specs/SPEC-sim-vehicles.md:215`, `:780-781` | Section 4 point 8, the limits and the Performance note keep them apart; the handoff says it |
| Note: the copy's identity could not be checked | `<copy>/IDENTITY:1`; the copy's file list | 2.5 says nobody but this lane sees the copy, and that the build's first command and the archive establish it |
| Note: setting the spec live writes its status block | `project-tracker/packages/cli/src/program.ts:1284-1289`, `:1327-1342`, `:1546-1548`; `project-tracker/packages/core/src/specs.ts:342-361`, `:395-410` | Section 9, step 5, and the `spec.stale` line; step 2 stays, since the sync adds no link |

### 14.2 Reviewer points not adopted as written, and why

No point is refused. Five are taken in a narrower or another form than the reviewer wrote:

- **Disagreement 2, "or explicitly preserve their response".** I took the fallback, not the preserving. To keep
  the library's friction against a moving body inside a tick with plates, a plate would have to carry that body,
  and a collider gets a body only by being attached through the real set of bodies, which that call changes
  (`rapier3d-0.36.1/src/geometry/collider_set.rs:202-224`; a plain insert clears the parent, `:174`). That is a
  write into the state for the sake of a query. The price of the fallback is stated: with a moving body under
  any wheel no sweep is used that tick.
- **Missing 5b, the friction.** The false claim is gone, but the impulses are still not moved. Moving the line of
  action of an impulse whose size was worked out at the library's point (controller `:623-631`, `:758-773`)
  would be a third thing, neither the library's friction nor the true contact's. The plan keeps the library's and
  says how far off it is (2.3).
- **Missing 2, the schedule.** Named for the coordinator with a recommendation; no dependency is written by this
  plan or by the builder. The planner writes no registry line, and the builder owns T-2241's records alone and
  runs no sync (brief `:90-91`, `:94-103`).
- **Missing 1, the kerb's height.** The owner of the data and the form of the mark are fixed; the height's value
  and what happens to the three recorded drives on that exercise are not. They are data and a rule-6 question of
  T-2185's (`driving-simulator/data/scenarios/parallel-faults.toml:2-3`, `:13`).
- **Risk 2, the capped impulse.** The reviewer asked for records, and they are added. The rule itself is not
  changed in this round (for instance to choose and size from one speed): no run has shown yet what a change
  would mend, and F2 and F4 fail the option if the overlap is large.

One thing goes further than the reviewer asked: the cost with the traffic's colliders is a gate (C7), not a
wording. The district with its traffic is where the player drives, and C1's world holds the ground alone.

### 14.3 My own corrections, found while checking round 2

- **Other runs could not touch either.** A car given 0.5 m/s straight sideways from a 0.15 m gap is stopped by
  its tyres within about 0.013 m; it now starts 0.003 m from the face. The car steered into a face at rest now
  starts 0.05 m from it, where the rim arrives at about 12° of lock. The runs at 2° start with a gap of 0.05 m.
- **The braking run started with the body already over the block** (every Block run does). It now starts with
  the body's front 3.0 m before the face, so that the nose's height is read before the face is reached.
- **U1's 20° and F6 were set for every run**, the recorded ones included, which were never worked out to pass
  them (a car leaving a kerb with one side at 30 km/h; a body striking a 20 cm block). The attitude limit now
  holds for the runs of gates and behaviour marks, F6 for five named runs; every run must still give finite
  numbers.
- **P4 repeated F2's overlap mark** in a second world; it now asks for closeness and the same facts, and F2
  stays the one mark for the overlap.
- **"User data or a group"** (plan 2 `:772`): a group cannot say which border. The mark is in the user data,
  with a layout (section 8).
- **"First touch" on the Row.** The detector's 0.001 m is passed all the time by a leaning wheel's shoulder
  there (K0-5's 0.007 m). It is read only in runs that drive at a kerb (6.4).
- **K0-6 could run without an end** if an option never mounts in E2; it now ends after 60 ticks.
- **A run's start is set after settling** (6.1), so that K0-8's tolerance is the program's arithmetic and not
  what 120 ticks of standing did.
- **The live tree's tests hold a three-axle fixture** (2.2). It is not a shipped vehicle and not in the copy, so
  the scope stays the sedan; "the only vehicle the live tree holds" now reads "ships".
- **The facts are given in a tick that is given back too** (7.5). Plan 2 implied it in 6.1 and did not say it
  where the facts are defined.
