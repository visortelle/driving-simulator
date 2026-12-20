# Plan: T-2249, a driver enters a junction path only if the lane after it has room behind those already on the path (plan 2)

**Level: key** (D-0160). T-2249 has no area, and neither has its parent T-2085 (`project/tasks/T-2249.md:11`, `project/tasks/T-2085.md:11`). An area without a mark counts as key, and lowering a level is the owner's word (`project/decisions/D-0160.md:130-133`). At key, Fable 5.2 at max writes the plan, Codex at max reviews the plan and each round of the change, and Opus 5.5 at max builds (`D-0160.md:125-128`).

- **Planner:** Claude Opus 5.5 at max effort, in place of Fable 5.2 at max. Fable's usage limit holds until 2026-12-14 08:00Z.
  - The owner allowed this on 2026-12-12, about 10:15Z, in the sim-extra session's chat. The question was: "May Claude Opus 5.5 at max effort write the plans for the simulator's key tasks while Fable is at its limit, with Codex at max reviewing them?"
  - The answer: "For this and nested sessions yes, opus 5.5 max may do it".
  - The work log records it (`project/work/T-2249.md:20-21`).
- **Reviewer:** Codex at max reviews this plan and each round of the change (`D-0160.md:125-128`). If Codex's limit is reached, the build goes on and the task is marked not reviewed, on the owner's word of 2026-12-11.
- **Builder:** Claude Opus 5.5 at max.
- **Approvals:** in the same exchange the owner said: "For now, Implement everything is clear, I'll ask you to run cross-review later. The simulator game is not mission-critical, so we can fix it later."
  - So the build starts on this plan's build verdict. It does not wait for T-2209's approval.
  - The build ends with the task in review, after its Codex rounds. The cross-review that approves it runs when the owner asks for it (`project/work/T-2249.md:21`).

**What was read.** I read the main checkout on 2026-12-12, last at 10:57Z, and changed nothing. I ran only read-only commands; no cargo, build or test.

- Paths that start with `crates/`, `data/` or `game/` are under `driving-simulator/`.
- The whole `driving-simulator/` folder is an uncommitted addition (git status "A"; HEAD is `cb0556190`, 2026-12-06). So no commit names these files.
- At 10:57Z the tree's fingerprint was `01bc0d153b544847`, over 170 files. It comes from the command at `project/reviews/T-2151/baseline/README.md:16`, run in `driving-simulator/`: `find crates data Cargo.toml Cargo.lock -type f | LC_ALL=C sort | xargs shasum -a 256 | shasum -a 256`, first 16 digits.

The files the change touches, and the pages it reads:

| File | sha256 |
|---|---|
| `crates/sim-core/src/traffic.rs` (2,209 lines) | `c6c15f7e53a5ed2c38ef096c04b32e0423f39e2b253a9ae7964d298752b61c20` |
| `crates/sim-core/src/traffic_tests.rs` (4,811 lines) | `7729fe16f7e82a5e18aa6431b296a3407b351a45bdc0d3af14416e3ac8956588` |
| `crates/sim-core/src/traffic_data.rs` | `66950c8f4713e658f856b9b93bdf378355430c2600a138d2a29c34b1ee697331` |
| `data/traffic/default.toml` | `5539b3b43595395d22433e45922853cb382ec34f48fc25579b8f11dd0d7c604b` |
| `crates/sim-core/build.rs` | `9712426fc0e0465dd19e059b72ca289bfdbd56739ff0ec5b66d311972960701c` |
| `docs/driving-simulator/sim-traffic/README.md` | `6371f6929272341bc53f6fd644bbe735ea88d187623d5507801f763e848edbd6` |
| `docs/driving-simulator/sim-traffic/checks.md` | `ae7dd6b21b1377605e803e827aa07436d0253167f985660f7b9474b224480067` |
| `docs/driving-simulator/sim-traffic/driving.md` | `fc93afeff23b0e2886c6fbe44b0f516ad15c0afce0bafaf533eeca74a61a153c` |
| `docs/driving-simulator/system-model.md` | `e72f5d7373e0dd4aa5c37036dbb59a93e5623d31e766f017cefd6bfcb57f1915` |

**The probe.** Its notes and outputs are under `.git/claude-handover-2026-12-06/sim-extra/T-2249/`, which git does not track. Each is cited below with the first 16 digits of its sha256:
- `probe-findings.md` (`50a90fd9a9f00083`) and `probe.diff` (`f9d545ed8798f7e2`);
- the outputs under `probe-out/`.

The probe ran in a throwaway copy. Its `traffic.rs` and `traffic_tests.rs` had the two sums above (`probe-findings.md:3-5`). Its numbers chose the design, but none of them is a measurement for a page (`:6-7`).

T-2209 is in review, and its files are in the same checkout. So the builder re-reads every cited line before editing, and each citation names its function.

## Changes since plan 1

Plan 1 (`T-2249/plan-1.md`) was written at routine level and never reviewed. It counted every road user on the path, with no condition, as acceptance item 1 is written. The probe calls that mode 1.

Mode 1 fails on the district: seeds 4011 and 4013 each keep a vehicle on the road past 900 s (`probe-out/out-traffic_keeps_its_rules_for_hours-1.txt`, `f6b250b19d8fdccc`).

Plan 2 makes these changes:
- It runs at level key, planned by Opus in Fable's place on the owner's word (see the header).
- It chooses mode 5, using the probe's numbers, and proposes new wording for acceptance items 1 and 2 (section 6).
- It adds a check to the long runs with N = 3 s (section 4).
- It adds four tests. Each runs red before the change or is shown able to fail with a mutant (section 5).

It also applies the lessons of T-2250's two plan reviews:
- **No commit is claimed.** The header gives the tree's fingerprint and the files' sums instead.
- **The build id changes** with any source change of sim-core (`crates/sim-core/build.rs:36-54`). So recordings of the earlier build are refused (system model rule 5).
- **The recorded drives are captured before and after.** A drive is recorded again only after its difference is found and explained. Then every drive runs again with `--check`, capturing its path, faults, finish and inputs (section 7, step 5).
- **The fresh before-and-after comparison is the bar.** The historical tables lack seven of today's 38 drives.
- **Every new test runs red before the change and green after**, or is shown able to fail with a mutant. Each asserts its scene before it steps.
- **The code and test paths go into the task's links**, and the build verdict is logged before the first edit (section 7, step 0).

## 1. What is wrong

How `room_after` works today (traffic.rs:1754-1789):
- It needs room for the driver's length and minimum gap: `need = length + car.driver.min_gap` (:1768).
- It walks the links after the path, `route[k + 1..]` (:1770).
- It refuses at a line the driver may have to stop at (`through`, :1771-1775).
- It refuses at any road user's rear within `need`, moving or not (:1776-1781).
- It never reads `route[k]`, the path itself.

It has two callers. One is `junction`: `may = enter && (committed || room_after(…))` (:1554). The other is `amber_now`, when it decides whether to go on at an amber (:1493).

So two drivers can take room meant for one. The probe traced this on the large grid, seed 0x5EED4025, on today's code (`probe-out/who-4a38.txt:8670`, `694212c0b79b133a`):
- At tick 64,425, a car 4.4 m long is on path 2607 at 4.1 m/s, its rear 10.4 m along it.
- The lane after, 3361, holds standing vehicles with rears at 9.8, 16.4, 24.0 and 31.6 m.
- The deciding driver needs 6.9 m, finds 9.8 m, and enters.
- The car ahead takes that room. The deciding driver then stands on the path from tick 64,909 to 67,442, for 42.2 s (`probe-out/out-grid-all-mode0.txt`, `b8fbfea60ba4721f`).

On today's code the five grid seeds hold 30 such stands:
- every one over 3 s, 29 over 5 s and 27 over 30 s;
- the longest 137.2 s.

Every check still held. Since T-2190, the clear-junction check counts a body on every link it covers. So a driver waiting behind the stander's tail is not at a clear junction (traffic_tests.rs:424-428, :468-474). No check sees the stand itself.

## 2. The design

### The rule (mode 5)

- **The driver's own room.** Within the driver's own length and gap, every road user's rear still refuses, moving or not, as today.
- **The longer room.** Each road user already on the path ahead makes the room longer by its length and gap.
- **What refuses in the longer part.** Only a queue or a line. A queue is a road user slower than the data's `queue_speed_mps`.

`room_after` keeps its signature. The builder writes it from this sketch:

```rust
let own = length + car.driver.min_gap;
// Each road user already on the path ahead will stand in the lane after too, with its length and the gap it keeps:
// a vehicle's own minimum gap; for the player's car, its length along the path and this driver's gap.
let ahead = old.others(car.route[k], i).fold(0.0, |sum, o| {
    sum + (o.front - o.rear) + match o.who {
        Who::Car(j) => old.cars[j].driver.min_gap,
        Who::Player => car.driver.min_gap,
    }
});
let need = own + ahead;
let queue = ctx.setup.config.gaps.queue_speed_mps;
// The walk as today (a line it may stop at refuses), with this test of the road users on each link:
//     let rear = offset + o.rear;  rear < own || (rear < need && o.speed < queue)
// and ending once `offset >= need`.
```

The doc comment at :1754-1758 says the same in words, and names T-2249.

### Where the formula comes from

A driver that stops behind another keeps its own minimum gap. That is the Intelligent Driver Model's standstill gap (`idm`, :1446-1466, with `driver.min_gap` at :1459).

Take a standing queue whose last rear is `r` metres into the lane after:
1. The car on the path (L) stops with its rear at `r − L_len − L_gap`.
2. The deciding driver (F) stops with its rear at `r − L_len − L_gap − F_len − F_gap`.
3. F is clear of the path only if `r ≥ own + ahead`.

So the sum is the standstill spacing, one term per road user on the path. How each road user's term is measured:
- **A vehicle on the path** counts `front − rear` of its entry there. `Snapshot::of` registers a body on every link it covers, with front and rear measured along each link and not clipped (:1217-1236). So a vehicle half on the path counts its whole length.
- **The player's car** is on a path wherever its samples project within the path's half width (:1255-1300). Its `front − rear` is its extent along that path.
- **A body that straddles the path's end** also has a negative rear on the lane after. So it refuses within `own`, as today.

### What it keeps

- **An empty path changes nothing.** With nobody on the path, `ahead` is exactly 0.0, `need` equals today's to the bit, and the test reduces to `rear < own`. Every decision is then today's. So the set-up check's equivalence is untouched: that is T-2106's `no_world_that_loads_holds_a_driver_for_ever_after_a_junction_or_a_crossing` (traffic_tests.rs:4436-4525), whose paths are empty.
- **Mode 5 only adds waits.** It refuses wherever today refuses: the same rears within `own`, and every line within `own`, since `need ≥ own`. It only adds waits at a line, never an entry.
- **No wait lasts for ever.** Every added wait ends when the road users ahead move off the path. With the path empty the room is today's again. The set-up check already refuses any world where today's room would hold a driver for ever (`README.md:208-212`).
- **It stays deterministic.** The sum follows the snapshot's order of each link's road users: by front, then identity (:1306-1312). It uses only addition and comparison, and adds no state.

### What a queue is, and the number

A queue is a road user slower than `queue_speed_mps`, 3.0 m/s (`data/traffic/default.toml:67`).
- The crossing's room already uses this test (`free_beyond`, :1828-1832). Reusing it keeps one meaning of "a queue" for both rooms. In the same way, `through` is the one meaning of "a line it may stop at" for both (:1791-1795).
- The field's doc comment already reads "Below this speed a road user ahead is a queue that leaves no room after a junction or a crossing" (`traffic_data.rs:52`). Today's junction does not keep it.

No new number is needed, and a separate value would have no source either. `queue_speed_mps` is grade C, "chosen for this slice", no source (`default.toml:32-34`; it became data in version 2, :37-38).

The measured cases lie well apart from 3.0 m/s:
- On the grid, the queue stood at 0.0 m/s (`who-4a38.txt:8670`) or crept at 1.4 to 1.9 m/s (ticks 62,244 to 62,263 of the same trace).
- On the district, the line driving through the green moved at about 4.5 m/s (`probe-findings.md:57-58`).

Only 3.0 m/s was probed, so how the result depends on the value is unmeasured (see Risks).

### Why a line of cars through a green keeps flowing

How mode 1 failed on the district, at path 30 of junction 6:
- The car ahead is on the path at about 4.5 m/s.
- The car before it is in the lane after, also moving, its rear 7 to 12 m in.
- Adding the car on the path raises the need from about 6.5 m to 13 to 15 m (`probe-out/refuse-4011.txt`, `d12021f475b2b6e5`).
- Mode 1 counts every rear within that need, moving or not, so a line of cars through a green was cut after each car (`probe-findings.md:53-60`).

Mode 5 counts a moving car in the lane after only within the driver's own length and gap. Beyond that, it counts only a queue. A car moving at 4.5 m/s, 7 to 12 m in, holds nobody, so the line keeps flowing. The defect needs both a car on the path and a queue after it, and only then does mode 5 refuse.

### The numbers that chose it

| Variant | Grid seed 0x5EED4025: stands over 1 s | District, five seeds of 2 h |
|---|---|---|
| 0, today | 3 (54.2, 49.8, 42.2 s, all on path 2607) | all hold; slowest 489, 630, 572, 592, 580 s |
| 1, every road user on the path | 0 | 4011 and 4013 fail at 900 s |
| 4, only slow road users on the path | 3, the same | as 0, line for line |
| 5, the path's road users against a queue | 0 | as 0, line for line |

The full large grid: five seeds of 40 minutes with 2,000 vehicles (`out-grid-all-mode0.txt`; `out-grid-all-mode5.txt`, `7a48ecbe91d6fa61`):

| Seed | Today: stands over 3 s; slowest | Mode 5: stands over 1 s; slowest |
|---|---|---|
| 0x5EED4021 | 5; 1,226 s | 0; 1,226 s |
| 0x5EED4022 | 10; 1,392 s | 0; 1,392 s |
| 0x5EED4023 | 4; 1,091 s | 0; 1,080 s |
| 0x5EED4024 | 8; 1,330 s | 0; 1,330 s |
| 0x5EED4025 | 3; 873 s | 0; 963 s |

Mode 5 with T-2250's prototype also held all five grid seeds, with no stand (`out-grid-all-mode5-2250.txt`, `97a7b98ba5a5f13f`). That combination has not run on the district.

## 3. Paths that merge into one lane

They are not counted. `room_after` counts the road users on the driver's own path only.

**Paths from other lanes need no counting.**
- The generator makes such paths conflict: "Paths conflict where they cross or merge into one lane, unless they leave from the same lane" (`crates/district-gen/src/junctions.rs:155-166`).
- `clear_to_enter` refuses while a conflicting path is occupied, whatever the standoff rule says (traffic.rs:1907-1913). It runs right after `room_after` (:1555-1556), also for a committed amber.
- So whenever one of them is occupied, the driver does not enter anyway. That is why the probe's mode 2, which counted them, equalled mode 1 line for line on the district (`probe-findings.md:19-20`).
- The player's car on such a path counts as an occupant like any other.

**Paths from the same lane are a real gap, but only in hand-made networks.**
- Two paths from one lane into one lane do not conflict, so a driver on the other one could take the room.
- The generator never makes them. From each incoming lane it makes one path per arm: straight on lane by lane, the right turn from the last lane to the last, the left turn from the first to the first (`junctions.rs:108-120`). Each arm's outgoing lanes are its own.
- Only a hand-made network has such paths. Examples: the test helper `with_extra_path` (traffic_tests.rs:1996), or a future designed city (T-2114).

**Where it is written.** It goes under the traffic page's **Limits**, as a deliberate limit with its reason (section 8). It does not go under Known gaps, for three reasons:
- A Known gaps bullet must end with the task that closes it (`docs/tooling/documentation-rules.md:53-56`).
- A bullet without a task draws the warning `docs.gap.untracked` (`project-tracker/packages/core/src/docsync.ts:914`).
- Filing a task waits for the owner's word.

The handoff proposes the task's text. If the owner files it, the sentence moves to Known gaps with its marker.

## 4. The long-run check

**What it catches.** A vehicle that has stood for more than **N = 3 s**:
- at rest (`v < REST`, 0.005 m/s, traffic.rs:51);
- with any part of its body on a junction path;
- with no wait at a line recorded (`waiting_since` none).

This is the probe's own count (the `on_path` counter in `probe.diff`), so the probe's numbers apply to it as they are:
- **With the defect (today's code):** 30 stands on the five grid seeds, every one over 3 s, and 29 over 5 s. N = 5 s would have missed one.
- **Without the defect:** no stand over 1 s in any run. That covers the district under modes 0, 4 and 5, and the grid under mode 5, alone and with T-2250's prototype.
- The probe did not count stands under 1 s, so N stays well above that.

**Where it is on.** Only in `long_run_on` (traffic_tests.rs:554-639). So it runs in:
- the normal run's short long run, and its `_in_full` twin;
- the two-hour run;
- the large grid.

`Checks::new()` leaves it off, so every other test that makes the checks behaves as before. Two kinds of test must keep it off:
- Scene 10 of the clear-junction test stands a vehicle with its tail on a conflicting path for 12 s (:4230-4234). That test requires every failure to be the clear-junction check's (:4294-4299).
- The player's tests hold vehicles behind the player's car on purpose (:786-980, :1213-1410).

**How it is built.**
- `Checks` (:238-251) gains `stand_on_path_s: Option<f64>`, None in `Checks::new` (:253-265). It also gains a map of since when each vehicle has stood on a path.
- `long_run_on` sets the field to `STAND_ON_PATH_S`, a constant of 3.0 whose doc comment gives the numbers above.
- In `after`, the walk over each car's body (:375-391) also notes the first junction path the body covers.
- A vehicle that stops standing on a path, or that is gone, leaves the map.
- A failure returns like the other checks' failures, with a message that `explained` (:679-695) follows.

**How it names the vehicle and what holds it.** The message is:

`tick {now}: vehicle {id:#x} has stood on junction path {c} since tick {since}, waiting at no line; ahead of it: {holder}`

- `{holder}` is the nearest road user ahead along the vehicle's route, within 60 m: `vehicle {id:#x} on {link:?}, its rear {d:.2} m ahead, at {v:.2} m/s`. If there is none, it is `nobody within 60 m`.
- `long_run_on` already appends what `explain` (traffic.rs:2110-2136) says of every driving vehicle the message names. So both vehicles are explained.
- The message never contains "has waited at a clear junction", the text the clear-junction test looks for.

## 5. The tests

Four tests go into `traffic_tests.rs`. Each asserts its scene before it steps. Each prints its seed and case with every failure, and fails at the end with all of them. Tests A to C sit after the T-2106 test, beside `line_after` (:4377-4418) and `straight_on` (:4420-4434). Test D sits after `f9` (:3238-3259).

**Common to tests A to C:**
- **Kinds.** Each vehicle is drawn as a car (kind 0, 4.4 m) or a van (kind 1, 5.4 m). A van is placed with `Traffic::place` and its kind (traffic.rs:2015-2055). `Run::place` cannot place one: it always places kind 0 (:136-149).
- **Gaps.** Gaps are drawn from the data's range, [1.8, 2.5] (`default.toml:48`). They are set on each placed vehicle's `driver.min_gap`, as the T-2106 test does (:4501).
- **Names used below:** `own_F = len_F + g_F` and `own_L = len_L + g_L`. The margin m is 0.5 m.
- **F and L.** F is the deciding driver, 3 m before its line. L is the car ahead, wholly on the same path, at F's speed v, drawn from 3.5 to 5.0 m/s.
- **L's place.** L's rear is F's natural gap ahead of F: `g_F + 1.5 v`, from the placed driver's time gap (traffic.rs:2034). That puts L's rear 4.05 to 7.0 m along the 16.5 m path. The test asserts the path's length rather than assuming it.
- **Routes.** Every route runs on past the next junction. A route that ends counts as room (traffic.rs:1787-1788), so a route cut short could pass for room.
- **Cuts.** Half the seeds cut the lane after the path at a drawn point within its first 16 m, as rule 13 asks.

**Test A, the acceptance's seeded test:** `a_driver_does_not_follow_another_onto_a_path_when_the_queue_after_it_leaves_room_for_one`. It fails without the change.
- **Map:** `line_after("stop", 60.0, false, cut)`. Street C has priority at the first junction, with a 60 m lane after it, and a stop line at the second junction. With 60 m the second junction's box ends at x = 84.75, inside C's end at x = 100.
- **Q, the queue:** a car standing in the lane after, stalled. Its `driver.speed_factor` is 0.0, so its desired speed is 0 and it stays at rest (traffic.rs:1589-1590, :1447-1454).
- **Q's place:** its rear is at `r_Q = max(own_F, own_L) + m + u·(min(own_F, own_L) − 2m)`, with u drawn in [0, 1). That leaves room for either car alone, never for both.
- **Seeds:** twelve, `0x2249_A000 + n`.
- **Scene, asserted before anything else:**
  - Q is at rest, its rear at `r_Q` along the route however the lane is cut.
  - L is the only road user on the path, wholly on it. Its rear is at least 1 m along it, and its speed at least 0.5 m/s above the queue speed.
  - No rear is within `own_F` after the path, so today's room passes.
  - `r_Q < own_F + own_L`.
  - No line lies within 16 m after the path.
  - F's 3 m to its line is shorter than L's front's distance to the path's end. So at equal speeds F reaches its line first.
- **The decision:** `run.decide(None, F)` must give a room of at most 3 m: `room.is_some_and(|r| r <= 3.0)`, as `round1::f1` asserts (:2354-2357). Today it gives L's rear less 0.2 m, which lies beyond the line.
- **A creeping queue:** the same is asserted with Q's speed set to a drawn creep of 0.5 to 2.5 m/s (`set`, traffic.rs:2077). Q is then set back to rest.
- **Stepped 30 s** with `run.step(None)`:
  - F's front never passes its line;
  - at the end, L stands wholly in the lane after;
  - no road user's body is on the path.
- **Red before:** every seed fails its decision. Today F also enters and stands on the path behind L, so the stepped part should fail too. The red run's output says on how many seeds it did.

**Test B, the green flow:** `a_line_of_cars_through_a_green_keeps_flowing_while_the_lane_after_moves`.
- **Map:** a small new constant, `GREEN`, made like `NEAR` without its crossing (traffic_tests.rs:3133-3137). Street C crosses street A at one signalled junction, with a lane of about 140 m after it. The cut seeds use `cut_across` within the first 16 m of the lane after.
- **Start tick:** one where F's light stays green for the next 12 s, found the way the crossing test finds its red (:3165-3170).
- **P, in the lane after:** it moves at a drawn 3.5 to 5.0 m/s, at least 0.5 m/s above the queue speed. Its rear is drawn in `[own_F + m, own_F + own_L − m]`: inside mode 1's need, but outside the driver's own room.
- **Seeds:** twelve, `0x2249_B000 + n`.
- **Scene, asserted:**
  - green now and for the next 12 s;
  - L wholly on the path;
  - P's speed and rear in range;
  - nobody else on the map.
- **The decision:** F is let go, `room.is_none_or(|r| r > 3.0)`, as the T-2106 test asserts (:4503-4507).
- **Stepped up to 10 s:** F's front reaches the path, and F is never at rest before it does.
- **Green before and after.** A one-time mutant, mode 1 (`rear < need` whatever the speed), must make it fail.

**Test C, the driver's own room:** `a_road_user_within_the_drivers_own_length_and_gap_after_the_path_holds_it_moving_or_not`.
- **Map and start:** as in test B.
- **P:** moves at least 0.5 m/s above the queue speed, wholly in the lane after, its rear drawn in `[0.3, own_F − 0.3]`.
- **Two plays per seed:** once with the path empty, once with L on it.
- **Seeds:** twelve, `0x2249_C000 + n`.
- **The decision:** F is refused both times, `room.is_some_and(|r| r <= 3.0)`.
- **Green before and after.** A one-time mutant without the own-room clause (`rear < need && o.speed < queue` alone) must make it fail.

**Test D, the check of the check:** `the_long_runs_catch_a_vehicle_standing_on_a_junction_path_and_name_what_holds_it`.
- **How it runs:** on the district, the way `f9` runs (:3248-3254). Vehicles are placed, then each tick is `run.now += 1` and `checks.after` with an empty report; nothing is stepped.
- **The scene:**
  - X stands with its front 1 m past the end of the straight path from `STOP_JUNCTION_OUTER` (:234). It is placed with `around` (:4044-4088). So 3.4 m of its tail is on the path, as in T-2190's case.
  - Y stands 2 m ahead of X's front.
- **With the check on:**
  - X standing, not waiting: no error while it has stood up to 180 ticks (3 s) since it was first seen; an error the tick after. The error names X, the path and Y, with Y's distance and speed.
  - With Y gone: the message says nobody is within 60 m.
  - X waiting (`set_waiting`): no error over 5 s.
  - X moving at 0.01 m/s (`set`, above the rest speed): no error over 5 s.
  - X standing 2.5 s, moving for one tick, then standing again: no error until 3 s after it stood again.
- **With `Checks::new()` as it is:** no error over 5 s.
- **Keeping other checks quiet:** every scene stays under 10 s, so the clear-junction check does not fire.
- **Green before and after the change,** since the check is added before the change. A one-time mutant that never returns the check's error must make it fail.

**The check on real traffic, run red.** With the check in place and `room_after` still as today:
- the large grid must fail each seed at its first stand, with 0x5EED4025's on path 2607;
- the two-hour run on the district must hold.

## 6. The acceptance, amended

Item 1, as written, counts every road user on the path with no condition. That is mode 1, which fails on the district. The builder replaces it with:

> - [ ] The room after a path holds, beyond the driver's own length and gap, each road user on the path ahead of it with its length and gap, wherever a queue (a road user slower than the data's queue speed) or a line the driver may stop at lies within that room; within its own length and gap every road user's rear still counts, moving or not (evidence: a seeded test in driving-simulator/crates/sim-core/src/traffic_tests.rs where two cars follow each other into a queue with room for one: the second waits at its line; it fails without the change; and a test where the lane after moves and the second still enters).

Item 2 says "a few seconds". The builder replaces it with:

> - [ ] A check of the long runs: no vehicle stands at rest with its body on a junction path for more than 3 s unless it waits at its line, and its failure names the vehicle and the road user ahead of it (evidence: the check, a test that it catches such a stand and only such a stand, and the long runs on the district and on the large grid, seed 0x5EED4025 among them).

Item 3 stays as written.

The builder makes the change with `project-tracker/track edit T-2249 --body-file <file> --expected-hash <hash>`, where the hash is the bodyHash from `track show T-2249 --json`. The handoff says the items were amended, and why.

## 7. The runs, in order

**Evidence.** The evidence goes to `.git/claude-handover-2026-12-06/sim-extra/T-2249/build/`. Each file is named with the 16-digit fingerprint of the tree it ran on:
- F0: the tree before any edit;
- F1: with the tests and the check added;
- F2: the final tree.

The page and task edits lie outside the fingerprint. If any code changes after step 3, every later step runs again on the new fingerprint.

**How every command runs:**
- Its output goes to a file, followed by `exit=$?`.
- Every cargo command runs from the repository's root, inside `nix develop`, with `--manifest-path driving-simulator/Cargo.toml`.
- Before each cargo command, `pgrep -fl "cargo|rustc"` must show nothing else running.

**0. Before the first edit.**
- This plan's build verdict is on the work log. If it is not, `track check` warns `review.plan`.
- T-2209 is in review, and no other session is building.
- The battery holds the runs (`pmset -g batt`): on the charger, or above 50 % at the start of each long run, since the three grid runs take about 1.5 hours together.
- The five sums in the header still hold. If not, the builder re-reads what changed before going on.
- Write `manifest-F0.txt`: the sha256 of every file under `crates/`, `data/`, `Cargo.toml` and `Cargo.lock`.
- Add the links with `project-tracker/track set T-2249 links.code=… links.tests=…`:
  - code: `driving-simulator/crates/sim-core/src/traffic.rs`, `driving-simulator/crates/sim-core/src/traffic_data.rs` and `driving-simulator/data/traffic/default.toml`;
  - tests: `driving-simulator/crates/sim-core/src/traffic_tests.rs`.
- Amend items 1 and 2 (section 6).

**1. The befores, on F0.**
- `cargo test --workspace --no-fail-fast` → `suite-F0.txt`. Then a later failure can be told apart as old or new.
- The drives: the first two commands at `project/reviews/T-2151/baseline/README.md:23-24`, then `baseline.py capture` into `drives-F0/` (:25).
- In the release build, using the command in each test's doc comment with `--release` added:
  - `traffic_keeps_its_rules_for_hours` (traffic_tests.rs:714-727) → `hours-F0.txt`;
  - `traffic_keeps_its_rules_on_a_large_grid` (:656-677) → `grid-F0.txt`.

**2. The tests and the check, on F1** (`traffic.rs` untouched).
- Add tests A to D, `GREEN`, the check and their doc comments.
- Run the four tests → `red-F1.txt`. Test A fails on every seed; tests B, C and D pass.
- Run test D's mutant and revert it. Record `traffic_tests.rs`'s sum before and after → `mutant-D-F1.txt`.
- In the release build:
  - the grid with the check → `grid-check-F1.txt`. Each seed fails at its first stand.
  - the two-hour run → `hours-check-F1.txt`. It holds.
- Run `traffic_keeps_its_rules_over_several_seeds` alone; it now has the check. If it fails on today's code, that stand is the defect on the district, and the output is kept as evidence.

**3. The change, on F2.**
- Rewrite `room_after` and its doc comment (section 2).
- Change two comments; no value changes, so `version` stays 3 (`default.toml:4-5`, :41):
  - the comment at `default.toml:67` names the junction too: beyond a crossing, or beyond a junction path with road users on it;
  - the doc comment at `traffic_data.rs:52` says exactly when it applies after a junction.
- Add a "Since T-2249:" paragraph to the file header of `traffic_tests.rs` (:1-30).
- Run tests A to D → `green-F2.txt`. All pass.
- Run test B's mutant and test C's mutant, each once, each then reverted. Record `traffic.rs`'s sum before, during and after → `mutants-F2.txt`. The sum after must equal the change's.
- Run, each to its own file:
  - `cargo fmt --all -- --check` → `fmt-F2.txt`;
  - `cargo clippy --workspace --all-targets -- -D warnings` → `clippy-F2.txt`;
  - `cargo test --workspace --no-fail-fast` → `suite-F2.txt`.

**4. The long runs, on F2, in the release build.**
- Run:
  - the two-hour run → `hours-F2.txt`;
  - the large grid → `grid-F2.txt`;
  - `traffic_keeps_its_rules_over_several_seeds_in_full` (:705-712) → `full-F2.txt`.
- Every check holds, the new one included.
- Compare them seed by seed with F0's outputs: entered, left, the most at once, waiting and the slowest (:617-625).
- Record the wall times.

**5. The drives, on F2.**
- Capture into `drives-F2/` and compare it with `drives-F0/`, file by file.
- For a file that differs, compare the path columns and the fault fields with `baseline.py`'s `read`. Find the first tick where they part.
- Then run `baseline.py compare` and `added-T-2202/added.py compare` (`added-T-2202/README.md:16-17`).
  - Both report the drives their tables lack.
  - A drive that differs from its table but is the same in F0 and F2 changed before T-2249, and the handoff says so.
  - The fresh comparison is the bar.
- Two drives have traffic: `district-contact` (seed 7) and `district-route-traffic-clean` (seed 1, the first clean seed counting up from 1).
  - Both were written by `crates/sim-server/examples/record_district.rs` (each file's line 3).
  - `--check` holds only the faults and the finish (`crates/sim-server/tests/scenarios.rs:1-3`). So the comparison, not the test, is the bar.
- A drive that differs is looked into first: where its path parts, which vehicle decided differently, and why. Only then is it recorded again.
- After any re-recording, every drive runs with `--check` and its path, faults, finish and inputs are captured. The re-recorded drive's inputs are compared with the old ones.
- A difference the change does not explain stops the build as a finding.

**6. The replays and the game, on F2.**
- `crates/sim-core/tests/traffic_replay.rs` runs in the suite. Its ignored one-minute twin (`traffic_replay.rs:196-199`) → `replay-F2.txt`.
- Run the game's headless traffic check from `driving-simulator/`: `./run.sh --headless --log-file "$PWD/local/logs/traffic.log" res://tests/traffic.tscn --quit-after 40000` (`game/tests/traffic.gd:22-23`). Keep its log; it must end with `TRAFFIC OK`.
- That check's B1 wait was measured at 396 s, with a limit of 540 s (`traffic.gd:48-55`). A traffic change can move it.
- `traffic_frames` and `traffic_pictures` need a window and are not run; the handoff says so.

**7. The manifest, on F2.**
- Write `manifest-F2.txt` and diff it with F0's.
- Only T-2249's files may differ: the four files named above, and any drive recorded again.
- If another file changed, say which runs saw it, and run them again.

**8. The pages, and the handoff** (section 8).
- Run the docs lint after each page (`node --import tsx scripts/docs-lint.ts` in `project-tracker/`, inside `nix develop`). `track check` does not run it.
- Run `project-tracker/track docs touch T-2249 tech docs/driving-simulator/sim-traffic/README.md`, and the same for `checks.md`.
- Run `project-tracker/track check`, and watch for `docs.size` on the README (see section 8).
- Write the three-part handoff with `--as claude`: what was done, how it was verified, and what was skipped. It names the evidence files and the fingerprints. It also gives the Codex rounds, and says that the cross-review that approves the task waits for the owner's word.
- Then set `status=review`. The builder never approves or commits.

## 8. The figures that move, and the pages

**Expected figures, if the build repeats the probe.** The pages take the build's own numbers and date, not these.
- **The district's two-hour run:** unchanged, line for line. The slowest are 489 to 630 s, and at most 38 vehicles are on the road at once.
- **The large grid:**
  - the slowest on 0x5EED4025 goes from 873 to 963 s;
  - the slowest across the seeds then range from 963 to 1,392 s;
  - the count stays between 1,963 and 2,004.

**`docs/driving-simulator/sim-traffic/README.md`**

The page is close to its size budget:
- It measures 19,845 characters between its front matter and its Open work, reference paths included.
- The budget is 20,000 characters without the reference paths (`project-tracker/packages/core/src/docshape.ts:39`), and going over it (`docs.size`) is an error.
- The edits below add about 450 characters net.
- If `track check` reports `docs.size`, the room's explanation (the second new paragraph below) moves to `driving.md`, as a section "The room after a junction", with a link to it.

Rule 17 (:64) becomes:

> 17. A driver does not enter a junction without room after it for its length and gap. Where a queue or a line it may have to stop at lies beyond that, the room must also hold each road user already on the path ahead of it. It waits before a pedestrian crossing without room for its length and gap when it can still stop. A world where that would hold a driver for ever is refused when it is loaded. <!-- T-2249 -->

In Limits (:88-89), this sentence: "One rule falls short, the room left after a junction path, as [Known gaps](#known-gaps) says." is replaced by:

> The room after a junction path counts the road users on the driver's own path only. No generated world has two paths from one lane into one lane, where a road user on the other path could take that room.

The room paragraph (:202-206) changes as follows:
- Its first sentence (:202-203) becomes the two paragraphs below.
- Its second sentence ("A junction path met within that room…") is kept in the first new paragraph, with "the room" for "that room".
- Its last two sentences, about the crossing, stay as they are.

> The road after a junction path has room when no road user's rear is within the driver's length and minimum gap, moving or not. Each road user already on the path ahead makes that room longer by its length and minimum gap. In the longer part, only a queue takes room: a road user slower than 3 m/s, the data's `queue_speed_mps`. A junction path met within the room counts only where the driver goes through without stopping: a green light or a road with priority (`through`).
>
> So a driver waits at its line when the car ahead on the path takes the last room before a queue, and a line of cars through a green keeps flowing. The player's car on the path counts with its length along the path and the driver's own gap. Paths into the same lane from other lanes are not counted: they conflict with the driver's, and it never enters while one is occupied.

Two more changes:
- The Known gaps bullet at :270-271 ("A driver checks the room after a junction path without the road users already on the path ahead of it. …") is removed.
- The district's figure at :140-142 ("no vehicle is on the road longer than 630 s") changes only if the build's run moves it.

**`docs/driving-simulator/sim-traffic/checks.md`**

The list "After every step" (:33-43) gains this item:

> - nobody stands at rest with its body on a junction path for more than 3 s, unless it waits at its line.

After the clear-junction paragraphs (:45-59) comes this new paragraph:

> The stand on a junction path counts a vehicle below the rest speed with any part of its box on a path and no wait at a line recorded. Its failure names the vehicle, the path, since when, and the nearest road user ahead with its distance and speed. Only the long runs make this check: other tests stand vehicles on paths on purpose.

The long runs' figures:
- :68-69 takes the build's date and figures for the two-hour run.
- :75-79 takes the build's date, run time in minutes, range of slowest times and range of counts. Its last sentence is removed: "The checks say nothing of the room after a junction path, a known gap of [the traffic's page](README.md#known-gaps)."

"The walking tests" (:101-129) gains four rows:

| Test | What it walks |
|---|---|
| `a_driver_does_not_follow_another_onto_a_path_when_the_queue_after_it_leaves_room_for_one` | [The room after a junction](README.md#lines-and-junctions): twelve seeds, half with the lane after cut within the room. A standing queue leaves room for one car or van, and another crosses the path ahead at 3.5 to 5 m/s. The driver behind waits at its line, the one ahead stands clear, and nobody is left on the path. A creeping queue holds it too. |
| `a_line_of_cars_through_a_green_keeps_flowing_while_the_lane_after_moves` | The room after a junction: twelve seeds at a green. A car is on the path ahead, and the one before it moves in the lane after at 3.5 to 5 m/s, beyond the driver's own length and gap. The driver enters without stopping. |
| `a_road_user_within_the_drivers_own_length_and_gap_after_the_path_holds_it_moving_or_not` | The room after a junction: twelve seeds, with the path empty and with a car on it. A road user faster than the queue speed with its rear within the driver's length and gap holds the driver at its line. |
| `the_long_runs_catch_a_vehicle_standing_on_a_junction_path_and_name_what_holds_it` | The stand on a junction path: caught after 3 s exactly, naming the vehicle, the path and the road user ahead. Not caught while the vehicle waits at its line, moves above the rest speed or has stood less than 3 s, nor while the check is off. |

**Pages read against the change.** The handoff names each one:
- `driving.md` (`fc93afef…`) covers the driver model, who gives way and the standoff. It says nothing about the room.
- `step-cost.md`: its figures are dated measurements and stay so. `junction` is still worked out again only for a winner or a grant holder (:68-70).
- `routes.md`: covers arrivals and routes only.
- `modules.md`: its size table is written by `track build`. `traffic.rs` grows by about 15 lines, well under the 2,500-line trigger.
- `system-model.md`: no rule changes. Rule 6 still speaks of 27 drives; changing that is not this task's job.

## 9. Order with T-2250

- **T-2249 first.** It is built, verified and handed off first. Its befores run on F0, and its afters on F2.
- **T-2250 on F2.** T-2250 is then built on F2, in the same checkout and on the same functions. Its plan 3 is written after this plan, against T-2249's `room_after`.
- **No break for T-2250.** The signature of `room_after` does not change. T-2250's fixtures have empty paths, so their decisions are today's.
- **Shared meaning of "no room".** T-2250 makes a driver held for lack of room ineligible for the standoff's turn. After T-2249, that hold also covers a queue behind the road users on the path, through the same function.
- **The untested combination.** The district with both changes runs first in T-2250's build. It is the one combination the probe did not run.
- **Evidence.** Each task keeps its evidence in its own folder, every file named with its tree's fingerprint. T-2250's befores are T-2249's afters when the fingerprints match (T-2250's plan 2, step 2).

## Cost

- **Time:** each decision at a path adds one lookup of the path in the snapshot's ordered map, and a sum over the road users on it, usually none to three. The walk may also reach further, up to the longer room, where today it stops at the driver's own.
  - `room_after` runs only when the light or sign lets the driver enter (:1554).
  - In `amber_now` it runs once, at the amber's first tick (:1488-1493).
  - Nothing is allocated.
- **Memory:** nothing is added to the state, and nothing is kept between steps.
- **Tests:** the check walks each body's links, which `after` already walks. It searches for the road user ahead only when it fails.
- **Nothing is measured,** so no page claims a change (rule 12).
  - The step's figures stay as measured on 2026-12-07 (`README.md:177-179`).
  - The handoff gives the long runs' wall times, with the command, the machine and the date. They are times of the runs, not of the step.

## Security

- **No client reaches the traffic.** It is simulation state (`README.md:232-238`, system model rule 18). The change adds no message, field, setting, file or input, and reads no personal data.
- **The saved state's layout does not change.**
- **The build id changes,** since `build.rs` hashes every source file of sim-core (`build.rs:36-54`). Snapshots, checkpoints and replays made by the earlier build are refused, with the build message (rule 5). That is the existing guard at work.
- **The recorded drives are input files** that the current build runs (`scenarios.rs:53-70`). Step 5 compares them.
- **The data file changes only in a comment,** not in its values. The data is carried with each recording (`default.toml:3-5`).

## The system model's rules

From `docs/driving-simulator/system-model.md`:
- **Rule 3** (:89-98): no new state, no `HashMap`, no float function.
- **Rule 5** (:109-123): the build id changes, and earlier recordings are refused.
- **Rule 6** (:124-130): the drives are compared before and after, and any difference is explained before a drive is recorded again.
- **Rule 8** (:142-152): no new number. `queue_speed_mps` keeps its grade C, and only its comment changes.
- **Rule 12** (:173-177): no speed claim.
- **Rule 13** (:184-192): tests A to C play cut lanes, and the walk measures along the route, as before.
- **Rule 20** (:241-246): the sum reads the step's snapshot, in its fixed order.
- **Rule 21** (:247-249): addition and comparison only.
- **Rule 22** (:250-256): nothing new decides priority.
- **Rule 23** (:257-261): no driver number in code. The 3 s is a test's threshold.
- **Rule 25** (:267-272): the class is "the room after a stretch a driver must not stand on leaves out the road users already on it ahead of the driver".
  - The junction path is the class's first case found and measured.
  - Rule 17, as rewritten, is the class's rule at junctions, and test A walks it by seed.
  - The crossing is named under "What it does not do".

## What it does not do

- **A driver already on its path does not decide again.** `next_path` returns nothing while the front is on a path (traffic.rs:1736-1738).
- **Two paths from one lane into one lane are not counted** (section 3).
- **The crossing's room keeps its current rule.**
  - `free_beyond` counts a road user on the crossing ahead only while it is slower than the queue speed (:1828-1832). Beyond the crossing it needs only the driver's own length and gap. So two drivers can still take room for one beyond a crossing.
  - The class is the same. But nobody walks the crossings yet (T-2109's Known gap), and no case has been seen, so this task does not change it.
  - The handoff proposes the task: "A driver goes over a pedestrian crossing only if the road after it has room behind those already on the crossing". Filing it waits for the owner.
- **A road user faster than the queue speed that is about to stop is not yet a queue.** The window is about a second. The probe found no stand from it, and the new check guards against it.
- **A committed amber still skips the room check** (:1554).
- **No other file changes:** no data value, data version, protocol, saved-state layout or game file.
- **The check is narrow.** It exempts a vehicle that waits at its line, and runs only in the long runs.
- **The set-up check (T-2106) is unchanged.** With the path empty, the room is today's.

## Risks

- **The queue speed.** Only 3.0 m/s was probed, so how the result depends on it is unmeasured. The measured queues moved at 0 to 1.9 m/s, and the district's flow at about 4.5 m/s.
- **The grid's slowest vehicle on 0x5EED4025** goes from 873 to 963 s, against the grid's limit of 1,800 s (traffic_tests.rs:652). Where that vehicle waits was not traced, and the handoff says so.
- **Seeds 4001 to 4003 of the normal run** were not probed with the check. If the check fails there after the change, that is a finding to look into. N is not raised to make it pass.
- **Another map could trip the check.** There, a light could turn red after a driver entered a path with a short lane after it, standing the driver on the path behind a queue. No generated map in the long runs has such a lane. `CLOSE` (:3068-3073) is a test map that runs without the check.
- **The drives with traffic may change,** since the player's car on a path now counts. Step 5 explains any difference before anything is recorded again.
- **The district has not run with mode 5 and T-2250 together** (section 9).
- **The README is near its size budget** (section 8).
- **A driver held at its line for lack of room can win the standoff's turn,** and hold it until T-2250 lands. Today the same driver would stand on the path instead, holding every conflicting path. The probe saw no failure from it.
- **T-2209 is in the same checkout.** The manifest diff (step 7) shows whether anything else changed during the build.
