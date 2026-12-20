# Plan: T-2107, other drivers change lane where their route needs it (plan 5)

**Task:** [T-2107](http://127.0.0.1:4400/t/T-2107), "Other drivers change lane where their route needs it". Parent [T-2097](http://127.0.0.1:4400/t/T-2097), area sim-traffic, sized m; step B0 sets size l (section 13). Stage A is [T-2321](http://127.0.0.1:4400/t/T-2321), which can be built and handed off on its own before stage B (section 14).

## What changed from plan 4

Round 4 (`project/reviews/T-2107/plan-4.answer.json`, 3db651c0…) returned revise, confidence high. Below is one line per point. The coordinator's direction shaped the answers: prefer rules that are safe by construction, cut what cannot be argued simply, and keep stage A separable.

**Disagreements**
- **D1, high (desired speed beyond the next link).** A follower's desired speed is now bounded by the lowest desired speed on any link it can reach in its largest advance, its own possible rewrite included. The check also requires that its room clamp cannot bind. Test T2D runs the reviewer's scene under seeded cuts (section 2, condition 8).
- **D2, high (nearer leader).** Each lane's nearest leader is judged on its own, and the harsher demand governs while both lanes count. Test T2L reverses the order in both directions, and M-nearer is the mutant (section 2).
- **D3, high (route length).**
  - A missed change no longer draws a new route. The driver takes the nearest way out by its own lanes' paths, with no draw.
  - A route is trimmed to start at the piece under the rear, at a begin and at a miss.
  - A begin is refused if its splice would pass u16::MAX links.
  - The map refuses a network whose exit walk could not fit.
  - Redraw generations and their counter are cut from the task (sections 4 and 5; test RL).
- **D4, high (the 10 cm clearance).** A new ChangeRun condition: on both runs, the simulation's own distance to every vertex agrees with the chord within `ABREAST_M` (5 cm). EDGE (10 cm) then dominates every disagreement. The reviewer's 4,710 m run is regression T3X (section 3).
- **D5, medium (TA2's curve control).** The curve control is now its own feasible scene: 50 km/h, v = 50/3.6, b = 1.8, curve at 50 m (refuses) and 52 m (admits). The window and every other condition are asserted first. The lower limit moves to 15 m ahead (section 8).
- **D6, medium (public accessor).** No shipping API is added. The inspection is `#[cfg(test)] pub(crate)`, beside the existing test helpers (traffic.rs:2036-2225). SR moves into `traffic_tests.rs` and drives Sim's public snapshot, restore and replay functions (sections 6 and 8).
- **D7, medium (page budget).**
  - The README's edits are cut to an estimated net −32 characters, and the mechanism moves to `driving.md`.
  - `system-model.md` gets only rule 13's required sentence, of about 136 of its 172 spare characters.
  - S2's last start is corrected to about 81 to 142 m before the line (section 11).

**Missing items**
- **M1 (verdicts).**
  - Stage A's plan is saved under `project/reviews/T-2321/`, and its verdict is recorded and logged for T-2321 as well as T-2107.
  - T-2321's handoff is updated after TA2.
  - `track check` runs after each status change (section 14).
- **M2 (restore).** The restore now checks:
  - the begin place against the whole window, forbidden stretches inside it included;
  - that a begun record's signal has shown for 60 ticks;
  - the route in three parts;
  - that a waiting route starts on its own entry lane and that every route ends on a way out (section 6).
- **M3 (fixtures).** Placed fixtures start on the previous run and its junction path. RC holds a valid prefix and an invalid one (section 8).
- **M4 (zero penetration).** A new check, with margin 0, covers every pair that includes a changing vehicle. It holds by construction, by at least 0.1 m (sections 2 and 7).
- **M5 (F1 and FA runs).** The jump check lands on F1 with T1 and T1r. The district game check runs on FA (section 14).
- **M6 (T3D and T3B).**
  - T3D keeps the reproduction at progress 948.918932984 m.
  - Every row records the braking error in m/s² and the distance error in m separately.
  - T3B measures each lower limit's error to the event itself (section 8).
- **M7 (scripts and inputs).**
  - The copied scripts get this task's paths, and a grep proves none of T-2250's remain.
  - The district pack is captured first.
  - The game input hashes add every `*.toml` under `game/`, so `traffic_frames_data.toml` is covered (section 14).
- **M8 (large grid and B1).**
  - The large grid compares its common fields and asserts zero change counts separately.
  - A raised `COVERAGE_S` keeps the Rust check at nine tenths of it (sections 8 and 9).

**Risks**
- **R-1 (moving checkout).** T-2250 is now in review. Every cited file was hashed again, and F0 is taken after a quiet check. Earlier runs are reused only when every input matches (Base; section 14).
- **R-2 (held mid-change).** The liveness claim is qualified. Test R9 shows that traffic resumes when the obstruction clears (sections 8 and 12).
- **R-3 (player).** The stand-in wording and S4 are kept.
- **R-4 (shared walk).** The independent overlap, occupancy and O1 checks are kept, and the zero-margin check is added.
- **R-5 (cost).** A two-lane grid cut every 20 m records its wall time. Nothing is claimed about performance.
- **R-6 (re-recording).** The F0 and FA captures are kept. Every first divergence is explained, and the final size and the window checks not run are named.

**Claims that did not hold, not covered above**
- **"Stage A affects only cars meeting an artificial cut."** Withdrawn. The rule also skips equal desired speeds across authored links and straight paths with an inactive curve cap. FA's differences are investigated as they are, not assumed artificial (section 2).
- **"One-lane networks stay byte for byte."** Withdrawn. The car gains a field and the format changes. The control is equal driving outcomes and common run figures, F2 against FA (sections 8 and 9).

**Cut from this task, said plainly.** Neither is filed; filing waits for the owner's word.
- **Drawing the rest of a route again by the shares after a miss.** Carrier: a follow-up, "A driver that misses its change draws the rest of its route again by the shares". That needs plan 4's generations and a route bound through every redraw.
- **Lane changes on runs whose own distance drifts more than 5 cm from their geometry.** Carrier: D-0184's target, one distance per original line (T-2308, then T-2311).

## Level, roles, base

**Level: key.** D-0160 says an area without a mark is key (`project/decisions/D-0160.md:120,130-132`). sim-traffic has no mark (`project/areas.yaml:738`).

**Roles.**
- **Plan:** Claude Opus 5.5 at max, in Fable's place. The owner wrote on 2026-12-12: "For this and nested sessions yes, opus 5.5 max may do it".
- **Plan review:** Codex gpt-6.3-astra at max.
- **Build:** Codex gpt-6.3-astra at max. The owner wrote on 2026-12-12: "Delegate most of work to codex astra 6.3 max".
- **Build review:** a Claude model, when the owner asks: "I'll ask you to run cross-review later". By D-0154 Codex does not review its own build (`project/decisions/D-0154.md:18`).
- **Registry writes** belong to the sim-extra session: claims, fields, amendments, `track docs touch`, `track build`, logs, handoffs and status. The builder writes code, tests, data, pages and evidence.
- **The owner, 2026-12-12:** "For now, Implement everything is clear … The simulator game is not mission-critical, so we can fix it later". Both tasks therefore end in review.
- **If Codex runs out mid-build,** the evidence of the last complete step stands, and the rest waits.

**Base**, read 2026-12-13 between 01:05Z and 01:40Z:
- T-2249 and T-2250 are both in review (`project/tasks/T-2249.md:6`, `project/tasks/T-2250.md:6`).
- T-2250's review fixes and T-2262 (`game/main.gd`, `run.sh`) have landed since plan 4.
- The tree fingerprint (command at `project/reviews/T-2151/baseline/README.md:16`, run in `driving-simulator/`) is `6ae12490b96d061b`, over 170 files at 01:33:50Z.
- `traffic.rs` is unchanged: 2,235 lines, 2,031 of them production by `count()` of `tools/module-graph.py`.
- `traffic_tests.rs` now has 6,316 lines. Every anchor cited below :5870 was read again, unchanged.

| file | sha256 |
|---|---|
| driving-simulator/crates/sim-core/src/traffic.rs | efb62af4562dd571736502ee48f0cf6755befd57609ccaeba950465ea1009f00 |
| driving-simulator/crates/sim-core/src/traffic_map.rs | 0cd281d787479010bedbabac30e2a808cba17a89db7d33daf25815fc1ea9a81a |
| driving-simulator/crates/sim-core/src/traffic_data.rs | abba2de95440fb9b47cda315214ba1560800f0f4351d0ba78c5226fb59cba4ae |
| driving-simulator/crates/sim-core/src/traffic_tests.rs (6,316 lines) | 08add5d6c9eb65533193e0d4bfe12bce97bbc7b1505241606427db1f3f9dac00 |
| driving-simulator/crates/sim-core/src/lib.rs | 9acdea7c0f9824ffb6427c3ef5a5a7dae520db83542e33ed9a8cbb3ceaede98f |
| driving-simulator/crates/sim-core/src/snapshot.rs | b230bcb72349bcbf1e6a7e04f26e97426c7b07f8ef31b9fac230a2c40c4ddb0b |
| driving-simulator/crates/sim-core/Cargo.toml | 90234d6f9ae3358d3695430f946c3fa384ee8486b018d1d647c7f58cd7f80631 |
| driving-simulator/data/traffic/default.toml | 9288b77252541b9613f5c0e7e89243eba08610774f6d9ead4646148ca15b2252 |
| driving-simulator/crates/sim-core/tests/traffic_replay.rs | 3d97ae4be66fd7490919d631cd9bec7f68c757158bc3a6406ed5e5344c328f11 |
| driving-simulator/crates/sim-core/tests/exercise.rs | efc45399019113729257eb8a38cb3eac9e43fbc1bb0be1290ac0541d446064e8 |
| driving-simulator/crates/road-network/src/transform.rs | b58b53b5b10b741dc2da4160a2ae7e06487f9583c9c2482fcada0d6c1df28248 |
| driving-simulator/crates/road-network/src/locate.rs | 5aa3056ae6bdd025e8ad9b78a61a9b703df538c6d1fa085974156cb399902bbf |
| driving-simulator/game/tests/traffic_frames_data.toml | df7cd3ffe164645576e52a590153c3810d167592b3d2d436d64a52aab719b683 |
| driving-simulator/game/tests/traffic.gd | f80ab749ab80964e913c27412747d32785dbfe739a5b62deca53ccce06d08340 |
| driving-simulator/game/tests/district.gd | a30bc2c84e9bfe14f0d2d19c3f1b2e6cca1bf985ba5ace25999258fd1f8b464d |
| driving-simulator/game/main.gd | 8403412d034f34335e19b4fc93ed4f3888264ba0e0d72b31b897170a37ae9683 |
| driving-simulator/run.sh | ebfb3de7fd235d0c748e9f74d2c6b97c3057d9d8f7055d0887670edd21504fb8 |
| docs/driving-simulator/sim-traffic/README.md | 8ddd71bad221166360e63587bd8a15fa4b7756a1f7fb76b5518a971143d834fa |
| docs/driving-simulator/sim-traffic/driving.md | 63f01d3a2f581c33524c1b7af9b52e18f9d27d14c93cebc92a6b9b0bbde44c13 |
| docs/driving-simulator/sim-traffic/checks.md | 3ea34c62521a114cde94b3ef094dbc19062b9de8e04b3896ae3381787685796e |
| docs/driving-simulator/sim-traffic/routes.md | 1fb7d03e9afd63e8a117021cd96ba27dd246e5a8266dc64101df47aaf15f622f |
| docs/driving-simulator/sim-traffic/step-cost.md | 5b4b3e2f4425c50e39a4886b710e923c20e85bc6b319b25faa1a9c5a8420ccf3 |
| docs/driving-simulator/system-model.md | 38c3d86e38ec175a7c36edfdaa420d44c2cfa8a20c64036a7c91c99b854cdbf3 |
| docs/driving-simulator/modules.md | 8d340d15bfc1dc7ede8c7883035b9ffff3f614635dc85478650afa985da10896 |
| project/module-sizes.yaml | 242ab00a56b22326f686e999f17b003823910ab7c9e17cea4dcf62275e6756b0 |
| project/decisions/D-0184.md | c057e80e458f7fe4fa3184dba52647ca112ce07ea13333809298a8ea86769614 |
| project/tasks/T-2107.md | dc62bb71c92031f875ab7dd8c200c86cbf973de860132f116881d79bf7cd94ac |
| project/work/T-2107.md | a0de38b65fab176328627823a171d7ea108e5f65f44365337d59fb3fc1bb8320 |
| project/tasks/T-2321.md | d3fffc31374a684bf091b4540a5ef5675ccab75c2a07db6475f761518ff04766 |
| project/tasks/T-2306.md | 2766e767aeaa6c186712b165448b0cdc09fe6d6dc5da5266edbfe2141005d127 |
| project/reviews/T-2107/plan-4.md (= the handover copy) | 9ef4dc3cac613b138c79882380cb8f0cb585fbdf02aace2b0d4b565392ae412f |
| project/reviews/T-2107/plan-4.answer.json | 3db651c0c814b18821fb9be1419e65b143361dda1081612b524a4c84efca3cd6 |

## 1. Is it still needed

**T-2107: yes, and nothing has delivered any part of it.**
- Rule 7 says a driver "never moves into the lane beside" (README:56). The Known gaps line at README:276 is marked T-2107.
- After entry, the route walk takes only the lanes its drawn turn's paths lead into (traffic.rs:1019-1027).
- The district's entries are the main road's two northbound lanes (traffic_tests.rs:1930-1940).
- The rules on the district:
  - Straight at the J(-400) signals starts only from lane 1 (`junctions.rs:119-121`).
  - The left into Mill lane at J(-500) starts from lane 0 (:123), so no vehicle from the south ever takes it.
  - At J(-600), lane 1 offers only the right (:122).
- Slice 4's step 7 asks for exactly this (`slice-4.md:95-96`). Pedestrians stay out.

**T-2321: yes.** The loop still brakes for every link whose desired speed is below the car's speed (traffic.rs:1627-1632). A cut piece is a clone of its lane (`transform.rs:64-75`).

## 2. The model (brief point 1)

Words:
- **Run:** lanes joined end to end, as the walk follows them (traffic.rs:931-944).
- **Source** and **target:** the run changed from and the run changed to.
- **Progress, x:** the lengths of the run's pieces before the front's own, plus the front's place on its own piece. These are the lengths the vehicle's own advance subtracted (traffic.rs:354-356).
- **along:** a point's place on the source's chord.
- **a0:** the target's start projected on that chord.
- **L, v0, D, w:** the vehicle's length; the higher limit of the two runs times its speed factor; the change's length; the distance between the centre lines.
- **EDGE:** 0.1 m.
- **Due:** the front is on a lane whose run ends in a loose step, and no change has begun.

### When a driver needs another lane

A route that needs a change is a loose chain: the source pieces, then a junction path whose `from` is the target's last piece, then the rest. This is plan 4's rule, unchanged.

**The signal.** The pass at the step's start starts it, once the change is due and the front is within `change_within_m` (200 m, grade C) of x_end. On shorter runs it starts at the first pass after the front reaches the run.
- A change may begin once now − since ≥ N, where N = ⌈`change_signal_s` × `TICKS_PER_SECOND`⌉ = 60.
- So 60 states show the indicator with the body still in its lane.

### How the body moves across

Plan 4's smooth step, unchanged.
- The offset is y = w·(3u² − 2u³), with u = travelled / D, and the rear follows one length behind. D = v0·√(6w / `curve_lateral_mps2`).
- On the district's main road D is 36.9 to 43.4 m, and the whole body is across in 3.44 to 3.58 s at v0.
- The curve's own sideways peak is 2.0 m/s² at v0. Braking adds y′ times the deceleration: about 0.3 m/s² at 2.5 m/s², and 1.0 to 1.2 m/s² at 9 m/s².
- Nothing in the simulation reads that acceleration.

### Braking for a lower speed ahead (stage A, T-2321)

**The rule.** `plan` brakes for a link ahead only where its desired speed differs from the link before it on the route. The code is plan 4's:

```rust
let mut before = v0;
let mut distance = link_length(map, here) - car.s;
for &ahead in &car.route[car.step as usize + 1..] {
    if distance > look { break; }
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

- **Cuts.** A cut adds a link with the same desired speed, so it adds no event and moves none.
- **Real events.** A lower limit, and a curve that lowers `v0_of` below its lane's (:1600-1607), still differ from the link before. Both are anticipated at the same distance as today.
- **Equal speeds across authored links.** The rule also skips an authored boundary where the desired speed does not change. Examples are two authored lanes with one limit, and a straight path whose curve cap is not reached. Braking there was for a speed the car already had to reach on its own link, where the driver model slows it (`idm`, :1449-1469).
- **What can change in today's traffic.** Only a car above its link's desired speed with such a boundary within 150 m. FA's runs find the actual events, one by one (section 14).
- **The class (rule 25).** The builder lists every walk over route links in traffic.rs that reads a value per link. For each, it says why a cut cannot add an event there, or reports it.
- **T-2321's numbers.** The free acceleration is 1.8 × (1 − (11/10)⁴) = −0.83538 m/s². The artificial demand was 2.625 m/s².

### How it chooses a gap

The gap is read from the snapshot (rule 20). A change may begin in a step only when all of these hold:

1. **Signalled:** now − since ≥ 60.
2. **Placed:** the front's progress is in the vehicle's window (section 3).
3. **Speed:** 3.0 m/s ≤ v ≤ v0.
4. **A moving road:** no road user slower than 3.0 m/s has its rear within D + L ahead of the front, in either lane.
5. **No grant:** `granted` is None.
6. **Beside:** no road user on the target has a body within EDGE of overlapping the changer's along the road. The margin covers the two runs' coordinates, which may disagree by up to 10 cm (section 3).
7. **Its own step.**
   - `plan_on` runs on the route as the begin leaves it, with stage A's rule.
   - **Each lane's leader is judged on its own:** the nearest road user ahead on the route (target pieces, path, siblings), and the nearest one ahead on the source pieces. Each gives its own driver-model demand, and the acceleration is the lower of the two. The room clamp takes the smaller of the two rooms.
   - The step's own integration, moved into `advance` (traffic.rs:328-345), gives the speed and place at the step's end.
   - The change begins only if the effective deceleration (v − v′)/DT, after the room clamp, is at most the changer's comfortable deceleration.
8. **Behind.** Every road user that would be behind the changer's rear within 150 m counts:
   - road users on the target;
   - road users on the paths into the target's first piece, and those coming to them;
   - the player's car when on those links or its approach.

   Each follower f is taken at its most demanding at the step's end:
   - **speed** v_f⁺ = v_f + a_f·DT;
   - **advance** m_f = v_f·DT + ½·a_f·DT²;
   - **gap** s_f⁻ = the changer's rear at the step's end, less f's front advanced by m_f, along f's route;
   - **desired speed** v0_f⁻ = the lowest desired speed, by f's own `v0_of`, over every link f's front can be on at the step's end. That means every link from the one f is on to the one m_f ahead along its route. If f holds a signalling record, the target pieces from the place beside it to m_f ahead count too, since f may begin its own change in this step.

   The follower passes only if both hold:
   - its driver-model acceleration at (v_f⁺, s_f⁻, the changer's speed at the step's end, v0_f⁻), by f's own values, is at least −b_f;
   - s_f⁻ − `hard_clearance_m` ≥ v_f⁺·DT + ½·a_f·DT², so f's room clamp cannot bind in its first reaction.

**Why this is safe by construction.**
- The driver model's acceleration falls as the follower's speed rises and as its gap shrinks. It rises with the leader's speed and with the desired speed (traffic.rs:1449-1469). The round-4 review verified these properties.
- At the step's end, f's real speed is at most v_f⁺, because the model never exceeds a_f and the clamp only lowers it.
- f's real gap is at least s_f⁻. The changer's speed is exact, because its step applies the checked decision through `advance`.
- f's real desired speed is at least v0_f⁻, because its front is on one of the links counted, its own rewrite included.
- So f's first reaction to the changer is no harsher than the bound checked, and its room clamp cannot bind then.
- A cut adds only links with equal desired speeds, so it cannot hide a lower one: this is the reviewer's D1 class.

**The player's car is a stand-in.** It is a vehicle of its size, judged with the changer's driver values, desired speed and maximum acceleration. That is a model, not a bound on how the player drives, and S4 walks its approach.

**MOBIL.** The test has the form of MOBIL's safety criterion (Kesting, Treiber and Helbing 2007), with each road user's own b. Judging it at the step's end, over every reachable desired speed, is this model's own construction, not the paper's. Rule 22 is not touched, since nobody gives way to the changer.

### What a cut can still move: the numerical inputs to admission

The structural parts read no sum of lengths. These are: the leaders, the links counted, the lowest desired speed over reachable links, rule A and the target. The numerical inputs are listed here; each is tested at its threshold and both sides, through the record (section 8).

| input | read by | what a cut does | test |
|---|---|---|---|
| distance to a lower desired speed ahead | 7 | sum of rounded target piece lengths: +5.432 mm densified, −0.214 mm split then densified, on the 1 km diagonal | T3D, T3B |
| whether a real boundary lies within a follower's advance | 8 | the rounded place of that boundary | T2D |
| a follower's gap along a path into the target | 8 | the path's length after densify, by micrometres | T2C |
| window edges against progress | 2, the pass | none: edges are geometric, and progress cancels the pieces passed | J2, T3L |
| whether a run's drift stays within 5 cm | the ChangeRun's existence | the rounded drift itself | T3X |
| the junction decision inside `plan_on` | 7 | T-2306's step thresholds | inherited, recorded if reproduced |

T2's bounds, the zero-margin overlap check and the passing check hold in every version, with no record.

### How the snapshot places a body on two lanes

As plan 4.
- `body_on(map, car, length)` gives every link a body covers as (link, rear, front), unclipped: the route's links back from the front, then the source pieces for a begun change.
- `Snapshot::of` registers them unclipped, and `covered` clips them for `band_excess`.
- The pose blends the two runs' points at progress x and x − a0, by smooth(u), and the same at x − L by smooth(u_rear).

### What forbids overtaking

- A change goes only toward the lane the route needs. It is made at most once per run, and never back.
- Until travelled = D, the changer follows both lanes' leaders (condition 7's rule, kept for the whole change).
- Rule A: a target with a lane going the same way beyond it is refused.
- Two changes in one step are safe or refused (S1, S2).

## 3. Where lanes may be changed (brief point 2)

As plan 4, with one new condition. `TrafficMap::new` (traffic_map.rs:241-389) works out `run_first`, `run_last` and the ChangeRuns.

A ChangeRun exists only when all of these hold:
1. **After a junction:** both runs begin at a path's end.
2. **Named beside:** the source pieces that name a lane on that side name lanes of one run (road-network lib.rs:49-64).
3. **Plain chains.**
4. **Straight:** every point lies within `ABREAST_M` = 0.05 m of its own chord.
5. **Abreast:** the runs start and end within `ABREAST_M` of each other.
6. **Parallel, on its side.**
7. **Rule A.**
8. **Real:** w > 0.
9. **New, consistent.** On each run, at every vertex v, the simulation's own distance from the run's start agrees with along(v) within `ABREAST_M`. For the target, the comparison is with along(v) − a0.
   - The simulation's distance is the earlier pieces' lengths, as the step subtracts them, plus the vertex's distance along its own piece from the `RoadMap` (locate.rs:53-61).
   - Between vertices, both distances are linear in the segment's parameter. So the disagreement anywhere on a run is at most its largest at a vertex.

**What condition 9 buys, by construction:**
- **Ends.** A front at progress p is within 5 cm of along p on either run. The window keeps it EDGE = 10 cm short of x_end, so it is at least 5 cm short in the step's own terms.
  - In the step's terms, the front enters the path when progress passes the run's summed length (traffic.rs:354-357). That length is at least x_end − 5 cm, so the front stays on the lanes.
- **Spans.** A forbidden stretch is kept EDGE away in along. The body is within 5 cm of where its progress says, so it never covers a crossing or lies beside a solid line.
- **Across.** A place's two runs disagree by at most 10 cm: that is condition 6's margin, and the bound used in section 7's contact proof.
- **The reviewer's run.** The target (0,0)–(4698,336) cut every metre has a summed length of 4709.739258 m, against a 4,710 m chord. Its drift is 0.26 m, so no ChangeRun exists, and no change is planned there.
  - The plain run's drift is 0, since f32 gives 4,710 exactly. So a change is planned there, and it ends at least 5 cm before the path.
  - That version difference is numerical, and is recorded (T3X).
- **The district.** Its runs are under 200 m, so their drift is micrometres and every ChangeRun stays.

Its values are as plan 4:
- side, w, a0, x_start and x_end;
- the limit;
- the forbidden stretches, from crossings' corners and from the end points of pieces whose line toward the target is not `Broken` (road-network lib.rs:43-53, 159-162, 332-359).

The geometric values are the same bit for bit wherever the ChangeRun exists in both versions.

**Per vehicle.** These are pure functions in `traffic_map.rs`:
- D = v0·√(6w/a_lat).
- The front may begin at x0 when x_start + L + EDGE ≤ x0 ≤ x_end − D − L − EDGE, and [x0 − L − EDGE, x0 + D + L + EDGE] meets no forbidden stretch.
- x_last is the largest such x0.

**The district's windows** are estimates; the tests assert the real ones.
- **S2** (about 183.5 m): a car at 1.0 starts from 4.5 to 42.1 m. A car at 0.85 starts from 4.5 to 48.6 m, and from 98.5 to 102.1 m. Vans are 1 m shorter at each end.
  - So the last start lies about 81 to 142 m before the line, held back by the crossing and the solid line.
- **S3 and S4 northbound** (about 85.1 m): a car starts from 4.5 to 37.2 m at speed factor 1.0, and to 43.7 m at 0.85. The last start lies 41 to 49 m before the line.
- **S3 southbound** ends in the solid line, so no change fits there.

## 4. A driver who cannot change in time (brief point 3)

**The pass.** At the step's start, before `Snapshot::of`, each car is looked at alone (rule 20). For a car whose change is due:
- **A miss:** its progress is past x_last. Its route is replaced (below), its amber, grant and record are cleared, and it is listed in `missed`.
- **The signal:** the record starts when the front is within `change_within_m`.

**A miss takes the nearest way out, with no draw.**
- **The new route.** It keeps the links from the piece under the rear to the source run's last piece. Then comes the exit walk from that piece.
- **The exit walk.** At each junction it takes the first path, in the network's order, among those of the lane it is on whose `to` has the fewest junctions to a way out (`to_exit`, traffic_map.rs:227, 303-320). Then it follows that lane's run, until a lane with no successor that is not an access road.
- **It ends at a real way out.** `to_exit` counts junctions to a way out, so it falls by exactly one per junction. The walk ends on the lane route_problem asks for (traffic_tests.rs:1864-1890).
- **It exists.** The source run was reached through a path with a finite `to_exit` (traffic.rs:976), so its own lanes have a way out.
- **No draw.** So nothing is reused, and no generation, no counter and no restore bound for them are needed.
- **At most one miss per vehicle.** The exit walk adds no lane beside, so the new route never needs a change.
- **A miss happens with the whole body on the source run.**
  - A change is offered only where the vehicle's window is not empty (section 5), and the restore refuses a due change with an empty window.
  - At a miss, progress > x_last ≥ x_start + L + EDGE, so the rear is past the run's start.
  - So the kept links are at most the run's pieces.
- **History before the rear is dropped.** Nothing reads it: the registration walks back only the body's length, and no generation counts junctions.
- **The length.** The new route has at most run_max + (to_exit_max + 1)·(run_max + 1) links, where run_max is the most pieces any run with a way out has. `TrafficMap::new` refuses a network on which that exceeds u16::MAX. On the large grid it is a few hundred.

**What a miss keeps and clears.**
- `step` and `s` become the front's index and place in the new route.
- `granted` and the amber are cleared, since they named the old path.
- `stood` and `waiting_since` are kept: they belong to the junction ahead, which the miss keeps (traffic.rs:361-362).

| rule | cost |
|---|---|
| keep the lane, take the nearest way out, no draw (chosen) | after a miss the turn is the nearest way out's, not a drawn one: the shares driven fall short where misses are many |
| draw the rest again by the shares from new generations (plan 4) | needs the route's history to count generations, which is what made the route bound fail in round 4; cut |
| wait at the window's end | the player standing beside holds it for ever; fails acceptance 4 |

**Rule 19.** A miss draws nothing, and the arrival record is untouched. What is driven then depends on the gap not found, which round 1 ruled is allowed.

## 5. Routes (brief point 4)

`route` (traffic.rs:901-1041) gains two parameters, the vehicle's length and its speed factor, which `schedule` passes in (:861-890).
1. **Lanes beside.** After the place filter (draw 8, :958-968), lanes beside are added on runs after the walk's first.
   - Each needs a ChangeRun.
   - The vehicle's window must hold a stretch at least v0·DT long beyond x_start + L + EDGE, and beyond where its signal would end at v0. So the window is never empty.
   - The added link is marked, and the trace drops it.
2. **Kinds** are collected in path order, as now (:994-1018).
3. **The chosen paths** are the lanes' own for the drawn turn. A lane beside's path is taken only for a turn the own lanes do not offer. After `max_junctions` the lanes' own paths come first (:984-993).
4. **The trace** leaves the loose chain.

**Draws are unchanged.** Counters 8, 9 and 10 + n keep their values, and `draw` keeps its u32 counter (traffic.rs:69). On one-lane networks every route stays the same, since no ChangeRun exists there.

**The begin's splice and the route length.**
- **The splice.** At a begin, the route becomes the target pieces from the one beside the rear to `target_last`, then everything after the source run's last piece. History before the rear is dropped.
- **The guard.** If the result would pass u16::MAX links, the begin is refused: that is condition 9 of the gap. The driver stays in its lane, which is safe, and may then miss (section 4).
- **States the simulation makes** never reach the guard. A restored route can: that is the reviewer's 65,535-link case.
- **The restore** refuses a route longer than u16::MAX links (section 6).
- **Representable.** So `step` (u16, :137, incremented at :356) and `granted` (u16, :149, set at :1569) always index a route that fits them.
- **Arrival routes** keep today's length. This task does not change their bound.

**What it does on the district.**
- The first two junctions are unchanged (test at traffic_tests.rs:1930).
- At J(-500), from lane 1, the left is offered through a change on S3, with a share of 0.25.
- At J(-600), the left is offered through a change on S4.

**Arrivals stay independent (rule 19).** Lane changes never touch an `Arrival`, and no change is made on an entry run. Routes on the district cut at seeded places keep their lanes and paths (traffic_tests.rs:2052-2114). T-2229's helpers (`route_problem` :1864, the share tests at :1930 and :2157, the two-lane grid at :2249) learn the loose step by class (rule 25).

## 6. State, step and restore: the code by file

**`traffic_map.rs`**, vehicle-free, about +320 to 360 lines:
- `run_first`, `run_last`, `ChangeRun` with condition 9, and `ABREAST_M`;
- the window, x_last, D, the smooth step and the pose blend;
- the progress walks, `joined` and `loose_step`;
- `exit_walk(network, to_exit, lane)` and the length precondition;
- the splice as a pure function, `splice_at_begin(route, k, j, pieces) -> Option<Vec<Link>>`, which returns None above `MAX_ROUTE_LINKS = u16::MAX as usize`;
- the record's checks on plain values.

None of it reads a `Car`, a `Driver` or a `Snapshot`, and it keeps clear of "extern" and `TICKS_PER_SECOND` (traffic_modules.rs:14-24; traffic_map_alone.rs:28-35).

**`traffic.rs`**
- **Stage A:** the loop at :1621-1635, and nothing else.
- **`Car`** (:129-151, private) gains `lane_change: Option<LaneChange>`, with `LaneChange { side: i8, since: u64, begun: Option<Begun> }` and `Begun { source: LaneId, length: f64, travelled: f64 }`. There is no redraw counter.
- **`StepReport`** (:180-185) gains `began`, `missed` and `cut_short`.
- **The pass:** a function of one car, at the start of `step` (:319).
- **`advance`:** the integration (:328-345).
- **`plan_on`** (from `plan`, :1592-1742):
  - stage A's rule;
  - each lane's leader through the existing `obstacle` closure (:1612-1618), called once per lane;
  - the begin's decision, conditions 1 to 9.
- **The follower check:** condition 8, with the reachable-links bound and the room-clamp requirement.
- **The rewrite at a begin:** `splice_at_begin`, with `step` and `s` set by target progress, `granted` None, and the amber kept, since it is cached by signal group.
- **The miss:** the exit walk route (section 4).
- **`body_on`, `covered`, `centre_of` and `indicator`:** as plan 4.
- **`Traffic::check`** (:755-818) gains `now`. It refuses, in order:
  1. a route of more than `MAX_ROUTE_LINKS` links, for a car or a waiting arrival;
  2. a waiting arrival whose route does not start on `Lane(arrival.lane)`, or whose lane is not an entry lane;
  3. any route not ending on a way out: a non-access lane with no successor;
  4. a driver value that is not finite or not positive;
  5. a record with a side other than ±1, or a `since` after now;
  6. a record on a car whose front is on a path;
  7. for a begun record: `source` out of range (checked before any lookup), no ChangeRun for `(source, side)`, a front piece off that target run, or now − since < 60;
  8. a D more than 1e-9 m from its formula, or not finite;
  9. a `travelled` that is not finite, negative, or at least D + L;
  10. a begin place (source progress − travelled) that the vehicle's window does not admit within `ROUNDING_M` (traffic_map.rs:411). This uses the same window function, forbidden stretches included;
  11. a signalling record without a due change to that side;
  12. a due change whose vehicle's window is empty;
  13. **the route, in three parts:**
      - the links before the rear's, if any, are joined: that is the arrival's history before any begin or miss;
      - the body's links, from the rear's to the front's, are on the route in order and joined, all target pieces for a begun change;
      - from the front on, every step is joined, except loose steps at a run's last piece whose ChangeRun holds.
      - A loose step behind the front is refused.
- **Test-only, in the existing `#[cfg(test)] impl Traffic`** (:2036-2225):
  - `lane_changes()`, which gives (identity, side or 0, travelled if begun, missed), as `pub(crate)`;
  - setters for `since`, a placer by progress, and `damage` with RC's cases.
  - Nothing is added to the shipping API.

**`traffic_data.rs`.** `Gaps` gains `change_within_m` and `change_signal_s`, both checked as positive and finite.

**`snapshot.rs`.** `FORMAT_VERSION` goes from 11 to 12 (:19), with the note "12 a vehicle's lane change, T-2107". Replay format 6 is unchanged.

**`lib.rs`.** `State::check` passes the tick (:185). RC goes into its test module (:601), beside :726-765.

**`data/traffic/default.toml`, version 3 to 4.**
- The two values, their grade-C source bullet and their date.
- `curve_lateral_mps2`'s comment adds: "and the sideways acceleration that sets a lane change's length (T-2107)".
- **`game/tests/traffic_frames_data.toml`** gains the two fields and goes to version 2 (:19-20), which `exercise.rs:129-161` enforces.

**`traffic_tests.rs`**, about +2,000 lines:
- the record harness, the tests and the Checks;
- SR, moved here from `tests/traffic_replay.rs`;
- the header's "Since T-2321" and "Since T-2107" paragraphs.

**`tests/traffic_replay.rs`** is not changed.

**Size.**
- `traffic.rs`: 2,031 production lines now. Stage A adds about 3, and stage B about 350 to 420, so it may end near 2,385 to 2,455.
- The count is taken at the first compile. Above 2,500 the build stops, and F4 applies.

## 7. The checks (brief point 5)

`Checks::after` (traffic_tests.rs:325) keeps all its checks:
- the overlap check at :349, with its −1 cm margin;
- the band check;
- the clear-junction walk, extended by its own arithmetic.

**New, on F1:**
- **The jump check:** "vehicle {id:#x} went from lane {l} onto junction path {c}, which starts from lane {f}". It walks forward from the previous state's lane along joined lanes to its run's end, and the path's `from` must be among them. This closes the red-line check's gap (:465-479).

**New, on F2:**
- **Zero penetration:** "vehicle {id:#x} changing lane touches {other:#x}". For every pair that includes a changing vehicle, it calls `overlaps(.., 0.0)` (traffic_map.rs:48-73), so the tolerance is zero.
  - **Why it holds,** by construction:
    - Along the road, every gap the changer or its followers keep is at least the hard clearance of 0.2 m in the simulation's terms (the room clamp; condition 8 in the begin step). The two runs' coordinates disagree by at most 0.1 m (condition 9), which leaves at least 0.1 m.
    - Across the road, condition 6 refuses anything within EDGE beside.
- "covers junction path {c}"; "is over the crossing on lane {l}"; "is beside a line it may not cross".
- "began a change its route did not need"; "began a second change on one run"; "passed {other:#x} while changing lane".
- "began changing lane {n} ticks after its signal began, fewer than 60"; "cut a lane change short".
- **"missed a second time":** a vehicle listed in `missed` twice.

**Counting.** `began` and `missed` are counted. The district asserts that changes began. The large grid prints its change counts on a line of their own and asserts zero.

## 8. The tests (brief point 6)

Every test first asserts its scene.

### The record (D-0184's interim)

As plan 4. Rows hold:
- the task (T-2306);
- test, version, case, tick and predicate;
- the expected and observed answers;
- **two errors, each in its own unit:** for braking, the demand error in m/s² and the distance error in m. A lower limit's distance error is measured to that event itself, not taken from the run's total.

The rules:
- A difference with no row fails, and so does a row that starts to agree.
- An ignored twin (`#[ignore = "T-2306: …"]`) requires exact agreement.
- A row is kept only if its distance error is within the version's own measured error at that place.
- Safety results never become rows.
- H1 proves the harness.

### Stage A: T-2321

- **TA, the planner** (`an_unchanged_limit_after_a_cut_is_no_braking_event`).
  - **World and scene:** two clear parallel 200 m runs, the source at 45 km/h and the target at 36 km/h. A car is on the target at 20 m, at 11 m/s, with factor 1, a = 1.8 and b = 2.
  - **Versions:** uncut; both cut at 24 m; four seeds of cuts on both sides of the front, all with unchanged limits.
  - **It asserts** −0.83538 m/s² within 1e-12 in every version.
  - **Controls:**
    - a real 25 km/h piece from 30 m;
    - a 3 m/s curve at the run's end, set through `tmap.curve`, with the car close enough that its demand exceeds b.
    - Each control asserts the test's own figure.
  - **On FT** it carries `#[ignore = "T-2321: …"]` and fails on the cut versions, at tick 0: expected −0.83538, observed −2.625, error 1.78962 m/s². **On FA** it passes in the ordinary suite.
  - **Mutants:** M-anticip, the old loop, and M-flat, no anticipation.
- **TA2, admission** (`a_lane_change_is_admitted_the_same_when_an_unchanged_limit_is_cut`), on F2.
  - **Scene:** T-2321's scene with the car on the source at 20 m and the change due, signal 60 ticks old. `explain` shows every condition passing.
  - **It asserts** the same begin tick in every version, with own braking −0.83538.
  - **The lower-limit control:** an authored 25 km/h target piece from 35 m, 15 m ahead. The demand is (121 − 48.2)/30 = 2.43 > 2, so condition 7 refuses in every version.
  - **The curve control, a feasible scene of its own:** 50 km/h on both runs, v = 50/3.6, b = 1.8, curve 3 m/s.
    - At 50 m from the curve the demand is 1.839 and it refuses; at 52 m it is 1.768 and it begins.
    - Both places are inside the window, since D + L + EDGE = 47.87 m.
    - The window and every other condition are asserted first.
  - The Checks and T2's bounds run for every admitted change.

### Changes and gaps

- **T1 and T1r** (left on S3, right on S4), as plan 4. Fixtures start on the previous run and its path (M3). They are red on F1 through the jump check. M-rewrite turns T1 red.
- **T2, the gap at the step's end:** plan 4's families a and b with both bounds. M-first, M-own and M-behind.
- **T2D, D1's class** (`a_follower_crossing_two_boundaries_in_one_step_is_judged_by_the_lowest_desired_speed_it_can_reach`).
  - **The reviewer's scene:** 260 m runs, with both lanes going from 126 to 117 km/h at x = 48. A follower at 47.46875 m and a 4.4 m changer at 97.46875 m, both at 32.5 m/s, with the placed values (traffic.rs:2040-2080).
  - **Versions:** an unchanged-limit cut at 47.5 m, eight seeded cuts in [47, 48), and none.
  - **It asserts** a refusal in every version, with the follower's bound at −2.26285 m/s² to 1e-5.
  - **Seeded variants** with wider gaps that are admitted assert the actual first response ≥ −b_f, written out by the test.
  - **Mutant** M-next, the plan-4 rule, admits on the cut and turns it red.
- **T2L, D2's class** (`each_lanes_leader_is_judged_on_its_own_when_a_change_begins`).
  - **Scene:** v = 10 m/s at 50 km/h. A source leader 10 m ahead at 13 m/s (demand −0.17244) and a target leader 10.05 m ahead at 3.1 m/s (−20.74388).
  - **It refuses,** and so does the mirror scene, with the target leader nearer and fast. Both run for a change to the left and to the right.
  - **Seeded variants:** after every admitted begin, the changer's next step needs at most b.
  - **Mutant** M-nearer.
- **T2C, gaps under cuts:** as plan 4.
- **G1 to G3:** as plan 4. M-v0 and M-signal.

### Where, and cuts

- **T3, T3L, T3D, T3B and T7:** as plan 4, with these changes.
  - **T3D** places the original reproduction as well, at progress 948.918932984 m.
    - There, the densified version admits at 1.79990054 m/s² and the split-then-densified one refuses at 1.80009947. The reference refuses.
    - The predicted rows are as plan 4's. The distance error is +5.432 mm densified and −0.214 mm split then densified, and the demand error is about −1.914e-4 and +7.53e-6 m/s².
  - **T3B** measures each lower limit's distance error to the event.
- **T3X, D4's regression** (`a_run_whose_own_distance_drifts_more_than_five_centimetres_gets_no_lane_change`).
  - The target is (0,0)–(4698,336), with the source beside it.
  - **Plain:** a ChangeRun exists. A 4.4 m car at 50 km/h placed at source progress 4662.1 m begins and completes. It never covers the path, and at its end its front is at least 5 cm short of both runs' summed lengths.
  - **Densified at 1 m:** the scene first asserts a summed length of 4709.7392578125 m. There is no ChangeRun, no change is offered, and there is no `cut_short`.
  - **The version difference** is one row naming T-2306: the predicate "drift ≤ 5 cm", with an error of 0.2607 m.
  - **Mutant** M-drift drops condition 9 and reaches `cut_short`.

### Misses and junctions

- **T4, a blocked lane.** The player stands in S3's lane 0 at [1.625, −450.0].
  - The driver never begins and never falls below 3 m/s.
  - It misses in the first pass after x_last. Its new route equals the test's own exit walk, computed from `to_exit`, and ends on a way out.
  - Red on F1. Mutants: M-wait, and M-trunc, which truncates instead of walking to an exit.
- **T4e, misses go to the nearest way out** (`a_missed_change_takes_the_nearest_way_out_by_its_own_lanes`). For many identities on S2 with lane 0 blocked: every new route has no loose step, ends on a way out, and draws nothing. The Checks see no second miss.
- **RL, the route length** (`a_begin_whose_splice_would_not_fit_is_refused_and_the_driver_leaves_by_a_way_out`).
  - **(a) Pure function:** `splice_at_begin` gives a route of exactly u16::MAX links, and None one link above, with the target run cut unequally so that the splice adds pieces.
  - **(b) Through the restore:** a car is restored whose forward route is u16::MAX links long. It loops a block on `measured_grid_with(2, 2)`, ends at a way out, and has a loose step at its front's run.
    - Its begin is refused by condition 9.
    - It misses, takes the exit walk, and leaves at a way out. Traffic::check holds every step.
    - Run (a) shows the case that fits.
  - **Mutants:** M-splice, with the guard dropped, overflows or is refused at restore; M-trim keeps history at a miss, and RL fails on length.
- **J1** (amber across groups) and **J2** (the last start place), as plan 4.

### Safety cases, seeded

- **S1 to S4,** as plan 4.
- **R9, held part-way** (`a_driver_held_part_way_through_a_change_completes_it_when_the_road_clears`).
  - A queue forms in the target lane after a begin, and the changer stands mid-change.
  - When the queue moves, the changer completes, both lanes flow, and nobody waits past the leave limit.

### The walk, state and restore

- **O1, T9:** as plan 4.
- **RC** (`lib.rs`), with the district drive of plan 4 and the split tick read through `Sim::traffic()` (lib.rs:465) and the test-only `lane_changes()`.
  - **31 damages,** each giving `SnapshotError::Corrupt` with no panic:
    - plan 3's 23;
    - a car route of 65,536 links;
    - a waiting route of 65,536 links;
    - a waiting route not starting on its lane;
    - a route not ending on a way out;
    - a loose step behind the front;
    - a begun record with now − since = 59;
    - a begin place inside a forbidden stretch within the shared stretch;
    - a due change with an empty window.
  - **Accepted boundaries:** now − since = 60; a begin place at x_last exactly; a valid prefix with an incoming path.
  - **Mutants:** M-check (no source bounds check, which panics), M-window (the begin place checked only against its ends) and M-elapsed.
- **SR,** moved into `traffic_tests.rs` (D6).
  - It builds its drive with Sim's public functions, as `traffic_replay.rs:18-23,30-109` does: `Sim`, `Recorder`, `Replay`, `KEY_FRAME_INTERVAL`, `assert_same` copied.
  - It reads lane-change state through `Sim::traffic()` and the test-only accessor.
  - Its split has a begun change, a signalling car and a missed vehicle. A restore into a new simulation, a restore in place, and a replay with a take-over each continue the drive step for step.

### Rules on two-lane roads

- **T5** (storage order, :1830), **T6** (arrivals, :1734), **T8** (shares), **D1, D2** and **D3** (each ChangeRun's measured drift, printed), as plan 4.

**Mutants: 26 in all,** each run once and reverted:
- M-own, M-behind, M-first, M-next, M-nearer;
- M-v0, M-cut, M-sum, M-end, M-sign;
- M-wait, M-trunc, M-trim, M-splice, M-drift;
- M-order, M-solid, M-crossing, M-amber, M-signal;
- M-source, M-check, M-window, M-elapsed, M-rewrite;
- M-anticip and M-flat, which also run on FA.

**F1** gets T1, T1r, T4, T7, T8, J1, H1, the harness and the jump check. **F2** gets the rest.

**The long runs.**
- **The district** (traffic_tests.rs:823, :833, :842): five two-hour seeds, with changes and misses counted.
- **The large grid** (:786): five seeds. Each seed's common fields are compared with FA's, figure for figure, and the change counts are asserted zero.
- **New, ignored:** a two-lane grid, `measured_grid_with(12, 2)`, three seeds of 40 minutes. One more run of it is cut every 20 m, and its wall time is kept.

## 9. The drives and the game (brief point 7)

**The drives.**
- **The scripts.** T-2250's scripts are copied into `.git/claude-handover-2026-12-06/sim-extra/T-2107/scripts/`.
  - Their hard-coded paths are redirected to this task's folders: `here` and `B` at drives.sh:8,10, game.sh:16-18, longrun.sh:6-7 and mancheck.sh:6-7. `grep -n T-2250` over the copies must print nothing (`scripts-grep.txt`).
- **The pack.** The district pack is generated and saved first as `district.network-before`, with its hash.
- **Captures.** All 38 drives are captured at F0, at FA and at F2. Path, faults and finish are compared file by file, then with `baseline.py` and `added.py`.
- **Which drives can move.** Only `district-contact` and `district-route-traffic-clean` carry traffic.
- **Before re-recording,** every difference is explained in `drives-diff-<stage>.txt`. F0's and FA's captures are kept.

**The game.**
- The traffic and district headless checks run at F0, FA and F2.
- **Inputs.** `game.sh`'s input list adds `-name '*.toml'` (game.sh:21-25), and `run.sh` and `game/main.gd` stay in it.
- **B1** was 395.8 s. If it passes 486 s, `COVERAGE_S` becomes at least the measurement / 0.9, and `exercise.rs:225`'s threshold stays at 0.9 × `COVERAGE_S`.
- **Not run:** `traffic_frames` and `traffic_pictures`, which need a window.

## 10. Performance and security (brief point 8)

**Performance: not claimed.**
- **The added work per step:**
  - the pass, for due cars;
  - for a signalling car in its window, a second plan with two leader walks, and the follower search with its walk over m_f (under 1 m);
  - for a changing car, two registrations.
- **Once per map:** condition 9, linear in points, plus `to_exit`'s existing pass and the exit-length bound.
- **Evidence only:** the wall times, including the two-lane grid cut every 20 m. T-2305 measures the cost.

**Security.**
- No new message, field, input or public function. The test accessor is `cfg(test)`.
- The restore checks route length, ends, chains, records and windows before any use.
- A damaged snapshot cannot overflow a cursor, index past a list or carry a non-finite value (RC).

## 11. The pages (brief point 9)

Seven pages change, each with `track docs touch`, the docs lint after each one, and a `pageSize` check (docshape.ts:832-849; budget 20,000).

**README** (19,828 by the reviewer's count). The estimated net change is −32.
- **Rule 3 (:49)** gains: "A lane beside its own that it can change into in time offers its turns too."
- **Rule 7 (:56)** becomes:

  > 7. A driver keeps to the centre lines of its lanes and junction paths. It moves into the lane beside only where its route needs it, as [lane changes](driving.md#lane-changes) gives. <!-- T-2107 -->

- **Rule 18 (:67):** "…to the turn's end and while a lane change is due, and its brake lights…".
- **Limits:** "exactly" becomes "exactly, but for a lane change".
- **Worked out once** gains: "It also keeps, for each run of lanes before a junction, the run beside it on each side into which a lane may be changed, worked out from the lanes' points."
- **One step** gains: "Before the snapshot, a vehicle past the last place its lane change could begin keeps its lane and takes the nearest way out from there. A vehicle changing lane is in the snapshot on both lanes."
- **The cut paragraph (:170-172)** becomes:

  > Every distance a plan reads runs along the lanes joined end to end and ends at a road user's own front or rear, never where a lane begins. A driver brakes ahead only where its desired speed changes, so a cut adds no braking event. Each distance is still a sum of rounded piece lengths, which [rule 13](../system-model.md#the-road-network) lists as not kept yet.

- **:143-150** move to routes.md, replaced by "[How arrivals and routes are drawn](routes.md#on-the-district) gives the district's own figures."
- **The Known gaps line at :276** is removed.

**`system-model.md`** (19,828; 172 to spare).
- Only rule 13's Not kept yet (:195-197) gains a sentence, unless T-2306 has already written one:

  > A cut can still move a comparison at its threshold by rounding: each case is an expected failure under T-2306 until T-2308 lands.

- Nothing else changes there. The tests that keep rules 13, 18 and 19 are listed in `checks.md`.
- If the page still passes 20,000, the builder stops and reports: a split of that page is not this task's.

**`driving.md`.**
- **"In short"** adds "and how it changes lane".
- **The driver-model sentence (:37-41)** becomes plan 4's T-2321 wording.
- **`### Lane changes`** is plan 4's section, with these changes:
  - S2's last start: "on S3 and S4, 41 to 49 m before the line; on S2, about 81 to 142 m, before the crossing and the solid line".
  - Each lane's leader is judged on its own.
  - The follower's lowest reachable desired speed, and the room-clamp requirement.
  - The 5 cm consistency condition.
  - "A driver that misses its change keeps its lane and takes the nearest way out from there by its own lanes' paths; it draws nothing, and needs no change again."
  - The player stand-in and MOBIL sentences, as plan 4.

**`routes.md`.**
- The lane-beside bullet.
- `### A missed lane change`: the exit walk, at most one miss, the route trimmed to the body, and the length bound.
- `### On the district`, with the moved paragraphs and the miss share per seed.

**`checks.md`.**
- The new checks: the jump check, zero penetration with its tolerance and its reason, "missed a second time", and the rest of plan 4's.
- The record paragraph.
- The long runs: the large grid's common fields and zero counts.
- Rows for every new test, each naming the rule it keeps (13, 18, 19, 20).

**`step-cost.md`:** "The grid has one lane each way, so no driver changes lane in it; the cost of lane changes is not measured."

**`modules.md`, the traffic_map contract (:126-142).**
- **Owns:** where a lane may be changed, condition 9, the exit walk and the length bound.
- **Exposes,** to the crate: ChangeRun, the window functions, the progress walks, `joined`, `loose_step`, `exit_walk`, `splice_at_begin` and `MAX_ROUTE_LINKS`.
- **Must never know:** a vehicle or a driver.
- **The size table** comes from `project/module-sizes.yaml` through `track build`.

## 12. What it does not do, and the risks

**Limits, written in prose on the pages:**
- no slowing to make a gap (T-2304);
- no passing;
- one run ahead only, no bends, no middle lane (T-2303);
- no entry runs;
- no change where a run's own distance drifts more than 5 cm from its geometry (T-2308);
- after a miss, the nearest way out, not a drawn turn;
- the fault engine judges no other driver.

**Not in it:**
- pedestrians;
- D itself;
- T-2313 to T-2320;
- T-2306's review of the whole step;
- renumbering;
- cost (T-2305);
- arrival routes' own length bound, which is unchanged;
- the red-line check beyond lane changes.

**Risks:**
- **R0. The prerequisites.** Both are in review. Final reads are taken at step 0.
- **R1. Shared walks.** The independent checks are kept.
- **R2. A change's look.** 3.4 to 3.6 s.
- **R3. Re-recording:** explained first.
- **R4. The 2,500-line gate.**
- **R5. The game's 5 cm slack.**
- **R6. The page budgets:** measured, with stops as section 11 says.
- **R7. The traffic drives move.**
- **R8. B1 moves.**
- **R9. Held mid-change.** A changer stopped behind a queue holds both lanes while it stands. When the queue moves it completes (test R9). If the player stands ahead of it for ever, both lanes wait for ever, as one lane does today.
- **R10. Misses in queues.** The miss share is reported.
- **R11. Numerical differences.**
  - Existing cut tests must keep their equalities: a structural failure is fixed, and a numerical one stops the build.
  - New tests' differences become rows only under the harness's rule.
- **R12. Stage A moves today's traffic** where a car above its desired speed meets an equal-speed boundary. FA finds the events.
- **R13. Missed turns.** Missed vehicles all take the nearest way out, which skews the turns driven where misses are many. The long runs report it.

## 13. Size, split and follow-ups

**Size l.**
- **Code:** about 690 to 790 lines.
- **Tests:** about 2,000 in traffic_tests.rs and 300 in lib.rs.
- **The rest:** seven pages, runs at F0, FA and F2.
- **The tracker** warns about a large leaf (check.ts:110-111). The core cannot be split further.

**Acceptance amendments** for T-2107, made at step B0:
1. "A driver whose route needs another lane signals for the data's `change_signal_s`, then moves to it within `change_within_m` before the line, finishing before it. It begins only while its own braking, judged against each lane's leader on its own, is no harder than its comfortable deceleration; a stretch that keeps its desired speed is no braking event. Nobody behind brakes harder than its own comfortable deceleration at its first reaction, taken at the lowest desired speed it can reach in that step. The player is judged with stand-in values (evidence: seeded tests near the bounds, the boundary-crossing and leader-order classes)."
2. "No driver overtakes, and no vehicle changing lane touches another (evidence: the long runs' checks, with a zero-margin contact check for changing vehicles)."
3. "The traffic's rules hold for lane changes: the arrivals do not depend on them, storage order changes nothing, the numbers are in data, and a snapshot, a replay or a take-over continues like the drive. A cut adds no braking event and changes no structural choice, and the existing cut tests keep their equalities. Each numerical difference a test reproduces is a row naming T-2306, with an ignored exact twin (evidence: the rule tests on two-lane roads, the boundary and threshold tests, SR)."
4. "A driver who cannot change in time keeps its lane and takes the nearest way out by its own lanes' paths, drawing nothing; it misses at most once, every route stays within its index range and ends at a way out, and nobody waits for a gap (evidence: blocked-lane tests, RL, R9)."

**T-2321's acceptance** stays as filed:
- The planner parts of boxes 1 and 2, and box 3, are ticked at stage A.
- The admission part ("admit on the same tick") is ticked from TA2, and the handoff is then updated.

**Follow-ups.** Filing waits for the owner's word.
- **Filed already:** T-2303, T-2304, T-2305, T-2306, T-2308 and T-2311.
- **Proposed:**
  - "A driver that misses its change draws the rest of its route again by the shares";
  - "The red-line check looks at every path a front enters";
  - "Arrival routes get a proved length bound".
  - F4 applies only if the gate stops the build.

## 14. The runs, in order

**Conventions.**
- The evidence goes to `.git/claude-handover-2026-12-06/sim-extra/T-2107/build/`, named by tree fingerprint: F0, FT and FA for stage A; F1 and F2 for stage B.
- Outputs go to files, followed by `exit=$?`.
- Cargo runs from the root, inside `nix develop`, with `--manifest-path driving-simulator/Cargo.toml`, after the copied `quiet.sh`.
- Loops are script files.
- **Supplementary input hashes** cover what the fingerprint omits: `game/**/*.gd|*.tscn|*.godot|*.toml`, `run.sh`, `game/main.gd` and `rustc -vV`.
- A code change after a stage's runs reruns that stage and every later one.

### Stage A: T-2321, buildable on its own

**A0. Before the first edit.**
- **The session:**
  - saves stage A's plan as `project/reviews/T-2321/plan-1.md`: this plan's stage A parts, sections 2's T-2321 subsection, 8's TA and this stage;
  - records the Codex verdict there and in `project/reviews/T-2107/`, and logs a `build` verdict on both work logs;
  - sets T-2321 in progress, with `links.code=driving-simulator/crates/sim-core/src/traffic.rs` and `links.tests=driving-simulator/crates/sim-core/src/traffic_tests.rs`.
- **Stage A may start** on a build verdict for stage A even while stage B is revised.
- **Checks:** two fingerprints ten minutes apart are equal; `pmset -g batt` is checked; the scripts are copied, redirected and grepped; the district pack is captured; the inputs are hashed; `manifest-F0.txt` is written.
- **Re-reads** by function name: the registration loop, `plan`, `junction` and `others_only`, `room_after`, the winner loop, and the Checks.

**A1. Befores, on F0.**
- **Reuse.** If F0 equals T-2250's final fingerprint and every supplementary input matches, T-2250's final afters serve as befores. Otherwise everything runs.
- **The runs:** the suite; the 38 drives; the two hours, the large grid and several seeds in full, in release; the replay twin; both game checks, with B1.

**A2. On FT.** Add TA ignored, run it with `--ignored`, and save `red-FT-T2321.txt` with its row.

**A3. On FA.**
- Make the loop change and remove the marker. Run TA → `green-FA.txt`.
- Run M-anticip and M-flat → `mutants-FA.txt`. Write the class list → `class-FA.txt`.
- Run fmt, clippy and the suite.
- Run the drives, the two hours, the large grid and several seeds in full, each compared with F0 (the grid on its common fields).
- Run the replay twin and both game checks, with B1.
- Explain every difference by its first divergent tick, vehicle and the boundary that no longer brakes it → `stage-A-diff.txt`. Nothing is recorded again before that.

**A4. T-2321's pages and handoff.**
- **The builder** writes the driving.md sentence and the README's cut paragraph, then lints and measures them.
- **The session** runs `track docs touch T-2321 tech` for both pages and writes T-2321's handoff (built, verified, skipped). It sets `status=review` and runs `track check`.
- T-2321 can rest in review here while stage B is planned or built.

### Stage B: T-2107, from FA

**B0.**
- The session confirms a `build` verdict for T-2107 on the work log, and sets its fields:

  ```
  project-tracker/track set T-2107 size=l depends_on=T-2249,T-2250,T-2321 links.code=driving-simulator/crates/sim-core/src/traffic.rs,driving-simulator/crates/sim-core/src/traffic_map.rs,driving-simulator/crates/sim-core/src/traffic_data.rs,driving-simulator/crates/sim-core/src/lib.rs,driving-simulator/crates/sim-core/src/snapshot.rs,driving-simulator/data/traffic/default.toml,driving-simulator/game/tests/traffic_frames_data.toml links.tests=driving-simulator/crates/sim-core/src/traffic_tests.rs
  ```

- It amends the acceptance (section 13).
- FA's afters are stage B's befores, provided the tree still equals FA.

**B1. On F1.** Add T1, T1r, T4, T7, T8, J1, H1, the harness and the jump check → `red-F1.txt`, with each failing line.

**B2. On F2.**
- Write the code, and count at the first compile → `size-F2.txt`.
- Add the rest of the tests, the Checks and SR. Run everything new and changed → `green-F2.txt`.
- Write the rows after the first run, compared with the predictions → `records-F2.txt`.
- Run the twins with `--ignored` → `twins-F2.txt`.
- Run the 26 mutants, with file sums before, during and after → `mutants-F2.txt`.
- Run fmt, clippy, the suite, and the final count.

**B3. Long runs, on F2.**
- The two hours, the large grid (common fields equal to FA's, change counts zero), the two-lane grid, its cut variant, and several seeds in full.
- The district is compared seed by seed with FA. The wall times are kept.

**B4. Drives, on F2:** capture, compare with FA, explain, then re-record if needed.

**B5. Replays and the game, on F2:** the replay twin, both game checks, and B1 against F0 and FA.

**B6. Manifest.** Diff `manifest-F2.txt` against FA's. Only T-2107's linked files and re-recorded drives may differ, plus `traffic.gd` and `exercise.rs` if raised.

**B7. Pages, records, handoffs.**
- **The builder** writes section 11's pages, linting and measuring each, and stops if a budget cannot be met.
- **The session:**
  - runs `track docs touch` for each page, updates `module-sizes.yaml` and runs `track build`;
  - logs T-2306's rows, tests and reproduction command on T-2306's work log;
  - updates T-2321's handoff with TA2's result, and ticks its admission part;
  - writes T-2107's handoff `--as claude`, naming Codex gpt-6.3-astra at max as the builder. It names the evidence, the fingerprints, the size, the rows, the stage A differences, the window checks not run, what was cut and the proposals;
  - sets `status=review`, then runs `track check` again, so that both tasks' review warnings are evaluated. review.external stays open until the Claude cross-review the owner asks for.
- Nobody approves or commits.