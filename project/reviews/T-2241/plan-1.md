# Plan 1 of T-2241: how a wheel meets a kerb (its edge, its face and narrow strips): the design

Planner: Claude Fable 5.2, 2026-12-09. Every fact below was read in this session and is given as file:line.
A figure I worked out myself is marked "calc."; it is a claim until the build measures it.

Paths: repository paths are from the repository's root. `<copy>` is `measure/` in the lane's scratch directory.
"controller" is `rapier3d-0.36.1/src/control/ray_cast_vehicle_controller.rs` and "queries" is
`rapier3d-0.36.1/src/pipeline/query_pipeline.rs`, both in the cargo registry of the pinned library
(`<copy>/Cargo.toml:29` pins `rapier3d = "=0.36.1"` with `enhanced-determinism` and `serde-serialize`;
`<copy>/Cargo.lock:457-458` has parry3d 0.31.1). `mod.rs` is `driving-simulator/crates/sim-core/src/vehicle/mod.rs`;
the copy's file has the same 22,876 bytes, and the line numbers below hold in both. Other files of the game are
cited from the copy as `<copy>/…` where I read them there.

## 0. Is the task still worth doing as written?

**Still needed, as written. Nothing of it is delivered, and no decision or spec amendment overtakes it.**

- The wheel is still one ray with no shape: `mod.rs:108-120` adds four wheels to the library's ray-cast controller
  and `mod.rs:328-335` runs it with a query that leaves out only the car's own body.
- No design text exists: a glob for `project/specs/SPEC-sim-*.md` returns only `SPEC-sim-vehicles.md`, and
  `project/reviews/T-2241/` does not exist.
- The city plan still gives the choice as provisional and hands its review to this task
  (`driving-simulator/city-plan.md:15`, `:175-183`).
- The tasks that wait on it are filed and not started: T-2242 depends on T-2241 (`project/tasks/T-2242.md:6`,
  `:13-14`); T-2243 and T-2185 are todo (`project/tasks/T-2243.md:6`, `project/tasks/T-2185.md:6`).
- T-2203 (in progress, `project/tasks/T-2203.md:6`) has not changed `crates/sim-core/src/vehicle/` yet: a listing
  of this session shows `mod.rs` of 6 December and `params.rs` of 16 November, the sizes the copy has.

One thing the plan adds to the task's three options, as the brief allows: a fourth, which the library's own
arithmetic shows (section 3, W2n). The task's text is not amended by it.

## 1. What this task makes, and what it does not

It makes two things and changes no file of the game:

1. `project/specs/SPEC-sim-kerbs.md`, a **draft** spec, started with
   `track specs new sim-kerbs --title "How a wheel meets a kerb: its edge, its face and narrow strips" --parent T-2233 --area sim-vehicles --priority p2`.
   I keep the brief's slug, title and home: the design is one capability of the vehicle module, and neither `docs/`
   nor the live SPEC-sim-vehicles may hold it.
2. `project/reviews/T-2241/measurements/`, the evidence, in the form of `project/reviews/T-2151/measurements/`.

It does not run `track specs sync`, `track build` or `track specs status`, does not write to T-2242, T-2243, T-2185
or T-2234, and writes nothing under `driving-simulator/` or `docs/`.

## 2. The facts the design stands on

### 2.1 Today's wheel

| Fact | Where |
|---|---|
| Four wheels, each a ray from a hard point down the body's −y, the axle along +x (the car's right); radius from the vehicle's file | `mod.rs:108-120` (`:113-115`) |
| The ray sees every collider but the car's own body | `mod.rs:329-334` |
| The ray's length is rest length + radius; the suspension length is hit distance − radius, clamped to rest ± travel | controller `:336`, `:367-376` |
| A ray that starts inside a collider (impact at 0) takes its normal from a second ray cast upward | controller `:346-361` |
| The contact's normal decides the direction of the suspension's impulse, applied at the ray's hit point | controller `:377`, `:453-454` |
| The spring force is multiplied by 1/(−normal · suspension direction); beyond a tilt of 84.3° (dot ≥ −0.1) the factor is 10 and the damper sees nothing | controller `:379-397`, `:512-514` |
| The damper acts on the body's speed along the normal, times that factor | controller `:383-396`, `:519-527` |
| The impulse is capped at `max_suspension_force`; the friction's limit uses the force before the cap | controller `:447-451`, `:531`, `:643` |
| The rolling direction is normal × axle, so drive and brake act along the contact's tangent | controller `:472-476`, `:569-575` |
| The cap is the whole car's weight per wheel (1450 × 9.81 = 14,224 N, calc.) | `mod.rs:449-450`; `driving-simulator/data/vehicles/sedan.toml:28` |
| The wheel's contact is private to the library: it is set only by the library's own ray; the caller reads it | controller `:214-216`, `:334-405` |
| What the caller controls: the query pipeline it hands over, all of whose fields are public | queries `:62-73`; controller `:409-431` |
| The library offers a shape cast over the same pipeline; its hit carries the point and normal on the hit collider in world space | queries `:457-459`, `:489-504` |
| A query can be filtered by groups, one collider, one body or a predicate over the collider | queries `:678-707` |
| For two convex shapes the cast is iterative and falls back on a contact computation when it starts touching | `parry3d-0.31.1/src/query/shape_cast/shape_cast_support_map_support_map.rs:31-64` |
| The ground is one box, 1000 m half side, top at y = 0, friction 1.0; one solver iteration per tick | `driving-simulator/crates/sim-core/src/world.rs:10-11`, `:14-33` |
| The tick: input, `vehicle.update`, traffic, `physics.step()`, judge | `<copy>/crates/sim-core/src/lib.rs:343-441` (`:370`, `:403`) |
| The state is one struct, serialised whole; the vehicle and its controller are in it | `<copy>/crates/sim-core/src/lib.rs:122-142`; `mod.rs:74-83` |
| With no pedal pressed nothing drives the car (the drive force is the accelerator's share); rolling resistance is a small brake on every wheel | `mod.rs:264-268`, `:284`, `:321` |
| No collider of the game carries user data or a collision group today | a search of `<copy>/crates` in this session finds neither |

### 2.2 The sedan's figures

From `sedan.toml`: mass 1450 kg (`:28`), length 4.70 (`:29`), width 1.80 (`:30`), clearance 0.15 (`:32`), front axle
load share 0.60 (`:34`), wheelbase 2.70 (`:37`), track 1.56 (`:38`), wheel radius r = 0.32 (`:39`), tyre width 0.21
"drawing only" (`:40`), spring 30,000 N/m (`:44`), dampers 2,500 in and 4,000 out (`:45-46`), bump travel 0.08
(`:47`), rolling resistance 0.012 (`:51`), largest drive force 5,000 N (`:54`).

Calc. from `mod.rs:422-457`: standing load per front wheel 4,267 N and per rear wheel 2,845 N; sag 0.1422 m front
and 0.0948 m rear; the standing suspension length is 0.13 m (travel 0.08 + bump stop 0.05, `mod.rs:28`, `:434`); the
shortest is 0.05 m (`mod.rs:446`; controller `:371`); the hard point stands 0.45 m above the road. The front axle
is 1.08 m ahead of the centre of mass (`mod.rs:407-411`). The body is one box from the clearance up, with equal
overhangs of 1.00 m (`mod.rs:390-404`); its side is 0.015 m outside the tyre's side (0.90 against 0.78 + 0.105).
Rolling resistance slows a coasting car by 0.118 m/s².

### 2.3 A rigid wheel on a kerb's edge (calc., the yardstick of the marks)

A wheel of radius r whose axle is x before a kerb's face of height h first touches the edge at
x0 = sqrt(2rh − h²). From there its lift is δ(x) = h + sqrt(r² − x²) − r, and the contact's normal leans back by θ
with sin θ = x / r. Rolling off an edge follows the same curve.

| h (m) | 0.025 | 0.05 | 0.08 | 0.12 | 0.15 |
|---|---|---|---|---|---|
| x0 (m) | 0.124 | 0.172 | 0.212 | 0.250 | 0.271 |
| lean at first touch | 22.8° | 32.5° | 41.4° | 51.3° | 57.9° |
| energy to stand the front axle on it: 0.6 m g h (J) | 213 | 427 | 683 | 1,024 | 1,280 |

One front wheel alone standing on a kerb h costs at least 4,267 h + 3,750 h² J (the body tilts, the four springs
share the twist): 566 J at 0.12, and 515 J to bring it within 0.01 m of the top.

The car's energy of motion is 725 v² J: 224 J at 2 km/h, 503 J at 3 km/h, 1,399 J at 5 km/h, 12,587 J at 15 km/h.
One tick at 50 km/h is 0.2315 m of travel.

A spring along the suspension and a frictionless rigid wheel give exactly the library's formula: the force along
the normal is the spring's force divided by the cosine of the lean. So a normal that leans back pushes the car back
with spring force × tan θ, and the work it takes from the car's motion is the work that compresses the spring and
lifts the body. At a 12 cm kerb met square that push is 2 × 4,267 × 1.25 = 10.7 kN standing, against the sedan's
5,000 N of drive.

When the edge is met at an angle φ between the car's path and the kerb's line, the first touch is between the
tyre's rim and the kerb's edge, and the normal is square to both. Its upward part is
u = 1 / sqrt(1 + (tan α / sin φ)²), α being the lean of the rim's touching point (at first touch: the lean the same
kerb gives met square). For 12 cm at first touch: u = 0.62 square, 0.49 at 45°, 0.37 at 30°, 0.14 at 10°, 0.07 at 5°.
As the wheel moves on, the touching point runs back along the rim toward the wheel's lowest point, the lift grows
along δ, and u grows to 1.

### 2.4 What the research note calculated (claims to be measured)

`driving-simulator/research_notes/city-design/borders.md:290-322` read the code without running it: the ray meets a
kerb about 0.25 m late (`:314`), the climb adds 2.4 kN at any speed (`:315`), the wheel climbs at once (`:316`), a
0.21 m tyre runs 0.105 m into the face before its ray crosses the edge (`:318`), a rear wheel loses contact for a
moment when dropping off 12 cm (`:320`), the body's nose sits about 0.07 m lower under hard braking (`:321`), and a
tick at 50 km/h is 0.23 m (`:322`). Each is measured with W1 in section 6 and recorded beside the claim.

## 3. The options

| | What it is | How it is built on the pinned library |
|---|---|---|
| **W1** | Today's ray | `mod.rs:328-335`, unchanged |
| **W2** | The wheel's shape swept down its travel sets the suspension's length only (the city plan's W2: "A sweep still sets only the suspension", `borders.md:335`; `city-plan.md:175-183`) | One shape cast per wheel; the library is given the swept distance with the suspension's own axis as the normal |
| **W2n** | The same sweep, and its contact's normal goes where the ray's goes today. Added by this plan: it is what the library's arithmetic already does with a normal (2.1) | As W2, with the swept contact's normal |
| **W3** | W2n, and a contact too steep for the suspension to carry is a kerb's face: it stops the wheel by an impulse, and the wheel is not lifted while the face holds (the city plan's W3) | As W2n, plus section 7.4 |

How the library is "given" a contact (W2, W2n and W3 use the same path, section 7.2): its controller casts its own
ray into whatever pipeline the caller hands it (controller `:409-431`). So for a tick in which a sweep answers, the
simulation hands it a pipeline over a small set of its own, holding one thin plate per wheel placed where that
wheel's ray must hit, facing along the wanted normal. The controller, its damper and its friction run unchanged.

Weighed and not measured, each with the reason that goes into the spec:

- **The simulation's own copy of the controller**, with the ray replaced. Possible (the body's mass properties are
  public, `rapier3d-0.36.1/src/dynamics/rigid_body.rs:360`, `rigid_body_components.rs:327-332`), but it is the
  alternative the live vehicles spec set aside unmeasured (`project/specs/SPEC-sim-vehicles.md:645-648`), it makes
  the tyre's friction the simulation's own, and its sameness with today on flat ground would have to be proven for
  every recorded drive. It comes back only through a QUESTION.md.
- **The ray kept, a larger radius for the lift and own impulses for the lean.** The radius is public (controller
  `:114-176`), but the library's damper would not see the edge, and the vehicle's check compares the radius with the
  file's (`mod.rs:166`).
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
  `rapier3d-0.36.1/src/pipeline/physics_world.rs:130-132`). W3's impulse keeps nothing between ticks, so a world
  with no kerb is untouched by construction.

## 4. What each option is judged by

1. **One fixed step; the same inputs give the same states; a snapshot restores and continues the same; a fault is
   judged the same in every replay** (`docs/driving-simulator/system-model.md:88-97`, `:98-107`, `:108-122`,
   `:123-129`). The sweep is the library's, built with `enhanced-determinism`
   (`rapier3d-0.36.1/Cargo.toml:73-76`), as the ray and the solver are. What the design adds itself is plain
   arithmetic: sums, products, quotients, square roots, and sine and cosine only from the crate's `fmath`
   (`mod.rs:462`), as rule 21 asks (`system-model.md:244-246`). Every option here is **stateless**: nothing is kept
   between ticks, so the snapshot's layout does not change. Measured by the gates FL and SA.
2. **Rule 6: the recorded drives keep their paths and faults** (`system-model.md:123-129`). An option must add
   exactly nothing where nothing is raised. Measured by FL; decided for the drives in section 11.
3. **The three things in the title.** The edge: marks E1 to E5 and EN. The face: F1 to F3 and F6. Strips narrower
   than a tick's travel: N1 to N3.
4. **The borders of the research** (`borders.md:275-286`, the bands against the sedan). Marks are set at 0.08 m
   (parking strips, `:138`) and 0.12 m (the common upstand, `:131`, `:138`, `:144`). Recorded without a mark:
   0.025 (crossovers, `:135`), 0.05 (entrances, `:170`) and 0.15 m (`:157`, `:167`; the sedan's underside is at that
   height, so the body takes part). The body is measured at 0.20 m (`:160`). Strips: the car-park wheel stop's
   section, 0.11 high and 0.16 deep (`:232`), a low separator 0.05 high (`:231`) and a 25 mm upstand (`:135`).
5. **What the tests judge** (`borders.md:253-254`, `:262`, `:268`, `:270`): touching a kerb, mounting it, and in
   Japan the distance driven while mounted or after dropping off. So the physics must give the fault engine, per
   wheel and tick: whether a face holds or pushes it and which collider's, whether it stands on raised ground and
   which, and the tick it dropped off. Section 8 lists them; T-2243 judges.
6. **The cost per step**, against the mark the vehicles' measurement used, 50 microseconds
   (`project/reviews/T-2151/measurements/hitch_spike.rs:1113`; `SPEC-sim-vehicles.md:780-782`). Marks C1, C2.
7. **What the traffic's vehicles keep**: their boxes, placed on their lanes by plain arithmetic
   (`driving-simulator/crates/sim-core/src/traffic.rs:439-441`, `:1104-1132`), parked cars as fixed boxes
   (`:276-285`). No option gives them wheels; they never mount kerbs (`city-plan.md:183`). The sweep and the face
   see only raised ground (the roles of 7.1), so a traffic box is never swept.
8. **More axles and trailers** (`SPEC-sim-vehicles.md:215`, ten wheels at most; `:222`, a unit's rays leave out
   every body of its combination; `:166-167`, twin tyres are one wheel in the physics). Every option is written per
   wheel, with no four in it, and uses the filter the unit's rays use. T-2203 rewrites `mod.rs:109` and `:155`
   ("not 4") now; T-2242 builds on what it leaves.
9. **The body as a second way to meet a kerb, and dropping off.** The box starts at 0.15 m (`mod.rs:390-404`,
   `sedan.toml:32`), so a kerb above that meets the body through the engine's ordinary contact. Marks B1 and D1.

## 5. The choice, and the rule that decides it

**Provisional choice: W3**, the city plan's, in the form of section 7. Reasons: the tests judge touching and
mounting apart (`borders.md:254`, `:270`), so a kerb must hold a slow wheel and let a fast one up. By calculation
W1 and W2 lift a wheel with no force against the motion (2.3). W2n is right while the suspension can carry the
contact and wrong where the library's factor of 10 and its cap take over (2.1), which is the tyre's side at a
shallow angle. W3 hands exactly those contacts to an impulse that cannot add energy.

**The rule.** The gates are FL1 to FL4, SA1, SA2, C1, C2 and U1. The behaviour marks are E1 to E5, EN, F1, F2, F3,
F6, N1 to N3, D1 and B1. K0 is the program's own check: a failed K0-1 to K0-4 is a fault of the program, fixed and
rerun with the failed run kept; it is never a result. A void mark (6.5) counts as failed by every option.

| Result | The spec's choice |
|---|---|
| An option passes every gate and every behaviour mark | The first such in the order W1, W2, W2n, W3: the simplest that does the job. If that is W1 or W2, the spec says the research's calculation did not hold and gives the numbers |
| W3 passes everything and W2n does not | W3 (the provisional choice stays) |
| W2n passes everything | W2n, whatever W3 did |
| No option passes everything | No choice: QUESTION.md with the results table. The spec is not written |
| K0-5 fails (the sweep answers on a flat top) | QUESTION.md at once, with the largest difference seen |
| Anything else (a run that cannot be made as written, a result between the rows) | QUESTION.md |

A mark that fails is a result. The builder never changes an option's rule or constant to make a mark pass. An API
call that gives the same quantity by another name may be used and is said in FINDINGS.md; a quantity that cannot be
had is a QUESTION.md.

## 6. The measurements, declared first

This section is the text of `measurements/README.md`, in substance; the builder writes it there before any program
is compiled and copies it to `README.as-written-before-any-run.md`.

### 6.1 The harness

- The programs run on `<copy>`, which holds `crates/`, `data/`, `Cargo.toml`, `Cargo.lock` and `IDENTITY`
  (`7357ba527f29af4b over 143 files, copied 2026-12-09T15:28Z`). The first check, the runner's mode `check`: the
  copy hashes to that identity by the command of `project/reviews/T-2151/measurements/run.sh:21` (with nothing left
  out, since nothing was added yet), and `cargo build -p sim-core --release` passes with
  `CARGO_TARGET_DIR=<copy>/target`. Either failing is a QUESTION.md.
- One program, `kerb_spike.rs`, copied to `<copy>/crates/sim-core/src/vehicle/kerb_spike.rs`. The runner writes
  the copy's `vehicle/mod.rs` from `<copy>/mod.rs.as-copied` (made from the untouched file on the first use) with
  two additions: the lines `#[cfg(test)]` and `mod kerb_spike;` at the end, as `run.sh:34` of T-2151 did, and, right
  after the one line that opens `pub fn update(` (`mod.rs:328`), the lines
  `#[cfg(test)]` / `if kerb_spike::update(self, params, physics) { return; }`. The runner stops if that line is not
  found exactly once.
- `kerb_spike::update` returns false for W1, and for every other option in every tick in which no sweep answers
  (7.2), so those ticks run the copy's own lines. In a tick in which a sweep answers it does the whole of
  `mod.rs:329-343` itself in the option's way and returns true. In the `marks` test it casts every wheel's sweep
  and ray for the record under every option, W1 included; in the `cost` test it records nothing, and W1 casts
  nothing of its own. The option and the tick's notes are `thread_local` values of the program: scaffolding of a
  measurement, not a design.
- So every run is the real `Sim` (`<copy>/crates/sim-core/src/lib.rs:245-292`, `:343-441`): the real input, tick
  order, state hash and snapshot. A world gets its raised ground by inserting fixed boxes, marked as raised by
  their `user_data` (queries `:675`), into the simulation's physics after `Sim::new`, then one `detect_collisions`
  (the game's own order, `lib.rs:252-254`), before the first tick.
- Each manoeuvre's exercise is a text the program writes in the form of `<copy>/data/exercises/free.toml:10-15`,
  with the start it needs, the sedan and the default rules as `<copy>/crates/sim-core/tests/common/mod.rs:60-67`
  builds them.
- A car is moved from P to D with the brake pressed (`tests/common/mod.rs:91-97`), settled 120 ticks with the
  brake, then given its speed along its heading by setting the body's velocity. "Coasting" is every pedal released
  from then on: nothing drives the car then (`mod.rs:264-268`).
- Two tests: `marks` (everything but cost) and `cost`. The runner's modes: `run.sh check|build|marks|cost <copy>`;
  `build` compiles the tests and runs none, so that no run's nine minutes are spent compiling. Each output is
  `<copy>/check-<n>.out`, `build-<n>.out`, `marks-<n>.out` or `cost-<n>.out`: it opens with `date -u`, `uname -srm`,
  `uptime`, the copy's identity line and the sha256 of the program and of the written `mod.rs`, and closes with
  `uptime` and `exit=<code>` (the form of `run.sh:37-45`). The command is
  `cargo test --manifest-path <copy>/Cargo.toml -p sim-core --release --lib kerb_spike::<test> -- --nocapture`.
- Marks print as T-2151's did: an id, what is measured, the value, the unit, the mark and `ok` or `FAIL`; a value
  with no mark prints `(recorded)` (`hitch_spike.rs:782-806`). A build that is not a release build says so and its
  numbers do not count (`hitch_spike.rs:1118-1121`).
- What is the builder's: how the program is organised, and any detail of the harness that changes no manoeuvre, no
  recorded quantity and no mark. Such a detail is said in FINDINGS.md.

Fallbacks, declared now, used only as written:

1. If `Sim::from_snapshot` refuses a state for a reason that is not the wheel's (its message is printed; the checks
   are `<copy>/crates/sim-core/src/lib.rs:146-187`), SA2 saves and restores the state struct through `postcard`
   directly, as `hitch_spike.rs:476-501` did, doing what `lib.rs:296-339` does after decoding.
2. If the library's ray misses a plate (K0-4 counts it), the plate's half sides may be raised from 0.05 to 0.10 m,
   once. Still missing: QUESTION.md.
3. If the shape cast is refused for a cylinder against a box, or panics: QUESTION.md.

### 6.2 The course

World axes: y up; heading 0 faces −z and positive headings turn right (`mod.rs:459-460`); +x is the car's right.
All raised boxes are fixed, friction 1.0 like the ground (`world.rs:22-31`).

- **Block(h, φ)**: a box 40 × h × 40 m with one face toward the car. φ is the angle between the car's path and that
  face's line; 90° is square. For φ below 90° the box is turned about a vertical line so that the right front wheel
  meets it first. The car starts with the centre of the wheel that meets the face first 0.6 m before the face,
  measured along its path. (Its body then reaches over the box: the underside is 0.15 m up.)
- **Side(h)**: a box 4 × h × 120 m whose left face is a plane x = X, running from 20 m behind the car to 100 m
  ahead. The car starts with heading φ to the right and a gap of 0.15 m between the face and the nearest corner of
  the right front wheel's footprint (a rectangle 0.21 across the axle and 0.64 long under the wheel's centre).
- **Strip(h, d)**: a box 40 × h × d across the path, square to it. The car is given 50 km/h with its front axle
  5 m before the strip's near face, coasting. Eight runs: the strip moved along the path by k × 0.0289 m for
  k = 0 to 7 (eight phases of one tick's travel).
- **Top(h)**: the car starts standing on a box 40 × h × 40 m whose far edge is 3 m ahead of the front axle, and
  drives off it square.
- **Row(h)**: 95 boxes 1.2 × h × 10 m laid end to end along the path from z = +460 to z = −490, centred at x = 1.0,
  under the right wheels of a car that starts at (0, +450) heading 0.

### 6.3 What is recorded every tick

For the car: the tick; position, velocity and turning rate of the body; forward speed; heading, pitch and roll;
the state hash; whether the body's collider is in contact with a raised box
(`rapier3d-0.36.1/src/pipeline/physics_world.rs:796-810`); the mechanical energy (½ m v², the turning energy from
the body's inertia, m g y, and ½ k (rest − length)² for each wheel).

For each wheel: the suspension length and contact flag after the update (`mod.rs:356-368`); g, the height above
y = 0 of the wheel's lowest point as that length places it; the library's `wheel_suspension_force`; the own ray's
length; the sweep's length, point, normal and collider when it hit; the upward part u of that normal; the lift
asked, which is the height above y = 0 of the lowest point of the wheel placed at the answering contact, before
the library's clamp; which rule answered (ray, sweep, face held, face gave way); the face impulse in N s.

For Side runs: the overlap, which is the larger of the distances beyond the face plane of the two points where the
rim of the tyre's outer side is at the kerb's height.

The program reduces these to the marks. For six runs it also prints the 120 ticks around the kerb in full: E2 and
E1 at 12 cm, E5 at 30° and 15 km/h, F1, N1 phase 0 and D1, for every option.

### 6.4 The marks

"Stands on the kerb" means: g ≥ h − 0.01 m while the centre of the wheel's footprint is beyond the face. "First
touch" is the first tick in which a wheel's sweep is shorter than its ray by more than 0.001 m (the same for every
option, from the record). "Must fail" names what the calculation says cannot pass. Whether the body touched a box
is printed beside every mark of the run.

**K0, the program's own checks** (every run begins with them)

| # | Check | Pass |
|---|---|---|
| K0-1 | At rest on flat ground after 120 ticks | every suspension length within 1 mm of 0.13 m; hard points 0.45 ± 0.002 m up |
| K0-2 | A ray straight down, 1 m behind a block's face | hits at h ± 0.0001 m |
| K0-3 | The swept cylinder's axis against the library's axle after the update (controller `:229-231`), at full lock while turning | within 0.00001 |
| K0-4 | In every tick that used plates: each wheel's suspension length and normal after the update against what its plate asked | within 0.00001 m and 0.00001; misses 0; ticks sent back for a ray that started inside a collider 0 |
| K0-5 | 300 ticks coasting from 10 km/h on top of a block, 5 m from any edge, W2n | ticks in which a sweep answered: 0; the largest (ray − sweep) is printed |

**Gates**

| # | Manoeuvre | Pass mark | Must fail |
|---|---|---|---|
| FL1 | The scripted drive of `<copy>/crates/sim-core/tests/determinism.rs:12-49` (seed 11, 1,200 ticks, the free exercise), no raised box; once as W1, once as each other option | every tick's state hash and the last snapshot's bytes equal W1's | control FLc |
| FL2 | The slalom exercise, whose first cone stands 14 m straight ahead of the start (`<copy>/data/exercises/slalom.toml:14`, `:20`): D, accelerator 0.3, no steering, 600 ticks; no raised box | as FL1 | |
| FL3 | FL1 with one raised box 40 × 0.12 × 40 m whose nearest face is 50 m beyond the largest x the car reaches in FL1, compared with W1 in that same world | as FL1 | |
| FL4 | The district with the shipped traffic, built as `<copy>/crates/sim-core/tests/traffic_replay.rs:30-40` builds it (seed 11, arrivals × 1), driven by that file's `drive` (`:45-64`) for 4,800 ticks; no raised box | as FL1 | |
| FLc | Control: FL1 with Block(0.12, 90°) across the path, its near face at z = −10 | W2, W2n and W3 each differ from W1 at some tick. If one does not, FL1 to FL4 are void | |
| SA1 | Each of these twice, for each option: E2 at 12 cm, E5 at 30° and 15 km/h, D1, F1, N1 phase 0, the FLc drive, and the Row drive of C2 for 1,200 ticks | the two give the same state hash at every tick and the same last snapshot | control: E2 once more with the speed raised by 0.001 m/s differs |
| SA2 | A snapshot taken and restored into a new simulation, for each option: in E2 at the first tick a sweep answers and at the first tick a front wheel stands on the kerb; in D1 at the first tick a front wheel's g falls; in F1 at the first tick a sweep answers; in the FLc drive at ticks 50, 115, 590, 655 and 899 (the ticks of `determinism.rs:123-141`); in the Row drive at the first tick a right wheel's contact is within 0.05 m of a joint. For W1 the ticks are W3's | every tick after each restore, to the run's end, has the state hash of the unbroken run | |
| C1 | 20,000 ticks held at 10 km/h (accelerator 0.3 below it, none above), no raised box, the whole of `Sim::step` timed; seven rounds, the options in turns, the order moved on by one each round | median of the option − median of W1 ≤ 5 microseconds a tick | |
| C2 | The same with the right wheels on Row(0.12), steering by 0.5 per metre of sideways offset, at most 0.1, back toward the start line | median ≤ 50 microseconds a tick, the mark of T-2151's H8 | |
| U1 | Every run | every number finite; pitch and roll within 20° | |

FL1, FL2 and FL4 pass by construction if the casts change nothing in the world. They are run because rule 6 rests
on that "if". Recorded with the costs: C1 and C2 once more in a world with 2,000 more raised boxes (10 × 0.12 ×
1.2 m, on a grid 20 m apart, none within 10 m of the path); the snapshot's length for each option (it must not
differ; a difference is reported); min, median and max of every timing; the largest sideways offset in C2.

**The edge**

| # | Manoeuvre | Recorded reductions | Pass mark | Must fail |
|---|---|---|---|---|
| E1 | Block(h, 90°), h = 0.08 and 0.12; 3 km/h, coasting; 300 ticks | where the front axle ends; g of the front wheels | no front wheel ever stands on the kerb (503 J cannot pay 683 J or more) | W1, W2 |
| E2 | Block(h, 90°), h = 0.08 and 0.12; 15 km/h, coasting; and the same drive with no block | forward speed when the front axle is 1.5 m past the face plane, with and without the block | both front wheels stand on the kerb within 60 ticks of first touch; the block costs at least 0.10 m/s at 0.08 and 0.15 m/s at 0.12 (the energy's least is 0.115 and 0.173) and at most 1.05 m/s (four ticks of the cap on two wheels) | W1, W2 (the cost is below the least) |
| E3 | Block(0.12, 90°), 5 km/h, coasting | the largest loss of forward speed in one tick, as m/s², in the 30 ticks from first touch | between 5.0 and 15.5 m/s² (5.9 is the standing push one tick after first touch; 15.3 is the cap on two wheels) | W1, W2 |
| E4 | The E2 and E1 runs at 12 cm, front left wheel, the ticks with the axle between x0 and 0 before the face | the lift asked, against δ(x) of 2.3 | within 0.01 m at every such tick | W1 |
| E5 | Block(0.12, 45°) and Block(0.12, 30°): at 2 km/h and at 15 km/h, coasting | g of the right front wheel | at 2 km/h it never stands on the kerb (224 J cannot pay 515 J); at 15 km/h it stands on it within 60 ticks of first touch | W1, W2 (2 km/h) |
| EN | The E1, E2, E5 and F1 runs | the largest rise of mechanical energy above its value at the tick before first touch | at most 25 J (a twentieth of one wheel's lift on 12 cm) | W1, W2 |

Recorded only: the E1 drive at 0.025, 0.05 and 0.15 m, and at 5 km/h for all five heights (mounted or not, the
speed after; at 0.15 the body's underside is at the kerb's height, and what the body does is part of the record);
the speed of every E run at first touch; the residual rocking after E1; for every run that mounts, the mechanical
energy 1.5 m past the face against its value before first touch (above the bump travel the wheel is drawn sunk
and the spring lifts the body with work the car's motion has not paid: this number says how much).

**The face**

| # | Manoeuvre | Recorded reductions | Pass mark | Must fail |
|---|---|---|---|---|
| F1 | Side(0.12), heading 5°, 8 km/h, coasting, 240 ticks | g of the right wheels | no right wheel's g ever exceeds 0.03 m: a tyre's side on a face is not lifted (the sideways energy is below 30 J) | W1, W2 |
| F2 | The F1 run | the overlap of 6.3, for both right wheels, at every tick | at most 0.02 m | W1 (0.105 by `borders.md:318`), W2 |
| F3 | The F1 run | the right front hard point's speed away from the face in the 60 ticks after first touch, against its speed toward it at the tick before | never more than that speed + 0.02 m/s: a kerb does not throw a wheel back faster than it came | |
| F6 | Every E and F run at 15 km/h or less | the largest change of the body's velocity in one tick | at most 0.66 m/s (four wheels at the cap for one tick: 4 g / 60) | |

F3 and F6 have no option that must fail: they are limits a wrong option may break (by calculation W2n may break
both where the factor of 10 acts). They cannot be void.

Recorded only: the F1 drive at 2° and at 10°, and all three angles at 15 km/h; the same at 60 km/h and 5° (above
54 km/h the rim's climb lasts less than a tick, calc., so a wheel may stand on a kerb without having met its face:
the spec states the limit with this number); the F1 drive against Side(0.20), where the body's side is the first
to meet the face; a car at rest beside Side(0.12) with its front wheels steered to full lock into the face; a car
given 0.5 m/s straight sideways into Side(0.12) (a sweep down the suspension cannot see a face met with no forward
motion: the spec states the limit with this result); the heading after 240 ticks.

**Strips, dropping off, the body**

| # | Manoeuvre | Recorded reductions | Pass mark | Must fail |
|---|---|---|---|---|
| N1 | Strip(0.11, 0.16) at 50 km/h, eight phases | for each front wheel, the shortest suspension length while the axle is within 0.5 m of the strip, against its length before | at least 0.01 m shorter, in 8 of 8 phases | W1 (the strip is 0.16 of 0.2315 m) |
| N2 | Strip(0.05, 0.10), the same | the same | the same | W1 |
| N3 | Strip(0.025, 0.05), the same | the same | at least 0.005 m shorter, in 8 of 8 (0.012 in the worst phase, calc.) | W1 |
| D1 | Top(0.12), driving off at 10 km/h, coasting | the largest change of g of a front wheel in one tick; ticks without contact per wheel | at most 0.07 m (the curve of 2.3 gives at most 0.050 at this speed) | W1 (0.12 at once) |
| B1 | Block(0.20, 90°) at 5 km/h, coasting, the body's front starting 0.5 m before the face; and the E3 run | body contact; how far the body's front goes past the face plane | at 0.20 the body is in contact, no wheel stands on the kerb and the front goes in less than 0.05 m (the figure the car's page gives for an obstacle, `docs/driving-simulator/sim-vehicles/README.md:44`); in the E3 run (0.12) the body is never in contact | |

Recorded only: N3 at 70 km/h (missed phases are expected above 64 km/h, calc.); the largest upward speed change of
the body in each N run; Top(0.12) left with one side's wheels only at 30 km/h; full braking from 30 km/h into
Block(0.12, 90°), with the lowest height of the body's front lower edge and whether the body touches.

**The research note's claims, measured with W1 and recorded beside each** (`borders.md:314-322`): where the axle is
when the wheel's support changes on Block(0.12, 90°) at 3 and at 15 km/h; the step of the suspension's force there;
whether W1 mounts at 3 km/h; the overlap in F1 when the wheel jumps; the rear wheels' ticks without contact in D1;
the nose's drop under full braking.

### 6.5 How a mark stays honest

1. Every pass mark is set against a figure worked out beforehand (the energy, the cap, δ(x)), never against another
   option's output.
2. A mark with a "must fail" column is **void** if an option named there passes it: then it does not measure what
   it was written for. A void mark is reported void, counts as failed by every option, and so leads to a
   QUESTION.md by section 5. This is the fault the vehicles' marks were amended for before their first run
   (`project/reviews/T-2151/measurements/README.as-written-before-any-run.md:5-7`).
3. A value with no mark decides nothing.
4. The README is frozen before the program compiles. A later addition is written in first, under a heading with
   the time from `date -u`. No mark and no result is edited; a mark that proves badly chosen is said so beside its
   result.
5. Every run is kept whole, the failed ones and the ones a program fault spoiled. The table of marks is made from
   the outputs by a script kept in the folder.
6. The constants of section 7 are part of what is measured. They are not tuned between runs.

## 7. The options as the program builds them

Per tick, in `kerb_spike::update`, for an option other than W1. Wheels are taken in the controller's order.

### 7.1 Roles of colliders

- **The ray** sees what it sees today: everything but the car's own body (`mod.rs:333`).
- **The sweep and the face** see raised ground only: a predicate over the collider's mark (queries `:690`). Flat
  ground is never swept, for rule 6: a wheel leaning in a bend would meet flat ground with its shoulder before
  its ray does, and every recorded drive with a bend would change. It is also cheaper.

### 7.2 Giving the library a contact

1. For each wheel: the hard point `hp` = body pose × `chassis_connection_point_cs` and the suspension's direction
   `d` = body rotation × `direction_cs` (controller `:326-330`), and this tick's axle by the library's own formula
   (`:316-317`; the built code takes its sine and cosine from `fmath`).
2. **The sweep**, cast in every tick for every wheel, whether or not the world holds raised ground: a cylinder of
   the wheel's radius and half the tyre's width (`parry3d-0.31.1/src/shape/cylinder.rs:115`; its axis is its own y,
   turned onto the axle). It starts with its centre one radius above the hard point (so a kerb higher than the
   wheel can reach is still met from above) and is cast along `d` for at most rest length + radius, with the
   library's default of stopping at a penetration and giving the geometry there
   (`parry3d-0.31.1/src/query/shape_cast/shape_cast.rs:128-169`). A hit gives s_sw = the distance − radius (the
   suspension length at which the wheel touches), the point p and the normal n on the collider (queries `:457-459`).
3. For each wheel whose sweep hit, the wheel's own ray is cast, the library's query exactly (controller
   `:336-341`), giving s_ray = its distance − radius and n_ray, or nothing. **The sweep answers for that wheel**
   when the ray did not hit, or s_sw < s_ray − EPS, with EPS = 0.005 m. Otherwise the ray answers.
4. **If a sweep answers for no wheel, the tick is today's**: the function returns false and `mod.rs:329-343` runs
   as it is. This keeps a world with no kerb, and a car in the middle of a pavement, bit for bit.
5. Otherwise the remaining wheels' own rays are cast. A ray that starts inside a collider (impact at 0) sends the
   whole tick back to today's lines, and is counted (K0-4).
6. Each wheel that has an answer (a length s and a normal m) gets a plate: a box of half sides 0.05 × 0.005 × 0.05
   whose top face passes through `hp` + `d` × (s + radius) and faces along m. The plates go into a fresh collider
   set and a fresh broad phase (`rapier3d-0.36.1/src/geometry/broad_phase_bvh/mod.rs:181-183`, `:235`), and the
   library is handed a pipeline over them with the real bodies (queries `:152-166`). A wheel with no answer gets
   no plate. A plate has no body, as the ground has none (`world.rs:22-31`).
7. Then the spin wrap and the drag, as `mod.rs:336-343`.

### 7.3 W2 and W2n

- **W2**: where the sweep answers, m is −`d` (the suspension's own axis): the lift alone.
- **W2n**: where the sweep answers, m is n.

### 7.4 W3

Where the sweep answers, let u = n · (−`d`), and U = 0.30. U is the front wheel's standing share of the cap (0.60 / 2,
`sedan.toml:34` over `mod.rs:449-450`): below it the capped force cannot carry even the standing load along that
normal.

- **u ≥ U**: as W2n.
- **u < U, a face.** Let v be the body's velocity at p along n (`rigid_body.rs:1577`; negative: approaching), and
  w = 1/mass + n · ((I⁻¹ (r × n)) × r) with r from the body's centre of mass to p (`rigid_body_components.rs:327-332`).
  Let depth = (s_ray − s_sw) × u, or 0 when the ray did not hit, and J = (max(0, −v) + 0.2 × depth × 60) / w.
  - **J ≤ cap × DT** (the wheel's own `max_suspension_force` for one tick): the face holds. The impulse J along n
    is applied to the body at p (`rigid_body.rs:1512`) before the library runs, wheel after wheel in the
    controller's order, and the ray answers for this wheel, so it is not lifted.
  - **J > cap × DT**: the face gives way. No impulse; the sweep answers with the normal turned toward −`d` until
    its upward part is U: m = U × (−`d`) + sqrt(1 − U²) × (the unit vector of n's part square to `d`).

The constants are the design's own and go into the spec with these reasons: EPS 0.005 m (above the sweep's
tolerance, which K0-5 and E4 measure); U 0.30 (above); the 0.2 that takes a fifth of a remaining overlap out per
tick (a common contact figure with no source: grade D); the plate's sizes (a detail of the method, K0-4).

## 8. The spec's outline

Sections as the template writes them (`project-tracker/packages/core/src/specs.ts:124-139`) and as
`SPEC-sim-vehicles.md` fills them:

- **Goal**: a kerb is felt at its edge, held at its face and not missed when narrow, the same in every replay.
- **Scope.** In: the wheels of the player's combination against raised ground; what each wheel tells the fault
  engine. Out: the traffic's vehicles (boxes, section 4.7); damage; the borders' kinds and heights as data; the
  judging's thresholds; slopes; sounds and screens (named in section 12).
- **Design**: the chosen option as section 7 gives it, with its constants and their reasons; the roles of 7.1,
  expressed on the collider itself (a group or its user data, which no collider of the game uses today, 2.1), so
  that they are in the state, with the border's identity beside them for the fault engine; the tyre's width
  becomes a value the physics reads (`sedan.toml:40` says "drawing only" today; a twin tyre's width is the pair's,
  which SPEC-sim-vehicles' file must then give: named, not decided); what each wheel gives per tick (below); the
  limits, each with its measured number; the alternatives of section 3 with the reasons; the research's claims as
  measured.
- **What each wheel gives the fault engine per tick**: the collider it stands on, or none; whether a face held it
  or gave way, which collider's, and the approach speed along the normal; an event at the first tick of a touch,
  of standing on raised ground and of leaving it.
- **Limits the spec states, each with its number from the runs**: a rigid wheel is harder than a tyre (no source
  for the difference: the research found thin evidence, `borders.md:337-350`); above the bump travel the wheel is
  drawn sunk and energy is not kept; above about 54 km/h a shallow approach can skip the face; a strip of height h
  and depth w is never missed below 60 × (2 × x0 + w) m/s; a wheel carried straight sideways is lifted at once; a
  leaning wheel on raised ground rests on its shoulder, up to half the tyre's width × the tangent of the lean above
  its ray; in a tick in which a sweep answers, a wheel standing on a moving body is treated as standing on still
  ground; no friction along a face; every face is as its collider is.
- **Acceptance criteria**: three, one per filed task (one task may track one criterion only, section 9). Each line
  ends with its task's id as a comment, on the criterion's first line, continuation lines indented two spaces:
  1. **The wheels meet raised ground** `<!-- T-2242 -->`: the district's pavements, blocks and islands are raised
     ground built from the network in a fixed order; every wheel of the player's combination meets it by the
     chosen option; the behaviour marks of `project/reviews/T-2241/measurements/README.md` hold on the built code
     (evidence: a new `crates/sim-core/tests/kerb.rs`); two runs over a kerb are equal tick by tick, and a run
     resumed from a snapshot taken on a kerb equals the unbroken run (evidence: `two_runs_over_a_kerb_are_equal`
     and `a_run_resumed_on_a_kerb_equals_the_continuous_run` in `crates/sim-core/tests/determinism.rs`, in the
     form of its `:79-87` and `:123-141`); a world with no raised ground steps bit for bit as before (evidence:
     the compare of `project/reviews/T-2151/baseline/README.md`); each wheel's contact is in what the tick gives
     the fault engine.
  2. **Kerbs are judged from the wheels** `<!-- T-2243 -->`: "Touched the kerb" from a held or yielding face on any
     kerb, "Mounted the pavement" from a wheel standing on raised ground, with the distance driven so
     (evidence: the fault engine's tests and a recorded drive).
  3. **An exercise's kerb is raised ground too** `<!-- T-2185 -->`: the kerb of a parking exercise
     (`driving-simulator/crates/sim-core/src/exercise.rs:93-98`) is raised ground at its height, and a wheel
     driven onto it lifts the car, the same in a replay (evidence: `crates/sim-core/tests/exercise.rs`).
- **Performance notes**: the measured cost per tick of every option in C1 and C2 and in the world of 2,000 boxes,
  with the command, the machine and the date (`system-model.md:170-174`), the load beside each run, and the
  snapshot's size; the cost model (per wheel of the player's combination, at most ten; nothing per traffic
  vehicle; a tree query that grows with the logarithm of the world's colliders); the honest limits above.
- **Authorization notes**, in the form of `SPEC-sim-vehicles.md:784-795`: one player, one machine, no account and
  no personal data. Nothing a client sends selects the wheel's rule or a kerb's height: both are the build's and
  the world's data, so a device setting cannot change what is judged (`system-model.md:130-138`). A restored
  snapshot needs no new check, since the design adds no state.
- **Boundaries note**, in the form of `SPEC-sim-vehicles.md:797-822`. Owns: the wheel's contact, in sim-core's
  `vehicle/` (the one module with a directory, `docs/driving-simulator/modules.md:137-139`). Consumes: the physics
  world's colliders through the library's query pipeline, with the roles of 7.1; nothing of the road network's
  types. Raised ground reaches the wheel only as colliders, which the world's builder makes from the network's
  areas (`driving-simulator/crates/road-network/src/lib.rs:233-249`) in a fixed order: that builder is T-2242's,
  and the border data it will read is T-2234's. What another implementation must provide: for a wheel's pose,
  shape and reach, at most one contact (a length along the suspension, a unit normal, a point, the surface's
  identity), the same bits in every run, with no state or with state in the snapshot, under the cost mark; and
  the three roles. Data that would migrate: none. Blast radius: `Vehicle::update` (`mod.rs:328-344`), the world's
  builder, what the tick gives the fault engine. Decisions that fixed the seam: none recorded; the choice is this
  spec's, reviewed as T-2241.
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
  T-2242, T-2243 and T-2185 has a line starting with `> ` today (searched this session), so the quote is added to
  each body.
- One task may be named by one criterion only: a second naming is reported, stops certification and is an error of
  `track check` (`specs.ts:497`, `:316`, `:443-447`; `project-tracker/packages/core/src/check.ts:269`). Hence three
  criteria.
- To count at certification each task must also link the spec (`specs.ts:317`;
  `docs/tooling/specs-and-designs.md:49-53`). That is `links.spec` on T-2242, T-2243 and T-2185: a write to tasks
  the builder does not own. **For the coordinator**, with setting the spec live.

What `track check --no-git` may show after the build, and nothing else new:

- `spec.page` for SPEC-sim-kerbs: a draft whose work is in a milestone and which no capability page lists
  (`check.ts:289-304`). T-2185 is in milestone sim-slice (`project/tasks/T-2185.md:10`), and the vehicles' page
  lists no spec (`docs/driving-simulator/sim-vehicles/README.md:13`). The builder may not write under `docs/`: it
  reports the warning in the handoff.
- `spec.stale` for it: the status block under the title is written by `track build` (`check.ts:271`;
  `specs.ts:342-361`), which the builder does not run and does not write by hand.
- Not expected: `spec.untracked`, `spec.unknown`, `spec.duplicate` (`check.ts:266-269`), `spec.draft-work`
  (`:279`; it will appear if T-2242 starts while the spec is a draft: another reason the spec is set live first).

## 10. What the design needs from work not yet done, and what is not its to settle

- **Borders as data (T-2234).** The design needs, for each raised area: that it is raised, its height and its
  outline, as convex solids (a mesh's inner edges would give leaning normals on a flat top; K0-5's check is
  repeated on T-2242's colliders); the same identity on every piece of one border, so that a joint between two
  pieces cannot change what the fault engine is told (SA measures sameness across joints on the Row); for a face
  that is not vertical (battered kerbs, `borders.md:133`; droppers, `:132`), a solid with that shape, which the
  sweep takes as it is. And one thing rule 5 asks: whether an area is raised must be part of what the world's
  fingerprint covers (section 11). Until T-2234 decides, T-2242 may assume: every pavement, block and median of
  the district is raised by 0.12 m, as it is drawn (`borders.md:301`), with a vertical face and no dropped kerbs;
  a stated limit of that build.
- **The judging (T-2243)**: thresholds, countries' rules and the allowed cases are its own; the design gives the
  per-wheel facts of section 8.
- **Slopes (T-2238)**: the seam of section 8 is where a ground from data would answer for the ray.
- **Solid things (T-2244)**: buildings, posts and barriers stop the body; they are not raised ground in the sense
  of 7.1.
- **Damage after a hard strike**: the owner's open decision (`city-plan.md:191-193`, `:513-514`). Assumed: none,
  as today. If damage is wanted, the events of section 8 already carry what a rule would read (the wheel, the
  approach speed, the impulse, the kerb), and the damaged state would be new state in the vehicle, with the
  snapshot and the checks that follow. If not, nothing is added.
- **Countries' heights and which borders a street has**: data, T-2234. **Which country's test is first**: D-0164.
- **No live spec changes.** The tyre's width for twin tyres is named in section 8 for SPEC-sim-vehicles' owner.
- **T-2203 and T-2242 touch the same function** (`mod.rs:328-344`). The coordinator orders them.

## 11. Recorded drives

This task changes no drive. For the 27 of `project/reviews/T-2151/baseline/` (rule 6, `system-model.md:123-129`):
every option adds nothing where nothing is raised (7.2, step 4), and FL1 to FL4 measure it; the baseline compare
itself is T-2242's evidence, on the built code.

`district-kerb` drifts until the car's right side is over the kerb and expects only `left_carriageway`
(`driving-simulator/data/scenarios/district-kerb.toml`; `city-plan.md:449-461`). With raised pavements its right
wheels meet a face at a shallow angle, so its path changes under any option but W1.

**Recommendation: the first of the two ways T-2242's third item allows, a world without the change.** A recording
belongs to its build and its world (`system-model.md:108-122`), and a snapshot or replay names its road network
and plays only on it (`<copy>/crates/sim-core/src/lib.rs:208-235`, `:312-328`;
`<copy>/crates/sim-core/tests/world.rs:93-152`). If raised ground is world data under that fingerprint, the 27 keep
their flat worlds by data, not by a switch; `district-kerb` goes on testing what it tests, the fault of leaving
the carriageway; and the new behaviour gets drives of its own, kept in a table of their own as
`baseline/added-T-2202/` is. The other way bends rule 6 for one drive and waits on a decision of the owner's
before T-2242 can finish. The cost of the recommended way: a flat district lives beside the raised one until
someone decides to record the old drives again.

## 12. A screen and a setting for everything

- **Sees**: the wheel rising along the edge and the body leaning, drawn from the wheel centres the view already
  carries (`mod.rs:356-368`); the fault lines "Touched the kerb" and "Mounted the pavement" with their colour
  (T-2243's second item).
- **Hears**: nothing yet. A strike, a scrub and a drop would hang on the events of section 8; sound is the whole
  city's work (`project/tasks/T-2116.md:3`). The spec names the events; no task for the sound is filed here.
- **Sets**: nothing. The wheel's rule and a kerb's height are not settings: a setting that changed them would
  change what the simulation computes, which rule 7 forbids for a device setting (`system-model.md:130-138`). A
  display aid (for instance the distance to the kerb in a parking view) would be a display setting of a later
  task and is not designed here.

## 13. The build

### 13.1 Order of work

1. Start the task as the builders' rules say; log the plan review's verdict before the first edit.
2. Read `project/reviews/T-2151/measurements/README.md`, `ABOUT-THIS-COPY.md` and `run.sh`.
3. `run.sh check <copy>` (written first, with only that mode): identity and build. A failure is a QUESTION.md.
4. Write `measurements/README.md` from section 6 (with 2.2, 2.3, 5 and 7), copy it to
   `README.as-written-before-any-run.md`, with the time from `date -u`. Nothing but the check has compiled yet.
5. Write `kerb_spike.rs` and the runner's other modes. Keep the program as run beside each run whose program
   differed (`kerb_spike.as-run-<n>.rs`).
6. `run.sh build <copy>`, `run.sh marks <copy>`, then `run.sh cost <copy>` when no other build is seen running.
   Program faults (it does not compile, it panics, K0-1 to K0-4 fail) are fixed and rerun; every output is kept.
7. Make `results-table.md` by script; add the results to the README under a dated heading; write `FINDINGS.md`.
8. Apply section 5's rule. A row that says QUESTION.md ends the build there.
9. `track specs new sim-kerbs …` (section 1), then write the spec by section 8, with the measured numbers.
10. Copy the outputs into the folder by script, with `<copy>`, `<repository>` and `<home>` for the machine's
    paths (`project/reviews/T-2151/measurements/ABOUT-THIS-COPY.md:10-15`), and write `ABOUT-THIS-COPY.md` with the
    table of bytes, hashes and changed lines (`:17-46` there).
11. T-2241's records: `docs.tech` not-needed with the reason; items 1 to 3 ticked where true; item 4 is the lane's.
12. `track check --no-git` (section 9 says what it may show), the lint on the spec's sentences, the handoff, review.

### 13.2 Files

Created, all under the builder's ownership: `project/specs/SPEC-sim-kerbs.md` and its delivery task (by the one
command); in `project/reviews/T-2241/measurements/`: `README.md`, `README.as-written-before-any-run.md`, `run.sh`,
`kerb_spike.rs` and its as-run forms, the table's script, `results-table.md`, `FINDINGS.md`, `ABOUT-THIS-COPY.md`,
every `check-<n>.out`, `build-<n>.out`, `marks-<n>.out` and `cost-<n>.out`. Changed through `track` only: T-2241's
task file and work log. In the scratch directory only: the copy's written `mod.rs`, `mod.rs.as-copied`, the
program's copy, the build folder, the raw outputs, QUESTION.md.

Tests, failing first: this task builds no code of the game, so its tests are the marks, written before the
program, and the options that must fail them. Documentation: the spec is the product; no page changes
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
- Trucks and trailers on the course: the options are per wheel; T-2203's vehicles do not exist in the copy.
- Tyre softness, kerb profiles other than vertical, damage: sections 8 and 10.

### 13.5 What the builder must not decide

An option's rule or constant; a mark, its number or its meaning; the choice, beyond section 5's table; the mapping
of criteria to tasks; whether to sync, build or set the spec live (never); a write to another task; a page; a
dependency or a pin; refreshing the copy; anything of section 10. Each of these is a QUESTION.md.

### 13.6 The handoff

Verified names every run by its file, with its exit code and its load, and lists every mark that failed and every
mark that was void, for every option. Skipped names: item 4 (the lane's review); `links.spec` on the three tasks
and setting the spec live (the coordinator's); the `spec.page` and `spec.stale` warnings and who clears them; the
order of T-2203 and T-2242. After the plan's review the build waits for the coordinator (HOLD-BUILD).
