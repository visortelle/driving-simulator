# Plan: T-2250, the standoff's turn goes only to a driver who can use it (plan 2)

**Level: key** (D-0160). An area without a mark counts as key, and lowering a level is the owner's word (`project/decisions/D-0160.md:130-133`). T-2250 and its parent T-2085 have no area (`project/tasks/T-2250.md:11`, `project/tasks/T-2085.md:11`).

- **Planner:** Claude Opus 5.5 at max effort, writing in place of Fable 5.2 at max, whose usage limit is reached until 2026-12-14. The lane's session (awsmdb-0f) made this substitution because Fable cannot run. Nothing else at this level changes, and the owner may still ask for a plan by Fable.
- **Reviewer:** Codex at max, for this plan and for each round of the change, five rounds at most (`D-0160.md:125-128`).
- **Builder:** Claude Opus 5.5 at max.

I read the main checkout on 2026-12-11 from 22:10Z to 22:35Z and changed nothing. Paths that start with `crates/`, `data/` or `game/` are under `driving-simulator/`. Every file:line comes from that read. The two files the change touches are uncommitted additions, so no commit names them. Their sums were the same at the start and at the end of the read:

- `crates/sim-core/src/traffic.rs`: 2,209 lines, sha256 `c6c15f7e53a5ed2c38ef096c04b32e0423f39e2b253a9ae7964d298752b61c20`;
- `crates/sim-core/src/traffic_tests.rs`: 4,811 lines, sha256 `7729fe16f7e82a5e18aa6431b296a3407b351a45bdc0d3af14416e3ac8956588`.

T-2249 changes both files before this build. T-2209 is changing other files of sim-core now: `snapshot.rs` changed while I was reading it (its format version went from 10 at line 21 to 11 at line 19). So the builder re-reads every cited function at the build, and each citation names its function.

The design is plan 1's, which the review judged sound. My own reading found nothing wrong with it.

## Changes since round 1

Codex's verdict on plan 1 was revise, with high confidence (`project/reviews/T-2250/plan-1.answer.json`). Each point, and what plan 2 does about it:

**The disagreement**
- *The level.* Plan 1 said routine. D-0160 makes unmarked work key, and neither the task nor its parent has an area. Plan 2 runs at key, as the header says, and claims no exception.

**Claims that did not hold**
- *"The simulator code equals snapshot c934ea4…".* Dropped, since only the two files compared matched. Plan 2 names no commit and gives the two files' sums.
- *"Only the winner is decided again".* Wrong. `Snapshot::decision` (traffic.rs:1359-1373) decides again both the junction's winner and any vehicle with a grant for its path. Plan 2 changes only who can become the winner. Grant holders are decided again as today.
- *"Replay files do not change".* Wrong. The saved state's layout does not change, so the snapshot format stays as T-2209 leaves it. But `build.rs` hashes every source file of sim-core into the build id (`crates/sim-core/build.rs:41-54`). So the build id changes, and snapshots, checkpoints and replays made by the earlier build are refused (system model rule 5). The recorded drives are input files that the current build runs (`crates/sim-server/tests/scenarios.rs:53-70`). Section 4 compares them.

**What was missing**
- *Direct checks:* a driver held by its signal, one held by its stop sign, an eligible driver, and the case where every waiting driver is ineligible. These are tests 2 to 4 in section 3.
- *The cost and the security scope:* see the sections "Cost" and "Security".
- *A true starting point, and no "run once":* the header gives the files' sums. "Order with T-2249" runs each task's long runs on its own state. Plan 1's sentence that they run once is gone.

**The risks it named**
- *Derive the flag from the decision already made:* done. It is set in `junction` from answers it already has. Nothing calls `room_after` or `clear_to_enter` again (section 1).
- *Put the driver without room first in every failing case, check the others' room, see an entry:* test 1 loops over the three places of that driver and both orders of the other two. Seeds vary only the stop times and where the player's car stands. Room is checked with `room_after` before stepping, and each entry is seen in `positions`.
- *Check against T-2249, and keep each task's evidence apart:* each evidence file carries the tree's hash ("Order with T-2249").
- *Recording a drive again can hide a regression:* a drive is recorded again only after its difference is found and explained (section 4, step 6).
- *A grant kept after the room goes:* kept, as today. If it causes a long-run failure, that is reported and no check is loosened ("What it does not do").

**Conditions attached to claims that held**
- The new fixture had not been run. Every new test runs red before the change and green after it (section 3).
- The player's geometry had to be shown. Test 1 asserts it before stepping.
- The 33 minutes is one dated measurement on one Mac (`docs/driving-simulator/sim-traffic/checks.md:75`). It is cited as such, and the build records its own times.
- T-2229's prototype proves nothing for this plan. "Risks" says so.
- The long runs are ignored tests. Section 4 gives their commands.
- T-2249 is still in progress. This build starts after its handoff.

## What is wrong

- `Snapshot::of` chooses each junction's winner (traffic.rs:1332-1351). A candidate waits at its line while the rules alone do not let it go (`waiting_since` set, `free[i]` false: :1336-1338). It also has a path within the decision distance (:1339-1341), stands at rest within the stop zone, and has waited `standoff_s` (:1342-1345), which is 4 s (`data/traffic/default.toml:65`). The earliest stop wins, then the lower identity (:1346-1350).
- `free[i]` is the decision by the rules alone (:1328-1331). `junction` (:1512-1579) says no for one of four reasons:
  - the signal: red, red with amber, or an amber decided as a stop (:1533-1539);
  - the stop sign, until the stand is made (:1540-1550);
  - no room after the path (`room_after`, :1554);
  - `clear_to_enter` (:1555-1561): a conflicting path that is occupied or reserved by another's grant (:1907-1913), a road user it gives way to due within the gap (:1914-1945), or the player's car inside the junction (:1947-1952).
- The candidate list does not ask which reason holds a vehicle. A vehicle held by its signal, its stop sign or its room can win but cannot use the turn. Those gates come before `clear_to_enter`, the only place the standoff rule acts (:1554-1556, :1904-1905). While that vehicle stays the earliest, nobody else at the junction gets the turn.
- The case seen: T-2104's probe at junction 9, seed 0x5eed4014. At minute 15 the winner, vehicle 0x35, had no room after its path, while 0x100000026, which had room, waited at its stop line. At minute 17 the same was true of 0x1a and 0x10000002d (`.git/claude-handover-2026-12-06/sim-extra/T-2104/probe-junction9.txt:4-15`, `:29-37`). No check failed (`project/work/T-2104.md:12`). The work log says "grant", but the probe shows the turn. A vehicle without room never gets a grant, since `by_standoff` needs room first (traffic.rs:1554-1560).
- What each hold changes today:
  - **Room** is the case seen. After T-2249, `room_after` also counts the road users on the path ahead, so it says no more often.
  - **The signal** changes nothing in the worlds the generator makes. Every path of a junction under signals is a signal path (`crates/district-gen/src/junctions.rs:124-133`), and `waits_for` never answers yes between two signal paths (traffic.rs:1854-1862). So the standoff rule never acts at such a junction. Leaving these drivers out keeps rule 16 true on a network with mixed controls, and saves the winner's second decision.
  - **The stop sign** holds only briefly. `waiting_since` is set at the first tick the vehicle stands held at its line, and kept while it stays held, moving or not (:1562-1569). Its stand restarts from zero if it moves before the stand is made (:1544-1548). So it can have waited 4 s with its stand unmade only after such a creep, and then for less than 1 s (`stop_standing_s`, default.toml:64).
- The pages: rule 16 says drivers who have waited "for one another" go one at a time (`docs/driving-simulator/sim-traffic/README.md:63`). The code does not keep that, since a driver at a red light waits for its light. The drivers' page picks the winner "among the vehicles the rules hold" (`docs/driving-simulator/sim-traffic/driving.md:69-71`), which is what the code does today.

## The change

### 1. Why a vehicle is held

`AtJunction` (traffic.rs:1499-1510) gains a field `others_only: bool`, true when the rules hold the vehicle only because of other road users. In `junction` it starts false and takes the answer `clear_to_enter` already gives (:1554-1561):

```rust
let mut may = enter && (committed || room_after(old, ctx, car, i, k, length, now));
let mut others_only = false;
if may {
    let (clear, by_standoff) = clear_to_enter(old, ctx, i, k, c, path, d_line, standoff);
    may = clear;
    others_only = !clear;
    if by_standoff {
        granted = Some(k as u16);
    }
}
```

So the flag is true exactly when three things hold: the signal or the stop sign lets the vehicle go; there is room after its path, or an amber committed it; and `clear_to_enter` says no. It is false when the vehicle may go. It is also false whenever its signal, its stop sign or its room holds it, whatever else holds it too. Where the standoff rule cleared the way, `clear` is true and the flag is false. The field's doc comment says: "Whether only other road users hold it: its signal or stop sign lets it go and the road after its path has room (or an amber committed it), but `clear_to_enter` says no. Only such a vehicle can win a standoff."

`AtJunction` is built in one place (:1570-1578). It lives only in the step's snapshot (`ahead`, :1203) and in what `junction` returns. It derives no `Serialize` (:1501), unlike `Car` and `Traffic` (:129-130, :205-207), so the state's layout does not change.

T-2191's test compares whole `AtJunction` values: `Snapshot::decision` against a fresh `junction(…, true)` (`decisions_as_afresh`, traffic_tests.rs:3431-3436). Both sides compute the flag inside `junction` from the same snapshot. For a vehicle the standoff rule covers, `decision` makes that very call (traffic.rs:1364-1370). For any other vehicle, `exempt` is false on both sides (:1904-1905), so `clear_to_enter` gives the same answer. The test needs no change.

### 2. Who may win

In the winner loop of `Snapshot::of` (:1334-1351), just after its first `let … else` (:1336-1338), a vehicle is skipped unless its decision has the flag set:

```rust
if !ahead[i].is_some_and(|at| at.others_only) {
    continue;
}
```

`ahead` is worked out before the loop (:1328-1330) and stored after it (:1355). The other conditions stay: waiting at its line, at rest within the stop zone, `standoff_s` waited, and the earliest stop, then the lower identity. Two comments change from "held by the rules" to "held only by other road users": the one above the loop (:1332-1333) and the doc comment of `clear_to_enter` (:1872-1876).

A grant already given is not touched. It is kept until its holder is on its path (:148-149, :368-370), and `Snapshot::decision` still decides its holder again. About ten lines change in all, comments included.

### 3. The tests: written first, run red

The tests read only what exists before the change:

- `Snapshot::of`, with its `winner` and `free`;
- `room_after`;
- the test helpers of `Traffic`: `place`, `set`, `set_waiting`, `positions` and `granted` (traffic.rs:2015-2204).

The test module reaches private items through `use super::*` (traffic_tests.rs:32). No test names `others_only`, so each test compiles on T-2249's state, and the red run before the change is real. Each test says which of its assertions are red before the change and which pass both before and after.

Shared by all four tests:
- In `round2`, `t_cycle` (traffic_tests.rs:2810-2850) becomes `t_cycles`, which returns every cycle of priority at the uncontrolled T-junction in the current search order. `t_cycle` returns the first of them, so its callers see no change. `t_cycles` and `place_at_line` (:2852-2864) become `pub(super)`. This avoids writing a fourth copy of the cycle search. Round1's f5 and T-2191's test keep their own copies (:2553-2586, :3454-3487).
- Every snapshot is taken as `decisions_as_afresh` takes it, at `run.now + 1` (:3419-3422).
- The new tests go after `never_two_road_users_on_conflicting_paths_at_once` (:3306-3414). The file's header (:1-30) gains a line "Since T-2250: …".

**Test 1, the acceptance's seeded test:** `the_standoffs_turn_passes_a_driver_without_room_to_the_next_to_have_stopped`.
- The district with the quiet data (:49-55), `run.now` 1000. The test uses the first cycle from `t_cycles` whose three paths end in three different lanes, and asserts that one exists. Working through the give-way rules by hand (`traffic_map.rs:166-192`), I find such a cycle there. The filter turns that into a checked fact. If no cycle passes, the build stops and the plan is revised; the test is not weakened.
- Vehicles 1, 2 and 3 stand on the cycle's paths, in the cycle's order, 2 m before their lines (`place_at_line`, as f5 places them, :2587-2606). At 2 m, with the 0.5 m/s floor (default.toml:69), each is due in 4 s. That is under the shortest accepted gap of 4.1 s (default.toml:62, chosen at traffic.rs:1895-1902), so each waits for the next. For that reason the distance is not seeded.
- One of the three, X, has no room. The player's car stands in X's exit lane, made with `standing` (traffic_tests.rs:152-159). No lane is matched, so the car has no approach to the junction (traffic.rs:1388-1390). Its rear lies 1.0 to 5.5 m into the lane. X needs 6.4 m: its length of 4.4 m (default.toml:101) plus the 2.0 m gap that `place` gives (traffic.rs:2035).
- The cases: X in each of the three places, with the other two in both orders, so six cases. X is always the first to stop. The seed draws where the car stands and the three stop times, all younger than 4 s at the start:
  - X stopped 3.0 s to just under 4.0 s ago;
  - the next stopped at least 0.5 s after X, and at least 1.5 s ago;
  - the last stopped at least 0.5 s after the next.

  The seeds are 0x5EED_2250, 0x5EED_2251 and 0x5EED_2252, with six cases each.
- Before stepping, on the first snapshot:
  - every sample of the car's footprint lies outside the junction, since one inside would put the car on every path (traffic.rs:1264-1271);
  - the snapshot's `on` places the car on X's exit lane and on no other link;
  - all three vehicles are held (`free` is false for each);
  - `room_after` is false for X and true for the other two.
- Stepped for 30 simulated seconds, with the car standing:
  - X's front never leaves its lane (`positions`);
  - the first vehicle seen on its path is the earlier of the other two, and not before its own stop plus 240 ticks. So the standoff rule let it go, after the standoff time;
  - the later one enters its path too;
  - no two of them are ever on conflicting paths at once.
- A failing case is recorded with its seed, X's place, the order, the times and where the car stood. The test fails at the end with all of them, as `long_run_on` does (:559-639), so the red run shows every case.
- Red before the change, in all 18 cases. X reaches 4 s first and wins. It cannot go but keeps the turn, so nobody enters.

**Test 2, held by its signal:** `the_standoffs_turn_never_goes_to_a_driver_held_by_its_signal`.
- The lights junction: the main road's outer lane at `LIGHTS_OUTER`, its straight path and its signal group, found as round2's f4 finds them, with a red tick (traffic_tests.rs:3004-3028). One vehicle stands 2 m before the line and has waited 5 s.
- Snapshots are taken at a red tick, and at an amber tick that is not the amber's first, which makes the amber a stop (traffic.rs:1488-1494). Neither snapshot has a winner at that junction. Red before the change, which makes the vehicle the winner.
- Passes both ways, so the scene cannot pass for an empty reason: the vehicle is held (`free` false) and stands within the stop zone.
- Nothing more is asserted, since the standoff rule never acts at a junction under signals (see "What is wrong").

**Test 3, held by its stop sign, then eligible:** `the_standoffs_turn_goes_to_a_driver_at_a_stop_sign_once_its_stop_is_made`.
- The scene is round2's f5 (traffic_tests.rs:3030-3064): the stop junction's straight path under the stop sign that crosses the main road's straight path. The player's car stands on the main road with its front 0.95 m before its line (`player_at`). One vehicle stands 2 m before the stop line and has waited 5 s.
- With its stand not made (standing count 0, set with `Traffic::set`, traffic.rs:2077-2087), there is no winner at that junction. Red before the change.
- With its stand made (count 600), it is the winner, held only by the player's car. Passes both ways: a driver held only by other road users still gets the turn. Round2's f5 already shows that it then goes.

**Test 4, every waiting driver ineligible:** `where_every_waiting_driver_is_held_by_its_own_line_or_room_nobody_takes_the_turn`.
- At the uncontrolled T-junction, take the first two paths that start from different lanes and end in the same lane. A vehicle stands 2 m before each line; one has waited 5 s, the other 4.5 s. The player's car stands in the shared exit lane as in test 1, and `room_after` is false for both (asserted).
- There is no winner at that junction. Red before the change, which makes the earlier one the winner.
- Stepped for 10 s: neither vehicle holds a grant at any step (`granted`), and neither front reaches its path. Passes both ways, since a vehicle without room never gets a grant (traffic.rs:1554-1560).

Test 2 and the first half of test 3 are the single-driver version of this case.

### 4. The runs, in order

1. Before the first edit, confirm three things: T-2209 is approved, T-2249 is handed off, and no other session has a cargo run going (check with `pgrep` first). Take the tree's hash with the baseline's command, run in `driving-simulator/` (`project/reviews/T-2151/baseline/README.md:14-17`). Evidence goes to `.git/claude-handover-2026-12-06/sim-extra/T-2250/`, each file named with the first 8 digits of that hash.
2. The before. Capture the recorded drives on this state (`baseline.py capture`, same README, :23-25). T-2249's long-run outputs serve as the before when its evidence carries the same hash. Otherwise run both long runs here first.
3. Run the new tests red, and keep the output with its exit code.
4. Make the change, then run the new tests green. Then, inside `nix develop` with `--manifest-path driving-simulator/Cargo.toml`, run `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace --no-fail-fast`. Write each output to a file, with `exit=$?` after it.
5. Run the long runs in the release build: `traffic_keeps_its_rules_for_hours` (traffic_tests.rs:714-727) and `traffic_keeps_its_rules_on_a_large_grid` (:656-677). Use the command in each one's doc comment, with `--release` added. Each seed prints its span, the vehicles that entered and left, the most at once and the slowest (:617-625). Compare them with the before seed by seed, and record the wall times.
6. Capture the drives again and compare each with the before: path, faults and finish. Then run `baseline.py compare` and `added-T-2202/added.py compare` against T-2151's tables (`added-T-2202/README.md:12-17`).
   - The two drives with traffic are `district-contact` (seed 7, `data/scenarios/district-contact.toml:12`) and `district-route-traffic-clean` (seed 1, `district-route-traffic-clean.toml:12`). Both are in the added table.
   - `--check` holds only the faults and the finish (`scenarios.rs:1-3`), so the comparison, not the test, is the bar.
   - Look into any drive that differs: where its path parts, which vehicle, and why. The handoff explains the difference. Only then is the drive recorded again with `crates/sim-server/examples/record_district.rs` (`district-contact.toml:3`), and its inputs compared before and after.
   - A difference that the change does not explain stops the build as a finding.
7. `crates/sim-core/tests/traffic_replay.rs` runs in the normal run. Run its ignored one-minute twin too (`traffic_replay.rs:197-199`). Run the game's headless traffic check from `driving-simulator/`: `./run.sh --headless --log-file "$PWD/local/logs/traffic.log" res://tests/traffic.tscn --quit-after 40000` (`game/tests/traffic.gd:22-23`).
8. Edit the pages (section 5). Run the docs lint after each one (`node --import tsx scripts/docs-lint.ts` in `project-tracker/`, inside `nix develop`), since `track check` does not run it. Then run `project-tracker/track check`. Write the three-part handoff on the work log and send the task to review. The builder never approves or commits.

### 5. The pages

**`docs/driving-simulator/sim-traffic/README.md:63`**, rule 16, becomes the text below. Its marker names the task that changed it last, as rule 1's does:

> 16. Drivers who have waited 4 s at their lines for other road users go one at a time: the first to have stopped, then the lower identity. A driver held by its signal, by its stop sign or for lack of room after its path does not take that turn. <!-- T-2250 -->

**`docs/driving-simulator/sim-traffic/driving.md:67-76`**, the section "The standoff", becomes:

> A step decides who enters in two phases. First it finds the vehicles that the rules alone let enter now (`Snapshot::free`). For each vehicle held, it also notes whether only other road users hold it (`AtJunction::others_only`): its signal or stop sign lets it go, the road after its path has room, and `clear_to_enter` says no.
>
> Then, at each junction, it picks one winner among the vehicles held only by other road users: those standing at rest within 3 m of their line for at least 4 s. The winner is the first to have stopped, then the lower identity. A vehicle held by its signal, by its stop sign or for lack of room after its path is no candidate, even if others hold it too: the turn could not move it. Where every vehicle waiting at a junction is held by its signal, its stop sign or its room, the junction has no winner.
>
> The winner may go past those it waits for that the rules hold too, never past one they let go. It passes the player's car only while that car stands at its line. It never passes a road user on a conflicting path or holding a grant for one, nor the player's car in the junction: it goes once they have moved. Its grant reserves its path until it is on it, also if the room after the path goes meanwhile and it waits at its line.
>
> Each vehicle's plan reads its decision from the first phase. Only the winner and a vehicle with a grant for its path are decided again, under the standoff rule.

**`docs/driving-simulator/sim-traffic/checks.md`** gets four rows in "The walking tests" (:101-129):

| Test | What it walks |
|---|---|
| `the_standoffs_turn_passes_a_driver_without_room_to_the_next_to_have_stopped` | [The standoff](driving.md#the-standoff): three drivers in the cycle of priority at the uncontrolled T-junction, the first to have stopped with the player's car standing in the lane after its path. Over three seeds and the six orders in which it stops first, the next to stop enters its path once it has waited 4 s, the third follows, and the first stays. |
| `the_standoffs_turn_never_goes_to_a_driver_held_by_its_signal` | The standoff: a driver that has waited 5 s at a red line, or at an amber decided as a stop, is no junction's winner. |
| `the_standoffs_turn_goes_to_a_driver_at_a_stop_sign_once_its_stop_is_made` | The standoff: a driver at a stop line, with the player's car standing in its way, wins the turn once its stop is made and not before. |
| `where_every_waiting_driver_is_held_by_its_own_line_or_room_nobody_takes_the_turn` | The standoff: two drivers whose paths end in the lane where the player's car stands give the junction no winner, and in 10 s neither gets a grant or enters. |

The long runs' figures (:68-69 and :75-77) take this task's date and numbers. So does `README.md:141-143`, if the district's slowest figure moves.

**Pages read against the change, each named in the handoff:**
- `README.md`: :181-185 stays true. The known gap at :270-271 belongs to T-2249.
- `step-cost.md:69-70` stays true: `junction` is worked out again only for a winner or a grant holder. Its figures are dated measurements and are not renewed.
- `routes.md`: covers arrivals and routes, and says nothing about the standoff.
- `modules.md`: its table is written by `track build` from `project/module-sizes.yaml` (:45), measured on 2026-12-10 (:50). `traffic.rs`, at 2,006 lines (:55), grows by about ten, far under the 2,500 trigger. Nothing to correct by hand.
- `system-model.md`: no rule changes.

Run `project-tracker/track docs touch T-2250 tech <page>` for `README.md`, `driving.md` and `checks.md`. It lists the task in each page's front matter (`docs/tooling/documentation-rules.md:80`).

## Order with T-2249

T-2249 is built, verified and handed off first, with its long runs and drives run on its own state. T-2250 is then built on that state, in the same checkout and on the same functions. Its long runs and drives run again on its own state, for its own handoff. The before of every comparison is T-2249's handed-off state, identified by the tree's hash, and each task's evidence carries its own hash. One run of the large grid took about 33 minutes on 2026-12-08 on an Apple M4 Pro (checks.md:75).

## Cost

- **Memory:** one more `bool` in `AtJunction`, a value of the step that is never kept in the state. The snapshot holds one per vehicle (`ahead`, traffic.rs:1203).
- **Time:** one assignment in `junction`, and one read per waiting vehicle in the winner loop. The change adds no walk of road users, no new call of `room_after` or `clear_to_enter`, and no allocation. The work added per vehicle is constant.
- **Work removed:** a vehicle held at red is no longer a winner. Each winner costs one more call of `junction` in `Snapshot::decision` (:1362-1373; `step-cost.md:69-70`).
- Nothing is measured, so no page claims a change (system model rule 12, `system-model.md:173-177`). The handoff gives the long runs' wall times, with the command, the machine and the date. The step's figures (`README.md:177-179`) stay as measured on 2026-12-07.

## Security

- The traffic is simulation state that no client can reach (`README.md:232-238`; system model rule 18). The change adds no message, protocol field, setting, file or input, and reads no personal data.
- The saved state's layout does not change, since `AtJunction` is not serialized (traffic.rs:1501).
- The build id changes, since `build.rs` hashes the sources (build.rs:41-54). Recordings made by the earlier build are then refused with the build message (system model rule 5, `system-model.md:109-123`). That is the existing guard doing its job, not a new surface.
- The only effect is which simulated driver goes first at a junction.

## The system model's rules

From `docs/driving-simulator/system-model.md`:
- Rule 3 (:89-98): no new state, and the winner map stays a `BTreeMap`.
- Rule 5 (:109-123): the build id changes, and recordings made by the earlier build are refused.
- Rule 6 (:124-130): the recorded drives are compared with the baseline, and any difference is explained before a drive is recorded again.
- Rule 20 (:241-246): the winner is still chosen from the step's snapshot, by stop time and identity, whatever the storage order.
- Rule 21 (:247-249): no arithmetic is added.
- Rule 22 (:250-256): nothing new decides priority. The flag takes `clear_to_enter`'s answer, which reads `waits_for`, and does not read the give-way table again.
- Rule 23 (:257-261): no new number; `standoff_s` stays in the data.
- Rule 25 (:267-272): the class is "the turn goes to a driver whose own hold the turn cannot lift". Its rule is rule 16 as rewritten.
  - Test 1 walks the class's main case, the room, in every order over three seeds, and prints each seed.
  - Tests 2 and 3 check the signal and the stop sign on the winner itself. Their holds cannot matter today (signal) or last less than a second (stop).

## What it does not do

- A winner held only by other road users may still not go at once. The standoff rule never lets it past:
  - a conflicting path that is occupied or reserved (traffic.rs:1907-1913);
  - a road user the rules let go (:1921-1925);
  - the player's car coming to or inside the junction (:1929-1952).

  Each such hold ends when that road user moves. Ending it sooner would need a second `clear_to_enter` per candidate, which round 1 warned against. If the long runs show such a turn held for long, it is written down and proposed as a task; filing it waits for the owner's word.
- A grant already given is kept when the room after its path goes. Its holder waits at its line with its path reserved (:148-149, :368-370, :1553-1554). This is unchanged. If it causes a long-run failure, that is reported, and no check is loosened.
- It does not change the order among candidates, `standoff_s`, or who the winner may pass.
- It does not change the traffic's data, the protocol, the saved state's layout or the game.
- It adds no long-run check. After the change, "no winner is held by its signal, its stop sign or its room" is simply how the selection works.
- The winner loop keeps its own `next_path` call (:1339-1341), though `ahead[i]` holds the same answer. Removing it is not this task's job.
- `explain` (:2110-2136) is unchanged.

## Risks

- The long runs will change: other winners mean other paths. A seed may fail a check, such as the 900 s limit. That is a finding: it is looked into using the lines `explain` prints, and nothing is loosened. T-2229's prototype of this rule ran at 240 arrivals an hour, before T-2249 (`project/work/T-2229.md:19`). It proves nothing either way for 180 an hour (default.toml:77) on T-2249's state.
- The grid's seed 0x5EED4025: the lane's probe for T-2249 removed that seed's three cases of a vehicle standing on a junction path. This change moves its traffic again, and a failure later in the run would be a new finding.
- The two drives with traffic may differ: a contact somewhere else, or a new contact in the clean drive. The comparison in section 4 comes before any drive is recorded again.
- Test 1 depends on the T-junction's shape. The cycle filter and where the player's car stands are asserted before stepping, so a wrong scene fails loudly rather than passing for an empty reason. If a sample of the car falls inside the junction at the low end of its range, the range starts further in, still under 6.4 m.
- T-2249 may change the arguments of `room_after`. The tests' calls follow the new arguments.
- T-2209 is building in sim-core now. This build starts after its approval, and no cargo run starts while another session's run is going.
