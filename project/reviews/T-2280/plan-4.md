# T-2280 plan 4: plan 3 with the plan-3 review's corrections

Plan 4 is plan 3 (below, with its appendix of plan 2's §2.2 and §2.3) with every point of project/reviews/T-2280/plan-3.answer.json taken in, in the reviewer's terms. Written by the sim-extra session (Claude Opus 5.5) on 2026-12-13. Where this section and plan 3 differ, this section rules. Note: plan 3's line "`on-route district-route-clean <\tick> <yes|no>`" reads `<tick>`; the backslash came from a transcript filter.

## What changed from plan 3

### 1. The 600-cut test compares complete values and keeps every differing pair (replaces plan 3 §2.x "What it compares at every tick" to "What this means", plan-3.md:224–245)

- **What it compares at every tick:** `membership` as before; `faults` as the complete typed `Vec<Fault>` (every field, tier, points and contact speeds included, compared with `==` on the type, with `{:?}` only for messages); `attempt` as the complete typed attempt value, compared with `==`.
- **How differences are kept:** a run is split whenever either side's answer changes, so each run is `(predicate, first tick, last tick, plain answer, cut answer)` with both answers constant over the run. Equivalently, every differing pair is kept. Two drives that differ through tick 5 but gain different faults at different ticks therefore produce different run lists.
- **`PINNED`** lists exact runs as above, each with its owning task and its error in its own units; it is empty as written. Each pinned entry names the interim gap it belongs to, and that gap is linked from rule 13's "Not kept yet" list as D-0184 requires (a structural counterexample, such as a cut before a start, is never a pinned numerical exception).
- **After the drive, once every comparison is made:** `unlisted` (runs not exactly in `PINNED`) and `gone` (pinned runs not observed exactly) must both be empty, with the seed, scenario and both lists in the message. Only then, and only if `PINNED` is not empty, the unique expected panic is issued. Structural checks stay unconditional. When the fix or T-2308 lands, the pin and the attribute are removed and exact equality is required again.

### 2. Step A's count failure list does not depend on scheduling (replaces plan 3's C7 for the two non-route cases, plan-3.md:404–408, 437–450)

For `C7.free` and `C7.district`: after the first draw, pause; drain through `save_replay`; wait for the visible newest pair; then observe at least one complete unchanged processing pass under the same case id. Only after that is the exact 23-id failure list enforced. `C7.district_route` keeps plan 3's sequence.

### 3. Evidence: per-invocation artifacts apart from cross-run input equality (replaces plan 3 §6's identity rules, plan-3.md:696–720)

- **Per invocation:** the launcher rebuilds the dylib, so capture the intended library after building and before launching (sha256, size, modification time), compare it with the check's LIBRARY readings at start and end and with the post-run file, and record the simulation id the run itself logs. Modification times and process listings are per-run evidence only. Endpoint hashes show the file before and after a run; they are not claimed to prove the exact bytes loaded throughout.
- **Across a pair:** require matching compiler (`rustc -V` in `nix develop`), simulation id, unrelated sources (sim-core, road-network, sim-server, sim-protocol, the game's files other than this task's), the input manifest, the packs and the replays. The library's bytes are expected to differ between stages and are not compared across runs.
- **This task's own changes** are reviewed separately: `diff -u before/<file> <file>` holds only this task's hunks; the new files are listed with their sha256.

### 4. Missing points taken in

- **Tick-zero membership** is read directly from `host.sim().route()` before the first lockstep input (Hello returns only Welcome; the first input produces tick one).
- **Frozen input inventory:** every setup file `Scenario::load` and the game read is listed in input.txt (the vehicle, the exercise, the quiet copy, the rules, the profile and the traffic configuration, beside the packs and replays). input.txt itself is hashed separately from the files it lists, and a matching digest of that manifest is kept for every comparison.
- **Release evidence:** search the release library for both test getter registrations, `route_work` and `route_sweep`, as exact registration strings, not a raw `route_work` substring (which also names the ordinary module). Keep the instrumented positive control from run 3 before run 4 replaces it. Check each positive control separately, and tell an unreadable library or a failed command apart from an absent match. Otherwise narrow the conclusion to the literals actually inspected.
- **Label assertions** are restored for the seek consumed during save, the reset acknowledgement and the first drawn state of the new attempt: the observer proves query counts, and the label check proves the text shown with them.
- **The bridge contract:** its prohibition is narrowed to deciding simulation outcomes; it describes input conversion (control fractions, look values) and buffering of presses, and lists `is_running` among the controls. It states zero additional queries during a pause or a refusal while the displayed state is unchanged. The new behaviour section on drive.md carries the task's evidence.
- **Handoff:** report failed projections and lane-length fallbacks (`beyond_lane` also covers positions before a lane's start and an exactly joined half-open end, not only past the end).

### 5. Risks taken in

- Report both startup outcomes of the five-attempt empty-start requirement, and tell an unexercised ordering apart from a failure of the cache.
- On direct starts, reset main's hidden pair and the observer before the save; after the barrier, allow a pending draw and wait for it unless the timeline is empty.
- Coordinate the runs so no other build replaces the shared dylib during them.
- Keep the 2,400-frame bound on individual waits or lack of progress, and separate frame, selected-state and replay-tick counts; the run durations are estimates.
- Report the ordinary-build timings of both paths as measured, even if the district shows no improvement, and keep the extended fixture's added subdivision distinct from a longer route.

---

# T-2280 plan 3: one route plan per drive and one answer per state drawn, with both startup orders, work asserted in every frame, a full-drive rule-13 test and the shared exception record

Task: [T-2280](http://127.0.0.1:4400/t/T-2280). This plan answers the review of plan 2, `project/reviews/T-2280/plan-2.answer.json` (verdict revise, high confidence). I read every entry, including the eleven marked `holds: false`.

How it was made:
- Read only: no edits, builds, cargo or Godot runs, or tracker writes. I did not use the advisor tool.
- Every file:line comes from my own read in this session.
- Hashes were taken at 11:04 CET on 2026-12-13, and page sizes at 11:06 (§8).

## What changed from plan 2

**Replaced in full below:** §1, §2.1, §2.4, §2.5, §2.6, §2.7, §3, §4, §5, §6, §7, §8 and §9.

**Unchanged, to be appended from plan 2:** §2.2 (The game) and §2.3 (run.sh). `game/main.gd` and `run.sh` have the same hashes plan 2 cited (13f9677899b5295c, ebfb3de7fd235d0c), so their line numbers still hold.

**The four disagreements:**
1. **The first replay wait** (§2.6, "Two startup orders").
   - **Order A** waits until main has drawn a first live state, then pauses, settles and loads the replay.
   - **Order B** pauses and saves in the same frame as a direct start. If the timeline is still empty after that barrier, it sends `play_replay` at once.
   - Every load waits until main has drawn the next epoch's tick 0, then checks the replay's start and end ticks.
   - Both orders are exercised. The count part fails unless order B finds an empty timeline at least once in up to five direct starts.
2. **Work asserted in every frame** (§2.6, "The observer" and "Expected red failures").
   - An observer runs on every frame of every part: starts, loads, playback, finishes, seeks, take-over, reset, refusals and the language switch.
   - It counts a state as newly drawn only when the car is visible and main's (epoch, tick) has changed. It resets at each start, so the hidden fields a start assigns never count.
   - In each frame, the seven mutually exclusive query branches must add up to 1 for a newly drawn state and to 0 otherwise. `beyond_lane` is left out, and the check's own calls are excluded by reading the counts before and after each of them.
   - `plans` must be +1 at each route start, +0 at any other start, and 0 in every frame until the next start.
   - The measure part plays all four replays under the same assertions, including the traffic drive.
3. **The 600-cut test under D-0184** (§2.5).
   - The test drives to the end. At every tick it compares route membership, the fault list and the attempt.
   - Differences are grouped into runs of consecutive ticks, per predicate. Only runs pinned with their exact ticks and values are allowed. Any other difference fails, and so does a pinned run that has changed or disappeared.
   - The unique expected panic is raised only after all of those checks have passed.
4. **The shared exceptions page** (§7).
   - The simulator's bullet on [docs/awsmdb/modules-standing.md](http://127.0.0.1:4400/docs/page?file=docs/awsmdb/modules-standing.md) (184–188) is rewritten. It names rule 9 and the reason, says five contracts, and keeps the three exceptions that wait on tooling separate.
   - The page is added to the lint and to the documentation touches.

**The missing items:**
- **The API at each stage.** `--methods` gives the exact set of the three getters the loaded library must have (§2.6):
  - run 1: none;
  - step A: `route_work`;
  - step B: all three;
  - final ordinary build: `route_next`.
- **The language trace** is recorded after main has finished a process pass, on both builds. The translated and restored labels are asserted. The texts of main, the settings menu and the controls menu are all restored (§2.6).
- **`rg -n 'RoutePlan::new' crates/godot-bridge/src`** replaces the grep that failed on a directory (§5).
- **The two step-A runs** each get their own folder, log and exit code. Each counts only if its failure ids equal a listed set (§2.6, §2.7, §6).
- **The contract** (§3):
  - it adds `exercise_has_traffic` and `vehicle_files`;
  - it adds `fault_speeds_kmh`, because T-2279 lands first;
  - it says the bridge decides no outcome, while it reads the files a start or the menu names and forwards input.
- **`route_work.rs` in ordinary builds:** `RouteWork` (zero-size), `Branch` and an empty `count` compile in every build. The counts, the reference and the sweep need `test-support` (§2.1, §3).
- **Kept from plan 2:** the build verdict on the work log, the code and test links, the three-part handoff and the documentation checks. No data migrates (§1, §7).

**False claims, corrected:**
- **`beyond_lane`** is not guaranteed at any junction. It happens where the car's position does not fall on its step's lane, and off-route states return before that projection (§2.1).
- **`route_work.rs`** is not test-support only (§2.1, §3).
- **That the drives stay on the route** has not been shown. The example reports the off-route ticks and intervals of all four replays (§2.4).
- **60 a second** is the steady tick rate, not a maximum: every accepted change of the timeline adds one more state to draw (§4).
- **The judge** builds its plan only while it judges an unfinished route goal, and when it checks a restore (§4).
- **3.4 KB** is the element payload only (§4).
- **Counting drawn states** needs the visibility condition and a fresh baseline at each start (§2.6).
- **The recorded drives** read their packs from `local/worlds`, sim-headless's default. The claim about line 4 of each scenario header is gone (§6).

**The risks now handled:**
- **The loaded library:** the check compares its sha256 and modification time at start and end, and prints the build id (§2.6, §6).
- **Debug only:** the evidence claim is limited to the debug library, and a strings check runs on one release build (§5, §9).
- **Timing** covers getting and using both fields. It is reported as a cost per path call, not as a frame's cost (§2.6, §4).
- **The extended fixture:** its counts and off-route intervals are published (§2.4).
- **Identities:** each run records the pack and source identities, and run 1's trace is kept (§6).

**T-2279** is in review, and its edits are in the working tree. `fault_speeds_kmh` sits at lib.rs:629–638, so every bridge line after 628 is ten lines lower than plan 2 cited. This plan builds on top of it, and the contract names `fault_speeds_kmh`.

## 1. Still needed

**Still needed, with the same scope.** What happens today, in lib.rs as T-2279 left it (f8d0a984c5aa789b):
- `game/main.gd:388` calls `_show_instruction()` in every frame where `_process` runs with a simulation, paused frames included.
  - It asks `route_instruction()`.
  - It asks `route_distance_m()` only when the key is not empty (1079–1087).
- Both getters (crates/godot-bridge/src/lib.rs:888–899) go through `instruction()` (1081–1099).
  - It returns early when there is no road, no route name or no state (all in one guard), or no progress.
  - Then `streets::instruction` answers `route.off` before building anything when the car is off the route.
  - Otherwise it builds a `RoutePlan` (streets.rs:128).
- So:
  - a frame on the route builds two plans;
  - a frame off the route, or before the first state, builds none;
  - every frame asks once or twice.
- The task's Why cites main.gd:925–933 and lib.rs:878–889 and 1072–1089, which have moved. The build session corrects them to main.gd:388 and 1079–1087, and lib.rs:888–899 and 1081–1099.

**Nothing else delivers this.** [T-2281](http://127.0.0.1:4400/t/T-2281) waits on it (T-2281.md:15, 58), although the registry relation is relates_to.

**Neighbours, re-read at 11:04:**
- **[T-2279](http://127.0.0.1:4400/t/T-2279)** is in review. Its edits are in the working tree:
  - `fault_speeds_kmh` at lib.rs:629–638;
  - `speed_text` and `contact_speeds` in texts.gd:70–78;
  - fault_list.gd, and texts.csv:102;
  - the check contact_details;
  - its paragraphs on drive.md (182–185), checks.md (65, 99, 118–129) and settings.md;
  - the sim-game README's line 144: 25 checks, 22 of them without a screen.
- **main.gd.** [T-2262](http://127.0.0.1:4400/t/T-2262), [T-2264](http://127.0.0.1:4400/t/T-2264), [T-2265](http://127.0.0.1:4400/t/T-2265), [T-2276](http://127.0.0.1:4400/t/T-2276), [T-2277](http://127.0.0.1:4400/t/T-2277) and [T-2307](http://127.0.0.1:4400/t/T-2307) are in review and link it.
  - Their hunks stay.
  - §2.2 adds two lines after 357–358 and removes line 388.
- **run.sh.** T-2262 owns lines 33–65. This plan changes only line 20.
- **scenarios.rs.** [T-2322](http://127.0.0.1:4400/t/T-2322) links it. The new test goes beside its hunks.
- **The game's pages** carry hunks of T-2262, T-2264, T-2265, T-2276, T-2277, [T-2296](http://127.0.0.1:4400/t/T-2296), T-2307, [T-2325](http://127.0.0.1:4400/t/T-2325), [T-2088](http://127.0.0.1:4400/t/T-2088), [T-2269](http://127.0.0.1:4400/t/T-2269) and T-2279, all in review. Edits go around them, located by content rather than by line.

**Before the first edit**, the build session:
- waits until no other lane is editing the bridge, main.gd or these pages, and no cargo or Godot from another lane is running. T-2279's review may still change them;
- re-hashes every file in §8 and re-reads any that moved;
- copies the files it will edit into the evidence folder's `before/` (§6);
- registers the task's links:
  - code: `driving-simulator/crates/godot-bridge/src/lib.rs`, `…/streets.rs`, `…/route_work.rs`, `driving-simulator/crates/godot-bridge/Cargo.toml`, `driving-simulator/run.sh`, `driving-simulator/game/main.gd`;
  - tests: `driving-simulator/game/tests/route_display_queries.gd`, its `.tscn` and the `.gd.uid` Godot writes, `driving-simulator/crates/sim-server/examples/route_display.rs`, `driving-simulator/crates/sim-server/tests/scenarios.rs`;
- records the plan review's build verdict on the work log, as AGENTS.md's plan rule requires.

## 2. Design

### 2.1 The bridge (replaces plan 2's §2.1)

**`crates/godot-bridge/src/streets.rs`**
- **`pub fn plan(map: &RoadMap, name: &str, work: &RouteWork) -> Option<RoutePlan>`** counts `Branch::Plan` and calls `RoutePlan::new`. It is the only call of `RoutePlan::new` in production code.
- **`instruction(map, plan: Option<&RoutePlan>, step, off_route, car, work)`** keeps today's order and answers (streets.rs:125–140):
  - off the route: `("route.off", -1)`;
  - no plan: `("", -1)`;
  - a step past the plan: `("", -1)`;
  - otherwise it locates the car on the step's lane, uses the lane's length when `locate_on` finds no point for it (134–138), and calls `plan.instruction`.

  It counts exactly one of `OffRoute`, `NoPlan`, `NoLane` or `Answered`. It also counts `BeyondLane` when it used the lane's length.
- **Where `beyond_lane` comes from.**
  - The lane's length is used wherever the car's position does not fall on its step's lane.
  - That can happen inside a junction while the judge holds the step (judge.rs:773–797), if the car is past the lane's end.
  - Nothing guarantees it at any given junction, and off-route states return before the projection.
  - The measure part records it. Only the sweep requires it.

**`crates/godot-bridge/src/lib.rs`** (1,270 lines, T-2279's getter included)
- **Two new fields on `SimBridge`** (52–64). Both are `Default`, as `#[class(init)]` requires.
  - `route: Option<RoutePlan>`, documented as "the plan of the route the welcome names, on `road`: built once when a simulation starts, dropped with the road".
  - `route_work: RouteWork`.
- **`start_with`** (1027–1046): after `self.road = road` (1040), `self.route` becomes `streets::plan(map, name, &self.route_work)` when there are both a road and a route name, and `None` otherwise.
- **`stop`** (111–117) sets `self.route = None` next to `self.road = None` (116). A failed start runs `stop` first (1034), so it leaves no plan behind.
- **`lose_server`** (1176–1180) keeps the plan, as it keeps the road and the welcome.
- **`instruction()`** (1081–1099) splits its first guard, so each early return is counted:
  - no road or no route name: `NoRoute`;
  - no state: `NoState`;
  - no progress: `NoProgress`.

  It passes `self.route.as_ref()`. The answers are the same as today.
- **`#[func] fn route_next(&self) -> VarDictionary`** returns `{"key": GString, "distance_m": f32}` from one `instruction()` call, built like the dictionaries at 450–455. This is the production getter.
- **`route_instruction` and `route_distance_m`** (888–899) keep their signatures and doc comments, and answer through the kept plan.
- **`mod route_work;`** goes next to `mod streets;` (10).

**`crates/godot-bridge/src/route_work.rs`** (new)
- **Compiled in every build:**
  - `RouteWork`, whose only field, `counts: Cell<[u64; 9]>`, exists only with `test-support`. Without the feature it is a zero-size struct;
  - `Branch`, with nine values;
  - `#[inline] fn count(&self, Branch)`, whose body is empty without the feature.

  Nothing claims these calls cost nothing in the debug build `run.sh` makes. The ordinary timings (§2.6) include whatever they cost.
- **With `test-support` only:**
  - `counts()`;
  - `reference_instruction(map, name, step, off_route, car)`: a copy of today's `streets::instruction` (streets.rs:116–141). It builds its own plan through `RoutePlan::new` and counts nothing;
  - `sweep(map, name, plan, work)`, as in plan 2, described next.
- **The sweep:**
  - **25 points per step** on the step's lane (length L, width w): s = 0, L/4, L/2, 3L/4 and L, each shifted sideways by 0, ±(w/2 − 0.1) and ±(w/2 + 1) m;
  - **5 more points past the lane's ends**, extended along the end's direction because `point_at` clamps (locate.rs:196–212, clamp at 199): from the end at t = 0.5, 3 and 10 m, and back from the start at t = 0.5 and 3 m;
  - **both values of `off_route`** for each point: 60 samples per step;
  - **4 samples for steps with no lane:** the last step + 1 and step 1,000,000, at the route's start point, each with both values of `off_route`.

  Each sample compares the reference with the production `streets::instruction` on the kept plan. The key and the bits of the distance must be the same. The sweep returns the number of samples, how many production answers used the lane's length, and every mismatch with its inputs.
- **`#[cfg(feature = "test-support")] #[func] fn route_work(&self) -> VarDictionary`** returns nine counts by name, since the node was made:
  - `plans`, `no_route`, `no_state`, `no_progress`, `off_route`, `no_plan`, `no_lane` and `answered`;
  - `beyond_lane`, which is a part of `answered`.

  They are never reset, so checks take differences.
- **`#[cfg(feature = "test-support")] #[func] fn route_sweep(&self) -> VarDictionary`** returns `{"samples", "beyond", "mismatches": PackedStringArray}` on the bridge's own road and kept plan.
- **The `cfg` on a `#[func]`.** If it does not register as intended in gdext 0.5.5, the two getters move into a `#[godot_api(secondary)]` block under the same `cfg`. The macro sources are outside the repository, and the reviewer could not verify them. The API check (§2.6) proves which getters each build registers.

**`crates/godot-bridge/Cargo.toml`** gains `[features] test-support = []`, with no `default` entry.
- Cargo.lock records no features, so it does not change.
- The bridge's manifest is not a build-id input (crates/sim-core/build.rs:36–65).

### 2.2 The game: unchanged from plan 2.

### 2.3 run.sh: unchanged from plan 2.

### 2.4 The example that writes the inputs (replaces plan 2's §2.4)

`crates/sim-server/examples/route_display.rs`, run with `cargo run -q --example route_display -- <folder>`.
- **Output folder.** It refuses a folder that is missing or not empty.
- **No display logic.** It holds no copy of the display logic.
- **No new dependency.** It uses only sim-server's existing dev-dependency `district-gen` (crates/sim-server/Cargo.toml:16–18), so Cargo.lock does not change.

It writes:
- **`worlds/district.network`:** the district from `data/worlds/district.toml`, generated and packed as `worlds()` does (crates/sim-server/tests/scenarios.rs:29–51).
- **`cut/district.network`:** `densify(cut_across(network, seeded_cuts(network, 0x5EED_2280, 600)), 1.0)`, in the 60-cut test's order (scenarios.rs:480–485), then packed.
- **Four replays.** Each is recorded by a lockstep `Host` and read back through `GetReplay`, as `replay_after_a_fault.rs:14–55` does.
  - `district-route-clean.replay` and `district-route-traffic-clean.replay`: the two scenarios on `worlds/`.
  - `district-route-off.replay`: district-route-clean's setup on `worlds/`, in three phases:
    1. it plays the scenario's inputs until the car's z is below −230, as district.gd:134 does. In the reviewer's run the quiet drive first passed that point at tick 565;
    2. it then drives with district.gd's lane-keeping rule (186–200) at 30 km/h in the outer lane, x = 4.875, straight through the lights where the route turns left;
    3. it panics unless the car is off the route within 60 s of the switch, and it ends 180 ticks after the first tick off the route.
  - `cut-route-clean.replay`: district-route-clean on `cut/`.

  Each replay is read back with `Replay::from_bytes_on` on the network it was recorded on (crates/sim-core/src/replay.rs:279–293), and its end tick is checked.
- **The off-route ticks of every replay.**
  - Leaving the route is no fault (data/exercises/district_route.toml:1–5), so a clean finish says nothing about it (scenarios.rs:126–137).
  - While recording, the example reads `route.off_route` from every state update.
  - For each replay it writes the number of off-route ticks and every interval as `first-last`, or `none`.
- **`input.txt`**, one fact per line:
  - `file <path> <bytes> <sha256>` for every file the example wrote, and for `data/worlds/district.toml` and the two scenario files it read;
  - `network <worlds|cut> lanes <n> connectors <n> steps <n>`, where steps are the `tour` route's lane steps. The reviewer's in-memory estimate was 13 steps and 47 lanes on the plain district, against 285 steps, 1,330 lanes and 62 connectors on the cut network;
  - `cut seed 0x5EED2280 cuts 600 densify 1.0`;
  - `replay <name> start <t> end <t> off <count> <intervals>`;
  - `off-drive switch <t> first-off <t>`;
  - `on-route district-route-clean <\tick> <yes|no>` for ticks 0, 600 and 1200, where the check's count part pauses.

### 2.5 Rule 13 on the extended network, under D-0184 (replaces plan 2's §2.5)

A new test in `crates/sim-server/tests/scenarios.rs`, `the_quiet_route_drive_is_judged_the_same_on_600_cuts`, beside `every_district_drive_is_judged_the_same_however_the_lines_are_cut` (453–506).

**Setup:**
- it loads district-route-clean with `Scenario::load(&file, worlds())`;
- it builds the 600-cut network the same way the example does;
- it uses the same profile and the same traffic (none), as lines 488–495 do;
- both simulations come from `Sim::new_on` and get the same inputs.

**What it compares at every tick**, keeping both answers:
- **`membership`:** `sim.route().map(|r| r.off_route)` (crates/sim-core/src/lib.rs:514–516);
- **`faults`:** the whole of `sim.faults()`, each fault formatted as the 60-cut test does: `"{kind:?} at {tick} {position:?}"`;
- **`attempt`:** `format!("{:?}", sim.attempt())`.

Steps are not compared: they count lanes, and the cuts multiply the lanes.

**How differences are grouped:**
- For each predicate, consecutive ticks that differ form a run: `(predicate, first tick, last tick, plain answer at the first tick, cut answer at the first tick)`.
- The final faults and attempt, which the 60-cut test compares, are simply the last tick of those same predicates.
- The first differing fault or attempt observation is the first run of `faults` or of `attempt`.

**`PINNED`.** A const list of the runs D-0184 lets the test keep. Each entry names its owning task and its error in its own units. As written, the list is empty.

**After the drive, once every comparison is made:**
1. **Check the list.** `unlisted` holds the runs that are not exactly in `PINNED`, and `gone` holds the `PINNED` entries that were not observed exactly. `assert!(unlisted.is_empty() && gone.is_empty(), …)` reports the seed, the scenario file and both lists, with each run's predicate, ticks and both answers.
2. **Then the expected panic.** Only after that, and only if `PINNED` is not empty, the test calls `panic!("D-0184 expected failure, {task}: {first pinned run}")`. The test then carries `#[should_panic(expected = "<that exact text>")]`.

What this means:
- An unlisted difference fails with its own message, which the expected text does not match.
- A pinned run that changes or disappears fails as `gone`.
- When the fix lands, the pin and the attribute must both be removed, and exact agreement is required again.

**If it fails during the build**, the session stops and reports to the coordinator:
- the seed and the inputs;
- for each predicate's first run: the first divergent tick, both answers and the error.

**Writing a pin.**
- A pin is written only once the coordinator names its task, with the exact run.
- If the difference is the cut just before the start, that task is [T-2316](http://127.0.0.1:4400/t/T-2316) (T-2316.md:62–64).
- Whether the difference joins rule 13's "Not kept yet" list is for [T-2306](http://127.0.0.1:4400/t/T-2306) to decide (T-2306.md:70–73).

**What never changes:**
- Neither the seed nor the cut count changes to make the test pass. Another fixture may only be added beside it.
- On the cut network, the display is compared old against new on that same network (§2.6), whatever this test finds.

### 2.6 The check `route_display_queries` (replaces plan 2's §2.6)

`game/tests/route_display_queries.gd` and its `.tscn`, in run-folder form. Its first lines say what it proves and give its commands: the example's, an ordinary run and a test-support run, as camera_epoch.gd:1–4 does.

**Start, as camera_epoch.gd:19–32 does:**
- **Local home.** `LocalHome.inside()` comes first. Otherwise the check fails with `LocalHome.outside()`.
- **`--run-dir`** must be a folder directly under `local/checks`, existing, not a link, and one where `files/` can still be made.
- **`--input`** must be a folder under `local/checks`, not a link, holding the example's `input.txt`. Before anything else, every file `input.txt` names is checked against its sha256 with `FileAccess.get_sha256` (`setup.input`).
- **`--baseline`**, when given, must be a file under `local/checks`.
- **Setup.** `Engine.max_fps = 120`, which is a cap. Main is created as camera_epoch.gd does, and keeps its settings in memory (main.gd:180–182).
- **The library's identity.**
  - At start the check prints `ROUTE DISPLAY QUERIES LIBRARY <sha256> <modified time>` for `res://../target/debug/libgodot_bridge.dylib` (game/driving_simulator.gdextension:12).
  - It computes both again before it ends, and fails if either changed (`library.changed`).
  - It also prints `sim.build_id()`.
  - The sha256 of `local/worlds/district.network`, the pack main loads, must equal input.txt's `worlds/district.network` (`setup.pack`).
- **The API at each stage.**
  - `--build=ordinary|test-support`.
  - `--methods=` gives the exact set of `route_next`, `route_work` and `route_sweep` that `ClassDB.class_has_method("SimBridge", …)` must find, or `none`. The default is `route_next` for ordinary builds and all three for test-support builds.
  - The runs pass `--methods=none` (run 1), `--methods=route_work` (step A), and the default (step B and the final ordinary build).
  - Any other set fails at once (`api`), naming what was found. Wherever `route_next` is expected, every use of it below is unconditional.
- **Main's state** is read with `_main.get("_route_next")`, which is null on today's main.gd. So the same check runs against both versions of main.gd.
- **Parts** must suit the build: trace and timing need ordinary, and count, measure and sweep need test-support (`parts`).

**The observer.**
- **Where it runs.** It is one handler on `process_frame`, connected before any case starts.
  - In every frame it runs first, before the cases' awaits.
  - It also runs before main's `_process`, which comes after `process_frame` (camera_epoch.gd:159–169).
  - So it sees the frame main finished last.
- **A state is newly drawn** in a frame when both hold:
  - `_main._car.visible` is true;
  - (`_to_epoch`, `_to_tick`) differs from the pair the observer last counted, or it has counted none since the last start.

  This test is exact for two reasons:
  - Main hides the car and assigns that pair outside the state block only in `start_exercise` (main.gd:280–282). Everywhere else it sets them only in the state block (341, 351–352).
  - The server never sends the same (epoch, tick) twice. A tick adds 1 to the tick, and a change of the timeline adds 1 to the epoch (host.rs:410–415, 492–511). So a changed, visible pair means the state block ran.
- **Starts and the check's own calls are bracketed.** Each start (`start_exercise` or the direct start), and each call the check makes to a route getter or to the sweep, is read before and after with `route_work()`. The case asserts what changed inside the bracket:
  - a start gives plans +1 at a route start, +0 otherwise, and no query;
  - a getter call gives exactly its one branch.

  The observer then counts from the reading after the bracket. After a start it also forgets its last pair.
- **In a test-support build, in every frame**, with d as the change of `route_work()` since the observer's last reading:
  - `no_route + no_state + no_progress + off_route + no_plan + no_lane + answered` must equal 1 if a state was newly drawn, and 0 otherwise (`<case>.frame_queries`). `beyond_lane` is a part of `answered` and is not added in;
  - `plans` must be 0 (`<case>.frame_plans`).

  Each failure is kept per case, with the number of wrong frames and the first one: the frame, whether a state was drawn, and what was found.
- **In an ordinary build** the observer only marks newly drawn states, for the trace.
- It runs through every part: starts, loads, playback, finishes, seeks, take-over, reset, refusals and the language switch.

**Waits.** Each runs on `process_frame`, is bounded by 2,400 frames, and fails with `_main._message.text`.
- **After a change of the timeline:**
  - the bridge shows it: `sim.epoch() == e + 1` and `sim.tick() == t`;
  - and main has drawn it: `_to_epoch == e + 1`, `_to_tick == t` and `_car.visible`.
- **Main's pass:** two process frames, so main has finished at least one `_process` since the action.
- **Settled:** after `sim.pause()`, the check calls `save_replay` into `files/settle.replay`.
  - This is the barrier: the server answers the save after every state it sent before the pause, and sends none after it (host.rs:166–172, 426–433).
  - After the barrier, one of two things holds:
    - the timeline is empty: in a live drive, where the first state is tick 1, `sim.tick() == 0` and the car is hidden, so there is nothing to draw;
    - or main has drawn the newest state: `_to_epoch == sim.epoch()`, `_to_tick == sim.tick()` and `_car.visible`.

**Two startup orders, both exercised:**
- **Order A, a drawn state first:**
  1. `start_exercise(…)`;
  2. wait until main has drawn a first live state (`_car.visible` and `_to_tick >= 1`);
  3. pause and settle;
  4. `play_replay`, then wait for main to draw (e + 1, 0);
  5. check that `replay_start() == 0` and that `replay_end()` equals the end tick in input.txt.
- **Order B, paused before the first tick:**
  1. the direct start: `sim.start_world(vehicle, exercise, rules, pack, profile, 1)`, with the vehicle, rules and profile from `_main.started_with`;
  2. in the same frame, `pause` and then `save_replay`.

  How it behaves:
  - A new bridge has a welcome and an empty timeline. The hello is answered with the welcome alone, and a state that arrives before the welcome is dropped (lib.rs:1027–1046, 1248–1256; host.rs:126–141).
  - So after the barrier the timeline is usually empty, and `play_replay` is sent at once, in that same frame.
  - If a tick arrived first, the check waits until main has drawn it, then loads the replay.
  - Either way, it then waits for main to draw (e + 1, 0), and checks the replay's start and end as in order A.
  - It prints which case happened: `startup=empty` or `startup=drawn`.
- **Main's side of a direct start.** The check does what `start_exercise` does for a new world (main.gd:257–262, 280–282):
  - frees `_streets` and `_traffic` and sets them to null;
  - hides `_car`;
  - sets `_to_epoch` and `_to_tick`;
  - on the new main.gd, also resets `_route_next` and calls `_show_instruction()`.
- **Where each order is used.**
  - **Order A:** the quiet, traffic and off replays. The `start_exercise` cases use its first two steps.
  - **Order B:** the cut replay and the count part's case B.

**The finish** opens the fault list and pauses the drive (main.gd:419–425, 490–491). During playback the check closes the list with `_close_fault_list()` (509–520), which resumes the drive, and plays on to the recording's end. In the reviewer's run the quiet drive finished at tick 16,039 of 16,130 and the traffic drive at 16,989 of 17,080.

**Parts in the ordinary build** (default `trace,timing`):
- **trace:** one line per case and tick. Each line holds:
  - the key and the distance from `route_instruction()` and `route_distance_m()`;
  - the distance's f32 bits;
  - the label's visibility, and its text while it is visible.

  Rules for each line:
  - A line is written only when `sim.epoch()` and `sim.tick()` equal main's drawn pair (`trace.state`).
  - Where `route_next` is expected, it must equal the two getters on every line (`trace.route_next`). It is compared, not written, so the file stays comparable with run 1's.

  The cases:
  - **`quiet`, `traffic` and `off`** (order A) **and `cut`** (order B):
    1. load the replay;
    2. record tick 0, resume, and record every newly drawn state until the end tick;
    3. settle, then fill every tick not yet recorded with `play_from(t, e)` and a wait;
    4. make explicit seeks, recorded in a section of their own: tick 0, the end, every tick where the key changes, and 50 ticks from a generator seeded with 2280. Where a seek and the playback share a tick, they must agree.
  - **`changes`:**
    - `start_exercise` for `free` (the training ground), `district` (its free drive) and `district_route` (the quiet copy). For each, at the first drawn state: settle, seek to tick 0 of the drive so far, and record.
    - Then the language switch, while paused on `district_route` at tick 0 with the label shown (`changes.label_shown`):
      1. write a copy of texts.csv into `files/` with a `de` column. Each `route.*` key holds "[de] " plus its English text. All other cells are empty and fall back to English (texts.gd:23–47);
      2. set `_main.texts`, `_main._settings_menu.texts` and `_main._controls_menu.texts` to `Texts.new("en", copy)`;
      3. call `_main.settings.set_value("game", "language", "de")`, wait for main's pass, and record. The label must read "[de] " followed by its earlier text (`changes.label_de`);
      4. set the language back to `"en"`, wait for main's pass, and record. The label must equal its earlier text (`changes.label_en`);
      5. restore all three texts to a fresh `Texts.new()`. settings.gd:1068–1069 does this for two of them; this check also restores the controls menu's.
    - Waiting for main's pass makes both builds comparable: today's main.gd redraws the label at its next pass (line 388), and the new one redraws it at once.
  - `files/route-trace.txt` is written in case-and-tick order. With `--baseline`, it is compared line by line, and the first difference fails, showing both lines.
- **timing:** on `quiet` and `cut`, paused at ticks 600, 2,400, 4,800, 7,200, 9,600, 12,000 and 14,400, each reached by a seek and a wait.
  - It times 21 batches of 200 calls of each path, and writes the median, lowest and highest µs per call, with each tick's key, to `files/timing.txt`. The paths:
    - **the two-getter path**, as main.gd:1080–1087 runs it: `route_instruction()`, then `route_distance_m()` when the key is not empty, then the words looked up and the label's string formatted;
    - **where `route_next` is expected:** `route_next()`, both fields read, the words looked up and the string formatted.
  - These are the costs of one path called from GDScript, not the cost of a frame.
  - The part runs in ordinary builds only, so no counter is timed. The empty `count` calls are included in the timings.

**Parts in the test-support build** (default `count,measure,sweep`). Every failure is printed, and written sorted to `files/failures.txt` as `<case>.<what>`.

- **count**, on `district_route` with the quiet copy and its quiet replay.
  - **Setup check.** It first requires ticks 0, 600 and 1200 of district-route-clean to be on the route according to input.txt (`setup.off_route_tick`). That way every case below has the car on the route.
  - **C1, an order A start:**
    - the start's bracket shows plans +1 and no query;
    - the check's own `route_instruction()` call before any state answers "", with `no_state` +1;
    - until main draws the first state there are 0 queries per frame and the label is hidden. In the frame where the state is drawn there is 1 query, and the label equals the two getters' answer, read in a bracket (`C1.label`);
    - then the quiet replay is loaded in order A.
  - **C4, a settled pause:** 120 frames with no query, no plan and the label unchanged.
  - **C5, two seeks:**
    - `play_from(600, e)` and then `save_replay` straight away, as camera_epoch.gd:96–97 does. `sim.tick()` is 600 before main runs, and main draws it in its next pass;
    - a plain `play_from(1200, e + 1)`;
    - 10 frames after each.
  - **C6, refusals**, at tick 1200, each after `_main._say("")`. Each waits for its words on `_main._message`. Afterwards the epoch, the tick and the label must all be unchanged.
    - `play_from(end + 10, e)`: "replay refused: tick <end + 10> is outside the recording (0 to <end>)" (host.rs:308–319; replay.rs:121, 161–165);
    - `reset()`: "a replay is playing: take over before resetting" (host.rs:174–179);
    - `play_replay` of the traffic drive: words that start "replay refused: it was driven on the road network" and contain "holding other values" (host.rs:231–246, 373–398);
    - `play_from(600, e − 1)`: words that end "choose it again" (host.rs:251–262).
  - **C2, a take-over:** with `_main.autopilot` holding the brake, `take_over()` at tick 1200 is drawn at (e + 1, 1200), and the label's text is unchanged.
  - **C3, a reset and the first live tick after it:**
    - `reset()` is answered at (e + 1, 1200), with `attempt_started_at` unchanged;
    - after `resume()`, the first drawn state whose `attempt_started_at` changed reads 1201, in the same epoch (camera_epoch.gd:106–121);
    - then pause and settle.
  - **C7, exercise changes**, each waiting for a first drawn live state as order A does:
    - `free` and `district`: plans +0;
    - then `district_route` with the quiet copy: plans +1.

    The label is hidden, hidden, then shown.
  - **B, order B:** direct starts on the district with the quiet copy, up to five, until one finds an empty timeline (otherwise `B.empty_never_seen`).
    - Each start's bracket shows plans +1.
    - Then the quiet replay is loaded.
  - **C8, the language, last:** run as in the trace's `changes` case, on B's paused state at tick 0.
    - After main's pass the label reads "[de] " followed by its earlier text, then its earlier text again.
    - The three texts are restored.
  - **What the observer adds.** It holds the counts in every frame of every case above: one query for each newly drawn state, none in any other frame, and no plan between starts.
  - **Output.** `files/count.txt` holds each case's frames, drawn states and changes by branch.
- **measure:** `quiet`, `traffic` and `off` in order A, and `cut` in order B. Each is loaded paused and played to its end, through the finish.
  - For each case it records:
    - the frames;
    - the newly drawn states;
    - the ticks covered;
    - the changes of all nine counts, with the start's plans kept apart.
  - The observer's assertions hold in every frame.
  - The figures go to `files/measure.txt`.
- **sweep:** `route_sweep()`, paused and settled, on the district (after `start_exercise("district_route", <quiet copy>)`) and on the cut network (order B).
  - No mismatch is allowed.
  - `samples` must be 60 × steps + 4, with the step counts from input.txt.
  - `beyond` must be at least 1.
  - Each sweep's bracket must show `answered` = 30 × steps, `off_route` = 30 × steps + 2, `no_lane` = 2 and `plans` = 0.
  - It writes `files/sweep.txt`.

**Ending.**
- A pass prints `ROUTE DISPLAY QUERIES OK <build> <parts> run=<run folder's name>` and calls `quit(0)`.
- A failure prints `ROUTE DISPLAY QUERIES FAIL <ids and reasons>` and calls `quit(1)`.
- There is no window part: nothing this task draws looks different.

**Expected red failures in step A** (today's main.gd, with today's path counted). The session compares `files/failures.txt` with these lists. A red run counts only when they are equal.
- **`--part=count`, 23 ids:**
  - `C1.start_plans`, `C1.frame_queries`, `C1.frame_plans`;
  - for each of C4, C5, C6, C2, C3 and C8: `.frame_queries` and `.frame_plans`;
  - `C7.free.frame_queries` and `C7.district.frame_queries`;
  - `C7.district_route.start_plans`, `C7.district_route.frame_queries`, `C7.district_route.frame_plans`;
  - `B.start_plans`, `B.frame_queries`, `B.frame_plans`.
- **`--part=measure`, 12 ids:** `quiet`, `traffic`, `off` and `cut`, each with `.start_plans`, `.frame_queries` and `.frame_plans`.
- **Why these:**
  - today's main.gd asks in every frame (frame_queries);
  - each ask with a state on the route builds a plan (frame_plans);
  - a start builds no plan (start_plans);
  - `free` and `district` have no route, so they build no plan.
- Any other id means the red run does not count. That includes the label ids, the refusal words, `api`, `setup.*` and `library.changed`.

**Branches no accepted state reaches:**
- **`no_progress`:** route exercises always have progress, and other exercises stop at `no_route` first.
- **`no_plan`:** the server refuses an exercise whose route the network lacks (crates/sim-core/src/lib.rs:221–232), and the bridge builds its plan on that same network.
- **`no_lane`:** a restore past the plan is refused (judge.rs:331–343), and `advance` returns a step of the plan or keeps the old one (route.rs:110–130). The sweep reaches `no_lane` only through its own out-of-range steps.

### 2.7 Work order (replaces plan 2's §2.7)

1. **Before anything.** T-2279 is in review. Start only when no lane is editing the bridge, main.gd or the five pages, and no cargo or Godot from another lane is running. Re-hash the files in §8, and copy the files this task will edit into `before/` (§6).
2. **The example.** Write it and run it into a new `local/checks/route_display_input.XXXXXX`.
3. **The cargo test.** Write it and run it (§2.5). If it fails, stop and report.
4. **The check.** Write it.
5. **Run 1**, on today's ordinary build: `--build=ordinary --methods=none`, parts `trace,timing`. Keep its trace (§6).
6. **Step A:**
   - route_work.rs with the counts only, and the feature;
   - the counted `streets::plan`, called from inside today's `streets::instruction`;
   - the split guard;
   - `route_work()`;
   - run.sh's line 20 (§2.3).

   No kept plan and no `route_next`. main.gd stays as it is.
7. **Run 2**, on step A with `test-support` and `--methods=route_work`, in two fresh folders:
   - `run-2-count`, with `--part=count`;
   - `run-2-measure`, with `--part=measure`.

   Each must exit 1, print its own FAIL line, and have a `failures.txt` equal to its list (§2.6).
8. **Step B:**
   - the kept plan and the new `streets::instruction`;
   - `route_next`;
   - the reference and `route_sweep`;
   - main.gd (§2.2).
9. **Run 3**, test-support with the default methods and parts: its OK line, exit 0, and an empty `failures.txt`.
10. **Run 4**, ordinary with the default methods: `trace,timing` with `--baseline=<run 1>/files/route-trace.txt`. The baseline's sha256 must equal the kept copy's. The run must pass.
11. **The rest.** The regression checks, the recorded drives, the Rust checks and the release check (§5), then the pages (§7).

Runs 2 and 3 replace the library that every run loads. They start only when `pgrep` shows no Godot and no cargo from another lane. The next plain `run.sh` restores the ordinary build (§9).

## 3. Boundaries (D-0098), the bridge's contract, T-2279 and T-2281 (replaces plan 2's §3)

**Modules it binds:**
- **`godot-bridge`:**
  - `lib.rs` owns the plan's lifetime and the getters;
  - `streets.rs` builds the plan and gives the answers;
  - `route_work.rs` holds `RouteWork`, `Branch` and an empty `count` in every build. The counts, the reference and the sweep exist only with `test-support`.
- **`game/main.gd`:** one query per state drawn, and the stored answer.
- **What it uses, unchanged:**
  - `sim_core::route::RoutePlan` (`new`, `lanes`, `instruction`);
  - `RoadMap` (`locate_on`, `length`, `point_at`);
  - the protocol's `RouteProgress` in the state (crates/sim-server/src/convert.rs:208–210).
- **Layers:** nothing moves between layers. The bridge stays a `cdylib` only (its Cargo.toml:10–11), so no crate can depend on it.

**The seam.** It is the getter `route_next() -> {key, distance_m}` for the state shown, plus the pair `route_instruction` / `route_distance_m`. Another binding of a game engine to the protocol must give the same answers from the same states:
- the plan is built once per drive, from the network and the route the welcome names;
- the car is located on its step's lane;
- where its position does not fall on that lane, the distance is measured from the lane's length.

**Data.** Nothing migrates. No protocol, replay, settings, texts or pack format changes.

**Blast radius:**
- **Code:** three bridge files and the bridge's manifest; about six lines of main.gd; run.sh's line 20.
- **New:** one example, one check and one cargo test.
- **Docs:** five pages.
- **What stays the same:** no sim-core or road-network source changes, and neither does Cargo.lock. So the build id and every recorded drive stay the same (build.rs:36–65).
- **Size:** `lib.rs` grows from 1,270 lines to about 1,330, which is under the 1,500-line guide. The module table's 1,218 lines is from 2026-12-10.

**Rule 2** (docs/driving-simulator/system-model.md:80–87):
- the kept plan is a pure function of the network and the route's name, and both are fixed for the drive;
- the answer is drawn from the state the server sent;
- the bridge decides nothing that a drive's outcome depends on. It reads the files that a start or the menu names, and forwards the player's input and the timeline's changes as they are.

**The contract** goes into docs/driving-simulator/modules.md after `### Contract — sim-core/drawn` (163–179), following the page's form (111–124):

> ### Contract — godot-bridge
>
> - **Owns:** `crates/godot-bridge/`, [the bridge](sim-game/drive.md#the-bridge), and its node class `SimBridge`. The node
>   starts the simulation's server on a thread of its own, sends it the player's input and the changes of the
>   timeline, keeps the timeline of the server's answers and gives the game's scripts what to draw. Its `streets.rs`
>   turns the road network into Godot's types and gives the route's next instruction. Its `route_work.rs` names that
>   work's branches in every build and counts them only in a build with the feature `test-support`.
> - **Exposes:** to the scripts under `game/`, as the node's methods:
>   - the controls: `start` and `start_world`, `stop`, `send_input` and `press`, `reset`, `pause`, `resume`,
>     `play_replay`, `play_from`, `play_moment`, `take_over` and `save_replay`, and `poll`, `take_events` and
>     `take_error`;
>   - the state shown: each getter that answers from the newest state of the timeline and changes only with it. That
>     is the car, its wheels and lamps, the cluster, the faults with both speeds of a contact (`fault_speeds_kmh`), the
>     lights, the other road users and [the route's next instruction](sim-game/drive.md#the-routes-answers)
>     (`route_next`, or its two parts, `route_instruction` and `route_distance_m`);
>   - the drive's setup, from the welcome: the vehicle's drawing, the exercise's shapes, the rules, the world and the
>     build;
>   - the road network, fixed for a drive: lanes, areas, stop lines, signal heads, signs, streets and the route's line
>     (`route_points`);
>   - for the menu, reads of files that start nothing: `exercise_has_traffic` and `vehicle_files`;
>   - only in a build with `test-support`: `route_work`, the route plans built and the answers by branch since the node
>     was made, and `route_sweep`, the answers against a reference.
> - **Depends on:** `godot`; sim-core (the configuration, the road network and `route::RoutePlan`), sim-protocol (the
>   messages and the timeline) and sim-server (the server in real time on its thread, and the traffic's setup).
> - **Must never know:** anything a drive's outcome depends on. It decides no fault, progress, finish or change of the
>   timeline (rule 2 of [the system model](system-model.md#the-game)). It reads the files a start or the menu names and
>   forwards the player's input and the timeline's changes as they are. The input map, the cameras, the words, the
>   units and the screens belong to the scripts.
> - **How it is replaced:** by another binding of a game engine to the same protocol that gives the same answers from
>   the same states. The route's answers come from `sim_core::route::RoutePlan`, built once a drive from the network
>   and the route the welcome names.
> - **Enforced by:** Cargo, since the crate is a `cdylib` only and no crate can depend on it. Also
>   `game/tests/route_display_queries.gd`, which proves that the debug library `run.sh` builds without `test-support`
>   has `route_next` and neither `route_work` nor `route_sweep`. The crate has no tests of its own, and review keeps
>   the rest.

The heading's anchor is `#contract--godot-bridge`, under the rule at docs/awsmdb/modules.md:156–161.

**Rule 9 is bent, and both pages record it (§7).**
- The test-only getters are switched on by the build command, not through dev-dependencies.
- The reason: Godot loads the library that `cargo build` makes, and dev-dependencies never apply to that build.
- Rule 12 (docs/awsmdb/modules.md:225–228) requires the shared page to record it. The simulator's page gives the detail.

**T-2279 lands first; that is settled.**
- [T-2279](http://127.0.0.1:4400/t/T-2279) is in review. It documented its getter on drive.md (182–185) and left modules.md alone (project/reviews/T-2279/plan-4.md:142–147).
- So this contract names `fault_speeds_kmh` in the state-shown item.
- The README count starts from its line 144 as it stands: 25 checks, 22 of them without a screen. The new table row goes after `contact_details`'s row (checks.md:99).

**[T-2281](http://127.0.0.1:4400/t/T-2281)** starts after this task (T-2281.md:58; the registry relation is relates_to).
- It changes the map's route ribbon (`route_points`, game/streets.gd:143–174).
- It may read the kept plan instead of building another.

## 4. Performance (measured, not assumed), authorization, privacy (replaces plan 2's §4)

**Today, per frame, in every frame with a simulation, paused or not:**

| what is shown | queries | plans built |
|---|---:|---:|
| no state yet | 1 (`no_state`) | 0 |
| no route: training ground, free drive | 1 (`no_route`) | 0 |
| off the route | 2 | 0 |
| on the route | 2 | 2 |

**After:**

| event | queries | plans built |
|---|---:|---:|
| a route exercise starts | 0 | 1 |
| any other start | 0 | 0 |
| each state main draws | 1 | 0 |
| a frame with no new state, a pause, a refusal, a language change | 0 | 0 |

**Rates:**
- In steady play the server makes 60 ticks a second (`TICKS_PER_SECOND`, crates/sim-core/src/lib.rs:64). Main draws at most one state per frame, the newest it has.
- So steady play asks at most once per tick and once per frame.
- Each accepted change of the timeline gives one more state to draw, paused or not: a replay loaded, a seek, a take-over or a reset. So 60 a second is not a maximum.
- Today's code asks once or twice in every frame, whatever happens. At the cap of 120 frames a second, a route drive asks up to 240 times a second and builds up to 240 plans.
- The figures that count are the measured ones: frames, drawn states, plans and queries by branch (§2.6, measure).

**The work of one answer** is unchanged:
- `locate_on` scans every segment of the step's lane (locate.rs:235–243, `nearest` from line 454);
- a walk then runs from the step to the next junction, testing the lanes beside each step (route.rs:193–200, 228–255);
- on the last stretch, `to_end` walks it again (180–191).

No bound is claimed for this work. The timing part measures its cost.

**Timing** is the cost of one path called from GDScript in the ordinary debug build, getting and using both fields. It is not a frame's cost, and no frame time is claimed.

**Memory:**
- One `RoutePlan` per drive holds 12 bytes of elements per lane step: a 4-byte `LaneId` and an 8-byte `Option<ConnectorId>` (route.rs:19–26; crates/road-network/src/lib.rs:27–28).
- At 285 steps that is 3,420 bytes, the element payload only.
- Both vectors grow by pushing (route.rs:84–97), so their capacity may reach 512 elements at 285 steps, about 6 KB. Two vector headers and `end_s` come on top.
- None of this is measured.

**The extended network** is the district's own geography cut into more pieces, not a longer trip. `input.txt` gives both networks' lanes, connectors and lane steps, and every replay's off-route intervals.

**Hot path:**
- The change runs on Godot's main thread, in `_process`. The server's thread is untouched.
- sim-core's judge builds its own plan on the server's thread:
  - on each tick where it judges an unfinished route goal (judge.rs:362–364, 598, 773–777);
  - when it checks a restore (331–343).

  That is sim-core's work and out of scope ("Not in it", T-2280.md:65–67).

**The figures**, published with command, machine and date (rule 12, system-model.md:179–183):
- **from run-2-measure and run 3:** frames, drawn states, plans and queries by branch, for the quiet, traffic, off-route and cut drives;
- **from runs 1 and 4:** µs per call of each path, at seven ticks on the district and on the cut network.

**Authorization and privacy:**
- This is a single-player game on the player's machine. The server runs inside the game's process, with no account and no network.
- Recordings hold build, rules and world data beside the inputs and snapshots (replay.rs:34–50, 232–257). Who can read them depends on file-system permissions.
- The example writes only in the folder it is given, which must be empty.
- The check writes only in its run folder's `files/`.
- `run.sh` writes, as it does for every check, the generated district, the Godot home and the import caches (run.sh:20–31).
- The `test-support` build is only for checks:
  - the API check proves that the debug library `run.sh` builds without the feature lacks the test getters;
  - no release library is distributed, and §5's strings check covers only one release build.

## 5. Tests and checks (replaces plan 2's §5)

**Named tests:**
- **`game/tests/route_display_queries.gd` / `.tscn`:**
  - red first in run 2, where each part fails with exactly its listed ids (§2.6);
  - green in run 3;
  - run 4's trace equals run 1's byte for byte. That is acceptance item 2.
- **`the_quiet_route_drive_is_judged_the_same_on_600_cuts`** (crates/sim-server/tests/scenarios.rs): a rule-13 guard on the new fixture under D-0184. It is not red first (§2.5).

**Commands**, from `driving-simulator/`. Each run uses a fresh folder and saves its exit code separately:

```sh
mkdir -p local/checks
input="$(mktemp -d "$PWD/local/checks/route_display_input.XXXXXX")"
nix develop .. --command cargo run -q --example route_display -- "$input"; echo "exit=$?" > "$input.exit"
run="$(mktemp -d "$PWD/local/checks/route_display_queries.XXXXXX")"
./run.sh --headless --log-file "$run/check.log" res://tests/route_display_queries.tscn --quit-after 400000 -- --run-dir="$run" --input="$input" --build=ordinary --methods=none; echo "exit=$?" > "$run/exit.txt"
run="$(mktemp -d "$PWD/local/checks/route_display_queries.XXXXXX")"
BRIDGE_FEATURES=test-support ./run.sh --headless --log-file "$run/check.log" res://tests/route_display_queries.tscn --quit-after 200000 -- --run-dir="$run" --input="$input" --build=test-support --methods=route_work --part=count; echo "exit=$?" > "$run/exit.txt"
```

- **Variants:**
  - `run-2-measure` repeats the last two lines with `--part=measure`;
  - run 3 repeats them without `--methods` and `--part`;
  - run 4 repeats the ordinary pair without `--methods` and with `--baseline=<run 1>/files/route-trace.txt`.
- **A run passes** only with its own `ROUTE DISPLAY QUERIES OK … run=<its folder>` line in its own log, plus exit 0. A scene that hits `--quit-after` exits 0 with no OK line (checks.md:67–69).
- **A red run counts** only with exit 1, its own FAIL line, and a `failures.txt` equal to its list.
- **Run times, which are estimates:**
  - an ordinary run plays four replays in real time at 60 ticks a second: 16,130 + 17,080 + 16,130 ticks plus the off-route drive, about 14 minutes. With the seeks and the timing it takes about 20;
  - `run-2-count` takes about 3 minutes, `run-2-measure` about 15, and run 3 about 18;
  - the frame limits leave room at the cap of 120.

**Regression checks.** Each uses its command from checks.md, and needs its own OK line and exit 0:
- `district`: reads `route_instruction` (district.gd:126–156);
- `drive_help_bindings`: the help beside the label (drive_help_bindings.gd:49);
- `practice_profile_text`: route drives and the reminder's fit;
- `zebra_follows_road`: a route drive (zebra_follows_road.gd:40);
- `exercise_change`;
- `camera_epoch`: the state block's jumps;
- `settings`: the language;
- `contact_details` (T-2279's): a replay, a seek and a take-over through the state block.

**Also:**
- `cargo fmt --check`.
- `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo clippy -p godot-bridge --features test-support -- -D warnings`.
- `cargo test --workspace --no-fail-fast`.
- The 38 recorded drives (§6).
- `rg -n 'RoutePlan::new' crates/godot-bridge/src` must show exactly two lines: `streets::plan`, and the reference under `test-support`. Today it shows one, streets.rs:128.
- **The release check.** Otherwise the evidence covers only the debug library (gdextension:12–13).
  - Run `cargo build --release -p godot-bridge`. Then `strings target/release/libgodot_bridge.dylib | grep -c -e route_sweep -e beyond_lane` must print 0.
  - As a control, the same command on the test-support debug library must print more than 0.
  - This covers the code as it was built that day. Any future distribution must check again.
- The documentation lint after each page: `node --import tsx scripts/docs-lint.ts`, run from project-tracker inside `nix develop` (docs/tooling/tracker/docs-lint.md:50–67).
- `track check`.

## 6. Evidence and the recorded drives (replaces plan 2's §6)

All evidence goes to `/Users/visortelle/.local/state/awsmdb-sim-extra/codex/T-2280/`:
- **`before/`:** copies of lib.rs, streets.rs, the bridge's Cargo.toml, run.sh and main.gd, taken before step A, with their sha256 values. route_work.rs is new, so it has no copy.
- **`input/`:** `input.txt` and the example's exit code.
- **`run-1/`, `run-2-count/`, `run-2-measure/`, `run-3/` and `run-4/`**, each holding:
  - `check.log` and `exit.txt`;
  - `files/*.txt`: `route-trace.txt` (runs 1 and 4), `timing.txt`, `count.txt`, `measure.txt`, `sweep.txt` and `failures.txt`;
  - `identity-before.txt` and `identity-after.txt`;
  - in the two `run-2-*` folders, also `expected-failures.txt` and `expected-failures.diff`, which must be empty.
- **`identity-*.txt`**, written by a script file run with bash (the tool shell is zsh), before and after each run. Each records:
  - the sha256 and modification time of `target/debug/libgodot_bridge.dylib`. After the run, they must equal the check's LIBRARY line at both start and end;
  - `sim.build_id()` from the log;
  - a sha256 over the build id's inputs, with `rustc -V` run inside `nix develop`. The inputs are every `.rs` file under sim-core/src and road-network/src, both manifests, Cargo.toml, Cargo.lock and sim-core/build.rs (build.rs:36–65);
  - sha256 sums over `crates/sim-server/src`, `crates/sim-protocol/src` and `crates/godot-bridge`;
  - the sha256 of main.gd, streets.gd, fault_list.gd, texts.gd, texts.csv, run.sh, and the check's `.gd` and `.tscn`;
  - the sha256 of `local/worlds/district.network`, which run.sh writes (21–23). It must equal input.txt's `worlds/district.network`;
  - `pgrep -fl` for Godot and cargo.
- **The kept baseline.** Run 1's `route-trace.txt` is copied here with its sha256. Run 4 uses the copy in `local/checks` only if both sums agree.
- **A pair is compared only on the same inputs.** The pairs are:
  - runs 1 and 4: trace and timings;
  - `run-2-count` with run 3's count part, and `run-2-measure` with run 3's measure part;
  - the drives before and after.

  Within a pair, every identity must match except this task's own files. For those files, `diff -u before/<file> <file>` (saved as `run-4/task.diff`) must hold only this task's hunks. Otherwise the session stops and reports to the coordinator. Run 1 cannot be taken again without removing this task's hunks.
- **`cargo/`:** the cargo test's output, the clippy, fmt and workspace logs, and the release check.
- **`checks/`:** each regression check's log and exit code.
- **`drives/before/` and `drives/after/`:** every `data/scenarios/*.toml` run through `sim-headless <file> --check`.
  - Network scenarios read their pack from `local/worlds`, sim-headless's default (sim-headless.rs:8–13).
  - `before` is taken just before step A, and `after` just after step B.
  - `diff -r` must come back empty, which also shows that the build id did not move.
  - The loop is a script file.

## 7. Pages and handoff draft (replaces plan 2's §7)

The sizes below are `docs.size`, measured at 11:06 with T-2279's hunks in. Every page must stay under 20,000 (`PAGE_BUDGET`, docshape.ts:39). After each page, run the documentation lint, then `project-tracker/track docs touch T-2280 tech <page>` for all five pages.

**docs/awsmdb/modules-standing.md** (12,248 now; about 12,450 after). The simulator's bullet (184–188) becomes:

> - **The driving simulator keeps four of these rules only in part.** Its single-file modules have no directory of
>   their own (rules 1 and 13), and its layer order is enforced only at the traffic's boundary, the drivetrain's and
>   the drawing's (rule 15). Its five module contracts are written by hand on its own module page (rule 1). A tooling
>   task would end those three. Its bridge's test-only getters are switched on by the build command, not through
>   dev-dependencies (rule 9): Godot loads the library that `cargo build` makes, which dev-dependencies never reach.
>   The reasons, and that tooling task, are on
>   [the simulator's module page](../driving-simulator/modules.md#the-exceptions-in-force).

- It keeps the bullet form that tools/health/modules.py reads (346–356): a "- " start and indented continuation lines.
- It contains none of the words in that script's size-exception pattern (265).
- Its longest sentence has 28 words.

**docs/driving-simulator/modules.md** (11,823 now; about 14,800 after):
- **Lines 39–40:** "four modules' contracts: the two the split made, the drivetrain's and the drawing's" becomes "five modules' contracts: the two the split made, the drivetrain's, the drawing's and the bridge's".
- **After line 179:** the contract from §3.
- **"The exceptions in force":**
  - line 183: "Three of them" becomes "Four of them";
  - after the third bullet, a fourth:
    > - **The bridge's test-only getters are switched on by the build command, not through dev-dependencies** (rule 9).
    >   Godot loads the library that `cargo build` makes, and dev-dependencies never apply to that build.
    >   `BRIDGE_FEATURES=test-support ./run.sh` builds it with the feature for
    >   [the route check](sim-game/checks.md#the-checks-without-a-screen), which proves that the debug library built
    >   without it has neither getter.
  - lines 192 and 195: "four" becomes "five";
  - line 198: "A tooling task would end all three" becomes "A tooling task would end the first three".

**docs/driving-simulator/sim-game/drive.md** (13,514 now; about 15,200 after):
- **"The bridge" (48–65):**
  - after 50–52, add: "Its contract is on [the module page](../modules.md#contract--godot-bridge).";
  - in 63–65, "and the road network" becomes "the road network and the route's plan".
- **A new `### The route's answers`** after "What is shown, and which events count" (73–83):
  > The bridge builds the route's plan once, when a simulation with a route starts, from the road network and the
  > route the welcome names. `stop` drops it. A replay, a rewind, a take-over or a restart keeps it, since the server
  > refuses any of another setup.
  >
  > `route_next` gives the key of the next instruction's words and its distance for the state shown, in one call. Off
  > the route it gives `route.off` and −1, and without a route or a state "" and −1. Where the car's position does
  > not fall on its step's lane, as past the lane's end inside a junction, the distance counts from that lane's end.
  > `route_instruction` and `route_distance_m` give the two parts.
  >
  > The game asks once for each state it draws and keeps the answer, and redraws the words when the language
  > changes. A frame without a new state, a pause or a refused change asks nothing. A build with the feature
  > `test-support` counts the plans and the answers by branch for [the route check](checks.md#the-checks-without-a-screen).

  The subsection ends with the measured figures, with their command, machine and date: frames, drawn states, plans and queries by branch, before and after, and µs per path call.
- **"The display" (160–161):** "...shows with its distance" gains ", asked once for each state shown ([the route's answers](#the-routes-answers))".

**docs/driving-simulator/sim-game/checks.md** (18,085 now; about 19,100 after). The commands stay in the check's first lines, so the page grows by about 1,000:
- **"Running a check" (43–46),** one sentence: "With `BRIDGE_FEATURES=test-support` before `./run.sh`, the bridge is built with the test-only getters one check needs, in place of the library every run loads, so run it when no other check runs."
- **After line 65:** "`route_display_queries` reads its inputs from the folder given with `--input`."
- **The options (71–73):** "`--build`, `--methods`, `--part`, `--input` and `--baseline` choose the route check's build, the getters it expects, its parts, its inputs and the trace it compares with."
- **A table row after `contact_details` (99):** "| `route_display_queries.tscn` | run folder, 400,000, or 200,000 with `BRIDGE_FEATURES=test-support` | The route's answer is asked once for each state main draws, and its plan built once a drive. A `test-support` build counts both by branch in every frame. The game's build compares every answer and label with a trace of the earlier code. Its commands are in its first lines. |"
- **"What the checks measured" (189):** "The route check's counts and timings are on [the drive page](drive.md#the-routes-answers)."
- If the page would pass 19,800, the options sentence moves into the check's first lines too.

**docs/driving-simulator/sim-game/README.md** (19,607 now): line 144 changes from "25 checks … 22 run without a screen" to 26 and 23. The length stays the same.

**docs/driving-simulator/system-model.md is not changed** (19,930). A divergence found under §2.5 goes to the coordinator.

**Handoff draft.**

*What:*
- The bridge keeps the route's plan for the whole drive. It is built once at start and dropped by `stop`.
- `route_next` gives the instruction's key and distance in one call. `route_instruction` and `route_distance_m` keep their signatures.
- main.gd asks once for each state it draws and keeps the answer. It redraws the label on a change of language and hides it at each start.
- The feature `test-support`, off by default, adds `route_work` (plans and answers by branch) and `route_sweep` (answers against today's code). `run.sh` builds it when `BRIDGE_FEATURES` is set.
- New: the example `route_display`, the check `route_display_queries`, and the cargo test `the_quiet_route_drive_is_judged_the_same_on_600_cuts`.
- Pages:
  - the bridge's contract and the rule-9 exception on the module page;
  - the exception on the shared page;
  - the route's answers, with figures, on the drive page;
  - the check on the checks page, and the README's count.

*How verified:*
- **Red first:** `run-2-count` failed with exactly its 23 ids, and `run-2-measure` with exactly its 12. Each had its own folder, log and exit 1.
- **Green:** run 3 passed count, measure and sweep. In every frame of every case there was one query per drawn state and no plan between starts.
- **Trace:** run 4's trace equals run 1's byte for byte: <n> lines over four replays, the exercise changes and a language switch.
  - `route_next` equals the two getters on every line.
  - The translated and restored labels held.
- **Startup:** order B found an empty timeline in <k> of <m> direct starts. Every load answered at the next epoch's tick 0.
- **Sweep:** no mismatch in <n> and <m> samples, with <k> answers past a lane's end.
- **API:** none, then `route_work`, then all three, then `route_next`, each as expected.
- **Library and inputs:** the library's sha256 stayed the same through each run, the build id is <id>, and the identities match within each pair.
- **Figures:** <table>, measured on <date> on <machine> with the debug build `run.sh` makes, at a cap of 120 frames a second, with no other build or check running.
- **Rule 13:** the 600-cut test passed. Or: only the pinned D-0184 run <run> differed, linked to <task>.
- **Release:** the release library holds neither test getter's name.
- **Regression checks:** all eight printed OK and exited 0.
- **Rust:** fmt, both clippy runs and the workspace tests pass.
- **Recorded drives:** the 38 drives are byte-identical, on the same build inputs.
- **Docs:** the documentation lint and `track check` pass.

*Skipped:*
- The judge's own plan (judge.rs:773–777): out of scope.
- `no_progress`, `no_plan` and `no_lane` cannot come from a state the server accepts. The sweep reaches `no_lane` through its own out-of-range steps. `no_plan` is never reached.
- The release library was checked once, by its strings. There is no distribution to check yet.
- No window part.
- The module table's 1,218 lines for lib.rs (measured 2026-12-10) is not measured again.

## 8. Citations and hashes (replaces plan 2's §8)

The first 16 hex characters of each file's SHA-256, taken on 2026-12-13 at 11:04 CET. Paths are under `driving-simulator/` unless they start with `docs/`, `project/`, `project-tracker/` or `tools/`.

| hash | file | lines cited |
|---|---|---|
| f8d0a984c5aa789b | crates/godot-bridge/src/lib.rs | 10, 52–64, 111–117 (116), 450–455, 629–638, 662–666, 878–899, 961, 970–1022, 1027–1046 (1034, 1040), 1077–1079, 1081–1099, 1176–1180, 1240, 1248–1256 |
| d1fb2d9a1b4923b4 | crates/godot-bridge/src/streets.rs | 7, 116–141 (125–140, 128, 134–138) |
| 3082db9976920926 | crates/godot-bridge/Cargo.toml | 10–11 |
| 1d4c39c35a289de0 | Cargo.lock | no features recorded |
| e6bd34d71d859b97 | Cargo.toml | build-id input |
| ebfb3de7fd235d0c | run.sh | 20, 21–23, 25–31, 33–65 |
| f877aa25933df47f | game/driving_simulator.gdextension | 12–13 |
| 13f9677899b5295c | game/main.gd | 65, 90, 106, 121–122, 146, 180–182, 224–291 (257–262, 280–282), 325–404 (333–358, 341, 351–352, 388), 419–425, 490–491, 509–520, 1050–1070, 1079–1087 |
| 9637556578eb046e | game/streets.gd | 143–174 |
| 8a82d8077f1d68e8 | game/texts.gd | 23–47 (41), 70–78 |
| 280163c7a42efb26 | game/settings.gd | 393–394 |
| 0dff52984d2aa5d0 | game/local_home.gd | inside, outside |
| 78f59ef2563611a2 | game/fault_list.gd | T-2279's change |
| 34eeb3df43e9cb5b | crates/sim-server/src/host.rs | 84, 126–141, 166–172, 174–179, 180–185, 225–230, 231–246, 251–262, 277–295, 308–319, 373–398, 410–415, 426–433, 492–511 |
| 3f127eeb01e189b0 | crates/sim-server/src/lib.rs | 128–179 |
| 9d4a65bffa36f3ad | crates/sim-server/src/convert.rs | 208–210 |
| 73d6cdf27ebd06dc | crates/sim-server/src/scenario.rs | `Scenario::load` |
| bfef682dd824b23e | crates/sim-server/src/bin/sim-headless.rs | 8–13 |
| 3061cec24495432c | crates/sim-server/Cargo.toml | 16–18 |
| e7d807ffc522ac51 | crates/sim-server/tests/scenarios.rs | 29–51, 126–137, 453–506 (480–485, 488–495) |
| 0b7253e6a9e814cf | crates/sim-server/examples/replay_after_a_fault.rs | 14–55 |
| afde8de7780ec0c8 | crates/sim-protocol/src/timeline.rs | 34–39, 46–63 |
| cb07876ff8351980 | crates/road-network/src/locate.rs | 196–212 (199), 235–243, 454 |
| b58b53b5b10b741d | crates/road-network/src/transform.rs | `seeded_cuts`, `cut_across`, `densify` |
| c92938e7ab7494b0 | crates/road-network/src/lib.rs | 27–28 |
| ff7b276aebb2736a | crates/sim-core/src/route.rs | 19–26, 76–104 (84–97), 110–130, 180–191, 193–200, 228–255 |
| db52d0d2f0950f6f | crates/sim-core/src/judge.rs | 331–343 (340), 362–364, 598, 773–797 (776) |
| 05ee9e4c31b0b1de | crates/sim-core/src/lib.rs | 64, 221–232, 504–516 |
| 8803f3c8afe3674d | crates/sim-core/src/replay.rs | 34–50, 121, 161–165, 232–257, 279–293 |
| 9712426fc0e0465d | crates/sim-core/build.rs | 36–65 |
| b3fe808822b33529 | game/tests/camera_epoch.gd | 1–4, 19–32, 96–97, 106–121, 159–169 |
| 9b2cb095e90f9418 | game/tests/district.gd | 126–156 (134), 186–200 |
| b0595d3527fcb61b | game/tests/district_route_quiet.toml | whole |
| 8d39fb627f681648 | game/tests/settings.gd | 1012–1070 (1068–1069) |
| fc91043e0f7fed4d | game/tests/drive_help_bindings.gd | 49 |
| 4477df582d11f15f | game/tests/zebra_follows_road.gd | 40 |
| bb37b675d0143a75 | game/tests/practice_profile_text.gd | regression check |
| 8d75a6f22eff905f | game/tests/exercise_change.gd | regression check |
| 616295cac8f6ee53 | data/scenarios/district-route-clean.toml | inputs |
| fb7aef47d464f11c | data/scenarios/district-route-traffic-clean.toml | inputs |
| 7b54b18e86841ac3 | data/text/texts.csv | 1, 18–32, 102 |
| 2bac9a97c99ff21f | data/exercises/district_route.toml | 1–5, 17 |
| 8d340d15bfc1dc7e | docs/driving-simulator/modules.md | 39–40, 61, 111–124, 163–179, 181–200 (183, 192, 195, 198) |
| 2bce22ea52e761f2 | docs/driving-simulator/sim-game/drive.md | 48–65 (50–52, 63–65), 73–83, 160–161, 182–185 |
| 462bad35431dcb74 | docs/driving-simulator/sim-game/checks.md | 43–46, 64–65, 67–69, 71–73, 99, 118–129, 189 |
| c12f5cc557af2e6e | docs/driving-simulator/sim-game/README.md | 144 |
| d423c6f88957012a | docs/driving-simulator/system-model.md | 80–87, 179–183 (size 19,930) |
| 0ff14b074a9d2f58 | docs/awsmdb/modules.md | 156–161, 205–210, 225–228 |
| 19ff01e64497d359 | docs/awsmdb/modules-standing.md | 152, 184–188 |
| 1160061c9fa80a6d | docs/tooling/tracker/docs-lint.md | 50–67 |
| 45d360bf3a92faf1 | project-tracker/packages/core/src/docshape.ts | 39 |
| 66f796bdbe9665ab | tools/health/modules.py | 265, 346–356 |
| be235ee40d93a091 | project/tasks/T-2280.md | 55–57, 61–63, 65–67 |
| d7170d752005d7cb | project/tasks/T-2281.md | 15, 58 |
| 03757439d2ba30a7 | project/tasks/T-2279.md | status review |
| abeee6ab29e90376 | project/tasks/T-2316.md | 62–64 |
| 2766e767aeaa6c18 | project/tasks/T-2306.md | 70–73 |
| c057e80e458f7fe4 | project/decisions/D-0184.md | 30 (interim rule 13) |
| 361a035d0eec06cc | project/reviews/T-2280/plan-2.answer.json | whole |
| 4f03a3d96782b296 | project/reviews/T-2280/plan-2.md | §2.2, §2.3 kept |
| e5edb523d6dd3a31 | project/reviews/T-2279/plan-4.md | 47, 142–147 |
| dd2a02fd6ed812d8, 5a6fd6bd31a79c50, fd4c707bcc7f44d1, bcf08f63c64d77fa, cce54956bcce1e76, 15082fc51799b00d, 76b4ce4db0e1d669, 5dfc37c33cf07552, 01a22a88d5e9ffa7, b3c7bd0839e11f73, 6591731d5985d293, cee7f55cdc1ab006 | project/tasks/T-2262, T-2264, T-2265, T-2276, T-2277, T-2296, T-2307, T-2321, T-2322, T-2325, T-2088, T-2269 | all in review; linked paths |
| 43fa60a4016e259d | ~/.cargo/registry/…/godot-macros-0.5.5/src/class/data_models/func.rs | 160–164, 178–180 (outside the repository) |
| 9add0135e47b29e3 | ~/.cargo/registry/…/godot-macros-0.5.5/src/util/mod.rs | 301–305 (outside the repository) |

Compared with plan 2, T-2279's build changed lib.rs, texts.gd, fault_list.gd, texts.csv, drive.md, checks.md, the sim-game README and T-2279.md. Every value above was taken today.

## 9. Risks (replaces plan 2's §9)

1. **A second construction elsewhere.**
   - The count sits in `streets::plan`, the one production call of `RoutePlan::new`. `rg` must show only it and the reference.
   - The observer asserts +1 per route start and 0 in every frame until the next start.
   - The judge's plan belongs to sim-core.
2. **Merged ticks and timeline changes.**
   - Main draws the newest state once.
   - The observer counts drawn states from main's fields, using visibility, and asserts no query for an unchanged state.
   - Frames and drawn states are reported separately.
   - 120 frames a second is a cap, and the durations are estimates.
3. **The fixture.**
   - It is finer subdivision, not a longer trip.
   - Its counts and off-route intervals are published.
   - The display is compared old against new on the same network, separately from the rule-13 result.
4. **The dictionary's cost.**
   - It is timed with both fields used, in the ordinary build, as a path cost rather than a frame cost.
   - Memory is labelled as element payload, and the rest is estimated.
5. **The shared debug library.**
   - Another lane's build can replace it after the API check, and a build with the same API passes that check.
   - The library's hash at start and end catches this, as do the identities before and after.
   - Runs 2 and 3 start only after `pgrep` shows nothing. A mismatch voids the run.
6. **The release library.**
   - run.sh never builds it.
   - The claim covers only the debug library, plus one strings check on a release build.
   - A distribution must check again.
7. **The cut drive may leave its route** (the class of problem T-2316 describes).
   - The example and the cargo test report it.
   - The trace and the figures include those states, by branch.
8. **The startup race.**
   - Order B handles both outcomes.
   - The count part needs one empty timeline in five tries. On a busy machine all five may race, which fails the run rather than letting it pass.
9. **A case off the route would change the red lists.** The count part refuses to run unless ticks 0, 600 and 1200 are on the route.
10. **Concurrent edits.**
    - T-2279's review or another lane may still change lib.rs, main.gd, texts.csv or the pages.
    - The identities and the `before/` diffs catch it.
    - Edits are located by content.
11. **Real time.**
    - An ordinary run takes about 20 minutes.
    - A closed lid or an empty battery stops it, so check `pmset -g batt` first.
12. **The check reaches into main.**
    - It uses `_to_epoch`, `_to_tick`, `_car`, `_streets`, `_traffic`, `_instruction`, `_say`, `_message`, `_close_fault_list`, `_route_next`, `texts`, `_settings_menu`, `_controls_menu`, `settings`, `started_with` and `autopilot`, as camera_epoch and settings already do.
    - The direct start copies main.gd:257–262 and 280–282, and names those lines, so a change to them shows up in review.
13. **The trace is large.**
    - It is about 54,000 lines, a few MB, kept in `local/checks` (which git ignores) and in the evidence folder.
    - `settle.replay` is overwritten each time it is written.

---

# Appendix: plan 2 sections kept unchanged (copied verbatim from plan 2)

### 2.2 The game

`game/main.gd`:
- **New field:** `var _route_next := {"key": "", "distance_m": -1.0}` next to `_instruction` (106), documented as "the route's answer for the state shown, asked once per state".
- **State block** (333–358): after the traffic update (357–358), add `_route_next = sim.route_next()` and `_show_instruction()`. The call at 388 is removed.
- **`_show_instruction()`** (1079–1087) reads `_route_next["key"]` and `_route_next["distance_m"]` instead of the two getters. The rule and format are unchanged:
  - an empty key hides the label and leaves its text as it was;
  - a negative distance shows the words alone;
  - otherwise the label reads `"%s   (%d m)"`, rounded with `roundi`.
- **`start_exercise`:** after `_to_tick = sim.tick()` (282), reset `_route_next` and call `_show_instruction()`. The label hides until the first state, as it does today on the first frame with no state.
- **`_apply_game_page`** (1050–1070): `if relabel: _show_instruction()`, after the texts are rebuilt.
  - It also runs once before the bridge exists (196), and then only hides the label.
  - Route texts hold no unit placeholder (data/text/texts.csv:18–32), so a change of units needs no redraw.
- **Nothing else asks.** Frames with no new state, a pause, a refusal and a language change ask the bridge nothing.


### 2.3 run.sh

- Line 20 becomes an `if`.
  - When `BRIDGE_FEATURES` is set and not empty, it runs `cargo build … -p godot-bridge --features "$BRIDGE_FEATURES"`.
  - Otherwise it runs today's command unchanged.
- A two-line comment says what the variable is for.
- T-2262's lines 33–65 stay.


