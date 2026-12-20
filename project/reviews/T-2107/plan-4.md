# Plan: T-2107, other drivers change lane where their route needs it (plan 4)

**Task:** [T-2107](http://127.0.0.1:4400/t/T-2107), "Other drivers change lane where their route needs it". Its parent is [T-2097](http://127.0.0.1:4400/t/T-2097), in area sim-traffic, sized m. Step 0 records size l (section 13). The task also carries [T-2321](http://127.0.0.1:4400/t/T-2321) as stage A ("T-2321: fixed here, as stage A", below).

**Level: key.** By D-0160, an area without a mark counts as key (`project/decisions/D-0160.md:120,130-132`). sim-traffic has no mark (`project/areas.yaml:738`).

**Who plans, reviews and builds.**
- **Plan:** Claude Opus 5.5 at max, in Fable's place. The owner wrote on 2026-12-12: "For this and nested sessions yes, opus 5.5 max may do it".
- **Plan review:** Codex gpt-6.3-astra at max. Codex at max reviewed plans 1 to 3. Each returned revise with high confidence (`project/reviews/T-2107/plan-1.answer.json` to `plan-3.answer.json`).
- **Build:** Codex gpt-6.3-astra at max. The owner wrote on 2026-12-12: "Delegate most of work to codex astra 6.3 max".
- **Build review:** a Claude model, when the owner asks for it: "I'll ask you to run cross-review later". D-0154 asks for a reviewer other than the builder, so Codex runs no external review of its own build.
- **Registry writes** belong to the sim-extra session (Claude Opus 5.5): fields, claims, acceptance amendments, `track docs touch`, `track build`, work-log notes, handoffs and status. The builder writes the code, tests, data, pages and evidence.
- **Stopping points.** The owner's words of 2026-12-12 ("For now, Implement everything is clear … The simulator game is not mission-critical, so we can fix it later") end the build in review.
- **If Codex runs out.** The owner's rule of 2026-12-11 (go on, mark not reviewed) covers review rounds. If Codex runs out mid-build, the evidence of the last complete step stands. The session reports it, and the rest waits for Codex or for the owner's word.

**Base.** Every fact below comes from reads of 2026-12-13, between 00:05Z and 00:51Z.
- **T-2249** is built and in review: it was handed off at 2026-12-12T20:13Z (`project/work/T-2249.md`).
- **T-2250** is built to its F2, `19ec28163d2ab015` (`.git/claude-handover-2026-12-06/sim-extra/T-2250/build-report.md:3,20-35`). It is still in progress, because its review fixes are editing `traffic_tests.rs` now.
- **traffic.rs** is T-2250's F2: 2,235 lines, 2,031 of them production by `count()` of `tools/module-graph.py`. `project/module-sizes.yaml:180` still says 2,006.
- **traffic_tests.rs** grew between reads, from 6,244 to 6,296 to 6,303 lines. The lines cited below :5870 are not stable, so `mod standoff_turn` and what follows it are cited by name only.
- **Tree fingerprint.** The command is at `project/reviews/T-2151/baseline/README.md:16`, run in `driving-simulator/`. It gave `a756efbc3fa58011` at 00:30:51Z and `8f33cc90a7eafd94` at 00:50:52Z, over 170 files each. The builder takes its own F0 after T-2250 is handed off.

**sha256 of the files this plan cites, at 00:43Z to 00:51Z:**

| file | sha256 |
|---|---|
| driving-simulator/crates/sim-core/src/traffic.rs (2,235 lines) | efb62af4562dd571736502ee48f0cf6755befd57609ccaeba950465ea1009f00 |
| driving-simulator/crates/sim-core/src/traffic_map.rs (507 lines) | 0cd281d787479010bedbabac30e2a808cba17a89db7d33daf25815fc1ea9a81a |
| driving-simulator/crates/sim-core/src/traffic_data.rs | abba2de95440fb9b47cda315214ba1560800f0f4351d0ba78c5226fb59cba4ae |
| driving-simulator/crates/sim-core/src/traffic_tests.rs (6,303 lines, changing) | f56d244d38cf92ff61a9028a43b2add5911b29c12af653a541bca257f8f896d9 |
| driving-simulator/crates/sim-core/src/lib.rs | 9acdea7c0f9824ffb6427c3ef5a5a7dae520db83542e33ed9a8cbb3ceaede98f |
| driving-simulator/crates/sim-core/src/snapshot.rs | b230bcb72349bcbf1e6a7e04f26e97426c7b07f8ef31b9fac230a2c40c4ddb0b |
| driving-simulator/data/traffic/default.toml | 9288b77252541b9613f5c0e7e89243eba08610774f6d9ead4646148ca15b2252 |
| driving-simulator/crates/sim-core/tests/traffic_replay.rs | 3d97ae4be66fd7490919d631cd9bec7f68c757158bc3a6406ed5e5344c328f11 |
| driving-simulator/crates/sim-core/tests/exercise.rs | efc45399019113729257eb8a38cb3eac9e43fbc1bb0be1290ac0541d446064e8 |
| driving-simulator/game/tests/traffic_frames_data.toml | df7cd3ffe164645576e52a590153c3810d167592b3d2d436d64a52aab719b683 |
| docs/driving-simulator/sim-traffic/README.md | 8ddd71bad221166360e63587bd8a15fa4b7756a1f7fb76b5518a971143d834fa |
| docs/driving-simulator/sim-traffic/driving.md | 63f01d3a2f581c33524c1b7af9b52e18f9d27d14c93cebc92a6b9b0bbde44c13 |
| docs/driving-simulator/sim-traffic/checks.md | fce95f3159e11af442c53b5783deea8308d30592809735541b607ad7c4ffc486 |
| docs/driving-simulator/sim-traffic/routes.md | 1fb7d03e9afd63e8a117021cd96ba27dd246e5a8266dc64101df47aaf15f622f |
| docs/driving-simulator/sim-traffic/step-cost.md | 5b4b3e2f4425c50e39a4886b710e923c20e85bc6b319b25faa1a9c5a8420ccf3 |
| docs/driving-simulator/system-model.md | 38c3d86e38ec175a7c36edfdaa420d44c2cfa8a20c64036a7c91c99b854cdbf3 |
| docs/driving-simulator/modules.md | 8d340d15bfc1dc7ede8c7883035b9ffff3f614635dc85478650afa985da10896 |
| project/module-sizes.yaml | 242ab00a56b22326f686e999f17b003823910ab7c9e17cea4dcf62275e6756b0 |
| project/decisions/D-0184.md | c057e80e458f7fe4fa3184dba52647ca112ce07ea13333809298a8ea86769614 |
| project/reviews/decisions/D-0184/round-3.answer.json | 90368b867c3cecb04d62ac2fb27999455999a77975a622cc6e83b0a24afd1aa6 |
| project/reviews/T-2107/plan-3.answer.json | 7633ea6f19a411a9caf0357c434a1d9eb50898178a0eaec77a6b7097a77f582c |
| project/tasks/T-2107.md | dc62bb71c92031f875ab7dd8c200c86cbf973de860132f116881d79bf7cd94ac |
| project/work/T-2107.md | a0de38b65fab176328627823a171d7ea108e5f65f44365337d59fb3fc1bb8320 |
| project/tasks/T-2321.md | d3fffc31374a684bf091b4540a5ef5675ccab75c2a07db6475f761518ff04766 |
| project/tasks/T-2306.md | 2766e767aeaa6c186712b165448b0cdc09fe6d6dc5da5266edbfe2141005d127 |
| .git/claude-handover-2026-12-06/sim-extra/T-2107/plan-3.md | 733e54ab2fc1faf54a52ae028b2ea5e49941d09c4266b148e211c0ce25112e1c |

## Changes since round 3

Round 3 (`project/reviews/T-2107/plan-3.answer.json`) returned revise with high confidence. It raised two medium disagreements, two missing items and five risks, and found two claims that did not hold. It accepted the rest of plan 3, and that rest is kept here unchanged, apart from line numbers and the wording the review asked for.

After round 3, D-0184 was decided. It sets the target (one distance per original line, T-2308 then T-2311), an interim rule for numerical differences, and the conditions under which T-2107 may proceed. T-2303 to T-2306, T-2308, T-2311 and T-2313 to T-2321 were filed.

### Disagreement 1: admission and cut invariance

The reviewer showed that plan 3's own-braking gate runs `plan`'s anticipation, which sums f32 piece lengths (traffic.rs:1621-1635). So the same progress could admit a change on one cut and refuse it on another. There are two kinds of difference here, and plan 4 answers each one differently.

- **The structural one is fixed: stage A, which is T-2321.**
  - Today the loop brakes for every link ahead whose desired speed is below the car's speed (traffic.rs:1627-1632).
  - A cut piece is a clone of its lane, limit included (`transform.rs:73`). So for a car above its desired speed, a piece boundary becomes a speed to reach.
  - T-2321's scene demands −2.625 m/s², where the uncut answer is −0.83538 m/s² (`project/tasks/T-2321.md`, acceptance 1).
  - The loop now brakes only where the desired speed changes from the link before it on the route (section 2).
  - A cut adds no braking event. A real lower limit and a curve still change the desired speed, and are still anticipated.
- **The numerical one is recorded, as D-0184's interim asks.**
  - A distance to a real event is still a sum of rounded piece lengths.
  - On the review's diagonal, the answers fall either side of b.
  - Test T3D runs the critical remaining distance, 51.083676 m, and both sides of it, against the original line's answer.
  - Each difference is a row of a record naming T-2306, with an ignored test that requires exact agreement. Any difference not in the record fails (section 8).
- **Every numerical input to admission is listed and tested at its threshold** (section 2, "What a cut can still move").
- **R11's claim is withdrawn.** An admission decision does read sums of piece lengths: through the anticipation distance, and through a follower's gap along a junction path.
- **Rule 13.** Its promise stays as written. Its Not kept yet line gains the lane change's remaining numerical difference, naming T-2306 and D's series (section 11).

### Disagreement 2: the redraw generation at its maximum

- **A bound on reachable states, checked on restore.** Let P be the number of junction paths in `route[..=step]`: those the front has reached.
- **The invariant.** redraws ≤ P always. redraws ≤ P − 1 while a change is due: the front is on a lane whose run ends in a loose step, and no change has begun.
- **Why it holds** (section 4):
  - A vehicle arrives with 0 and 0, and nothing is due on an entry run.
  - Passing a junction path raises P by one.
  - A miss needs a due change, so the increment leaves redraws ≤ P. After a miss the run is joined, so nothing is due on it.
  - A begin replaces lanes only.
- **No overflow and no reuse.**
  - A route holds at most u16::MAX links (a new check; section 4). So P ≤ 65,535, and redraws never comes near u32::MAX.
  - The counter (g << 32) + c fits in u64. No generation is used twice.
- **The restore check.** It refuses redraws > P, and redraws ≥ P while a change is due. So u32::MAX is always refused.
- **Tests.** The Checks assert the invariant after every step of every test run. RC gains five redraw cases and a route-length case. T4c runs from the bound through two misses (section 8).

### The two missing items

1. **An unequal-cut admission test near the braking threshold.** The current state is the same and a lower speed lies ahead. T3D covers the diagonal at d* and both sides of it. T3B covers seeded cuts with a curve and with a lower limit. TA2 covers T-2321's case at admission.
2. **Redraw cases in RC:**
   - refused: u32::MAX; P + 1; P while a change is due;
   - accepted: P − 1 while due, continued through a miss by the production restore; and P with nothing due;
   - also refused: a route longer than u16::MAX links.

### The two claims that did not hold

- **"No lane-change decision reads accumulated piece lengths."** Withdrawn (disagreement 1).
- **"Every u32 redraw count is valid on restore."** Replaced by the bound (disagreement 2).

### The five risks

1. **The prerequisite builds are not both final.** Step 0 waits until T-2250 is handed off and the tree is quiet. The builder then reads again, by function name:
   - the registration loop, `plan`'s leader search, `junction`'s memory and `AtJunction::others_only`;
   - `room_after`, the winner loop's standing check, and the Checks' stand check;
   - the pages, as both builds leave them.
2. **The player's stand-in values.** The pages say that the player is judged with the changer's own driver values. That is a stand-in, not a bound on how the player drives. Test S4 is kept (sections 2 and 11).
3. **A shared walk can hide its own defect.** The overlap check by corners, the independent junction walk and O1 all stay. A new jump check covers a gap in the red-line check (section 7).
4. **Timing.** The new long runs' wall times are kept as evidence, and nothing is claimed about performance. T-2305 measures the cost.
5. **Re-recording, size and motion.** F0 is kept, and the first divergence of each drive is explained before anything is recorded again. The 2,500-line gate is counted at the first compile. The two checks that need a window are named as not run.

### D-0184's conditions, point by point

| D-0184 (`project/decisions/D-0184.md:30`) | plan 4 |
|---|---|
| (4) "its unchanged-speed-limit counterexample must pass before acceptance" | Stage A fixes the planner. TA (the planner, from FA) and TA2 (admission, F2) run T-2321's exact scene, and T-2321's three boxes are ticked from them. |
| (4) "artificial boundaries introduce no braking event" | The rule in section 2, and TA's seeded cuts on both sides of the front. M-anticip, the old loop, turns TA and TA2 red. |
| (4) "real lower limits and curves are still anticipated" | TA's two positive controls and T3B's two kinds of event. M-flat, which drops the anticipation, turns them red. |
| (4) "the diagonal is tested at its critical remaining distance of 51.083676 m and on both sides" | T3D, against the original line's answer. |
| (2) "keep every existing discrete equality" | No existing cut test changes. A failure stops the build (section 12, R11). |
| (2) record seed, inputs, first divergent tick and predicate, expected and observed answers, error in the compared quantity's units | The record harness: one row per difference, naming T-2306 (section 8). |
| (2) "keep it as a task-linked executable expected failure" | An ignored exact twin, `#[ignore = "T-2306: …"]`, as `docs/tooling/bugs.md:49` writes an expected failure. TA's form before the fix is `#[ignore = "T-2321: …"]`. |
| (2) "every unlisted difference fails" | The harness does this, and H1 proves it. |
| (2) "exact agreement is required when its fix or D lands" | A listed row that starts to agree fails, and the twin turns green. |
| (2) "no exception applies to structural choices, safe gaps, overtaking or overlap" | T2's bounds, the overlap check and the passing check run in every cut version, with no record. |
| (6) "its Not kept yet line names each interim gap with its task and D's series" | Rule 13's line (section 11). |

### T-2321: fixed here, as stage A

**Decision: T-2107 fixes T-2321 itself, as stage A, before any lane-change code.** The reasons:
- **Admission is where it bites.** For a car above its desired speed, the artificial event is a deceleration today. In admission it becomes a discrete answer: a refused begin. A refused begin leads to a redraw, which clears an amber and a grant.
- **One function.** The fix is in `plan`'s loop, which T-2107 turns into `plan_on`. Two builds on one function would re-baseline the same runs twice.
- **The order is already set.** D-0184 (4) and T-2321's acceptance 2 require the fix before T-2107 is accepted.
- **It is small.** It changes three lines, and its own evidence fits in one stage.

**How it is recorded.**
- At step 0 the session sets T-2321 in progress, sets its links and writes a log note naming this plan.
- Stage A has its own fingerprint (FA), its own befores and afters, and its own handoff.
- T-2321 goes to review with T-2107, and its boxes are ticked from stage A and TA2.

**If the owner prefers a separate task,** stage A is built under T-2321 first, with the same steps. T-2107 then depends on it.

### Found by the planner since round 3

1. **The base moved.** T-2249 is in review, and T-2250 is at F2 with review fixes in progress (Base, above).
2. **The README moved.** Rule 3 is at :49, rule 7 at :56 and rule 18 at :67. The Known gaps line for T-2107 is at :276. The page holds 19,828 characters of its 20,000 (T-2250 build-report.md:112).
3. **The red-line check looks only at a path from the previous lane.** It fires only when `path.from == *lane` (traffic_tests.rs:465-479). A front that jumps from a lane onto a path from the lane beside escapes it. A jump check is added (section 7).
4. **`step` is u16.** It is incremented as the front passes a link (traffic.rs:356), and `granted` stores a route index as u16 (:1569). A redraw lengthens the route, so the route's length gets a bound and a restore check (section 4).
5. **Plan 3's follow-ups are filed.** F1 is T-2303, F2 is T-2304 and F3 is T-2305. D-0184 and its tasks (T-2306, T-2308, T-2311, T-2321) replace F5. F4 stays conditional on the gate.
6. **Renumbering is not in this task.** D-0184 (4) does not ask for it, and T-2303 carries it.
7. **The drives are 38 now.** Seven of them are in neither table (T-2250 build-report.md:141-143). T-2250's scripts compare all 38 file by file (section 9).
8. **The MOBIL wording.** The review notes that "applying it after integration is the plan's additional construction, not a proof supplied by that attribution". The pages now say so (section 11).

## 1. Is it still needed

Yes, and nothing has delivered any part of it. All three rounds confirmed this.

- Rule 7 of the traffic's page says a driver "never moves into the lane beside" (README:56).
- The Known gaps line at README:276 is marked T-2107.
- The route walk (`route`, traffic.rs:892-1041) offers lanes side by side only at entry. After that, its candidates are only the lanes the drawn turn's paths lead into (:1019-1027).
- On the district this hides real turns. The district's only entries are the main road's two northbound lanes (`traffic_tests.rs:1930-1940`).
  - At the signals with left-turn lanes, a straight path starts only from lane 1 (`junctions.rs:119-121`). So every vehicle that goes straight at J(-400) is in lane 1 on the stretch to J(-500), called S3 below.
  - The left into Mill lane at J(-500) starts from lane 0 (:123), so no vehicle from the south ever takes it.
  - Likewise, a vehicle in lane 1 at J(-600) can only turn right (:122).

Test T8 shows both on F1 (section 8). Step 7 of slice 4 asks for "a change of lane by other drivers where a route needs it, with a safety check and no overtaking" (`driving-simulator/docs/briefs/slice-4.md:95-96`). Pedestrians are the other half of that step, and stay out.

T-2321 is needed too. Its scene refuses a change on a clear road (Changes, above), and nothing has changed the loop since it was filed.

## 2. The model (brief point 1)

Plan 3's model stands, with three changes:
- the anticipation rule of T-2321;
- the list of numerical inputs to admission;
- the wording on MOBIL and on the player.

Words used below:
- **Run:** lanes joined end to end, as the route walk follows them (traffic.rs:931-944). Its **first piece** is the lane after a junction path, and its **last piece** is the lane before the next junction.
- **Source** and **target:** the run a driver changes from, and the run it changes to.
- **Progress, x:** how far a front has come along its run. It is the lengths of the run's pieces before the front's own, walked from the run's first piece, plus the front's place on its own piece. The vehicle's own advance subtracted those same lengths as it passed them (traffic.rs:354-356).
- **The shared stretch, from x_start to x_end:** where both runs lie, measured on the source's chord.
- **a0:** the target's start, projected on the source's chord, at most 5 cm from 0. A source place at progress x lies beside the target place at progress x − a0.
- **L:** the vehicle's length. **v0:** the higher limit of the two runs, times the driver's speed factor.
- **D:** the change's length. **w:** the distance between the two centre lines.
- **EDGE:** 0.1 m, the margin each window keeps at its ends (section 3).
- **P:** the number of junction paths in `route[..=step]`.
- **Due:** the front is on a lane whose run ends in a loose step, and no change has begun.

### When a driver needs another lane

The route says so. A route that needs a change is a loose chain:
- the source run's pieces;
- then the junction path, whose `from` is the target run's last piece, not the source's;
- then the rest of the route.

A driver needs a change when its front is on a lane, and the first junction path after the front starts from a lane other than the route link before it. The target is the run whose last piece is that path's `from`. The ChangeRun that names it gives the side (section 3).

**When the signal begins.** The pass at the step's start starts the signal (section 4). It does so once the car needs a change and its front's progress is at least x_end − `change_within_m`. On a shorter run, it happens at the first pass after the front reaches the run, as on every run of the district.
- The data value is 200 m, in version 4 under `[gaps]`, at grade C.
- Its source line: "chosen for this slice: longer than every run of the district on which a change may be needed (the longest, the 183.5 m between J(-200) and J(-400)), so a driver may change anywhere on them; checked by T3L and the long runs".

Options weighed for where the signal starts:
- **From the run's start (no number).** Rejected: on a run of a kilometre, a driver would indicate for a kilometre.
- **From `indicator_m` (40 m).** Rejected: a change needs about D + L + 1 s, which is about 62 m at 50 km/h.
- **A number of its own.** Chosen.

**How long it signals.** The pass sets the record's `since` to the tick of its step. A change may begin only once now − since ≥ N, where N = ⌈`change_signal_s` × `TICKS_PER_SECOND`⌉. That is 60 for the data's 1.0 s.
- The state that step writes is the first to show the signal. So states since to since + 59 show the indicator with the body still in its lane: 60 states, at any speed. The earliest begin is in step since + 60.
- `since` is state: it is saved, restored and checked (section 6).

### How the body moves across

The body follows a smooth step: y = w·(3u² − 2u³), where u = travelled / D, clamped to [0, 1]. w is worked out once and is always positive (section 3). The rear follows the same curve one body length behind: u_rear = (travelled − L) / D, clamped.

The change's length is D = v0·√(6w / `curve_lateral_mps2`).
- **The curve's own term.** Its sharpest bend, 6w/D², is at its two ends. At speed v, its sideways acceleration there is `curve_lateral_mps2`·(v/v0)². That is at most the data's 2.0 m/s² (default.toml:52), since a change begins at or below v0.
- **Braking adds** y′ times the deceleration, where y′ is at most 1.5w/D: 0.112 to 0.132 on the district. That is about 0.3 m/s² at a comfortable 2.5 m/s², and 1.0 to 1.2 m/s² at the step's 9 m/s² (default.toml:51).
- **No bound on the sum is claimed.** The box follows a drawn path, and nothing in the simulation reads its sideways acceleration.
- **No number is added.** `curve_lateral_mps2` is the number the junction paths already use for the speed a curve allows.
- **On the district's main road** (w = 3.25 m, 50 km/h, speed factor 0.85 to 1.0), D is 36.9 to 43.4 m. The front takes D/v0 = √9.75 = 3.12 s to sweep across.
- **The front is across** at travelled = D. The change ends at travelled ≥ D + L. At v0 that takes 3.44 s for a car at speed factor 1.0, and 3.58 s for a van at 0.85.
- **The centre** crosses w/2 at u = 0.5 + L/(2D).

| path | new numbers | cost |
|---|---|---|
| smooth step by distance, D from v0 and `curve_lateral_mps2` (chosen) | none | 3.4 to 3.6 s at 50 km/h may look quick beside the player (risk R2) |
| a fixed time, moving across at a steady speed | one, with no source | the heading snaps at both ends |
| a jump into the lane | none | the box crosses 3.25 m in a tick and can overlap |

D depends only on the run and the driver. So whether a change fits is known when the route is drawn (section 5).

### Braking for a lower speed ahead (stage A, T-2321)

Today, `plan` walks the route ahead within 150 m. It brakes for every link whose desired speed is below the car's speed, once the braking needed passes 0.3 × b (traffic.rs:1621-1635). The desired speed on a lane is its limit times the speed factor. On a path it is the lesser of the factored limit of the lane it came from and the path's curve speed (`v0_of`, :1600-1607).

A cut piece repeats its lane's limit, because the cut clones the lane (`transform.rs:73`). So a car above its desired speed brakes for the piece's start as if it were a new limit. That is an answer decided per stretch of a lane, which rule 13 forbids (`system-model.md:189-197`).

**The rule becomes:** brake for a link ahead only where its desired speed differs from the link before it on the route.

```rust
let mut before = v0;
let mut distance = link_length(map, here) - car.s;
for &ahead in &car.route[car.step as usize + 1..] {
    if distance > look {
        break;
    }
    let target = v0_of(ahead);
    if target != before && target < car.v && distance > 0.0 {
        let needed = (car.v * car.v - target * target) / (2.0 * distance);
        if needed > config.driver.anticipation_share * car.driver.decel {
            accel = accel.min(-needed);
        }
    }
    before = target;
    distance += link_length(map, ahead);
}
```

- **A cut changes no event.** A cut adds a link with the same desired speed, so it adds no event and moves none. The sequence of events is the same however the lanes are cut, and only their distances round.
- **Real events are kept.** A real lower limit differs from the link before it. A curve makes `v0_of` of a path lower than its lane's (:1602-1606). Both are still anticipated, at the same distance as today.
- **A car above its own link's desired speed** is slowed by the driver model on that link, as today (`idm`, :1449-1469).
- **T-2321's numbers.** The free acceleration is 1.8 × (1 − (11/10)⁴) = −0.83538 m/s². The artificial demand was (11² − 10²)/(2·4) = 2.625 m/s².
- **What it changes in today's traffic.** It matters only for a car above its link's desired speed with a cut piece within 150 m. Whether today's runs hold such a car is measured, not assumed: stage A runs the drives and the district's long runs before and after.
- **The class (rule 25).** The builder lists every walk over route links in traffic.rs that reads a value per link. For each, the evidence says why a cut cannot add an event there, or reports the walk as a finding. Only the anticipation is changed here.

### How it chooses a gap

The gap is read from the snapshot (rule 20). It is judged by the driver model itself (`idm`, traffic.rs:1449-1469), at the end of the step in which the change would begin. A change may begin in a step only when all of these hold:

1. **Signalled:** now − since ≥ 60.
2. **Placed:** the front's progress is in the vehicle's window (section 3).
3. **Speed:** `queue_speed_mps` (3.0 m/s) ≤ v ≤ v0.
4. **A moving road:** in neither lane does a road user slower than 3.0 m/s have its rear within D + L ahead of the front.
5. **No grant:** `granted` is None.
6. **Beside:** no road user on the target has a body that overlaps the changer's along the road.
7. **Its own step.** The changer's decision for the step must brake no harder than its own comfortable deceleration.
   - The decision comes from `plan_on`, run on the route as the change will leave it: the target pieces from the front's place, the junction path, and road users on that path's siblings. The nearest road user ahead on the source pieces is added.
   - `plan_on` carries stage A's rule, so an unchanged limit beyond a cut is no braking event.
   - The decision's acceleration and room give the changer's speed and place at the step's end, through the step's own integration (traffic.rs:328-345). That code moves into one function, `advance`, which the step and this check both call.
8. **Behind.** This covers every road user that would then be behind the changer's rear, within the 150 m look-ahead:
   - road users on the target run;
   - road users on the junction paths into the target's first piece, and those `coming` to such a path;
   - the player's car, when it is on those links, or when its approach (`PlayerSeen::approach`) holds such a path.

   Each follower is taken at the step's end at its most demanding:
   - its speed grows by its own maximum acceleration for one step, and its place by the distance that gives;
   - its desired speed is the lower of the one on its link and the one on the next link of its route, if it reaches that link within the step.

   Its acceleration behind the changer at that moment, by its own driver values, must then be at least minus its own comfortable deceleration. The gap is measured along its own route to the changer's rear. Values come from the step's start through `old.cars[j]`, as `room_after` reads `min_gap` (traffic.rs:1788).

   **The player's car is a stand-in.** It counts as a vehicle of its size in its place (README rule 19), with the changer's driver values and desired speed. Its acceleration within the step is taken as the changer's maximum. This is a model of the player, not a bound on how the player drives. The guarantee below holds for the other drivers, and S4 walks the player's approach.

**Why nothing has to be assumed for the other drivers.**
- The driver model's acceleration falls as the follower's speed rises and as its gap shrinks. It rises with its leader's speed.
- At the step's end, the follower's real speed is at most the one taken, and its gap at least the one taken. The changer's speed is exactly the one taken, since its step applies the same decision through `advance`.
- So in the next step, the first in which it sees the changer, the follower's acceleration is at least the one checked.

**MOBIL.** The test has the form of MOBIL's safety criterion (Kesting, Treiber and Helbing 2007), with each road user's own b as its b_safe. Judging it at the end of the step the change begins in is this model's own construction, argued above; the paper does not supply it. MOBIL's incentive part is not used: the route decides when to change.

| gap rule | new numbers | cost |
|---|---|---|
| A. MOBIL's safety criterion at the step's end, each road user's own b (chosen) | none | strict: in dense traffic more changes are missed (the long runs count them) |
| A′. the same at the step's start (plan 2) | none | a follower may need more than b one step later (round 2: −2.086 against −2.0) |
| B. the desired gap s* both ways (plan 1) | none | proves the bound only at or below v0 and with a ≤ b, which the data does not enforce |
| C. MOBIL with the paper's b_safe of 4 m/s² | one, from motorway studies | a follower may brake past its comfortable deceleration |
| D. a fixed lead and lag gap in seconds | two at least | ignores the speed difference |

**Rule 22 is not touched.** The gap is the changing driver's own check, and no road user gives way to it. So it is not a second place that decides priority.

### What a cut can still move: the numerical inputs to admission

Admission's structural parts read no sum of lengths: who is a leader, which links count, rule A and the target. Its numerical inputs are listed here. Each one is tested at its threshold and on both sides, against the uncut or original answer.

| input | read by | what a cut does to it | test |
|---|---|---|---|
| distance to a lower desired speed ahead | condition 7, `plan_on`'s anticipation | adds the target pieces' rounded f32 lengths. On the 1 km diagonal: +5.432 mm densified, −0.214 mm split at 370 m then densified | T3D, T3B |
| a follower's gap along a junction path into the target | condition 8 | the path's length after densify, by micrometres | T2C |
| window edges and the last start place, against progress | condition 2 and the pass | none expected: the edges come from points no cut moves, and progress cancels the pieces the car passed | J2, T3L |
| a road user beside, or slower ahead within D + L | conditions 4 and 6 | f64 rounding of a difference of progresses, under a nanometre | T2C |
| the junction decision inside `plan_on`: amber, decision distance, stop zone, the line's distance | condition 7 | T-2306's existing step thresholds | inherited; any case one of this task's tests reproduces is recorded |

The safety results hold in every version with no record: T2's two bounds, no overlap and no overtaking (D-0184 (2)). A difference in them is a defect, never a row.

### How the snapshot places a body on two lanes

One function, `body_on(map, car, length)`, gives every link a body covers as (link, rear, front). Both values are metres from that link's start, not clipped.
- First come the route's links, from the front's piece back to the rear's, as `covered` and the registration loop walk them today (:1085-1101, :1217-1236).
- Then, for a begun change, come the source pieces, from the one under the front back to the one under the rear. They are found by walking from the source run's first piece by the front's source progress (its target progress plus a0), and by that less L.

Who reads it:
- `Snapshot::of` registers the values unclipped, as today. So a follower in either lane follows the changer.
- `covered` clips each pair to [0, the link's length], as today, for `band_excess` (:638-672).
- The Checks keep their own walk (traffic_tests.rs:431-454), and extend it by their own arithmetic (section 7).

The box's pose blends the two runs' points at the same place along the source's chord:
- front = the source point at progress x, plus (the target point at x − a0, less the source point) × smooth(u);
- rear = the same at x − L, with smooth(u_rear).

At travelled = 0 the pose is the source's, and at D + L it is the target's. The box lies along the chord from rear to front, as `centre_of` does (:1068-1082). The pose needs no `TrafficMap`.

### How the leader is found during a change

The driver follows the nearer of two leaders:
- the nearest road user ahead along its route, as today (`plan`, :1638-1681): on the target pieces, the junction path and its siblings;
- while travelled < D, the nearest road user ahead on the source pieces, up to the source run's end.

The room clamp (:339-345, through `Decision::room`) takes both. From travelled = D, only the route's leader counts. In the step in which a car begins, both leaders already count.

### What forbids overtaking

- A change is made only toward the lane the route needs, never for its own sake or to pass.
- A driver changes at most once on a run, and never back. A route drawn again after a miss adds no change on the run it is drawn from (section 4).
- Until its front is across, the driver follows the nearest road user ahead in both lanes.
- **Rule A.** A run with a lane going the same way on its far side is never a target. This keeps two drivers from opposite sides out of one middle lane.

Two changes in one step are either safe or refused. Tests S1 and S2 cover the three cases: two in one lane both changing, two swapping lanes, and two level with each other.

## 3. Where lanes may be changed (brief point 2)

This is plan 3's section 3, which round 3 accepted. Only the line numbers are updated.

**Worked out once.** `TrafficMap::new` (traffic_map.rs:241-389) also works out:
- `run_first` and `run_last`: each lane's run's first and last pieces;
- the ChangeRuns: for each run that ends before a junction and each side, at most one, keyed by the source's last piece and the side.

Terms: P0 and P1 are the source run's first and last centre-line points, and u = (P1 − P0)/|P1 − P0|. along(Q) = (Q − P0)·u. l(Q) is Q's offset from the source's chord, with `Location::offset`'s sign (locate.rs:24). Q0 and Q1 are the target's first and last points.

A ChangeRun exists only when all of these hold:
1. **After a junction.** Both runs begin at a junction path's end. So no change is made on an entry run.
2. **Named beside.** The source pieces that name a lane going the same way on that side (`Side::beyond`, road-network lib.rs:49-64) all name lanes of one run, and at least one does. A cut can leave a median there (`with_one_lane_cut`, traffic_tests.rs:2011-2050).
3. **Plain chains.** In both runs, every piece but the first has one lane before it, and every piece but the last has one lane after it.
4. **Straight.** Every centre-line point of each run lies within `ABREAST_M` = 0.05 m of its own chord.
5. **Abreast.** |along(Q0)| ≤ `ABREAST_M` and |along(Q1) − |P1 − P0|| ≤ `ABREAST_M`.
6. **Parallel, on its side.** |l(Q0) − l(Q1)| ≤ `ABREAST_M`, and both offsets have the side's sign.
7. **Rule A.** No target piece names a lane going the same way on its far side.
8. **Real.** w = (|l(Q0)| + |l(Q1)|)/2 > 0, and the limit is positive.

Its values:
- `side`, `source_first`, `target_first`, `target_last` and w;
- a0 = along(Q0), x_start = max(0, a0) and x_end = min(|P1 − P0|, along(Q1));
- `limit`: the highest `TrafficMap::limit` of all pieces of both runs (traffic_map.rs:333-337);
- `forbidden`: stretches of along that no changing body may cover, merged where they touch within 1e-3 m:
  - each pedestrian crossing that names a piece of either run, from its four corners (road-network lib.rs:159-162);
  - each source piece whose line toward the target is not `Broken`, from its end points (lib.rs:43-53). A line that may be crossed only from the other side counts as solid; the symmetry check allows one-sided lines (:332-359).

**What a cut changes.** Every geometric value comes from points a cut keeps, or from properties a cut copies (`transform.rs:73`). So the geometric values are the same bit for bit. The lane ids are not, because a cut appends pieces (`transform.rs:35-40`). Tests compare ChangeRuns through the points their ids name (T3L).

**Per vehicle.** Pure functions in `traffic_map.rs` take only numbers: the ChangeRun, L, the speed factor and `curve_lateral_mps2`.
- D = v0·√(6w/a_lat).
- The front may begin at progress x0 when x_start + L + EDGE ≤ x0 ≤ x_end − D − L − EDGE. The span [x0 − L − EDGE, x0 + D + L + EDGE] must also meet no forbidden stretch.
- x_last, the window's largest x0, is the last place a change may begin.

So no part of a changing body is ever on a junction path, over a crossing, or beside a line it may not cross. EDGE covers the gap between progress and the chord. Test D3 holds that excess under 1 cm.

**The left-turn lanes.** The approach to J(-400) has a solid line between lanes 0 and 1 for its last 40 m (`lanes.rs:305-311`). That stretch is forbidden.

**The district's windows**, estimated from `lanes.rs:145` and the widths; the tests assert the real ones:
- **S2**, from J(-200) to J(-400): about 183.5 m, with its crossing at about 90 to 94 m.
  - a car at speed factor 1.0: x0 from 4.5 to 42.1 m; a van at 1.0: 5.5 to 41.1 m;
  - a car at 0.85: 4.5 to 48.6 m, and 98.5 to 102.1 m;
  - a van at 0.85: 5.5 to 47.6 m, and 99.5 to 101.1 m.
- **S3 and S4 northbound**: about 85.1 m each.
  - a car at 1.0: 4.5 to 37.2 m; a van at 1.0: 5.5 to 36.2 m;
  - a car at 0.85: 4.5 to 43.7 m; a van at 0.85: 5.5 to 42.7 m.
- **S3 southbound** ends in the solid line, so no change fits there (Limits, section 12).

**Rule 13.** The geometric values and every window are the same bit for bit, and decisions compare a vehicle's progress with them. Section 2 lists what a cut can still move. Section 8 holds each item to the original answer.

## 4. A driver who cannot change in time (brief point 3)

**The pass.** At the step's start, before `Snapshot::of` (traffic.rs:322), one pass looks at each car alone. It reads nothing of any other road user, so it keeps rule 20. For a car whose change is due:
- **A miss.** If its progress is past x_last, or its window is empty, its route is drawn again. Its amber, grant and record are cleared, and the report lists it in `missed`.
- **The signal.** Otherwise, the record starts with the side and `since` = now. This happens once its progress is at least x_end − `change_within_m` and it has no record yet.

The snapshot is then taken of the cars as the pass left them. So every decision of the step reads the redrawn route.

**The redraw.** The route becomes `route[..step]` followed by the walk from the front's piece (section 5), with three differences:
- its only candidate is its own lane;
- no lane beside is added on that first run;
- its draws belong to the next generation. `redraws` goes up by one, to g. Every draw of the walk then takes counter (g << 32) + c, where c is the counter the arrival's walk uses: 8, 9, or 10 + n for the turn at junction n. Here n counts the route's junctions from its first, with the junction paths in `route[..step]` included.

**The bound on redraws.**
- **The invariant:** redraws ≤ P, and redraws ≤ P − 1 while a change is due.
- **Why it holds,** event by event:
  - **Arrival:** redraws = 0 and P = 0. An entry run never needs a change (ChangeRun condition 1).
  - **Passing a junction path:** P rises by one, and redraws stays. If a change is due on the new run, redraws ≤ P − 1 still holds.
  - **A miss:** it needs a due change, so redraws ≤ P − 1 before it and ≤ P after. The redrawn run gains no lane beside, so its route is joined and no change is due on it.
  - **A begin** replaces lanes in `route[..=step]`, never a path. So P stays, and nothing is due afterwards.
  - **A restore:** the check below refuses any state outside the invariant.
- **The limits.** `step` is u16 (traffic.rs:129-151), and a route holds at most u16::MAX links (below). So P ≤ 65,535, and redraws ≤ 65,535.
- **No reuse.** g << 32 is at most 2^48, and c is below 2^32. So the counters of two generations never meet, and nothing overflows. `draw`'s `wrapping_add(1)` is one-to-one, as today.
- **No error path.** The increment is a plain `+ 1`, with a comment naming the invariant and the restore check. The Checks assert the invariant after every step (section 7).

**The route's length.**
- **Why it is needed.** The front's link index is u16, and the step adds one to it as the front passes a link (traffic.rs:356). It then leaves when that index reaches the route's length (:357-359). `junction` stores a route index as u16 (:1569). A route of more than 65,535 links would overflow both.
- **Why it is now reachable.** Today an arrival's walk is short: at most six junctions, then a way out, within `4 × lanes` iterations (:913, :929). A redraw lengthens the route, so growth is now possible in principle.
- **The bound.** The redraw walk adds no link that would take the route past u16::MAX links. A vehicle whose walk stops there leaves where its route ends, as :357-359 lets any vehicle leave.
- **How far away it is.** On a network cut every metre, 65,535 links are about 65 km: over an hour at 50 km/h, against the tests' 900 s leave check.
- **The restore** refuses a longer route for a car or a waiting arrival.

**What it keeps and what it forgets.**
- **The route's indices.** Up to the run's last piece the route is unchanged, so `step`, `s` and the next path's index stay.
- **The amber** is cleared. The new path's amber is then decided like any amber first seen (:1475-1500).
- **The grant** is cleared, because it named the old path's index.
- **`stood` and `waiting_since`** are kept, whatever their values. Both belong to the junction ahead (traffic.rs:361-362), and the redraw keeps that junction and its line.

The driver never stops to wait for a gap.

| rule | cost |
|---|---|
| keep the lane, draw the rest again (chosen) | what is driven can differ from what was drawn; round 1 ruled that rule 19 allows it |
| wait at the window's end for a gap | the player standing in the target lane holds the driver for ever; fails acceptance 4 |
| wait, then draw again after a time | the same dependence, only later, plus a number with no source |

**Rule 19, as round 1 ruled.** The arrival records stay as drawn, and every draw stays keyed (`system-model.md:237-245`). Rule 19's Kept by gains one sentence (section 11).

**The blocked-lane tests** are T4, T4b and T4c (section 8). T4's player stands in S3's lane 0 at [1.625, −450.0], facing north. Its rear is about 39.5 m into S3. Every window place has the player ahead within D (condition 4) or beside (condition 6).

## 5. Routes (brief point 4)

This is plan 3's section 5, plus the route's length bound.

`route` (traffic.rs:892-1041) gains five parameters:
- the junctions already passed;
- the vehicle's length;
- its speed factor;
- its generation;
- the number of links already in the route.

`schedule` (:859-890) already draws the kind and the driver before the route, so it passes them in.

The walk changes in five places:
1. **Lanes beside.** After the place filter (draw 8, :958-968), lanes beside are added for each candidate in order, left then right.
   - They are added only on runs after the walk's first one.
   - A lane beside is added only where a ChangeRun exists for the candidate's run and side, and the target is not already a candidate.
   - The vehicle's window there must hold a stretch at least v0·DT long. That stretch must lie beyond both x_start + L + EDGE and the place where its signal would end at v0.
   - The added link is `(candidate, Link::Lane(target_last))`, marked as a step into the lane beside, so the trace drops it (:1031-1040).
   - A candidate in the middle of three lanes may gain both outer lanes. On two-lane roads the candidates at most double.
2. **The kinds.** The kinds of turn are collected in path order, as now (:994-1018).
3. **The chosen paths.** These are the lanes' own paths for the drawn turn. Only if the lanes' own paths do not offer that turn are the paths of the lanes beside taken. In the branch after `max_junctions` (:984-993), the best path over all is kept, preferring the lanes' own.
4. **The trace** drops marked links, which leaves the loose chain of section 2.
5. **The length.** The walk stops before the route passes u16::MAX links (section 4).

**Every draw of a walk** takes counter (g << 32) + c. With g = 0 that is today's counter.

What this does on the district:
- **The first two junctions do not change.** The test at traffic_tests.rs:1930 still holds.
- **J(-500), northbound in lane 1:** the left into Mill lane is offered, through a change on S3. Its share among the turns offered is 0.25.
- **J(-600), northbound in lane 1:** the left is offered, through a change on S4.
- **Networks with one lane each way** are unchanged byte for byte. So the large grid is the control.

**Arrivals stay independent (rule 19, acceptance 3).** The schedule reads only keyed draws. Lane changes never touch an `Arrival`, and no change is made on an entry run. The routes drawn on a cut network keep their lanes and paths (traffic_tests.rs:2052-2114).

**T-2229's helpers change with the class.**
- `route_problem` (traffic_tests.rs:1864-1890) accepts a Lane-then-Connector step where the table holds that loose step and the arrival's own window on it is not empty.
- The share tests at :1930 and :2157 keep their counting.
- The two-lane grid test at :2249 now meets loose chains, which it checks through `route_problem`.
- These are changes of the class, not fits to the new behaviour (rule 25). The handoff lists each one.

## 6. State, step and restore: the code by file

**`traffic_map.rs`**, vehicle-free, about +300 to 340 lines (from 507 to about 840):
- `run_first`, `run_last`, the ChangeRun table and `ABREAST_M` (section 3);
- the per-vehicle functions: the change's length, the window, x_last, the smooth step and the blended pose;
- the progress of a place, walked from its run's first piece, and the place at a progress;
- `joined` and `loose_step`, the two tests of a route's chain;
- `junction_paths(route, step)`, which gives P, and `due(...)`;
- the record's checks, taking plain values: side, D against its formula, the `travelled` bounds and the begin place;
- `MAX_ROUTE_LINKS = u16::MAX as usize`.

Every function takes the road network, the table and numbers, never a `Car`, a `Driver` or a `Snapshot`. The file keeps clear of the word "extern" (`tests/traffic_modules.rs:14-24`) and of `TICKS_PER_SECOND` (`traffic_map_alone.rs:28-35`).

**`traffic.rs`**
- **Stage A, `plan`'s anticipation** (:1621-1635): the rule of section 2. This is the only change to traffic.rs at FA.
- **`draw`** (:67-77): its counter becomes `u64`, and `counter.wrapping_add(1)` replaces `u64::from(counter) + 1`. Every counter of today keeps its value. Callers that pass a literal compile unchanged (`tests/traffic_replay.rs:75`, `tests/traffic_setup.rs:295,321-322`).
- **`Car`** (:129-151) gains two fields:
  - `lane_change: Option<LaneChange>`, where `LaneChange { side: i8, since: u64, begun: Option<Begun> }` and `Begun { source: LaneId, length: f64, travelled: f64 }`;
  - `redraws: u32`, bounded by section 4's invariant.
- **`StepReport`** (:180-185) gains `began`, `missed` and `cut_short`: (identity, tick) lists sorted by identity, like `entered` and `left`.
- **`Traffic::lane_changes`**, public, for the tests' checks. For cars with a record or a redraw it gives (identity, side or 0, travelled if begun, redraws, P), in storage order.
- **The pass** (section 4): a function of one car, called at the start of `step` (:319), before `Snapshot::of`.
- **`advance(v, decision, emergency) -> (v, ds)`**: the step's integration (:328-345), moved into one function.
- **`plan`** (:1592-1742) runs on a car it is given (`plan_on`). `plan(i, …)` calls it with `old.cars[i]`. For a signalling car, `plan` also decides whether it may begin. `Decision` (:1437-1445) gains `begin`.
- **`step`** (:319-444) does, per car and in order: the plan; a begin's rewrite; the advance through `advance`, with `travelled` grown by the same distance; the end at travelled ≥ D + L; and a `cut_short` end if the front reaches a path mid-change.
- **The rewrite at a begin.**
  - Let k be the route index of the piece under the rear, and j that of the source run's last piece.
  - The route becomes `route[..k]`, then the target pieces from the one beside the rear to `target_last`, then `route[j+1..]`.
  - `step` and `s` become the target piece and place at target progress x − a0.
  - The next path and its signal group stay, so a cached amber stays valid. `granted` is None. `stood` and `waiting_since` are kept.
  - The step does not read the cached junction decision's path index for a moving driver: the standoff's winner is a driver standing at its line (traffic.rs:1345-1348).
- **`body_on`, `covered` and `centre_of`:** the walk and the blended pose (section 2). The registration loop (:1217-1236) calls `body_on`.
- **`indicator`** (:1135-1152): the record's side while there is a record, otherwise the turn within `indicator_m`.
- **`Traffic::check`** (:755-818) gains `now`. It refuses, in this order:
  1. a route of more than u16::MAX links, for a car or a waiting arrival;
  2. a driver value that is not finite or not positive, for a car or a waiting arrival;
  3. a record whose `side` is not −1 or 1, or whose `since` is after `now`;
  4. a record on a car whose front is on a path;
  5. for a begun change: `source` out of range (checked before any lookup), no ChangeRun for `(source, side)`, or a front piece outside that ChangeRun's target run;
  6. a D that is not finite, not positive, or more than 1e-9 m from its formula;
  7. a `travelled` that is not finite, is negative, or is at least D + L;
  8. a begin place off the shared stretch by more than `ROUNDING_M` (traffic_map.rs:411);
  9. a body that is not all on target pieces behind the front;
  10. a signalling record on a car whose change is not due to that side;
  11. a route that is not a chain;
  12. redraws > P, or redraws ≥ P while a change is due.
- **Test-only helpers.** `decide` (:2084) and `explain` (:2135) apply the pass first, and `explain` names the condition that refused. `damage` (:2186-2222) gains RC's cases. New helpers: setters for `since` and `redraws`, a reader of progress, and a placer by progress.

**`traffic_data.rs`.** `Gaps` gains `change_within_m` and `change_signal_s`, each with a doc comment. Both join `check`'s list of positive finite values.

**`snapshot.rs`.** `FORMAT_VERSION` goes from 11 to 12 (:19). The note at :10-18 gains "12 a vehicle's lane change and its redraws, T-2107". If another build bumps it first, this build takes the next number. The replay's format 6 is not touched (replay.rs:32).

**`lib.rs`.** `State::check` passes `self.tick` to `Traffic::check` (:185). Test RC goes into its test module, beside :726-765.

**`data/traffic/default.toml`, version 3 to 4.**
- **Version note** (:37-40): "4: T-2107: change_within_m and change_signal_s, the lane change's distance and signal time."
- **`change_within_m = 200.0`**, under `[gaps]` (:57-71). Its comment is "the signal for a lane change begins this far before the junction's line". Grade C.
- **`change_signal_s = 1.0`**, under `[gaps]`. Its comment is "a lane change begins only after its signal has shown this long: the rules preset's signal_min_s". Grade C.
- **The header's date sentence** (:11-12) gives both new values the date the builder writes them, with T-2107.
- **A source bullet** joins :30-34: "The lane change's distance and signal time (T-2107): chosen for this slice (grade C), no source. change_signal_s is the rules preset's signal_min_s (data/rules/presets/default.toml:25), held at or above it by test D2."
- **`curve_lateral_mps2`'s comment** (:52) adds: "and the sideways acceleration that sets a lane change's length (T-2107)".
- **Stage A changes no data.**

**The fault engine** does not judge the other drivers. These numbers make them look right beside the player, who is judged:
- the indicator shows for `signal_min_s` (presets/default.toml:25);
- only broken lines are crossed;
- no change goes through a junction, which `street.rs:385-388` would not count as a change.

**`game/tests/traffic_frames_data.toml`.** Both fields are added, and `version` goes from 1 to 2 (:19-20). `exercise.rs:129-161` enforces that it equals the shipped data.

**`traffic_tests.rs`**, about +1,950 lines:
- the record harness, the new tests and the Checks (sections 7 and 8);
- `long_run_on` (:681-762) returns and prints the change counts;
- `decisions_as_afresh` (:3677) applies the pass first;
- "Since T-2321:" and "Since T-2107:" paragraphs in the file header.

**`tests/traffic_replay.rs`.** Test SR, about 160 lines, uses `new_sim`, `pick`, `Moment` and `assert_same` (:30-109).

**Size.**
- `traffic.rs` holds 2,031 production lines now. Stage A adds about 3.
- The lane change adds about 380 to 450: the pass, the begin's check, the rewrite, the walk, the restore checks, the generations, the bound and the route walk's lanes beside. So the file may end near 2,415 to 2,485.
- The builder counts with `count()` of `tools/module-graph.py` as soon as the change compiles.
- Above 2,500 it stops, since D-0096 then asks for a split plan. The split would move the route walk (`route`, `schedule`, `headway`, `draw`, `Arrival`, `Driver`) into `traffic_routes.rs`, as T-2230 moved the map. That split is its own plan (F4).

## 7. The checks (brief point 5)

`Checks::after` (traffic_tests.rs:325) keeps every check it has:
- **Overlap** (:332-356) reads the boxes' corners from `vehicles`, so it sees the blended poses.
- **Band** (:357-365) counts both lanes through `covered`.
- **The clear-junction walk** (:431-454) adds the source pieces of a begun change, found by its own sums of link lengths, never through `body_on`.

New checks run after every step. Each failure names the vehicle as `0x…`, so that `explained` (:803) prints it:
- "vehicle {id:#x} changing lane covers junction path {c}";
- "vehicle {id:#x} changing lane is over the crossing on lane {l}", by the box's corners against the crossing's area;
- "vehicle {id:#x} changing lane is beside a line it may not cross on lane {l}";
- "vehicle {id:#x} began a change its route did not need (to the {side})";
- "vehicle {id:#x} began a second change on one run";
- "vehicle {id:#x} passed {other:#x} while changing lane". At the begin, the Checks record the road users ahead within 150 m in both lanes. Until travelled = D, each must stay ahead or leave the run;
- "vehicle {id:#x} began changing lane {n} ticks after its signal began, fewer than 60";
- "vehicle {id:#x} cut a lane change short at a junction path": any `cut_short`;
- **New, the jump check:** "vehicle {id:#x} went from lane {l} onto junction path {c}, which starts from lane {f}".
  - It fires when the front's link was a lane in the previous state and is now a path. The Checks walk forward from that lane along lanes joined end to end, to its run's last piece, by the network's own `next` links.
  - The path's `from` must be among the lanes walked. A front that follows a loose step without a change fails, even where the red-line check (:465-479) does not look.
- **New, the redraw check:** "vehicle {id:#x} has {r} redraws after {p} junction paths". It counts P from the route itself and enforces section 4's invariant.

**Counting.** The Checks count `began` and `missed`, and `long_run_on`'s line adds "{began} lane changes, {missed} missed". The district's tests assert that a change began on every seed. The large grid asserts that none did.

## 8. The tests (brief point 6)

Every test first asserts its scene in a "scene:" message: the car, its lane, the route's need, the window from the formula, and who is where. "Red on F1" means the test fails on F1 using only the API that exists there. The names are proposals.

### The record (D-0184's interim)

A small harness in `traffic_tests.rs`, `mod record`, holds each numerical difference a test reproduces.
- **A row:** task (T-2306), test, version, case (seed and offset), tick, predicate, expected answer, observed answer, error, and unit. The version names the cut and densify order.
- **`hold_to(record, outcomes)`** compares each outcome with the reference answer:
  - agreement with no row passes;
  - a difference that matches its row passes. The row's tick, predicate and answers must be equal, and its error equal to within 1e-6 of itself;
  - a difference with no row fails, and prints the row in the record's form;
  - a row whose difference is gone fails: "exact agreement is now required: remove the row".
- **Each record has an ignored twin**, `#[ignore = "T-2306: … exact agreement once T-2308 lands"]`, which requires no difference at all. It is red today: that is the executable expected failure.
- **A row is recorded only if** its error in metres is within that version's measured length difference from the original line, which the test prints. Any other difference is a finding, and the build stops.
- **The reproduction command** is in each test's doc comment. The session logs each test's name, its rows and the command's output on T-2306's work log, as T-2306's acceptance 2 asks.
- **H1** (`the_record_fails_an_unlisted_difference_and_a_listed_row_that_agrees`) feeds the harness one unlisted difference and one listed row that agrees. Both must fail.

### Stage A: T-2321

- **TA, the planner** (`an_unchanged_limit_after_a_cut_is_no_braking_event`).
  - **The world:** two clear parallel runs of 200 m between two junctions, with both lanes going the same way. Built from district-gen TOML, as `measured_grid` writes one (traffic_tests.rs:5590). The source lanes' `speed_limit_kmh` is set to 45 and the target's to 36.
  - **Scene:** a car on the target at 20 m, v = 11 m/s, speed factor 1, a = 1.8 m/s² and b = 2 m/s², with no road user near.
  - **Versions:** uncut; both lanes cut at 24 m; and four seeds of cuts on both sides of the front, all with unchanged limits.
  - **It asserts** that `decide`'s acceleration is −0.83538 m/s² in every version, to within 1e-12 m/s².
  - **Positive controls:**
    - a real lower limit: the target's piece from 30 m is set to 25 km/h;
    - a curve: the junction path at the run's end has its curve speed set through `tmap.curve` to 3 m/s, with the car placed so that the curve's need exceeds b.
    - Each asserts the acceleration the test computes itself, in every version.
  - **On FT** it carries `#[ignore = "T-2321: an unchanged limit after a cut brakes the car"]`. Run with `--ignored`, it fails on the cut versions. Their row is: tick 0, the planner's acceleration, expected −0.83538, observed −2.625, error 1.78962 m/s².
  - **On FA** the marker is removed, and it passes in the ordinary suite.
  - **Mutants.** M-anticip restores the old loop and turns TA red. M-flat drops the anticipation and turns the positive controls red.
- **TA2, admission** (`a_lane_change_is_admitted_the_same_when_an_unchanged_limit_is_cut`), from F2.
  - **Scene:** T-2321's scene on the same world, with the car on the source at 20 m and the change to the target due. Its signal is 60 ticks old. Every other condition passes: the scene asserts each of them through `explain`.
  - **It asserts** that the change begins on the same tick in every version, and that its own-braking value is −0.83538 m/s².
  - **The controls** refuse in every version, by condition 7.
  - **For every admitted change** it runs the Checks and T2's two bounds.
  - M-anticip turns it red.

### Changes and gaps

- **T1, a change into a safe gap** (`a_driver_changes_into_a_safe_gap_where_its_route_needs_the_lane_beside`).
  - **Scene:** a car placed (`Traffic::place`, traffic.rs:2040) on lane 1 of S3 at x = 2 m, at its v0. Its route needs lane 0 for the left into Mill lane. A helper builds the loose chain, like `route_to` (traffic_tests.rs:241).
  - **It asserts:**
    - the signal begins in the first step, and the change at least 60 ticks later, inside the window;
    - the offset moves only toward lane 0, and crosses w/2 at u = 0.5 + L/(2D);
    - the front is across at D, and the record ends when travelled first reaches D + L;
    - the indicator shows left from the signal's start to the record's end;
    - the car turns left.
  - It walks both kinds and speed factors 0.85 and 1.0.
  - Red on F1: the jump check fires at the run's end. M-rewrite, a begin without the rewrite, turns it red.
- **T1r, to the right** (`a_driver_changes_to_the_right_as_it_does_to_the_left`): the same on S4, for the right at J(-600). Red on F1.
- **T2, the gap at the step's end** (`a_gap_is_judged_where_the_followers_first_see_the_changer`).
  - Seeded scenes put the changer with a leader in its own lane, and one or two road users in lane 0: ahead, behind, or on the path into lane 0.
  - Driver values are drawn independently through `Run::driver` (traffic_tests.rs:185-193), with a > b among them. Speeds reach 1.2 v0, and one scene gives the two lanes different limits.
  - **Family a, 16 seeds:** the follower's acceleration at the step's start is within 0.1 m/s² above its −b.
  - **Family b, 16 seeds:** round 2's scene and its variants.
  - **It asserts two bounds, unconditionally:** the changer's own acceleration in the begin's step is ≥ −b_c, and every follower's acceleration in the next step is ≥ −b_f − 1e-9. The test computes these accelerations itself, never calling `idm`.
  - A scene within 1e-6 m/s² of a bound is drawn again. This is a single world, so no cut question arises here.
  - **Mutants:** M-first, M-own and M-behind.
- **T2C, the gaps under cuts** (`the_gaps_a_change_reads_are_held_to_the_plain_network_under_cuts`), with its ignored twin.
  - **Three thresholds, on S3, each placed by bisection in the plain district:**
    - a follower on the left path from Cross street into lane 0, placed so that its checked acceleration is −b_f + δ;
    - a road user beside, at the edge of overlap;
    - a slow road user at D + L ahead.
  - **Offsets:** δ ∈ {−1e-6, −1e-9, 0, +1e-9, +1e-6} m/s² for the follower, and ±1 µm and 0 for the other two.
  - **Versions:** plain; densified at 1 m; with `with_one_lane_cut` of each lane; and seeded cuts.
  - **The answer compared** is whether the change begins. Differences go through the record.
  - **Predictions:** rows only for the follower, at |δ| ≤ 1e-6, and only where densify moves the path's length. None for the other two.
  - T2's two bounds hold in every version.
- **G1, the signal from the run's entry** (`the_indicator_shows_for_a_second_before_a_change_from_the_run_entered`). Let t be the step in which the front first reaches S3. The state of t shows no indicator, states t + 1 to t + 60 show it with the body in its lane, and no change begins before step t + 61.
- **G2, too fast** (`a_driver_faster_than_its_desired_speed_does_not_begin_a_change`). A car at 1.2 v0 does not begin while v > v0. Mutant M-v0 turns it red.
- **G3, a restore while signalling** (`a_restore_while_signalling_keeps_the_signals_start`). After a postcard round trip, the begin falls on the same tick.
- Mutant M-signal turns T1, G1 and G3 red.

### Where, and cuts

- **T3, a cut lane** (`a_lane_change_does_not_depend_on_how_the_lanes_are_cut`).
  - The T1 scene runs on the plain district, on `with_one_lane_cut` of each of S3's lanes, and on seeded cuts with `densify`, as the cut test makes them (traffic_tests.rs:856-901).
  - It asserts the same ticks for the signal, the begin and the end, lateral offsets within 1e-4 m, and places within 1 cm every 30 ticks. A tick difference goes through the record, under the rule above.
  - The existing cut test also asserts that a change began in its run. Its own equalities are unchanged.
  - Red on F1. M-cut turns it red.
- **T3L, a long diagonal run** (`a_lane_change_does_not_depend_on_how_a_long_diagonal_run_is_cut`), with its ignored twin.
  - **The world:** a two-lane world in district-gen TOML, with a straight run of about 1 km before a crossroads that offers left from lane 0. It also comes turned by (0.8, 0.6).
  - **The cuts:** the source only, the target only, and both at different places, all densified to 1 m.
  - **The table:** each ChangeRun of a cut world is matched to the plain world's by its runs' four end points and its side. The geometric values and every window must be equal bit for bit.
  - **The boundary:** the front comes within 2 mm before x_last in tick t and passes it in the next. A car in the target lane opens or closes the gap in that tick, with at least 1 mm to spare.
  - **Answers:** the begin or the miss, and its tick, go through the record. The prediction is none.
  - It prints each run's polyline-to-chord difference, and some must exceed 1 mm so that the mutants bite.
  - **Mutants:** M-end and M-sum.
- **T3D, the braking check at its critical distance** (`the_braking_check_on_a_long_diagonal_is_held_to_the_original_line_at_its_critical_distance`), with its ignored twin.
  - **The world:** T3L's turned world, translated so that the target run's first point is the origin. It is sized so that the target run's centre is exactly [(0,0), (800,600)].
  - **The scene asserts the lengths before anything else:** 1000.0 uncut; 1000.005432129 densified at 1 m; 999.999786377 split at 370 m and then densified, each to within 1e-9 m. If the world cannot give these, the builder fixes the world, never the figures.
  - **The event:** the junction path after `target_last` has its curve speed set to 3 m/s. The car changes from lane 1 to lane 0, with v = 50/3.6 m/s, speed factor 1, b = 1.8 m/s² (`Run::driver`) and its signal 60 ticks old.
  - **The reference:** r = 1000 − (x − a0) on the original line. The need is (v² − 9)/(2r), and the reference admits when −need ≥ −b.
  - **d\*:** (v² − 9)/(2b) = 51.083676 m, computed in f64 by the test. At that point, x ≈ 948.916 m lies inside the window, which ends near 952.13 m.
  - **Offsets from d\*:** −20, −6, −5, −1, −0.1, 0, +0.1, +1, +6 and +20 mm.
  - **Versions:**
    - uncut, the control, which must agree everywhere with no row;
    - target densified;
    - target split at 370 m, then densified;
    - source densified only, a control that must agree, since the remaining distance reads only target pieces;
    - both densified.
  - **Scene:** `explain` must show the curve's anticipation as the only input below the free acceleration.
  - **Predicted rows** (error = observed need − reference need):
    - target densified, and both densified: at −5, −1 and −0.1 mm, admit instead of refuse. The distance error is +5.432 mm, and the error about −1.914e-4 m/s².
    - split then densified: at +0.1 mm, refuse instead of admit. The distance error is −0.214 mm, and the error about +7.53e-6 m/s².
    - at offset 0, a row for whichever of these two disagrees with the reference's own answer there.
  - Every row names T-2306, as its "Braking" case asks.
  - **M-flat** turns it red, since nothing refuses. **M-anticip** changes no row: the cuts are below the event.
- **T3B, a seeded family near the threshold** (`the_braking_check_near_its_threshold_is_held_to_the_original_line_under_seeded_cuts`), with its ignored twin.
  - **The world:** T3D's, with two events in turn:
    - the curve of 3 m/s;
    - a real lower limit: the target's last 80 m authored at 20 km/h, made by a cut at 920 m with the second piece's limit set, before any seeded cut.
  - **The cuts:** four seeds of `seeded_cuts` on the target alone, and on both runs at different places, densified at 1 m.
  - **Offsets** from each event's d\*: ±20, ±6, ±1, ±0.1 and 0 mm.
  - Rows are recorded under the harness's rule. Each prints its version's measured length difference.
- **T7, where** (`no_change_covers_a_crossing_or_a_line_that_may_not_be_crossed`). Cars in lane 0 of S2 need lane 1 to go straight at J(-400). Every change's span misses the crossing and the solid stretch. Red on F1. Mutants M-solid and M-crossing.

### Misses and junctions

- **T4, a blocked lane** (`a_driver_that_finds_no_gap_in_time_keeps_its_lane_and_never_waits`).
  - With section 4's scene, the test's own arithmetic shows that every window place has the blocker ahead or beside.
  - The driver never begins and never falls below 3 m/s. It is redrawn in the first pass after its x_last, with generation 1.
  - Red on F1. Mutants M-wait and M-tick.
- **T4b, the redraw's draw** (`a_missed_change_draws_the_turn_again_from_counters_of_its_own`). S2's lane 0 is blocked. The shares of straight (0.75) and right (0.25) hold within three standard errors, and each turn equals the test's own pick from counter (1 << 32) + 11. Mutant M-counter.
- **T4c, a second miss from the bound** (`a_second_missed_change_draws_from_counters_no_earlier_walk_used`).
  - **The world:** `measured_grid_with(6, 2)` (traffic_tests.rs:5634).
  - **The draws:** for the identities whose generation-1 walk needs lane 0 at the junction after the next, their generation-2 turns hold the shares. Each equals the test's pick from counter (2 << 32) + 10 + m.
  - **The state:** one such vehicle drives two misses beside a car kept level with it in lane 0.
    - Run 1: redraws reads 1, then 2.
    - Run 2: before its first miss, the setter puts redraws at P − 1. It then reads P after the first miss and P + 1 after the second.
    - Between the misses, the traffic and physics go through postcard and `Traffic::check`. The restored run misses on the same tick with the same route.
    - The generations the vehicle used are all different.
  - Mutant M-generation turns it red.
- **J1, a fallback across signal groups** (`a_missed_change_forgets_the_amber_of_the_path_it_no_longer_takes`). At the miss, `memory().1` is None and `next_signal` is the other group. The car enters only on that group's green. Mutant M-amber.
- **J2, the last start place** (`a_change_may_begin_at_its_last_place_and_is_redrawn_just_past_it`), with its ignored twin.
  - The car is placed by progress, tuned by ulps: exactly at x_last; just past it; and a step that carries it across.
  - It runs on the plain district, on each lane of S3 cut alone, and on both cut at different places, densified.
  - The answers go through the record, and the prediction is none.

### Safety cases, seeded

Each case walks 16 seeds and holds the overlap check, T2's two bounds and the passing check, unconditionally:
- **S1, a swap** (`two_drivers_swapping_lanes_begin_only_where_both_gaps_hold`).
- **S2, following changes** (`a_driver_changing_behind_another_keeps_behind_it_in_both_lanes`). Mutant M-source.
- **S3, a follower on a path** (`a_vehicle_on_a_path_into_the_new_lane_counts_as_a_follower`).
- **S4, the player coming** (`the_players_car_coming_to_that_path_counts_as_a_follower`).

### The walk

- **O1** (`a_changing_body_is_where_its_box_is_on_both_lanes`). The production walk is compared with a list the test computes from its own geometry, on the plain district and with each lane cut.

### State and restore

- **T9, a mid-change snapshot** (`a_vehicle_changing_lane_survives_a_snapshot`), like the waiting-line snapshot test (traffic_tests.rs:2286). Ten minutes on, both runs have the same bytes.
- **D4, the counters** (`the_redraw_counters_never_overlap_up_to_the_largest_generation`).
  - Take g ∈ {0, 1, 65,534, 65,535} and c ∈ {8, 9, 10, 10 + 65,534}.
  - Every (g << 32) + c is computed with `checked_shl` and `checked_add`, none overflows, and all are distinct.
- **RC, corruption through the restore API** (`a_snapshot_with_a_lane_change_the_state_does_not_fit_is_refused`, in `lib.rs`).
  - **The drive:** the district's free drive with the shipped traffic, arrivals doubled, the start moved to [1.625, −450.0] facing north, and the brake held. It is built as lib.rs:726-745 builds one. The exercise check asks only for finite values (src/exercise.rs:160-167).
  - **The split:** it runs to the first tick that has a begun change, a waiting arrival, and a car signalling on S3's lane 1 toward lane 0. That car is blocked by the player, and all three are asserted within 20 minutes.
  - **27 damages**, each applied with `damage` to a restored copy. Each makes `Sim::from_snapshot_on` (lib.rs:306-344) return `SnapshotError::Corrupt`, with no panic:
    - plan 3's 23;
    - redraws = u32::MAX;
    - redraws = P + 1;
    - redraws = P on the signalling car;
    - a route of 65,536 links.
  - For the first case and for u32::MAX, a running simulation's `restore` (lib.rs:527) is refused too, and its state is kept, as lib.rs:718-720 checks.
  - **Two accepted boundaries,** through the same restore:
    - redraws = P − 1 on the signalling car. The restored simulation runs until that car misses. Its redraws then reads P, its new route equals the test's walk at generation P, and a snapshot taken after the miss restores.
    - redraws = P on a car with nothing due.
  - **Mutants:** M-check (no bounds check on `source`, which panics), M-bound (no redraws check), M-due (only the "while due" part dropped) and M-length (no route-length check).
- **SR, the real snapshot, replay and take-over** (`lane_changes_and_missed_changes_come_through_a_snapshot_a_replay_and_a_take_over`, in `traffic_replay.rs`). It runs plan 3's scenes on three seeds, with a begun change, a signalling car and a car with redraws 1 at the split.

### The traffic's rules on two-lane roads (acceptance 3)

- **T5, storage order** (traffic_tests.rs:1830): it now asserts that changes began and one was missed. Mutant M-order.
- **T6, arrivals** (:1734, helper :1747) gains a fourth case, the player standing at [1.625, −450.0].
- **T8, routes** (`routes_use_the_turns_a_lane_beside_offers_by_the_shares`): the shares at J(-500) and J(-600) hold within three standard errors. Red on F1.
- **D1** (:4593) asserts D on the ChangeRuns of S3 and S4. **D2** checks the new numbers. **D3** checks polyline against chord, within 1 cm.

**Mutants: 25 in all,** each run once and reverted.
- Plan 3's 19: M-own, M-behind, M-first, M-v0, M-cut, M-sum, M-end, M-sign, M-wait, M-tick, M-order, M-solid, M-crossing, M-amber, M-signal, M-source, M-check, M-counter and M-generation.
- Six new: M-anticip, M-flat, M-bound, M-due, M-length and M-rewrite.
- M-anticip and M-flat also run on FA, against TA.

**Which tests land on which tree.**
- **FT:** TA, ignored.
- **FA:** TA in the ordinary suite.
- **F1:** T1, T1r, T4, T7, T8, J1, H1, the record harness, and the parts of T5 and T6 that today's API allows.
- **F2:** the rest.

**The long runs.**
- **The district:** several seeds (traffic_tests.rs:823; in full, :833) and the two hours (:842). They count changes and misses, and every vehicle stays within the 900 s limit.
- **The large grid** (:786) prints five lines, which must equal F0's figure for figure.
- **New, ignored:** `traffic_keeps_its_rules_on_a_grid_with_two_lanes_each_way`. It runs `measured_grid_with(12, 2)` with `grid_data()` (:770) on three seeds, 40 simulated minutes each, in release.

## 9. The drives and the game (brief point 7)

**The drives.** The builder follows T-2250's procedure (build-report.md:84-89) and copies its scripts into this build's scripts folder (`.git/claude-handover-2026-12-06/sim-extra/T-2250/scripts/`: `drives.sh`, `compare-drives.py`).
- **Capture** all 38 drives into `drives-F0-<fp>/`, `drives-FA-<fp>/` and `drives-F2-<fp>/`, by the commands in `project/reviews/T-2151/baseline/README.md:22-27`.
- **Compare** each drive's path, faults and finish, file by file. The state hash line carries the build id, so it is not the bar (T-2250 build-report.md:86).
- **Then** run `baseline.py compare` (27 drives) and `added-T-2202/added.py compare`. The seven drives in neither table are covered only by the file-by-file comparison (T-2250 build-report.md:141-143).
- **Which drives can move.** Only `district-contact` (seed 7) and `district-route-traffic-clean` have traffic. `added.py` already reports both as differing from its table, before this task (build-report.md:89).
- **Stage A** may move them, if their traffic holds a car above its desired speed before a cut. **F2** probably moves them, since S2's traffic now changes lane.
- **Before anything is recorded again,** each difference is explained in `drives-diff-<stage>.txt`. The explanation names the first tick where the paths part, the vehicle that decided differently, and why.
- **Keeping the befores.** `drives-F0/` stays as it is. The clean seed may move from 1, and the handoff says so.

**The game.**
- **The checks.** The headless traffic check (`traffic.gd:22-23`) and the district check (`district.gd:18-19`) run on F0, FA and F2, by T-2250's `game.sh`. They must end `TRAFFIC OK` and `DISTRICT OK`.
- **B1's wait** was 395.8 s at T-2250's F2, against `COVERAGE_S = 540` (`traffic.gd:44-55`), and `exercise.rs:225` holds it to 486 s. If it rises past 486 s, both are raised to the measurement, with its date.
- **The game's drawing does not change.** A box between two lanes is an ordinary pose, and the indicator field already carries the side.
- **One margin to watch (R5).** The frame check bounds a move by speed × ticks + 5 cm (`traffic.gd:239-241`). On the district a changing box moves at most 0.9 % farther than its speed along the lane. If check B fails on a change, `view` reports v·√(1 + y′²); the check is not widened.
- **Not run:** `traffic_frames` and `traffic_pictures` need a window.

## 10. Performance and security (brief point 8)

**Performance: not claimed** (rule 12).
- **The added work per step:**
  - for every car whose change is due, the pass, which walks its progress over its run's pieces;
  - for a signalling car inside its window, the begin's check: a second plan, and a search for followers within 150 m;
  - for a changing car, a second registration walk and a second leader walk;
  - at arrival, more candidates.
- **Stage A** costs one comparison per link walked, as today's loop does.
- **The restore** counts each car's junction paths once, linear in its route.
- **Not measured.** `step-cost.md`'s grid has one lane each way, so its figures still describe it. The wall times of the long runs are kept as evidence. T-2305 measures the cost with lane changes.

**Security.**
- No new message, field, client setting or input. No client can reach the traffic (rule 18), and no personal data is involved.
- `Traffic::check` checks a restored state before any use: the route's length and the lane id first, then the bounded redraw count. So a damaged snapshot cannot index past a list, overflow a counter or an index, or reuse a draw (test RC).

## 11. The pages (brief point 9)

Seven pages change. Each gets `track docs touch T-2107 tech <page>` from the session, and `track docs touch T-2321 tech` for `driving.md` and the README. The docs lint runs after each page (`node --import tsx scripts/docs-lint.ts` in `project-tracker/`, inside `nix develop`). Sentences stay at 35 words or fewer.

**`docs/driving-simulator/sim-traffic/README.md`.** It holds 19,828 characters of its 20,000. The net change must stay at or under that budget: the move to `routes.md` pays for the rest.
- **Rule 3 (:49)** becomes:

  > 3. Each vehicle's route is drawn when it arrives. At each junction it takes a turn toward a way out, drawn by the turning shares among the turns its lanes offer, and after six junctions a path nearest a way out. A lane beside its own that it can change into in time offers its turns too. <!-- T-2107 -->

- **Rule 7 (:56)** becomes:

  > 7. A driver keeps to the centre lines of its lanes and junction paths. It moves into the lane beside only where its route needs it, across a broken line, after signalling for 1 s. It begins only while it brakes no harder than its comfortable deceleration, into a gap where no road user behind would have to, by the driver model. One that finds no such gap in time keeps its lane and draws the rest of its route again. <!-- T-2107 -->

- **Rule 18 (:67)** becomes:

  > 18. The simulation's view shows a driver's indicator from 40 m before a turn to the turn's end, and toward a lane change from when it is due to its end. It shows its brake lights while it brakes harder than 0.5 m/s² or stands. <!-- T-2107 -->

- **Limits (:87-104).** "They follow their centre lines exactly" gains ", apart from a lane change". One sentence is added:

  > A driver changes lane only toward the lane its route needs, never to pass, and never slows to make a gap; [lane changes](driving.md#lane-changes) gives what it does not do.

- **Draws and identities (:120-134)** gain a row:

  > | (g << 32) + c | the g-th redraw of a vehicle's route after a missed lane change: counter c of its walk |

- **What exists (:113):** "version 3" becomes "version 4".
- **What is worked out once (:152-159)** gains:

  > It also keeps, for each run of lanes that ends before a junction, the run beside it on each side into which a lane may be changed. It keeps the distance between their centre lines and the stretches a change may not cover, all from points a cut does not move.

- **One step (:161-176)** gains, after the snapshot's paragraph:

  > Before the snapshot, a vehicle that has passed the last place its lane change could begin keeps its lane, and the rest of its route is drawn again. One that newly needs a change begins to signal. A vehicle changing lane is in the snapshot on both lanes.

- **The cut paragraph (:170-172)** says today that "a cut changes nothing", which T-2321 and the diagonal disprove. It becomes:

  > Every distance a plan reads runs along the lanes joined end to end and ends at a road user's own front or rear, never where a lane begins. A driver brakes for a lower speed ahead only where its desired speed changes, so a cut adds no braking event. A distance is still a sum of rounded piece lengths: about 5 mm on a kilometre of lane with a point every metre. Where that moves a comparison at its threshold, the case is kept as a test that names it, as [rule 13](../system-model.md#the-road-network) records under Not kept yet.

- **Moved.** The two paragraphs at :143-150 move to `routes.md`, with the build's figures. The README keeps one sentence: "[How arrivals and routes are drawn](routes.md#on-the-district) gives the district's own figures."
- **Known gaps:** the line at :276 is removed (docs.gap.closed). The Open work block (:294-307) is tool-written and is left to `track build`.

**`driving.md`.**
- **"In short" (:24-27)** becomes: "How one of the other drivers sets its acceleration, whom it gives way to at a junction without lights, how a standoff at a junction ends, what room it needs after a junction, and how it changes lane."
- **The driver model (:37-41).** "A driver brakes for a lower desired speed ahead, within 150 m, once the deceleration this needs passes 0.3 times its comfortable deceleration." becomes:

  > A driver brakes for a lower desired speed ahead, within 150 m, where the desired speed changes along its route: a lower limit, or a junction path's curve. It does so once the deceleration this needs passes 0.3 times its comfortable deceleration. A place where one stretch of lane ends and the next begins with the same limit is no braking event.

- **A section `### Lane changes`** goes at the end of "The detail", after "The room after a junction" (:100):

> A driver needs another lane when the next junction path on its route starts from the lane beside its own: its route was drawn that way, as [how routes are drawn](routes.md#the-route) says. A change is planned only where the two lanes run straight and side by side from one junction to the next, neither of them a lane where vehicles enter.
>
> The signal starts 200 m before the junction's line, the data's `change_within_m`, or where the lane begins if that is nearer. It is first shown in the step after the front reaches that place, since each step looks before it moves. The change may start once the indicator has shown for 60 ticks, the data's `change_signal_s` of 1 s. That matches the least time the rules preset asks of an indicator.
>
> A change starts only once the whole body has left the junction path behind it, and it ends with the front at least 10 cm before the line. No part of the body may be over a pedestrian crossing, or beside a line that may not be crossed from the driver's side. On the district's main road, the last place a change may start is 41 to 49 m before the line.
>
> It starts only where the driver model, read from the snapshot, says the change is safe at the end of the step it starts in. The driver's own braking in that step, behind the nearer of its leaders in the two lanes, must be no harder than its comfortable deceleration. Each road user that would then be behind it is taken speeding up by its own largest acceleration for the step. Its acceleration behind the driver at the step's end, by its own values, must be no harsher than its own comfortable deceleration.
>
> That covers road users on the paths into the new lane and those coming to them. The player's car counts as a vehicle of its size, judged with the driver's own values. That is a stand-in, not a bound on how the player drives. A road user level with the driver fails the test. The driver must move at 3 m/s or more and no faster than its desired speed, with nobody slower than 3 m/s within the change's length ahead in either lane.
>
> The test has the form of the safety test of the lane-change model MOBIL (Kesting, Treiber and Helbing 2007), with each road user's own comfortable deceleration as the limit. Judging it at the end of the step the change starts in is this model's own construction, not the paper's. Whether a change is worth it is not asked: the route decides. No number is added, as rule 23 of [the system model](../system-model.md#the-traffic) asks. No road user gives way to the driver, so this is not a second table of who gives way, which rule 22 forbids.
>
> The body follows a smooth step: its offset is w(3u² − 2u³), where w is the distance between the two centre lines and u the share of the change's length the front has travelled. The length is v0·√(6w/2.0) at the data's `curve_lateral_mps2`. Here v0 is the higher limit of the two lanes times the driver's speed factor, which gives 37 to 43 m on the district's main road.
>
> The curve's own sideways acceleration peaks at 2.0 m/s² at the desired speed. Braking adds the curve's slope times the deceleration: about 0.3 m/s² at a comfortable 2.5 m/s², and 1.0 to 1.2 m/s² at the 9 m/s² of an emergency. The box follows a drawn path, so nothing in the simulation reads that acceleration. At the desired speed the front is across in about 3.1 s, and the whole body in 3.4 to 3.6 s.
>
> While it changes, the vehicle is on both lanes: in the snapshot, in its band and in the checks. Until its front is across, it follows the nearer of the two lanes' leaders and keeps 20 cm short of both, so it passes nobody. Its place is measured from where the run begins, and its place on the other lane is the one beside it, so a cut moves no window and no target. The distances its braking reads still round with a cut, as [the traffic's page](README.md#one-step) says.
>
> A driver that passes the last place its change could start keeps its lane. The rest of its route is drawn again from there among its own lane's turns, so it never stops to wait for a gap. Each redraw takes counters of its own, so a second miss never reuses the draw that chose the turn it missed. A driver never has more redraws than junction paths behind it. What it remembered of the junction path it no longer takes, an amber or a grant, is forgotten.
>
> No driver slows to make a gap or lets another in. A driver changes only toward the lane its route needs, at most once before each junction and never back. No change is planned on lanes where vehicles enter, on lanes that bend or begin or end apart, or into the middle of three lanes.

**`routes.md`.**
- **Under "The route" (:36),** a bullet goes after the third:

  > - From the second junction on, a lane beside one of those lanes counts too, where the vehicle could change into it in time ([lane changes](driving.md#lane-changes)). Its turns are drawn among the others, but its paths are taken only for a turn the vehicle's own lanes do not offer.

- **A section `### A missed lane change`:**

  > A driver that misses a change keeps its lane, and the rest of its route is drawn again from there by the same walk. The walk starts from its own lane alone, with no lane beside on that first stretch. Its g-th redraw takes each counter of the walk with g in the upper 32 bits, so no earlier walk of the vehicle used those draws. A vehicle never has more redraws than junction paths behind it, and a route holds at most 65,535 links.

- **A section `### On the district`:** the moved paragraphs, checked against the build's runs, with the share of missed changes per seed.

**`checks.md`.**
- **"After every step" (:33)** gains, in plain words:
  - a vehicle changing lane covers only lanes, no crossing and no line it may not cross;
  - a change starts only where its route needs it, toward that lane, at most once before a junction, and at least 60 ticks after its signal began;
  - until its front is across, a vehicle stays behind every road user that was ahead of it in either lane when it began;
  - no change is cut short at a junction path;
  - a vehicle enters a junction path only from the lane the path starts from;
  - a vehicle never has more redraws than junction paths behind it.

  It also gains: "A vehicle changing lane counts on both lanes, in the band check and wherever the checks look for road users."
- **A paragraph on the record:**

  > Where a cut moves a comparison at its threshold by rounding, a test keeps the case as a row: its task, the version, the tick, the comparison, both answers and the error in the compared unit. A difference with no row fails, and so does a row that starts to agree. An ignored twin of each test asks for exact agreement; it passes once one distance per original line lands.

- **The long runs (:69):** the build's figures with change counts, the two-lane grid run, and the large grid as the control.
- **The walking tests (:109):** rows for every new test, in the page's own form, with RC and SR named with their files.

**`step-cost.md`**, under Reference (:25):

> The grid has one lane each way, so no driver changes lane in it; the cost of lane changes is not measured.

**`system-model.md`.**
- **Rule 13's Kept by (:192-194)** gains five tests in `crates/sim-core/src/traffic_tests.rs`:
  - `an_unchanged_limit_after_a_cut_is_no_braking_event`;
  - `a_lane_change_does_not_depend_on_how_the_lanes_are_cut`;
  - `a_lane_change_does_not_depend_on_how_a_long_diagonal_run_is_cut`;
  - `a_change_may_begin_at_its_last_place_and_is_redrawn_just_past_it`;
  - `the_braking_check_on_a_long_diagonal_is_held_to_the_original_line_at_its_critical_distance`.
- **Rule 13's Not kept yet (:195-197)** gains:

  > A distance a plan reads is a sum of rounded piece lengths. So a cut can move a braking or gap comparison at its threshold, as the lane change's braking check on a long diagonal shows. Each case a test reproduces is kept as a recorded expected failure under T-2306, until one distance per original line lands (T-2308, then T-2311).

  If T-2306 has written such a line first, the builder only adds the lane change's case to it.
- **Rule 18's Kept by (:232-236)** gains `lane_changes_and_missed_changes_come_through_a_snapshot_a_replay_and_a_take_over` (`crates/sim-core/tests/traffic_replay.rs`).
- **Rule 19's Kept by (:242-245)** gains:

  > Its fourth case stands the player in the lane drivers change into: they miss their changes and the arrivals are the same. A driver that misses a change keeps the route it arrived with up to there, and draws the rest from counters of its own, a new set for each miss (T-2107).

**`modules.md`, the traffic_map contract (:126-142).**
- **Owns** adds: "and where a lane may be changed: the runs of lanes, the ChangeRuns and each vehicle's window, all from the network's geometry; and the bounds on a route's length and its redraws (T-2107)".
- **Exposes**, to the crate only, adds:
  - `run_first`, `run_last`, `change_runs`, `ChangeRun` and `ABREAST_M`;
  - the change's length, window, last place, smooth step and pose;
  - the progress walks, `joined`, `loose_step`, `junction_paths`, `due` and `MAX_ROUTE_LINKS`.
- **Must never know** adds: "a window takes a vehicle's length and speed factor as numbers, never a vehicle or a driver".
- **How it is replaced** becomes: by another builder that gives the step the same tables and the same ChangeRuns, and refuses the same worlds.
- **The size table (:54-67)** is tool-written from `project/module-sizes.yaml:180-187`. The builder runs `tools/module-graph.py` and updates the rows and the date in the YAML. The session runs `track build`.

## 12. What it does not do, and the risks

**Limits**, written in prose on the pages:
- no slowing to make a gap, and no courtesy (T-2304);
- no change for passing;
- no change planned more than one run ahead, on bends, or into the middle of three lanes (T-2303);
- no change on entry runs, or on runs whose lanes begin or end apart;
- the fault engine judges no other driver.

**Not in it:**
- pedestrians;
- D itself (T-2308, T-2311);
- the structural regressions T-2313 to T-2320;
- T-2306's review of the whole step;
- renumbering (T-2303);
- the measurement of cost (T-2305).
- **The red-line check's gap** (traffic_tests.rs:465-479) is older than this task. The jump check closes it for lane changes, and the handoff proposes the rest to the owner. Nothing is filed without the owner's word.

**Risks:**
- **R0. The builds before this one.** T-2250's review fixes are still landing. The builder reads their final code again before the first edit (Changes, risk 1).
- **R1. A shared walk can hide its own defect.** The corner-based overlap check, the clear-junction map's own walk, O1 and the jump check stay independent of `body_on`.
- **R2. A change takes 3.4 to 3.6 s at 50 km/h.** Only a window shows whether that looks quick.
- **R3. Re-recording can hide a regression** (section 9).
- **R4. `traffic.rs` near the 2,500-line trigger** (section 6).
- **R5. The game check's 5 cm slack** (section 9).
- **R6. The README's budget:** it has 172 characters to spare before the move.
- **R7. The two traffic drives change,** and the clean seed may move.
- **R8. B1's wait may move.**
- **R9. A driver can stand part-way through a change** behind a queue that formed after it began. That is never for ever.
- **R10. Misses in queues.** The long runs count them.
- **R11. Numerical differences under cuts.** Section 2 lists every input, and section 8 holds each one to the original answer through the record.
  - A failure of an existing cut test is analysed, never hidden by another seed. If it is structural, it is fixed. If it is numerical, the builder stops and reports, because D-0184 keeps every existing equality.
  - A new test's difference becomes a row only under the harness's rule. A safety result never becomes a row.
- **R12. Stage A moves today's traffic.** That happens only where a car above its desired speed meets a cut. FA's befores and afters measure it, and each difference is explained before anything is recorded again.

## 13. Size, split and follow-ups

**Size l**, as all three rounds judged.
- **Code:** about 720 to 820 lines. That is about 380 to 450 in traffic.rs and 300 to 340 in traffic_map.rs, plus small changes elsewhere.
- **Tests:** about 1,950 lines in traffic_tests.rs, 300 in lib.rs's tests and 160 in traffic_replay.rs.
- **The rest:** the data, seven pages, the long runs on F0, FA and F2, the drives three times, and two game checks three times.
- **Stage A** adds about 3 lines of code, about 200 of tests, and a round of runs.
- **It cannot be split further.** Routes without the mechanics, or mechanics without routes, would each leave the traffic worse than now.

**Acceptance amendments.** The session makes them at step 0, with a log note:
1. "A driver whose route needs another lane signals for at least the data's `change_signal_s`, then moves to it within the data's `change_within_m` before the junction's line, finishing before the line. It begins only while its own braking is no harder than its comfortable deceleration, and a stretch of lane that keeps its limit is no braking event. It begins only where, by the driver model with each road user's own values, nobody behind has to brake harder than its own comfortable deceleration when it first reacts. The player is judged with stand-in values (evidence: seeded tests near the bound, emergency braking included, and T-2321's scene)."
2. "No driver overtakes: it changes lane only toward the lane its route needs, at most once before a junction, and until its front is in the new lane it stays behind every road user ahead in either lane. No two vehicles overlap during a change (evidence: the long run's checks, extended to lane changes)."
3. "The traffic's rules hold for lane changes: the arrivals do not depend on them, the order of storage changes nothing, the numbers are in data, and a snapshot, a replay or a take-over with a change under way or due continues like the drive. A cut changes no structural choice and adds no braking event, and every existing cut test keeps its equalities. Each numerical difference a test reproduces at a threshold is a row of its record naming T-2306, with an ignored exact twin, and every unlisted difference fails (evidence: the tests of rules 2, 3 and 6 on roads with several lanes, the boundary and threshold tests under unequal cuts, and the snapshot and replay tests with changes)."
4. "A driver who cannot change in time keeps its lane and draws the rest of its route again from counters of its own, a new set for each miss, among its own lane's turns. Its count of redraws never exceeds the junction paths behind it, and a restore refuses one that does. Nobody waits for a gap (evidence: tests with a blocked lane, a second miss from the bound, and the restore's boundary cases)."

T-2321's own acceptance stays as filed. It is ticked from TA (boxes 1 to 3, the planner), TA2 (box 2, admission) and the FT/FA before and after (box 3).

**Follow-ups.**
- **Filed:** T-2303, T-2304 and T-2305 (plan 3's F1 to F3), and D-0184's T-2306, T-2308 and T-2311.
- **F4, only if the build stops at the 2,500-line gate: "Move the traffic's route walk out of traffic.rs."** Acceptance: the route walk moved unchanged below the step, with its contract and module test, and every drive's state hash unchanged apart from the build id. Filing waits for the owner's word.
- **Proposed, not filed:** "The red-line check looks at every path a front enters." Filing waits for the owner's word.

## 14. The runs, in order

**Evidence and conventions.**
- The evidence goes to `.git/claude-handover-2026-12-06/sim-extra/T-2107/build/`.
- Each file is named with the 16-digit fingerprint of its tree:
  - F0, before any edit;
  - FT, with TA only;
  - FA, with stage A;
  - F1, with the F1 tests;
  - F2, final.
- Every output goes to a file, followed by `exit=$?`.
- Every cargo command runs from the repository's root, inside `nix develop`, with `--manifest-path driving-simulator/Cargo.toml`. Before each one, T-2250's `quiet.sh` must show no other cargo or rustc.
- Shell loops are script files, because the tool shell is zsh. T-2250's scripts are copied in, never edited where they are.
- If code changes after a stage's runs, that stage's runs and every later stage's run again.

**0. Before the first edit.**
- **Prerequisites:**
  - the plan's `build` verdict is on the work log (`review.plan`);
  - T-2250 is handed off, and two fingerprints taken ten minutes apart are equal;
  - no other session is building in `driving-simulator/`.
- **Power:** `pmset -g batt` shows the charger, or above 50 % at the start of each long run. The large grid alone took 33 minutes on T-2250's run (build-report).
- **Re-reads:** every place this plan cites is read again by function name, and the new lines are recorded (R0).
- **F0:** write `manifest-F0.txt` and take F0.
- **The session sets the registry:**

  ```
  project-tracker/track set T-2107 size=l depends_on=T-2249,T-2250 links.code=driving-simulator/crates/sim-core/src/traffic.rs,driving-simulator/crates/sim-core/src/traffic_map.rs,driving-simulator/crates/sim-core/src/traffic_data.rs,driving-simulator/crates/sim-core/src/lib.rs,driving-simulator/crates/sim-core/src/snapshot.rs,driving-simulator/data/traffic/default.toml,driving-simulator/game/tests/traffic_frames_data.toml links.tests=driving-simulator/crates/sim-core/src/traffic_tests.rs,driving-simulator/crates/sim-core/tests/traffic_replay.rs
  project-tracker/track set T-2321 status=in-progress links.code=driving-simulator/crates/sim-core/src/traffic.rs links.tests=driving-simulator/crates/sim-core/src/traffic_tests.rs
  ```

  It also logs on T-2321: "built as stage A of T-2107, plan 4".
- **Acceptance:** the session amends T-2107's items (section 13).

**1. Befores, on F0.**
- **Reuse:** if F0 equals T-2250's final fingerprint, and its compiler, game scripts and `run.sh` are confirmed unchanged, T-2250's final afters serve as befores. Otherwise every item below runs.
- `cargo test --workspace --no-fail-fast` → `suite-F0.txt`.
- **The drives:** capture and compare → `drives-F0-<fp>/`.
- **In release:** the two hours → `hours-F0.txt`; the large grid → `grid-F0.txt`; several seeds in full → `full-F0.txt`.
- The replay twin (`traffic_replay.rs:198-199`) → `replay-F0.txt`.
- **The game:** both checks → logs, with B1's wait.

**A1. T-2321's expected failure, on FT.**
- Add TA with `#[ignore = "T-2321: …"]`.
- Run it with `--ignored` → `red-FT-T2321.txt`. It must fail on the cut versions only.
- Write its row: the seed, the inputs, tick 0, the planner's acceleration, expected −0.83538, observed −2.625, and the error in m/s².

**A2. Stage A, on FA.**
- Change the anticipation loop (section 2) and remove TA's marker.
- Run TA → `green-FA.txt`. Run M-anticip and M-flat once each and revert them → `mutants-FA.txt`, with file sums before, during and after.
- Search for the class (section 2) → `class-FA.txt`.
- Run fmt, clippy and the suite → `fmt-FA.txt`, `clippy-FA.txt`, `suite-FA.txt`.
- **The drives** → `drives-FA-<fp>/`, compared with F0.
- **In release:** the two hours and several seeds in full → `hours-FA.txt`, `full-FA.txt`, compared seed by seed with F0. The large grid runs on FA only if F2's grid differs from F0's (step 4).
- The replay twin and the game's traffic check → their files.
- **Every difference from F0** is explained by its first divergent tick and vehicle, as an artificial braking event removed. The explanations go into `stage-A-diff.txt`, and no drive is recorded again before that.
- **T-2321's handoff** comes from the session: what was built, how it was verified (FT red, FA green, the mutants, the befores and afters), and what was skipped.

**2. The lane-change tests, on F1** (traffic.rs as at FA).
- Add T1, T1r, T4, T7, T8, J1, H1, the record harness and the F1 parts of T5 and T6.
- Run them → `red-F1.txt`, with the failing line of each.

**3. The change, on F2** (section 6).
- **Write the code.** Count `traffic.rs` as soon as it compiles → `size-F2.txt`. Above 2,500, stop.
- **Add the rest:** TA2, T2, T2C, T3, T3L, T3D, T3B, T4b, T4c, T9, J2, G1 to G3, S1 to S4, O1, D1 to D4, RC and SR. Also the new Checks, the counts and the two-lane grid run. Update `route_problem` and the T-2229 tests (section 5).
- **Run every new and changed test** → `green-F2.txt`.
  - The records' rows are written only after their first run, under the harness's rule, and compared with section 8's predictions in `records-F2.txt`.
  - A row outside the predictions is analysed before it is recorded.
  - Run the ignored twins with `--ignored` → `twins-F2.txt`. Each must fail on its listed rows and on nothing else.
- **Run the 25 mutants** once each and revert them → `mutants-F2.txt`, with the sums before, during and after.
- **Then:** fmt, clippy (`-D warnings`) and the suite → their files, and the final counts of `traffic.rs` and `traffic_map.rs` → `size-F2.txt`.

**4. The long runs, on F2, in release.**
- The two hours, the large grid, the two-lane grid and several seeds in full, each to its file. Every check holds.
- **The large grid's lines equal F0's.** If they do not, run the grid on FA to place the difference.
- The district's figures are compared seed by seed with FA, with the change and miss counts. The wall times are kept.

**5. The drives, on F2.** Capture, compare with FA, explain, keep the explanation, and record again only after explaining (section 9).

**6. Replays and the game, on F2.** The replay twin, both game checks, and B1 compared with F0 and FA.

**7. The manifest, on F2.**
- Diff `manifest-F2.txt` with F0's.
- Only these may differ:
  - the code and data files in the links;
  - `traffic_tests.rs` and `traffic_replay.rs`;
  - any drive recorded again;
  - `traffic.gd` and `exercise.rs`, if they were raised.
- A foreign change means naming the runs that saw it and running them again.

**8. Pages, records, handoffs.**
- **The builder** makes the page changes of section 11, running the docs lint after each page, and checks the README's size.
- **The session** then:
  - runs `track docs touch` for T-2107 and T-2321, updates `project/module-sizes.yaml` and runs `track build`;
  - runs `track check`, watching docs.size, docs.gap.closed and review.external;
  - logs on T-2306 the record rows, the test names and the reproduction command (T-2306's acceptance 2).
- **No external review now.** Codex built the task, so its Codex round is not a cross-review (D-0154). The Claude cross-review waits for the owner's word. `track check` will flag review.external until it runs, and the handoff says so.
- **The handoffs.** The session writes T-2107's handoff with `--as claude`, naming Codex gpt-6.3-astra at max as the builder. It names:
  - the evidence and the fingerprints;
  - the size;
  - the record rows and their predictions;
  - the stage A differences;
  - the not-run window checks;
  - the proposed follow-ups.
- **Then** T-2107 and T-2321 go to `status=review`. Nobody approves or commits.