# Plan: T-2250, the standoff's turn goes only to a driver who can use it (plan 3)

**Level: key** (D-0160). T-2250 has no area, and neither has its parent T-2085 (`project/tasks/T-2250.md:11`, `project/tasks/T-2085.md:11`). An area without a mark counts as key, and lowering a level is the owner's word (`project/decisions/D-0160.md:130-133`). At key, Fable 5.2 at max writes the plan, Codex at max reviews the plan and each round of the change, and Opus 5.5 at max builds (`D-0160.md:123-128`).

- **Planner:** Claude Opus 5.5 at max effort, in place of Fable 5.2 at max. Fable's usage limit holds until 2026-12-14 08:00Z.
  - The owner allowed this on 2026-12-12, about 10:15Z, in the sim-extra session's chat.
  - This plan's brief gives the question (`.git/claude-handover-2026-12-06/sim-extra/T-2250/opus-brief-3.md`): "May Claude Opus 5.5 at max effort write the plans for the simulator's key tasks while Fable is at its limit, with Codex at max reviewing them?"
  - The answer, on the task's work log (`project/work/T-2250.md:21`): "For this and nested sessions yes, opus 5.5 max may do it".
  - That answers round 2's only deciding objection (`project/reviews/T-2250/plan-2.answer.json`, its one disagreement).
- **Reviewer:** Codex at max reviews this plan and each round of the change (`D-0160.md:125-128`). If Codex's limit is reached, the build goes on and the task is marked not reviewed. That is the owner's word of 2026-12-11 (`.git/claude-handover-2026-12-06/sim-extra/STATE.md:871`).
- **Builder:** Claude Opus 5.5 at max.
- **Approvals:** in the same exchange the owner said: "For now, Implement everything is clear, I'll ask you to run cross-review later." (`project/work/T-2250.md:21`). Its next sentence stands on T-2249's work log (`project/work/T-2249.md:21`): "The simulator game is not mission-critical, so we can fix it later."
  - So the build starts on this plan's build verdict, once T-2249 is handed off. It does not wait for the approval of T-2209 or T-2249.
  - The build ends with the task in review, after its Codex rounds. The cross-review that approves it runs when the owner asks for it.

**What was read.** I read the main checkout on 2026-12-12, from 11:26Z to about 12:30Z, and changed nothing. I ran only read-only commands; no cargo, build or test.

- Paths that start with `crates/`, `data/` or `game/` are under `driving-simulator/`.
- The whole `driving-simulator/` folder is an uncommitted addition: HEAD is `cb0556190` of 2026-12-06, and T-2249's plan review found the folder absent from it. So no commit names these files.
- The tree's fingerprint was `01bc0d153b544847`, over 170 files, at 11:26Z and again at 11:50Z. T-2249's plan read the same at 10:57Z. The command is at `project/reviews/T-2151/baseline/README.md:16`, run in `driving-simulator/`: `find crates data Cargo.toml Cargo.lock -type f | LC_ALL=C sort | xargs shasum -a 256 | shasum -a 256`, first 16 digits.
- At 12:19Z it was `2cb391fd35cc7ff7`: T-2237's build had changed five files under `crates/district-gen/src/` (`extras.rs`, `junctions.rs`, `lanes.rs`, `lib.rs`, `tests.rs`). The sums below were the same when checked again, the code's at 12:19Z and the pages' at 12:27Z. The generator's lines cited here are as read at 12:20Z, while T-2237 still edits them.

| File | sha256 |
|---|---|
| `crates/sim-core/src/traffic.rs` (2,209 lines) | `c6c15f7e53a5ed2c38ef096c04b32e0423f39e2b253a9ae7964d298752b61c20` |
| `crates/sim-core/src/traffic_tests.rs` (4,811 lines) | `7729fe16f7e82a5e18aa6431b296a3407b351a45bdc0d3af14416e3ac8956588` |
| `crates/sim-core/build.rs` | `9712426fc0e0465dd19e059b72ca289bfdbd56739ff0ec5b66d311972960701c` |
| `docs/driving-simulator/sim-traffic/README.md` | `6371f6929272341bc53f6fd644bbe735ea88d187623d5507801f763e848edbd6` |
| `docs/driving-simulator/sim-traffic/checks.md` | `ae7dd6b21b1377605e803e827aa07436d0253167f985660f7b9474b224480067` |
| `docs/driving-simulator/sim-traffic/driving.md` | `fc93afeff23b0e2886c6fbe44b0f516ad15c0afce0bafaf533eeca74a61a153c` |
| `docs/driving-simulator/system-model.md` | `e72f5d7373e0dd4aa5c37036dbb59a93e5623d31e766f017cefd6bfcb57f1915` |

These are the files as this plan read them. T-2249 changes the first two and the three traffic pages before this build starts. So every line cited below is from this read, and the builder re-reads each one, by its function's name, before the first edit (step 0).

**T-2249.** Its plan 2 is `.git/claude-handover-2026-12-06/sim-extra/T-2249/plan-2.md`, the same text as `project/reviews/T-2249/plan-1.md`. Codex at max answered it with build, confidence high, no disagreement (`project/reviews/T-2249/plan-1.answer.json`), logged at 11:34Z on `project/work/T-2249.md`. Its builder started at 11:36Z. Its change is mode 5: the room after a path counts the road users already on the path, but only against a queue.

**The probe.** It ran in a throwaway copy, not the checkout, and none of its numbers is a measurement for a page (`.git/claude-handover-2026-12-06/sim-extra/T-2249/probe-findings.md:3-7`). Each file is cited with the first 16 digits of its sha256:
- `probe-findings.md` (`50a90fd9a9f00083`) and `probe.diff` (`f9d545ed8798f7e2`). Lines 1-40 of the diff are this task's prototype, switched on by an environment variable. Its code is that of section 2's items 1 to 3, line for line.
- With the prototype, the district's two-hour run ran in modes 0, 4 and 1; mode 1 failed as it fails alone. The large grid ran in mode 5 only.
  - District, mode 0 with the prototype: all five seeds held; the slowest were 480, 630, 572, 592 and 580 s, against 489, 630, 572, 592 and 580 s without it (`probe-out/out-hours-2250only.txt`, `29b06ef1510ecd5f`). Mode 4 with it gave the same (`out-hours-mode4-2250.txt`, `f619c4f62b2cfc69`).
  - Grid, mode 5 with the prototype: all five seeds held, with no stand on a path over 1 s. The slowest were 1,226, 1,392, 1,042, 1,332 and 964 s, against 1,226, 1,392, 1,080, 1,330 and 963 s for mode 5 alone (`out-grid-all-mode5-2250.txt`, `97a7b98ba5a5f13f`).
  - **The district with mode 5 and the prototype did not run.** What it gives is an expectation, not a result. The build runs it first (step 3).
- An earlier prototype (`project/work/T-2229.md:19`, relayed at `project/work/T-2250.md:6`) left out only the drivers held for lack of room, at 240 arrivals an hour. It did not save that rate: three seeds stopped at the same ticks, two later. The district now ships 180 an hour (`data/traffic/default.toml:77`).

## Changes since round 2

Round 2 (`project/reviews/T-2250/plan-2.answer.json`) answered revise, with high confidence. It judged sound the design, the four direct tests and the seeded acceptance test. I kept the design only after checking each claim of plan 2 against the code myself (section 2). Each of round 2's points is answered here.

**The deciding objection.** The planner substitution is now covered by the owner's word (the header).

**The three claims marked false.**
- "The revised plan follows key-level planning and claims no exception." The header now names the exception and quotes the owner's word with its date.
- "The preceding scratch probe eliminated three stopped-on-path cases for grid seed 0x5EED4025." Round 2 found it unverified, not disproved. `probe-findings.md` now records it, in its table for that grid seed: three stands over 1 s in mode 0, none in mode 5. They are T-2249's change at work, not this task's, and this plan draws nothing from them.
- "The proposed detailed documentation exactly describes the new eligibility field." The drivers page's new text (section 5) now says that an amber's commitment counts as room. It also says that the wait is kept while the driver creeps on still held, not that the stand is unbroken.

**The missing points.**
- **The regression bar.** The historical tables lack seven of today's 38 drives: the four `manual-*` drives and the three `district-lane-change-*` drives. So the bar is the fresh comparison of this task's befores and afters: path, faults and finish. Step 5 says how a difference from an old table is classified.
- **After any re-recording,** every drive runs again with `--check`, and its path, faults, finish and inputs are captured. The inputs are compared with copies taken before any edit (steps 0 and 5).
- **The links and the verdict.** Step 0 sets `links.code` and `links.tests` to the known files. The build verdict must be on the work log before the first edit.

**The four risks round 2 named.**
- **The fixtures have not run.** Each new test asserts its scene before it steps, with messages that start "scene:". The red run counts only when no failure starts "scene:" (step 2).
- **T-2249 changes the same functions first.** The builder re-reads T-2249's final change and every line cited here before the first edit. Every evidence file carries its tree's fingerprint, and the manifest is taken before and after every long run.
- **A kept grant, or a winner held by a road user it may not pass, can still stall a junction.** This is investigated, never loosened and never folded into this task (Risks).
- **Re-recording can hide a regression.** A difference is explained on the original inputs first (step 5).

**What I changed from plan 2 by my own reading.**
- **No new cycle search.** `t_cycle` (`crates/sim-core/src/traffic_tests.rs:2810-2850`) already returns three paths from three lanes. On the district's uncontrolled T-junction the cycle's three exits differ, by my reading of the topology (`.git/claude-handover-2026-12-06/sim-extra/T-2104/probe-topology.txt`) and of the generator's conflict rule (`crates/district-gen/src/junctions.rs:160-167`). The test asserts it rather than relying on that reading.
- **Rule 16 keeps its length.** Its new text has exactly the old one's 152 characters, since the README is near its size budget and T-2249 adds to it first.
- **Times are ticks.** T-2249's review asked for its 3 s boundary to be counted in ticks, since `DT` is an f32 widened to f64. The same holds for the 4 s here.
- **Two one-time mutants,** as in T-2249's plan, show that each test holds its own condition.
- **The game's district check runs too,** beside its traffic check.
- **The test-only `explain` prints the new field,** so that a long-run failure shows at once whether a vehicle could take the turn.

## 1. What is wrong

The standoff rule picks one winner at each junction (`crates/sim-core/src/traffic.rs:1332-1351`). The candidates are the vehicles with a recorded wait that the rules do not let go, standing at rest within 3 m of their line, whose wait began at least 4 s before. The winner is the first to have stopped, then the lower identity.

`Snapshot::decision` (:1359-1373) decides the winner again with the standoff exemption, and also any vehicle with a grant for its path. With it, `clear_to_enter` lets the winner pass road users that the rules hold, and the player's car standing at its line (:1904-1945).

The winner is chosen whatever holds it (:1336-1345). But `junction` asks the light or the sign, and the room, before it asks `clear_to_enter`: `let mut may = enter && (committed || room_after(…));` (:1554). The exemption acts only inside `if may` (:1555-1561). So a winner held by its red or amber, by a stop it has not made, or for lack of room gets nothing from the turn. It keeps it, and nobody else at that junction goes by the rule until the winner can go.

The case seen: T-2104's probe at junction 9, seed 0x5eed4014 (`.git/claude-handover-2026-12-06/sim-extra/T-2104/probe-junction9.txt`).
- At minute 15 the winner, 0x35, had no room after its path, while 0x100000026 waited at its stop line with room.
- At minute 17 the same was true of 0x1a and 0x10000002d.
- No check failed (`project/work/T-2104.md:12`). Two cases make a class (system model rule 25).

## 2. The change

All in `crates/sim-core/src/traffic.rs`; about 12 lines with comments.

1. **`AtJunction`** (:1499-1510) gains a field after `junction`:
   ```rust
   /// Only other road users hold the driver: its light or stop sign lets it enter, the road after its path has
   /// room or an amber has committed it, and `clear_to_enter` says no. The standoff's turn goes only to such a
   /// driver (`Snapshot::of`), which reads it from the first phase, without the standoff rule. Decided again
   /// under that rule, a driver it clears has this false; nothing reads it there.
   others_only: bool,
   ```
2. **`junction`** (:1553-1561): `let mut others_only = false;` before `if may {`, and `others_only = !clear;` right after `may = clear;`. The struct literal (:1570-1578) gains `others_only,`.
3. **The winner loop** in `Snapshot::of` (:1335-1351): right after the `let … else` (:1336-1338),
   ```rust
   if !ahead[i].is_some_and(|at| at.others_only) {
       continue;
   }
   ```
4. **Two comments** change to "of those that only other road users hold": the comment above the loop (:1332-1333) and the doc of `clear_to_enter` (:1872-1876). The doc's "the first to have stopped of those the rules hold at their lines" is no longer true.
5. **`explain`** (:2109-2134, test-only) adds `others only {:?}` after `junction may`, from the first phase: `old.ahead[i].map(|at| at.others_only)`. No test reads that text: a search for its phrases in `crates/` and `game/` finds only `explain` itself.

**When the field is true.** All three must hold:
- the light or the sign lets the driver enter (`enter`, :1533-1552): a green, an amber that committed it, a stop made, or no control;
- there is room after the path, or an amber committed it (:1554);
- `clear_to_enter` says no.

In the first phase (`Snapshot::of`, :1328-1330) `standoff` is false, so that answer is the rules' alone. The winner loop reads only that value.

**What I checked, each by my own reading:**
- **A driver held by its light, its sign or the room could not use the turn.** A free driver needs none, and one with no junction ahead is no candidate. A held driver's second decision goes through the same `enter && (committed || room_after(…))` (:1554), and the exemption acts only inside `clear_to_enter`. So at any one step the new rule only drops candidates that the turn could not move. When today's winner has the field, it is still the winner: it was the earliest of a larger set. This holds step by step; it does not prove that every junction clears.
- **The field implies not free,** so the `free[i]` test in the `let … else` (:1336) stays and costs nothing.
- **Grants are untouched.** `granted` is set only by `by_standoff` (:1558-1560) and kept until the vehicle is on its path (:368-370).
- **`decisions_as_afresh`** (`traffic_tests.rs:3416-3442`) compares whole `AtJunction` values, `old.decision(i, …)` against `junction(i, …, true)`. For a vehicle the standoff rule does not cover, `exempt` is false (:1904-1905), so `clear_to_enter` answers as without the rule, and both values agree, field included. For a covered vehicle both sides call `junction(…, true)`. It needs no change.
- **The state's layout does not change.** `AtJunction` derives only `Clone, Copy, Debug, PartialEq` (:1501), is built only in `junction`, and is not part of the state.
- **At junctions with signals the change moves nobody.**
  - Every path at such a junction is a signal path (`junctions.rs:128-136`), and `waits_for` is false between two signal paths (traffic.rs:1854-1863).
  - A driver at its green waits only for an occupied or reserved path, which the exemption never passes (:1907-1913).
  - So the turn never moved anyone there, and no grant is given there (:1921, :1940); only who is named winner changes. The change acts at junctions without lights, and at stop and give-way signs.
  - The large grid has lights only where every third side street crosses another; its other junctions are stop and give-way (`measured_grid`, traffic_tests.rs:4527-4575). So its figures can move, as the probe's did.
- **`free_beyond`, `room_after` and `amber_now` are not touched.** After T-2249, "no room" also covers a queue behind the road users on the path, through the same function, with the same signature (T-2249's plan, section 9).

## 3. The tests

All four go into `traffic_tests.rs`, in a new `mod standoff_turn` with the doc "T-2250: the standoff's turn goes only to a driver who can use it". It uses `t_cycle` and `place_at_line` from `round2` (:2810-2864), which become `pub(super)`.

The tests read only what exists before the change: `Snapshot::of` and its `winner`, `free`, `on` and `player`, `room_after`, `positions()` and the `granted` helper (traffic.rs:2199-2204). They never read `others_only`. So they compile on F1, with `traffic.rs` untouched.

**Rules for all four:**
- **Ticks, not seconds.** `Run::step` adds one to `now` before it steps (traffic_tests.rs:107-120). The candidate test is `((now - since) as f64 * DT) < standoff_s` (traffic.rs:1343). `DT` is the f32 1/60 widened to f64 (traffic.rs:48, `crates/sim-core/src/lib.rs:64-66`). So 239 ticks give 3.9833 s and 240 give 4.0000002 s: a vehicle is a candidate from exactly 240 ticks after its stop. Draws and assertions are in whole ticks.
- **The scene first.** Every scene assertion panics at once, with a message that starts "scene:". A behaviour failure says what moved, and at which tick.
- **No arrivals.** Each test uses `quiet()` (traffic_tests.rs:48-55), so only the placed vehicles drive.

### Test A, the acceptance test

`the_standoffs_turn_passes_a_driver_without_room_to_the_next_to_have_stopped`

- **The place.** The district, and the cycle `t_cycle(&map)` at its uncontrolled T-junction: three paths from three lanes, each giving way to the next. Three cars, identities 1 to 3, are placed by `place_at_line` 2 m before their lines, at rest.
- **The roles.** X stopped first and has no room. N stopped next, and L last. Each seed runs all six ways of giving the roles to the three paths. The seeds are 0x5EED_2250, 0x5EED_2251 and 0x5EED_2252, drawn with `Seeded` (:220-232): 18 cases.
- **The stops,** in ticks before t1, the first tick stepped (`run.now` starts at 10,000):
  - X stopped 180 to 239 ticks before, so its 240th tick comes in the first second;
  - N stopped at least 30 ticks after X and at least 90 ticks before t1;
  - L stopped at least 30 ticks after N, at t1 at the latest.
  - Each is set with `set_waiting(identity, Some(t1 - age))`.
- **The player's car** stands in X's exit lane, facing along it: `standing(centre, heading)` (:152-159), which is at rest and matched to no lane. Its rear is a drawn 1.0 to 5.5 m into the lane.
  - X needs 6.4 m: kind 0's length, 4.4 m (`data/traffic/default.toml:101`), and the placed driver's minimum gap, 2.0 m (traffic.rs:2015-2055).
  - With T-2249's change the need is the same, since X's path is empty.
- **The scene,** asserted on `Snapshot::of(&run.traffic.cars, &ctx, t1)` before the first step:
  - the three paths' exits differ;
  - the footprint's middle and corners lie outside every junction (`junction_at`), and the snapshot puts the player on X's exit lane and on no other link;
  - each car stands at rest within 3 m of its line, and none is free;
  - `room_after` is false for X and true for N and L, called as `junction` calls it (:1554).
- **Each tick,** for 30 s (1,800 ticks), the player still standing:
  - X's front stays on its lane;
  - no two of them are on conflicting paths, checked against the junction's conflicts as `never_two_road_users_on_conflicting_paths_at_once` checks them (traffic_tests.rs:3306-3414).
- **At the end:** the first of them on a path is N, at a tick at least 240 after its stop. L reaches its path too.
- **Failures are collected** over the 18 cases, then reported in one panic, each with its seed, its roles and the ticks.
- **Expected on F1:** it fails in all 18 cases. X becomes a candidate first and stays the earliest, so it is the winner; it cannot go, so nobody enters.
- **Expected on F2:** it passes. N wins at its 240th tick and passes the two held drivers. L follows once N's path is clear, by the turn or freely.
- These are predictions from reading; steps 2 and 3 show them.

### Test B, the signal

`the_standoffs_turn_never_goes_to_a_driver_held_by_its_signal`

- **The place.** The lane that ends at `LIGHTS_OUTER` (:235) and its straight path, as `round2`'s f4 finds them (:3004-3028). One car 2 m before its line, at rest.
- **Two snapshots,** at a red tick and at an amber tick of the path's group, found with `run.road.light` as f4 finds its red, but searched from tick 10,000. Each time the car's wait is set 300 ticks before the snapshot's tick, so no tick goes below zero.
- **The scene:** the light is red (or amber), and the car stands at rest within 3 m and is not free. A car at rest never commits to an amber: committing needs `d_line <= car.v * amber_s` (traffic.rs:1492), false at speed 0.
- **It asserts** that the junction has no winner. Expected red on F1, where the car is the winner today, and green on F2.

### Test C, the stop sign

`the_standoffs_turn_goes_to_a_driver_at_a_stop_sign_once_its_stop_is_made`

- **The place:** `round2`'s f5 scene (traffic_tests.rs:3030-3064). The minor road's stop path crosses the main road's straight path. The car is 2 m before its line at rest. `run.now` is 10,000, the snapshot is taken at tick 10,001, and the car's wait is set 300 ticks before that. The player's car stands on the main road, its front 0.95 m before its line, matched to its lane (`player_at`).
- **The scene:** the snapshot's player has an approach at that junction, on a path conflicting with the car's, at rest within 3 m; the car is not free.
- **Stop not made,** `set(1, 0.0, Some(0))`: the junction has no winner. Expected red on F1 and green on F2.
- **Stop made,** `set(1, 0.0, Some(600))`: the car is the junction's winner. Expected green on both; it is the positive case.

### Test D, all held so

`where_every_waiting_driver_is_held_by_its_own_line_or_room_nobody_takes_the_turn`

- **The place:** at `t_cycle`'s junction, two uncontrolled paths from different lanes into one lane, which conflict (`junctions.rs:167`). Two cars 2 m before their lines at rest. `run.now` is 10,000, and their waits are set 300 and 290 ticks before tick 10,001, the snapshot's and the first stepped. The player's car stands in the shared lane, its rear 3.0 m in.
- **The scene,** as test A's: the footprint outside every junction and on the shared lane only; neither car free; `room_after` false for both.
- **It asserts** that the junction has no winner: red on F1, green on F2.
- **Then, for 10 s,** each tick: no grant, and both fronts on their lanes. Expected green on both, since neither can go either way.

### The mutants

Each runs once on F2 and is then reverted, `traffic.rs`'s sum recorded before, during and after:
- **M-room:** `junction` also sets the field where `enter` holds but there is no room. Tests A and D must fail.
- **M-line:** `junction` also sets it where there is room but `enter` is false. Test B, and test C with its stop not made, must fail.

### Existing tests that read the standoff

I read each and expect it unchanged; the suite runs them all.
- `round1`'s f5 (:2545-2626): three cars with room, so the same winner.
- `round2`'s f1 (:2866-2888) and f5: room for both, and a stop made by standing.
- `never_two_road_users_on_conflicting_paths_at_once` (:3306-3414): no player, and room lacking only for a moment where two paths join one lane. Everyone must still enter within a minute; a failure would be a finding.
- T-2191's test (:3444-3525): its `covered > 0` counts only its cycle, where every car has room.

### The acceptance, as written

Both items of `project/tasks/T-2250.md` stand unchanged.
- **Item 1** is test A: the first to stop has no room and a later one has; the later one enters once its 4 s are up. It must fail without the change (step 2) and pass with it (step 3).
- **Item 2** is steps 3 and 4: the district's five two-hour seeds and the grid's five. Step 5 records the drives with traffic again only where they change, and section 5 puts the figures on the traffic's pages.

## 4. The runs, in order

**Evidence** goes to `.git/claude-handover-2026-12-06/sim-extra/T-2250/build/`. Each file is named with the 16-digit fingerprint of the tree it ran on:
- F0: the tree before this task's first edit, after T-2249's handoff;
- F1: with the four tests added, `traffic.rs` untouched;
- F2: the final tree.

The page and task edits lie outside the fingerprint. If code changes after step 3, for a Codex round's fix, every later step runs again on the new fingerprint.

**How every command runs:**
- Its output goes to a file, followed by `echo exit=$?`; the exit code is read, never a pipe's.
- Every cargo command runs from the repository's root, inside `nix develop`, with `--manifest-path driving-simulator/Cargo.toml`.
- Before each cargo command, `pgrep -fl "cargo|rustc"` shows nothing else. If another build runs, the builder waits and never kills it.
- Before and after each long run, the manifest is taken: the sha256 of every file under `crates/` and `data/`, `Cargo.toml` and `Cargo.lock`. A file outside this task's that changed during a run makes the run void, and it runs again.

**0. Before the first edit.**
- T-2249 is handed off: its status is review and its handoff is on its work log. T-2209 is in review.
- The session that started the builder has said the tree is quiet: no other build edits `crates/` or `data/` until step 7.
- This plan's build verdict is on T-2250's work log; otherwise `track check` warns `review.plan`.
- The battery holds the runs (`pmset -g batt`): on the charger, or above 50 % at the start of each long run. The large grid takes about 35 minutes.
- The builder re-reads T-2249's final change: `room_after` and its doc, the long-run check in `Checks` and `long_run_on`, and its tests. Then every line this plan cites, by its function's name, since the numbers will have moved.
- Write `manifest-F0.txt` and take F0.
- **The befores.** If F0 is the fingerprint in the names of T-2249's final afters, those are this task's befores. List them with their sums in `befores-F0.txt`: the suite, the two-hour run, the grid, the full run, the drives, the replay twin and the game's log. Otherwise step 1 runs them.
- **The inputs.** Copy `data/scenarios/` whole into `build/scenarios-before/`, with a list of sums. `baseline.py capture` keeps no inputs, and these files are not in git's HEAD: T-2249's plan review found both and asked for this copy.
- **The links:** `project-tracker/track set T-2250 links.code=driving-simulator/crates/sim-core/src/traffic.rs links.tests=driving-simulator/crates/sim-core/src/traffic_tests.rs`.

**1. The befores, on F0, unless step 0 reused T-2249's.**
- `cargo test --workspace --no-fail-fast` → `suite-F0.txt`.
- The drives: the two commands at `project/reviews/T-2151/baseline/README.md:23-24`, then `baseline.py capture` into `drives-F0/` (:25).
- In the release build, with the command in each test's doc comment and `--release` added:
  - `traffic_keeps_its_rules_for_hours` (traffic_tests.rs:714-727) → `hours-F0.txt`;
  - `traffic_keeps_its_rules_on_a_large_grid` (:656-677) → `grid-F0.txt`;
  - `traffic_keeps_its_rules_over_several_seeds_in_full` (:705-712) → `full-F0.txt`.
- The game's headless traffic check (step 6's command) → `game-traffic-F0.log`.

**2. The tests, on F1.**
- Add tests A to D, make `t_cycle` and `place_at_line` `pub(super)`, and add a "Since T-2250:" paragraph to the file's header (traffic_tests.rs:1-30), in its style.
- Run the four (`-p sim-core --lib standoff_turn`) → `red-F1.txt`. Expected: A fails in all 18 cases, B at both ticks, C with its stop not made, and D at its snapshot.
- **No failure may start "scene:".** If one does, the scene is wrong. The builder fixes the scene, narrowing a draw's range and saying so in the doc comment, never the assertion, and runs it again.
- `traffic.rs`'s sum is still F0's.

**3. The change, on F2.**
- Make section 2's edits.
- **First, the combination that never ran:** the district's two-hour run in the release build → `hours-F2.txt`. Every check must hold, T-2249's stand on a path included. If one fails, the build stops there (Risks).
- The four tests → `green-F2.txt`. All pass.
- M-room and M-line → `mutants-F2.txt`, with `traffic.rs`'s sum before, during and after. The sum after must be the change's.
- Then, each to its own file: `cargo fmt --all -- --check` → `fmt-F2.txt`; `cargo clippy --workspace --all-targets -- -D warnings` → `clippy-F2.txt`; `cargo test --workspace --no-fail-fast` → `suite-F2.txt`.
- A test of the suite that passed in `suite-F0.txt` and fails now is a finding, explained before anything else moves.

**4. The long runs, on F2, in the release build.**
- The large grid → `grid-F2.txt`, and the full run → `full-F2.txt`. Every check holds on every seed.
- Compare all three runs seed by seed with the befores: entered, left, the most at once, waiting and the slowest (the line printed at traffic_tests.rs:617-625).
- Record the wall times, with the machine.
- If the build repeats the probe, the grid's slowest are 1,226, 1,392, 1,042, 1,332 and 964 s. The pages take the build's own numbers, not these.

**5. The drives, on F2.**
- Capture into `drives-F2/` and compare it with the befores, drive by drive, with `baseline.py`'s `read`: the path's six columns, the faults and the finish.
- **The state hash is not the bar.** It hashes the snapshot, whose header carries the build id (`crates/sim-core/src/lib.rs:572-574`, `crates/sim-core/src/snapshot.rs:82-92`), and the build id changes with any source of sim-core (`build.rs:37-66`). So it differs on every drive.
- **How a difference is classified:**
  - the same before and after, but not as in its table: it changed before this task, and the handoff lists it;
  - in neither table (the seven): the fresh comparison is its only bar;
  - different before and after: only the two drives with traffic may be, `district-contact` (traffic seed 7) and `district-route-traffic-clean` (seed 1). Any other is a finding that stops the build, the manifest checked first.
- Run `baseline.py compare` and `added-T-2202/added.py compare` and keep their outputs. Their exit codes are not the bar: both report the drives their tables lack.
- **A drive with traffic that differs is explained first, on its original inputs.** Until a drive is recorded again, its file in `data/scenarios/` is still the original, so `drives-F2/` is already the run on the original inputs. (The copy in `scenarios-before/` cannot be played where it lies, since a scenario names its vehicle, data and start by paths relative to itself; it serves the diff after.)
- Find the first tick where the path or the faults part, from the two captures. Then find which vehicle decided otherwise, and why: a throwaway probe outside the checkout may play the drive to that tick and print `explain` for the vehicles near the car. The contact drive's driver ignores the traffic (`crates/sim-server/examples/record_district.rs:11-13`), so a change there comes from the traffic alone.
- **Only then is it recorded again:** `cargo run -p sim-server --example record_district contact` or `… route-traffic-clean`, from `driving-simulator/`, inside `nix develop` (record_district.rs:7-9).
  - The clean drive takes the first traffic seed from 1 up with which it drives clean (:16-18, `TRAFFIC_SEEDS` at :52). A new seed is reported.
  - If the recorder refuses a drive, or the contact no longer happens at the queue, that is a finding. No drive is edited by hand.
- **After any re-recording** the tree has a new fingerprint. Run `cargo test -p sim-server --test scenarios` (every drive with `--check`, `crates/sim-server/tests/scenarios.rs:53-71`), and capture all drives again into `drives-F2b/`. Diff each re-recorded file with its copy in `scenarios-before/`: the inputs, the seed and the faults.

**6. The replays and the game, on F2.**
- The replay test runs in the suite; its ignored one-minute twin (`crates/sim-core/tests/traffic_replay.rs:195-199`) → `replay-F2.txt`.
- From `driving-simulator/`: `./run.sh --headless --log-file "$PWD/local/logs/traffic.log" res://tests/traffic.tscn --quit-after 40000` (`game/tests/traffic.gd:22-23`) → `game-traffic-F2.log`. It must end with `TRAFFIC OK`. Its B1 wait was 396 s against a limit of 540 s (`traffic.gd:48-55`); the new figure goes beside it.
- `./run.sh --headless --log-file "$PWD/local/logs/district.log" res://tests/district.tscn --quit-after 6000` → `game-district-F2.log`.
- `traffic_frames` and `traffic_pictures` need a window and are not run; the handoff says so.

**7. The manifest, on F2.** Write `manifest-F2.txt` and diff it with F0's. Only `traffic.rs`, `traffic_tests.rs` and a drive recorded again may differ. If another file changed, say which runs saw it, and run them again.

**8. The pages, then the handoff.**
- Section 5's edits. Run the docs lint after each page (`node --import tsx scripts/docs-lint.ts` in `project-tracker/`, inside `nix develop`); `track check` does not run it.
- `project-tracker/track docs touch T-2250 tech docs/driving-simulator/sim-traffic/README.md`, and the same for `driving.md` and `checks.md`.
- `project-tracker/track check`: no `docs.size`, no `docs.rule.*` on the README.
- The handoff waits for the Codex rounds. Then the builder writes it with `--as claude`, in three parts: what was done, how it was verified, what was skipped. It names the evidence files and the fingerprints, gives the Codex rounds, and says that the cross-review that approves the task waits for the owner's word.
- Then `status=review`. The builder never approves or commits.

## 5. The pages

**`docs/driving-simulator/sim-traffic/README.md`.** Rule 16 (:63) becomes, at exactly the old length of 152 characters:

> 16. Drivers held at their lines only by other road users go one at a time after 4 s: the first to have stopped, then the lower identity. <!-- T-2250 -->

- **The tag** becomes T-2250. A rule's comment names the one task that built the rule as written (`project-tracker/packages/core/src/docsync.ts:995`), and its label follows that task's state (`docmap.ts:350-359`). T-2249 does the same with rule 17.
- **Read and kept:** rule 20 (:70) and "leaves a standoff by who stopped first" (:184) stay true.
- **The district's figure** (:140-142, "630 s of the 900") changes only if the build's two-hour run moves it.
- Nothing else is added to the README.

**`docs/driving-simulator/sim-traffic/driving.md`.** "The standoff" (:67-76) becomes these six paragraphs. If T-2249 moved its room text into this page, the second paragraph links to that section for the room.

> A step decides who enters in two phases. First it finds the vehicles that the rules alone let enter now (`Snapshot::free`). For each vehicle they hold, it also notes whether only other road users hold it (`AtJunction::others_only`).
>
> Only other road users hold a vehicle when three things are true. Neither its light nor its stop sign holds it. The road after its path has room, or an amber has committed it to go on. And `clear_to_enter` still says no. An amber commits a driver at its first tick if the profile's rule lets the driver go on, it reaches its line before the red, and the road after its path has room. So a committed driver counts as having room.
>
> Then, at each junction, the step picks one winner among the vehicles that only other road users hold. Each must stand at rest within 3 m of its line, and its wait at the line must have begun at least 4 s before. The wait begins at the first tick the driver stands held at its line, whatever holds it. It is kept while the driver creeps forward still held, so the 4 s need not be one unbroken stand. The winner is the first to have stopped, then the lower identity.
>
> A vehicle held by its light, by a stop it has not yet made or for lack of room after its path is no candidate. The turn could not move it. Where every vehicle waiting at a junction is held so, the junction has no winner.
>
> The winner may go past those it waits for that the rules hold too, never past one they let go. It passes the player's car only while that car stands at its line. Like any driver, it waits while a conflicting path holds a road user or another's grant, and while the middle of the player's car is in the junction. Its grant reserves its path until it is on it, even if the room after the path goes meanwhile.
>
> Each vehicle's plan reads its decision from the first phase, and the winner is chosen from that phase's `others_only`. Only the winner and a vehicle with a grant for its path are decided again, under the standoff rule. There `others_only` is false wherever the rule clears the way, and nothing reads it.

**`docs/driving-simulator/sim-traffic/checks.md`.**
- "The long runs" (:61-79, as T-2249 leaves them) takes this build's date and figures, in the same sentences: the two-hour run, then the grid's run time, slowest range and count range.
- "The walking tests" (:101-129) gains four rows:

| Test | What it walks |
|---|---|
| `the_standoffs_turn_passes_a_driver_without_room_to_the_next_to_have_stopped` | [Rule 16 of the traffic](README.md#how-they-drive): three seeds, six cases each, at the cycle of priority of the district's uncontrolled T-junction. The first to have stopped has no room, the player's car standing in its lane after. The next to have stopped enters once its 4 s are up, and the third follows. The first stays at its line, and no two are ever on conflicting paths. |
| `the_standoffs_turn_never_goes_to_a_driver_held_by_its_signal` | Rule 16 of the traffic: a driver standing at its red, and at its amber, for more than 4 s takes no turn. The junction has no winner. |
| `the_standoffs_turn_goes_to_a_driver_at_a_stop_sign_once_its_stop_is_made` | Rule 16 of the traffic: a driver at a stop sign waits for the player's car standing at its line on the main road. It has no turn before its stop is made, and the junction's turn once it is. |
| `where_every_waiting_driver_is_held_by_its_own_line_or_room_nobody_takes_the_turn` | Rule 16 of the traffic: two drivers whose paths join one lane, the player's car standing in it. Neither takes the turn, no grant is given, and nobody enters in 10 s. |

**Pages read against the change,** each named in the handoff:
- `step-cost.md` (:69-70): `junction` is still worked out again only for a winner or a grant holder. Its figures are dated measurements and stay so.
- `routes.md` and `messages.md`: arrivals, routes and what the game is sent; nothing about the standoff.
- `sim-rules/faults.md` (:101-103): names `district-route-traffic-clean` but not its seed.
- `modules.md`: its size table is written by `track build`. `traffic.rs` gains about 5 production lines (2,006 recorded at :59; the trigger is 2,500).
- `system-model.md`: no rule changes, and it is not edited. Rule 6 still says 27 drives; that is not this task's to change.
- `data/traffic/default.toml:65`: the comment on `standoff_s`, "waiting this long, each for another, the first to have stopped goes", stays true, so the data file is not touched.

**The sizes,** by the tracker's own measure (`project-tracker/packages/core/src/docshape.ts:39`, budget 20,000; `docs.size` is an error, `check.ts:363-364`), as read: the README 19,548, `checks.md` 12,101 and `driving.md` 3,868. This task adds nothing to the README, about 1,300 characters to `driving.md` and about 1,100 to `checks.md`.

## 6. Order with T-2249

- **T-2249 first.** It is built, verified, reviewed by Codex and handed off before this build starts. Both change `traffic.rs` and `traffic_tests.rs`, so they never run at once.
- **This task on T-2249's result.** `room_after` keeps its signature. Tests A and D place nobody on a path, so their room is the same under both rules, and each asserts it before stepping.
- **One meaning of "no room".** After T-2249 it also covers a queue behind the road users on the path. This task leaves out of the turn a driver held so, through the same function.
- **The combination that never ran** runs first on F2 (step 3).
- **Evidence.** Each task keeps its own folder. This task's befores are T-2249's afters only when the fingerprints match (step 0).
- **Later changes to T-2249,** from a Codex round or the owner's cross-review, change the tree under this task. Then the runs after the change are repeated.

## Cost

- **Time:** one bool written per decision, and one test per vehicle in the winner loop, before `next_path`. A driver that cannot take the turn now skips that call. Nothing is allocated.
- **Memory:** `AtJunction` gains one bool, in the step's vectors only. Nothing is added to the state or kept between steps.
- **Tests:** test A steps three vehicles for 1,800 ticks in each of 18 cases, about 32,000 steps in all. That is less than `never_two_road_users_on_conflicting_paths_at_once` steps, at 60 cases of up to 3,600 ticks.
- **Nothing is measured,** so no page claims a change of speed (system model rule 12). The step's figures stay as measured on 2026-12-07 (`README.md:175-179`). The handoff gives the long runs' wall times, with the command, the machine and the date, as times of the runs.

## Security

- **No client reaches the traffic.** It is simulation state (system model rule 18; `README.md:232-242`). The change adds no message, field, setting, file or input, and reads no personal data.
- **The saved state's layout does not change.**
- **The build id changes,** since `build.rs` hashes every source file of sim-core (`build.rs:37-66`). Snapshots, checkpoints and replays made by the earlier build are refused with the build message (rule 5). That is the existing guard at work.
- **The recorded drives are input files** that the current build plays (`scenarios.rs:53-71`). Step 5 compares them, and keeps the originals.

## The system model's rules

From `docs/driving-simulator/system-model.md`:
- **Rule 3** (:89-98): no new state; the field lives in the step's snapshot only. No `HashMap`, no float function.
- **Rule 5** (:109-123): the build id changes, and earlier recordings are refused.
- **Rule 6** (:124-130): the drives are compared before and after, and a difference is explained before a drive is recorded again.
- **Rule 8** (:142-152): no new number.
- **Rule 12** (:173-177): no speed claim.
- **Rule 13** (:184-192): the change reads no geometry; the cut-lane tests run in the suite.
- **Rule 18** (:224-231): nothing is added to the traffic's state.
- **Rule 20** (:241-246): the field is read from the step's snapshot. The winner is the least (stop, identity) in a map ordered by junction, so storage order changes nothing. `the_order_of_storage_changes_no_byte_of_the_state` runs in the suite.
- **Rule 21** (:247-249): a bool and comparisons.
- **Rule 22** (:250-256): no second place decides priority. The field reads `clear_to_enter`'s answer, which reads `waits_for`. The standoff stays the one tie-break.
- **Rule 23** (:257-261): no driver number in code. The 4 s and the 3 m stay data (`standoff_s`, `stop_zone_m`, `default.toml:63-65`); the tests' ticks and distances are test values.
- **Rule 25** (:267-272): the class is "the standoff's turn given to a driver whom the turn cannot move". T-2104 saw two cases. Rule 16, rewritten, is the class's rule. Test A walks it by seed, and tests B, C and D take the class's other members: a light, a stop not made, and a junction where everyone is held so.

## What it does not do

- **Grants do not change.** A kept grant reserves its path while its holder waits for room (traffic.rs:1553, :368-370).
- **A winner held by a road user it may not pass keeps the turn** until its way clears. What holds it may be a driver the rules let go, a road user on a conflicting path, another's grant, or the player's car moving or in the junction. Acceptance item 1 counts these as waiting only for other road users.
- **An old wait counts.** A driver whose room comes back, or whose stop is made, keeps the wait it began before, so it may win at once. That is the rule's order: the first to have stopped.
- **Nothing moves at junctions with signals** (section 2); only who is named winner there changes.
- **Who gives way to whom does not change** (`GiveWay`, `waits_for`).
- **No other file changes:** no data value, data version, protocol, saved-state layout, game file or system-model rule.
- **No task is filed.** A stall found in the build gets a proposed task text in the report; filing waits for the owner.

## Risks

- **The district with both changes never ran** (section 6). Step 3 runs it first. If a check fails, the build stops: the builder traces the vehicle with `explain` and reports. No number and no rule is changed to make it pass.
- **T-2249's check of a stand on a path** could fire after this change, as the traffic moves differently. That is investigated the same way.
- **A kept grant, or a winner held by a road user it may not pass, can still stall a junction.** If a run shows it, the builder traces the junction: its winner, its grants and what holds each driver. It is reported with a proposed task text. It is never loosened, and never folded into this task.
- **Re-recording can hide a regression.** A difference is explained on the original inputs first, and the originals stay in `scenarios-before/`.
- **The README is near its budget.** Rule 16 keeps its length. If `docs.size` still fires after T-2249's additions, T-2249's own fallback applies (its room text moves to `driving.md`); this task's text is not cut.
- **Other builds in the checkout.** T-2237 may change `crates/district-gen`, keeping the generated network the same byte for byte. T-2209's rounds may change sim-core. Either changes the fingerprint; the runs that saw it run again, and the cited lines are re-read.
- **T-2249's rounds may still change `room_after`.** The builder re-reads it, and tests A and D assert the room they rely on.
- **The game's B1 wait may move;** its limit is 540 s.
- **The machine.** A closed lid or an empty battery stops every run; step 0's battery rule holds before each long run.
- **Codex's limit.** If it is reached, the build goes on and the task is marked not reviewed (the header).
