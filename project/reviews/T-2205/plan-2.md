# Plan: T-2205, the engine is started with a key (plan 2)

## What changed from plan 1

Plan 1's review (Codex gpt-6.3-astra at max, verdict revise) is `project/reviews/T-2205/plan-1.answer.json`. One line per point. Every file:line here was read again on 2026-12-13; the game's code and pages at 02:45Z to 02:53Z, after T-2277's last edit (02:47Z; in review since 02:52Z).

**Disagreements**

1. **Restore checks: met.** §3.6 checks the turn, the lamp as it began and the count together, so the review's `Turning { turned: 59, wait_lit: false }` with 120 is refused; the cases go through `Sim::from_snapshot` and `restore` (`crates/sim-core/src/lib.rs:298-336`, `:525-530`).
2. **Saved controls: met.** §3.10's give-way, in `resolved()` (`game/controls.gd:109-147`) and `change()` (`:159-186`): an input the player saved for another control stays that control's, the new control goes without it, and the log says so. Other hand-edit clashes keep today's rule (`game/tests/controls.gd:1505`).
3. **One countdown: met.** §3.4: one count, set at switch-on, one less each tick, cleared at switch-off and when the engine fires. §3.2 multiplies before the one rounding and refuses a table unless `ticks(time_s × wait_factor) > ticks(time_s)`.
4. **A build order that compiles: met.** Step 3 builds and tests sim-core alone. The server's tests and the drives run in step 4, once `crates/sim-server/src/convert.rs:402-411` has both arms. Every direct initializer is listed (`drivetrain/tests.rs:26-36`, `:1045-1048`).
5. **The gamepad replay: met.** Part I starts a fresh exercise, so a new recording (`game/main.gd:220-238`). Part J waits for a new `epoch()` and `replay_start() >= 0` (`crates/godot-bridge/src/lib.rs:243-256`, `:651-656`), then compares every replayed tick with the live one.
6. **The manual's firing: met.** The step 3 test fires at exactly 400 rpm, then rises, never falling, to the governed idle where `engine_torque` (`drivetrain/mod.rs:443-453`) gives 0: about 762 rpm (`docs/driving-simulator/sim-vehicles/drivetrain.md:171`).
7. **An executable baseline: met.** §8 writes every script in full: absolute paths, checked exit codes, the binary, build id and pack recorded around each capture, and a `compare.py` that allows only a changed state hash and the four new drives.

**Missing**

1. **A seeded restoration test: met.** Step 3 searches every input on three small tables to a fixed point and compares with a grid of states. A seeded walk restores after every tick, and the review's cases are named one by one.
2. **An upgrade test: met.** Part N of `game/tests/controls.gd`, after part K (`:1762-1833`), writes a file on the old declaration by real presses and starts the new game on it.
3. **The stall's events: met.** The stall test asserts no `EngineStarted` and no `StarterRefused`. The stall's and the gears' events stay T-2206's (`project/work/T-2206.md:9`, item 2).
4. **A self-contained game check: met.** §3.10 lists every helper `engine_start.gd` copies, with the variables they use, and its own `_shows`, `_rest` and `_finish`.
5. **The sedan's snapshot: met.** Steps 0 and 8 run `crates/sim-core/tests/drawn.rs:107-141`. Step 0 also records every game check's result line and wall time.
6. **The game overview and wording: met.** §7 edits `docs/driving-simulator/sim-game/README.md` (its count of checks, `:139`, with 219 counted characters left), the vehicle overview (`:70`, `:72-73`, `:193-194`) and the drivetrain page (`:64-65`).
7. **Version checks: met.** §3.8 takes the next free numbers and adds `FORMAT_VERSION - 1` (`snapshot.rs:170-200`) and `PROTOCOL_VERSION - 1` (`crates/sim-protocol/src/lib.rs:876-905`). The replay stays 6 (`replay.rs:32`).

**Risks**

1. **The shared checkout: met.** Step 0 copies every file of §5 into `$B/before/`, and this task's diff is taken against those copies. T-2264, T-2265 and T-2277, which share these files, are in review; the build also waits for T-2222, T-2236 and T-2276 (§4 step 0, §10).
2. **The mandatory table, through both readers: met.** §3.2 refuses a missing and a wrong table, a variant's with `variant <key>: ` (`vehicle/params.rs:359-375`), through the menu's reader (`game/tests/menu.gd:500-522`, `:645-662`) and the bridge's `start` (`lib.rs:1193`).
3. **Presses combined in one tick: met.** The bridge (`lib.rs:150-161`) and the host (`crates/sim-server/src/host.rs:481-488`) OR a tick's presses, so every tap waits for the state it changes.
4. **The help and the messages: met.** T-2265's `_name_keys()` (`game/main.gd:643-681`) writes an entry for every declared control from the map, so the two rows need no help code. Part C checks both, and T-2265's check the fit (`game/tests/drive_help_bindings.gd:39-50`). The refusals are `texts.csv` words beside the selector's (`data/text/texts.csv:113`).
5. **Page budgets: met.** §7 gives each page's counted size and net change: 696 left on the vehicle overview, 62 on the rules overview, 219 on the game overview. The edits to the last two keep their lengths.

**Level:** key. D-0160 gives `sim-vehicles` no mark, and "an area without a mark counts as key" (`project/decisions/D-0160.md:114-138`). D-0160's key row says "Fable 5.2 at max writes it; Codex at max reviews it". It is built by "Opus 5.5 at max", and "Codex at max" reviews the change. On 2026-12-12 the owner changed three of those roles, quoted below.

**Planner:** Claude Opus 5.5 at max, reading only. Plan 1 was written on 2026-12-12 and plan 2 on 2026-12-13 (UTC). It plans in Fable's place, because Fable is at its limit until 2026-12-14 08:00Z. The owner was asked "May Claude Opus 5.5 at max effort write the plans for the simulator's key tasks while Fable is at its limit, with Codex at max reviewing them?" The answer, the same day: "For this and nested sessions yes, opus 5.5 max may do it".

**Reviewer of this plan:** Codex at max. It reviewed plan 1 (verdict revise) and reviews plan 2.

**Builder:** Codex gpt-6.3-astra at max. The owner, 2026-12-12: "Delegate some stuff to build to codex astra max 6.3". The build comes after T-2250, T-2222 and T-2236 (the claim note, `project/work/T-2205.md`, 2026-12-12T21:17Z), and, since plan 2, after T-2264, T-2265, T-2277 and T-2276 too (§4 step 0, §10).

**Reviewer of the change:** a Claude model in each round, so the model that reviews is never the one that built (D-0154). The owner, 2026-12-12: "For now, Implement everything is clear, I'll ask you to run cross-review later." So the build ends with the task in review and its cross-review still open. Nobody approves and nobody commits.

**The owner's words this task carries out**, 2026-12-06: "a key pair for engine start. It should be realistic. Don't forget about some indication". They are quoted in the spec at `project/specs/SPEC-sim-vehicles.md:634-635`. D-0170, decided, puts "the engine with its realistic start, gearbox and rev counter" second in the game's order, after "Menu and settings" (`project/decisions/D-0170.md:84`).

**Paths.** Every path is relative to the repository's root. A path that starts with `crates/`, `data/` or `game/` is under `driving-simulator/`.

| Name in this plan | What it is |
|---|---|
| the spec | `project/specs/SPEC-sim-vehicles.md` |
| the handover folder | `.git/claude-handover-2026-12-06/sim-extra/T-2205/` |
| `$R` | the repository's root, as an absolute path |
| `$B` | `$R/` + the handover folder + `build/` (the evidence) |
| `$S` | `$R/` + the handover folder + `scripts/` (§8 writes them) |
| T-2250's scripts | `.git/claude-handover-2026-12-06/sim-extra/T-2250/scripts/` |
| plan 1 | `.git/claude-handover-2026-12-06/sim-extra/T-2205/plan-1.md` |
| the review | `project/reviews/T-2205/plan-1.answer.json` |
| the brief | `.git/claude-handover-2026-12-06/sim-extra/T-2205/opus-brief-1.md` |

The reviewer may not have the brief, so its words are quoted wherever it decides something.

**Facts.** Each fact names the file and line it was read at, between 2026-12-12 21:20Z and 2026-12-13 02:50Z.

- **The tree's fingerprint** comes from the command at `project/reviews/T-2151/baseline/README.md:16`, run in `driving-simulator/`.
  - At 2026-12-12 23:53Z: `19ec28163d2ab015c6cf7e0891d2c1e255525b906f2fa57a49c4ba26dfae2853`, over 170 files. T-2250's final manifest has the same (`.git/claude-handover-2026-12-06/sim-extra/T-2250/build/manifest-F2-end-19ec28163d2ab015.txt`).
  - At 2026-12-13 01:23Z, and again at 01:55Z: `6ae12490b96d061bb8d8fe8478663297a538e4df980acad6cb2361a5e5e833e4`, over 170 files. It differs from T-2250's manifest only in `crates/sim-core/src/traffic_tests.rs`: T-2250's review fixes.
  - At 02:18Z: `a50bd25162279d274afc84eb64427c4e06a5d1add7f95648b5259b09c986dfe3`, over 170 files. It differs from 01:55Z's only in `data/text/texts.csv`: T-2265's edit.
  - At 02:51Z: `f8693c6014463725a451704b4bdd9d676bec4f192861d5bb1efbde662858d59e`, over 170 files. It differs from 01:55Z's in `data/text/texts.csv` and `crates/sim-server/examples/replay_after_a_fault.rs`: T-2265's and T-2277's edits.
- **Other work moves these files.**
  - T-2250 went to review at 01:25Z (its handoff, `project/work/T-2250.md:59`).
  - T-2262, built from 00:41Z and now in review, changed `game/main.gd` (at about 00:52Z), `run.sh`, the game overview and `checks.md`, and added `game/tests/picture_output.gd`.
  - T-2264, built from 01:21Z and in review since 01:49Z (`project/work/T-2264.md:14`), changed `game/main.gd` and `game/tests/rewind_finish.gd` (about 01:30Z), added `game/tests/camera_epoch.gd`, and edited the game overview and `checks.md`. The game's lines below were read after both.
  - T-2265, built from 01:49Z and in review since 02:19Z (its handoff, `project/work/T-2265.md`), builds the whole help from the map (`project/tasks/T-2265.md`, its acceptance). It writes the help from every row of the declaration, moved the drive's messages into `texts.csv`, and added the check `game/tests/drive_help_bindings.gd`. It edited `main.gd`, `texts.csv`, `game/tests/controls.gd` and four game pages, as this task does (§3.10, §10). Its last edits to them were at 02:02Z to 02:07Z, and the lines below were read after them.
  - T-2277, built from 02:19Z and in review since 02:52Z (its handoff, `project/work/T-2277.md`), makes the fault list say what happened. Its last edit was at 02:47Z. It changed `main.gd`, `texts.csv`, `game/fault_list.gd`, the checks `district.gd` and `row_gone.gd`, `crates/sim-server/examples/replay_after_a_fault.rs`, the game overview, `drive.md` and `checks.md`, and sim-core's `messages.md` and `recording.md`. So `main.gd`'s and `texts.csv`'s lines below, read at 02:06Z, have moved again: by 02:49Z, `_name_keys` from 602 to 643, `drive_off` from 1033 to 1071, `drive.saved` from 98 to 109. The pages' lines in §7 were read again at 02:50Z. Its `row_gone.gd` now moves off live after a restart, so this task starts the engine there too (§3.10). The builder finds each line by its text (§11).
  - T-2276, in progress since 02:53Z, tells players when the streets and rules are for practice. Nothing of it had reached the simulator's files by 02:54Z. It may edit the game's texts, code or pages, so this task builds after it too (§4 step 0).
  - T-2258 amended the spec on 2026-12-12. The spec's sha256 is the same as at plan 1 (`36b3dd228f97aa3b`), so every spec line plan 1 cited still holds.
  - So before the first edit, the builder finds every cited line again by its text (§11).
- **The brief's spec lines are stale.** It gives "Acceptance criteria (from line 669)" and "The drivetrain" (from line 303). They now begin at 993 and 560, and this task's criterion is at 1042-1045.
- **The reviewer re-hashed plan 1's 146 files** and reproduced its 170-file fingerprint (the review's summary).

**How the plan was made.** By reading only. The brief: "You write no file and change nothing: read only… Do not run cargo, Godot or any build or test". So a run has given none of the numbers below. Each one a run would give is marked as an estimate, and the builder measures it. Only the page sizes were measured, with T-2250's `pagesize.ts`, which reads and writes nothing else.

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
- The vehicle has `engine_at_start`, which a file may not give (`vehicle/params.rs:58-61`, refused at `:292-311`).

**Missing.** A search, `grep -rn '\.starter\b\|IGNITION' crates`, finds only the input path in production code.

- Nothing reads the starter or the ignition. A stalled engine runs again only after a reset: the gap marked T-2205 in `docs/driving-simulator/sim-vehicles/README.md:255`.
- The state has no engine turning on the starter, no wait lamp's count, no lamps and no event of a start.
- The protocol sends no lamp and no engine state.
- No key is bound to either control.
- The bridge sends no starter (`crates/godot-bridge/src/lib.rs:126-148`), and the game starts every drive with the engine running.

**No decision or amendment has overtaken it.** T-2258's amendment changed the cabin and recording-compatibility sections, not the drivetrain's text: §2 quotes it unchanged.

**Readings where the spec is silent.** Each is this plan's choice. §13 lists them again, so the reviewer can refuse any one.

1. **The clutch lock** is met when `clutch_fraction() >= bite_range[1]`. That is the test by which the clutch lets a slot be taken (`mod.rs:230`, `open`).
2. **The engine lamp is a bulb check.** It is lit while the ignition is on and the engine does not run, and goes out with the battery and oil lamps once it runs. The spec says when those two go out (644-645), and nothing of the engine lamp. No fault model exists, so an engine lamp that stayed lit would claim a fault there is not.
3. **`automatic_v0` turns at 0 rad/s on the starter.** Its engine has no speed, as its view says today (the doc of `DrivetrainView`, `mod.rs:98`).
4. **The lamps are worked out from the state** when the view is made. They are not stored.
5. **Whether the wait lamp was lit is fixed as the turn begins.** A lamp that goes out during a long turn does not shorten it. The spec: "longer by the file's factor if a diesel's wait lamp was still lit" (643-644).
6. **Whether the starter was held in the last tick is state.** So a refused start is told once per press, not every tick, and a restored snapshot goes on the same way.
7. **A drive that starts with the engine running** has its ignition on and no wait left.
8. **A lock lost while the engine turns** stops the turn, and its refusal's event is raised. Examples: the selector moved out of P, or the clutch let up.
9. **The locks are the spec's, not the brief's.** The brief names them "in gear without the clutch, the vehicle moving, the preheat". The spec's three are the selector in P or N, the clutch pressed, and the gearbox in neutral (640-642). The spec is the design:
   - the vehicle's motion is no lock;
   - a lit wait lamp makes a start longer (643-644) and never refuses one.

   Reading the brief's words as binding would be a spec amendment, not the builder's choice.
10. **A starter held through a stall** turns the engine again at once, as it would from the stopped state.
11. **Switching the ignition on while the starter is held** begins the turn without a new press. The spec asks for no new press.
12. **The wait lamp's count ends when the engine fires** (new in plan 2). A running engine needs no wait, so no count is hidden while it runs, and a stall never lights the wait lamp again. The spec: the lamp's time starts at switch-on (638-639), and once the engine runs "the battery and oil lamps go out" (644-645).
13. **A wait factor makes a start longer in whole ticks** (new in plan 2). The spec says "longer by the file's factor" (643-644). So a factor of 1, or one that rounds to the same ticks, is refused when the file is read.
14. **The controls added by this task give way to a player's saved choice** (new in plan 2). A file saved before keeps working as it did; the new control goes without the input it would share, and the log says so. The spec leaves the bindings to the game ("the bindings are the game's", 616) and says nothing of files saved before a control existed.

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
| The version table | 922-934 |
| Authorization notes: the restore checks | 1143-1145 |
| Boundaries note: the drivetrain's line | 1165-1168 |
| Verification | 1190-1196 |

The spec's starting text, verbatim. At 637-639: "Turning it on lights the warning lamps (battery, oil pressure, and the engine lamp as a bulb check) and, on a diesel, starts the wait lamp's time. Turning it off stops the engine." At 643-645: "The engine turns at the starter's speed and fires after the file's time, longer by the file's factor if a diesel's wait lamp was still lit. Let go before that, it stops. Once it runs, the battery and oil lamps go out and the rev counter rises to idle."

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

- Line 19 imports `use crate::{DT, Input, Lever, Presses};` and line 20 `use params::{Clutch, Engine, Gearbox, MAX_RPM, torque_at};`.
- Line 17 is `pub use params::{DrivetrainParams, EngineAtStart, MIN_RADIUS_M, Scheme};`.
- Constants (23-32): `RPM = TAU / 60.0` (28), `CEILING = MAX_RPM * RPM` (30), then `STOPPED_SPEED` (0.3) and `PEDAL_PRESSED` (0.1).
- `Selector` is declared at 36.
- `Drivetrain { ignition: bool, running: bool, engine_speed: f32, held: bool, gearbox: GearboxState }` is at 62-71.
- `Push` is at 75. `SelectorEvent { Moved(Selector), Refused(Selector) }` is at 86-91.
- `DrivetrainView` (93-107) has `ignition`, `running`, `engine_speed` ("0 for the scheme automatic_v0, whose engine has no speed"), `direction`, `held`, `taken` and `asked`. It derives `Clone, Copy, Debug, PartialEq`.
- `new` (109-128) sets `running` from `EngineAtStart::Running` and sets `ignition` equal to it. It gives the idle speed when running. The gearbox starts at `Selector(Park)` or at `Lever { taken: Neutral, asked: Neutral }`.
- `step` (130-148) takes `(&mut self, params: &DrivetrainParams, radius_m: f32, input: &Input, speed: f32, events: &mut Vec<SelectorEvent>) -> Push` (the events at 138). It hands each gearbox to `step_automatic` or `step_manual`.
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
  - "the running engine turns at {speed} rad/s, not from its stall speed, {stall}, to {CEILING}" (343);
  - "the stopped engine turns at {speed} rad/s" (348);
  - "the clutch is held with the engine stopped or in neutral" (351);
  - after the match: "the engine runs with the ignition off" (364).
- The test helpers `set_selector` and `set_engine_speed` are at 370-380, each `#[cfg(test)]`.
- `engine_torque(engine, speed, accelerator)` (443-453) is `accelerator * full - (1.0 - accelerator) * holding + governor`, the governor being `(governor_nm_per_rad_s * below_idle).clamp(0.0, governor_max_nm)`.

**The table**, `drivetrain/params.rs` (296 lines):

- `Scheme` is `AutomaticV0` or `Manual`. `EngineAtStart` is `#[default] Running` or `Off`.
- `DrivetrainParams` (42-60) has `#[serde(deny_unknown_fields)]`, `scheme`, three numbers with serde defaults, and the optional `engine`, `clutch` and `gearbox`.
- `has_engine()` (102-104) is true for `Manual`. `manual()` is at 107.
- `check()` (114-154) ends in `match self.scheme { … }`.
- Its helpers `above_zero`, `from_to` and `refuse` word their refusals "{entry}{name} must {rule}, found {value}". The rules read "be above 0 and at most {max}" and "be from {min} to {max}". Other shapes in the file: "drivetrain.{name} is the scheme manual's, found with the scheme automatic_v0" and "drivetrain.{name} must be given with the scheme manual, found none".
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
- `check` is at 134. `drivetrain_mut` (221-225) is `#[cfg(test)]`.
- `apply_input` (238-263) maps the drivetrain's events into the simulation's at 256-259.
- `start_drivetrain` (443-449) makes the drivetrain at a drive's start, and at every reset, from `engine_at_start`.

**The vehicle's file**, `vehicle/params.rs`: `from_toml` (292-311) refuses `chosen_variant` and `engine_at_start` in a file. `check_variants` (359-375) words a variant's refusal "variant {key}: {e}". `check_unit` checks the base table (414), and `check_drivetrain` is at 440-445.

**The simulation's events**, `event.rs`: `Event { Reset, SelectorMoved(Selector), SelectorRefused(Selector), Fault(FaultKind), StopSignal, Finished }`, with `use crate::{FaultKind, Selector};`. The events are kept in the state (`lib.rs:127-147`), so they are serialised.

**The library**, `lib.rs`:

- `pub use drivetrain::{DrivetrainView, EngineAtStart, Gear};` at 35.
- `State::check` (149-170) checks the configuration at 152, then the vehicle at 163.
- `from_snapshot` and `from_snapshot_on` (298-336) refuse a state that fails its check with `SnapshotError::Corrupt`. `snapshot()` is at 515-523 and `restore()` at 525-530.
- `a_snapshot_the_simulation_cannot_run_is_refused` (770-830) damages the sedan's state through `drivetrain_mut()` (814, 817). It asserts `Corrupt`, and that a failed `restore` leaves the state as it was.
- `Event::Reset` is at 370. `view.running` is read at 642.

**The formats.**

- The snapshot's `FORMAT_VERSION` is 11 (`snapshot.rs:19`). Its history ends "…11 what the description draws, its cab, its lamps and its parts, T-2209)." A header of another version is refused at 106-109 with `FormatVersion { found, expected }`. The decode test (170-200) refuses `FORMAT_VERSION + 1` only.
- The protocol's `PROTOCOL_VERSION: u16 = 13` (`crates/sim-protocol/src/codec.rs:19`). Its history ends "…13: what the vehicle's file draws in the welcome, its parts, its lamps, the driver's eye and each axle's place, track and tyres)." Its version test (`lib.rs:876-905`) refuses `PROTOCOL_VERSION + 1` and version 9, and its message reads "this side speaks version 13" (896).
- The replay is at 6 (`replay.rs:32`) and the checkpoint at 3.
- The spec (922): "Take the next free version at each change of a serialised layout. Check the numbers again at implementation." It also says "Replays and checkpoints embed snapshot bytes. A new snapshot layout alone leaves both outer versions unchanged."

**The build id.** Rule 5 of `docs/driving-simulator/system-model.md` (110-128) and `crates/sim-core/build.rs` define it as a hash of:

- the code and manifests of sim-core and road-network;
- the workspace's manifest and lock file;
- the build script;
- the compiler's version.

No data file is in it. So any change to sim-core's code refuses every recording made before it. It reads `sim-core/0.1.0+<16 hex digits>` (`snapshot.rs:25-30`, `build.rs:32`).

**The protocol**, `crates/sim-protocol/src/lib.rs` (572 production lines):

- `StateUpdate` (368) has `selector: Selector` (377) and `controls: ControlsState` (378). `ControlsState` is at 522.
- `Event` (559) is `Reset, SelectorMoved, SelectorRefused, Fault(String), StopSignal, Finished`.
- The round-trip test's literal is at 610 and its event list at 637-639.
- `StateUpdate` literals are at `lib.rs:610`, `timeline.rs:106-107` and `crates/sim-server/src/convert.rs:141`.
- `crates/sim-server/src/host.rs:419`, `crates/sim-server/tests/server.rs:83` and `crates/sim-server/tests/traffic_messages.rs:390` build one by struct update.
- `timeline.rs:88-96`: `take_events` returns an owned `Vec<Event>`.
- Only the bridge matches on this `Event` in production code.

**The server.**

- `convert.rs` (412 production lines):
  - `state_update` (138), with `controls: ControlsState {` at 147;
  - `fn event(event: &sim_core::Event) -> Event` (402-411), an exhaustive match with qualified arms: a new `sim_core::Event` variant stops the crate compiling until it has its arm;
  - its tests are tables of pairs.
- `host.rs`:
  - presses are taken at 144, and `accept_presses` (481-488) ORs every press that comes before a tick;
  - a reset is recorded as the next live tick's input (179-185);
  - `GetReplay` returns the whole recording (226-231), and `PlayReplay` starts at the replay's first tick (232-246);
  - `same_setup` (344-372) compares the welcome's vehicle description, the exercise, the rules and the world. It does not compare the drivetrain table or `engine_at_start`.
- `bin/sim-headless.rs:1-12` gives its usage. It prints the header `tick,x_m,y_m,z_m,heading_deg,speed_kmh,selector` (120), then the fault lines, `# finished_at` and `# final_tick=… state_hash=…` (157-176). `--check` compares only the faults' kinds and whether the drive finished.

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
  - `in_gear` (26-36) is a whole `Drivetrain { … }` literal with `running: true`; `held` (39-44) updates one;
  - `tick()` (47-56) asserts no events; `assert_stalled` (66-73) reads the view;
  - `plain(torque)` (74-96) sets the stall, idle and largest speeds to 1.0, 2.0 and `MAX_RPM` and asserts the check passes;
  - the view literals are at 103-111 and 113-117, in `the_start_is_as_the_configuration_says` (97-133);
  - `SelectorEvent` is used at 181, 183 and 204;
  - the torque tests (280-302) pin −20 N·m at 800 rpm with the accelerator up;
  - `Dice` is at 541;
  - `.running` is written at 713 (`stalled.running = false;`) and 897, and read at 810 and 896;
  - `keeps_its_numbers_finite` (876-916) restarts the engine by hand at 896-901. `CORNERS` is at 920-945;
  - `a_state_no_tick_leaves_is_refused` (1036-1101) builds `stopped` (1045-1048) with `running: false`, and its accepted list at 1049;
  - `a_state_is_written_and_read_back` is at 1103-1116.
- `drivetrain/params_tests.rs`:
  - `AUTOMATIC` (6-13) and `MANUAL` (15-40), with `bite_range = [0.35, 0.65]` at 32;
  - `manual()` (57);
  - `without(name)`, which cuts to the next `[drivetrain.` or to the end;
  - the scheme swap (164).
- `tests/drivetrain_alone.rs`:
  - The drivetrain compiles with only `crate::{DT, Input, Lever, Presses}`. Its tests may also use `crate::input::{PEDAL_FULL, pedal_from_fraction}`. The only crates it may name are serde, postcard and toml (`KEPT`, 26).
  - A word check (109-130) reads each line of `mod.rs` and `params.rs` up to its `//`, split at every character that is not a letter, a digit or `_` (105-107). String literals count.
  - Refused words (58-104) include `extern`, `time`, `env`, `log`, `ln`, `exp`, `sqrt`, `powf`, `sin`, `cos`, `tan`, `rand`, `random`, `HashMap`, `unsafe`, `Instant`, `SystemTime`, `debug_assert` and `cfg_attr`.
  - `cfg` is allowed only in an exact `#[cfg(test)]` line. Tokens such as `time_s`, `round`, `max` and `abs` pass.
- `tests/input.rs`: `unread()` (52-78) holds the starter every third tick and presses the ignition among eight presses. Its doc names T-2205. It varies both controls in the same drive, so its failure alone cannot show that each is read.
- `tests/drawn.rs:107-141`: `nothing_drawn_is_read_by_the_simulation` prints "the sedan's snapshot: {with} bytes, {without} without its drawing" and asserts a difference of 94. It is not ignored.
- `crates/sim-server/tests/drivetrain_drives.rs` holds the patterns to copy:
  - `load` and `drive`;
  - the `RESTORED` table;
  - the host in lockstep, with `PlayFrom` and `TakeOver`.

  It reads `view.drivetrain.running` at 69, 94, 98, 110, 133 and 139.
- `tests/drivetrain.rs` reads `ignition` and `running` on views. Its `a_manual_gearbox_costs` (285-333, ignored) measures a tick.
- `tests/axles.rs`: `an_axle_costs` (ignored).
- `crates/sim-server/tests/traffic_messages.rs` prints a state message's size (284-306, 385-410). It is not ignored, and it fails only if a traffic record's size changes.

**Every drivetrain table** (`grep -rn 'scheme = ' crates data game`):

- `drivetrain/params_tests.rs:9`, `:18` and `:164`;
- `vehicle/params_tests.rs:112`, in the `variant()` helper (100-117);
- `vehicle/wheel_tests.rs:590`;
- `tests/axles.rs:116`;
- `tests/variants.rs:48`;
- `tests/vehicles/three-axle.toml`: the base unit's table at 90-94 ("not driven: the first variant's stands in its place") and the `[variant.drivetrain]` tables of "standard" and "slow" at 162 and 178;
- `tests/vehicles/manual.toml:68`;
- `data/vehicles/sedan.toml:85`.

No `DrivetrainParams {` literal exists outside its declaration. A `[variant.drivetrain]` replaces the base unit's table whole. `vehicle/params_tests.rs:1029-1034` cuts `manual.toml`'s text from `[drivetrain.engine]` to `[brakes]` into a variant, after cutting the variant's own text before `max_force_n`. `game/tests/menu.gd:500-522` copies the sedan's file text. No GDScript writes a drivetrain table.

**The data files.**

- `sedan.toml`:
  - Its header (1-26) defines the grades: "B = typical published value…; C = estimate or tuned in this slice…; D = a design choice".
  - Its Date passage ends "…the drawing, the file's last tables, 2026-12-11."
  - `[drivetrain]` is at 84-88, followed by `[brakes]`.
- `manual.toml`:
  - Its header (1-11) names its readers. It says "Date: 2026-12-10. Grade: D, a choice of the tests, for every value of the drivetrain".
  - Its engine table is at 70-78: idle 800, stall 400, largest 6000, inertia 0.20, governor 5.0 N·m per rad/s up to 60, holding `[[0, 15], [800, 20], [3000, 40], [6000, 70]]`.
  - The clutch is at 80-82 and the gearbox at 84-89, followed by `[brakes]` (91).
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

**The texts file**, `data/text/texts.csv` (`key,en`, read at 02:06Z; by 02:49Z eleven more rows stood between `drive.control` (91) and `drive.saved`, the fault list's words, which T-2277's handoff names, so every line below from 98 on is 11 further down):

- `control.group.gears,"Gears and engine"` is at 241, and `control.selector_down,"Selector down"` at 255. `settings.controls.none` is "none" (232).
- The stick presses are named "Left stick press" and "Right stick press" (301-302).
- The drive's words are the `drive.*` rows (91-107): `drive.control,"{action} [{inputs}]"` (91), `drive.saved,"Replay saved to {file}"` (98), `drive.playing` (99) and `drive.selector_refused` (102).
- `game/texts.gd:51-52` gives a missing key back as its own text.

**`crates/sim-core/tests/texts.rs`**, `the_controls_and_their_texts` (688-), checks:

- controls.csv's comment lines: no double quote, and one date in the form YYYY-MM-DD;
- columns by name, and every row as long as the header;
- the group order, each group's rows together (734-737), and the `fixed` values;
- default clashes, which panic;
- pad names;
- a text for every row (818).

It asks nothing of the `drive.*` rows beyond the file's shape.

**The game, `game/main.gd`**, read at 02:06Z: after T-2262's, T-2264's and T-2265's edits (all three in review), and before T-2277's (in review since 02:52Z), which moved these lines since:

- `PRESS_ACTIONS` (47-50); the autopilot's doc (62-63); `var autopilot` (64). No `HELP` and no `SELECTOR_REFUSED` constant is left: the help comes from the map and the messages from `texts.csv`.
- `_ready` (163-): `controls = Controls.new()` when none was handed in (181), `controls.bind(…, true)` (182), `_build_hud()` (184). It starts the first mode's first exercise at 205.
- `start_exercise` (218-) starts a new simulation with `sim.start_world` or `sim.start` (234, 236), so a new recording. It clears the message (`_say("")`, 281) and builds the help (`_name_keys()`, 282). A mode is started as `start_exercise(modes.get_mode(mode)["first"])` (886).
- `_physics_process` (309-) holds the game's one `send_input` call (315), with six values.
- `_on_event` (394-411) splits an event at ":"; "SelectorRefused" says `drive.selector_refused` (400-401). `_say` (545-547) sets the message line.
- `_unhandled_input` (423-) sends `PRESS_ACTIONS`' presses at 449-451 and the selector's at 452-456. Save says `drive.saved` (464); play says `drive.playing` (468), which only acknowledges the request.
- `_restart` (512-) calls `sim.reset()` (514).
- `_read_controls` (556-577) returns the throttle, brake, steer, handbrake, horn and look (575-577).
- `_name_keys` (602-643) writes one help entry for every row of the declaration not named `ui_*`, in its order, as `drive.control` with the row's title and the inputs the map holds: `input_text` for more than one, `key_text` for one (618-621). It joins them with three spaces (637). `_fit_help` (647-652) takes the largest type, from 14 down to 11, at which the help fits.
- `_build_hud` (734-): `_message` at (24, 104), size 19 (742); `_switches` at (24, 128), size 17 (743); the help label (754-765).
- A change of the controls rebinds without warnings and calls `_name_keys` (960-961), as a change of language does (977). `_help.visible` follows `show_keys` (987), whose default is `on` (`data/settings/settings.csv:35`).
- `drive_off` (1033-1037) holds the brake, presses "drive" and waits for D.
- The screenshot run gives `look_right_shoulder` Kp Multiply and `right_stick` through the settings (1081-1083), takes pictures of the controls page and the help (1085-1089), and gives the bindings back at 1094. It awaits `drive_off` at 1187 and 1195, and reads the help label's rectangle at 1274.
- `game/project.godot:15-16`: the window is 1280 by 720.

**The bridge**, `crates/godot-bridge/src/lib.rs` (1,260 production lines):

- Imports: sim_core at 16-19, sim_protocol at 21-24.
- `start(vehicle_path, exercise_path, rules_path, seed)` (78) and `start_world` (92).
- `send_input` (126-148) has six parameters. `press` (150-161) accepts any name in `Presses::NAMED` and ORs the presses of one frame.
- `save_replay` (204-215), `play_replay` (217-230), `take_over` (232-238), `replay_start` and `replay_end` (243-256, −1 while no replay plays).
- `take_events` (254-276) loops `for event in self.timeline.take_events()` (263) over owned events, and words a selector with `selector_letter(to)`.
- `tick()` (305). `selector()` (330-335) returns a `GString`. `epoch()` (651-656) "changes with every restart, replay, rewind or take-over carried out".
- `vehicle_files` (965-1013), the menu's reader, parses each file with `VehicleParams::from_toml` (991) and gives each its "error". It starts nothing.
- `start_server` (1185-1245) reads the vehicle at 1193, `let vehicle = VehicleParams::from_toml(&read(vehicle_path)?).map_err(|e| format!("{vehicle_path}: {e}"))?;`, and builds `SimConfig {` (1222-1227).
- `selector_letter` is at 1253-1260.

**The controls code**, `game/controls.gd`:

- `BUTTONS` (24-33).
- `bind(bindings, warn := false)` (78-106) installs `resolved(…)["inputs"]` and pushes its warnings only with `warn`.
- `resolved(bindings, list_inputs)` (109-147, its doc from 105): a player's valid entry replaces the declared keys or pad. A clash warns "%s does two things: %s and %s", and both controls keep the input.
- `change()` (159-186, its doc from 149) judges the holders with `resolved(changed, reserved)["inputs"]` and refuses an input another control holds.
- `defaults` (188-194); `input_names` (206-207); `input_text` (212-224) gives "keys · pads", with "none" for an empty side; `key_text` (227-229) gives the first input's name, or `settings.controls.none`.
- `_read_declaration` (278-298) reads columns by name. `_takes_pad` (312-313) refuses "". `_key_names` (327-) takes `[]`.
- `_set_part` (340-352): "a default changed later reaches the player" (341).

**The checks.**

- Every caller of `drive_off` awaits it: `settings.gd:417`, `instruments.gd:34`, `exercise.gd:37`, `smoke.gd:31`, `wheels.gd:85`, `vehicle_model.gd:179`, `stop_sign.gd:28`, `district.gd:96`, `drawing.gd:37`, `main.gd:1187` and `1195`, and T-2262's `picture_output.gd:128`.
- T-2265's new `drive_help_bindings.gd` starts free driving and the district, and neither drives nor presses (its 1-72).
- Four checks press "drive" themselves and then accelerate: `menu.gd:848-852`, `rewind_finish.gd:122-125`, T-2264's new `camera_epoch.gd:53-65`, and `row_gone.gd:43-47` since T-2277's edit. `camera_epoch.gd:115` also calls `send_input` with six values. `exercise_change.gd:47` presses "drive" and does not move. `traffic`, `traffic_frames` and `traffic_pictures` only brake (`grep -rn 'press("drive")\|send_input(\|"throttle": [01]' game`).
- `wheels.gd` and `vehicle_model.gd` load the test truck, an `automatic_v0`.
- `row_gone.gd`, as T-2277 changed it (read at 02:53Z), first restarts free driving and moves off live (39-49), and expects a move-off fault less than 180 ticks after the restart (50-53). It then plays a replay that `crates/sim-server/examples/replay_after_a_fault.rs` writes into its run folder at check time (its header, 1-5).
- `game/tests/controls.gd`, as read at 02:03Z, after T-2265's last edit (02:02Z):
  - `PARTS := 13` (52); `STEP_LIMIT` is 900 (40);
  - `NEW_STICKS` and `NEW_BUTTONS` are at 100-108;
  - `_ready` (169-250) runs A to J, then L, K and M;
  - finding F1 (734-755) takes `JOY_BUTTON_RIGHT_STICK` for `look_right_shoulder` (737), then hand-edits every control's pad to `right_stick` (746);
  - `_every_button` (757-) counts each button's holder as it runs;
  - part F (976-1131) drives in the district with the default keys from 979, then gives every changeable control a new key and button and replays;
  - part H takes `JOY_BUTTON_RIGHT_STICK` for `fault_list` (1260) and presses it (1263);
  - part J's hand edit (1505) expects lights `["G", "x"]` and horn `["G", "b"]`, with one warning;
  - part L (1541-) walks 300 seeded changes, foretelling each from the live map (`_foretold`, 1660-);
  - part K (1762-1833) runs a game on a copy of the declaration with `load("res://controls.gd").new(declaration)`, then frees it;
  - the helpers (2243-2420) include `_tick`, `_key`, `_pad`, `_named`, `_place`, `_press` and `_release` (which keep `_held` and `_used`), `_tap`, `_send`, `_rest`, `_ends`, `_frames`, `_ticks`, `_until`, `_until_within` (reads `_done`), `_expect` (calls `_finish` with `_shows()`), `_shows` (reads `_menu`) and `_finish` (prints "CONTROLS OK" or "CONTROLS FAIL").
- `rewind_finish.gd`: `_begin` (80-89), `_enter("off")` at 89 and 118, and the "off" phase (119-126). T-2252 and T-2264, both in review, hold uncommitted changes to this file.
- `menu.gd`: `STEP_LIMIT := 900` (34). Part F writes the folders one, two, odd (`broken.toml`, `notes.txt`, `sedan.toml`) and many (500-522), and expects `vehicle_files` to name `["broken.toml", "sedan.toml"]`, the broken one with a reason (645-662). `_finish_under_the_pause_menu` (843-) is called at 389, 407 and 424. `_until` is at 1202.
- 22 scenes under `game/tests/` at 02:02Z, T-2265's `drive_help_bindings` among them; 19 run without a screen, `camera_epoch` among them (run folder, 6,000 frames), and `picture_output`, `traffic_frames` and `traffic_pictures` need a window (`docs/driving-simulator/sim-game/checks.md`, its table, and `README.md:139`).

**The pages**, as counted by `pageSize` (`project-tracker/packages/core/src/docshape.ts:844-849`; the budget is 20,000 at :39), measured on 2026-12-13 at 01:40Z, and again at 02:50Z for the pages T-2265 and T-2277 edited, after their last edits:

| Page | Counted characters | Left |
|---|---|---|
| sim-game/README | 19,781 at 02:50Z (19,974 at 01:40Z) | 219 |
| sim-rules/README | 19,938 | 62 |
| sim-vehicles/README | 19,304 | 696 |
| sim-core/README | 19,292 | 708 |
| sim-game/settings | 19,502 | (not edited) |
| description | 16,132 | |
| controls | 15,753 at 02:50Z | |
| checks | 15,504 at 02:50Z | |
| drivetrain | 12,926 | |
| modules | 11,823 | |
| drive | 12,301 at 02:50Z | |
| faults | 11,179 | |
| sim-core/messages | 9,200 at 02:50Z | |
| sim-traffic/messages | 4,986 | |

The measure counts comments and leaves out generated blocks and link targets.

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
- The game binds two controls, names their keys in its help, and draws no lamp yet (T-2206).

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

**How it is checked.** `check()` becomes `match self.scheme { … }?;` followed by `self.check_starter()`. So every refusal of today comes first, in today's words. `check_starter` uses the file's own helpers, so a variant's refusal carries its prefix, `variant <key>: `, as the others do (`vehicle/params.rs:359-375`).

| Case | Refusal |
|---|---|
| no table | `drivetrain.starter must be given, found none` |
| `automatic_v0` with `clutch` or `neutral` | `drivetrain.starter.lock must be park_or_neutral with the scheme automatic_v0, found clutch` (or `neutral`) |
| `manual` with `park_or_neutral` | `drivetrain.starter.lock must be clutch or neutral with the scheme manual, found park_or_neutral` |
| `time_s` not finite, at or below 0, or above 60 | `drivetrain.starter.time_s must be above 0 and at most 60, found {v}` |
| `speed_rpm` given with `automatic_v0` | `drivetrain.starter.speed_rpm is the scheme manual's, found with the scheme automatic_v0` (the file's own shape, `params.rs:131`) |
| no `speed_rpm` with `manual` | `drivetrain.starter.speed_rpm must be given with the scheme manual, found none` |
| `speed_rpm` out of range | `drivetrain.starter.speed_rpm must be above 0 and at most 100000, found {v}` |
| one of `wait_s` and `wait_factor` alone | `drivetrain.starter.wait_s and drivetrain.starter.wait_factor must be given together, found only drivetrain.starter.wait_s` (or `wait_factor`) |
| `wait_s` out of range | `drivetrain.starter.wait_s must be above 0 and at most 60, found {v}` |
| `wait_factor` not above 1, above 10, or not finite (new in plan 2) | `drivetrain.starter.wait_factor must be above 1 and at most 10, found {v}` |
| a lit start that rounds to the unlit start's ticks (new in plan 2) | `drivetrain.starter.wait_factor must make a start with the wait lamp lit take more ticks, found {n} ticks for both` |

**The last rule** compares `ticks(time_s * wait_factor)` with `ticks(time_s)`, through `super::ticks` of §3.4. It multiplies first and rounds once, as the tick does. Since the factor is above 1, the lit count is never below the unlit one, so "for both" names the one count. Example: `time_s = 0.01` gives 1 tick, and with a factor of 1.2 or 2.0 still 1 tick: refused. `time_s = 0.05` gives 3, and with 1.2, 0.06 s, 4: accepted.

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
  - the `variant()` helper in `vehicle/params_tests.rs` (100-118) gets `[variant.drivetrain.starter]` after `reverse_max_speed_kmh`. The test at 1029-1035 cuts a variant before `max_force_n`, which drops it, and copies the manual's text from `[drivetrain.engine]` to `[brakes]` with `[drivetrain.` made `[variant.drivetrain.`, which brings the manual's starter.
- `vehicle/wheel_tests.rs:590`, `tests/axles.rs:116` and `tests/variants.rs:48` get park_or_neutral and 0.8 each.
- The builder finds every table again with `grep -rn 'scheme = ' crates game data`, from `driving-simulator/`.

**Both readers.** The menu's `vehicle_files` and the drive's `start_server` parse a file with the same `VehicleParams::from_toml` (`lib.rs:991`, `:1193`). So a file without its starter, the player's own among them, is a refused row in the menu and an error at `start`. Two tests prove each (§4 step 2 and step 6):

- `no-starter.toml`: the sedan's text with its `[drivetrain.starter]` table cut. Refused with `drivetrain.starter must be given, found none`.
- `bad-variant.toml`: the test truck's text with the "slow" variant's lock made `clutch`. Refused with `variant slow: drivetrain.starter.lock must be park_or_neutral with the scheme automatic_v0, found clutch`.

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

**A test setter**, beside `set_selector` (370-380), for the snapshot tests of `lib.rs` (§4 step 3):

```rust
#[cfg(test)]
pub(crate) fn set_start(&mut self, ignition: bool, running: bool, turning: Option<(u16, bool)>, preheat: u16,
                        starter_held: bool) {
    self.ignition = ignition;
    self.engine = match (running, turning) {
        (_, Some((turned, wait_lit))) => EngineState::Turning { turned, wait_lit },
        (true, None) => EngineState::Running,
        (false, None) => EngineState::Stopped,
    };
    self.preheat = preheat;
    self.starter_held = starter_held;
}
```

The builder may shape it otherwise, as long as a test outside the module can write each field of the start. It writes no speed, so a case keeps the speed of the real state it damages, or sets one with `set_engine_speed`.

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

**The one countdown rule** (review point 3), in one place:

- the ignition's press that switches it on sets the count to `w`, the wait lamp's ticks (0 for a vehicle without one);
- a tick without that press takes one from the count, down to 0;
- switching off, and the engine firing, set it to 0;
- the wait lamp is lit while the count is above 0 with the ignition on and the engine not running (§3.5).

So no count is ever left while the engine runs, and a stall cannot light the wait lamp again (reading 12).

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
/// lock met, until the engine fires and the wait lamp's count ends. A refused press, or a lock lost while the
/// engine turns, is told once.
fn turn_starter(&mut self, params: &DrivetrainParams, input: &Input, events: &mut Vec<DrivetrainEvent>) {
    let pressed = input.starter && !self.starter_held;
    self.starter_held = input.starter;
    // A checked table always has its starter; without one, nothing turns the engine, and nothing panics.
    let Some(starter) = params.starter.as_ref() else {
        return;
    };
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
        self.preheat = 0;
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

Free functions in the same file. `params.rs` reaches `ticks` as `super::ticks`, since it is a child module:

```rust
/// Ticks on the starter before the engine fires: the file's seconds, times its factor if the wait lamp was lit
/// as the turn began, multiplied before the one rounding.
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

**The arithmetic**, with `n` = `ticks(time_s)`, or `ticks(time_s × wait_factor)` when the lamp was lit as the turn began, and `w` = `ticks(wait_s)`:

| What | When |
|---|---|
| starter held from tick s, the lock met | "turning" at the end of ticks s to s+n−2 |
| the engine fires | in tick s+n−1, with `EngineStarted` in that tick's events; the count is 0 from then |
| ignition switched on in tick t | the count is w at the end of tick t and w−k at the end of tick t+k; the lamp is lit at the end of ticks t to t+w−1, unless the engine fires first |

| Vehicle | n | n with the wait lamp lit | w |
|---|---|---|---|
| sedan, 0.8 s | 48 ticks | (no wait lamp) | |
| manual test vehicle, 1.0 s | 60 ticks | 180 ticks (3.0 s) | 3.0 s, 180 ticks |

These are exact: `0.8 / DT` is 47.999998 in f32 and rounds to 48, and `1.0 * 3.0` is 3.0 exactly.

**The manual's firing speed.** It turns at 250 rpm and fires at max(250, 400) = 400 rpm, 41.89 rad/s. The engine then rises to the speed where its torque with the accelerator up is 0: the governor's push below idle against the holding torque. On the test vehicle that is about 762 rpm, not 800: at 800 rpm `engine_torque` gives −20 N·m (`drivetrain/tests.rs:291`), and the drivetrain page says "at 762" (171). The governor's 60 N·m against about 17.5 N·m of holding torque raises it about 34 rpm a tick at first; within about 12 ticks it nears 700 rpm, then closes the rest by about 0.58 of the gap left each tick. About 25 ticks in all is an estimate; the unit test pins its own bound (§4 step 3). The tuning is not changed.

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
- `Turning`: the speed must equal `starter.speed_rpm.unwrap_or(0.0) * RPM` exactly. Otherwise: "the engine turns at {speed} rad/s on the starter, not at the starter's {turning}". A table without a starter is refused first, by the `let … else` of the table below.

**The other two rules of today:**

- The held clutch's rule reads `self.engine != EngineState::Running`.
- "the engine runs with the ignition off" reads `self.engine == EngineState::Running && !self.ignition`.
- The automatic arm's "gives it no speed" already refuses any speed above 0 on the starter.

**After today's rules, the start is checked as a whole** (review point 1). `w` is `wait_ticks(params)`. A state that no tick leaves is refused; every state a tick leaves is accepted. Each row's condition must hold:

| State | Must hold | Refusal |
|---|---|---|
| every state | the ignition on, or `preheat` 0 | "the wait lamp has {p} ticks left with the ignition off" |
| `Running` | `preheat` 0 | "the running engine has {p} ticks of the wait lamp left" |
| `Stopped`, ignition on | `preheat` at most w | "the wait lamp has {p} ticks left, and at most {w} can be" |
| `Stopped`, ignition on, starter held, a lock the gearbox can show (`park_or_neutral`, `neutral`) | the lock not met | "the starter is held with the ignition on and the lock met, and the engine does not turn" |
| `Turning` | the table has a starter | "the engine turns on a starter the table does not have" (a `let … else`, never an `expect`: the bytes are untrusted) |
| `Turning` | the ignition on and `starter_held` set | "the starter turns the engine with the ignition off or the starter let go" |
| `Turning` | `gearbox_meets(starter.lock)` | "the engine turns on the starter with the vehicle's lock not met" |
| `Turning`, `wait_lit` | w at least 1 | "the engine turns longer for a wait lamp the vehicle does not have" |
| `Turning` | `turned` from 1 to `starter_ticks(starter, wait_lit) - 1` | "the starter has turned the engine for {turned} ticks, not 1 to {last}" |
| `Turning`, not `wait_lit` | `preheat` 0 | "a start begun with the wait lamp out has {p} of its ticks left" |
| `Turning`, `wait_lit`, `preheat` above 0 | `preheat + turned - 1` at most w | "a start begun with the wait lamp lit has {p} of its ticks left after {turned}, more than its {w}" |
| `Turning`, `wait_lit`, `preheat` 0 | `turned` at least 2 | "a start begun with the wait lamp lit found it out in its first tick" |

**Why the three last rows are exactly the reachable turns.** A turn begins in tick s, after that tick's countdown. So `wait_lit` is whether the count r left then was above 0, with r from 1 to w; r is w when the ignition came on in that same tick. No press can light the lamp again during a turn, since a press switches the ignition off and stops the turn. After `turned` ticks the count is `r.saturating_sub(turned - 1)`.

- An unlit turn began at r = 0 and stays at 0.
- A lit turn with a count p above 0 began at r = p + turned − 1, which must be at most w.
- A lit turn with a count of 0 needs some r from 1 to `turned − 1`, so `turned` is at least 2.

The sum is taken in `u32`, so it cannot overflow. The review's example, `Turning { turned: 59, wait_lit: false }` with a count of 120, fails the unlit row.

**Why the stopped row with the starter held.** A held starter with the ignition on and the lock met always turns the engine in that tick, even after a stall in the same tick (reading 10), unless it fires at once. So that stopped state is never left. The clutch lock is not in that row, because the pedal is the input's, not the state's.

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

**What raises neither.** Switching the ignition off, letting go of the starter, and a stall raise no `EngineStarted` and no `StarterRefused`. A starter held through a stall raises `EngineStarted` later, when the new turn fires (reading 10). The spec lists "the engine started or stalled" among the new events (905). The stall's event, and a gear taken or refused, stay T-2206's (§12).

### 3.8 The formats

| Format | Change |
|---|---|
| Snapshot | the next free version, 12 expected, because the drivetrain's state and table changed layout |
| Protocol | the next free version, 14 expected: `StateUpdate` gains a field and `Event` two variants |
| Replay (6), checkpoint (3) | none (the spec, 933-934) |
| Build id | changes by itself with sim-core's code |
| Default preset | not touched |
| A database, the settings file | none: the simulator has no database, and the settings' `VERSION := 1` (`game/settings.gd:23`) stays, since §3.10 needs no migration |

**The history entries.**

- `snapshot.rs`: "12 the drivetrain's start: the engine turning on the starter, the wait lamp's ticks, the starter held, and the vehicle's starter table, T-2205)".
- `codec.rs`: "14: the drivetrain's ignition, engine and lamps in each state, and the events of a start (T-2205)".

**The earlier formats are refused, and tested so** (missing item 7):

- `snapshot.rs`'s decode test (170-200) gains a header of `FORMAT_VERSION - 1`, refused with `SnapshotError::FormatVersion { found: FORMAT_VERSION - 1, expected: FORMAT_VERSION }`, beside today's `+ 1`.
- `sim-protocol/src/lib.rs`'s `other_versions_and_damaged_bytes_are_refused` (876-905) gains a message of `PROTOCOL_VERSION - 1`, refused with `DecodeError::Version { found: PROTOCOL_VERSION - 1 }`. Its text at 896 reads "this side speaks version 14", or the next free number.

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
  - the version test of §3.8;
  - `timeline.rs:106-107` adds `drivetrain: DrivetrainState::default()`.

**The server** (`convert.rs`):

- It imports the protocol's `DrivetrainState`, `EngineLamps`, `EnginePhase` and `StarterRefusal`, and names sim-core's types with their path.
- `state_update` sets `drivetrain: drivetrain_state(&view.drivetrain)`:
  - the engine is `Running` if `running`, `Turning` if `turning`, else `Stopped`;
  - the four lamps are copied.
- `fn refusal(why: sim_core::StarterRefusal) -> StarterRefusal` maps the five reasons.
- `fn event` (402-411) gains the two arms in the same edit as the core's variants reach the server. Until then the crate does not compile, which is why step 3 runs sim-core alone (§4).
- A test table `WIRE_REFUSALS` pairs each reason. One test converts a stopped, a turning and a running view, with their lamps.

**The bridge** (`crates/godot-bridge/src/lib.rs`):

- **`send_input`** gets a seventh parameter, `starter: bool`, set in the `Input` it builds. Its doc gains ", and whether the starter is held".
- **New getters**, beside `selector()`:
  - `#[func] fn ignition(&self) -> bool`, which is `self.state().is_some_and(|state| state.drivetrain.ignition)`;
  - `#[func] fn engine_phase(&self) -> GString`, which is "stopped", "turning" or "running", and "stopped" before any state;
  - `#[func] fn engine_lamps(&self) -> PackedStringArray`, the lit lamps of "battery", "oil", "engine" and "wait", in that order, built as `take_events` builds its array.
- **`take_events`** gains `Event::EngineStarted => "EngineStarted".to_string()` and `Event::StarterRefused(why) => format!("StarterRefused:{}", refusal_word(why))`. The loop at 263 owns each event, so `why` is passed by value, as `selector_letter(to)` is. Its doc names both.
- **`fn refusal_word(why: StarterRefusal) -> &'static str`** goes beside `selector_letter`: "ignition_off", "running", "selector", "clutch" and "neutral".
- **`start_server`** changes to `let mut vehicle = VehicleParams::from_toml(…)?;` followed by `vehicle.engine_at_start = Some(EngineAtStart::Off);`. Its comment: every drive of the game, and every reset, starts with the engine off (the spec's *Starting the engine*).
- **The other reader.** `vehicle_files` (991) also parses vehicle files, for the menu. It starts nothing, so it needs no override; it shows a refused table's reason (§3.2).
- **Imports:** `EngineAtStart` from `sim_core` (16-19), and `EnginePhase` and `StarterRefusal` from `sim_protocol` (21-24).

**Replays made elsewhere.** `same_setup` compares no drivetrain value. So a replay made elsewhere with the engine running, such as `row_gone`'s, still plays in the game. Its car keeps its recorded values, as rule 5 says.

### 3.10 The game

**The two new rows** in `data/settings/controls.csv`, after `selector_down`:

```
ignition,gears,button,Y,right_stick,,,
starter,gears,button,U,left_stick,,,
```

**The comment lines.** The Date line stays `# Date: 2026-12-08`: `texts.rs` takes one date only. The Source line gains a clause in plain words, with no double quote: "; the ignition's and the starter's rows were chosen by T-2205 on `<date>`".

**Why these gamepad buttons.**

- The two stick presses are the only standard buttons no control holds by default, and a default for each keeps "every gamepad drives" true (`docs/driving-simulator/sim-game/README.md:80`, item 32).
- The ignition takes the right stick, which looks. An accidental press there stops the engine.
- The starter takes the left stick, which steers all the time. An accidental press there only gives a refusal message.

**The texts.** `data/text/texts.csv` gains `control.ignition,"Ignition"` and `control.starter,"Starter (hold)"` after `control.selector_down` (255). The starter's title says it is held, in the file's own form ("Look left (stick)", 267): a tap turns the engine for one tick and stops it, with no message (§3.4).

**A file saved before these rows: the new controls give way** (review point 2). A player may already have Y, U or a stick press on another control: the page let them, since no control held those inputs. Today's `resolved()` would then give that input to both controls, and a press of the horn's Y would switch the engine off. So in `game/controls.gd`:

```gdscript
## Controls declared after players could save their own (T-2205). A declared input of one of them that a player's
## entry gives to another control stays that control's alone, so a file saved before they came works as it did.
const ADDED_LATER: Array[String] = ["ignition", "starter"]
```

- **In `resolved()`** (109-147), the first loop also notes, for each control, the inputs its player's valid entry gives it (`given`: the keys when `_key_names` takes them, the pad when `_takes_pad` does), and for each such input the control it goes to (`chosen`). After that loop, and before the loop that finds inputs doing two things, each control of `ADDED_LATER` that the declaration has keeps an input only if its own entry gives it, or no entry gives it to another control:

  ```gdscript
  for name: String in ADDED_LATER:
  	if not inputs.has(name):
  		continue
  	var kept: Array = []
  	for input: String in inputs[name]:
  		if given.get(name, []).has(input) or not chosen.has(input):
  			kept.append(input)
  		else:
  			warnings.append("%s keeps %s, as the player chose, and %s goes without it" % [chosen[input], input,
  					name])
  	inputs[name] = kept
  ```

  Only the declared inputs of the new controls give way. A clash between two entries, or between an older control's default and an entry, keeps today's rule: both keep the input, and the log names it (`docs/driving-simulator/sim-game/controls.md:124`, part J at `game/tests/controls.gd:1505`).
- **In `change()`** (159-186), the holders are judged with the controls after the change, as today, and also with the new controls as they stand before it:

  ```gdscript
  var before: Dictionary = resolved(bindings, reserved)["inputs"]
  var inputs: Dictionary = resolved(changed, reserved)["inputs"]
  for part: Array in brought:
  	for other in _rows:
  		var holder: String = other["action"]
  		if holder != part[0] and not _is_engines(holder) and (inputs[holder].has(part[1])
  				or (ADDED_LATER.has(holder) and before[holder].has(part[1]))):
  			return _refused(bindings, part[2], part[1], holder)
  ```

  So the page never takes an input from them by giving way: giving the horn Y is refused, naming the ignition, as today's rule refuses any held input. And an input they already gave way is named by the control that holds it.
- **What follows:**
  - after an upgrade, each input works one control of the drive;
  - the player's saved choices all work as before;
  - a new control left with no input shows "none" on the page and in the help, and the player gives it one there;
  - when the player moves the input that a new control gave way, the new control has its default again, since a default changed later reaches the player (`_set_part`, 340-341);
  - Defaults gives every control its declared inputs, which `texts.rs` keeps free of clashes.
- **Why not another way.** A column in the declaration would change every row, `texts.rs`, the reader (278-298) and part K's probe row. A migration of the settings file would raise its version and rewrite the player's file. The give-way needs neither, and the file stays as the player left it.
- **Its cost:** one more `resolved()` per change on the page, a few passes over about 30 controls.

**`game/main.gd`** (its lines as read at 02:06Z, after T-2265's last edit; T-2277 moved them since, so the builder finds each by its text):

- **The help needs no code here** (risk 4). T-2265's `_name_keys()` (602-643) writes one entry for every row of the declaration not named `ui_*`, in the declaration's order. Each is `drive.control`, "{action} [{inputs}]" (`texts.csv:91`), with the row's title and the inputs the map holds: `input_text` for more than one, `key_text` for one, "none" for none (618-621). So the two rows bring two entries, after "Selector down" and its "(P R N D)":
  - with the defaults, "Ignition [Y · Right stick press]" and "Starter (hold) [U · Left stick press]";
  - each follows every change of the controls (960-961) and of the language (977), and every drive's start (282).
  - If T-2265's review changes how the help lists its controls, the builder gives the two rows entries in that way, and names it in the report.
- **The help's size.** `_fit_help()` (647-652) takes the largest type, from 14 down to 11, at which the help fits. T-2265's check asks that it fit beside the instruments at 1280 by 720 and at 960 by 540 (`game/tests/drive_help_bindings.gd:39-50`). Two entries more may not fit at 960 by 540. Step 6 runs that check. If it fails by the fit, the builder stops and reports the rectangle it printed: the help's layout is T-2265's, and a smaller type or a shorter help is not this task's choice.
- **The refusals are words of `texts.csv`**, as the selector's are (`_say(texts.text("drive.selector_refused"))`, 400-401; `texts.csv:102`). Five rows follow `drive.selector_refused`:

  ```
  drive.starter_refused.ignition_off,"Engine not started. Switch the ignition on first."
  drive.starter_refused.running,"Engine not started. It is already running."
  drive.starter_refused.selector,"Engine not started. Put the selector in P or N first."
  drive.starter_refused.clutch,"Engine not started. Press the clutch down first."
  drive.starter_refused.neutral,"Engine not started. Put the gearbox in neutral first."
  ```

  None names a key, so each stays true after a change of the controls. No message is shown at a drive's start (a check reads the message line there, `game/tests/menu.gd:747`), and none for a start.
- **A constant**, beside `PRESS_ACTIONS`:

  ```gdscript
  ## The reasons the bridge gives for a refused start (StarterRefused:<reason>). Each has its words in texts.csv, as
  ## drive.starter_refused.<reason>.
  const STARTER_REASONS: Array[String] = ["ignition_off", "running", "selector", "clutch", "neutral"]
  ```

- **`_on_event`** (394-411):
  - "StarterRefused": `_say(texts.text("drive.starter_refused." + parts[1]))`. The bridge words only the five reasons (§3.9); any other would show its key, as `game/texts.gd:51-52` gives a missing key back;
  - "EngineStarted": `_say("")`, only if the message is one of the five: `STARTER_REASONS.any(func(why: String) -> bool: return _message.text == texts.text("drive.starter_refused." + why))`.
- **`PRESS_ACTIONS`** (47-50) gains `"ignition": "ignition"`, which the presses' loop (449-451) sends like the others.
- **`_read_controls`**' dictionary (575-577) gains `"starter": Input.is_action_pressed("starter")`.
- **The `send_input` call (315)** adds `held.get("starter", false)` as the seventh value.
- **The autopilot's doc** (62-63) reads "(and optionally look, horn, starter)".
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

  It presses the ignition once at most. It is called on a fresh drive or after a reset, where the ignition is off.
- **`drive_off`** (1033-1037) begins with `await start_engine()`. Its doc: "starts the engine, then holds the brake, puts the selector in D and waits until the simulation shows it".
- **The screenshot run's bind stays** (1081-1083). It gives `right_stick` to `look_right_shoulder` through the settings, and gives the bindings back at 1094. Meanwhile the ignition gives the right stick way, without a clash and without a warning, since a change of the controls binds without `warn` (960). Its pictures of the controls page and the help (1085-1089) show the ignition with Y alone.

**The checks that need an edit.** Every other check drives only after `drive_off`, or only brakes.

- **`game/tests/menu.gd`:**
  - in `_finish_under_the_pause_menu` (843-), after `var sim: Node = _main.sim` (846) and before the brake and the press of "drive" (847-848):

    ```gdscript
    await _main.start_engine()
    if not await _until(step + ": the engine runs", func() -> bool: return _main.sim.engine_phase() == "running"):
    	return false
    ```

  - in part F (500-522), the folder "odd" also gets `no-starter.toml` and `bad-variant.toml` of §3.2. The sedan's text is read as the part reads it; the truck's from `res://../crates/sim-core/tests/vehicles/three-axle.toml`, globalized.
  - the step at 645-662 then expects `vehicle_files` to name `["bad-variant.toml", "broken.toml", "no-starter.toml", "sedan.toml"]`. `no-starter.toml`'s error contains "drivetrain.starter must be given, found none", and `bad-variant.toml`'s contains "variant slow: drivetrain.starter.lock". The rows are still the sedan's alone.
- **`game/tests/rewind_finish.gd`:**
  - a constant `STARTER` (its brake autopilot plus `"starter": true`);
  - `_enter("engine")` in place of `_enter("off")` at 89 and 118;
  - a branch in its phase match (110-), in the file's own names (`sim` is `_main.sim`, 104; `_enter` sets `_frames` to 0, 92-94, and each frame adds one before the match, 105):

  ```gdscript
  "engine":
  	if sim.engine_phase() == "running":
  		_main.autopilot = BRAKE
  		_enter("off")
  	elif _frames == 1:
  		_main.autopilot = STARTER
  		if not sim.ignition():
  			sim.press("ignition")
  ```

  It does not await `start_engine()`, because its phases run from `_physics_process`. Its stall guard (`_frames > 1500`) covers the new phase. T-2252's and T-2264's uncommitted hunks stay as they are, and this task's two are told apart by the diff against `$B/before/` (§4 step 0).
- **`game/tests/camera_epoch.gd`** (T-2264's new check, in review; its lines as read again at 02:10Z, its failure path `_fail`, 214):
  - after the wait for moving traffic (50-51) and before `var start` (52):

    ```gdscript
    await _main.start_engine()
    if _sim.engine_phase() != "running":
    	_fail("the engine did not start: " + _main._message.text)
    	return
    ```

  - its direct call at 115 gets the seventh value: `_sim.send_input(0.0, 1.0, 0.0, false, false, 0, false)`.
  - Its later drives only stand or look, and its reset needs no engine. If T-2264 changes the file before the build, the builder finds every press of "drive" and every `send_input` again with §2's `grep`.
- **`game/tests/row_gone.gd`** (T-2277's change, in review; its lines as read at 02:53Z). Its live move-off after a restart needs the engine:
  - after `var start: int = _sim.attempt_started_at()` (42) and before the brake and the press of "drive" (43-44):

    ```gdscript
    await _main.start_engine()
    if not await _until("engine", func(): return _sim.engine_phase() == "running"):
    	return
    ```

  - The start adds about 50 ticks before the move-off, and the check asks for the fault less than 180 ticks after the restart (51). If it fails with "expected a move-off in the first three seconds", the builder stops and reports: that bound is T-2277's.
  - Its replays need nothing more: a replay holds the starter's and the ignition's inputs, and the example's replay starts with its engine running (§3.9).
- **`game/tests/controls.gd`:**
  - **Part F:** after the wait whose text is "F: the district's first state drawn" (979-981), each step waiting for the state it changes:

    ```gdscript
    await _tap(_key(KEY_Y))
    if not await _until("F: Y switches the ignition on", func() -> bool: return _main.sim.ignition()):
    	return
    _press(_key(KEY_U))
    if not await _until("F: U starts the engine", func() -> bool: return _main.sim.engine_phase() == "running"):
    	return
    _release(_key(KEY_U))
    ```

  - **Finding F1:** before the take of `JOY_BUTTON_RIGHT_STICK` (737), `if not await _takes(step, "ignition", _pad(JOY_BUTTON_MISC1)): return false`. This frees the right stick for the long name. The finding's own `_reset(step)` undoes it.
  - **Part H** (`_part_h`, the take and the press of `JOY_BUTTON_RIGHT_STICK`): `JOY_BUTTON_MISC1` in place of `JOY_BUTTON_RIGHT_STICK`, in the take and in the press loop. No default holds MISC1.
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
  - **`_every_button`** (757-) needs no edit: it reads each button's holder from the map, so the stick presses are refused by the names "Ignition" and "Starter (hold)".
  - **New part N, "a settings file saved before the ignition and the starter"** (missing item 2), run after K and before M; `PARTS` becomes 14. In K's form (`_part_k`):
    1. **N1, the old game.** Free the main. Erase the events of the actions "ignition" and "starter", if the map has them, so that the old game is today's. Write `files/n-controls.csv`: the declaration without its `ignition,` and `starter,` rows. Make a store on `files/n.json` and a main with `load("res://controls.gd").new(<that file>)`, and set `_declared` from it. On the page, by real presses with `_takes`: the horn gets Y, the lights U, and `look_right_shoulder` the right stick. The page takes all three, since nothing in that declaration holds them. The file then holds those three entries (`_file_bindings()`).
    2. **N2, the new game on the same file.** Free the main; set `_declared` from `DECLARATION`; make a store on the same `files/n.json` and a main with the full declaration. Expect:
       - `_controls.resolved(_file_bindings(), _controls.reserved)["warnings"]` holds exactly three give-way lines: horn keeps Y, lights keeps U, `look_right_shoulder` keeps `right_stick`;
       - the map: the ignition has no input, and the starter only `left_stick`; the horn, the lights and `look_right_shoulder` each hold their entry's input and the rest of their own;
       - in the drive, after `_to_drive("N")`, by real presses: Y held makes `_read_controls()["horn"]` true, and after 30 ticks `sim.ignition()` is still false; a tap of U switches `sim.lights()`; the right stick held makes `_read_controls()["look"]` 5; the left stick held makes `_read_controls()["starter"]` true, and the message is `_main.texts.text("drive.starter_refused.ignition_off")`;
       - the help, its no-break spaces read as spaces, holds "Ignition [none]" and "Starter (hold) [Left stick press]";
       - on the page, after `_to_page("N")`, the ignition's row shows `_row_text("ignition")`, "none · none". Giving the ignition Y is refused naming the horn (`_refuses`), and giving `look_left_mirror` the left stick is refused naming the starter;
       - the lights get K (`_takes`); then the starter holds U again, beside the left stick, with no warning, and the help holds "Starter (hold) [U · Left stick press]";
       - the ignition gets J (`_takes`); the help then holds "Ignition [J]"; Y is still the horn's;
       - the file holds the horn's Y, `look_right_shoulder`'s `right_stick`, the lights' K and the ignition's J; a new main on the same file has the same map (`_map()`);
       - Defaults (`_reset("N")`): every control at its declared inputs, the ignition Y and the right stick, the starter U and the left stick, and the file's bindings empty;
       - `_ends("N")`, then the report line: "N: a file saved before the ignition and the starter keeps its choices; the new controls give way, are named, are refused to others, and come back with Defaults".
    3. The run folder keeps N1's file as `files/n-before.json`, copied before N2 starts. At F0 the builder copies it to `$B/n-F0.json` (§4 step 1). After the change, the same file from step 6's run must equal it byte for byte: so the file is the one today's page writes.
  - Parts J and L keep every hand-edit case as it is.

**The new check: `game/tests/engine_start.gd`, with its `.tscn` and the `.gd.uid` Godot writes.**

- **The `.tscn`** is `game/tests/instruments.tscn` copied, with the path and node name changed.
- **Its form**, as `controls.gd`'s `_ready` (169-200):
  - `LocalHome.inside()` first;
  - it parses `--run-dir=` and refuses a missing folder; it makes `files/` and is refused if `files/` exists;
  - the store is `settings.gd` on `files/settings.json`, and `_main.replay_file` is `files/replays/e.replay`;
  - `_main` is `main.tscn`, added as its child, so the events it sends reach the game.
- **What it prints.** "ENGINE START OK" with `Engine.get_process_frames()` and the seconds, and exits 0. Or "ENGINE START FAIL <step>; <what the game shows>", and exits 1.
- **Its frame cap.** `--quit-after` starts at 6000 and is then set to about twice the frames the run used.
- **Its helpers, self-contained** (missing item 4). Copied from `game/tests/controls.gd` unchanged: `_tick`, `_key`, `_pad`, `_place`, `_press`, `_release`, `_tap`, `_send`, `_frames`, `_ticks`, `_until`, `_until_within` and `_expect`, with the variables they use: `_held := {}`, `_used := {}`, `_done := false`, `_main` and `_menu`, and `STEP_LIMIT := 900`. Its own:
  - `_shows()`: the message line, the exercise, the tick, the selector, and `sim.ignition()`, `sim.engine_phase()` and `sim.engine_lamps()` where `sim.has_method` finds them, so the red run before step 4 prints its FAIL line instead of a script error;
  - `_finish(ok, detail)`: prints "ENGINE START OK " or "ENGINE START FAIL " and quits with 0 or 1;
  - `_rest(step)`: releases everything in `_held`, waits two frames, and fails if any action of the map not named `ui_*` is pressed or strong, or any input in `_used` is down;
  - `_phase()`: `[sim.engine_phase(), sim.engine_lamps()]`.
- **Taps wait** (risk 3). After every tap of Y, R, F, the right stick or Backspace, the part waits with `_until` for the state the tap changes, so two taps never fall in one tick.
- **It asserts no exact tick.** The recorded drives do that.

The check's parts, in order:

| Part | What it does | What it expects |
|---|---|---|
| A | Free driving (`start_exercise("free")`), drawn. Hold S; tap F until the selector shows D, each step seen; release S; hold W for 60 ticks. | Speed below 0.5 km/h. Red before step 6: today's engine runs. |
| B | For each mode in `_main.modes.all()`: set `_main.mode` to its key, `start_exercise(each["first"])`, wait until drawn (`_tick() > 0 and _main._car.visible`). | Ignition off, `engine_phase()` "stopped", no lamps. |
| C | Read the help, its no-break spaces read as spaces, as `drive_help_bindings.gd:60` reads it. | It holds "Ignition [Y · Right stick press]" and "Starter (hold) [U · Left stick press]": T-2265's form as read at 02:06Z. If that form changes before the build, the words follow its own check's (`drive_help_bindings.gd:21-23`). The help label's rectangle lies inside `get_viewport().get_visible_rect()`, 1280 by 720. |
| D | Free driving again, drawn. Hold U. Then, with U held, tap Y. Then release U and wait 30 ticks. | First the message `_main.texts.text("drive.starter_refused.ignition_off")`. Then "turning", with the lamps exactly battery, oil and engine. Then "running", with no lamps and the message cleared. After the release, still "running". |
| E | Tap Y; tap Y again; hold S and tap F to D; hold U for 60 ticks. | Stopped with no lamps; then the three lamps; then the message `_main.texts.text("drive.starter_refused.selector")`, still stopped. |
| F | Release U; tap R to N; hold U. | "turning", then "running"; release U; no lamps. |
| G | Tap F to D; release S; hold W; then release W and hold S. | Speed above 2 km/h; then below 0.5 km/h. |
| H | Tap Backspace. | `attempt_started_at()` rises; ignition off, stopped, no lamps. |
| I | `start_exercise("free")`: a new simulation, so a new recording (`main.gd:218-236`). Wait until drawn and `_tick() > 2`. From here every physics frame records `_tick()` with `_phase()`. Tap the right stick; hold the left stick; release it once running; tap the right stick; wait 30 ticks. | The ignition on, then "turning" with three lamps, then "running" with none, then stopped with the ignition off, each seen. The record holds at least one turning tick and one running tick. Its first and last ticks are kept. |
| J | Stop recording. `_rest`. Tap K. Note `e0 = sim.epoch()`. Tap P. `_rest` again. Wait until `sim.epoch() != e0` and `sim.replay_start() >= 0`. Then record every frame's tick and `_phase()` until the tick passes I's last, or the replay ends. | The message is `_main.texts.text("drive.saved")` for the replay file, globalized, then `_main.texts.text("drive.playing")`. `replay_start()` is at most I's first tick and `replay_end()` at least its last. Every replayed tick that I also recorded has I's phase and lamps. The replay shows a turning tick with three lamps and a running tick. Nothing is held throughout: `_held` is empty and `_main._read_controls()` holds no throttle, brake or starter. |
| K | A detached bridge, `ClassDB.instantiate("SimBridge")`, not in the tree: `start(<no-starter>, <free exercise>, <rules>, 1)`, then the same with `<bad-variant>`, both files written into `files/`. Then `free()` it. | Each returns an error: the first contains "drivetrain.starter must be given, found none", the second "variant slow: drivetrain.starter.lock". |

Part K reads the files as §3.2 says. `start` reads the vehicle before it starts anything (`lib.rs:1193`), so no server is left running. If `start` needs the node in the tree, part K adds it as a child first and frees it after.

### 3.11 Determinism, cost, who can reach it

**Determinism.** The new code uses integers and comparisons. It uses one f32 multiplication, one division and one `round` when it works out a tick count. No clock and no chance are involved, so the word check of `drivetrain_alone.rs` passes.

**Cost.** These are estimates, not claims:

- a few comparisons per tick;
- about 6 more bytes per state message (two bools, an enum and four bools);
- about 11 more bytes per sedan snapshot (the starter table, `preheat` and `starter_held`);
- on the controls page, one more `resolved()` per change.

The builder measures each at F0 and F2 (§4), and the pages carry only the measured figures.

**Who can reach it.**

- A client reaches the engine only through the starter flag and the ignition bit. Both are already in the input, and the spec counts their bytes at 1122-1125.
- A restored snapshot passes §3.6's checks.
- Untrusted bytes give an `Err`, never a panic: postcard refuses an unknown variant.
- The settings file is the player's, on the device. The give-way reads it and writes nothing.

## 4. The steps, in order

A test is written and seen to fail before the code that makes it pass. A test that cannot compile yet is red by the compiler's message, which the builder notes.

**Shell variables.** Every command runs from the repository's root, and every cargo command inside the flake's shell (`nix develop`). Every path handed to a script is absolute:

```
R=$(git rev-parse --show-toplevel)
B=$R/.git/claude-handover-2026-12-06/sim-extra/T-2205/build
S=$R/.git/claude-handover-2026-12-06/sim-extra/T-2205/scripts
M=$R/driving-simulator/Cargo.toml
mkdir -p "$B" "$S"
```

**Capturing output.** Every output goes to a file, followed by `echo exit=$?`, never through a pipe. Loops go into script files in `$S`, because the tool shell may be zsh. A cargo command runs through `$S/runc.sh <output file> <cargo arguments…>` (§8), which records the command, the machine (`uname -mrs`), the date, the fingerprint, the exit code and the wall time.

**Step 0, before any edit.**

1. **The plan review.** Its verdict "build" is on the work log (`review.plan`). If it is not, stop.
2. **The neighbours.** T-2222, T-2236 and T-2276 are each in review or done (`project-tracker/track show <id> --json`), as T-2250, T-2264, T-2265 and T-2277 already are. So is any simulator task started since whose work log names a file of §5. If one is not, stop and report. Uncommitted hunks of others stay as they are: T-2262's in `main.gd`, T-2252's in `rewind_finish.gd`, T-2264's in both and its new `camera_epoch.gd`, and T-2265's, T-2277's and T-2276's wherever their handoffs name them.
3. **The scripts.** Write §8's scripts into `$S`, word for word, and read each once. T-2250's `quiet.sh` and `power.sh` are run where they are; nothing else of T-2250's is used.
4. **Quiet and power.** `bash $R/.git/claude-handover-2026-12-06/sim-extra/T-2250/scripts/quiet.sh` must list no cargo, rustc or gate run of another lane. `bash $R/.git/claude-handover-2026-12-06/sim-extra/T-2250/scripts/power.sh $B/power-step0.txt` must exit 0: on the charger, or on battery above 50 %.
5. **Re-read.** Read again everything §11 names, and find every cited line by its text.
6. **The versions** (risk 1):
   ```
   grep -n 'FORMAT_VERSION: u16\|PROTOCOL_VERSION: u16' driving-simulator/crates/sim-core/src/snapshot.rs driving-simulator/crates/sim-protocol/src/codec.rs > $B/versions-F0.txt; echo exit=$?
   ```
   11 and 13 are expected. Other numbers move §3.8's to the next free ones, and the report says so.
7. **The drives' list:** `ls driving-simulator/data/scenarios/*.toml > $B/scenarios-F0.txt` (38 expected). Another count is explained from the neighbours' work logs, or the builder stops.
8. **The copies** (risk 1). Write `$S/snap-list.txt`: every file of §5, one path a line from the root, the new ones included. Run `bash $S/snap.sh $S/snap-list.txt > $B/snap.txt; echo exit=$?`. Write `$S/files.txt`: §5's files under `crates/` and `data/`, from `driving-simulator/`, for `manifests.py`.
9. **The fingerprint.** `bash $S/fp.sh $B/F0.manifest > $B/F0.txt; echo exit=$?`.
10. **Phase B** of the baseline: `bash $S/bracket.sh F0 > $B/bracket-F0.out; echo exit=$?`. It must print `BRACKET OK F0`. Its `added.py` lines are explained as §8 says.
11. **The costs at F0.** Run each three times, keep the median, and put each output in `$B/costs-F0-<name>-<n>.txt` through `runc.sh`:
    ```
    test --manifest-path $M --release -p sim-core --test drivetrain a_manual_gearbox_costs -- --ignored --nocapture
    test --manifest-path $M --release -p sim-core --test axles an_axle_costs -- --ignored --nocapture
    test --manifest-path $M -p sim-server --test traffic_messages the_size_of_a_state_message_with_0_50_and_200_vehicles_near -- --nocapture
    test --manifest-path $M -p sim-core --test drawn nothing_drawn_is_read_by_the_simulation -- --nocapture
    ```
    The last prints the sedan's snapshot, with and without its drawing (missing item 5).
12. **The sizes.** Write `$S/count.py`:
    ```python
    import importlib.util, sys
    spec = importlib.util.spec_from_file_location("mg", "tools/module-graph.py")
    mg = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mg)
    for path in sys.argv[1:]:
        print(mg.count(open(path, encoding="utf-8").read())[0], path)
    ```
    Run it with `python3 -B` from the root on §6's files, into `$B/sizes-F0.txt`. It prints `tools/module-graph.py`'s production count: on 2026-12-13 it gave 503, 296 and 1,260 for the drivetrain's two files and the bridge, as §2 says.
13. **The game at F0.** Every check of step 6's table but `controls` and `engine_start`, one at a time: `bash $S/game.sh F0 <check> <frames> [run]`. Each must print its OK line. Its result line and wall time, with its frames where the line gives them, are the "before" of the handoff. A check that fails here fails before any edit, and is reported as today's.
14. **Still the same tree.** `bash $S/fp.sh $B/F0-again.manifest` and `cmp $B/F0.manifest $B/F0-again.manifest`. A difference means phase B is taken again.

**Step 1: the drives and the red tests.**

- **The four drives** below, written as they stand. Each one's own `--check` passes even now, with no fault. That is noted, and it is not evidence (§8).
- **`crates/sim-server/tests/engine_start_drives.rs`, its red form.** The six tests of step 5, reading only the fields that exist today: `view.drivetrain.ignition` and `.running`, at the ticks step 5 gives. Run:
  ```
  bash $S/runc.sh $B/red-drives-F0.txt test --manifest-path $M -p sim-server --test engine_start_drives --no-fail-fast; echo exit=$?
  ```
  Expect failures at "the ignition on at the end of tick 30".
- **`game/tests/engine_start.gd` in full, and its `.tscn`.** Run `bash $S/game.sh red engine_start 6000 run; echo exit=$?`, whose record is `$B/game/engine_start-red.txt`. Expect "ENGINE START FAIL A".
- **Part N of `game/tests/controls.gd`**, with `PARTS := 14`; only part N here, since the edits to parts F, F1 and H and to `NEW_BUTTONS` need the new controls and come with step 6. Run `bash $S/game.sh red controls 12000 run; echo exit=$?`, whose record is `$B/game/controls-red.txt`. Parts A to M pass and N fails at N2. Copy its run folder's `files/n-before.json` to `$B/n-F0.json`: the file today's page writes.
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
| 360 | "1" | 1.0 | true | | the lamp out: 60 ticks; fires in tick 419 |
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

In none of the four does the engine fire while the wait lamp's count is above 0, so the count's end at firing changes none of these ticks. The unit tests of step 3 cover that case.

**Step 2: the table and every file that gives one.**

- **Tests first, in `drivetrain/params_tests.rs`:**
  - the sedan's and `MANUAL`'s starters parse;
  - each refusal of §3.2, by its exact words;
  - `the_starters_numbers_are_held_to_their_limits_from_both_sides`: each limit at the value and at the next value past it, with a NaN and an infinite number among the values; the factor at 1.0 and at the next value above it;
  - `a_factor_that_rounds_to_the_same_ticks_is_refused`: `time_s` 0.01 with factors 1.2 and 2.0 refused, "found 1 ticks for both"; 0.05 with 1.2 accepted.
- **In `vehicle/params_tests.rs`, `the_starter_is_required_in_every_drivetrain_table`:** the sedan's text without its starter, and the variant helper's text without its `[variant.drivetrain.starter]`, each refused with its exact words, the second prefixed `variant <key>: `; a variant whose lock is `clutch`, refused with the prefix.
- **Then the code:** `Starter`, `StarterLock`, the field and `check_starter`, with `ticks` of §3.4 added now. Then every table of §3.2.
- **Run:**
  ```
  bash $S/runc.sh $B/step2-sim-core.txt test --manifest-path $M -p sim-core --no-fail-fast; echo exit=$?
  bash $S/runc.sh $B/step2-sim-server.txt test --manifest-path $M -p sim-server --no-fail-fast; echo exit=$?
  ```
  All pass but `engine_start_drives`.

**Step 3: the state, the tick, the lamps, the check, the events, in sim-core alone** (review point 4).

The tests come first, in `drivetrain/tests.rs`. `tick()` asserts no events, so the new tests call `step` themselves, with a vector they read. Calls are counted from 1.

- AUTOMATIC: the ignition in call 1 and the starter from call 2 give a running engine at call 49.
- MANUAL: the ignition in call 1 and the starter with the clutch from call 2 give a running engine at call 181. The count is 0 from call 181.

| Test | What it shows |
|---|---|
| `the_ignition_lights_the_lamps_and_a_press_switches_it` | AUTOMATIC: no lamps; a press gives battery, oil and engine; a press gives none. The ignition's press alone changes the state |
| `the_wait_lamp_counts_down_from_the_ignitions_press` | MANUAL: wait lit after calls 1 to 180 and out after 181; off clears it; on again counts 180 again |
| `a_held_starter_turns_the_engine_until_it_fires` | AUTOMATIC: turning after calls 2 to 48, running at 49, one `EngineStarted`, speed 0 throughout. The starter alone changes the state, with the ignition already on |
| `the_manual_fires_at_its_stall_speed_and_rises_to_its_governed_idle` | MANUAL with the lamp out and the clutch down in neutral: turning at exactly `250.0 * RPM`; in the firing call exactly `400.0 * RPM`. Then, call by call, the speed never falls by more than 1e-4 rad/s and never passes ω* + 0.5 rpm. It is within 0.5 rpm of ω* by call 60 and stays so until call 120. ω* is found by bisection: `engine_torque(engine, ω, 0.0)` is above 0 at the stall speed and below 0 at idle. Its value, about 762 rpm, is printed |
| `a_starter_let_go_before_it_fires_stops_the_engine` | let go at call 30: stopped, speed 0, no event; a new hold counts from 1 |
| `a_start_begun_with_the_lamp_lit_takes_the_factor_and_keeps_it` | MANUAL: the ignition in call 1, the starter from call 101: running at call 280, not at 160 or 181, though the lamp goes out at 181. The turn goes on after the lamp went out |
| `a_wait_longer_than_the_extended_start_ends_with_the_start` | a table with `time_s` 0.05, factor 2.0 and `wait_s` 0.2 (n 3, lit 6, w 12): the ignition and the starter in call 1 give `Turning { 1, true }` with a count of 12; running at call 6, with the count 0 and no wait lamp. Then a stall in first with the clutch let up: three lamps, not four |
| `each_lock_refuses_a_start_once_with_its_reason` | AUTOMATIC: D and R refuse with `Selector`, once over many held calls; N and P start. MANUAL (clutch lock): clutch 0 and 0.5 refuse with `Clutch`; pedal 42,597 refuses and 42,598 starts; first with the clutch down starts. A `lock = "neutral"` table: first refuses with `Neutral`, neutral starts with the clutch up |
| `the_starter_is_refused_with_the_ignition_off_and_while_running` | `IgnitionOff` and `Running`, each once per press, not repeated while held |
| `a_refusal_while_turning_stops_the_turn` | MANUAL turning; the clutch let up at call 10: `StarterRefused(Clutch)` once, stopped, speed 0 |
| `the_ignition_off_stops_a_running_and_a_turning_engine` | both stop, with no lamps, speed 0, `held` false and a count of 0 |
| `a_stalled_engine_starts_again_with_the_starter` | MANUAL stalled in first: no `EngineStarted` and no `StarterRefused` in the stall's call; the ignition still on, three lamps, a count of 0; then a start with the clutch down |
| `a_running_start_has_its_ignition_on_and_no_wait_left` | `new` with `Running`: ignition on, running, count 0, no lamps; with `Off`: ignition off, stopped, no lamps |
| `the_named_starts_are_accepted_or_refused` | the review's cases, below |
| `the_restore_check_accepts_exactly_the_reachable_starts` | the search, below |

**`the_named_starts_are_accepted_or_refused`** (missing item 1). Each state is built from a real one with the fields written, and checked by `check`. Its speed is the one its state needs, as in the grid below. `starter_held` is true while turning and false otherwise, unless the case names it. On MANUAL (n 60, lit 180, w 180) unless named:

| State | Expected |
|---|---|
| `Stopped`, ignition on, count 180: the first lit tick | accepted |
| `Turning { 1, true }`, count 180: the ignition and the starter in one tick | accepted |
| `Stopped`, ignition on, count 1: the last lit tick | accepted |
| `Turning { 1, true }`, count 1: a turn begun on the last lit tick | accepted |
| `Turning { 2, true }`, count 0: its next tick | accepted |
| `Turning { 100, true }`, count 0: a turn going on after the lamp went out | accepted |
| `Turning { 59, false }`, count 0 | accepted |
| the long-wait table (n 3, lit 6, w 12): `Turning { 5, true }`, count 8 | accepted |
| `Turning { 59, false }`, count 120: the review's case | refused, the unlit row |
| `Turning { 2, true }`, count 180 | refused, more than its 180 |
| `Turning { 1, true }`, count 0 | refused, out in its first tick |
| `Turning { 180, true }` and `Turning { 60, false }` | refused, the bounds on `turned` |
| `Running`, count 1 | refused |
| `Stopped`, ignition off, count 1 | refused |
| `Stopped`, ignition on, count 181 | refused |
| AUTOMATIC: `Turning { 1, true }` | refused, no wait lamp |
| AUTOMATIC: `Stopped`, ignition on, starter held, in P | refused, the lock met |
| the long-wait table: `Turning { 5, true }`, count 9 | refused |

Each refusal is matched by a word of its message, so each case fails by the rule it names.

**`the_restore_check_accepts_exactly_the_reachable_starts`** (missing item 1). Three small tables:

- AUTOMATIC with `time_s` 0.05: n 3, no wait lamp.
- MANUAL with `lock = "neutral"`, `time_s` 0.05, factor 3.0 and `wait_s` 0.1: n 3, lit 9, w 6. The wait is shorter than the extended start.
- MANUAL with the clutch lock, `time_s` 0.05, factor 2.0 and `wait_s` 0.2: n 3, lit 6, w 12. The wait is longer than the extended start.

For each:

1. **The reachable set.** A breadth-first search from `Drivetrain::new(table, Off)` and `new(table, Running)`. Every tick tries every input of a small alphabet, at a vehicle speed of 0: the ignition pressed or not, the starter held or not, and either the brake held with a selector press of none, P, R, N or D (AUTOMATIC), or the clutch at 0 or full with the lever at neutral or "1" (the manuals). It runs until a tick finds no new state. A state is known by its start's fields: the ignition, the engine (with `turned` and `wait_lit`), the count, `starter_held` and the gearbox, and the engine's speed except while running. A running state's speed and the clutch's `held` are left out of its name, so the set is finite and the search ends; it expands the first state found under each name.
2. **The grid.** Every state with the ignition off or on; the engine stopped, running, or turning with `turned` from 0 to lit + 1 and either lamp; the count from 0 to w + 2; the starter held or not; and each gearbox the alphabet reaches. The speed is the one today's rules ask: 0 stopped, the starter's while turning, the idle while running. `held` is false.
3. **The assertion.** For every grid state, `check` accepts it exactly when its name is in the reachable set.
4. **A seeded walk** proves the search's shortcut. On each table, 20 seeds of 2,000 ticks each, with `Dice` (541) drawing from the search's alphabet plus the accelerator and the clutch's middle values, at a vehicle speed of 0. So running engines reach other speeds than the search's, and stall. After every tick, the state's name is in the reachable set, the check accepts the state, and the state is written and read back (postcard) and goes on the same as the original for the next 50 ticks.

**`crates/sim-core/src/lib.rs`, `an_impossible_start_in_a_snapshot_is_refused`** (review point 1). It is built as `a_snapshot_the_simulation_cannot_run_is_refused` (770-830) builds its own, on `tests/vehicles/manual.toml` with the engine off. The ignition and the starter, with the clutch down, from tick 0 to 58 give `Turning { 59, true }` with a count of 122: `from_snapshot` accepts it. Then, each from that state through `drivetrain_mut().set_start(…)`:

- `Turning { 59, false }`, count 120;
- `Turning { 2, true }`, count 180;
- `Turning { 1, true }`, count 0;
- running, count 1, with the speed set to the idle;
- stopped, ignition off, count 1.

Each case sets the speed its state needs with `set_engine_speed`: the starter's while turning, the idle when running, 0 when stopped. So each is refused by the start's rule alone. `Sim::from_snapshot` gives `SnapshotError::Corrupt(reason)` (`snapshot.rs:48`), and `reason` holds a word of that rule. A `restore` of it into a running simulation fails and leaves that state as it was.

Three existing tests are extended:

- **`a_state_no_tick_leaves_is_refused`** gains each refusal of §3.6 that the named test does not hold: turning with the ignition off, turning with the starter let go, AUTOMATIC turning in D, `turned` 0, and a wrong turning speed.
- **`a_state_is_written_and_read_back`** gains a turning state, with `preheat` and `starter_held` set.
- **`keeps_its_numbers_finite`** draws the starter each tick (one in three) and the ignition's press (one in fifty). Its restart by hand (896-901) sets `ignition = true`, `engine = EngineState::Running` and `preheat = 0`. It still checks finite numbers, the one-way rule and the restore after every tick.

**The direct initializers** (review point 4): `in_gear` (26-36) gets `engine: EngineState::Running`, `preheat: 0` and `starter_held: false` in place of `running: true`. `stopped` (1045-1048) gets `engine: EngineState::Stopped`. The writes at 713 and 897 become writes of `engine`, and the reads at 810 and 896 read `engine`. The view literal (103-111) gains `turning: false` and `lamps: EngineLamps::default()`; `off` (113-117) takes them from it. The compiler names any other.

**Then the code:** the state, the tick, the lamps, the view, the check, the events, `set_start`. Then:

- `vehicle/mod.rs`'s map and import;
- `event.rs`;
- `lib.rs:35`;
- the snapshot's version, its history and its decode test (§3.8).

**Run sim-core alone.** `convert.rs:402-411` matches every `sim_core::Event`, so sim-server does not compile until step 4 gives it the two arms:

```
bash $S/runc.sh $B/step3-sim-core.txt test --manifest-path $M -p sim-core --no-fail-fast; echo exit=$?
```

**`tests/input.rs` goes red here,** into `$B/step3-input-red.txt`. That shows the inputs are read. It does not show each one, since `unread()` varies both: the ignition's test and the starter's test above show each alone. Then edit it:

- `unread()` drops the starter and `IGNITION`;
- "eight" becomes "seven";
- its doc says the ignition and the starter are read since T-2205.

Rerun into `$B/step3-sim-core-2.txt`. `tests/drivetrain_alone.rs` passes, words included.

**Step 4: the protocol, the server, the bridge.** §3.8's protocol test and §3.9 in full, with their tests. Then the server's tests, the drives' test among them, whose red-form assertions now pass:

```
bash $S/runc.sh $B/step4.txt test --manifest-path $M -p sim-protocol -p sim-server --no-fail-fast; echo exit=$?
bash $S/runc.sh $B/step4-bridge.txt build --manifest-path $M -p godot-bridge; echo exit=$?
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
   - no `EngineStarted` and no `StarterRefused` in any tick from 300 to 509 (missing item 3);
   - turning after 510 to 568, and running at 569;
   - the body ends less than 1 m from its start.
5. **`a_drive_restored_mid_start_goes_on_the_same`.** Snapshots at engine-start 80; refused 241 and 380; wait-lamp 100, 220, 450 and 650; stall 270 and 530. Each restored drive runs to the end beside the original. Every later tick's events and the final state hash are equal. Wait-lamp 220 is a lit turn whose lamp has gone out.
6. **`a_replay_shows_the_start_and_its_lamps_and_a_take_over_goes_on_the_same`.** The host in lockstep, as `drivetrain_drives.rs` uses it, on the wait-lamp drive.
   - `PlayFrom` 150 shows `drivetrain.engine == EnginePhase::Turning` with all four lamps.
   - `PlayFrom` 650 shows `Turning` with three lamps.
   - Each state hash equals the drive's at that tick.
   - A `TakeOver` at 150, then the drive's inputs, gives the drive's final hash.

Then run each new drive by its header's line, into `$B/drive-<name>.txt`:

```
bash $S/runc.sh $B/drive-<name>.txt run --manifest-path $M -q -p sim-server --bin sim-headless -- $R/driving-simulator/data/scenarios/<name>.toml --check
```

**Step 6: the game.** §3.10 in full, then every check, one at a time, through `$S/game.sh F2 <check> <frames> [run]` (§8). No game check runs during a bracket, because `run.sh` writes the pack again.

| Check | `--quit-after` | Form |
|---|---|---|
| smoke | 1200 | log |
| drawing | 900 | log |
| camera_epoch | 6000 | run folder |
| paths | 60 | log |
| exercise | 9000 | log |
| exercise_change | 1500 | log |
| stop_sign | 3000 | log |
| rewind_finish | 30000 | log |
| instruments | 3000 | log |
| district | 6000 | log |
| street_drawing | 600 | log |
| traffic | 40000 | log |
| wheels | 2400 | log |
| vehicle_model | 3000 | run folder |
| row_gone | 3000 | run folder, its example first |
| menu | 7000 | run folder |
| settings | 10000 | run folder |
| controls | 12000 | run folder |
| drive_help_bindings | 600 | run folder (T-2265's, its header's cap) |
| engine_start | 6000 to begin with | run folder |

- **Pass and its frames.** Each check passes by its printed OK line. The handoff gives each one's frames at F0 (step 0, item 13) and now.
- **Part N's file.** `cmp $B/n-F0.json <the controls run folder>/files/n-before.json > $B/n-same.txt; echo exit=$?` must exit 0.
- **The help's fit.** If `drive_help_bindings` fails because the help does not fit beside the instruments, the builder stops and reports the rectangles it printed (§3.10).
- **The new files.** Run `git add -N` on the three new game files and the five new Rust and TOML files, named one by one.
- **The window's runs** need a screen: the screenshot run, `picture_output` (T-2262's, it awaits `drive_off`), `traffic_frames` and `traffic_pictures`. Run them if there is one, by their pages' commands. If there is no screen, name them as skipped.

**Step 7: the pages.** §7, then the docs lint and the sizes:

```
cd project-tracker && node --import tsx scripts/docs-lint.ts > $B/lint.txt 2>&1; echo exit=$?
node --import tsx $R/.git/claude-handover-2026-12-06/sim-extra/T-2250/scripts/pagesize.ts <each page, from project-tracker/> > $B/pages.txt; echo exit=$?
```

Both run inside `nix develop`, where node is. The counts the pages give (drives, clean drives, checks) are taken again here, from the tree as it is (missing item 6).

**Step 8: the gate and the evidence.**

1. `cargo fmt --manifest-path $M --all --check`, into `$B/fmt.txt`. A diff in a file of §5 is mended by formatting that file alone. A diff elsewhere is named and left.
2. `cargo clippy --manifest-path $M --workspace --all-targets -- -D warnings`, into `$B/clippy.txt`.
3. `cargo test --manifest-path $M --workspace --no-fail-fast`, into `$B/tests-F2.txt`. The failures, if any, are listed by file.
4. The costs at F2, as in step 0, item 11, the snapshot's size among them.
5. The faults put in on purpose. Each is put in alone, its test run, and the fault reverted, into `$B/fault-<n>.txt`. Each must fail the test named:
   - `#[serde(skip)]` on `starter_held`: the restore at 241 and `a_state_is_written_and_read_back`;
   - `wait_lit` worked out from the current `preheat`: the wait-lamp drive and the factor test;
   - `self.preheat = 0` at firing removed: `a_wait_longer_than_the_extended_start_ends_with_the_start` and the reachable-starts test;
   - the unlit row of §3.6 removed: the named starts (the review's case) and the reachable-starts test;
   - the bridge's `Off` removed: the game check's parts A and B;
   - the clutch lock reading `bite_range[0]`: the lock test at clutch 0.5;
   - `ADDED_LATER` emptied: part N of the controls check;
   - the `before` test in `change()` removed: part N's refusal of Y.
6. Phase A (§8): `bash $S/bracket.sh F2`, then `python3 -B $S/compare.py $B/drives-F0 $B/drives-F2 > $B/compare.txt; echo exit=$?`, then `python3 -B $S/manifests.py $B/F0.manifest $B/F2.manifest $S/files.txt > $B/manifests.txt; echo exit=$?`.
7. The sizes at F2, into `$B/sizes-F2.txt`.
8. This task's diff alone: `bash $S/diff.sh $S/snap-list.txt > $B/diff.txt; echo exit=$?`, which writes `$B/T-2205.diff`.
9. `$B/index.txt` lists every evidence file, with the command that made it, its exit code, the machine and the date.
10. The handoff, if the builder's brief allows it. Otherwise the report drafts it for the session.
    - `project-tracker/track docs touch T-2205 tech <page>`, for each page of §7 that has front matter.
    - `project-tracker/track set T-2205 links.code=… links.tests=…`, in the form `PROJECT_MANAGEMENT.md:121` gives.
    - `project-tracker/track tick T-2205 1`.
    - `project-tracker/track log T-2205 --as "codex gpt-6.3-astra (max)" --what "…" --verified "…" --skipped "…"`.
    - `project-tracker/track set T-2205 status=review`.
    - `project-tracker/track check --no-git`. It warns `review.external` until the owner asks for the cross-review.
    - The comment for T-2206 (§12), drafted for the session to write with `track log T-2206 --kind comment`.

After each review fix: items 1 to 8 again, with the label F2b.

**Red first, in one place:**

| Test | How it is red |
|---|---|
| `engine_start_drives.rs` | red in step 1 (the ignition is not read), green in step 4 |
| the game check | red in step 1 at part A (the engine runs at start) |
| the controls check's part N | red in step 1 at N2 (no new control to give way) |
| `tests/input.rs` | red in step 3, by design, then edited |
| unit, table and snapshot tests | cannot compile first; the faults of step 8.5 stand in for their red runs |
| convert's and the protocol's tests | written with the code; the round trip fails until the field is converted |

## 5. The files

**Edited, Rust and data:**

- `crates/sim-core/src/drivetrain/mod.rs`, `params.rs`, `tests.rs` and `params_tests.rs`;
- `crates/sim-core/src/vehicle/mod.rs`, `vehicle/params_tests.rs` and `vehicle/wheel_tests.rs`;
- `crates/sim-core/src/event.rs`, `lib.rs` (the re-export and the snapshot test) and `snapshot.rs` (the version, its history and its decode test);
- `crates/sim-core/tests/input.rs`, `tests/axles.rs` and `tests/variants.rs`;
- `crates/sim-core/tests/vehicles/manual.toml` and `three-axle.toml`;
- `crates/sim-protocol/src/lib.rs` (the types and both tests), `codec.rs` and `timeline.rs`;
- `crates/sim-server/src/convert.rs`;
- `crates/godot-bridge/src/lib.rs`;
- `data/vehicles/sedan.toml`, `data/settings/controls.csv` and `data/text/texts.csv`.

**Edited only if the compiler asks**, and then named in the report: another test that builds a view, a `Drivetrain` or a `StateUpdate`, or matches the events.

**Edited, game:**

- `game/main.gd` and `game/controls.gd`;
- `game/tests/controls.gd` (parts F, F1, H and N, `NEW_BUTTONS`, `PARTS`);
- `game/tests/menu.gd` (the pause menu's finish and part F's odd folder);
- `game/tests/rewind_finish.gd` (the "engine" phase);
- `game/tests/camera_epoch.gd` (T-2264's: the start before it moves off, and its `send_input`);
- `game/tests/row_gone.gd` (T-2277's: the start before its live move-off).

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
- `game/instruments.gd` and `game/settings.gd` (the settings' version stays 1);
- `game/tests/picture_output.gd`, T-2265's `drive_help_bindings.gd` and every other check, which drive only after `drive_off`, or not at all;
- every recorded drive of today.

## 6. The module boundaries

**No dependency points up.**

- **The drivetrain** still names only the input and `DT`, and `tests/drivetrain_alone.rs` keeps that true. Its new public names are `DrivetrainEvent` (for the vehicle), `StarterRefusal` and `EngineLamps`; the last two are re-exported.
- **The vehicle** maps the events.
- **`Event`** names `StarterRefusal`, as it names `Selector`.
- **The protocol** has its own types and no dependency on sim-core.
- **The server** converts, **the bridge** words, and **the game** binds.
- **`game/controls.gd`** keeps its contract: it reads the declaration and the player's bindings and knows nothing of the simulation (`docs/driving-simulator/sim-game/controls.md`, *The module contracts*). The give-way is one more rule of `resolved()`, which already owns the clash rule.

**Performance.** Measured before and after with the four commands of step 0. Nothing is claimed beyond what they print. The honest limit: the tick's cost is measured on the manual test vehicle and the test truck, not on a game drive.

**Security.**

- No client reaches the state except through the protocol's input: the starter flag and the ignition's bit.
- A snapshot from a file passes the restore's checks of §3.6.
- No new file is read, and no new port or permission exists. The settings file is read as before and never rewritten by the give-way.

**Module sizes**, production lines now (§2) and estimated after:

| File | Now | After, estimated |
|---|---|---|
| `drivetrain/mod.rs` | 503 | about 720 |
| `drivetrain/params.rs` | 296 | about 380 (the module about 1,100) |
| the bridge | 1,260 | about 1,300 |
| `sim-protocol/src/lib.rs` | 572 | about 615 |
| `convert.rs` | 412 | about 445 |
| `vehicle/mod.rs` | 546 | about 550 |

All stay under the 1,500 guide and far under 2,500. If `drivetrain/mod.rs` passes 750 lines, the report says so. `project/module-sizes.yaml` belongs to the coordinator. No tool counts GDScript: `game/controls.gd` has 355 lines and grows by about 25.

## 7. The documentation

Every sentence has at most 35 words and every paragraph at most 120. The builder measures each page after the edit, and keeps every page within the budget of 20,000 counted characters. The figures left below were measured at 01:40Z, and the pages T-2265 and T-2277 edited again at 02:50Z, after their last edits.

**`docs/driving-simulator/sim-game/README.md`** (219 left at 02:50Z, 19,781 counted; the net is 0):

- **The count of checks** (139): one more check, and one more without a screen, than the line says when the build starts. At 02:50Z it said 22 and 19, with T-2265's check. The same length.
- **The gap marked T-2155** (223) now reads "The rows give no help under the pointer.", in T-2265's words. The engine's two entries come from the map like every other (§3.10), so this task adds nothing to it.
- **No new item.** The start with the engine off is told on the vehicle overview (item 34) and on the drive page, where the game's drive is described.

**`docs/driving-simulator/sim-vehicles/README.md`** (696 left; the net is about +400, an estimate):

- **Item 19** (70) drops "the ignition, the held starter" from the controls to come: "…gear up and down, range, split and the flag for steering from a wheel."
- **Item 21** (72): "Every vehicle reads the ignition and the starter. A manual gearbox also reads the clutch, the lever and gear up and down, and nothing reads the rest yet. The sedan reads none of those four: an input that sets them drives it exactly as one that leaves them at rest. <!-- T-2205 -->"
- **Item 22** (73): "Of them, only the ignition and the starter have a key: a control gets its key, and its row on [the controls page](../sim-game/controls.md), when a task declares its action in `driving-simulator/data/settings/controls.csv`. <!-- T-2205 -->"
- **Item 34** (91): "A drive starts with the engine as its configuration says, running if it says nothing. The game's drives, and their resets, start with the ignition off and the engine stopped. <!-- T-2205 -->"
- **New item:** "The ignition is a press and the starter is held. The starter turns a stopped engine only with the ignition on and the vehicle's lock met; otherwise the start is refused with an event ([starting the engine](drivetrain.md#starting-the-engine)). <!-- T-2205 -->"
- **New item:** "The battery, oil, engine and wait lamps are the simulation's state and go to the game in every state message. <!-- T-2205 -->"
- **The switches** (193-194): "the starter" moves from the held controls to come to the controls the input holds: "It also holds the handbrake, the horn, the look, the starter, the presses and the reset. The held controls to come are there too: the flag for steering from a wheel, the lever's level and the tipping body's two controls."
- **"Who can reach it"** (223-224): "The input also carries the ignition and the starter, which every vehicle reads, and the controls to come, of which a manual gearbox reads four and the sedan none."
- **The gap marked T-2206** (254) gains "It is sent the engine's lamps, and draws none yet."
- **The gap marked T-2205** (255) is removed.

**`docs/driving-simulator/sim-vehicles/drivetrain.md`:**

- **The "What it remembers" table** (37-44):
  - the ignition's row stays;
  - the engine's row becomes "stopped; turning on the starter, with the ticks it has turned and whether the wait lamp was lit as it began; or running at a speed", and for `automatic_v0` "the same, with no speed";
  - new rows: the wait lamp's ticks left, and whether the starter was held in the last tick, so a refusal is told once per press.
- **The refusal list** (46-51) gains §3.6's rules in plain words: a count left with the ignition off or the engine running, or more than the lamp's ticks; a held starter with its lock met and the engine not turning; and a turn the starter could not have left, by its ticks, its lamp, its lock or its speed.
- **"The engine at the start"** (53-60) is rewritten. A drive starts as its configuration says: `running`, with the ignition on and no wait left, or `off`, with the ignition off. One that says nothing runs from the start, so earlier drives do not change. The game starts every drive and every reset with it off. "The key and the starter are T-2205's" goes.
- **The table's section** (64-65) gains, after "…`clutch` and `gearbox`.": "Under both it has a `starter` table, [described below](#starting-the-engine)."
- **A new section, "Starting the engine"**, in four paragraphs:
  1. The ignition and the lamps.
  2. The starter, the three locks named by the file, and the refusal told once with its reason.
  3. The arithmetic: round(`time_s` × 60) ticks, at least one. With the lamp lit as the turn began, round(`time_s` × `wait_factor` × 60): multiplied first, rounded once. A factor that gives no more ticks is refused. Let go, or lose the lock, and it stops.
  4. The manual's speed on the starter, and its firing at its stall speed or faster. The rev counter then rises to the governed idle, 762 rpm on the test vehicle ("Idling at 762", 171). The wait lamp's count ends as the engine fires, the battery and oil lamps go out, and a stall lights three lamps again.

  It closes with the two vehicles' numbers (48 ticks; 60, or 180 with the lamp lit), and a table of the five keys with units and limits.
- **The keys:** "In the game, Y switches the ignition and U, held, turns the starter; on a gamepad, pressing the right stick, and holding the left stick pressed ([the controls](../sim-game/controls.md))."
- **"Stalling"** gains "The ignition stays on, three lamps light again, and the starter starts it the same way."
- **Its limits:**
  - no event says the engine stalled;
  - the engine lamp is only a bulb check;
  - no battery runs down, there is no cold engine and no sound (D-0170);
  - the starter never moves the vehicle: a start in gear without the clutch is refused.
- **"What it costs":** the figures of F2 against F0, with the machine and the date.
- **"The tests":** the four drives, the unit tests, the snapshot test and the game check.

**`docs/driving-simulator/sim-vehicles/description.md`:**

- the `[drivetrain]` row (49) adds `[drivetrain.starter]`, linking to the drivetrain page;
- the refusal list (205) adds "a drivetrain with no `starter` table, or with a lock its scheme cannot meet";
- the axle table (213-218) gets its figures measured again at F2.

**`docs/driving-simulator/sim-core/messages.md`:**

- **Lines 44-45** give the new version, and add that each state carries the drivetrain's ignition, engine and lamps.
- **The Input bullet** (60): "Every vehicle reads the starter, held, and the ignition, a press. The flag for steering from a wheel and the tipping body's two controls are in it too, and nothing reads them yet."
- **The state paragraph** gains:
  - "Each state also says whether the ignition is on, whether the engine is stopped, turning on the starter or running, and which of its four lamps are lit."
  - "Two events tell of a start: the engine started, and the starter refused with its reason."

**`docs/driving-simulator/sim-core/README.md`** (708 left):

- `:109` "42 recorded drives";
- `:156` the new snapshot version;
- `:227-231` "19 of the 42 drives" and "The other 23 drives were written by hand".

**`docs/driving-simulator/sim-game/drive.md`:**

- **The bridge (43-61):**
  - the seventh value of `send_input`;
  - `ignition()`, `engine_phase()` and `engine_lamps()`;
  - the two new event texts;
  - `start_server` starting every drive and reset with the engine off.
- **The cluster (134-146):** "It draws no engine lamp yet: the state carries them, and T-2206 draws them."
- **"The words" (212-216):** the list of what `game/texts.gd` reads from `texts.csv` gains "a refused start" (`drive.starter_refused.*`). The help needs no word here: it names every control.
- **`drive_off`** now starts the engine first, wherever the page names it.

**`docs/driving-simulator/sim-game/controls.md`:**

- **The player's file** (103-125) gains a bullet, after the one on an input of two controls (124): "**A control added later.** The ignition and the starter came after players could save their controls. Where a player's entry gives one of their declared inputs to another control, that control keeps it and the newcomer goes without it; the log names it. On the page their inputs are refused to other controls, as any control's are."
- **The help:** no new sentence. T-2265's page says that `_name_keys` walks the declaration in order (96-98), so the two rows are named like every other.
- "fifteen" (259) becomes "sixteen": the starter is read every tick, and the ignition is a press.
- **Part F** (239): "…recorded with the default controls, its engine started with Y and U, and every control the player can change is changed."
- **A part N bullet**, after M (250): "**N:** a file saved before the ignition and the starter: its choices hold, the new controls give way and are named, are refused to others, come back when the input is freed, and come back whole with Defaults."
- **221:** "parts B to H, K, L and N".
- The two rows wherever the page names the gears group.

**`docs/driving-simulator/sim-game/checks.md`:** a new row after the table's last, `drive_help_bindings.tscn`'s (95 at 02:50Z): "| `engine_start.tscn` | run folder, `<the cap set>` | Every mode starts with the engine off, and the help names the ignition's and the starter's inputs. Y and U, and the stick presses, start it; the selector's lock refuses in D; a reset stops it. A replay shows the start and its lamps as they were, and a vehicle file without its starter is refused. |"

**`docs/driving-simulator/sim-rules/faults.md`** (99-107):

- "Eighteen recorded drives raise no fault."
- Eleven drive the sedan: the ten of today and `engine-start`. The finish sentence becomes "All but `district-lane-change-clean`, `district-main-road-clean` and `engine-start` finish their exercise".
- "The other seven, `engine-refused-in-gear`, `engine-stall-and-start`, `engine-wait-lamp`, `manual-brake-to-stand`, `manual-gears`, `manual-move-off` and `manual-stall`, drive the tests' vehicle with a manual gearbox".

**`docs/driving-simulator/sim-rules/README.md:97`** (62 left): "42 recorded drives, 24 with faults and 18 clean". The same length.

**`docs/driving-simulator/sim-traffic/messages.md`:** the state message's sizes measured again, at 0, 50 and 200 vehicles near, with their figures a second.

**`docs/driving-simulator/modules.md`,** in the drivetrain's contract (144-160), not the generated block:

- **Owns:** "the ignition, the starter, the engine with its lamps, the clutch and the gearbox as state".
- **Exposes:** `DrivetrainEvent` in place of `SelectorEvent`, and `EngineLamps` and `StarterRefusal` added to the re-exports.

**`driving-simulator/README.md`** (no front matter, so it gets no `track docs touch`):

- **The keys paragraph** (77-85) begins "Every drive starts with the engine off: Y switches the ignition on and off, and U, held, turns the starter."
- **The gamepad sentence** gains "pressing the right stick switches the ignition, and holding the left stick pressed turns the starter".
- **The check list** gains the `engine_start` command, in `row_gone`'s run-folder form (188-189), before the screenshot run (196).

**The counts are taken again at step 7** (missing item 6): the drives (`ls data/scenarios/*.toml | wc -l`), the clean drives (the drives whose `expect_faults` is empty) and the checks (`ls game/tests/*.tscn | wc -l`). A neighbour's drive or check landed in between changes the figures above, and the pages carry the counted ones.

## 8. The baseline gate

This is T-2204's gate (`project/reviews/T-2204/plan-2.md:1075-1114`), now as scripts written in full (review point 7). The builder writes each into `$S` word for word and reads it once. Each finds the repository's root from its own place, so none holds a home path.

**What was tried.** On 2026-12-13 the scripts below were run against a fake tree in a scratch folder, not in the repository:

- `fp.sh`, `snap.sh`, `diff.sh`, `manifests.py` and `compare.py` gave the expected output;
- each refused what it must: a relative manifest path, a second copy over the first, a file not listed, a moved row, a changed final tick, a new drive with a fault, a new drive missing;
- `bracket.sh`, `runc.sh` and `game.sh` need the build and Godot, so only their syntax was checked (`bash -n`).

**What is reused, and what not.** T-2250's `quiet.sh` and `power.sh` are run where they are. T-2250's `fp.sh` and `compare-drives.py` are not used. The first changes folder before it writes, so a relative path lands under `driving-simulator/`. The second fails on any byte, the state hash included (the review's disagreement 7).

**One bracket, the same in both phases** (`bracket.sh`):

1. quiet and power;
2. the manifest;
3. the build and the pack, each exit checked; F0 keeps the pack's copy, and every later bracket compares with it;
4. the executable's sha256, its one build id and the pack's sha256;
5. the capture, its exit checked: a drive whose `--check` fails, fails the bracket;
6. the executable and the pack again, which must be the same;
7. the manifest again, which must be the same;
8. `added.py compare`, kept as a record.

A failure names its step. A bracket that fails at 6 or 7 is taken again. After three tries the tree is too busy, and the builder stops with a report.

**Phase B,** right before the first edit (step 0, item 10), is `bracket.sh F0`. Its `added.py` lines are explained by name:

- T-2204's four manual drives, shown as new;
- the seven lines of T-2183 and T-2229 (`project/work/T-2204.md:27`);
- lines from T-2250, T-2222 and T-2236, if they landed after T-2204.

A line nothing explains stops the builder. Until the first edit outside test code, any change by another task to a manifest file means phase B is taken again.

**Phase A,** after the last edit and after every review fix (step 8, item 6), is `bracket.sh F2`, then `compare.py`, then `manifests.py`.

**The bar, with no exception:**

- `bracket.sh F2` prints `BRACKET OK F2`.
- `compare.py $B/drives-F0 $B/drives-F2` prints `COMPARE OK`. Every drive of F0 has the same lines in F2, byte for byte, except its final line. That line keeps its tick, and only its state hash may differ. The new drives are exactly the four, none with a fault.
- `manifests.py $B/F0.manifest $B/F2.manifest $S/files.txt` prints `MANIFESTS OK`: every file of the fingerprint that changed is on §5's lists.

**No drive is recorded again** or edited to make the compare pass. A drive's own `--check` is never evidence for its path: it compares only the faults' kinds and whether the drive finished.

**When a drive moves:**

- If a drive moves and only this change's files moved, the cause is here: find it, fix it, take phase A again.
- If another task's file moved in between, the compare no longer isolates this change. The builder writes its question and stops.

**The game's checks** are not part of a bracket, because `run.sh` builds the bridge and writes the pack again. `game.sh` runs them one at a time, between brackets, and compares the pack with F0's copy.

### The scripts

**`$S/runc.sh`**: Every cargo command of §4.

```bash
#!/bin/bash
# runc.sh <absolute output file> <cargo arguments...>: refuses to start while another cargo, rustc or gate run is up
# (T-2250's quiet.sh, run where it is). Otherwise runs `nix develop --command cargo <arguments>` from the repository's
# root, everything it prints into the output file, with the command, the machine, the start, the tree's fingerprint,
# the exit code, the end and the wall time. Prints the exit code and exits with it.
set -u
here=$(cd "$(dirname "$0")" && pwd -P)
R=$(cd "$here/../../../../.." && pwd -P)
quiet=$R/.git/claude-handover-2026-12-06/sim-extra/T-2250/scripts/quiet.sh
out="${1:?runc.sh <absolute output file> <cargo arguments...>}"
shift
case "$out" in /*) ;; *) echo "runc.sh: the output file's path must be absolute: $out" >&2; exit 2 ;; esac
mkdir -p "$(dirname "$out")"
if ! said=$(bash "$quiet" 2>&1); then
  printf '%s\n' "$said"
  echo "runc.sh: not started: another build or the gate runs"
  exit 3
fi
cd "$R"
t0=$(date +%s)
{
  echo "# command: nix develop --command cargo $*"
  echo "# from the repository's root; machine $(uname -mrs); started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "# tree $(bash "$here/fp.sh")"
  echo "# quiet check: $(printf '%s' "$said" | tr '\n' ' ')"
} > "$out"
nix develop --command cargo "$@" >> "$out" 2>&1
code=$?
t1=$(date +%s)
{
  echo "exit=$code"
  echo "# ended $(date -u +%Y-%m-%dT%H:%M:%SZ), wall $((t1 - t0)) s"
} >> "$out"
echo "exit=$code wall=$((t1 - t0))s"
exit "$code"
```

**`$S/fp.sh`**: The fingerprint and its manifest.

```bash
#!/bin/bash
# fp.sh [absolute manifest path]: the tree's fingerprint (project/reviews/T-2151/baseline/README.md:16): the sha256 of
# every file under crates/ and data/ with Cargo.toml and Cargo.lock, in driving-simulator/, sorted, then the sha256 of
# that list. With a path, the list (the manifest) is written there, and the file count is printed after the fingerprint.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd -P)
R=$(cd "$here/../../../../.." && pwd -P)
out="${1:-}"
case "$out" in ""|/*) ;; *) echo "fp.sh: the manifest's path must be absolute: $out" >&2; exit 2 ;; esac
cd "$R/driving-simulator"
list=$(find crates data Cargo.toml Cargo.lock -type f | LC_ALL=C sort | xargs shasum -a 256)
fp=$(printf '%s\n' "$list" | shasum -a 256 | cut -d' ' -f1)
if [ -n "$out" ]; then
  mkdir -p "$(dirname "$out")"
  printf '%s\n' "$list" > "$out"
  echo "$fp $(printf '%s\n' "$list" | wc -l | tr -d ' ') files"
else
  echo "$fp"
fi
```

**`$S/snap.sh`**: The copies before the first edit.

```bash
#!/bin/bash
# snap.sh <list>: before the first edit, copies every file the list names (one path a line, from the repository's root)
# into the evidence folder's before/, keeping its path. A file not there yet is named in before/absent.txt. Refuses
# when before/ exists: an earlier copy is renamed by hand, never overwritten.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd -P)
R=$(cd "$here/../../../../.." && pwd -P)
B=$R/.git/claude-handover-2026-12-06/sim-extra/T-2205/build
list="${1:?snap.sh <list>}"
if [ -e "$B/before" ]; then echo "snap.sh: $B/before exists; rename it first" >&2; exit 2; fi
mkdir -p "$B/before"
: > "$B/before/absent.txt"
copied=0
while IFS= read -r path || [ -n "$path" ]; do
  [ -z "$path" ] && continue
  if [ -f "$R/$path" ]; then
    mkdir -p "$B/before/$(dirname "$path")"
    cp -p "$R/$path" "$B/before/$path"
    copied=$((copied + 1))
  else
    echo "$path" >> "$B/before/absent.txt"
  fi
done < "$list"
echo "copied $copied, absent $(wc -l < "$B/before/absent.txt" | tr -d ' '), at $(date -u +%Y-%m-%dT%H:%M:%SZ)"
```

**`$S/diff.sh`**: This task's diff alone.

```bash
#!/bin/bash
# diff.sh <list>: this task's change alone. Each listed file against its copy in before/, or against /dev/null when
# before/absent.txt names it, as one unified diff in the evidence folder's T-2205.diff. Exits 1 when a listed file has
# no copy and is not named absent, or when diff fails.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd -P)
R=$(cd "$here/../../../../.." && pwd -P)
B=$R/.git/claude-handover-2026-12-06/sim-extra/T-2205/build
list="${1:?diff.sh <list>}"
out="$B/T-2205.diff"
: > "$out"
missing=0
changed=0
while IFS= read -r path || [ -n "$path" ]; do
  [ -z "$path" ] && continue
  if [ -f "$B/before/$path" ]; then
    old="$B/before/$path"; old_label="a/$path"
  elif grep -qxF -- "$path" "$B/before/absent.txt"; then
    old=/dev/null; old_label=/dev/null
  else
    echo "diff.sh: no copy of $path" >&2; missing=$((missing + 1)); continue
  fi
  if [ -f "$R/$path" ]; then new="$R/$path"; new_label="b/$path"; else new=/dev/null; new_label=/dev/null; fi
  diff -u -L "$old_label" -L "$new_label" "$old" "$new" >> "$out"
  case $? in
    0) ;;
    1) changed=$((changed + 1)) ;;
    *) echo "diff.sh: diff failed on $path" >&2; missing=$((missing + 1)) ;;
  esac
done < "$list"
echo "files changed $changed; $out, $(wc -l < "$out" | tr -d ' ') lines"
[ "$missing" -eq 0 ]
```

**`$S/bracket.sh`**: One bracket.

```bash
#!/bin/bash
# bracket.sh <label>: one bracket of the baseline (plan §8). The manifest; the build of sim-server and district-gen and
# the district's pack; the executable's sha256 with its build id and the pack's sha256; the capture of every recorded
# drive; the executable and the pack again; the manifest again; then added.py's compare, kept as a record. Prints
# "BRACKET OK <label> ..." and exits 0, or "BRACKET FAIL <label>: <why>" and exits 1. Only F0 may copy the pack.
set -u
here=$(cd "$(dirname "$0")" && pwd -P)
R=$(cd "$here/../../../../.." && pwd -P)
B=$R/.git/claude-handover-2026-12-06/sim-extra/T-2205/build
T2250=$R/.git/claude-handover-2026-12-06/sim-extra/T-2250/scripts
M=$R/driving-simulator/Cargo.toml
EXE=$R/driving-simulator/target/debug/sim-headless
PACK=$R/driving-simulator/local/worlds/district.network
label="${1:?bracket.sh <label>}"
mkdir -p "$B"
fail() { echo "BRACKET FAIL $label: $*"; exit 1; }
bash "$T2250/quiet.sh" > "$B/bracket-$label-quiet.txt" 2>&1 || fail "another build or the gate runs (bracket-$label-quiet.txt)"
bash "$T2250/power.sh" "$B/bracket-$label-power.txt" > /dev/null || fail "on battery at or below 50 %"
bash "$here/fp.sh" "$B/$label.manifest" > "$B/bracket-$label-fp.txt" || fail "the manifest"
cd "$R"
nix develop --command cargo build --manifest-path "$M" -p sim-server -p district-gen > "$B/bracket-$label-build.txt" 2>&1 \
  || fail "the build (bracket-$label-build.txt)"
nix develop --command cargo run --manifest-path "$M" -q -p district-gen -- "$R/driving-simulator/data/worlds/district.toml" \
  "$PACK" > "$B/bracket-$label-pack.txt" 2>&1 || fail "the pack (bracket-$label-pack.txt)"
if [ ! -f "$B/district.network-F0" ]; then
  [ "$label" = F0 ] || fail "no copy of the pack from F0"
  cp -p "$PACK" "$B/district.network-F0"
fi
cmp -s "$PACK" "$B/district.network-F0" || fail "the pack differs from F0's"
record() {
  shasum -a 256 "$EXE" | cut -d' ' -f1
  grep -aoE 'sim-core/0\.1\.0\+[0-9a-f]{16}' "$EXE" | LC_ALL=C sort -u
  shasum -a 256 "$PACK" | cut -d' ' -f1
}
record > "$B/bracket-$label-before.txt"
[ "$(wc -l < "$B/bracket-$label-before.txt" | tr -d ' ')" = 3 ] || fail "not exactly one build id (bracket-$label-before.txt)"
nix develop --command python3 -B project/reviews/T-2151/baseline/baseline.py capture "$B/drives-$label" \
  > "$B/bracket-$label-capture.txt" 2>&1 || fail "the capture: $(tail -1 "$B/bracket-$label-capture.txt")"
record > "$B/bracket-$label-after.txt"
cmp -s "$B/bracket-$label-before.txt" "$B/bracket-$label-after.txt" || fail "the executable or the pack changed during the capture"
bash "$here/fp.sh" "$B/$label-again.manifest" > /dev/null || fail "the manifest again"
cmp -s "$B/$label.manifest" "$B/$label-again.manifest" || fail "the tree changed during the bracket"
nix develop --command python3 -B project/reviews/T-2151/baseline/added-T-2202/added.py compare "$B/drives-$label" \
  > "$B/bracket-$label-added.txt" 2>&1
echo "added_exit=$?" >> "$B/bracket-$label-added.txt"
echo "BRACKET OK $label tree $(cut -d' ' -f1 "$B/bracket-$label-fp.txt") exe $(sed -n 1p "$B/bracket-$label-before.txt" | cut -c1-16)" \
  "$(sed -n 2p "$B/bracket-$label-before.txt") pack $(sed -n 3p "$B/bracket-$label-before.txt" | cut -c1-16) at $(date -u +%Y-%m-%dT%H:%M:%SZ)"
```

**`$S/compare.py`**: The bar between two captures.

```python
#!/usr/bin/env python3
"""compare.py <capture before> <capture after>: plan §8's bar between two captures of baseline.py.

Every drive of the first capture is in the second with the same lines, byte for byte, except its final line:
'# final_tick=<t> state_hash=<h>' keeps its tick, and its state hash may differ. The drives only the second capture
has must be exactly T-2205's four, and none of them may hold a fault line. Prints one line per difference, then
COMPARE OK or COMPARE FAIL, and exits 0 or 1.
"""
import os
import sys

NEW = {'engine-start', 'engine-refused-in-gear', 'engine-wait-lamp', 'engine-stall-and-start'}


def drives(folder):
    return {name[:-4] for name in os.listdir(folder) if name.endswith('.csv')}


def lines(folder, name):
    with open(os.path.join(folder, name + '.csv'), encoding='utf-8') as f:
        return f.read().split('\n')


def final(line):
    if not line.startswith('# final_tick='):
        return None
    fields = dict(part.split('=', 1) for part in line[2:].split() if '=' in part)
    return fields if set(fields) == {'final_tick', 'state_hash'} else None


def main(before, after):
    bad = []
    old, new = drives(before), drives(after)
    for name in sorted(old - new):
        bad.append(f'{name}: missing after')
    if new - old != NEW:
        bad.append(f'new drives {sorted(new - old)}, expected {sorted(NEW)}')
    same = 0
    for name in sorted(old & new):
        a, b = lines(before, name), lines(after, name)
        ends_a = [i for i, line in enumerate(a) if line.startswith('# final_tick')]
        ends_b = [i for i, line in enumerate(b) if line.startswith('# final_tick')]
        if len(a) != len(b) or len(ends_a) != 1 or ends_a != ends_b:
            bad.append(f'{name}: {len(a)} lines before and {len(b)} after, final lines at {ends_a} and {ends_b}')
            continue
        i = ends_a[0]
        fa, fb = final(a[i]), final(b[i])
        if fa is None or fb is None or fa['final_tick'] != fb['final_tick']:
            bad.append(f'{name}: the final line differs: {a[i]!r} -> {b[i]!r}')
            continue
        moved = [k for k in range(len(a)) if k != i and a[k] != b[k]]
        if moved:
            k = moved[0]
            bad.append(f'{name}: {len(moved)} lines differ, the first at line {k + 1}: {a[k]!r} -> {b[k]!r}')
            continue
        same += 1
    for name in sorted((new - old) & NEW):
        faults = [line for line in lines(after, name) if line.startswith('# fault')]
        if faults:
            bad.append(f'{name}: a new drive with a fault: {faults[0]!r}')
    print(f'{same} of {len(old)} drives the same but for their state hash; {len(new - old)} new')
    for line in bad:
        print('FAIL ' + line)
    print('COMPARE OK' if not bad else 'COMPARE FAIL')
    return 0 if not bad else 1


if __name__ == '__main__':
    if len(sys.argv) != 3:
        raise SystemExit(__doc__)
    sys.exit(main(sys.argv[1], sys.argv[2]))
```

**`$S/manifests.py`**: Every changed file on the lists.

```python
#!/usr/bin/env python3
"""manifests.py <manifest before> <manifest after> <files>: every file of the fingerprint that differs between two
manifests written by fp.sh (changed, added or removed), each marked 'listed' when <files> names it (one path a line,
from driving-simulator/) and 'NOT LISTED' otherwise. Prints MANIFESTS OK, or MANIFESTS FAIL and exits 1.
"""
import sys


def read(path):
    table = {}
    with open(path, encoding='utf-8') as f:
        for line in f:
            line = line.rstrip('\n')
            if line:
                table[line[66:]] = line[:64]
    return table


def main(before, after, files):
    a, b = read(before), read(after)
    with open(files, encoding='utf-8') as f:
        listed = {line.strip() for line in f if line.strip()}
    loose = 0
    for path in sorted(set(a) | set(b)):
        if a.get(path) == b.get(path):
            continue
        what = 'added' if path not in a else 'removed' if path not in b else 'changed'
        mark = 'listed' if path in listed else 'NOT LISTED'
        loose += mark != 'listed'
        print(f'{what} {path} {mark}')
    print('MANIFESTS OK' if loose == 0 else f'MANIFESTS FAIL: {loose} not listed')
    return 0 if loose == 0 else 1


if __name__ == '__main__':
    if len(sys.argv) != 4:
        raise SystemExit(__doc__)
    sys.exit(main(*sys.argv[1:]))
```

**`$S/game.sh`**: One check of the game.

```bash
#!/bin/bash
# game.sh <label> <check> <frames> [run]: one check of the game without a screen, from driving-simulator/. With "run",
# in a fresh run folder under local/checks, and for row_gone with its replay written first by its example. Records the
# game's inputs outside the fingerprint before and after (every .gd, .tscn and .godot file under game/, run.sh, the
# compiler), the command, the machine, the times, the exit code, and the pack against F0's copy. Prints the check's last
# OK or FAIL line, and exits 0 only when that line says OK.
set -u
here=$(cd "$(dirname "$0")" && pwd -P)
R=$(cd "$here/../../../../.." && pwd -P)
B=$R/.git/claude-handover-2026-12-06/sim-extra/T-2205/build
T2250=$R/.git/claude-handover-2026-12-06/sim-extra/T-2250/scripts
label="${1:?game.sh <label> <check> <frames> [run]}"
check="${2:?game.sh <label> <check> <frames> [run]}"
frames="${3:?game.sh <label> <check> <frames> [run]}"
form="${4:-log}"
mkdir -p "$B/game"
out="$B/game/$check-$label.txt"
if ! said=$(bash "$T2250/quiet.sh" 2>&1); then
  printf '%s\n' "$said"
  echo "game.sh: not started: another build or the gate runs"
  exit 3
fi
inputs() {
  (cd "$R/driving-simulator" && find game -type f \( -name '*.gd' -o -name '*.tscn' -o -name '*.godot' \) \
    -not -path 'game/.godot/*' | LC_ALL=C sort | xargs shasum -a 256 && shasum -a 256 run.sh)
  (cd "$R" && nix develop --command rustc -vV 2>/dev/null)
}
inputs > "$B/game/$check-$label-inputs-before.txt"
cd "$R/driving-simulator"
mkdir -p local/checks
t0=$(date +%s)
{
  echo "# check $check, label $label, frames $frames, form $form; machine $(uname -mrs)"
  echo "# started $(date -u +%Y-%m-%dT%H:%M:%SZ); tree $(bash "$here/fp.sh")"
} > "$out"
if [ "$form" = run ]; then
  run=$(mktemp -d "$PWD/local/checks/$check.XXXXXX")
  echo "# run folder $run" >> "$out"
  if [ "$check" = row_gone ]; then
    nix develop "$R" --command cargo run -q --example replay_after_a_fault -- "$run/after_a_fault.replay" >> "$out" 2>&1 \
      || echo "# the example failed" >> "$out"
  fi
  ./run.sh --headless --log-file "$run/$check.log" "res://tests/$check.tscn" --quit-after "$frames" -- --run-dir="$run" \
    >> "$out" 2>&1
  code=$?
else
  ./run.sh --headless --log-file "$B/game/$check-$label.log" "res://tests/$check.tscn" --quit-after "$frames" >> "$out" 2>&1
  code=$?
fi
t1=$(date +%s)
{
  echo "exit=$code"
  echo "# ended $(date -u +%Y-%m-%dT%H:%M:%SZ), wall $((t1 - t0)) s"
  if [ -f "$B/district.network-F0" ] && cmp -s local/worlds/district.network "$B/district.network-F0"; then
    echo "# the pack: the same bytes as F0's"
  else
    echo "# the pack: DIFFERENT from F0's, or no copy of F0's"
  fi
} >> "$out"
inputs > "$B/game/$check-$label-inputs-after.txt"
if cmp -s "$B/game/$check-$label-inputs-before.txt" "$B/game/$check-$label-inputs-after.txt"; then
  echo "# the game's inputs the same before and after" >> "$out"
else
  echo "# the game's inputs CHANGED during the check" >> "$out"
fi
last=$(grep -E '^[A-Z][A-Z_ ]* (OK|FAIL)( |$)' "$out" | tail -1)
echo "exit=$code wall=$((t1 - t0))s ${last:-no OK or FAIL line: out of frames?}"
printf '%s\n' "$last" | grep -qE '^[A-Z][A-Z_ ]* OK( |$)'
```

## 9. What a player sees, and the keys

**Before:** every drive starts with the engine running, and W moves the car once the selector is in D.

**After:**

- Every drive, every new exercise and every restart starts with the ignition off and the engine stopped.
- **Keyboard:** Y switches the ignition on and off, and holding U turns the starter. The sedan fires after 0.8 s.
- **Gamepad:** press the right stick for the ignition, and hold the left stick pressed for the starter.
- **The help** is shown by default (`show_keys` is on). It names every control's inputs from the map, the two new ones among them: "Ignition [Y · Right stick press]" and "Starter (hold) [U · Left stick press]" with the defaults, in T-2265's form.
- **A refused start** writes one line in the message line, in the words of §3.10, and a start clears it.
- **The controls page** lists "Ignition" and "Starter (hold)" under "Gears and engine", and both can be changed.
- **A player who saved controls before**, and gave Y, U or a stick press to another control, keeps that choice. The new control goes without that input, shows "none" for it on the page and in the help, and the log names it. Defaults gives every control its own again.
- **Nothing draws the lamps or the engine's state yet**: that is T-2206. A player who misses the help sees a car that does not move on W, with no message, because pressing the accelerator is not a refusal. §14 raises this.

## 10. What the neighbours meet

| Task | State at 02:54Z | What it meets |
|---|---|---|
| T-2250 | review | Its lines may appear in phase B. Its files are never touched here. |
| T-2222 | todo | May change the sedan's file, `main.gd` and the formats' versions. This task builds after it. |
| T-2236 | todo | Changes the world's code, and so the build id. This task builds after it. |
| T-2264 | review | Changed `main.gd` and `rewind_finish.gd` and added `camera_epoch.gd`. This task adds the start and the seventh value to that check (§3.10). |
| T-2265 | review | Builds the help from every row of the declaration, moves the drive's messages into `texts.csv`, and adds the check `drive_help_bindings`. Its two rows join that help, and its refusals are `texts.csv` words beside the selector's (§3.10). |
| T-2277 | review | Changed the fault list's words: `main.gd`, `texts.csv`, `fault_list.gd`, the checks `district` and `row_gone`, `row_gone`'s example, the game overview, `drive.md`, `checks.md`, and sim-core's `messages.md` and `recording.md`. This task builds after it, and adds the engine's start before `row_gone`'s live move-off (§3.10); its hunks stay out of this diff. |
| T-2276 | in progress | Tells players when the streets and rules are for practice; started at 02:53Z. It may edit the game's texts, code or pages. This task builds after it; its hunks stay out of this diff. |
| T-2262 | review | Holds uncommitted hunks in `main.gd`. They stay out of this diff. |
| T-2252 | review | Holds uncommitted hunks in `rewind_finish.gd`. This task adds two and names them. |
| T-2209 | review | Set snapshot 11 and protocol 13. This task takes the next free numbers. |
| T-2258 | review | Amended the spec. Its drivetrain text is unchanged. |
| T-2259 | todo | After T-2258 and T-2209. Puts the class in the welcome. Whichever of the two lands first takes the next numbers. |
| T-2206 | todo | Draws the lamps and the rev counter from `engine_phase` and `engine_lamps`. Adds the engine's speed and the gear to `DrivetrainState`. Its work log already carries the stall's and the gears' events (`project/work/T-2206.md:9`, item 2). |
| T-2210 | todo | Each of the four vehicles needs a `[drivetrain.starter]`, and the diesels a wait lamp with sourced numbers. A manual vehicle in the game needs the clutch through the bridge before `start_engine` can start it. |
| T-2152 | todo | Binds the ignition and the starter on wheels and pedals, "as bound" (the spec, 627-628). |
| T-2155 | todo | Help under the pointer and each control's key in the panel. It meets the engine's two controls as two more entries of the help. |

D-0164, open, is not needed: nothing here belongs to a country.

## 11. What the builder reads again before the first edit

Every cited line, found again by its text. Other work moves these files: T-2264, T-2265 and T-2277 moved the game's while this plan was written, and T-2276 began at 02:53Z.

**The spec:** 560-657, 900-906, 908-934, 1042-1045, 1122-1125, 1143-1145, 1165-1168 and 1190-1196.

**sim-core:**

- `drivetrain/mod.rs` and `params.rs`, whole;
- `drivetrain/tests.rs` at the lines of §2, and `params_tests.rs`;
- `tests/drivetrain_alone.rs`, its names and its word list;
- `vehicle/mod.rs` 20-30, 238-263 and 443-449;
- `vehicle/params.rs` 55-65, 292-311 and 359-375;
- `vehicle/params_tests.rs` 100-118 and 1026-1045;
- `vehicle/wheel_tests.rs` 580-600;
- `tests/axles.rs` 105-125 and `tests/variants.rs` 40-55;
- `event.rs`;
- `lib.rs` 30-55, 145-170, 295-340, 365-375, 510-535, 635-645 and 765-835;
- `snapshot.rs` 1-40 and 95-205;
- `input.rs` 120-210;
- `tests/input.rs` and `tests/drawn.rs` 100-145.

**sim-protocol:** `lib.rs` 360-400, 515-570, 600-645 and 870-910; `codec.rs` 1-30; `timeline.rs` 85-126.

**sim-server:** `convert.rs`, whole; `scenario.rs` 1-20, 35-45, 130-145 and 175-190; `host.rs` 140-190, 340-375, 415-425 and 478-490; `tests/drivetrain_drives.rs`, whole.

**The bridge:** 1-30, 120-165, 200-280, 300-340, 645-660, 960-1015 and 1180-1260.

**Data:**

- `sedan.toml` 1-30 and 80-95;
- `manual.toml` 1-15 and 65-95;
- `three-axle.toml` 85-100 and 150-185;
- `controls.csv` 1-63;
- `texts.csv` 85-110 and 225-310, and T-2265's additions;
- `modes.csv`;
- `free.toml`.

**The game:**

- `main.gd` 40-70, 160-290, 305-320, 390-470, 510-520, 540-660, 730-770, 880-890, 940-990, 1030-1040, 1075-1100, 1180-1200 and 1270-1280, as read at 02:06Z, and T-2265's help and messages wherever its review leaves them;
- `game/texts.gd` 45-55;
- `game/tests/drive_help_bindings.gd`, whole;
- `game/controls.gd`, whole;
- `game/tests/controls.gd` 35-110, 165-260, 730-830, 970-1135, 1225-1270, 1445-1545, 1655-1835 and 1840-2420, as read at 02:03Z;
- `menu.gd` 30-40, 380-430, 495-525, 640-665, 740-750, 840-860 and 1195-1215;
- `rewind_finish.gd` 20-130, and `git diff` on it, to see T-2252's and T-2264's hunks;
- `camera_epoch.gd`, whole;
- `instruments.tscn`;
- `row_gone.gd`, whole, as T-2277 leaves it;
- `picture_output.gd` 120-135.

**The pages:** every page of §7, at the cited lines.

**Versions and neighbours:** the versions (step 0), and the work logs of T-2222, T-2236, T-2264, T-2265, T-2277 and T-2276, for what each changed in a file of §5.

## 12. What is left out, and why

- **The stall's event, and the gear taken or refused.** They are in the spec's list (905), but no task's text names them. T-2206's work log already carries them (`project/work/T-2206.md:9`, item 2), and the report drafts a comment there.
- **Drawing the lamps, the rev counter and the gear:** T-2206 (AC5).
- **The four vehicles' starters, with sourced numbers:** T-2210 (AC9).
- **Bindings for wheels and pedals:** T-2152. **The help built from the map:** T-2265; **help under the pointer:** T-2155.
- **The clutch through the bridge**, needed only for a manual vehicle in the game: T-2210 or T-2152.
- **A migration of the settings file.** The give-way of §3.10 needs none; `VERSION` stays 1.
- **A setting that starts drives with the engine running.** The spec gives none, and the game's modes "say `off`" (648).
- **An interim word for the engine's state on screen.** That is the owner's call on UX (§14).
- **A battery that runs down, a cold engine, a starter that moves the car in gear, sounds (D-0170).** None is in the spec.
- **An engine lamp lit by a fault.** There is no fault model.

## 13. What the builder does not decide by itself

Each of these is a stop and a question in the report, never a quiet choice.

- **The plan's choices:** any reading of §0, any number of §3.2 and its grade, the keys and buttons, `ADDED_LATER` and the give-way, the rows' titles, part N's inputs, and the wording of the refusals and messages. Changing one is the reviewer's or the owner's word.
- **The locks.** The brief's "the vehicle moving, the preheat" is not built (§0, reading 9).
- **The version numbers:** the next free ones, read at step 0. A clash at the build is reported.
- **T-2265's form.** The two rows' help entries come from T-2265's help. If its help cannot give them, if they do not fit (§3.10), or if T-2265 is not in review or done, the builder stops and reports.
- **Files outside §5.** Any change to one, except a test the compiler names, which the report then lists.
- **Weaker tests.** A test or check loosened, a drive recorded again, a tolerance widened, or a check's step removed.
- **Frame caps.** A cap is raised only to about twice what the check used, and the change is named. Anything else is a stop.
- **Page budgets.** A page over 20,000 counted characters: shorten this task's own new sentences, never another's, or report it.
- **A neighbour's lines.** A phase B line nothing explains, or a neighbour's change to a file of §5 after step 0.
- **Rules about git and the registry.** Never commit, stash or approve, and never run `git add` beyond `git add -N` on the new files, each named.
- **Tools the builder must not run:** track build, track verify, the push gate, cargo clean, track review.
- **Never delete** under `target/` or `local/`. In `$B`, an earlier copy is renamed, never removed.
- **Never write** a secret, a home path, a host name or an address into a tracked file or a script.
- **Never file** a task.
- **The report** is the builder's last message, with a draft handoff in three parts.

## 14. For the coordinator, in one place

**Risks.**

- **Shared files.** `rewind_finish.gd` holds T-2252's and T-2264's uncommitted work; `main.gd` T-2262's, T-2264's, T-2265's and T-2277's; `texts.csv` T-2265's and T-2277's; `game/tests/controls.gd` T-2265's; `row_gone.gd` T-2277's; the game overview, `drive.md` and `checks.md` T-2265's and T-2277's among others; sim-core's `messages.md` T-2277's. This task's hunks are told apart by the diff against `$B/before/`.
- **T-2265's help may change in its review.** §3.10 takes its form as read at 02:06Z, the form T-2265 handed off at 02:19Z. The builder adapts parts C and N to the form its review leaves, and §3.10 says what must hold. If the help no longer fits at 960 by 540 with the two entries, the builder stops and reports (§3.10).
- **The controls check is long and order-sensitive.** `NEW_BUTTONS`, F1 and part H are each planned so that every button is free in its turn, and T-2265 is editing the same check. A miss shows as a refused take.
- **The give-way** (reading 14) is this plan's answer to the review's upgrade case. The owner may want another: a migration that moves the old choice, or a message on the page.
- **Budgets.** The game overview had 219 counted characters left at 02:50Z, and the rules overview 62 and the vehicle overview 696 at 01:40Z. This task's edits to the first two keep their lengths.
- **Frame caps.** `drive_off` now takes about 50 more frames, so the caps are measured again.
- **Phase B** may show lines from T-2250, T-2222 and T-2236, each to be explained.
- **The `.gd.uid`** appears only after the import, and it needs `git add -N`.
- **The engine lamp's reading** (reading 2) is this plan's.
- **Sleep.** The machine sleeping stops the build.
- **Old replays** in `local/` are refused by the new build id, as rule 5 says.
- **An accidental press of the right stick** stops the engine. The button choice keeps this rarer than the other way round.

**Questions for the owner, not built:**

- **The indication before T-2206.** Between this task and T-2206, the game shows no lamp and no engine state. The owner asked for "some indication" on 2026-12-06. The plan's recommendation: build T-2206 next. The other way is an interim word on the switches line, the owner's call on UX.
- **The stall's and the gears' events** have no task text. Fold them into T-2206's text, or file a task, when the owner says so.
- **The give-way** for files saved before (reading 14), or another rule.
- **`project/module-sizes.yaml`** is stale (§2).

**Size.** The registry says m. It is l: four crates, the game, four drives, two test files, a game check, part N and 14 pages. D-0171 gives the game about half of the week's usage. If the owner wants two tasks, here are their texts. Filing waits for the owner.

- **"The engine is started with a key in the simulation"**
  - Scope: the starter's table, the state, the locks, the lamps, the events, the restore check, the protocol, the four drives with their test, and the baseline compare.
  - The bridge gets only the event texts the compiler asks for.
  - The game is unchanged: its drives still start with the engine running.
  - Done when the drives' test and the unit tests pass, the compare holds, and the simulation's pages say so.
- **"The game starts every drive with the engine off, with its keys"**
  - Scope: the bridge's starter and getters, `Off` at start, Y and U and the stick presses, the give-way, the two help entries, the refusal messages, `start_engine` in the checks, part N and the new check.
  - Depends on the first.
  - Done when every check passes, and the game's pages say so.

## 15. Changes since round 1

Round 1 was Codex's review of plan 1, verdict revise. Each point is met as the first section says. By section:

- **§0:** readings 12 to 14 are new: the count ends when the engine fires, a wait factor adds whole ticks, and the new controls give way.
- **§2:** every line read again at 2026-12-13, after T-2250's build, T-2258's amendment, and T-2262's, T-2264's and T-2265's changes; T-2277's, handed off at 02:52Z, moved some since, and the pages and `row_gone.gd` were read again after it.
- **§3.2:** the factor's refusal and the tick rule; both readers of a vehicle file, with a missing and a wrong table.
- **§3.3 and §3.4:** a test setter; one countdown rule; the firing clears the count; the governed idle of about 762 rpm, not 800.
- **§3.6:** the start checked as a whole, so exactly the states a tick leaves are accepted.
- **§3.7 and §3.8:** what raises no event; the earlier versions refused by test.
- **§3.9:** `refusal_word(why)` on the owned event; the menu's reader.
- **§3.10:** the give-way in `controls.gd`; the help entries from T-2265's help, and the refusals as `texts.csv` words; part N; `camera_epoch.gd` and `row_gone.gd`; the new check's helpers and its fresh replay.
- **§4:** sim-core built and tested alone before the server; the named and searched restore tests; the snapshot through `from_snapshot` and `restore`; more faults put in on purpose.
- **§5 to §7:** the game overview, `camera_epoch.gd` and `row_gone.gd` added; the vehicle overview's and the drivetrain page's wording; the counts taken again at step 7.
- **§8:** every script in full, tried on a fake tree.
- **§10 to §14:** T-2264, T-2265, T-2277 and T-2276 among the neighbours; the give-way among the owner's questions; size l.

## Appendix: the files read, with their sha256

The first 16 hex digits of each file's sha256, taken at 2026-12-13 02:52Z. A file only searched with `grep` is not listed.

- **Changed since plan 1's appendix** (2026-12-12 23:53Z): `project/tasks/T-2250.md`, `docs/driving-simulator/sim-core/messages.md` and `recording.md`, `docs/driving-simulator/sim-game/README.md`, `controls.md`, `drive.md` and `checks.md`, `driving-simulator/run.sh`, `data/text/texts.csv`, `game/main.gd`, `game/tests/controls.gd`, `game/tests/rewind_finish.gd`, `game/tests/row_gone.gd`, `game/tests/district.gd` and `game/tests/drawing.gd`. They are T-2250's handoff and T-2262's, T-2264's, T-2265's and T-2277's changes, and were read again. They were hashed after T-2277's last edit (02:47Z).
- **Unchanged:** every other file of plan 1's list, the spec among them (`36b3dd228f97aa3b`).
- **The tree's fingerprint at 02:51Z:** `f8693c6014463725a451704b4bdd9d676bec4f192861d5bb1efbde662858d59e` (170 files). It differs from 01:55Z's (`6ae12490…e833e4`) only in `data/text/texts.csv` and `crates/sim-server/examples/replay_after_a_fault.rs`.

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
f98279da7f749005 project/tasks/T-2250.md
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
dadda6cad92e3156 docs/driving-simulator/sim-core/messages.md
e8bdf90192d77041 docs/driving-simulator/sim-core/recording.md
930fafde43c01c49 docs/driving-simulator/sim-game/README.md
f1f34435936a7f82 docs/driving-simulator/sim-game/controls.md
939f6ad59bb729da docs/driving-simulator/sim-game/settings.md
b5964a06b9166f31 docs/driving-simulator/sim-game/menu.md
34db7e1265875682 docs/driving-simulator/sim-game/drive.md
1ceb5f6735f82830 docs/driving-simulator/sim-game/checks.md
f8c6480640335cc6 docs/driving-simulator/sim-rules/README.md
7f22803eb2a68b35 docs/driving-simulator/sim-rules/faults.md
704ef2a7acc5c899 docs/driving-simulator/sim-traffic/messages.md
62498e80b0777bc7 driving-simulator/README.md
ebfb3de7fd235d0c driving-simulator/run.sh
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
69945b07328685a7 driving-simulator/data/text/texts.csv
c955e1c75c8d6ba5 driving-simulator/data/modes/modes.csv
7c3c1973c1d1249d driving-simulator/game/main.gd
6ce9b893c0a7bb00 driving-simulator/game/instruments.gd
534a6a315070a5cb driving-simulator/game/controls.gd
d954464edfcfbf30 driving-simulator/game/modes.gd
c01890caaa1d3b14 driving-simulator/game/project.godot
dfd37d2c3083fef1 driving-simulator/game/tests/controls.gd
e4bfcadd9f947ccc driving-simulator/game/tests/controls.tscn
9e61d33521281540 driving-simulator/game/tests/menu.gd
8d39fb627f681648 driving-simulator/game/tests/settings.gd
34436f06b14a4d43 driving-simulator/game/tests/exercise.gd
8d75a6f22eff905f driving-simulator/game/tests/exercise_change.gd
ea098293c46d5eb5 driving-simulator/game/tests/rewind_finish.gd
f906bdd70b08bbb6 driving-simulator/game/tests/instruments.gd
91a7f921c3565177 driving-simulator/game/tests/instruments.tscn
04f2b5c75d08f490 driving-simulator/game/tests/instruments.gd.uid
ae326954f2b49a50 driving-simulator/game/tests/smoke.gd
f80ab749ab80964e driving-simulator/game/tests/traffic.gd
555333d02b2c39cf driving-simulator/game/tests/vehicle_model.gd
c0d3e270514854a6 driving-simulator/game/tests/row_gone.gd
9b2cb095e90f9418 driving-simulator/game/tests/district.gd
1d111c229a078a76 driving-simulator/game/tests/drawing.gd
13f5ed39ed24a2aa driving-simulator/game/tests/stop_sign.gd
c8c7414621446f94 driving-simulator/game/tests/wheels.gd
674de4db7e5a3d03 .git/claude-handover-2026-12-06/sim-extra/T-2205/plan-1.md
895e4089a4fa1095 project/reviews/T-2205/plan-1.answer.json
13f9443a12e158c1 .git/claude-handover-2026-12-06/sim-extra/T-2250/scripts/runc.sh
19ec28163d2ab015 .git/claude-handover-2026-12-06/sim-extra/T-2250/build/manifest-F2-end-19ec28163d2ab015.txt
a808d2ee50305a4e project/work/T-2206.md
f7ee6dc9622fad80 project/work/T-2250.md
47494079824646e2 project/tasks/T-2262.md
b42665b7daae1afc project/work/T-2262.md
3b3e8effd0ef3863 driving-simulator/crates/sim-core/tests/drawn.rs
280163c7a42efb26 driving-simulator/game/settings.gd
5a62a373fef7d423 driving-simulator/game/tests/picture_output.gd
b3fe808822b33529 driving-simulator/game/tests/camera_epoch.gd
5a6fd6bd31a79c50 project/tasks/T-2264.md
66450f2e21ec5f06 project/work/T-2264.md
fb52060d47e7e606 project/tasks/T-2265.md
16bcb0e2f4b419b4 project/work/T-2265.md
fc91043e0f7fed4d driving-simulator/game/tests/drive_help_bindings.gd
6e2c5e001fcef16a driving-simulator/game/texts.gd
0b7253e6a9e814cf driving-simulator/crates/sim-server/examples/replay_after_a_fault.rs
a815d1d8ce35add1 project/tasks/T-2277.md
e83d3d961e68242a project/work/T-2277.md
```
