# Plan: T-2205, the engine is started with a key (plan 1)

**Level:** key. D-0160 gives `sim-vehicles` no mark, and "an area without a mark counts as key" (`project/decisions/D-0160.md:114-138`). D-0160's key row says "Fable 5.2 at max writes it; Codex at max reviews it". It is built by "Opus 5.5 at max", and "Codex at max" reviews the change. On 2026-12-12 the owner changed three of those roles, quoted below.

**Planner:** Claude Opus 5.5 at max, on 2026-12-12 (UTC), reading only. It plans in Fable's place, because Fable is at its limit until 2026-12-14 08:00Z. The owner was asked "May Claude Opus 5.5 at max effort write the plans for the simulator's key tasks while Fable is at its limit, with Codex at max reviewing them?" The answer, the same day: "For this and nested sessions yes, opus 5.5 max may do it".

**Reviewer of this plan:** Codex at max.

**Builder:** Codex gpt-6.3-astra at max. The owner, 2026-12-12: "Delegate some stuff to build to codex astra max 6.3". The build comes after T-2250, T-2222 and T-2236 (the claim note, `project/work/T-2205.md`, 2026-12-12T21:17Z).

**Reviewer of the change:** a Claude model in each round, so the model that reviews is never the one that built (D-0154). The owner, 2026-12-12: "For now, Implement everything is clear, I'll ask you to run cross-review later." So the build ends with the task in review and its cross-review still open. Nobody approves and nobody commits.

**The owner's words this task carries out**, 2026-12-06: "a key pair for engine start. It should be realistic. Don't forget about some indication". They are quoted in the spec at `project/specs/SPEC-sim-vehicles.md:634-635`. D-0170, decided, puts "the engine with its realistic start, gearbox and rev counter" second in the game's order, after "Menu and settings" (`project/decisions/D-0170.md:84`).

**Paths.** Every path is relative to the repository's root. A path that starts with `crates/`, `data/` or `game/` is under `driving-simulator/`.

| Name in this plan | What it is |
|---|---|
| the spec | `project/specs/SPEC-sim-vehicles.md` |
| the handover folder | `.git/claude-handover-2026-12-06/sim-extra/T-2205/` |
| `$B` | the handover folder's `build/` (the evidence) |
| `$S` | the handover folder's `scripts/` |
| T-2250's scripts | `.git/claude-handover-2026-12-06/sim-extra/T-2250/scripts/` |
| the brief | `.git/claude-handover-2026-12-06/sim-extra/T-2205/opus-brief-1.md` |

The reviewer may not have the brief, so its words are quoted wherever it decides something.

**Facts.** Each fact names the file and line it was read at, between 2026-12-12 21:20Z and 23:55Z.

- **The tree's fingerprint** comes from the command at `project/reviews/T-2151/baseline/README.md:16`, run in `driving-simulator/`:
  - at 22:02Z: `8bd2a18d324abe03cd396ccfe59be268e67dca616d367ea81fa3326d04767ed2`;
  - at 23:00Z, 23:21Z and 23:53Z: `19ec28163d2ab015c6cf7e0891d2c1e255525b906f2fa57a49c4ba26dfae2853`, over 170 files.
- **Other work moves these files.**
  - T-2250 is building in the checkout now and changes `crates/sim-core/src/traffic.rs` and `traffic_tests.rs`.
  - T-2258 amended the spec at about 22:50Z. That moved the drivetrain's lines by three and the criteria by six. It edited the system model at 23:39Z.
  - So before the first edit, the builder finds every cited line again by its text (§11).
- **The brief's spec lines are stale.** It gives "Acceptance criteria (from line 669)" and "The drivetrain" (from line 303). They now begin at 993 and 560, and this task's criterion is at 1042-1045.

**How the plan was made.** By reading only. The brief: "You write no file and change nothing: read only… Do not run cargo, Godot or any build or test". So a run has given none of the numbers below. Each one a run would give is marked as an estimate, and the builder measures it.

## 0. Is the task still worth doing as written

**Yes, still needed. Earlier work did part of the groundwork, and no amendment is needed.**

**Prepared by T-2202:** it put both controls into the input.

- `Input.starter` is a held flag.
- `Presses::IGNITION` is bit 13 (`crates/sim-core/src/input.rs:129`), named "ignition" at `:153`.
- On the wire: `presses::IGNITION` (`crates/sim-protocol/src/lib.rs:77`) and `InputFrame.starter`.
- Their conversion is at `crates/sim-server/src/convert.rs:31`, `:65` and `:93`.
- A scenario entry has `starter` and `press` (`crates/sim-server/src/scenario.rs:185`).

**Prepared by T-2204:** it made the drivetrain state.

- `Drivetrain` holds the flags `ignition` and `running` (`crates/sim-core/src/drivetrain/mod.rs:62-71`).
- `EngineAtStart` is `running` or `off` (`drivetrain/params.rs`).
- A scenario has an `engine` key (`scenario.rs:41`, applied at `:139`).
- The vehicle has `engine_at_start`, which a file may not give (`vehicle/params.rs:58-61`).

**Missing.** A search, `grep -rn '\.starter\b\|IGNITION' crates`, finds only the input path in production code.

- Nothing reads the starter or the ignition. A stalled engine runs again only after a reset: the gap marked T-2205 in `docs/driving-simulator/sim-vehicles/README.md`.
- The state has no engine turning on the starter, no wait lamp's time, no lamps and no event of a start.
- The protocol sends no lamp and no engine state.
- No key is bound to either control.
- The bridge sends no starter (`crates/godot-bridge/src/lib.rs:124-149`), and the game starts every drive with the engine running.

**No decision or amendment has overtaken it.** T-2258's amendment changed the cabin and recording-compatibility sections, not the drivetrain's text: §2 quotes it unchanged.

**Readings where the spec is silent.** Each is this plan's choice. §13 lists them again, so the reviewer can refuse any one.

1. **The clutch lock** is met when `clutch_fraction() >= bite_range[1]`. That is the test by which the clutch lets a slot be taken (`mod.rs:230`, `open`).
2. **The engine lamp is a bulb check.** It is lit while the ignition is on and the engine does not run, and goes out with the battery and oil lamps once it runs. The spec says when those two go out (644-645), and nothing of the engine lamp. No fault model exists, so an engine lamp that stayed lit would claim a fault there is not.
3. **`automatic_v0` turns at 0 rad/s on the starter.** Its engine has no speed, as its view says today (the doc of `DrivetrainView`, `mod.rs:98`).
4. **The lamps are worked out from the state** when the view is made. They are not stored.
5. **Whether the wait lamp was lit is fixed as the turn begins.** A lamp that goes out during a long turn does not shorten it. The spec: "longer by the file's factor if a diesel's wait lamp was still lit" (643-644).
6. **Whether the starter was held in the last tick is state.** So a refused start is told once per press, not every tick, and a restored snapshot goes on the same way.
7. **A drive that starts with the engine running** has its ignition on and no wait time left.
8. **A lock lost while the engine turns** stops the turn, and its refusal's event is raised. Examples: the selector moved out of P, or the clutch let up.
9. **The locks are the spec's, not the brief's.** The brief names them "in gear without the clutch, the vehicle moving, the preheat". The spec's three are the selector in P or N, the clutch pressed, and the gearbox in neutral (640-642). The spec is the design:
   - the vehicle's motion is no lock;
   - a lit wait lamp makes a start longer (643-644) and never refuses one.

   Reading the brief's words as binding would be a spec amendment, not the builder's choice.
10. **A starter held through a stall** turns the engine again at once, as it would from the stopped state.
11. **Switching the ignition on while the starter is held** begins the turn without a new press. The spec asks for no new press.

## 1. What is asked

**The criterion.** The spec at 1042-1045, marked T-2205, verbatim:

> The engine is started with a key: the ignition, the starter, the three locks, a diesel's wait lamp, the lamps as state and in the protocol; the game's modes start with the engine off, with keys bound and shown in the game's help. Evidence: recorded drives (a start; a start refused in gear; a diesel started before and after its lamp went out; a stall and a new start); the game's check without a screen; the baseline compare.

**The task's acceptance** (`project/tasks/T-2205.md`): "the criterion above holds and is proven by a named test or check".

**The design text**, all in the spec:

| Section | Lines |
|---|---|
| The drivetrain's state | 562-566 |
| Units | 590-598 |
| Stalling | 600-603 |
| The `automatic_v0` row | 609 |
| The controls table's ignition and starter rows | 627-628 |
| Starting the engine | 634-648 |
| What the instrument cluster is sent | 650-653 |
| The sedan's rev counter | 655-657 |
| What the game is sent | 902-906 |
| The version table | 925-934 |
| Authorization notes: the restore checks | 1143-1145 |
| Boundaries note: the drivetrain's line | 1165-1168 |
| Verification | 1190-1196 |

**Where this plan answers each of the brief's nine items:**

| Brief item | Here |
|---|---|
| 1. Still needed, partly delivered, or an amendment | §0 |
| 2. The state, the snapshot and its checks, the build id, the version | §3.3, §3.6, §3.8 |
| 3. The controls through the protocol, the replay and the timeline; the keys | §3.9, §3.10, §9 |
| 4. The starter's rule and numbers, the locks, the wait lamp, the lamps, a stall | §3.2, §3.4, §3.5, §3.7 |
| 5. The modes start with the engine off; today's drives and checks keep passing | §3.4, §3.10, §8 |
| 6. The tests, each red first where it can be | §4, steps 1 to 6, and its table |
| 7. The order, the fingerprints, the commands | §4, §8 |
| 8. Performance, security, module sizes | §3.11, §6 |
| 9. The pages, what is left out, the risks, the size, a split | §7, §12, §14 |

## 2. What is true today (the facts the design stands on)

**The drivetrain**, `crates/sim-core/src/drivetrain/mod.rs`: 515 lines, 503 of them production by `tools/module-graph.py`.

- Lines 1-20 import `use crate::{DT, Input, Lever, Presses};`.
- Line 17 is `pub use params::{DrivetrainParams, EngineAtStart, MIN_RADIUS_M, Scheme};`.
- Constants: `RPM = TAU / 60.0` (28), `CEILING = MAX_RPM * RPM` (30), then `STOPPED_SPEED` (0.3) and `PEDAL_PRESSED` (0.1).
- `Selector` is declared at 36.
- `Drivetrain { ignition: bool, running: bool, engine_speed: f32, held: bool, gearbox: GearboxState }` is at 62-71.
- `Push` is at 75. `SelectorEvent { Moved(Selector), Refused(Selector) }` is at 86-91.
- `DrivetrainView` (93-107) has `ignition`, `running`, `engine_speed` ("0 for the scheme automatic_v0, whose engine has no speed"), `direction`, `held`, `taken` and `asked`. It derives `Clone, Copy, Debug, PartialEq`.
- `new` (109-128) sets `running` from `EngineAtStart::Running` and sets `ignition` equal to it. It gives the idle speed when running. The gearbox starts at `Selector(Park)` or at `Lever { taken: Neutral, asked: Neutral }`.
- `step` (130-148) takes `(&mut self, params: &DrivetrainParams, radius_m: f32, input: &Input, speed: f32, events: &mut Vec<SelectorEvent>) -> Push`. It hands each gearbox to `step_automatic` or `step_manual`.
- `step_automatic` (150-205):
  - pushes `SelectorEvent::Moved` at 180 and `SelectorEvent::Refused` at 182;
  - line 196: `if brake > 0.0 || over_reverse_limit || !self.running { traction = 0.0; }`.
- `step_manual` (207-260):
  - `let travel = input.clutch_fraction();` (219);
  - `fits` at 229 and `open = travel >= clutch.bite_range[1]` at 230;
  - at 247-252, the engine is turned only `if self.running`; otherwise the holding torque applies;
  - nothing in it changes `engine_speed` while the engine is stopped.
- `turn_engine` (262-279) stalls the engine at 273-277: `self.running = false; self.engine_speed = 0.0; self.held = false;`.
- `view()` is at 301-315. `check` (317-368) refuses with these messages:
  - "the running engine turns at {speed} rad/s, not from its stall speed, {stall}, to {CEILING}";
  - "the stopped engine turns at {speed} rad/s";
  - "the clutch is held with the engine stopped or in neutral";
  - after the match: "the engine runs with the ignition off".
- The test helpers `set_selector` and `set_engine_speed` are at 370-380.

**The table**, `drivetrain/params.rs` (296 lines):

- `Scheme` is `AutomaticV0` or `Manual`. `EngineAtStart` is `#[default] Running` or `Off`.
- `DrivetrainParams` (44-60) has `#[serde(deny_unknown_fields)]`, `scheme`, three numbers with serde defaults, and the optional `engine`, `clutch` and `gearbox`.
- `has_engine()` (102-104) is true for `Manual`. `manual()` is at 107.
- `check()` (116-155) ends in `match self.scheme { … }`.
- Its helpers `above_zero`, `from_to` and `refuse` word their refusals "{entry}{name} must {rule}, found {value}". The rules read "be above 0 and at most {max}" and "be from {min} to {max}".
- `MAX_RPM` is 100_000.

**The input**, `crates/sim-core/src/input.rs`:

- `PEDAL_FULL = u16::MAX` (42).
- `Lever` (78) has `#[default] None`, `Neutral`, and slots renamed "1" to "8".
- `Presses::IGNITION` (129); the names table holds "drive" at 148 and "ignition" at 153.
- `from_name` (159), `contains` (166) and `with` (170).
- `clutch_fraction()` (195-197) is `clutch as f32 / PEDAL_FULL as f32`.
- `pedal_from_fraction(x)` (206-209) is `(x.clamp(0.0, 1.0) * PEDAL_FULL as f32 + 0.5) as u16`.

So pedal 42,598 reads 0.6500038, and 42,597 reads 0.6499886. No pedal value reads exactly 0.65.

**The vehicle**, `vehicle/mod.rs`:

- `SelectorEvent` is imported at 28.
- `apply_input` (239-263) maps the drivetrain's events into the simulation's at 256-259.
- `start_drivetrain` (444-449) makes the drivetrain at a drive's start, and at every reset, from `engine_at_start`.
- A restored snapshot is checked against its description (the spec, 1143, cites `vehicle/mod.rs:136`).

**The simulation's events**, `event.rs`: `Event { Reset, SelectorMoved(Selector), SelectorRefused(Selector), Fault(FaultKind), StopSignal, Finished }`, with `use crate::{FaultKind, Selector};`. The events are kept in the state, so they are serialised.

**The library**, `lib.rs`:

- `pub use drivetrain::{DrivetrainView, EngineAtStart, Gear};` at 35.
- The restore checks the configuration at 152, then the vehicle at 163.
- `Event::Reset` is at 370. `view.running` is read at 642.

**The formats.**

- The snapshot's `FORMAT_VERSION` is 11 (`snapshot.rs:19`). Its history ends "…11 what the description draws, its cab, its lamps and its parts, T-2209)."
- The protocol's `PROTOCOL_VERSION: u16 = 13` (`crates/sim-protocol/src/codec.rs:19`). Its history ends "…13: what the vehicle's file draws in the welcome, its parts, its lamps, the driver's eye and each axle's place, track and tyres)."
- The replay is at 6 and the checkpoint at 3.
- The spec's version table (925-934, marked T-2259) says "Take the next free version at each change of a serialised layout. Check the numbers again at implementation." It also says "Replays and checkpoints embed snapshot bytes. A new snapshot layout alone leaves both outer versions unchanged."

**The build id.** Rule 5 of `docs/driving-simulator/system-model.md` (110-128) and `crates/sim-core/build.rs` define it as a hash of:

- the code and manifests of sim-core and road-network;
- the workspace's manifest and lock file;
- the build script;
- the compiler's version.

No data file is in it. So any change to sim-core's code refuses every recording made before it.

**The protocol**, `crates/sim-protocol/src/lib.rs` (572 production lines):

- `StateUpdate` (368) has `selector: Selector` (377) and `controls: ControlsState` (378). `ControlsState` is at 522.
- `Event` (559) is `Reset, SelectorMoved, SelectorRefused, Fault(String), StopSignal, Finished`.
- The round-trip test's literal is at 610 and its event list at 637-639. The text at 896 says the protocol "speaks version 13".
- `StateUpdate` literals are at `lib.rs:610`, `timeline.rs:107` and `crates/sim-server/src/convert.rs:141`.
- `crates/sim-server/src/host.rs:419`, `crates/sim-server/tests/server.rs:83` and `crates/sim-server/tests/traffic_messages.rs:390` build one by struct update.
- Only the bridge (265-270) matches on this `Event` in production code.

**The server.**

- `convert.rs` (412 production lines):
  - `state_update` (138), with `controls: ControlsState {` at 147;
  - `fn event(event: &sim_core::Event) -> Event` (402), with qualified arms;
  - its tests are tables of pairs.
- `host.rs:344-372`: `same_setup` compares the welcome's vehicle description (`VehicleInfo`), the exercise, the rules and the world. It does not compare the drivetrain table or `engine_at_start`.
- `bin/sim-headless.rs:8-12` gives its usage. `--check` compares only the faults' kinds and whether the drive finished.

**The drives.**

- `data/scenarios/` holds 38 top-level drives and a `starts` folder:
  - 34 use `vehicle = "../vehicles/sedan.toml"`;
  - 4 use `"../../crates/sim-core/tests/vehicles/manual.toml"`;
  - none sets `engine`, holds the starter or presses the ignition (by `grep`).
- `crates/sim-server/tests/scenarios.rs` runs every top-level drive.
- `manual-stall.toml` puts the clutch down in first and takes two looks. Then "the clutch let go at once, with no accelerator. The engine stalls, the car comes to rest less than a metre from its start" (its header).
- `manual-move-off.toml` brakes at 0.3.
- An entry's held controls hold until the next entry, and a control it leaves out is at rest (`scenario.rs:5`).

**The tests that hold today's behaviour.**

- `drivetrain/tests.rs` (1,116 lines):
  - its imports are at 3;
  - `tick()` (47-56) asserts no events;
  - `plain(torque)` (74-96) sets the stall, idle and largest speeds to 1.0, 2.0 and `MAX_RPM` and asserts the check passes;
  - view literals are at 103, 112 and 121;
  - `SelectorEvent` is used at 181, 183 and 204;
  - `.running` is set by hand at 713, 810 and 896-897;
  - `keeps_its_numbers_finite` (875-916) restarts the engine by hand. `CORNERS` is at 920-945;
  - `a_state_no_tick_leaves_is_refused` is at 1036-1101 and `a_state_is_written_and_read_back` at 1103-1116.
- `drivetrain/params_tests.rs`:
  - `AUTOMATIC` (6-13) and `MANUAL` (15-40), with `bite_range = [0.35, 0.65]` at 32;
  - `manual()` (57);
  - `without(name)`, which cuts to the next `[drivetrain.` or to the end;
  - the scheme swap (164).
- `tests/drivetrain_alone.rs`:
  - The drivetrain compiles with only `crate::{DT, Input, Lever, Presses}`. Its tests may also use `crate::input::{PEDAL_FULL, pedal_from_fraction}`. The only crates it may name are serde, postcard and toml.
  - A word check reads each line of `mod.rs` and `params.rs` up to its `//`. String literals count.
  - Refused words: `extern, time, env, log, ln, exp, sqrt, powf, sin, cos, tan, rand, random, HashMap, unsafe, Instant, SystemTime, cfg_attr`.
  - `cfg` is allowed only in an exact `#[cfg(test)]` line. Tokens such as `time_s`, `round`, `max` and `abs` pass.
- `tests/input.rs`: `unread()` holds the starter every third tick and presses the ignition among eight presses. It proves a drive does not change, and its doc names T-2205.
- `crates/sim-server/tests/drivetrain_drives.rs` holds the patterns to copy:
  - `load` and `drive`;
  - the `RESTORED` table;
  - the host in lockstep, with `PlayFrom` and `TakeOver`.

  It reads `view.drivetrain.running` at 69, 94, 98, 110, 133 and 139.
- `tests/drivetrain.rs` reads `ignition` and `running` on views. Its `a_manual_gearbox_costs` (285-333, ignored) measures a tick.
- `tests/axles.rs`: `an_axle_costs` (ignored).
- `crates/sim-server/tests/traffic_messages.rs` prints a state message's size. It is not ignored, and it fails only if a traffic record's size changes.

**Every drivetrain table** (`grep -rn 'scheme = ' crates data game`):

- `drivetrain/params_tests.rs:9`, `:18` and `:164`;
- `vehicle/params_tests.rs:112`, in the `variant()` helper (104-116);
- `vehicle/wheel_tests.rs:590`;
- `tests/axles.rs:116`;
- `tests/variants.rs:48`;
- `tests/vehicles/three-axle.toml`: the base unit's table at 90-95 ("not driven: the first variant's stands in its place") and two `[variant.drivetrain]` tables at 161 and 177;
- `tests/vehicles/manual.toml:68`;
- `data/vehicles/sedan.toml:85`.

No `DrivetrainParams {` literal exists outside its declaration. A `[variant.drivetrain]` replaces the base unit's table whole. `vehicle/params_tests.rs:1029-1031` cuts `manual.toml`'s text from `[drivetrain.engine]` to `[brakes]` into a variant, after cutting the variant's own text before `max_force_n`. `game/menu.gd:500-522` copies the sedan's file text. No GDScript writes a drivetrain table.

**The data files.**

- `sedan.toml`:
  - Its header (1-26) defines the grades: "B = typical published value…; C = estimate or tuned in this slice…; D = a design choice".
  - Its Date passage ends "…the drawing, the file's last tables, 2026-12-11."
  - `[drivetrain]` is at 84-88, followed by `[brakes]`.
- `manual.toml`:
  - Its header (1-11) names its readers. It says "Date: 2026-12-10. Grade: D, a choice of the tests, for every value of the drivetrain".
  - Its engine table is at 70-78: idle 800, stall 400, largest 6000.
  - The clutch is at 80-82 and the gearbox at 84-89, followed by `[brakes]`.
- `three-axle.toml`: its header (1-10) says "Date: 2026-12-09. Grade: D, a choice of the tests".
- `data/exercises/free.toml`: `speed_limit_kmh = 50.0`, no traffic.

**The controls table**, `data/settings/controls.csv`:

- Its comment lines (25-28):
  - Source: "every input is the one the game had before the player could change it (game/main.gd on 2026-12-08)."
  - Licence.
  - `# Date: 2026-12-08`.
  - Grade D.
- Its columns are `action,group,kind,keys,pad,pair,fixed,in_list` (29), then the rows (30-63). `selector_down,gears,button,F,dpad_down,,,` is at 36.
- Kind `button` covers both held and pressed controls: `handbrake` (34) and `horn` (42) are held, and `lights` (40) is pressed.
- No row holds the keys Y and U, or the gamepad's `left_stick` and `right_stick` buttons (the stick presses).

**The texts file**, `data/text/texts.csv`: `control.group.gears,"Gears and engine"` is at 224, and `control.selector_down,"Selector down"` at 238.

**`crates/sim-core/tests/texts.rs`** checks:

- controls.csv's comment lines: no double quote, and one date in the form YYYY-MM-DD;
- the group order;
- default clashes;
- pad names;
- a text for every row.

**The game, `game/main.gd`.**

- `HELP` (44-48) has five lines, the first "W S A D / arrows drive · Space handbrake · R F selector up, down (P R N D)".
- `PRESS_ACTIONS` (52-55); `SELECTOR_REFUSED`; the autopilot's doc (66-69); `var autopilot` (70).
- `_physics_process` (303-309) holds the one `send_input` call (309).
- `_on_event` (381-399) splits an event at ":".
- `_unhandled_input` sends presses at 436-438. `_read_controls` is at 533-556.
- The help label (682-693) is shown by the setting `show_keys`, whose default is `on` (`data/settings/settings.csv:35`).
- `start_exercise` (215). A mode is started as `start_exercise(modes.get_mode(mode)["first"])` (813).
- `drive_off` (957-962) holds the brake, presses "drive" and waits for D.
- The screenshot run binds `right_stick` to `look_right_shoulder` (992), draws the test truck (1000-1019) and awaits `drive_off` at 1076 and 1082.

**The bridge**, `crates/godot-bridge/src/lib.rs` (1,260 production lines):

- `send_input` (124-149) has six parameters.
- `press` (150-161) accepts any name in `Presses::NAMED`, "ignition" among them.
- `take_events` (255-270) returns a `PackedStringArray`. `selector()` (330-335) returns a `GString`.
- `start_server` (1185) reads the vehicle with `VehicleParams::from_toml` (1193) and builds `SimConfig {` (1223).
- `selector_letter` is at 1253.

**The controls code**, `game/controls.gd`:

- `BUTTONS` (24-31).
- `resolved()` (109-147) warns "%s does two things: %s and %s".
- `change()` (159-184) refuses an input that another control holds, except the engine's `ui_*` rows.

**The checks.**

- Every caller of `drive_off` awaits it: `settings.gd:417`, `instruments.gd:34`, `exercise.gd:37`, `smoke.gd:31`, `wheels.gd:85`, `vehicle_model.gd:179`, `stop_sign.gd:28`, `district.gd:96`, `drawing.gd:38`, and `main.gd:1076` and `1082`.
- The only scripted accelerator not after `drive_off` is at `menu.gd:852` and `rewind_finish.gd:123`. `exercise_change` and `traffic` only brake.
- `wheels.gd` and `vehicle_model.gd` load the test truck, an `automatic_v0`.
- `row_gone.gd` plays a replay that `crates/sim-server/examples/replay_after_a_fault.rs` writes into its run folder at check time (its header, 1-10).
- `game/tests/controls.gd`:
  - `NEW_STICKS` and `NEW_BUTTONS` are at 97-108;
  - finding F1 (734-752) takes `JOY_BUTTON_RIGHT_STICK` for `look_right_shoulder`;
  - part H (1250-1256) takes it for `fault_list`;
  - part F (975-1082) drives in the district with the default keys, then gives every changeable control a new key and a new gamepad input;
  - `_every_button` (755-790) counts each button's holder as it runs.
- `rewind_finish.gd`: `_begin` (76-88), `_enter("off")` at 87 and 116, and the "off" phase (117-123). T-2252, in review, holds uncommitted changes to this file.
- `menu.gd`: `STEP_LIMIT := 900` (34). `_finish_under_the_pause_menu` (843-) is called at 389, 407 and 424. `_until` is at 1202.

**The pages**, as counted by `pageSize` (`project-tracker/packages/core/src/docshape.ts`; the budget is 20,000 at :39):

| Page | Counted characters |
|---|---|
| sim-vehicles/README | about 19,305 (about 700 left) |
| sim-game/README | 19,688 |
| settings | 19,502 |
| sim-core/README | 19,293 |
| description | 16,132 |
| controls | 15,569 |
| drivetrain | 12,926 |
| checks | 12,116 |
| modules | 11,824 |
| drive | 11,481 |
| faults | 11,179 |
| sim-core/messages | 9,211 |

**Module sizes now** (production lines by `tools/module-graph.py`):

| File | Lines |
|---|---|
| `drivetrain/mod.rs` | 503 |
| `drivetrain/params.rs` | 296 |
| `vehicle/mod.rs` | 546 |
| `vehicle/params.rs` | 945 |
| the bridge | 1,260 |
| `sim-protocol/src/lib.rs` | 572 |
| `convert.rs` | 412 |
| `sim-core/src/lib.rs` | 600 |

`project/module-sizes.yaml` is stale: it gives the bridge 1,218 and `vehicle/params` 872.

**The spec's drivetrain text**, 560-657, is word for word as before T-2258. Only its lines moved.

## 3. The design

### 3.1 The module, and which way it depends

**Where the new simulation code goes.** All of it goes in `crates/sim-core/src/drivetrain/`:

- the starter's table in `params.rs`;
- its state, its tick, its lamps and its events in `mod.rs`.

**What the drivetrain may name.** Still only `crate::{DT, Input, Lever, Presses}`.

**Its events.** It gives its own events, `DrivetrainEvent`. The vehicle maps them into the simulation's `Event`, as it maps the selector's events today (`vehicle/mod.rs:256-259`). So the drivetrain still knows nothing of the simulation's events: "Must never know" in `docs/driving-simulator/modules.md`, *Contract — sim-core/drivetrain*. The simulation's `Event` names the drivetrain's `StarterRefusal`, as it names its `Selector` today.

**The rest of the chain.**

- The server converts.
- The bridge puts the state into words.
- The game binds two keys and draws no lamp yet (T-2206).

**The rename.** `SelectorEvent` becomes `DrivetrainEvent`, because the step now gives more than the selector's events.

### 3.2 The `[drivetrain.starter]` table

In `drivetrain/params.rs`, beside the other tables:

```rust
/// The longest the starter's or the wait lamp's seconds may be. With the largest factor that is 600 s, 36,000
/// ticks, which the state's u16 holds.
const MAX_SECONDS: f32 = 60.0;
/// The most times longer a start may take while the wait lamp is lit.
const MAX_WAIT_FACTOR: f32 = 10.0;

/// How the engine is started (the spec's *Starting the engine*).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Starter {
    /// What the starter needs before it turns the engine.
    pub lock: StarterLock,
    /// Seconds on the starter before the engine fires.
    pub time_s: f32,
    /// The scheme manual's: the engine's speed on the starter, rpm.
    #[serde(default)]
    pub speed_rpm: Option<f32>,
    /// A diesel's: how long its wait lamp stays lit after the ignition is switched on, s.
    #[serde(default)]
    pub wait_s: Option<f32>,
    /// A diesel's: how many times longer a start takes that begins while the wait lamp is lit.
    #[serde(default)]
    pub wait_factor: Option<f32>,
}

/// What the starter needs before it turns the engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StarterLock {
    /// The selector in P or N (an automatic).
    ParkOrNeutral,
    /// The clutch pressed to the bite's upper end or past it (a manual that has the lock).
    Clutch,
    /// The lever's neutral.
    Neutral,
}
```

**The new field.** `DrivetrainParams` gains `#[serde(default)] pub starter: Option<Starter>,` after `gearbox`. `Starter` and `StarterLock` stay public inside the private `params` module and are not re-exported, as `Engine` is not.

**How it is checked.** `check()` becomes `match self.scheme { … }?;` followed by `self.check_starter()`. So every refusal of today comes first, in today's words. `check_starter` uses the file's own helpers, so a variant's refusal carries its prefix as the others do.

| Case | Refusal |
|---|---|
| no table | `drivetrain.starter must be given, found none` |
| `automatic_v0` with `clutch` or `neutral` | `drivetrain.starter.lock must be park_or_neutral with the scheme automatic_v0, found clutch` (or `neutral`) |
| `manual` with `park_or_neutral` | `drivetrain.starter.lock must be clutch or neutral with the scheme manual, found park_or_neutral` |
| `time_s` not finite, at or below 0, or above 60 | `drivetrain.starter.time_s must be above 0 and at most 60, found {v}` |
| `speed_rpm` given with `automatic_v0` | `drivetrain.starter.speed_rpm is the scheme manual's, found {v} with the scheme automatic_v0` |
| no `speed_rpm` with `manual` | `drivetrain.starter.speed_rpm must be given with the scheme manual, found none` |
| `speed_rpm` out of range | `drivetrain.starter.speed_rpm must be above 0 and at most 100000, found {v}` |
| one of `wait_s` and `wait_factor` alone | `drivetrain.starter.wait_s and drivetrain.starter.wait_factor must be given together, found only drivetrain.starter.wait_s` (or `wait_factor`) |
| `wait_s` out of range | `drivetrain.starter.wait_s must be above 0 and at most 60, found {v}` |
| `wait_factor` out of range | `drivetrain.starter.wait_factor must be from 1 to 10, found {v}` |

**No refused word in a literal.** No string literal above holds a word the word check refuses: `time_s` is one token, and the words "time", "log" and "sin" appear nowhere alone.

**Why each lock fits its scheme.**

- An automatic has no clutch. Its gearbox is a selector, so the lever's neutral can never be met.
- A manual has no selector.
- So a lock that could never be met is refused when the file is read, not in a drive.

**The data**, each value with its grade, in the file's own words:

| File | Starter | Grades |
|---|---|---|
| `data/vehicles/sedan.toml`, a new `[drivetrain.starter]` after `[drivetrain]`'s keys | `lock = "park_or_neutral"`, `time_s = 0.8` | lock D, time C (an estimate: a warm petrol engine fires in under a second) |
| `crates/sim-core/tests/vehicles/manual.toml`, after `[drivetrain.gearbox]`'s keys and before `[brakes]` | `lock = "clutch"`, `time_s = 1.0`, `speed_rpm = 250.0`, `wait_s = 3.0`, `wait_factor = 3.0` | all D, a choice of the tests |
| `crates/sim-core/tests/vehicles/three-axle.toml` | `park_or_neutral`, `time_s = 1.0` | D |

- **The sedan's header.** Its Date passage gains "; the starter, `<the build's date>` (T-2205)". The D definition covers the lock: the spec's lock for an automatic.
- **The manual test vehicle's header** names the four new drives and `crates/sim-server/tests/engine_start_drives.rs` among its readers. Its Date gains the starter's date.
- **The test truck** needs three tables: `[drivetrain.starter]` after the base table's keys, and `[variant.drivetrain.starter]` after each variant's drivetrain keys.
- **The inline tables:**
  - `AUTOMATIC` in `drivetrain/params_tests.rs` gets park_or_neutral and 0.8;
  - `MANUAL` gets the manual test vehicle's starter as its last table, so `without("gearbox")` still cuts only the gearbox;
  - the `variant()` helper in `vehicle/params_tests.rs` gets `[variant.drivetrain.starter]` after `reverse_max_speed_kmh`. So the cut before `max_force_n` at 1029-1031 drops it, and the copied manual tables bring their own.
- `vehicle/wheel_tests.rs:590`, `tests/axles.rs:116` and `tests/variants.rs:48` get park_or_neutral and 0.8 each.
- The builder finds every table again with `grep -rn 'scheme = ' crates game data`, from `driving-simulator/`.

### 3.3 The state

The spec's state (562-566): "`ignition`: off or on." / "`engine`: stopped, turning on the starter (with the ticks it has turned), or running; and its speed." / "`preheat`: the ticks left until a diesel's wait lamp goes out."

```rust
/// The engine: stopped, turning on the starter, or running.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum EngineState {
    Stopped,
    /// `turned` ticks on the starter so far; `wait_lit`, whether the wait lamp was lit as the turn began.
    Turning { turned: u16, wait_lit: bool },
    Running,
}
```

**The new struct.** `Drivetrain` becomes `{ ignition, engine: EngineState, engine_speed, held, gearbox, preheat: u16, starter_held: bool }`.

- `engine` takes `running`'s place.
- `preheat` and `starter_held` are added at the end.
- `wait_lit` and `starter_held` are this plan's choices (readings 5 and 6). Each holds a fact a restored drive needs to go on the same.

**What `new` sets.**

- `engine` is `EngineState::Running` or `EngineState::Stopped`.
- `ignition` is true exactly when the engine runs.
- `preheat` is 0 and `starter_held` is false.

### 3.4 A tick of the drivetrain

`step` keeps its parameters; only its event type changes:

```rust
pub fn step(&mut self, params: &DrivetrainParams, radius_m: f32, input: &Input, speed: f32,
            events: &mut Vec<DrivetrainEvent>) -> Push {
    self.switch_ignition(params, input);
    let push = match self.gearbox { /* today's two arms, unchanged */ };
    self.turn_starter(params, input, events);
    push
}
```

**Why this order.**

- The ignition goes first, so an engine switched off has stopped before the gearbox works out this tick's force.
- The starter goes last, so an engine that fires drives from the next tick.
- A stall in this tick's gearbox step is seen by the starter in the same tick.

**The step's doc** gains "…, a start and each start refused".

```rust
/// The ignition's press switches it. Switched on, a diesel's wait lamp is lit for its ticks; switched off, the
/// engine stops. Without a press the wait lamp's ticks count down.
fn switch_ignition(&mut self, params: &DrivetrainParams, input: &Input) {
    if !input.presses.contains(Presses::IGNITION) {
        self.preheat = self.preheat.saturating_sub(1);
    } else if self.ignition {
        self.ignition = false;
        self.preheat = 0;
        self.stop_engine();
    } else {
        self.ignition = true;
        self.preheat = wait_ticks(params);
    }
}

/// The starter, after the gearbox's step: held, it turns a stopped engine with the ignition on and the vehicle's
/// lock met, until the engine fires. A refused press, or a lock lost while the engine turns, is told once.
fn turn_starter(&mut self, params: &DrivetrainParams, input: &Input, events: &mut Vec<DrivetrainEvent>) {
    let starter = params.starter.as_ref().expect("a checked table has its starter");
    let pressed = input.starter && !self.starter_held;
    self.starter_held = input.starter;
    let turning = match self.engine {
        EngineState::Running => {
            if pressed {
                events.push(DrivetrainEvent::StarterRefused(StarterRefusal::Running));
            }
            return;
        }
        EngineState::Turning { .. } => true,
        EngineState::Stopped => false,
    };
    if !input.starter {
        if turning {
            self.stop_engine();
        }
        return;
    }
    if let Some(why) = self.refusal(params, starter.lock, input) {
        if pressed || turning {
            events.push(DrivetrainEvent::StarterRefused(why));
        }
        if turning {
            self.stop_engine();
        }
        return;
    }
    let (turned, wait_lit) = match self.engine {
        EngineState::Turning { turned, wait_lit } => (turned + 1, wait_lit),
        _ => (1, self.preheat > 0),
    };
    let speed = starter.speed_rpm.unwrap_or(0.0) * RPM;
    if turned >= starter_ticks(starter, wait_lit) {
        let stall = params.engine.as_ref().map_or(0.0, |engine| engine.stall_rpm * RPM);
        self.engine = EngineState::Running;
        self.engine_speed = speed.max(stall);
        events.push(DrivetrainEvent::EngineStarted);
    } else {
        self.engine = EngineState::Turning { turned, wait_lit };
        self.engine_speed = speed;
    }
}

/// Why the starter may not turn the engine now, if it may not.
fn refusal(&self, params: &DrivetrainParams, lock: StarterLock, input: &Input) -> Option<StarterRefusal> {
    let pressed = params.clutch.as_ref().is_some_and(|clutch| input.clutch_fraction() >= clutch.bite_range[1]);
    if !self.ignition {
        Some(StarterRefusal::IgnitionOff)
    } else if !self.gearbox_meets(lock) || (lock == StarterLock::Clutch && !pressed) {
        Some(match lock {
            StarterLock::ParkOrNeutral => StarterRefusal::Selector,
            StarterLock::Clutch => StarterRefusal::Clutch,
            StarterLock::Neutral => StarterRefusal::Neutral,
        })
    } else {
        None
    }
}

/// Whether the gearbox is where the lock wants it; the clutch lock asks the pedal, not the gearbox.
fn gearbox_meets(&self, lock: StarterLock) -> bool {
    match lock {
        StarterLock::ParkOrNeutral => {
            matches!(self.gearbox, GearboxState::Selector(Selector::Park | Selector::Neutral))
        }
        StarterLock::Neutral => matches!(self.gearbox, GearboxState::Lever { taken: Gear::Neutral, .. }),
        StarterLock::Clutch => true,
    }
}

fn stop_engine(&mut self) {
    self.engine = EngineState::Stopped;
    self.engine_speed = 0.0;
    self.held = false;
}
```

Free functions in the same file:

```rust
/// Ticks on the starter before the engine fires: the file's seconds, times its factor if the wait lamp was lit
/// as the turn began.
fn starter_ticks(starter: &Starter, wait_lit: bool) -> u16 {
    let factor = if wait_lit { starter.wait_factor.unwrap_or(1.0) } else { 1.0 };
    ticks(starter.time_s * factor)
}

/// The wait lamp's ticks after the ignition is switched on; 0 for a vehicle without one.
fn wait_ticks(params: &DrivetrainParams) -> u16 {
    params.starter.as_ref().and_then(|starter| starter.wait_s).map_or(0, ticks)
}

/// Seconds as whole ticks, at least one.
fn ticks(seconds: f32) -> u16 {
    (seconds / DT).round().max(1.0) as u16
}
```

**Matching the code.** The engine's stall field is whatever `check` (317-368) reads for its stall speed; the builder uses that name. The import line becomes `use params::{Clutch, Engine, Gearbox, MAX_RPM, Starter, StarterLock, torque_at};`.

**Edits in place:**

| Line | Today | After |
|---|---|---|
| 196 | `!self.running` | `self.engine != EngineState::Running` |
| 247 | `self.running` | `self.engine == EngineState::Running` |
| 273-277 | `self.running = false` | `self.engine = EngineState::Stopped` (the other two lines stay) |
| 180 | `SelectorEvent::Moved(wanted)` | `DrivetrainEvent::SelectorMoved(wanted)` |
| 182 | `SelectorEvent::Refused(wanted)` | `DrivetrainEvent::SelectorRefused(wanted)` |

**The arithmetic**, with `n` = `ticks(time_s)`, times the factor while `wait_lit`, and `w` = `ticks(wait_s)`:

| What | When |
|---|---|
| starter held from tick s | "turning" at the end of ticks s to s+n−2 |
| the engine fires | in tick s+n−1, with `EngineStarted` in that tick's events |
| ignition switched on in tick t | the wait lamp is lit at the end of ticks t to t+w−1 |

| Vehicle | n | n with the wait lamp lit | w |
|---|---|---|---|
| sedan, 0.8 s | 48 ticks | (no wait lamp) | |
| manual test vehicle, 1.0 s | 60 ticks | 180 ticks | 3.0 s, 180 ticks |

These are exact: `0.8 / DT` is 47.999998 in f32 and rounds to 48.

**The manual's firing speed.** It turns at 250 rpm and fires at max(250, 400) = 400 rpm, 41.9 rad/s. The idle governor then raises it to 800 rpm. About 12 ticks is an estimate; the unit test pins the real number.

**Why the firing speed is never below the stall speed.** The check refuses a running engine below its stall speed, and `turn_engine` would stall it in the next tick. The spec: "the rev counter rises to idle" (645).

**Today's drives keep their paths.** They hold no starter and press no ignition. So:

- `switch_ignition` only takes one from a `preheat` of 0, which saturates at 0;
- `turn_starter` returns at once (running, no press) or does nothing (stopped, not held, not turning);
- the gearbox's step reads the same values as before.

§8 proves it.

### 3.5 The lamps and the view

```rust
/// The engine's warning lamps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EngineLamps {
    pub battery: bool,
    pub oil: bool,
    pub engine: bool,
    pub wait: bool,
}
```

`DrivetrainView` keeps its fields and gains `pub turning: bool` and `pub lamps: EngineLamps`, each with a doc line.

**What `view()` computes.**

- `running` is `self.engine == EngineState::Running`, and `turning` matches `Turning`.
- With `let lit = self.ignition && self.engine != EngineState::Running;`:
  - battery, oil and engine are each `lit`;
  - wait is `lit && self.preheat > 0`.

**Lamps that do not move.** The handbrake lamp and today's lamps stay where they are: `ControlsState.handbrake` (`sim-protocol/src/lib.rs:534`) and `game/instruments.gd:1`.

### 3.6 The check of a restored state

**Today's rules come first, unchanged**, so a state they refuse is still refused in their words.

**In the lever arm**, the engine's speed is checked by its state:

- `Running`: today's range test and words.
- `Stopped`: today's "the stopped engine turns at {speed} rad/s".
- `Turning`: the speed must equal `starter.speed_rpm.unwrap_or(0.0) * RPM` exactly. Otherwise: "the engine turns at {speed} rad/s on the starter, not at the starter's {turning}".

**The other two rules of today:**

- The held clutch's rule reads `self.engine != EngineState::Running`.
- "the engine runs with the ignition off" reads `self.engine == EngineState::Running && !self.ignition`.
- The automatic arm's "gives it no speed" already refuses any speed above 0 on the starter.

**After today's rules**, for a `Turning { turned, wait_lit }` state:

| Unless | Refusal |
|---|---|
| the table has a starter | "the engine turns on a starter the table does not have" (a `let … else`, never an `expect`: the bytes are untrusted) |
| the ignition is on and `starter_held` is set | "the starter turns the engine with the ignition off or the starter let go" |
| `gearbox_meets(starter.lock)` | "the engine turns on the starter with the vehicle's lock not met" |
| not `wait_lit` without `wait_s` | "the engine turns longer for a wait lamp the vehicle does not have" |
| `turned` is from 1 to `starter_ticks(starter, wait_lit) - 1` | "the starter has turned the engine for {turned} ticks, not 1 to {last}" |

**Then, for every state**, `preheat` must be at most `wait_ticks(params)` with the ignition on, and 0 with it off. Otherwise: "the wait lamp has {preheat} ticks left, and at most {most} can be".

**What the turn's bounds give.**

- The bound on `turned` keeps `turned + 1` from overflowing.
- It also refuses every turning state of a starter whose `n` is 1.

**Every message is free of refused words** (§2).

### 3.7 The events

```rust
/// What a step of the drivetrain gives besides its push.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrivetrainEvent {
    SelectorMoved(Selector),
    SelectorRefused(Selector),
    EngineStarted,
    StarterRefused(StarterRefusal),
}

/// Why the starter did not turn the engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StarterRefusal {
    IgnitionOff,
    Running,
    Selector,
    Clutch,
    Neutral,
}
```

**`event.rs`** gains two variants at the end of `Event`, and its import becomes `use crate::{FaultKind, Selector, StarterRefusal};`:

- `/// The engine fired on the starter and runs.` `EngineStarted,`
- `/// The starter did not turn the engine, and why.` `StarterRefused(StarterRefusal),`

**The vehicle's map** (`vehicle/mod.rs:256-259`) gains `DrivetrainEvent::EngineStarted => Event::EngineStarted` and `DrivetrainEvent::StarterRefused(why) => Event::StarterRefused(why)`. Its import at 28 becomes `DrivetrainEvent`.

**`lib.rs:35`** becomes `pub use drivetrain::{DrivetrainView, EngineAtStart, EngineLamps, Gear, StarterRefusal};`.

**When each event is raised.**

- `EngineStarted`: in the tick the engine fires.
- `StarterRefused`: for a new press that is refused, or once when a turn loses its lock.

**What raises nothing.** Switching the ignition off, letting go of the starter, and a stall. The spec lists "the engine started or stalled" among new events (905), but no task's text names the stall's event (§12).

### 3.8 The formats

| Format | Change |
|---|---|
| Snapshot | the next free version, 12 expected, because the drivetrain's state and table changed layout |
| Protocol | the next free version, 14 expected: `StateUpdate` gains a field and `Event` two variants |
| Replay (6), checkpoint (3) | none (the spec, 933-934) |
| Build id | changes by itself with sim-core's code |
| Default preset | not touched |

**The history entries.**

- `snapshot.rs`: "12 the drivetrain's start: the engine turning on the starter, the wait lamp's ticks, the starter held, and the vehicle's starter table, T-2205)".
- `codec.rs`: "14: the drivetrain's ignition, engine and lamps in each state, and the events of a start (T-2205)".

**Old recordings.** Every snapshot, replay and checkpoint made before is refused, as rule 5 says. Old files in `local/` are refused with the build's message: that is the rule, not a fault.

**If another task took the numbers first.** If T-2222, T-2259 or another task has taken 12 or 14, the builder takes the next free numbers and says so (§13).

### 3.9 The protocol, the server and the bridge

**The protocol** (`crates/sim-protocol/src/lib.rs`):

```rust
/// The drivetrain as the instruments read it: the ignition, the engine and its lamps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DrivetrainState {
    pub ignition: bool,
    pub engine: EnginePhase,
    pub lamps: EngineLamps,
}

/// The engine: stopped, turning on the starter, or running.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum EnginePhase {
    #[default]
    Stopped,
    Turning,
    Running,
}

/// The engine's warning lamps, each lit or not.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineLamps {
    pub battery: bool,
    pub oil: bool,
    pub engine: bool,
    pub wait: bool,
}

/// Why the starter did not turn the engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StarterRefusal {
    IgnitionOff,
    Running,
    Selector,
    Clutch,
    Neutral,
}
```

- **The state message.** `StateUpdate` gains `pub drivetrain: DrivetrainState,` after `controls`, with the doc `/// The drivetrain as the instruments read it.`
- **Why that name.** The spec says each state carries "the drivetrain state the instruments read" (903). T-2206 then adds the engine's speed and the gear to the same struct instead of a second one.
- **The events.** `Event` gains `EngineStarted` and `StarterRefused(StarterRefusal)` at the end.
- **The tests:**
  - the round-trip literal (610) carries a drivetrain other than the default, with both new events in its list (637-639);
  - the text at 896 says version 14, or the next free number;
  - `timeline.rs:107` adds `drivetrain: DrivetrainState::default()`.

**The server** (`convert.rs`):

- It imports the protocol's `DrivetrainState`, `EngineLamps`, `EnginePhase` and `StarterRefusal`, and names sim-core's types with their path.
- `state_update` sets `drivetrain: drivetrain_state(&view.drivetrain)`:
  - the engine is `Running` if `running`, `Turning` if `turning`, else `Stopped`;
  - the four lamps are copied.
- `fn refusal(why: sim_core::StarterRefusal) -> StarterRefusal` maps the five reasons, and `event()` gains the two arms.
- A test table `WIRE_REFUSALS` pairs each reason. One test converts a stopped, a turning and a running view, with their lamps.

**The bridge** (`crates/godot-bridge/src/lib.rs`):

- **`send_input`** gets a seventh parameter, `starter: bool`, set in the `Input` it builds. Its doc gains ", and whether the starter is held".
- **New getters**, beside `selector()`:
  - `#[func] fn ignition(&self) -> bool`, which is `self.state().is_some_and(|state| state.drivetrain.ignition)`;
  - `#[func] fn engine_phase(&self) -> GString`, which is "stopped", "turning" or "running", and "stopped" before any state;
  - `#[func] fn engine_lamps(&self) -> PackedStringArray`, the lit lamps of "battery", "oil", "engine" and "wait", in that order, built as `take_events` builds its array.
- **`take_events`** gains `"EngineStarted"` and `format!("StarterRefused:{}", refusal_word(*why))`. Its doc at 255-260 names both.
- **`fn refusal_word(why: StarterRefusal) -> &'static str`** goes beside `selector_letter`: "ignition_off", "running", "selector", "clutch" and "neutral".
- **`start_server`** changes to `let mut vehicle = VehicleParams::from_toml(…)?;` followed by `vehicle.engine_at_start = Some(EngineAtStart::Off);`. Its comment: every drive of the game, and every reset, starts with the engine off (the spec's *Starting the engine*).
- **Imports:** `EngineAtStart` from `sim_core` (16), and `EnginePhase` and `StarterRefusal` from `sim_protocol` (21).
- **Nothing else reads a vehicle file.** The builder checks with `grep -n 'from_toml' crates/godot-bridge/src/lib.rs` that this is the game's only reading of one.

**Replays made elsewhere.** `same_setup` compares no drivetrain value. So a replay made elsewhere with the engine running, such as `row_gone`'s, still plays in the game. Its car keeps its recorded values, as rule 5 says.

### 3.10 The game

**The two new rows** in `data/settings/controls.csv`, after `selector_down`:

```
ignition,gears,button,Y,right_stick,,,
starter,gears,button,U,left_stick,,,
```

**The comment lines.** The Date line stays `# Date: 2026-12-08`: `texts.rs` takes one date only. The Source line gains a clause in plain words, with no double quote: "; the ignition's and the starter's rows were chosen by T-2205 on `<date>`".

**Why these gamepad buttons.**

- The two stick presses are the only standard buttons no control holds, and a default for each keeps "every gamepad drives" true (`docs/driving-simulator/sim-game/README.md`, item 32).
- The ignition takes the right stick, which looks. An accidental press there stops the engine.
- The starter takes the left stick, which steers all the time. An accidental press there only gives a refusal message.

**The texts.** `data/text/texts.csv` gains `control.ignition,"Ignition"` and `control.starter,"Starter"` after `control.selector_down`.

**`game/main.gd`:**

- **`HELP`** gains a new first line, `"Y ignition on, off · hold U to start the engine\n"`. It is shorter than the longest line of today, so the help grows no wider.
- **`PRESS_ACTIONS`** gains `"ignition": "ignition"`.
- **`_read_controls`** adds `"starter": Input.is_action_pressed("starter")`.
- **The `send_input` call (309)** adds `held.get("starter", false)` as the seventh value.
- **The autopilot's doc** reads "(and optionally look, horn, starter)".
- **New constant:**

  ```gdscript
  const STARTER_REFUSED := {"ignition_off": "Engine not started: switch the ignition on first",
  		"running": "Engine not started: it is already running",
  		"selector": "Engine not started: the selector must be in P or N",
  		"clutch": "Engine not started: press the clutch", "neutral": "Engine not started: put the gearbox in neutral"}
  ```

  No text holds the word "refused". No message is shown at a drive's start (a check reads the message line there, `menu.gd:747`), and none for a start.
- **`_on_event`:**
  - "StarterRefused" sets the message to `STARTER_REFUSED.get(parts[1], "Engine not started")`;
  - "EngineStarted" clears the message only if `STARTER_REFUSED.values().has(_message.text)`.
- **New helper, beside `drive_off`:**

  ```gdscript
  ## For scripted drives: holds the brake and the starter, switches the ignition on if it is off, and waits until the
  ## simulation shows the engine running, at most 600 physics frames. The car must stand where its lock lets the
  ## starter turn: an automatic in P or N.
  func start_engine() -> void:
  	if sim == null or sim.engine_phase() == "running":
  		return
  	autopilot = {"throttle": 0.0, "brake": 1.0, "steer": 0.0, "handbrake": false, "starter": true}
  	if not sim.ignition():
  		sim.press("ignition")
  	var frames := 0
  	while sim != null and sim.engine_phase() != "running" and frames < 600:
  		await get_tree().physics_frame
  		frames += 1
  	autopilot = {"throttle": 0.0, "brake": 1.0, "steer": 0.0, "handbrake": false}
  	if sim != null and sim.engine_phase() != "running":
  		push_error("start_engine: the engine did not start in 600 frames")
  ```
- **`drive_off`** begins with `await start_engine()`. Its doc: "starts the engine, then holds the brake, puts the selector in D and waits until the simulation shows it".
- **The screenshot run's bind at 992 stays.** It now warns "right_stick does two things: ignition and look_right_shoulder". That is expected and harmless, and the handoff names it.

**The checks that need an edit.** Every other check drives only after `drive_off`, or only brakes.

- **`game/tests/menu.gd`**, in `_finish_under_the_pause_menu`, before the lines that set the brake and press "drive":

  ```gdscript
  await _main.start_engine()
  if not await _until(<the step's name> + ": the engine runs", func() -> bool: return _main.sim.engine_phase() == "running"):
  	<the function's own failure path>
  ```

- **`game/tests/rewind_finish.gd`:**
  - a constant `STARTER` (its brake autopilot plus `"starter": true`);
  - `_enter("engine")` in place of `_enter("off")` at 87 and 116;
  - a branch in its phase match, in the file's own names:

  ```gdscript
  "engine":
  	if _main.sim.engine_phase() == "running":
  		_main.autopilot = BRAKE
  		_enter("off")
  	elif _frames == 1:
  		_main.autopilot = STARTER
  		if not _main.sim.ignition():
  			_main.sim.press("ignition")
  ```

  It does not await `start_engine()`, because its phases run from `_physics_process`. Its stall guard (`_frames > 1500`) covers the new phase. T-2252's uncommitted hunks stay as they are, and the handoff names this task's two.
- **`game/tests/controls.gd`:**
  - **Part F:** after the wait whose text is "F: the district's first state drawn":

    ```gdscript
    await _tap(_key(KEY_Y))
    _press(_key(KEY_U))
    if not await _until("F: U starts the engine", func() -> bool: return _main.sim.engine_phase() == "running"):
    	<the part's own failure path>
    _release(_key(KEY_U))
    ```

  - **Finding F1:** before the take of `JOY_BUTTON_RIGHT_STICK` (737), `if not await _takes(step, "ignition", _pad(JOY_BUTTON_MISC1)): return false`. This frees the right stick for the long name. The finding's own `_reset(step)` undoes it.
  - **Part H (1252 and 1255):** `JOY_BUTTON_MISC1` in place of `JOY_BUTTON_RIGHT_STICK`, in the take and in the press loop. No default holds MISC1.
  - **`NEW_BUTTONS`**, in this order, so each button is free when its turn comes:

    ```gdscript
    const NEW_BUTTONS := {"fault_list": JOY_BUTTON_MISC2, "reset": JOY_BUTTON_MISC3, "save_replay": JOY_BUTTON_MISC4,
    		"play_replay": JOY_BUTTON_MISC5, "take_over": JOY_BUTTON_MISC6, "handbrake": JOY_BUTTON_GUIDE,
    		"indicate_left": JOY_BUTTON_MISC1, "indicate_right": JOY_BUTTON_PADDLE1,
    		"starter": JOY_BUTTON_RIGHT_SHOULDER, "selector_up": JOY_BUTTON_LEFT_STICK,
    		"ignition": JOY_BUTTON_DPAD_UP, "selector_down": JOY_BUTTON_RIGHT_STICK,
    		"hazard": JOY_BUTTON_PADDLE2, "lights": JOY_BUTTON_PADDLE3, "wipers": JOY_BUTTON_PADDLE4,
    		"horn": JOY_BUTTON_TOUCHPAD, "change_view": JOY_BUTTON_START,
    		"look_left_shoulder": JOY_BUTTON_A, "look_left_mirror": JOY_BUTTON_B, "look_centre_mirror": JOY_BUTTON_X,
    		"look_right_mirror": JOY_BUTTON_Y, "look_right_shoulder": JOY_BUTTON_LEFT_SHOULDER}
    ```

    Each button is freed just before it is taken:

    | Button | Freed when |
    |---|---|
    | right shoulder | `indicate_right` moves |
    | left stick | the starter moves |
    | D-pad up | `selector_up` moves (`ui_up` never blocks) |
    | right stick | the ignition moves |

    30 changeable controls take F1 to F30 of the 35 function keys.

**The new check: `game/tests/engine_start.gd`, with its `.tscn` and the `.gd.uid` Godot writes.**

- **The `.tscn`** is `game/tests/instruments.tscn` copied, with the path and node name changed.
- **Its form:**
  - It uses a run folder, as `controls.gd` and `row_gone.gd` do: it parses `--run-dir=` and makes `files/`, refused if it already exists.
  - The store is `settings.gd` on `files/settings.json`, and `LocalHome` is used.
  - `_main.replay_file` is `files/replays/e.replay`.
- **What it prints.** "ENGINE START OK" with `Engine.get_process_frames()` and exits 0, or "ENGINE START FAIL <step>" and exits 1.
- **Its frame cap.** `--quit-after` starts at 6000 and is then set to about twice the frames the run used.
- **Its helpers.** It copies these from `game/tests/controls.gd` unchanged: `_key`, `_pad`, `_press`, `_release`, `_tap`, `_send`, `_frames`, `_ticks`, `_until`, `_until_within` and `_expect`, with `STEP_LIMIT := 600`.
- **It asserts no exact tick.** The recorded drives do that.

The check's parts, in order:

| Part | What it does | What it expects |
|---|---|---|
| A | Free driving. Hold S; tap F until the selector shows D; release S; hold W for 60 ticks. | Speed below 0.5 km/h. Red before step 6: today's engine runs. |
| B | For each mode in `_main.modes.all()`: set `_main.mode` to its key, `start_exercise(each["first"])`, wait until drawn (copy part F's wait). | Ignition off, `engine_phase()` "stopped", no lamps. |
| C | Read the help. | `_main._help.text` begins with "Y ignition on, off · hold U to start the engine". |
| D | Free driving. Hold U; with U held, tap Y. | First the message `STARTER_REFUSED["ignition_off"]`. Then "turning", with the lamps exactly battery, oil and engine. Then "running", with no lamps and the message cleared. |
| E | Tap Y; tap Y again; hold S and tap F to D; hold U. | Stopped with no lamps; then three lamps; then the selector's message, still stopped. |
| F | Release U; tap R to N; hold U. | "turning", then "running"; release U; no lamps. |
| G | Tap F to D; release S; hold W; then S. | Speed above 2 km/h; then standing still. |
| H | Backspace. | Ignition off, stopped, no lamps. |
| I | Tap `JOY_BUTTON_RIGHT_STICK`; hold `JOY_BUTTON_LEFT_STICK`; then tap the right stick again. | Ignition on; then "running"; then stopped with no lamps. |
| J | K, then P (the replay since H). | "Playing the saved replay". Then, with no key held, "turning" with three lamps, then "running". |

### 3.11 Determinism, cost, who can reach it

**Determinism.** The new code uses integers and comparisons. It uses one f32 division and one `round` per tick, and only when it computes a tick count. No clock and no chance are involved, so the word check of `drivetrain_alone.rs` passes.

**Cost.** These are estimates, not claims:

- a few comparisons per tick;
- about 6 more bytes per state message (two bools, an enum and four bools);
- about 11 more bytes per sedan snapshot (the starter table, `preheat` and `starter_held`).

The builder measures each at F0 and F2 (§4), and the pages carry only the measured figures.

**Who can reach it.**

- A client reaches the engine only through the starter flag and the ignition bit. Both are already in the input, and the spec counts their bytes at 1122-1125.
- A restored snapshot passes §3.6's checks.
- Untrusted bytes give an `Err`, never a panic: postcard refuses an unknown variant.

## 4. The steps, in order

A test is written and seen to fail before the code that makes it pass. A test that cannot compile yet is red by the compiler's message, which the builder notes.

**Shell variables.** Every command runs from the repository's root, inside the flake's shell (`nix develop`), unless it names `driving-simulator/`:

```
B=.git/claude-handover-2026-12-06/sim-extra/T-2205/build
S=.git/claude-handover-2026-12-06/sim-extra/T-2205/scripts
M=driving-simulator/Cargo.toml
```

**Capturing output.** Every output goes to a file, followed by `echo exit=$?`, never through a pipe. Loops go into script files in `$S`, because the tool shell may be zsh.

**Step 0, before any edit.**

1. **The plan review.** Its verdict "build" is on the work log (`review.plan`). If it is not, stop.
2. **The neighbours.** T-2250, T-2222 and T-2236 are each in review or done (`project-tracker/track show <id> --json`). If one is not, stop and report.
3. **Copy the scripts.** Copy T-2250's scripts into `$S`. Change every T-2250 path to T-2205's (`grep -n 'T-2250' $S/*`), and read each script before its first run.
4. **Quiet and power.**
   - `bash $S/quiet.sh` must list no cargo, rustc or gate run of another lane.
   - Run `bash .git/claude-handover-2026-12-06/sim-extra/T-2190/port/on-power.sh` and `pmset -g batt`. Go on only on the charger, or on battery above 50 %.
5. **Re-read.** Read again everything §11 names.
6. **The versions.**
   ```
   grep -n 'FORMAT_VERSION\|PROTOCOL_VERSION' driving-simulator/crates/sim-core/src/snapshot.rs driving-simulator/crates/sim-protocol/src/codec.rs > $B/versions-F0.txt
   ```
7. **The fingerprint.** `bash $S/fp.sh $B/F0.manifest > $B/F0.txt; echo exit=$?`.
8. **The costs at F0.** Run each of these three times, keep the median, and put each output in `$B/costs-F0-<n>.txt`:
   ```
   cargo test --manifest-path $M --release -p sim-core --test drivetrain a_manual_gearbox_costs -- --ignored --nocapture
   cargo test --manifest-path $M --release -p sim-core --test axles an_axle_costs -- --ignored --nocapture
   cargo test --manifest-path $M -p sim-server --test traffic_messages the_size_of_a_state_message_with_0_50_and_200_vehicles_near -- --nocapture
   ```
   The snapshot's size: the figure the drivetrain page and `project/work/T-2204.md` quote, measured with the program they name.
9. **The sizes.** Write `$S/count.py`:
   ```python
   import importlib.util, sys
   spec = importlib.util.spec_from_file_location("mg", "tools/module-graph.py")
   mg = importlib.util.module_from_spec(spec)
   spec.loader.exec_module(mg)
   for path in sys.argv[1:]:
       print(mg.count(mg.code_only(open(path, encoding="utf-8").read())), path)
   ```
   Run it with `python3 -B` on §6's files, into `$B/sizes-F0.txt`.
10. **Phase B** of the baseline (§8).

**Step 1: the drives and the red tests.**

- **The four drives** below, written as they stand. Each one's own `--check` passes even now, with no fault. That is noted, and it is not evidence (§8).
- **`crates/sim-server/tests/engine_start_drives.rs`, its red form.** The six tests of step 5, reading only the fields that exist today: `view.drivetrain.ignition` and `.running`, at the ticks step 5 gives. Run:
  ```
  cargo test --manifest-path $M -p sim-server --test engine_start_drives --no-fail-fast > $B/red-drives-F0.txt 2>&1; echo exit=$?
  ```
  Expect failures at "the ignition on at the end of tick 30".
- **`game/tests/engine_start.gd`, part A only, and its `.tscn`.** Run it as step 6 says, into `$B/red-game-F0.txt`. Expect "ENGINE START FAIL A".
- **The fingerprint F1:** `bash $S/fp.sh $B/F1.manifest > $B/F1.txt`.

The four drives go into `data/scenarios/`. Every held control is repeated in each entry.

`engine-start.toml`:

```toml
# Recorded drive, clean: "free" driving of the sedan, started with the key. It begins with the engine off: the ignition
# on, the starter held until the engine fires, then the brake held, D, a look in the centre mirror and one over the
# left shoulder; it moves off and slows again.
# Run: sim-headless data/scenarios/engine-start.toml --check

seed = 1
vehicle = "../vehicles/sedan.toml"
exercise = "../exercises/free.toml"
rules = "../rules/presets/default.toml"
traffic = "none"
engine = "off"
ticks = 600
expect_faults = []
expect_finished = false

[[input]]
tick = 0
brake = 1.0

# The ignition on: the battery, oil and engine lamps light.
[[input]]
tick = 30
brake = 1.0
press = ["ignition"]

# The starter held: 0.8 s, 48 ticks from tick 60; the engine fires in tick 107.
[[input]]
tick = 60
brake = 1.0
starter = true

[[input]]
tick = 120
brake = 1.0
press = ["drive"]
look = "centre_mirror"

[[input]]
tick = 160
brake = 1.0
look = "left_shoulder"

[[input]]
tick = 200
throttle = 0.5

[[input]]
tick = 380
brake = 0.3
```

`engine-refused-in-gear.toml`: the same header keys, with `vehicle = "../../crates/sim-core/tests/vehicles/manual.toml"` and `ticks = 600`. Its header names the drive the same way: the engine off, in first, a press without the clutch refused, then a start with the clutch down, standing throughout.

| tick | lever | clutch | starter | press | note |
|---|---|---|---|---|---|
| 0 | "1" | | | | |
| 30 | "1" | | | ignition | four lamps; the wait lamp for ticks 30 to 209 |
| 240 | "1" | | true | | refused once, `Clutch` |
| 300 | "1" | | | | |
| 330 | "1" | 1.0 | | | |
| 360 | "1" | 1.0 | true | | 60 ticks; fires in tick 419 |
| 480 | "1" | 1.0 | | | |

`engine-wait-lamp.toml`: the manual test vehicle, `ticks = 780`, `clutch = 1.0` in every entry, the lever never set (neutral). Its header says it is the diesel started while its lamp is lit, and again after it went out.

| tick | starter | press | note |
|---|---|---|---|
| 0 | | | |
| 30 | | ignition | lamp lit for ticks 30 to 209 |
| 60 | true | | lit: 180 ticks; fires in tick 239 |
| 300 | | | |
| 360 | | ignition | off; the engine stops |
| 420 | | ignition | on; lamp lit for ticks 420 to 599 |
| 630 | true | | lamp out: 60 ticks; fires in tick 689 |
| 720 | | | |

`engine-stall-and-start.toml`: the manual test vehicle, `ticks = 720`. Its header says started, stalled as in `manual-stall`, and started again in first with the clutch down.

| tick | clutch | lever | starter | press | look | note |
|---|---|---|---|---|---|---|
| 0 | 1.0 | | | | | |
| 30 | 1.0 | | | ignition | | |
| 240 | 1.0 | | true | | | lamp out since 210; fires in tick 299 |
| 330 | 1.0 | "1" | | | centre_mirror | |
| 370 | 1.0 | "1" | | | left_shoulder | |
| 410 | | "1" | | | | the clutch let go at once: a stall |
| 480 | 1.0 | "1" | | | | |
| 510 | 1.0 | "1" | true | | | fires in tick 569 |
| 600 | 1.0 | "1" | | | | |

**Step 2: the table and every file that gives one.**

- **Tests first, in `drivetrain/params_tests.rs`:**
  - the sedan's and `MANUAL`'s starters parse;
  - each refusal in §3.2, by its exact words;
  - `the_starters_numbers_are_held_to_their_limits_from_both_sides`, which tests each limit at the value and at the next value past it, with a NaN and an infinite number among the values.
- **Then the code:** `Starter`, `StarterLock`, the field and `check_starter`. Then every table of §3.2.
- **Run:**
  ```
  cargo test --manifest-path $M -p sim-core --no-fail-fast > $B/step2-sim-core.txt 2>&1; echo exit=$?
  cargo test --manifest-path $M -p sim-server --no-fail-fast > $B/step2-sim-server.txt 2>&1; echo exit=$?
  ```
  All pass but `engine_start_drives`.

**Step 3: the state, the tick, the lamps, the check, the events.**

The tests come first, in `drivetrain/tests.rs`. `tick()` asserts no events, so the new tests call `step` themselves, with a vector they read. Calls are counted from 1.

- AUTOMATIC: the ignition in call 1 and the starter from call 2 give a running engine at call 49.
- MANUAL: the ignition in call 1 and the starter with the clutch from call 2 give a running engine at call 181. The lamp is out from call 181.

| Test | What it shows |
|---|---|
| `the_ignition_lights_the_lamps_and_a_press_switches_it` | AUTOMATIC: no lamps; a press gives battery, oil and engine; a press gives none |
| `the_wait_lamp_is_lit_for_its_ticks_from_the_ignitions_press` | MANUAL: wait lit after calls 1 to 180 and out after 181; off clears it; on again counts 180 again |
| `a_held_starter_turns_the_engine_until_it_fires` | AUTOMATIC: turning after calls 2 to 48, running at 49, one `EngineStarted`, speed 0 throughout. MANUAL with the lamp out: turning at 250 rpm × `RPM`, firing at 400 × `RPM`, and the calls until idle |
| `a_starter_let_go_before_it_fires_stops_the_engine` | let go at call 30: stopped, speed 0, no event; a new hold counts from 1 |
| `a_start_begun_with_the_lamp_lit_takes_the_factor_and_keeps_it` | MANUAL: the ignition in call 1, the starter from call 101: running at call 280, not at 181, though the lamp goes out at 181 |
| `each_lock_refuses_a_start_once_with_its_reason` | AUTOMATIC: D and R refuse with `Selector`, once over many held calls; N and P start. MANUAL (clutch lock): clutch 0 and 0.5 refuse with `Clutch`; pedal 42,597 refuses and 42,598 starts; first with the clutch down starts. A `lock = "neutral"` table: first refuses with `Neutral`, neutral starts with the clutch up |
| `the_starter_is_refused_with_the_ignition_off_and_while_running` | `IgnitionOff` and `Running`, each once per press, not repeated while held |
| `a_refusal_while_turning_stops_the_turn` | MANUAL turning; the clutch let up at call 10: `StarterRefused(Clutch)` once, stopped, speed 0 |
| `the_ignition_off_stops_a_running_and_a_turning_engine` | both stop, with no lamps, speed 0 and `held` false |
| `a_stalled_engine_starts_again_with_the_starter` | MANUAL stalled in first: ignition still on, three lamps; then a start with the clutch down |
| `a_running_start_has_its_ignition_on_and_no_wait_left` | `new` with `Running`: ignition on, running, preheat 0, no lamps; with `Off`: ignition off, stopped, no lamps |

Three existing tests are extended:

- **`a_state_no_tick_leaves_is_refused`** gains each refusal of §3.6:
  - turning with the ignition off;
  - turning with the starter let go;
  - AUTOMATIC turning in D;
  - `wait_lit` on AUTOMATIC;
  - `turned` 0, and `turned` equal to `n`;
  - a wrong turning speed;
  - `preheat` above `w`, and `preheat` above 0 with the ignition off.
- **`a_state_is_written_and_read_back`** gains a turning state, with `preheat` and `starter_held` set.
- **`keeps_its_numbers_finite`** draws the starter each tick (one in three) and the ignition's press (one in fifty). Its restart by hand sets `ignition = true` and `engine = EngineState::Running`. It still checks finite numbers, the one-way rule and the restore after every tick.

The view literals (103, 112, 121) gain the two fields. The writes of `.running` (713, 810, 896-897) become writes of `engine`.

**Then the code:** the state, the tick, the lamps, the view, the check, the events. Then:

- `vehicle/mod.rs`'s map and import;
- `event.rs`;
- `lib.rs:35`;
- the snapshot's version and history.

**Run:**

```
cargo test --manifest-path $M -p sim-core --no-fail-fast > $B/step3-sim-core.txt 2>&1; echo exit=$?
```

**`tests/input.rs` must go red here.** That proves both inputs are now read, and its red output goes to `$B/step3-input-red.txt`. Then edit it:

- `unread()` drops the starter and `IGNITION`;
- "eight" becomes "seven";
- its doc says the ignition and the starter are read since T-2205.

Rerun into `$B/step3-sim-core-2.txt`. `tests/drivetrain_alone.rs` passes, words included. `engine_start_drives` now passes its red-form assertions: run it into `$B/step3-drives.txt`.

**Step 4: the protocol, the server, the bridge.** §3.9 in full, with its tests.

```
cargo test --manifest-path $M -p sim-protocol -p sim-server --no-fail-fast > $B/step4.txt 2>&1; echo exit=$?
cargo build --manifest-path $M -p godot-bridge > $B/step4-bridge.txt 2>&1; echo exit=$?
```

**Step 5: the drives' full test.** `engine_start_drives.rs` in full. Here "after tick t" is the view after the step numbered t, counted from 0 as a drive file's `tick` is. The file's doc says so, whatever its helpers name it.

1. **`the_sedan_starts_with_the_key_and_moves_off`:**
   - after tick 29: ignition off, stopped, no lamps;
   - after tick 30: ignition on, battery, oil and engine lit;
   - after ticks 60 and 106: turning, the same three lamps;
   - after tick 107: running, no lamps;
   - `EngineStarted` in tick 107's events and in no other tick, and no `StarterRefused`;
   - the body is less than 0.01 m from its start after tick 199, and more than 1 m after tick 379.
2. **`a_start_in_gear_without_the_clutch_is_refused_once`:**
   - after tick 30, four lamps; after 209, four; after 210, three;
   - `StarterRefused(Clutch)` in tick 240 only;
   - stopped after every tick from 240 to 359; turning after 360 to 418; running at 419, with `EngineStarted`;
   - `taken` is first throughout, and the body moves less than 0.05 m.
3. **`a_diesel_started_with_its_lamp_lit_turns_three_times_as_long`:**
   - four lamps after tick 30;
   - turning after ticks 60 to 238, the wait lamp lit until 209 and out from 210; running at 239, with `EngineStarted`;
   - stopped with no lamps after tick 360;
   - four lamps after 420 and after 599, three after 600;
   - turning after 630 to 688; running at 689;
   - two `EngineStarted` in all, and no refusal.
4. **`a_stalled_engine_starts_again_with_the_starter`:**
   - running at 299, with `EngineStarted`;
   - running after tick 409;
   - stopped after some tick s from 410 to 440, and after every tick from s to 509, with the ignition on and three lamps. The handoff names s;
   - no event at the stall;
   - turning after 510 to 568, and running at 569;
   - the body ends less than 1 m from its start.
5. **`a_drive_restored_mid_start_goes_on_the_same`.** Snapshots at engine-start 80; refused 241 and 380; wait-lamp 100, 450 and 650; stall 270 and 530. Each restored drive runs to the end beside the original. Every later tick's events and the final state hash are equal.
6. **`a_replay_shows_the_start_and_its_lamps_and_a_take_over_goes_on_the_same`.** The host in lockstep, as `drivetrain_drives.rs` uses it, on the wait-lamp drive.
   - `PlayFrom` 150 shows `drivetrain.engine == EnginePhase::Turning` with all four lamps.
   - `PlayFrom` 650 shows `Turning` with three lamps.
   - Each state hash equals the drive's at that tick.
   - A `TakeOver` at 150, then the drive's inputs, gives the drive's final hash.

Then run each new drive by its header's line, into `$B/drive-<name>.txt`:

```
cargo run --manifest-path $M -q -p sim-server --bin sim-headless -- driving-simulator/data/scenarios/<name>.toml --check
```

**Step 6: the game.** §3.10 in full, then every check, one at a time, from `driving-simulator/`, each through `$S/game.sh`. Extend its list to every check below, with a run folder where the table says so. No game check runs during a baseline capture, because `run.sh` writes the pack again.

| Check | `--quit-after` |
|---|---|
| smoke | 1200 |
| drawing | 900 |
| paths | 60 |
| exercise | 9000 |
| exercise_change | 1500 |
| stop_sign | 3000 |
| rewind_finish | 30000 |
| instruments | 3000 |
| district | 6000 |
| street_drawing | 600 |
| traffic | 40000 |
| wheels | 2400 |
| vehicle_model | 3000 (run folder) |
| row_gone | 3000 (run folder; its example first, as its header says) |
| menu | 7000 (run folder) |
| settings | 10000 (run folder) |
| controls | 12000 (run folder) |
| engine_start | 6000 to begin with (run folder) |

- **Pass and its frames.** Each check passes by its printed OK line. The builder records the frames each one printed, before and after.
- **The new files.** Run `git add -N` on the three new game files and the five new Rust and TOML files, named one by one.
- **The screenshot run** needs a screen. Run it if there is one, and its warning (§3.10) is expected. If there is no screen, name it as skipped.

**Step 7: the pages.** §7, then the docs lint and the sizes:

```
cd project-tracker && node --import tsx scripts/docs-lint.ts > ../$B/lint.txt 2>&1; echo exit=$?
node --import tsx $S/pagesize.ts <each page> > $B/pages.txt
```

**Step 8: the gate and the evidence.**

1. `cargo fmt --manifest-path $M --all --check`, into `$B/fmt.txt`. A diff in a file of §5 is mended by formatting that file alone. A diff elsewhere is named and left.
2. `cargo clippy --manifest-path $M --workspace --all-targets -- -D warnings`, into `$B/clippy.txt`.
3. `cargo test --manifest-path $M --workspace --no-fail-fast`, into `$B/tests-F2.txt`, summed by `$S/testsum.py`.
4. The costs at F2, as in step 0.
5. The faults put in on purpose. Each is put in alone, its test run, and the fault reverted, into `$B/fault-<n>.txt`. Each must fail the test named:
   - `#[serde(skip)]` on `starter_held`: the restore at 241 and `a_state_is_written_and_read_back`;
   - `wait_lit` worked out from the current `preheat`: the wait-lamp drive and the factor test;
   - the bridge's `Off` removed: the game check's parts A and B;
   - the clutch lock reading `bite_range[0]`: the lock test at clutch 0.5.
6. Phase A (§8).
7. `bash $S/fp.sh $B/F2.manifest > $B/F2.txt`. The sizes at F2 go into `$B/sizes-F2.txt`.
8. `$B/index.txt` lists every evidence file, with the command that made it and its exit code.
9. The handoff, if the builder's brief allows it. Otherwise the report drafts it for the session.
   - `project-tracker/track docs touch T-2205 tech <page>`, for each page of §7 that has front matter.
   - `project-tracker/track set T-2205 links.code=… links.tests=…`, in the form `PROJECT_MANAGEMENT.md:121` gives.
   - `project-tracker/track tick T-2205 1`.
   - `project-tracker/track log T-2205 --as "codex gpt-6.3-astra (max)" --what "…" --verified "…" --skipped "…"`.
   - `project-tracker/track set T-2205 status=review`.
   - `project-tracker/track check --no-git`. It warns `review.external` until the owner asks for the cross-review.

After each review fix: steps 8.1 to 8.7 again, with the fingerprint named F2b.

**Red first, in one place:**

| Test | How it is red |
|---|---|
| `engine_start_drives.rs` | red in step 1 (the ignition is not read), green in step 3 |
| the game check | part A red in step 1 (the engine runs at start) |
| `tests/input.rs` | red in step 3, by design, then edited |
| unit and table tests | cannot compile first; the faults of step 8.5 stand in for their red runs |
| convert's and the protocol's tests | written with the code; the round trip fails until the field is converted |

## 5. The files

**Edited, Rust and data:**

- `crates/sim-core/src/drivetrain/mod.rs`, `params.rs`, `tests.rs` and `params_tests.rs`;
- `crates/sim-core/src/vehicle/mod.rs`, `vehicle/params_tests.rs` and `vehicle/wheel_tests.rs`;
- `crates/sim-core/src/event.rs`, `lib.rs` and `snapshot.rs`;
- `crates/sim-core/tests/input.rs`, `tests/axles.rs` and `tests/variants.rs`;
- `crates/sim-core/tests/vehicles/manual.toml` and `three-axle.toml`;
- `crates/sim-protocol/src/lib.rs`, `codec.rs` and `timeline.rs`;
- `crates/sim-server/src/convert.rs`;
- `crates/godot-bridge/src/lib.rs`;
- `data/vehicles/sedan.toml`, `data/settings/controls.csv` and `data/text/texts.csv`.

**Edited only if the compiler asks**, and then named in the report: another test that builds a view or matches the events.

**Edited, game:** `game/main.gd`, `game/tests/controls.gd`, `game/tests/menu.gd` and `game/tests/rewind_finish.gd`.

**New:**

- `data/scenarios/engine-start.toml`, `engine-refused-in-gear.toml`, `engine-wait-lamp.toml` and `engine-stall-and-start.toml`;
- `crates/sim-server/tests/engine_start_drives.rs`;
- `game/tests/engine_start.gd`, `engine_start.tscn` and `engine_start.gd.uid`.

**Pages:** the 14 of §7.

**Registry:** `project/tasks/T-2205.md` and `project/work/T-2205.md`, through `track` only.

**Never touched:**

- `crates/sim-core/src/traffic.rs` and `traffic_tests.rs`;
- `project/module-sizes.yaml`;
- `docs/driving-simulator/system-model.md`;
- the owner's `overview.md`;
- `.claude/settings.json`;
- any tool-written file or generated block;
- the spec;
- `docs/driving-simulator/sim-game/README.md` and `game/instruments.gd`;
- every other check;
- every recorded drive of today.

## 6. The module boundaries

**No dependency points up.**

- **The drivetrain** still names only the input and `DT`, and `tests/drivetrain_alone.rs` keeps that true. Its new public names are `DrivetrainEvent` (for the vehicle), `StarterRefusal` and `EngineLamps`; the last two are re-exported.
- **The vehicle** maps the events.
- **`Event`** names `StarterRefusal`, as it names `Selector`.
- **The protocol** has its own types and no dependency on sim-core.
- **The server** converts, **the bridge** words, and **the game** binds.

**Performance.** Measured before and after with the three commands of step 0. Nothing is claimed beyond what they print. The honest limit: the tick's cost is measured on the manual test vehicle and the test truck, not on a game drive.

**Security.**

- No client reaches the state except through the protocol's input: the starter flag and the ignition's bit.
- A snapshot from a file passes the restore's checks.
- No new file is read, and no new port or permission exists.

**Module sizes, estimated after the change:**

| File | Production lines after |
|---|---|
| `drivetrain/mod.rs` | about 700 |
| `drivetrain/params.rs` | about 370 (the module about 1,070) |
| the bridge | about 1,305 |
| `sim-protocol/src/lib.rs` | about 612 |
| `convert.rs` | about 442 |
| `vehicle/mod.rs` | about 548 |

All stay under the 1,500 guide and far under 2,500. If `drivetrain/mod.rs` passes 750 lines, the report says so. `project/module-sizes.yaml` belongs to the coordinator.

## 7. The documentation

Every sentence has at most 35 words and every paragraph at most 120. The builder measures each page after the edit, and keeps every page within the budget of 20,000 counted characters.

**`docs/driving-simulator/sim-vehicles/README.md`** (about 700 characters left; the net is about +430, an estimate):

- **Item 21:** "Every vehicle reads the ignition and the starter. A manual gearbox also reads the clutch, the lever and gear up and down, and nothing reads the rest yet. The sedan reads none of those four: an input that sets them drives it exactly as one that leaves them at rest. <!-- T-2205 -->"
- **Item 22:** "Of them, only the ignition and the starter have a key: a control gets its key, and its row on [the controls page](../sim-game/controls.md), when a task declares its action in `driving-simulator/data/settings/controls.csv`. <!-- T-2205 -->"
- **Item 34:** "A drive starts with the engine as its configuration says, running if it says nothing. The game's drives, and their resets, start with the ignition off and the engine stopped. <!-- T-2205 -->"
- **New item:** "The ignition is a press and the starter is held. The starter turns a stopped engine only with the ignition on and the vehicle's lock met; otherwise the start is refused with an event ([starting the engine](drivetrain.md#starting-the-engine)). <!-- T-2205 -->"
- **New item:** "The battery, oil, engine and wait lamps are the simulation's state and go to the game in every state message. <!-- T-2205 -->"
- **The gap marked T-2206** gains "It is sent the engine's lamps, and draws none yet."
- **The gap marked T-2205** is removed.
- **"Who can reach it":** "The input also carries the ignition and the starter, which every vehicle reads, and the controls to come, of which a manual gearbox reads four and the sedan none."

**`docs/driving-simulator/sim-vehicles/drivetrain.md`:**

- **The "What it remembers" table:**
  - the engine's row becomes "stopped; turning on the starter, with the ticks it has turned and whether the wait lamp was lit as it began; or running at a speed";
  - for `automatic_v0`: "the same, with no speed";
  - new rows: the wait lamp's ticks left, and whether the starter was held in the last tick, so a refusal is told once per press.
  - The refusal list gains §3.6's refusals in plain words.
- **"The engine at the start"** is rewritten. A drive starts as its configuration says: `running`, with the ignition on and no wait left, or `off`, with the ignition off. One that says nothing runs from the start, so earlier drives do not change. The game starts every drive and every reset with it off.
- **A new section, "Starting the engine"**, in four paragraphs:
  1. The ignition and the lamps.
  2. The starter, the three locks named by the file, and the refusal told once with its reason.
  3. The arithmetic: round(`time_s` × 60) ticks, at least one; times `wait_factor` if the lamp was lit as the turn began. Let go, or lose the lock, and it stops.
  4. The manual's speed on the starter and when it fires; the lamps going out; a stall lighting them again.

  It closes with the two vehicles' numbers (48 ticks; 60, or 180 with the lamp lit), and a table of the five keys with units and limits.
- **The keys:** "In the game, Y switches the ignition and U, held, turns the starter; on a gamepad, pressing the right stick, and holding the left stick pressed ([the controls](../sim-game/controls.md))."
- **"Stalling"** gains "The ignition stays on, the lamps light again, and the starter starts it the same way."
- **Its limits:**
  - no event says the engine stalled;
  - the engine lamp is only a bulb check;
  - no battery runs down, there is no cold engine and no sound (D-0170);
  - the starter never moves the vehicle: a start in gear without the clutch is refused.
- **"What it costs":** the figures of F2 against F0, with the machine and the date.
- **"The tests":** the four drives, the unit tests and the game check.

**`docs/driving-simulator/sim-vehicles/description.md`:**

- the `[drivetrain]` row (49) adds `[drivetrain.starter]`, linking to the drivetrain page;
- the refusal list (205) adds "a drivetrain without its starter";
- the axle table (212-217) gets its figures measured again.

**`docs/driving-simulator/sim-core/messages.md`:**

- **Line 44** gives the new version and adds that each state carries the drivetrain's ignition, engine and lamps.
- **The Input bullet:** "Every vehicle reads the starter, held, and the ignition, a press. The flag for steering from a wheel and the tipping body's two controls are in it too, and nothing reads them yet."
- **The state paragraph** gains:
  - "Each state also says whether the ignition is on, whether the engine is stopped, turning on the starter or running, and which of its four lamps are lit."
  - "Two events tell of a start: the engine started, and the starter refused with its reason."

**`docs/driving-simulator/sim-core/README.md`:**

- `:109` "42 recorded drives";
- `:156` the new snapshot version;
- `:227-231` "19 of the 42 drives" and "The other 23 drives were written by hand".

**`docs/driving-simulator/sim-game/drive.md`:**

- **The bridge (38-58):**
  - the seventh value of `send_input`;
  - `ignition()`, `engine_phase()` and `engine_lamps()`;
  - the two new event texts;
  - `start_server` starting every drive and reset with the engine off.
- **The cluster (126-137):** "It draws no engine lamp yet: the state carries them, and T-2206 draws them."
- **"The words" (196-201)** adds "a start refused, with what to do".
- **`drive_off`** now starts the engine first, wherever the page names it.

**`docs/driving-simulator/sim-game/controls.md`:**

- "fifteen" (255) becomes "sixteen";
- part F (234): "…recorded with the default controls, its engine started with Y and U, and every control the player can change is changed.";
- the two rows wherever the page names the gears group.

**`docs/driving-simulator/sim-game/checks.md`:** a new row, "| `engine_start.tscn` | run folder, `<the cap set>` | every mode starts with the engine off; Y and U, and the stick presses, start it; the selector's lock refuses in D; a reset stops it; a replay shows the start |".

**`docs/driving-simulator/sim-rules/faults.md`:** the clean drives become eighteen.

- Eleven drive the sedan: the ten of today and `engine-start`.
- Seven drive the tests' vehicle: the three new ones and the four of today.

**`docs/driving-simulator/sim-rules/README.md:97`:** "42 recorded drives, 24 with faults and 18 clean".

**`docs/driving-simulator/sim-traffic/messages.md`:** the state message's sizes measured again, at 0, 50 and 200 vehicles near, with their figures a second.

**`docs/driving-simulator/modules.md`,** in the drivetrain's contract (not the generated block):

- **Owns:** "the ignition, the starter, the engine with its lamps, the clutch and the gearbox as state".
- **Exposes:** `DrivetrainEvent` in place of `SelectorEvent`, and adds `EngineLamps` and `StarterRefusal` to the re-exports.

**`driving-simulator/README.md`** (no front matter, so it gets no `track docs touch`):

- **The keys paragraph** (76-85) begins "Y switches the ignition on and off, and U, held, turns the starter; every drive starts with the engine off."
- **The gamepad sentence** gains "pressing the right stick switches the ignition, and holding the left stick pressed turns the starter".
- **The check list** gains the `engine_start` command, in `row_gone`'s run-folder form, before the screenshot run.

## 8. The baseline gate

This is T-2204's gate, unchanged in form (`project/reviews/T-2204/plan-2.md:1075-1114`). The tools are `project/reviews/T-2151/baseline/baseline.py` and `added-T-2202/added.py`, with their READMEs. `$S/drives.sh` runs the README's commands (`baseline/README.md:23-26`):

```
cargo build --manifest-path driving-simulator/Cargo.toml -p sim-server -p district-gen
cargo run --manifest-path driving-simulator/Cargo.toml -q -p district-gen -- driving-simulator/data/worlds/district.toml driving-simulator/local/worlds/district.network
python3 project/reviews/T-2151/baseline/baseline.py capture <a folder under $B>
python3 -B project/reviews/T-2151/baseline/added-T-2202/added.py compare <that folder>
```

**One bracket, the same in both phases:**

1. the manifest;
2. the build and the pack;
3. the pack's hash and the executable's hash with its build id;
4. the capture;
5. the executable and the pack again, which must be the same;
6. the manifest again, which must be the same.

A difference means the bracket is taken again. After three tries the tree is too busy, and the builder stops with a report.

**Phase B, right before the first edit,** is the bracket, then `added.py compare`, kept whole. These lines are expected:

- T-2204's four manual drives, shown as new;
- the seven lines of T-2183 and T-2229 (`project/work/T-2204.md:27`);
- lines from T-2250, T-2222 and T-2236, if they landed after T-2204.

Each line is explained by name from the records of approved or handed-off work. A line nothing explains stops the builder. Until the first edit outside test code, any change by another task to a manifest file means the bracket is taken again.

**Phase A,** after the last edit and after every review fix, is the bracket, then `added.py compare`, then `$S/compare-drives.py` between the two captures, then the two manifests compared line by line.

**The bar, with no exception:**

- Every drive of phase B (38 today, or more if a neighbour added one) keeps its ticks, path hash, fault count and fault hash in phase A. Only the last line, the state hash, may differ.
- `added.py compare` gives phase B's lines plus four more. Each of the four is an `engine-*` drive, "in neither table (a new drive)".
- Every file that differs between the manifests is on §5's lists, or the handoff names it and whose it is.

**No drive is recorded again** or edited to make the compare pass. A drive's own `--check` is never evidence for its path: it compares only the faults' kinds and whether the drive finished.

**When a drive moves:**

- If a drive moves and only this change's files moved, the cause is here: find it, fix it, take phase A again.
- If another task's file moved in between, the compare no longer isolates this change. The builder writes its question and stops.

## 9. What a player sees, and the keys

**Before:** every drive starts with the engine running, and W moves the car once the selector is in D.

**After:**

- Every drive, every new exercise and every restart starts with the ignition off and the engine stopped.
- **Keyboard:** Y switches the ignition on and off, and holding U turns the starter. The sedan fires after 0.8 s.
- **Gamepad:** press the right stick for the ignition, and hold the left stick pressed for the starter.
- **The help** is shown by default (`show_keys` is on). Its first line is "Y ignition on, off · hold U to start the engine".
- **A refused start** writes one line in the message line, in the words of §3.10, and a start clears it.
- **The controls page** lists Ignition and Starter under "Gears and engine", and both can be rebound.
- **Nothing draws the lamps or the engine's state yet**: that is T-2206. A player who misses the help sees a car that does not move on W, with no message, because pressing the accelerator is not a refusal. §14 raises this.

## 10. What the neighbours meet

| Task | State | What it meets |
|---|---|---|
| T-2250 | in progress | This task waits until it ends. Its lines appear in phase B. Its files are never touched here. |
| T-2222 | todo | May change the sedan's file, `main.gd` and the formats' versions. This task builds after it. |
| T-2236 | todo | Changes the world's code, and so the build id. This task builds after it. |
| T-2252 | review | Holds uncommitted hunks in `rewind_finish.gd`. This task adds two and names them. |
| T-2209 | review | Set snapshot 11 and protocol 13. This task takes the next free numbers. |
| T-2258 | review | Amended the spec. Its drivetrain text is unchanged. |
| T-2259 | todo | After T-2258 and T-2209. Puts the class in the welcome. Whichever of the two lands first takes the next numbers. |
| T-2206 | todo | Draws the lamps and the rev counter from `engine_phase` and `engine_lamps`. Adds the engine's speed and the gear to `DrivetrainState`. The natural home of the stall's event. |
| T-2210 | todo | Each of the four vehicles needs a `[drivetrain.starter]`, and the diesels a wait lamp with sourced numbers. A manual vehicle in the game needs the clutch through the bridge before `start_engine` can start it. |
| T-2152 | todo | Binds the ignition and the starter on wheels and pedals, "as bound" (the spec, 627-628). |
| T-2155 | todo | Names each control's key in the panel's help. This task's fixed help line then goes. |

D-0164, open, is not needed: nothing here belongs to a country.

## 11. What the builder reads again before the first edit

Every cited line, found again by its text. Other work moves these files, T-2250's build among them.

**The spec:** 560-657, 900-906, 908-934, 1042-1045, 1122-1125, 1143-1145, 1165-1168 and 1190-1196.

**sim-core:**

- `drivetrain/mod.rs` and `params.rs`, whole;
- `drivetrain/tests.rs` at the lines of §2, and `params_tests.rs`;
- `tests/drivetrain_alone.rs`, its names and its word list;
- `vehicle/mod.rs` 20-30, 239-263 and 444-449;
- `vehicle/params.rs` 55-65;
- `vehicle/params_tests.rs` 100-118 and 1026-1040;
- `vehicle/wheel_tests.rs` 580-600;
- `tests/axles.rs` 105-125 and `tests/variants.rs` 40-55;
- `event.rs`;
- `lib.rs` 30-55, 145-170, 365-375 and 635-645;
- `snapshot.rs` 1-40;
- `input.rs` 120-210;
- `tests/input.rs`.

**sim-protocol:** `lib.rs` 360-400, 515-570, 600-645 and 890-900; `codec.rs` 1-30; `timeline.rs` 100-126.

**sim-server:** `convert.rs`, whole; `scenario.rs` 1-20, 35-45, 130-145 and 175-190; `host.rs` 340-375 and 415-425; `tests/drivetrain_drives.rs`, whole.

**The bridge:** 1-30, 120-170, 250-275, 325-340, 400-410 and 1180-1260.

**Data:**

- `sedan.toml` 1-30 and 80-95;
- `manual.toml` 1-15 and 65-95;
- `three-axle.toml` 85-100 and 150-185;
- `controls.csv` 1-63;
- `texts.csv` 220-260;
- `modes.csv`;
- `free.toml`.

**The game:**

- `main.gd` 40-75, 195-245, 300-312, 380-400, 430-440, 530-560, 680-695, 955-965, 985-1000 and 1070-1085;
- `game/controls.gd` 20-35 and 105-185;
- `game/tests/controls.gd` 90-110, 730-795, 970-1085 and 1245-1260, and its `_ready`;
- `menu.gd` 30-40, 380-430, 840-860 and 1195-1215;
- `rewind_finish.gd` 70-130, and `git diff` on it, to see T-2252's hunks;
- `instruments.tscn`;
- `row_gone.gd` 1-60.

**The pages:** every page of §7, at the cited lines.

**Versions and neighbours:** the versions (step 0), and the work logs of T-2250, T-2222 and T-2236, for what each changed in a file of §5.

## 12. What is left out, and why

- **The stall's event, and the gear taken or refused.** They are in the spec's list (905), but no task's text names them. T-2206 is their natural home (§14).
- **Drawing the lamps, the rev counter and the gear:** T-2206 (AC5).
- **The four vehicles' starters, with sourced numbers:** T-2210 (AC9).
- **Bindings for wheels and pedals:** T-2152. **A help built from the bindings:** T-2155.
- **The clutch through the bridge**, needed only for a manual vehicle in the game: T-2210 or T-2152.
- **A setting that starts drives with the engine running.** The spec gives none, and the game's modes "say `off`" (648).
- **An interim word for the engine's state on screen.** That is the owner's call on UX (§14).
- **A battery that runs down, a cold engine, a starter that moves the car in gear, sounds (D-0170).** None is in the spec.
- **An engine lamp lit by a fault.** There is no fault model.

## 13. What the builder does not decide by itself

Each of these is a stop and a question in the report, never a quiet choice.

- **The plan's choices:** any reading of §0, any number of §3.2 and its grade, the keys and buttons, and the wording of the refusals and messages. Changing one is the reviewer's or the owner's word.
- **The locks.** The brief's "the vehicle moving, the preheat" is not built (§0, reading 9).
- **The version numbers:** the next free ones, read at step 0. A clash at the build is reported.
- **Files outside §5.** Any change to one, except a test the compiler names, which the report then lists.
- **Weaker tests.** A test or check loosened, a drive recorded again, a tolerance widened, or a check's step removed.
- **Frame caps.** A cap is raised only to about twice the frames measured, and the change is named. Anything else is a stop.
- **Page budgets.** A page over 20,000 counted characters: shorten this task's own new sentences, never another's, or report it.
- **A neighbour's lines.** A phase B line nothing explains, or a neighbour's change to a file of §5 after step 0.
- **Rules about git and the registry.** Never commit, stash or approve, and never run `git add` beyond `git add -N` on the new files, each named.
- **Tools the builder must not run:** track build, track verify, the push gate, cargo clean, track review.
- **Never delete** under `target/` or `local/`.
- **Never write** a secret, a home path, a host name or an address into any file.
- **Never file** a task.
- **The report** is the builder's last message, with a draft handoff in three parts.

## 14. For the coordinator, in one place

**Risks.**

- **`rewind_finish.gd`** holds T-2252's uncommitted work. The two hunks here must stay apart and be named.
- **The controls check is long and order-sensitive.** `NEW_BUTTONS`, F1 and part H are each planned so that every button is free in its turn. A miss shows as a refused take.
- **The vehicle README's budget is tight:** about 700 characters left.
- **Frame caps.** `drive_off` now takes about 50 more frames, so the caps are measured again.
- **Phase B** may show lines from T-2250, T-2222 and T-2236, each to be explained.
- **The `.gd.uid`** appears only after the import, and it needs `git add -N`.
- **The engine lamp's reading** (reading 2) is this plan's.
- **A stale ignition after an exercise change** could keep `start_engine` from pressing it. The 600-frame limit and the error make such a failure visible.
- **Sleep.** The machine sleeping stops the build.
- **Old replays** in `local/` are refused by the new build id, as rule 5 says.
- **The screenshot run's warning** about `right_stick` is expected.
- **An accidental press of the right stick** stops the engine. The button choice keeps this rarer than the other way round.

**Questions for the owner, not built:**

- **The indication before T-2206.** Between this task and T-2206, the game shows no lamp and no engine state. The owner asked for "some indication" on 2026-12-06. The plan's recommendation: build T-2206 next. The other way is an interim word on the switches line, the owner's call on UX.
- **The stall's and the gear's events** have no task text. Fold them into T-2206's text, or file a task, when the owner says so.
- **`project/module-sizes.yaml`** is stale (§2).

**Size.** The registry says m. It is m at its top end, or l: four crates, the game, four drives, two test files, a game check and 14 pages. D-0171 gives the game about half of the week's usage. If the owner wants two tasks, here are their texts. Filing waits for the owner.

- **"The engine is started with a key in the simulation"**
  - Scope: the starter's table, the state, the locks, the lamps, the events, the protocol, the four drives with their test, and the baseline compare.
  - The bridge gets only the event texts the compiler asks for.
  - The game is unchanged: its drives still start with the engine running.
  - Done when the drives' test and the unit tests pass, the compare holds, and the simulation's pages say so.
- **"The game starts every drive with the engine off, with its keys"**
  - Scope: the bridge's starter and getters, `Off` at start, Y and U and the stick presses, the help line, the refusal messages, `start_engine` in the checks, and the new check.
  - Depends on the first.
  - Done when every check passes, and the game's pages say so.

## 15. Changes since round 1

None: this is plan 1.

## Appendix: the files read, with their sha256

The first 16 hex digits of each file's sha256, taken at 2026-12-12 23:53Z. A file only searched with `grep` is not listed.

- **Changed while this plan was written:**
  - `docs/driving-simulator/system-model.md` went from `e72f5d7373e0dd4a` at 23:00Z to `38c3d86e38ec175a` (T-2258, 23:39Z).
  - The spec was read again after T-2258's amendment.
- **Unchanged:** every other file re-hashed equal between 23:00Z and 23:53Z.
- **The tree's fingerprint at 23:53Z:** `19ec28163d2ab015c6cf7e0891d2c1e255525b906f2fa57a49c4ba26dfae2853` (170 files).

```
c2d124f2ad221abd .git/claude-handover-2026-12-06/sim-extra/T-2205/opus-brief-1.md
eace0e8efaa81222 .git/claude-handover-2026-12-06/sim-extra/T-2250/builder-brief.md
1f855f3816b86b68 .git/claude-handover-2026-12-06/sim-extra/T-2250/scripts/fp.sh
d7e75af5e36ac799 .git/claude-handover-2026-12-06/sim-extra/T-2250/scripts/quiet.sh
ea88ec7dd0e7db65 .git/claude-handover-2026-12-06/sim-extra/T-2250/scripts/power.sh
ade56032e2036299 .git/claude-handover-2026-12-06/sim-extra/T-2250/scripts/drives.sh
987e1b72c44d3756 .git/claude-handover-2026-12-06/sim-extra/T-2250/scripts/compare-drives.py
ce2849612ab587e0 .git/claude-handover-2026-12-06/sim-extra/T-2250/scripts/game.sh
87287ac678d25899 .git/claude-handover-2026-12-06/sim-extra/T-2250/scripts/pagesize.ts
0dcda91cd9e61bd8 .git/claude-handover-2026-12-06/sim-extra/T-2250/scripts/testsum.py
a2576ff8b71ef4ef .git/claude-handover-2026-12-06/sim-extra/T-2250/scripts/step0.sh
12dc6136d01caf28 .git/claude-handover-2026-12-06/sim-extra/T-2250/scripts/mutant.py
ea13c34ffca6f462 .git/claude-handover-2026-12-06/sim-extra/T-2190/port/on-power.sh
c6c485c020233ca0 AGENTS.md
bf392a0dfb16c348 PROJECT_MANAGEMENT.md
def2b074a4d55152 project/tasks/T-2205.md
ffbd98acd974a5d1 project/work/T-2205.md
b2cbc12b2c424f1c project/tasks/T-2204.md
3dc38cfec484f981 project/work/T-2204.md
6cb91b0d33da3efe project/tasks/T-2206.md
c4791f224e5df865 project/tasks/T-2209.md
150f213fc8274cf0 project/tasks/T-2210.md
0310c48863d6028a project/tasks/T-2222.md
c28147891431abe3 project/tasks/T-2236.md
40e36fd6ae6c49a8 project/tasks/T-2250.md
8dfaa94d4e72df5e project/tasks/T-2252.md
7a6c7539738ef808 project/tasks/T-2258.md
32c5336afb742964 project/work/T-2258.md
7190bc017d13c1b5 project/tasks/T-2259.md
5fef3b0cf4199524 project/tasks/T-2260.md
6785c5d715107576 project/tasks/T-2261.md
503cbedc6a62bfb5 project/tasks/T-2152.md
9df6b99a657932b5 project/tasks/T-2155.md
c43d48c924d7846f project/reviews/T-2204/plan-2.md
0b7f75271ac8ab4c project/decisions/D-0160.md
9bd7f72a0e54c59e project/decisions/D-0163.md
82d9214d4ed6436e project/decisions/D-0164.md
fe4df0e9c2935b57 project/decisions/D-0170.md
98a0f987c9870b85 project/decisions/D-0171.md
36b3dd228f97aa3b project/specs/SPEC-sim-vehicles.md
242ab00a56b22326 project/module-sizes.yaml
173fa9ca2b591be2 project/reviews/T-2151/baseline/README.md
d45133b703adc734 project/reviews/T-2151/baseline/baseline.py
c5a25e1503bb6f36 project/reviews/T-2151/baseline/drives.tsv
081f29ea4c357859 project/reviews/T-2151/baseline/added-T-2202/README.md
572560a82278c77e project/reviews/T-2151/baseline/added-T-2202/added.py
45d360bf3a92faf1 project-tracker/packages/core/src/docshape.ts
1a9f4b6fe9253b63 tools/module-graph.py
e4c9d4ad6936a351 docs/tooling/workflow.md
993573035a6ab2ae docs/tooling/documentation-rules.md
1160061c9fa80a6d docs/tooling/tracker/docs-lint.md
0a86f2678d44acb9 docs/driving-simulator/README.md
38c3d86e38ec175a docs/driving-simulator/system-model.md
8d340d15bfc1dc7e docs/driving-simulator/modules.md
05ac4f2eb34d4c59 docs/driving-simulator/sim-vehicles/README.md
b3fbab1c2e519397 docs/driving-simulator/sim-vehicles/drivetrain.md
1a22e3949737c58c docs/driving-simulator/sim-vehicles/description.md
5c22d85f56ac9457 docs/driving-simulator/sim-core/README.md
3d6344ab4557fdf5 docs/driving-simulator/sim-core/messages.md
aefc2c5a11d82525 docs/driving-simulator/sim-core/recording.md
a381d2ce1b7552cb docs/driving-simulator/sim-game/README.md
a1f6ce6727db531a docs/driving-simulator/sim-game/controls.md
939f6ad59bb729da docs/driving-simulator/sim-game/settings.md
b5964a06b9166f31 docs/driving-simulator/sim-game/menu.md
52b70d5c27d80ac6 docs/driving-simulator/sim-game/drive.md
dbc048ab4287bec9 docs/driving-simulator/sim-game/checks.md
f8c6480640335cc6 docs/driving-simulator/sim-rules/README.md
7f22803eb2a68b35 docs/driving-simulator/sim-rules/faults.md
704ef2a7acc5c899 docs/driving-simulator/sim-traffic/messages.md
62498e80b0777bc7 driving-simulator/README.md
5a7e9d69b174c163 driving-simulator/run.sh
e6bd34d71d859b97 driving-simulator/Cargo.toml
9712426fc0e0465d driving-simulator/crates/sim-core/build.rs
9acdea7c0f9824ff driving-simulator/crates/sim-core/src/lib.rs
846c631497556bd4 driving-simulator/crates/sim-core/src/event.rs
4bd99cd34c12a248 driving-simulator/crates/sim-core/src/input.rs
b230bcb72349bcbf driving-simulator/crates/sim-core/src/snapshot.rs
8803f3c8afe3674d driving-simulator/crates/sim-core/src/replay.rs
c980b3440793fa3f driving-simulator/crates/sim-core/src/rules.rs
0a4cccca69c414f1 driving-simulator/crates/sim-core/src/drivetrain/mod.rs
37786417b581ded4 driving-simulator/crates/sim-core/src/drivetrain/params.rs
8d9b2f5eea5564c1 driving-simulator/crates/sim-core/src/drivetrain/tests.rs
1818575e0791027b driving-simulator/crates/sim-core/src/drivetrain/params_tests.rs
4ca326dc0e29700f driving-simulator/crates/sim-core/src/vehicle/mod.rs
96700614ff23ff92 driving-simulator/crates/sim-core/src/vehicle/params.rs
abd3f4063a3f8728 driving-simulator/crates/sim-core/src/vehicle/params_tests.rs
d511dbd009585c51 driving-simulator/crates/sim-core/src/vehicle/wheel_tests.rs
c5d70a66d26e9cd8 driving-simulator/crates/sim-core/src/vehicle/force_tests.rs
5cd5b69f7cd2f898 driving-simulator/crates/sim-core/tests/input.rs
39178954c7f9979c driving-simulator/crates/sim-core/tests/drivetrain.rs
a1c8d9fceaedeee1 driving-simulator/crates/sim-core/tests/drivetrain_alone.rs
a3ccdb948ade99af driving-simulator/crates/sim-core/tests/axles.rs
b714337a4aef928e driving-simulator/crates/sim-core/tests/variants.rs
392af6e9d13ec899 driving-simulator/crates/sim-core/tests/texts.rs
0e053a42c3fcb7c9 driving-simulator/crates/sim-core/tests/vehicles/manual.toml
2cb705692cf0ab2e driving-simulator/crates/sim-core/tests/vehicles/three-axle.toml
b0b9d7ef3d7d45e3 driving-simulator/crates/sim-protocol/src/lib.rs
bf8612a000e4ccfd driving-simulator/crates/sim-protocol/src/codec.rs
afde8de7780ec0c8 driving-simulator/crates/sim-protocol/src/timeline.rs
9d4a65bffa36f3ad driving-simulator/crates/sim-server/src/convert.rs
73d6cdf27ebd06dc driving-simulator/crates/sim-server/src/scenario.rs
7dd408dd16e1a973 driving-simulator/crates/sim-server/src/checkpoint.rs
34eeb3df43e9cb5b driving-simulator/crates/sim-server/src/host.rs
ffbe08955a42d628 driving-simulator/crates/sim-server/src/host_tests.rs
6649d00668c636b0 driving-simulator/crates/sim-server/src/tcp.rs
bfef682dd824b23e driving-simulator/crates/sim-server/src/bin/sim-headless.rs
d37bb04934df6cea driving-simulator/crates/sim-server/tests/drivetrain_drives.rs
d00efdfd17b0d5f6 driving-simulator/crates/sim-server/tests/scenarios.rs
5a2aec5f0ddff3d6 driving-simulator/crates/sim-server/tests/traffic_messages.rs
40223d40f620ca4e driving-simulator/crates/sim-server/tests/server.rs
bb140cbe2ab320b2 driving-simulator/crates/sim-server/tests/timeline.rs
34eae3c00b08be08 driving-simulator/crates/godot-bridge/src/lib.rs
fde14d2699d58694 driving-simulator/data/vehicles/sedan.toml
0c480125980c66b9 driving-simulator/data/exercises/free.toml
b54f5f484d4decaa driving-simulator/data/rules/presets/default.toml
f780b26b0c6c80a8 driving-simulator/data/scenarios/manual-stall.toml
f21c40f285bdd16b driving-simulator/data/scenarios/manual-move-off.toml
c113543e7812e926 driving-simulator/data/scenarios/manual-brake-to-stand.toml
307d862cf988574d driving-simulator/data/scenarios/free-speeding.toml
2aa7b9132318163f driving-simulator/data/settings/controls.csv
80f8f81285a08a18 driving-simulator/data/settings/settings.csv
56137f19b97947c9 driving-simulator/data/text/texts.csv
c955e1c75c8d6ba5 driving-simulator/data/modes/modes.csv
1f379ec7b5b856b8 driving-simulator/game/main.gd
6ce9b893c0a7bb00 driving-simulator/game/instruments.gd
534a6a315070a5cb driving-simulator/game/controls.gd
d954464edfcfbf30 driving-simulator/game/modes.gd
c01890caaa1d3b14 driving-simulator/game/project.godot
144d180e4d38cc5a driving-simulator/game/tests/controls.gd
e4bfcadd9f947ccc driving-simulator/game/tests/controls.tscn
9e61d33521281540 driving-simulator/game/tests/menu.gd
8d39fb627f681648 driving-simulator/game/tests/settings.gd
34436f06b14a4d43 driving-simulator/game/tests/exercise.gd
8d75a6f22eff905f driving-simulator/game/tests/exercise_change.gd
4222b6bf19776faf driving-simulator/game/tests/rewind_finish.gd
f906bdd70b08bbb6 driving-simulator/game/tests/instruments.gd
91a7f921c3565177 driving-simulator/game/tests/instruments.tscn
04f2b5c75d08f490 driving-simulator/game/tests/instruments.gd.uid
ae326954f2b49a50 driving-simulator/game/tests/smoke.gd
f80ab749ab80964e driving-simulator/game/tests/traffic.gd
555333d02b2c39cf driving-simulator/game/tests/vehicle_model.gd
b72655446177aa51 driving-simulator/game/tests/row_gone.gd
a30bc2c84e9bfe14 driving-simulator/game/tests/district.gd
d5b6db8e8ae0d693 driving-simulator/game/tests/drawing.gd
13f5ed39ed24a2aa driving-simulator/game/tests/stop_sign.gd
c8c7414621446f94 driving-simulator/game/tests/wheels.gd
```