# T-2280 plan 2: one route plan per drive and one route answer per state shown, measured on the real bridge before and after

Task: [T-2280](http://127.0.0.1:4400/t/T-2280). This answers the review of plan 1, `project/reviews/T-2280/plan-1.answer.json` (verdict revise).

How it was made:
- Read only: no edits, builds, cargo or Godot runs, or tracker writes. The advisor tool was not used.
- Every file:line comes from my own read in this session.
- Every hash was taken today between 09:40 and 10:15 CET (§8).

## What changed from plan 1

**No section of plan 1 is kept, so there is nothing to append.** Its eight sections are each replaced in full below, under the same numbers:

1. Still needed
2. Design
3. Boundaries
4. Performance
5. Tests and checks
6. Evidence and the recorded drives
7. Pages and handoff draft
8. Citations and hashes

Section 9, Risks, is new.

The five disagreements:

1. **Every visible answer, compared against an independent baseline.**
   - The baseline is today's ordinary build, unedited. It records the real bridge's two getters and the rendered label for every tick of four replays and for exercise changes and a language switch.
   - The four replays are the two recorded route drives, an off-route drive made from the clean one (no recorded drive leaves the route), and the clean drive on the extended network.
   - Ticks that frame polling skipped are filled by paused seeks. Explicit seeks are added on top.
   - The final ordinary build must produce the same file, byte for byte.
   - Plan 1's two Rust copies of the display logic are gone (§2.6).
2. **The real bridge, on each network.**
   - Before and after are measured through the game's own bridge. It is started with `start_world` on a private pack and given a replay recorded on that pack.
   - Plan constructions and queries are counted at their call site, by branch.
   - Frames and states drawn are reported separately.
   - The cost model is corrected: two plans per frame happen only on the route with a valid state (§4).
3. **Counters behind `test-support`.**
   - `route_work` (the counts) and `route_sweep` (a single reference copy of today's function against the real candidate) compile only with a new feature that is not on by default.
   - `run.sh` builds that feature when `BRIDGE_FEATURES=test-support` is set.
   - The check proves the ordinary build has neither getter.
   - `route_next` is the production API. `route_instruction` and `route_distance_m` keep their signatures.
   - Rule 9's mechanism differs here: a library that Godot opens cannot be switched on through dev-dependencies. That is recorded as an exception on the module page (§3, §7).
4. **Waits that cannot accept the wrong state.**
   - Every wait expects the new epoch and the target tick, and that main has drawn them.
   - Refusals are checked by their words, by an unchanged epoch and tick, and by zero queries.
   - The language switch uses a copy of the texts inside the run folder and main's in-memory settings store, and is undone afterwards.
   - Each part loads its own replay and checks its end tick before measuring. Nothing resumes a replay that another one replaced (§2.6).
5. **No 60-cut fallback.**
   - The extended network stays 600 seeded cuts, densified to one point per metre.
   - A cargo test compares the quiet route drive on it with the plain district, tick by tick, under rule 13.
   - Any difference becomes a [D-0184](http://127.0.0.1:4400/decisions#D-0184) expected failure, recorded with its seed, inputs, first divergent tick, predicate and values.
   - The display is compared old against new on each network separately (§2.5).

The missing items:
- **The contract.** The bridge's contract goes on [the module page](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/modules.md) under `### Contract — godot-bridge`, linked both ways with [the drive page](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/drive.md). It separates the state shown, the road's geometry and the node-lifetime diagnostics (§3).
- **The five cases** (first state, same-tick epoch change, seek during a save, settled pause, first live tick after reset) are C1–C5, each with its exact query delta (§2.6).
- **The sweep:**
  - points past a lane's end are extended along the end's direction, because `point_at` clamps;
  - the steps that have no lane are tested on their own (§2.1).
- **Run safety:**
  - `LocalHome.inside()` is checked;
  - the run folder is validated;
  - a fresh `files/` folder is required;
  - a run passes only with the current run's own OK line and exit 0 (§2.6, §5).
- **Links and the build verdict** are recorded before the first edit (§1).
- **Risks** (§9).

Facts corrected, numbered as in the review:
- [0] Paused frames ask too, and the distance is asked only when the key is not empty.
- [3] No bound is claimed for the walk.
- [10] district.gd calls only `route_instruction`.
- [15] Loading verifies through the last key frame and is asynchronous.
- [16] The 60-cut test compares faults and the attempt, not per-tick membership.
- [18] `run.sh` also writes the generated district, the Godot home and the import caches.
- [21] The bridge's contract belongs on the simulator's module page.
- [22] The neighbours were re-read. [T-2269](http://127.0.0.1:4400/t/T-2269) is now in review.
- [23] All hashes were re-taken.

[T-2279](http://127.0.0.1:4400/t/T-2279) is assumed to land first. The contract is worded so that `fault_speeds_kmh` can join it in either order (§3).

## 1. Still needed

**Still needed, with the same scope.** What happens today:
- `game/main.gd:388` calls `_show_instruction()` in every frame that `_process` runs with a simulation, paused frames included.
  - That function asks `route_instruction()`.
  - It asks `route_distance_m()` only when the key is not empty (main.gd:1080–1087).
- Both getters go through `instruction()` (crates/godot-bridge/src/lib.rs:881–889, 1071–1089).
  - It returns early when there is no road, no route name, no state, or no progress.
  - Otherwise `streets::instruction` returns `route.off` before building anything when the car is off the route.
  - On every other call it builds a `RoutePlan` (streets.rs:128).
- So a frame on the route builds two plans. A frame off the route, or before the first state, builds none. Every frame asks once or twice.
- The task's Why cites main.gd:925–933, which has moved. The build session corrects it to 388 and 1080–1087.

**Nothing else delivers this.** [T-2281](http://127.0.0.1:4400/t/T-2281) waits on it (T-2281.md:15, 58).

**Neighbours, re-read today:**
- **main.gd.** [T-2262](http://127.0.0.1:4400/t/T-2262), [T-2264](http://127.0.0.1:4400/t/T-2264), [T-2265](http://127.0.0.1:4400/t/T-2265), [T-2276](http://127.0.0.1:4400/t/T-2276), [T-2277](http://127.0.0.1:4400/t/T-2277) and [T-2307](http://127.0.0.1:4400/t/T-2307) are in review and link it.
  - Their hunks stay, including those in the state block at 333–358.
  - This plan adds two lines at the end of that block and removes line 388.
- **run.sh.** T-2262 owns lines 33–65 (the picture guard). This plan changes only line 20.
- **scenarios.rs.** [T-2322](http://127.0.0.1:4400/t/T-2322) links it. The new test is added beside its hunks.
- **The game's pages** carry hunks of T-2262, T-2264, T-2265, T-2276, T-2277, [T-2296](http://127.0.0.1:4400/t/T-2296), T-2307 and [T-2325](http://127.0.0.1:4400/t/T-2325). They also carry hunks of:
  - [T-2088](http://127.0.0.1:4400/t/T-2088), in review and unclaimed;
  - T-2269, in review since plan 1, which changed `game/streets.gd` and both game pages.

  Edits go around all of them.
- **T-2279** is todo with no linked code. Its plan 2 (revise) adds `fault_speeds_kmh` and the check `contact_details`.

**Before the first edit**, the build session:
- re-hashes every file in §8 and re-reads any that moved, the route-drawing references in `game/streets.gd` included;
- registers the task's links:
  - code: `driving-simulator/crates/godot-bridge/src/lib.rs`, `…/streets.rs`, `…/route_work.rs`, `driving-simulator/crates/godot-bridge/Cargo.toml`, `driving-simulator/run.sh`, `driving-simulator/game/main.gd`;
  - tests: `driving-simulator/game/tests/route_display_queries.gd`, its `.tscn` and the `.gd.uid` Godot writes, `driving-simulator/crates/sim-server/examples/route_display.rs`, `driving-simulator/crates/sim-server/tests/scenarios.rs`;
- records the plan review's build verdict on the work log, as AGENTS.md's plan rule requires.

## 2. Design

### 2.1 The bridge

**`crates/godot-bridge/src/streets.rs`**
- **`pub fn plan(map: &RoadMap, name: &str, work: &RouteWork) -> Option<RoutePlan>`** counts `Branch::Plan` and then calls `RoutePlan::new`. It is the only place production code builds a route plan.
- **`instruction(map, plan: Option<&RoutePlan>, step, off_route, car, work)`** keeps today's order and answers (streets.rs:125–140):
  - off the route: `("route.off", -1)`;
  - no plan: `("", -1)`;
  - a step past the plan: `("", -1)`;
  - otherwise it locates the car on the step's lane. Where `locate_on` finds nothing (the car past the lane's end or before its start), it uses the lane's length. Then it calls `plan.instruction`.

  It counts exactly one of `OffRoute`, `NoPlan`, `NoLane` or `Answered`. It also counts `BeyondLane` when it used the lane's length.

**`crates/godot-bridge/src/lib.rs`**
- **Two new fields on `SimBridge`** (51–64). Both are `Default`, as `#[class(init)]` requires.
  - `route: Option<RoutePlan>`, documented as "the plan of the route the welcome names, on `road`: built once when a simulation starts, dropped with the road".
  - `route_work: RouteWork`.
- **`start_with`** (1017–1036): after `self.road = road` (1030), `self.route` becomes `streets::plan(map, name, &self.route_work)` when there are both a road and a route name, and `None` otherwise.
- **`stop`** (111–117) sets `self.route = None` next to `self.road = None` (116).
- **`lose_server`** (1166–1170) keeps the plan, as it keeps the road and the welcome. The last state shown keeps its answer.
- **`instruction()`** (1071–1089) splits its first guard so that each early return is counted:
  - no road or no route name: `NoRoute`;
  - no state: `NoState`;
  - no progress: `NoProgress`.

  It passes `self.route.as_ref()`. The results are the same as today.
- **`#[func] fn route_next(&self) -> VarDictionary`** returns `{"key": GString, "distance_m": f32}` from one `instruction()` call, built the same way as the dictionaries at 450–455. This is the production getter.
- **`route_instruction` and `route_distance_m`** (881–889) keep their signatures and doc comments, and answer through the kept plan.

**`crates/godot-bridge/src/route_work.rs`** (new)
- **Always present:**
  - `RouteWork`, whose only field, `counts: Cell<[u64; 9]>`, exists only with `test-support`;
  - `Branch`, with nine values;
  - `#[inline] fn count(&self, Branch)`, which is empty without the feature.

  In the game's build this is a zero-size struct and the calls compile to nothing.
- **With `test-support` only:**
  - `counts()`;
  - `reference_instruction(map, name, step, off_route, car)`: a copy of today's `streets::instruction` (streets.rs:118–141). It builds its own plan and counts nothing;
  - `sweep(map, name, plan, work)`, described next.
- **The sweep** takes, for every step k of the plan, the step's lane, with length L and width w. It builds:
  - **25 points along and beside the lane:** `point_at` at s = 0, L/4, L/2, 3L/4 and L, each shifted sideways by 0, ±(w/2 − 0.1) and ±(w/2 + 1) m.
  - **5 points past its ends**, extended along the end's direction because `point_at` clamps s to the line (crates/road-network/src/locate.rs:196–212, clamp at 199):
    - with `(e, d) = point_at(link, L)`: `e + d·t` for t = 0.5, 3 and 10 m;
    - with `(b, d) = point_at(link, 0)`: `b − d·t` for t = 0.5 and 3 m.
  - **Both values of `off_route`** for each point: 60 samples per step.
  - **The steps with no lane, on their own:** the plan's last step + 1 and step 1,000,000, at the route's start point, with both values of `off_route`. That is 4 samples.

  Each sample compares the reference with the production `streets::instruction` on the kept plan. The key and the bits of the distance must be the same. The sweep returns the number of samples, how many production answers used the lane's length, and every mismatch with its inputs. It is no benchmark.
- **`#[cfg(feature = "test-support")] #[func] fn route_work(&self) -> VarDictionary`** returns nine counts by name since the node was made:
  - `plans`, `no_route`, `no_state`, `no_progress`, `off_route`, `no_plan`, `no_lane` and `answered`;
  - `beyond_lane`, which is a part of `answered`.

  The counts are never reset, so checks take differences.
- **`#[cfg(feature = "test-support")] #[func] fn route_sweep(&self) -> VarDictionary`** returns `{"samples", "beyond", "mismatches": PackedStringArray}` on the bridge's own road and kept plan.
- gdext 0.5.5 carries a `#[cfg]` on a `#[func]` through to its registration (godot-macros func.rs:160–164, 178–180). If that does not build, the two getters go into a `#[godot_api(secondary)]` block under the same `cfg`.

**`crates/godot-bridge/Cargo.toml`** gains `[features] test-support = []`, with no `default` entry.
- Cargo.lock records no features, so it does not change.
- The bridge's manifest is not a build-id input (crates/sim-core/build.rs:36–65).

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

### 2.4 The example that writes the inputs

`crates/sim-server/examples/route_display.rs`, run with `cargo run -q --example route_display -- <folder>`.
- **Output folder.** It refuses a folder that is missing or not empty.
- **No display logic.** It holds no copy of the display logic.
- **No new dependency.** It uses only sim-server's existing dev-dependency `district-gen` (crates/sim-server/Cargo.toml:16–18), so Cargo.lock does not change.

It writes:
- **`worlds/district.network`:** the district from `data/worlds/district.toml`, generated and packed as `worlds()` does (crates/sim-server/tests/scenarios.rs:29–51).
- **`cut/district.network`:** `densify(cut_across(network, seeded_cuts(network, 0x5EED_2280, 600)), 1.0)`, in the same order as the 60-cut test (scenarios.rs:480–485), then packed.
- **Four replays.** Each is recorded by a lockstep `Host` and read back through `GetReplay`, as `replay_after_a_fault.rs:14–55` does:
  - `district-route-clean.replay` and `district-route-traffic-clean.replay`: the two scenarios on `worlds/`;
  - `district-route-off.replay`: district-route-clean's setup on `worlds/`, built in three phases:
    - it plays the scenario's inputs until the car's z is below −230, as district.gd:134 does;
    - it then drives with district.gd's lane-keeping rule (186–200) at 30 km/h in the outer lane, x = 4.875, straight through the lights where the route turns left;
    - it panics unless the car is off the route within 60 s of the switch, and ends 180 ticks after the first tick off it;
  - `cut-route-clean.replay`: district-route-clean on `cut/`.
- **`input.txt`**, one line per file, giving:
  - the size in bytes;
  - for each network: lanes, connectors, and the `tour` route's lane steps;
  - for each replay: start and end ticks;
  - for the off-route drive: the switch tick and the first tick off the route;
  - for the cut drive: its ticks off the route, and whether it finished.

### 2.5 Rule 13 on the extended network, under D-0184

A new test in `crates/sim-server/tests/scenarios.rs`, `the_quiet_route_drive_is_judged_the_same_on_600_cuts`, beside `every_district_drive_is_judged_the_same_however_the_lines_are_cut` (453–506).

**What it does:**
- It loads district-route-clean on `worlds()` and builds the 600-cut network the same way the example does.
- It drives both networks with the same inputs, using `Sim::new_on` with the same profile and the same traffic (none), as lines 488–495 do.
- At every tick it compares `route().map(|r| r.off_route)`.
- At the end it compares the faults (kind, tick, place) and the attempt, as the 60-cut test does.
- Each assertion names the seed, the tick, the predicate and both values.

**If it passes,** the cut network is a fair extended route.

**If it fails,** the build session stops and reports to the coordinator, giving:
- the seed and the inputs;
- the first divergent tick and the predicate;
- both answers, and the error in their units.

The test then becomes a `should_panic` with that exact message, as `t_2306_distance_round_trip_at_a_cut_bend` is (crates/road-network/src/tests.rs:821–837).
- It is linked to [T-2316](http://127.0.0.1:4400/t/T-2316) if the difference is the cut before the start that T-2316 describes (T-2316.md:62–64). Otherwise it is linked to whichever task the coordinator names.
- Any other difference still fails.

**What never changes:**
- Neither the seed nor the cut count changes to make the test pass. Another fixture may only be added beside it.
- Either way, the display is compared old against new on the cut network (§2.6).

### 2.6 The check `route_display_queries`

`game/tests/route_display_queries.gd` and its `.tscn`, in run-folder form.

**Start, as camera_epoch.gd:19–32 does:**
- **Local home.** `LocalHome.inside()` comes first. Otherwise the check fails with `LocalHome.outside()`.
- **`--run-dir`** must be:
  - a folder directly under `local/checks`;
  - existing and not a link;
  - one where `files/` can still be made (making it fails if another run already did).
- **`--input`** must be a folder under `local/checks`, not a link, holding the example's `input.txt`. It is only read.
- **`--baseline`**, when given, must be a file under `local/checks`.
- **Setup.** `Engine.max_fps = 120`. Main is created as camera_epoch.gd does. A check's main keeps its settings in memory (main.gd:180–182).

**The build.** `--build=ordinary` or `--build=test-support` must agree with `ClassDB.class_has_method("SimBridge", "route_work")`. Otherwise the check fails at once and names the build it found. This also catches a library that another lane's `run.sh` swapped in.

**Waits.** Each runs on `process_frame`, which comes before main's next poll (camera_epoch.gd:159–169). Each has a bound of 2,400 frames, or a stated time.
- **After a change of the timeline** the check waits for both:
  - `sim.epoch() == e + 1` and `sim.tick() == t`;
  - main having drawn it: `_main._to_epoch == e + 1`, `_main._to_tick == t`, and `_main._car.visible`.
- **A state counts as selected** (drawn by main) in any frame where `_to_epoch` or `_to_tick` changed, or `_car.visible` became true. The check counts these itself.
- **Settled** means:
  - after `sim.pause()`, the check calls `save_replay` into `files/`;
  - it then waits until main has drawn the newest state.

  The server answers the save after every state it sent before the pause, and sends none after the pause (host.rs:166–172, 425–433).
- **The finish.** A finish opens the fault list and pauses the drive (main.gd:419–425, 490–491). During playback the check closes the list with main's `_close_fault_list()` (509–520) and goes on.
- **Loading a replay:**
  1. `pause`, then settle;
  2. `play_replay`, then wait for tick 0 in the next epoch;
  3. check `replay_end()` against `input.txt`.

  Only after that does anything resume it. Loading verifies the replay through its last key frame on the server's thread (crates/sim-core/src/replay.rs:296–332), hence the wait.
- **Starting the extended network:**
  - The check calls `sim.start_world(...)` on main's bridge, with the vehicle, rules and profile from `_main.started_with` and the quiet exercise copy. Main's `WORLD_FILE` is fixed (main.gd:35, 233–236).
  - It then does what `start_exercise` does for a new world:
    - frees `_streets` and `_traffic` and sets them to null (257–262);
    - hides `_car` (280);
    - sets `_to_epoch` and `_to_tick` (281–282).
  - In the new main.gd, it also resets `_route_next` and calls `_show_instruction()`.
  - `lane_count()` must equal the cut network's lane count in `input.txt`.

**Parts in the ordinary build** (default `absent,trace,timing`):

- **absent:** `ClassDB.class_has_method` is false for both `route_work` and `route_sweep`.
- **trace:** one line per case and tick. Each line holds:
  - the key and distance from `route_instruction()` and `route_distance_m()`;
  - the distance's f32 bits;
  - the label's visibility, and its text while it is visible.

  Where the bridge has `route_next`, it must equal the two getters on every line.
  - **Cases `quiet`, `traffic`, `off` and `cut`:**
    1. Start with `start_exercise("district_route", <the quiet copy or the normal exercise>)`, or the extended start for `cut`.
    2. Load the matching replay, paused.
    3. Record tick 0, resume, and record every selected state until the end tick.
    4. Settle, then fill every tick not yet recorded with `play_from(t, epoch)` and a wait.
    5. Make explicit seeks, recorded in a section of their own: tick 0, the end, every tick where the key changes, and 50 ticks from a generator seeded with 2280. Where a seek and the playback share a tick, they must agree.

    `off` covers leaving the route.
  - **Case `changes`:**
    - Run `start_exercise` for `free` (the training ground), `district` (its free drive) and `district_route` (the quiet copy). For each: at the first drawn state, settle, seek to tick 0 of the drive so far, and record.
    - Then switch the language to a copy of the texts in `files/` that has a `de` column. The column holds "[de] " plus the English text for each `route.*` key, and missing cells fall back to English (texts.gd:35–44). Switch back to `en`, recording after each switch.
    - Main's texts and the settings menu's are put back as settings.gd:1068–1069 does.
  - `files/route-trace.txt` is written in case-and-tick order. With `--baseline`, it is compared line by line, and the first difference fails, showing both lines.
- **timing:** on `quiet` and `cut`, paused at ticks 600, 2,400, 4,800, 7,200, 9,600, 12,000 and 14,400, each reached by a seek and a wait.
  - It times 21 batches of 200 calls of the whole path from GDScript:
    - today's path: `route_instruction()`, then `route_distance_m()` when the key is not empty, as main.gd:1081–1085 calls them;
    - `route_next()`, where it exists.
  - It writes the median, lowest and highest µs per call to `files/timing.txt`.
  - It runs in ordinary builds only, so no counter is ever timed.

**Parts in the test-support build** (default `count,measure,sweep`):
- Counts are read as differences of `route_work()`. Each difference is taken before the check makes any calls of its own.
- The new behaviour is asserted. Failures are collected and printed together.

- **count**, in this order, on `district_route` with the quiet copy:
  - **C1, the first state.**
    - `start_exercise` gives `plans` +1.
    - The check's own `route_instruction()` before any state returns "" (`no_state` +1). The baseline is taken after that call.
    - Until the first state is drawn there are 0 queries and the label is hidden.
    - In the frame that state is drawn there is exactly 1 query, and the label equals the getters' answer.
  - **Load the quiet replay**, paused.
  - **C4, a settled pause.** After settling, 120 frames show 0 queries, 0 plans and an unchanged label.
  - **C5, a seek consumed during save_replay.**
    - The check calls `play_from(1200, epoch)` and then `save_replay` straight away, as camera_epoch.gd:96–97 does.
    - `sim.tick()` is 1200 before main runs.
    - On the next frame main draws it with exactly 1 query, and the 10 frames after show none. The label equals the answer.
  - **C6, refusals.** Before each, the check calls `_main._say("")`.
    - `play_from(end + 10, epoch)` → "replay refused" (host.rs:308–322);
    - `reset()` while the replay is loaded → "take over before resetting" (173–179);
    - `play_replay` of the traffic drive → "replay refused", because the setup differs (231–247);
    - `play_from(600, epoch - 1)` → "choose it again" (248–262).

    Each waits for its words to appear on `_main._message`. Then the epoch and tick must be unchanged. There must be 0 queries and 0 plans over the wait and 10 more frames, and the label must be unchanged.
  - **C2, a same-tick epoch change.**
    - `_main.autopilot` is set to hold the brake.
    - `take_over()` at tick 1200.
    - Main draws tick 1200 in the next epoch with exactly 1 query. The label text is unchanged.
  - **C3, a reset and the first live tick after it.**
    - `reset()`. The answer is tick 1200 in the next epoch, with exactly 1 query, an unchanged label and an unchanged `attempt_started_at`.
    - `resume()`. In the first frame where `attempt_started_at()` changed, it reads 1201 in the same epoch (camera_epoch.gd:106–121). There has been exactly 1 query since the reset's answer, and the label equals the answer.
    - Then pause and settle.
  - **C7, exercise changes:** `free`, then `district`, then `district_route` with the quiet copy.
    - `plans`: +0, +0, then +1.
    - 0 queries before each first state, and exactly 1 at it.
    - The label is hidden, hidden, then shown.
  - **C8, the language, last.** While paused and settled:
    - switch to `de` with `_main.settings.set_value("game", "language", "de")` on the copy of the texts, then switch back to `en`;
    - each switch gives 0 queries and 0 plans;
    - the label shows the copy's text with the same distance, then exactly the English text it had before;
    - the texts are put back.
  - **Across the whole part:** queries equal the selected states the check counted plus its own calls.
  - `files/count.txt` holds each case's expected and found differences by branch.
- **measure:** `quiet`, `off` and `cut`, each loaded paused and then played to the end.
  - It records frames, selected states, ticks covered, and the differences of all nine counts. The `plans` of a start are kept separate.
  - It asserts that `no_progress`, `no_plan` and `no_lane` stay 0.
  - It writes `files/measure.txt`.
- **sweep:** `route_sweep()` on the district (after `start_exercise("district_route", <quiet copy>)`) and on the cut network.
  - It needs no mismatch.
  - `samples` must equal 60 × steps + 4, using the step counts in `input.txt`.
  - `beyond` must be at least 1.
  - The count differences must match its calls:
    - `answered` = 30 × steps;
    - `off_route` = 30 × steps + 2;
    - `no_lane` = 2;
    - `plans` = 0.
  - It writes `files/sweep.txt`.

**Ending.** A pass prints `ROUTE DISPLAY QUERIES OK <build> <parts> run=<run folder's name>` and calls `quit(0)`. A failure prints `ROUTE DISPLAY QUERIES FAIL <reasons>` and calls `quit(1)`. There is no window part: nothing this task draws looks different.

**Branches no accepted state reaches:**
- **`no_progress`:** route exercises always have progress, and other exercises stop at `no_route` first.
- **`no_plan`:** the server refuses an exercise whose route the network lacks (crates/sim-core/src/lib.rs:221–232), and the bridge builds its plan on that same network.
- **`no_lane`:** a restore past the plan is refused (crates/sim-core/src/judge.rs:337–343), and `advance` always returns a step of the plan (route.rs:113–130). The sweep reaches it only through its own out-of-range steps.
- **`beyond_lane`** is reached at every junction crossing, because the judge holds the step there (judge.rs:774–785).

### 2.7 Work order

1. Re-hash (§1). Write the example and run it into a new `local/checks/route_display_input.XXXXXX`.
2. Write the cargo test and run it (§2.5).
3. Write the check.
4. **Run 1**, on today's ordinary build: `absent,trace,timing`. This gives the trace baseline and the old timings.
5. **Step A:**
   - route_work.rs with the counters only, and the feature;
   - the counted `streets::plan`, called from inside today's `streets::instruction`;
   - the split guard;
   - `route_work()`;
   - the run.sh change.

   No kept plan, no `route_next`, and main.gd stays unchanged.
6. **Run 2**, step A with `test-support`:
   - `--part=count` must fail (red first), printing each case's old figures;
   - `--part=measure` gives the old counts.
7. **Step B:**
   - the kept plan and the new `streets::instruction`;
   - `route_next`;
   - the reference and `route_sweep`;
   - main.gd.
8. **Run 3**, test-support: `count,measure,sweep` must pass.
9. **Run 4**, ordinary: `absent,trace,timing` with `--baseline=<run 1>/files/route-trace.txt` must pass.
10. Run the regression checks and the rest of §5, then update the pages (§7).

Runs 2 and 3 replace the library that every run loads. They start only when `pgrep` shows no Godot and no cargo from another lane (§9).

## 3. Boundaries (D-0098), the bridge's contract, T-2279 and T-2281

**Modules it binds:**
- **`godot-bridge`:**
  - `lib.rs` owns the plan's lifetime and the getters;
  - `streets.rs` builds the plan and gives the answers;
  - `route_work.rs` is test-support only.
- **`game/main.gd`:** one query per state drawn, and the stored answer.
- **What it uses, unchanged:**
  - `sim_core::route::RoutePlan` (`new`, `lanes`, `instruction`);
  - `RoadMap` (`locate_on`, `length`, `point_at`);
  - the protocol's `RouteProgress` in the state (crates/sim-server/src/convert.rs:208–210).
- **Layers:** nothing moves between layers. The bridge stays a `cdylib` only (its Cargo.toml:10–11), so no crate can depend on it.

**The seam.** The getter `route_next() -> {key, distance_m}` for the state shown, and the pair `route_instruction` / `route_distance_m`. Another binding of a game engine to the protocol must give the same answers from the same states:
- the plan is built once per drive, from the network and the route the welcome names;
- the car is located on its step's lane;
- past the lane's end, the distance is measured from the lane's length.

**Data.** Nothing migrates. No protocol, replay, settings, texts or pack format changes.

**Blast radius:**
- Three bridge files and the bridge's manifest; main.gd, about 6 lines; run.sh line 20.
- One example, one check, one cargo test and four pages.
- No change to sim-core or road-network sources or to Cargo.lock, so the build id and every recorded drive stay the same (crates/sim-core/build.rs:36–65).
- `lib.rs` grows from 1,260 lines to about 1,330, still under the 1,500-line guide. The module table's 1,218 is from 2026-12-10.

**Rule 2.**
- The kept plan is a pure function of the network and the route's name, and both are fixed for the drive.
- The answer is drawn from the state the server sent.
- The bridge decides nothing that a drive's outcome depends on (docs/driving-simulator/system-model.md:80–87).

**The contract.** It goes into docs/driving-simulator/modules.md after `### Contract — sim-core/drawn` (163–179), following the page's form (111–124):

> ### Contract — godot-bridge
>
> - **Owns:** `crates/godot-bridge/`, [the bridge](sim-game/drive.md#the-bridge), and its node class `SimBridge`. The node
>   starts the simulation's server on a thread of its own and sends it the player's input and the changes of the
>   timeline. It keeps the timeline of the server's answers and gives the game's scripts what to draw. Its `streets.rs`
>   turns the road network into Godot's types and gives the route's next instruction; `route_work.rs` counts that work
>   for a check.
> - **Exposes:** to the scripts under `game/`, as the node's methods:
>   - the controls, such as `start` and `start_world`, `stop`, the input and presses, `reset`, `pause`, `resume`,
>     `play_replay`, `play_from`, `play_moment`, `take_over` and `save_replay`, and `poll`, `take_events` and
>     `take_error`;
>   - the state shown: each getter that answers from the newest state of the timeline and changes only with it. That
>     is the car, its wheels and lamps, the cluster, the faults, the lights, the other road users and
>     [the route's next instruction](sim-game/drive.md#the-routes-answers) (`route_next`, or its two parts,
>     `route_instruction` and `route_distance_m`);
>   - the drive's setup, from the welcome: the vehicle's drawing, the exercise's shapes, the rules, the world and the
>     build;
>   - the road network, fixed for a drive: lanes, areas, stop lines, signal heads, signs, streets and the route's line
>     (`route_points`);
>   - for the node's lifetime, only in a build with the feature `test-support`: `route_work`, the route plans built and
>     the answers by branch, and `route_sweep`, the answers against a reference.
> - **Depends on:** `godot`; sim-core (the configuration, the road network and `route::RoutePlan`), sim-protocol (the
>   messages and the timeline) and sim-server (the server in real time on its thread).
> - **Must never know:** anything a drive's outcome depends on. It decides no fault, progress, finish or change of the
>   timeline (rule 2 of [the system model](system-model.md#the-game)). The input map, the cameras, the words, the
>   units and the screens belong to the scripts.
> - **How it is replaced:** by another binding of a game engine to the same protocol that gives the same answers from
>   the same states. The route's answers come from `sim_core::route::RoutePlan`, built once a drive from the network
>   and the route the welcome names.
> - **Enforced by:** Cargo, since the crate is a `cdylib` only and no crate can depend on it, and
>   `game/tests/route_display_queries.gd`, which proves the build without `test-support` has neither `route_work` nor
>   `route_sweep`. The crate has no tests of its own; review keeps the rest.

The heading's anchor is `#contract--godot-bridge`, under the rule at docs/awsmdb/modules.md:156–161.

**T-2279.** The assumed build order is T-2279 first, then T-2280. Its plan 2 leaves modules.md alone (plan-2.md:94–97), so it can land without this contract.

**What the second task to land must add:**
- **If T-2279 lands first, T-2280:**
  - writes "the faults, with both speeds of a contact (`fault_speeds_kmh`)" in the state-shown item;
  - counts the checks from whatever sim-game/README.md:142 says at that point, with `contact_details` already counted;
  - puts its table row after the `contact_details` row.
- **If T-2280 lands first, T-2279:**
  - adds those words to the state-shown item;
  - runs `project-tracker/track docs touch T-2279 tech docs/driving-simulator/modules.md`;
  - drops its Skipped line "modules.md has no bridge contract to extend" (plan-2.md:232);
  - starts its README count from the line as T-2280 left it.
- **In either order** the second task:
  - adds its row and its name in the run-folder sentence after the first one's;
  - keeps lib.rs under the guide (about 1,340 lines with both).

**T-2281** starts after this task (T-2281.md:58).
- It changes the map's route ribbon (`route_points`, game/streets.gd:143–174).
- It may read the kept plan instead of building another.

## 4. Performance (measured, not assumed), authorization, privacy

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

**The work of one answer** is unchanged:
- `locate_on` scans every segment of the step's lane (locate.rs:235–243, `nearest` from line 454);
- a walk then runs from the step to the next junction, each step testing the lanes beside it (route.rs:193–200, 228–255);
- on the last stretch, `to_end` walks it again (180–191).

No bound is claimed. The walk follows chains of side-by-side lanes, and the extended network has many short pieces with a point every metre. The timing part measures the cost.

**At 120 frames per second**, a route drive today asks 240 times a second and builds 240 plans. After the change it asks once per state drawn, at most 60 times a second, and builds one plan per drive.

The figures that count are the measured ones, published with command, machine and date (rule 12, system-model.md:179–183):
- **from runs 2 and 3:** frames, states drawn, plans and queries by branch, for the quiet district, the off-route drive and the quiet cut drive;
- **from runs 1 and 4:** µs per call of the whole path, at seven ticks on the district and on the cut network.

**The extended network** is the district's own geography cut into more pieces, not a longer trip. `input.txt` gives both networks' lanes, connectors and lane steps. The reviewer's in-memory estimate was 13 and 285 lane steps.

**Memory.** One `RoutePlan` per drive, at 12 bytes per step (a `u32` lane and an `Option<u32>` path): about 3.4 KB at 285 steps.

**Hot path.** Godot's main thread, in `_process`. The server's thread is untouched. The judge still builds its own plan every tick (judge.rs:775–776). That is sim-core's work and out of scope ("Not in it", T-2280.md:65–67).

**Authorization and privacy.** This is a single-player game on the player's machine. The server runs inside the game's process, with no account and no network. Replays hold only inputs and states.
- The example writes only in the folder it is given, which must be empty.
- The check writes only in its run folder's `files/`.
- `run.sh` writes, as it does for every check, the generated district, the Godot home and the import caches.
- The `test-support` build is only for checks. The absent part proves that the game's build lacks it.

## 5. Tests and checks

**Named tests, red first:**
- **`game/tests/route_display_queries.gd` / `.tscn`.**
  - In run 2 its count part fails on the old path, because of:
    - per-frame queries in C1, C4, C6 and C8;
    - plans built every frame on the route;
    - no plan built at a start.
  - In run 3 it passes.
  - Run 4's trace must equal run 1's byte for byte. That is acceptance item 2.
- **`the_quiet_route_drive_is_judged_the_same_on_600_cuts`** (crates/sim-server/tests/scenarios.rs) is a rule-13 guard on the new fixture. It is not red first (§2.5).

**Runs**, from `driving-simulator/`, each in a fresh folder, with the exit code saved separately (`echo "exit=$?" > "$run/exit.txt"`):

```sh
mkdir -p local/checks
input="$(mktemp -d "$PWD/local/checks/route_display_input.XXXXXX")"
nix develop .. --command cargo run -q --example route_display -- "$input"
run="$(mktemp -d "$PWD/local/checks/route_display_queries.XXXXXX")"
./run.sh --headless --log-file "$run/check.log" res://tests/route_display_queries.tscn --quit-after 400000 -- --run-dir="$run" --input="$input" --build=ordinary
run="$(mktemp -d "$PWD/local/checks/route_display_queries.XXXXXX")"
BRIDGE_FEATURES=test-support ./run.sh --headless --log-file "$run/check.log" res://tests/route_display_queries.tscn --quit-after 200000 -- --run-dir="$run" --input="$input" --build=test-support
```

- Run 2 uses the second command twice: once with `--part=count`, once with `--part=measure`.
- Run 4 uses the first command with `--baseline=<run 1>/files/route-trace.txt`.
- **Run times:**
  - an ordinary run plays its replays in real time at 60 ticks per second: 16,130 + 17,080 + 16,130 ticks plus the off-route drive, about 15 minutes. With the seeks it takes about 20 minutes;
  - a test-support run takes about 12 minutes.

A run passes only with its own `ROUTE DISPLAY QUERIES OK … run=<its folder>` line in its own log, plus exit 0. A scene that hits `--quit-after` exits 0 with no OK line (checks.md:66–68).

**Regression checks**, each with its command from checks.md, needing its OK line and exit 0:
- `district`: reads `route_instruction` (district.gd:126–156);
- `drive_help_bindings`: the help next to the label (drive_help_bindings.gd:49);
- `practice_profile_text`: route drives and the reminder's fit;
- `zebra_follows_road`: a route drive (zebra_follows_road.gd:40);
- `exercise_change`;
- `camera_epoch`: the state block's jumps;
- `settings`: the language.

**Also:**
- `cargo fmt --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo clippy -p godot-bridge --features test-support -- -D warnings`;
- `cargo test --workspace --no-fail-fast`;
- the 38 recorded drives (§6);
- `grep -n "RoutePlan::new" crates/godot-bridge/src` must show exactly two hits: `streets::plan`, and the reference under `test-support`;
- the documentation lint after each page, and `track check`.

## 6. Evidence and the recorded drives

All evidence goes to `/Users/visortelle/.local/state/awsmdb-sim-extra/codex/T-2280/`:
- **`input/input.txt`**, with the sha256 of every file the example wrote.
- **`run-1/` … `run-4/`**, each holding the run's:
  - `check.log` and `exit.txt`;
  - `files/*.txt`: `route-trace.txt` (runs 1 and 4), `timing.txt`, `count.txt`, `measure.txt` and `sweep.txt`.
- **`inputs-<n>.txt`**, taken before each run, recording:
  - a sha256 over the build id's inputs: every `.rs` file under `crates/sim-core/src` and `crates/road-network/src`, both manifests, `Cargo.toml`, `Cargo.lock` and `crates/sim-core/build.rs`, as build.rs:36–65 lists them;
  - `rustc -V`, run inside `nix develop`;
  - a sha256 over `crates/sim-server/src` and `crates/sim-protocol/src`;
  - the sha256 of `local/worlds/district.network`.

  At runs 1 and 4 it also saves `git diff -- game/main.gd`. The difference between those two diffs must be exactly this task's lines.
- **`cargo/`:** the cargo test's output, plus the clippy, fmt and workspace test logs.
- **`checks/`:** each regression check's log and exit code.
- **`drives/before/` and `drives/after/`:** the 38 recorded drives (every `data/scenarios/*.toml`).
  - Each is run through `sim-headless <file> --check` on the pack run.sh generates (line 4 of each file's header).
  - `before` is taken just before step A, and `after` just after step B.
  - `diff -r` must come back empty, which also shows the build id did not move.
  - The loop is a script file, because the tool shell is zsh.

The check itself compares the district pack that main loads with the example's `worlds/district.network`.

**A pair is compared only on the same inputs.** The pairs are runs 1 and 4 (trace and timings), runs 2 and 3 (counts), and before and after (drives). If `inputs-<n>.txt` differs inside a pair, the session stops and reports to the coordinator. Taking run 1 again would need today's display code back, and only this task's own hunks can give that.

## 7. Pages and handoff draft

Each page must stay under 20,000 by `docs.size` (`PAGE_BUDGET`, project-tracker/packages/core/src/docshape.ts:39).
- The sizes below were measured today, with the neighbours' hunks already in.
- Run the documentation lint after each page.
- Then run `project-tracker/track docs touch T-2280 tech <page>` for all four pages.

**docs/driving-simulator/modules.md** (11,823; about 14,300 after):
- **39–40:** "four modules' contracts: the two the split made, the drivetrain's and the drawing's" becomes "five …, the drawing's and the bridge's".
- **After 179:** the contract from §3.
- **"The exceptions in force":**
  - 183: "Three of them" becomes "Four";
  - after the third bullet, a new one: "**The bridge's test-only getters are switched on by the build command, not by dev-dependencies** (rule 9). Godot opens the bridge as a library, and no Rust test crate links it. `run.sh` builds it with `BRIDGE_FEATURES=test-support` for the check that needs them, and that check proves the build without the feature has none."
- **192 and 195:** "four" becomes "five".
- **198:** "would end all three" becomes "would end the first three".

**docs/driving-simulator/sim-game/drive.md** (13,070; about 15,200 after):
- **"The bridge" (47–64):**
  - after 49–51, add: "Its contract is on [the module page](../modules.md#contract--godot-bridge)."
  - in 62–64, "and the road network" becomes "and the road network with the route's plan".
- **A new `### The route's answers`** after "What is shown, and which events count" (72–81). It says:
  - the plan is built once, when a simulation with a route starts, from the network and the route the welcome names. `stop` drops it;
  - a replay, rewind, take-over or restart keeps it, because the server refuses one of another setup;
  - `route_next` gives the key and the distance for the state shown in one call:
    - `route.off` with −1 off the route;
    - "" with −1 when there is no route or no state;
    - in a junction, the distance from the lane before it, where the step stays;
  - `route_instruction` and `route_distance_m` give the two parts;
  - the game asks once for each state it draws and keeps the answer. It redraws the words when the language changes and asks nothing while paused;
  - a `test-support` build counts plans and answers by branch for [the check](checks.md#the-checks-without-a-screen);
  - the measured before-and-after figures, with command, machine and date.
- **"The display" (159–160):** "On the streets the route's next instruction shows with its distance" gains ", asked once for each state shown ([the route's answers](#the-routes-answers))".

**docs/driving-simulator/sim-game/checks.md** (16,626; about 18,400 after, about 19,100 with T-2279's row and commands):
- **"Running a check" (42–45):** one sentence: "With `BRIDGE_FEATURES=test-support` before `./run.sh` it builds the bridge with the test-only getters one check needs, in place of the library every run loads: run it when no other check runs."
- **63:** `route_display_queries` joins the run-folder sentence.
- **70–72:** its options: `--build`, `--part`, `--input` and `--baseline`.
- **A table row:** run-folder form, 400,000 frames without the feature and 200,000 with it. Its commands go after row_gone's (104–113).
- **"What the checks measured":** one line pointing to the figures on the drive page.
- **If the page would pass 19,800,** the commands move into the check's first lines (as camera_epoch.gd:1–4 does), and the row says so.

**docs/driving-simulator/sim-game/README.md** (19,622):
- Line 142 gains one check and one more without a screen, counted from whatever it says at the time.
- The length stays the same unless a number gains a digit.

**docs/driving-simulator/system-model.md is not changed.** It is at 19,930. A divergence found under §2.5 belongs in the "Not kept yet" list that [T-2306](http://127.0.0.1:4400/t/T-2306) keeps (T-2306.md:73).

**Handoff draft.**

*What:*
- The bridge keeps the route's plan for the whole drive. It is built once at start and dropped by `stop`.
- `route_next` gives the instruction's key and distance in one call. `route_instruction` and `route_distance_m` keep their signatures.
- main.gd asks once for each state it draws and keeps the answer. It redraws the label on a language change and hides it at each start.
- The feature `test-support`, off by default, adds `route_work` (plans and answers by branch) and `route_sweep` (answers against today's code). `run.sh` builds it when `BRIDGE_FEATURES` is set.
- New: the example `route_display`, the check `route_display_queries`, and the cargo test `the_quiet_route_drive_is_judged_the_same_on_600_cuts`.
- Pages:
  - the bridge's contract on the module page;
  - the route's answers, with figures, on the drive page;
  - the check on the checks page;
  - the README's count.

*How verified:*
- **Red first:** run 2 (today's path, with counters) failed the count part: <failures>. Run 3 passed.
- **Trace:** run 4's trace equals run 1's byte for byte. That is <n> lines over four replays, the exercise changes and a language switch.
  - Ticks the frames skipped were filled by seeks.
  - `route_next` equals the two getters on every line.
- **Sweep:** no mismatch in <n> and <m> samples, with <k> answers past a lane's end.
- **Absent:** the ordinary build has neither test getter.
- **Figures:** <table>, measured on <date> on <machine> with the debug build `run.sh` makes, at 120 frames per second, with no other build or check running.
- **Rule 13:** the 600-cut test passed (or: it is the expected failure <message>, linked to <task>).
- **Regression checks:** all seven printed OK and exited 0.
- **Rust:** fmt, both clippy runs and the workspace tests pass.
- **Recorded drives:** the 38 drives are byte-identical, on the same build inputs.
- **Docs:** the documentation lint and `track check` pass.

*Skipped:*
- The judge's own plan every tick (judge.rs:775–776): out of scope.
- `no_progress`, `no_plan` and `no_lane` cannot come from a state the server accepts. The sweep reaches `no_lane` through its own out-of-range steps. `no_plan` is never reached.
- No script builds the release library named in the extension file (driving_simulator.gdextension:13). The absent part proves the build `run.sh` makes.
- No window part.
- The module table's 1,218 lines for lib.rs (measured 2026-12-10) is not re-measured.

## 8. Citations and hashes

The first 16 hex characters of each file's SHA-256, taken 2026-12-13 between 09:40 and 10:15 CET. Paths are under `driving-simulator/` unless they start with `docs/`, `project/` or `project-tracker/`.

| hash | file | lines cited |
|---|---|---|
| 34eae3c00b08be08 | crates/godot-bridge/src/lib.rs | 51–64, 107–117, 450–455, 674, 881–889, 1017–1036, 1067–1089, 1166–1170 |
| d1fb2d9a1b4923b4 | crates/godot-bridge/src/streets.rs | 7, 118–141 (128, 125–140) |
| 3082db9976920926 | crates/godot-bridge/Cargo.toml | 10–11 |
| 1d4c39c35a289de0 | Cargo.lock | (no features recorded) |
| e6bd34d71d859b97 | Cargo.toml | build-id input |
| ebfb3de7fd235d0c | run.sh | 20, 33–65 |
| f877aa25933df47f | game/driving_simulator.gdextension | 13 |
| 13f9677899b5295c | game/main.gd | 35, 106, 180–182, 196, 224–291 (233–236, 257–262, 280–282), 333–358, 388, 419–425, 490–491, 509–520, 1050–1070, 1079–1087 |
| 9637556578eb046e | game/streets.gd | 143–174 |
| 6e2c5e001fcef16a | game/texts.gd | 35–44 |
| 280163c7a42efb26 | game/settings.gd | 393–394 |
| 0dff52984d2aa5d0 | game/local_home.gd | inside, outside |
| 34eeb3df43e9cb5b | crates/sim-server/src/host.rs | 166–172, 173–179, 231–247, 248–262, 308–322, 425–433 |
| 9d4a65bffa36f3ad | crates/sim-server/src/convert.rs | 208–210 |
| 73d6cdf27ebd06dc | crates/sim-server/src/scenario.rs | load |
| 3061cec24495432c | crates/sim-server/Cargo.toml | 16–18 |
| e7d807ffc522ac51 | crates/sim-server/tests/scenarios.rs | 29–51, 453–506 (480–485, 488–495) |
| 0b7253e6a9e814cf | crates/sim-server/examples/replay_after_a_fault.rs | 14–55 |
| afde8de7780ec0c8 | crates/sim-protocol/src/timeline.rs | received |
| cb07876ff8351980 | crates/road-network/src/locate.rs | 196–212 (199), 235–243, 454 |
| b58b53b5b10b741d | crates/road-network/src/transform.rs | seeded_cuts, cut_across, densify |
| 27a8973597c94deb | crates/road-network/src/tests.rs | 821–837 |
| ff7b276aebb2736a | crates/sim-core/src/route.rs | 113–130, 180–191, 193–200, 228–255 |
| db52d0d2f0950f6f | crates/sim-core/src/judge.rs | 337–343, 774–785, 775–776 |
| 05ee9e4c31b0b1de | crates/sim-core/src/lib.rs | 221–232 |
| 8803f3c8afe3674d | crates/sim-core/src/replay.rs | 296–332 |
| 9712426fc0e0465d | crates/sim-core/build.rs | 36–65 |
| b3fe808822b33529 | game/tests/camera_epoch.gd | 1–4, 19–32, 96–97, 106–121, 159–169 |
| 9b2cb095e90f9418 | game/tests/district.gd | 126–156 (134), 186–200 |
| b0595d3527fcb61b | game/tests/district_route_quiet.toml | whole |
| 8d39fb627f681648 | game/tests/settings.gd | 1014–1032, 1068–1069 |
| fc91043e0f7fed4d | game/tests/drive_help_bindings.gd | 49 |
| 4477df582d11f15f | game/tests/zebra_follows_road.gd | 40 |
| bb37b675d0143a75 | game/tests/practice_profile_text.gd | 32, 37 |
| 8d75a6f22eff905f | game/tests/exercise_change.gd | regression check |
| 616295cac8f6ee53 | data/scenarios/district-route-clean.toml | 4, 6–15 |
| fb7aef47d464f11c | data/scenarios/district-route-traffic-clean.toml | 6–15 |
| c9f79907ff73ce4f | data/text/texts.csv | 1, 18–32 |
| 8d340d15bfc1dc7e | docs/driving-simulator/modules.md | 39–40, 111–124, 163–179, 183, 192, 195, 198 |
| a669f198688950e1 | docs/driving-simulator/sim-game/drive.md | 47–64, 72–81, 159–160 |
| 7435acdb58dc8503 | docs/driving-simulator/sim-game/checks.md | 42–45, 63, 66–68, 70–72, 104–113, 173 |
| cf820df51ff025c8 | docs/driving-simulator/sim-game/README.md | 142 |
| d423c6f88957012a | docs/driving-simulator/system-model.md | 80–87, 179–183 (size 19,930) |
| 0ff14b074a9d2f58 | docs/awsmdb/modules.md | 156–161, 206–210 |
| 45d360bf3a92faf1 | project-tracker/packages/core/src/docshape.ts | 39 |
| be235ee40d93a091 | project/tasks/T-2280.md | 55–57, 61–63, 65–67 |
| d7170d752005d7cb | project/tasks/T-2281.md | 15, 58 |
| 8552dac7ceadea49 | project/tasks/T-2279.md | status |
| abeee6ab29e90376 | project/tasks/T-2316.md | 62–64 |
| 2766e767aeaa6c18 | project/tasks/T-2306.md | 70–73 |
| c057e80e458f7fe4 | project/decisions/D-0184.md | 30 (interim, rule 13) |
| d9af70b6f1b37972 | project/reviews/T-2280/plan-1.answer.json | whole |
| c3a2f9b633870a9c | project/reviews/T-2279/plan-2.md | 92–97, 197–208, 232 |
| dd2a02fd6ed812d8, 5a6fd6bd31a79c50, fd4c707bcc7f44d1, bcf08f63c64d77fa, cce54956bcce1e76, 15082fc51799b00d, 76b4ce4db0e1d669, 5dfc37c33cf07552, 01a22a88d5e9ffa7, b3c7bd0839e11f73, 6591731d5985d293, cee7f55cdc1ab006 | project/tasks/T-2262, T-2264, T-2265, T-2276, T-2277, T-2296, T-2307, T-2321, T-2322, T-2325, T-2088, T-2269 | status and linked paths |
| 43fa60a4016e259d | ~/.cargo/registry/…/godot-macros-0.5.5/src/class/data_models/func.rs | 160–164, 178–180 |
| 9add0135e47b29e3 | ~/.cargo/registry/…/godot-macros-0.5.5/src/util/mod.rs | 301–305 |

Compared with plan 1, the hashes of game/streets.gd and the three game pages had already changed before this session; every value above is today's. The files this plan edits were hashed again at 10:15 and had not moved.

## 9. Risks

1. **A second construction elsewhere** (review risk 0).
   - The count sits in `streets::plan`, the one place production code builds a plan.
   - The grep in §5 must show only that call and the reference under `test-support`.
   - The count assertions catch any construction through `plan`: +1 per route start, 0 otherwise.
   - The judge's construction belongs to sim-core and is separate.
2. **Merged ticks** (review risk 1).
   - The check counts drawn states from main's own fields, every frame.
   - The trace is keyed by case and tick, and skipped ticks are filled by seeks.
   - Frames and states are reported separately.
3. **The fixture** (review risk 2). Lanes, connectors and lane steps are published for both networks. The cut network is the same geography cut finer, not a longer trip.
4. **The dictionary and its conversion** (review risk 3).
   - The timing covers the whole path from GDScript, in ordinary builds.
   - The old path is timed the way main called it: the second getter only when there is a key.
   - The counters are never timed.
5. **Concurrent edits** (review risk 4).
   - Build inputs and main.gd's other hunks are recorded before each run.
   - A pair on moved inputs is not compared; the session stops and reports.
6. **The shared library.** A test-support build replaces `target/debug/libgodot_bridge.dylib`, which every run loads.
   - Another lane's check started in the meantime loads it. It behaves the same, with two extra getters.
   - This task's run might load another lane's ordinary build. The check's first assertion fails it.
   - Runs 2 and 3 start only when `pgrep` shows no Godot or cargo. The next plain `run.sh` restores the ordinary build.
7. **The cut drive may leave its route** (T-2316's class).
   - The cargo test reports it first.
   - The cut figures then include off-route states, reported by branch.
8. **Real time.**
   - An ordinary run takes about 20 minutes.
   - A closed lid or a flat battery stops it, so check `pmset -g batt` before.
9. **The check reaches into main.**
   - It uses `_to_epoch`, `_to_tick`, `_car`, `_streets`, `_traffic`, `_say`, `_close_fault_list` and `_route_next`, as camera_epoch and settings already do.
   - The extended start copies part of `start_exercise` (257–262, 280–282). The check names those lines, so a change to them shows up in review.
10. **The trace is large:** about 54,000 lines, a few MB, kept in `local/checks`, which git ignores.
