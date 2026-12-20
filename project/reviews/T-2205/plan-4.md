# Plan: T-2205, the engine is started with a key (plan 4)

## What changed from plan 3

Plan 3's review (Codex gpt-6.3-astra at max, verdict revise) is `project/reviews/T-2205/plan-3.answer.json`. One line per point. Every file:line below was read again on 2026-12-13 between 06:12Z and 06:59Z.

**Disagreements**

1. **An automatic fires only where its lock allows: met.** §3.6: with no step run, the drivetrain must equal `Drivetrain::new(params, at_start)`. A running engine at the earliest firing step must be the firing's own state: the starter held, the lock met, the clutch's slot rule, no clutch hold, a manual exactly at its stall speed. Otherwise it needs one step more. So a just-fired sedan in D or R is refused at 48 and accepted at 49. Step 3's exact automatic grid covers P, R, N and D at every depth.
2. **A manual's stall is timed from its own table: met.** §3.6's `stall_after` takes the earliest stall and the earliest new turn from the engine, the clutch and the gearbox. On the test vehicle a running start needs 2 steps to stall, with a slot taken, and 3 to turn again, so the unlit one-step turn after creation is refused. A running engine at 800 rpm at the firing step 180 is refused, and accepted at 181. Step 3 adds the rejections and drives that reach each threshold.
3. **Every whole-table fixture gets a starter it allows: met.** §4 step 2: `plain()` gets a starter of 0.5 rpm, below its 1 rpm stall. The limits test's stall row accepts no value, as idle's row does. A new test shows that the engine's own bound still takes `f32::from_bits(1)`, since the refusal is the starter's, and that stall `from_bits(2)` with a starter of `from_bits(1)` passes. CORNERS' speed corners move up one step, and `speeds()` sets the starter just below the stall speed.
4. **Part H expects the moved key in full: met.** §3.10: the take (`controls.gd:1260`) and the press loop (1263) use `JOY_BUTTON_MISC1`, after a check that no control holds it. The hint (1267-1268) reads `"Take over the replay [F14]   Close [F13 · Extra button 1]"` (`texts.csv:323`).
5. **No evidence from a failed step: met.** §8: `game.sh` checks every list, digest and compiler call, runs with `pipefail`, and takes the tree's fingerprint before and after the game. `bracket.sh` checks its record, the filter, both sorts and the tag. `selftest.sh` runs 33 cases on fake trees. All pass on these scripts; on plan 3's, 10 fail, 9 of them an OK where a failure was due.
6. **T-2307's files: met.** §5 keeps T-2307's hunks in `main.gd`, `rewind_finish.gd`, `drive.md` and `checks.md`, and T-2325's in `checks.md`. T-2307's road and simulation files stay outside the edit list.

**Missing**

1. **Snapshot regressions: met.** Step 3's `lib.rs` test covers each initial selector of both sedan starts, the firing step in P, N, D and R, D and R one step later, and the manual's early stall and wrong firing speed. Each refused case goes through `from_snapshot` and a failed `restore` that leaves the snapshot byte for byte. The seeded walk stays and prints its seed.
2. **The late reset: met.** §3.6's example and step 3's case now agree. After one step, at the start and after the late reset, `Turning { 2, false }` is refused with "needs 2 … and 1 have run", `Turning { 47, false }` with "needs 47 … and 1 have run", and `Turning { 1, false }` passes.
3. **The module contract: met.** §7: the drivetrain's contract in `modules.md` (144-161) lists `check_steps` in Exposes, and "How it is replaced" keeps the bound on the attempt's steps.
4. **One rule for part N's file, and the real first failure: met.** §3.10: step 6 compares the file byte for byte (`cmp`, plan 2's 1698), since `settings.gd:349` writes sorted keys and this task does not edit it. Without the `before` test, the first failure is predicted in part C at button 7 (`controls.gd:757-789`); step 8 records the run's actual first FAIL line.
5. **Negative runner checks: met.** `selftest.sh` covers a failing compiler call, a compiler without its release line, an unreadable game file, the fingerprint failing before or after, the tree changing, a failing sort, a tag that cannot be written and a failing filter. The fresh-folder and expected-report cases stay.
6. **No migration; versions; T-2206's events: met.** Still no migration, layout change, settings migration or crate. Plan 2's `FORMAT_VERSION - 1` and `PROTOCOL_VERSION - 1` refusals stay (972-973). `project/work/T-2206.md:9`, item 2, still names the stall's and the gears' events (read again at 06:58Z), and step 8's comment says they stay T-2206's.

**Risks**

1. **Neighbours: rechecked at 06:53Z.** T-2321 (06:13Z), T-2325 (06:24Z) and T-2322 (06:38Z) are in review; versions 11 and 13, 38 drives and 23 scenes are unchanged. T-2088 started at 06:39Z and edits sim-core's `lib.rs`. The build waits for T-2222, T-2236 and T-2088, then checks versions, inventories and F0's report (step 0).
2. **Simulation ticks, not frames: met.** Part I measures both 40-tick holds by `_tick()` differences (`controls.gd:2241-2242`), not `_ticks` (2381-2384). Part J's overlap checks stay.
3. **The required table: met.** `description.md` explains the required `[drivetrain.starter]`, for a file and for a variant (§7). Both readers' whole refusals stay.
4. **The order-sensitive check: met.** Part H checks MISC1's holder before the take. The unchanged check still runs at F0, before part N exists (step 0 item 13).
5. **The help's six layout cases: unchanged** (`engine_start` part C).
6. **Tight overviews: met.** Sizes at 06:42Z with the command and machine (§7). T-2322 left the rules overview 7 counted characters; its line's edit keeps its length. No generated block is edited.

**Verified entries, and the facts**

- The appendix is hashed again at 06:53Z: 189 files, 10 changed since plan 3's appendix, 5 new.
- The model checks and the brute force of §3.6 ran on 2026-12-13 before this plan was written, in Python outside the repository. They are not evidence for the build; step 3's tests are.

## How to read plan 4

Plan 4 is plan 3 (`project/reviews/T-2205/plan-3.md`, sha256 `731f7e4eb92ad1c9`) with the changes below. Plan 3 is plan 2 with its own changes. A section not named here is plan 3's, and where plan 3 points to plan 2, plan 2's. A changed section is given whole, or as the exact edit. Plan 3's line numbers are those of that file. The header is unchanged: level key; the planner Claude Opus 5.5 at max in Fable's place; the builder Codex gpt-6.3-astra at max; a Claude model reviews the change, since the owner deferred the cross-review; nobody approves or commits.

**When the build starts.** T-2205 depends on T-2204, which is done. Its build waits for T-2222, T-2236 and T-2088 to be in review or done (step 0 item 2). A build verdict on this plan means the plan is ready; the build starts once they land.

## The facts that changed since plan 3

- **Fingerprints** (the command of `project/reviews/T-2151/baseline/README.md:16`, in `driving-simulator/`, 170 files each):
  - 06:29Z and 06:42Z: `23019da1f4cb3a64a34e359cb6fa62ac981f82c263c780e80847c2da8db8a97e`, T-2322's handoff value. Against plan 3's `96495454…`: T-2321's `traffic.rs` and `traffic_tests.rs` (`0ce76742d8f7818b` at its handoff), then T-2322's `scenarios.rs` and `traffic_tests.rs`.
  - 06:53Z: `f56af7d1d0eb97e053d815540d86e17465717c1e9fab06f894845bd38eb92523`. T-2088, building since 06:39Z, is editing sim-core's `lib.rs` and its traffic files.
- **Versions and counts** at 06:42Z: snapshot 11 (`snapshot.rs:19`), protocol 13 (`codec.rs:19`), 38 drives, 23 check scenes.
- **Neighbours** (the registry at 06:53Z):
  - T-2321, in review since 06:13Z: `traffic.rs` (+5 −2), `traffic_tests.rs` and three sim-traffic pages. Its handoff: "38 drives captured fresh on both builds: identical in every byte but the final state hash (build id)."
  - T-2325, in review since 06:24Z: `game/tests/instruments.gd` and `checks.md`'s instruments row (87); no Rust. "The 38 drives byte-identical before and after."
  - T-2322, in review since 06:38Z: tests only, in `scenarios.rs` and `traffic_tests.rs`, and the pages `sim-rules/README.md` (19,993), `sim-traffic/README.md` and `sim-traffic/checks.md`. "38 drives: every path, fault, finish and final tick the same."
  - T-2088, "A second model reads what no reviewer has read: the other drivers after their second round of fixes, and the instrument cluster", in progress since 06:39Z (Codex). Since 06:42Z it changed sim-core's `lib.rs` (06:49Z), `traffic.rs`, `traffic_data.rs`, `traffic_map.rs`, `traffic_tests.rs`, `tests/traffic_setup.rs`, `game/instruments.gd` and `game/tests/instruments.gd`. The `lib.rs` lines this plan cites still hold at 06:53Z: `check` 151, `judge.check` 170, `now` and the reset 362-365, `restore` 527.
  - T-2307, T-2276 and T-2296 in review; T-2222, T-2236 and T-2206 todo; T-2107 and T-2179 in progress, planning; T-2204 done.
- **`checks.md`** (16,104 at 06:31Z): the table's rows are at 79-98, `drive_help_bindings.tscn` the last. The OK-line rule is at 63-64. The instruments row ends with T-2325's sentence on the paused replay.
- **Callers of `drive_off`** that moved: `instruments.gd:42` and `exercise.gd:44`; also `picture_output.gd:128`. The rest are as plan 2 has them (428). `main.gd`'s `drive_off` is at 1114.
- **Unchanged since plan 3's appendix:** the drivetrain's `mod.rs`, `params.rs`, `tests.rs` and `params_tests.rs`; `vehicle/mod.rs`; `game/main.gd`, `rewind_finish.gd` and `game/tests/controls.gd`; `texts.csv`; `modules.md`, `drive.md` and the spec.

## 0. Is the task still worth doing as written

Unchanged from plan 3, except reading 15, replaced, and two new readings. §13 lists them again.

15. **A manual's stall is timed from its own table.** The age bound takes the first step that can end stalled, and the first that can end turning again, from the engine's torque, the clutch and the gearbox's window (§3.6). It never refuses a state the steps reach. On every vehicle the repository ships it is exact, and a test holds that. On a table of other numbers, in four narrow cases, a state after a stall may pass a step or two early. A running engine's speed after its first step is held to its range, as the spec asks (1144).
19. **With no step run, the drivetrain is the one its configuration makes.** `check_steps` at zero steps accepts only `Drivetrain::new(params, at_start)`: the selector in P or the lever in neutral, and the ignition and the engine as the configuration says.
20. **The firing step is checked whole.** A running engine at the earliest firing step must show the starter held, its lock met, no clutch hold, and, on a manual, exactly its stall speed. Any other running state there needs one step more.

## 3.6 The check of a restored state: the start's age (replaces plan 3's §3.6 from "Then the start's age", 143, to its end, 226)

Plan 3's §3.6 up to "Why the three last rows" (111-141) stays, with one change: its clutch row (132) calls `clutch_slot_met` below. The call in `State::check` and `Vehicle::check_steps` are plan 3's (143-158).

**The drivetrain's check,** in `drivetrain/mod.rs` beside `check`:

```rust
/// Refuses a state its attempt's `steps` cannot reach from `Drivetrain::new(params, at_start)`. Called after
/// `check`, so the state is already one a step leaves.
pub fn check_steps(&self, params: &DrivetrainParams, at_start: EngineAtStart, steps: u64) -> Result<(), String> {
    if steps == 0 {
        return if *self == Drivetrain::new(params, at_start) {
            Ok(())
        } else {
            Err("no step of the attempt has run, and the drivetrain is not the one it starts with".to_string())
        };
    }
    let least = self.least_steps(params, at_start);
    if steps < least {
        return Err(format!("the start needs {least} ticks of its attempt, and {steps} have run"));
    }
    Ok(())
}

/// The fewest steps of the attempt that leave this state, for a state `check` accepts.
fn least_steps(&self, params: &DrivetrainParams, at_start: EngineAtStart) -> u64 {
    let Some(starter) = params.starter.as_ref() else {
        return 0;
    };
    let w = u64::from(wait_ticks(params));
    let unlit = u64::from(starter_ticks(starter, false));
    let lit = u64::from(starter_ticks(starter, true));
    let off = at_start == EngineAtStart::Off;
    // The ignition on with a full count: step 1 from an off start; from a running one, off in 1 and on in 2.
    let on = if off { 1 } else { 2 };
    // Stopped, the ignition on and the count out, by waiting: at once from an off start with no wait lamp.
    let waited = if off && w == 0 { 1 } else { w + on };
    // The first firing from an off start: at once, with the lamp lit, or after the lamp went out.
    let fired = if w == 0 { unlit } else { lit.min(w + unlit) };
    // A manual's engine can stall `stall.stop` steps after it began to run: after the firing, or from the start.
    let begun = if off { fired } else { 0 };
    let stall = params.engine.as_ref().map(|engine| stall_after(params, engine, starter.lock, off));
    let held = u64::from(self.starter_held);
    let p = u64::from(self.preheat);
    match (self.ignition, self.engine) {
        (false, _) => {
            if off { held } else { 1 }
        }
        (true, EngineState::Running) if off => {
            if self.fires_here(params, starter.lock) { fired } else { fired + 1 }
        }
        (true, EngineState::Running) => held,
        (true, EngineState::Turning { turned, wait_lit: true }) if p == 0 => {
            (w + on).max(u64::from(turned) + on - 1)
        }
        (true, EngineState::Turning { turned, wait_lit: false }) => {
            let first = stall.as_ref().map_or(waited, |stall| waited.min(begun + stall.turn));
            u64::from(turned).saturating_sub(1) + first
        }
        (true, _) if p > 0 => (w + on).saturating_sub(p),
        (true, _) => match stall {
            Some(stall) if begun + stall.stop < waited => {
                begun + stall.stop + u64::from(!self.could_stall(&stall, starter.lock))
            }
            _ => waited,
        },
    }
}

/// Whether this running state is the one the firing step leaves: the starter held with its lock met, the clutch
/// not holding, and the engine at the firing's speed: a manual's stall speed, since `step` sets `speed.max(stall)`
/// and the starter is slower (§3.2); an automatic's 0.
fn fires_here(&self, params: &DrivetrainParams, lock: StarterLock) -> bool {
    let speed = params.engine.as_ref().map_or(0.0, |engine| engine.stall_rpm * RPM);
    self.starter_held
        && self.gearbox_meets(lock)
        && self.clutch_slot_met(lock)
        && !self.held
        && self.engine_speed == speed
}

/// Under the clutch lock, a step that turned the engine had the pedal down, so it took the asked slot, or neutral
/// with reverse asked while the car rolled.
fn clutch_slot_met(&self, lock: StarterLock) -> bool {
    match self.gearbox {
        GearboxState::Lever { taken, asked } if lock == StarterLock::Clutch => {
            taken == asked || (taken == Gear::Neutral && asked == Gear::Reverse)
        }
        _ => true,
    }
}

/// Whether this stopped state can be the stall `stall` allows at its soonest: under load, with a slot taken; or
/// coasting, where a starter held with the clutch lock met would have turned the engine in the same step.
fn could_stall(&self, stall: &Stall, lock: StarterLock) -> bool {
    let slot = matches!(self.gearbox, GearboxState::Lever { taken, .. } if taken != Gear::Neutral);
    (stall.loaded && slot) || (stall.coasting && (!slot || !self.starter_held || lock != StarterLock::Clutch))
}
```

Free functions in the same file:

```rust
/// How soon a manual's engine can stall after it begins to run, in steps of running: `stop`, the first step that
/// can end stalled, under load (`loaded`) or coasting (`coasting`); `turn`, the first that can end with the starter
/// turning again.
struct Stall {
    stop: u64,
    turn: u64,
    loaded: bool,
    coasting: bool,
}

/// `Stall` from the table: from idle in neutral at a running start, or from the stall speed just after firing,
/// with neutral under the neutral lock and perhaps a slot under the clutch lock, whose pedal was down.
fn stall_after(params: &DrivetrainParams, engine: &Engine, lock: StarterLock, off: bool) -> Stall {
    let (Some(clutch), Some(gearbox)) = (params.clutch.as_ref(), params.gearbox.as_ref()) else {
        return Stall { stop: 1, turn: 1, loaded: true, coasting: true };
    };
    let inertia = engine.inertia_kgm2;
    let stall = engine.stall_rpm * RPM;
    let from = if off { stall } else { engine.idle_rpm * RPM };
    // The accelerator up gives the least torque, since the full torque is never below zero.
    let torque = engine_torque(engine, from, 0.0);
    let coast_end = from + speed_gained(torque, inertia);
    let coast = below(coast_end, stall);
    let lowest = if off && lock == StarterLock::Clutch {
        // A slot kept from the turn needs no fit: the clutch let in slips its whole torque against the engine.
        from + speed_gained(torque - clutch.max_torque_nm, inertia)
    } else {
        // A slot taken in this step must fit: its side at most the window below the engine.
        let window = gearbox.window_rpm * RPM;
        let side = from - window;
        if torque < 0.0 && window < 2.0 * speed_gained(-torque, inertia) {
            // A narrow window and an engine that slows by itself: a clutch half let in may do more, so the least
            // the step can leave.
            side + speed_gained(torque, inertia)
        } else {
            clutch_tick(from, side, torque, clutch.max_torque_nm, inertia).speed
        }
    };
    let loaded = below(lowest, stall);
    if coast || loaded {
        return Stall { stop: 1, turn: if coast { 1 } else { 2 }, loaded, coasting: coast };
    }
    // The first step can leave the clutch holding a slot. In the second, the engine is put at the side, which the
    // car's speed may make anything: it can stall under load. Coasting, only if a speed the first step leaves dies
    // by itself.
    let coasting = dies_alone(engine, lowest.min(coast_end).max(stall), CEILING);
    Stall { stop: 2, turn: if coasting { 2 } else { 3 }, loaded: true, coasting }
}

/// Whether an engine left anywhere from `low` to `high` can end the next step below its stall speed by itself, the
/// accelerator up and the clutch passing nothing. A speed plus what its torque adds is linear between the holding
/// table's points and the governor's two bends, so those and the two ends are the speeds to try.
fn dies_alone(engine: &Engine, low: f32, high: f32) -> bool {
    let stall = engine.stall_rpm * RPM;
    let idle = engine.idle_rpm * RPM;
    let gain = engine.governor_nm_per_rad_s;
    let knee = if gain > 0.0 { idle - engine.governor_max_nm / gain } else { idle };
    engine
        .holding_torque_nm
        .iter()
        .map(|point| point[0] * RPM)
        .chain([knee, idle, low, high])
        .filter(|speed| (low..=high).contains(speed))
        .any(|speed| below(speed + speed_gained(engine_torque(engine, speed, 0.0), engine.inertia_kgm2), stall))
}

/// Below `stall`, or within one part in 100,000 of it, where the step's own rounding could still stall the engine.
fn below(speed: f32, stall: f32) -> bool {
    speed < stall + 1e-5 * speed.abs().max(stall)
}
```

`gearbox_meets` is plan 2's (764-772). `engine_torque`, `speed_gained` and `clutch_tick` are today's (`mod.rs:437-500`).

**The fewest steps.** `on` is 1 from an off start and 2 from a running one. `waited` is 1 from an off start with no wait lamp, else `w + on`. `fired` is `unlit` with no wait lamp, else min(`lit`, `w + unlit`). `begun` is `fired` from an off start and 0 from a running one.

| State | Fewest steps | How the steps reach it |
|---|---|---|
| any, at zero steps | only `Drivetrain::new(params, at_start)` | the start itself |
| ignition off | off start: 1 with the starter held, else 0; running start: 1 | the start, or the ignition's press in step 1 |
| running, off start | `fired` for the firing's own state (`fires_here`), else `fired + 1` | the earliest firing leaves exactly that state |
| running, running start | 1 with the starter held, else 0 | the start, or the starter pressed in step 1 |
| a count p above 0 | `w + on − p` | the count is w at the end of step `on` and falls by one a step |
| a lit turn, count out | max(`w + on`, `turned + on − 1`) | as plan 3 |
| an unlit turn | `turned − 1` + min(`waited`, `begun + turn`); an automatic: `turned − 1 + waited` | it begins with the count out: by waiting, or after a stall |
| stopped, ignition on, count out | `begun + stop` if that is below `waited` and the state can be that stall (`could_stall`); `begun + stop + 1` if below `waited` and it cannot; else `waited` | a stall, or the count waited out |

**Why `stall_after` gives these numbers.** The step stalls the engine when a step leaves it below `stall_rpm × RPM` (`mod.rs:264-279`).

- **The first step, coasting.** With the clutch passing nothing, the least it can leave is the engine's own torque with the accelerator up.
- **The first step, under load.** When the clutch is not down, a new slot is taken only if its side lies within the window of the engine (`mod.rs:221-238`). So the side lies at most the window below, and the clutch passes up to its whole torque. Under the clutch lock just after a firing, the slot taken during the turn is kept without a fit. Then the clutch slips its whole torque against the engine.
- **The second step.** If the first step stalls neither way, it can leave the clutch holding the slot. In the second step, `turn_engine` puts a held engine at the side, and the car's speed can make that any speed: under load it can stall. Coasting, it can stall then only if a speed the first step leaves dies by itself. `dies_alone` tries every bend of that line.
- **The new turn.** A stall under load leaves a slot taken and the clutch up. The starter needs neutral or the clutch down, so it turns one step later at the soonest. A coasting stall with the lock met lets it turn in the same step.
- **The stopped state at the soonest stall** must be that stall's. A stall under load leaves a slot taken. After a coasting one, a starter held with the clutch lock met would have turned the engine in the same step, so that state needs a step more.
- **Rounding.** `below` counts a speed within one part in 100,000 of the stall speed as a stall, so a stall the step's own rounding reaches is never refused.

**What it gives.** AUTOMATIC is the sedan's table with its starter (0.8 s: 48 steps, no wait lamp). MANUAL is `tests/vehicles/manual.toml`'s (the clutch lock, 1.0 s, 250 rpm, `wait_s` 3.0, factor 3.0: 60 steps, 180 lit, a count of 180). M1, M2 and A0 to A2 are plan 3's (329-330). W is M2 with the engine's `governor_max_nm` at 10.

| Table, lock, steps unlit, lit, count | Start | Running at `fired`, only as fired | Stopped, ignition on, count 0 | Unlit `Turning { k, false }` |
|---|---|---|---|---|
| AUTOMATIC, P or N, 48, 48, 0 | off | 48, in P or N | from 1 | from k |
| MANUAL, clutch, 60, 180, 180 | off | 180, at 400 rpm | from 181, any gear | from k + 180 |
| MANUAL | running | | a slot taken from 2; neutral from 3 | from k + 2 |
| M1, neutral, 3, 9, 6 | off | 9 | from 7 | from k + 6 |
| M1 | running | | a slot taken from 2; neutral from 3 | from k + 2 |
| M2, clutch, 3, 6, 12 | off | 6 | a slot taken from 7; neutral from 8 | from k + 7 |
| M2 | running | | a slot taken from 2; neutral from 3 | from k + 2 |
| W, clutch, 3, 6, 12 | off | 6 | from 7, any gear | from k + 6 |

The test vehicle's engine, as `stall_after` computes it: from idle (83.78 rad/s), the first step leaves at least 68.07 rad/s under load and 82.11 coasting, both above the stall speed (41.89), so it stalls in step 2 under load and turns in step 3. From the stall speed it leaves 26.18 under the neutral lock and 20.43 under the clutch lock: a stall in step 1 under load, a turn in step 2. W's engine coasts from its stall speed to 41.26: a coasting stall in step 1, and a turn in the same step.

**The review's cases.**

- The off-start sedan after one step with the ignition and the starter: `Turning { 1, false }` passes. `Turning { 2, false }` is refused with "the start needs 2 ticks of its attempt, and 1 have run", and `Turning { 47, false }` with "the start needs 47 ticks of its attempt, and 1 have run".
- After 300 steps of nothing and a step 301 holding the reset, the ignition and the starter, the attempt began at 301 and one step has run: the same three answers, in the same words.
- The just-fired sedan moved from P to D or R at step 48 is refused with "the start needs 49 ticks of its attempt, and 48 have run". In N it passes. At 49, D and R pass.
- The off-start test vehicle running at 800 rpm at step 180 with the starter held: refused, "needs 181". At 400 rpm it passes.
- From a running start, the test vehicle's unlit one-step turn: refused at 1 and 2, accepted at 3.

**How it was checked before it was written.** Python models of the start, outside the repository, compared the bound with the fewest steps found by breadth-first search:

- **The automatic:** every whole state, all four selectors, at every depth. Seven tables (3, 3, 0; 3, 9, 6; 3, 6, 12; the sedan's 48, 48, 0; 60, 180, 180; 1, 1, 0; 2, 3, 1), both starts: no difference.
- **The manual:** the gear in four kinds, and the engine's three first-step facts as inputs. Seven tables, both locks, and every one of the 36 combinations of facts: 504 cases, 1,794,816 states, no difference. Also the test vehicle at full size and M1 and M2 with their own facts: 2,165,472 states, no difference.
- **The facts:** a brute force of the step's own f32 arithmetic finds the same earliest stall and turn as `stall_after` on the test vehicle and W, both locks, both starts.
- **Soundness:** on 4,800 random tables (three seeds), `stall_after`'s first-step bound and `dies_alone` never claimed a stall later than the brute force found one.

Step 3's tests make these checks on the real step.

**Exact where, and its limits** (reading 15).

- **What is exact.** The thresholds equal the fewest steps for every combination of ignition, engine state, count, starter, gear and clutch hold. That holds on every automatic, and on the manuals that meet four conditions. The shipped test vehicle, M1, M2 and W meet them.
- **The running speed.** A running engine's speed after its first step is held to its range, as today, not to the speeds that many steps can reach.
- **The four conditions**, each a case where the bound may accept a state a step or two early:
  - (a) the clutch must hold the engine at its stall speed: `engine_torque(stall, 0) ≤ max_torque_nm`;
  - (b) the window must be at least twice what the engine loses by itself in a step; below that, a clutch half let in may do more than the bound tries;
  - (c) the engine may die by itself only from speeds the first step can reach; `dies_alone` tries up to `CEILING`;
  - (d) the window must be at least 1 rpm, so that an f32 speed of the car can place a side in it.
- **The test.** Step 3's `every_shipped_manual_table_meets_the_bounds_conditions` fails on any vehicle file of the repository that breaks one, so no shipped vehicle is restored with a looser bound unseen.
- **Why not exact for every table.** That would need a search over the inputs at each restore, and the inputs are continuous.
- **Not changed here.** `check` accepts a lever with a slot taken that is not the one asked, which no step makes (a gap from T-2204). Step 3's tests never build that state. §14 proposes a follow-up, unfiled.

**Where it runs, and the dependency; no overflow, no panic:** plan 3's (224-226). The step-0 refusal names no number.

## 3.10 The game: changes

**Part H of `game/tests/controls.gd`** (1252-1272), with plan 2's MISC1 (1246):

- Before the statement at 1259-1262, which holds the take: `if not _expect("H: no control holds %s" % _named(_pad(JOY_BUTTON_MISC1)), _holder(_named(_pad(JOY_BUTTON_MISC1)), ["fault_list"]) == ""): return`.
- The take at 1260: `_takes("H", "fault_list", _pad(JOY_BUTTON_MISC1))`.
- The press loop at 1263: `["fault_list", _pad(JOY_BUTTON_MISC1)]`.
- The hint at 1267-1268: `"Take over the replay [F14]   Close [F13 · Extra button 1]"`. The list names an input by its declared words (`texts.csv:323`), with no-break spaces inside the name, as it names the right stick today.

**Part N, item 3, "The file N1 writes,"** now reads: "In step 1's red run, N1 runs on today's code, so its `files/n-before.json` is what today's page writes; it is copied to `$B/n-F0.json`. Step 6's run must write the same file, byte for byte (`cmp`): `settings.gd` writes the file with sorted keys (349), and this task does not edit it. A difference is a stop and a report." Plan 2's step-6 command (1698) is that rule.

**`game/tests/engine_start.gd`, part I:** "wait 40 ticks" becomes, both times, a wait on the simulation's tick. Note `t = _tick()` when the phase is first seen, then wait until `_tick() >= t + 40`. A new helper does it: `_sim_ticks(count)` waits physics frames until the simulation's tick has moved `count` past the tick read at the call, and fails the part after `count * 10` frames. `_ticks` counts frames, not ticks (`controls.gd:2379-2384`). Part J's checks on the ticks seen live and replayed stay as plan 3 has them.

## 4. The steps, in order: changes

**Step 0.**

- **Item 2, the neighbours:** T-2222, T-2236 and T-2088 must each be in review or done; T-2321, T-2322 and T-2325 already are. So must any simulator task started since whose work log names a file of §5, or whose build changes sim-core. Otherwise stop and report. Then compare against "The facts that changed": snapshot 11 and protocol 13, 38 drives, 23 scenes, and the hunks of §5. Write each difference, with the neighbour's handoff line that explains it, to `$B/neighbours.txt`. A difference no handoff explains is a stop.
- **Item 3, the scripts:** write `$S/game.sh`, `$S/bracket.sh` and `$S/selftest.sh` as §8 gives them, `$S/added-F0-expected.txt` as plan 3's §8, and `$S/fp.sh` as plan 2's (2043-2061). Then run `bash $S/selftest.sh $B/selftest > $B/selftest.txt 2>&1; echo exit=$?`. It must print `SELFTEST OK 33 cases` and exit 0; otherwise stop and report.
- Items 10 and 13: plan 3's.

**Step 2,** in addition to plan 3's two tests:

- **`drivetrain/tests.rs`, `plain()` (76-92):** after the engine's speeds, `table.starter.as_mut().unwrap().speed_rpm = Some(0.5);`. Its doc ends "…and an idle next to nothing, and a starter slower still."
- **`drivetrain/params_tests.rs`, `each_number_is_held_to_its_limits_from_both_sides` (207-322):** the stall row (219-224) accepts `vec![]`, as idle's does, with the comment "Its smallest, the least number above zero, is the engine's: `the_smallest_stall_speed_is_the_engines_and_no_starter_turns_below_it`."
- **New, in `params_tests.rs`:** `the_smallest_stall_speed_is_the_engines_and_no_starter_turns_below_it`. On `manual()`, the stall speed and the starter's speed both at `f32::from_bits(1)`: `refused` with the words `drivetrain.starter.speed_rpm must be below drivetrain.engine.stall_rpm, found {least} against {least}`, formatted as the check formats them. The words are the starter's, so the engine's own bound took the least number. Then the stall speed at `f32::from_bits(2)`: `Ok(())`.
- **`drivetrain/tests.rs`, `CORNERS` (917-990):**
  - `LEAST` becomes `[f32; 4]`, with `f32::from_bits(4)` added. Its doc reads "The smallest number above zero, and the three after it."
  - `speeds()` gains `table.starter.as_mut().unwrap().speed_rpm = Some(stall.next_down());` after the engine's line, with the comment "The starter as fast as it may be: just below the stall speed." So the smallest and the largest corners also hold the starter at both ends.
  - The first corner is `[|t| speeds(t, [LEAST[1], LEAST[2], LEAST[3]]), |t| speeds(t, MOST)]`, and the second's first entry is `|t| speeds(t, [LEAST[1], LEAST[2], MAX_RPM])`. Every other use of `LEAST[0]` stays.
- `keeps_its_numbers_finite` asserts `table.check()` for every corner (879), so each corner table must pass the check. Plan 3's `the_starter_turns_below_the_stall_speed` stays.

**Step 3,** replacing plan 3's step 3 tests where named, the others kept:

- **`the_named_starts_are_accepted_or_refused`:** plan 3's rows stay.
- **`the_start_is_bounded_by_its_attempts_ticks`**, through `check` and `check_steps`, in place of plan 3's table (310-323). At zero steps a refusal has the step-0 words; any other has "the start needs".

  | Table and start | State | Steps: refused, accepted |
  |---|---|---|
  | AUTOMATIC, off | `Drivetrain::new(table, Off)` | none, 0 |
  | AUTOMATIC, off | stopped, ignition off, in R; in N; in D | 0, 1 each |
  | AUTOMATIC, running | `new(table, Running)`; the same in D | none, 0; 0, 1 |
  | AUTOMATIC, off | `Turning { 1, false }` | 0, 1 |
  | AUTOMATIC, off | `Turning { 2, false }`; `Turning { 47, false }` | 1, 2; 46, 47 |
  | AUTOMATIC, off | running, starter held, in P; in N | 47, 48 |
  | AUTOMATIC, off | running, starter held, in D; in R | 48, 49 |
  | AUTOMATIC, off | running, let go, in P | 48, 49 |
  | MANUAL, off | running, starter held, `Neutral` taken and asked, 400 rpm; the same with `Forward(1)` taken and asked | 179, 180 |
  | MANUAL, off | the first at 800 rpm; let go; held; `Neutral` taken with `Forward(1)` asked | 180, 181 |
  | MANUAL, off | stopped, ignition on, count 180; count 179 | 0, 1; 1, 2 |
  | MANUAL, running | stopped, ignition on, count 180 | 1, 2 |
  | MANUAL, off | `Turning { 1, false }`, count 0; `Turning { 2, true }`, count 0 | 180, 181 |
  | MANUAL, off | stopped, ignition on, count 0, `Neutral`; `Forward(1)` | 180, 181 |
  | MANUAL, running | stopped, ignition on, count 0, `Forward(1)` taken and asked | 1, 2 |
  | MANUAL, running | the same with `Neutral` | 2, 3 |
  | MANUAL, running | `Turning { 1, false }`, count 0, `Neutral` | 2, 3 |
  | M2, off | stopped, count 0, `Forward(1)`; `Neutral` | 6, 7; 7, 8 |
  | M2, off | `Turning { 1, false }`, count 0 | 7, 8 |
  | M1, off | stopped, count 0, starter let go, `Neutral`; `Turning { 1, false }` | 6, 7 |
  | M1, running | stopped, count 0, `Forward(1)`; `Neutral`, starter let go | 1, 2; 2, 3 |
  | W, off | stopped, count 0, `Neutral`; `Turning { 1, false }` | 6, 7 |

  "Held" in the MANUAL row is the clutch's hold (`held` true) with a slot taken.
- **`a_manual_reaches_each_threshold_and_not_a_step_sooner`** (new), on the real `step`, with plan 2's input helpers:
  - MANUAL, running start. Step 1: lever "1", clutch up, accelerator up, the car at the speed whose side for the first gear is half the window below idle (from `total_ratio` and the test's radius). Step 2: the same at speed 0. After it: stopped, ignition on, `Forward(1)` taken and asked, accepted at 2 and refused at 1. Step 3: clutch down and the starter held: `Turning { 1, false }`, accepted at 3 and refused at 2.
  - M2, off. Step 1: the ignition pressed, the starter held, clutch down, lever "1"; steps 2 to 6 the same without the press: running at 6 with `Forward(1)`, accepted at 6 and refused at 5. Step 7: clutch up, the starter let go, speed 0, accelerator up: stopped with `Forward(1)`, accepted at 7 and refused at 6. Step 8: clutch down, the starter held: `Turning { 1, false }`, accepted at 8 and refused at 7.
  - W, off, as M2 with the lever in neutral throughout. Step 7: clutch down, the starter held, accelerator up: the engine coasts below its stall speed and the starter turns at once, `Turning { 1, false }`, accepted at 7 and refused at 6.
  - AUTOMATIC, off. The ignition in step 1 and the starter from step 1, in P: running at 48, accepted at 48 and refused at 47. The same with N pressed, the brake held, in step 1: running in N at 48, accepted at 48.
- **`every_shipped_manual_table_meets_the_bounds_conditions`** (new): every vehicle file under `data/vehicles/` and `crates/sim-core/tests/vehicles/` whose drivetrain, or a variant's, is manual. Today that is `manual.toml` alone. For its table, and each lock it could carry:
  - (a) `engine_torque(engine, stall, 0.0) <= clutch.max_torque_nm`;
  - (b) for both starts, except a firing under the clutch lock: not `torque < 0.0 && window < 2.0 * speed_gained(-torque, inertia)`, at the start's speed;
  - (c) for both starts, `stall_after`'s `stop` is 1 or its `coasting` is false;
  - (d) `gearbox.window_rpm >= 1.0`.

  A failure says "{file}: the restore bound is not exact for this table: {condition}".
- **`the_restore_check_accepts_every_start_the_ticks_reach`**, the soundness search: plan 3's (325-332), with W added to its tables.
- **`on_an_automatic_the_start_is_refused_exactly_where_no_tick_reaches_it`:** plan 3's (333), except that the grid holds each state in each of P, R, N and D. So at every depth from 0 to the search's deepest + 2, `check` and `check_steps(e)` accept a grid state exactly when the search reached it within e steps. At depth 0 only `Drivetrain::new` is reached.
- **The seeded walk** stays (plan 3's 334), W among its tables, printing the table, the start, the seed and the step of a failure.
- **`crates/sim-core/src/lib.rs`, `a_start_its_attempt_could_not_reach_is_refused`,** in place of plan 3's cases (335-338). Each case is a real simulation's state, changed by `drivetrain_mut()` (`vehicle/mod.rs:223`) with `set_selector` (`drivetrain/mod.rs:370-380`), `set_engine_speed` and plan 2's `set_start`. For each refused case, `Sim::from_snapshot` gives `SnapshotError::Corrupt` holding the words named, and `restore` into another running simulation fails and leaves its `snapshot()` byte for byte as before. Each accepted case restores.
  - The sedan, `engine_at_start = Some(EngineAtStart::Off)`, before any step: accepted. Then the selector set to R, to N and to D: each refused, "no step of the attempt has run". The same with `Some(EngineAtStart::Running)`: accepted, and in D refused the same way.
  - The off-start sedan after one step with the ignition and the starter: accepted. Then `Turning { 2, false }`, refused with "the start needs 2 ticks of its attempt, and 1 have run", and `Turning { 47, false }`, refused with "the start needs 47 ticks of its attempt, and 1 have run".
  - The same after 300 steps of nothing and a step 301 holding the reset, the ignition and the starter: the same three cases, the same words.
  - The off-start sedan after 48 steps, the ignition in step 1 and the starter from step 1, in P: running, accepted. The selector set to N: accepted. To D, and to R: each refused, "the start needs 49 ticks of its attempt, and 48 have run". After step 49, the starter still held: D and R accepted.
  - The manual test vehicle, off, after one step of the ignition: accepted; the count set to 179, refused (plan 3's). After 180 steps, the ignition in step 1, the starter and the clutch down from step 1: running at 400 rpm, accepted. `set_engine_speed` to 800 rpm in rad/s: refused, "the start needs 181 ticks of its attempt, and 180 have run". After step 181, at 800 rpm: accepted.
  - The manual running from the start, the lever in neutral and the clutch up. After one step and after two: `set_start(true, false, None, 0, false)` and `set_engine_speed(0.0)` give stopped, ignition on, count 0: refused, "the start needs 3 ticks of its attempt". After three steps: accepted. Plan 3's count-180 case stays.
- **`crates/sim-core/tests/drivetrain_alone.rs:60`:** plan 3's comment. `abs`, `min`, `max` and `contains` are all `stall_after`, `dies_alone` and `below` use.

**Step 6:** the table is plan 3's. `checks.md`'s rows are at 79-98 at 06:31Z, `drive_help_bindings.tscn` the last, and the rows are the same checks. Part N's file follows §3.10's byte rule, with plan 2's command (1698).

**Step 8.**

- **Item 5, the faults put in on purpose:** plan 3's list (373-382), the last entry replaced, and five added.
  - **The `before` test in `change()` removed:** the controls check fails. Its first FAIL line is predicted in part C, since `_every_button` (757-789) gives Wipers every gamepad button from 0 up, and the starter holds button 7, the left stick, by default. The predicted line is `CONTROLS FAIL C: Wipers hears button 7: refused: the note "…", not "…"; …`, the expected note naming the starter. The builder records the run's actual first FAIL line in the handoff. If it is another, the handoff says which, and part N's own refusal (N2: the left stick to `look_left_mirror`) is not claimed as the catch.
  - **`check_steps`' step-0 rule removed:** the stopped sedan in D at 0, in `the_start_is_bounded_by_its_attempts_ticks` and in the `lib.rs` test.
  - **`fires_here` without `gearbox_meets`:** the sedan running in D at 48, in both tests.
  - **`fires_here` without its speed:** the manual at 800 rpm at 180.
  - **`could_stall` without the slot (`stall.loaded` alone):** M2 stopped in neutral at 7, and the running start's at 2.
  - **`dies_alone` always true:** the running start's `Turning { 1, false }` at 2.
- **Item 6, phase A:** plan 3's.
- **Item 10:** `project/work/T-2206.md:9`, item 2, read again at 06:58Z: "The spec lists new events (a gear taken or refused, the engine started or stalled) … this task's plan says whether it sends them." This task sends `EngineStarted` and `StarterRefused`. The comment for T-2206 says that the stall's and the gears' events stay T-2206's. Read it again before writing; if item 2 changed, the comment says so.

## 5. The files: changes

- **Edited, Rust:** plan 3's, and `crates/sim-core/src/drivetrain/tests.rs` and `params_tests.rs` for the fixtures of step 2.
- **Never touched:** `game/tests/instruments.gd`, `exercise.gd` and `practice_profile_text.gd`; T-2307's road and simulation files: road-network's `lib.rs`, `locate.rs` and `tests.rs`, sim-core's `street.rs`, `street_tests.rs` and `route.rs`, and the page `sim-world/README.md`; T-2321's, T-2322's and T-2088's traffic files.
- **Shared files:** preserve T-2307's hunks in `main.gd`, `rewind_finish.gd`, `drive.md` and `checks.md`, T-2325's in `checks.md` (the instruments row), and T-2088's in sim-core's `lib.rs`, wherever their handoffs name them. This task edits those files around their hunks.

## 6. The module boundaries: changes

- **The drivetrain** gains `check_steps`, taking the steps as a number and its own `EngineAtStart`: it knows no judge and no tick. **The vehicle** passes them on. **The simulation** works out the steps, as only it knows the attempt.
- **Security:** a snapshot passes the shape, the age and the firing step of §3.6. The limits are reading 15's.
- **Sizes, estimated after:** `drivetrain/mod.rs` about 860 (the module about 1,240), `vehicle/mod.rs` about 555, `lib.rs` about 610. All under the 1,500 guide.

## 7. The documentation: changes

**Measured** at 06:42Z on 2026-12-13, on the owner's laptop (arm64, macOS 26.5.2), with `nix develop --command bash -c "cd project-tracker && node --import tsx ../.git/claude-handover-2026-12-06/sim-extra/T-2250/scripts/pagesize.ts <pages>"`. Node runs only inside `nix develop`. Budget 20,000.

| Page | Counted characters | Left |
|---|---|---|
| sim-rules/README | 19,993 | 7 |
| sim-game/README | 19,767 | 233 |
| sim-vehicles/README | 19,304 | 696 |
| sim-core/README | 19,292 | 708 |
| sim-vehicles/description | 16,132 | |
| sim-game/checks | 16,104 | |
| sim-game/controls | 15,753 | |
| sim-vehicles/drivetrain | 12,926 | |
| sim-game/drive | 12,726 | |
| modules | 11,823 | |
| sim-rules/faults | 11,179 | |
| sim-core/messages | 9,200 | |
| sim-traffic/messages | 4,986 | |

Step 7 measures each page again after its edit, with the same command, and records the command, the machine and the time. No generated block is edited by hand.

- **`docs/driving-simulator/modules.md`,** the drivetrain's contract (144-161), besides plan 2's edits (1935-1938):
  - Exposes (149): "`Drivetrain` (`new`, `step`, `selector`, `view`, `check`, `check_steps`)".
  - "How it is replaced" (155-158): "It keeps the view, the check of a restored state with its bound on the steps the attempt has run (`check_steps`, given those steps and the start), and the table."
- **`docs/driving-simulator/sim-vehicles/drivetrain.md`, "Its limits":** plan 3's sentence is replaced by: "The check of a restored state's age is exact on the shipped vehicles: the engine fires at its stall speed in a step its lock allowed, and stalls no sooner than its torque, its clutch and its gearbox allow. On a manual of other numbers, in four narrow cases, a state after a stall may pass a step or two early; a test fails if a shipped vehicle enters one. A running engine's speed is held to its range."
- **`docs/driving-simulator/sim-vehicles/description.md`,** after plan 2's refusal (205): "Every `[drivetrain]` table needs its `[drivetrain.starter]`, and so does a variant that gives a `[drivetrain]`. A file written before the starter is refused until it gains one: `lock` and `time_s`, and `speed_rpm` on a manual ([the drivetrain](drivetrain.md))."
- **`docs/driving-simulator/sim-rules/README.md`** (98 at 06:42Z, after T-2322): plan 2's edit, "42 recorded drives, 24 with faults and 18 clean", keeps the line's length, within the 7 left.
- **`docs/driving-simulator/sim-game/checks.md`:** plan 2's row goes after `drive_help_bindings.tscn`'s (98 at 06:31Z).
- Every other edit of plans 2 and 3's §7 stays.

## 8. The baseline gate: changes

**What was tried.** On 2026-12-13 at 06:24Z, `selftest.sh` below built a fake checkout in a scratch folder and ran `game.sh` and `bracket.sh` in it. It used stand-ins for nix (writing the dirty-tree warning to stderr, as the real one does), rustc, cargo, sort, grep, `run.sh`, `quiet.sh`, `power.sh`, `baseline.py` and `added.py`. It printed `SELFTEST OK 33 cases`. The same selftest against plan 3's two scripts printed `SELFTEST FAIL: 10 of 33 cases`. Nine of those ended in OK where a failure was due: the filter failing, the sort failing, the tag unwritable, rustc failing, rustc without its release line, an unreadable game file, the fingerprint failing before and after, and the tree changing during the run. The tenth failed with other words.

**One bracket, phase B and F0's expected report:** plan 3's, but each step that prepares evidence must succeed, and the tag is checked after it is written.

**`$S/game.sh`** (replaces plan 3's):

```bash
#!/bin/bash
# game.sh <label> <check> <frames> <log|run> [option...]: one check of the game without a screen, from driving-simulator/,
# its options after -- (checks.md: --fps=120 for the drawing check). "run" makes a fresh folder under local/checks; for
# row_gone its replay is first written there by its example, which must succeed. The run passes only when the game
# exits 0 and prints the scene's own OK line (its name in capitals, then OK) and no FAIL line of it; when the game's
# inputs and the compiler, each read whole, are the same before and after; when the tree's fingerprint (fp.sh) is the
# same before and after; and when the pack is F0's before and after. A step that cannot be done is a failure. Prints
# GAME OK or GAME FAIL with the reason and exits 0 or 1; exits 2 on a wrong call, 3 when another build or the gate runs.
set -uo pipefail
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
mkdir -p "$B/game" || exit 2
out=$B/game/$check-$label.txt
if [ -e "$out" ]; then echo "game.sh: $out exists; a retry takes another label" >&2; exit 2; fi
if ! said=$(bash "$T2250/quiet.sh" 2>&1); then
  printf '%s\n' "$said"
  echo "game.sh: not started: another build or the gate runs"
  exit 3
fi
fail() { echo "GAME FAIL $label $check: $*" | tee -a "$out"; exit 1; }
# The game's files and run.sh, hashed, then the compiler's version, which must name its release. Any command failing
# fails the whole.
inputs() {
  local files version
  files=$(cd "$R/driving-simulator" && find game -type f \( -name '*.gd' -o -name '*.tscn' -o -name '*.godot' \) \
    -not -path 'game/.godot/*' | LC_ALL=C sort) || return 1
  [ -n "$files" ] || return 1
  (cd "$R/driving-simulator" && printf '%s\n' "$files" | xargs shasum -a 256 && shasum -a 256 run.sh) || return 1
  version=$(cd "$R" && nix develop --command rustc -vV 2> /dev/null) || return 1
  printf '%s\n' "$version" | grep -q '^release: ' || return 1
  printf '%s\n' "$version"
}
# The tree's fingerprint (fp.sh): 64 hex digits, or a failure.
tree() {
  local fp
  fp=$(bash "$here/fp.sh") || return 1
  [[ $fp =~ ^[0-9a-f]{64}$ ]] || return 1
  printf '%s\n' "$fp"
}
cd "$R/driving-simulator" || exit 2
echo "# check $check, label $label, frames $frames, form $form, options: $*; machine $(uname -mrs)" > "$out" || exit 2
tree0=$(tree) || fail "the tree's fingerprint could not be taken before the run"
echo "# started $(date -u +%Y-%m-%dT%H:%M:%SZ); tree $tree0" >> "$out"
[ -f "$B/district.network-F0" ] || fail "no copy of F0's pack: bracket.sh F0 comes first"
cmp -s "$PACK" "$B/district.network-F0" || fail "the pack differs from F0's before the run"
inputs > "$B/game/$check-$label-inputs-before.txt" || fail "the game's inputs or the compiler could not be read before the run"
t0=$(date +%s)
if [ "$form" = run ]; then
  mkdir -p local/checks || fail "no folder local/checks"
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
inputs > "$B/game/$check-$label-inputs-after.txt" || fail "the game's inputs or the compiler could not be read after the run"
tree1=$(tree) || fail "the tree's fingerprint could not be taken after the run"
if grep -qE "^$name FAIL" "$out"; then fail "$(grep -E "^$name FAIL" "$out" | tail -1)"; fi
[ "$code" = 0 ] || fail "the game exited $code"
ok=$(grep -E "^$name OK( |$)" "$out" | tail -1)
[ -n "$ok" ] || fail "no line '$name OK': out of frames, or another scene ran"
cmp -s "$B/game/$check-$label-inputs-before.txt" "$B/game/$check-$label-inputs-after.txt" \
  || fail "the game's inputs changed during the run"
[ "$tree0" = "$tree1" ] || fail "the tree changed during the run: $tree0 before, $tree1 after"
cmp -s "$PACK" "$B/district.network-F0" || fail "the pack differs from F0's after the run"
echo "GAME OK $label $check: $ok; wall $((t1 - t0)) s; tree $tree1" | tee -a "$out"
```

**`$S/bracket.sh`** (replaces plan 3's):

```bash
#!/bin/bash
# bracket.sh <label>: one bracket of the baseline (plan 4, §8), captured into a folder of its own, drives-<label>-<n>,
# made at the start with the first number free: no try reuses a folder or a record. The manifest; the build of
# sim-server and district-gen and the district's pack; the executable's sha256 with its one build id, and the pack's
# sha256; the capture of every recorded drive, which must pass; the executable and the pack again; the manifest again;
# then added.py's report, which must run through and be exactly the one expected: for F0, added-F0-expected.txt beside
# this script; for a later label, F0's report and the four drives of T-2205 as new. A step that cannot be done is a
# failure, and no record, report or tag is written from a failed command. Prints "BRACKET OK <label> drives-<label>-<n>
# ..." and writes <label>-<n> to bracket-<label>.tag, or prints "BRACKET FAIL <label>: <why>" and exits 1. Only F0
# copies the pack; to take F0 again after the world changed, rename district.network-F0 first.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd -P)
R=$(cd "$here/../../../../.." && pwd -P)
B=$R/.git/claude-handover-2026-12-06/sim-extra/T-2205/build
T2250=$R/.git/claude-handover-2026-12-06/sim-extra/T-2250/scripts
M=$R/driving-simulator/Cargo.toml
EXE=$R/driving-simulator/target/debug/sim-headless
PACK=$R/driving-simulator/local/worlds/district.network
NEW="engine-refused-in-gear engine-stall-and-start engine-start engine-wait-lamp"
label="${1:?bracket.sh <label>}"
mkdir -p "$B" || { echo "BRACKET FAIL $label: no folder $B"; exit 1; }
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
grep -qE '^[0-9a-f]{64} [0-9]+ files$' "$B/bracket-$tag-fp.txt" || fail "the manifest's fingerprint line"
cd "$R" || fail "no checkout at $R"
nix develop --command cargo build --manifest-path "$M" -p sim-server -p district-gen > "$B/bracket-$tag-build.txt" 2>&1 \
  || fail "the build (bracket-$tag-build.txt)"
nix develop --command cargo run --manifest-path "$M" -q -p district-gen -- "$R/driving-simulator/data/worlds/district.toml" \
  "$PACK" > "$B/bracket-$tag-pack.txt" 2>&1 || fail "the pack (bracket-$tag-pack.txt)"
if [ ! -f "$B/district.network-F0" ]; then
  [ "$label" = F0 ] || fail "no copy of the pack from F0"
  cp -p "$PACK" "$B/district.network-F0" || fail "the copy of F0's pack"
fi
cmp -s "$PACK" "$B/district.network-F0" || fail "the pack differs from F0's"
# The executable's sha256, its one build id and the pack's sha256. Any command failing fails the record.
record() {
  local exe id pack
  exe=$(shasum -a 256 "$EXE") || return 1
  id=$(grep -aoE 'sim-core/0\.1\.0\+[0-9a-f]{16}' "$EXE" | LC_ALL=C sort -u) || return 1
  pack=$(shasum -a 256 "$PACK") || return 1
  printf '%s\n%s\n%s\n' "${exe%% *}" "$id" "${pack%% *}"
}
record > "$B/bracket-$tag-before.txt" || fail "the record of the executable and the pack"
[ "$(wc -l < "$B/bracket-$tag-before.txt" | tr -d ' ')" = 3 ] || fail "not exactly one build id (bracket-$tag-before.txt)"
nix develop --command python3 -B project/reviews/T-2151/baseline/baseline.py capture "$cap" \
  > "$B/bracket-$tag-capture.txt" 2>&1 || fail "the capture: $(tail -1 "$B/bracket-$tag-capture.txt")"
record > "$B/bracket-$tag-after.txt" || fail "the record of the executable and the pack after the capture"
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
[ $? -le 1 ] || fail "the filter of added.py's error stream"
{ [ "$code" -le 1 ] && [ ! -s "$added.err.rest" ]; } || fail "added.py did not run through (exit $code; added-$tag.txt.err)"
if [ "$label" = F0 ]; then
  want=$here/added-F0-expected.txt
  [ -s "$want" ] || fail "no expected report $want"
else
  [ -f "$B/added-F0.txt" ] || fail "no added.py report from F0"
  want=$B/added-$tag-expected.txt
  { cat "$B/added-F0.txt" && for d in $NEW; do echo "$d: in neither table (a new drive)"; done; } > "$want" \
    || fail "the expected report"
fi
LC_ALL=C sort "$added" > "$added.sorted" || fail "sorting added.py's report"
LC_ALL=C sort "$want" > "$added.wanted" || fail "sorting the expected report"
cmp -s "$added.sorted" "$added.wanted" || fail "added.py's report is not the one expected: diff added-$tag.txt.wanted added-$tag.txt.sorted"
if [ "$label" = F0 ]; then cp "$added" "$B/added-F0.txt" || fail "the copy of F0's report"; fi
fp=$(cut -d' ' -f1 "$B/bracket-$tag-fp.txt") && exe=$(sed -n 1p "$B/bracket-$tag-before.txt" | cut -c1-16) \
  && id=$(sed -n 2p "$B/bracket-$tag-before.txt") && pack=$(sed -n 3p "$B/bracket-$tag-before.txt" | cut -c1-16) \
  || fail "the summary of the records"
printf '%s\n' "$tag" > "$B/bracket-$label.tag.new" && mv -f "$B/bracket-$label.tag.new" "$B/bracket-$label.tag" \
  || fail "the tag bracket-$label.tag could not be written"
[ "$(cat "$B/bracket-$label.tag" 2> /dev/null)" = "$tag" ] || fail "the tag bracket-$label.tag does not hold $tag"
echo "BRACKET OK $label drives-$tag tree $fp exe $exe $id pack $pack at $(date -u +%Y-%m-%dT%H:%M:%SZ)"
```

**`$S/selftest.sh`** (new). Its argument is a folder that must not exist. Its cases, each with the exit code and words it must end with:

- **Brackets, in this order:** F2 before F0; the manifest failing (an unreadable file); no build id; a failed capture; `added.py` raising an error; the filter failing; the sort failing; a report one line off; F0 passing; the tag path a folder; F2 one line off; F2 passing.
- **Then the folders:** 12 capture folders, one per try, and the tags F0-8 and F2-4.
- **The game:** an OK; an option after `--`; exit 1 after an OK line; a FAIL line; no line; another scene's OK line; a game file changed; the pack changed; `row_gone`'s example failing; `row_gone` passing; a label used again (exit 2); a wrong form (exit 2); another build running (exit 3); rustc failing; rustc without its release line; rustc changing between the reads; an unreadable `.tscn`; the fingerprint failing before the run; the fingerprint failing after it; the tree changing during the run.

```bash
#!/bin/bash
# selftest.sh <new folder>: game.sh and bracket.sh, copied from beside this script, run on a fake checkout made in the new
# folder, with stand-ins for nix, rustc, cargo, sort, grep, run.sh, quiet.sh, power.sh, baseline.py and added.py. Each
# case has its own label and must end with the exit code and the words plan 4's §8 gives it. Prints "SELFTEST OK <n>
# cases" and exits 0, or names each case that ended otherwise and prints "SELFTEST FAIL", exit 1.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd -P)
T=${1:?selftest.sh <new folder>}
mkdir "$T" || { echo "selftest.sh: $T exists or cannot be made"; exit 2; }
T=$(cd "$T" && pwd -P)
S=$T/.git/claude-handover-2026-12-06/sim-extra/T-2205/scripts
B=$T/.git/claude-handover-2026-12-06/sim-extra/T-2205/build
Q=$T/.git/claude-handover-2026-12-06/sim-extra/T-2250/scripts
D=$T/driving-simulator
P=$T/project/reviews/T-2151/baseline
mkdir -p "$S" "$Q" "$T/bin" "$T/state" "$D/crates/a" "$D/data" "$D/game/tests" "$D/local/worlds" "$D/target/debug" \
  "$P/added-T-2202" || exit 2
cp "$here/game.sh" "$here/bracket.sh" "$here/fp.sh" "$here/added-F0-expected.txt" "$S/" || exit 2
echo a > "$D/crates/a/f"; echo d > "$D/data/d"; echo '[workspace]' > "$D/Cargo.toml"; echo lock > "$D/Cargo.lock"
echo 'extends Node' > "$D/game/main.gd"; echo '[gd_scene]' > "$D/game/tests/smoke.tscn"
echo pack-bytes > "$D/local/worlds/district.network"
ID='x sim-core/0.1.0+0123456789abcdef y'
printf '%s' "$ID" > "$D/target/debug/sim-headless"
printf '#!/bin/bash\nexit "${FAKE_BUSY:-0}"\n' > "$Q/quiet.sh"
printf '#!/bin/bash\nexit 0\n' > "$Q/power.sh"
cat > "$T/bin/nix" << 'EOF'
#!/bin/bash
while [ "$1" != --command ]; do shift; done; shift
echo "warning: Git tree '/fake' is dirty" >&2
exec "$@"
EOF
cat > "$T/bin/rustc" << 'EOF'
#!/bin/bash
n=$(cat "$FAKE_STATE/rustc" 2> /dev/null || echo 0); echo $((n + 1)) > "$FAKE_STATE/rustc"
case "${FAKE_RUSTC:-}" in
  fail) exit 1 ;;
  noversion) echo rustc; exit 0 ;;
  changes) if [ "$n" -ge 1 ]; then printf 'rustc 1.2\nrelease: 1.2\n'; exit 0; fi ;;
esac
printf 'rustc 1.1\nrelease: 1.1\n'
EOF
cat > "$T/bin/cargo" << 'EOF'
#!/bin/bash
last=${!#}
case "$1 $*" in
  build*) exit 0 ;;
  *--example*) [ "${FAKE_EXAMPLE:-ok}" = ok ] || exit 1; echo replay > "$last" ;;
  run*) echo pack-bytes > "$last" ;;
esac
EOF
cat > "$T/bin/sort" << 'EOF'
#!/bin/bash
if [ -n "${FAKE_SORT_FAIL:-}" ]; then for a in "$@"; do case "$a" in *added-*) exit 2 ;; esac; done; fi
exec /usr/bin/sort "$@"
EOF
cat > "$T/bin/grep" << 'EOF'
#!/bin/bash
if [ -n "${FAKE_GREP_FAIL:-}" ]; then for a in "$@"; do case "$a" in *"is dirty"*) exit 2 ;; esac; done; fi
exec /usr/bin/grep "$@"
EOF
cat > "$D/run.sh" << 'EOF'
#!/bin/bash
for a in "$@"; do case "$a" in res://tests/*.tscn) c=${a#res://tests/}; c=${c%.tscn} ;; esac; done
name=$(printf '%s' "$c" | tr 'a-z_' 'A-Z ')
case "${FAKE_MODE:-ok}" in
  ok) echo "$name OK $*" ;;
  exit1) echo "$name OK"; exit 1 ;;
  failline) echo "$name FAIL at a step"; exit 1 ;;
  none) ;;
  other) echo "$name CHANGE OK" ;;
  touchgame) echo '# changed' >> game/main.gd; echo "$name OK" ;;
  touchtree) echo b >> crates/a/f; echo "$name OK" ;;
  locktree) chmod 000 crates/a/f; echo "$name OK" ;;
  pack) echo other >> local/worlds/district.network; echo "$name OK" ;;
esac
EOF
cat > "$P/baseline.py" << 'EOF'
import os, sys
os.makedirs(sys.argv[2], exist_ok=True)
open(os.path.join(sys.argv[2], 'a.csv'), 'w').write('x\n')
print('1 drives captured')
sys.exit(int(os.environ.get('CAP_EXIT', '0')))
EOF
cat > "$P/added-T-2202/added.py" << 'EOF'
import os, sys
if os.environ.get('ADDED_MODE') == 'crash':
    raise RuntimeError('boom')
lines = open(os.environ['ADDED_FILE']).read() if os.environ.get('ADDED_FILE') else ''
sys.stdout.write(lines)
sys.exit(1 if lines else 0)
EOF
chmod +x "$T/bin/"* "$D/run.sh" || exit 2
F0=$T/state/f0.txt; OFF=$T/state/off.txt; F2=$T/state/f2.txt; F2OFF=$T/state/f2off.txt
cp "$S/added-F0-expected.txt" "$F0"
sed '$d' "$F0" > "$OFF"
{ cat "$F0"; for d in engine-refused-in-gear engine-stall-and-start engine-start engine-wait-lamp; do
  echo "$d: in neither table (a new drive)"; done; } > "$F2"
sed '$d' "$F2" > "$F2OFF"
passed=0; failed=0
# case <name> <exit> <words> <env...> -- <script> <args...>
case_() {
  local name=$1 want=$2 words=$3; shift 3
  local envs=()
  while [ "$1" != -- ]; do envs+=("$1"); shift; done; shift
  rm -f "$T/state/rustc"
  local got code
  got=$(env PATH="$T/bin:$PATH" FAKE_STATE="$T/state" ${envs[@]+"${envs[@]}"} bash "$S/$@" 2>&1); code=$?
  if [ "$code" = "$want" ] && printf '%s\n' "$got" | /usr/bin/grep -qF -- "$words"; then
    passed=$((passed + 1))
  else
    failed=$((failed + 1))
    echo "CASE FAIL $name: exit $code, wanted $want with '$words'; it said: $got"
  fi
}
# The brackets, F0's pack copy first made by one of them.
case_ b-f2-first 1 "no copy of the pack from F0" -- bracket.sh F2
chmod 000 "$D/crates/a/f"
case_ b-manifest 1 "the manifest" -- bracket.sh F0
chmod 644 "$D/crates/a/f"
printf 'no id here' > "$D/target/debug/sim-headless"
case_ b-record 1 "the record of the executable and the pack" -- bracket.sh F0
printf '%s' "$ID" > "$D/target/debug/sim-headless"
case_ b-capture 1 "the capture" CAP_EXIT=1 -- bracket.sh F0
case_ b-crash 1 "added.py did not run through" ADDED_MODE=crash -- bracket.sh F0
case_ b-filter 1 "the filter of added.py's error stream" FAKE_GREP_FAIL=1 ADDED_FILE="$F0" -- bracket.sh F0
case_ b-sort 1 "sorting added.py's report" FAKE_SORT_FAIL=1 ADDED_FILE="$F0" -- bracket.sh F0
case_ b-f0-off 1 "is not the one expected" ADDED_FILE="$OFF" -- bracket.sh F0
case_ b-f0-ok 0 "BRACKET OK F0 drives-F0-8 " ADDED_FILE="$F0" -- bracket.sh F0
mkdir "$B/bracket-F2.tag"
case_ b-f2-tag 1 "the tag bracket-F2.tag does not hold F2-2" ADDED_FILE="$F2" -- bracket.sh F2
rm -r "$B/bracket-F2.tag"
case_ b-f2-off 1 "is not the one expected" ADDED_FILE="$F2OFF" -- bracket.sh F2
case_ b-f2-ok 0 "BRACKET OK F2 drives-F2-4 " ADDED_FILE="$F2" -- bracket.sh F2
tags=$(cat "$B/bracket-F0.tag" "$B/bracket-F2.tag" 2> /dev/null | tr '\n' ' ')
folders=$(cd "$B" && ls -d drives-F0-* drives-F2-* | wc -l | tr -d ' ')
if [ "$tags" = "F0-8 F2-4 " ] && [ "$folders" = 12 ]; then passed=$((passed + 1)); else
  failed=$((failed + 1)); echo "CASE FAIL b-folders: tags '$tags', $folders capture folders, wanted 'F0-8 F2-4 ' and 12"; fi
# The game.
case_ g-ok 0 "GAME OK g-ok smoke: SMOKE OK" -- game.sh g-ok smoke 900 log
case_ g-fps 0 "-- --fps=120" -- game.sh g-fps drawing 900 log --fps=120
case_ g-exit1 1 "the game exited 1" FAKE_MODE=exit1 -- game.sh g-exit1 smoke 900 log
case_ g-failline 1 "SMOKE FAIL at a step" FAKE_MODE=failline -- game.sh g-failline smoke 900 log
case_ g-none 1 "no line 'SMOKE OK'" FAKE_MODE=none -- game.sh g-none smoke 900 log
case_ g-other 1 "no line 'EXERCISE OK'" FAKE_MODE=other -- game.sh g-other exercise 900 log
case_ g-game 1 "the game's inputs changed during the run" FAKE_MODE=touchgame -- game.sh g-game smoke 900 log
echo 'extends Node' > "$D/game/main.gd"
case_ g-pack 1 "the pack differs from F0's after the run" FAKE_MODE=pack -- game.sh g-pack smoke 900 log
echo pack-bytes > "$D/local/worlds/district.network"
case_ g-example 1 "the example that writes its replay failed" FAKE_EXAMPLE=fail -- game.sh g-example row_gone 900 run
case_ g-run 0 "GAME OK g-run row_gone: ROW GONE OK" -- game.sh g-run row_gone 900 run
case_ g-again 2 "exists; a retry takes another label" -- game.sh g-ok smoke 900 log
case_ g-form 2 "the form is log or run" -- game.sh g-form smoke 900 window
case_ g-busy 3 "not started: another build or the gate runs" FAKE_BUSY=1 -- game.sh g-busy smoke 900 log
case_ g-rustc 1 "the compiler could not be read before the run" FAKE_RUSTC=fail -- game.sh g-rustc smoke 900 log
case_ g-release 1 "the compiler could not be read before the run" FAKE_RUSTC=noversion -- game.sh g-release smoke 900 log
case_ g-rustc-moved 1 "the game's inputs changed during the run" FAKE_RUSTC=changes -- game.sh g-rustc-moved smoke 900 log
chmod 000 "$D/game/tests/smoke.tscn"
case_ g-unreadable 1 "the compiler could not be read before the run" -- game.sh g-unreadable smoke 900 log
chmod 644 "$D/game/tests/smoke.tscn"
chmod 000 "$D/crates/a/f"
case_ g-tree-before 1 "the tree's fingerprint could not be taken before the run" -- game.sh g-tree-before smoke 900 log
chmod 644 "$D/crates/a/f"
case_ g-tree-after 1 "the tree's fingerprint could not be taken after the run" FAKE_MODE=locktree -- game.sh g-tree-after smoke 900 log
chmod 644 "$D/crates/a/f"
case_ g-tree-moved 1 "the tree changed during the run" FAKE_MODE=touchtree -- game.sh g-tree-moved smoke 900 log
echo a > "$D/crates/a/f"
if [ "$failed" = 0 ]; then echo "SELFTEST OK $passed cases"; exit 0; fi
echo "SELFTEST FAIL: $failed of $((passed + failed)) cases"
exit 1
```

The words "the compiler could not be read" are the end of `game.sh`'s message "the game's inputs or the compiler could not be read …", which an unreadable game file also gives.

## 10. What the neighbours meet: changes

| Task | State at 06:53Z | What it meets |
|---|---|---|
| T-2321 | review (since 06:13Z) | Changed sim-core's `traffic.rs` and `traffic_tests.rs` and three sim-traffic pages; every drive kept its bytes but the final state hash. Not edited here. |
| T-2322 | review (since 06:38Z) | Tests only, in `scenarios.rs` and `traffic_tests.rs`; the rules overview left at 7 counted characters. This task's line there keeps its length. |
| T-2325 | review (since 06:24Z) | Changed `game/tests/instruments.gd` and `checks.md`'s instruments row. Its hunk in `checks.md` stays; its check runs at F0 and F2 as any other. |
| T-2088 | in progress (since 06:39Z) | Edits sim-core's `lib.rs`, the traffic files and the instrument cluster's game files. F0 waits for its handoff; its hunks in `lib.rs` stay, and this task finds its lines there by their text. |
| T-2222, T-2236 | todo | The build waits for both (step 0 item 2). |

The rows of plan 3's §10 for T-2276, T-2307, T-2296 and T-2107 with T-2179 stay. Plan 3's T-2321 and T-2325 rows are replaced by these.

## 11. What the builder reads again before the first edit: additions

- `crates/sim-core/src/drivetrain/mod.rs` 207-279 and 421-500; `params_tests.rs` 205-322; `drivetrain/tests.rs` 76-92 and 876-990.
- `game/tests/controls.gd` 652-672, 757-789, 1252-1272, 2241-2242 and 2379-2423; `game/settings.gd` 1-5 and 340-350.
- The work logs of T-2088, T-2321, T-2322 and T-2325.

## 12. What is left out

Plan 3's: the stall's and the gears' events stay T-2206's, confirmed at 06:58Z (step 8 item 10).

## 13. What the builder does not decide by itself: additions

- **Readings 13, 15 to 20,** as §0.
- **The exactness test.** If `every_shipped_manual_table_meets_the_bounds_conditions` fails on a vehicle file, the builder stops and reports the file and the condition. Loosening the bound, or changing the table, is not its choice.
- **The selftest.** If it does not print `SELFTEST OK 33 cases`, nothing else runs.
- **Part N's file.** If the bytes differ at step 6, the builder stops and reports both files.
- **The mutation's first failure.** It records it as it falls; a first failure elsewhere than predicted is reported, not hidden.

## 14. For the coordinator: changes

- **The bound's scope** (reading 15): exact in the counts, the starter, the lock and the gear on every shipped vehicle and every automatic, which tests hold. A running engine's speed after its first step is held to its range, as the spec's restore rule asks (1143-1145). If the reviewer asks for a speed envelope as well, that is a new rule on the engine's acceleration over n steps, a task of its own.
- **A follow-up, not filed:** `check` accepts a lever with a slot taken that is not the slot asked, which no step makes (a gap from T-2204). The words for it would be "a lever's taken slot is the one asked, or neutral".
- **Shared files:** add T-2325's hunk in `checks.md` and T-2088's in `lib.rs`. T-2088 is building now, so F0 waits for it, as for T-2222 and T-2236.
- **Budgets:** the rules overview has 7 counted characters left since T-2322 (06:38Z).
- **Size** stays l.

## Appendix: the files read, with their sha256

The first 16 hex digits of each file's sha256, taken at 2026-12-13 06:53Z: 189 files. A file only searched with `grep` is not listed. The changed files are the work of T-2088, T-2107, T-2321, T-2322 and T-2325, and were read again.

**Changed since plan 3's appendix** (10):

```
4d0df2dc04c2d688 docs/driving-simulator/sim-game/checks.md
85ca0db967c33adf docs/driving-simulator/sim-rules/README.md
8eecd7fa051e07ab driving-simulator/crates/sim-core/src/lib.rs
e7d807ffc522ac51 driving-simulator/crates/sim-server/tests/scenarios.rs
9f237278eaa934ab driving-simulator/game/instruments.gd
19c9aa0af90b3f01 driving-simulator/game/tests/instruments.gd
b3c7bd0839e11f73 project/tasks/T-2325.md
e7edc745c4d60ed6 project/work/T-2107.md
5dfc37c33cf07552 project/tasks/T-2321.md
0431363d4e4f3e54 project/work/T-2321.md
```

**Read for plan 4, not in plan 3's appendix** (5):

```
731f7e4eb92ad1c9 project/reviews/T-2205/plan-3.md
8eb6f7906a890465 project/reviews/T-2205/plan-3.answer.json
01a22a88d5e9ffa7 project/tasks/T-2322.md
fbde1b0bf8da8171 project/work/T-2322.md
bec55aec26f667ea project/work/T-2325.md
```

**The other 174 files** keep the hashes of plan 3's appendix: its two lists (`project/reviews/T-2205/plan-3.md:664-702`), then plan 2's (`project/reviews/T-2205/plan-2.md:2554-2730`).
