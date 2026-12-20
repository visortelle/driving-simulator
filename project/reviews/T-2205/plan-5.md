# Plan: T-2205, the engine is started with a key (plan 5)

## What changed from plan 4

Plan 4's review (Codex gpt-6.3-astra at max, verdict revise, confidence high) is `project/reviews/T-2205/plan-4.answer.json` (sha256 `7e6b8f60608945d5`), read in full. One line per point. Every file:line below was read again on 2026-12-13 between 07:46Z and 09:53Z.

**The design, weighed before any patch** (the coordinator's question):

- **Recorded starter ticks** (the tick the starter was first held, the firing or stall tick, compared for consistency): set aside. Whether a recorded stall can follow a recorded firing is the same torque question, and the ticks are new drivetrain state that an edited file writes as easily (snapshot 11 to 12, the bridge, the protocol's view).
- **Phases from the counts, with no torque:** set aside. From a running start the test vehicle cannot stall before tick 3, while table L (a window wider than idle) stalls in tick 1. Counts alone cannot tell the two apart without refusing L's real saves or admitting the reviewer's tick-2 stall.
- **Refusing what cannot be proven:** set aside. Key frames fall every 300 ticks (`replay.rs:25`) and a reset can come in any tick, so saves exist at every age of an attempt; a refused reachable state is a refused real save.
- **Kept: the analytic bound, rebuilt on what an attempt has** (§3.6). The car stands in the attempt's first tick, the drivetrain steps before the physics, and the stall test is the step's own strict one. Every threshold and window is the step's own arithmetic at the speeds where it bends, given the radius as a plain number. Python searches of the step on 11 tables found it equal in every class, and the windows equal but for two named exceptions. Step 3's tests make the same comparison on the real step.

**Disagreements**

1. **The first tick: met.** In the attempt's first tick every gear's side is 0 (`vehicle/mod.rs:87-88,227-237`; `lib.rs:375-383`, then `physics.step()` at 418), so a slot is taken with the clutch let in only where idle fits the window. On the test vehicle from a running start: a stall with a slot taken from tick 3, a neutral stop from 4, an unlit turn from 4. Reverse is taken in tick 1 with the clutch down; a rolling R request later leaves N taken and is accepted.
2. **The tick after the firing: met.** One tick after the earliest firing, a running engine lies between its stall speed and what the whole clutch and the accelerator can add: 41.8879 to 81.88791 rad/s on the test vehicle. 800 rpm (83.7758) is refused at 181 and accepted nowhere in the tests. The positive witness is the real tick-181 state: neutral, the accelerator down, 56.8879 rad/s. The window is one range for every gear: §3.6 says a speed inside it may be one no step leaves with that gear, with an example, and no test accepts such a state.
3. **The strict stall test: met.** A single speed worked out as the step works it out is compared as the step compares it, strictly below the stall speed (`drivetrain/mod.rs:273`). The rounding band is used only for a range's least value found at its bends, and as the windows' pad. Z, Z− and Z+ (M2 with `governor_max_nm` 17.5, 17.49 and 17.51) test the boundary and both neighbours: at 7, Z and Z+ do not coast below the stall speed, and Z− does.
4. **The runner: met.** `game.sh` tells grep's no-match (1) from a failed scan (2 or more), for the FAIL lines and for the OK line. `runc.sh` takes the tree's fingerprint before it writes a record, refuses one that is not 64 hex digits, and leaves no closing line when a fingerprint fails or moves (§8). `selftest.sh` has 44 cases; 7 fail on plan 4's `game.sh` and plan 2's `runc.sh`.

**Missing**

1. **Real-simulation regressions: met.** Step 3's `lib.rs` test reaches each accepted state by real input, from creation and after a late reset: the first loaded stall (3), the first neutral stop (4) and the first unlit turn (4), each refused one tick sooner. Also reverse taken in tick 1 and its stall, a rolling R request, and the tick after the firing. Each refusal goes through both entry points, byte for byte.
2. **Thresholds against an independent search: met.** `the_restore_bound_is_the_steps_own` searches the real step on MANUAL, M1, M2, W, Z, Z−, Z+, MN, WN, L and Q. Every reached state must be accepted, each class's earliest tick must equal the bound's, and each window's ends must equal the searched extremes, two named exceptions aside. So a class admitted a tick early, or a window wider than the steps' speeds, fails it: the false acceptances of plan 4's review. The seeded walk stays the soundness check, its first tick at rest. The drivetrain page claims only what the search holds (§7).
3. **`plain()`: met.** The starter's line goes after the engine's last use (`drivetrain/tests.rs:84`) and before `clutch(&mut table)` (85).
4. **The mutation: met.** In place of `has_engine()`: `least_steps` given no stalls for a manual. `a_start_its_attempt_could_not_reach_is_refused` catches it (the real stall at tick 3 refused, "needs 182"), and so does the search test.
5. **F0's tagged manifest: met.** Phase A compares `$B/$f0.manifest`, after `cmp` against `$B/F0.manifest` (§4, step 8). The selftest covers failed scans and failed fingerprints (§8).
6. **No migration: unchanged.** Plan 2's refusals of `FORMAT_VERSION - 1` and `PROTOCOL_VERSION - 1` stay. `project/work/T-2206.md:9`, item 2, read again at 09:22Z, still names the stall's and the gears' events.

**Risks**

1. **Neighbours: rechecked at 10:01Z.** T-2088 (07:40Z) and T-2269 (08:10Z) are in review. T-2279 started building at 09:44Z and shares the bridge, `texts.csv` and three pages (`drive.md`, `checks.md`, the sim-game README) with this task. Versions 11 and 13 and the 38 drives are unchanged; there are 25 scenes, with T-2269's `zebra_follows_road` and T-2279's `contact_details`. The build waits for T-2222, T-2236 and T-2279 (step 0, item 2).
2. **Isolation: met.** The radius comes down as a number (`driven_radius_m`, `vehicle/params.rs:467`). The check runs only on restore: at most 69 speeds a range (32-point tables) and four ranges. Nothing new runs in a tick.
3. **The required table:** unchanged (plan 4's §7, `description.md`; both readers' refusals).
4. **The controls' order:** unchanged: plan 4's §3.10 (part H's MISC1 holder check and full hint, part N's byte comparison), step 0's item 13 (the F0 run), and plan 3's part C (both window sizes, the six layout cases).
5. **The bridge's skipped states:** unchanged (plan 4's §3.10, part I's tick waits and part J's overlap checks).
6. **Tight overviews: recounted at 08:41Z** (§7). The rules overview still has 7 counted characters left.

**Verified entries.** The appendix is hashed again at 10:01Z: 201 files, 20 changed since plan 4's appendix, 12 new. `selftest.sh` ran again at 09:52Z on the scripts of §8: `SELFTEST OK 44 cases`. The Python model, searches and sweeps of §3.6 ran on 2026-12-13 between 08:00Z and 09:30Z, outside the repository. They are not evidence for the build; step 3's tests are.

## How to read plan 5

Plan 5 is plan 4 (`project/reviews/T-2205/plan-4.md`, sha256 `36a12ab8d34e791c`) with the changes below. A section not named here is plan 4's, and where plan 4 points to plan 3 or plan 2, theirs. A changed section is given whole, or as the exact edit. The line numbers of an earlier plan are those of its file. The header is unchanged: level key; the planner Claude Opus 5.5 at max in Fable's place; the builder Codex gpt-6.3-astra at max; a Claude model reviews the change, since the owner deferred the cross-review; nobody approves or commits.

**When the build starts:** as plan 4 (43). T-2088 is now in review; the build waits for T-2222, T-2236 and T-2279.

## The facts that changed since plan 4

- **Fingerprints** (the command of `project/reviews/T-2151/baseline/README.md:16`, in `driving-simulator/`, 170 files each):
  - 08:43Z and 09:18Z: `d735fb2c2b8efa8ed4387c60a834b009a30d6be685319f54777f796ca1d6f830`. Since plan 4's `f56af7d1…` (06:53Z): T-2088's round in sim-core (its handoff: `23019da1…` to `e3437ad9…`), then T-2269's check in road-network's `lib.rs` and `tests.rs`.
  - 09:47Z: `f21a3cd234646d5c2970a058a62a46d8cfe37609bb9c272cb7f3309476756fa6`. T-2279, building since 09:44Z, changed `crates/sim-core/tests/exercise.rs` and `texts.rs` (09:46Z).
  - 10:01Z: `be6628bbab063f7a1f0311cc8687ae811f778784fc12f6cce11701095ad0abb5`. T-2279 had also changed the bridge (`crates/godot-bridge/src/lib.rs`), `data/text/texts.csv` and `game/texts.gd`, and the pages `drive.md`, `checks.md`, `settings.md` and the sim-game README.
- **Versions and counts** at 09:52Z: snapshot 11 (`snapshot.rs:19`), protocol 13 (`codec.rs:19`), 38 drives (`data/scenarios/*.toml`), 25 check scenes: `zebra_follows_road.tscn` (T-2269) and `contact_details.tscn` (T-2279, 09:49Z) are new.
- **`lib.rs`** after T-2088: `check` 151, `judge.check` 170, `now` 373, the reset 375-381, `apply_input` 383, `physics.step()` 418, `restore` 537-538.
- **Neighbours** (the registry at 09:21Z, again at 09:47Z):
  - T-2088, in review since 07:40Z: Codex's round at 07:27Z. "38 drives fresh before and after: every field the same but the final state hash." Its window checks for the cluster are listed, not yet run.
  - T-2269, in review since 08:10Z: a crossing names its lanes and orders its edges (road-network's `lib.rs` check), `game/streets.gd` paints from that order, and a new check `zebra_follows_road` runs headless (run folder, 600). Pages: `sim-world/README.md` (19,921), `sim-game/drive.md`, the sim-game README and `checks.md` (row 93). "38 drives: every path, fault, finish and final tick the same."
  - T-2100, T-2262, T-2265, T-2276 and T-2277, in review: window evidence logged between 07:30Z and 07:40Z. T-2100 edited the sim-game README (behaviour item 38) and `checks.md`.
  - T-2279, "A contact explanation shows both recorded speeds", in progress since 09:44Z. Its plan 4 (`project/reviews/T-2279/plan-4.md`) edits the bridge's fault getters (`crates/godot-bridge/src/lib.rs`), adds a row to `data/text/texts.csv` after `drive.fault_many`, edits `texts.gd`, `fault_list.gd`, both cargo tests and an example, and adds the check `contact_details`, run without a screen. Pages (its §7, 244-260): `drive.md`, `checks.md` (a row after `row_gone`'s), the sim-game README (a rule if it fits, and the check counts at 140) and the sim-traffic README. "No message changes, and neither do the protocol version, the simulation or the data of the recorded drives" (its line 75).
  - T-2321, T-2322, T-2325, T-2307 and T-2296 in review; T-2222, T-2236 and T-2206 todo; T-2107 todo again since 09:39Z (its claim released, waiting for T-2308); T-2179 in progress; T-2204 done.
- **`checks.md`** (16,626 at 08:41Z): the table's rows at 82-102, `drive_help_bindings.tscn` the last; the OK-line rule at 66-67. T-2279 edited it after 09:49Z (its plan: a row after `row_gone`'s), so the builder finds these by their text.
- **`f32::next_down`** builds with the workspace's toolchain (`rust-version` 1.94, `driving-simulator/Cargo.toml:18`): `district-gen/src/tests.rs:1128` uses it.
- **Unchanged since plan 4's appendix:** the drivetrain's `mod.rs`, `params.rs`, `tests.rs` and `params_tests.rs`; `vehicle/mod.rs` and `vehicle/params.rs`; `tests/drivetrain.rs` and `tests/drivetrain_alone.rs`; `snapshot.rs` and `codec.rs`; `modules.md` and `drivetrain.md`; `project/work/T-2206.md`.

## 0. Is the task still worth doing as written

Unchanged from plan 4, except readings 15 and 20, replaced, and reading 21, new. §13 lists them again.

15. **A manual's stall is timed from its own tables.** For each stopped or turning state, the bound takes the first tick a stall can leave it, from the engine's torque, the clutch and the gearbox's window. The car stands in the attempt's first tick and may have any speed after it (§3.6). The bound refuses no state the steps reach. On the eleven test tables, which include the only manual the repository ships, it equals the fewest ticks a search of the real step finds, and a test holds that for every shipped manual. On other tables, in the cases §3.6 names, a state may pass before the steps can reach it.
20. **The firing tick and the next are checked whole.** At the earliest firing tick a running engine must be the firing's own state (plan 4). One tick later its speed must lie in the first window. From a running start its speed lies in the windows of ticks 1 and 2, and no clutch holds in tick 1. A window is one range for every running state at its step, whatever the gear.
21. **The attempt begins at rest.** Creation and a reset leave the body at rest, and the drivetrain steps before the physics, so the attempt's first tick sees every gear's side at 0. After it the bound takes any car speed: the body's speed is the physics', which the drivetrain does not know.

## 3.6 The check of a restored state: the start's age (replaces plan 4's §3.6 in full)

Plan 3's §3.6 up to "Why the three last rows" (111-141) stays, with plan 4's change: its clutch row (132) calls `clutch_slot_met`. The call in `State::check` is plan 3's (145-149), after `judge.check` (`lib.rs:170`). `Vehicle::check_steps`, beside `check` (`vehicle/mod.rs:135`), passes the driven wheels' radius as `apply_input` passes it to `step` (251):

```rust
/// Refuses a drivetrain its attempt's `steps` cannot reach (the drivetrain's `check_steps`).
pub fn check_steps(&self, params: &VehicleParams, steps: u64) -> Result<(), String> {
    self.drivetrain.check_steps(
        &params.drivetrain,
        params.engine_at_start.unwrap_or_default(),
        params.driven_radius_m(),
        steps,
    )
}
```

**What an attempt has.** `Vehicle::new` builds the body standing, with no velocity, and `reset` sets its linear and angular velocity to zero (`vehicle/mod.rs:87-88,227-237`). `Sim::step` resets first, then applies the input with the body's forward speed, and steps the physics last (`lib.rs:375-383,418`); nothing steps the physics before the first tick. So the attempt's first tick sees the car at 0 m/s and every gear's side at 0 (`gear_side`, `drivetrain/mod.rs:432-434`). From the second tick the speed is what the physics left. The drivetrain does not know it, so the bound takes any speed.

**The drivetrain's check,** in `drivetrain/mod.rs` beside `check`:

```rust
/// Refuses a state its attempt's `steps` cannot reach from `Drivetrain::new(params, at_start)`, the car standing in
/// the attempt's first step and at any speed after it. `radius_m` is the driven wheels' radius, as `step` is given it.
/// Called after `check`, so the state is one a step leaves.
pub fn check_steps(
    &self,
    params: &DrivetrainParams,
    at_start: EngineAtStart,
    radius_m: f32,
    steps: u64,
) -> Result<(), String> {
    if steps == 0 {
        return if *self == Drivetrain::new(params, at_start) {
            Ok(())
        } else {
            Err("no step of the attempt has run, and the drivetrain is not the one it starts with".to_string())
        };
    }
    let Some(starter) = params.starter.as_ref() else {
        return Ok(());
    };
    let counts = Counts::new(params, starter, at_start);
    let stalls = params
        .manual()
        .map(|(engine, clutch, gearbox)| Manual { engine, clutch, gearbox }.stalls(starter.lock, &counts, radius_m));
    let least = self.least_steps(&counts, stalls.as_ref(), params, starter.lock);
    if steps < least {
        return Err(format!("the start needs {least} ticks of its attempt, and {steps} have run"));
    }
    match &stalls {
        Some(stalls) if self.engine == EngineState::Running => self.check_first_steps(stalls, &counts, steps),
        _ => Ok(()),
    }
}

/// The fewest steps of the attempt that leave this state, for a state `check` accepts; `stalls` is a manual's.
fn least_steps(&self, counts: &Counts, stalls: Option<&Stalls>, params: &DrivetrainParams, lock: StarterLock) -> u64 {
    let Counts { off, w, on, waited, fired, begun, .. } = *counts;
    let held = u64::from(self.starter_held);
    let p = u64::from(self.preheat);
    match (self.ignition, self.engine) {
        (false, _) => {
            if off { held } else { 1 }
        }
        (true, EngineState::Running) if off => {
            if self.fires_here(params, lock) { fired } else { fired + 1 }
        }
        (true, EngineState::Running) => held,
        (true, EngineState::Turning { turned, wait_lit: true }) if p == 0 => (w + on).max(u64::from(turned) + on - 1),
        (true, EngineState::Turning { turned, wait_lit: false }) => {
            // An unlit turn begins with the count out: by waiting, or after a stall.
            let first = stalls.map_or(waited, |stalls| waited.min(begun + stalls.turn()));
            u64::from(turned).saturating_sub(1) + first
        }
        (true, _) if p > 0 => (w + on).saturating_sub(p),
        (true, _) => stalls.map_or(waited, |stalls| {
            waited.min(begun + stalls.stop(self.taken(), self.starter_held, lock))
        }),
    }
}

/// The slot the lever has taken; neutral for a selector.
fn taken(&self) -> Gear {
    match self.gearbox {
        GearboxState::Lever { taken, .. } => taken,
        GearboxState::Selector(_) => Gear::Neutral,
    }
}

/// Refuses a running engine its first steps of running cannot leave: after a running start's first step no clutch
/// holds, since the car stood; and in a step a window covers, the speed lies in it, to the rounding `extremes` allows.
fn check_first_steps(&self, stalls: &Stalls, counts: &Counts, steps: u64) -> Result<(), String> {
    let running = steps.saturating_sub(counts.begun);
    if !counts.off && running == 1 && self.held {
        return Err("the clutch holds after the attempt's first tick, which began with the car standing".to_string());
    }
    let window = match running {
        1 => Some(stalls.first),
        2 => stalls.second,
        _ => None,
    };
    if let Some((low, high)) = window {
        let rounding = ROUNDING * high;
        if self.engine_speed < low - rounding || self.engine_speed > high + rounding {
            return Err(format!(
                "the engine runs at {} rad/s, and in tick {running} of its running only {low} to {high} rad/s can be",
                self.engine_speed
            ));
        }
    }
    Ok(())
}
```

Free items in the same file:

```rust
/// One part in 100,000: how far the step's own rounding may carry a speed past the value `extremes` finds at the
/// bends.
const ROUNDING: f32 = 1e-5;

/// The attempt's counts, in steps, from the starter's table and the wait lamp.
#[derive(Clone, Copy)]
struct Counts {
    /// The engine was off as the attempt began.
    off: bool,
    /// The wait lamp's count.
    w: u64,
    /// The steps of a turn begun with the lamp out.
    unlit: u64,
    /// The step that leaves the ignition on with a full count: 1 from an off start; from a running one, off in 1 and
    /// on in 2.
    on: u64,
    /// The first step that can leave the engine stopped, the ignition on and the count out, by waiting: at once from
    /// an off start with no wait lamp.
    waited: u64,
    /// The earliest firing from an off start: at once, with the lamp lit, or after the lamp went out.
    fired: u64,
    /// The step the engine began to run: `fired` from an off start, 0 from a running one.
    begun: u64,
}

impl Counts {
    fn new(params: &DrivetrainParams, starter: &Starter, at_start: EngineAtStart) -> Counts {
        let off = at_start == EngineAtStart::Off;
        let w = u64::from(wait_ticks(params));
        let unlit = u64::from(starter_ticks(starter, false));
        let lit = u64::from(starter_ticks(starter, true));
        let on = if off { 1 } else { 2 };
        let fired = if w == 0 { unlit } else { lit.min(w + unlit) };
        Counts {
            off,
            w,
            unlit,
            on,
            waited: if off && w == 0 { 1 } else { w + on },
            fired,
            begun: if off { fired } else { 0 },
        }
    }
}

/// How soon a manual's engine can stall after it began to run, in steps of running, and the speeds its first steps
/// of running leave.
struct Stalls {
    /// The first step that can end stalled with a forward slot taken, the clutch dragging the engine down.
    forward: u64,
    /// The same with reverse taken.
    reverse: u64,
    /// The first that can end stalled with the clutch passing nothing, if one of the first three can.
    coasting: Option<u64>,
    /// The least and the most speed after the first step of running.
    first: (f32, f32),
    /// The same after the second, where it is bounded.
    second: Option<(f32, f32)>,
}

impl Stalls {
    /// The first step that can end with the starter turning the engine again: a step after a stall with a slot taken,
    /// since the lock forbids a turn in that step, or in the step of a coasting stall.
    fn turn(&self) -> u64 {
        let loaded = self.forward.min(self.reverse) + 1;
        self.coasting.map_or(loaded, |coasting| loaded.min(coasting))
    }

    /// The first step that can end stopped with `taken` and the starter `held` or not: a stall with that slot, a
    /// coasting stall, or any stall and a step more to move the lever. A coasting stall with the starter held where the
    /// lock is met turns the engine in the same step: under the clutch lock with a slot taken, which coasts only with
    /// the pedal down, and under the neutral lock in neutral.
    fn stop(&self, taken: Gear, held: bool, lock: StarterLock) -> u64 {
        let first = self.forward.min(self.reverse).min(self.coasting.unwrap_or(u64::MAX));
        let slot = match taken {
            Gear::Neutral => u64::MAX,
            Gear::Reverse => self.reverse,
            Gear::Forward(_) => self.forward,
        };
        let turns_at_once = held && (lock == StarterLock::Clutch) == (taken != Gear::Neutral);
        let coasting = self.coasting.filter(|_| !turns_at_once).unwrap_or(u64::MAX);
        slot.min(coasting).min(first + 1)
    }
}

/// A manual's three tables, for the bound on what its first steps of running can do.
struct Manual<'a> {
    engine: &'a Engine,
    clutch: &'a Clutch,
    gearbox: &'a Gearbox,
}

impl Manual<'_> {
    /// The engine's speed after a step from `speed`, before the stall test: the accelerator at `accelerator`, the
    /// gearbox's side at `side` and the clutch passing at most `limit`, worked out as `turn_engine` works it out.
    fn after(&self, speed: f32, accelerator: f32, side: f32, limit: f32) -> f32 {
        let torque = engine_torque(self.engine, speed, accelerator);
        clutch_tick(speed, side, torque, limit, self.engine.inertia_kgm2).speed.min(CEILING)
    }

    /// The clutch passing nothing.
    fn coast(&self, speed: f32, accelerator: f32) -> f32 {
        self.after(speed, accelerator, 0.0, 0.0)
    }

    /// The least a step can leave: the accelerator up, which gives the least torque since the full torque is never
    /// below zero, and the whole clutch slipping against the engine.
    fn slip(&self, speed: f32) -> f32 {
        self.after(speed, 0.0, -CEILING, self.clutch.max_torque_nm)
    }

    /// The most: the accelerator down, and the whole clutch slipping with the engine.
    fn push(&self, speed: f32) -> f32 {
        self.after(speed, 1.0, CEILING, self.clutch.max_torque_nm)
    }

    /// The least and the most `step` gives from any speed of `low` to `high`. A speed plus what its torque adds is
    /// linear between the torque tables' points, the governor's two bends and the speed where the full torque ends,
    /// so those inside the range and its two ends are the speeds to try: at most 69, with tables of 32 points.
    fn extremes(&self, low: f32, high: f32, step: impl Fn(f32) -> f32) -> (f32, f32) {
        let engine = self.engine;
        let idle = engine.idle_rpm * RPM;
        let gain = engine.governor_nm_per_rad_s;
        let knee = (gain > 0.0).then(|| idle - engine.governor_max_nm / gain);
        engine
            .full_torque_nm
            .iter()
            .chain(&engine.holding_torque_nm)
            .map(|point| point[0] * RPM)
            .chain([idle, engine.max_rpm * RPM])
            .chain(knee)
            .filter(|&speed| low < speed && speed < high)
            .chain([low, high])
            .map(step)
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(least, most), speed| (least.min(speed), most.max(speed)))
    }

    /// When the engine can first stall, and the speeds its first steps of running leave. A running start begins at
    /// idle with the lever in neutral (`Drivetrain::new`). From an off start the engine begins at its stall speed
    /// (§3.2), in neutral under the neutral lock, and under the clutch lock with any slot taken while the pedal was down.
    fn stalls(&self, lock: StarterLock, counts: &Counts, radius_m: f32) -> Stalls {
        let stall = self.engine.stall_rpm * RPM;
        let window = self.gearbox.window_rpm * RPM;
        if counts.off {
            // A slot kept from the turn needs no fit. Under the neutral lock one is taken by its fit alone, and reverse
            // only at a stand, where its side is at most `stand`: the step's own fit test at that side.
            let forward = self.slip(stall) < stall && (lock == StarterLock::Clutch || window > 0.0);
            let stand = gear_side(-STOPPED_SPEED.next_down(), radius_m, total_ratio(self.gearbox, Gear::Reverse));
            let reverse = forward && (lock == StarterLock::Clutch || stall - stand <= window);
            let high = self.push(stall);
            let coasting = if self.coast(stall, 0.0) < stall {
                Some(1)
            } else {
                below(self.extremes(stall, high, |speed| self.coast(speed, 0.0)).0, stall, high).then_some(2)
            };
            // After the first step the clutch may hold, and the next puts a held engine at its side: any speed.
            return Stalls {
                forward: if forward { 1 } else { 2 },
                reverse: if reverse { 1 } else { 2 },
                coasting,
                first: (stall, high),
                second: None,
            };
        }
        // The first step: every side is 0, so a slot is taken with the clutch let in only where idle fits the window.
        let idle = self.engine.idle_rpm * RPM;
        let fits = idle <= window;
        let dragged = self.after(idle, 0.0, 0.0, self.clutch.max_torque_nm);
        let loaded1 = fits && dragged < stall;
        let coast1 = self.coast(idle, 0.0) < stall;
        let low1 = if loaded1 || coast1 {
            stall
        } else if fits {
            self.coast(idle, 0.0).min(dragged)
        } else {
            self.coast(idle, 0.0)
        };
        let high1 = self.coast(idle, 1.0);
        // The second: a slot taken with the pedal down in the first is kept without a fit, and the car may roll at any
        // speed, so the whole clutch can drag the engine down or pull it up.
        let slip2 = self.extremes(low1, high1, |speed| self.slip(speed)).0;
        let coast2 = self.extremes(low1, high1, |speed| self.coast(speed, 0.0)).0;
        let high2 = self.extremes(low1, high1, |speed| self.push(speed)).1;
        let loaded2 = below(slip2, stall, high1);
        let coasting2 = below(coast2, stall, high1);
        // The ignition off in the first step and on in the second: a one-step turn with no wait lamp fires at once.
        let refire = counts.w == 0 && counts.unlit == 1;
        let low2 = if loaded1 || coast1 || loaded2 || coasting2 || refire { stall } else { slip2.min(coast2) };
        // The third: a clutch that held in the second puts the engine at its side, which may be any, so it can stall
        // under load; coasting, only from a speed the second leaves.
        let coasting3 = below(self.extremes(low2, high2, |speed| self.coast(speed, 0.0)).0, stall, high2);
        let loaded = if loaded1 { 1 } else if loaded2 { 2 } else { 3 };
        Stalls {
            forward: loaded,
            reverse: loaded,
            coasting: if coast1 {
                Some(1)
            } else if coasting2 {
                Some(2)
            } else {
                coasting3.then_some(3)
            },
            first: (low1, high1),
            second: Some((low2, high2)),
        }
    }
}

/// Whether a range's least speed `speed` can be a stall: below `stall`, or within the rounding of the range's `top`
/// above it. A single speed worked out as the step works it out is compared strictly, as the step does.
fn below(speed: f32, stall: f32, top: f32) -> bool {
    speed < stall + ROUNDING * top
}
```

`fires_here` and `clutch_slot_met` are plan 4's (141-159), and `gearbox_meets` is plan 2's (764-772). `engine_torque`, `clutch_tick`, `gear_side` and `total_ratio` are today's (`drivetrain/mod.rs:421-515`), and `wait_ticks` and `starter_ticks` are plan 2's (786-792). `Starter` and `StarterLock` come in as plan 2 brings them. Plan 4's `Stall`, `stall_after`, `could_stall`, `dies_alone` and its `below` are not built.

**The fewest steps.** `on`, `waited`, `fired` and `begun` are as `Counts` gives them.

| State | Fewest steps | How the steps reach it |
|---|---|---|
| any, at zero steps | only `Drivetrain::new(params, at_start)` | the start itself |
| ignition off | off start: 1 with the starter held, else 0; running start: 1 | the start, or the ignition's press in step 1 |
| running, off start | `fired` for the firing's own state (`fires_here`), else `fired + 1` | the earliest firing leaves exactly that state |
| running, running start | 1 with the starter held, else 0 | the start, or the starter pressed in step 1 |
| a count p above 0 | `w + on − p` | the count is w at the end of step `on` and falls by one a step |
| a lit turn, count out | max(`w + on`, `turned + on − 1`) | as plan 3 |
| an unlit turn | `turned − 1` + min(`waited`, `begun + turn`); an automatic: `turned − 1 + waited` | it begins with the count out: by waiting, or after a stall |
| stopped, ignition on, count out | min(`waited`, `begun + stop(taken, held, lock)`); an automatic: `waited` | the count waited out, or a stall |
| running, a manual, in step 1 or 2 of its running | its speed in `first` or `second`, to the rounding; in a running start's step 1, no clutch hold | the windows below |

**Why these numbers.** The step stalls the engine when it ends a step strictly below `stall_rpm × RPM` (`turn_engine`, `drivetrain/mod.rs:265-279`, the test at 273).

- **A running start's first step.** The car stands, so every side is 0. A new slot is taken with the pedal short of its bite's end only where idle fits the window (`mod.rs:221-238`); past it, the clutch passes nothing. The accelerator up gives the least torque, so the least the step leaves is `coast(idle, 0)`, or idle dragged by the whole clutch against a side of 0 when idle fits; the most is `coast(idle, 1)`. Each is the step's own arithmetic, compared strictly.
- **The second step.** A slot taken with the pedal down in the first is kept without a fit, and the car may roll at any speed. So the whole clutch can drag the engine down (`slip`) or pull it up (`push`) from anywhere in the first window. `coast` with the accelerator up is the least with no clutch. A range's least comes from its bends, so its stall test allows the rounding.
- **The third step.** In the second step the clutch can hold the engine at its side: from idle up the governor gives nothing, so some accelerator puts the engine's torque near 0. In the third a held engine is put at its side, which the car's speed makes anything, so it can stall under load: `forward` and `reverse` are at most 3. A coasting stall in the third needs a speed the second leaves.
- **After the firing.** The engine runs at its stall speed (§3.2). Under the clutch lock the pedal was down, and the slot taken then is kept, so the whole clutch can drag the engine down or pull it up. Under the neutral lock a slot is taken by its fit alone, and reverse only at a stand, where its side is at most `stand`; `stall − stand ≤ window` is the step's own fit test there. In the second step after the firing a held clutch can put the engine anywhere, so only the first is bounded.
- **A new turn, and the stopped states,** as `turn` and `stop` say. A stall under load leaves a slot taken with the pedal short of its bite's end, so the lock forbids a turn in that step, and the next step can move the lever to any gear. A coasting stall with the starter held where the lock is met turns the engine in the same step.
- **The refire.** From a running start with no wait lamp and a one-step turn, the ignition off in step 1 and on in step 2 fires the engine at its stall speed in step 2. With a wait lamp the turn is lit, and `lit` is above `unlit` (plan 2's refusals, 564 and 567), so it takes at least 2 steps.

**What it gives.** AUTOMATIC is the sedan's table with its starter. MANUAL is `tests/vehicles/manual.toml`'s: the clutch lock, 60 steps unlit, 180 lit, a count of 180. M1 and M2 are plan 3's (329-330). W is M2 with `governor_max_nm` 10. Z, Z− and Z+ are M2 with 17.5, 17.49 and 17.51: at its stall speed Z's engine has no net torque with the accelerator up. MN and WN are M2 and W under the neutral lock. L is M2 with a window of 900 rpm and a clutch of 600 N·m. Q is MANUAL with a one-step turn and no wait lamp.

| Table, lock; steps unlit, lit; count | Start | Running at `fired`, only as fired | Stopped, ignition on, count 0 | Unlit `Turning { k, false }` |
|---|---|---|---|---|
| AUTOMATIC, P or N; 48, 48; 0 | off | 48, in P or N | from 1 | from k |
| MANUAL, clutch; 60, 180; 180 | off | 180, at 400 rpm | from 181, any gear (the count waited out) | from k + 180 |
| M1, neutral; 3, 9; 6 | off | 9 | from 7, any gear (waited) | from k + 6 |
| M2, clutch; 3, 6; 12 | off | 6 | a slot from 7; neutral from 8 | from k + 7 |
| W | off | 6 | from 7, any gear | from k + 6 |
| Z and Z+ | off | 6 | a slot from 7; neutral from 8 | from k + 7 |
| Z− | off | 6 | from 7, any gear | from k + 6 |
| MN, neutral | off | 6 | first from 7; reverse and neutral from 8 | from k + 7 |
| WN, neutral | off | 6 | from 7, but neutral with the starter held from 8 | from k + 6 |
| L | off | 6 | a slot from 7; neutral from 8 | from k + 7 |
| Q; 1, 1; 0 | off | 1 | from 1 (waited) | from k |
| MANUAL, M1, M2, W, Z, Z−, Z+, MN, WN | running | | a slot from 3; neutral from 4 | from k + 3 |
| L | running | | a slot from 1; neutral from 2 | from k + 1 |
| Q | running | | from 2 (waited) | from k + 1 |

The windows, in rad/s:

| Tables | Start | Step 1 of running | Step 2 |
|---|---|---|---|
| MANUAL, M1, M2, W, Z, Z−, Z+, MN, WN | running | 82.10914 to 93.7758 | 56.145203 to 129.10738 |
| Q | running | 82.10914 to 93.7758 | 41.8879 to 129.10738 |
| L | running | 41.8879 to 93.7758 | 41.8879 to 154.10738 |
| MANUAL, M1, M2, MN, Q | off (`fired + 1`) | 41.8879 to 81.88791 | not bounded |
| W, WN | off | 41.8879 to 77.72124 | |
| Z, Z−, Z+ | off | 41.8879 to 78.34624, 78.3454, 78.34707 | |
| L | off | 41.8879 to 106.8879 | |

On the test vehicle from a running start: idle (800 rpm) lies outside the 150 rpm window, so in step 1 a slot is taken only with the clutch past its bite, which passes nothing. Step 1 leaves 82.10914 to 93.7758 and step 2 at least 56.145203, above the stall speed (41.8879). In step 3 a clutch slipping a second time against the standing car leaves 34.61596: the first loaded stall, reached by real input (step 3). Coasting leaves at least 81.1452 in step 2 and 59.61596 in step 3, so it never stalls there. From the stall speed after the firing, the whole clutch drags the engine to 20.429567, a loaded stall in step 181; coasting leaves 45.42957 to 56.8879.

**The review's cases.**

- From a running start of the test vehicle, at creation and after a late reset: stopped with first taken, refused at 2 and accepted at 3; stopped in neutral, refused at 3 and accepted at 4; `Turning { 1, false }`, refused at 3 and accepted at 4.
- The off-start test vehicle at 800 rpm with the starter held: refused at 180 ("needs 181") and at 181 ("in tick 1 of its running only 41.8879 to 81.88791 rad/s can be"). The real tick-181 state, neutral with the accelerator down, runs at 56.8879: accepted.
- Z at 7, after a firing at 6: coasting from the stall speed leaves exactly the stall speed, where the step does not stall. Stopped in neutral is refused at 7 and accepted at 8, and so is `Turning { 1, false }`. Z− coasts below at 7: both are accepted at 7.
- The sedan's cases are plan 4's (285-287).

**How it was checked before it was written.** In Python, outside the repository; not evidence for the build.

- A replica of the manual's step in f32 with plan 2's starter, and of this bound.
- Breadth-first searches of the replica. The car stands in the attempt's first step. After it: 0, ±0.29, ±the largest f32 below 0.3, ±40 m/s, and in first and in reverse the speeds whose side is the engine's speed or lies 0.999 of the window from it. The clutch at 0, mid-bite and its bite's end; the lever at N, 1 and R; the accelerator up, down and at the pedal step nearest no net torque; the starter held or not.
- All 11 tables, both starts: a running start to depth 4, an off start 3 steps past each firing state; Q with the ignition pressed too, from the start itself. The ten others held between 2,508 states (M1 and MN, off) and 62,486 (Z, running). No reached state is refused, and every class's earliest tick equals the bound's.
- The windows' ends equal the search's least and most in f32, with two exceptions. Under the neutral lock the off start's top is loose: M1 and MN reach 58.65359 of 81.88791, and WN 57.58016 of 77.72124 (limit (d)). Where a window's low is the stall speed (L), the search's least running speed stays above it, since that step can stall; finer pedal values reach the speeds between.
- 360 random tables (seeds 31 to 36), both starts: no reached state is refused. On 120 more (seeds 41 to 43) the bound's stall part differs from the search on 17 tables. Ten are limit (a). In the other seven the search, which pressed no ignition, missed the refire; the ignition reaches each class at the bound's tick.

**Exact where, and its limits.**

- **The scope.** The bound is exact against the drivetrain's own step, with the car standing in the attempt's first step and at any speed after it. The body's speed is the physics', which the drivetrain does not know. So it does not hold how fast the car can be after one tick: at a running start's step 2 it accepts up to 129.10738 rad/s on the test vehicle, which needs the car rolling at about 2 m/s.
- **Exact:** on every automatic, and on the eleven tables above, for the fewest ticks of every class of ignition, engine state, count, starter, gear and clutch hold. Exact too, but for limit (d), are the windows, as the least and the most speed of any running engine at their step. `every_shipped_manual_table_is_exact` fails on a shipped manual that differs.
- **One window for every running state, on every table.** A window does not depend on the gear, the hold or the starter. So inside it a speed can be one no step leaves with that gear. Example: one tick after the test vehicle's firing, 41.8879 rad/s in neutral with the starter let go. Only a held clutch, with a slot taken, or a firing a tick later, with the starter held, leaves that speed. A window per gear would need the later firings' exceptions, and a mistake there would refuse real saves. No test asserts that such a state is accepted.
- **Where another table may pass a state early:**
  - (a) An engine stronger at its stall speed than its clutch (`engine_torque(stall, 0) > max_torque_nm`). A slot's stall after a firing is taken as possible from the second step. The least speed one step after the firing, or in step 2 of a running start that can stall in step 1, is taken as the stall speed.
  - (b) The rounding: a range's least value within one part in 100,000 of its top above the stall speed counts as a stall, and a window reaches that far past its ends.
  - (c) Under the neutral lock, a window under 1 rpm. A stall a step after the firing then needs the gear's side within the window just below the stall speed, which the f32 sides may skip when the window is tiny.
  - (d) Under the neutral lock, the top of the window one step after the firing is `push(stall)`. The true top needs the most a fitted clutch can pull, which is not at a bend.
  - (e) The pedals' 65,536 steps: a stall or a window's end reached between two pedal values.
- **Not changed here:** `check` accepts a lever with a slot taken that is not the one asked, which no step makes (a gap from T-2204). §14 keeps the follow-up, unfiled.

**Where it runs; no overflow, no panic.** Only `State::check` calls it. The drivetrain still names only the input and `DT`, and receives the steps, the radius and its own `EngineAtStart` as plain values. Every count is a `u64` from `u16` counts; `stop` takes at most `first + 1`, at most 4; each subtraction is bounded by a rule `check` enforces, and saturates besides. The step-0 refusal names no number.

## 4. The steps, in order: changes

**Step 0.**

- **Item 2, the neighbours:** T-2222, T-2236 and T-2279 must each be in review or done; T-2088, T-2269, T-2321, T-2322 and T-2325 already are. So must any simulator task started since whose work log names a file of §5, or whose build changes sim-core. Otherwise stop and report. Then compare against "The facts that changed": snapshot 11 and protocol 13, 38 drives, 25 scenes, the fingerprint `be6628bb…` (10:01Z, T-2279 mid-build), and the hunks of §5. Write each difference, with the neighbour's handoff line that explains it, to `$B/neighbours.txt`. A difference no handoff explains is a stop.
- **Item 3, the scripts:** write `$S/game.sh`, `$S/bracket.sh` and `$S/selftest.sh` as plan 4's §8 with plan 5's §8 edits, `$S/runc.sh` as plan 5's §8, `$S/added-F0-expected.txt` as plan 3's §8, and `$S/fp.sh` as plan 2's (2043-2061). Then run `bash $S/selftest.sh $B/selftest > $B/selftest.txt 2>&1; echo exit=$?`. It must print `SELFTEST OK 44 cases` and exit 0; otherwise stop and report.
- Items 10 and 13: plan 3's.

**Step 2:** plan 4's, but in `plain()` (`drivetrain/tests.rs:78-92`) the line `table.starter.as_mut().unwrap().speed_rpm = Some(0.5);` goes after line 84 (`engine.holding_torque_nm = …`, the last use of `engine`, whose borrow of the whole table `params_tests.rs:61-63` returns) and before `clutch(&mut table)` (85).

**Step 3,** replacing plan 4's step 3 where named; its other entries stay.

- **`the_start_is_bounded_by_its_attempts_ticks`:** plan 4's rows 354-362 and 364-367 stay. Its row 363, whose 800 rpm, let-go and neutral states no step leaves at 181, and its rows 368-375 are replaced by these:

  | Table and start | State | Steps: refused, accepted |
  |---|---|---|
  | MANUAL, off | running, 400 rpm, `Forward(1)` taken and asked, the clutch's hold, the starter held; the same let go | 180, 181 |
  | MANUAL, off | running, the starter let go, `Neutral` taken and asked, 56.8879 rad/s (a step of coasting from the firing, the accelerator down); the same with `Forward(1)` asked | 180, 181 |
  | MANUAL, off | running, the starter held, `Neutral` taken and asked, 800 rpm (83.7758 rad/s) | 180 and 181, none |
  | MANUAL, running | stopped, ignition on, count 0, `Forward(1)` taken and asked; the same with `Reverse` | 2, 3 |
  | MANUAL, running | stopped, count 0, `Neutral`, the starter let go; held | 3, 4 |
  | MANUAL, running | `Turning { 1, false }`, count 0, `Forward(1)`; `Neutral` | 3, 4 |
  | MANUAL, running | running, `Forward(1)` taken, the clutch's hold, 83.0 rad/s | 1, none |
  | MANUAL, running | running, `Neutral`, 82.2 and 93.7 rad/s | none, 1 |
  | MANUAL, running | running, `Neutral`, 82.0 and 93.9 rad/s | 1, 2 |
  | MANUAL, running | running, `Forward(1)` taken, the clutch slipping, 56.2 and 60.0 rad/s | 1, 2 |
  | MANUAL, running | the same at 56.0 rad/s; at 129.3 | 2, 3; 2, none |
  | M1, running | stopped, count 0, `Forward(1)`; `Neutral`, the starter let go | 2, 3; 3, 4 |
  | M2, off; M1, off; W, off | plan 4's rows 371-373 and 375 | |
  | Z and Z+, off | stopped, count 0, `Forward(1)`; `Neutral`, the starter let go and held; `Turning { 1, false }` | 6, 7; 7, 8; 7, 8 |
  | Z−, off | stopped, count 0, `Neutral`, the starter held; `Turning { 1, false }` | 6, 7 |
  | MN, off | stopped, count 0, `Forward(1)`; `Reverse`; `Neutral` | 6, 7; 7, 8; 7, 8 |
  | WN, off | stopped, count 0, `Neutral`, the starter let go; held; `Reverse`, held | 6, 7; 7, 8; 6, 7 |
  | L, running | stopped, count 0, `Forward(1)`; `Neutral`; `Turning { 1, false }` | 0, 1; 1, 2; 1, 2 |
  | Q, running | running, `Neutral`, the starter held, at its stall speed | 1, 2 |

  "The clutch's hold" is `held` true with a slot taken, and "the clutch slipping" `held` false with one. A speed's refusal at a step a window covers has the words "in tick {k} of its running"; the hold's, "the clutch holds after the attempt's first tick"; any other, "the start needs". Every accepted entry is a state the steps leave at that step, the car standing in the first. "None" first: no step of the row is refused but the step-0 one, which the row does not test. "None" second: the row asserts no acceptance. The bound accepts the state later, where only a car speed the physics may not give so soon reaches it (§3.6, the scope).
- **`a_manual_reaches_each_threshold_and_not_a_step_sooner`:** plan 4's (377-381), with its MANUAL case replaced, since its first step gave the car a speed the attempt's first tick cannot have. MANUAL, running start: step 1, the lever in 1, the clutch down, the accelerator up, the car at 0; steps 2 and 3, the clutch up at 0. After step 3: stopped with `Forward(1)` taken and asked, accepted at 3 and refused at 2. Step 4, the clutch down and the starter held: `Turning { 1, false }`, accepted at 4 and refused at 3. Its M2, W and AUTOMATIC cases stay.
- **`the_restore_bound_is_the_steps_own`** (new, `drivetrain/tests.rs`, in place of plan 4's `every_shipped_manual_table_meets_the_bounds_conditions` and of the manual tables of plan 3's soundness search): a breadth-first search over the real `Drivetrain::step`, with no physics and a radius of 0.32 m.
  - The inputs, each a real `Input`: the starter held or not; the clutch at 0, at the middle of `bite_range` and at `bite_range[1]`; the lever at N, 1 and R; the accelerator at 0, at `PEDAL_FULL`, and for a running engine at the pedal step nearest no net torque at its speed. On Q the ignition is pressed too.
  - The car's speed: 0 in the attempt's first step. After it: 0, ±0.29, ±`STOPPED_SPEED.next_down()`, ±40, and in first and in reverse the speeds whose side is the engine's speed, or lies 0.999 of the window above or below it.
  - The running start from `Drivetrain::new(table, Running)` to depth 4, expanding only stopped and turning states at the 4th. The off start from each earliest firing state, reached by real steps: the ignition in step 1 and the starter held from step 1. Under the clutch lock the pedal is down and the lever at N, 1 or R (R asked while rolling at 0.5 m/s leaves N taken); under the neutral lock the lever is at N. Then 3 steps on. Q from `Drivetrain::new` at both starts, to depth 4. States are keyed by their postcard bytes.
  - Every reached state passes `check` and `check_steps` at its depth.
  - Each class within the depth is first reached exactly at the bound's step: stopped with the ignition on and the count out, by gear (N, a forward slot, R) and starter held or not, and an unlit turn of 1 to 3 steps. Off Q, the bound's stall part (`begun + stop`, `turned − 1 + begun + turn`) is compared, since the search presses no ignition; on Q, `least_steps`. A class the bound puts within the depth must be reached.
  - At each step a window covers, the least and the most running speed reached equal the window's ends in f32. Two exceptions: where the window's low is the stall speed, the search may stay above it if a step from a running state stalled in that step; and under the neutral lock the off start's top is at least the most reached (limit (d)).
  - Tables: MANUAL, M1, M2, W, Z, Z−, Z+, MN, WN, L and Q, each built from `manual()` as §3.6 says. The replica's searches held 2,508 to 62,486 states a table and start, Q's apart.
- **`every_shipped_manual_table_is_exact`** (new): every vehicle file under `data/vehicles/` and `crates/sim-core/tests/vehicles/` whose drivetrain, or a variant's, is manual, through the search and comparisons above with its own lock. Today that is `manual.toml`. A failure reads "{file}: the restore bound is not exact for this table: {class or window}".
- **`the_rounding_is_one_part_in_100000_of_the_top`** (new): `below` at the stall speed plus half of `ROUNDING * top` is true, and plus twice that is false. MANUAL off at 181, running in neutral: the window's top plus half its rounding is accepted, plus twice is refused.
- **`the_restore_check_accepts_every_start_the_ticks_reach`:** plan 3's (325-332), on the automatics only; its manual tables move to the search above. It and the automatic grid (plan 4's 391) give the car 0 m/s in the attempt's first tick, and 0, 2 or −2 m/s after it.
- **The seeded walk** stays (plan 3's 334, W among its tables), with the car at 0 in the attempt's first step and MN, WN, L and Q added. It prints the table, the start, the seed and the step of a failure.
- **`crates/sim-core/src/lib.rs`, `a_start_its_attempt_could_not_reach_is_refused`:** plan 4's sedan cases (394-397) stay. Its manual cases (398-399) are replaced by these. Each accepted state is reached by real input, plan 2's helpers, and restores through `Sim::from_snapshot` and `restore`. Each refused case is a real state changed by `drivetrain_mut()` (`vehicle/mod.rs:221-225`) with `set_start` and `set_engine_speed`. It gives `SnapshotError::Corrupt` holding the words, and its `restore` into another running simulation fails and leaves that simulation's `snapshot()` byte for byte.
  - **Off start, the step after the firing.** The ignition in tick 1, the starter held and the clutch down from tick 1, the lever in neutral: running at 41.8879 rad/s at 180, accepted. Its speed set to 800 rpm in rad/s: refused, "the start needs 181 ticks of its attempt, and 180 have run". Tick 181 with the starter let go, the clutch down and the accelerator down: running at 56.8879, accepted. Its speed set to 800 rpm: refused, "in tick 1 of its running". Plan 3's count-179 case stays.
  - **Running start, from creation.** Tick 1: the lever in 1, the clutch down, the accelerator up: `Forward(1)` taken at a stand, accepted. Tick 2, the clutch up: running, accepted; changed to stopped (`set_start(true, false, None, 0, false)`, `set_engine_speed(0.0)`), refused: "the start needs 3 ticks of its attempt, and 2 have run". Tick 3, the clutch still up: the engine stalls, accepted. From there, tick 4 with the lever in neutral: stopped in neutral, accepted. From tick 3 again, tick 4 with the clutch down and the starter held: `Turning { 1, false }`, accepted. The tick-3 state changed to `Turning { 1, false }` (`set_start(true, false, Some((1, false)), 0, true)` and the starter's speed): refused, "needs 4 … and 3 have run". A run whose tick 3 puts the lever in neutral leaves the engine running; changed to stopped, it is refused, "needs 4 … and 3 have run".
  - **The same after a late reset:** 300 ticks of nothing, then tick 301 with the reset and the first tick's input, and so on: the same answers, in the same words.
  - **Reverse:** from creation, tick 1 with the lever in R and the clutch down: `Reverse` taken at a stand, accepted. Ticks 2 and 3 with the clutch up: stalled in R at 3, accepted. The tick-2 state changed to stopped: refused, "needs 3 … and 2 have run".
  - **A rolling reverse request:** from creation, drive off in first as `tests/drivetrain.rs`'s `driver` does, to tick 200, with the car asserted above 0.3 m/s. Then the lever in R with the clutch down: `Neutral` taken with `Reverse` asked, running: accepted at that tick and 5 ticks later.
- **`crates/sim-core/tests/drivetrain_alone.rs:60`:** the comment reads "Beyond the four operations, `min`, `max`, `clamp`, `abs`, `round` and `next_down`, the drivetrain needs none."

**Step 6:** plan 4's, with `zebra_follows_road.tscn` (run folder, 600) in the F0 and F2 runs. `checks.md`'s rows are at 82-102, `drive_help_bindings.tscn` the last.

**Step 7:** the scenes are counted again: step 0's two counts, all scenes and those without a screen, each plus one for `engine_start`. At 09:52Z step 0 would find 25 and 22, with T-2279's `contact_details`.

**Step 8.**

- **Item 5, the faults put in on purpose:** plan 3's list (373-382) with plan 4's changes (407-410). Plan 3's `has_engine()` entry and plan 4's `could_stall` and `dies_alone` entries are replaced by these, each put in, its named test run, the first FAIL recorded, and then taken out:
  - `least_steps` given `None` for a manual's stalls: `a_start_its_attempt_could_not_reach_is_refused` (the real stall at tick 3 refused, "needs 182"), and `the_restore_bound_is_the_steps_own`.
  - `fits` always true, as if the first step's car could roll: MANUAL's running row "stopped, `Forward(1)`" accepted at 2, in `the_start_is_bounded_by_its_attempts_ticks` and in the search.
  - The clutch-hold rule removed: MANUAL's running row with the clutch's hold, accepted at 1.
  - The first window removed: MANUAL off at 181, 83.7758 rad/s, accepted, in both tests.
  - The second window removed: MANUAL's running rows at 56.0 and 129.3 rad/s, accepted at 2.
  - `steps − begun` taken as `steps`: MANUAL off at 181, 83.7758 rad/s, accepted.
  - `self.coast(stall, 0.0) <= stall` in place of `<`: Z's neutral stop at 7, accepted, in both drivetrain tests.
  - `below` without its rounding: only `the_rounding_is_one_part_in_100000_of_the_top`, since no table's outcome turns on it; the handoff says so.
  - `stop` without the slot's class: M2's stop with first taken, refused at 7.
  - `turns_at_once` always false: WN's neutral stop with the starter held, accepted at 7.
  - The reverse stand rule removed (`reverse = forward`): MN's reverse stop, accepted at 7.
  - `refire` always false: Q's running engine at its stall speed, refused at 2, in `the_start_is_bounded_by_its_attempts_ticks` and in the search.
- **Item 6, phase A:**

  ```
  bash $S/bracket.sh F2 > $B/bracket-F2.out; echo exit=$?
  f0=$(cat $B/bracket-F0.tag); f2=$(cat $B/bracket-F2.tag)
  cmp $B/F0.manifest $B/$f0.manifest; echo exit=$?
  python3 -B $S/compare.py $B/drives-$f0 $B/drives-$f2 > $B/compare.txt; echo exit=$?
  python3 -B $S/manifests.py $B/$f0.manifest $B/$f2.manifest $S/files.txt > $B/manifests.txt; echo exit=$?
  ```

  The `cmp` must exit 0: step 1's F0 sample and the tagged F0 bracket saw the same tree. Otherwise stop and report both manifests. After a review fix the label is F2b, and its tag file is read the same way.
- **Item 10:** plan 4's, `project/work/T-2206.md:9` read again at 09:22Z: item 2 unchanged.

## 5. The files: changes

- **Edited, Rust:** plan 4's.
- **Never touched:** plan 4's, and T-2269's files: `game/streets.gd`, `game/tests/zebra_follows_road.gd`, `.tscn` and `.uid`, and the page `sim-world/README.md`. Road-network's `lib.rs` and `tests.rs` were already in plan 4's list. Also T-2279's own files: `game/texts.gd`, `game/fault_list.gd`, `crates/sim-core/tests/texts.rs` and `exercise.rs`, its example, its check `contact_details` (`.gd`, `.tscn`, `.uid`) and the sim-traffic README.
- **Shared files:** plan 4's, and:
  - T-2269's hunks in `checks.md` (row 93), `sim-game/drive.md` and the sim-game README;
  - T-2100's in the sim-game README (behaviour item 38) and `checks.md`;
  - T-2279's in `crates/godot-bridge/src/lib.rs` (the fault getters), `data/text/texts.csv` (its row after `drive.fault_many`), `drive.md` ("The fault list"), `checks.md` (its row after `row_gone`'s) and the sim-game README (its rule and the check counts).

  This task edits those files around their hunks, and finds its own lines there by their text.

## 6. The module boundaries: changes

- **The drivetrain's `check_steps`** takes the steps, the driven wheels' radius (as `step` takes it) and its own `EngineAtStart`, all plain values: it knows no judge, no tick and no physics. **The vehicle** passes them on. **The simulation** works out the steps, as only it knows the attempt.
- **Security:** a snapshot passes the shape, the age, the firing step and the first windows of §3.6. The limits are §3.6's: a window is one range for every gear, and the five cases (a) to (e) on other tables. The check reads only the snapshot and the vehicle's own table, and the work is bounded by the table's size, at most 69 speeds a range and four ranges.
- **Sizes, estimated after:** `drivetrain/mod.rs` about 920 handwritten production lines (the module about 1,300); `vehicle/mod.rs` and `lib.rs` as plan 4 (about 555 and 610). All under the 1,500 guide.

## 7. The documentation: changes

**Measured** at 08:41Z on 2026-12-13, on the owner's laptop (arm64, macOS 26.5.2), with plan 4's command (430). Budget 20,000.

| Page | Counted characters | Left |
|---|---|---|
| sim-rules/README | 19,993 | 7 |
| sim-game/README | 19,622 | 378 |
| sim-core/README | 19,292 | 708 |
| sim-vehicles/README | 19,194 | 806 |
| sim-game/checks | 16,626 | |
| sim-vehicles/description | 16,132 | |
| sim-game/controls | 15,753 | |
| sim-game/drive | 13,070 | |
| sim-vehicles/drivetrain | 12,926 | |
| modules | 11,823 | |
| sim-rules/faults | 11,179 | |
| sim-core/messages | 9,200 | |
| sim-traffic/messages | 4,986 | |

Step 7 measures each page again after its edit, with the same command, and records the command, the machine and the time. No generated block is edited by hand.

- **`docs/driving-simulator/modules.md`,** the drivetrain's contract (144-161): Exposes (149) as plan 4. "How it is replaced" (155-158): "It keeps the view, the check of a restored state with its bound on the steps the attempt has run (`check_steps`, given those steps, the start and the driven wheels' radius), and the table."
- **`docs/driving-simulator/sim-vehicles/drivetrain.md`, "Its limits" (169):** plan 3's sentence is replaced by: "The check of a restored state's age follows the drivetrain's own step. The car stands in the attempt's first tick and may roll at any speed after it, since the body's speed is the physics'. On the shipped vehicles and the test tables, it gives exactly the fewest ticks to each stopped or turning state. A running engine's speed in its first tick of running, or in a running start's first two, is held to the least and the most any running engine has then, whatever its gear. A test fails if a shipped manual differs. On other tables a state can pass before the steps reach it. That happens with an engine stronger at its stall speed than its clutch, or a speed within one part in 100,000 of a bound. It can also happen with a fit window under 1 rpm, or a value between two pedal steps. Under the neutral lock, the speed a tick after the firing is held only to what the whole clutch could add. Later speeds are held to the engine's range." Each sentence is under 35 words; step 7 runs the documentation lint on the page.
- **`docs/driving-simulator/sim-game/checks.md`:** plan 2's row goes after `drive_help_bindings.tscn`'s (102 at 08:41Z).
- Every other edit of plan 4's §7 stays.

## 8. The baseline gate: changes

**What was tried.** On 2026-12-13 at 08:40Z, `selftest.sh` (plan 4's, with the edits below) built a fake checkout in a scratch folder and ran `game.sh`, `bracket.sh` and `runc.sh` in it, with plan 4's stand-ins and a fake cargo that also answers `test`. It printed `SELFTEST OK 44 cases`, and again at 09:52Z. The same selftest against plan 4's `game.sh` and plan 2's `runc.sh` printed `SELFTEST FAIL: 7 of 44 cases`. `g-scan-fail`, `g-scan-ok`, `r-before`, `r-after` and `r-moved` ended in OK where a failure was due. `r-record` found no `before` line, and `r-no-record` found a record written without a fingerprint.

**`$S/game.sh`:** plan 4's (467-552), with its lines 543-546 replaced:

```diff
-if grep -qE "^$name FAIL" "$out"; then fail "$(grep -E "^$name FAIL" "$out" | tail -1)"; fi
+# grep exits 0 with a match, 1 with none and 2 when it cannot scan: only 0 and 1 are answers.
+fails=$(grep -E "^$name FAIL" "$out"); scan=$?
+[ "$scan" -le 1 ] || fail "the scan for '$name FAIL' lines could not be done (grep exit $scan)"
+[ "$scan" = 1 ] || fail "${fails##*$'\n'}"
 [ "$code" = 0 ] || fail "the game exited $code"
-ok=$(grep -E "^$name OK( |$)" "$out" | tail -1)
+oks=$(grep -E "^$name OK( |$)" "$out"); scan=$?
+[ "$scan" -le 1 ] || fail "the scan for the line '$name OK' could not be done (grep exit $scan)"
+ok=${oks##*$'\n'}
 [ -n "$ok" ] || fail "no line '$name OK': out of frames, or another scene ran"
```

**`$S/runc.sh`** (replaces plan 2's, 2003-2037):

```bash
#!/bin/bash
# runc.sh <absolute output file> <cargo arguments...>: refuses to start while another cargo, rustc or gate run is up
# (T-2250's quiet.sh, run where it is). Otherwise takes the tree's fingerprint (fp.sh), which must be 64 hex digits,
# and only then writes the record: the command, the machine, the start, that fingerprint and the quiet check. Runs
# `nix develop --command cargo <arguments>` from the repository's root, everything it prints into the record, then the
# exit code, the end and the wall time, and takes the fingerprint again. When both were taken and agree, the record
# ends with "# tree <fingerprint> after" and the script prints and exits with cargo's code. Otherwise it prints
# "runc.sh: EVIDENCE FAIL: <why>" and exits 4, and the record has no closing line: it is no evidence. Exits 2 on a
# wrong call, 3 when another build or the gate runs.
set -u
here=$(cd "$(dirname "$0")" && pwd -P)
R=$(cd "$here/../../../../.." && pwd -P)
quiet=$R/.git/claude-handover-2026-12-06/sim-extra/T-2250/scripts/quiet.sh
out="${1:?runc.sh <absolute output file> <cargo arguments...>}"
shift
case "$out" in /*) ;; *) echo "runc.sh: the output file's path must be absolute: $out" >&2; exit 2 ;; esac
mkdir -p "$(dirname "$out")" || exit 2
if ! said=$(bash "$quiet" 2>&1); then
  printf '%s\n' "$said"
  echo "runc.sh: not started: another build or the gate runs"
  exit 3
fi
# The tree's fingerprint (fp.sh): 64 hex digits, or a failure.
tree() {
  local fp
  fp=$(bash "$here/fp.sh") || return 1
  [[ $fp =~ ^[0-9a-f]{64}$ ]] || return 1
  printf '%s\n' "$fp"
}
evidence() { echo "runc.sh: EVIDENCE FAIL: $*" | tee -a "$out"; exit 4; }
cd "$R" || exit 2
if ! tree0=$(tree); then
  echo "runc.sh: EVIDENCE FAIL: the tree's fingerprint could not be taken before the run; nothing ran"
  exit 4
fi
t0=$(date +%s)
{
  echo "# command: nix develop --command cargo $*"
  echo "# from the repository's root; machine $(uname -mrs); started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "# tree $tree0 before"
  echo "# quiet check: $(printf '%s' "$said" | tr '\n' ' ')"
} > "$out" || exit 2
nix develop --command cargo "$@" >> "$out" 2>&1
code=$?
t1=$(date +%s)
{
  echo "exit=$code"
  echo "# ended $(date -u +%Y-%m-%dT%H:%M:%SZ), wall $((t1 - t0)) s"
} >> "$out" || exit 2
tree1=$(tree) || evidence "the tree's fingerprint could not be taken after the run (cargo exit $code)"
[ "$tree0" = "$tree1" ] || evidence "the tree changed during the run: $tree0 before, $tree1 after (cargo exit $code)"
echo "# tree $tree1 after" >> "$out" || exit 2
echo "exit=$code wall=$((t1 - t0))s"
exit "$code"
```

**`$S/selftest.sh`:** plan 4's (647-823), with these edits:

```diff
@@ -1,7 +1,7 @@
 #!/bin/bash
-# selftest.sh <new folder>: game.sh and bracket.sh, copied from beside this script, run on a fake checkout made in the new
-# folder, with stand-ins for nix, rustc, cargo, sort, grep, run.sh, quiet.sh, power.sh, baseline.py and added.py. Each
-# case has its own label and must end with the exit code and the words plan 4's §8 gives it. Prints "SELFTEST OK <n>
+# selftest.sh <new folder>: game.sh, bracket.sh and runc.sh, copied from beside this script, run on a fake checkout made in
+# the new folder, with stand-ins for nix, rustc, cargo, sort, grep, run.sh, quiet.sh, power.sh, baseline.py and added.py.
+# Each case has its own label and must end with the exit code and the words plan 5's §8 gives it. Prints "SELFTEST OK <n>
 # cases" and exits 0, or names each case that ended otherwise and prints "SELFTEST FAIL", exit 1.
 set -uo pipefail
 here=$(cd "$(dirname "$0")" && pwd -P)
@@ -15,7 +15,7 @@
 P=$T/project/reviews/T-2151/baseline
 mkdir -p "$S" "$Q" "$T/bin" "$T/state" "$D/crates/a" "$D/data" "$D/game/tests" "$D/local/worlds" "$D/target/debug" \
   "$P/added-T-2202" || exit 2
-cp "$here/game.sh" "$here/bracket.sh" "$here/fp.sh" "$here/added-F0-expected.txt" "$S/" || exit 2
+cp "$here/game.sh" "$here/bracket.sh" "$here/runc.sh" "$here/fp.sh" "$here/added-F0-expected.txt" "$S/" || exit 2
 echo a > "$D/crates/a/f"; echo d > "$D/data/d"; echo '[workspace]' > "$D/Cargo.toml"; echo lock > "$D/Cargo.lock"
 echo 'extends Node' > "$D/game/main.gd"; echo '[gd_scene]' > "$D/game/tests/smoke.tscn"
 echo pack-bytes > "$D/local/worlds/district.network"
@@ -44,6 +44,13 @@
 last=${!#}
 case "$1 $*" in
   build*) exit 0 ;;
+  test*)
+    case "${FAKE_CARGO:-ok}" in
+      ok) echo "test result: ok. 1 passed" ;;
+      red) echo "test result: FAILED. 1 failed"; exit 101 ;;
+      touch) echo b >> driving-simulator/crates/a/f ;;
+      lock) chmod 000 driving-simulator/crates/a/f ;;
+    esac ;;
   *--example*) [ "${FAKE_EXAMPLE:-ok}" = ok ] || exit 1; echo replay > "$last" ;;
   run*) echo pack-bytes > "$last" ;;
 esac
@@ -56,6 +63,13 @@
 cat > "$T/bin/grep" << 'EOF'
 #!/bin/bash
 if [ -n "${FAKE_GREP_FAIL:-}" ]; then for a in "$@"; do case "$a" in *"is dirty"*) exit 2 ;; esac; done; fi
+# FAKE_GREP_SCAN=fail: the scan for a FAIL line cannot read; ok: the scan for an OK line prints its match, then fails.
+for a in "$@"; do
+  case "${FAKE_GREP_SCAN:-}:$a" in
+    fail:*" FAIL"*) exit 2 ;;
+    ok:*" OK("*) /usr/bin/grep "$@"; exit 2 ;;
+  esac
+done
 exec /usr/bin/grep "$@"
 EOF
 cat > "$D/run.sh" << 'EOF'
@@ -164,6 +178,25 @@
 chmod 644 "$D/crates/a/f"
 case_ g-tree-moved 1 "the tree changed during the run" FAKE_MODE=touchtree -- game.sh g-tree-moved smoke 900 log
 echo a > "$D/crates/a/f"
+case_ g-scan-fail 1 "the scan for 'SMOKE FAIL' lines could not be done (grep exit 2)" FAKE_GREP_SCAN=fail -- game.sh g-scan-fail smoke 900 log
+case_ g-scan-ok 1 "the scan for the line 'SMOKE OK' could not be done (grep exit 2)" FAKE_GREP_SCAN=ok -- game.sh g-scan-ok smoke 900 log
+# runc.sh: cargo's code passes through only with both fingerprints taken and equal.
+case_ r-ok 0 "exit=0 wall=" -- runc.sh "$B/r-ok.txt" test -p a
+before=$(sed -n 's/^# tree \([0-9a-f]\{64\}\) before$/\1/p' "$B/r-ok.txt"); after=$(tail -1 "$B/r-ok.txt")
+if [ -n "$before" ] && [ "$after" = "# tree $before after" ]; then passed=$((passed + 1)); else
+  failed=$((failed + 1)); echo "CASE FAIL r-record: before '$before', last line '$after'"; fi
+case_ r-red 101 "exit=101 wall=" FAKE_CARGO=red -- runc.sh "$B/r-red.txt" test -p a
+chmod 000 "$D/crates/a/f"
+case_ r-before 4 "could not be taken before the run; nothing ran" -- runc.sh "$B/r-before.txt" test -p a
+chmod 644 "$D/crates/a/f"
+if [ ! -e "$B/r-before.txt" ]; then passed=$((passed + 1)); else
+  failed=$((failed + 1)); echo "CASE FAIL r-no-record: a record was written without a fingerprint"; fi
+case_ r-after 4 "could not be taken after the run (cargo exit 0)" FAKE_CARGO=lock -- runc.sh "$B/r-after.txt" test -p a
+chmod 644 "$D/crates/a/f"
+case_ r-moved 4 "the tree changed during the run" FAKE_CARGO=touch -- runc.sh "$B/r-moved.txt" test -p a
+echo a > "$D/crates/a/f"
+case_ r-busy 3 "not started: another build or the gate runs" FAKE_BUSY=1 -- runc.sh "$B/r-busy.txt" test -p a
+case_ r-relative 2 "the output file's path must be absolute" -- runc.sh r-relative.txt test -p a
 if [ "$failed" = 0 ]; then echo "SELFTEST OK $passed cases"; exit 0; fi
 echo "SELFTEST FAIL: $failed of $((passed + failed)) cases"
 exit 1
```

**`$S/bracket.sh`:** plan 4's (556-645), unchanged.

## 10. What the neighbours meet: changes

| Task | State at 09:47Z | What it meets |
|---|---|---|
| T-2088 | review (since 07:40Z) | Codex's round at 07:27Z changed sim-core's `lib.rs` and the traffic files (fingerprint `23019da1…` to `e3437ad9…`). Its hunks in `lib.rs` stay; this task finds its lines there by their text. |
| T-2269 | review (since 08:10Z) | Changed road-network's `lib.rs` and `tests.rs`, `game/streets.gd`, a new check and four pages (fingerprint `d735fb2c…`). Not edited here; its check runs at F0 and F2, and its hunks in the shared pages stay. |
| T-2100 | review (since 07:40Z) | Edited the sim-game README and `checks.md`; its hunks stay. |
| T-2279 | in progress (since 09:44Z) | Edits the bridge's fault getters, `texts.csv`, `drive.md`, `checks.md` and the sim-game README, which this task also edits, and adds a check scene. The build waits for its review; its hunks stay (§5). |
| T-2222, T-2236 | todo | The build waits for both (step 0, item 2). |
| T-2107 | todo (since 09:39Z) | Released, waiting for T-2308. If it starts again before this build, step 0's rule holds. |

Plan 4's rows for T-2321, T-2322 and T-2325 stay, and so do plan 3's for T-2276, T-2307, T-2296 and T-2179; for T-2107 the row above holds. Plan 4's T-2088 row is replaced by this one.

## 11. What the builder reads again before the first edit: additions

- `crates/sim-core/src/drivetrain/mod.rs` 18-32 and 500-515 (plan 4 named 207-279 and 421-500); `vehicle/mod.rs` 86-88 and 221-262; `vehicle/params.rs` 467; `lib.rs` 370-420.
- The work logs of T-2088, T-2100, T-2269 and T-2279, and T-2279's handoff for its hunks in the bridge, `texts.csv` and the pages.

## 13. What the builder does not decide by itself: additions

- **Readings 13, 15 to 21,** as §0.
- **The exactness tests.** If `the_restore_bound_is_the_steps_own` or `every_shipped_manual_table_is_exact` finds a difference, the builder stops and reports the table, the class or window, the bound's value and the search's. Changing the bound or a table is not its choice.
- **The selftest.** If it does not print `SELFTEST OK 44 cases`, nothing else runs.
- **The F0 manifests.** If phase A's `cmp` fails, the builder stops and reports both files.

## 14. For the coordinator: changes

- **The bound's scope** (readings 15 and 21): exact against the drivetrain's own step on every automatic and on the eleven test tables, which tests hold; the car stands in the first tick and may have any speed after. Each window is one range for every running state at its step. If a bound on the car's speed after a tick is wanted, the vehicle would have to pass it down, and only the physics could give it: a task of its own.
- **On other manual tables,** limits (a) to (e) of §3.6 may pass a state before the steps can reach it; none applies to a shipped vehicle, and `every_shipped_manual_table_is_exact` says so for each.
- **A follow-up, not filed:** plan 4's (860), unchanged.
- **Shared files:** add T-2269's hunks in `checks.md`, `drive.md` and the sim-game README, T-2100's in the sim-game README and `checks.md`, and T-2279's in the bridge, `texts.csv`, `drive.md`, `checks.md` and the sim-game README. T-2279 is building now, so the build waits for it, as for T-2222 and T-2236.
- **Budgets:** the rules overview has 7 counted characters left (08:41Z). The sim-game README had 378, and T-2279 adds a rule there if it fits; step 7 recounts both.
- **Size** stays l.

## Appendix: the files read, with their sha256

The first 16 hex digits of each file's sha256, taken at 2026-12-13 10:01Z: 201 files. A file only searched with `grep` is not listed. The changed files are the work of T-2088 (`lib.rs` and its share of the pages), T-2100 and T-2269 (the sim-game pages), T-2279 (mid-build since 09:44Z: `texts.rs`, the bridge, `texts.csv`, `texts.gd`, `settings.md` and its share of the sim-game pages), and the registry entries of T-2107, T-2262, T-2265, T-2276 and T-2277. The lines plan 5 cites in them were read again: `lib.rs`, and `checks.md` as it stood at 08:41Z. The earlier plans' lines in T-2279's files are read again after its handoff (§11).

**Changed since plan 4's appendix** (20):

```
371fc4885edd4671 docs/driving-simulator/sim-vehicles/README.md
c12f5cc557af2e6e docs/driving-simulator/sim-game/README.md
61ce258ae302c7d4 docs/driving-simulator/sim-game/settings.md
2bce22ea52e761f2 docs/driving-simulator/sim-game/drive.md
462bad35431dcb74 docs/driving-simulator/sim-game/checks.md
05ee9e4c31b0b1de driving-simulator/crates/sim-core/src/lib.rs
c834fadccbe5ad64 driving-simulator/crates/sim-core/tests/texts.rs
f8d0a984c5aa789b driving-simulator/crates/godot-bridge/src/lib.rs
7b54b18e86841ac3 driving-simulator/data/text/texts.csv
dd2a02fd6ed812d8 project/tasks/T-2262.md
63036b2200878519 project/work/T-2262.md
fd4c707bcc7f44d1 project/tasks/T-2265.md
0ec3bbdec142685b project/work/T-2265.md
8a82d8077f1d68e8 driving-simulator/game/texts.gd
cce54956bcce1e76 project/tasks/T-2277.md
703d6ba45b195176 project/work/T-2277.md
bcf08f63c64d77fa project/tasks/T-2276.md
24d6f2f750ae4eff project/work/T-2276.md
9186edf247dc17cc project/tasks/T-2107.md
3ae60d57e81c2d95 project/work/T-2107.md
```

**Read for plan 5, not in plan 4's appendix** (12):

```
36a12ab8d34e791c project/reviews/T-2205/plan-4.md
7e6b8f60608945d5 project/reviews/T-2205/plan-4.answer.json
6591731d5985d293 project/tasks/T-2088.md
167a3361827c56b9 project/work/T-2088.md
cee7f55cdc1ab006 project/tasks/T-2269.md
49c56e251631b163 project/work/T-2269.md
e7b72611af8aa8f7 project/tasks/T-2100.md
4f72c54f24475541 project/work/T-2100.md
c0ed076b07b56e45 project/tasks/T-2279.md
db502f0d5839d857 project/work/T-2279.md
e5edb523d6dd3a31 project/reviews/T-2279/plan-4.md
aaa8b5f7ed37c4d0 project/reviews/T-2205/plan-2.md
```

**The other 169 files** keep the hashes of plan 4's appendix: its two lists (`project/reviews/T-2205/plan-4.md:869-892`), then plan 3's (`plan-3.md:664-702`), then plan 2's (`plan-2.md:2554-2730`).
