# T-2280 plan 1: one route plan per drive and one route answer per state shown, measured before and after

I read every file:line myself on 2026-12-13, and the hashes are at the end. No message changes, and neither do the protocol version, the simulation or the data of the recorded drives.

## 1. Still needed

Yes.
- **The game asks twice every frame.** game/main.gd:388 calls `_show_instruction()` (1079–1087) on every frame. That function asks the bridge for `route_instruction()` and then `route_distance_m()`. The task's main.gd:925–933 has moved to 1079–1087.
- **Each answer rebuilds the route's plan.**
  - Both getters go through `instruction()` (crates/godot-bridge/src/lib.rs:878–889, 1071–1089) to `streets::instruction` (streets.rs:116–141).
  - That function builds a new `RoutePlan` every time (streets.rs:128). Building one means searching the network's routes by name and filling two vectors over the route's links (crates/sim-core/src/route.rs:76–104).
  - Then it locates the car on the step's lane (crates/road-network/src/locate.rs:237) and walks to the next junction (route.rs:202–225).
- **So on a route the game builds two plans per frame.** It does so even while paused, and in frames where no new state arrived. Nobody has measured what this costs.
- **Tasks in review.** main.gd holds hunks from T-2262, T-2264, T-2265, T-2276, T-2277 and T-2307. None of them touches this path. Keep them: edit in place and never restore a file.
- **Order of work.**
  - T-2088 is editing drive.md, checks.md and README.md now. Start only after it stops.
  - T-2279 changes lib.rs and the same pages, so build the two tasks one after the other.
  - T-2281 comes after this task.

## 2. Design

**The bridge** (crates/godot-bridge/src/lib.rs and streets.rs):
- **New fields on `SimBridge`** (51–64):
  - `route: Option<RoutePlan>`;
  - `route_plans_built: u64`;
  - `route_queries: std::cell::Cell<u64>`.

  If `#[derive(GodotClass)]` rejects the `Cell`, make the three route getters take `&mut self`, count in a plain `u64`, and say which you did in the handoff.
- **Building the plan.**
  - In `start_with` (1016–1036), after `self.road = road;`, build the plan once from `self.road` and `self.route_name()` (1067–1069) with `RoutePlan::new`.
  - Add 1 to `route_plans_built` when the result is `Some`.
  - `stop()` (107–117) sets `self.route = None`, and its doc comment mentions the route.
- **When the plan is rebuilt.**
  - The road and the welcome are assigned only in `stop` and `start_with` (lib.rs:113, 116, 1029, 1030). So the plan lives exactly as long as they do.
  - A restart, replay, seek, take-over, pause, refusal or restore keeps all three. The server refuses a replay or checkpoint of a different exercise or world (crates/sim-server/src/host.rs:339–398).
  - When the server is lost, the bridge keeps the welcome and the road. So `route_name` and the plan stay consistent.
- **`streets::instruction(map, plan: Option<&RoutePlan>, step, off_route, car)`.** It takes the plan instead of the `name` argument and keeps today's order of checks:
  - off the route, it returns `("route.off", -1)`;
  - with no plan, `("", -1)`;
  - with the step out of range, `("", -1)`;
  - otherwise it locates the car (136–138) and walks.

  The module's "Drawing only" doc comment (1–2) stays true.
- **`instruction()`** (1071–1089) adds 1 to `route_queries`. It keeps its guard on the road, the route name and the shown state (1073–1080), and passes `self.route.as_ref()`.
- **New getter `#[func] fn route_next(&self) -> VarDictionary`.** It returns `{"key": GString, "distance_m": f32}` in one answer. The values equal what `route_instruction` and `route_distance_m` give for the same shown state.
- **New getter `#[func] fn route_work(&self) -> PackedInt64Array`.** It returns `[plans built, answers computed]` since the node was created. It exists for the checks and is never reset.
- **What stays.**
  - `route_instruction` and `route_distance_m` keep their signatures and meaning. district.gd calls them at 126–127, 135–136 and 155–156.
  - `route_points` (869–876) is untouched. It goes through `sim_core::route::overlay` (streets.rs:110–114).

**The game** (game/main.gd):
- **Keep the last answer.** Add `var _route_next := {"key": "", "distance_m": -1.0}` next to `_instruction` (106).
- **Ask once per state.**
  - In the block that runs when the shown state changes (333–358), set `_route_next = sim.route_next()`, then call `_show_instruction()`.
  - That block runs when a state arrived, or when the shown epoch or tick changed (328–333).
  - The server sends one state per tick and one per change it carries out, and each change starts a new epoch. Pause and Resume send no state (host.rs:166–172, 407–415).
  - The timeline shows every newer state (crates/sim-protocol/src/timeline.rs:46–63). So the block runs exactly once per state shown.
- **Remove the every-frame call** at 388.
- **Draw from the last answer.** `_show_instruction()` (1079–1087) draws from `_route_next` with the same formatting and no bridge call.
- **New drive.** When `start_exercise` succeeds, next to 281–283, reset `_route_next` to empty and set `_instruction.visible = false`. Leave the text untouched; that matches what the old code showed on the first frame. The failure path (243–247) does not change.
- **Language change.** In `_apply_game_page()` (1050–1070), add `if relabel: _show_instruction()` (relabel is at 1052). A change of language then redraws the line at once, even while paused.
- **Result.** The screen shows the same thing frame for frame; only the number of bridge calls changes. The protocol, sim-core, sim-server and the data do not change.

## 3. Boundaries (D-0098), and what this leaves for T-2281

- **Who owns what.**
  - sim-core owns `RoutePlan` and what an instruction means (route.rs). The timeline owns which state is shown. Neither changes.
  - The bridge owns a drawing-only copy of the plan, one per simulation it starts.
  - The game owns when to ask: once per state shown.
- **The bridge's route contract** after this task:
  - `route_points()`: unchanged.
  - `route_instruction()` and `route_distance_m()`: same meaning, for the shown state. Off the route they give `"route.off"` and -1. With no route or no state they give `""` and -1.
  - `route_next()`: both of those in one answer.
  - `route_work()`: the two counts.
  - Every answer reads only the state the timeline shows.
- **What another client must provide:** the same answers for the same shown state, computed however it likes. The pure function `streets::instruction(map, plan, step, off_route, car)` is the seam.
- **modules.md has no godot-bridge contract,** so the brief's premise does not hold. Its four hand-written contracts are all sim-core's (modules.md:39–40, 192). The contract above goes in drive.md's bridge section, and modules.md stays as it is.
- **Blast radius:**
  - lib.rs gains about 40 lines and stays under the guide (modules.md:61).
  - streets.rs and main.gd change.
  - No data migrates.
- **What T-2281 can rely on.**
  - `route_points()` and `sim_core::route::overlay` are untouched; T-2281 draws its ribbon from them (game/streets.gd:143, 163).
  - `route_instruction`, `route_distance_m`, `route_next` and `route_work` keep their names, types and meanings.
  - The stored plan `self.route` is available for new progress getters.
  - Main's state-change block is the place for redrawing once per state; main.gd:355–358 already updates the lights and traffic there.
  - No protocol change is needed.
  - T-2281 must keep `route_display_queries` passing. None of its getters may compute an instruction every frame.

## 4. Performance (measured first), authorization, privacy

- **Cost model.**
  - Old: on a route, every frame costs 2 × (route search O(routes) + plan build O(route links) + locate O(lane points) + walk O(lanes to the next junction)).
  - New: each state shown costs 1 × (locate + walk), plus one plan build per drive.
  - Memory: one plan per drive, O(route links).
- **Before the first production edit:**
  - Run the example `route_display` (item 5.1) in both debug and release builds.
  - Run `route_display_queries --case=trace` (item 5.2) on the old build.
  - Keep its trace, its timing of the two old calls and its frames per state. These are the "before" figures.
- **After:** run both again. This time the check also times `route_next` and counts the work.
- **Publish** the work counts and timings in checks.md, for the district and for the extended route. As rule 12 asks, include:
  - the command;
  - the machine, from `sysctl -n machdep.cpu.brand_string`;
  - the date;
  - the build: the debug bridge that run.sh builds, and the example in debug and release.
- **The change goes ahead whatever the numbers show,** because the acceptance asks for one plan and one answer. The page states the numbers as measured.
- **Authorization and privacy:** nothing to consider. The bridge runs in the same process, with no network, accounts or personal data. Output goes only to `local/checks/` and the evidence folder.

## 5. Tests and checks

1. **New example `crates/sim-server/examples/route_display.rs -- <run folder>`.**
   - **Two labelled copies of the code.** The example cannot call the bridge, because godot-bridge builds only a cdylib (crates/godot-bridge/Cargo.toml:10–11). So it holds:
     - a verbatim copy of the old path, lib.rs:1071–1089 and streets.rs:116–141, which builds a plan on every call;
     - a copy of the new path, which builds the plan once.
   - **Networks.**
     - Write the district's pack to `<run>/worlds/`, as scenarios.rs:31–51 does.
     - Build the extended test route: cut the district across at 600 seeded places (seed `0x5EED_2280`) and densify it to a point every metre. This is what scenarios.rs:480–495 does with 60 cuts (crates/road-network/src/transform.rs:11, 41, 241).
     - Print the tour's lane count on both networks.
   - **Drives.**
     - Run district-route-clean and district-route-traffic-clean through a `Host` in lockstep on both networks, reading each `StateUpdate`.
     - On the district, also run a third drive, **district-route-off**:
       - Use district-route-clean's inputs up to the first state whose instruction is `route.left.signal`.
       - From there, drive straight on through the signal where the route turns left, as district.gd:136–156 does live with its keep-lane rule (district.gd:187–200).
       - Panic unless some state is off the route within 30 s. End the drive 3 s after the first such state.
   - **Replays.** Write `<run>/district-route-clean.replay`, `<run>/district-route-traffic-clean.replay` and `<run>/district-route-off.replay`, using GetReplay as replay_after_a_fault.rs does.
   - **Assertions.**
     - For every state of every drive, old and new give the same key and the same distance bits.
     - A sweep also compares old and new: every step from 0 to one past the last, at points every 2 m along that step's lane and 2 m past its end, both on and off the route.
     - On the extended network every state is on the route, as it is on the district. If that fails, report it as a finding against rule 13 and use 60 cuts.
   - **Output.** For each network and drive, print:
     - the states, and how many are on the route;
     - the old plan builds (2 per frame) and the new ones (1 per drive, plus 1 answer per state);
     - the median and 99th percentile in µs of a plan build, of the old pair of calls per frame and of a new answer;
     - each drive's totals.
2. **New check `game/tests/route_display_queries.gd` and `.tscn`,** in run-folder form.

   **Commands:**
   ```sh
   mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/route_display_queries.XXXXXX")" && nix develop .. --command cargo run -q --example route_display -- "$run"
   ./run.sh --headless --log-file "$run/route_display_queries.log" res://tests/route_display_queries.tscn --quit-after 120000 -- --run-dir="$run"
   ```
   Before the change, add `--case=trace` after `--run-dir`, because the counting part needs `route_work`.

   **The trace part** runs on both builds. The before and after `route-trace.txt` must be byte-identical; compare them with `cmp`.
   - **Clean drive.**
     - Start the quiet copy with `start_exercise("district_route", "res://tests/district_route_quiet.toml")`. crates/sim-core/tests/exercise.rs:84–95 already keeps it equal to the shipped route.
     - Pause, then play district-route-clean.replay. Wait by the clock, because the server runs the whole replay once to check it.
     - Seek every 30th tick up to the end, then every 120th tick back to the start.
     - After each seek, once the shown tick is the one asked for, write `clean <tick> <1|0> <text if visible>`.
   - **Off-route drive.** Do the same with district-route-off.replay, writing `off …` lines.
   - **Changing exercise.** Start "district", then "free". After each first state, write `start <key> <1|0> <text>`.
   - **Traffic drive.** Start the shipped `district_route`, play district-route-traffic-clean.replay and seek the same way, writing `traffic …` lines.
   - **Timing.**
     - At every 10th sample, time 50 calls of the old pair, and 50 of `route_next` where the bridge has it. Write the medians to `route-timing.txt`.
     - Then resume the quiet replay for 10 s and count frames and shown ticks. That gives the frames per state.

   **The counting part** runs only on the new build, first in the full run. It reads deltas of `route_work()`.
   - **Plans per start.**
     - Starting "free" or "district" adds no plan. After their first state, `route_next()` returns `{"key": "", "distance_m": -1.0}` and the line is hidden.
     - Starting the quiet route adds exactly one plan by the time the call returns. So does starting the shipped route.
   - **Nothing else adds a plan.** These steps must all add none:
     - pause, `play_replay` and the seeks;
     - resuming for 5 s, then 120 paused frames;
     - `take_over`, then a live reset (a reset is declined while a replay plays: host.rs:173–179);
     - a refused replay, while paused: play the traffic replay on the quiet copy, which the server refuses because of its traffic.
   - **Answers per frame.**
     - In every watched frame, the answer count moves by 0 or 1.
     - It moves by 1 in each frame where the shown epoch or tick changed, and by 0 otherwise. The one exception is the frame that brings a new drive's first state.
     - Over the 120 paused frames and the refusal, it does not move at all.
   - **One answer equals the two old ones.** At several states, `route_next()` must exactly equal `route_instruction()` and `route_distance_m()`. Make these calls between watched frames, and subtract them from the counts.
   - **Language.**
     - Write `<run>/texts-de.csv`: a copy of the texts with a `de` column holding "DE " plus the English for every `route.*` key, as game/tests/settings.gd:1012–1031 does.
     - Set `_main.texts` to it. Then, while paused, call `_main.settings.set_value("game", "language", "de")`.
     - On the next frame the line starts with "DE ", and the answer count has not moved.

   The check ends with `ROUTE DISPLAY OK …` or `ROUTE DISPLAY FAIL …`.

   **Red first.** On the old build, the counting part prints `ROUTE DISPLAY FAIL the bridge has no route_work`. The trace part on the old build is the baseline, not a red run.
3. **Regression checks:**
   - `district`, which checks the directions through the bridge's old getters;
   - `drive_help_bindings`, which reads where the line is (drive_help_bindings.gd:49);
   - `exercise_change`, which checks that a new exercise starts clean (checks.md:85).

   Run each with its command from checks.md.
4. **Also run** inside `nix develop`: fmt, clippy with `-D warnings` on all targets, and `cargo test --workspace --no-fail-fast`. Run the full check three times.

There is no window part: everything here runs headless.

## 6. Evidence and the recorded drives

- **Evidence folder:** `/Users/visortelle/.local/state/awsmdb-sim-extra/codex/T-2280/`. It gets:
  - a copy of every touched file, taken before the first edit;
  - each command's log, with `exit=$?`;
  - the example's tables, before and after;
  - both traces and the `cmp` result;
  - `route-timing.txt` from both runs;
  - the machine line and the date;
  - the drive comparison, the documentation lint and `track check`.
- **The build id does not change.** None of its inputs changes (crates/sim-core/build.rs:38–54). There is no new dependency, and Cargo.lock is untouched.
- **All 38 recorded drives stay the same.**
  - Their `sim-headless` output must be byte-identical before and after.
  - Take both runs while no other lane is editing. T-2088 is changing traffic.rs today.
- **Game checks this affects:** route_display_queries (new), district, drive_help_bindings and exercise_change. Each must print OK.

## 7. Pages and handoff draft

**Pages.** Each must stay under 20,000 by the docs.size measure. Run the documentation lint after each one.
- **docs/driving-simulator/sim-game/drive.md** (12,874 now):
  - In "The bridge", after the paragraph about `stop` (61–63), add one sentence: the bridge builds the route's plan once per simulation it starts, and `stop` drops it.
  - Then add the contract from item 3 as a list under a bold heading, "Contract — the bridge's route answers", in the style of controls.md:190 and settings.md:188.
  - In "The display" (153–156), say that the game asks once per state shown and redraws when the language changes.
- **checks.md** (15,936 now):
  - a row for the check, with its commands;
  - `--case=trace` added to the options paragraph (68–70);
  - `route_display_queries` added to the run-folder sentence (61–62);
  - the before and after figures in "What the checks measured" (165–169).
- **sim-game/README.md** (19,658 now): at 140, add one to the number of checks and one to the number that run without a screen, starting from the line as it reads at the time.
- **modules.md**: no change (see item 3).
- Run `project-tracker/track docs touch T-2280 tech <page>` for drive.md, checks.md and README.md.

**Handoff draft.**
- *What:*
  - the bridge builds one route plan per started drive;
  - new getters `route_next` and `route_work`;
  - `streets::instruction` takes the plan;
  - main.gd asks once per state shown;
  - the example `route_display` and the check `route_display_queries`;
  - three pages.
- *How verified:*
  - The example's "before" table, on the district and on the extended route, in debug and release.
  - The old build's trace and timing.
  - After the change:
    - old and new are equal on every state of five drives and across the sweep;
    - the traces are byte-identical;
    - the counting part passed three times;
    - district, drive_help_bindings and exercise_change pass;
    - fmt, clippy and the workspace tests pass;
    - all 38 drives are byte-identical;
    - the documentation lint and `track check` pass.
- *Skipped:*
  - Frames per state in a window.
  - The route map, which is T-2281.
  - modules.md, which has no bridge contract.

## 8. Citations and hashes

Every file:line above comes from my own read today. These are the first 16 hex characters of each file's SHA-256, taken at 2026-12-13T07:38Z; drive_help_bindings.gd was taken at 07:42Z.
- 34eae3c00b08be08  driving-simulator/crates/godot-bridge/src/lib.rs
- d1fb2d9a1b4923b4  driving-simulator/crates/godot-bridge/src/streets.rs
- 3082db9976920926  driving-simulator/crates/godot-bridge/Cargo.toml
- ff7b276aebb2736a  driving-simulator/crates/sim-core/src/route.rs
- cb07876ff8351980  driving-simulator/crates/road-network/src/locate.rs
- b58b53b5b10b741d  driving-simulator/crates/road-network/src/transform.rs
- afde8de7780ec0c8  driving-simulator/crates/sim-protocol/src/timeline.rs
- 34eeb3df43e9cb5b  driving-simulator/crates/sim-server/src/host.rs
- e7d807ffc522ac51  driving-simulator/crates/sim-server/tests/scenarios.rs
- 0b7253e6a9e814cf  driving-simulator/crates/sim-server/examples/replay_after_a_fault.rs
- efc4539901911372  driving-simulator/crates/sim-core/tests/exercise.rs
- 9712426fc0e0465d  driving-simulator/crates/sim-core/build.rs
- 13f9677899b5295c  driving-simulator/game/main.gd
- 570e8db4059d6b2a  driving-simulator/game/streets.gd
- 9b2cb095e90f9418  driving-simulator/game/tests/district.gd
- 8d39fb627f681648  driving-simulator/game/tests/settings.gd
- fc91043e0f7fed4d  driving-simulator/game/tests/drive_help_bindings.gd
- b0595d3527fcb61b  driving-simulator/game/tests/district_route_quiet.toml
- 2bac9a97c99ff21f  driving-simulator/data/exercises/district_route.toml
- 616295cac8f6ee53  driving-simulator/data/scenarios/district-route-clean.toml
- fb7aef47d464f11c  driving-simulator/data/scenarios/district-route-traffic-clean.toml
- d7669485c731f6cc  docs/driving-simulator/sim-game/drive.md
- 001dee393e0184ed  docs/driving-simulator/sim-game/checks.md
- fa6ed1053121af7a  docs/driving-simulator/sim-game/README.md
- 8d340d15bfc1dc7e  docs/driving-simulator/modules.md
- f1f34435936a7f82  docs/driving-simulator/sim-game/controls.md
- 939f6ad59bb729da  docs/driving-simulator/sim-game/settings.md
- be235ee40d93a091  project/tasks/T-2280.md
- d7170d752005d7cb  project/tasks/T-2281.md
