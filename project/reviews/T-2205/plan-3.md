# Plan: T-2205, the engine is started with a key (plan 3)

## What changed from plan 2

Plan 2's review (Codex gpt-6.3-astra at max, verdict revise, confidence high) is `project/reviews/T-2205/plan-2.answer.json`. One line per point. Every file:line below was read again on 2026-12-13 between 03:43Z and 04:40Z.

**Disagreements**

1. **The start is bounded by its attempt's ticks: met.** §3.6 adds `check_steps`, called by `State::check` after `judge.check` (`crates/sim-core/src/lib.rs:170`) with `tick − started_at.saturating_sub(1)`, since a reset's input is applied in the reset's own tick (`lib.rs:363-373`); the off-start sedan with `turned` 47 after one tick is refused, after creation and after a late reset with reset, ignition and starter together, through `from_snapshot` and `restore`, and a failed `restore` leaves the simulation as it was (§4 step 3).
2. **The clutch lock's slot rule: met.** §3.6 adds the row "turning under the clutch lock: `taken` equals `asked`, or `Neutral` is taken with `Reverse` asked" (`drivetrain/mod.rs:221-238`); the search now runs at 0, 2 and −2 m/s and is split into a soundness search over five tables and an exact grid on the automatics only, with the gearbox rules as named cases (§4 step 3).
3. **Part N: met.** The lights take M (K is Save replay's, `data/settings/controls.csv:55`); N1 starts from the null main part K leaves (`game/tests/controls.gd:1827`); the `before` test's mutation target is `look_left_mirror` given the starter's left stick; after U is freed, the Y and right-stick give-ways are still reported; the unchanged controls check runs at F0 (§3.10, step 0 item 13).
4. **One tick conversion: met.** `ticks(s)` is round(s × 60), 60 being `(1.0 / DT).round()`, in validation, simulation, pages and tests (§3.4); `ticks(0.125)` is 8, and 0.125 s with a factor of 1.04 is refused at 8 ticks both ways (§4 step 2).
5. **Evidence that cannot pass on a failure: met.** `game.sh` needs the example's success, exit 0, the scene's own `<NAME> OK` line and no `<NAME> FAIL`, and the same inputs and pack before and after; `bracket.sh` captures each try into a new folder and passes only when `added.py` runs through with exactly the expected report; both were run on fake trees (§8).

**Missing**

1. **Restore regressions: met.** Step 3 names creation, a late reset with reset, ignition and starter in one tick, the clutch-locked pending first gear (refused) and the pending reverse while rolling (accepted); the seeded walk stays and prints its seed.
2. **The controls check at F0: met.** Step 0 item 13 runs it unchanged, before part N exists; step 1's red run only shows N red.
3. **The check list: met.** Step 6 adds `practice_profile_text` (run folder, 600) and the drawing check again with `-- --fps=120`; step 0 takes the inventory from `game/tests/*.tscn`: 23 scenes and 20 without a screen today, 24 and 21 after.
4. **The pages: met.** §7 qualifies the reset (the game's own drives; a replay recorded elsewhere keeps its configuration after a take-over), says the help shows the inputs a newcomer keeps or "none", extends the sedan's header, and gives today's sizes.
5. **Fresh captures, an expected report: met.** One folder per try, `drives-<label>-<n>`; F0's report must be T-2250's eleven lines, and a later bracket's F0's plus the four new drives (§8).
6. **No migration: unchanged** (plan 2, §3.8); step 8 reads `project/work/T-2206.md` again before drafting the comment that hands on the stall's and gears' events.

**Risks**

1. **Neighbours: re-checked at 04:30Z.** T-2276 and T-2307 are in review (handed off at 03:33Z and 04:24Z); T-2321, planned to build after T-2307, changes the traffic; the build waits for T-2321 too, and F0's report is checked line by line (§10, step 0 items 2 and 10).
2. **Overlapping replay samples: met.** Part I keeps the engine running, then off, 40 ticks each; part J needs ticks seen live and replayed for turning, running and off after running, the ignition compared too (§3.10).
3. **Both readers, whole refusals: met.** The menu's `vehicle_files` and the bridge's `start` are checked against the whole refusal of the absent table and of the "slow" variant's `clutch` lock (§3.10).
4. **No claim for every table: met.** A new refusal keeps a manual's starter below its stall speed, so every manual fires at its stall speed; the rise to idle is claimed for the test vehicle only (§3.2, §3.4, §7).
5. **The help at both sizes: met.** Part C checks the defaults, a long ignition entry and a displaced starter at 1280×720 and 960×540 by T-2265's fit rule (§3.10).
6. **Tight overviews: met.** The rules overview's line keeps its length, the vehicle overview stays within its 696, and step 7 recounts with the command, machine and date (§7).

**Verified entries that did not hold, and the review's notes**

- The appendix is hashed again at 04:39Z: 184 files, 13 changed since plan 2's appendix, 17 new; the facts below are as read now.
- `0.8 × 60` and `0.8 / DT` are both exactly 48.0 in f32: plan 2's "47.999998" is gone (§3.4).
- An old snapshot may fail its format's version before its build id: §3.8 no longer promises the build's message.
- Not from the review: `crates/sim-core/tests/drivetrain_alone.rs:60` says the drivetrain needs only `min`, `max`, `clamp` and `abs`; plan 2's `ticks` already used `round`, so the comment gains it (§5).

## How to read plan 3

Plan 3 is plan 2 (`project/reviews/T-2205/plan-2.md`, byte for byte the handover copy, sha256 `aaa8b5f7ed37c4d0`) with the changes below. A section not named here is unchanged from plan 2. A changed section is given whole, or as the exact edit. The header (level key; the planner Claude Opus 5.5 at max in Fable's place; the builder Codex gpt-6.3-astra at max; a Claude model reviews the change, its cross-review deferred by the owner; nobody approves or commits), the paths and the names `$R`, `$B`, `$S` are plan 2's. This plan, like plan 2, was made by reading only: no build, no game run. The page sizes and fingerprints were measured; the scripts of §8 were run on fake trees in a scratch folder.

## The facts that changed since plan 2

- **Fingerprints** (the command of `project/reviews/T-2151/baseline/README.md:16`, in `driving-simulator/`, 170 files each):
  - 03:43Z: `d56232bdaeccfd5f0ba3cbcd929bf986900314d734627ae0c2aeb611875428e5`. Against plan 2's last (`f8693c60…`, 02:51Z and 02:53Z) only `crates/sim-core/tests/texts.rs`, `data/rules/countries/generic-right.toml` and `data/text/texts.csv` differ: T-2276's. The profile's `version` is still 1 (`generic-right.toml:15`), which the file says changes with any value.
  - 04:07Z and again 04:32Z: `96495454a5e2e999c708aa6fa90d560e8d35819766166d0f31b512cf553b2ed5`. Against 03:43Z's, `crates/road-network/src/lib.rs`, `locate.rs` and `tests.rs` and `crates/sim-core/src/route.rs`, `street.rs` and `street_tests.rs` differ: T-2307's.
- **The versions and counts** at 04:32Z: snapshot 11 (`snapshot.rs:19`) and protocol 13 (`codec.rs:19`), 38 drives, 23 check scenes, as plan 2's step 0 expects.
- **Neighbours** (the registry at 04:30Z):
  - T-2276 handed off at 03:33Z (`project/work/T-2276.md`): `main.gd`, `texts.csv`, the rules profile, the check `practice_profile_text`, `texts.rs`, and the pages README, `menu.md`, `drive.md`, `checks.md` and `system-model.md`.
  - T-2307, "A second model has checked the last fixes to slices two and three", handed off at 04:24Z (review). Its files: `game/main.gd` (03:57Z, R1: the overhead map's target), `game/tests/rewind_finish.gd` (03:53Z, case F), road-network's `lib.rs`, `locate.rs` and `tests.rs`, sim-core's `street.rs`, `street_tests.rs` and `route.rs`, and the pages `sim-world/README.md`, `drive.md` and `checks.md` (04:07Z). Its handoff: "All 38 recorded drives keep their paths, faults, finishes and final ticks; only the state hash changes, with the build id." Plan 2's lines in `rewind_finish.gd` (24, 80, 89, 92, 106, 118, 119, 122) still hold.
  - T-2321, "Keep an unchanged speed limit from triggering braking during a lane change", in progress since 04:08Z, size m: its plan 5 has the verdict build, and its builder starts "after T-2307's build" (`project/work/T-2321.md`). It edits `crates/sim-core/src/traffic.rs` and `traffic_tests.rs` and three sim-traffic pages (`.git/claude-handover-2026-12-06/sim-extra/T-2321/plan-5.md:62`), so sim-core's build id changes and traffic drives may move; no simulator file had changed since 04:08Z at 04:34Z. T-2107 and T-2179 are in progress but still planning (`project/work/T-2107.md`, 03:05Z: plan 6 under D-0188 next).
  - T-2296, in review, changed the checks `instruments.gd` and `exercise.gd`, which this task does not edit. Its handoff: "The first run of the old main-beam check hit the known replay timeout (961 frames) and passed on retry; that intermittent handbrake failure is T-2325's." (T-2325 todo.)
  - T-2222, T-2236, T-2206 and T-2259 are todo; T-2250, T-2252, T-2262, T-2264, T-2265, T-2277, T-2258 and T-2209 in review.
- **`game/main.gd`**, 1,477 lines, unchanged since 03:57Z (read at 04:05Z and 04:25Z): `PRESS_ACTIONS` 48-51; the autopilot's doc 63-64 and `var autopilot` 65; `start_exercise` 224, which calls `_name_keys()` at 289; `_physics_process` 316 with the one `send_input` at 322 (six values); `_on_event` 407, "SelectorRefused" 413-414; `_unhandled_input` 436; `drive.saved` 477, `drive.playing` 481; `_restart` 525, `sim.reset()` 527; `_say` 597; `_read_controls` 608-629, its dictionary 627-629; `_name_keys` 654 (`input_text` or `key_text` at 670-671); `_fit_help` 705; `_build_hud` 792; `_name_keys` after a change of the controls 1042 and of the language 1058; `drive_off` 1113-1118; the screenshot run's `right_stick` for `look_right_shoulder` 1164; `await drive_off()` 1268 and 1276.
- **`data/text/texts.csv`**, 345 lines: `drive.control` 91, `drive.saved` 109, `drive.playing` 110, `drive.selector_refused` 113, `settings.controls.none` 246, `settings.controls.held` 250, `control.group.gears` 255, `control.selector_down` 269, `control.look_stick_left` 281, `control.button.left_stick` 315 and `control.button.right_stick` 316.
- **The checks.** 23 scenes under `game/tests/`, 20 without a screen (`docs/driving-simulator/sim-game/README.md:139`). T-2276's `practice_profile_text` is "run folder, 600" (`checks.md:94`): it refuses a run folder that is not fresh, directly under `local/checks` and not a link, makes `files/` in it, and sets the window to 960 by 540 (`practice_profile_text.gd:2-3`, `18-24`). The drawing check runs "once at 30 frames a second and again with `-- --fps=120`" (`checks.md:79`; 30 is its default, `drawing.gd:26-29`). The table's rows are at 78-97 at 04:09Z, `drive_help_bindings.tscn` the last ("log, 600"). Every scene but `picture_output` prints `<NAME> OK` or `<NAME> FAIL`, its file name in capitals with spaces for underscores; `checks.md:61-63` makes the OK line the evidence, since a scene cut by `--quit-after` exits 0.
- **The controls check** (`game/tests/controls.gd`, read at 04:10Z): `PARTS := 13` (52), `NEW_STICKS` (100), `NEW_BUTTONS` (102-104), `_ready` (169-250) runs A to J, L, K, M. Part K (1762-1830) frees the main, sets `_main = null` (1827) and erases `probe_clutch` (1828). Part M (1834) reads only the player's own files. `_takes` (1913), `_took` (1923: the map holds only the input taken of its kind, and the store and the file its name), `_refuses` (1942), `_reset` (1969), `_row_text` (2039), `_inputs` (2115), `_map` (2161), `_file_bindings` (2181), `_rest` (2346, no use of `_main`), `_ends` (2365, against `_map_start`, taken at 522).
- **`game/tests/drive_help_bindings.gd`**: its fit loop (39-50) asks, at 1280×720 and 960×540, that the help lie inside the window, end exactly 24 px left of the instruments, and begin below the instruction line; it checks fit only with its `long_look` binding (25).
- **Pages** at 04:08Z (`pagesize.ts`, budget 20,000): the game overview 19,767 (233 left), `drive.md` 12,726, `checks.md` 16,068; every other page of §7 as plan 2's §2 gives it.
- **The spec** is unchanged (`36b3dd228f97aa3b`); its restore rule, verbatim (1143-1145): "A restored snapshot is checked against its own description … An edited file cannot put the simulation where its own code never goes."

## 0. Is the task still worth doing as written

Unchanged from plan 2, §0, except reading 13, replaced, and four new readings. §13 lists them again.

13. **A tick count is round(seconds × 60), at least 1, a half tick rounding up.** 60 is `(1.0 / DT).round()`, since the drivetrain may name `DT` and not the ticks a second. A wait factor applies before the one rounding. A factor that gives no more ticks is refused: the spec's "longer by the file's factor" (643-644) means a longer start.
15. **The age bound on a manual lets the engine stall in any tick that begins with it running.** The real engine stalls only under a gear with the clutch let in, so after a stall the bound may accept a state a few ticks early. It never refuses a state the ticks reach. On the automatics it is exact.
16. **A manual's starter turns below the engine's stall speed.** A starter cranks well below where an engine can run, and the rule makes every manual fire at its stall speed, so no table cranks above idle.
17. **Turning under the clutch lock, the lever's slot is taken.** The pedal is past the bite's end in that tick, so the asked slot is taken, unless it is reverse while the car rolls (`drivetrain/mod.rs:221-238`).
18. **A replay recorded elsewhere keeps its configuration, also after a take-over.** `same_setup` (`crates/sim-server/src/host.rs:344-372`) compares no drivetrain value, so its reset starts the engine as that configuration says. The game's own drives and their resets start with it off.

## 3. The design

### 3.2 The `[drivetrain.starter]` table: changes

- **A new refusal**, after `speed_rpm`'s range row, in the shape of `Engine::check` (`drivetrain/params.rs:170`): `speed_rpm` at or above the engine's `stall_rpm`, refused with `drivetrain.starter.speed_rpm must be below drivetrain.engine.stall_rpm, found {v} against {stall}`. `check_starter` runs after the scheme's checks, so the engine table is there and checked.
- **The factor rule's examples** replace plan 2's: 0.125 s is 8 ticks (7.5 rounds up), and with a factor of 1.04, 0.13 s, still 8: refused, "found 8 ticks for both". 0.1 s is 6 ticks, and with 1.25, 0.125 s, 8: accepted. 0.01 s with 1.2 or 2.0 stays 1 tick: refused.
- **The sedan's header** (`data/vehicles/sedan.toml:5-26`, the review's entry 17; "Each value's grade is beside it", 8):
  - the D definition (7-8), "D = a design choice: the drawing, the car as the game drew every car before a file gave its drawing", gains "; the starter's lock, the spec's for an automatic";
  - the Date passage (23-26) ends "…the drawing, the file's last tables, 2026-12-11; the starter, `<the build's date>` (T-2205).";
  - the table, after `reverse_max_speed_kmh` (88) and before `[brakes]` (90):

    ```toml
    [drivetrain.starter]
    lock = "park_or_neutral"          # D: the spec's lock for an automatic, the selector in P or N
    time_s = 0.8                      # C: an estimate, checked by no test: a warm petrol engine fires in under a second
    ```
- **Both readers, whole refusals.** The menu's `vehicle_files` (`crates/godot-bridge/src/lib.rs:977-1013`) sets `VehicleParams::from_toml`'s error (991) as it is. `start` returns `start_server`'s error unchanged (1025-1035), which is the file's path, ": " and that error (1193-1194). So `no-starter.toml`'s is exactly `drivetrain.starter must be given, found none`, and `bad-variant.toml`'s exactly `variant slow: drivetrain.starter.lock must be park_or_neutral with the scheme automatic_v0, found clutch` (`vehicle/params.rs:373` adds the variant's key). The tests compare whole messages.

### 3.4 A tick of the drivetrain: changes

- **`ticks`** replaces plan 2's:

  ```rust
  /// Seconds as whole ticks, at least one: the seconds times 60, the ticks in a second, rounded once, a half tick up.
  /// `1.0 / DT` is 59.999996 in f32, so it is rounded to 60 first: dividing by DT would make 0.125 s 7 ticks, not 8.
  fn ticks(seconds: f32) -> u16 {
      (seconds * (1.0 / DT).round()).round().max(1.0) as u16
  }
  ```

  `starter_ticks` and `wait_ticks` call it as plan 2 says, so the factor still applies before the one rounding. `round` is exact on every machine; the word check allows it.
- **The firing speed.** `self.engine_speed = speed.max(stall);` becomes `self.engine_speed = stall;`, with the comment "a manual's starter turns below its stall speed (§3.2), so it fires at that speed; an automatic's engine has none".
- **"These are exact"** reads: "`0.8 × 60` is 48.0 in f32, and `1.0 × 3.0` is 3.0."
- **The manual's firing** paragraph keeps its numbers for the test vehicle and adds: "Not every accepted table rises: an engine whose governor cannot hold its stall speed against its holding torque stalls again in the next tick. The pages claim the rise for the test vehicle only."

### 3.6 The check of a restored state (replaces plan 2's §3.6)

**Today's rules come first, unchanged**, so a state they refuse is still refused in their words.

**In the lever arm**, the engine's speed is checked by its state:

- `Running`: today's range test and words.
- `Stopped`: today's "the stopped engine turns at {speed} rad/s".
- `Turning`: exactly `starter.speed_rpm.unwrap_or(0.0) * RPM`, else "the engine turns at {speed} rad/s on the starter, not at the starter's {turning}". A table without a starter is refused first, by the `let … else` below.

**The other two rules of today:** the held clutch's rule reads `self.engine != EngineState::Running`, and "the engine runs with the ignition off" reads `self.engine == EngineState::Running && !self.ignition`. The automatic arm's "gives it no speed" already refuses any speed on the starter.

**Then the start's shape**, in `Drivetrain::check`. `w` is `wait_ticks(params)`. Each row's condition must hold:

| State | Must hold | Refusal |
|---|---|---|
| every state | the ignition on, or `preheat` 0 | "the wait lamp has {p} ticks left with the ignition off" |
| `Running` | `preheat` 0 | "the running engine has {p} ticks of the wait lamp left" |
| `Stopped`, ignition on | `preheat` at most w | "the wait lamp has {p} ticks left, and at most {w} can be" |
| `Stopped`, ignition on, starter held, a lock the gearbox can show (`park_or_neutral`, `neutral`) | the lock not met | "the starter is held with the ignition on and the lock met, and the engine does not turn" |
| `Turning` | the table has a starter | "the engine turns on a starter the table does not have" (a `let … else`, never an `expect`: the bytes are untrusted) |
| `Turning` | the ignition on and `starter_held` set | "the starter turns the engine with the ignition off or the starter let go" |
| `Turning` | `gearbox_meets(starter.lock)` | "the engine turns on the starter with the vehicle's lock not met" |
| `Turning`, lock `clutch` (new) | the lever's `taken` equals its `asked`, or `taken` is `Neutral` with `asked` `Reverse` | "the engine turns on the starter with the clutch down, and the lever asks {asked:?} with {taken:?} taken" |
| `Turning`, `wait_lit` | w at least 1 | "the engine turns longer for a wait lamp the vehicle does not have" |
| `Turning` | `turned` from 1 to `starter_ticks(starter, wait_lit) - 1` | "the starter has turned the engine for {turned} ticks, not 1 to {last}" |
| `Turning`, not `wait_lit` | `preheat` 0 | "a start begun with the wait lamp out has {p} of its ticks left" |
| `Turning`, `wait_lit`, `preheat` above 0 | `preheat + turned - 1` at most w | "a start begun with the wait lamp lit has {p} of its ticks left after {turned}, more than its {w}" |
| `Turning`, `wait_lit`, `preheat` 0 | `turned` at least 2 | "a start begun with the wait lamp lit found it out in its first tick" |

**Why the new row** (reading 17, the review's disagreement 2). A tick that leaves the engine turning under the clutch lock had the pedal at or past `bite_range[1]` (`refusal`, plan 2 §3.4). The gearbox's step reads the same input first, so `open` held (`mod.rs:230`). Then the asked slot is taken, unless it is `Reverse` while the car rolls; that case takes `Neutral` (`mod.rs:221-238`). The drivetrain keeps no speed, so `Neutral` with `Reverse` asked is accepted at any speed: a car rolling as the tick began may stand after it. The `neutral` lock needs no such row: its lock row already asks for `Neutral` taken, and with the clutch up any asked slot that does not fit leaves it so.

**Why the three last rows, why the stopped row with the starter held, the turn's bounds and the words:** unchanged from plan 2, §3.6 (898-913). Plan 2's "every state a tick leaves is accepted" (881) now holds for the shape and the age together, not the shape alone.

**Then the start's age** (the review's disagreement 1). The shape cannot tell a turn of 47 ticks from one of 1. The drivetrain was made as its attempt began: at tick 0, or in a reset's own tick, which also stepped it. `step` takes `now = tick + 1`, and on a reset makes the vehicle's drivetrain anew, starts the judge's attempt at `now`, and then applies the tick's input (`lib.rs:363-373`, `judge.rs:214`). So it has stepped `tick − started_at.saturating_sub(1)` times. `State::check` (`lib.rs:149-`), right after `self.judge.check(&self.config.exercise, self.tick)?;` (170), which refuses a start after the tick:

```rust
// The drivetrain was made as its attempt began: at tick 0, or in a reset's own tick, which also stepped it.
let steps = self.tick.saturating_sub(self.judge.view().started_at.saturating_sub(1));
self.vehicle.check_steps(&self.config.vehicle, steps)?;
```

`vehicle/mod.rs`, beside `check` (135):

```rust
/// Refuses a drivetrain whose start needs more ticks than its attempt's `steps` (the drivetrain's `check_steps`).
pub fn check_steps(&self, params: &VehicleParams, steps: u64) -> Result<(), String> {
    self.drivetrain.check_steps(&params.drivetrain, params.engine_at_start.unwrap_or_default(), steps)
}
```

`drivetrain/mod.rs`, beside `check`:

```rust
/// Refuses a start that needs more ticks than the `steps` its attempt has run. Called after `check`.
pub fn check_steps(&self, params: &DrivetrainParams, at_start: EngineAtStart, steps: u64) -> Result<(), String> {
    let least = self.least_steps(params, at_start);
    if steps < least {
        return Err(format!("the start needs {least} ticks of its attempt, and {steps} have run"));
    }
    Ok(())
}

/// The fewest ticks from the attempt's start that leave this ignition, engine, wait count and held starter. A
/// manual is taken to stall in any tick that begins with it running, which no real engine does sooner.
fn least_steps(&self, params: &DrivetrainParams, at_start: EngineAtStart) -> u64 {
    let Some(starter) = params.starter.as_ref() else {
        return 0;
    };
    let w = u64::from(wait_ticks(params));
    let unlit = u64::from(starter_ticks(starter, false));
    let lit = u64::from(starter_ticks(starter, true));
    let off = at_start == EngineAtStart::Off;
    // The ignition on with a full count: tick 1 from an off start; from a running one, off in 1 and on in 2.
    let on = if off { 1 } else { 2 };
    // A stopped engine with the ignition on and no count left.
    let out = match (off, params.has_engine()) {
        (true, _) if w == 0 => 1,
        (true, true) => (w + 1).min(lit + 1),
        (true, false) => w + 1,
        (false, true) => 1,
        (false, false) => w + 2,
    };
    // The engine fired from an off start: at once, with the lamp lit, or after the lamp went out.
    let fired = if w == 0 { unlit } else { lit.min(w + unlit) };
    let p = u64::from(self.preheat);
    let held = u64::from(self.starter_held);
    match (self.ignition, self.engine) {
        (false, _) => if off { held } else { 1 },
        (true, EngineState::Running) => if off { fired + 1 - held } else { held },
        (true, EngineState::Turning { turned, wait_lit: true }) if p == 0 => {
            (w + on).max(u64::from(turned) + on - 1)
        }
        (true, EngineState::Turning { turned, wait_lit: false }) => u64::from(turned).saturating_sub(1) + out,
        (true, _) if p > 0 => (w + on).saturating_sub(p),
        (true, _) => out,
    }
}
```

| State | Fewest ticks | How the ticks reach it |
|---|---|---|
| ignition off | from an off start, 1 with the starter held, else 0; from a running start 1 | the start itself, or the ignition's press in tick 1 |
| running | from an off start `fired + 1 − held`; from a running start `held` | the starter held from tick 1, or after the lamp went out |
| a count p above 0 (stopped, or a lit turn) | `w − p + on` | the count is w at the end of tick `on` and falls by one a tick |
| a lit turn with the count out | max(`w + on`, `turned + on − 1`) | the count is out at `w + on` at the soonest, and a turn begins in tick `on` at the soonest |
| an unlit turn | `turned − 1 + out` | it begins with the count out, in tick `out` at the soonest |
| stopped, ignition on, count out | `out`: 1 with no wait lamp from an off start; `w + 1` (automatic) or the lamp waited out or a start at once and a stall, min(`w + 1`, `lit + 1`) (manual); from a running start `w + 2` (automatic) or a stall in tick 1 (manual) | |

The bound was checked against breadth-first searches of a model of the start before it was written here. On the automatics, five tables (unlit, lit and wait counts of 3, 3 and 0; 3, 9 and 6; 3, 6 and 12; the sedan's 48, 48 and 0; 60, 180 and 180) and both starts, it equals the search's fewest ticks for every state. On a manual that may stall in any running tick, four tables, both locks and both starts, the same. Step 3's two tests make the same check on the real step.

**What it gives in the review's cases.** The off-start sedan (48 ticks, no wait lamp) after one tick with the ignition and the starter: `Turning { 1, false }` needs 1 tick and is accepted; `Turning { 2, false }` needs 2 and `Turning { 47, false }` 47, each refused with "the start needs 47 ticks of its attempt, and 1 have run". After 300 ticks, a reset with the ignition and the starter in tick 301: the attempt began at 301, one tick has run, and the same holds.

**The honest limit** is reading 15. On a manual the real engine may need a few ticks more to stall than the bound allows, so a state after a stall can pass a few ticks early. Making the bound exact there would need the engine's own numbers, not counts. The pages say so (§7).

**Where it runs, and the dependency.** Only `State::check` calls it, so the drivetrain still names only the input and `DT`: it receives the steps as a number and the start as its own `EngineAtStart`. `Drivetrain::check` keeps its signature. A failed check gives `SnapshotError::Corrupt`, and a failed `restore` leaves the state as it was: `*self = Sim::from_snapshot_on(bytes, self.road.clone())?;` (`lib.rs:527-528`).

**No overflow, no panic.** Every sum is in `u64`, from `u16` counts; each subtraction is bounded by a rule `check` has already enforced, and saturates besides. No message holds a refused word.

### 3.8 The formats: one change

"Old files in `local/` are refused with the build's message" becomes: "Old files in `local/` are refused by the snapshot's format version or by the build's id, whichever its reader checks first. The message is not always the build's (the review's note on `snapshot.rs:21-30`, `:105-119`)."

### 3.9 The protocol, the server and the bridge: changes

- **`start_server`'s comment** reads: "Every drive the game starts, and each reset of it, begins with the engine off (the spec's *Starting the engine*). A replay recorded elsewhere keeps its own configuration, also after a take-over: `same_setup` compares no drivetrain value."
- **"Replays made elsewhere"** gains: "After a take-over of such a replay, a reset starts the engine as the replay's configuration says, running for `row_gone`'s example (reading 18)."

### 3.10 The game: changes

**`game/main.gd`'s lines** are those of "The facts that changed" above. The builder finds each by its text (§11).

**Part N of `game/tests/controls.gd`** (replaces plan 2's part N). "A settings file saved before the ignition and the starter", run after K and before M: `PARTS` becomes 14, and `_ready` gains `if not _done: await _part_n()` between `_part_k()` and `_part_m()`. Each step waits for the state it changes.

1. **N1, the old game.**
   - `_expect("N: part K left no main", _main == null)`: K frees it and sets `_main = null` (1827).
   - For "ignition" and "starter", where the map has the action: `InputMap.action_erase_events`. The actions stay, with no input: the new `main.gd` reads both every frame, and an absent action would log an error each time. The old declaration has no rows for them, so its page neither shows nor judges them.
   - Write `files/n-controls.csv`: the declaration's text without its `ignition,` and `starter,` lines.
   - `_declared = _declaration(<that file>)`; `_store` is `settings.gd` on `files/n.json`; `_main` is `main.tscn` with `controls = load("res://controls.gd").new(<that file>)`, `settings = _store` and `replay_file = files/replays/n.replay`, added as a child; `_menu` and `_controls` from it; wait until `_tick() > 10`.
   - On the page (`_to_page("N1")`), by real presses: `_takes` gives the horn Y, the lights U and `look_right_shoulder` the right stick. That declaration holds none of them, so each is taken.
   - Copy `files/n.json` to `files/n-before.json`. Free the main and await `tree_exited`.
2. **N2, the new game on the same file.**
   - `_declared = _declaration(DECLARATION)`; a store on the same `files/n.json`; a main of `main.tscn` with that store and `replay_file = files/replays/n2.replay`, making its controls from the declaration; `_menu`, `_controls`; wait until `_tick() > 10`.
   - `_controls.resolved(_file_bindings(), _controls.reserved)["warnings"]` holds exactly three lines, in any order: "horn keeps Y, as the player chose, and ignition goes without it", "look_right_shoulder keeps right_stick, as the player chose, and ignition goes without it" and "lights keeps U, as the player chose, and starter goes without it".
   - The map (`_inputs()`): the ignition holds no key and no pad; the starter no key and `left_stick`; the horn Y and its own pad; the lights U and their own pad; `look_right_shoulder` its own key and `right_stick`.
   - In the drive (`_to_drive("N2")`), by real presses, each read with `Input.is_action_pressed`: Y held presses the horn and not the ignition, and after 30 ticks `sim.ignition()` is false; a tap of U changes `sim.lights()`; the right stick held presses `look_right_shoulder`, and `_main._read_controls()["look"]` is 5; the left stick held presses the starter, and the message becomes `_main.texts.text("drive.starter_refused.ignition_off")`. Then `_rest("N2")`.
   - The help, its no-break spaces read as spaces, holds "Ignition [none]" and "Starter (hold) [Left stick press]".
   - On the page (`_to_page("N2")`): the ignition's row shows `_row_text("ignition")`, "none · none". `_refuses` the ignition Y with `held`, naming the horn. `_refuses` `look_left_mirror` the left stick with `held`, naming the starter: the starter holds it only as its declared input, which the player's file does not give it, so only the `before` test of `change()` refuses this (step 8's mutation).
   - `_takes` gives the lights M. The starter then holds U and `left_stick`; the warnings are exactly the Y line and the right-stick line; the help holds "Starter (hold) [U · Left stick press]".
   - `_takes` gives the ignition J. The help holds "Ignition [J]"; the warnings are exactly the right-stick line; Y is still the horn's.
   - `_file_bindings()` is exactly `{"horn": {"keys": ["Y"]}, "look_right_shoulder": {"pad": "right_stick"}, "lights": {"keys": ["M"]}, "ignition": {"keys": ["J"]}}`. Note `_map()`, free the main, make another on the same file as above: its `_map()` is the same.
   - `_reset("N2")`: every control at its declared inputs, the ignition Y and the right stick, the starter U and the left stick; the store's and the file's bindings empty.
   - Free the main, await `tree_exited`, set `_main = null`, as K leaves it for M. Then `_ends("N")`, and the report line: "N: a file saved before the ignition and the starter keeps its choices; the new controls give way, are named, keep what is free, are refused to others, and come back with Defaults".
3. **The file N1 writes.** In step 1's red run, N1 runs on today's code, so its `files/n-before.json` is what today's page writes; it is copied to `$B/n-F0.json`. Step 6's run must write the same `controls` page, compared as parsed JSON; a difference is a stop and a report.

**`game/tests/engine_start.gd`: parts C, I, J and K replace plan 2's; the rest is unchanged.**

| Part | What it does | What it expects |
|---|---|---|
| C | For three bindings set with `_main.settings.set_value("controls", "bindings", …)`: none (the defaults); `{"ignition": {"keys": ["Kp Multiply"]}}`, a long entry; and `{"lights": {"keys": ["U"]}}`, which displaces the starter's U. For each, read the help, its no-break spaces as spaces; then at 1280×720 and 960×540 (`get_window().size`, two frames each) apply the fit rule of `drive_help_bindings.gd:39-50` to `_main._help`. Then `_main.settings.reset_page("controls")` and the window back at 1280×720. | The defaults: "Ignition [Y · Right stick press]" and "Starter (hold) [U · Left stick press]". The long entry: "Ignition [Kp Multiply · Right stick press]". The displaced starter: "Starter (hold) [Left stick press]". All six fit. After `reset_page`, the help is the defaults' text. If T-2265's review changes the help's form, the words follow its own check's. |
| I | `start_exercise("free")`: a new simulation, so a new recording (`main.gd:224-`). Wait until drawn and `_tick() > 2`. From here every physics frame records `_tick()` with `_phase()`, which is now `[sim.ignition(), sim.engine_phase(), sim.engine_lamps()]`. Tap the right stick; hold the left stick until running; release it; wait 40 ticks; tap the right stick; wait 40 ticks. | The ignition on with three lamps; turning with three lamps; running with none for at least 40 ticks; then the ignition off, stopped, no lamps, for at least 40 ticks. Each is seen. |
| J | Stop recording. `_rest`. Tap K. Note `e0 = sim.epoch()`. Tap P. `_rest` again. Wait until `sim.epoch() != e0` and `sim.replay_start() >= 0`. Record every frame's tick and `_phase()` until the tick passes I's last, or the replay ends. | The message `drive.saved` for the replay file, globalized, then `drive.playing`. `replay_start()` at most I's first tick and `replay_end()` at least its last. Every tick recorded in both I and J has the same ignition, phase and lamps. The ticks recorded in both hold at least one turning with three lamps, one running with none, and one with the ignition off after a running one. Nothing is held throughout: `_held` is empty and `_main._read_controls()` holds no throttle, brake or starter. |
| K | A detached bridge (`ClassDB.instantiate("SimBridge")`): `start(<no-starter>, <free exercise>, <rules>, 1)`, then the same with `<bad-variant>`, both written into `files/`; then `free()` it. | Each error ends with ": " and the whole refusal of §3.2. |

The bridge gives the newest state, so a replayed frame can skip a tick. Holding each phase for 40 ticks or more (the sedan's turn is 48) leaves common ticks in each (the review's risk 2).

**`game/tests/menu.gd`, part F:** the errors of `no-starter.toml` and `bad-variant.toml` must equal the whole refusals of §3.2, not contain a part of them.

## 4. The steps, in order: changes

**Step 0.**

- **Item 2, the neighbours:** T-2222, T-2236 and T-2321 must each be in review or done, as T-2250, T-2264, T-2265, T-2276, T-2277, T-2296 and T-2307 are. So must any simulator task started since whose work log names a file of §5, or whose build changes sim-core. Otherwise stop and report. Uncommitted hunks of others stay as they are: T-2276's and T-2307's too, wherever their handoffs name them.
- **Item 3, the scripts:** also write `$S/added-F0-expected.txt` (§8).
- **Item 10, phase B:** `bash $S/bracket.sh F0 > $B/bracket-F0.out; echo exit=$?` must print `BRACKET OK F0`. If it fails on the report, compare its `.sorted` and `.wanted` files. A line may join `added-F0-expected.txt` only with the neighbour's work-log line that explains it, quoted in `$B/added-F0-why.txt`; then F0 is taken again, in a new folder by itself.
- **Item 13 replaced, the game at F0, `controls` included:**
  1. `ls driving-simulator/game/tests/*.tscn > $B/checks-F0.txt; echo exit=$?`: 23 scenes, 20 without a screen. Another count is explained from a neighbour's work log, and step 6's table follows `checks.md`'s rows as they then stand; otherwise stop.
  2. Every row of step 6's table but `engine_start`, one at a time, with the label F0: `bash $S/game.sh F0 <check> <frames> <form>`, and for the drawing check's second row `bash $S/game.sh F0-120 drawing 900 log --fps=120`. Each must print `GAME OK`.
  3. Its record, `$B/game/<check>-F0.txt`, with its OK line, frames and wall time, is the "before" of the handoff.
  4. A check that fails runs once more under the label `F0-again`. One that fails twice fails before any edit, and is reported as today's. The instruments check's replay lamp is T-2325's known intermittent failure.

**Step 1.** Part N's red run: `bash $S/game.sh red controls 12000 run; echo exit=$?` must print `GAME FAIL red controls: CONTROLS FAIL N2: …`, at the three warnings. A to M passed at F0, before part N existed (item 13). Copy `files/n-before.json`, from the run folder its record names, to `$B/n-F0.json`. The rest of step 1 is unchanged.

**Step 2,** tests added in `drivetrain/params_tests.rs`:

- `a_half_tick_rounds_up_in_both_counts`: `ticks(0.125)` is 8; a table of `time_s` 0.1 with factor 1.25 and a wait gives 6 unlit and 8 lit, and is accepted; `time_s` 0.125 with factor 1.04 is refused with "found 8 ticks for both". Plan 2's `a_factor_that_rounds_to_the_same_ticks_is_refused` cases stay.
- `the_starter_turns_below_the_stall_speed`: on `MANUAL` (stall 400), `speed_rpm` 400 refused with "found 400 against 400", 399.9 accepted. In the limits test, `speed_rpm` is held at 0 and just above 100,000 (the range's words), and at the stall speed (the new words).

**Step 3,** in place of plan 2's `the_restore_check_accepts_exactly_the_reachable_starts`, and in addition to its other tests:

- **`the_named_starts_are_accepted_or_refused`** gains, each by a word of its refusal:

  | State | Expected |
  |---|---|
  | M2 (below): turning, `Neutral` taken, `Forward(1)` asked | refused, the clutch row |
  | M2: turning, `Neutral` taken, `Reverse` asked | accepted |
  | M2: turning, `Forward(1)` taken and asked | accepted |
  | M2: turning, `Forward(1)` taken, `Forward(2)` asked | refused, the clutch row |
  | AUTOMATIC: turning in R, and in D | refused, the lock not met |
  | AUTOMATIC: stopped, ignition on, starter held, in P | refused; in D, accepted |

- **`the_start_is_bounded_by_its_attempts_ticks`**, through `check` and `check_steps`:

  AUTOMATIC with the sedan's starter (0.8 s: 48 ticks, no wait lamp); MANUAL with `tests/vehicles/manual.toml`'s (`clutch`, 1.0 s, 250 rpm, `wait_s` 3.0, factor 3.0: 60 ticks, 180 lit, a count of 180), its engine stalling at 400 rpm:

  | Table and start | State | Steps: refused, accepted |
  |---|---|---|
  | AUTOMATIC, off | `Turning { 1, false }` | 0, 1 |
  | AUTOMATIC, off | `Turning { 2, false }` | 1, 2 |
  | AUTOMATIC, off | `Turning { 47, false }` | 46, 47 |
  | AUTOMATIC, off | running, starter held; running, let go | 47, 48; 48, 49 |
  | MANUAL, off | stopped, ignition on, count 180; count 179 | 0, 1; 1, 2 |
  | MANUAL, running | stopped, ignition on, count 180 | 1, 2 |
  | MANUAL, off | `Turning { 1, false }`, count 0 | 180, 181 |
  | MANUAL, off | `Turning { 2, true }`, count 0 | 180, 181 |

- **`the_restore_check_accepts_every_start_the_ticks_reach`**, the soundness search. Five tables, each from `Drivetrain::new(table, Off)` and `new(table, Running)`:
  - A0: AUTOMATIC with `time_s` 0.05 (n 3), no wait lamp;
  - A1: AUTOMATIC, 0.05 s, factor 3.0, `wait_s` 0.1 (lit 9, w 6): the wait shorter than the long start;
  - A2: AUTOMATIC, 0.05 s, factor 2.0, `wait_s` 0.2 (lit 6, w 12): the wait longer;
  - M1: MANUAL with `lock = "neutral"`, `speed_rpm` 250 and A1's numbers;
  - M2: MANUAL with the clutch lock, `speed_rpm` 250 and A2's numbers.

  Each tick tries every input of an alphabet at each vehicle speed of 0, 2 and −2 m/s. The automatics': the ignition pressed or not, the starter held or not, and the brake held with a selector press of none, P, R, N or D, or no brake and no press. The manuals': the ignition, the starter, the clutch at 0 or full, the lever at neutral, "1" or R, and the accelerator at 0 or full. A state is named by all its fields, the engine's speed left out while it runs. The search expands the first state of each name, breadth first, to a fixed point; on a manual the depth it finds is then at least the true fewest ticks, so the test stays sound. Every state it visits passes `check`, and `check_steps` at its depth. A failure prints the table, the start and the inputs from the start.
- **`on_an_automatic_the_start_is_refused_exactly_where_no_tick_reaches_it`.** On A0, A1 and A2, both starts: the grid of every ignition, engine (stopped, running, or turning with `turned` 0 to lit + 1 and either lamp), count 0 to w + 2 and starter held or not, in P, or in D for a stopped engine with the ignition on and the starter held. For each depth e from 0 to the search's deepest + 2, `check` and `check_steps(e)` accept a grid state exactly when the search reached its start's fields within e ticks. The automatic's state has no other field, so the grid is the whole state. A manual has no exact grid: its engine's speed while running is not counted (reading 15).
- **The seeded walk** stays: on each table and start, 20 seeds of 2,000 ticks, drawing from the search's alphabet, its speeds included, plus the accelerator's and the clutch's middle values. After every tick, `check` and `check_steps` (the walk's tick count) accept the state, and it is written and read back (postcard) and goes on the same for 50 ticks. It no longer asks that the name be in the search's set, since its inputs reach more. A failure prints the table, the start, the seed and the tick.
- **`crates/sim-core/src/lib.rs`, `a_start_its_attempt_could_not_reach_is_refused`**, beside plan 2's `an_impossible_start_in_a_snapshot_is_refused`. Each case is a real state, made by a simulation and written by `drivetrain_mut().set_start(…)` (§3.3 of plan 2). Each refused case: `Sim::from_snapshot` gives `SnapshotError::Corrupt` holding "the start needs", and `restore` into another running simulation fails and leaves its `snapshot()` byte for byte as before.
  - The sedan with `engine_at_start = Some(EngineAtStart::Off)`, after one tick with the ignition and the starter: accepted; then `Turning { 2, false }` and `Turning { 47, false }`, refused.
  - The same after 300 ticks of nothing and a tick 301 holding the reset, the ignition and the starter: accepted; then `Turning { 2, false }`, refused.
  - The manual test vehicle, off, after one tick of the ignition: accepted; the count set to 179, refused. Running from the start, after one tick of nothing, then after two: the ignition on, stopped, count 180, with `set_engine_speed(0.0)` (the setter writes no speed, plan 2 §3.3), refused after one and accepted after two. The lever is in neutral with the clutch up, so the held clutch's rule passes.
- **`crates/sim-core/tests/drivetrain_alone.rs:60`:** the comment reads "Beyond the four operations, `min`, `max`, `clamp`, `abs` and `round`, the drivetrain needs none."

**Step 6.** The table, from `checks.md`'s rows at 04:09Z. Every check runs through `bash $S/game.sh F2 <check> <frames> <form> [option]`:

| Check | `--quit-after` | Form |
|---|---|---|
| smoke | 1200 | log |
| drawing | 900 | log |
| drawing, label F2-120 | 900 | log, `--fps=120` |
| camera_epoch | 6000 | run |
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
| vehicle_model | 3000 | run |
| row_gone | 3000 | run, its example first |
| menu | 7000 | run |
| practice_profile_text | 600 | run |
| settings | 10000 | run |
| controls | 12000 | run |
| drive_help_bindings | 600 | log |
| engine_start | 6000 to begin with | run |

A failure is retried once under `F2-again`, as at F0. A check out of frames at F2 follows plan 2's rule for caps (§13). Step 7 counts the scenes again: 24, and 21 without a screen.

**Step 8.**

- **Item 5, the faults put in on purpose,** changes and additions:
  - `ticks` dividing by `DT`: `a_half_tick_rounds_up_in_both_counts`;
  - the call of `check_steps` removed from `State::check`: `a_start_its_attempt_could_not_reach_is_refused`;
  - `steps` taken as `tick − started_at`: the late-reset case of that test, which then refuses the reachable `Turning { 1, false }`;
  - the clutch row removed: the named case with `Forward(1)` asked;
  - `has_engine()` read as false in `least_steps`: the soundness search on M1 or M2;
  - the unlit row removed: the named starts, and the automatic grid;
  - `self.preheat = 0` at firing removed: the extended-start test, and the soundness search;
  - `ADDED_LATER` emptied: part N's three warnings;
  - the `before` test in `change()` removed: part N's refusal of the left stick to `look_left_mirror`.
  - Plan 2's other faults stay (`#[serde(skip)]` on `starter_held`, `wait_lit` from the current count, the bridge's `Off`, the clutch lock at `bite_range[0]`).
- **Item 6, phase A:**

  ```
  bash $S/bracket.sh F2 > $B/bracket-F2.out; echo exit=$?
  f0=$(cat $B/bracket-F0.tag); f2=$(cat $B/bracket-F2.tag)
  python3 -B $S/compare.py $B/drives-$f0 $B/drives-$f2 > $B/compare.txt; echo exit=$?
  python3 -B $S/manifests.py $B/F0.manifest $B/$f2.manifest $S/files.txt > $B/manifests.txt; echo exit=$?
  ```

  After a review fix the label is F2b, and its tag file is read the same way.
- **Item 10,** before the comment for T-2206: read `project/work/T-2206.md` again. If its item 2 no longer names the stall's and the gears' events, the comment says so.

**Red first:** plan 2's table, with "the controls check's part N: red in step 1 at N2 (the three warnings missing)".

## 5. The files: changes

- **Edited, Rust:** also `crates/sim-core/tests/drivetrain_alone.rs` (the comment at 60). `crates/sim-core/src/lib.rs` also gets the call of `check_steps` and its test, and `vehicle/mod.rs` `check_steps`.
- **Never touched:** add `game/tests/instruments.gd`, `exercise.gd` and `practice_profile_text.gd`, and every file of T-2307's.

## 6. The module boundaries: changes

- **The drivetrain** gains `check_steps`, taking the steps as a number and its own `EngineAtStart`: it knows no judge and no tick. **The vehicle** passes them on. **The simulation** works out the steps, as only it knows the attempt.
- **Security:** a snapshot passes the shape and the age of §3.6. The honest limit is reading 15.
- **Sizes, estimated after:** `drivetrain/mod.rs` about 770 (the module about 1,150), `vehicle/mod.rs` about 555, `lib.rs` about 605. All under the 1,500 guide.

## 7. The documentation: changes

Each page is measured after the edit. The budgets at 04:08Z: the game overview 233 left, the vehicle overview 696, the rules overview 62.

- **`docs/driving-simulator/sim-game/README.md`** (19,767): the count at 139 becomes 24 and 21, the same length. Nothing else.
- **`docs/driving-simulator/sim-vehicles/README.md`**, item 34 (91), in place of plan 2's sentence: "A drive starts, and starts again after a reset, with the engine as its configuration says, running if it says nothing. The game starts each of its own drives with the engine off; a replay recorded elsewhere keeps its configuration, also after a take-over. <!-- T-2205 -->" Plan 2's other edits there stay; the net must stay under 696.
- **`docs/driving-simulator/sim-vehicles/drivetrain.md`:**
  - **The refusal list** (46-51) gains, beside plan 2's: "a turn under the clutch lock with a slot asked that the pressed clutch would have taken; only reverse while rolling waits". After the list: "A start is also refused when it needs more ticks than its attempt has run, since the drive or its last reset began."
  - **"The engine at the start"** (53-60, unchanged since 2026-12-10) reads, in place of plan 2's summary of it: "The drive's configuration says whether the engine runs at the start, and after a reset: `running`, with the ignition on, no wait left and a manual's engine at its idle speed, or `off`, with the ignition off. A scenario file says it with `engine = "off"`, and without that line the engine runs. A vehicle's file may not say it. The game starts each of its own drives with it `off`, and so each reset of them. A replay recorded elsewhere keeps its configuration, so after a take-over its reset starts the engine as that says." The paragraph "Nothing starts an engine during a drive yet. … The key and the starter are T-2205's." goes.
  - **Plan 2's paragraph 3 of "Starting the engine"**, the arithmetic, begins: "round(`time_s` × 60) ticks, at least one, a half tick rounding up: 0.125 s is 8 ticks. With the lamp lit as the turn began, round(`time_s` × `wait_factor` × 60), the factor applied before the one rounding. A factor that gives no more ticks is refused." Its last sentence stays.
  - **Its paragraph 4** begins: "A manual's starter turns the engine at `speed_rpm`, below its stall speed, and the engine fires at its stall speed. On the test vehicle the rev counter then rises to its governed idle, 762 rpm. An engine whose governor cannot hold its stall speed stalls again in the next tick." Its sentences on the wait lamp's count and the lamps stay.
  - **The keys' table:** `speed_rpm`'s limit reads "above 0 and below the engine's stall speed".
  - **"Its limits"** gains: "On a manual, the check of a restored state's age lets the engine stall in any tick, so a state after a stall can pass a few ticks early."
- **`docs/driving-simulator/sim-game/drive.md`** (12,726; its bridge at 45-63, the cluster at 136-148, the words at 219-221, read at 04:09Z): the bridge's sentence on the start reads "`start` and `start_world` give the vehicle the engine `off`, so each drive the game starts, and each reset of it, begins with the engine stopped. A replay recorded elsewhere keeps its configuration, also after a take-over (`same_setup` compares no drivetrain value)."
- **`docs/driving-simulator/sim-game/controls.md`:**
  - The bullet "A control added later" reads: "The ignition and the starter came after players could save their controls. Where a player's entry gives one of their declared inputs to another control, that control keeps it and the newcomer goes without it; the log names it. The page and the help show the inputs the newcomer still has, or none. On the page its inputs are refused to other controls, as any control's are, also one it holds only by default."
  - Part N's bullet: "**N:** a file saved before the ignition and the starter: its choices hold; the new controls give way, are named, and keep what is free; their inputs are refused to others; a freed input comes back, and Defaults brings back all."
- **`docs/driving-simulator/sim-game/checks.md`** (16,068): plan 2's row goes after `drive_help_bindings.tscn`'s (97 at 04:09Z), with "run folder" and the cap set.
- Every other edit of plan 2's §7 stays.

## 8. The baseline gate: changes

**What was tried.** On 2026-12-13, `game.sh` and `bracket.sh` below ran on fake trees in a scratch folder, with stand-ins for nix, cargo, `run.sh`, `baseline.py` and `added.py`; nix's stand-in wrote the dirty-tree warning to stderr, as the real one does.

- `game.sh` printed `GAME OK` for an OK line with exit 0. It printed `GAME FAIL` for each of: an exit of 1 after an OK line; a FAIL line; no line; another scene's OK line (`EXERCISE CHANGE OK` for `exercise`); a game file changed during the run; the pack changed during the run; `row_gone`'s example failing. It exited 2 on a label used before and on a wrong form, and passed `--fps=120` after `--`.
- `bracket.sh` failed F2 before F0, `added.py` raising an error, a failed capture, and a report one line off for F0 and for F2. It passed F0 and F2 with the expected reports, each try in a new folder.

**One bracket** is plan 2's, except: each try captures into a new folder; step 8 is now "`added.py`'s report, which must run through and be exactly the expected one"; and F0's expectation is `added-F0-expected.txt`. A bracket that fails at its steps 6 or 7 is taken again, as before; after three tries the builder stops with a report.

**Phase B's lines** are no longer explained by hand after the run. `$S/added-F0-expected.txt` holds T-2250's saved report (`.git/claude-handover-2026-12-06/sim-extra/T-2250/build/drives-added-compare-F2-19ec28163d2ab015.txt:4-14`): T-2183's and T-2229's seven lines and T-2204's four manual drives. Its text, word for word:

```
district-contact: the PATH differs (ticks 4335 -> 4335, hash 4b73bf9b95cbece4 -> cc57bd4c944310be)
district-contact: the FAULTS differ (1 -> 1)
district-lane-change-clean: in neither table (a new drive)
district-lane-change-no-indicator: in neither table (a new drive)
district-lane-change-no-mirror: in neither table (a new drive)
district-route-traffic-clean: the PATH differs (ticks 17185 -> 17080, hash 1dfed71adc974f02 -> 8b14ed35b125dfc5)
district-route-traffic-clean: the FAULTS differ (0 -> 0)
manual-brake-to-stand: in neither table (a new drive)
manual-gears: in neither table (a new drive)
manual-move-off: in neither table (a new drive)
manual-stall: in neither table (a new drive)
```

T-2307's road and route fixes moved no drive's path or faults, by its handoff. A neighbour that moved a drive since, T-2321's traffic change the likeliest, adds its line only as step 0 item 10 says.

**The bar** is plan 2's, read from the tags: `BRACKET OK F2`, then `COMPARE OK` between the folders of `bracket-F0.tag` and `bracket-F2.tag`, then `MANIFESTS OK`.

**The scripts.** `runc.sh`, `fp.sh`, `snap.sh`, `diff.sh`, `compare.py`, `manifests.py` and `count.py` are unchanged from plan 2, §8 and §4. These two replace plan 2's.

**`$S/game.sh`**: One check of the game.

```bash
#!/bin/bash
# game.sh <label> <check> <frames> <log|run> [option...]: one check of the game without a screen, from driving-simulator/,
# its options after -- (checks.md: --fps=120 for the drawing check). "run" makes a fresh folder under local/checks; for
# row_gone its replay is first written there by its example, which must succeed. The run passes only when the game
# exits 0 and prints the scene's own OK line (its name in capitals, then OK) and no FAIL line of it, when the game's
# inputs and the compiler are the same before and after, and when the pack is F0's before and after. Prints GAME OK or
# GAME FAIL with the reason and exits 0 or 1; exits 2 on a wrong call and 3 when another build or the gate runs.
set -u
here=$(cd "$(dirname "$0")" && pwd -P)
R=$(cd "$here/../../../../.." && pwd -P)
B=$R/.git/claude-handover-2026-12-06/sim-extra/T-2205/build
T2250=$R/.git/claude-handover-2026-12-06/sim-extra/T-2250/scripts
PACK=$R/driving-simulator/local/worlds/district.network
use="game.sh <label> <check> <frames> <log|run> [option...]"
label="${1:?$use}"; check="${2:?$use}"; frames="${3:?$use}"; form="${4:?$use}"
shift 4
case "$form" in log|run) ;; *) echo "game.sh: the form is log or run, found $form" >&2; exit 2 ;; esac
name=$(printf '%s' "$check" | tr 'a-z_' 'A-Z ')
mkdir -p "$B/game"
out=$B/game/$check-$label.txt
if [ -e "$out" ]; then echo "game.sh: $out exists; a retry takes another label" >&2; exit 2; fi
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
fail() { echo "GAME FAIL $label $check: $*" | tee -a "$out"; exit 1; }
cd "$R/driving-simulator"
{
  echo "# check $check, label $label, frames $frames, form $form, options: $*; machine $(uname -mrs)"
  echo "# started $(date -u +%Y-%m-%dT%H:%M:%SZ); tree $(bash "$here/fp.sh")"
} > "$out"
[ -f "$B/district.network-F0" ] || fail "no copy of F0's pack: bracket.sh F0 comes first"
cmp -s "$PACK" "$B/district.network-F0" || fail "the pack differs from F0's before the run"
inputs > "$B/game/$check-$label-inputs-before.txt"
t0=$(date +%s)
if [ "$form" = run ]; then
  mkdir -p local/checks
  run=$(mktemp -d "$PWD/local/checks/$check.XXXXXX") || fail "no run folder"
  echo "# run folder $run" >> "$out"
  if [ "$check" = row_gone ]; then
    nix develop "$R" --command cargo run -q --example replay_after_a_fault -- "$run/after_a_fault.replay" >> "$out" 2>&1 \
      || fail "the example that writes its replay failed"
    [ -s "$run/after_a_fault.replay" ] || fail "the example wrote no replay"
  fi
  ./run.sh --headless --log-file "$run/$check.log" "res://tests/$check.tscn" --quit-after "$frames" -- \
    --run-dir="$run" "$@" >> "$out" 2>&1
else
  ./run.sh --headless --log-file "$B/game/$check-$label.log" "res://tests/$check.tscn" --quit-after "$frames" \
    ${1:+--} "$@" >> "$out" 2>&1
fi
code=$?
t1=$(date +%s)
{ echo "exit=$code"; echo "# ended $(date -u +%Y-%m-%dT%H:%M:%SZ), wall $((t1 - t0)) s"; } >> "$out"
inputs > "$B/game/$check-$label-inputs-after.txt"
if grep -qE "^$name FAIL" "$out"; then fail "$(grep -E "^$name FAIL" "$out" | tail -1)"; fi
[ "$code" = 0 ] || fail "the game exited $code"
ok=$(grep -E "^$name OK( |$)" "$out" | tail -1)
[ -n "$ok" ] || fail "no line '$name OK': out of frames, or another scene ran"
cmp -s "$B/game/$check-$label-inputs-before.txt" "$B/game/$check-$label-inputs-after.txt" \
  || fail "the game's inputs changed during the run"
cmp -s "$PACK" "$B/district.network-F0" || fail "the pack differs from F0's after the run"
echo "GAME OK $label $check: $ok; wall $((t1 - t0)) s" | tee -a "$out"
```

If a run itself rewrites a file of `inputs` (Godot can rewrite `project.godot`), every F0 run fails on it: the builder stops and reports, and does not drop the comparison.

**`$S/bracket.sh`**: One bracket.

```bash
#!/bin/bash
# bracket.sh <label>: one bracket of the baseline (plan 3, §8), captured into a folder of its own, drives-<label>-<n>,
# made at the start with the first number free: no try reuses a folder or a record. The manifest; the build of
# sim-server and district-gen and the district's pack; the executable's sha256 with its one build id, and the pack's
# sha256; the capture of every recorded drive, which must pass; the executable and the pack again; the manifest again;
# then added.py's report, which must run through and be exactly the one expected: for F0, added-F0-expected.txt beside
# this script; for a later label, F0's report and the four drives of T-2205 as new. Prints "BRACKET OK <label>
# drives-<label>-<n> ..." and writes <label>-<n> to bracket-<label>.tag, or prints "BRACKET FAIL <label>: <why>" and
# exits 1. Only F0 copies the pack; to take F0 again after the world changed, rename district.network-F0 first.
set -u
here=$(cd "$(dirname "$0")" && pwd -P)
R=$(cd "$here/../../../../.." && pwd -P)
B=$R/.git/claude-handover-2026-12-06/sim-extra/T-2205/build
T2250=$R/.git/claude-handover-2026-12-06/sim-extra/T-2250/scripts
M=$R/driving-simulator/Cargo.toml
EXE=$R/driving-simulator/target/debug/sim-headless
PACK=$R/driving-simulator/local/worlds/district.network
NEW="engine-refused-in-gear engine-stall-and-start engine-start engine-wait-lamp"
label="${1:?bracket.sh <label>}"
mkdir -p "$B"
n=1
while ! mkdir "$B/drives-$label-$n" 2> /dev/null; do
  n=$((n + 1))
  [ "$n" -le 99 ] || { echo "BRACKET FAIL $label: no capture folder could be made in $B"; exit 1; }
done
tag=$label-$n
cap=$B/drives-$tag
fail() { echo "BRACKET FAIL $label: $* (capture folder drives-$tag)"; exit 1; }
bash "$T2250/quiet.sh" > "$B/bracket-$tag-quiet.txt" 2>&1 || fail "another build or the gate runs"
bash "$T2250/power.sh" "$B/bracket-$tag-power.txt" > /dev/null || fail "on battery at or below 50 %"
bash "$here/fp.sh" "$B/$tag.manifest" > "$B/bracket-$tag-fp.txt" || fail "the manifest"
cd "$R"
nix develop --command cargo build --manifest-path "$M" -p sim-server -p district-gen > "$B/bracket-$tag-build.txt" 2>&1 \
  || fail "the build (bracket-$tag-build.txt)"
nix develop --command cargo run --manifest-path "$M" -q -p district-gen -- "$R/driving-simulator/data/worlds/district.toml" \
  "$PACK" > "$B/bracket-$tag-pack.txt" 2>&1 || fail "the pack (bracket-$tag-pack.txt)"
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
record > "$B/bracket-$tag-before.txt"
[ "$(wc -l < "$B/bracket-$tag-before.txt" | tr -d ' ')" = 3 ] || fail "not exactly one build id (bracket-$tag-before.txt)"
nix develop --command python3 -B project/reviews/T-2151/baseline/baseline.py capture "$cap" \
  > "$B/bracket-$tag-capture.txt" 2>&1 || fail "the capture: $(tail -1 "$B/bracket-$tag-capture.txt")"
record > "$B/bracket-$tag-after.txt"
cmp -s "$B/bracket-$tag-before.txt" "$B/bracket-$tag-after.txt" || fail "the executable or the pack changed during the capture"
bash "$here/fp.sh" "$B/$tag-again.manifest" > /dev/null || fail "the manifest again"
cmp -s "$B/$tag.manifest" "$B/$tag-again.manifest" || fail "the tree changed during the bracket"
# added.py in the flake's shell, as its doc says, its report alone on stdout. Its stderr may hold only nix's warning that
# the tree is dirty: anything else, a traceback or its usage, means it did not run through, whatever its exit code.
added=$B/added-$tag.txt
nix develop --command python3 -B project/reviews/T-2151/baseline/added-T-2202/added.py compare "$cap" \
  > "$added" 2> "$added.err"
code=$?
grep -v "^warning: Git tree '.*' is dirty$" "$added.err" > "$added.err.rest"
{ [ "$code" -le 1 ] && [ ! -s "$added.err.rest" ]; } || fail "added.py did not run through (exit $code; added-$tag.txt.err)"
if [ "$label" = F0 ]; then
  want=$here/added-F0-expected.txt
else
  [ -f "$B/added-F0.txt" ] || fail "no added.py report from F0"
  want=$B/added-$tag-expected.txt
  { cat "$B/added-F0.txt"; for d in $NEW; do echo "$d: in neither table (a new drive)"; done; } > "$want"
fi
LC_ALL=C sort "$added" > "$added.sorted"
LC_ALL=C sort "$want" > "$added.wanted"
cmp -s "$added.sorted" "$added.wanted" || fail "added.py's report is not the one expected: diff added-$tag.txt.wanted added-$tag.txt.sorted"
if [ "$label" = F0 ]; then cp "$added" "$B/added-F0.txt"; fi
echo "$tag" > "$B/bracket-$label.tag"
echo "BRACKET OK $label drives-$tag tree $(cut -d' ' -f1 "$B/bracket-$tag-fp.txt") exe $(sed -n 1p "$B/bracket-$tag-before.txt" | cut -c1-16)" \
  "$(sed -n 2p "$B/bracket-$tag-before.txt") pack $(sed -n 3p "$B/bracket-$tag-before.txt" | cut -c1-16) at $(date -u +%Y-%m-%dT%H:%M:%SZ)"
```

`added.py compare` exits 1 whenever it reports a line (`added.py:49-50`), so its exit code alone cannot tell a report from a failure. The empty error stream and the exact report do.

## 9. What a player sees: two changes

- The first line reads: "Every drive the game starts, every new exercise and every restart of them starts with the ignition off and the engine stopped. A replay recorded elsewhere, once taken over, restarts as it was recorded."
- "A player who saved controls before" ends: "The new control goes without that input and shows what it still has, or 'none', on the page and in the help; the log names it. Defaults gives every control its own again."

## 10. What the neighbours meet: changes

| Task | State at 04:30Z | What it meets |
|---|---|---|
| T-2276 | review (since 03:33Z) | Changed `main.gd`, `texts.csv`, the rules profile's comments, four game pages and `system-model.md`, and added `practice_profile_text`, which step 6 runs. This task builds after it, and its hunks stay out of this diff. |
| T-2307 | review (since 04:24Z) | Changed `main.gd`, `rewind_finish.gd`, the road and route code, `drive.md` and `checks.md`; no drive's path or faults moved, by its handoff. Its hunks stay out of this diff. |
| T-2321 | in progress (since 04:08Z), its build next | Changes sim-core's `traffic.rs`, so the build id and perhaps traffic drives. This task builds after it; a drive it moves shows in F0's report, and joins `added-F0-expected.txt` only with its handoff's words (step 0 item 10). |
| T-2296 | review | Changed `instruments.gd` and `exercise.gd`, not edited here. |
| T-2325 | todo | The instruments check's replay lamp fails now and then; a retry rule covers it (step 0 item 13). |
| T-2107, T-2179 | in progress, planning | Not building. If either builds before this task, plan 2's rule on neighbours holds. |

The other rows of plan 2's §10 are unchanged.

## 11. What the builder reads again before the first edit: additions

- `crates/sim-core/src/lib.rs` 145-180 and 346-380; `judge.rs` 186-275; `vehicle/mod.rs` 130-140 and 225-265.
- `game/tests/practice_profile_text.gd` 1-25; `game/tests/drawing.gd` 20-60; `game/tests/controls.gd` 1755-1840 and 2340-2380.
- `project/reviews/T-2151/baseline/baseline.py` 24-64 and `added-T-2202/added.py` 34-50.
- The work logs of T-2276, T-2296, T-2307 and T-2321.

## 12. What is left out: one change

The stall's and the gears' events stay T-2206's; step 8 reads its work log again before the comment.

## 13. What the builder does not decide by itself: additions

- **Readings 13 and 15 to 18,** as §0.
- **The bound.** A soundness failure of the search, on a manual or an automatic, stops the builder with the printed path. Loosening the bound is not its choice.
- **F0's expected report.** A line joins it only as step 0 item 10 says.
- **Retries.** A failed check runs once more under another label; two failures stop. A bracket is taken at most three times.

## 14. For the coordinator: changes

- **Shared files:** add T-2276's hunks (`main.gd`, `texts.csv`, the game overview, `menu.md`, `drive.md`, `checks.md`) and T-2307's (`main.gd`, `rewind_finish.gd`, `drive.md`, `checks.md`); both moved files of this plan while it was written. T-2321 builds next in sim-core's traffic, so F0 waits for it.
- **Budgets:** the game overview had 233 counted characters left at 04:08Z.
- **The bound's limit** (reading 15) is this plan's; the reviewer may ask for an exact bound on manuals, which would need the engine's own numbers.
- **Size** stays l, with plan 2's split texts.

## Appendix: the files read, with their sha256

The first 16 hex digits of each file's sha256, taken at 2026-12-13 04:39Z: 184 files. A file only searched with `grep` is not listed. The changed files are T-2276's, T-2277's, T-2296's and T-2307's work, and were read again.

**Changed since plan 2's appendix** (13):

```
d423c6f88957012a docs/driving-simulator/system-model.md
b95f730844860788 docs/driving-simulator/sim-game/README.md
ccf1b78b5c576b76 docs/driving-simulator/sim-game/menu.md
53a40d0df0f1746e docs/driving-simulator/sim-game/drive.md
4369d67a350be990 docs/driving-simulator/sim-game/checks.md
b7476cd367309b49 driving-simulator/crates/sim-core/tests/texts.rs
c9f79907ff73ce4f driving-simulator/data/text/texts.csv
13f9677899b5295c driving-simulator/game/main.gd
ca363fd188a4fda7 driving-simulator/game/tests/exercise.gd
767f116a23d00c3b driving-simulator/game/tests/rewind_finish.gd
9898cfd35cc673be driving-simulator/game/tests/instruments.gd
f0aa18773d39035f project/tasks/T-2277.md
de50c6db8297fd06 project/work/T-2277.md
```

**Read for plan 3, not in plan 2's appendix** (17):

```
aaa8b5f7ed37c4d0 .git/claude-handover-2026-12-06/sim-extra/T-2205/plan-2.md
3d09d3c74f9a8e7c project/reviews/T-2205/plan-2.answer.json
dddbf355e5064ffc .git/claude-handover-2026-12-06/sim-extra/T-2250/build/drives-added-compare-F2-19ec28163d2ab015.txt
bb37b675d0143a75 driving-simulator/game/tests/practice_profile_text.gd
db52d0d2f0950f6f driving-simulator/crates/sim-core/src/judge.rs
a2659581cdcc3948 driving-simulator/data/rules/countries/generic-right.toml
97eb835a1db4ba82 project/tasks/T-2276.md
32a31fc73f585069 project/work/T-2276.md
76b4ce4db0e1d669 project/tasks/T-2307.md
7844bac3f30cec9c project/work/T-2307.md
15082fc51799b00d project/tasks/T-2296.md
d9c3be5b2797b72e project/work/T-2296.md
812ab25aca874454 project/tasks/T-2325.md
dc62bb71c92031f8 project/tasks/T-2107.md
2f4bdce4155652b7 project/work/T-2107.md
a50cfc05ab355122 project/tasks/T-2321.md
8238f285424e68a7 project/work/T-2321.md
```

**The other 154 files** keep the hashes of plan 2's appendix (`project/reviews/T-2205/plan-2.md:2554-2730`).