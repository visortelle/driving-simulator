# Plan 6 of T-2241: how a wheel meets a kerb (its edge, its face and narrow strips): the design

Planner: Claude Fable 5.2, 2026-12-10. Plan 3 got the verdict build and was built once; that build ended on
2026-12-09 at 21:02Z with no choice, as plan 3's section 5 foresaw, and with a question (`QUESTION.md` in the
lane's scratch directory). Plan 4 answered the question and was reviewed: verdict revise
(`project/reviews/T-2241/plan-4.answer.json`). Plan 5 was reviewed: verdict revise
(`project/reviews/T-2241/plan-5.answer.json`). Plans 4 and 5 were never built. Where the text says "the review"
with no number, it is plan 4's, the fourth, as plan 5 wrote it; plan 5's own is "the fifth review". **This plan
replaces plans 3, 4 and 5.** It is the whole plan, not a patch: plan 5's text with what its review made untrue changed in place.
Section 14, "What changed after the first results", lists every mark, reading, bound, rule and constant that moved
or is new since plan 3, in whichever round it moved; **whatever that section does not list is unchanged from plan
3.** Sections 15 and 16 keep the accounts of rounds 4 and 5 as they were written: they are a record, and where
they describe the energy's reading, its checks or the reference of K0-10 and K0-11, section 18 and the sections it
names hold, not they. Section 17 says what is not settled. Section 18 says what changed since round 5 and which
of the reviewer's points were not adopted. Every fact below was read in this session and is given as file:line. A
figure I worked out myself is marked "calc."; it is a claim until the build measures it. The task:
[T-2241](http://127.0.0.1:4400/t/T-2241).

Paths. Repository paths are from the repository's root. `<copy>` is `measure/` in the lane's scratch directory: the
frozen copy of the game that the measurements run on. The copy and the live code are not the same (2.5), so a line
number says which it means: `<copy>/…` for the copy, the repository path for the live file. "The folder" is
`project/reviews/T-2241/measurements/`; a file named without a path is in it. Short names, all in the cargo
registry of the pinned library (`<copy>/Cargo.toml:29` pins `rapier3d = "=0.36.1"` with `enhanced-determinism` and
`serde-serialize`; `<copy>/Cargo.lock:457-458` has parry3d 0.31.1):
"controller" is `rapier3d-0.36.1/src/control/ray_cast_vehicle_controller.rs`, "queries" is
`rapier3d-0.36.1/src/pipeline/query_pipeline.rs`, "rigid_body.rs" is `rapier3d-0.36.1/src/dynamics/rigid_body.rs`,
"cast over many" is `parry3d-0.31.1/src/query/shape_cast/shape_cast_composite_shape_shape.rs`, "gjk.rs" is
`parry3d-0.31.1/src/query/gjk/gjk.rs`, "cast of two" is
`parry3d-0.31.1/src/query/shape_cast/shape_cast_support_map_support_map.rs`, "worker.rs" is
`rapier3d-0.36.1/src/dynamics/solver/staged_island_solver/worker.rs`, "components" is
`rapier3d-0.36.1/src/dynamics/rigid_body_components.rs`, "parameters" is
`rapier3d-0.36.1/src/dynamics/integration_parameters.rs`, "substep.rs" is
`rapier3d-0.36.1/src/pipeline/physics_pipeline/substep.rs`, "ccd_solver.rs" is
`rapier3d-0.36.1/src/dynamics/ccd/ccd_solver.rs`.
"copy mod.rs" is `<copy>/crates/sim-core/src/vehicle/mod.rs` as it was copied, kept as `<copy>/mod.rs.as-copied`;
"live mod.rs" is `driving-simulator/crates/sim-core/src/vehicle/mod.rs`. "The first build" is the build of plan 3;
"the rerun" is the build of this plan.

## 0. Is the task still worth doing as written?

**Still needed, as written. Nothing of it is delivered, and no decision or spec amendment overtakes it.**

- The wheel is still one ray with no shape. Live mod.rs `:115-124` adds each wheel to the library's ray-cast
  controller, and `:345-352` runs it with a query that leaves out only the car's own body (copy mod.rs `:108-120`,
  `:328-335`).
- No design text exists: a glob for `project/specs/SPEC-sim-*.md` returns only `SPEC-sim-vehicles.md`. The first
  build wrote no spec and made no delivery task (`QUESTION.md:3`). `project/reviews/T-2241/` holds plans 1 to 5,
  the reviews and the first build's evidence; nothing of the design.
- The city plan still gives the choice as provisional and hands its review to this task
  (`driving-simulator/city-plan.md:175-183`).
- The tasks that wait on it are filed and not started: T-2242 depends on T-2241 (`project/tasks/T-2242.md:6`,
  `:13-14`); T-2243 and T-2185 are todo. The roads' design, T-2234, is todo too (`project/tasks/T-2234.md:6`).
- T-2203 is done since round 3 (`project/tasks/T-2203.md:6`, approved at `:73`, 20:33Z at `:126`). It changed how
  the wheels are built from the description, not how a wheel meets the ground: `update` has the same statements
  in both (copy mod.rs `:328-344`, live mod.rs `:345-361`). What that means for the rerun is in 2.5.
- **The first build chose nothing and wrote no spec** (`FINDINGS.md:8`), so none of the three things in the
  task's title has a design yet. It did establish four things, for the library's cast with plan 3's four rules.
  Where nothing is raised every tick is today's, bit for bit (FL1 to FL4, `FINDINGS.md:16-17`;
  `marks-1.out:110-116`). Two equal runs give equal states, and a restored run goes on the same (SA1, SA2). The
  costs are far under their marks (`cost-1.out:97-104`, `:107-118`, `:122-129`). And the research note's
  claims about today's ray hold (`FINDINGS.md:122-125`). It refuted none of the task's premises. It also found
  that the one way plan 3 had of finding a first contact, the library's shape cast, is not exact (2.7), that
  plan 3 never said how a tick's energy is read (2.9), and that no mark looked at a wheel lying along a face
  (section 14). Those are faults of plan 3, and this plan mends them. The task stays as written.

Two things the plan adds to the task's three options, as the brief allows: W2n, which the library's own arithmetic
shows (section 3), and W4, a face told by geometry (7.4b). The task's text is not amended by either.

## 1. What this task makes, and what it does not

It makes two things and changes no file of the game:

1. `project/specs/SPEC-sim-kerbs.md`, a **draft** spec, started with
   `track specs new sim-kerbs --title "How a wheel meets a kerb: its edge, its face and narrow strips" --parent T-2233 --area sim-vehicles --priority p2`.
   I keep the brief's slug, title and home: the design is one capability of the vehicle module, and neither `docs/`
   nor the live SPEC-sim-vehicles may hold it. The template writes `- **Status:** draft`
   (`project-tracker/packages/core/src/specs.ts:127`). The spec is written only if section 5's rule gives a choice.
2. `project/reviews/T-2241/measurements/`, the evidence. The first build's files stay there as they are: **no
   output, program or text of the first build is changed, renamed or deleted.** The rerun adds its own files
   beside them, under names the first build did not use (6.1, 13.2).

It does not run `track specs sync`, `track build` or `track specs status`, does not write to T-2242, T-2243, T-2185
or T-2234, and writes nothing under `driving-simulator/` or `docs/`.

## 2. The facts the design stands on

### 2.1 Today's wheel

The library is the same for the copy and the live code. Where a row cites the game, the copy's line is given first
and the live line in brackets.

| Fact | Where |
|---|---|
| Each wheel is a ray from a hard point down the body's −y, the axle along +x (the car's right); radius from the vehicle's file | copy mod.rs `:109-120` [live `:115-124`] |
| The ray sees every collider but the car's own body | copy mod.rs `:329-334` [live `:346-351`] |
| The ray's length is rest length + radius; the suspension length is hit distance − radius, clamped to rest ± travel; the contact point stays the ray's hit point also when the length was clamped | controller `:336`, `:367-377` |
| A ray that starts inside a collider (impact at 0) takes its normal from a second ray cast upward | controller `:346-361` |
| Every impulse of a wheel is applied at that contact point, which lies on the suspension's line: the suspension's along the contact's normal, the drive's and brake's along the contact's tangent, the side one at that point moved nine tenths of the way to the height of the centre of mass | controller `:453-454`, `:682-689`, `:691-700` (`roll_influence` 0.1, `:155`, `:200`) |
| The spring force is multiplied by 1/(−normal · suspension direction); beyond a tilt of 84.3° (dot ≥ −0.1) the factor is 10 and the damper sees nothing | controller `:379-397`, `:512-514` |
| The damper acts on the body's speed at the contact point along the normal, times that factor | controller `:383-396`, `:519-527` |
| The suspension's impulse is capped at `max_suspension_force`; the friction's limit uses the force before the cap, so the cap bounds the suspension's impulse and nothing else | controller `:447-451`, `:531`, `:643` |
| The rolling direction is normal × axle | controller `:472-476`, `:569-575` |
| The friction is worked out after the suspension's impulses, in the same update, from the body's motion at the contact point as it is then. Each wheel's two friction impulses are public values (`forward_impulse`, `side_impulse`), and so are the axle and the suspension's force | controller `:160`, `:162`, `:174`, `:229-231`, `:539-711` |
| The cap is the whole car's weight per wheel (1450 × 9.81 = 14,224 N, calc.) | copy mod.rs `:449-450` [live `:471`]; `<copy>/data/vehicles/sedan.toml:28` |
| The wheel's contact is private to the library: only its own ray sets it; the caller reads it | controller `:115`, `:214-216`, `:334-405` |
| The contact names the collider the ray hit (`ground_object`). It is set anew in every update, is part of the serialized controller, and is read only inside the same update, **three times**: to count the wheels on the ground, for the side friction and for the rolling friction. The side friction looks for a **dynamic** body under the wheel and works against it; under anything else it works against the car's own motion alone. The rolling and braking friction takes the velocity, at the contact point, of **whatever body** that collider has, dynamic, kinematic or fixed, and zero when it has none | controller `:236-251`, `:343`, `:365`, `:553`, `:566`, `:577-595`, `:609`, `:623-631`, `:758-768` |
| Nothing of the game reads `ground_object`: the only use of the wheel's contact is the view's, for the suspension length and the contact flag | copy mod.rs `:356-368` [live `:374` on]; a search of `<copy>/crates` and of `driving-simulator/crates` |
| No body but the player's is dynamic today. The ground, the cones, the exercise's parked cars and the traffic's parked vehicles are colliders with no body. The traffic's moving vehicles are kinematic bodies, moved by position | `driving-simulator/crates/sim-core/src/world.rs:22-31`; `…/exercise.rs:250-276`; `…/traffic.rs:276-285`, `:1116-1132` (`:1122`); live mod.rs `:95` |
| A body says what it is: dynamic, kinematic, either of the two, or fixed | rigid_body.rs `:769-771`, `:776-778`, `:784-786`, `:804-806` |
| What the caller controls: the query pipeline it hands over, all of whose fields are public | queries `:62-73`, `:152-166`; controller `:409-431` |
| The library offers a shape cast over the same pipeline; its hit carries the point and normal on the hit collider in world space; by default it stops at a penetration and gives the geometry there | queries `:457-459`, `:489-504`; `parry3d-0.31.1/src/query/shape_cast/shape_cast.rs:129-146`, `:160-169` |
| The pipeline also gives, for a box in world axes, every collider whose own box in the tree meets it, through the same filter, with no cast | queries `:425-443` |
| A query can be filtered by groups, one collider, one body or a predicate over the collider | queries `:678-707` |
| A cast walks the one tree that holds every collider of the world; the filter is asked at each leaf the walk reaches, and a leaf it refuses costs that test and no cast. Which leaves a cast reaches depends on what it has found already: a nearer hit prunes the rest | queries `:118-130` (`:125`); cast over many `:28-62` |
| A collider carries 128 bits of the user's own (`user_data`), a public field, so part of the serialized physics | `rapier3d-0.36.1/src/geometry/collider.rs:65-66`, `:1208-1209` |
| For two convex shapes the cast is iterative. A hit whose time is below 1e-4 is handed to a contact computation. What the cast accepts as an answer is in 2.7 | cast of two `:31-64`; gjk.rs `:701-854` |
| An impulse at a point changes the linear velocity by impulse × inverse mass and the turning rate by the world inverse inertia × (arm × impulse); a torque impulse changes the turning rate alone; both at once, before the step | rigid_body.rs `:1451-1459`, `:1482-1490`, `:1512-1516`; `rapier3d-0.36.1/src/dynamics/rigid_body_components.rs:325-334` |
| The ground is one box, 1000 m half side, top at y = 0, friction 1.0; gravity −9.81; one solver iteration per tick | `…/sim-core/src/world.rs:10-11`, `:14-33` |
| The tick: input, `vehicle.update`, traffic, `physics.step()`, judge | `<copy>/crates/sim-core/src/lib.rs:343-441` (`:370`, `:403`, `:414`, `:433`) |
| The state is one struct, serialised whole; the physics, the vehicle with its controller and the fault engine are in it | `<copy>/crates/sim-core/src/lib.rs:122-142` (`:131`, `:132`, `:136`) |
| What a restored state must satisfy: the vehicle's body and wheels as its parameters give them, the controls, the road state, the fault engine's memory, the traffic. **Of the fixed colliders it checks one thing: that each parked traffic vehicle's collider is in the set.** Nothing checks a fixed collider's shape, place or user data, the ground's among them | `<copy>/crates/sim-core/src/lib.rs:146-187`; copy mod.rs `:135-177`; `<copy>/crates/sim-core/src/traffic.rs:793-794` |
| The fault engine keeps what it needs between ticks in its own state (one flag per thing that can be touched), judges a new contact once, and the restore refuses a memory that does not fit the exercise | `driving-simulator/crates/sim-core/src/judge.rs:174-175`, `:267-270`, `:543-560` |
| With no pedal pressed nothing drives the car; rolling resistance is a small brake on every wheel | copy mod.rs `:264-268`, `:284`, `:321` |
| No collider of the game carries user data or a collision group today | a search of `<copy>/crates` and of `driving-simulator/crates` finds neither |
| Inside sim-core a float function that Rust documents as depending on the platform may be called only in `src/fmath.rs`, which offers sine and cosine and nothing else. Sums, products, quotients and square roots are not such functions. **No lint holds that list: the review does** | `docs/driving-simulator/system-model.md:88-97` (`:95-96`); `<copy>/crates/sim-core/src/fmath.rs:1-9` (`:5`) |

### 2.2 The sedan's figures

From `<copy>/data/vehicles/sedan.toml`: mass 1450 kg (`:28`), length 4.70 (`:29`), width 1.80 (`:30`), height 1.45
(`:31`), clearance 0.15 (`:32`), centre of mass 0.55 m up (`:33`), front axle load share 0.60 (`:34`), wheelbase
2.70 (`:37`), track 1.56 (`:38`), wheel radius r = 0.32 (`:39`), tyre width 0.21 "drawing only" (`:40`), spring
30,000 N/m (`:44`), dampers 2,500 in and 4,000 out (`:45-46`), bump travel 0.08 (`:47`), tyre friction 1.0
(`:50`), rolling resistance 0.012 (`:51`), largest drive force 5,000 N (`:54`), largest brake force 14,000 N with
0.70 of it in front (`:59-60`), steering to 35° at 90° a second (`:64`, `:66`). The live file gives the same
values in T-2203's layout (`driving-simulator/data/vehicles/sedan.toml:30-36`, `:41`, `:46-52`, `:57`, `:79-80`,
`:84`, `:89`, `:93`, `:96`). It is the only vehicle file in the copy and in the live tree's `data/vehicles/`. The
live tree's tests also hold a three-axle description,
`driving-simulator/crates/sim-core/tests/vehicles/three-axle.toml`: a fixture of T-2203's tests, not a vehicle the
game ships, and not in the copy.

Calc. from copy mod.rs `:422-457`: standing load per front wheel 4,267 N and per rear wheel 2,845 N; sag
c0 = 0.1422 m front and 0.0948 m rear; the standing suspension length is 0.13 m (travel 0.08 + bump stop 0.05,
`:434`); the shortest is 0.05 m (`:446`; controller `:371`); the hard point stands 0.45 m above the road. The front
axle is 1.08 m ahead of the centre of mass and the rear axle 1.62 m behind it (`:407-411`). The body is one box
from the clearance up, with equal overhangs of 1.00 m (`:390-404`); its side is 0.015 m outside the tyre's side
(0.90 against 0.78 + 0.105). Its inertia is a uniform box's (`:91-96`): 2,873 kg m² in pitch, 3,061 in yaw, 596 in
roll. Rolling resistance slows a coasting car by 0.118 m/s², so a car coasting from 3 km/h stops within 2.95 m and
one from 2 km/h within 1.31 m. A front wheel's standing load is 0.30 of its cap and a rear wheel's 0.20.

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
standing, against the sedan's 5,000 N of drive. **That is the push at the first touch only.** It falls as the
wheel climbs, and 5,000 N over the 0.25 m of the climb is 1,250 J against the 1,024 J of the table. Plan 3 took
the first figure alone and expected that the sedan cannot mount from rest; the first build showed that it does,
under every rule (`FINDINGS.md:116`, `:137`).

**Where that force acts.** On a rigid wheel that turns freely the kerb's force passes through the contact point on
the rim and, for a contact in the wheel's plane, through the wheel's centre. The library applies it at its own
contact point, on the suspension's line one radius beyond the centre (2.1). The two lines of action are r × sin θ
apart: for a normal that leans back, the library's point adds a torque of impulse × r × sin θ that pushes the nose
down, as if the kerb's push came from the road's surface (where a brake's force acts) and not from the wheel's
centre. For the push that stops the car in E1 (1450 × 0.83 = 1,208 N s) that is 664 N m s about the centre of mass
in place of 278: 2.4 times the pitching. Section 7.2 removes the difference for the suspension's impulse.

**Where the friction acts, by the same measure.** At a 12 cm kerb's first touch the true contact is 0.2498 m ahead
of the library's point and 0.12 m above it, so 0.277 m from it. A rolling or braking force along the contact's
tangent then acts on a line r × (1 − cos θ) = 0.12 m from the true one. A side force acts higher still: the
library moves its point nine tenths of the way up to the height of the centre of mass (controller `:691-700`), so
to 0.495 m up on the suspension's line, which is 0.451 m from the true contact (sqrt(0.2498² + 0.375²), calc.;
the first build's `README.md:76-79` has the same figure). Against the place where the library's own construction
would put a side force for the true contact, that is 0.25 m. Under full braking the first is up to
4,900 N × 0.12 m = 588 N m a front wheel, against the 1,705 N m that the suspension's standing force is off by at
the same moment (6,827 N × 0.2498 m). Section 7.2 leaves the friction's place as it is, and says so.

When the edge is met at an angle φ between the car's path and the kerb's line, the first touch is between the
rim of the tyre's side and the kerb's edge, and the normal is square to both. Its upward part is
u = 1 / sqrt(1 + (tan α / sin φ)²), α being the lean of the rim's touching point (at first touch: the lean the same
kerb gives met square). For 12 cm at first touch: u = 0.62 square, 0.49 at 45°, 0.37 at 30°, 0.14 at 10°, 0.07 at
5°, 0.02 at 1.4°. The touching point runs back along the rim at the car's own speed, the lift grows along δ, and u
grows to 1. The lift against the distance driven is the same curve δ at every angle: the rim's circle lies in the
wheel's plane and meets the edge's line at the same distance along the path (calc.).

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

### 2.5 The copy and the live code, and which of them the rerun measures on

- The copy: `<copy>/IDENTITY:1` says `7357ba527f29af4b over 143 files, copied 2026-12-09T15:28Z from the working
  tree of driving-simulator/`. It is a working tree's state, not a commit. The first build established it: its
  mode `check` hashed the untouched copy, built it, wrote `copy-manifest.tsv` and `copy-source.tar.gz` into the
  folder, and kept the untouched `vehicle/mod.rs` as `<copy>/mod.rs.as-copied` (`run.sh:66-82`;
  `QUESTION.md:132-133`).
- **What the copy holds today is the baseline and the first build's instrumentation together.** The runner put
  its program into `crates/sim-core/src/vehicle/kerb_spike.rs` and wrote `vehicle/mod.rs` anew
  (`run.sh:85-100`). So the plain hash over the copy's files (`run.sh:68`) no longer gives the identity: it
  would hash the program and the written `mod.rs` too. And the first build's check of the copy
  (`pack-copy.py:147-156`) allows one file beyond the manifest, `kerb_spike.rs` and no other (`:28`, `:153`):
  with a second program in the copy it stops. The rerun therefore has a verifier of its own (6.1). The identity
  can be had from the baseline files alone: it is the first sixteen hex digits of the sha256 over the lines
  `<sha256>  <path>` of the manifest's 143 files in the manifest's order (calc. in this session from
  `copy-manifest.tsv`: `7357ba527f29af4b` over 143, the order being that of `LC_ALL=C sort`).
- What differs between the copy and the working tree on 2026-12-10 (`diff -rq` of both `crates/` and `data/`,
  run in this session). In sim-core: `src/lib.rs`, `src/replay.rs`, `src/snapshot.rs`, `src/traffic_tests.rs`,
  `src/vehicle/mod.rs`, `src/vehicle/params.rs`, `tests/exercise.rs`, `tests/texts.rs`, with
  `src/vehicle/params_tests.rs`, `src/vehicle/wheel_tests.rs`, `tests/axles.rs`, `tests/variants.rs` and
  `tests/vehicles/` only in the live tree. Files of godot-bridge, sim-protocol and sim-server.
  `data/text/texts.csv`, `data/traffic/default.toml` and `data/vehicles/sedan.toml`. The road network's crate
  and sim-core's `world.rs`, `judge.rs`, `exercise.rs` and `traffic.rs` are the same bytes in both. **The
  working tree changes while other sessions work, so this list is of its day and no more**; plan 4's list, a day
  older, did not have `replay.rs`. What lasts is the manifest: its fourth column says, for each file of the
  copy, whether the working tree's file was the same at the moment of the copy (`pack-copy.py:73-87`).
- **What T-2203 changed in the vehicle module** (a `diff` of `<copy>/mod.rs.as-copied`, 546 lines, against live
  mod.rs, 576 lines, read in this session). The wheels are built in a loop over the description's axles, two for
  each (live `:113-124`), where the copy builds four by name; each wheel's radius is its axle's (`:121`). The body
  may be several boxes from the description, where the copy has one; the sedan's description gives one
  (`driving-simulator/data/vehicles/sedan.toml:74-76`), with the copy's sizes. Rolling resistance and the brakes
  are shared out by axle; for the sedan's two axles the shares are the copy's (`sedan.toml:38-53`, `:55-70`).
  `side_friction_stiffness` is min(1, 4 / wheels) (live `:468`), which is 1 for the sedan as in the copy (copy
  `:447`). The view carries a list of wheels of any length (live `:374` on), and the restore checks each wheel
  against its axle (`:174-181`). **How a wheel meets the ground did not change:** `update` hands the library the
  same pipeline with the same filter and calls the same function (copy `:328-335`, live `:345-352`), the cap is
  the same expression (copy `:449-450`, live `:471`), and a spring's rate, travel and standing length come from
  the same arithmetic on the same numbers (2.2).
- **The rerun measures on the same copy.** Four reasons.
  1. The sedan the copy builds is the sedan the live module builds: the same four wheels at the same places with
     the same springs, caps and radii, on one body box of the same size and mass (the point above; calc. from the
     two files, not a run). Nothing the design changes was touched by T-2203.
  2. Only the same copy lets the rerun be checked against the first build. Every line of the rerun whose rule,
     reading and population did not change must print what `marks-1.out` printed (6.1, the repeat check). That is
     the one proof that a number of the rerun moved because of this plan's change and not because of something
     else. On a new copy that proof is lost.
  3. A new copy would move results for reasons that have nothing to do with a kerb: the traffic's data differs
     (`data/traffic/default.toml`), so FL4 and C7 would run another district's traffic.
  4. A new copy costs the coordinator a window and the builder a port of the program to the live module's shapes
     (the wheels as a list, the tyre's width per axle), and it buys nothing the delivery does not buy anyway:
     T-2242 builds the chosen option on the code as it stands then and runs every mark again on what it built,
     the cost marks included (section 8, criterion 1).
- **If the coordinator makes a new copy all the same**, the builder does not start on it by itself: a new copy
  is a QUESTION.md, because the marks' fixtures and the program would have to be ported, and that port is a plan.
  Should the answer be to go on with it, its first command is the first build's check in full (plan 3, 6.1): its
  own identity line, a manifest `copy-manifest-2.tsv` and an archive `copy-source-2.tar.gz` checked by unpacking,
  beside the first copy's three, which stay; and the repeat check of 6.1 then has no force and is said so.
  What I expect to move on a new copy for its sake alone, so that nobody takes it for a result: FL4 and C7 (the
  traffic's data); C1 to C3 by some tenths of a microsecond (the wheels' loop); the last digits of every run
  that reads the body's place, if the body box's centre rounds otherwise when it comes from the description's
  two corners (not established: I compared the arithmetic, I ran nothing).
- What follows. The measurements belong to the copy: the sedan of 2026-12-09T15:28Z, four wheels. They are never
  moved to the live code by line number. The spec cites behaviour and the measured numbers, and names
  `Vehicle::update` as the place, not its lines.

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
- **Parking at a kerb is something the game asks of its player.** The parallel exercise's goal is to park within
  0.4 m of the kerb (`parallel.toml:30-33`; `<copy>/data/text/texts.csv:9`), at a speed limit of
  10 km/h (`parallel.toml:12`), and touching the kerb is a fault with a name and a reason
  (`texts.csv:41-42`: "Touched the kerb"; "The car ran onto the kerb, which can damage tyres and wheels and
  endangers people on the pavement."). A tyre that lies along a kerb's face at walking pace is what that
  exercise produces. Section 6.4's mark F7 stands on this.

### 2.7 What the first build gave, and what I established of the library's cast

**The first build's result** (`marks-1.out:1169-1173`; `results-table.md`; the builder's summary is
`QUESTION.md:11-30`). No option passed every mark. K0-7 failed for every option (`marks-1.out:41-57`): the sweep's
normal was 1.95° to 4.41° off at the edge against a mark of 1°, and its part along the rim was 0.027 to 0.106
against 0.02 at the face. P5 failed: the sweep's length differed by 0.086 m between one box and its pieces. Plan 3
made a failure of K0-7 a QUESTION.md at once; the builder went on to a diagnostic first. **This plan takes that
diagnostic as an exploration nobody reviewed. It decides nothing here.** Where a number of it is quoted below it
is named as the diagnostic's, and no rule of this plan stands on it. What this plan stands on is what I checked
myself, which follows.

**How the program calls the cast** (`kerb_spike.rs:194-210`, read against the library). The shape is a cylinder
with the tyre's half width as its half height and the wheel's radius (`parry3d-0.31.1/src/shape/cylinder.rs:19-20`,
`:75-83`: half height along the shape's own y first, then the radius), its y turned onto the axle. It starts one
radius above the hard point and is cast along the unit suspension direction for at most rest length + radius, with
the library's default options but that length. The suspension length is the hit's time less the radius; the point
and the normal are the hit collider's, in world space (queries `:457-459`). **That is the call plan 3 asked for
(plan 3, 7.2 step 2), and I find no fault in it.** The hit's status is never read. Reading it would not tell
whether the cast converged. A hit with a time of 1e-4 or more is returned as `Converged`, whether its bound
converged or was taken at the last chance (cast of two `:65-87`, the status at `:72-84`; gjk.rs `:760-774`). A
hit with a time below 1e-4 is handed to a contact computation, and its status then says only whether the two
shapes were nearer than the target distance (cast of two `:34-60`, with the library's defaults,
`shape_cast.rs:160-169`).

**What the library accepts as an answer** (gjk.rs `:701-854`). The cast walks a lower bound of the contact's time
upward by clipping against planes of the two shapes' difference. When its upper bound no longer shrinks, a branch
the source itself calls the last chance (`:751-775`) takes the lower bound as it stands, refined once from the two
witness points, and returns it at `:774`. The direction it returns is the last clip's that raised the bound
(`:789-790`), not a normal worked out at the contact. Its tolerance is ten times the type's epsilon (`:141-144`,
used at `:714`, `:744`), in f32. So an answer that did not converge and one that did look the same to the caller,
and the refinement can leave the time too early or too late. (After 100 rounds with no answer the cast gives
none, `:849-852`.)

**My own arithmetic on poses the first build printed.** A wheel square before an edge has a closed form (2.3): its
sweep's length is the hard point's height − the kerb's height − sqrt(r² − x²), and its normal leans back by
asin(x / r). `ticks1-1.out:1-60` prints E2 at 0.12 m under W1, whose car is not moved by any sweep; the face is at
z = −1.68, and each line gives the ray's ground point, from which x follows, and the ray's length, from which the
hard point's height follows (0.4497 to 0.4499 m).

| Tick | x (m) | Closed form: length, lean | The library, wheel 0 | The library, wheel 1 |
|---|---|---|---|---|
| 5 | 0.2533 | 0.1344 m, 52.33° | 0.1343 m, 52.26° | 0.1344 m, 52.39° |
| 6 | 0.1841 | 0.0681 m, 35.12° | 0.0681 m, **37.06°** | **0.0695 m**, 37.76° |
| 7 | 0.1149 | 0.0311 m, 21.04° | 0.0314 m, 20.6° | 0.0311 m, 21.3° |
| 8 | 0.0458 | 0.0130 m, 8.23° | **0.0151 m**, **11.2°** | **0.0153 m** |

At tick 6 one wheel's length is right and its normal is 1.94° off: the size K0-7 printed for W2n and W3. At tick 8
both lengths are 2.1 to 2.3 mm late. At ticks 5 and 7 the same call, on the same two shapes, is right to the
printed digit. And in the first build's F1 under W3 (`cast-1.out`, the trace of wheel 1): at tick 132 the cast
gives a length of 0.1151 m with a nearly level normal, at tick 133 a length of 0.0075 m with an upward normal. By
my arithmetic from the printed body pose, the wheel's first contact at tick 133 is still the rim's forward lower
arc on the kerb's top edge, at a length of about 0.11 m; the wheel's bottom is then some 9 mm to the side of the
face and over nothing. So that answer is about 0.10 m early, and it is what lifted the wheel. (That geometry is a
thin sliver: 0.1 mm sideways moves the length by about 2.4 mm. So I claim tick 133, which is off by forty times
that, and not tick 132, which is off by about 3 mm.)

**What that establishes.** The library's cast, called as plan 3 asked and as the program called it, gives answers
that are wrong by more than plan 3's marks allow: by millimetres and degrees at an edge, by a decimetre at a
face. The fault is in what the library accepts (the lines above), not in the call: the same call is exact a tick
away. **So the first build's failure of K0-7 was a true finding about the library, and section 2 of
`FINDINGS.md` is right in its main claim.**

**What I did not establish.** (a) How often and how far the cast is off for each size of solid: `cast-1.out`
gives counts for seven sizes, and I checked single poses, not counts. (b) The builder's reference arithmetic
(`kerb_spike.rs`, `first_contact`): I read its mathematics and it is sound for a wheel against one face and its
top edge, where it reduces to the closed form above. **At an outside corner it is wrong**: it takes the greatest
of four answers, one for each upright face with the top, and each of those describes a solid that runs on without
end along its face. A wheel that stands diagonally outside a corner, over neither face's top, then gets a contact
where the box has none. `FINDINGS.md:56` says the corners were left out; they are not left out, they are
answered wrongly. (c) Anything about arithmetic of the game's own in the form this plan gives it (7.2b, 7.4b),
which no run has seen. **These are the rerun's first checks, K0-9 to K0-11, K0-13, P5 and P6, before any mark
runs** (6.4).

### 2.8 A kerb is not always a box

The builder's question 1 asks whether a kerb is always a box. **It is not**, by what the city plan and the two
tasks say:

- The city plan's row for road borders lists fifteen kinds, "each with its kind, height, face and width as a
  country's data" (`driving-simulator/city-plan.md:72`). Borders as data: "a kind (…), a height, a face (upright,
  sloped or rounded), a width, and the length of its transitions (a dropped kerb's ramps)" (`:163-170`), with
  heights from flush (0 to 30 mm) through mountable (30 to 80 mm) and full (100 to 150 mm) to 250 mm.
- The research gives the shapes: half-battered and full-battered faces (`research_notes/city-design/borders.md:121`,
  `:133`: a half-battered face stands at 81°), bullnosed and 45° splayed units and units laid on a radius
  (`:130`), droppers that fall about 105 mm over one unit (`:132`), a top front edge rounded to 25 mm (`:163`).
- Today is narrower: "today's model, whose district has one kind of kerb, drawn 0.12 m high"
  (`city-plan.md:79-81`); T-2234 says "a kerb has no kind or height, and streets meet at right angles"
  (`project/tasks/T-2234.md:59`) and is not started; T-2242 says "The physics ground is one flat plane … while
  the game draws pavements 0.12 m high" (`project/tasks/T-2242.md:58`).

What follows for this design, in three parts:

1. **The seam does not know a box.** The suspension asks one question (for a wheel's pose, shape and reach: at
   most one contact) and takes any answer (section 8, Boundaries). Plan 3 had this.
2. **A way of finding the first contact must not be a box's arithmetic.** The game's own arithmetic (7.2b) is
   therefore stated over a convex solid's support function, of which a box is one case, and K0-11 measures it on
   a splayed and on a rounded profile. Today's district is upright boxes that meet at right angles, so **every
   junction has outside corners**: a kerb's ends are not a rare case there, and K0-10 measures them.
3. **The behaviour marks are run on upright kerbs only**, as in plan 3 (its 13.4). How a wheel behaves on a
   splayed, battered or rounded kerb, and along a dropper's ramp, is not measured here. That is said in the
   spec's limits; the kinds and profiles are T-2234's data, and the marks are run on them when they exist.

### 2.9 How the engine steps a body, and what a tick's energy therefore is

**The step, as the engine's source has it.** In one tick the vehicle's update gives the body impulses, which
change its stored velocity at once (rigid_body.rs `:1451-1459`, `:1512-1516`); the air's drag is one of them
(copy mod.rs `:342-343`). Then the engine steps, with one sub-step a tick (`<copy>/crates/sim-core/src/world.rs:18-21`),
in this order:

1. it takes the stored velocity (worker.rs `:65`) and adds the tick's forces, gravity among them (worker.rs
   `:75-77`, `:286-290`; components `:1054-1057`). The vehicle gives impulses and no forces, so nothing else is
   added, and nothing at all to the turning rate
   (controller `:454`, `:685`, `:700`; copy mod.rs `:342-343`).
   **Then it gives the turning rate its own gyroscopic turn** (worker.rs `:293-312`): the angular momentum is
   turned by −ω × (I ω) × DT and brought back to its size (rigid_body.rs `:2196-2205`). That is on unless a
   body turns it off (rigid_body.rs `:1694-1695`, `:1732`), and the car's body is built with the defaults but
   for its sleep (copy mod.rs `:97-101`). It is the inertia's own turning, Euler's term, and no push from
   outside: it changes the rate and does no work to the first order;
2. it solves the body's contacts once **with their bias** (worker.rs `:611-637`; one pass, parameters `:414`);
3. **it moves the pose by the velocity it has then** (worker.rs `:682-692`; components `:908-922`), after
   holding that velocity to 400 m/s and to a turn of 45° a tick, 47 rad/s, neither of which a car comes near
   (worker.rs `:24-29`, `:649-679`; parameters `:390-396`, `:423`, `:430`);
4. it solves the contacts once more **without bias** (worker.rs `:710-728`; one such pass is the default,
   parameters `:415`, and the game's world sets gravity, the step's length and the sub-steps and leaves the rest,
   `world.rs:14-21`); a contact that bounces is given its bounce after that, once (worker.rs `:731-736`), which
   like both solvings acts on a body only through a contact of its own;
5. only then it writes the velocity back to the body (worker.rs `:964-975`), times a damping factor that is
   exactly 1 for a body with no damping, as the car's is (components `:859-865`; rigid_body.rs `:1717-1718`);
6. last, and only for a body that moved fast in the step, **it sweeps the body's collider** from the pose the
   tick began with to the one just reached, against the fixed solids, **and where the sweep meets one it sets
   the pose back to that meeting; the velocity stays as written**
   (`rapier3d-0.36.1/src/pipeline/physics_pipeline/substep.rs:583-611`;
   `rapier3d-0.36.1/src/dynamics/ccd/ccd_solver.rs:17-20`, `:335-349`). This sweep against tunnelling is on
   for every dynamic body unless the world turns it off, and the game's world does not (parameters `:424`;
   substep.rs `:494-499`; ccd_solver.rs `:67-69`; `world.rs:14-21`). A body is fast when its farthest point
   moved more than half its collider's least half measure in the tick (components `:1143-1145`, `:1151-1176`;
   worker.rs `:998-1005`). The car's box has the half measures 0.90, 0.65 and 2.35 m (2.2; copy mod.rs `:102`), a
   box's least one is what the library takes (`parry3d-0.31.1/src/shape/shape.rs:777-779`; components
   `:1246-1248`), and the farthest point is taken
   as about 2.97 m from the centre of mass (components `:512-534`; calc.: 0.368 m to the box's centre and
   2.599 m on to a corner). So **the car is fast above 19.5 m/s, 70 km/h, less 2.97 m/s for each rad/s it
   turns at** (calc.: 0.325 m a tick). The body tells after each step whether it was (`is_ccd_active`,
   rigid_body.rs `:652-654`).

So for a tick that starts at pose x_n with the stored velocity v_n, with v′_n the velocity after the vehicle's
update and u_n the velocity that moves the pose:

u_n = v′_n + g × DT + (what solving 2 gave), x_(n+1) = x_n + u_n × DT, v_(n+1) = u_n + (what solving 4 gave).

The turning goes the same way, with the gyroscopic turn where the linear motion has gravity: with ω′_n the
turning rate after the vehicle's update and ω″_n that rate after the gyroscopic turn, the rate that turns the pose
is ω″_n + (what solving 2 gave). The library gives ω″_n by a public function of the body, the same arithmetic
the step runs, on the same rate and the same orientation (`angvel_with_gyroscopic_forces`, rigid_body.rs
`:1602-1615`; the step's copies of both, `rapier3d-0.36.1/src/dynamics/solver/solver_body.rs:98-108`); the
program reads it after the vehicle's update and before the step (6.3).

In a tick in which the sweep of step 6 set the pose back, the pose has moved by less than step 3's velocity × DT.
The reading below takes u_n from the two poses there as everywhere, and such a tick is treated as a tick with a
contact of the body.

**Where the body has no contact and the sweep of step 6 does not run, solvings 2 and 4 do nothing and u_n is
v_(n+1).**
Plan 5 took that for every tick. **It is not so in a tick in which the body's own collider has a contact**, and the fifth review's first
disagreement holds: solving 2 carries the contacts' bias and solving 4 does not (worker.rs `:611-615`,
`:710-712`), so the pose is moved by a velocity the body does not keep. The first build's trace shows it: from
tick 82 to tick 83 the body's height goes from 0.5382 to 0.5378 m, 0.0004 m down, while the velocity stored for
tick 83, −0.0158 m/s, times the tick is 0.00026 m (`ticks2-1.out:1998`, `:2003`; the tick is marked `BODY`). Such
ticks are in the runs EN reads: the body met the block under W1 in E5 at 45° and 15 km/h, and under W2n and W3
in E1 at 12 cm, and it met the kerb under W2n and W3 in F1 (`energy-1.out:31`, `:59`, `:77`, `:73`, `:91`).

Every push of the vehicle's update in tick n is worked out **at pose x_n**: the springs' lengths, the contact's
normal, the kerb's answer. The velocity u_(n−1) is what carried the body from x_(n−1) to x_n, and u_n is what
carries it on to x_(n+1). So a velocity of this engine does not belong to a pose: it belongs to the stretch
between two poses, and two of them meet at each pose. **And the velocity of a stretch is known from its two poses
alone, whatever the engine did in between.**

**The reading chosen: from the poses the engine reports, with no model of the step's order.** Of the two ways
the brief offers, this plan takes the second. A reading built on the order above would need what solving 2 gave,
and the engine keeps no record of it apart from the pose it moved; to model it would be this plan's guess at the
solver's inside, which is what failed in plan 5. The poses need no model: whatever the engine did between the
start of a tick and its end, the body went from one reported pose to the next. (The engine does the same where
it needs the velocity that moved a body: it takes it from the two poses, worker.rs `:987-993`.)

- **u_n** is (the centre of mass after tick n's step − the centre of mass at tick n's start) / DT. The body's own
  origin is its centre of mass (copy mod.rs `:99`), so that is the reported position.
- **Ω_n** is the turning between the same two poses: with (x, y, z, w) the quaternion of the turn that takes the
  orientation at the tick's start to the one after its step, in the world's axes (the later orientation times
  the inverse of the earlier), Ω_n = (2 / DT) × (x, y, z) / w. For the engine's own move of the pose
  (components `:916-920`) that gives back the rate that turned the body, to rounding; it differs from the
  turn's angle / DT by under a part in 100,000 at the 0.35 rad/s of E2 (calc.). It lies along the turn's own
  line.
- At the first tick after the program has set the body's pose or velocity between two ticks (a start, a
  placing), the arriving velocities u_(n−1) and Ω_(n−1) are the stored ones, v_n and ω_n.

**The energy of the motion at tick n** is read from the two velocities that meet at its pose, as their product:

E_n = ½ m u_(n−1) · u_n + ½ Ω_(n−1) · (I_n Ω_n) + m g y_n + the springs' energy at the lengths pose x_n gives,

with I_n the inertia in the world's axes at pose x_n and y_n the height of the centre of mass there. Everything
of tick n is known once tick n's step is done. Four facts make this the reading and not one of several:

1. **Its change over a tick is the trapezium's work of whatever moved the body, by algebra alone.** Write
   Q_n = m (u_n − u_(n−1)): the whole push the motion shows at pose x_n, whoever gave it and in whatever order.
   Then E_(n+1) − E_n = ½ u_n · (Q_n + Q_(n+1)) + the stored energy's change, and u_n × DT is x_(n+1) − x_n
   exactly, because that is how u_n is defined (calc.). Nothing about the engine is assumed in it. The turning
   goes the same way with T_n = I_n (Ω_n − Ω_(n−1)), and as exactly: the inertia's own turning between two
   poses adds nothing, because the turn from x_n to x_(n+1) is about the line of Ω_n, by how Ω_n is defined,
   and a turn about a line leaves Ω · (I Ω) along that line as it was (calc.).
2. **So it is kept exactly wherever the force is constant or linear in the pose**: a body in free fall, and a
   body on a spring with no damper. For both the trapezium rule gives the stored energy's change exactly.
3. **Every other reading carries a term of its own.** Read with the velocity a tick starts with, as the first
   build read it, a falling body loses ½ m g² DT² each tick: 19.4 J for 1450 kg. Read with the mean of the two
   stored velocities, as plan 4 read it, the energy carries (m / 8) |v_(n+1) − v_n|² +
   (1 / 8) (ω_(n+1) − ω_n) · I (ω_(n+1) − ω_n) more than the product of the two (calc.:
   ¼ (a + b)² = a b + ¼ (a − b)²). That term is constant in free fall, so plan 4's check could not see it, and
   it is not constant when a wheel's push changes. Plan 4 bounded it with 90 J, from the suspension's cap on the
   two front wheels, and the bound does not hold: the two rear wheels at their cap, on their lever of 1.62 m,
   give 0.267 rad/s and 25.7 J where plan 4 had 0.178 rad/s and 11.4 J, and the tyre's friction and the body's
   own contacts are under no cap at all (`project/reviews/T-2241/plan-4.answer.json`, the second disagreement;
   2.2). Read as the product of the two **stored** velocities, as plan 5 read it, the energy is this plan's in
   every tick without a contact of the body, to the pose's rounding, and in a tick with one it is off by
   ½ m (v_n · v_(n+1) − u_(n−1) · u_n) and its turning twin, for which plan 5 had no derivation
   (`project/reviews/T-2241/plan-5.answer.json`, the first disagreement).
4. **Its energy of motion is never the larger one.** u_(n−1) · u_n is never above the mean of the two squares.
   Where a velocity changes its sign between two ticks the product dips below both; it does not go above.

The pose is an f32, so a step's sum is rounded: within 64 m of the origin by at most 0.0000019 m, which is
0.00012 m/s in u_n and under 0.7 J in E_n at 15 km/h (calc.). It does not add up from tick to tick, because the
poses are what is read. The energy the marks read (below) carries next to none of it: there the rounding is on
both sides.

**Whose push it is: three recorded velocities part a tick's change.** With v′_n and ω′_n the body's velocity and
turning rate after the vehicle's update of tick n and before the engine's step, Q_n = C_n + G + X_n:

- **C_n = m (v′_n − v_n)** is what the vehicle's update gave: everything the wheels do under every rule of
  section 7, and the air's drag. No rule of this plan acts anywhere else (7.2).
- **G = m g × DT**, downward.
- **X_n = m (u_n − v′_n) − G + m (v_n − u_(n−1))** is **the step's remainder**: what the step of tick n did to
  the motion before it moved the pose, beyond gravity, and what the step of tick n − 1 did after it had moved
  the pose. Its turning twin is Y_n = I_n (Ω_n − ω′_n) + I_n (ω_n − Ω_(n−1)), which holds the gyroscopic turn
  as well, I_n (ω″_n − ω′_n).

By the order read above the remainder is the body's own contacts, in the turning the gyroscopic turn, in a tick
in which the sweep of step 6 set the pose back that setting back, and nothing else. **That is checked and not
taken on trust**: in every run that reads the energy, at every tick, each of the remainder's two parts must be
within rounding whenever, in the step that part belongs to, the engine had no contact for the body and the
sweep of step 6 did not run for it, the turning's first part once the library's own figure for the gyroscopic turn is
taken from it (IC3e, 6.4). A step that did anything else to the body, a damping, a cap, another term of the
engine's own, would fail it.

**The work of the body's own contacts** is the remainder's work by the same trapezium:
W_(n+1) = W_n + ½ u_n · (X_n + X_(n+1)) + ½ Ω_n · (Y_n + Y_(n+1)), and W is 0 at the tick a mark names as its
reference. The gyroscopic turn is in it and adds next to nothing: its work is of the second order in the tick,
under 0.01 J a tick where the car rolls at 0.3 rad/s and pitches at 0.2 rad/s together (calc.:
DT² |ω × I ω|² / the least inertia, with 137 N m and 596 kg m²). It is left in W, and not parted from it, so
that what follows stays an identity.

**The energy is E − W.** By fact 1, and because gravity's work over a tick is the change of m g y exactly,
E − W changes over a tick by ½ u_n · (C_n + C_(n+1)), the same with the update's torques, and the springs'
stored energy's change, and by nothing else: **the trapezium's work of the wheels' forces over the travel the
body really made, in every tick, with a contact of the body or without one.** That is an identity. Plan 5 said
it of its own reading and could support it only where the body touches nothing.

**What a mark may read of it: the ticks before the body's first contact in the run, and none after.** The
identity holds in every tick. A bound for a sound rule does not follow from it once the body has a contact, and
this plan does not pretend to one:

- Where the body touches nothing, a tick's travel is DT × the velocity that the vehicle's update and gravity
  left (the order above; IC3e reads that in the very runs). A wheel's push then works over a travel made by the
  update's pushes and by gravity alone, and what the reading can show beyond what was paid is the short list
  below, each term with its size. Every bound of 6.4 stands on that.
- In a tick with a contact of the body, and in the tick after it, part of the travel is made by the contact's
  solving. Solving 2 pushes a body that has sunk into a solid out of it, at up to 3 m/s (parameters `:267-272`),
  and that speed moves the pose though the body does not keep it. The wheels' forces are sized from the stored
  velocity, and they then work over that travel as well. A force that only ever takes energy from the motion it
  was sized from, a damper, the tyre's friction, a face's impulse, can so be credited with work it never did.
  For a tyre that stops a sideways speed v while the contact moved the body at a speed a in the same tick it is
  up to ⅛ of the mass it acts on × a² (calc.: −½ m v² + ½ m a v, greatest at v = a / 2): 7 J for the whole car
  at 0.2 m/s, and there again in every tick the contact lasts. To take that out, as W is taken out, the
  vehicle's update would have to be parted into the springs' forces, whose work over any travel is real and is
  stored, and the rest. That parting is a model of the library's suspension with its clamp and its cap, and this
  plan has none it could check (section 17).

So **an energy mark reads E − W from its reference up to the tick before the first tick in whose step the engine
has an active contact for the body's collider, or in whose step the engine's sweep against tunnelling ran for
the body** (step 6; not a wheel's sweep, which is a finder's), in that
run and for that candidate; where there is no such tick, to the run's end. This plan calls that tick **the
body's first contact** in the run. The sweep is in the rule because it too can move the pose by something the
wheels did not size their forces for, and it may do so in a tick for which no contact is reported yet. It
cannot run at the speeds of the runs that read the energy: at 15 km/h the car would have to turn at 5.2 rad/s
(calc.: (19.5 − 4.17) / 2.97). The program prints, for every run, the number of ticks in which it ran. Within
the stretch W holds the gyroscopic turn's work and nothing else, some hundredths
of a joule, and E − W is the wheels' account with nothing guessed. From the body's first contact on, E, W and
E − W are printed for every tick, `recorded`, with the largest rise of E − W after it, and no mark reads them.
The stretch ends where the bound's derivation ends; nothing in that looks at a candidate.

What the energy marks do not judge, then, is a wheel's rule after the body has struck, and what the body's own
contact does to the car. F6 and U1 still bound what a driver would see of the second. For the first: a rule that
gives a wheel a lift nothing paid for gives it at every kerb that wheel climbs, and a run in which the body
touches nothing is read to its end (in the first build that was every run of E2 under every rule,
`energy-1.out:25-28`, `:43-46`, `:61-64`, `:79-82`). What the reading can still show, inside the stretch a mark
reads, that the car does not have is listed next, each with its size.

**What is left in it, and is real:**

- **A force that is not linear in the pose.** The kerb's curve of 2.3 is one. For the rigid wheel of 2.3 with
  the body held at its height, at 15 km/h (a tick's travel of 0.0694 m) and a first answer at x_e, the
  trapezium rule's remainder is, tick by tick: +4.3, +1.1, +0.4 and −14.7 J a front wheel on 12 cm, so 5.8 J
  upward at the most; +3.1, +1.0 and −1.5 J on 8 cm, so 4.1 J (calc.). It goes with the square of a tick's
  travel: under 0.3 J at 3 km/h.
- **A wheel's first answer.** A kerb's edge that the wheel reaches between x_n and x_(n+1) gives its first push
  at x_(n+1), with the spring already shortened by the lift the wheel has there; the stretch of travel before
  it was not paid. 6.4 derives its size, V_1.
- **The clamp.** Above the bump travel the library holds the suspension's length (2.3), and the spring's stored
  energy stops following the wheel. What that does to the energy depends on the answer's normal (calc.). Under
  a normal that leans as the kerb's circle does, the motion pays the spring's force × tan θ over every metre,
  and tan θ × dx is the lift dδ (2.3): so it pays the force over the kerb's whole lift, whether the body has
  risen that far or the wheel is drawn sunk. What the held spring could not store is given to the body once the
  wheel is on the top. The energy then dips, by up to k (c0 + travel) (h − travel) = 267 J a front wheel on
  12 cm, and comes back to where it was, not above. Under an answer with no leaning normal (W2) nothing was
  paid, and the same 267 J and the spring's own 437 J are a rise. So B has no term for the clamp, and EN reads
  the 12 cm runs with it in them.
- **The cap.** Where the library's cap cuts the force along a leaning normal below the spring's force / u, the
  spring is shortened by the kerb's geometry with less push than its rate asks, and the difference is stored
  without being paid. At the standing load that needs u < U = 0.30 (7.4); with the spring at its stop it needs
  u < 0.47 (6,666 N against 14,224 N, calc.). B has no term for this either: it is energy nothing paid, EN is
  there to find it, and FINDINGS-2.md says where a rise came in ticks with a capped wheel.
- **A loss at a reversal.** A damper's force, the tyre's friction and rolling resistance are sized from the
  velocity a tick starts with and, in this reading, do their work over the travel of the tick that follows.
  Where the two have one sign a loss lowers the energy. Where a speed turns round within a tick it can raise
  the reading for that tick: a damper of rate c whose speed goes from a to −b adds (c DT / 2) b (a − b), at
  most (c DT / 8) a² (calc.). For the sedan's stiffer rate that is 8.3 a² J: 2.1 J a wheel at 0.5 m/s, which is
  what a wheel's capped impulse changes at its own hard point in a tick (237 N s × 0.0021 per kg, calc.), and
  0.2 J for all four wheels in the bounce of IC3c. It is small, it is no energy the car has, and it is counted
  in EN's allowance (6.4). A face's impulse never does this: it leaves no speed along its own line. (In and
  after a tick with a contact of the body the same forces also work over a travel the contact made. That term
  has no bound here, and no mark reads those ticks: above. IC3d prints its size for one case, a body's blow
  with all four wheels at work on the flat, 6.4.)

**Why plan 3's EN could not be judged, and why plan 4's and plan 5's could not be either.** Plan 3 said "the
largest rise of mechanical energy above its value at the tick before first touch" and "at most 100 J", and did
not say with which velocity. The builder read the pose and the velocity a tick starts with, which pairs the
spring's energy at x_n with a velocity that has not yet felt the push from x_n; by fact 3 that reading is off by
a term of its own. The 100 J had a reason only at walking pace (plan 3, 6.4: 21 J a wheel and one tick's step).
Plan 4 read the mean and gave its extra term a bound that does not hold (fact 3). Plan 5 read the product of
the stored velocities and derived it from an order of the step that is not the engine's where the body has a
contact, and EN's runs have such ticks. This plan reads the poses, whose energy changes by the trapezium's work
and no more whatever the engine's order; measures the body's own contacts and takes their work out; lets a mark
read the result only up to the body's first contact, where the bound's derivation ends; and derives EN's bound
from what is left of the wheels' account there (6.4): by the derivation above and not by what any option then
gave (section 14).

## 3. The options

Two things are compared, and they are kept apart: **how a wheel's first contact is found** (the finder), and
**what the wheel does with it** (the wheel's rule).

### 3.1 The finder

| | What it is | Status |
|---|---|---|
| **L** | The library's shape cast, called exactly as plan 3 asked and as the first build called it (7.2, step 2) | Kept, unchanged. By 2.7 it is expected to fail the finder's checks; it is run so that the rerun shows it by checks that share no code with the builder's reference |
| **G** | Arithmetic of the game's own: the wheel's cylinder against a convex solid, by support functions (7.2b) | New since plan 3 |

What G must settle before it can be compared, each answered in 7.2b and each with its check:

1. **Where sine and cosine come from: nowhere.** G uses no angle. Its directions are mixtures of three axes with
   plain weights, and its arithmetic is sums, products, quotients and square roots, which rule 3 allows anywhere
   (2.1, last row). Nothing is added to `fmath`. Rule 3 has no lint (2.1), so the program carries a check of its
   own for it (K0-12), and the delivery is asked for one by name (section 8, criterion 1).
2. **A kerb's ends.** At an outside corner the contact's normal lies in no face's plane, and an arithmetic that
   looks only along the faces invents contacts (2.7). G searches the whole quarter of directions between the
   solid's up and its two faces there. K0-10 checks it against the reference of 6.4.
3. **How the solids near a wheel are found, and what many kerbs cost.** Not by going through every collider, as
   the first build's diagnostic did (`kerb_spike.rs:773-788`), which a district of "a few thousand fixed shapes"
   (`city-plan.md:194-197`) forbids. The engine's own tree is asked for the colliders whose boxes meet the swept
   wheel's box, through the raised-ground filter (2.1; queries `:425-443`). C1 to C7 measure it, C4 and C5 with
   many solids.
4. **Whether a kerb is always a box.** It is not (2.8). G is stated for a convex solid; K0-11 checks a splayed
   and a rounded one.

Weighed and not made options of the comparison, each with a reason that does not come from the diagnostic:

- **The cast against each box cut to what lies near the wheel** (the builder's way b). The library's acceptance
  of a bound that did not converge is the same at every size (2.7): cutting changes how often it happens, not
  whether. And the length of the cut would be a constant with no source but the runs.
- **Another query of the library** (way d). A contact or a distance between the wheel placed at a length and a
  solid goes through the same simplex code in f32 with the same tolerance (cast of two `:31-64` already falls
  back on it), and finding the first contact with it needs a search of the game's own around it: G's search with
  the library's rounding inside. The library's cast for a turning shape (queries `:525`) is for another question.
  It comes back only through a QUESTION.md, if G fails its checks.
- **Reading the cast's status.** It does not say whether the cast converged (2.7).

### 3.2 The wheel's rule

| | What it is | How it is built on the pinned library |
|---|---|---|
| **W1** | Today's ray | copy mod.rs `:328-335`, unchanged |
| **W2** | The wheel's shape swept down its travel sets the suspension's length only (the city plan's W2: "A sweep still sets only the suspension", `borders.md:335`; `city-plan.md:177-180`) | One first contact per wheel; the library is given the swept distance with the suspension's own axis as the normal |
| **W2n** | The same sweep; its contact's normal goes where the ray's goes today, and the suspension's impulse acts at the swept contact, in the tyre's centre plane. Added by plan 2: it is what the library's arithmetic already does with a normal (2.1) | As W2, with the swept contact's normal, and one torque impulse per wheel that moves the impulse's line of action (7.2, step 7) |
| **W3** | W2n, and a contact too steep for the suspension to carry is a kerb's face: it stops the wheel without bounce, and the wheel is not lifted while the face holds (the city plan's W3, `city-plan.md:180-181`). **Exactly as plan 3 wrote it** | As W2n, plus section 7.4 |
| **W4** | W2n, and a face is told by where the wheel is, not by the first contact's normal: the wheel is in a face while it would be clear of the raised ground much sooner by moving sideways than by rising. New since plan 3 | As W2n, plus section 7.4b |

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
  later: the suspension asks one question and does not care who answers. G is a step toward it, not it: G still
  reads colliders.
- **A guard collider per wheel with the engine's contact** for the face, filtered by a contact hook
  (`rapier3d-0.36.1/src/pipeline/physics_hooks.rs:236-322`). It does what 7.4 does with the engine's solver, but
  adds colliders and bytes to every world's state, needs its pose set every tick and a hook object in the step
  (`<copy>/crates/sim-core/src/lib.rs:403` calls `physics.step()`, which is `step_with_events(&(), &())`,
  `rapier3d-0.36.1/src/pipeline/physics_world.rs:130-132`). The face's impulse of W3 and W4 keeps nothing between
  ticks.

## 4. What each option is judged by

1. **One fixed step; the same inputs give the same states; a snapshot restores and continues the same; a fault is
   judged the same in every replay** (`docs/driving-simulator/system-model.md:88-97`, `:98-107`, `:108-122`,
   `:123-129`). Finder L is the library's, built with `enhanced-determinism`
   (`rapier3d-0.36.1/Cargo.toml:73-76`), as the ray and the solver are. Finder G and everything else the design
   adds is plain arithmetic: sums, products, quotients and square roots, each of which gives the same bits on
   every platform, with a fixed number of steps and no fused multiply-add. Sine and cosine are needed only for
   the wheel's axle, by the library's own formula, and come from the crate's `fmath` (copy mod.rs `:462`), as
   rule 3 asks (`system-model.md:91-93`). **What the wheel computes is a function of the tick's state alone**: it
   keeps nothing of its own between ticks, and the snapshot's layout does not change. Two things are said beside
   that, not hidden under it: what needs memory (a touch that began, a distance driven mounted) is the fault
   engine's and lives in its state (7.5); and the library's cached contact, which the snapshot does hold, names a
   plate after such a tick and must never be read (7.5). Measured by the gates FL and SA.
2. **Rule 6: the recorded drives keep their paths and faults** (`system-model.md:123-129`). An option must add
   exactly nothing where nothing is raised. Measured by FL; decided for the drives in section 11.
3. **The three things in the title.** The edge: marks E1 to E5 and EN. The face: F1 to F7. Strips narrower than a
   tick's travel: N1 to N3.
4. **The borders of the research** (`borders.md:275-286`, the bands against the sedan). Marks are set at 0.08 m
   (parking strips, `:138`) and 0.12 m (the common upstand, `:131`, `:138`, `:144`). Recorded without a mark:
   0.025 (crossovers, `:135`), 0.05 (entrances, `:170`) and 0.15 m (`:157`, `:167`; the sedan's underside is at that
   height, so the body takes part). The body is measured at 0.20 m (`:160`). Strips: the car-park wheel stop's
   section, 0.11 high and 0.16 deep (`:232`), a low separator 0.05 high (`:231`) and a 25 mm upstand (`:135`).
5. **What the tests judge, and what the game asks** (`borders.md:253-254`, `:262`, `:268`, `:270`): touching a
   kerb, mounting it, and in Japan the distance driven while mounted or after dropping off. So the physics must
   give the fault engine, per wheel and tick, two facts that do not depend on which rule answered for the
   suspension: the wheel touches a border's edge or face, and the wheel stands on raised ground, each with the
   border's identity (7.5). A wheel stopped square against a kerb is a touch and not a mount: mark T3. A tyre that
   scrapes along a kerb while parking is a touch and not a mount either (2.6): mark F7. T-2243 judges.
6. **The cost per step**, against the mark the vehicles' measurement used, 50 microseconds
   (`project/reviews/T-2151/measurements/hitch_spike.rs:1113`; `SPEC-sim-vehicles.md:780-782`). Marks C1 to C3 and
   C7; C4 to C6 record what the cost grows with. C7 is the district with its traffic: the world the player
   drives in, where the tree a sweep walks holds every other collider too.
7. **What the traffic's vehicles keep**: their boxes, placed on their lanes by plain arithmetic
   (`driving-simulator/crates/sim-core/src/traffic.rs:439-441`, `:1104-1132`), parked ones as fixed boxes
   (`:276-285`). No option gives them wheels; they never mount kerbs (`city-plan.md:183`). The sweep and the face
   take only raised ground (the roles of 7.1), so **no first contact is worked out against a traffic box**. That
   is not the same as costing nothing: a sweep walks the tree that holds every collider, and each leaf it reaches
   that is not raised ground costs a test of the filter (2.1). Under finder G the tree is asked for every
   collider whose box meets the swept wheel's box, so the ground's box is such a leaf whenever a wheel is within
   reach of the ground, and a traffic box whenever the swept wheel's box meets it. Under finder L the cast's
   walk may stop short of a leaf once it has a nearer hit. C1 measures the walk with the ground alone and C7 with
   the district's traffic.
8. **More axles and trailers.** A unit has ten wheels at most, and a combination is a towing unit and at most one
   trailer, so twenty wheels (`SPEC-sim-vehicles.md:215`, `:780-781`); twin tyres are one wheel in the physics
   (`:166-171`); a unit's rays leave out every body of its combination (`:222`); a wheel's cap is what its unit
   carries (`:217`). Every option is written per wheel, with no four in it. **But only the sedan is measured**: it
   is the only vehicle the copy holds and the live tree ships (2.2). The constant U of 7.4 is the sedan's; the
   behaviour marks are the sedan's; the cost is the sedan's four wheels. The spec says so in its scope and limits.
   The cost of twenty wheels is a calculation from measured parts (C6): evidence of another kind, and the spec
   keeps the two apart wherever it gives a number.
9. **The body as a second way to meet a kerb, and dropping off.** The box starts at 0.15 m (copy mod.rs
   `:390-404`, `sedan.toml:32`), so a kerb above that meets the body through the engine's ordinary contact, the
   same under every option. Recorded as B1; dropping off is mark D1.

## 5. The choice, and the rule that decides it

**Provisional choice: finder G with W4.** This is an expectation, written before the rerun, and it decides
nothing. Reasons: the tests judge touching and mounting apart (`borders.md:254`, `:270`), so a kerb must hold a
slow wheel and let a fast one up. By calculation W1 and W2 lift a wheel with no force against the motion (2.3).
W2n is right while the suspension can carry the contact and wrong where the library's factor of 10 and its cap
take over (2.1), which is the tyre's side at a shallow angle. W3 hands those contacts to a stop without bounce,
but it tells a face by the first contact's normal, and once a held wheel overlaps the kerb that contact is no
longer the one the wheel is in (7.4b). W4 tells a face by where the wheel is. Finder L is expected to fail its
checks (2.7).

**The rule. It is fixed here, before the rerun, and it is the whole rule.**

- **A candidate is a pair**: a finder and a wheel's rule. There are ten: L or G, with W1, W2, W2n, W3 or W4.
- **The program's own checks** are K0-1 to K0-4, K0-4b, K0-6, K0-8, K0-12, K0-14 and IC1 to IC7 with IC3b,
  IC3c, IC3d and IC3e (6.4). A failure is looked for in the program first; the fault is fixed, the failed run is kept, and the run is
  repeated. At most two repairs for one check. A check that still fails then, or whose failure the builder
  traces to the library doing something other than this plan says, is a QUESTION.md: it is never repaired by
  changing the check.
- **The finder's checks** are K0-5, K0-7, K0-9, K0-10, K0-11 and P5. Each is read for L and for G.
  - **A finder that fails one of them is out, with all five of its candidates.** For L that is no QUESTION.md:
    it is the result 2.7 expects, and the rerun goes on. Nothing of L is repaired: it is the library, called as
    written.
  - G is the program's own arithmetic. A failure of G is looked for in the program first, with at most two
    repairs for one check, every failed run kept. The reference and the closed forms those checks are read
    against are the program's too and are repaired the same way. **The reference judges no finder before its own
    check, K0-14, has passed** (6.4), and it judges one only where its own answer is certified. Where a finder
    and a certified answer part, the finder is wrong there, unless the finder's two witnesses of 6.4 hold as
    well: that cannot be, and is then a fault of the program.
  - If L passes all its checks, which 2.7 does not expect, that is a finding against 2.7, written into
    FINDINGS-2.md with the numbers; L's candidates then count like any other.
- **W4's checks** are K0-13 and P6. Each is read once with each finder, since W4's lift comes from the finder's
  sweep. A failure is looked for in the program first, with at most two repairs for one check. **If W4 still
  fails one of them with a finder, the candidate of that finder with W4 is out**, as a finder's five are. That is
  no QUESTION.md, and the rerun goes on with the other candidates.
- **K0-12, K0-14, K0-9, K0-10, K0-11, K0-13, P5 and P6 run first, in the mode `finder`, before any mark runs**
  (13.1). K0-14 is the reference's own check: while it fails, K0-10 and K0-11 are not read for any finder.
  If G still fails a finder's check after its repairs, the build ends there with a QUESTION.md and the marks are
  not run. With L out, as 2.7 expects, no candidate could be chosen, and the money is better kept; should L have
  passed where G failed, that is a finding the planner must read before any mark. K0-5 and K0-7 need a car and
  stand at the head of each `marks` output (6.4): if G still fails one of them after its repairs, the build ends
  with a QUESTION.md all the same, and the marks that output printed are kept and decide nothing.
- **A void mark.** A mark is void only when the instrument check that guards it failed (6.5). A void mark is
  neither passed nor failed, and the build stops with a QUESTION.md. **So EN chooses nothing unless IC3, IC3b,
  IC3c, IC3d and IC3e have passed**: IC3d is the reading's check in the body's own contact, and IC3e is read on
  EN's own runs.
- **A mark not reached.** A run that is meant to touch a kerb and prints `no touch` for a candidate leaves every
  mark read from it `not reached` for that candidate (6.4, 6.5). So does, for a mark that reads the energy, a
  run in which the body's first contact (2.9) comes no later than the wheel's first touch: it has no tick to
  read (6.4, EN). Neither is a fault of an instrument, and neither voids anything. In the table below each
  counts as not passed.
- **The gates** are FL1 to FL4, SA1, SA2, C1, C2, C3, C7, U1, T1, T2, P1 to P4, P7, MG1 and MG2. **The behaviour
  marks** are E1 to E5, EN, F1 to F7, N1 to N3, D1 and T3. Each is read for every candidate that is not out. For
  a candidate that is out they are run and printed all the same, so that the table is whole; they decide nothing
  for it.
- A candidate's result on a mark is what the run printed. A mark a candidate passes is passed, also where the
  calculation expected it to fail; a mark a candidate fails is failed, also where the calculation expected it to
  pass. Either surprise is written into FINDINGS-2.md and changes nothing in the rule.
- **The first build's results are not counted.** They stay as they were run and are compared with the rerun's
  (6.1, the repeat check), but the choice is made from the rerun's outputs alone, every mark of it.

| Result | The spec's choice |
|---|---|
| One or more candidates pass every check that is theirs (the finder's, and W4's where the rule is W4), every gate and every behaviour mark | The first of them in the order L before G, and within a finder W1, W2, W2n, W3, W4: the simplest that does the job. If its rule is W1 or W2, the spec says the research's calculation did not hold and gives the numbers. If it is W2n, the spec says a face needs no rule of its own. If its finder is L, the spec says what 2.7 got wrong |
| No candidate passes everything (a check or mark failed or not reached, for each) | **No choice**: QUESTION.md with the results table. The spec is not written. The plan says this plainly: a second build that ends with no choice is a possible and an honest end, and nothing in this plan is arranged to prevent it |
| G fails a finder's check after its repairs | QUESTION.md at once: before the marks for a check of the mode `finder`; for K0-5 and K0-7 with the marks of that output kept and deciding nothing (above) |
| A void mark; a check of the program not repaired in two tries | QUESTION.md, as said above |
| Anything else (a run that cannot be made as written, a result the rows do not cover) | QUESTION.md |

The builder never changes a candidate's rule or constant to make a mark pass. An API call that gives the same
quantity by another name may be used and is said in FINDINGS-2.md; a quantity that cannot be had is a QUESTION.md.
**After a QUESTION.md the builder runs nothing further**: no diagnostic, no variant, no other reading of a mark.
What it thinks should be tried is written into the question in words.

## 6. The measurements, declared first

This section is the text of `README-2.md`, in substance; the builder writes it there before any program of the
rerun is compiled and copies it to `README-2.as-written-before-any-run.md`. The first build's `README.md` and
`README.as-written-before-any-run.md` are not touched.

### 6.1 The harness

- **The copy is the first build's** (2.5): `<copy>`, identity `7357ba527f29af4b` over 143 files. The first command
  of the rerun is the new runner's mode `check`:
  1. **The copy's baseline, by a verifier of the rerun's own**, `pack-copy-2.py verify <copy> copy-manifest.tsv`,
     a new script kept in the folder. It reads the first build's manifest and writes nothing:
     - a. each of the manifest's 143 lines names a file that is there with the bytes and the sha256 of its line;
       for `crates/sim-core/src/vehicle/mod.rs` the file read is `<copy>/mod.rs.as-copied`;
     - b. the identity, worked out again from those 143 files as 2.5 gives it (the sha256 over the lines
       `<sha256>  <path>` in the manifest's order, sixteen hex digits), is `7357ba527f29af4b`, over 143;
     - c. every other file under the copy's `crates/` and `data/`, and beside `Cargo.toml` and `Cargo.lock`, is
       one of two: `crates/sim-core/src/vehicle/kerb_spike.rs`, the first build's program, which stays and is
       not compiled; or `crates/sim-core/src/vehicle/kerb_rerun.rs`. Any other file stops the check;
     - d. it prints, apart from the baseline, the sha256 of the copy's `vehicle/mod.rs` as it stands, of
       `kerb_rerun.rs` where it is there, and of `kerb_spike.rs`. **So the baseline and the instrumentation are
       hashed apart**, and no hash mixes them.
  2. `copy-source.tar.gz` in the folder has the sha256 that `ABOUT-THIS-COPY.md:28` records for it. The archive
     is checked, not made again.
  3. `vehicle/mod.rs` is written from `mod.rs.as-copied`, byte for byte, and
     `cargo build -p sim-core --release` passes with `CARGO_TARGET_DIR=<copy>/target`: the baseline builds with
     today's toolchain.
  A failure of any is a QUESTION.md. Every later mode runs step 1 first. `check` writes no manifest and no
  archive.
- **The first build's runner and verifier are not run in the rerun, and they stay as they are.** `run.sh` in the
  mode `check` takes the plain hash of the copy's files (`run.sh:68`), so on the copy as it stands it stops at
  its first step (`:71`). On a copy put back to its baseline it would pass, and then write `copy-manifest.tsv`
  and `copy-source.tar.gz` anew (`:76-78`): the first build's files, and the manifest's fourth column read from
  today's working tree. Every other mode of it calls `pack-copy.py verify` (`run.sh:110`), which stops at the
  rerun's program (`pack-copy.py:153`). `pack-copy.py` is not changed: it is the first build's.
- **New files only; nothing of the first build is written to.** The rerun's runner is `run-2.sh`, its program
  `kerb_rerun.rs`, its outputs `r2-<mode>-<n>.out`. `run.sh`, `pack-copy.py`, `kerb_spike.rs` and its three
  as-run forms, and every `*-<n>.out` of the first build stay as they ended. The builder may take into
  `kerb_rerun.rs` whatever of `kerb_spike.rs` it wants: it is its own program, and what counts is this plan's
  text, not that file's. One file of the copy is written again, as the first build's runner wrote it at every
  run: the copy's `vehicle/mod.rs` (`run.sh:85-100`). It is no output: its baseline is `mod.rs.as-copied`, and
  the sha256 of each written form stands in the head of the output made with it (`marks-1.out:10`).
- One program, `kerb_rerun.rs`, copied to `<copy>/crates/sim-core/src/vehicle/kerb_rerun.rs`. The runner writes
  the copy's `vehicle/mod.rs` from `mod.rs.as-copied` with two additions, as `run.sh:85-100` does: the lines
  `#[cfg(test)]` and `mod kerb_rerun;` at the end, and, right after the one line that opens `pub fn update(`
  (`run.sh:35`), these lines:
  `#[cfg(test)]` / `let handled = kerb_rerun::update(self, params, physics);` / `#[cfg(not(test))]` /
  `let handled = false;` / `if handled { return; }`.
  The runner stops if the opening line is not found exactly once (`run.sh:87-88`). The first build's
  `<copy>/crates/sim-core/src/vehicle/kerb_spike.rs` stays where it is; no `mod` line names it, so it is not
  compiled.
- `kerb_rerun::update` returns false for W1, and for every other rule in every tick that 7.2 gives back to
  today's lines, so those ticks run the copy's own statements. In every other tick it does the whole of copy
  mod.rs `:329-343` itself in the rule's way and returns true. Before either, under every rule, W1 included, it
  works out the sweeps and rays of steps 2 and 3 of 7.2 with the candidate's finder, and the facts of 7.5: the
  facts are part of every candidate, so their work is in every candidate's cost. Steps 2 and 3 are one function
  of a wheel's pose, its size and reach, and the world's colliders, so that the finder's checks can call it with
  no car; W4's reading of a face (7.4b) is such a function too, for K0-13 and P6. In the `cost` test nothing is
  recorded, and an eleventh line is timed in turn with the ten candidates: today's lines alone, with nothing
  added. The candidate and the tick's notes are `thread_local` values of the program: scaffolding of a
  measurement, not a design.
- **The design's part of the program stands between two marker comments**: finder G, the wheel's rules and the
  facts of 7.5, everything that T-2242 would build. The harness, the instruments, the closed forms and the
  reference of K0-10 and K0-11 stand outside. K0-12 reads what is between the markers (6.4).
- So every run is the real `Sim` (`<copy>/crates/sim-core/src/lib.rs:245-292`, `:343-441`): the real input, tick
  order, state hash and snapshot. A world gets its raised ground by inserting fixed solids into the simulation's
  physics after `Sim::new`, then one `detect_collisions` (the game's own order, `lib.rs:252-254`), before the first
  tick. Each raised solid carries in its `user_data` (collider.rs `:65-66`) the mark of section 8: the role of
  raised ground, the world as its source, and a border's number; solids that stand for one border carry the same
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
- **What the builder defined for the first build stays as it defined it**, and is copied into `README-2.md` from
  `README.md:695-789`: that a quantity is read at the pose and velocity a tick starts with, with that update's
  suspension lengths (`:704-707`); that ticks are counted from the placing (`:708-709`); the first touch
  (`:713-714`); the runs' lengths (`:731-734`); the cost runs (`:750-756`); P5's generator (`:758-780`); the
  runner's holds (`:782-788`). **One exception: the energy**, which is read as 2.9 says (6.3). The new runs'
  lengths are given with them in 6.4.
- **Modes and outputs.** `run-2.sh <mode> <copy>` with the modes `check`, `build`, `finder`, `marks`, `ticks` and
  `cost`. `build` compiles the tests and runs none. `finder` runs K0-12, then K0-14, then K0-9, K0-10, K0-11 and
  P5 for both finders, then K0-13 and P6 with both finders, and prints `r2-finder-<n>.out`. `marks` runs everything else but
  cost, once for each finder, into `r2-marks-L-<n>.out` and `r2-marks-G-<n>.out`, each with all five rules.
  `ticks` prints the sixty-tick traces of 6.3 into `r2-ticks-L-<n>.out` and `r2-ticks-G-<n>.out`. `cost` prints
  `r2-cost-<n>.out`. `<n>` counts from 1 for each name, as `run.sh:104` counts. Every command is to end within
  nine minutes. The command is
  `cargo test --manifest-path <copy>/Cargo.toml -p sim-core --release --lib kerb_rerun::<test> -- --nocapture`,
  run as `run.sh:64` runs cargo: from the repository's root, inside its `nix develop`, with
  `CARGO_TARGET_DIR=<copy>/target`. The runner keeps the first build's holds: it stops with 75 while a
  `HOLD-RUNS` file stands and with 76 when the disk is short (`run.sh:37-41`, `:102-103`).
- **Every output says where and with what it was made**, by the head and foot of `run.sh:49-63`: `date -u`;
  `uname -srm`; the processor's model and count and the system's version; `rustc -Vv` and `cargo -V` as the
  repository's shell gives them (`:55`); `uptime`; the copy's identity line and, under it, the identity as step 1
  worked it out; the sha256 of the program and of the written `mod.rs`; the finder, for `marks` and `ticks`; at
  the foot `uptime` again and the exit line. The machine's name is written nowhere, and the script that copies
  outputs into the folder stops if a file holds it (plan 3, 6.1; `copy-outputs.py`, used as it is or copied under
  a new name).
- Marks print as the first build's did (`marks-1.out:21`): an id, the candidate, what is measured, the value with
  its unit, the mark and `ok` or `FAIL`; a value with no mark prints `recorded`; a mark not reached prints `not
  reached`. In a `marks` output the candidate's field holds the rule's name as the first build printed it (`W1`,
  `W2`, `W2n`, `W3`, `all`, and now `W4`); the finder is in the file's name and head. **A line that the first
  build printed keeps its id and its text**, so that it can be found again. A build that is not a release build
  says so and its numbers do not count.
- What is the builder's: how the program is organised, and any detail of the harness that changes no manoeuvre, no
  recorded quantity and no mark. Such a detail is said in FINDINGS-2.md.

**The repeat check.** Finder L with W1, W2, W2n and W3 is, by this plan, what the first build ran. A script kept
in the folder, `repeat-check.py`, puts `r2-marks-L-<n>.out` beside `marks-1.out` and writes `repeat-check.out`. A
line's key is its id, its rule and its text; a run's head line (`marks-1.out:26`) has its name and its rule for a
key. What is compared is the rest of the line as printed. The script sorts every line of `marks-1.out` from `:20`
to `:1174` into one of four classes, and the contract is by class:

| Class | Which lines of `marks-1.out` | What the rerun prints | What is asked |
|---|---|---|---|
| **A**, the same | Every result line and every run's head line that is not in B, C or D | The line with the same key | **The rest of the line is the same as printed**: value, unit, mark and verdict; for a head line the start, the touch, the body's contact, pitch and roll |
| **B**, the reading changed | The lines that read the energy: IC3 (`:68-70`), EN (`:179-187`, `:225-233`, `:271-279`, `:317-325`), F4's energy line (`:344`, `:356`, `:368`, `:380`) | Two lines. The line itself, read as 6.3 says, with this plan's mark: it is the mark. And a twin with the id suffixed `:old` and the first build's text, read as the first build read it (the pose and the velocity a tick starts with), `recorded` | **The twin's value is the first build's as printed.** The line itself is listed with both values and is expected to differ |
| **C**, the population grew | The twelve lines under `== over every run` (`:1155-1166`: K0-4, K0-8, U1). They are sums and extremes over every run of an output, and the rerun makes more runs | Two lines. The line itself, over every run of the rerun's output: it is the gate. And a twin with the id suffixed `:old`, `recorded`, over the first build's runs alone: the runs of W1, W2, W2n and W3 that plan 3 declared, which the program marks as such | **The twin's value is the first build's as printed** (K0-4's is `644; 7538`, `:1155`) |
| **D**, the sum of the others | The list under `== not passed` and the count of marks printed (`:1169-1174`) | The same list and count for the rerun | Nothing. The script prints both side by side; they follow from the lines above |

- The recorded lines that hold several quantities in one text, an energy among them (the `E` lines, `:824-913`:
  "1.5 m past: 0.444 m/s, energy -65 J"), keep the first build's reading inside and are class A. The energy read
  as 6.3 says is printed there as a line of its own.
- What the rerun prints beyond the first build's keys (W4's lines, F7's mark, the new checks and runs) is
  counted by the script and compared with nothing.
- **Before any line, the script compares the toolchain's lines** (`marks-1.out:6-7`: rustc 1.98.1, cargo 1.98.0)
  and the system's and the processor's (`:3-5`) with the rerun's, and prints whether they are the same. The same
  bits are promised for one toolchain on one machine, not across them.
- `cost-1.out` is compared too: its lines that are no timing are class A (U1, the snapshot's length of 17627
  bytes at `cost-1.out:137-141`, C3's share, the sideways offset); its timings are printed side by side and
  nothing is asked of them.
- **A difference in class A, or a twin of B or C that differs**, is first looked for as a fault of the new
  program: it counts as a check of the program, with two repairs, every failed run kept. One the builder cannot
  trace is a QUESTION.md, which says whether the toolchain's lines were the same. A line of `marks-1.out` with
  no line of the same key in the rerun is such a difference.
- FINDINGS-2.md gives the counts by class, every difference, and for class B and D which item of section 14
  moved the line. This is the rerun's proof that it measures what the first build measured; it proves nothing
  about W4, finder G or any new run.

Declared now, used only as written:

1. SA2 goes through the public `Sim::from_snapshot` (`<copy>/crates/sim-core/src/lib.rs:296-339`), which checks the
   header, the world and the whole state (`:146-187`). If it refuses a state, its message is printed, **SA2 is
   failed** for that candidate, and no other way of restoring counts for the gate. A restore of the state struct
   through `postcard` directly may then be run and printed as a diagnostic, marked as such.
2. If the library's ray misses a plate (K0-4 counts it), the plate's half sides may be raised from 0.05 to 0.10 m,
   once. Still missing: QUESTION.md. (The first build needed no such change: `marks-1.out:1159`.)
3. If the shape cast is refused for a cylinder against a solid of K0-11, or panics there, L's line of K0-11
   prints `refused` and counts as failed for L; the rerun goes on.

**What goes into the repository, and what stays in the copy.** The folder holds 2.8 MB today
(`QUESTION.md:84`). After the rerun it holds at most 5 MB, and no file of the rerun is larger than 500 kB.
Result lines come before traces:

| File of the rerun | Where it goes |
|---|---|
| `README-2.md`, `README-2.as-written-before-any-run.md`, `run-2.sh`, `pack-copy-2.py`, `kerb_rerun.rs` (the program as last run), `repeat-check.py`, `repeat-check.out`, the table's script if it changed, `results-table-2.md`, `FINDINGS-2.md`, `ABOUT-THIS-COPY-2.md` | the folder |
| `r2-check-<n>.out`, `r2-build-<n>.out`, `r2-finder-<n>.out`, `r2-marks-L-<n>.out`, `r2-marks-G-<n>.out`, `r2-cost-<n>.out`: every one, the failed and the repaired runs too | the folder |
| `r2-ticks-L-<n>.out`, `r2-ticks-G-<n>.out` (the traces) | the copy only; `ABOUT-THIS-COPY-2.md` gives each one's bytes and sha256. A stretch of a trace that FINDINGS-2.md needs is quoted there, sixty lines at most each |
| The program as it was at an earlier run, where it differed | not as a whole file: `kerb_rerun.as-run-<n>.diff`, the difference from the last program, in the folder; the whole file in the copy, with bytes and sha256 in `ABOUT-THIS-COPY-2.md` |

If a `marks` output would pass 500 kB, the mode is split by a filter on the test's name into two outputs, and
FINDINGS-2.md says so; the repeat check then reads both. If the folder would pass 5 MB, the outputs of repaired
runs (not the last run of each mode) move to the copy with bytes and sha256 recorded, the oldest first, and
FINDINGS-2.md names each one. The last run of every mode is always in the folder.

### 6.2 The course

World axes: y up; heading 0 faces −z and positive headings turn right (copy mod.rs `:459-460`); +x is the car's
right. All raised solids are fixed, friction 1.0 like the ground (`world.rs:22-31`), and one border unless said.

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
- **Anvil** (new in plan 6, for IC3d): a box 1.0 m across the car, 0.60 m high and 1.2 m along it, on which a
  car's body can lie with no wheel in reach of anything. The car is set over it level, its centre of mass over
  the box's middle. The box then lies between the wheels: its sides are 0.5 m from the car's middle line and the
  tyres' inner sides 0.675 m; its front end is 0.6 m ahead of the centre of mass and the front wheels' rear-most
  points 0.76 m; its rear end 0.6 m behind and the rear wheels' foremost points 1.30 m (calc. from 2.2). A
  wheel's ray ends 0.29 m (front) and 0.24 m (rear) below the body's underside, so 0.3 m and more above the
  road while the body lies on the box.

New since plan 3, for checks that have no car:

- **Three places.** A fixture of a check with no car stands at the origin; at (0, 0.06, −450), where the Row's
  far end lies; or at (800, 0.06, −800), far out on both level axes, where an f32 coordinate has steps of
  0.06 mm (calc.: 2^−14 m between 512 and 1024). The ground reaches 1000 m each way (`world.rs:10`). The height
  0.06 is a solid's centre for a top at 0.12.
- **Solid(a, b)**: a box a × 0.12 × b m, its top at y = 0.12, in the four sizes 1.2 × 1.2, 12 × 4, 40 × 40 and
  120 × 4 (the first build's small and large fixtures: a Row's piece cut square, and the Block and the Side with
  one between).
- **Corner**: Solid(1.2, 1.2). Its four upright edges are its outside corners.
- **Splay**: a convex solid 4 m long whose section is a trapezium 0.12 m high: the top 0.30 m wide, the face toward
  the wheel leaning back at 45° (a 45° splayed unit, `borders.md:130`), the other face upright.
- **Round**: a box 0.30 × 0.12 × 4 m whose edges are rounded to a radius of 0.025 m (`borders.md:163`), as the
  library's rounded box (a box 0.25 × 0.07 × 3.95 m grown by 0.025 m all round).

New in this plan, kerbs cut into pieces. A cut changes no surface of the raised ground: the pieces fill exactly
what the one box filled, touch on a plane, and carry the one border's number.

- **Block cut along the path.** Block(0.12, 90°) as **A1**, the one box; **A2**, two boxes that meet on an
  upright plane along the car's path; **A3**, A2 with each of its boxes cut again by an upright plane parallel
  to the face toward the car and 0.02 m behind it, so that the face is a front strip 0.02 m deep; **A4**, A2's
  two boxes put into the world in the other order. Where the joint lies is said with the check that uses it.
- **Side cut across the path.** Side(0.12) as **B1**, the one box; **B2**, the 100 boxes of P4; **B3**, B2 with
  each of its boxes cut again by an upright plane parallel to the face toward the car and 0.02 m behind it;
  **B4**, B2's boxes put into the world from the far end first.

Where a run that is recorded only starts otherwise than its fixture says, 6.4 says so with the run.

### 6.3 What is recorded every tick

For the car: the tick; the body's position and orientation at the tick's start and after its step; the body's
velocity and turning rate at the tick's start, after the vehicle's update and after the step; the turning rate
the library gives for the body with its gyroscopic turn applied, ω″_n, read after the vehicle's update and
before the step (`angvel_with_gyroscopic_forces` with the tick's length, rigid_body.rs `:1602-1615`; 2.9);
forward speed;
heading, pitch and roll; the state hash; whether the body's collider is in contact with a raised solid
(`rapier3d-0.36.1/src/pipeline/physics_world.rs:796-810`), and whether it has an active contact with any collider
at all (`rapier3d-0.36.1/src/geometry/contact_pair.rs:339-344`, `:518-524`), both read after the tick's step;
whether the engine's sweep against tunnelling ran for the body in the step (`is_ccd_active`, rigid_body.rs
`:652-654`, read after the step; 2.9, step 6);
whether the tick was given back to today's lines, and for which reason of 7.2.

**The mechanical energy, as 2.9 reads it.** Worked in f64 from the record above. For tick n: u_n and Ω_n from
the tick's two poses; E_n = ½ m u_(n−1) · u_n + ½ Ω_(n−1) · (I_n Ω_n) + m g y_n + ½ k (rest − length)² for each
wheel at the length tick n's update gave, with I_n the body's inertia in the world's axes at the pose tick n
starts with; the step's remainder X_n and Y_n, each in its two parts; the work of the body's own contacts W_n,
counted from the run's first tick, a mark taking it from its own reference tick by difference; and **E_n − W_n,
which is "the energy" wherever a mark or a check of 6.4 reads one.** E_n and W_n are printed beside it. **A mark
reads the energy only up to the tick before the body's first contact** (2.9): the first tick in whose step the
engine had an active contact for the body's collider or the engine's sweep against tunnelling ran for the body,
by the two flags above. The program prints that tick for every run and candidate, or `none`, and the number of
ticks in which that sweep ran; from it on the three figures are printed as before, `recorded`, with the largest
rise of E − W after it over its value at the mark's reference. (IC3d is a check of the instrument, not a mark,
and reads the energy in the contact itself: that is what it is for.) Three
more readings are printed, each `recorded` and in no mark: the energy with the starting velocity alone, as the
first build read it; with the mean of the two stored velocities, as plan 4 read it; and with the product of the
two stored velocities, as plan 5 read it. For every run of EN the program also prints, `recorded`: the largest
rise of E alone from first touch on; the greatest and the least W; the largest difference between a tick's u_n
and the velocity stored after that tick, with its tick; and the largest value of the term that parts the mean
reading from the stored product, (m / 8) |v_(n+1) − v_n|² and its turning twin (2.9, fact 3). **If EN's verdict
for a candidate would differ between E − W, E alone and any of the three other readings, each taken over the
stretch EN reads, FINDINGS-2.md says so, with the values**; and it says the same of each of them taken over the
whole run, as plan 3 wrote the mark. The verdict that counts is that of E − W over the stretch EN reads.

For each wheel: the suspension length and contact flag after the update (copy mod.rs `:356-368`); g, the height
above y = 0 of the wheel's lowest point as that length places it; the library's `wheel_suspension_force` and its
contact point and normal; the own ray's length; the sweep's length, point, normal and solid when it hit; the
upward part u of that normal; the lift asked, which is the height above y = 0 of the lowest point of the wheel
placed at the answering contact, before the library's clamp; which rule answered (ray, sweep, face held, face gave
way); the torque impulse of 7.2 step 7; the face impulse in N s, whether it was at its cap, and the speed into
the face that is left after it; the two facts of 7.5 with the border's number.

Under W4, for each wheel besides: ℓ; how many upright faces were looked at; for each of them e_N, whether it
passed the slope's test and whether it was exposed (7.4b); the way out chosen, with its N_e and p_e. **In the
tick in which a wheel that was held as a face is answered as an edge**, one line more: e and ℓ of that tick and
of the tick before, the speed into the face that was left in the tick before and whether that tick's impulse was
at its cap, and the lift asked. Under W3 the same line at the tick a face gives way.

For Side runs: the overlap, which is the larger of the distances beyond the face plane of the two points where the
rim of the tyre's outer side is at the kerb's height.

For every run, in its head: its start as K0-8 reads it; its first-touch tick, or `no touch`; the first tick at
which the body touched a raised solid, or `no body contact`; the least and the greatest pitch and roll
(`marks-1.out:26`). Neither `no touch` nor `no body contact` is a fault of the program or of a candidate: it is
what the run did.

The program reduces these to the marks. In the mode `ticks` it also prints 60 ticks in full, from the tick before
first touch, for seven runs and every candidate: E2 and E1 at 12 cm, E5 at 30° and 15 km/h, F1, F7 at 15 km/h,
N1 phase 0 and D1.

### 6.4 The marks

"Stands on the kerb" (the instrument, not the design's fact) means: g ≥ h − 0.01 m while the centre of the wheel's
footprint is beyond the face. "First touch" is the first tick in which a wheel's sweep is shorter than its ray by
more than 0.001 m (the same for every candidate of one finder, from the record); "a wheel has met the kerb" from
its own first such tick on. It is read only in runs that drive at a kerb, not on the Row, where a leaning wheel's
shoulder is that much below its ray all the time (K0-5). "A tick in which a sweep answers" is as 7.2 says.
"Expected to fail" names what the calculation expects not to pass; it is a diagnostic and decides nothing (6.5).
Whether the body touched a solid is printed beside every mark of the run.

**Runs that are meant to touch.** The runs of E1 to E5, EN, F1 to F3, F7 and P7 drive a wheel at a kerb, and by
the arithmetic of 2.2 and 6.2 each reaches it. Up to its first touch a run is today's tick under every candidate
(7.2, step 4), so it reaches the kerb under every candidate or under none. If such a run prints `no touch` for a
candidate, every mark read from it is `not reached` for that candidate: not passed, and not void. A run that is
recorded only, and B1, may print `no touch`; a reduction of it that needs a touch then prints `not reached`, and
that is its result.

**The finder's checks that need no car** (the mode `finder`; they run first, 13.1)

Each asks the function of steps 2 and 3 of 7.2 for the sedan's front wheel (radius 0.32, half width 0.105, hard
point 0.45 m above the road, the front suspension's reach of 0.2722 m, which is its rest length, copy mod.rs
`:454`), once with finder L and once with finder G, and reads the **raw** first contact: the length, the point,
the normal, before step 2's floor on the normal. The other side of each check is arithmetic that shares no line
with either finder: a closed form, or the reference described under the table. That side may use any function and
works in f64: it is the instrument, not the design, and it stands outside the markers of 6.1.

| # | Check | Pass, for a finder | Expected to fail |
|---|---|---|---|
| K0-9 | **Closed forms.** On each Solid, at each of the three places. (i) The wheel upright and square before one face, its centre plane at the solid's middle and again 0.3 m inside the solid's end, its centre x before the face for x = 0.005 to 0.245 m in steps of 0.005: the length is 0.33 − sqrt(r² − x²), and the normal leans back from the upright by asin(x / r) with no part along the face's line (2.3). (ii) The wheel upright beside one face at the solid's middle, turned toward it by ψ = 1°, 2°, 5°, 10° and 20°, its centre D before the face's plane with κ = (D − w cos ψ) / (r sin ψ) = −0.5, 0.1, 0.3, 0.5, 0.7, 0.9, 0.97, 0.99 and 1.2. For κ ≤ 0 the length is 0.01 m and the normal is up. For 0 < κ < 1, with β = acos κ, the length is 0.33 − r sin β and the normal is along (−cos β, sin β sin ψ, 0) in the axes (into the solid across the face, up, along the face), **where that length is within the reach**: at κ = 0.97 it is 0.2522 m, 0.02 m short of the reach's end, and at κ = 0.99 it would be 0.2849 m, so there is no contact. For κ > 1 there is none (calc.: the lowest point of the wheel beyond the face's plane is on the outer rim, at the angle β below the wheel's forward point). (iii) The wheel upright, wholly over the top: 0.01 m, up. (iv) **The axle along a face** (7.2b, point 7: the roots' radicands go to 0 there). The wheel upright beside one face at the solid's middle, turned toward it by ψ = 0°, 0.0001°, 0.001° and 0.01°, the tyre's side at the wheel's middle 0.01 m beyond the face's plane and again 0.01 m short of it; each once with the solid as placed and once with the solid and the wheel turned together about the vertical by 30°, that turn worked out in f32 as a body's rotation is. Beyond the plane the wheel's lowest line is over the top: 0.01 m, up. Short of it there is none: the rim comes 0.00006 m nearer at the most (calc.: r sin 0.01°) | in every pose: a contact or none as the closed form says; the length within 0.0005 m; the normal within 1°; every number the finder gives is finite | L, on the large solids |
| K0-10 | **A kerb's ends.** The Corner, at the origin and at the far place. 600 poses from the program's generator, seeded 2251, the same poses at both places, moved with the solid: the wheel's centre, in plan, within 0.45 m of one of the four top corners, anywhere round it (over the top, beside either face, diagonally outside); the axle turned about the vertical by any angle; the suspension's line leaned by up to 5° any way, the axle staying square to it. The other side is **the reference** described under this table: exact for a solid with flat faces, with no sampling of either surface, and with its error bounded pose by pose. It judges nothing before its own check, K0-14, has passed | in every judged pose (below) whose reference length is not within 0.0005 m of the reach's end: a contact or none as the reference says; the length within 0.0005 m; and **the normal separates**: with the wheel at the finder's length, the wheel's point furthest against the finder's normal is not more than 0.0005 m below the plane through the finder's point square to that normal, and the solid's point furthest along it not more than 0.0005 m above it. Both extremes are closed forms (the wheel's reach along a direction; the greatest over the solid's corners), so no point between two samples can be missed. Printed apart: the poses in which a finder gives a contact where the reference gives none, each with the finder's two witnesses (below) | L |
| K0-11 | **A kerb that is not a box.** The Splay and the Round, at the origin and at the far place. (i) 200 poses each, seeded 2252, the same at both places: the wheel's centre, in plan, within 0.4 m of the solid's centre line and within its middle 2 m; the axle at any angle; the lean up to 5°. **Of the Round's 200, 100 are drawn with the wheel's lowest point over one of its two rounded strips** (the 0.025 m of the top next to a long face), with a lean of 0.5° to 5°. The reference as in K0-10: the Splay by its own faces and edges; the Round by the faces and edges of its inner box with its radius ρ = 0.025 m, which the reference treats exactly (below). (ii) **A closed form on the Round.** The wheel upright, its plane along the solid, at the solid's middle, standing over the road with its side toward the kerb s beyond the line of the rounding's centres, measured toward the road, for s = 0.0025 to 0.0225 m in steps of 0.0025: the tyre's lower corner meets the rounding, the length is 0.035 − sqrt(0.025² − s²) m, and the normal is along (s, sqrt(0.025² − s²)) in the axes (across the face toward the road, up) (calc.: the rounding's centres are 0.095 m up, and the wheel's lowest line is level) | (i) as K0-10. (ii) the length within 0.0005 m and the normal within 1° | not known |
| P5 | **Pieces.** Seeded cases at the thresholds and across joints: 2,000 wheel poses, each asked of one solid and of the same solid in pieces (below, as plan 3 wrote it) | below | L (the first build: 0.086 m) |

For K0-9 the program prints, for each finder, solid and place: the number of poses outside each tolerance and the
largest difference of each kind. That table is what replaces `cast-1.out`'s counts by size, with an arithmetic the
builder's reference had no part in. For K0-10 and K0-11 it prints the same for each place, and the largest
difference between a finder's answers at the two places for one pose.

**The reference of K0-10 and K0-11, and why it is exact.** Plan 5's reference followed sampled points of the
wheel down to the solid and sampled points of the solid's edges up to the wheel. The fifth review showed that it cannot
meet its own check, and that holds: in K0-9's pose of ψ = 1° and κ = 0.97, where the closed form gives
0.2522064 m, the samples give 0.2525850 m, 0.38 mm late where 0.1 mm was asked
(`project/reviews/T-2241/plan-5.answer.json`, the second disagreement; calc. here: the contact is at 14.07° below
the rim's forward point, the nearest sample beyond the face's plane is at 14.00°, and r (sin 14.07° − sin 14.00°)
is 0.00038 m). No finer step mends it: the first contact lies where the rim crosses the face's plane, the samples
on one side of that place never meet the solid, and the error is of the first order in any step. So the reference
samples neither surface.

The wheel is the cylinder of radius r and half width w about the axle `a`, its centre at `hp` + s `d`. For a point
x, α is the part of (x − centre) along `a` and ϱ the length of the rest. The wheel's **distance** at x is
φ(x; s) = max(|α| − w, ϱ − r) where neither is above 0, and sqrt(max(|α| − w, 0)² + max(ϱ − r, 0)²) elsewhere:
the plain distance from x to the wheel, negative inside it (calc.). The wheel is convex, so φ is a convex quantity
of x and s together, and it changes by no more than x moves. A solid with flat faces touches the wheel at length s
exactly when its least φ is 0. The Round's surface lies ρ = 0.025 m outside its inner box, so it touches when the
inner box's least φ is ρ; write ρ = 0 for a box and for the Splay. **The first contact is the least s at which
the least φ over the solid comes down to ρ.** A convex quantity over a solid with flat faces is least either
inside a face, and is then least over that face's whole plane, or on an edge (calc.). So two kinds of candidate
hold the first contact, and the reference is the least of them all:

1. **A face.** For each face, with outward normal n and plane n · x = h, where n · `d` < 0. The wheel's point
   furthest against n is centre − w sgn(n · a) a − r n⊥ / |n⊥|, with n⊥ the part of n square to `a`; where the
   wheel meets a plane with a line or a disc, the middle of that. It reaches the plane pushed out by ρ at
   s_F = (h + ρ + w |n · a| + r |n⊥| − n · `hp`) / (n · `d`), a closed form. The candidate counts where that
   point, taken back by ρ n, lies within the face: inside every other face's plane, to 1e-9 m. Where the wheel
   meets the plane with a line or a disc of which the face holds only a part, an edge of the face crosses it,
   and candidate 2 gives the same length.
2. **An edge.** For each edge from q0 to q1: M(s) is the least over the edge of φ(q0 + λ (q1 − q0); s) − ρ, by a
   golden section over λ from 0 to 1. Along an edge φ is convex in λ, so the section cannot settle in a wrong
   hollow. M is convex in s (calc.: the least over λ of a quantity convex in both). Its least value over s from
   −r, where the finders' cylinder starts (7.2b), to the reach + 0.05 m is found by a second golden section. If
   that is above 0, the edge is never met. Otherwise M falls all the way from −r to that place, and a bisection
   finds the one s there with M = 0 (M is above 0 at −r in every pose of these checks: the wheel starts clear of
   the solid; a pose where it is not is printed and judges nothing). Each search has 64 steps: a golden section then holds its place to
   4 × 10⁻¹⁴ of its stretch, and M is right to far below a nanometre.

The answer is `none` where no candidate is within the reach.

**Its error, bounded pose by pose.** Every answer of the reference is tested by arithmetic that searches no
surface. Where it gives a contact, at its length s_ref and at the solid's point q* that gave it, three tests:

- **(a) It is a contact.** φ(q*; s_ref) ≤ ρ + 1e-9 m. q* is a point of the solid by its making, so at s_ref the
  wheel is within a nanometre of the solid, or in it.
- **(b) Nothing is earlier.** One direction m with m · `d` above 0 along which, with the wheel at
  s_ref − 0.00001 m, the wheel's furthest reach, m · centre + w |m · a| + r |m⊥| + ρ |m|, is not above the least
  m · v over the solid's corners v (the inner box's, for the Round). While a plane parts the two they do not
  touch, and along such an m the wheel only comes nearer as s grows, so the first contact is not earlier than
  s_ref − 0.00001 m. For a face, m is −n. For an edge, m is the wheel's outward normal at q*: the direction
  from the wheel's nearest point to q* where φ(q*) is above 0; on the wheel's own surface, the direction in
  which ϱ grows where only ϱ = r holds, ± `a` where only |α| = w holds, and on the rim, where both hold to
  1e-7 m, a member of the fan (1 − θ) (± `a`) + θ (ϱ's direction). **Where q* lies inside the edge's length, m
  is made square to the edge**, as the true normal of such a contact is: the fan's member that is square to it
  (a closed form for θ), or the one normal with its part along the edge taken off. Where q* is an end of the
  edge, the fan's member with the greatest clearance, by a golden section over θ (the clearance is a concave
  quantity of m, calc.). The squaring is what lets the test hold at shallow angles: there the clearance is
  0.00001 m × m · `d`, as little as 0.000000002 m at ψ = 0.05° (calc.), and a direction found by a search
  alone would be off by more than that over the edge's length.
- **(c) Test (b) can fail.** With the wheel at s_ref + 0.00001 m, the same m must show the wheel's reach above
  the solid's least. If it does not, (b) proved nothing.

Where it gives `none`:

- **(d) Nothing is met in the whole sweep.** One direction m along which the wheel's furthest reach, the greater
  of its values at the sweep's two ends, s = −r and s = the reach, is not above the least m · v over the solid's
  corners. The wheel's sweep is convex and so is the solid, so such a direction exists wherever the two do not
  meet, and it is the direction between their nearest points (calc.). The solid's nearest point lies inside a
  face, and then m is that face's −n, or on an edge, and then m is the direction from the wheel's nearest point
  to that edge's nearest point at the length, within the sweep, where the edge's M is least, squared to the edge
  as in (b). The search of candidate 2 gives both. The program tries each face's and each edge's direction; a
  `none` that none of them parts is not certified.

An answer that passes its tests is **certified**. For a contact the first contact is then not earlier than
s_ref − 0.00001 m, by (b). In a pose that judges a finder it is not later than s_ref + 0.0000012 m: there the
wheel less by 0.0005 m still meets the solid within the reach (below), so the least φ goes on down to
ρ − 0.0005 m within the 0.6 m of the sweep, and a convex quantity that does so falls by at least 0.0005 m in
0.6 m where it passes ρ; a nanometre's slack in (a) is then worth at most 0.0000012 m of length (calc.). So the
reference is right to 0.00001 m there, ten times inside the 0.0001 m asked of it. Tests (b) and (d) use the
wheel's reach along a direction, the one formula they have in common with finder G (7.2b, point 3), written anew
outside the markers. They cannot certify a wrong length on G's behalf: (a) and the search share nothing with G,
and (c) fails where that formula reaches too little.

**Judged poses.** A pose of K0-10 or K0-11 judges a finder when the reference's answer there is certified, a
contact or a `none`, and when the pose is not **at a threshold of existence**. The reference is asked twice more,
with the wheel's radius and half width both 0.0005 m greater and both 0.0005 m less, each answer certified like
any other; where one of the two gives a contact within the reach and the other gives none, a finder that is right
to the mark's own 0.0005 m may give either, and the pose is printed and judges nothing. (The reference decides "a
contact or none" to a nanometre; the mark has to read it with the tolerance it gives a length.) The poses within
0.0005 m of the reach's end stay left out, as before. Printed for each check and place: the poses judged, those
at a threshold, those not certified. **If more than 2 in 100 of a check's poses are not certified, the reference
is at fault and is repaired before that check is read** (section 5).

**A finder's two witnesses.** Where a finder gives a contact and the reference gives none, or a length more than
0.0005 m from the reference's, the program prints for the finder's own answer: the distance of its point from
the solid, and φ of its point with the wheel at its length (is the point a contact?); and the clearance of test
(b) along its normal with the wheel 0.0005 m back (does its normal part the two just before?). A finder whose two
witnesses hold to 0.0005 m where a certified reference disagrees cannot be: one of the two is then wrong in its
arithmetic, and the witnesses' numbers say where to look. It is handled as a fault of the program (section 5),
never by reading the check another way.

**K0-14, the reference's own check** (the mode `finder`, right after K0-12; it judges no finder; its poses are
worked in f64 from the forms' own numbers and are not rounded to an f32, since no finder is asked; "the far
place" is the one 800 m out, 6.2)

| Part | What is asked of the reference | Pass |
|---|---|---|
| (a) Closed forms | K0-9's poses (i) to (iv) on Solid(1.2, 1.2), at the origin and at the far place. Among them **the pose of the fifth review**: ψ = 1°, κ = 0.97, the wheel's centre 0.1104012 m before the face's plane, 0.2522064 m (calc.) | within 0.0001 m of the closed form in every pose; `none` where it says none |
| (b) Shallow angles | K0-9's form (ii) at ψ = 0.05°, 0.1°, 0.2° and 0.5°, each with κ = 0.1, 0.5, 0.9 and 0.97. At 0.05° the rim reaches 0.0003 m beyond the face's plane at the most (calc.: r sin ψ) | the same |
| (c) Phases | The pose of the fifth review, and the pose ψ = 0.2°, κ = 0.5: each moved along the face's line by k × 0.00013 m for k = 0 to 7, and each of those again with the solid's corners listed from its other end | the sixteen answers of a pose within 0.000001 m of one another, and within 0.0001 m of the closed form. (A sampled reference's answer wanders with such a move by its step's error; this one has no step) |
| (d) Corners, upright | 600 poses seeded 2254 on the Corner, at the origin and at the far place: K0-10's poses with the lean set to 0. **The upright form** (calc.): an upright wheel's surface over a level top stands r − sqrt(r² − t²) above its lowest line at the distance t, along the rolling direction, from the axle's upright plane, whatever the place across the tyre. So the length is `hp`'s height − the top's height − sqrt(r² − t_min²), with t_min the least such distance over the part of the top's rectangle that lies between the planes of the wheel's two sides: 0 where the axle's upright plane crosses that part, else the least over the part's corners, the part being the rectangle cut by two parallel lines. `none` where the part is empty, where t_min ≥ r, or where the length is beyond the reach | within 0.0001 m, and `none` alike, in every pose but those where the part is under 0.0005 m wide across the tyre or the form's length is within 0.0005 m of the reach's end |
| (e) Certified | Every pose of (a) to (d) that is compared with a form | a contact passes tests (a), (b) and (c) above, and a `none` passes (d) |
| Control | The poses of (a) with a contact, the reference asked with the wheel's radius 0.0005 m greater | it leaves the closed form by more than 0.0001 m in the pose of the fifth review (calc.: 0.002 m, the length changing by the radius's change / sin β there). If it does not, K0-14 tells a right reference from a wrong one by nothing and is failed |

K0-14 is a check of the program (section 5). What it does not show: the reference on a leaned wheel, on the
Splay and on the Round has no closed form beside it but K0-11's (ii); there its claim is the argument above and
the certificate of each answer, which is why a pose whose answer is not certified judges nothing (section 17).

**W4's checks** (the mode `finder`, after the finder's; each read once with each finder)

Each asks the function of 7.4b that reads a face, with no car: for a wheel's pose and reach, the lengths s_ray and
s_sw as the candidate's finder gives them, and from them ℓ, the faces looked at, the ways out, and the verdict:
`ray` where the sweep does not answer (7.2, step 3), `face` or `edge` where it does.

| # | Check | Pass, with a finder |
|---|---|---|
| K0-13 | **Closed forms for the two ways out.** On Solid(1.2, 1.2) and Solid(120, 4), at the origin and at the far place. The front wheel upright beside one face at the solid's middle, its hard point 0.45 m up, so that its ray gives the standing length of 0.13 m on the road; turned toward the face by ψ = 0°, 1°, 2°, 5°, 10° and 20°; placed across so that the **tip**, the forward point of the outer rim at the kerb's height, is E = 0.001, 0.003, 0.01, 0.02, 0.03, 0.04 and 0.06 m beyond the face's plane (at ψ = 0 the tyre's whole side is E beyond it). Closed forms (calc.): the way out sideways is e = E, along that face's outward direction. With sin β_h = 0.625 and cos β_h = 0.7806 (the rim at the kerb's height) and cos β0 = cos β_h − E / (r sin ψ): ℓ = 0.12 m where ψ = 0 or cos β0 ≤ 0, since the wheel's lowest point is then over the top; otherwise ℓ = r (sin β0 − sin β_h). The verdict: `ray` where ℓ ≤ EPS; else `face` where e < K × ℓ; else `edge`. (The grid holds all three: at 10°, E = 0.03 is a face with K × ℓ = 0.0348 and E = 0.04 an edge with 0.0376; at 20°, E = 0.001 is the ray's with ℓ = 0.0036, and E = 0.02 an edge.) | e and ℓ each within 0.0005 m of the closed form; N_e within 0.002 a component; for ψ of 1° and more, p_e within 0.001 m of the tip; at ψ = 0, p_e on the tyre's side toward the kerb and not above the kerb's top by more than 0.001 m; **the verdict as the closed forms give it** in every pose with ℓ − EPS and e − K × ℓ each further than 0.0005 m from 0 |
| P6 | **Pieces and their inner faces**, seeded 2253. Family A, an edge at joints: the Block as A1, A2, A3 and A4 (6.2), the joint of A2 on a plane along the path. 1,000 poses: the wheel's centre 0.02 to 0.245 m before the face; its centre plane within 0.15 m of the joint; the axle turned about the vertical by up to 5° either way; the suspension's line leaned sideways by up to 5° either way. **One pose is written out and not drawn**: the wheel upright and square, its centre 0.20 m before the face, its centre plane 0.10 m from the joint, so that 5 mm of the tyre reach over the joint (the pose of the plan's fourth review). Family B, a face at joints: the Side as B1, B2, B3 and B4. 1,000 poses: the lean up to 5° either way; the heading 0° to 23° toward the face, **every tenth pose exactly 0°**; the tip 0.001 to 0.06 m beyond the face's plane; the hard point within 0.15 m of a joint, measured along the face | In every pose that is not at a threshold: **the same verdict in all four worlds of its family**; and where the verdict is `face`: e within 0.0005 m, each component of N_e within 0.002 and p_e within 0.001 m between the worlds. A pose is at a threshold when, in any of its worlds: e_N − K × ℓ is within 0.0005 m of 0 for a face looked at; or the sweep of the exposure test is within 0.0005 m of s_ray − EPS; or a solid's own first contact, by which it is looked at or not, is within 0.0005 m of s_ray − EPS; or the pose is at a threshold of P5. **Control**: with the exposure test left out, at least one pose of family A must change its verdict between A1 and A3; if none does, P6 shows nothing and is failed. Printed: the largest of each difference; the poses at a threshold, and how many of those differ; the written pose's verdict in each world |

What K0-13 and P6 do not show: that the rule's hold is right in a moving car (F1, F7 and the recorded F runs);
anything about a joint that meets a face at a slant, since every cut of P6 is square to a face or runs along
one; and anything about raised ground that is not a convex whole (an inside corner is a stated limit, 7.4b).

**K0, the program's own checks, and the finder's two checks that need a car** (every `marks` run begins with them;
K0-12 runs in the mode `finder`, before everything)

| # | Check | Pass |
|---|---|---|
| K0-1 | At rest on flat ground after 120 ticks | every suspension length within 1 mm of 0.13 m; hard points 0.45 ± 0.002 m up |
| K0-2 | A ray straight down, 1 m behind a block's face | hits at h ± 0.0001 m |
| K0-3 | The swept cylinder's axis against the library's axle after the update (controller `:229-231`), at full lock while turning | each component within 0.00001 |
| K0-4 | In every tick that used plates, for each wheel with a plate: the library's suspension length after the update against clamp(asked, rest − travel, rest + travel), which is the library's own clamp (controller `:371-376`); its contact point against hard point + direction × (asked + radius); its normal against the plate's | lengths and points within 0.0002 m, each component of the normal within 0.0001; misses 0. The ticks given back by step 5 of 7.2 are counted by reason and printed (expected: 0 in every marked run but MG1 and MG2) |
| K0-4b | The clamp, on purpose: a car at rest on the flat, one tick in which the right front wheel gets a plate at an asked length of 0.01 m with the suspension's own axis as normal | the length after the update is 0.05 m ± 0.0002 (the sedan's least); the contact point is at the plate ± 0.0002 |
| K0-5 | **A finder's check.** A flat top is the ray's. 300 ticks coasting from 10 km/h on top of a block, 5 m from any edge, W2n; and 600 ticks of the Row drive of C2, in which the body leans toward the road, W2n | ticks in which a sweep answered: 0 in both; the largest (ray − sweep) is printed for each (expected under 0.001 m on the block, and about 0.009 m on the Row: the shoulder of a leaning wheel, which step 3 of 7.2 leaves to the ray. The first build printed 0.0091 m on the Row with L, at a lean of 4.94°, `marks-1.out:33`, `FINDINGS.md:117`; plan 3 had expected about 4° and 0.007 m) |
| K0-6 | The moment. E2 at 12 cm under W2n, W3 and W4, every tick from first touch until both front wheels stand on the kerb, or for 60 ticks if they never do: the change of the body's turning rate across the vehicle's update, against (world inverse inertia) × the sum over the wheels of (point − centre of mass) × (normal × impulse). The impulse is min(`wheel_suspension_force`, `max_suspension_force`) × DT and the normal the library's; the point is the point of 7.2 step 7 for a wheel whose sweep answered and the library's contact point for the others | the difference is at most 0.0025 rad/s at every such tick (the rolling resistance's four impulses, which the sum leaves out, give about 0.0006 on the flat and about 0.0009 with the front wheels on the edge, calc. from copy mod.rs `:284`, `:321`). Control: the same sum with the library's contact point for every wheel must differ from the measured change by 0.007 rad/s or more at the first tick in which a sweep answers (calc. 0.018 or more); if it does not, K0-6 shows nothing and is failed |
| K0-7 | **A finder's check.** The normal. E2 at 12 cm, front left wheel, every tick in which its sweep answers: the angle between the sweep's normal and the line from the sweep's point to the nearest point of the wheel's axle. F1, right front wheel, the same ticks: the normal's part along the kerb's line, and its part along the rim's tangent at the sweep's point | the angle at most 1°; each part at most 0.02. Read under each of the five rules; a finder passes when all five pass. (The first build, with L: 1.95° to 4.41°, and 0.027 to 0.106 along the rim, `marks-1.out:41-57`) |
| K0-8 | Every run's start. At the tick its speed is given, or for a run that starts at rest the tick of its placing: the distance or gap that its fixture and its row name, the heading and the speed, read from the body's pose, the wheels' places and the solids the program placed | within 0.001 m, 0.01° and 0.001 m/s of what is written. Judged from this record alone, never from what the run did afterwards |
| K0-12 | **Rule 3, since no lint holds it** (2.1, last row). A test reads the program's own source and searches the design's part, between the two markers of 6.1, for a call of a float function that Rust documents as depending on the platform: `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `sin_cos`, `exp`, `exp2`, `exp_m1`, `ln`, `ln_1p`, `log`, `log2`, `log10`, `powf`, `powi`, `cbrt`, `hypot`, `sinh`, `cosh`, `tanh`, `asinh`, `acosh`, `atanh`, each as a method and as a path. The builder checks that list against the standard library's pages for f32 and f64 at the toolchain's version, adds what is missing, and writes the list it used into `README-2.md` before the program is compiled. Beside rule 3's list, for this plan's own promises (section 4, point 1): `mul_add`, `HashMap` and `HashSet` | none is found between the markers but through `fmath`. Control: the same search over the rest of the file finds at least one (the closed forms use them); if it finds none, the search shows nothing and K0-12 is failed |

K0-12 is evidence about the measuring program's text, and no more: it does not check what T-2242 will write.
Section 8 asks T-2242 for the same search as a named test of its own, and names the review as the rule's keeper.

**IC, the instruments' checks** (each says which marks it guards)

| # | Check | Pass | Guards |
|---|---|---|---|
| IC1 | g at rest on the flat and at rest on Top(0.12) | 0 ± 0.002 m and 0.12 ± 0.002 m | every mark that reads g |
| IC2 | "Stands on the kerb" at rest on Top(0.12) and at rest on the flat | true for all four wheels; false for all four | E1, E2, E5 |
| IC3 | The mechanical energy of 6.3 over 300 ticks of coasting from 10 km/h on the flat | never above its first value by more than 1 J; its fall is 0.90 to 1.15 times 170.7 N × the distance driven | EN, F4 |
| IC3b | **The energy's reading, in free fall** (2.9, facts 2 and 3). The car is set, between two ticks, 2 m above its standing height with no velocity and no turning, every pedal released, and falls for 10 ticks with no wheel in reach of the ground. The readings of 6.3 | the energy of 6.3 is never more than 0.1 J above its first value and never more than 0.5 J below it (the air's drag, copy mod.rs `:342-343`, takes under 0.1 J in ten ticks, calc.); the reading with the starting velocity falls by 19.4 ± 0.5 J in every tick (½ m g² DT², calc.). If the second does not show its fall, the check tells the readings apart by nothing and is failed. The mean reading is printed, `recorded`: by 2.9 it stays 4.8 J above the energy of 6.3, the same in every tick (calc.: (m / 8) g² DT²), which is why a fall cannot tell those two apart | EN |
| IC3c | **The energy's reading, on the springs** (2.9, fact 2), which the free fall cannot show. A car at rest on the flat is set, between two ticks, 0.06 m above its standing height with no velocity and no turning (every wheel still in reach of the road: the front springs' sag is 0.142 m and the rear ones' 0.095 m, 2.2), every pedal released, and left for 240 ticks | the energy of 6.3 is never above its first value by more than 1 J, and never rises from one tick to the next by more than 1 J (calc.: the dampers at a reversal give 0.2 J, 2.9). Control: by the last tick it has fallen by 150 to 218 J (calc.: the four springs give 120,000 N/m together, so 0.06 m above rest is 216 J above it, and the dampers take it); if it has fallen by less than 150 J the car did not move as the check supposes and IC3c shows nothing: failed. The other readings are printed, `recorded`, with the largest rise of each from one tick to the next | EN |
| IC3d | **The energy's reading in the body's own contact**, which the three above cannot show (2.9). Run under W1, as IC3 is (`marks-1.out:67`). (i) **A landing with no wheel at work.** The car is set, between two ticks, over the Anvil (6.2), its underside d above the box's top, with no turning: d = 0.02 m with no velocity; d = 0.05 m with no velocity; d = 0.05 m with 1.0 m/s forward. Every pedal released, 120 ticks each. (ii) **A blow with all four wheels at work on the flat.** Block(0.40, 90°) across the path; the car is given 5 km/h with the front of its body 0.5 m before the face, coasting, and meets the face with its body, whose underside is 0.15 m up. Its front wheels' foremost points stay 0.68 m short of the face (calc.: the body's front is 2.08 m ahead of the centre of mass, the front axle 1.08 m). 180 ticks | (i) In each landing: the engine has an active contact for the body from some tick on, and no wheel has a contact or a first touch at any tick; **the energy of 6.3, E − W, never leaves its value at the first tick after the placing by more than 0.5 J** (no wheel works, and the drag takes under 0.1 J, calc.); by the last tick W is below −0.8 × (m g d + ½ m v²), which is −227, −569 and −1,149 J: the body's contact took what the fall and the slide gave. (ii) The body has an active contact from some tick on, and no wheel has a first touch; up to the tick before that contact the energy is never above its first value by more than 1 J, which is IC3's own mark in a run that then strikes; by the last tick W is below −1,000 J (the car's motion is 1,399 J at 5 km/h, calc.). **Printed, `recorded`, and deciding nothing**: the largest rise of E − W from the body's first contact on over its value at the tick before it, with its tick. That is the size, in one blow, of what the energy marks do not judge: the wheels' forces at work over a travel the contact made (2.9, section 17). **Control, over (i) and (ii)**: in at least one tick with a contact of the body, the velocity that moved the body, u_n, and the velocity stored after that tick differ by more than 0.001 m/s (the first build's trace has 0.008 m/s, `ticks2-1.out:1998`, `:2003`; the pose's rounding gives 0.00012). If in none, the runs did not hold what the fifth review named, and IC3d shows nothing: failed | EN, F4 |
| IC3e | **The step's remainder outside the body's contact** (2.9): what makes W the work of the body's contacts and of nothing else. In IC3, IC3b, IC3c and IC3d, in every run EN reads and in F4, at every tick. The remainder's first part, u_n − v′_n − g × DT and Ω_n − ω″_n, where in that tick's step the engine had no active contact for the body's collider and the engine's sweep against tunnelling did not run for the body (the two flags of 6.3): ω″_n is the library's own figure for the rate after its gyroscopic turn (6.3), so that turn is taken out by the arithmetic the step itself runs and by no model of this plan. Its second part, v_n − u_(n−1) and ω_n − Ω_(n−1), where the step of the tick before had neither. Printed besides, `recorded`: the largest ω″_n − ω′_n of each run, which is the gyroscopic turn's size (calc.: up to 0.0007 rad/s a tick where the car rolls at 0.3 rad/s and pitches at 0.2 rad/s together); and the number of ticks of each run in which the engine's sweep against tunnelling ran, which by 2.9 is 0 in every run that reads the energy | each at most 0.0005 m/s and 0.0005 rad/s in size (the pose's rounding gives 0.00012 m/s within 64 m of the origin, and 0.00002 rad/s, calc.). A run that fails it had something in its step that is neither gravity, nor the gyroscopic turn, nor a contact the engine reports, nor the engine's sweep against tunnelling; what W holds is then not known for that run, and the marks that read its energy are void (6.5) | EN, F4 |
| IC4 | The speed cost between two flat runs that are the same | exactly 0 | E2 |
| IC5 | The overlap of a car placed as F4 places it, but 0.010 m beyond the face, read at the tick of the placing | 0.010 ± 0.001 m | F2, F4, F5 |
| IC6 | The N marks' measure with no strip on the path | under 0.002 m | N1 to N3 |
| IC7 | The detector of a first touch, on runs whose answer is known beforehand. With a touch: E2 at 12 cm, against the first tick at which plain arithmetic from the recorded hard points puts a front wheel's centre nearer the face than 0.2490 m (sqrt(r² − (r − h + 0.001)²), the place where the lift of 2.3 passes 0.001 m); and the placing of F4, where the sweep is 0.056 m shorter than the ray (calc.). With none: FL1, and K0-5's block | E2: the printed first-touch tick is that tick, the one before or the one after. F4: the tick of the placing. FL1 and the block: `no touch` | the marks read from a first touch: E2, E3, E5, EN, F3, F7, K0-6 |

IC7 checks the detector, not the candidates. That a run of a candidate prints `no touch` is a result (6.3), never
a failure of IC7. The detector reads the candidate's own sweep, as in the first build (`FINDINGS.md:214`), so
that L's lines repeat the first build's (6.1).

**Gates** (each read for every candidate; "today's lines" is the copy's update with nothing added)

| # | Manoeuvre | Pass mark | Expected to fail |
|---|---|---|---|
| FL1 | The scripted drive of `<copy>/crates/sim-core/tests/determinism.rs:12-49` (seed 11, 1,200 ticks, the free exercise), no raised solid; once as today's lines alone, once as each candidate | every tick's state hash and the last snapshot's bytes equal those of today's lines | none; control FLc |
| FL2 | The slalom exercise, whose first cone stands 14 m straight ahead of the start (`<copy>/data/exercises/slalom.toml:14`, `:20`): D, accelerator 0.3, no steering, 600 ticks; no raised solid | as FL1 | none |
| FL3 | FL1 with one raised box 40 × 0.12 × 40 m whose nearest face is 50 m beyond the largest x the car reaches in FL1, compared with today's lines in that same world | as FL1 | none |
| FL4 | The district with the shipped traffic, built as `<copy>/crates/sim-core/tests/traffic_replay.rs:30-40` builds it (seed 11, arrivals × 1), driven by that file's `drive` (`:45-64`) for 4,800 ticks; no raised solid | as FL1 | none |
| FLc | Control: FL1 with Block(0.12, 90°) across the path, its near face at z = −10 | every rule but W1 differs from W1 at some tick. If one does not, the comparison shows nothing and FL1 to FL4 are failed for it | |
| SA1 | Each of these twice, for each candidate: E2 at 12 cm, E5 at 30° and 15 km/h, D1, F1, F7 at 15 km/h, N1 phase 0, the FLc drive, and the Row drive of C2 for 1,200 ticks | the two give the same state hash at every tick and the same last snapshot. Control: E2 once more with the speed raised by 0.001 m/s must differ | none |
| SA2 | A snapshot taken and restored into a new simulation by `Sim::from_snapshot`, for each candidate: in E2 at the first tick a sweep answers and at the first tick a front wheel stands on the kerb; in D1 at the first tick a front wheel's g falls; in F1 and in F7 at 15 km/h at the first tick a sweep answers; in the FLc drive at ticks 50, 115, 590, 655 and 899 (the ticks of `determinism.rs:123-141`); in the Row drive at the first tick a right wheel's contact is within 0.05 m of a joint. For W1 the ticks are W3's. **For every rule but W1, at least one of a candidate's restores must be taken right after a tick that used plates** (the library's cached contact then names a plate, 7.5); the program prints which, and if a candidate has none, its next tick with plates in E2 is added | every tick after each restore, to the run's end, has the state hash of the unbroken run, and the facts of 7.5 are the same at every tick | none |
| C1 | 20,000 ticks held at 10 km/h (accelerator 0.3 below it, none above), no raised solid, the whole of `Sim::step` timed; seven rounds, the ten candidates and today's lines alone in turns, the order moved on by one each round | for each candidate, W1 with its facts' work included: its median − the median of today's lines alone ≤ 5 microseconds a tick | none |
| C2 | The same with the right wheels on Row(0.12), steering by 0.5 per metre of sideways offset, at most 0.1, back toward the start line | median ≤ 50 microseconds a tick, the mark of T-2151's H8 | none |
| C3 | The Washboard at 30 km/h (held as in C1) for 720 ticks, every tick timed by itself; seven rounds, the candidates in turns | for each candidate: the median over its ticks in which some wheel had the edge fact ≤ 50 microseconds, and those ticks are more than a third of all | none |
| C7 | The district with its traffic. The FL4 drive, every tick timed by itself; seven rounds, the ten candidates and today's lines alone in turns, the order moved on by one each round; for each line and tick, the least of its seven times | for each candidate: the median over the 4,800 ticks of (its time − that of today's lines alone) ≤ 5 microseconds, C1's allowance. Printed too: the 95th centile of those differences, the median tick of today's lines, and the number of colliders in the world at the drive's end | none |
| U1 | Every run | every number finite. In every run of a gate or of a behaviour mark also: pitch and roll within 20°. A run that is recorded only prints its largest pitch and roll | none |
| T1 | The standing fact. E1, E2, D1 and the Row drive, every wheel and tick, against plain arithmetic from the box the program placed: the point where the wheel's suspension line meets the plane of the box's top lies on the top, within the ray's reach | the fact is true exactly then, and names the box's border; ticks in which that point is within 0.002 m of the top's outline are left out | none |
| T2 | The edge fact. E1 and E2 at 12 cm and D1, the front wheels, every tick, against plain arithmetic from the box the program placed and the wheel's hard point and suspension direction (so that the body's pitch is in it): s_e is the suspension length at which a circle of the wheel's radius, its centre on the suspension's line, first touches the edge's line coming from above; s_r is the length the wheel's own ray gives on the surface the suspension's line meets, the road or the box's top (the distance along the line, less the radius) | where the suspension's line meets the road: true at every tick with s_e < s_r − EPS − 0.002, false at every tick with s_e > s_r − EPS + 0.002 or with no s_e within the wheel's reach; where it meets the top more than 0.002 m inside the top's outline: false. Where true it names the box's border | none |
| P1 | Pieces under the wheels. The Row drive of C2 for 1,200 ticks on Row(0.12) and on one box 1.2 × 0.12 × 950 m in its place | at every tick the position within 0.001 m and the heading within 0.01°; the facts the same at every tick; no edge fact in either | none |
| P2 | Order. The Row's 95 boxes put into the world from the far end first, against the near end first | as P1. Whether the body's pose and velocity were the same bit for bit is recorded (expected: yes) | none |
| P3 | An edge at a joint. E2 at 12 cm with the block made of two boxes that meet on the plane x = 0.78 (through the right front wheel's centre), one border, against the one box | at every tick of 120 the position within 0.005 m and the heading within 0.05°; each front wheel first stands on the kerb within one tick of the other world's; the facts name the same border | L (the first build: 0.030 m under W2n and W3) |
| P4 | A face across joints. F1 with the Side made of 100 boxes of 1.2 m along z, one border, against the one box | at every tick of 240 the position within 0.005 m and the heading within 0.05°; each right wheel's edge fact begins within one tick of the other world's and names the same border; no wheel has the standing fact in either | L (the first build: every rule) |
| P7 | **Drives over cut kerbs** (new in this plan; a cut must change no drive under any rule). (i) E2 at 12 cm with the block made of two boxes that meet on the plane x = 0.88: 0.10 m right of the right front wheel's centre plane, so 5 mm inside the tyre's outer side, the written pose of P6 as a drive; against the one box. (ii) F1 on B3, against B1. (iii) F7 at 15 km/h on B2, on B3 and on B4, each against B1 | (i) as P3. (ii) as P4. (iii) P4's tolerances over F7's 360 ticks, and no wheel has the standing fact in one world and not in the other | L |
| MG1 | A body that can move under the rear wheels while a front wheel is on an edge: kinematic (below) | below | none |
| MG2 | The same with a dynamic body | as MG1 | none |

FL1, FL2 and FL4 pass by construction if the finder changes nothing in the world. They are run because rule 6
rests on that "if". T1 and T2 are the same arithmetic under every rule; they are gates because the fault engine's
whole view of a kerb rests on them. P1 to P4 and P7 are set as closeness, not as equal bits: a ray or a sweep
against a box works in that box's own frame, so two boxes that describe one surface need not round alike. P4 asks
nothing of the overlap: that is F2's, in the one world F2 is set in.

**The seeded cases (P5), a finder's check.** A handful of drives over pieces can miss a change of a fact that
happens only near a threshold. So the function of steps 2 and 3 (6.1) is asked directly, with poses from the
generator the first build wrote, seeded with 2241 (`README.md:758-780`; no dependency is added).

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

Pass, for a finder: in every pose not at a threshold, the same answer and the same facts with the same border in
both worlds; and in every pose in which the sweep answers in both, s_sw within 0.0005 m, p_c within 0.001 m and
each component of n within 0.002. Control: against the same solid made 0.001 m higher, s_sw differs by more than
0.0005 m in at least nine tenths of the poses in which the sweep answers in both; if not, the comparison shows
nothing and P5 is failed. Printed: the largest of each difference; the number of poses at a threshold, and how
many of those differ in the answer or in a fact.

**The moving-ground runs (MG1, MG2).** The world is the flat with Block(0.12, 90°) and a Slab whose centre lies on
the car's path 2.90 m before the block's face. A car is settled at rest with the brake, its front axle 10 m before
the face. Then, between two ticks, its body is moved along its path (its position set and nothing else) until the
front wheels' centres are 0.20 m before the face, which puts the rear axle over the slab's centre; the slab's body
is given 1 m/s along the car's heading (rigid_body.rs `:1016`); every pedal is released; 30 ticks follow. At that
place a front wheel's sweep is 0.050 m shorter than its ray (δ of 2.3 at 0.20 m, calc.), so a sweep answers for
both front wheels, and the rear wheels' rays hit the slab. The slab stays under the rear wheels and behind the
front ones for the 30 ticks (it travels 0.5 m, calc.). Each run is made as today's lines alone and as each
candidate, with the slab on its moving body, and again with the slab on a fixed body.

Pass, with the moving slab, for every candidate: every tick's state hash equals that of today's lines; both front
wheels have the edge fact at the tick of the placing. For every rule but W1 also: no tick used plates, and the
ticks given back for the reason "a body that can move" are exactly the ticks in which a sweep answered, the tick
of the placing among them. Two controls; if either shows no difference the gate shows nothing and is failed. With
the fixed slab, every rule but W1 differs from today's lines at some tick, by the state's hash: a fixed body under
a wheel does not give the tick back. And today's lines with the moving slab differ at some tick from today's lines
with the fixed one **in the car's recorded pose and velocity**: the library does read the body under the wheel.
The second control does not use the state's hash, which holds the slab's own body and so differs even where the
car does not; the first build ran it so and said so (`FINDINGS.md:201-203`).

Recorded with the costs: C5, the drive of C2 in the Street (the cost with thousands of pieces beside the path); C4,
the Row drive with 1, 2, 4 and 8 Rows laid in the same place, each moved along the path by 10 m divided by their
number, so that every wheel has that many boxes under it (the cost for each solid a sweep must try); C6, 200,000
repeats of one wheel's first contact by each finder and of its ray, at the right front wheel's place on the Row,
at a pose of K0-10 that is diagonally outside the Corner, and at a pose of K0-11 on the Splay; 200,000 repeats
of W4's reading of a face at the written pose of P6 in A3 and at K0-13's pose of 2° and E = 0.01 m; and 20,000
builds of the plates' set and tree for 4 and for 20 plates (the parts from which the cost of twenty wheels is
calculated); the snapshot's length for each candidate (it must not differ; a difference is reported); min, median
and max of every timing; the largest sideways offset in C2.

**The edge**

| # | Manoeuvre | Recorded reductions | Pass mark | Expected to fail |
|---|---|---|---|---|
| E1 | Block(h, 90°), h = 0.08 and 0.12; 3 km/h, coasting; 300 ticks | where the front axle ends; g of the front wheels | no front wheel ever stands on the kerb (503 J cannot pay 683 J or more) | W1, W2 |
| E2 | Block(h, 90°), h = 0.08 and 0.12; 15 km/h, coasting; and the same drive with no block | forward speed when the front axle is 1.5 m past the face plane, with and without the block | both front wheels stand on the kerb within 60 ticks of first touch; the block costs at least 0.10 m/s at 0.08 and 0.15 m/s at 0.12 (the energy's least is 0.115 and 0.173; plan 3 expected about 0.5, and the first build gave 0.284 and 0.324 under W2n and W3, `FINDINGS.md:115`) and at most 1.05 m/s (four ticks of the cap on two wheels at the steepest lean) | W1, W2 (the cost is below the least) |
| E3 | Block(0.12, 90°), 5 km/h, coasting | the largest loss of forward speed in one tick, as m/s², in the 30 ticks from first touch | between 5.0 and 15.5 m/s² (7.1 is the standing push with no damper at the first tick; 15.3 is the cap on two wheels) | W1, W2 |
| E4 | The E2 and E1 runs at 12 cm, front left wheel, every tick in which the wheel's centre, placed at the asked length, is before the face by less than x0 | the lift asked, against δ of that centre's own distance from the face (2.3) | within 0.007 m at every such tick (EPS, which a ray's answer may leave unasked, and 0.002) | W1 |
| E5 | Block(0.12, 45°) and Block(0.12, 30°): at 2 km/h and at 15 km/h, coasting | g of the right front wheel | at 2 km/h it never stands on the kerb (224 J cannot pay 515 J); at 15 km/h it stands on it within 60 ticks of first touch | W1, W2 (2 km/h) |
| EN | The E1, E2, E5 and F1 runs; and E2 at 12 cm in eight phases: the block moved along the path by k × 0.0087 m for k = 0 to 7, one tick's travel in eight steps (E2's own marks are read from k = 0 alone) | at every tick from first touch on, **up to the tick before the body's first contact** where the run has one (6.3): the energy of 6.3, less its value at the tick before first touch. From the body's first contact on the same figure is printed, `recorded`. A run in which the body's first contact is not later than the first touch has no tick to read, and the mark is `not reached` there | never above B, the bound derived below: 10 J, and V_1 + 10 J for each wheel that has met the kerb by that tick | W1, W2 |

**EN's bound, derived from the reading (2.9), not from a run.** The energy of 6.3 is E − W: the energy of the
motion as the poses give it, less the work of the step's remainder as measured. By 2.9 it changes over a tick
by the trapezium's work of the wheels' forces over the travel the body really made, and by nothing else. EN
reads it only while the body has touched nothing in the run (2.9, 6.3): there every tick's travel was made by
the update's pushes and by gravity, IC3e reads that in the same runs, and the energy can stand above what the
car's motion paid only by what 2.9 lists as left. B takes those one by one. W is counted from EN's reference,
the tick before first touch.

- **A wheel's first answer: V_1, derived.** A wheel that reaches the edge between two ticks gets its first push
  with its spring already shortened by the lift ℓ_1 it has there, and the travel up to there was not paid. The
  most that can be is all of it, when the answer comes one whole tick after the lift passed EPS:
  **V_1 = ½ k ((c0 + ℓ_1)² − c0²)**, with k the spring's rate, c0 the wheel's standing sag (2.2) and ℓ_1 the
  rigid wheel's lift one tick's travel past x_e. For an edge met at any angle that is ℓ_1 = δ(x_e − v × DT) (2.3).
  For F1 it is the lift of the rim's arc one tick's sideways travel after it passed EPS (the geometry of 7.4b).
  After its first answer a wheel's further lift is paid for through the leaning normal (2.3).
- **The trapezium's remainder on a wheel at a kerb: 10 J a wheel, an allowance.** By calculation the kerb's
  curve leaves at most 5.8 J upward on a front wheel at 15 km/h on 12 cm, and a damper at a reversal at most
  2.1 J a wheel (2.9). Ten is above their sum. It is named an allowance and not a bound: the two figures are
  for a rigid wheel on a body held at its height.
- **Everything that is no wheel at a kerb: 10 J, an allowance.** The other wheels' dampers at a reversal, and
  rounding. (The turning has no term of its own left: its identity is exact, and the engine's gyroscopic turn
  is inside W, 2.9.) The instrument's own checks allow 1 J on the flat and on a bounce (IC3, IC3c); ten times
  that is left for a car that pitches and rolls.
- **Nothing for the clamp and nothing for the cap** (2.9). Under a leaning normal the clamp gives back what was
  paid and no more. What either adds under some rule is energy nothing paid, and finding that is what EN is for.
- **Nothing for an impulse's own step.** The reading has none (2.9, fact 3). Plan 4's 90 J stood for that term
  of the mean reading and is gone with it.
- **Nothing for the body's own contacts.** EN reads no tick in or after one (6.3), so B needs no term for
  them and has none. Plan 5 had none either, and no ground for having none: its reading was derived for a step
  that is not the engine's where the body has a contact, and it read those ticks. What the wheels' forces do
  over the travel a contact makes is not bounded by this plan (2.9, section 17); IC3d prints its size for one
  blow.

B = 10 J + (V_1 + 10 J) for each wheel that has met the kerb.

| Run | v given | ℓ_1 (m) | V_1, a front wheel (J) | V_1, a rear wheel (J) | B when the first wheels have met the kerb |
|---|---|---|---|---|---|
| E1 at 0.08 | 3 km/h | 0.0160 | 72 | 49 (not expected to arrive) | 174 (two wheels) |
| E1 at 0.12 | 3 km/h | 0.0206 | 94 | 65 (not expected to arrive) | 218 (two) |
| E2 at 0.08 | 15 km/h | 0.0495 | 248 | 177 | 526 (two) |
| E2 at 0.12, every phase | 15 km/h | 0.0671 | 354 | 258 | 738 (two) |
| E5 at 2 km/h, both angles | 2 km/h | 0.0156 | 70 | 48 (not expected to arrive) | 90 (one) |
| E5 at 15 km/h, both angles | 15 km/h | 0.0671 | 354 | 258 | 374 (one) |
| F1 | 8 km/h at 5° | 0.0426 | 209 | 148 | 229 (one) |

The program works B out per tick: 10 J, and a wheel's V_1 + 10 J from the first tick at which that wheel has
met the kerb (the definition above 6.4's first table), with V_1 by the formula above from the run's given speed
and the program's own constants. The table holds the same figures as this plan calculated them, to the whole
joule, and README-2 holds both. Should the two differ by more than a joule, the formula is the bound and the
difference is a fault of this table, said in FINDINGS-2.md. A rear wheel has its figure also where the
calculation does not expect it to arrive: a candidate that mounts a kerb it should not brings its rear wheels
to it, and B is defined then too (with all four wheels at the kerb: 292 J in E1 at 0.08 and 368 J at 0.12).
A lift given at once, with nothing paid, is 437 J a wheel (2.3): that is what the bound is there to catch, on
E1 by a factor of four. For the largest rise of each run within the stretch EN reads, the program also prints,
`recorded`: its tick; whether a wheel's length was at its least, or its force at its cap, in that tick; W at
that tick; and the same rise in E alone and in the three other readings of 6.3. And where the run has a contact
of the body: its first tick; the largest rise of E − W from that tick on, with its tick; and whether that rise
is above B. That last figure is a record of what EN does not judge (2.9, section 17), and decides nothing.

Recorded only: the E1 drive at 0.025, 0.05 and 0.15 m, and at 5 km/h for all five heights (mounted or not, the
speed after; at 0.15 the body's underside is at the kerb's height, so those runs start as B1 starts, with the
body's front 0.5 m before the face, and what the body does is part of the record); from rest with the front wheels
0.05 m before first touch and the accelerator fully pressed for 300 ticks, at 0.08 and 0.12 m (mounted or not. In
the first build every rule mounted both, W2n and W3 at tick 30 and at tick 40, `FINDINGS.md:116`, `:137`; plan
3's calculation that the sedan could not was wrong, 2.3); the speed of every E run at first
touch; the residual rocking after E1; the largest nose-down and nose-up pitch and the largest roll of every E run;
for every run that mounts, the mechanical energy 1.5 m past the face against its value before first touch (by
2.9 a leaning normal pays for the whole lift and the held spring gives the body the rest on the top: this number
says whether that is so. The first build, in its own reading: W2n and W3 had lost 1,116 to 1,990 J there and W1
and W2 had gained 202 to 781 J, `FINDINGS.md:142-143`). And **E1, E2 and E5 at 30° and 15 km/h, all at 12 cm,
once more under W2n, W3 and W4 without step 7 of 7.2** (the suspension's impulse left at the library's point):
mounted or not, the speed cost, the pitch and roll as above, and whether the body touched the block. This is the
size of what step 7 changes; it decides nothing.

**The face**

| # | Manoeuvre | Recorded reductions | Pass mark | Expected to fail |
|---|---|---|---|---|
| F1 | Side(0.12), heading 5°, 8 km/h, coasting, 240 ticks | g of the right wheels | no right wheel's g ever exceeds 0.03 m: a tyre's side on a face is not lifted (the sideways energy is below 30 J) | W1, W2; W2n may |
| F2 | The F1 run | the overlap of 6.3, for both right wheels, at every tick | at most 0.02 m | W1 (0.105 by `borders.md:318`), W2 |
| F3 | The F1 run | the right front hard point's speed away from the face in the 60 ticks after first touch, against its speed toward it at the tick before | never more than that speed + 0.02 m/s: a kerb does not throw a wheel back faster than it came | none; W2n may |
| F4 | Resting overlap. A car settled 120 ticks at rest with the brake beside Side(0.12), heading 5°, clear of it. Then, between two ticks, its body is moved straight sideways (its position set and nothing else) until the forward rim point of its right front wheel, at the kerb's height, is 0.005 m beyond the face, and every pedal is released for 240 ticks | the speed; the mechanical energy of 6.3 against its value at the tick before the move, read up to the tick before the body's first contact where the run has one (6.3) and printed, `recorded`, after it; the overlap | the speed never above 0.01 m/s; the energy never more than 1 J above; the overlap never grows by more than 0.001 m | W2n (it pushes a standing car), W2 (it lifts one: the sweep there is 0.056 m shorter than the ray, calc.) |
| F5 | Parting overlap. The same placing; at the move the body is also given 0.2 m/s straight away from the face | the right front hard point's speed away from the face; the sum of the face's impulses; the overlap | that speed never above 0.21 m/s: a wheel that is leaving is not pushed; the overlap never grows by more than 0.001 m | W2n |
| F6 | The runs of E1, E2, E3, E5 and F1 | the largest change of the body's velocity in one tick | at most 0.66 m/s (what four wheels at their cap give in one tick, 4 g / 60; a limit this plan sets, since the tyre's friction and the body's own contacts are not under that cap) | none; W2n may |
| F7 | **A wheel that lies along a face.** Side(0.12), heading 2°, at 3, at 8 and at 15 km/h, coasting, from a gap of 0.05 m, 360 ticks each: plan 3's three recorded runs at 2°, all three and no other | g of the right wheels; the two facts of every wheel | in each of the three runs: the right front wheel has the edge fact at some tick; **no right wheel's g ever exceeds 0.03 m; no wheel ever has the standing fact** | W1 (at 8 and 15 km/h), W2, W2n, W3 |

F4 and F5 place the car only after it has settled, so that no candidate can push itself clear of the face while
the brake still holds the car.

**Why F7, and why its size** (the reasons hold whatever any candidate does). What a driver must experience: a
tyre laid along a kerb at walking pace scrapes it and stays on the road. That is what parallel parking produces,
the game has that exercise, asks for the car within 0.4 m of the kerb and names the touch as a fault (2.6), and
the tests judge a touch and a mount apart (section 4, point 5): a simulation that puts such a wheel on the
pavement turns a touch into a mount. The physics: at 2° the car's sideways energy is 0.6, 4.4 and 15 J at the
three speeds (725 × (v sin 2°)², calc.), one wheel on a 12 cm kerb costs 566 J (2.3), and an upright face offers
no slope along which the forward motion could pay the rest. So the wheel cannot be on the kerb, at any of the
three speeds. The size, 0.03 m, is F1's, which plan 3 set for the same statement at 5° before any run. The three
runs are the three plan 3 declared at this angle, with plan 3's own start and length (its 6.4: a gap of 0.05 m
and 360 ticks, because from 0.15 m a car coasting from 3 km/h never arrives); none is left out and none is added.

Recorded only: the F1 drive at 10°, 15° and 20°, each at 3, 8 and 15 km/h, and the three F7 runs, with for each
the ticks a face held, the ticks it gave way (W3) or became an edge (W4) with the line of 6.3 for that tick, the
ticks in which the face's impulse was at its cap with the largest speed into the face left after such a tick,
the largest overlap, and whether a wheel stood on the kerb at the end (the limits of 7.4 and 7.4b by
calculation). Also: the F1 drive at 60 km/h and 5°; the effective inverse mass w at the F1 contact (calc.
0.0015 per kg); the F1 drive against Side(0.20), where the body's side is the first to meet the face; a car at
rest with the brake, parallel to Side(0.12) with its right tyres' sides 0.05 m from the face, steered to full
lock toward it and held for 240 ticks (the front rim reaches the face's plane at about 12° of lock and would
stand 0.074 m past it at full lock, calc.); a car placed parallel to Side(0.12) with its right tyres' sides
0.003 m from the face and given 0.5 m/s straight sideways into it; the heading after 240 ticks. **The last two
stay without a mark, and the spec states them as limits with these results.** Neither is a manoeuvre a driver
can make: the steering of this simulation turns a wheel by position whatever stands in its way (copy mod.rs
`:294-299`, `:323`: the angle moves toward its target at a fixed rate and the wheel is set to it, with no force),
and no car is carried straight sideways at 0.5 m/s by its own tyres.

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
3.0 m before the face. (In the first build the body met the block at tick 32 and its front never crossed the
face's plane, `FINDINGS.md:120`.) Printed: the lowest height of the body's front lower edge before the face, the
speed and the pitch as the front crosses the face's plane or `not reached`, and whether the body touches the
block. **B1, the body**: Block(0.20, 90°) at 5 km/h, coasting, the body's front starting 0.5 m before
the face: whether the body is in contact, whether a wheel stands on the kerb, how far the body's front goes past
the face plane (expected: contact, no wheel and no first touch, less than 0.05 m, the figure the car's page gives
for an obstacle, `docs/driving-simulator/sim-vehicles/README.md:47`); and in the E3 run whether the body ever
touches the 12 cm block, with its least gap. B1 is the same under every candidate and so is no mark.

**The research note's claims, measured with W1 and recorded beside each** (`borders.md:314-322`): where the axle is
when the wheel's support changes on Block(0.12, 90°) at 3 and at 15 km/h; the step of the suspension's force there;
whether W1 mounts at 3 km/h; the overlap in F1 when the wheel jumps; the rear wheels' ticks without contact in D1;
the nose's drop under full braking and the height of the body's front lower edge then, from the braking run above
(the note: about 0.08 m and about 0.07 m).

### 6.5 How a mark stays honest

1. Every pass mark is set against a figure worked out beforehand from something other than the candidates (the
   energy, the cap, the circle of 2.3, the step of 2.9, the solid the program placed), never against another
   candidate's output.
2. Every mark names the instrument check that guards it. The check reads the instrument on a case whose answer is
   known. A mark is **void** only when its instrument check failed: then the number means nothing, for any
   candidate.
3. What the calculation expects of each candidate is written beside the mark and decides nothing. A run that
   refutes an expectation is a finding: the mark still counts as run, and FINDINGS-2.md says which expectation
   failed and by how much. This is what lets the rule of section 5 choose W1 or W2, or finder L, if this plan's
   calculation does not hold.
4. A mark must be able to fail. The results table says, for every check, gate and behaviour mark, which candidate
   or which control run failed it. A mark that nothing failed is listed as "not shown to tell candidates apart":
   it still counts as passed, and the spec may not give it as a reason for choosing one candidate over another.
5. A value with no mark decides nothing.
6. README-2.md is frozen before the rerun's program compiles. A later addition is written in first, under a
   heading with the time from `date -u`. No mark and no result is edited; a mark that proves badly chosen is said
   so beside its result.
7. Every run is kept whole, the failed ones and the ones a program fault spoiled (6.1 says where). The table of
   marks is made from the outputs by a script kept in the folder.
8. The constants of section 7 are part of what is measured. They are not tuned between runs.
9. A mark is read only from a run that reached what it measures. A run that is meant to touch a kerb and does
   not leaves its marks `not reached`: never passed by default, and never void. Whether a run started as written
   is checked from the start's own record (K0-8), and the detector of a touch on runs whose answer is known (IC7).
   Neither looks at what a candidate did.
10. **A mark that changes after results were seen says so, with its reason.** Section 14 lists every such mark,
    rule and constant of this plan, what the first build gave for it, and the reason for the change, which must
    come from physics, from the engine's arithmetic or from what a driver must experience, and must hold without
    knowing which candidate then passes. The rerun runs every mark again, the unchanged ones too, and the
    repeat check (6.1) shows that the unchanged ones give what they gave.
11. **An allowance is called one.** Where a number of a mark is not derived as a bound (EN's two tens), the plan
    says so beside it, and the spec may not quote it as a property of the design.
12. **A mark reads only what its bound was derived for.** The energy marks stop at the body's first contact in a
    run (2.9, 6.3). What comes after is printed and decides nothing, and the spec may not say that a rule keeps
    the energy after the body has struck; section 17 says what would let a mark read those ticks.

## 7. The options as the program builds them

Per tick, in `kerb_rerun::update`, for a rule other than W1. Wheels are taken in the controller's order.

### 7.1 Roles of colliders

- **The ray** sees what it sees today: everything but the car's own body (copy mod.rs `:333`).
- **The sweep and the face** take raised ground only: a predicate over the collider's own mark (queries `:688-690`,
  `:697-707`; the mark's layout is in section 8). Flat ground is never swept, for rule 6: where nothing is raised
  no sweep can hit, so the tick is today's by construction and not by a tolerance. It is also cheaper: a collider
  that is not raised ground costs a sweep the walk to its leaf and the test of the filter, and no more (2.1).

### 7.2 Giving the library a contact

1. For each wheel: the hard point `hp` = body pose × `chassis_connection_point_cs`, the suspension's direction
   `d` = body rotation × `direction_cs` (controller `:326-330`), and this tick's axle `a` by the library's own
   formula (`:316-317`; the built code takes its sine and cosine from `fmath`).
2. **The sweep**, worked out in every tick for every wheel, whether or not the world holds raised ground: the
   first contact with raised ground of a cylinder of half the tyre's width and the wheel's radius, its axis along
   `a`, that starts with its centre one radius above the hard point (so a kerb higher than the wheel can reach is
   still met from above) and comes down `d` for at most rest length + radius. It gives s_sw = the distance −
   radius (the suspension length at which the wheel touches), the point p and the normal n on the solid.
   - **Finder L**: the library's shape cast of that cylinder (`parry3d-0.31.1/src/shape/cylinder.rs:75-83`: half
     height first; its own y turned onto `a`) with the library's defaults but that length, exactly as the first
     build called it (2.7).
   - **Finder G**: 7.2b.

   Under either, a hit whose normal is level or nearly so (n · (−`d`) ≤ 0.02) is no hit: such a normal carries no
   weight, and a plate that stood within about a degree of the wheel's ray could be missed by it.
3. For each wheel whose sweep met a raised solid, counted as a hit or not, the wheel's own ray is cast, the
   library's query exactly (controller `:336-341`), giving s_ray = its distance − radius, its point q_r, its
   normal n_r and its collider, or nothing. **The sweep answers for that wheel** when it hit and the ray did not;
   or when it hit and both of these hold, with EPS = 0.005 m:
   s_sw < s_ray − EPS (the wheel at its ray's length would stand more than EPS inside the solid), and
   (p − q_r) · n_r > EPS (the sweep's point stands more than EPS above the surface the ray stands on). Otherwise
   the ray answers. The second condition leaves every flat surface to the ray, raised or not. A wheel leans with
   the body, and with two wheels on a 12 cm pavement the sedan leans about 5° (4.94° in the first build,
   `FINDINGS.md:117`): the tyre's shoulder then meets the flat top 0.009 m before the ray does (half the tyre's
   width × the tangent of the lean). That is no edge, and it is not what a wheel on flat ground does today.
4. **If a sweep answers for no wheel, the tick is today's**: the function returns false and copy mod.rs
   `:329-343` runs as it is. This keeps a world with no kerb, and a car in the middle of a pavement, bit for bit.
5. Otherwise the remaining wheels' own rays are cast. **The whole tick is given back to today's lines**, and
   counted by its reason (K0-4), in three cases:
   - a wheel's ray starts inside a collider (impact at 0);
   - a sweep starts in touch (L: a distance of 0; G: a first contact at or before the start);
   - a wheel's ray hits a collider whose **body can move**: one that is dynamic or kinematic (rigid_body.rs
     `:784-786`). The library works out the rolling and braking friction against the velocity of whatever body
     the wheel stands on, and the side friction against a dynamic one (controller `:577-588`, `:623-631`,
     `:758-768`). A plate has no body, so with plates that response would be lost; given back, it stays the
     library's. A collider with no body, or with a fixed one, is plain ground and gives nothing back: the
     velocity the library takes from it is zero either way (`:763-766`).

   In a tick given back no sweep is used, for any wheel: a wheel on an edge is then today's ray for that tick.
   The facts of 7.5 are given all the same. MG1 and MG2 measure this for a kinematic and for a dynamic body, each
   with a fixed body as the control.
6. Each wheel gets its answer, a length s and a normal m: its ray's, or its sweep's as the rule says (7.3, 7.4,
   7.4b). **If no wheel takes its sweep's answer** (under W3 and W4, when every sweep that answered met a face
   that holds), the library runs on the real world, as copy mod.rs `:329-335`. Otherwise each wheel that has an
   answer gets a plate: a box of half sides 0.05 × 0.005 × 0.05 whose top face has its centre at
   `hp` + `d` × (s + radius) and faces along m. The plates go into a fresh collider set and a fresh broad phase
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
   along a line across the tyre, and a finder's point on that line is not a property of the kerb: p_c is the
   same wherever on that line p falls, and whichever of two joined solids gave it (P3, P5). What that leaves out
   is the tyre's half width as a lever (0.105 m). **The friction is not worked out again**: the library took it
   in this same update, at q and from the turning rate before this correction (section 3). Step 7 moves the
   suspension's impulse and nothing else.
8. The face impulses of W3 (7.4) or W4 (7.4b), wheel after wheel in the controller's order.
9. Then the spin wrap and the drag, as copy mod.rs `:336-343`.

### 7.2b Finder G: the first contact by the game's own arithmetic

It answers step 2 of 7.2, for one wheel: the hard point `hp`, the unit direction `d`, the unit axle `a`, the
radius r, the half width w, the rest length. c0 = `hp` − `d` × r is the cylinder's centre at its start.

1. **Which solids.** The box in world axes round the cylinder at its start and at its end (centre
   `hp` + `d` × rest): along each world axis i the cylinder reaches w |a_i| + r sqrt(1 − a_i²) either way from its
   centre. The engine's tree is asked for the colliders whose boxes meet that box, through the raised-ground
   filter (queries `:425-443`). The order in which the tree gives them does not matter (point 6). In a district
   of thousands of solids a wheel is given the one or two it is near, at the price of one walk of the tree;
   C4, C5 and C7 measure it.
2. **A solid's support.** For a solid with centre b and own unit axes X, Y (its up) and Z, H(m) is how far it
   reaches from b along a direction m (m need not be unit). A box of half sides hx, hy, hz:
   hx |m · X| + hy |m · Y| + hz |m · Z|. A rounded box: the same with its inner half sides, and ρ |m| for its
   radius ρ. A convex solid given by its corners: the greatest m · (v − b) over its corners v. These three are
   what a kerb's unit needs (2.8); a raised collider of another shape is refused where the world is built
   (section 8).
3. **One direction's answer.** The wheel reaches w |m · a| + r sqrt(|m|² − (m · a)²) against m. So along m the
   wheel at its start is clear of the solid by gap(m) = m · (c0 − b) − H(m) − w |m · a| − r sqrt(|m|² − (m · a)²),
   and coming down `d` it loses −m · `d` of that for each metre. T(m) = gap(m) / (−m · `d`) is the distance after
   which m no longer separates the two. **The first contact is at the greatest T over all directions with
   −m · `d` > 0, and that direction is its normal** (calc.: two convex solids are apart exactly while some
   direction separates them). T is the same for m and for any positive multiple of m, so no direction is made
   unit during the search. A direction with −m · `d` ≤ 1e-9 is no direction of approach: T is −∞ there, unless
   gap(m) > 0, and then the wheel never meets this solid.
4. **Which directions, with no angle.** A direction is a mixture of the solid's own axes with plain weights. On
   the stretch from Y to a level axis A: m = (1 − t) Y + t A, for t from 0 to 1. On the quarter between Y and two
   level axes A and B: m = (1 − x − y) Y + x A + y B, for x from 0 to 1 and y from 0 to 1 − x.
   - **Along a straight stretch of directions T has one hill and no flat part below its top** (calc.: gap is
     concave in m and −m · `d` is linear and positive, so "T is at least c" says that the concave
     gap − c × (−m · `d`) is at least 0, and a concave quantity cannot be 0 along a piece and positive beside
     it). So a golden-section search of a fixed number of steps finds the top.
   - **On a quarter**: a golden section over x and, for each x it tries, a golden section over y. The best over
     y, taken as a quantity of x, has one hill and no flat part below its top either (calc.: the stretches of
     one x are parallel, the directions with T at least c make a convex set, and two values of x that shared a
     best value c below the top would have a straight stretch between their best points on which T is c
     throughout or higher in between, and the first is ruled out by the point above along the stretch on to
     the top).
   - Every golden section has **24 steps**, with its two ratios written as literals. It tries no end of its
     stretch; Y itself is tried apart. **Of two equal values it keeps the part nearer Y.** That matters where
     T is −∞: with a leaning suspension the directions that do not approach can fill the far part of a stretch,
     and the part nearer Y is the one that leaves them.
   - 24 steps narrow a stretch to 0.00001 of it, a direction to about 0.001°. At a smooth top that leaves the
     length right far below a micrometre. Where the top lies at a kink of T (the wheel's reach has one where m
     is square to the axle) the error is of the first order: some micrometres (calc.: T changes by under a
     metre along a stretch). **Plan 4 claimed under a micrometre throughout, and that claim is withdrawn.** The
     checks ask 0.0005 m and print the largest difference, and the spec quotes that number and not this
     estimate.
   - A box: one of its four upright faces is **reached** when the cylinder, at its start or at its end, goes
     beyond that face's plane (from the reach of point 3 along the face's axis). **A rounded box: when it goes
     beyond the plane of the inner box's face**, which lies in from the solid's face by the radius ρ. Over the
     rounded strip the top is not level and a contact's normal leans toward that face already; with the outer
     plane a leaning wheel whose lowest point is over the strip would be answered by Y alone, as if the top ran
     on level. Its length would then be wrong by up to ρ × the tangent of the wheel's lean toward that face
     (0.14 mm at half a degree, the review's figure; 2.2 mm at 5° for the Round, calc.), and its normal by as
     much as the rounding turns there. Searched: Y itself; for each reached face, the stretch from Y to its axis;
     for each two reached faces that share a corner, the quarter between them. (A contact's normal can lean
     toward a face only where the wheel reaches beyond the level part of the top on that side, and toward two
     only at their corner.) A wheel over the middle of a pavement costs one direction; a wheel at a kerb one
     search of 24; a wheel at a corner one of 24 × 24 more.
   - A solid given by its corners: all four quarters, always.

   The greatest T found is the solid's answer.
5. **The answer.** With T and its direction m: the wheel's centre at the contact is c = c0 + T `d`;
   s_sw = T − r; n = m / |m|; p is the wheel's point furthest against m,
   c − w sgn(m · a) a − r (m − (m · a) a) / |m − (m · a) a|, with sgn(0) = 0, and with the last part left out
   where m lies along a. No contact when T > rest + r. T ≤ 0 is a sweep that starts in touch (7.2, step 5).
6. **Of several solids** the least s_sw answers. Equal lengths are decided by the contact's own numbers: the
   greater n · (−`d`), then the lesser component of n and then of p, in the order x, y, z. Never by a collider's
   handle, and never by the order the tree gave.
7. **The arithmetic.** Everything above is worked in f64 from the state's f32 values, and s_sw, n and p are
   rounded to f32 at the end: a difference like gap(m), between two reaches of hundreds of metres for a solid of
   that size, keeps in f32 only some hundredths of a millimetre. **Nothing is taken to be of unit length because
   an f32 said so**: a rotation's four numbers are divided by their own length, in f64, before a solid's axes are
   worked out from them, and `d` and `a` are divided by theirs. An f32 direction is off unit length by up to a
   part in ten million, and where m lies along the axle that is enough to put |m|² − (m · a)² below 0, so that
   its root is no number (the fifth review's second risk). Besides, every radicand is taken as not less than 0
   before its root (1 − a_i² in point 1, |m|² − (m · a)² in point 3), and in point 5 the part of the wheel's
   point along m − (m · a) a is left out where that vector is shorter than 1e-12 |m|. K0-9 (iv) asks the poses
   where this matters, with a turn worked out in f32. Only sums, products, quotients and square roots
   are used, never a fused multiply-add, and every loop has a fixed count. Each of those gives the same bits on
   every platform, so rule 3 is kept with nothing added to `fmath` (2.1, last row). K0-12 searches the program's
   text for the functions rule 3 forbids, since nothing else would.

What G is not: it is not exact for a solid that is not convex (a raised area must come as convex solids, section
10); it knows three shapes; and its claim to be right is, until `r2-finder-<n>.out`, this plan's calculation and
nothing more. K0-9 checks it against closed forms, K0-10 at corners, K0-11 on two shapes that are not boxes and on
the rounded strip, P5 across joints, K0-5 on a flat top and K0-7 in a drive; K0-10 and K0-11 also far from the
origin.

### 7.3 W2 and W2n

- **W2**: where the sweep answers, m is −`d` (the suspension's own axis): the lift alone. Step 7 does nothing.
- **W2n**: where the sweep answers, m is n, with step 7.

### 7.4 W3, as plan 3 wrote it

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
  seen: at most one tick's travel into it, under 6 mm at the 0.35 m/s a face can hold (calc.; the first build
  gave 6.1 mm at 15° and 3 km/h and 12.1 mm at 10° and 8 km/h, `FINDINGS.md:118`). But the cap does
  not make that a rule. The choice of holding is made from v0, the speed before the library's update, and the
  impulse is sized from v1, the speed after it, and the library's drive, brake and friction lie between the two.
  So an impulse can reach its cap and leave speed into the face, and the overlap then grows on, until the speed
  is gone or the next tick's v0 is too large for the face to hold. The program records for every tick whether
  the impulse was at its cap and the speed into the face left after it (6.3). F2 and F4 are the marks, and the
  spec gives the measured largest overlap and the count of capped ticks, not the 6 mm.
- **It cannot add energy.** The step adds the tick's gravity to the body's velocity once (2.9), and an impulse
  and that addition can be taken in either order. So an impulse given before the step acts as one given on the
  velocity with gravity counted. On that velocity the body's speed into the face is v1, and an impulse J with
  0 ≤ J ≤ −v1 / w changes the energy of motion by J × (v1 + J × w / 2), which is never above zero. A wheel that is
  not approaching gets none (F5).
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

**What W3 does with a wheel that lies along a face, by calculation** (it is F7's case, and the reason W4 exists;
it is derived here from W3's own rule, so that it holds whatever a run shows). A sweep from above sees a kerb
only where the wheel already overlaps it in plan, and its first contact is where the rim's arc beyond the
face's plane is lowest. A held wheel keeps its overlap, since nothing pushes it out. As the car straightens
along the kerb, the part of the rim beyond the face's plane runs back toward the wheel's lowest point. When it
reaches it, the first contact from above is the wheel's bottom on the kerb's top, with an upright normal: u = 1,
which is above U, so W3 calls it an edge and lifts the wheel by the kerb's whole height in one tick, however thin
the overlap is. The normal of the first contact from above is the measure of a face only while the wheel does
not overlap it.

### 7.4b W4: a face told by where the wheel is

Where the sweep answers for a wheel and its ray gave a length too, let c_r = `hp` + `d` × s_ray be the wheel's
centre at its ray's length: the wheel as it stands. Then:

- **ℓ = s_ray − s_sw**: how far the standing wheel would have to rise along its suspension to be clear of the
  raised ground. s_sw is the candidate's own finder's (7.2, step 2).
- **The faces looked at**: every upright face of every raised box or rounded box near the wheel that the
  standing wheel is more than EPS inside. Those are the solids of the tree's answer (7.2b, point 1) whose own
  first contact, by the arithmetic of 7.2b, is shorter than s_ray − EPS. Each such face has a level outward
  direction N, one of the solid's own ±X and ±Z.
- **e_N, the way out along N**: how far the standing wheel must move along N to be clear of that face, the kerb
  taken as running on without end along it. In the terms of 7.2b it is the least, over the stretch
  m = (1 − t) Y + t N, of (H(m) + the wheel's reach against m − m · (c_r − b)) / (m · N), found by one golden
  section of 24 steps as in 7.2b, point 4 (the quantity has one valley and no flat part above its bottom, by
  the calculation there turned round). It depends on that face's plane and on the solid's top, and on nothing
  else of the solid. p_N is the wheel's point furthest against the direction the search ended on, with the
  wheel at c_r (the formula of 7.2b, point 5).
- **A way out** is a face looked at for which both of these hold:
  - (a) **the slope**: e_N < K × ℓ, with K = U / sqrt(1 − U²) = 0.3145 (U = 0.30, the constant of 7.4, and no
    other);
  - (b) **it is exposed**: with the hard point moved by (e_N + EPS) × N and nothing else changed, the first
    contact of 7.2b from that place is none, or is no shorter than s_ray − EPS. That first contact is the whole
    of 7.2b: its point 1 is asked anew for the moved wheel's box, and the answer is taken over every solid the
    tree then gives. So the wheel, moved out that far, is clear of all the raised ground and not only of the
    one solid.
- **At least one way out: a face.** e is the least e_N among the ways out, and N_e and p_e are that face's N and
  p_N. Equal values are decided by the lesser component of N and then of p_N, in the order x, y, z. The wheel
  takes its ray's answer, so it is not lifted. After the library's update (step 8), w is the effective inverse
  mass of 7.4 at p_e along N_e, and v1 the body's velocity at p_e along N_e with the tick's gravity counted
  (N_e is level, so gravity adds nothing; it is written as in 7.4 so that the two are one formula). If v1 < 0
  the body gets J = min(−v1 / w, cap × DT) along N_e at p_e.
- **No way out: an edge**, as W2n.

There is no choice from the speed, no turned normal and no giving way: a face stops being a face when the wheel
has gone far enough into it, and by nothing else. A wheel whose ray gave no length is an edge. A solid given by
its corners has no face that is looked at. The reading of a face is one function of the wheel's pose and the
raised ground (6.1); it is 7.2b's arithmetic throughout, under either finder, and only ℓ takes the candidate's
own sweep.

Why it is built so, each reason from geometry, from the engine or from the driver, and none from a run:

- **It is W3's own constant, said for a wheel that may overlap.** For a wheel that does not yet overlap a face,
  the slope of the first contact's normal is the ratio of the two ways out: u / sqrt(1 − u²) = e / ℓ (calc., for
  an upright face and a wheel turned ψ toward it: with β the angle of the rim's touching point below the wheel's
  forward point, both are sin ψ × tan β at the first touch). So at a first touch "e < K × ℓ" and "u < U" are the
  same statement, with the same reason for U: the capped suspension cannot carry the standing load along a
  normal steeper than that. W4 adds no constant.
- **Once the wheel overlaps, the ways out still say where it is, and the normal does not** (7.4, last
  paragraph). A tyre 3 mm into a face plane, lying along it, is 3 mm from being clear sideways and the kerb's
  whole height from being clear upward: e / ℓ = 0.025. That is a face by any driver's account (2.6), and by the
  normal it is a flat top.
- **It holds everything W3 holds.** For the same wheel and face, e / ℓ is never above the slope of the first
  contact's normal (calc.: e / ℓ = sin ψ × tan((β + β_h) / 2), with β_h the angle at which the rim is at the
  kerb's height and β ≥ β_h). So where W4 says edge, u is at least U, and the suspension can carry the contact
  it is given: the turned normal of W3 is not needed.
- **Speed alone does not make a step of a wall.** W3 lifts a wheel when the impulse the face would need is above
  the cap: a wheel a millimetre into a face is then on the pavement the next tick because it was fast. Under W4
  a capped impulse leaves speed into the face, the overlap grows by it, and the wheel becomes an edge when it
  has in fact gone that far in. The choice then needs the pose alone, where W3's needs the pose, the velocity
  before the library's update and the cap.
- **No pushing out, and no energy added**: as 7.4. The impulse only takes away speed into the face.
- **A face inside the ground is no way out: that is what (b) is for.** A kerb comes as pieces (section 10), and
  a cut puts faces inside the raised ground that no wheel can leave by. Plan 4 took the answering solid's four
  faces as they came. A wheel square before a kerb, with 5 mm of its tyre over a joint along its path, was then
  5 mm from clear of that piece and was held as at a face, while the same wheel before the same kerb in one
  piece was an edge (the fourth review's first disagreement; calc.: ℓ = 0.0498 m, K × ℓ = 0.0157 m, e = 0.0498 m
  for the one box and 0.005 m for the piece). What tells a joint from a kerb's face is the ground itself:
  beyond a face the wheel is free, beyond a joint it is in the next piece. (b) asks exactly that, of the ground
  and not of a list. Data that named a kerb's inner faces would be another way; there is none before T-2234,
  and a rule that needs none cannot be wrong about it.
- **The EPS in (b)** is the design's one length for "clear" (7.2, step 3), used in the same sense. Moved by e_N
  alone the wheel would touch the face's plane, and whether a sweep then found the kerb would be rounding's
  choice: for a wheel that lies along a face, the sweep's length changes by the kerb's whole height over no
  distance at all.

**What (b) promises, and no more.** (i) A face counts only if the wheel, moved out, is clear of all the raised
ground by EPS. (ii) e_N is the same for every piece whose face lies in one plane under one top, so a face cut
across its length gives one value. (iii) Two cuttings of one ground can therefore differ only where a joint's own
plane passes both tests: the wheel is more than EPS inside the piece beyond the joint, and yet, moved out of
that piece square to the joint by less than K × ℓ + EPS, it needs a lift of no more than EPS to be clear of
everything. In a convex ground cut by planes, every piece under the same top, beyond a joint lies the next
piece, so that happens in two ways only (calc., for an upright wheel):

- **A joint that runs along a face, close behind it.** Past the joint lies a strip, and past the strip the
  road. The strip must be thinner than EPS + (x0 − x_e) × the sine of the angle between the wheel's heading and
  the face (2.3): 0.009 m for a 12 cm kerb met square, about EPS for a wheel that lies along it. The two tests
  together allow it for no strip of 0.016 m or more, at any height: the piece behind the strip is looked at
  only where its way out is longer than (x0 − x_e) × that sine, test (a) wants it shorter than K × the kerb's
  height, and the two meet at a height of about 0.033 m, where both are 0.0105 m. e is then short by the
  strip's thickness.
- **A joint that meets a face at a slant.** Moving out square to such a joint is partly moving out of the face.
  By my arithmetic that needs a slant of more than about 15° from square for kerbs up to 0.15 m; the push then
  takes the joint's direction and not the face's, over a band of overlap a few millimetres wide.

The spec asks the world's builder for neither (section 8): no joint runs along a face of the same ground nearer
than 0.02 m to it, and a joint that meets a face meets it square. A cutting of today's right-angled district
into boxes does both (2.8). **A slanted joint is checked by nothing here**: P6 and P7 cut square, and the 15° is
a calculation no run has seen. K0-13 checks the arithmetic against closed forms; P6 checks 2,000 poses over
four cuttings each, front strips of 0.02 m among them, with a control that (b) is what makes them agree; P7
drives over cut kerbs.

**What it costs, said before any run.** Where the raised ground is not convex, (b) can refuse a real face. In an
**inside corner** a wheel that overlaps both faces has no way out along either, since beyond each the other
still holds it: it is an edge, and is lifted as W2n lifts. At an **outside corner** the nearer way out is taken,
and the push is along that face and not along the corner's own normal. Below about 0.1° of heading the point
p_e runs from the rim's forward point at the kerb's height toward the lowest point of the tyre's side, as the
touched stretch of rim grows toward the whole chord (calc.: the search's step against the stretch's own
sharpness). And the work: in a tick in which a sweep answers for a wheel, four searches of 24 steps for each
solid the wheel stands in, and one more first contact for each face that passes (a). All four are stated in the
spec (section 8); none is measured as a mark.

By calculation (to be read against the recorded F runs, and stated as limits in the spec with their measured
numbers):

- A 12 cm kerb met below about 23° begins as a face (sin φ < K / tan β_h = 0.393); above, it is an edge from the
  first tick, as under W3.
- A face becomes an edge when the overlap e reaches K × ℓ: 0.038 m below about 8.7°, where ℓ is then the kerb's
  whole height; 0.037 m at 10°; 0.026 m at 15°; 0.010 m at 20°. **Until then the tyre is drawn that far into
  the kerb.**
- The face takes 0.36 m/s a tick from the speed into it (cap × DT × w). A wheel reaches the change only if it
  comes faster than the face can take in the distance it has: roughly above 46 km/h at 5°, 23 at 10°, 13 at 15°
  and 5 at 20° (calc., with no steering and no turning of the car counted). Below that it is held: a kerb turns
  a slow wheel that meets it at a shallow angle, and lets a fast one up, which is the sense of the research's
  note that kerbs do not stop an errant vehicle (`borders.md:160`).
- **At the change the wheel is asked its whole lift in one tick**: 0.12 m below 8.7° (the library clamps it at
  the bump travel, and 437 J a wheel are then not paid, 2.3), 0.118 m at 10°, 0.084 m at 15°, 0.032 m at 20°.
  This is W4's weak place and the plan says so: no mark bounds it, as none bounded W3's giving way in plan 3.
  The recorded F runs print the lift asked at the change, the two ways out and the speed left by the tick
  before (6.3), and the energy round it; the spec gives them as a limit. A rule that lifts such a wheel
  gradually would be a new option, and comes only through a QUESTION.md.
- A wheel pushed straight sideways into a face, and a wheel steered into one at rest: held while e < K × ℓ,
  like any other; what the two recorded runs give is stated as it is.

### 7.5 What a wheel tells the fault engine

Two facts for each wheel, each tick, worked out from this tick's sweep and own ray before the library runs, **the
same way under every rule, and in every tick**: also in a tick that is given back to today's lines (7.2, steps 4
and 5). What answers for the suspension does not change what the wheel touches.

- **Edge**: the wheel touches a border's edge or face. True exactly when the sweep answers for the wheel by step 3
  of 7.2. With it: the border's identity from the mark of the solid the sweep hit (its source and its number,
  section 8), the upward part u of the contact's normal, and the body's speed at the contact along the normal.
  Under W3 and W4 also: whether the contact was a face, whether it held, and the face's impulse; under W4 the two
  ways out.
- **Standing**: the wheel stands on raised ground. True when the wheel's own ray hit a raised collider within its
  reach. With it: the border's identity from that collider's mark.

A wheel climbing an edge has the first and not the second; a wheel on a pavement has the second and not the first;
a wheel rolling off has the first again. A wheel held at a face has the first and not the second. A wheel on a
low pavement that touches a higher one has both, for two borders.

What the facts are not:

- **Not events.** A fact holds for one tick and needs no memory. That a touch began, that it ended, how far the
  car drove mounted: that is judging, and it needs the tick before. It is the fault engine's, kept in the fault
  engine's state, which the snapshot holds and the restore checks, as its touch memory is today
  (`judge.rs:174-175`, `:267-270`, `:543-560`). The spec's second criterion asks T-2243 for the tests: a run
  resumed during a touch raises no second fault, a distance driven mounted goes on from where it was, a reset
  clears both.
- **Not the library's `ground_object`.** After a tick that used plates it names a plate of a set that no longer
  exists, and the snapshot holds that value (controller `:236-251`). The library itself reads it only inside the
  update that set it, in three places (2.1: controller `:553`, `:566`, `:609`), so a restored run goes on the
  same; SA2 restores right after such a tick, for every rule that uses plates (6.4). The spec forbids reading
  it; nothing reads it today (2.1).
- **Not a collider's handle.** A border is named by the number its colliders carry, the same on every piece of one
  border, so that how a border is cut into solids cannot change what is judged (P3, P4, P5, P6, P7).

### 7.6 The constants

They are the design's own and go into the spec with these reasons: EPS 0.005 m, used twice in step 3 of 7.2 and,
under W4, once more in the same sense (7.4b); its price is the limits of section 8 that carry x_e, and under
finder G it is far above the sweep's rounding, which K0-9 and P5 measure. U 0.30 (7.4), and K, which is U said
as a slope and not a second constant (7.4b). The least upward part of a normal that counts as a hit, 0.02 (step 2
of 7.2). The plate's sizes (a detail of the method, K0-4). The mark's layout (section 8). Finder G's two
numbers, 24 steps to a golden section and 1e-9 as the least rate of approach (7.2b), which are sizes of the
arithmetic and not of the car. None was changed after the first build but by addition: section 14. This round
adds no constant of the design. The two allowances of EN's bound, and the 0.02 m a joint keeps from a face it
runs along, are a mark's numbers and a request to the world's builder; the wheel's arithmetic uses neither.

## 8. The spec's outline

Written only if section 5 gives a choice, and then for the chosen candidate: its finder and its rule. Sections as
the template writes them (`project-tracker/packages/core/src/specs.ts:124-139`) and as `SPEC-sim-vehicles.md`
fills them:

- **Goal**: a kerb is felt at its edge, held at its face and not missed when narrow, the same in every replay.
- **Scope.** In: the wheels of the player's sedan, driven forward and standing upright, against raised ground
  with upright faces; what each wheel tells the fault engine; the mark a raised solid carries. Out: the
  traffic's vehicles (boxes, section 4, point 7); a vehicle other than the sedan on raised ground, until the
  marks were run with it; a kerb whose face is sloped or rounded, and a dropped kerb's ramp, until the marks
  were run on them (2.8); a reversing wheel and a rear wheel as the first to meet a kerb (13.4); damage; the
  borders' kinds and heights as data; the height of an exercise's kerb as data; the judging and its memory;
  slopes; sounds and screens (named in section 12).
- **Design**: the chosen finder and rule as section 7 gives them, with their constants and their reasons; why
  the library's cast is not the finder, with K0-9's table (or, if L was chosen, what this plan got wrong); the
  plate as a stand-in and what the design does about each thing it does not carry (section 3), the friction's
  place and the order inside a tick among them; the roles of 7.1; the mark; the tyre's width becomes a value the
  physics reads (the live file says "drawing only" at `driving-simulator/data/vehicles/sedan.toml:47`; a twin
  tyre's width is the pair's, which SPEC-sim-vehicles' file must then give: named, not decided); the facts of 7.5
  and what they are not; the limits, each with its measured number; the alternatives of section 3 with the
  reasons; the research's claims as measured.
- **The mark** (part of the Design). Role and identity are written on the collider itself, in the 128 bits of its
  `user_data`, so that they are in the state, the hash and the snapshot (2.1). A collision group would say
  raised or not, and could not say which border; no collider of the game uses either today (2.1). The layout:
  bits 0 to 7, the role (0 none, as every collider has today; 1 raised ground); bits 8 to 15, where the border
  comes from (1 the world's network, 2 the exercise); bits 16 to 47, the border's number within that source;
  every other bit zero. One border has one number, on every solid that stands for it. Until T-2234 gives the
  borders identities of their own, a network border's number is its area's index in the network's list of areas,
  and the one kerb an exercise can have is number 0. The numbers are fixed by the world and the exercise, which
  a snapshot and a replay already name, so they are the same in every run. A raised solid is a box, a rounded
  box or a convex solid given by its corners; the world's builder gives the mark to no other shape. If the rule
  is W4, it also cuts a raised ground so that no joint runs along a face of that ground nearer than 0.02 m to
  it, and a joint that meets a face meets it square (7.4b), and it refuses a raised ground it cannot cut so
  (criterion 1).
- **Limits the spec states, each with its number from the rerun**:
  - a rigid wheel is harder than a tyre (no source for the difference: the research found thin evidence,
    `borders.md:337-350`);
  - **which kerbs the sedan mounts**, from rest and at 3 and 5 km/h, as the rerun's recorded runs give them
    under the chosen candidate. Plan 3 wrote that the sedan mounts a 12 cm kerb only with a run-up; the first
    build's runs from rest mounted 8 and 12 cm under every rule (`FINDINGS.md:116`, `:129-137`), so that
    sentence is withdrawn and the spec states what the rerun gives, whichever way it falls;
  - above the bump travel the wheel is drawn sunk; what the energy does then, by 2.9's calculation and as the
    recorded energy 1.5 m past the face gives it;
  - above 60 × x_e m/s (53 km/h at 12 cm) a kerb met square can be mounted in one tick with no tick of edge
    contact between;
  - a wheel's first answer at an edge can come up to one tick late, and what its spring then holds was not paid
    by the car's motion: up to V_1 of 6.4 a wheel, with the measured largest;
  - where the library's cap cuts the force along a leaning normal, the spring stores what was not paid (2.9):
    with EN's measured rises and the ticks in which a wheel was capped;
  - **the energy was judged while the body touched nothing**: from the first contact of the body's own collider
    in a run no mark read the energy (2.9; 6.5, point 12). The spec gives, for the chosen candidate, each run in
    which the body struck, the tick, and the largest rise recorded after it, and claims nothing about it;
  - **above 70 km/h the engine sweeps the car's box against the fixed solids in every tick**, the kerbs among
    them, and sets the car's pose back where the box would strike one (2.9, step 6). That is today's engine and
    no rule of this design, and the study has no run of it: its fastest run is at 62 km/h, where the sweep would
    need the car to turn at 0.77 rad/s (calc.), and the program prints for every run how often it ran. What it
    costs among a district's solids is in no cost mark here (they run at 10 and 30 km/h and on the district's
    drive); the spec says so, and T-2242's cost marks on the built code are where a run above 70 km/h belongs;
  - a strip of height h above EPS and depth d has an answer in every phase below 60 × (2 x_e + d) m/s, for a
    strip met square on a level road at a steady speed; a rise of 5 mm or less has no edge and is taken by the
    ray as a step, as today;
  - a face, under the chosen rule: the limits of 7.4 or of 7.4b by calculation, each beside its measured number
    from F1, F7 and the recorded F runs (where a face begins, how fast a wheel it holds, how far the tyre is
    drawn into the kerb, the lift asked at once when it stops being a face); not seen while its normal is within
    about a degree of level, which lets the rim's tip about a millimetre into a kerb met at under 1.4° (calc.);
    no friction along a face; a wheel carried straight sideways, or steered into a face at rest, as the recorded
    runs show;
  - **if the rule is W4**: a face counts only where the wheel, moved out of it, is clear of all raised ground;
    in an inside corner of raised ground no face is found and the wheel is lifted as at an edge; at an outside
    corner the push is along the nearer face; a joint that runs along a face less than 0.016 m behind it, or
    meets one at a slant of more than about 15°, can change the way out, so the world's builder makes neither
    and refuses a cutting that has one (criterion 1), and a slanted joint is checked by no run (calc., 7.4b); below about 0.1° of heading the push's
    point runs along the tyre's side (7.4b);
  - an overlap with a face is never pushed out: the measured largest, in F1, F7 and the recorded F runs, with
    the count of ticks in which the face's impulse was at its cap and the speed into the face left then, and
    every tick in which a held face became an edge with its line of 6.3. A face's impulse at its cap leaves
    speed into the face, and the overlap then grows until the face gives way or becomes an edge: the marks hold
    that at the speeds and angles they were run at, and at any other the spec has the calculation of 7.4 or
    7.4b and no measurement;
  - on a flat surface, raised or not, a wheel is its ray: the shoulder of a wheel that leans with the body is not
    felt (0.009 m with two wheels on a 12 cm pavement, as K0-5 prints it);
  - in a tick in which a sweep answers, the tyre's friction and the damper's speed are taken at the library's
    point and before the suspension's impulse is moved: at a 12 cm kerb's first touch a rolling or braking force
    acts 0.12 m from its true line, and a side force 0.451 m from the true contact, which is 0.25 m from where
    the library's own construction would put it for that contact (calc., 2.3; `FINDINGS.md:229-230`), and the
    tyre's half width is no lever;
  - a tick in which a wheel's ray meets a body that can move, dynamic or kinematic (a knocked cone, a traffic
    vehicle), is today's tick: no sweep is used in it for any wheel, and the facts are still given;
  - the finder: right for convex solids of three shapes, to the numbers of K0-9 to K0-11, the largest
    difference printed there and not this plan's estimate; every face is as its solid is; a raised area that is
    not convex must come as convex solids;
  - measured on upright kerbs only, and for the sedan only: U, the behaviour marks and the measured cost are the
    sedan's on boxes.
- **Acceptance criteria**: three, one per filed task (one task may track one criterion only, section 9). Each
  criterion's first line ends with its task's id as a comment; continuation lines are indented two spaces:
  1. **The wheels meet raised ground** `<!-- T-2242 -->`: raised ground is built from the network by one
     construction: the same network gives the same solids, in the same order, with the same marks, and each
     border keeps one number on all its solids. Until the border data of T-2234 says otherwise that is the
     pavements and the blocks at 0.12 m, and painted medians and the training ground stay flat (2.6). The flat
     district and the raised district are two worlds with two fingerprints, and a snapshot or replay of one is
     refused on the other. **A restored state whose raised solids are not the ones its world builds is
     refused: their count, order, shapes, places and marks.** Today's restore checks none of that (2.1), so
     this is new work and not a line to tick (evidence: `crates/sim-core/tests/world.rs`). Every wheel of the
     sedan meets raised ground by the chosen finder and rule, and the marks of
     `project/reviews/T-2241/measurements/README-2.md` hold on the built code: the finder's checks (K0-5, K0-7,
     K0-9 to K0-11, and P5 with its seeded cases drawn across the joints and the corners of the built solids);
     if the rule is W4, its checks K0-13 and P6; the behaviour marks, T1 to T3, P1 to P4, P7, and MG1 and MG2
     (evidence: a new `crates/sim-core/tests/kerb.rs`). **If the rule is W4, the two rules for a cutting are
     enforced where the world is built, not only asked**: among the solids of one border, no joint runs along a
     face of that raised ground nearer than 0.02 m to it, and a joint that meets a face meets it square; a
     raised ground the builder cannot cut so is refused, as a raised collider of a shape the finder does not
     know is (7.2b, point 2), and the restore's check of raised solids holds a restored state to the same
     (evidence: in `crates/sim-core/tests/world.rs`, a test that reads every pair of touching solids of one
     border in the built district for both rules, and a test that hands the builder a cutting that breaks each
     rule and reads the refusal). W4's promise about pieces reaches as far as those two rules and P6's cuts: an
     inside corner and a slanted joint get no promise from it, and stay stated limits. The cost marks C1, C2, C3 and C7 hold on the built
     code, measured in the same form: the command, the machine, the toolchain, the date and the load beside
     each run (evidence: the measurement's outputs, kept as this task keeps its own). Two runs over a kerb are
     equal tick by tick, and a run resumed from a snapshot taken on a kerb, right after a tick in which a wheel
     took a sweep's answer, equals the unbroken run (evidence: `two_runs_over_a_kerb_are_equal` and
     `a_run_resumed_on_a_kerb_equals_the_continuous_run` in `crates/sim-core/tests/determinism.rs`, in the form
     of its `:79-87` and `:123-141`). A world with no raised ground steps bit for bit as before (evidence: the
     compare of `project/reviews/T-2151/baseline/README.md`). Each wheel's two facts are in what the tick gives
     the fault engine, and nothing reads the library's cached ground object. **The wheel's contact calls no
     float function that rule 3 forbids**, and no fused multiply-add. Rule 3 has no lint and names the review
     as its keeper (`docs/driving-simulator/system-model.md:95-96`), so the evidence is of two kinds: a named
     test of the delivery that searches the module's text as K0-12 does (for example
     `the_wheel_contact_calls_no_platform_float_function`), and the review of T-2242, which reads the wheel's
     arithmetic for it.
  2. **Kerbs are judged from the wheels** `<!-- T-2243 -->`: "Touched the kerb" from a wheel's edge fact on any
     kerb, "Mounted the pavement" from a wheel's standing fact, with the distance driven so. A wheel stopped
     square against a kerb, and a wheel that scrapes along one, is a touch and not a mount. What the judging
     remembers between ticks is in the fault engine's state: a run resumed from a snapshot taken during a touch
     or while mounted raises no second fault and continues the distance, a reset clears both, and a restored
     memory that does not fit the world is refused (evidence: the fault engine's tests and a recorded drive).
  3. **An exercise's kerb is raised ground too** `<!-- T-2185 -->`: the kerb of a parking exercise gets a height
     as data of the exercise, with its source and grade; a kerb with no height stays paint, as today. A kerb
     with a height is one solid, built at a fixed place in the exercise's order of obstacles, with the mark of
     raised ground, the exercise as its source and its own number. A restored state whose kerb solid is not
     the one its exercise builds, in shape, place or mark, is refused. A wheel driven onto the kerb lifts the
     car, and a wheel laid along it is held and not lifted, the same in a replay (evidence:
     `crates/sim-core/tests/exercise.rs`).
- **Performance notes**: the measured cost per tick of the chosen candidate, and of the others beside it, in C1,
  C2, C3 and C7 and in the Street. Each number stands with its command, its machine (the processor's model and
  count and the system's version, as the runner's head prints them), its toolchain, its date
  (`system-model.md:170-174`) and the load beside the run; and the snapshot's size. The cost model, with no
  promise it does not measure. For each wheel of the player's combination: one walk of the tree that holds every
  collider of the world, and a test of the filter at each leaf the walk reaches. Under finder G those are the
  leaves whose boxes meet the swept wheel's box (the ground's box whenever the wheel is within reach of the
  ground; a traffic vehicle's or an obstacle's box when it is that near); under finder L a cast's walk can
  stop short of a leaf once it has a nearer hit (2.1). Then one first contact for every raised solid among
  those leaves (C4 gives the cost of each; C6 gives it for a wheel over a top, at a face, at a corner and on a
  solid that is not a box); then one ray when the sweep hit. In a tick in which a sweep answers also: a ray for
  every wheel, the plates and their tree, and the library's update (C3, C6); and under W4, for each such wheel,
  four searches of 24 steps for each solid it stands in and one more first contact for each face that passes
  the slope's test (C6). No first contact is worked out against a traffic vehicle, but the walk is longer in a
  world with more colliders, and C7 gives what that costs in the district with its traffic. Two kinds of
  evidence, kept apart wherever a number is given: measured, the sedan's four wheels; calculated from C6's
  parts and not measured, twenty wheels, the most a combination has. The honest limits above.
- **Authorization notes**, in the form of `SPEC-sim-vehicles.md:784-795`: one player, one machine, no account and
  no personal data. Nothing a client sends selects the wheel's rule, the finder or a kerb's height: all are the
  build's and the world's data, so a device setting cannot change what is judged (`system-model.md:130-138`). A
  snapshot is input from outside: the design adds no state of the wheel's own, but it adds meaning to fixed
  colliders (raised or not, which border), and of the fixed colliders today's restore checks only that each
  parked traffic vehicle's is there (2.1). So the restore must refuse a state whose raised solids are not what
  its world and its exercise build (criteria 1 and 3), and the fault engine's new memory is checked as its
  touch memory is (criterion 2). The finder reads a raised solid's shape: a state that carried a raised
  collider of a shape the finder does not know is refused by the same check, not met with a panic.
- **Boundaries note**, in the form of `SPEC-sim-vehicles.md:797-822`. Owns: the wheel's contact, the finder and
  the two facts, in sim-core's `vehicle/` (the one module with a directory,
  `docs/driving-simulator/modules.md:137-139`), and the mark's layout. Consumes: the physics world's colliders
  through the library's query pipeline (the tree's answer for a box, a ray), with the mark and the shape on the
  collider; nothing of the road network's types and nothing of the exercise's. Raised ground reaches the wheel
  only as colliders. The world's builder makes them from the network's areas
  (`driving-simulator/crates/road-network/src/lib.rs:233-249`) in a fixed order: that builder is T-2242's, and
  the border data it will read is T-2234's. The exercise makes its kerb's solid where it makes its other
  obstacles (`driving-simulator/crates/sim-core/src/exercise.rs:250-276`): that is T-2185's. Gives: the two
  facts, through the tick, to the fault engine, which owns every memory of them. What another implementation
  must provide: for a wheel's pose, shape and reach, at most one contact (a length along the suspension, a unit
  normal, a point, the surface's identity), the same bits in every run and on every platform, with no state or
  with state in the snapshot, under the cost marks and right to the finder's checks; the two facts; and the
  mark. Data that would migrate: none of the wheel's; the world's data gains raised or flat under its
  fingerprint, and an exercise's kerb gains a height (section 10). Blast radius: `Vehicle::update`, the world's
  builder, the exercise's obstacles, the restore's checks, what the tick gives the fault engine. Decisions that
  fixed the seam: none recorded; the choice is this spec's, reviewed as T-2241.
- **Verification**: the measurements' folder, both builds' files; the tests each criterion names; the recorded
  drives of section 11.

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

What `track check --no-git` is expected to show after a build that wrote the spec; the builder reports whatever
it shows:

- `spec.page` for SPEC-sim-kerbs: a draft whose work is in a milestone and which no capability page lists
  (`check.ts:284-304`). T-2185 is in milestone sim-slice (`project/tasks/T-2185.md:10`).
- `spec.stale` for it: the status block under the title is written by the commands of steps 3 to 5, none of which
  the builder runs, and the builder does not write it by hand (`check.ts:271`; `specs.ts:342-361`).
- Not expected: `spec.untracked`, `spec.unknown`, `spec.duplicate` (`check.ts:266-269`), and `spec.draft-work`
  (`:279`; it will appear if T-2242 starts while the spec is a draft: the reason for step 5).
- This list is what the code read here gives; a new delivery task can leave other tool-written blocks behind the
  registry, and such a line is reported too, not explained away. After the first build the check showed no error
  and one warning of this task's, `area.paths` (`QUESTION.md:78`).

## 10. What the design needs from work not yet done, and what is not its to settle

- **Borders as data (T-2234).** The design needs, for each raised area: that it is raised, its height and its
  outline, as convex solids (a mesh's inner edges would give leaning normals on a flat top; K0-5's check is
  repeated on T-2242's colliders), cut as 7.4b asks if the rule is W4 (no joint along a face nearer than 0.02 m
  to it, and a joint square to the face it meets; the world's builder refuses a cutting that breaks either,
  section 8, criterion 1); the same identity on every piece of
  one border (7.5; P3 to P7 measure that a joint changes nothing); for a face that is not upright (battered
  kerbs, `borders.md:133`; splays and rounded edges, `:130`, `:163`; droppers, `:132`), a solid with that
  shape, one of the three the finder knows (7.2b), which the finder takes as it is. K0-11 checks the finder on
  two such shapes; **how a wheel behaves on them is not measured here**, and the behaviour marks are run on
  them when T-2234's data and T-2242's builder give them (2.8). Raised ground that is not convex as a whole
  (a pavement round an inside corner) meets W4's stated limit there (7.4b); whether that matters in a district
  is seen when T-2242 builds one.
- **Raised or flat under the fingerprint (T-2234 designs it, T-2242 builds it; a condition of section 11's
  way).** Today an area has a kind and a polygon and nothing else, and the fingerprint is a hash of the network's
  bytes (2.6). Before T-2242 keeps a flat world for the recorded drives, whether an area is raised, and how high,
  must be data that the fingerprint covers, with the pack's format version raised as its comment asks
  (`pack.rs:10-12`), so that the flat district and the raised district are two worlds a snapshot can tell apart
  (rule 5, `system-model.md:108-122`). Where that data sits is T-2234's design. Criterion 1 holds the check, and
  **the order of the work is the coordinator's step 6 of section 9**: T-2242 names only this task as what it
  waits on, and this design cannot give it that data.
- **What T-2242 may assume until T-2234 decides.** Raised: the areas of kind pavement and block, by the 0.12 m
  they are drawn at, with an upright face at the area's edge and no dropped kerbs. Flat: medians, which are
  painted carriageway and drawn as asphalt, and the training ground (2.6). T-2242's first item also names
  islands (`project/tasks/T-2242.md:61`); the network has no such kind today, so there is none to raise. A stated
  limit of that build. A border's number, until T-2234 gives it one: its area's index in the network's list
  (section 8). Streets meet at right angles today (`project/tasks/T-2234.md:59`), so every block has outside
  corners: K0-10's case is the district's everyday case.
- **The drawn kerb stone.** The game draws a stone 0.13 m high and 0.18 m wide along a pavement's edge, 0.01 m
  above the pavement, from its own arithmetic and not from the network (2.6). With the physics' edge at 0.12 m a
  wheel on the stone is drawn 0.01 m into it. Either the stone is drawn at the pavement's height, or the border's
  data gives the stone as a solid of its own at 0.13 m: the design takes every solid as it is and works with both.
  Which, is T-2234's (the border's height as data) and T-2242's (what is built and drawn). Named, not decided.
- **An exercise's kerb (T-2185).** Today it is a rectangle and a distance: no height, no solid, no identity, and
  its type refuses any other field (2.6). The design needs three things of it, and criterion 3 asks T-2185 for
  them. A height, as data of the exercise, with its source and grade as every number has
  (`system-model.md:139-149`). One solid with the mark of section 8, built at a fixed place in the exercise's
  order of obstacles (`exercise.rs:250-276`). And a restore that refuses a kerb solid or mark that is not the
  exercise's. Raised or flat is then the exercise's own data: a kerb with no height stays paint. The height's
  value is not this design's: the research's common upstand is 0.12 m (`borders.md:131`); named, not decided.
  Rule 6 meets this too. Three recorded drives use the exercise with a kerb, two of them among the baseline's 27
  (`project/reviews/T-2151/baseline/drives.tsv:22-23`; `baseline/added-T-2202/drives.tsv:4`), and
  `parallel-faults` drives onto the kerb (2.6): its path changes once that kerb is a step. Whether those drives
  keep a kerb with no height or are recorded again is T-2185's question and, where a drive must change, the
  owner's: the same question as section 11's for the district.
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
  own (section 4, point 8). T-2203 has made such vehicles possible to describe (2.5) and ships none. No task for
  it is filed here; it is named in the handoff.
- **Damage after a hard strike**: the owner's open decision (`city-plan.md:191-193`). Assumed: none, as today. If
  damage is wanted, the facts of 7.5 already carry what a rule would read (the wheel, the speed along the normal,
  the impulse, the kerb), and the damaged state would be new state in the vehicle, with the snapshot and the
  checks that follow. If not, nothing is added.
- **Countries' heights and which borders a street has**: data, T-2234. **Which country's test is first**: D-0164.
- **No live spec changes.** The tyre's width for twin tyres is named in section 8 for SPEC-sim-vehicles' owner.
- **T-2203 and T-2242 touch the same function.** T-2203 is done and changed the module (2.5); T-2242 builds on
  what stands when it starts, and runs the marks on that: on the live module's wheels as a list, where this
  task's program is written for the copy's four.

## 11. Recorded drives

This task changes no drive. For the 27 of `project/reviews/T-2151/baseline/` (rule 6, `system-model.md:123-129`;
`project/reviews/T-2151/baseline/README.md:3-5`): every candidate adds nothing where nothing is raised (7.2,
step 4), and FL1 to FL4 measure it; the baseline compare itself is T-2242's evidence, on the built code.

`district-kerb` drifts until the car's right side is over the kerb and expects only `left_carriageway`
(`driving-simulator/data/scenarios/district-kerb.toml:1`, `:14`). With raised pavements its right wheels meet a
face at a shallow angle, so its path is expected to change under any rule but W1; which rules change it is a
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
  carries (live mod.rs `:374` on); a tyre held at a face is drawn up to the overlap of 7.4 or 7.4b into the kerb,
  which the spec gives as a limit with its measured size; the fault lines "Touched the kerb" and "Mounted the
  pavement" with their colour (T-2243's second item).
- **Hears**: nothing yet. A strike, a scrub and a drop would hang on the facts of 7.5 and the fault engine's
  memory of them; sound is the whole city's work (`project/tasks/T-2116.md:3`). The spec names the facts; no task
  for the sound is filed here.
- **Sets**: nothing. The wheel's rule, the finder and a kerb's height are not settings: a setting that changed
  them would change what the simulation computes, which rule 7 forbids for a device setting
  (`system-model.md:130-138`). A display aid (for instance the distance to the kerb in a parking view) would be a
  display setting of a later task and is not designed here.

## 13. The build (the rerun)

**This plan replaces plans 3, 4 and 5 for the builder.** Plans 4 and 5 were never built; nothing of either is to
be taken from memory or from its file.

### 13.1 Order of work

1. Take the task up again as the builders' rules say; log this plan's review verdict before the first edit. The
   first build's handoff and its log lines stay as they are.
2. Read this plan whole; then `README.md:695-946` (what the first build defined and found), `FINDINGS.md`,
   `run.sh` and `pack-copy.py`. Nothing of the first build is edited at any step below, and neither of its two
   scripts is run (6.1).
3. Write `pack-copy-2.py` (the verifier of 6.1, step 1) and `run-2.sh` (from `run.sh`: new output names, the
   new program's name, the modes of 6.1, the new verifier in place of `pack-copy.py verify`, and a `check` that
   writes no manifest and no archive). Run `run-2.sh check <copy>`. A failure is a QUESTION.md.
4. Write `README-2.md` from section 6, with 2.2, 2.3, 2.7, 2.9, section 5, section 7 and **section 14 whole**,
   and with K0-12's list of names as checked against the standard library's pages. Copy it to
   `README-2.as-written-before-any-run.md` with the time from `date -u`. Nothing of the rerun has compiled yet.
5. Write `kerb_rerun.rs`: the two finders behind one function (7.2, step 2), the five rules, W4's reading of a
   face as a function of its own (7.4b), the checks and marks of 6.4; the design's part between its two markers
   (6.1). Keep the program as run beside each run whose program differed (6.1 says in which form).
6. `run-2.sh build <copy>`, then **`run-2.sh finder <copy>` before anything else runs**. Read it by section 5,
   in the order it prints: K0-12, then K0-14, then the finders' checks. K0-12 and K0-14 are the program's own.
   **While K0-14 fails, K0-10 and K0-11 are read for no finder**: the reference is looked at as an instrument,
   at most two repairs, every output kept; if it still fails, or if more than 2 in 100 of K0-10's or K0-11's
   poses stay uncertified (6.4), that is a QUESTION.md, and stop. L's failures of a finder's check are results.
   A failure of G, of W4's reading, or of a check's own side is looked for in the program, at most two repairs
   for one check, every output kept. If G still fails a finder's check: QUESTION.md, and stop. If W4 still
   fails K0-13 or P6 with a finder: that candidate is out, and the rerun goes on.
7. `run-2.sh marks <copy>`, `run-2.sh ticks <copy>`, then `run-2.sh cost <copy>` when no other build is seen
   running. The program's own checks are handled as section 5 says. IC3d stands at the head of the `marks`
   output with the other instrument checks, and IC3e is read over the runs 6.4 names: while either fails after
   its repairs, every energy mark is void (section 5), which is a QUESTION.md.
8. Run `repeat-check.py` (6.1). A difference of class A, or a twin of class B or C that differs, is handled as
   6.1 says.
9. Make `results-table-2.md` by script: one column for each of the ten candidates, the column of 6.5 point 4, and
   `not reached` where a run did not arrive. Add the results to README-2.md under a dated heading. Write
   `FINDINGS-2.md`: every expectation the runs refuted; what K0-14 gave, part by part; K0-9's table and the
   largest differences of K0-10 and K0-11, at each place, with the poses judged, at a threshold and not
   certified, and every pose printed with a finder's witnesses; what K0-13, P6 and P7 gave; what the repeat
   check showed, by class; whether 2.7 held; what IC3d and IC3e gave, with the largest remainder outside a
   contact, the largest gyroscopic turn, and the rise IC3d's blow printed after the body's contact; for EN,
   the verdict by E − W beside what E alone and the three other readings would give wherever they differ, the
   greatest and the least W of each run, the ticks with a clamped or a capped wheel at each run's largest
   rise, **and for every run and candidate with a contact of the body: its first tick, how many ticks EN read
   before it, and the largest rise of E − W after it, with whether that is above B**; whether the energy 1.5 m
   past the face behaved as 2.9 calculates.
10. Apply section 5's rule. A row that says QUESTION.md ends the build there: the question, the results table and
    every output are in place, no spec is written, **and nothing further is run**. Before the new question is
    written the first build's `QUESTION.md` is kept as a copy beside it, `QUESTION-1.md`, unless the lane's rules
    say otherwise.
11. Only with a choice: `track specs new sim-kerbs …` (section 1), then the spec by section 8, with the measured
    numbers, each cost with its machine, toolchain, date and load.
12. Copy the rerun's outputs into the folder by script, by the table of 6.1, with `<copy>`, `<repository>` and
    `<home>` for the machine's paths; the script stops if a copied file holds the machine's name. Write
    `ABOUT-THIS-COPY-2.md`: the copy's identity line and that it is the first build's copy, checked again by the
    new verifier, with what that verifier checks; bytes and sha256 of every file of the rerun, those kept in
    the copy alone among them; the changed lines of the written `mod.rs`; the folder's size after the rerun.
13. T-2241's records: `docs.tech` not-needed with the reason; items 1 to 3 ticked where true; item 4 is the lane's.
14. `track check --no-git` (section 9 says what it may show), the lint on the spec's sentences if a spec was
    written, the handoff, review.

### 13.2 Files

Created by the rerun, all under the builder's ownership. In `project/reviews/T-2241/measurements/`: `README-2.md`,
`README-2.as-written-before-any-run.md`, `run-2.sh`, `pack-copy-2.py`, `kerb_rerun.rs` and the differences of its
earlier forms, `repeat-check.py`, `repeat-check.out`, `results-table-2.md` (and its script if it is not the first
build's), `FINDINGS-2.md`, `ABOUT-THIS-COPY-2.md`, and every `r2-check-<n>.out`, `r2-build-<n>.out`,
`r2-finder-<n>.out`, `r2-marks-L-<n>.out`, `r2-marks-G-<n>.out` and `r2-cost-<n>.out`. Only with a choice:
`project/specs/SPEC-sim-kerbs.md` and its delivery task (by the one command). Changed through `track` only:
T-2241's task file and work log. In the scratch directory only: the copy's written `mod.rs`, the program's copy,
the build folder, the raw outputs, the traces, the earlier forms of the program, QUESTION.md and its kept copy.

**Not touched**, whatever happens: the first build's 31 files in the folder (`QUESTION.md:102-137`), among them
`README.md`, `FINDINGS.md`, `results-table.md`, `kerb_spike.rs` and its as-run forms, `run.sh`, `pack-copy.py`,
the manifest, the archive and every output; and in the copy `mod.rs.as-copied`, `IDENTITY`, `kerb_spike.rs`,
and `marks-2.out` and `exact-1.out`, which the first build kept there.

Sizes: the folder holds 2.8 MB. The rerun's files in the folder are expected to come to about 1.1 MB (two marks
outputs of some 250 kB each, the program of some 250 kB, the two READMEs, the rest small; calc. from the first
build's sizes at `QUESTION.md:86-97`), so about 3.9 MB against the line of 5 MB, with no file above 500 kB.

Tests, failing first: this task builds no code of the game, so its tests are the marks, written before the
program, with the candidates and control runs that fail them. Documentation: the spec is the product; no page
changes (`docs.tech` not-needed).

### 13.3 Module boundaries

The task crosses none: it writes a spec and evidence. The design keeps the wheel's contact and its finder inside
sim-core's vehicle module, makes the world's builder the only reader of the network's areas, and gives the fault
engine facts through the tick, as the body's contacts reach it today (`<copy>/crates/sim-core/src/lib.rs:406-424`).
It adds no module. Finder G would be some two hundred lines in `vehicle/`, and W4's reading of a face some
hundred more (calc. from 7.2b and 7.4b); if the delivery finds them larger than the module's guide allows beside
what is there, where they sit is the delivery's plan, inside the same layer: they read the physics world's
colliders and nothing above them.

### 13.4 Left out, and why

- The 27 drives through the baseline tool with a candidate on: it needs sim-server and the pack, and belongs to
  the built code (T-2242). FL1 to FL4 measure the same property inside sim-core.
- A new copy of the game: 2.5.
- A guard collider per wheel, and the simulation's own controller: section 3. Either comes back only through a
  QUESTION.md.
- The cast against a cut box, another query of the library, a rule that lifts a wheel gradually out of a face:
  3.1 and 7.4b. Each comes back only through a QUESTION.md.
- Data that names a kerb's inner faces, in place of W4's test of the ground: there is no such data before
  T-2234 (7.4b).
- Raised ground that is not convex as a whole, inside corners among it: W4's stated limit, checked by no mark
  (7.4b). P6 and P7 cut convex kerbs.
- A kerb cut by a joint that meets a face at a slant: P6 and P7 cut square, the world's builder cuts square
  and refuses a cutting that is not (section 8, criterion 1), and what a slant does is a calculation (7.4b).
  It is checked when T-2234's borders give a kerb that cannot be cut square; until then such a kerb is
  refused, not built on a promise nobody measured.
- Trucks and trailers on the course: no such vehicle exists in the copy, and the live tree ships none (2.2). The
  spec is scoped to the sedan.
- The behaviour marks on a splayed, battered or rounded kerb and on a dropper's ramp: 2.8. The finder is checked
  on two such shapes (K0-11); the wheel's behaviour on them waits for T-2234's data.
- A reversing wheel at a kerb, and a rear wheel as the first to meet one: every marked run drives forward, front
  wheel first. The rules are written per wheel with no front or rear in them, and U is no less than the rear
  wheel's ratio (7.4); the limit is stated in the spec's scope.
- The friction's impulses moved to the swept contact (section 3): stated as a limit with its size.
- The library's response to a moving body kept inside a tick with plates. A plate could carry a body only by
  being attached to it, and attaching writes into the real set of bodies
  (`rapier3d-0.36.1/src/geometry/collider_set.rs:169-182`, `:202-224`), which is state. So such a tick is given
  back whole (7.2, step 5).
- Tyre softness, damage: sections 8 and 10.

### 13.5 What the builder must not decide

A candidate's rule or constant, finder G's among them (the directions searched and how a quarter is laid out, the
24 steps, which part an equal pair keeps, the order of equal answers); W4's faces, its two tests and its order of
equal ways out; the mark's layout; a mark, its number, its reading or its meaning; the reading of the energy,
what is taken out of it (W) and the two allowances of its bound; the reference of K0-10 and K0-11: its method,
its tests (a) to (d) with their tolerances, and which poses it judges (its arithmetic is repaired as a fault of
the program is, section 5; what it is asked is not); the classes of the repeat check and what each asks; what
stands between the
program's two markers; whether a failed check of the program is the check's fault; whether a run that did not
arrive counts; the choice, beyond section 5's table; **a run after a QUESTION.md**; a change to any file of the
first build, or a run of its runner or its verifier; the mapping of criteria to tasks; whether to sync, build or
set the spec live (never); a write to another task; a page; a dependency or a pin; refreshing or replacing the
copy; leaving a last run's output out of the folder; anything of section 10. Each of these is a QUESTION.md.

### 13.6 The handoff

Verified names every run of the rerun by its file, with its exit code, its machine and toolchain lines and its
load, and lists every check and mark that failed, every mark that was not reached and every mark that was void,
for every candidate; the finder's checks for L and for G apart, and W4's checks with each finder; what K0-14
gave, and for K0-10 and K0-11 how many poses judged, stood at a threshold or were not certified; what IC3d and
IC3e gave; what the
repeat check showed, by class, and whether the toolchain's lines were the same; every expectation the runs
refuted; and every mark not shown to tell candidates apart. It says which files are in the folder and
which in the copy alone, with their sha256. Skipped names: item 4 (the lane's review); the coordinator's seven
steps of section 9, with steps 6 and 7 said in words (T-2242 must not start its district part before raised or
flat is world data, which is T-2234's; T-2185's kerb half needs T-2242); the `spec.page` and `spec.stale`
warnings and who clears them; that T-2242 runs the marks again on the live code, the cost marks included, and on
the live module's wheels, which T-2203 changed after the copy was made; that no vehicle but the sedan and no
kerb but an upright one is covered, that the sedan was driven forward only, and that the cost of twenty wheels
is a calculation; that rule 3 is kept by a search of the program's text and by the review, not by a lint; any
head line that printed `unknown`. After the plan's review the build waits for the coordinator (HOLD-BUILD).

### 13.7 What the rerun costs, and why it is not smaller

The first build took 100 minutes. The rerun writes less harness (the fixtures, the generator, the runner and the
table exist) and more arithmetic: finder G with its corners (7.2b), W4 with its test of the ground (7.4b), the
checks with closed forms and with the reference and its certificates (K0-9 to K0-11, K0-13, K0-14), the seeded
cuttings (P6), the energy's reading and bound, F7 and the phases, a verifier and the repeat check's classes. Its
runs are seconds: the first build's marks took 4 seconds and its costs 13 (`QUESTION.md:75`); with ten candidates
and the new checks I expect under a minute for the modes `marks`, `ticks` and `cost` each, and under three
minutes for the mode `finder`, most of it the reference (calc.: for a pose and an asking, twelve edges with three
searches of 64 × 64 values of one formula each, some 150,000 values; three askings a pose over the 2,000 poses
of K0-10 and K0-11 and one over K0-14's 1,800 or so; so about 1.2 × 10⁹ values).

It is not smaller for three reasons. Every mark runs again, not only the changed ones: that is what makes the
rerun a comparison and not a patch. Finder L stays in, with all five rules: it is the control that shows, by the
repeat check, that the rerun measures what the first build measured. And W3 stays in unchanged beside W4: it is
the city plan's option, and whether it fails F7 is the rerun's to show, not this plan's to assume.

What round 5 added, and why each is the least that answers its review point: K0-13 and P6 are checks with no
car, some thousands of calls of one function; P7 is five drives of runs that exist; IC3c is one car left alone
for 240 ticks; K0-12 is a search of a text; the verifier is a script of a few dozen lines. None adds a
manoeuvre a driver would name.

What round 6 added, the same way: the reference is one formula, two searches and four tests in place of the
sampled points, and K0-14 asks it some 1,800 poses with no car; IC3d is three landings of 120 ticks and one
blow of 180, the least that puts the body's own contact under the reading with and without the wheels at work;
IC3e, the gyroscopic figure and the flag of the engine's sweep against tunnelling are read from records the runs
make anyway, one call of the library each a tick; K0-9's part (iv) is sixteen poses.
Again none is a manoeuvre a driver would name: a car set down on a box is an instrument's fixture.

What was cut to keep it small: no new copy (2.5); no traces in the repository (6.1); no behaviour marks on kerbs
that are not upright (2.8); no new manoeuvre but F7's three runs, which plan 3 already declared, the eight
phases of one existing run and P7's cut kerbs under existing runs; no mark for the two recorded cases a driver
cannot produce (6.4); no mark on raised ground that is not convex (13.4).

## 14. What changed after the first results

The first build's results were seen before plans 4 and 5 and before this plan were written. So every mark, rule
and constant that moved or is new since plan 3 is listed here, with what the first build gave for it and why the
change is not fitted to that result. The list covers three rounds: what plan 4 changed, what plan 5 changed after
plan 4's review, and what this plan changed after plan 5's. Plans 4 and 5 were never built, so **no run has seen
anything that any of the three rounds added**; "round 4", "round 5" and "round 6" below say only when a change
was written. **Whatever this section does not list is unchanged from
plan 3**: its manoeuvre, its reading, its pass mark and its number. Plan 3's results stay as they were run
(`marks-1.out`, `cost-1.out`, the three `ticks` outputs, `results-table.md`), and the rerun's outputs are new
files named `r2-…` (6.1). "The diagnostic" is the builder's exploration after the results, which nobody reviewed;
a number of it is given only so that the reader can see what was known, never as a reason.

### 14.1 The table

| # | What | In plan 3 | What the first build gave | In this plan | Why this is not fitted to that result |
|---|---|---|---|---|---|
| 1 | How the first contact is found | The library's cast, the only way | K0-7 failed for every option: 1.95° to 4.41° at the edge (mark 1°), 0.027 to 0.106 along the rim at the face (mark 0.02) (`marks-1.out:41-57`). P5 failed: 0.086 m (mark 0.0005) | Two finders, compared: L, the same cast unchanged, and G, arithmetic of the game's own (3.1, 7.2b). Round 4. Round 5 changed three things inside G, before any run of it: a quarter is searched along parallel stretches, an equal pair keeps the part nearer Y, and a rounded box's face is reached at its inner plane. Round 6 changed nothing in what G searches: its arithmetic takes no direction to be of unit length because an f32 said so, and takes no root of a number below 0 (7.2b, point 7) | The reason is in the library's lines and in my own arithmetic on four printed poses (2.7), not in which option then passed. L is not dropped: it runs again, unchanged, under the same checks. G was written from mathematics, has been run by nobody, and is judged by checks whose other side shares no line with it. Round 5's three changes come from mathematics too (7.2b, point 4) and from the review's reading of the rounded box. Round 6's is the fifth review's second risk: where plan 5's arithmetic had an answer it moves none, and where it had no number it now has one, which K0-9's part (iv) reads |
| 2 | K0-5, K0-7, P5 | K0-5 and K0-7: a failure is a QUESTION.md at once. P5: a gate | K0-5 passed (0 ticks; 0.0091 m on the Row, `marks-1.out:30-33`). K0-7 and P5 failed, above | The same three checks, with the same text and the same numbers, now read for each finder: a finder that fails one is out (section 5). Round 4 | With one finder a failure had to end the build, and it did. With two, these checks are what tells the finders apart. No tolerance moved |
| 3 | K0-9, K0-10, K0-11 | Not there | Not run. (The diagnostic counted the cast's errors by size against the builder's reference, `cast-1.out`) | Three checks of a finder against closed forms and a reference (6.4), run first. Round 4. Round 5 added to them: κ = 0.97 and 0.99 at the reach's end; a place 800 m out on both axes; a closed form on the Round's rounded strip, and a hundred of its poses drawn over that strip. **Round 6**: the other side of K0-10 and K0-11 is no longer sampled points but the reference of item 21; a pose judges a finder only where the reference's answer is certified and the pose is not at a threshold of existence (a wheel 0.0005 m greater and one 0.0005 m less must agree on a contact or none); a leaned wheel's axle is said to stay square to the suspension's line; K0-9 has a part (iv), the axle along a face, and asks of every pose that the finder's numbers are finite; where a finder and the reference part, the finder's two witnesses are printed. **The tolerances a finder is held to are unchanged: 0.0005 m and 1°** | They answer what I could not establish (2.7): how often the cast is off, whether an arithmetic is right at a kerb's ends, and whether it is a box's only. Their tolerances are plan 3's own, set before any run: 0.0005 m (P5) and 1° (K0-7). The reference at corners is new because the builder's was wrong there (2.7). Round 5's additions are where the review found the checks thin; each can only fail a finder. Round 6's come from the fifth review and from arithmetic, and no run has seen either finder under them: the sampled points could not meet their own check (item 21). The threshold's rule is the mark's own tolerance applied to "a contact or none": the reference decides that to a nanometre, and a finder right to 0.0005 m cannot. It takes poses out for both finders alike and is fixed before either has run; its count is printed. The axle square to the line is what every wheel of the simulation has (copy mod.rs `:111-116`), and plan 5 did not say it. Part (iv) is the fifth review's second risk made a check: it can only fail a finder |
| 4 | How a tick's energy is read (6.3; IC3, EN, F4) | Not said | The builder read the pose and the velocity a tick starts with. EN then failed for every option: W3 by 621 J on E2 at 12 cm (`marks-1.out:320`; `QUESTION.md:30`) | **E − W** (2.9). E is the product of the two velocities that meet at a tick's pose, each taken from the two poses the engine reports at the ends of its stretch; W is the work of the body's own contacts, measured as the step's remainder, and it is taken out. Round 4 had the mean of the two stored velocities; round 5 the product of the two stored velocities; neither was run. Round 6 takes the velocities from the poses, takes W out, and **lets a mark read the result only up to the tick before the body's first contact in the run**; after it the figures are printed and decide nothing | E's change over a tick is the trapezium's work of whatever moved the body, by algebra on the reported poses and with no model of the engine's step (2.9, fact 1). Round 4's mean carries a term of its own, which plan 4 bounded wrongly (the fourth review's second disagreement). Round 5 derived its product from an order of the step that is not the engine's where the body has a contact (the fifth review's first disagreement; worker.rs `:611-637`, `:682-692`, `:710-728`, `:964-975`; `ticks2-1.out:1998`, `:2003`), and EN's runs have such ticks (`energy-1.out:31`, `:59`, `:73`, `:77`, `:91`). The stretch a mark reads ends at the body's first contact because every bound of 6.4 is derived for a travel made by the update's pushes and by gravity alone; from a contact of the body on, part of the travel is made by the contact's solving, and the wheels' forces then work over it with no bound this plan could derive (2.9, section 17). That holds whatever a candidate does, and it is the same for every candidate. **What I knew when I chose it**: in the first build the body struck in five of EN's runs: under W1 in E5 at 45° and 15 km/h (tick 49, first touch at 4), under W2n and W3 in E1 at 12 cm (tick 57, first touch at 27), and in F1 under W2n (tick 77) and W3 (tick 58, first touch at 50) (`energy-1.out:31`, `:59`, `:77`, `:73`, `:91`); with the reference in place of the library's cast the same five, at ticks 49, 59, 59, 78 and 57 (`:105`, `:133`, `:151`, `:147`, `:165`). So the stretch is shorter in those five runs and in no other of the first build's thirty-six under either cast. In each of the diagnostic's three readings W2n and W3 stood below B there over the whole run (120.5 J at the most against 218 J, 89.7 J at the most against 229 J; `energy-1.out:60`, `:78`, `:74`, `:92`), and a greatest value over fewer ticks is not greater; W1 and W2 stood above B in both runs of E1, where no body touched anything (`energy-1.out:21-24`, `:39-42`). So on those numbers the shorter stretch moves no rule's verdict on EN as a whole. For the one run of W1 I cannot tell: the printed greatest value does not say at which tick it fell. The diagnostic's third reading, "the speed halfway through each tick" (`energy-1.out:20`, `:94`), gave at most 77 J for W2n and W3 and at least 331 J for W1 and W2. The derivation uses none of these numbers. IC3b, IC3c, IC3d and IC3e check the reading on cases with no kerb, and can fail it. E alone and the three older readings are printed beside it, and FINDINGS-2.md says where a verdict would differ. Neither the reading from the poses nor E − W has been run by anybody |
| 5 | IC3b, IC3c | Not there | Not run | IC3b, a falling car: the energy of 6.3 constant, the start-velocity reading falling 19.4 J a tick (round 4; round 5 prints the mean reading beside them). IC3c, a car let go 0.06 m above its rest: the energy never rising, and 216 J lower in the end (round 5). Round 6: both read the energy of item 4; their runs, marks and numbers are as round 5 wrote them, and the body touches nothing in either, so W holds nothing there but the gyroscopic turn's work, hundredths of a joule at the most (2.9; IC3e, item 22, checks that the remainder is nothing else) | Each guards item 4 with a case whose answer is arithmetic. IC3c is there because a fall cannot tell the mean from the product (they differ by a constant in a fall) and a spring can. Neither can show the reading in a contact of the body, which is why round 6 adds IC3d (item 22) |
| 6 | EN's bound | At most 100 J | As item 4. In the diagnostic's third reading: at most 77 J for W2n and W3; 331 J or more for W1 and W2 (`energy-1.out:22-166`) | B = 10 J, and V_1 + 10 J for each wheel that has met the kerb: from 90 J (E5 at 2 km/h) to 738 J (E2 at 12 cm) at first touch (6.4). Round 4 had 90 J and V_1 a wheel; round 5 replaced the 90 J, which stood for the mean reading's own term, by two named allowances of 10 J, gave a rear wheel its V_1 also where it is not expected to arrive, and named the formula as the bound where the table and the program differ. **Round 6 moved no number of B.** B is compared with E − W over the stretch before the body's first contact (item 4); it has, by name, no term for the body's own contacts, since EN reads no tick in or after one; and its second allowance no longer names a term of the turning, which the reading no longer has | Plan 3's 100 J was reasoned at walking pace only. V_1 is derived from the step: a first answer up to one tick late. The two tens are allowances and are said to be: they stand above 2.9's calculated remainders (5.8 J and 2.1 J a wheel) and the instrument checks' 1 J. **On the diagnostic's numbers the bound decides nothing for the mark as a whole**: in its third reading every run of W2n and W3 is under 78 J, below the least B of any run (90 J), and W1 and W2 are at 724 J and more in the two E1 runs (`energy-1.out:22`, `:24`, `:40`, `:42`), where B cannot pass 368 J even with all four wheels at the kerb (6.4). So 100 J, plan 4's B and this B give each rule the same verdict on EN. Run by run I cannot tell for E2, E5 at 15 km/h and F1: there B grows as wheels arrive, and the printed maxima do not say at which tick they fell. B is narrower than 100 J in one run, E5 at 2 km/h (90 J); the first build's values there, in its own reading, were 46 and 49 J for W2n and W3 and 496 to 574 J for W1 and W2 (`marks-1.out:183`, `:185`, `:229`, `:231`, `:275`, `:277`), so 90 and 100 part them alike. **All of that compares bounds in the diagnostic's reading and over whole runs.** In the five runs where a body struck, EN now reads a shorter stretch (item 4); a greatest value over fewer ticks is not greater, so on those numbers no run that stood under a bound comes to stand over it. B itself was moved by nothing in round 6 |
| 7 | EN's runs, and the ticks it reads | E1, E2, E5, F1; every tick from first touch on | As above | The same runs, and E2 at 12 cm in eight phases (round 4). Round 6: each run is read from first touch up to the tick before the body's first contact, and printed after it (item 4); a run whose body strikes before a wheel touches is `not reached` | The stretch: item 4. The phases: B is derived for the worst place of a tick's boundary. One phase can pass by where the tick happens to fall; the 77 J above is one phase. The added runs can only fail a candidate, never pass one |
| 8 | F7 | Three runs at 2°, recorded only, with no mark | Under W3 with the library's cast the right front wheel was lifted 0.081, 0.091 and 0.120 m at 3, 8 and 15 km/h (`FINDINGS.md`, section 4). In the diagnostic, with the builder's reference in place of the cast: 0, 0 and 0.119 m | A behaviour mark on all three runs: no right wheel's g above 0.03 m, no wheel with the standing fact. Round 4 | The reasons are what a driver must experience and an energy count (6.4, "Why F7"), and both hold whatever any candidate did. The size is F1's, set in plan 3 before any run. All three declared runs are taken, with plan 3's start and length; none is left out, so the mark is not cut to what some option can pass. As written, the mark fails W3 on the diagnostic's numbers; that is why W3 has no changed rule here (item 9) |
| 9 | W4 | Not there | Not run. (W3, in the diagnostic: lifted 0.119 m at 2° and 15 km/h) | A fifth rule: a face told by the two ways out (7.4b). **W3 is unchanged and stays in the comparison.** Round 4. Round 5 changed which faces count: every face of every solid the wheel stands in is looked at, and one counts only if the wheel, moved out of it, is clear of all raised ground | W4 is not W3 with a number moved until F7 passes. Its test is W3's own constant U said as a slope (K = U / sqrt(1 − U²)), which at a first touch is the same statement as W3's (calc., 7.4b); it adds no constant; and its reason is geometry: the first contact's normal stops describing a wheel once that wheel overlaps the face. Round 5's change is geometry as well: a joint between two pieces is no way out, shown by the review with a calculated pose and by no run. Its known weak places are written down before any run (7.4b) and are not hidden behind a missing mark: the recorded runs print them |
| 10 | K0-13, P6 | Not there | Not run | W4's checks, with no car: closed forms for the two ways out, and 2,000 seeded poses over four cuttings each. A candidate with W4 that fails one is out (section 5). Round 5 | They ask whether W4 reads the same kerb the same way over four cuttings by square planes, which is the fourth review's first disagreement; a slanted joint is refused where the world is built (section 8, criterion 1; round 6) and checked by nothing (7.4b). The closed forms are geometry; P6's tolerances are P5's, plan 3's own; its thresholds are declared here; and its control must show that the new test is what makes the cuttings agree. Each can only put W4 out |
| 11 | P7 | Not there | Not run. (P3 and P4, the nearest: failed with the library's cast, `marks-1.out:571-641`) | A gate for every candidate: E2, F1 and F7 at 15 km/h over kerbs cut along and across the path, each against the one box. Round 5 | A cut must change no drive under any rule. The tolerances are P3's and P4's, set in plan 3 before any run; the joint of part (i) is the review's pose made a drive. It can only fail a candidate |
| 12 | K0-12 | Not there | Not run | A search of the program's own text for the float functions rule 3 forbids, with a control. Round 5 | Rule 3 has no lint (`system-model.md:95-96`), and plan 4 claimed the rule kept on its own word. A search of a text has no result to be fitted to |
| 13 | The rule that decides (section 5) | Four options; the first that passes all; K0-5 or K0-7 failing is a QUESTION.md at once | No option passed; K0-7 failed; the builder ran a diagnostic before asking | Ten candidates, finder and rule; L before G, then W1, W2, W2n, W3, W4; a finder that fails its checks is out; G failing ends the build before the marks; **after a QUESTION.md nothing is run** (round 4). W4 failing its own checks puts that one candidate out; K0-12 and IC3c are checks of the program; P7 is a gate; a failure of G on K0-5 or K0-7, which are read from a `marks` output, is said to be a QUESTION.md like any other of G's (round 5). K0-14, IC3d and IC3e are checks of the program; the reference judges no finder before K0-14 has passed; EN chooses nothing unless IC3, IC3b, IC3c, IC3d and IC3e have passed (round 6) | The order is still "the simplest that does the job", with the library's own way before the game's and plan 3's four rules before the new one. Nothing in it prefers the candidate I expect. It is fixed here, before the rerun |
| 14 | Runs added to existing checks | SA1, SA2, K0-6, FLc, MG, C1, C7 named four options | Passed for all four (`results-table.md`; none is among the failures at `QUESTION.md:11-17`) | SA1 and SA2 also take F7 at 15 km/h; K0-6, FLc and MG name "every rule but W1"; the cost lines are ten candidates and today's lines; C6 also times a corner and the Splay (round 4). SA2 must hold one restore right after a tick with plates for every rule that uses them; C6 also times W4's reading of a face (round 5) | W4 and G must pass the same gates as the rest. No pass mark moved. The restore after a plate tick is what the first build already did and found equal (`FINDINGS.md:219-220`); it is now asked, not left to where a run's ticks fall |
| 15 | MG1 and MG2, the second control's wording | "Differ at some tick" | Run by the car's recorded pose and velocity, not by the state's hash, and said so (`FINDINGS.md:201-203`) | Written as the first build ran it (6.4). Round 5 | The plan's words are brought to what was run; the run is the same |
| 16 | The recorded F runs | 2°, 10°, 15°, 20° at three speeds, with the ticks a face held and gave way | Printed (`marks-1.out`; `FINDINGS.md`, section 4) | The 2° runs are F7 and keep their recorded lines; the others stay recorded, with the lift asked at the tick a face gave way or became an edge (round 4), and at that tick the two ways out and the speed the tick before left (round 5) | The added lines are W4's weak place (item 9) and W3's giving way, shown and not marked |
| 17 | Constants | EPS 0.005, U 0.30, the floor 0.02, the plates | Used as written | **All four unchanged.** New in round 4: finder G's 24 steps and its least rate of approach 1e-9 (7.2b), which are sizes of an arithmetic and not of the car; K, which is U and not a constant. Round 5 adds no constant of the wheel: EPS is used once more, in its own sense, in W4's test (b); what is asked of the world's builder about joints (none along a face nearer than 0.02 m, and square where one meets a face, 7.4b) is no number of the wheel's arithmetic. Round 6 adds no constant of the wheel either. The two rules about joints are enforced where the world is built (item 23). The reference's sizes (64 steps of a search, 0.00001 m, 1e-9 m, 2 in 100) and the marks of IC3d and IC3e (0.5 J, 10 J, 0.0005 m/s and 0.0005 rad/s) are an instrument's, each with its calculation in 6.4 | Nothing was tuned. G's two numbers are set from the accuracy the checks ask before G has run. Plan 4's claim of a micrometre for that accuracy is withdrawn (7.2b): the checks' printed difference is the figure. Round 6's sizes are set from what is asked of each instrument, 0.0001 m of the reference and the pose's rounding for IC3e, before either has run |
| 18 | "A sweep starts in touch" (7.2, step 5) | A cast's distance of 0 | Counted by K0-4: 0 in every marked run | The same for L; for G a first contact at or before the start. Round 4 | G has no status to read; this is the same event in G's terms |
| 19 | The evidence | One README, one program, outputs `check`, `build`, `marks`, `cost`, traces in the folder | 2.8 MB, traces the largest part (`QUESTION.md:84-97`) | New files beside the old, `r2-…`; the traces stay in the copy with their sha256; the repeat check (round 4). A verifier of the rerun's own, the first build's runner and verifier never run again, and the repeat check by four classes with twins for the lines whose reading or population changed (round 5) | A matter of size and of keeping the first build's files whole. Plan 4's check of the copy could not pass on the copy as it stands, and its repeat check asked for sameness of lines that cannot be the same (the review's third and fourth disagreements). The repeat check can only find a fault |
| 20 | Scope | Kerbs other than upright were "left out" (plan 3, 13.4) | Not run | Said in the scope and the limits; the finder is checked on two such shapes (K0-11) (round 4). The sedan driven forward and upright is said in the scope too (round 5) | The city plan's text (2.8), not a run |
| 21 | The reference of K0-10 and K0-11, and K0-14 | Not there | Not run. (The diagnostic's reference was the builder's, and was wrong at corners, 2.7) | Rounds 4 and 5: sampled points of the wheel and of the solid's edges, with a check of their own at 0.1 mm. **Round 6**: a reference with no sampling: the wheel's distance in closed form; each face's first contact in closed form; each edge's by two searches of a convex quantity and a bisection; a certificate for every answer, (a) to (c) for a contact and (d) for a `none`. And K0-14, its own check, run before any finder is judged: K0-9's closed forms with the fifth review's pose among them, shallow angles down to 0.05°, sixteen phases of two poses, 600 upright poses at a corner against a closed form, and a control (6.4) | The fifth review showed by arithmetic, and by no run, that the sampled reference cannot meet its own check: 0.38 mm late at ψ = 1° and κ = 0.97 (`project/reviews/T-2241/plan-5.answer.json`, the second disagreement; calc. in 6.4). The new one is the mathematics of two convex bodies and shares no search with either finder; the one formula it has in common with G is named, with why it cannot certify an error of G's (6.4). It has been run by nobody. It judges a finder only where its own answer is certified, and it is the same for L and for G |
| 22 | IC3d and IC3e; the Anvil; in the car's record, the turning rate after the gyroscopic turn and whether the engine's sweep against tunnelling ran | Not there | Not run. The first build's trace has a tick in which the pose moved by a velocity the body did not keep (`ticks2-1.out:1998`, `:2003`) | IC3d: three landings on a box with no wheel at work, E − W constant to 0.5 J while W takes what the fall gave; and a blow at 5 km/h on the flat with all four wheels at work, which must show the contact's flag and W taking the car's motion, and which prints, deciding nothing, how far E − W rises after the body's contact; with a control that the runs hold the kind of tick the fifth review named. IC3e: in every run that reads the energy, the step's remainder outside a contact of the body is within rounding, the turning's once the library's own figure for its gyroscopic turn is taken from it. Round 6 | The fifth review asked for the instrument's check in a real contact of the body before EN may choose. Both are cases with no kerb under a wheel; their answers are arithmetic (the fall's energy, the identity of 2.9); each can only void EN and can pass no candidate. IC3e turns "the remainder is the body's contacts" from a reading of the source into a measured fact, and it is what shows, in EN's own runs, that the stretch EN reads holds no push of a contact. Writing it, I found the engine's gyroscopic turn (worker.rs `:293-312`), which neither plan 5 nor the fifth review had: without it IC3e would have failed on a car that rolls and pitches (calc., 6.4). Reading the step to its end, I found its sweep against tunnelling too (substep.rs `:583-611`; ccd_solver.rs `:335-349`): it can set a fast body's pose back in a tick for which no contact is reported. It cannot run at the speeds of the runs that read the energy (2.9, step 6), and its flag is in the record, in IC3e's condition and in the rule for where an energy mark stops, so that this is read from the run and not supposed |
| 23 | W4's two rules for a cutting, in the spec's criteria | Not there | Not run | Round 5: the world's builder was asked for them. Round 6: criterion 1 has them enforced where the world is built, with a test of the built district and a test of the refusal; W4's promise about pieces is said to reach as far as those two rules and P6's cuts (section 8) | The fifth review's first risk: a promise about cut ground is worth what keeps the cuts inside what was checked. It changes no mark and no rule of the wheel; it narrows what the spec may claim |

### 14.2 What the rerun is expected to move, said beforehand

So that a difference is not taken for a discovery afterwards:

- **Under finder L with W1, W2, W2n and W3: nothing but the lines that read the energy** (class B: IC3, EN,
  F4's energy line; items 4 and 6), **and the sums over every run** (class C), whose twins are to repeat the
  first build's figures. Every other line is to print what `marks-1.out` printed; the repeat check lists any
  that does not (6.1).
- **Under finder G: every line that a sweep enters.** By calculation K0-7, P3, P4 and P5 pass with G; that is an
  expectation and the runs decide. W1 under G differs from W1 under L only in its facts, since a ray's car is
  moved by no sweep.
- **The costs**: the lines of G differ from L's by the finder's cost. The diagnostic timed an arithmetic of this
  kind at about half the cast's time for one sweep (`QUESTION.md:46`); G walks the tree besides and searches
  corners, so I expect no more than that it stays within C1 to C7, and say so as an expectation.
- **F7**: W1 fails it at 8 and 15 km/h (its ray crosses the face after 0.105 m, `borders.md:318`; the first
  build gave 0.126 m, `FINDINGS.md:124`), W2 and W2n by lifting, W3 by 7.4's last paragraph; W4 passes if its
  hold works as 7.4b reasons. If W4 fails F7, or anything else, and no other candidate passes, the rerun ends
  with no choice.
- **EN**: under the reading of 6.3 I expect W1 and W2 above B and W2n, W3 and W4 below it; that is the
  diagnostic's picture in another reading and a calculation (2.9), and the runs decide. In the runs where the
  body struck in the first build (W2n and W3 in E1 at 12 cm and in F1, W1 in E5 at 45° and 15 km/h;
  `energy-1.out:59`, `:77`, `:73`, `:91`, `:31`), EN reads the ticks before that contact, some 8 to 45 of them by
  the first build's flag, and prints the rest. What E − W does after the contact no printed figure says, since W
  was never measured, and I expect nothing of it.
- **IC3d, IC3e, K0-14**: I expect each to pass, by the calculations given with them (6.4). None has been run.
  If IC3d or IC3e fails after its repairs the energy marks are void and the rerun ends with a question; if K0-14
  does, the finders are not judged and it ends the same way (section 17).
- **The "Expected to fail" columns** of 6.4 are plan 3's and plan 4's expectations, kept so that a surprise is
  measured against what was expected before any run. What the first build already refuted is listed at
  `FINDINGS.md:107-120`. Where a plan's own text still gave a calculation that the first build had refuted,
  this plan sets the measured figure beside it and says so: the run from rest (2.3), the lean on the Row (7.2,
  step 3; K0-5), the cost of E2's kerb (6.4), the braking run (6.4), and the overlap a held face leaves (7.4).

## 15. Changes since round 3

Round 3 ended with the verdict build. What changed between it and plan 4 was the first build, its question, and
four points the coordinator set for plan 4. This section keeps plan 4's account of that, brought to what this
plan now says. Plan 3's own section of changes since round 2 is not repeated: it is in plan 3, section 14.

### 15.1 The four points, and where each is settled

| The point | What I did | Where |
|---|---|---|
| 1. Is the library's cast really inexact, or is it called wrongly? | Read the call (`kerb_spike.rs:194-210`) against the cylinder's and the query's own lines: it is the call plan 3 asked for. Read what the cast accepts (gjk.rs `:701-854`, the last-chance branch `:751-775` with its return at `:774`, the direction at `:789-790`, the limit at `:849-852`; cast of two `:34-60`, `:65-87`). Checked four ticks of E2 at 12 cm against the closed form by hand (`ticks1-1.out:1-60`), and one tick of F1 (`cast-1.out`). The cast is inexact; the call is right. Not established: the counts by size, the builder's reference at corners, the new arithmetic. Those are K0-9 to K0-11, the rerun's first checks | 2.7; 6.4; 13.1 step 6 |
| 2. How a wheel finds where it first meets a kerb | Two finders are compared, L and G. G settles the four things: no sine or cosine at all, with a search of the program's text since rule 3 has no lint; a kerb's ends by a search over the quarter of directions at a corner, checked against plain points; the solids near a wheel from the engine's tree, with the cost marks run with many solids; and a convex solid's support function in place of a box's arithmetic, because by the city plan and T-2234 a kerb is not always a box | 2.8; 3.1; 7.2b; K0-9 to K0-12, C4 to C7 |
| 3. How a tick's energy is read, and its bound | Plan 4: the pose a tick starts with and the mean of the velocities it starts and ends with, with 90 J and V_1 a wheel as the bound. This plan: the product of the two velocities, derived from the engine's step, with IC3b and IC3c as its checks, and 10 J with V_1 + 10 J a wheel as the bound; plan 3's 100 J had no derivation above walking pace. The energy 1.5 m past the face stays recorded | 2.9; 6.3; 6.4 (IC3b, IC3c, EN) |
| 4. A wheel that lies along a face | A mark, F7, on plan 3's three runs at 2°, of F1's size. W3 is left exactly as written, and by 7.4's last paragraph it is expected to fail F7. A fifth rule, W4, tells a face by the two ways out, and since this round counts a face only where the wheel can leave the raised ground by it. The plan may end with no choice again and says so (section 5) | 2.6; 6.4 (F7, K0-13, P6, P7); 7.4; 7.4b |

Also new since round 3: T-2203 is done, and the rerun measures on the same copy, with the reasons and with what
a new copy would move (2.5); the evidence's sizes and names (6.1, 13.2); the rerun's cost (13.7).

### 15.2 The builder's suggestions that were not adopted as written, and why

The builder's question says of each suggestion that nobody reviewed it. I weighed each as a colleague's opinion.

- **Question 1, way c, "sim-core's own exact arithmetic … passes them all"** (`QUESTION.md:46`, `:49-50`).
  Adopted as a finder to be compared, not as the answer, and not in the form the diagnostic has it:
  - it takes its sine and cosine from the standard library, over an angle (`kerb_spike.rs:644-688`, the golden
    section of `quick_contact`; and the scan by quarter degrees in `first_contact`). The simulation may not
    (rule 3). G uses no angle (7.2b, point 4);
  - it answers a corner with the greatest of four faces' answers (`kerb_spike.rs`, `first_contact`, the loop over
    the two level axes and their signs), which gives a contact where a box has none (2.7). G searches the
    quarter between two faces (7.2b), and K0-10 checks it;
  - it goes through every collider of the world for each wheel (`kerb_spike.rs:773-788`). G asks the tree
    (7.2b, point 1);
  - "passes them all" is the diagnostic's sentence about a program nobody reviewed, run after the results. The
    rerun shows it or does not.
- **Question 1, way b, the cast against a box cut to 0.6 m** (`QUESTION.md:45`; `kerb_spike.rs:737-771`). Not an
  option: 3.1. The library accepts a bound that did not converge at any size, and 0.6 m would be a constant
  with no source but a run.
- **Question 1, way d, another query of the library** (`QUESTION.md:47`). Not an option: 3.1.
- **Question 2, "c, with the mark of 100 J kept"** (`QUESTION.md:62-64`). Reading c, the speed halfway through
  a tick, was plan 4's; this plan takes the product instead, for the reason of 2.9 (fact 3) and not because
  either "still fails W1 and W2". The 100 J is not kept: at 15 km/h a rigid wheel's first answer one tick late
  already holds 354 J a wheel that nothing paid (6.4), so 100 J would be passed or failed by where a tick
  happens to fall. **Reading b, from the tick after the first touch** (`QUESTION.md:61`), is not adopted
  either: it leaves out the one tick the mark is about.
- **Question 3, "a mark"** (`QUESTION.md:66-70`). Adopted for the wheel at 2°, as F7. Not adopted for the wheel
  "pushed straight sideways at 0.5 m/s" (`QUESTION.md:68-69`): no driver can do that to a car, plan 3 named it a
  limit for the spec to state, and it stays one (6.4). And the suggestion stops at a mark; a mark alone would
  leave no candidate that can pass, so the plan adds W4, which the builder did not suggest.
- **"With an exact sweep in place of the library's, W3 fails EN alone. With EN read otherwise as well, W3 passes
  every mark, and no other option does"** (`QUESTION.md:32-33`). Not taken as a result, and nothing in this plan
  stands on it. It was true of the marks plan 3 had; with F7 it is no longer the whole picture, by the
  diagnostic's own table.
- **"The exact sweep is already in the program, as the diagnostic's mode `exact`"** (`QUESTION.md:75-76`). The
  rerun does not take that mode as finder G: G is 7.2b. The builder may reuse what code it likes (6.1).
- **`FINDINGS.md:56`, "upright corners left out"**. Corrected in 2.7: they are answered, and wrongly.
- **Going on after a failed K0-7.** Plan 3 said a failure of K0-7 is a QUESTION.md at once (plan 3, section 5);
  the builder ran a diagnostic first. Its numbers were useful to read and are kept. The rule is now written so
  that it cannot be read two ways: after a QUESTION.md nothing is run (section 5, 13.5).

### 15.3 My own corrections of plan 3, found while writing plan 4

- **Plan 3 never said how the energy is read** (its 6.3 and EN). That is the planner's fault, not the builder's.
- **Plan 3's EN reasoned its 100 J at walking pace and applied it at 15 km/h.**
- **Plan 3 took the library's cast for exact** on the strength of reading its interface (plan 3, 2.1) and not its
  acceptance. K0-7 and P5 were there to catch it, and did.
- **Plan 3 had no mark for the case its own rule is weakest in**, though it recorded the three runs. 7.4's last
  paragraph derives the weakness from W3's rule; it could have been derived in round 3.
- **Plan 3's P5 was a gate of the options though it reads no option**: it asks the finder alone. It is now a
  finder's check.
- **"A sweep still walks … and no cast" for a refused leaf** was said of the cast; with G the same holds for the
  tree's walk (2.1, 7.1).

## 16. Changes since round 4

Plan 4's review ended with the verdict revise (`project/reviews/T-2241/plan-4.answer.json`): four disagreements,
four missing points, seven risks, and sixteen of its fifty-seven checked claims marked as not holding. I read
each against the repository again. **Every one of them holds, and none is refused.** Three are adopted in another
form than the review named, and 16.3 says why. The review cites plan 4 as `project/reviews/T-2241/plan-4.md`.

### 16.1 The disagreements, the missing points and the risks

| The review's point | What I read again | What changed, and where |
|---|---|---|
| **Disagreement 1.** W4 takes a joint between two pieces for a way out (its `plan-4.md:1345`) | Plan 4's 7.4b: "For each upright face of the answering solid". The review's pose by my own arithmetic: ℓ = 0.12 + sqrt(0.32² − 0.20²) − 0.32 = 0.0498 m, K × ℓ = 0.0157 m; the whole block's way out 0.2498 − 0.20 = 0.0498 m, an edge; the piece's inner face 0.105 − 0.100 = 0.005 m, a face. It holds. P5 reads the finder only (6.4), as the review says | 7.4b rewritten: every face of every solid the wheel stands in is looked at, and one counts only if the wheel, moved out of it by e_N + EPS, is clear of all raised ground. New checks K0-13 and P6 (classification, e, N_e and p_e, which are the impulse's inputs, over four cuttings and both orders of insertion) and a new gate P7 (the drives); section 5 says what a failure does |
| **Disagreement 2.** EN's bound does not follow from its derivation (its `plan-4.md:398`, `:983`) | The step again (rigid_body.rs `:1451-1459`; `rigid_body_components.rs:872-877`, `:1037-1048`). The trapezium rule over the kerb's curve of 2.3: +4.3 J on the first tick at 15 km/h on 12 cm (the review: about 4.26). The rear axle's lever: 1.62 m (copy mod.rs `:407-411`), which gives 2 × 237 × 1.62 / 2,873 = 0.267 rad/s and 25.7 J. F6's own text: the tyre's friction and the body's contacts are under no cap. It holds, on all three counts | The reading is changed, not the budget stretched: the product of the two velocities has no step term for any impulse (2.9). What is left is listed with its size: the kerb's curve, a damper at a reversal, the clamp, the cap, the first answer. B is 10 J and V_1 + 10 J a wheel, the two tens named as allowances (6.4, 6.5 point 11). IC3c joins IC3b. The other two readings are printed |
| **Disagreement 3.** The copy's checks cannot run as written (its `plan-4.md:640`) | `pack-copy.py:28`, `:147-156` (`:153`): one extra file allowed, `kerb_spike.rs`. `run.sh:68`: the plain hash takes every file under `crates` and `data`. The copy holds `kerb_spike.rs` and a written `mod.rs` today. It holds. Besides: plan 4 cited `run.sh:33` for that command, and `:33` holds the wanted identity, not the command; and `run.sh check` on a copy put back to its baseline would write the first build's manifest and archive anew (`:76-78`) | A verifier of the rerun's own, `pack-copy-2.py` (6.1): the 143 baseline files by the manifest with `mod.rs.as-copied`, the identity worked out from them (I did so in this session: `7357ba527f29af4b` over 143), exactly two declared extra files, the instrumentation hashed apart. The first build's runner and verifier are never run and never changed (6.1, 13.2, 13.5) |
| **Disagreement 4.** The repeat check contradicts the changed reading (its `plan-4.md:707`, `:795`, `:1914`, `:1932`) | `marks-1.out:68-70` (IC3), `:344`, `:356`, `:368`, `:380` (F4's energy), `:1155-1166` (the sums over every run, `644; 7538` among them), `:1169-1174`. It holds: all of those must differ in a correct rerun | The repeat check by four classes (6.1): the same; the reading changed, with a twin in the first build's reading; the population grew, with a twin over the first build's runs; and the sums that follow. The toolchain's lines are compared first. 14.2 says what is expected to move |
| **Missing 1.** A check of the rounded box's pruning, and the micrometre claim | Plan 4's 7.2b, point 4. My arithmetic: a leaning wheel inside the outer plane whose lowest point is over the rounded strip is answered by Y alone, wrong by up to ρ × tan of the lean: 0.14 mm at 0.5° (the review's 0.143 mm), 2.2 mm at 5°, which is above the check's 0.5 mm. So it is more than a proof's wording | A rounded box's face is reached at its inner plane (7.2b). K0-11 gets a closed form on the strip and a hundred poses over it. The micrometre claim is withdrawn; the spec quotes the checks' printed difference (7.2b, section 8) |
| **Missing 2.** A named check for the forbidden float calls; "the cited crate check does not exist" | `docs/driving-simulator/system-model.md:95-96`: "No lint holds the forbidden list: the review does." `<copy>/crates/sim-core/src/fmath.rs:1-9`. It holds: plan 4's criterion 1 named a check that is not there | K0-12 for the measuring program (6.4). Criterion 1 asks T-2242 for a named test and names the review as the keeper (section 8). 2.1's last row says there is no lint |
| **Missing 3.** Earlier factual corrections carried forward | Controller `:553`, `:566`, `:609`: three reads. `:691-700` and `README.md:76-79`: 0.277 m, 0.495 m up, 0.451 m. `<copy>/crates/sim-core/src/traffic.rs:793-794`: the parked colliders are checked to be there. Cast over many `:28-62`: a nearer hit prunes. `FINDINGS.md:201-203`: the second control by the car's pose and velocity | 2.1 (three rows), 2.3, 3.2, section 4 point 7, 6.4 (MG), 7.5, section 8 (the limit, the cost model, the Authorization note) |
| **Missing 4.** The run-up statement made conditional | `FINDINGS.md:116`, `:129-137`: from rest every rule mounted 8 and 12 cm. It holds, and the same refuted calculation stood in plan 4's 2.3 and 6.4 as well | 2.3, 6.4 (the recorded runs from rest), section 8 (the limit states what the rerun gives) |
| **Risk 1.** Damping and friction at the library's points | 3.2; controller `:383-396`, `:623-631` | Kept: K0-6, EN, the recorded pitch and roll, the runs without step 7, the stated limit with its sizes (section 8) |
| **Risk 2.** Plate handles in the serialized contacts | Controller `:236-251`; `FINDINGS.md:219-220` | 7.5 forbids reading them; SA2 must hold a restore right after a tick with plates, for every rule that uses them (6.4); criterion 1 asks the same of the delivery |
| **Risk 3.** The live tree, compiler and dependencies can change | `run.sh:55`, `:64`: the toolchain is the repository's shell's at the time of a run | The baseline and the instrumentation are hashed apart (6.1); every output's head has the toolchain's lines; the repeat check compares them first and a QUESTION.md about a difference says whether they were the same |
| **Risk 4.** The finder near tangencies, feature changes, corners and large coordinates | 7.2b; K0-9 to K0-11 as plan 4 had them | κ = 0.97 and 0.99; the place 800 m out; the plain points' own check at both places; the largest difference between the two places printed; the test that a normal separates, kept (6.4) |
| **Risk 5.** The face's cap gives no bound of one tick's overlap | 7.4, first reason; `FINDINGS.md:118`: 6.1 and 12.1 mm in the first build | The records of capped ticks and of the speed left are kept; a line is added at the tick a face becomes an edge (6.3). The 6 mm is no longer given without the first build's figures (7.4) |
| **Risk 6.** The sedan, forward, upright kerbs only | 13.4 | Said in the spec's scope as well as in what is left out (section 8) |
| **Risk 7.** Old drives depend on fingerprinted data and on restored solids being checked | Sections 9 to 11; 2.1's row on the restore | Criteria 1 and 3 say what a restore must refuse, as new work (section 8); the coordinator's steps 6 and 7 stay (section 9) |

### 16.2 The sixteen claims marked as not holding

Each was read again; each is corrected where it stood.

| Plan 4's claim | What the files say | Where corrected |
|---|---|---|
| The first build answered none of the task's questions | It chose nothing (`FINDINGS.md:8`), and it did establish the flat world's sameness, repeatability, restores and costs (`FINDINGS.md:16-17`; `cost-1.out:97-129`) | Section 0 |
| The list of differences between the copy and the live tree is complete | `sim-core/src/replay.rs` differs too (`diff -rq`, 2026-12-10); the tree changes daily | 2.5: a dated list, and the manifest as what lasts |
| A side force acts about 0.28 m from the contact | 0.277 m is the ray's point; the side impulse's point is 0.495 m up, 0.451 m from the contact (controller `:691-700`) | 2.3, section 8 |
| `ground_object` is read twice | Three times (controller `:553`, `:566`, `:609`) | 2.1, 7.5 |
| Every sweep visits the ground's leaf and every overlapping traffic leaf | A cast may stop short of them (cast over many `:28-62`) | 2.1, section 4 point 7, section 8 |
| Every cast with a positive time returns `Converged` | Below 1e-4 a contact query answers with another status (cast of two `:34-60`) | 2.1, 2.7 |
| Nothing checks a fixed collider at a restore | The parked colliders are checked to be there (`traffic.rs:793-794`) | 2.1, section 8 |
| For smooth forces the trapezium's work cancels the stored energy's change | It does for a constant or a linear force only; the kerb's curve leaves 4.3 J on a tick | 2.9 |
| 0.178 rad/s bounds every turning change in a tick | The rear wheels alone give 0.267 rad/s | 2.9; the term is gone with the mean reading |
| A rounded box's normal leans toward a face only beyond the outer plane | Over the rounded strip it leans already | 7.2b, K0-11 |
| W4 depends on the border's geometry and not on its cutting | It did not: 16.1, the first row | 7.4b, K0-13, P6, P7 |
| The crate has a check of rule 3 | It has none (`system-model.md:95-96`) | 2.1, K0-12, section 8 |
| The first build's verifier can check every mode of the rerun | It cannot (`pack-copy.py:153`; `run.sh:68`) | 6.1 |
| Only EN's lines may change under L | IC3's, F4's and the sums change too | 6.1, 14.2 |
| The sedan mounts 12 cm only with a run-up | It mounted from rest (`FINDINGS.md:116`, `:137`) | 2.3, 6.4, section 8 |
| A difference of the whole state between the two slabs shows the car's response | The hash holds the slab's own body (`FINDINGS.md:201-203`) | 6.4 (MG) |

### 16.3 What was not adopted as the review named it, and why

**No point is refused.** Three are met in another form than the one the review names first.

- **"Define escape and face selection against exposed border geometry, excluding internal joins"** (disagreement
  1). The plan does not exclude joints by naming them. Nothing names them: an area of the network has a kind
  and a polygon and no more (`driving-simulator/crates/road-network/src/lib.rs:245-249`), the border data is
  T-2234's and that task is not started (`project/tasks/T-2234.md:6`), and a rule that needed such data could be
  wrong wherever the data was. The plan takes the review's other offer, "an equivalent construction guarantee",
  and makes it a test of the ground itself (7.4b, test (b)), with what it promises and what it costs written
  beside it. Its cost is real: an inside corner of raised ground is read as an edge, and the guarantee is for
  joints that are square to the faces they meet and no nearer than 0.02 m to the faces they run along. If the
  reviewer holds that these limits are too high a price, the answer is data for inner faces, and that is a
  question for T-2234.
- **"Re-derive a conservative budget including these residuals and the full angular contribution, or explicitly
  define and independently justify an engineering tolerance"** (disagreement 2). The plan does not budget the
  mean reading's term. A bound for it needs a bound on every impulse a tick can hold, and the tyre's friction
  and the body's own contacts are under no cap (6.4, F6's own words), so any figure would be a guess. The plan
  changes the reading to one that has no such term (2.9), and then does what the review's second offer asks
  for what is left: two tolerances, named as such, each set beside a calculated figure.
- **The review's 0.143 mm for the rounded box** (missing 1) is taken as the small end of the effect, not as its
  size: at the 5° that K0-11's poses and a car on a pavement reach, the same arithmetic gives 2.2 mm (16.1).
  The review asked to correct the proof or bound the approximation; the plan corrects the rule.

### 16.4 My own corrections of plan 4, found in this round and not named by the review

- **Finder G's search of a quarter.** Plan 4 went over a fan of stretches from Y. The best value on each
  stretch, taken along the fan, is flat wherever Y itself is the best direction of the stretch, and a golden
  section can leave a flat part by the wrong end. I did not establish that it would have failed a check. This
  plan searches along parallel stretches, for which there is no flat part below the top (7.2b, point 4), and
  says which part an equal pair keeps, which matters where T is −∞.
- **`run.sh:33`** was cited for the command that hashes the copy; the command is at `:68`.
- **The clamp.** Plan 4, and this plan's first draft, said that above the bump travel "energy is not kept".
  Worked through (2.9): under a leaning normal the motion pays for the whole lift, and the held spring gives the
  body the unpaid part on the top, so the energy dips and comes back. Under W2 it is a rise. The first build's
  energy 1.5 m past the face agrees in sign (`FINDINGS.md:142-143`); the calculation does not rest on it.
- **A loss can raise the reading for one tick**, where a speed turns round within it (2.9). Plan 4 said every
  loss only lowers the energy. The size is small and is inside EN's allowance.
- **The cap** can leave a spring's shortening unpaid on a steep normal (2.9). Plan 4 did not say so.
- **Calculations the first build had already refuted, still given in plan 4 without its figures**: the cost
  of E2's kerb ("calc. about 0.5"; the first build: 0.284 and 0.324 m/s, `FINDINGS.md:115`), the lean on the Row
  ("about 4°"; 4.94°, `:117`), the braking run ("reaches the face still braking, at about 12 km/h"; the body's
  front never crossed the face's plane, `:120`), the 6 mm of a held face (6.1 and 12.1 mm, `:118`).
- **The push's point at a heading of exactly 0.** Plan 4's search could end on the face's own direction, and
  the wheel's furthest point is then the middle of the tyre's side, 0.20 m above the kerb. The search now tries
  no end of its stretch (7.2b), and K0-13 checks where the point lies.
- **Where W4's test of the ground still lets a cutting show** (7.4b, promise (iii)). Two ways, both by my own
  arithmetic and neither named by the review: a joint that runs along a face less than 0.016 m behind it, and a
  joint that meets a face at a slant of more than about 15°. The world's builder is asked for neither. P6 holds
  front strips of 0.02 m; a slanted joint is checked by nothing.
- **EN's table.** Plan 4 gave a front wheel's V_1 in E5 at 2 km/h as 71 J; by its own formula it is 70 J
  (calc. again in this round: ℓ_1 = 0.0156 m). And it left a rear wheel's V_1 open wherever the calculation
  says that wheel "does not arrive", so B was not defined for a candidate that mounts a kerb it should not.
  The figures are given now, and the formula is named as the bound where the table and the program differ
  (6.4).
- **Section 5's rule for a failure of G.** Plan 4 gave it the reason that no candidate could then be chosen,
  which holds only with L out, and did not say what a failure of K0-5 or K0-7 does, the two finder's checks
  that are read at the head of a `marks` output. Both are said now. The rule is the same: a QUESTION.md at
  once.

### 16.5 What this plan could not settle

- Whether finder G is right: it is mathematics on paper until `r2-finder-<n>.out` (7.2b). The quarter's search
  and the rounded box's rule are new in this round and as unrun as the rest.
- Whether W4's test of the ground makes every cutting agree: P6's 2,000 poses and P7's five drives can say so
  for convex kerbs cut square. Nothing says it for a joint that meets a face at a slant, where my arithmetic
  finds a difference above about 15°, or for raised ground that is not convex (7.4b).
- Whether W4's hold keeps a wheel at a face in a moving car as 7.4b reasons, and what the change from a face to
  an edge does to the car: the rerun's F7 and its recorded F runs.
- Whether the product reading shows what 2.9 calculates: no run has read it. IC3b and IC3c can fail it; the
  other two readings are printed so that a difference is seen and not argued.
- Whether EN's two allowances of 10 J are wide enough for a car that pitches and rolls on a kerb. They are
  allowances; if a candidate fails EN by a few joules in ticks with no clamped and no capped wheel, that is a
  finding about the allowance, FINDINGS-2.md says so, and the rule of section 5 still counts the mark as
  failed.
- Whether a new copy would round the body's place otherwise (2.5): I compared arithmetic and ran nothing.
- How a wheel behaves on a kerb that is not upright, in reverse, or under another vehicle: not measured here
  (2.8, 13.4).
- Whether any candidate passes everything. If none does, the answer is no choice, and this plan says so
  plainly.

## 17. Not settled

Both points of the fifth review have a method in this plan, and each method has an edge past which it does not
reach. This section says where the edges are and what would move them. Nothing here is argued closed.

### 17.1 The energy mark

- **After the body's first contact in a run, no mark reads the energy.** The reading is sound there as an
  identity (2.9). A bound for a sound rule is not: the wheels' forces then work over a travel that the contact's
  solving made, and I could bound that only with a model of the library's suspension, which this plan does not
  have. So EN and F4's energy line stop at the tick before that contact, and the rest is printed. By the first
  build's flag that shortens five of the thirty-six runs its diagnostic read, the same five under either cast
  (14.1, item 4); what it shortens for the candidates the first build did not have, only the rerun shows. This
  is narrower than the fifth review asked for, which was a justified reading during the body's contact (18.2).
  **What would settle it**: the vehicle's update parted, wheel by wheel, into the spring's force (its rate × its
  shortening, along the contact's normal at the contact's point, with the library's clamp, its cap and its
  factor of 10 beyond a tilt of 84.3° as 2.1 has them) and the rest. The rest's work over the travel a contact made is then
  measured and taken out as W is, and what is left has the bounds of 6.4. The parting has to be checked against
  the library's lines and needs an instrument check of its own, for which IC3d's blow is the fixture. It changes
  a mark, so it is a plan's work and not the builder's. **Or** the owner or the reviewer may hold that no energy
  mark is wanted after a body's blow, since F6 and U1 bound what a driver sees of one.
- **What that stretch leaves unjudged is not known to be nothing.** A rule that gave a wheel energy only once
  the body has struck would pass EN. No rule of the five tells a wheel whether the body touches anything: each
  is written per wheel, from that wheel's own ray and sweep (7.2 to 7.4b). That is why I hold it unlikely. It is
  an argument; the rise printed after the contact, run by run, is the only evidence the rerun will have.
- **The two allowances of 10 J are allowances**, as 16.5 says of them. Round 6 moved neither.
- **IC3d and IC3e have been run by nobody.** If IC3e fails, the engine's step does something to the body that
  this plan has not read, as it did with the gyroscopic turn and with the sweep against tunnelling until this
  round. The energy marks are then void, and the build ends with a question that carries the remainders it
  printed (section 5).
- **The engine's sweep against tunnelling is read and not measured.** It runs for the car above 70 km/h, or
  below that when the car turns fast (2.9, step 6), and no run of the study reaches it. What it does to a car
  whose body is about to strike a kerb at such a speed, and what it costs among a district's solids, this plan
  does not know. It is the same under every candidate, so it does not bear on the choice. What would settle it:
  a run above 70 km/h with the body near a solid, and a cost run at that speed in the built district; both
  belong to T-2242's marks on the built code (section 8).

### 17.2 The reference of K0-10 and K0-11

- **Where no closed form stands beside it, its claim to be exact is an argument and a certificate, not a
  measurement**: a leaned wheel, the Splay, and the Round but for K0-11's part (ii). K0-14 sets it against
  closed forms for an upright wheel on a box only. The certificate bounds each answer by itself, so a wrong
  answer that is certified would need the wheel's distance, or the wheel's reach along a direction, to be wrong
  in a way that K0-14's 1,800 poses do not show. What would settle more: a closed form for a leaned wheel at an
  edge. I do not have one.
- **The wheel's reach along a direction is one formula, written twice**: once in finder G and once in the
  reference's tests (b) and (d). K0-14 runs the second writing on poses whose answers are closed forms, and its
  control must fail. An error common to both writings would have to pass those.
- **Poses the reference does not judge.** A pose at a threshold of existence, or one whose answer is not
  certified, judges no finder. So K0-10 and K0-11 say nothing of a finder where a tyre's side lies along a face
  so nearly that the contact hangs on the rim's last half millimetre: under about 0.2° for a wheel half over
  the face's plane (calc.: r sin ψ (1 − κ) < 0.0005 m at κ = 0.5). There a finder is read by K0-9's closed forms
  alone, part (ii) from 1° up and part (iv) at 0.01° and under; between those two no closed form reads a
  finder. F7 is the behaviour mark for a wheel along a face, at 2°.
- **K0-14 has been run by nobody**, and neither has the reference. If K0-14 still fails after its repairs, or
  more than 2 in 100 of a check's poses stay uncertified, no finder is judged and the build ends with a question
  (13.1).

### 17.3 What 16.5 listed

It stays open as written there, with two changes. Its fourth point names plan 5's reading; it is to be read of
the reading of 2.9. Its second point says a slanted joint is checked by nothing; that is still so, and such a
cutting is now refused where the world is built (section 8, criterion 1).

## 18. Changes since round 5

Plan 5's review ended with the verdict revise (`project/reviews/T-2241/plan-5.answer.json:2`): two
disagreements (`:332`, `:333`), two missing points (`:336`, `:337`), eight risks (`:340-347`), and three of its
fifty-four checked claims marked as not holding (`:217-221`, `:229-233`, `:235-239`). I read each against the
repository and the pinned sources again. **Both disagreements hold, and no point is refused.** Two are met in a
narrower or another form than the review names, and 18.2 says so. The review cites plan 5 as
`project/reviews/T-2241/plan-5.md`.

### 18.1 The disagreements, the missing points and the risks

| The review's point | What I read again | What changed, and where |
|---|---|---|
| **Disagreement 1.** EN rests on a model of the step that is not the engine's (its `plan-5.md:407-445`, `:1177-1198`) | The step itself: the stored velocity is taken (worker.rs `:65`), the forces' increments are added (`:75-77`, `:286-290`), the contacts are solved with bias (`:611-637`), **the pose is moved** (`:682-692`; components `:908-922`), the contacts are solved again without bias (`:710-728`; one such pass by default, parameters `:415`, which `<copy>/crates/sim-core/src/world.rs:14-21` leaves), and only then the velocity is written back (`:964-975`). The trace: 0.5382 to 0.5378 m in one tick, with −0.0158 m/s stored (`ticks2-1.out:1998`, `:2003`). **It holds.** Plan 5 had also cited the wrong function for the pose's move (components `:872-877`). Reading on to the step's end: for a fast body the pose can be set back once more after the write back, by the engine's sweep against tunnelling (substep.rs `:583-611`; 18.4) | 2.9 rewritten: the engine's order; the reading taken from the poses the engine reports, with no model of that order; the step's remainder measured in every tick; the work of the body's contacts taken out; and a mark reading the result only up to the body's first contact. 6.3 (the record); 6.4 (EN, F4, IC3d, IC3e, the bound's list); section 5 (what voids EN); 6.5, point 12; section 8 (a stated limit); 14.1, items 4, 6, 7 and 22 |
| **Disagreement 2.** The sampled reference of K0-10 cannot meet its own check (its `plan-5.md:1017-1019`) | My own arithmetic for the review's pose: D = 0.97 × 0.32 × sin 1° + 0.105 × cos 1° = 0.1104012 m; the closed form 0.33 − 0.32 × sin(acos 0.97) = 0.2522064 m; the contact at 14.07° below the rim's forward point, the nearest sample beyond the face's plane at 14.00°, so 0.32 × (sin 14.07° − sin 14.00°) = 0.00038 m late. **It holds**, and no finer step mends it: the error is of the first order in the step | 6.4: a reference with no sampling (the wheel's distance, each face in closed form, each edge by two searches of a convex quantity); a certificate for every answer, (a) to (c) for a contact and (d) for a `none`; judged poses; the finder's witnesses; and **K0-14**, the reference's own check, with the review's pose in parts (a) and (c). **The tolerances a finder is held to stay 0.0005 m and 1°.** Section 5, 13.1, 13.5; 14.1, items 3 and 21 |
| **Missing 1.** An instrument check of the energy in a contact of the body, and a treatment of the travel against the stored velocity | As disagreement 1. The body met a solid in five of EN's runs in the first build (`energy-1.out:31`, `:59`, `:73`, `:77`, `:91`) | IC3d: three landings and a blow, in a real contact of the body's own collider. IC3e: the remainder read at every tick of every run that reads the energy. The treatment: that difference is measured (X and Y, 2.9), its work is taken out, and the marks stop where it first appears. EN chooses nothing unless IC3, IC3b, IC3c, IC3d and IC3e have passed (section 5) |
| **Missing 2.** An accuracy strategy for the reference, tested at shallow angles and across sampling phases before it judges a finder | As disagreement 2 | K0-14, part (b): 0.05°, 0.1°, 0.2° and 0.5°; part (c): sixteen phases of two poses, moved along the face and with the corners listed from the other end; part (d): 600 upright poses at a corner against a closed form; part (e): every answer certified; a control that must fail. It runs right after K0-12, and K0-10 and K0-11 are read for no finder while it fails (section 5, 13.1) |
| **Risk 1.** W4's promise about pieces holds for the stated cuts only; the delivery must enforce them | 7.4b; plan 5's section 8 only asked the world's builder | Criterion 1: the two rules are enforced where the world is built, with a test of the built district and a test of the refusal; the promise is said to reach no further; an inside corner and a slanted joint get none (section 8, section 10, 13.4; 14.1, item 23) |
| **Risk 2.** Unit axes and the radicands of roots | 7.2b as plan 5 had it took an f32 rotation's axes as given | 7.2b, point 7: every direction is divided by its own length in f64, every radicand is taken as not less than 0, and one part of the wheel's point is left out where its vector vanishes. K0-9, part (iv): the axle along a face, also turned in f32; every number a finder gives must be finite (14.1, items 1 and 3) |
| **Risk 3.** Damping and friction at the library's points | 3.2; section 8's limit on the library's point | No change was needed: K0-6 stays, the runs without step 7 stay recorded (6.4), and the limit is stated with its sizes whether or not every mark passes (section 8) |
| **Risk 4.** Plate handles in the serialized contacts | 7.5; criterion 1 | No change was needed: nothing reads the library's cached ground object; SA2 holds a restore right after a tick with plates (6.4); criterion 1 asks the same test of the delivery (section 8) |
| **Risk 5.** A capped face impulse can leave speed into the face | 7.4; the limit on an overlap with a face | The limit now says it in words: at its cap the impulse leaves speed, the overlap grows until the face gives way or becomes an edge, and the marks hold that only at the speeds and angles they were run at (section 8). The records of capped ticks and of a face becoming an edge stay (6.3) |
| **Risk 6.** The sedan, forward, on upright kerbs | 13.4; the last limit of section 8 | No change was needed: scope, limits and 13.4 say it, and 13.6 puts it in the handoff |
| **Risk 7.** The live tree and the toolchain can change | 6.1; criterion 1 | No change was needed: the baseline and the instrumentation are hashed apart (6.1); criterion 1 has every mark and every cost mark held on the built code; 13.6 says T-2242 runs them again on the live code |
| **Risk 8.** Old drives, and the coordinator's steps | Sections 9 to 11; criteria 1 and 3 | No change was needed: two worlds with two fingerprints, a restore that refuses solids its world does not build (section 8), and the coordinator's steps 6 and 7 in the handoff (section 9, 13.6) |

### 18.2 What was not adopted as the review named it, and why

- **"Revise the derivation for the actual integration and velocity phases, independently justify any resulting
  allowance"** (`plan-5.answer.json:332`). The plan reads the phases and writes them down (2.9), and then does
  not build the reading on them. What the first solving, the one with bias (step 2 of 2.9), gives a body is
  kept nowhere but in the pose it moved (worker.rs `:682-692`), so a reading by phases would rest on my model
  of the solver's inside, which is what failed in plan 5. The poses need no model: the engine itself takes a
  moving velocity from two poses where it needs one, for its own sweep of fast bodies (worker.rs `:987-993`). **And the plan justifies no allowance for the body's contact, because I
  could not derive one.** Once a contact has moved the body, the wheels' forces work over that travel too, by
  up to ⅛ m a² in a tick for a force that stops a speed (2.9: 7 J at 0.2 m/s for the whole car). Bounding it
  needs the vehicle's update parted into the springs' forces and the rest, which this plan has no checked
  model for. So the energy marks read up to the body's first contact and no further, and what comes after is
  printed. The review asked for EN to be justified during the body's contact; this plan instead stops EN
  there. That is the narrower answer, and 17.1 says what the wider one needs.
- **"An executable accuracy strategy for the plain-point reference"** (`:337`). The plain points are not
  refined; they are gone. A first contact lies where the rim crosses a face's plane, the samples on one side of
  that place never meet the solid, and the error is of the first order in any step (6.4), so no step I could
  justify meets 0.1 mm at every angle. The review's other wording, "an independently accurate reference with
  justified refinement or error control" (`:333`), is what the plan takes: exact for flat faces, with its error
  bounded answer by answer.
- **Risks 3, 4, 6, 7 and 8** asked that something be kept, and it is kept; 18.1 names the place for each.
  Nothing was added for them.

### 18.3 The three claims marked as not holding

| Plan 5's claim | What the files say | Where corrected |
|---|---|---|
| The sampled reference meets its own check of 0.1 mm (`plan-5.answer.json:217-221`) | 0.38 mm late in a pose the check names (18.1) | 6.4: the reference, K0-14 |
| The engine always moves the body with the velocity stored for the next tick (`:229-233`) | The pose is moved between two solvings, and the velocity is written after the second (worker.rs `:682-692`, `:710-728`, `:964-975`) | 2.9; 6.3 |
| The allowances cover every remainder of the marked runs (`:235-239`) | They had no term for the travel against the stored velocity, and the three instrument checks touch nothing with the body | 2.9 and 6.4: the remainder is measured, the marks stop at the body's first contact, and IC3d and IC3e read the instrument in and around a contact |

### 18.4 My own corrections of plan 5, found in this round and not named by the review

- **The engine's gyroscopic turn.** After the forces' increments and before the first solving, the step turns
  the body's angular momentum by −ω × (I ω) × DT and brings it back to its size (worker.rs `:293-312`;
  rigid_body.rs `:2186-2209`). It is on unless a body turns it off (rigid_body.rs `:1694-1695`, `:1732`), and
  the car's body is built with that default (copy mod.rs `:97-101`). Plan 5's step did not have it, and neither
  did the first draft of IC3e, which it would have failed on a car that rolls and pitches: up to 0.0007 rad/s a
  tick against a mark of 0.0005 (calc., 6.4). IC3e now takes the library's own figure for it
  (`angvel_with_gyroscopic_forces`, rigid_body.rs `:1602-1615`), and 2.9 says where its work goes.
- **The engine's sweep against tunnelling**, which I found only while checking this section's cites. Every
  dynamic body that moved fast in a step is swept against the fixed solids, and its pose is set back to the
  first meeting with its velocity left as it was (substep.rs `:583-611`; ccd_solver.rs `:17-20`, `:335-349`;
  on by default, parameters `:424`). For the car that begins at 70 km/h, or lower when it turns fast (2.9,
  step 6, calc.). It cannot run in a run that reads the energy, so no number of this plan moves. But "the
  remainder is the body's contacts and the gyroscopic turn, and nothing else" was not true as I first wrote it
  in this round: the sweep is now in the step's order, its flag is in the record (6.3) and in IC3e's condition,
  an energy mark stops at its first tick as at a contact's, and section 8 states it as a limit of the design's
  measurements. The step's two caps on a velocity (400 m/s; 45° a tick) are named in 2.9 as well, with why a car
  never meets them (worker.rs `:649-679`).
- **The wheels' forces over a travel the contact made** (2.9). My first draft of this plan read E − W in every
  tick and put that term inside the 10 J for everything that is no wheel at a kerb, with one blow to check it.
  Worked through, it has no bound I can derive, so the marks stop at the body's first contact instead.
- **The turning's identity is exact.** Plan 5 said the inertia's own turning drops out to the first order. With
  the turning rate taken from the two poses it adds nothing at all, because the turn between two poses is about
  the rate's own line (2.9, fact 1).
- **The car never sleeps** (copy mod.rs `:100-101`), and its body carries no damping of the engine's: the
  builder's default is 0.0 for both kinds and the car's builder sets neither (rigid_body.rs `:1717-1718`; copy
  mod.rs `:97-101`), and the step's factor at the write back is then exactly 1 (worker.rs `:974`; components
  `:859-865`). Either would have shown in the step's remainder; neither is there.
- **The reference's certificate.** A direction found by a search alone is not good enough at shallow angles,
  where the clearance to be shown is 0.000000002 m: where the contact lies inside an edge the direction is made
  square to it (6.4, test (b)). The slack of test (a) is a nanometre, with what that is worth in length in a
  judged pose. A `none` has a certificate too (test (d)).
- **A pose at a threshold of existence judges no finder**, and a leaned wheel's axle is said to stay square to
  the suspension's line. Neither was in plan 5. The first is the mark's own tolerance applied to "a contact or
  none"; the second is what every wheel of the simulation has (copy mod.rs `:111-116`). Both are in 14.1,
  item 3.
- **"The review"** meant plan 4's throughout plan 5's text. This plan says so at its head and calls plan 5's
  the fifth review.

### 18.5 What the rerun must show before either point counts as closed

IC3d and IC3e passed, and the tick of the body's first contact printed for every run and candidate that reads
the energy; K0-14 passed in all its parts, with the numbers of poses judged, at a threshold and not certified
for K0-10 and K0-11 at each place. Until `r2-finder-<n>.out` and the `marks` outputs hold those lines, the
reading of 2.9 and the reference of 6.4 are this plan's mathematics and no more.
