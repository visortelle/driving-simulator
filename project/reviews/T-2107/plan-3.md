# Plan: T-2107, other drivers change lane where their route needs it (plan 3)

**Task:** [T-2107](http://127.0.0.1:4400/t/T-2107), "Other drivers change lane where their route needs it". Parent [T-2097](http://127.0.0.1:4400/t/T-2097), area sim-traffic, sized m. Both review rounds judged size l reasonable, and step 0 records it (section 13).

**Level: key.** By D-0160 (`project/decisions/D-0160.md:114-138`), an area without a level mark is key, and sim-traffic has none (`project/areas.yaml:738`).

**Who plans, reviews and builds.**
- Fable 5.2 at max would write this plan. The brief says it is at its usage limit until 2026-12-14 08:00Z.
- Claude Opus 5.5 at max effort wrote plans 1 to 3 in Fable's place.
- Codex (gpt-6-astra) at max reviewed plan 1 (14:52Z to 15:30Z) and plan 2 (18:39Z to 18:57Z). Both rounds returned revise, confidence high (`project/reviews/T-2107/plan-1.answer.json`, `plan-2.answer.json`). Codex at max reviews this plan, and then each round of the build.
- Claude Opus 5.5 at max builds.

**The owner's words, 2026-12-12, in the sim-extra session's chat.**
- The question was: "May Claude Opus 5.5 at max effort write the plans for the simulator's key tasks while Fable is at its limit, with Codex at max reviewing them?" The answer: "For this and nested sessions yes, opus 5.5 max may do it".
- On approvals, the same day: "For now, Implement everything is clear, I'll ask you to run cross-review later. The simulator game is not mission-critical, so we can fix it later."
- So the build ends with the task in review, after its Codex rounds.
- On 2026-12-11 the owner said: if Codex runs out, go on and mark the task not reviewed.

**Base.** Two builds change the same files first, and this plan is written against both:
- **T-2249**, plan `.git/claude-handover-2026-12-06/sim-extra/T-2249/plan-2.md`. Its build reached F2 at 18:59Z (`build/manifest-F2-cadf1e9266d3c387.txt`). F2 changes three things:
  - `room_after` in traffic.rs, 14 lines longer from :1754;
  - the comments on `queue_speed_mps` (`traffic_data.rs:52-53`, `default.toml:67-68`);
  - the header of `traffic_tests.rs`, 5 lines longer.
  
  At 19:18Z it also wrote its pages: the README's rule 17, its Limits and its room paragraph, and the section "The room after a junction" in `driving.md`.
- **T-2250**, plan `.git/claude-handover-2026-12-06/sim-extra/T-2250/plan-3.md`. It has plans and briefs only, and no build folder yet.

**What moved since plan 2.** Every place cited was read again on 2026-12-12 between 19:08Z and 19:27Z.
- **The tree alternates** between T-2249's F1 and F2 while that build measures. It read F2 at 19:08:57Z and at 19:26:39Z, and F1's sums at 19:11Z, with a test running. Plan 3 reads F2 from the builder's saved copy, `T-2249/builder-scripts/f2probe/`. Its four sums equal F2's manifest.
- **Lines cited.** traffic.rs up to :1753 is the same at F1 and F2. Later traffic.rs lines, and lines in `traffic_tests.rs` and `default.toml`, are F2's. At F2, traffic.rs below :1753 moves 14 lines down, `traffic_tests.rs` below :29 moves 5, and `default.toml` below :67 moves 1.
- **Another vehicle's driver values.** T-2249's `room_after` reads them from the step's start, as `old.cars[j].driver.min_gap` (F2 :1777). The new check of followers reads their values the same way.
- **The pages.** The README is now a2677153…: rule 17 is at :64, Limits at :85-91 and the T-2107 gap line at :274. `driving.md` now ends "The detail" with "The room after a junction" (:78-91).

**Tree fingerprint.** The command is at `project/reviews/T-2151/baseline/README.md:16`, run in `driving-simulator/`. It gave `cadf1e9266d3c387` over 170 files (T-2249's F2) at 19:08:57Z and 19:26:39Z. The builder takes its own F0 after T-2249 and T-2250.

**sha256.** At 19:25Z, `shasum -c` checked again every file in plan 2's table (58 rows). All are unchanged except the README, `driving.md` and the work log. The changed and new files:

| file | sha256 |
|---|---|
| driving-simulator/crates/sim-core/src/traffic.rs, F2 (2,223 lines) | 9b36b91d55af7fefb6ec5cc03b4892a3886241d9fc796b252a8e8c05a753dc55 |
| driving-simulator/crates/sim-core/src/traffic_data.rs, F2 | abba2de95440fb9b47cda315214ba1560800f0f4351d0ba78c5226fb59cba4ae |
| driving-simulator/crates/sim-core/src/traffic_tests.rs, F2 (5,863 lines) | 43707142ac0ce140ba95557cf33062df05ea6327f2a6b9798ec8365b62b6f659 |
| driving-simulator/data/traffic/default.toml, F2 | 9288b77252541b9613f5c0e7e89243eba08610774f6d9ead4646148ca15b2252 |
| .git/…/sim-extra/T-2249/build/manifest-F2-cadf1e9266d3c387.txt | cadf1e9266d3c3870f0133fdb732425da526b3766db14b16828f1aa30d43b2c0 |
| docs/driving-simulator/sim-traffic/README.md (19:18Z) | a2677153c7d3d9bd59d057d728a6e68af84d90709c20894cb67af1bd22906a24 |
| docs/driving-simulator/sim-traffic/driving.md (19:18Z) | 7ad22d5d78c59d591a1adf476b35fbfdb414241f0e17d5f87cf014dfa8220c54 |
| project/work/T-2107.md | 01df3620dd1f306ea5e2147c6438bd0895e820b3052c3e5794d43bcfa41c5490 |
| project/reviews/T-2107/plan-2.md | 34cd629b4e9135be586f08d496c4cd0d3c8d11460d6232ce2dff9b8227e3c7fe |
| project/reviews/T-2107/plan-2.answer.json | eefeacca154e70fe36f5d7c774e718906bd6c753361b234615766b59de703cbd |

The F1 versions of these four simulator files are plan 2's rows; traffic.rs at F1 is c6c15f7e…, with 2,209 lines.

## Changes since round 2

Round 2 found three medium disagreements and four missing items. Six of the claims it checked did not hold, and it named five risks. Each point is answered here, with the section that carries the change. Plan 2's answers to round 1 still stand: they are in its "Changes since round 1" (`project/reviews/T-2107/plan-2.md`).

### The three disagreements

**1. Braking across the first step.** The check is now made at the end of the step in which a change begins. That is the first moment a follower sees the changer (section 2, "How it chooses a gap").
- **The changer's own step.** Its decision for the step is worked out as it will be if the change begins. Plan's own code runs on the route the rewrite will leave, with the leader in its old lane added. The step's own integration (traffic.rs:328-345) then gives its speed and place at the step's end. That code moves into one function, which the step and the check both call. A change begins only if that decision brakes no harder than the changer's own comfortable deceleration. So an emergency stop behind a leader in its own lane refuses the begin.
- **Each follower's step.** Its speed and place at the step's end are taken at their most demanding. Its speed grows by its own maximum acceleration for one step, and its place advances by the distance that gives. The driver model never exceeds that acceleration (`idm`, traffic.rs:1446-1466), and the room clamp only lowers it (:339-345). Its desired speed is the lower of the one on its link and the one on the next link of its route, if it reaches that link within the step.
- **The test.** At the step's end, each follower's acceleration behind the changer is worked out by the driver model with the follower's own values. It must be at least minus the follower's own comfortable deceleration, with no allowance.
- **Why it holds.** The driver model's acceleration falls as the follower's speed rises and as the gap shrinks, and it rises with the leader's speed. So the follower's acceleration in the next step is at least the one checked.
- **Rule 20 holds.** The check reads the snapshot and the changer's own decision, never a vehicle written in the step. A follower's values come from the step's start through `old.cars[j]`, as T-2249's `room_after` reads a gap.
- **The reviewer's reproduction is refused twice.** The changer's own bound refuses it, since the changer brakes at 9 m/s². The follower test alone refuses it too: with the follower's speed grown by its 1.8 m/s², its acceleration after the step is −2.13 m/s², below −2.0.
- **Tests.** T2 walks scenes near the threshold where the changer brakes moderately. It also walks the reviewer's scene, with seeded variants of emergency braking behind the leader in the changer's own lane. It asserts both bounds with no allowance beyond f64 rounding.
- **Mutants.** M-first judges followers at the step's start, as plan 2 did; M-own drops the changer's own bound. Each turns T2 red (section 8).

**2. Cut invariance at the last start place.** No lane-change decision compares a sum of piece lengths with a place any more (sections 2 and 3).
- **Places are measured from a run's start.** A front's progress is the lengths of its run's pieces before its own, plus its place on its own piece. Those are the very lengths its own advance subtracted from its place as it passed them (traffic.rs:354-356). So they cancel, and a cut leaves only f64 rounding in progress, under a nanometre.
- **What plan 2 did.** It measured places from the run's end, which adds every later piece's length. A run's length rounds by about 5 mm on a kilometre cut every metre.
- **The comparisons.** Every window edge, the last start place and the place where the signal starts are worked out from fixed points: the two runs' end points, the crossings' corners and the end points of pieces with lines. Each is compared with the front's progress.
- **The other run.** A place on the other run is found from the same progress, less the geometric offset of the two runs' starts. So a gap between a changer and a road user on its target is walked between places tied to the runs' starts, and the piece lengths cancel there too.
- **Rule 13 is kept as written.** Nothing is decided per stretch of a lane or by an id, and no lane-change answer reads a stretch's length.
- **What a cut can still move: the vehicle's own motion before a decision.** The step already reads two lengths that a cut rounds:
  - the length of a densified junction path the vehicle came from (micrometres);
  - the distance to a line or bend it brakes for (up to millimetres on a long run).
  
  A decision can then fall one tick apart, but only where the vehicle is that close to an edge in the tick its gap opens or closes.
- **Today's step has the same exposure** at every threshold: an amber's start, the stop zone, the decision distance. The cut test keeps it on its seeds. This plan adds decisions of that kind, but no new kind of distance.
- **No construction removes it for the lane change alone** while the step's other distances read sums of piece lengths. If the reviewer reads rule 13 as forbidding it, the question belongs to the whole step. The session then raises it as a decision instead of building; follow-up F5 names the question.
- **Tests.**
  - J2 now runs on S3 with its lanes cut unequally. The front sits exactly on the last start place by its progress, and the gap opens or closes in that tick.
  - T3L puts the same boundary on a diagonal run a kilometre long, where plan 2's measure would differ by millimetres.
  - Mutant M-end, which measures places from the run's end, turns T3L red.

**3. Repeated misses.** Each redraw now has draws of its own (section 4).
- **The counters.** `draw`'s counter becomes 64 bits wide. The route walk uses counters 8, 9 and 10 + n; a vehicle's g-th redraw takes each such counter c as (g << 32) + c. With g = 0 that is today's counter, so every arrival and every route drawn today stays the same byte for byte.
- **The saved count.** The car keeps its count of redraws, `redraws`, in its state and its snapshots. A second miss draws from generation 2, never from the generation-1 draws that chose the turn it missed.
- **Test T4c** looks at identities whose generation-1 route needs a change at the next junction. It draws their generation-2 turn there and checks its shares against the test's own pick. It also drives one such vehicle through two misses, with a snapshot between them.
- **Mutant M-generation**, generation 2 reusing generation 1's counters, turns T4c red.

### The four missing items

1. **T3L compares through geometry.** A cut appends pieces, which changes the ids of runs' last pieces (`transform.rs:34-40`). So T3L matches each ChangeRun of a cut world to the plain world's by its runs' four end points and its side. It compares their geometric values and every window bit for bit. It compares lane ids only through the points they name (section 8).
2. **G1 follows the step's order.** The pass runs at the start of a step, before anything moves. So a front that reaches the run during step t is first seen by the pass of step t + 1. The first state that shows the signal is t + 1, and a change can begin no earlier than step t + 61. States t + 1 to t + 60 show the indicator with the body still in its lane: 60 states. G1 asserts exactly that (sections 2 and 8).
3. **The figures, corrected.**
   - Braking adds the curve's slope times the actual deceleration to the sideways acceleration. At the step's 9 m/s² that is about 1.0 to 1.2 m/s², not 0.3 (section 2).
   - T4's blocker is not past every window. It holds each place of each window, by being ahead of the changer or beside it (section 4).
   - R11's "1 in 2,300" was an estimate, not a measurement, and it is gone with R11.
   - The rounding is quoted as the reviewer measured it: about 5 mm on a kilometre.
4. **The candidates' growth.** Rule A refuses only a middle lane as a target. So a candidate in the middle of three lanes may add both outer lanes, and a run's candidates can grow to every lane going that way. On two-lane roads they at most double (sections 5 and 10).

### The six claims that did not hold

- **"Braking adds at most y′·b, about 0.3 m/s²."** Corrected: braking adds y′ times the actual deceleration (missing item 3).
- **"The start-of-step check bounds the next step at −b − 0.05."** Replaced by the check at the step's end, with no allowance (disagreement 1).
- **"The whole ChangeRun table is the same bit for bit across cuts."** Only its geometric values are; its lane ids are not (missing item 1).
- **"Fixed windows and a 10 cm margin keep outcomes across cuts."** Withdrawn: a margin protects clearance, not a decision (disagreement 2).
- **"2³¹ + n gives every later miss an unused draw."** Replaced by generations (disagreement 3).
- **"The blocker's rear at 39.5 m is past every S3 window."** Corrected: the slower vehicles' windows end at 42.7 and 43.7 m. The blocker still holds them, through the ahead and beside tests (missing item 3).

Two more points from round 2's notes:
- **The page count.** Section 11 names seven pages, and section 13 now says seven.
- **stood and waiting_since at a redraw** are no longer said to be zero in general. Both are kept, whatever their values. They belong to the junction ahead, which neither a begin nor a redraw changes, as the step's own rule says (traffic.rs:361-362).

### The five risks

1. **The prerequisite builds.** T-2249 is at F2, and its final room handling has been read (R0). The builder reads both builds' final code again before the first edit.
2. **A shared walk.** The geometric overlap check, the independent junction walk and O1 all stay (R1).
3. **Performance.** No cost is claimed for lane changes. The long runs' wall times are kept as evidence, and follow-up F3 measures the cost (section 10).
4. **Re-recording.** F0 stays as it was, and each first divergence is explained before anything is recorded again (section 9).
5. **Size and motion.** The 2,500-line gate is checked as soon as the change compiles. The checks that need a window, and are not run, are named (R4, R2).

### Found by the planner since round 2

1. **T-2249's F2 and its pages** (see Base above). The README's size budget is now tighter (R6).
2. **StepReport's fields** are `arrived`, `entered` and `left`. Plan 2 said "like `gone`", which names none of them.
3. **A begin needs 3 m/s or more**, so a beginning driver stands at no line. The standoff gives no grant to a moving driver: its winner is a driver standing at its line (traffic.rs:1342-1345). So no stale path index passes from a junction decision into the rewritten route, even where decide_m reaches into a window.
4. **The map keeps each run's first piece**, `run_first`, beside `run_last`, since progress is walked from a run's first piece.

## 1. Is it still needed

Yes, and nothing has delivered any part of it. Both rounds confirmed this reading.

- Rule 7 of the traffic's page (README:54) says a driver "never moves into the lane beside".
- The Known gaps line at README:274 is marked T-2107.
- The route walk (`route`, traffic.rs:892-1041) lets a vehicle choose among lanes side by side only at its entry (rule 1, README:46). After that, its candidates are only the lanes the drawn turn's paths lead into (:1019-1029).
- On the district this hides real turns. The district's only entries are the main road's two northbound lanes (`traffic_tests.rs:1931-1936`).
  - At the signals with left-turn lanes, a straight path starts only from lane 1 (`junctions.rs:119-121`).
  - So every vehicle that goes straight at J(-400) is in lane 1 on the stretch to J(-500), called S3 below.
  - The left into Mill lane at J(-500) starts from lane 0 (:123). No vehicle from the south ever takes it.
  - Likewise, a vehicle in lane 1 at J(-600) can only turn right (:122).

Test T8 shows both on F1 (section 8).

The brief's line in slice 4 (step 7, `slice-4.md:95-96`) is "a change of lane by other drivers where a route needs it, with a safety check and no overtaking". This plan does exactly that. Pedestrians are the other half of step 7 and stay out.

## 2. The model (brief point 1)

Words used below:
- **Run:** lanes joined end to end, as the route walk follows them (traffic.rs:931-944). Its **first piece** is the lane after a junction path, and its **last piece** the lane before the next junction.
- **Source** and **target:** the run a driver changes from and the run it changes to.
- **Progress, x:** how far a front has come along its run. It is the lengths of the run's pieces before the front's own, walked from the run's first piece, plus the front's place on its own piece. Those lengths are the ones the vehicle's own advance subtracted as it passed them, so a cut leaves only f64 rounding in progress.
- **The shared stretch, from x_start to x_end:** where both runs lie, measured on the source's chord. It runs from the later of the two runs' starts to the earlier of their ends, each projected on the chord.
- **a0:** the target's start projected on the source's chord, at most 5 cm from 0. A source place at progress x lies beside the target place at progress x − a0.
- **L:** the vehicle's length. **v0:** the higher limit of the two runs, times the driver's speed factor.
- **D:** the change's length. **w:** the distance between the two centre lines.
- **EDGE:** 0.1 m, the margin each window keeps at its ends (section 3).

### When a driver needs another lane

The route says so. A route that needs a change is a loose chain:
- the source run's pieces;
- then the junction path, whose `from` is the target run's last piece, not the source's;
- then the rest.

A driver needs a change while its front is on a lane, and the first junction path after its front starts from a lane other than the route link before it. The target is the run whose last piece is that path's `from`. The ChangeRun that names it (section 3) gives the side.

**When the signal begins.** The pass at the step's start (section 4) starts the signal. That happens once the car needs a change and its front's progress is at least x_end − `change_within_m`. Where the run is shorter, it happens at the first pass after the front reaches the run, as on every run of the district.
- The data value is 200 m: version 4, `[gaps]`, grade C.
- Its source line: "chosen for this slice: longer than every run of the district on which a change may be needed (the longest, the 183.5 m between J(-200) and J(-400)), so a driver may change anywhere on them; checked by T3L and the long runs".

Options weighed for the start:
- **From the run's start (no number).** Rejected: on a run of a kilometre, a driver would indicate for a kilometre.
- **From `indicator_m` (40 m).** Rejected: a change needs about D + L + 1 s, about 62 m at 50 km/h (below).
- **A number of its own.** Chosen.

**How long it signals.** The pass sets the record's `since` to the tick of its step. A change may begin only once now − since ≥ N, where N = ⌈`change_signal_s` × `TICKS_PER_SECOND`⌉. That is 60 for the data's 1.0 s.
- The state written by that same step is the first to show the signal. So states since to since + 59 show the indicator with the body still in its lane: 60 of them, at any speed. The earliest begin is in step since + 60.
- `since` is state: it is saved, restored and checked (section 6).

### How the body moves across

The body follows a smooth step. The lateral offset is y = w·(3u² − 2u³), where:
- w is the distance between the two centre lines, worked out once (section 3) and always positive;
- u = travelled / D is the front's share of the change, clamped to [0, 1].

The rear follows the same curve one body length behind: u_rear = (travelled − L) / D, clamped.

The change's length is D = v0·√(6w / `curve_lateral_mps2`).
- **The curve's own term.** Its sharpest bend, 6w/D², is at its two ends. At speed v, its sideways acceleration there is `curve_lateral_mps2`·(v/v0)². That is at most the data's 2.0 m/s² (default.toml:52): a change begins at or below v0, and the driver model never accelerates past the lane's desired speed, which is at most v0.
- **Braking adds** y′ times the deceleration, where y′ is at most 1.5w/D: 0.112 to 0.132 on the district. That gives about 0.3 m/s² at a comfortable 2.5 m/s², and 1.0 to 1.2 m/s² at the step's 9 m/s² in an emergency (default.toml:51).
- **No bound on the sum is claimed.** The box follows a drawn path, and nothing in the simulation reads its sideways acceleration.
- **`curve_lateral_mps2`** is the number the junction paths already use for the speed a curve allows. No number is added.
- **On the district's main road** (w = 3.25 m, 50 km/h, speed factor 0.85 to 1.0), D is 36.9 to 43.4 m. D/v0 = √9.75 = 3.12 s is the time the front takes to sweep across.
- **The front is across** at travelled = D. The change ends at travelled ≥ D + L, when the rear is across. At v0 that takes 3.44 s for a car at speed factor 1.0, 3.50 s for one at 0.85, 3.51 s for a van at 1.0 and 3.58 s for a van at 0.85.
- **The centre**, half-way between front and rear, crosses w/2 at u = 0.5 + L/(2D), not at 0.5.

Options weighed for the movement:

| path | new numbers | cost |
|---|---|---|
| smooth step by distance, D from v0 and `curve_lateral_mps2` (chosen) | none | 3.4 to 3.6 s at 50 km/h may look quick beside the player (risk R2) |
| a fixed time, moving across at a steady speed | one, with no source to hand | the heading snaps at both ends |
| a jump into the lane | none | the box crosses 3.25 m in a tick and can overlap |

D depends only on the run and the driver, never on the moment. So whether a change fits is known when the route is drawn (section 5).

### How it chooses a gap

The gap is read from the snapshot (rule 20) and judged by the driver model itself (`idm`, traffic.rs:1446-1466), at the end of the step the change would begin in. A change may begin in a step only when all of these hold:

1. **Signalled:** now − since ≥ 60.
2. **Placed:** the front's progress is in the vehicle's window (section 3).
3. **Speed:** `queue_speed_mps` (3.0 m/s) ≤ v ≤ v0.
4. **A moving road:** in neither lane does a road user slower than 3.0 m/s have its rear within D + L ahead of the front.
5. **No grant:** `granted` is None.
6. **Beside:** no road user on the target has a body that overlaps the changer's along the road.
7. **Its own step.** The changer's decision for the step must brake no harder than its own comfortable deceleration.
   - The decision comes from plan's own code, run on the route as the change will leave it: the target pieces from the front's place, the junction path, and road users on that path's siblings. The nearest road user ahead on the source pieces is added.
   - That decision's acceleration and room give the changer's speed and place at the step's end, through the step's own integration (traffic.rs:328-345). That code moves into one function, which the step and this check both call.
8. **Behind.** This covers every road user that would then be behind the changer's rear, within the 150 m look-ahead:
   - road users on the target run;
   - road users on the junction paths into the target's first piece, and those `coming` to such a path;
   - the player's car, when it is on those links or its approach (`PlayerSeen::approach`) holds such a path.
   
   Each follower is taken at the step's end at its most demanding:
   - its speed grows by its own maximum acceleration for one step, and its place by the distance that gives;
   - its desired speed is the lower of the one on its link and the one on the next link of its route, if it reaches that link within the step.
   
   Its acceleration behind the changer at that moment, by its own driver values, must then be at least minus its own comfortable deceleration. The gap is measured along its own route to the changer's rear.
   
   The player's car counts as a vehicle of its size in its place (README rule 19), with the changer's driver values and desired speed. T-2249's `room_after` likewise gives the player this driver's gap. The player's acceleration within the step is outside the model, so the check takes the changer's maximum for it.

**Why nothing has to be assumed.**
- The driver model's acceleration falls as the follower's speed rises and as its gap shrinks, and it rises with its leader's speed.
- At the step's end the follower's real speed is at most the one taken, and its gap is at least the one taken. The changer's speed is exactly the one taken, since its step applies the same decision through the same function.
- So the follower's acceleration in the next step, the first in which it sees the changer, is at least the one checked. By the driver model, a change never makes a road user behind brake harder than its own comfortable deceleration when it first reacts. Later steps are ordinary following.
- Plan 1 bounded the desired gap s*, which needed v ≤ v0 and a ≤ b; the data enforces neither. Plan 2 checked at the step's start, which missed the changer's braking and the follower's advance in that step (round 2's reproduction).

This is MOBIL's safety criterion (Kesting, Treiber and Helbing 2007), applied at the end of the step the change begins in, with each road user's own b as its b_safe. MOBIL's incentive part is not used: the route decides when to change.

Options weighed for the gap:

| gap rule | new numbers | cost |
|---|---|---|
| A. MOBIL's safety criterion at the step's end, each road user's own b as b_safe (chosen) | none | strict: in dense traffic more changes are missed (the long runs count them) |
| A′. the same at the step's start (plan 2) | none | a follower may need more than b one step later (round 2: −2.086 against −2.0) |
| B. the desired gap s* both ways (plan 1) | none | proves the bound only at or below v0 and with a ≤ b, which the data does not enforce |
| C. MOBIL with the paper's b_safe of 4 m/s² | one, from motorway studies | a follower may brake past its comfortable deceleration, which looks rough beside a learner |
| D. a fixed gap acceptance: a lead and a lag gap in seconds | two at least | ignores the speed difference: a fast follower closing in passes the test |

**Rule 22 is not touched.** The gap is the changing driver's own check. No road user gives way to it, and nobody's priority is decided between two road users. So it is not a second place that decides priority, which rule 22 of the system model forbids (`system-model.md:250-256`). The page says so in one sentence (section 11).

### How the snapshot places a body on two lanes

One function, `body_on(map, car, length)`, gives every link a body covers as (link, rear, front). Both are metres from that link's start, not clipped: a rear may be negative and a front past the link's end.
- First come the route's links, from the front's piece back to the rear's, as `covered` and the registration loop walk them today (:1085-1101, :1217-1236).
- Then, for a begun change, come the source pieces, from the one under the front back to the one under the rear. They are found by walking from the source run's first piece by the front's source progress, which is its target progress plus a0, and by that less L.

Who reads it:
- `Snapshot::of` registers the values unclipped, as its loop does today. So a follower in either lane follows the changer.
- `covered` clips each pair to [0, the link's length], as today, for `band_excess` (:638-672).
- The Checks keep their own walk (traffic_tests.rs:427-447). They extend it with the source pieces by the test's own arithmetic (section 7).

The box's pose blends the two runs' points at the same place along the source's chord:
- front = the source point at progress x, plus (the target point at progress x − a0, less the source point) × smooth(u);
- rear = the same at x − L, with smooth(u_rear).

At travelled = 0 the pose is the source's, as before the begin. At D + L it is the target's, as after the end. The box lies along the chord from rear to front, as `centre_of` does today (:1065-1082), so its heading turns a little toward the new lane and back. No `TrafficMap` is needed for the pose: D is kept in the record, the road network gives both runs' points, and a0 comes from the runs' first points.

### How the leader is found during a change

The driver follows the nearer of two leaders:
- the nearest road user ahead along its route, as today (`plan`, :1625-1670): on the target pieces, the junction path and the path's siblings;
- while travelled < D, the nearest road user ahead on the source pieces, from the front's source place to the source run's end.

The hard room clamp (:339-345, through `Decision::room`) takes both. Lower speeds ahead, crossings and the junction decision read the route as today, which is now the target's.
- From travelled = D the front is across, and only the route's leader counts.
- In the step in which a car begins, both leaders count already.

### What forbids overtaking

- A change is made only toward the lane the route needs. There is no change for its own sake, and none to pass.
- A driver changes at most once on a run, and never back. The rewrite joins the route up again (section 6). A route drawn again after a miss adds no change on the run it is drawn from (section 4).
- Until its front is across, the driver follows the nearest road user ahead in both lanes. So it cannot pass anyone ahead in either lane. After that it is in the new lane, behind its leader there.
- **Rule A.** A run with a lane the same way on its far side, anywhere along it, is never a target. This keeps two drivers from opposite sides moving into one middle lane in the same step. No generated world has three lanes each way today.

**Two changes in one step are either safe or refused.** Each case was walked against the rules above, and tests S1 and S2 cover them:
- **Two drivers in one lane, one behind the other, both changing.** The one behind keeps following the one ahead in the old lane, and then sees it in both lanes.
- **Two drivers swapping lanes.** Each sees the other on its target, where the other is registered on its own lane. So each judges the gap the other leaves; a follower that begins its own change in the same step accelerates no harder than the maximum the other's check took for it.
- **Two drivers level with each other.** Both fail the beside test.

## 3. Where lanes may be changed (brief point 2)

**Worked out once.** `TrafficMap::new` (traffic_map.rs:239-389) also works out:
- `run_first` and `run_last`: for each lane, its run's first and last pieces;
- the ChangeRuns: for each run that ends before a junction and each side, at most one, kept by the source's last piece and the side.

Terms used here:
- P0 and P1 are the source run's first and last centre-line points, and u = (P1 − P0)/|P1 − P0|.
- along(Q) = (Q − P0)·u is a point's place along the source's chord.
- l(Q) is a point Q's offset from the source's chord, with `Location::offset`'s sign.
- Q0 and Q1 are the target's first and last points.

A ChangeRun exists only when all of these hold:
1. **After a junction.** Both runs begin at a junction path's end. So no change is ever made on a run where vehicles enter, and arrivals never meet a changing body.
2. **Named beside.** The source pieces that name a lane the same way on that side (`Side::beyond`, road-network lib.rs:49-64) all name lanes of one run, and at least one does. A cut can leave a median where its neighbour does not name the piece back (`with_one_lane_cut`, traffic_tests.rs:2007), so the other pieces may name none.
3. **Plain chains.** In both runs, each piece but the first has one lane before it, and each but the last has one lane after it.
4. **Straight.** Every centre-line point of each run lies within `ABREAST_M` = 0.05 m of its own chord.
5. **Abreast.** |along(Q0)| ≤ `ABREAST_M` and |along(Q1) − |P1 − P0|| ≤ `ABREAST_M`. Both runs start after one junction and end at the next one's line.
6. **Parallel, on its side.** |l(Q0) − l(Q1)| ≤ `ABREAST_M`, and both offsets have the side's sign: positive for right, negative for left.
7. **Rule A.** No target piece names a lane the same way on its far side.
8. **Real.** w = (|l(Q0)| + |l(Q1)|)/2 > 0, and the limit below is positive.

Its values:
- `side`, `source_first`, `target_first`, `target_last` and w;
- a0 = along(Q0); x_start = max(0, a0); x_end = min(|P1 − P0|, along(Q1));
- `limit`, the highest limit (`TrafficMap::limit`) of all the pieces of both runs;
- `forbidden`: the stretches no changing body may cover, as intervals of along on the source's chord, merged where they touch within 1e-3 m:
  - each pedestrian crossing that names a piece of either run, from its four corners (`Crossing::area`, road-network lib.rs:157-162);
  - each source piece whose line toward the target is not `Broken`, from its first and last points. A line that may be crossed only from the other side counts as solid (`Side` and `Line`, road-network lib.rs:41-54; the symmetry check allows one-sided lines, :332-359).

**What a cut changes.** Every geometric value comes from points a cut keeps, or from properties a cut copies:
- the runs' end points and the crossings' corners;
- the end points of pieces with lines. A cut splits such a piece at a point both halves share, so merging gives the same stretch;
- the lines themselves, which cut pieces clone.

So the geometric values are the same bit for bit however the lanes are cut. The lane ids are not: a cut appends pieces, and the ids of runs' last pieces change (`transform.rs:34-40`). Tests compare ChangeRuns through the points their ids name (T3L).

The straightness test reads every point. The points a cut or densify adds lie on the original segments to within f32 rounding, about 1e-4 m at 1 km. So only a run whose own bend comes within that of 5 cm could flip: a straight road is off by nothing, and a bend by metres.

**Per vehicle.** Pure functions in `traffic_map.rs`, given only numbers: the ChangeRun, L, the speed factor and `curve_lateral_mps2`.
- D = v0·√(6w/a_lat).
- The front may begin at progress x0 when x_start + L + EDGE ≤ x0 ≤ x_end − D − L − EDGE, and the span [x0 − L − EDGE, x0 + D + L + EDGE] meets no forbidden stretch.
- x_last, the window's largest x0, is the last place a change may begin.

What each bound does:
- **x0 ≥ x_start + L + EDGE:** the rear has left the junction path behind, on both runs.
- **x0 ≤ x_end − D − L − EDGE:** the rear is across before the front comes within EDGE of either run's end.
- **The span:** no part of a changing body is ever over a crossing, or beside a line it may not cross.

So no part of a changing body is ever on a junction path. EDGE covers the gap between progress, measured along the pieces, and along, measured on the chord. A polyline is never shorter than its chord, and test D3 holds the excess under 1 cm on every ChangeRun of the district and of T3L's worlds.

**The vehicle's own place.** The car's progress is compared with the window, and the piece lengths cancel in it (section 2). So a cut changes a comparison only through the vehicle's own motion before it (R11).

**The left-turn lanes.** The approach to the signals at J(-400) has a solid line between lanes 0 and 1 for its last 40 m (`lanes.rs:305-311`; `district.toml`, left-turn lanes of 40 m). That stretch is forbidden. So a driver who needs the left-turn lane, or needs to leave it to go straight on, changes before the solid line.

**The district's windows**, estimated from `lanes.rs:145` and the district's widths; the builder's tests assert the real ones:
- **S2**, from J(-200) to J(-400): about 183.5 m, with its crossing at about 90 to 94 m and the solid line over its last 40 m.
  - a car at speed factor 1.0: x0 from 4.5 to 42.1 m;
  - a van at 1.0: from 5.5 to 41.1 m;
  - a car at 0.85: from 4.5 to 48.6 m, and again from 98.5 to 102.1 m;
  - a van at 0.85: from 5.5 to 47.6 m, and again from 99.5 to 101.1 m.
- **S3 and S4 northbound**: about 85.1 m each, with no crossing and no solid line.
  - a car at 1.0: from 4.5 to 37.2 m; a van at 1.0: from 5.5 to 36.2 m;
  - a car at 0.85: from 4.5 to 43.7 m; a van at 0.85: from 5.5 to 42.7 m.
- **S3 southbound** ends in the solid line and is about 85 m long, so no change fits there. The southbound left at J(-400) stays only for drivers already in lane 0 (Limits, section 12).

With the 60-tick signal, the earliest begin is about 12 to 14 m into a run, after a straight path at the desired speed. The last place lies 41 to 49 m before the line.

**Rule 13 (a cut changes nothing).** The geometric values and every window are the same bit for bit; T3L asserts them through the points the ids name. Every lane-change decision compares a vehicle's progress with them. Section 12 names what a cut can still move: R11.

## 4. A driver who cannot change in time (brief point 3)

**The pass.** At the step's start, before `Snapshot::of` (traffic.rs:322), one pass looks at each car alone. It reads nothing of any other road user, so it keeps rule 20. For a car on a lane that needs a change and has not begun one:
- **A miss.** If its progress is past x_last, or its window is empty, its route is drawn again (below). Its amber, its grant and its record are cleared, and the report lists it in `missed`.
- **The signal.** Otherwise, if its progress is at least x_end − `change_within_m` and it has no record, the record starts with the side and `since` = now.

Then the snapshot is taken of the cars as the pass left them. So every decision of the step reads the redrawn route: the amber (`amber_now`, :1472), the junction (`junction`, :1514, cached in the snapshot) and the plan.

**The redraw.** The route becomes `route[..step]`, followed by the walk from the front's piece (section 5), with three differences:
- its only candidate is its own lane;
- no lane beside is added on that first run;
- its draws belong to the vehicle's next generation. The car's `redraws` goes up by one, to g. Every draw of the walk then takes counter (g << 32) + c, where c is the counter the arrival's walk uses: 8, 9, or 10 + n for the turn at junction n. Here n counts the route's junctions from its first, the junction paths in `route[..step]` included.

So each turn drawn again comes from draws that no earlier walk of the vehicle used, and no other vehicle uses. A first miss draws from generation 1, never from the arrival's draw that chose the missed turn. On S2, after a missed left at J(-400), that draw would always land on right (T4b). A second miss draws from generation 2, never from generation 1's (T4c).

**What it keeps and what it forgets.**
- **The route's indices.** Up to the run's last piece the route is what it was, so `step`, `s` and the next path's index stay. Everything after the next path is new.
- **The amber** is cleared. The new path's amber is then decided like any amber first seen: the driver goes on only if the amber begins in that very step and the other conditions hold (:1488-1494).
- **The grant** is cleared: it named the old path's index.
- **`stood` and `waiting_since`** are kept, whatever their values. Both belong to the junction ahead, as the step's own rule says (traffic.rs:361-362), and the redraw keeps that junction and the driver's line. On the district both are 0 and None there, since a miss falls about 40 m before the line. The plan does not rely on that.

The driver never stops to wait for a gap, and nobody waits for ever because of a change.

Options weighed:

| rule | cost |
|---|---|
| keep the lane, draw the rest again (chosen) | what is driven can differ from what was drawn; round 1 rules that rule 19 allows it |
| wait at the end of the window for a gap | the player standing in the target lane holds the driver for ever; two drivers swapping lanes on S4 can stand level and block each other for ever; fails acceptance 4 |
| wait, then draw again after a time | the same dependence as the chosen rule, only later, plus a number with no source |

**Rule 19, as round 1 ruled.** Rule 19 says: "Who arrives where and when, with which route, vehicle and driver, does not depend on what the player or another road user does" (`system-model.md:232-240`). The reviewer reads it as allowing the route drawn at arrival to be kept while a keyed fallback is chosen later. The arrival records stay as drawn, and every draw stays keyed. So no decision is raised, and rule 19's Kept by gains one sentence (section 11).

**The blocked-lane tests** are T4, T4b and T4c (section 8):
- **T4.** The player's car stands in S3's lane 0 at [1.625, −450.0], facing north. Its rear is about 39.5 m into S3 and its front about 44 m in.
  - At every window place before 39.5 m, the player is ahead within the change's length (condition 4). At every place after it, the player is beside (condition 6). So no window place passes, for any kind or speed factor.
  - A driver in lane 1 that needs lane 0 for the left into Mill lane never begins and never falls below 3 m/s. It is redrawn just past its x_last and goes straight at J(-500).
- **T4b.** S2's lane 0 is blocked by standing cars, and a driver in lane 1 needs the left at J(-400). After the miss, its turn is drawn among straight and right by counter (1 << 32) + 11.
- **T4c.** One vehicle misses twice, with a snapshot between the misses.

Each redrawn route equals the walk run in the test from the driver's own lane, with its generation.

## 5. Routes (brief point 4)

`route` (traffic.rs:892-1041) gains four parameters:
- the junctions already passed;
- the vehicle's length;
- its speed factor;
- its generation: 0 at arrival, and the car's `redraws` for a redraw, which also walks from its own lane alone.

`schedule` (:859-890) already draws the kind and the driver before the route, so it passes them in.

The walk changes in four places:
1. **Lanes beside.** After the place filter (draw 8, :958-968), lanes beside are added for each candidate in order, left then right.
   - They are added only on runs after the walk's first. In `schedule` the first run is an entry run, and in a redraw it is the current run.
   - A lane beside is added only where a ChangeRun exists for the candidate's run and side, and the target is not already a candidate.
   - The vehicle's window there must also hold a stretch at least v0·DT long, beyond both x_start + L + EDGE and the place its signal would end at v0. That place is the signal's start plus v0·`change_signal_s`.
   - The added link is `(candidate, Link::Lane(target_last))`, marked as a step into the lane beside, so the trace drops it (:1031-1040).
   - A candidate may gain one lane on each side. A lane in the middle of three may gain both outer lanes, since rule A refuses only a middle lane as a target. So a run's candidates can grow to every lane going that way; on two-lane roads they at most double.
   - The stretch is an estimate, made only so that a change is offered where the driver can make it at its desired speed. The tick rule decides when it begins (section 2).
2. **The kinds.** The kinds of turn are collected in path order, as now (:994-1018). The lanes' own paths come first, so their turns are listed first.
3. **The chosen paths.** These are the lanes' own paths for the drawn turn. Only if the lanes' own paths do not offer that turn are the paths of the lanes beside taken. So a change is drawn only for a turn the vehicle's own lanes do not offer.
   - In the branch after `max_junctions` (:984-993), the best path over all is kept, the lanes' own first when they reach it too.
4. **The trace.** The trace drops marked links. The route then runs from the source run's last piece straight to the junction path: the loose chain of section 2.

**Every draw of a walk** takes counter (g << 32) + c, where g is the walk's generation. With g = 0 that is today's counter (section 4).

What it does to the district:
- **The first two junctions do not change.** On S2, both northbound lanes are already candidates after going straight at J(-200), so the test at traffic_tests.rs:1926 still holds.
- **J(-500), northbound in lane 1:** the left into Mill lane is offered, by a change on S3. Among the turns offered, left is 0.2 / 0.8 = 0.25 and straight 0.75.
- **J(-600), northbound in lane 1:** the left is offered by a change on S4. Among the turns offered, each is 0.5, if both are offered there.
- **Vehicles circling back** onto the main road change where their next turn needs it.
- **Networks with one lane each way** are unchanged byte for byte, so the large grid is the control.

**Arrivals stay independent (rule 19, acceptance 3).**
- The schedule (`schedule`, `headway`) reads only keyed draws. Lane changes never touch an `Arrival`.
- No change is made on an entry run, so `room_to_enter` never sees a changing body.
- A redraw changes the vehicle's own route, never its arrival record.
- The geometric values and the windows are the same bit for bit on a cut network. So routes drawn there are the same (`the_arrivals_routes_do_not_depend_on_how_the_lanes_are_cut`, traffic_tests.rs:2052).

**T-2229's helpers change with the class.**
- `route_problem` (traffic_tests.rs:1860-1885) accepts a Lane-then-Connector step where the table holds that loose step and the arrival's own window on it is not empty.
- The share tests at :1926 and :2153 keep their counting.
- The test at :2245 runs on a grid with two lanes each way and now meets loose chains, which it checks through `route_problem`.
- These are changes of the class, not fits (rule 25). The handoff lists each.

## 6. State, step and restore: the code by file

**`traffic_map.rs`**, vehicle-free, about +280 lines (507 to about 790):
- `run_first`, `run_last`, the ChangeRun table and `ABREAST_M` (section 3);
- the per-vehicle functions: the change's length, the window, x_last, and the smooth step 3u² − 2u³;
- the progress of a place, walked from its run's first piece, and the place at a progress, walked forward from it. `body_on`, the pass and the rewrite all use these two walks;
- `joined` and `loose_step`, the two tests of a route's chain.

Every function takes the road network, the table and numbers, never a `Car`, a `Driver` or a `Snapshot`. The file keeps clear of the word "extern" (`tests/traffic_modules.rs`), and of `TICKS_PER_SECOND`, which `traffic_map_alone.rs` does not give it.

**`traffic.rs`**
- **`draw`** (:67-77): its counter becomes `u64`, and `counter.wrapping_add(1)` replaces `u64::from(counter) + 1`. Every counter of today keeps its value, so every draw of today is unchanged. Callers that pass a literal compile as they are. `schedule`'s closure and the route walk widen their counters.
- **`Car`** (:129-151) gains two fields:
  - `lane_change: Option<LaneChange>`, where `LaneChange { side: i8, since: u64, begun: Option<Begun> }` and `Begun { source: LaneId, length: f64, travelled: f64 }`. Here `source` is the source run's last piece, and `length` is D.
  - `redraws: u32`, the vehicle's generation. Any value is a valid key, so the restore check needs nothing for it.

  No cursor is kept: places follow from the route and progress. D is kept because `view` and `vehicles` have the road network and the data, not the table.
- **`StepReport`** (:180-185) gains `began`, `missed` and `cut_short`. They are (identity, tick) lists, sorted by identity like `entered` and `left`. As today, nothing of it is state.
- **`Traffic::lane_changes`**, public, for the tests' checks. For cars with a record or a redraw it gives (identity, side or 0, travelled if begun, redraws), in storage order.
- **The pass** (section 4): a function of one car, called at the start of `step` (:319), before `Snapshot::of`.
- **`advance(v, decision, emergency) -> (v, ds)`**: the step's integration (:328-345), moved into one function that the step and the begin's check share.
- **`plan`** (:1581-1731) now runs on a car it is given (`plan_on`). So the begin's check can run it on the car as the rewrite leaves it, with the old lane's leader added. `plan(i, …)` calls it with `old.cars[i]`.
  - For a signalling car, `plan` also decides whether it may begin (section 2). For a car beginning or changing, it takes both leaders.
  - `Decision` (:1434-1442) gains `begin`. When a change begins, the decision returned is the one the check judged.
- **`step`** (:319-444), per car, in order:
  - the plan;
  - a begin's rewrite (below);
  - the advance by `advance`, with `travelled` grown by the same distance;
  - the end at travelled ≥ D + L, which clears the record;
  - if the front reaches a path while a change is under way, the end too, listed in `cut_short`. This cannot happen from inside a window, and the Checks fail on it.

  It reports `began` with the rest.
- **The rewrite at a begin.**
  - k is the route index of the piece under the rear, and j that of the source run's last piece.
  - The route becomes `route[..k]`, then the target pieces from the one beside the rear (at target progress x − a0 − L) to `target_last`, then `route[j+1..]`.
  - `step` and `s` become the target piece and place at the front's target progress, x − a0, walked from `target_first`.
  - The next path and its signal group are unchanged, so a cached amber stays valid. `granted` is None (condition 5). `stood` and `waiting_since` are kept: they belong to the junction ahead.
  - The step does not read the cached junction decision's path index for a moving driver (finding 3 above).
  - The jump left behind lies behind the rear and is never walked. The registration walks only the body's length back from the front, and the restore check holds that length on target pieces.
  - The junctions passed stay countable, since only lanes are replaced.
- **`body_on`, `covered`, `centre_of`:** the walk and the blended pose (section 2). `covered` becomes `body_on` clipped. The registration loop of `Snapshot::of` (:1217-1236) calls `body_on`, so the walk is written once.
- **`indicator`** (:1134-1152), called by `view` (:509): the record's side while there is a record, otherwise the turn within `indicator_m`, as now.
- **`Traffic::check`** (:755-818) gains `now`: `State::check` passes `self.tick` (lib.rs:185), and the tests pass their run's tick. It refuses, in this order:
  1. a driver of a car or of a waiting arrival with a value that is not finite or not positive;
  2. a record whose `side` is not −1 or 1, or whose `since` is after `now`;
  3. a record on a car whose front is on a path;
  4. for a begun change, three things, in order: `source` not below the number of lanes, checked before any lookup; no ChangeRun for `(source, side)`; a front piece whose run's last piece is not that ChangeRun's `target_last`;
  5. D not finite, not positive, or more than 1e-9 m from v0·√(6w/a_lat);
  6. `travelled` not finite, negative, or at least D + L;
  7. a begin place off the shared stretch. The begin place is the front's source progress (its target progress plus a0) less `travelled`. It is refused if it lies before x_start + L + EDGE, or past the vehicle's x_last, by more than `ROUNDING_M`;
  8. a body whose length behind the front is not all on target pieces;
  9. a signalling record on a car whose run does not end in a loose step to that side;
  10. a route that is not a chain: checked from the front on for a car, and whole for a waiting arrival. Each step must be joined, or be a loose step Lane(l) → Connector(c), where l is its run's last piece and the table holds a ChangeRun from l whose `target_last` is c's `from`.
- **Test-only helpers.**
  - `decide` (:2073) and `explain` (:2124) apply the pass to a copy of the cars before their snapshot, and `explain` tells the change and which condition refused it.
  - `damage` (:2174-2210) gains the 23 cases of test RC.
  - New helpers: a setter for `since`, a reader of a car's progress, and a placer by progress for J2 and T3L.
- **The doc comments** of `route` (:892-900) and of the file's rules say what changed.

**`traffic_data.rs`.** `Gaps` (:41-61) gains `change_within_m` and `change_signal_s`, each with a doc comment. Both join `check`'s list of positive finite values (:143-158).

**`snapshot.rs`.** `FORMAT_VERSION` goes from 11 to 12 (:19). Its note at :10-18 gains "12 a vehicle's lane change and its redraws, T-2107". If another build has bumped it first, it takes the next number. The replay's own format (replay.rs:28-32) is not touched, since it carries snapshots as bytes.

**`lib.rs`.** `State::check` passes `self.tick` to `Traffic::check` (:185). Test RC goes into its test module, beside `a_snapshot_with_traffic_the_data_does_not_fit_is_refused` (:726-765).

**`data/traffic/default.toml`, version 3 to 4.** Its lines are F2's.
- The version note at :37-40 gains: "4: T-2107: change_within_m and change_signal_s, the lane change's distance and signal time."
- `change_within_m = 200.0` goes under `[gaps]` (:57-71), commented "the signal for a lane change begins this far before the junction's line". It is grade C, with the source line of section 2.
- `change_signal_s = 1.0` goes under `[gaps]`, commented "a lane change begins only after its signal has shown this long: the rules preset's signal_min_s". It is grade C.
- The header's date sentence (:11-12) gives them their own date: "Date: 2026-11-17, every value but main_per_hour, of 2026-12-08 (T-2229), and change_within_m and change_signal_s, of <the date the builder writes them> (T-2107); the B values checked against their sources 2026-12-07."
- A source bullet joins :30-34: "The lane change's distance and signal time (T-2107): chosen for this slice (grade C), no source. change_signal_s is the rules preset's signal_min_s (data/rules/presets/default.toml:25), held at or above it by test D2; change_within_m is longer than every run of the district on which a change may be needed."
- `curve_lateral_mps2`'s comment (:52) adds: "and the sideways acceleration that sets a lane change's length (T-2107)".

The fault engine does not judge the other drivers. These numbers make them look right beside the player, who is judged:
- the indicator is shown for `signal_min_s` before moving (presets/default.toml:25: "the indicator must show the side this long before moving off, turning or changing lanes");
- only broken lines are crossed;
- no change goes through a junction, which `street.rs:385-388` would not count as a change.

The mirror look has no meaning for them: the gap rule stands in for it.

**`game/tests/traffic_frames_data.toml`.**
- The two fields are added, and its `version` goes from 1 to 2 (:20).
- Its comment at :19 becomes "# 2: the shipped data's version 4 with main_per_hour = 720."
- `exercise.rs:129-161` holds it equal to the shipped data apart from name, version and rate, so that test enforces it.

**`traffic_tests.rs`**, about +1,500 lines:
- the new tests and the Checks (sections 7 and 8);
- `long_run_on` (:677) prints and returns the change counts;
- `decisions_as_afresh` (:3673) applies the pass to a copy of the cars before its snapshot;
- a "Since T-2107:" paragraph in the file header.

**`tests/traffic_replay.rs`.** Test SR, about 160 lines, built on its helpers `new_sim`, `pick`, `Moment` and `assert_same` (:30-109).

**Size.**
- `traffic.rs` holds 2,006 production lines (module-sizes.yaml, measured 2026-12-10). T-2249's F2 adds about 14, and T-2250 about 20 to 40.
- This build adds about 400 to 500 lines: the pass, the begin's check with its second plan, the rewrite, the walk, the restore checks, the generations and the route walk's lanes beside. So the file may end near 2,440 to 2,560 lines.
- The builder counts with `count()` of `tools/module-graph.py` as soon as the change compiles, before the long runs. It uses a small script file in the evidence folder.
- Above 2,500 lines it stops: D-0096 asks for a split plan. The split it would propose moves the route walk (`route`, `schedule`, `headway`, `draw`, `Arrival`, `Driver`) unchanged into `traffic_routes.rs`, below the step, with what it reads of `Ctx` passed in. T-2230 moved the map and the data the same way. That split is its own plan and review; nothing is split in this build.

## 7. The checks (brief point 5)

`Checks::after` (traffic_tests.rs:321) keeps every check:
- The overlap check (:328-352) reads the boxes' corners from `vehicles`. So it sees the blended poses, and needs nothing new.
- The band check (:353-354) counts both lanes through `covered`.
- The clear-junction map keeps its own walk (:427-447). For a begun change it adds the source pieces, which the test finds itself: it walks from the source run's first piece by its own sums of link lengths, never through `body_on`.

New checks run after every step. Each failure names the vehicle in `0x…` form, so that `explained` (:799) prints what it says:
- "vehicle {id:#x} changing lane covers junction path {c}";
- "vehicle {id:#x} changing lane is over the crossing on lane {l}": the box's corners against the crossing's area, by `Footprint::overlaps`;
- "vehicle {id:#x} changing lane is beside a line it may not cross on lane {l}";
- "vehicle {id:#x} began a change its route did not need (to the {side})": the route before the begin must end its run in a loose step, and the side, worked out by the test from the target's points, must match;
- "vehicle {id:#x} began a second change on one run";
- "vehicle {id:#x} passed {other:#x} while changing lane": at the begin, the Checks record the road users ahead of the front within 150 m in both lanes. Until travelled = D, each stays ahead or has left the run;
- "vehicle {id:#x} began changing lane {n} ticks after its signal began, fewer than 60": the signal's start is the first tick the vehicle appears in `lane_changes` with a side;
- "vehicle {id:#x} cut a lane change short at a junction path": any `cut_short`.

**Counting.** The Checks count `began` and `missed`, and `long_run_on`'s line adds "{began} lane changes, {missed} missed".
- `long_run_on` returns each seed's figures.
- The district's tests assert that a change began on every seed.
- The large grid asserts that none began. It is the control, with one lane each way.

## 8. The tests (brief point 6)

Every test asserts its scene first, as a "scene:" message: the car, its lane, the route's need, the window from the formula, and who is where. "Red on F1" means it fails on F1 with `traffic.rs` untouched, using only the API that exists. The names are proposed, and the builder may adjust them.

**Changes and gaps.**
- **T1, a change into a safe gap** (`a_driver_changes_into_a_safe_gap_where_its_route_needs_the_lane_beside`).
  - Scene: a car placed (`Traffic::place`, traffic.rs:2029) on lane 1 of S3 at x = 2 m, at its v0. Its route needs lane 0 for the left into Mill lane; a test helper builds the loose chain, like `route_to` (traffic_tests.rs:237-248).
  - It asserts that:
    - the signal begins in the first step, and the change at least 60 ticks later, inside the window;
    - the centre's offset moves only from lane 1 toward lane 0, and crosses w/2 at u = 0.5 + L/(2D), within one step's travel;
    - the front is across at travelled = D, and the record ends in the step in which travelled first reaches D + L, before the line;
    - the indicator shows left from the signal's start to the record's end;
    - the car turns left.
  - It walks both kinds and speed factors 0.85 and 1.0. Red on F1: the route's path jumps 3.25 m at the run's end.
- **T1r, to the right** (`a_driver_changes_to_the_right_as_it_does_to_the_left`). The same on S4, from lane 0 to lane 1, for the right at J(-600). Red on F1.
- **T2, the gap at the step's end** (`a_gap_is_judged_where_the_followers_first_see_the_changer`).
  - Seeded scenes of the changer with a leader in its own lane and one or two placed road users in lane 0: ahead, behind, or on the junction path into lane 0.
  - Each car's T, s0, a and b are drawn independently through `Run::driver` (traffic_tests.rs:180-189), with a > b among them. Speeds reach 1.2 v0. One scene edits `speed_limit_kmh`, so that the two lanes' limits differ.
  - **Family a, 16 seeds:** the follower's acceleration at the step's start is drawn within 0.1 m/s² above its −b. The changer brakes no harder than its own b, for a slower leader in its own lane.
  - **Family b, 16 seeds:** the reviewer's scene, with seeded variants of it and followers near and far. In that scene, v = v0 = 50/3.6 m/s. The follower has a 1.8 m/s², b 2.0 m/s², T 1.5 s and s0 2.0 m, at a gap of 21.721418 m. A leader in the changer's lane is 5 m ahead at 3 m/s.
  - **It asserts two bounds.** At every begin, the changer's own acceleration for that step is at least −b_c. In the next step, every follower's acceleration behind the changer is at least −b_f − 1e-9 m/s². The test writes that acceleration out itself from the states after the begin, never calling `idm`.
  - A scene whose checked value falls within 1e-6 m/s² of a bound is drawn again, so rounding never decides.
  - **Mutants.**
    - M-first, followers judged at the step's start as in plan 2: red in family a.
    - M-own, the changer's own bound dropped: begins at 9 m/s² in family b's far-follower scenes, so red.
    - M-behind, a follower judged by the changer's values: red.
- **G1, the signal from the run's entry** (`the_indicator_shows_for_a_second_before_a_change_from_the_run_entered`).
  - A car drives through J(-400) onto S3 with a need, and its front first reaches S3 in step t.
  - The state of t shows no indicator, and the pass of step t + 1 starts the signal.
  - States t + 1 to t + 60 show the indicator with the body in its lane, and no change begins before step t + 61.
- **G2, too fast** (`a_driver_faster_than_its_desired_speed_does_not_begin_a_change`). A car is placed at 1.2 v0, with its signal 60 ticks old. It does not begin while v > v0, and it is redrawn if it passes x_last first. Mutant M-v0 drops the speed bound and turns it red.
- **G3, a restore while signalling** (`a_restore_while_signalling_keeps_the_signals_start`). Mid-signal, the traffic and the physics go through postcard. `Traffic::check` passes, and the begin falls on the same tick as in the run that was not interrupted.
- Mutant M-signal, which allows a change before 60 ticks, turns T1, G1 and G3 red.

**Where, and cuts.**
- **T3, a cut lane** (`a_lane_change_does_not_depend_on_how_the_lanes_are_cut`).
  - The T1 scene runs on the plain district, on `with_one_lane_cut` of each of S3's lanes, and on seeded cuts with `densify`, as the cut test makes them (:848-897).
  - It asserts the same ticks for the signal, the begin and the end; lateral offsets within 1e-4 m; and places within 1 cm every 30 ticks.
  - The existing cut test asserts that a change began in its run.
  - Red on F1 (no begin). Mutant M-cut finds the target from the front piece's own `beyond`, and turns it red.
- **T3L, a long diagonal run** (`a_lane_change_does_not_depend_on_how_a_long_diagonal_run_is_cut`).
  - **The world.** A two-lane world written in the test as district-gen TOML, as `measured_grid` writes one (:5586). It has a straight run of about 1 km before a crossroads that offers left from lane 0. The same world is also turned by (0.8, 0.6), by a helper that turns every point field of the `Network`.
  - **The cuts.** Each world is cut on the source run only, on the target run only, and on both at different places, all densified to 1 m.
  - **The table, through its geometry.** Each ChangeRun of a cut world is matched with the plain world's by its runs' four end points and its side. Their geometric values must be equal bit for bit: w, a0, x_start, x_end, the limit and the forbidden stretches. So must every kind's and speed factor's window and x_last. Lane ids are compared only through the points they name.
  - **The boundary.** A car is placed near the run's start on a free road. Its start is chosen so that its front comes within 2 mm before x_last in a tick t and passes it in the next. Its signal is 60 ticks old at t.
    - A car in the target lane beside it either leaves in that very tick, opening the gap, or arrives in it, closing the gap. Either way it keeps at least 1 mm to spare.
    - Every cut gives the same begin or the same miss, on the same tick, with the same route after.
  - **The rounding.** It prints each run's difference between its length along its pieces and its chord, across the cuts. Some difference must exceed 1 mm, so that M-end and M-sum are red; if none does, the run is made longer.
  - Neither the signal nor the change starts more than `change_within_m` before the line.
  - **Mutants.** M-end measures places from the run's end, as plan 2 did. M-sum judges eligibility by length sums within 1 mm, as plan 1 did. Each turns T3L red.
- **T7, where** (`no_change_covers_a_crossing_or_a_line_that_may_not_be_crossed`).
  - Cars in lane 0 of S2 need lane 1 to go straight at J(-400). The test walks kinds, speed factors, and places before and after the crossing.
  - Every change's span misses the crossing and the solid stretch. A car with no window left is redrawn and turns left.
  - Red on F1 (the jump). Mutants M-solid and M-crossing turn it red.

**Misses and junctions.**
- **T4, a blocked lane** (`a_driver_that_finds_no_gap_in_time_keeps_its_lane_and_never_waits`), with the scene of section 4.
  - For each kind and speed factor, the test's own arithmetic asserts that every window place has the blocker ahead within the change's length, or beside.
  - The driver never begins and never falls below 3 m/s. It is redrawn in the first pass after its x_last.
  - Its new route equals the walk run in the test from its own lane, with generation 1.
  - Red on F1: the car jumps to the left path. Mutant M-wait (the driver waits at the window's end) and mutant M-tick (the redraw keyed on the tick) each turn it red.
- **T4b, the redraw's draw** (`a_missed_change_draws_the_turn_again_from_counters_of_its_own`), with the scene of section 4.
  - It uses enough identities to hold the shares, straight 0.75 and right 0.25, within three standard errors.
  - Each turn equals the test's own pick from counter (1 << 32) + 11.
  - Mutant M-counter, the redraw keyed as the arrival's walk (10 + n), gives right every time.
- **T4c, a second miss** (`a_second_missed_change_draws_from_counters_no_earlier_walk_used`).
  - **The world:** `measured_grid_with(6, 2)` (:5630). Its main streets have two lanes each way, a crossroads every 100 m, priority, and no left-turn lanes. So lane 0 offers left and straight, and lane 1 offers straight and right (junctions.rs:119-123).
  - **The draws.** Take the identities whose generation-1 walk from lane 1 goes straight at the next junction and needs lane 0 for a left at the one after. For them, the generation-2 walk from lane 1 at that junction turns straight 0.75 and right 0.25.
    - Enough identities are used for three standard errors, with the count stated in the test.
    - Each turn equals the test's own pick from counter (2 << 32) + 10 + m, where m counts the junction paths in the route before that junction.
  - **The state.** One such identity drives the two misses beside a car kept level with it in lane 0, with the same driver values and speed, going straight on.
    - It misses on its first run and again on its second, and `redraws` reads 1, then 2.
    - Between the misses, its traffic and physics go through postcard. The restored run misses again on the same tick with the same route. Ten minutes on, both runs have the same bytes.
  - Mutant M-generation, generation 2 reusing generation 1's counters, turns right every time.
- **J1, a fallback across signal groups** (`a_missed_change_forgets_the_amber_of_the_path_it_no_longer_takes`).
  - Scene: a car in S2's lane 1 needs the left at J(-400), whose path is in group B. The player's car stands in lane 0 with its rear in (x_last − L, x_min + D + L]. So every place of the window is blocked, either beside or ahead.
  - Group B turns amber while the car is within the 150 m look-ahead and before x_last: on S2, in the last 8 to 15 m of its window. So the car caches (B, false), and B is still amber at the miss.
  - At the miss, `missed` lists the car, `memory().1` is None, and `next_signal` is group A, which is red then. The car stops at A's line, and enters only on A's green, never on red.
  - `decisions_as_afresh` holds in every step.
  - Red on F1, by `next_signal` and `memory`. Mutant M-amber keeps the cached amber, and turns it red.
- **J2, the last start place** (`a_change_may_begin_at_its_last_place_and_is_redrawn_just_past_it`). The setter for `since` makes the signal old enough. The car is placed by its progress, tuned by ulps:
  - exactly at x_last, a change begins if the gap is open, and the car still signals if it is closed;
  - just past x_last, the pass redraws the car before any decision of the step, whether the gap is open or closed;
  - a step that carries the car across x_last leaves it signalling in that step, and the next pass redraws it before that step's decisions.
  
  It runs on the plain district, and on S3 cut unequally: each lane cut alone (`with_one_lane_cut`, traffic_tests.rs:2007), and both lanes cut at different places, densified to 1 m. In each, a car in lane 0 opens the gap in the boundary tick in one scene and closes it in another, with at least 1 mm to spare. Every version gives the same begin or the same redraw, on the same tick.

**Safety cases, seeded.** Each case walks 16 seeds of gaps, speeds and driver values, and asserts that its scene happened. Each holds the overlap check, T2's two bounds and the passing check:
- **S1, a swap** (`two_drivers_swapping_lanes_begin_only_where_both_gaps_hold`): on S4, one driver in each lane needs the other's, staggered and level. Level ones never begin; staggered ones begin only where both gaps hold.
- **S2, following changes** (`a_driver_changing_behind_another_keeps_behind_it_in_both_lanes`): two drivers in one lane both change. A changer's old-lane leader brakes at its comfortable deceleration after the begin. Until travelled = D, the changer's front stays behind that leader's rear. Mutant M-source drops the old lane's leader and turns it red.
- **S3, a follower on a path** (`a_vehicle_on_a_path_into_the_new_lane_counts_as_a_follower`): changes from S3's lane 1 to lane 0, with a vehicle on, or coming to, the left path from Cross street into lane 0.
- **S4, the player coming** (`the_players_car_coming_to_that_path_counts_as_a_follower`): the same, with the player's car on Cross street, coming to J(-400) with that left path in its approach.

**The walk.**
- **O1** (`a_changing_body_is_where_its_box_is_on_both_lanes`). A car is mid-change on S3, on the plain district and with each lane cut. The production walk is compared with an expected list that the test works out from its own geometry: each link with its rear and front, unclipped. The clipped form is compared with `covered` too.

**State and restore.**
- **T9, a mid-change snapshot** (`a_vehicle_changing_lane_survives_a_snapshot`), like the waiting-line snapshot test (:2282):
  - run until a car is mid-change;
  - round-trip the traffic and the physics through postcard, and check that `Traffic::check` passes;
  - ten minutes on, check that both runs have the same bytes.

  Each of RC's damages is also refused by `Traffic::check` itself, so a failure names the case at the traffic's level.
- **RC, corruption through the restore API** (`a_snapshot_with_a_lane_change_the_state_does_not_fit_is_refused`, in `lib.rs`).
  - **The drive:** the district's free drive with the shipped traffic and its arrivals doubled, the start moved to [1.625, −450.0] facing north, and the brake held. The exercise check asks only for finite values (exercise.rs:160-167).
  - It runs to the first tick with a begun change, a signalling one and a waiting arrival, asserted within 20 minutes.
  - Each of 23 damages is applied with `damage` to a restored copy. Each makes `Sim::from_snapshot_on` give `SnapshotError::Corrupt`, with no panic:
    - the source equal to the number of lanes; the source `u32::MAX`; the source of another run;
    - the side 0; the side 2; the side flipped;
    - the length 0, negative, NaN, and 1 % too long;
    - `travelled` negative, NaN, or equal to the length plus L; a begin before its run;
    - `since` one tick ahead; a signal with no need; a signal to the wrong side; a record on a car on a path;
    - a car's time gap NaN; a waiting arrival's speed factor 0;
    - a jump in a car's route ahead of it; a jump in a waiting arrival's route; the body's back off the target.
  - For the first case, a running simulation's `restore` is refused too, and its state stays as it was, as lib.rs:718-720 checks.
  - Mutant M-check drops the bounds check on `source`, and RC panics.
- **SR, the real snapshot, replay and take-over** (`lane_changes_and_missed_changes_come_through_a_snapshot_a_replay_and_a_take_over`, in `traffic_replay.rs`).
  - **The drive:** the district's free drive with its arrivals doubled (`new_sim`, :30-40), its start moved as in RC, and the brake held, on three seeds.
  - **The split** is the first tick with one change begun, one signalling, and one vehicle with a miss behind it (`redraws` 1). Each is read from `lane_changes` and asserted within 20 minutes.
  - **The stretch** after it must hold a miss and an ended change, read from `lane_changes` step by step. A miss is a signalling record gone without a begin; an end is a begun record gone.
  - Restored into a new simulation, and in place, the snapshot drives the stretch to the same state hash, step for step (`assert_same`, :97-109).
  - A replay of the drive from its first key frame reaches every key frame's hash. Some key frame holds a begun change, asserted. A take-over at the first such frame continues step for step like the drive.

**The traffic's rules on two-lane roads (acceptance 3).**
- **T5, storage order:** `the_order_of_storage_changes_no_byte_of_the_state` (:1826).
  - Its scene asserts that some arrival's route needs a change (red on F1). On F2 it asserts that changes began and that one was missed.
  - Mutant M-order lets the gap test read cars already written in the step, and turns it red.
- **T6, arrivals:** `the_arrivals_do_not_depend_on_the_player` (:1730, its helper :1743) gains a fourth case. The player stands at [1.625, −450.0], facing north, for the whole run, and the arrivals equal case 0's.
  - Scene: case 0 has routes that need a change (red on F1). On F2, changes began in case 0, and changes were missed in case 3.
- **T8, routes** (`routes_use_the_turns_a_lane_beside_offers_by_the_shares`).
  - It uses enough arrivals at both entries that the tolerance is three standard errors or more, with n stated in the test.
  - At J(-500) and J(-600), among routes that reach them in lane 1, the turns follow the data's shares among the turns offered. The offered turns, lane 1's own and lane 0's, are read from the network: 0.25 for the left at J(-500).
  - Every needed change has a window for the arrival's own kind and speed factor, and no change is needed on an entry run.
  - Red on F1: the left shares are 0.
- **D1.** `the_driver_model_is_its_formula_with_the_datas_numbers` (:4589) asserts D = v0·√(6w/`curve_lateral_mps2`) on the ChangeRuns of S3 and S4, finite and positive. It asserts the left side for S3's lane 1 and the right side for S4's lane 0.
- **D2** (`the_lane_change_numbers_are_checked_and_signal_long_enough`). The shipped data's `change_signal_s` is at least the shipped preset's `signal_min_s`. `TrafficConfig::check` refuses zero, negative and non-finite values of both new fields.
- **D3** (`the_runs_a_lane_may_be_changed_on_are_as_long_along_their_lanes_as_their_chords`). On every ChangeRun of the district and of T3L's worlds, each run's length along its pieces is within 1 cm of its chord. It prints the largest difference.

**Mutants, nineteen in all,** each run once and reverted: M-own, M-behind, M-first, M-v0, M-cut, M-sum, M-end, M-sign, M-wait, M-tick, M-order, M-solid, M-crossing, M-amber, M-signal, M-source, M-check, M-counter and M-generation. M-sign takes the signed offset as w, and turns T1 and D1 red.

**F1 and F2.** On F1 the builder adds T1, T1r, T4, T7, T8 and J1, and the parts of T5 and T6 that today's API allows. The rest need the new API, and come with the change on F2.

**The long runs.**
- **The district:** several seeds (:819, in full :829) and the two hours (:838). Changes and misses are counted. Entered and left stay close, since arrivals are unchanged. The slowest vehicle may move, but stays within the 900 s limit.
- **The large grid** (:782): the same five lines as F0, figure for figure. Apart from wall time, any difference is a finding.
- **New, ignored:** `traffic_keeps_its_rules_on_a_grid_with_two_lanes_each_way`. It uses `measured_grid_with(12, 2)` with `grid_data()` (:766), seeds 0x5EED_4031 to 0x5EED_4033, 40 simulated minutes each, in release.
  - Every check holds, and changes began on every seed. Its main roads offer the left only from lane 0 and the right only from the outer lane (junctions.rs:119-123).

## 9. The drives and the game (brief point 7)

**The drives.** These follow T-2249's step 5 (`plan-2.md:390-402`):
- capture into `drives-F0/` and `drives-F2/`, file by file;
- compare paths and faults with `baseline.py`'s `read`;
- then `baseline.py compare` and `added-T-2202/added.py compare`.

The 27 baseline drives have no traffic. Their paths and faults must be equal; only the build id moves (rule 5).

Two drives have traffic, both written by `record_district.rs`:
- `district-contact` (seed 7): north on the main road, into the queue at the red light at Cross street;
- `district-route-traffic-clean` (seed 1): the tour, with the first clean seed counting up from 1.

Both probably change, since S2's traffic now changes lanes.
- Before anything is recorded again, each difference is explained, and the explanation is kept in the evidence (`drives-diff.txt`). It names the first tick where the paths part, which vehicle decided differently, and why.
- `drives-F0/` stays as it was.
- Only then is a drive recorded again, and its new inputs are compared with the old ones.
- The clean seed may move from 1, and the handoff says so.

**The game.**
- The headless traffic check (`traffic.gd:22-23`) and the district check (`district.gd:18-19`) run on F0 and F2. Their logs are kept, and they must end `TRAFFIC OK` and `DISTRICT OK`.
- B1's wait was measured at 396 s against `COVERAGE_S = 540` (`traffic.gd:48-55`). `exercise.rs:225-278` holds it to 486 s in the suite.
- If it moves past 486 s, both places are raised to the measurement, with its date and the comment's numbers, never by guess.

**The game's drawing does not change.** `traffic_view.gd` and `vehicle_box.gd` place each box at the state's centre and heading and glide between states. A box between two lanes is an ordinary pose, and the indicator field already carries the side.

One margin to watch (risk R5): the frame check bounds a move by speed × ticks + 5 cm (`traffic.gd:239-241`).
- On the district, a changing box's centre moves at most 0.9 % farther than its speed along the lane, since y′ ≤ 1.5w/D. That is the district's figure, not a bound for every data file.
- It stays inside the 5 cm until a frame spans about 25 ticks, and the check prints such a frame as a stall.
- If check B ever fails on a change, `view` reports a changing box's speed along its path, v·√(1 + y′²). The check is not widened.

`traffic_frames` and `traffic_pictures` need a window, so they are not run. The handoff says so.

## 10. Performance and security (brief point 8)

**Performance: not claimed** (rule 12).
- The added work per step:
  - for every car that needs a change, the pass: its progress, walked over its run's pieces before its own;
  - for a signalling car inside its window, the begin's check: a second plan on the rewritten route, plus a search for followers within 150 m over the target run, the paths into it and their `coming` lists;
  - for a changing car: a second registration walk and a second leader walk;
  - at arrival: each candidate may gain a lane on each side. A run's candidates can grow to every lane going that way, and on two-lane roads they at most double.
- `step-cost.md`'s grid has one lane each way, so no driver there changes lane and its figures still describe it. The page says so (section 11).
- The wall times of the large grid and the two-lane grid are kept as evidence, not as a cost. Measuring with lane changes is follow-up F3.

**Security.**
- No new message, field, client setting or input is added. The view's indicator already exists.
- No client can reach the traffic: rule 18, README "Who can reach it".
- No personal data.
- `Traffic::check` checks a restored state's records before any use, the lane id first. So a damaged snapshot cannot index past a list, divide by zero or carry a non-finite number (test RC).

## 11. The pages (brief point 9)

Seven pages change. Each gets `track docs touch T-2107 tech <page>`, and the docs lint runs after it (`node --import tsx scripts/docs-lint.ts` in `project-tracker/`, inside `nix develop`). `track check` runs at the end.

**`docs/driving-simulator/sim-traffic/README.md`.** The net change is at most zero by the docs tool's count (docs.size, 20,000). T-2249's page edits have already made the page longer (R6).
- **Rule 3 (:47)** becomes:

  > 3. Each vehicle's route is drawn when it arrives. At each junction it takes a turn toward a way out, drawn by the turning shares among the turns its lanes offer, and after six junctions a path nearest a way out. A lane beside its own that it can change into in time offers its turns too. <!-- T-2107 -->

- **Rule 7 (:54)** becomes:

  > 7. A driver keeps to the centre lines of its lanes and junction paths. It moves into the lane beside only where its route needs it, across a broken line, after signalling for 1 s. It begins only while it brakes no harder than its comfortable deceleration, into a gap where no road user behind it would have to, by the driver model. One that finds no such gap in time keeps its lane and draws the rest of its route again. <!-- T-2107 -->

- **Rule 18 (:65)** becomes:

  > 18. The simulation's view shows a driver's indicator from 40 m before a turn to the turn's end, and toward a lane change from when it is due to its end. It shows its brake lights while it brakes harder than 0.5 m/s² or stands. <!-- T-2107 -->

- **Limits (:87).** "They follow their centre lines exactly" gains ", apart from a lane change". One sentence is added:

  > A driver changes lane only toward the lane its route needs, never to pass, and never slows to make a gap; [lane changes](driving.md#lane-changes) gives what it does not do.

- **Draws and identities (:125-132).** The counters table gains a row:

  > | (g << 32) + c | the g-th redraw of a vehicle's route after a missed lane change: counter c of its walk |

- **What exists (:111):** "version 3" becomes "version 4".
- **What is worked out once (:150-157)** gains:

  > It also keeps, for each run of lanes that ends before a junction, the run beside it on each side into which a lane may be changed. It keeps the distance between their centre lines and the stretches a change may not cover, all from points a cut does not move.

- **One step (:159-174).** After the snapshot's paragraph:

  > Before the snapshot, a vehicle that has passed the last place its lane change could begin keeps its lane, and the rest of its route is drawn again. One that newly needs a change begins to signal. A vehicle changing lane is in the snapshot on both lanes.

  The cut paragraph (:168-170) becomes:

  > Every distance a plan reads runs along the lanes joined end to end and ends at a road user's own front or rear, never where a lane begins. A cut then changes only the rounding of the f32 sums: about 5 mm on a kilometre of lane with a point every metre. Where a lane change may begin is read from points no cut moves, and compared with how far the vehicle has come along its run, in which the lengths of the pieces cancel ([rule 13](../system-model.md#the-road-network)).

- **Moved.** The two paragraphs "On the district, …" and "The 900 s belongs …" (:141-148) move to `routes.md`, with the build's figures. The README keeps one sentence: "[How arrivals and routes are drawn](routes.md#on-the-district) gives the district's own figures."
- **Known gaps:** the line at :274 is removed. Rule 7 and `driving.md` now state the current behaviour (docs.gap.closed). The open-work block at the page's end is tool-written and is left to `track build`.

**`driving.md`.**
- "In short" (:22-24) becomes: "How one of the other drivers sets its acceleration, whom it gives way to at a junction without lights, how a standoff ends, and how it changes lane."
- A section `### Lane changes` goes at the end of "The detail", after "The room after a junction" (:78-91):

> A driver needs another lane when the next junction path on its route starts from the lane beside its own: its route was drawn that way, as [how routes are drawn](routes.md#the-route) says. A change is planned only where the two lanes run straight and side by side from one junction to the next, neither of them a lane where vehicles enter.
>
> The signal starts 200 m before the junction's line, the data's `change_within_m`, or where the lane begins if that is nearer. It is first shown in the step after the front reaches that place, since each step looks before it moves. The change may start once the indicator has shown for 60 ticks, the data's `change_signal_s` of 1 s on the simulation's clock. That matches the least time the rules preset asks of an indicator.
>
> A change starts only once the whole body has left the junction path behind it, and it ends with the front at least 10 cm before the line. No part of the body may be over a pedestrian crossing, or beside a line that may not be crossed from the driver's side. On the district's main road, the last place a change may start is 41 to 49 m before the line.
>
> It starts only where the driver model, read from the snapshot, says the change is safe at the end of the step it starts in. The driver's own braking in that step, behind the nearer of its leaders in the two lanes, must be no harder than its comfortable deceleration. Each road user that would then be behind it is taken speeding up by its own largest acceleration for the step. Its acceleration behind the driver at the step's end, by its own values, must be no harsher than its own comfortable deceleration.
>
> That covers road users on the paths into the new lane and those coming to them. The player's car counts as a vehicle of its size, with the driver's own values. A road user level with the driver fails the test. The driver must also move at 3 m/s or more and no faster than its desired speed, with nobody slower than 3 m/s within the change's length ahead in either lane.
>
> This is the safety test of the lane-change model MOBIL (Kesting, Treiber and Helbing 2007), with each road user's own comfortable deceleration as the limit. Whether a change is worth it is not asked: the route decides. No number is added, as rule 23 of [the system model](../system-model.md#the-traffic) asks. No road user gives way to the driver, so this is not a second table of who gives way, which rule 22 forbids.
>
> The body follows a smooth step: its offset is w(3u² − 2u³), where w is the distance between the two centre lines and u the share of the change's length the front has travelled. The length is v0·√(6w/2.0) at the data's `curve_lateral_mps2`. Here v0 is the higher limit of the two lanes times the driver's speed factor, which gives 37 to 43 m on the district's main road.
>
> The curve's own sideways acceleration peaks at 2.0 m/s² at the desired speed. Braking adds the curve's slope times the deceleration: about 0.3 m/s² at a comfortable 2.5 m/s², and 1.0 to 1.2 m/s² at the 9 m/s² of an emergency. The box follows a drawn path, so nothing in the simulation reads that acceleration. The rear follows a body length behind. At the desired speed the front is across in about 3.1 s, and the whole body in 3.4 to 3.6 s.
>
> While it changes, the vehicle is on both lanes: in the snapshot, in its band and in the checks. Until its front is across, it follows the nearer of the two lanes' leaders and keeps 20 cm short of both, so it passes nobody. Its place is measured from where the run begins, and its place on the other lane is the one beside it, so a cut changes nothing the change reads.
>
> A driver that passes the last place its change could start keeps its lane. The rest of its route is drawn again from there among its own lane's turns, so it never stops to wait for a gap. Each redraw takes counters of its own, so a second miss never reuses the draw that chose the turn it missed. That happens at the start of the step, before any decision. What the driver remembered of the junction path it no longer takes, an amber or a grant, is forgotten.
>
> No driver slows to make a gap or lets another in. A driver changes only toward the lane its route needs, at most once before each junction and never back. No change is planned on lanes where vehicles enter, on lanes that bend or begin or end apart, or into the middle of three lanes.

**`routes.md`.**
- Under "The route" (:36-51), this bullet goes after the third:

  > - From the second junction on, a lane beside one of those lanes counts too, where the vehicle could change into it in time ([lane changes](driving.md#lane-changes)). Its turns are drawn among the others, but its paths are taken only for a turn the vehicle's own lanes do not offer.

- A short section, `### A missed lane change`:

  > A driver that misses a change keeps its lane, and the rest of its route is drawn again from there by the same walk. The walk starts from its own lane alone, with no lane beside on that first stretch. Its g-th redraw takes each counter of the walk with g in the upper 32 bits, so no earlier walk of the vehicle used those draws, and the turn drawn again follows the shares among its own lane's turns.

- A section, `### On the district`: the moved paragraphs. The inner-lane sentence and the two-hour figure are checked against the build's runs, and the share of missed changes per seed is added.

**`checks.md`.**
- "After every step" (:31-43) gains the new checks in their plain form:
  - a vehicle changing lane covers only lanes, no crossing and no line it may not cross;
  - a change starts only where its route needs it, toward that lane, at most once before a junction, and at least 60 ticks after its signal began;
  - until its front is across, a vehicle stays behind every road user that was ahead of it in either lane when it began;
  - no change is cut short at a junction path.

  It also gains: "A vehicle changing lane counts on both lanes, in the band check and wherever the checks look for road users."
- The long runs (:61-79): the build's figures with the change counts, the two-lane grid run, and the large grid as the control.
- The walking tests: rows for T1, T1r, T2, T3, T3L, T4, T4b, T4c, T5 to T9, J1, J2, G1 to G3, S1 to S4, O1 and D1 to D3, in the page's own form. RC and SR are named with their files.

**`step-cost.md`** (after :27-29):

> The grid has one lane each way, so no driver changes lane in it; the cost of lane changes is not measured.

**`system-model.md`.**
- Rule 19's "Kept by" (:236-240) gains:

  > Its fourth case stands the player in the lane drivers change into: they miss their changes and the arrivals are the same. A driver that misses a change keeps the route it arrived with up to there and draws the rest from counters of its own, a new set for each miss. What it drives then depends on the gap it did not find, never on another's draw (T-2107).

- Rule 13's "Kept by" (:187-190) gains three tests in `crates/sim-core/src/traffic_tests.rs`: `a_lane_change_does_not_depend_on_how_the_lanes_are_cut`, `a_lane_change_does_not_depend_on_how_a_long_diagonal_run_is_cut` and `a_change_may_begin_at_its_last_place_and_is_redrawn_just_past_it`. The last two place the last start place itself under unequal cuts.
- Rule 18's "Kept by" (:226-231) gains `lane_changes_and_missed_changes_come_through_a_snapshot_a_replay_and_a_take_over` (`crates/sim-core/tests/traffic_replay.rs`). It carries through both a change under way, a change due and a vehicle with a miss behind it.

**`modules.md`, the traffic_map contract (:126-142).**
- **Owns** adds: "and where a lane may be changed: the runs of lanes, the ChangeRuns and each vehicle's window, all from the network's geometry (T-2107)".
- **Exposes**, to the crate only, adds:
  - the fields `run_first`, `run_last` and `change_runs` of `TrafficMap`;
  - `ChangeRun` and its fields, and `ABREAST_M`;
  - the functions for a change's length, its window, its last place and its smooth step;
  - the progress of a place and the place at a progress;
  - `joined` and `loose_step`.
- **Must never know** adds: "a window takes a vehicle's length and speed factor as numbers, never a vehicle or a driver".
- **How it is replaced** becomes: by another builder that gives the step the same tables, the give-way table with its `conflicts` and the same ChangeRuns, and refuses the same worlds.
- **Depends on** and **Enforced by** stay: `traffic_map_alone.rs` and `traffic_modules.rs`.
- The size table (:54-66) is tool-written from `project/module-sizes.yaml` (:180-187). The builder runs `tools/module-graph.py` again, updates the rows that moved and the date in the YAML, and lets `track build` write the table.

## 12. What it does not do, and the risks

**Limits.** These are written as Limits in prose, not as Known gaps, since no follow-up is filed:
- no slowing to make a gap, and no courtesy;
- no change for passing;
- no change planned more than one run ahead. This is why the southbound left at J(-400) stays only for lane 0;
- no change on entry runs, on runs that bend, on runs whose lanes begin or end apart, or into the middle of three lanes;
- the fault engine judges no other driver.

**Risks:**
- **R0. The two builds before this one.** T-2249's F2 changes `room_after`: its room now holds the road users already on the path, and a queue in that longer room (F2 :1763-1803). T-2250 adds `AtJunction::others_only` and changes the grant. The builder reads their final code again before the first edit: the registration loop, `plan`'s leader search, `junction`'s memory, the stand check in the Checks, and the README and `driving.md` as both builds leave them.
- **R1. A shared walk can hide its own defect.** The overlap check reads the boxes' corners, and the clear-junction map keeps its own walk. O1 holds the production walk to an independent list.
- **R2. The change takes 3.4 to 3.6 s at 50 km/h.** Its curve's sideways peak is 2.0 m/s². Only a window shows whether that looks quick. If it does, a number of its own is a follow-up.
- **R3. The drives.** Re-recording can hide a regression, so each drive's first divergence is explained and kept first (section 9).
- **R4. `traffic.rs` near the 2,500-line trigger.** It is counted as soon as the change compiles; above the trigger, the build stops (section 6).
- **R5. The game check's 5 cm slack** on a frame of 25 ticks or more (section 9).
- **R6. The README's budget.** T-2249 has made the page longer, and the move to `routes.md` is planned. The builder trims elsewhere until docs.size is quiet.
- **R7. The two traffic drives change,** and the clean seed may move.
- **R8. B1's first wait moves,** and `COVERAGE_S` may need the measured rise.
- **R9. A driver can stand part-way through a change.** It may stop behind a queue that formed after it began, or at a red light when it began late in its window. Both lanes then wait behind it until it moves, and it ends its change before its front reaches the line. That is never for ever, unless the player's car stands ahead, which already holds anyone today.
- **R10. Misses in queues.** With no slowing to merge, queues at the give-way at J(-600) may make many changes miss there. The turns driven then differ from the shares drawn. The long runs count the misses, and the handoff reports the share.
- **R11. What a cut can still move.** No lane-change decision reads a sum of piece lengths (section 3). A cut or densify can still move a vehicle's motion before a decision. Densify rounds the length of the junction path it came from, by micrometres. Its speed depends on distances the step already reads to a line or bend ahead, rounded by up to millimetres on a long run.
  - A decision then falls a tick apart only where the vehicle is within that much of a window's edge, in the tick its gap opens or closes.
  - Every threshold of today's step shares that exposure.
  - A failure of a cut test is analysed, never hidden by another seed. If it is this exposure, the builder stops and reports it, and the session raises the rule-13 question for the whole step.

## 13. Size, split and follow-ups

**Size l**, as both rounds judged. It covers about 680 to 780 lines of code, about 1,650 of tests, the data, seven pages, four long runs, the drives and two game checks. The core cannot be split. Routes that need changes without the mechanics, or the mechanics without routes, would each leave the traffic worse than now. It stays one build.

**Acceptance amendments.** The builder makes these at step 0, with a log note:
1. "A driver whose route needs another lane signals for at least the data's `change_signal_s`, then moves to it within the data's `change_within_m` before the junction's line, finishing before the line. It begins only while its own braking is no harder than its comfortable deceleration, and only where, by the driver model with each road user's own values, nobody behind it has to brake harder than its own comfortable deceleration when it first reacts (evidence: seeded tests near the bound, emergency braking included)."
2. "No driver overtakes: it changes lane only toward the lane its route needs, at most once before a junction, and until its front is in the new lane it stays behind every road user ahead in either lane; no two vehicles overlap during a change (evidence: the long run's checks, extended to lane changes)."
3. "The traffic's rules hold for lane changes: the arrivals do not depend on them, the order of storage changes nothing, the numbers are in data, a cut changes no lane-change decision the cut tests place on purpose, and a snapshot, a replay or a take-over with a change under way or due continues like the drive (evidence: the tests of rules 2, 3 and 6 on roads with several lanes, the boundary tests under unequal cuts, and the snapshot and replay tests with changes)."
4. "A driver who cannot change in time keeps its lane and draws the rest of its route again from counters of its own, a new set for each miss, among its own lane's turns; nobody waits for a gap (evidence: tests with a blocked lane, a second miss included)."

**Follow-ups, proposed for the owner and not filed.** Filing waits for the owner's word.
- **F1. "Other drivers change lane on roads with three lanes or more each way, on bends, and more than one junction ahead."**
  - Why: T-2107's drivers never move into a middle lane. They change only between straight lanes side by side, and only on the run before the turn. A world with such roads draws fewer turns than it allows, as the district's southbound left at Cross street shows.
  - Acceptance: the same four items on a generated world with three lanes and a bend.
- **F2. "Other drivers slow to merge, and a driver lets another in."**
  - Why: a driver that finds no gap goes on and draws another turn. In dense traffic, the turns driven fall short of the shares drawn.
  - Acceptance: the share of missed changes on the district's two-hour run is below a stated figure; no new overlap; the numbers are in data.
- **F3. "The step's cost with lane changes measured."**
  - Why: `step-cost.md` measures a grid with one lane each way, where nobody changes lane.
  - Acceptance: the measurement grid with two lanes each way on its main roads, measured as the page says, with the figures on it.
- **F4, only if the build stops at the 2,500-line gate. "Move the traffic's route walk out of traffic.rs."**
  - Why: D-0096's trigger, with the measured count.
  - Acceptance: the route walk moved unchanged below the step, with its contract and module test; the state hashes of every recorded drive unchanged apart from the build id.
- **F5, only if rule 13 is to hold beyond what the cut tests show today. "The step's own thresholds do not depend on how the lanes are cut."**
  - Why: a vehicle's distance to its line adds every later piece's length, rounded by up to millimetres per kilometre. So an amber's start, the stop zone or the decision distance can fall a tick apart under a cut, and the lane change inherits that through the vehicle's motion (R11).
  - Acceptance: a reviewed design, or the owner's word that rule 13 asks no more than the cut tests show.

## 14. The runs, in order

**Evidence and conventions.**
- The evidence goes to `.git/claude-handover-2026-12-06/sim-extra/T-2107/build/`.
- Each file is named with the 16-digit fingerprint of its tree: F0 before any edit, F1 with the F1 tests, F2 final.
- Every output goes to a file, followed by `exit=$?`.
- Every cargo command runs from the repository's root, inside `nix develop`, with `--manifest-path driving-simulator/Cargo.toml`. Before each, `pgrep -fl "cargo|rustc"` must show nothing else.
- Shell loops are script files, not one-liners (the tool shell is zsh).
- If code changes after step 3, every later step runs again.

**0. Before the first edit.**
- The plan's `build` verdict is on the work log (`review.plan`).
- T-2249 and T-2250 are handed off, and the tree no longer alternates: two fingerprints taken ten minutes apart are equal. No other session is building in `driving-simulator/`.
- `pmset -g batt` shows the charger, or above 50 % at each long run's start. The runs take over an hour together: the large grid alone took 33 minutes on 2026-12-08.
- Every place this plan cites is read again by function name, and the new lines are recorded (R0).
- Write `manifest-F0.txt` and take F0.
- Set the registry fields:

  ```
  project-tracker/track set T-2107 size=l depends_on=T-2249,T-2250 links.code=driving-simulator/crates/sim-core/src/traffic.rs,driving-simulator/crates/sim-core/src/traffic_map.rs,driving-simulator/crates/sim-core/src/traffic_data.rs,driving-simulator/crates/sim-core/src/lib.rs,driving-simulator/crates/sim-core/src/snapshot.rs,driving-simulator/data/traffic/default.toml,driving-simulator/game/tests/traffic_frames_data.toml links.tests=driving-simulator/crates/sim-core/src/traffic_tests.rs,driving-simulator/crates/sim-core/tests/traffic_replay.rs
  ```

  Test RC lives in `lib.rs`, which is among the code links. `traffic.gd`, `exercise.rs` and the scenario files are added if they change.
- Amend the acceptance items (section 13).

**1. Befores, on F0.**
- `cargo test --workspace --no-fail-fast` → `suite-F0.txt`.
- The drives: the baseline's commands (`project/reviews/T-2151/baseline/README.md:23-25`) into `drives-F0/`.
- In release, each test run by its doc-comment command with `--release` added:
  - the two hours → `hours-F0.txt`;
  - the large grid → `grid-F0.txt`;
  - several seeds in full → `full-F0.txt`.
- The replay twin (`traffic_replay.rs:197-202`) → `replay-F0.txt`.
- The game's traffic and district checks → `game-traffic-F0.log` and `game-district-F0.log`, with B1's wait.

**2. Tests, on F1** (`traffic.rs` untouched).
- Add T1, T1r, T4, T7, T8 and J1, and the F1 parts of T5 and T6, with their helpers.
- Run them → `red-F1.txt`, with the failing line of each.

**3. The change, on F2** (section 6).
- Write the code. Count `traffic.rs` as soon as it compiles → `size-F2.txt`; above 2,500, stop (section 6).
- Add the rest:
  - T2, T3, T3L, T4b, T4c, T9, J2, G1 to G3, S1 to S4, O1, D1 to D3, RC and SR;
  - the Checks, the counts and the two-lane grid run.
  
  Update `route_problem` and the T-2229 tests as section 5 says.
- Run all the new and changed tests → `green-F2.txt`.
- Run each of the 19 mutants once and revert it. Record the files' sums before, during and after → `mutants-F2.txt`. The sums after must equal the change's.
- Then:
  - `cargo fmt --all -- --check` → `fmt-F2.txt`;
  - `cargo clippy --workspace --all-targets -- -D warnings` → `clippy-F2.txt`;
  - `cargo test --workspace --no-fail-fast` → `suite-F2.txt`;
  - the final count of `traffic.rs` and `traffic_map.rs` → `size-F2.txt`.

**4. The long runs, on F2, in release.**
- The two hours, the large grid, the two-lane grid and several seeds in full, each to its file. Every check holds.
- The large grid's lines equal F0's.
- The district's figures are compared with F0 seed by seed, with the change and miss counts.
- The wall times.

**5. The drives, on F2.** As section 9 says, in T-2249's order: capture; compare; explain and keep the explanation; record again only after explaining; then check every drive.

**6. Replays and the game, on F2.**
- The replay twin → `replay-F2.txt`.
- Both game checks → their logs.
- B1 compared with F0.

**7. The manifest, on F2.**
- Diff `manifest-F2.txt` with F0's.
- Only T-2107's files may differ:
  - the code and data files of the links;
  - `traffic_tests.rs` and `traffic_replay.rs`;
  - any drive recorded again;
  - `traffic.gd` and `exercise.rs`, if they were raised.
- A foreign change means naming the runs that saw it and running them again.

**8. Pages, review and handoff.**
- Make the page changes of section 11, running the docs lint after each page and `track docs touch` for each.
- Update `project/module-sizes.yaml` and run `track build`.
- Run `track check`, and watch for docs.size and docs.gap.closed.
- Run `/track-external-review T-2107`: Codex at max, at most five rounds. Confirmed critical, high or medium correctness findings are fixed, and the steps they touch run again.
- Write the three-part handoff with `--as claude`. It names the evidence, the fingerprints, the rounds, the size, the cut tests' measured sum differences and the follow-ups. It says that the cross-review which approves the task waits for the owner's word.
- Then set `status=review`. The builder never approves or commits.
