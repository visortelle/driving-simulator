# The measurements of T-2241: how a wheel meets a kerb

The task: [T-2241](http://127.0.0.1:4400/t/T-2241). The plan: `../plan-3.md`. This page says what is measured and what
counts as a pass. Its parts 2.2, 2.3, 5, 6 and 7 are the plan's own text under the plan's own numbers; another
section's number (2.1, 2.5, 4, 8, 11, 13) is a section of the plan. "What the build adds" follows them. All of it was
written by 2026-12-09T20:02Z, when nothing of the measurements had been compiled but the untouched copy of the game (the runner's
mode `check`, `check-1.out`); `README.as-written-before-any-run.md` is the page as it stood then. What is added after
the first run stands below a heading that says so, with its date and time.

- `<copy>` is the frozen copy of the game that the measurements run on: a scratch folder outside the repository.
  `copy-manifest.tsv` names its 143 files and `copy-source.tar.gz` holds them.
- `run.sh` runs everything: `nix develop --command bash project/reviews/T-2241/measurements/run.sh <mode> <copy>` from
  the repository's root, the modes being `check`, `build`, `marks`, `ticks1`, `ticks2`, `ticks3` and `cost`.
- `kerb_spike.rs` is the program. `FINDINGS.md` says what the runs showed, and `results-table.md` holds every mark.

## 2. The yardsticks (from the plan's section 2)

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
of the library's point and 0.12 m above it, so 0.277 m from it. A rolling or braking force along the contact's
tangent then acts on a line r × (1 − cos θ) = 0.12 m from the true one. A side force acts farther away: the library
moves its point nine tenths of the way up to the height of the centre of mass, so to 0.495 m up on the suspension's
line, 0.451 m from the true contact (calc.: sqrt(0.2498² + 0.375²)). Under full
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

This section is the plan's, copied here before any program was compiled; `README.as-written-before-any-run.md` is
this page as it stood then.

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
the tick back; that control compares state hashes, since both of its runs hold the same slab. And today's lines
with the moving slab differ at some tick from today's lines with the fixed one: the library does read the body under
the wheel. **That difference is read from the car's recorded pose and velocity, tick by tick, and not from the state
hash**, which differs through the slab's own body alone. (A correction taken from the plan's third review, before
this page was first copied.)

Recorded with the costs: C5, the drive of C2 in the Street (the cost with thousands of pieces beside the path); C4,
the Row drive with 1, 2, 4 and 8 Rows laid in the same place, each moved along the path by 10 m divided by their
number, so that every wheel has that many boxes under it (the cost for each box a sweep may try); C6, 200,000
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
  that is not raised ground costs a sweep at most the walk to its leaf and the test of the filter, and no cast.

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

## What the build adds, before any run

The plan leaves the harness to the builder (6.1). What follows settles how the program reads a quantity wherever the
plan's words allow more than one reading. It changes no manoeuvre, no recorded quantity and no mark.

**When and where a quantity is read**

1. Everything a tick's record says of the car is read at one instant: the pose and the velocity that the tick's vehicle
   update starts from, with the suspension lengths that update gives. This holds for the energy, g, the lift asked, the
   overlap, "stands on the kerb", and the geometry of T1 and T2. The state hash and the body's contacts are read after
   the tick.
2. A run's ticks are counted from the placing: tick 0 is the first tick after it. A change "in one tick" is from one
   tick's start to the next one's start.
3. g, the lift asked and the centre of the footprint are those of the circle of the wheel's radius in the tyre's centre
   plane. The footprint's centre is the lowest point of that circle.
4. "Beyond the face", in "stands on the kerb", means above the top of one of the run's raised boxes.
5. First touch is read from any wheel, and from sweeps that count as a hit (7.2, step 2). Where the wheel's own ray hits
   nothing, its length counts as the rest length.
6. The front axle is the mean of the two front wheels' centres. E2 reads its speed at the first tick at which the axle
   is at least 1.5 m past the face. A run that touched the kerb and never got there fails E2.
7. The overlap has no value at a tick in which the rim's lowest point is above the kerb's height, since no point of the
   rim is then at that height.
8. T1 and T2 read the box as plain arithmetic, as written. The Row's boxes together are one top, so that a joint is not
   its outline. A ray that meets the side of a box is, by T1's arithmetic, not on its top.
9. A speed away from a face is the body's velocity at the right front hard point along the face's normal.
10. The N marks: a wheel's length "before" is its length at the last tick before the front axle comes within 0.5 m of
    the strip's near face. The window ends 0.5 m past the strip's far face.
11. IC1 to IC6 run under W1, so that the instrument is read on a wheel no option moves. IC7, K0-1, K0-3, K0-5 and K0-7
    run under the options their rows name, or under all four.
12. "The first tick a front wheel's g falls" (SA2, D1) is the first at which it is more than 0.005 m below its value at
    the placing.

**How a run is made**

1. Lengths after the placing, in ticks: E1, E3, B1 and E5 at 2 km/h 300; E2 and E5 at 15 km/h 180; F1 to F5 240; N1
   to N3 and IC6 90; D1 240; P3 120; P4 240; MG1 and MG2 30. A recorded drive lasts as long as the mark's drive it
   repeats, the braking run and the one-sided Top 240. K0-4 and U1 are counted over every run of the test and printed
   at its end.
2. The place a fixture names (a wheel's centre, the front axle, a corner of the footprint, the body's front) is set
   exactly, from the settled car's own suspension lengths. The speed given replaces the body's velocity; its turning
   rate is set to zero.
3. A car that starts on a Top is raised by the Top's height before its first tick.
4. The Row, C1, C2, C3, the Street and P1's and P2's drives are given their speed like any run, and then held at it.
5. "Top(0.12) left with one side's wheels only": a second box of the same height and border goes on from the Top's far
   edge for 40 m under the left wheels, so that the right wheels alone drive off.
6. The Slab's friction of 0 is combined by the smaller of the two, so that the dynamic one slides as 6.4's arithmetic
   takes it (0.5 m in the 30 ticks).
7. A run is made in one of three ways. *Recorded*: in a tick given back to today's lines the program runs those lines
   from inside its own call, so that it can read the turning rate right after them. *Plain*: such a tick returns to the
   game's own lines, as 6.1 says. *Timed*: as plain, and nothing is kept. SA1 makes its first run recorded and its
   second plain, so its equality also shows that recording changes nothing.
8. FL3's box stands 50 m beyond the largest x of the body's outline in FL1.

**The cost runs**

1. The time of a round of C1 and C2 is the whole loop's time divided by its 20,000 ticks; the median is the median of the
   seven rounds. Each line first drives 2,000 ticks that are not timed.
2. C3's ticks "in which some wheel had the edge fact" are taken from an untimed pass of the same drive; their times are
   pooled over the seven rounds.
3. C4 and C5 run three rounds. An untimed pass of each gate's drive under each option feeds U1.

**P5's generator and its lines.** One generator, seeded once with 2241, draws family 1's poses and then family 2's.

```rust
struct Draws(u64);                                      // splitmix64
fn next(&mut self) -> u64 {
    self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = self.0;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}
fn between(&mut self, low: f64, high: f64) -> f64 {     // even over [low, high)
    low + (high - low) * ((self.next() >> 11) as f64 / (1u64 << 53) as f64)
}
```

- Family 1: the block's face is the plane z = 0 (the block behind it, at negative z) and the joint is the plane x = 0. In
  this order a pose draws: the hard point's distance before the face, 0.2357 to 0.2598 m; its distance from the joint,
  −0.15 to 0.15 m; the axle's turn about the vertical, −5° to 5°; the sideways lean, −5° to 5°. The turn is taken first,
  then the lean, about the path, of the suspension's line and the axle together.
- Family 2: the Side's face is the plane x = 0 (the Side at positive x), and the joint is the one at z = −40. In this
  order a pose draws: the heading toward the face, 1° to 10°; the rim point's distance beyond the face, −0.01 to 0.01 m;
  the hard point's distance from the joint along the face, −0.15 to 0.15 m.

**The runner**

1. `run.sh` starts nothing while a file named `HOLD-RUNS` stands beside the copy (it prints `held: HOLD-RUNS stands` and
   exits with code 75), or with less than 4 GiB of the disk free (code 76). A call that ended so is no run. It looks
   again before every cargo call.
2. The sixty ticks in full (6.3) have modes of their own, `ticks1` (E2 and E1 at 12 cm), `ticks2` (E5 and F1) and
   `ticks3` (N1 and D1), so that no output grows past the size this folder may hold.

## Added 2026-12-09T20:30Z, after the first runs and before what it describes was compiled

`build-1`, `marks-1`, `ticks1-1`, `ticks2-1`, `ticks3-1` and `cost-1` are done. K0-7 failed, so by section 5 this build
ends in a QUESTION.md. What follows says where the failures come from. **It decides nothing**: it sets no mark, changes
no mark and no result, and leaves every option's rule and constants as they are.

Why it is needed. In P5 the library's cast gave, for one pose, lengths up to 0.086 m apart on one solid and on the same
solid in pieces. The two describe one surface, so at least one of them is wrong. A failure that comes from the cast and
a failure that comes from an option need different answers.

**A reference for the sweep.** Take a wheel whose centre is at hp + d × s, of radius r and half width w, with its axle
along a. It is clear of a box at s when, along some direction n, all of the wheel is beyond all of the box. The wheel
reaches w × |n · a| + r × sqrt(1 − (n · a)²) back along n. So every n with n · d below 0 gives a length that the first
contact cannot be shorter than, and the first contact is the largest of these lengths. Against a straight kerb the
directions from straight up to a face's own are enough, for each of the box's four upright faces. That leaves one angle
for each face. It is tried at every 0.25° and then narrowed down around the best, in double precision. The box's upright
corners are left out: no run reaches one but at a joint, where the next box goes on.

The reference is checked against something else: plain points. 200,000 points on each of the wheel's two rims are moved
along d until they enter the box, for the first 100 poses of each of P5's families. The two must agree within 0.1 mm, or
the reference is not used.

1. `run.sh cast`: the library's sweep against the reference, on P5's 2,000 poses. One solid, of several sizes: its
   length along the kerb by its depth, 120 × 4, 40 × 40, 40 × 4, 12 × 4, 4 × 4 and 1.2 × 4 m. Printed for each: how often
   one finds a contact and the other none; the median, the 95th centile and the largest of the difference of s_sw, and
   in how many poses it is above 0.0005 m and above EPS; the same for the angle between the normals and for p_c.
   Then, with the library's sweep, for every run of EN under W2n and W3: at which tick from first touch the energy is
   highest, how high it is from the second tick on, and what it is at the run's end. And the F1 run under W3: which wheel
   rises highest and when, with the ticks around it in full.
2. `run.sh exact`: every check and every mark of 6.4 but the costs, once more, with the reference in the place of the
   library's cast. Its lines carry the marks' own names so that the two outputs can be read side by side; `exact-<n>.out`
   is never read as a result of an option. Then the same two looks as in 1.

## Added 2026-12-09T20:37Z, still before the diagnostic was compiled

1. The points that check the reference are spread over the whole tread and not only over the two rims: 21 circles
   across the tyre's width, 200,000 points on each. A wheel that meets an edge at a slant can touch it between its rims,
   and then the rims' points come late by up to about 0.2 mm, which would blame the reference for the check's own gap.
2. The reference is compared with the library on one more size, 1.2 × 1.2 m.
3. `build-2` compiled the program unchanged: the edit that adds the diagnostic had been refused by the shell for its
   length. It is kept, and nothing is read from it.

## Added 2026-12-09T20:42Z, after `cast-1` and `exact-1` and before what it describes was compiled

The reference agrees with the points to 0.03 mm, so it is used. With it in the cast's place W3 passes every mark but EN.
That leaves two questions for the planner: how a wheel's first contact is to be found, and how EN is to be read. Three
more facts for them. As before they decide nothing.

1. `run.sh near`: every check and every mark but the costs once more, with the library's own cast, against no more of
   each box than lies within 0.6 m of the wheel's hard point along the box's sides. The surface by the wheel stays the
   same; only the far ends of a long box are cut away. It is the smallest change to the plan's sweep, and this says
   whether it is enough.
2. `run.sh pace`: what the reference's arithmetic would cost in a game. The same lengths, with the best direction found
   by a golden section of 40 steps, from one face over the top to the face opposite, for each of the box's two level
   axes: the scan of the reference asks 1,444 angles and more. Printed: how far the quick arithmetic and the cut box
   of 1 are from the reference, on P5's 2,000 poses; and the time of one sweep by each way and by the plan's, the
   median of nine passes over the 1,000 poses of a family, in turns. The plan's way looks up for itself which boxes are
   near; the other two go through the one box of that world.
3. EN by the tick for all four options and not only for W2n and W3: `exact` is run once more for that.

## Added 2026-12-09T20:47Z, after `near-1`, `exact-2` and `pace-1` and before what it describes was compiled

EN reads a tick's energy from the place and the speed the tick starts with ("What the build adds", when and where a
quantity is read, 1). That reading was this build's own. The engine moves the body with the speed that a tick's push
leaves, so a tick's place and the speed it starts with are half a tick apart: the springs' shortening is counted before
the push that it causes. So a third reading is printed beside EN's own, and as before it decides nothing.

`run.sh energy`: for each run of EN and each option, with the library's cast and then with the reference, the largest
rise above the tick before first touch, read in three ways: as EN reads it; the same from the tick after first touch
on; and with the speed and the turning rate halfway between the tick's start and the next one's, at every tick.

## Results, written 2026-12-09T20:56Z, after every run

**What the rule of section 5 gives: no option passes everything, and K0-7 failed. So no option is chosen, the spec is
not written, and the build ends in a QUESTION.md.** No mark, no result and no option's rule or constant was changed after
the first run. `results-table.md` holds every result. `FINDINGS.md` says what they mean, which expectations they
refuted, and what was recorded without a mark.

### The runs

All on one machine: Apple M4 Pro, 12 processors, macOS 26.5.2 (Darwin 25.5.0, arm64), rustc 1.98.1, cargo 1.98.0. No
head line printed `unknown`. Every run ended with exit code 0, and no call ended with 75 or 76. "Load" is the
one-minute average at the start. "Builds" counts other sessions' cargo and rustc processes, at the start and at the
end. "Program" is `kerb_spike.as-run-<n>.rs`, or `kerb_spike.rs` for "last".

| Run | Started (UTC) | Load | Builds | Program | What it is |
|---|---|---|---|---|---|
| `check-1` | 19:46:00 | 3.09 | 0, 0 | none | The untouched copy: its identity, its build, the manifest, the archive |
| `build-1` | 20:23:02 | 2.04 | 0, 0 | 1 | A build |
| `marks-1` | 20:23:25 | 2.29 | 0, 0 | 1 | **Every check and every mark but the costs** |
| `ticks2-1` | 20:25:26 | 4.06 | 0, 0 | 1 | Sixty ticks in full: E5 and F1 |
| `ticks1-1` | 20:25:27 | 3.89 | 0, 0 | 1 | The same: E2 and E1 at 12 cm |
| `ticks3-1` | 20:25:29 | 3.89 | 0, 0 | 1 | The same: N1 and D1 |
| `cost-1` | 20:28:34 | 2.84 | 0, 0 | 1 | **The costs** |
| `build-2` | 20:30:54 | 4.23 | 0, 0 | 1 | A build of nothing new (the addition of 20:37Z says why) |
| `build-3` | 20:37:35 | 6.87 | 1, 0 | 2 | A build |
| `cast-1` | 20:37:52 | 8.10 | 0, 2 | 2 | Diagnostic: the library's sweep against the reference |
| `exact-1` | 20:38:01 | 7.72 | 2, 1 | 2 | Diagnostic: the marks with the reference. Not in this folder |
| `build-4` | 20:42:18 | 3.83 | 1, 1 | 3 | A build |
| `near-1` | 20:42:31 | 3.71 | 1, 1 | 3 | Diagnostic: the marks with each box cut to what is near the wheel |
| `exact-2` | 20:42:37 | 3.75 | 1, 1 | 3 | Diagnostic: `exact-1` once more, with EN by the tick for every option |
| `pace-1` | 20:42:56 | 3.80 | 1, 1 | 3 | Diagnostic: the time of one sweep, with another build running |
| `build-5` | 20:47:06 | 3.35 | 1, 3 | last | A build |
| `energy-1` | 20:47:17 | 3.71 | 3, 1 | last | Diagnostic: EN read in three ways |
| `marks-2` | 20:47:33 | 5.08 | 1, 1 | last | `marks-1` once more, with the last program. Not in this folder |

Two runs are not in this folder, which is to stay under 3 MB; they are kept beside the copy. They say nothing new. All
1,159 result lines of `marks-2` are those of `marks-1`, so the additions to the program changed no mark. All 1,158 of
`exact-1` stand in `exact-2`.

### The marks

| Option | Not passed |
|---|---|
| W1, today's ray | K0-7, P4, E1, E2, E3, E4, E5, EN, F1, F2, N1, N2, N3, D1, T3 |
| W2, the sweep lifts only | K0-7, P4, E1, E2, E3, EN, F1, F2, F4, F5, T3 |
| W2n, the sweep's own normal | K0-7, P3, P4, EN, F1, F3, F4, F5 |
| W3, the same and a face that holds | K0-7, P3, P4, EN, F1 |
| asked once for all four | P5 |

Not reached: none. Void: none. Every other check, gate and mark passed, for every option. `results-table.md` lists the
marks that nothing failed, which may not be given as a reason for one option over another.

### Where the failures come from

The diagnostic says this, and it decides nothing.

1. **The library's sweep is not exact against a large box.** On P5's poses at a face, of 812 contacts 537 are more than
   0.5 mm off and the worst is 0.23 m off. It also reports 57 contacts that are not there. It gives no sign of it. With
   the exact reference in its place (`exact-2`) K0-7, P3, P4 and P5 pass, and of W3's marks only EN fails.
2. **Cutting each box to what is near the wheel is not enough** (`near-1`). W3 then still fails P3, P4 and EN, and P5
   fails.
3. **EN is badly read.** Its result stands as it is. But it counts a spring's energy before the push that pays for it,
   and at 15 km/h a wheel travels 69 mm in that one tick. The reading was this build's own choice ("When and where a
   quantity is read", 1). Read from the tick after first touch, or with the speed halfway through each tick, W2n and W3
   stay under 100 J with the exact sweep. W1 and W2 still rise by more than 1,300 J in their worst run.

### The costs

Microseconds a tick, the medians of `cost-1`. W1's figures hold the casts that the facts of 7.5 need.

| | Today's lines | W1 | W2 | W2n | W3 | Mark |
|---|---|---|---|---|---|---|
| C1, nothing raised | 1.217 | 1.615 | 1.628 | 1.635 | 1.627 | at most 5 above today's |
| C2, the right wheels on the Row | 1.880 | 4.444 | 4.490 | 4.487 | 4.474 | at most 50 |
| C3, the ticks with an edge fact | not timed | 11.542 | 11.792 | 10.959 | 10.875 | at most 50 |
| C7, the district with its traffic, 24 colliders | 6.458 | +0.541 | +0.541 | +0.541 | +0.541 | at most 5 above today's |
| C4, one box under each wheel | 1.865 | 4.479 | 4.486 | 4.436 | 4.436 | recorded |
| C4, two | 1.979 | 6.264 | 6.256 | 6.284 | 6.304 | recorded |
| C4, four | 2.468 | 9.952 | 9.976 | 9.995 | 9.955 | recorded |
| C4, eight | 3.279 | 17.273 | 17.226 | 17.320 | 17.236 | recorded |
| C5, the Street | 1.975 | 6.607 | 6.623 | 6.648 | 6.634 | recorded |

C6, the parts: one wheel's sweep on the Row 0.918, its ray 0.138, its sweep off the Row 0.125; building 4 plates 0.288 and
20 plates 1.92. The snapshot is 17,627 bytes under every line.

No other build was seen at the start or the end of `cost-1`, whose load was 2.84 before and 2.67 after. `pace-1` ran beside
another session's build, so its times are good only against each other.
