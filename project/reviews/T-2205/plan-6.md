# T-2205 plan 6

## What changed from plan 5

[**T-2205**](http://127.0.0.1:4400/t/T-2205) implements AC4 of [SPEC-sim-vehicles](http://127.0.0.1:4400/specs/SPEC-sim-vehicles). This plan replaces plans 1–5 in full. The builder needs no inherited section or script from them.

[**D-0189**](http://127.0.0.1:4400/decisions#D-0189) settled the restoration question. Its amendment is present in `project/specs/SPEC-sim-vehicles.md:1141–1154`. The saved drivetrain must satisfy documented invariants. Every step from an admitted state, given valid arguments, must complete safely and preserve them. Admission does not certify an input history.

The six disagreements in `project/reviews/T-2205/plan-5.answer.json:1` are answered as follows.

| Finding | Resolution |
|---|---|
| Two legal torque points round to the same angular speed | Remove the inverse torque calculation, its extrema and its rounding allowance. Keep the exact counterexample and generate adjacent representable points (§5.3). |
| Converted subnormal speeds permit a first-step clutch hold | Use the converted stall threshold. A first-step hold at zero is possible when that threshold is zero. Test both sides (§3.4, §5.3). |
| A neutral speed of 70 rad/s one tick after firing has no witness | Establish the discrepancy with real steps. Admit this edited state under the decided contract. Refuse it at the earliest firing step and refuse speeds outside the invariant range (§5.3). |
| WN's stopped, neutral, starter-held witness is impossible | Refuse that combination at every age. Test the actual turning states at 7 and 8, plus a reachable same-tick stall-and-turn distinction (§5.3). |
| The first-step reverse exception is too broad | Check the first gearbox transition at rest, including turning and firing. Preserve a later rolling reverse request (§3.4, §5.3). |
| The contact check cannot run at F0 | Prepare both files with the contact example in a fresh folder at **both F0 and F2**. Run 40,000 frames. Adapt its separate move-off and test the runner's failure paths (§4.3, §6). |

There are no claims of exact manual reachability, no inverse engine model, no breadth-first proof by sampling and no numerical tolerance in admission. The transition argument and the tests have separate jobs.

The checkout also moved during planning. [T-2259](http://127.0.0.1:4400/t/T-2259) is now approved. Its class, mirrors, protocol 14 and snapshot 12 are present. [T-2222](http://127.0.0.1:4400/t/T-2222) has started. The route and screen-size checks now require additional preparation.

I worked read-only and offline. I ran the existing headless binary against the 38 scenarios and compared the results in memory. I made no edits, builds, tracker changes, commits or pushes.

## 1. Still needed and when to build

**Still needed, with some groundwork delivered.**

`project/tasks/T-2205.md:6–22,25–33,57–64` has one open acceptance item, size `m`, technical documentation pending, public documentation and separate design unnecessary. Its formal dependency, [T-2204](http://127.0.0.1:4400/t/T-2204), is done.

What exists already:

- `C/input.rs:12–38,129–153` carries a held starter and an ignition press at bit 13. `V/convert.rs:31,48–97` carries both between the wire and the simulation.
- `V/scenario.rs:39–41,122–139,174–185,371–377` accepts an engine configuration, defaults to running and reads the new inputs.
- `C/drivetrain/mod.rs:52–128,207–279` implements the selector, manual gearbox, clutch, engine and stall. `C/vehicle/mod.rs:226–237,444–448` restores the configured start on reset.
- `G/main.gd:668–706` already builds help from the declaration and actual bindings.

What is missing:

- The drivetrain never acts on either start control. Its saved engine has no turning phase, duration, preheat or starter edge.
- `T/input.rs:52–96` deliberately verifies that the sedan ignores these inputs.
- Neither `P/lib.rs:433–463,624–635` nor `B:132–156,265–282` presents the starting phases, lamps or refusals.
- The game's setup has no off-start override. Neither key is declared.

The criterion remains appropriate. No further spec amendment is proposed.

### 1.1 Sequencing and independent review

`project/work/T-2205.md:9–18` records the claim, sequencing and decision. The owner has assigned planning and building to Codex and subsequent review to Claude. Keep the current claim.

1. The session saves this plan and invokes a **separate** Codex review with `project-tracker/bin/plan-review T-2205 --plan "$plan"`. Record a `build` verdict in the work log before the first implementation edit. Address a `revise` verdict first.
2. Respect the recorded sequencing with [T-2222](http://127.0.0.1:4400/t/T-2222). It is now in progress, with the cab dependency at `project/tasks/T-2222.md:13–16`. Its handoff may change the configuration, rules, versions and baseline.
3. [T-2250](http://127.0.0.1:4400/t/T-2250), [T-2236](http://127.0.0.1:4400/t/T-2236), [T-2279](http://127.0.0.1:4400/t/T-2279) and [T-2280](http://127.0.0.1:4400/t/T-2280) are done. Preserve their uncommitted changes. Coordinate any active exclusive simulator window under [T-2326](http://127.0.0.1:4400/t/T-2326), `project/reviews/T-2326/plan-4.md:74,95`. Check whether that window is active.
4. Work in the main checkout. Record a scoped pre-edit copy, including untracked files that already exist. Never reset, stash, replace another session's file wholesale, commit or push.

### 1.2 Refresh after the neighbouring work

At 2026-12-13 23:50 UTC the baseline fingerprint was:

```text
175 files
4b9053e2abeb40d55ecff86d8cda9c897102c4661a2f2d3f0e8d553e1c5279d9
```

This uses the command in `Q/README.md:14–18`, from `driving-simulator/`:

```sh
find crates data Cargo.toml Cargo.lock -type f | LC_ALL=C sort | xargs shasum -a 256 | shasum -a 256
```

The earlier `d735fb2c…` tree had 170 files. Plan 5's later `be6628bb…` tree had **171**, including the contact example. Neither is today's F0.

The [T-2259 handoff](http://127.0.0.1:4400/t/T-2259) and its task's inventory at `project/tasks/T-2259.md:22–79` establish this overlap:

- `C/vehicle/mod.rs`, `C/vehicle/params_tests.rs`, `C/lib.rs`, `C/snapshot.rs`.
- The sedan, manual and three-axle TOMLs.
- `P/lib.rs`, `P/codec.rs`, `V/convert.rs`, `U/axles.rs`, `U/replay.rs`, `B`, `G/main.gd`.
- The modules page, both vehicle overview and description, the core overview, messages and recording, and the game overview, drive and checks.

Keep the cab reader, drawing, class and mirror comparison, bridge cab getters and all their tests. The vehicle parameter reader, host and saved-size tests are reused without a production change to their contracts.

Immediately before F0, rerun `track system T-2205`, `track context T-2205` and the relevant `track show … --json` commands. Re-read changed pages, source and handoffs. Refresh the appendix, page sizes, module counts, scene inventory, scenario names, versions, binary and pack hashes, measurements and historical comparison expectation.

A changed fingerprint requires an explanation and a fresh baseline. A changed contract or acceptance requirement goes back to the reviewer. Nothing here assumes the approved neighbouring changes have been committed.

## 2. Boundaries, cost and security

The governing contracts are the [system model](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/system-model.md), especially rules 2–8, 11–12 and 25, and [modules](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/modules.md), lines 36–54, 146–163 and 184–213.

### 2.1 Boundaries under [D-0098](http://127.0.0.1:4400/decisions#D-0098)

| Owner | Change and interface | What a replacement must preserve |
|---|---|---|
| `sim-core` drivetrain | Owns starter parameters, ignition, engine phases, clutch state, preheat, lock and refusal rules. Takes `Input`, `DT`, plain speed and driven radius. Returns `Push`, `DrivetrainView` and drivetrain events. Admission additionally takes configured start and elapsed steps. | The table, checked transitions, forces, views, event order, deterministic continuation and admission rules. |
| Vehicle and simulation state | Vehicle owns the drivetrain and maps its events into `Event`. `State` obtains the attempt age from the checked judge and supplies a number. | Whole-vehicle validation, reset order and atomic restoration. No physics or judge import in the drivetrain. |
| `sim-protocol` and `sim-server` | Protocol owns independent wire types and codec. Server converts views and events, keeping existing `InputFrame`, `Host`, timeline, replay and checkpoint semantics. | Wire compatibility checks, no client authority over engine state, no repeated welcome tables. |
| `godot-bridge` | Converts held inputs and exposes the newest accepted state and released events. Selects `Off` for a new game setup. | Same accessors and startup behaviour. No engine calculation or timeline decision. |
| Game and controls | Declaration, saved bindings, input handling, localized feedback, help and scripted drivers. | The actual input map and saved choices, unchanged settings format and server-owned engine state. |

No new crate, dependency, service, network path, scoring rule or physics model. The change is confined to the existing vehicle, recording, message and game boundaries.

Persistent data affected are vehicle descriptions and the serialized drivetrain inside snapshots. Existing custom files need the new table. Old snapshots and recordings are refused through compatibility checks. No database, settings, outer replay or checkpoint migration.

The follow-on blast radius includes geared vehicles and trailers that extend the same admission contract, and [T-2206](http://127.0.0.1:4400/t/T-2206), which displays the drivetrain.

### 2.2 Performance first

The simulation remains a fixed 60 Hz step. No new clock, thread, global state, randomness, hash iteration or platform-dependent transcendental operation enters it.

- Starter work is constant per vehicle per tick. The existing torque lookups retain their limit of 32 points per curve. No allocations for a countdown or per-tick history.
- After parameter checking, the additional restore work is constant per drivetrain, independent of drive duration, torque point count and recorder length.
- Retain the current variant validation strategy in `C/vehicle/params.rs:486–527`. A variant substitutes a complete table. It must not cause a copy of the complete variant list per check.
- State messages gain one phase, ignition and four lamp flags. Snapshot growth also includes configuration and the private fields. Measure the encoded sizes, checksum lengths, retained recording duration and load times.
- Resolve binding precedence on load or change. No binding scan in a driving tick.

On this checkout, `tools/module-graph.py:346–354`, `count(source)[0]`, gave the following production counts on arm64 macOS, 2026-12-14 local time.

| File | Lines |
|---|---:|
| `C/drivetrain/mod.rs` | 503 |
| `C/drivetrain/params.rs` | 296 |
| `C/vehicle/mod.rs` | 546 |
| `C/lib.rs` | 611 |
| `P/lib.rs` | 637 |
| `V/convert.rs` | 431 |
| `B` | 1,330 |

The drivetrain starts at 799 production lines across two files. Keep the small restore predicates beside its state and checks. Recount at F2. Apply the 1,500-line guide and the 2,500-line exception rule. `G/main.gd` already has 1,455 physical lines, so keep the new scripted helper small and put test orchestration in the test scene.

### 2.3 Security and privacy

One local player. No account, personal data, telemetry, executable vehicle data, new asset path or new network endpoint.

The server checks vehicle data and admitted snapshots. A client requests the ignition and starter through the existing input protocol. It cannot provide a firing result, lamp value or accepted lock.

Keep [D-0187](http://127.0.0.1:4400/decisions#D-0187)'s setup comparison in `V/host.rs:342–384`. A different class, mirrors or drawing remains grounds for refusal. Other recorded vehicle values, including the starter and configured engine start, travel with an accepted recording.

`C/replay.rs:299–330,427–435` begins verification at the supplied first retained key frame and compares later frames after stepping recorded inputs. Old inputs can have been evicted. The final input tail has no subsequent key frame to compare.

Build and setup checks establish compatibility. The checksum detects accidental damage. **They do not authenticate a recording.** A crafted first frame can satisfy admission without a historical witness. The local transport is also unauthenticated (`D/sim-core/README.md:241–256`).

The separate physics-library risk remains open in [D-0183](http://127.0.0.1:4400/decisions#D-0183) and [T-2182](http://127.0.0.1:4400/t/T-2182). Do not extend the drivetrain guarantee to unchecked physics-library internals or beyond the simulation tick limit.

## 3. Simulation design

### 3.1 The vehicle file

Extend `C/drivetrain/params.rs:24–60,100–155`. Add a strict `Starter` table and a snake-case `StarterLock` enum. Decode `starter` as optional so the checker can name a missing table. A checked drivetrain always has one.

| Field | Rule |
|---|---|
| `lock` | `park_or_neutral` for `automatic_v0`. `clutch` or `neutral` for `manual`. |
| `time_s` | Finite, greater than zero, at most 60 seconds. |
| `speed_rpm` | Required for manual, finite, positive and strictly below its raw `stall_rpm`. Forbidden for `automatic_v0`. |
| `wait_s` | Optional, finite, greater than zero, at most 60 seconds. |
| `wait_factor` | Present exactly with `wait_s`, finite, greater than 1, at most 10. A lit start must take strictly more ticks after rounding. |

Reject unknown fields and lock names. Check the existing scheme and engine first. Preserve existing error precedence for unrelated bad fields.

Use one conversion throughout validation, stepping and restoration:

```rust
fn ticks(seconds: f32) -> u16 {
    (seconds * (1.0 / DT).round()).round().max(1.0) as u16
}
```

Round the reciprocal to 60 before conversion. `1.0 / DT` alone rounds below 60 in `f32`. Apply the factor to seconds **before** rounding the duration.

Write `n` for the ordinary duration, `l` for the extended duration and `w` for the wait countdown. Without a wait pair, `w = 0` and `l = n`. Their maxima are 3,600, 36,000 and 3,600 ticks respectively. Use widened arithmetic for admission.

The upper limits and the following fixture values are proposed engineering choices for this build. They do not purport to be measured vehicle specifications.

| File | Lock | Seconds | Starter rpm | Wait seconds | Factor |
|---|---|---:|---:|---:|---:|
| `S/data/vehicles/sedan.toml:86–92` | `park_or_neutral` | 0.8 | absent | absent | absent |
| `T/vehicles/manual.toml:71–95` | `clutch` | 1.0 | 250 | 3.0 | 3.0 |
| `T/vehicles/three-axle.toml:92–98,167–199` | `park_or_neutral` | 1.0 | absent | absent | absent |

The truck gets the starter in its base and **both** variants. Place the manual's starter after the gearbox and before `[brakes]`. The manual variant construction at `C/vehicle/params_tests.rs:1037–1055` then carries it across.

Update every inline table at `C/drivetrain/params_tests.rs:6–40`, `C/vehicle/params_tests.rs:100–117`, `C/vehicle/wheel_tests.rs:589–594`, `T/axles.rs:115–120` and `T/variants.rs:47–52`.

Keep `C/vehicle/params.rs:445–475,486–527,595–623` as the single vehicle admission chain. Check the unused base and unchosen variants too. `engine_at_start` remains configuration-only.

Preserve the following complete refusals through both readers:

```text
drivetrain.starter must be given, found none
variant slow: drivetrain.starter.lock must be park_or_neutral with the scheme automatic_v0, found clutch
```

Use the existing field, rule and found-value style for every numeric, paired-field, scheme, duration and ordering refusal. Include the two counts when rounding erases the factor's effect.

Update the provenance headers. The sedan's lock is grade D, its duration an estimate, grade C. All test-vehicle starter values are invented for these tests, grade D. Give their source, project licence and build date. Preserve the mirror provenance and earlier grades.

### 3.2 Saved state and public view

In `C/drivetrain/mod.rs:52–128`, replace the private running flag with:

```rust
enum EngineState {
    Stopped,
    Turning { turned: u16, wait_lit: bool },
    Running,
}
```

Save `ignition`, `engine`, `engine_speed`, `preheat: u16`, `starter_held: bool`, `clutch_open: bool`, the existing `held` and gearbox.

`clutch_open` is the current manual pedal predicate, `travel >= bite_range[1]`. Store it so the clutch lock is directly checkable after restoration. It is always false on the automatic, regardless of the ignored clutch input. Do not store an ignition, firing or stall history.

`wait_lit` latches the condition when this uninterrupted turn begins. `starter_held` is the last input level, including refused attempts. All fields participate in serialization.

`new(params, at_start)` keeps the selector in P or both manual slots in neutral. It clears the counters, starter, open pedal and clutch hold. `Running` has ignition on and the manual at converted idle. `Off` has ignition off and speed zero.

Keep `DrivetrainView.running` and its existing speed, direction, hold and slots (`:95–107,301–315`). Add `turning` and an `EngineLamps` value. A single projection of the enum supplies both booleans. Expose the lamps and `StarterRefusal` through `C/lib.rs:35`.

Derive lamps from the saved simulation state:

| State | Battery, oil, engine | Wait |
|---|---|---|
| Ignition off | dark | dark |
| Ignition on, stopped or turning | lit | lit exactly while `preheat > 0` |
| Running | dark | dark |

No separately saved lamp flags, duplicated starter counters or client-side lamp timers.

### 3.3 One tick, in order

Keep `C/drivetrain/mod.rs:130–279`'s step arguments and the existing gearbox and force arithmetic.

1. **Ignition.** A press toggles it. Switching off stops the engine before the force calculation, clears speed, hold, turn and preheat. Switching on loads `w`. A tick without a toggle decrements preheat, saturating at zero. The loading tick shows the full count.
2. **Gearbox and force.** Run the existing selector or lever step. Update the manual's open-pedal predicate from the same input used for the clutch. A turning engine gives the stopped engine's holding force. It supplies no drive. A running engine which stalls keeps that tick's calculated force.
3. **Starter.** Calculate the rising edge from the saved previous level and save the current level. Inspect the engine and gearbox **after** step 2.

For the starter:

- With a running engine, a fresh press emits `StarterRefused(Running)` once. Continuing to hold through a successful firing produces no refusal.
- Release cancels an unfinished turn, leaving speed zero. It does not reload the wait lamp.
- With ignition off, refuse `IgnitionOff`. Otherwise check the configured lock against P or N, the open manual clutch, or **taken** neutral. The corresponding reasons are `Selector`, `Clutch`, `Neutral`.
- Report a refusal once on a fresh press or on losing a lock during a turn. A switch-off cancels the turn. No repeated refusals on every held tick.
- A held starter may begin again as soon as the conditions become valid. Releasing and pressing again gives a fresh attempt.
- The first permitted tick counts as one. Latch whether the lamp is lit at that tick, after the ignition/countdown update. Require `l` ticks if lit and `n` otherwise.
- On the required tick, set `Running`, clear preheat and clutch hold, set the manual speed to `stall_rpm * RPM`, or zero on the automatic, and emit `EngineStarted` once. The engine can drive from the following tick.
- A stall keeps ignition on and clears speed and hold. The starter can turn or fire in that same tick if held and permitted. Without it, the three warning lamps return, with no renewed diesel wait.

There is no extra movement, brake or preheat lock. The selector's existing movement and brake interlocks still apply to changing selector position. The manual's existing reverse interlock still applies to taking reverse.

Keep the bitwise order of the automatic force expression at `:187–204`, including its brake and reverse cut. Keep the manual gear fit, clutch and strict stall calculations at `:221–279,421–515`. No artificial idle increase. The fixture accelerates toward its governed idle after firing. A weak governor may let another engine stall again immediately.

Replace `SelectorEvent` with internal `DrivetrainEvent`, retaining both selector outcomes. Add the two starting outcomes. `C/vehicle/mod.rs:240–263` maps them to `C/event.rs:8–23`. Order remains reset, selector events, starting event, then later simulation events.

### 3.4 Admission of a restored drivetrain

Implement shape checks in `Drivetrain::check` and age checks in `check_steps`. Both belong to the same mandatory admission chain. Use private helpers for the lock, converted speeds and counts shared with the step.

`C/lib.rs:150–177` checks configuration, tick, step length, vehicle, controls, road and judge. After the judge's successful time check (`C/judge.rs:254–271`), derive:

```rust
let started_at = self.judge.view().started_at;
let steps = self.tick - started_at.saturating_sub(1);
```

Pass `steps` through the vehicle together with its own configured `EngineAtStart`. Do not pass a judge, road, physics object or attempt timestamp into the drivetrain.

`C/lib.rs:374–386,419–421` applies a reset and that tick's input before physics advances. An untouched initial state has age zero. The reset tick has age one, even at tick 301 or much later.

The vehicle already creates a standing body and resets its velocities (`C/vehicle/mod.rs:86–94,226–237`). At age zero also require zero starting forward speed at the vehicle boundary. Preserve all body, wheel, steering and other existing validation at `:135–201`.

#### Shape rules

Require every applicable row, in addition to the current checks. Return the first named wrong field or relationship, including its value and allowed range where useful.

| Applies to | Required |
|---|---|
| All | Checked scheme and matching gearbox representation. Finite engine speed. Ignition off implies stopped and zero preheat. |
| Automatic | Valid selector, zero angular speed in every phase, no clutch hold and no open-clutch flag. |
| Manual | Both slots exist. Non-neutral taken gear equals asked gear. Neutral may be pending another slot. |
| Open manual clutch | No hold. The asked slot is taken, except that a rolling reverse request can remain in neutral. |
| Clutch hold | Running manual, non-neutral taken gear and pedal short of the end of the bite. |
| Stopped | Zero speed and no hold. With ignition on and starter held the configured lock must fail. |
| Running | Ignition on, zero preheat. Manual speed from converted stall through `CEILING`, inclusive. |
| Turning | Ignition on, starter held, lock met, no hold. Manual speed exactly the converted starter speed. |
| Every countdown | `0 ≤ p ≤ w`, where `p = preheat`. Positive `p` needs ignition on and a non-running engine. |
| Ordinary turn | `p = 0`, `1 ≤ k < n`, where `k = turned`. |
| Extended turn | `w > 0`, `1 ≤ k < l`. When `p > 0`, require `p + k − 1 ≤ w`. When `p = 0`, require `k ≥ 2`. |

The starter speed ordering is checked in file rpm. The running, turning and stopped speed checks use **converted** angular speeds. A conversion may produce zero or merge distinct speeds. Keep `speed < stall_rpm * RPM` as the stall test. There is no minimum normal float requirement.

A one-tick starter has no saved turning state. A three-tick ordinary starter can save turns 1 and 2 only.

#### Integer and phase constraints

Use `u64` for the calculations below, after validating count ranges. No subtraction underflow, saturating away an invalid turn, or user-controlled loop.

Let:

- `a` be the attempt age.
- `o = 1` for an off start, `2` for a running start. This is the earliest ignition-on reload.
- `F = n` without a wait lamp, otherwise `min(l, w + n)`. This is the earliest firing from an off start.
- `B = o + w` for the automatic.
- `B = min(o + w, F + 1)` for an off-start manual, and `min(o + w, 1)` for a running-start manual. This allows the wait to expire or a running engine to stall.

These are necessary lower bounds. The manual stall alternative deliberately permits a stall in any running step. It does not depend on torque, pedal resolution, wheel speed or the gear's ratio.

| State | Required age or condition |
|---|---|
| `a = 0` | Exactly `Drivetrain::new(params, at_start)`, including selector or slots and input flags. |
| Ignition off after initialization | At least one step. |
| Positive `p` | `a ≥ o + w − p`. |
| Extended turn, `p = 0` | `a ≥ max(o + w, o + k − 1)`. |
| Ordinary turn | `a ≥ B + k − 1`. |
| Stopped, ignition on, `p = 0` | `a ≥ B`. |
| Running from an off start | `a ≥ F`. At `a = F`, require the firing state itself. |
| Running from a running start | Initial state at zero, otherwise at least one step. |

A **firing state** has the starter held, ignition on, its configured lock met, zero countdown, no clutch hold and exactly the converted stall speed on a manual. The automatic has speed zero and selector P or N.

Apply the remaining first-step constraints to **every** phase at `a = 1`:

- The starting vehicle stood still. For a manual, the pre-gear speed was converted idle only for a running start whose ignition is still on. Otherwise it was zero.
- For a requested non-neutral slot, take it exactly when the pedal is open or that pre-gear speed fits the existing converted window. At rest reverse has no extra exception. Neutral is always taken.
- Consequently a clutch-down first turning or firing step cannot have neutral taken and reverse asked. An initially off manual with a neutral lock cannot start in a newly requested and taken gear.
- If the clutch holds at the end of the first step, the gear side is zero. The held speed must be zero and the converted stall threshold must be zero. Keep the shape checks on the pedal and gear too.

Name the age, required lower bound and offending phase/count in an age refusal. Name a bad first-step slot, hold, or firing relationship directly. An invalid zero-step state gets its own configuration mismatch message.

No check infers torque extrema, approximates an inverse float operation, simulates historical ticks, or compares an end-of-tick body speed with a previous gearbox decision.

### 3.5 Why the transitions preserve admission

This is the proof obligation for the implementation and its review. Its domain is a checked drivetrain and matching parameters, a valid input, finite forward speed and the checked driven radius. The initial and reset step use zero forward speed. A successor tick must be within the simulation's clock domain.

1. **Construction and reset.** Each creates the configured zero-step value. Positive raw rpm ordering and monotone multiplication place converted idle between converted stall and `CEILING`, even at subnormal values. A reset begins again with these arguments before applying the input.
2. **Ignition.** Switching off establishes the stopped zero-speed shape and removes all turn and wait progress. Switching on starts at `w` at age at least `o`. An ordinary decrement preserves `p ≤ w` and advances its age bound by one. Running never retains a positive countdown.
3. **Selection.** The selector stays within its enum. `slot_asked` at `C/drivetrain/mod.rs:385–418` bounds every numbered gear before use. A held slot is unchanged only when asked equals taken. A change clears hold and either takes the requested slot or leaves neutral. An open pedal permits every slot except reverse while moving. The first step has zero gear-side speed, giving exactly the additional first-step rule.
4. **Automatic force.** Direction is −1, 0 or 1. Throttle is in `[0,1]`. The power divisor is at least one. Even a very large permitted power whose multiplication overflows positively is capped by the finite force before multiplication by the bounded throttle. The cut cases return zero. Holding force is zero and P alone locks.
5. **Manual force.** `params.rs:9–22,158–267` bounds engine values, ratios, clutch torque and inertia. `gear_side` limits the input speed and result. The ordered raw torque abscissae make every interpolation denominator positive and the interpolation share bounded, including adjacent points. The bite division occurs strictly between distinct bounds.
6. **Clutch arithmetic.** `mod.rs:482–515` separates zero limit, zero gap, slipping without meeting and meeting. In the meeting branch the step has the gap's sign and at least its magnitude. Division is by a nonzero step and the share lies in `[0,1]`. The remaining share is bounded. A held result follows the side with zero residual acceleration. At a stand its speed can remain zero only when the strict stall comparison allows it.
7. **Numerical bounds.** A deliberately loose bound suffices. Each interpolated torque has magnitude below 210,000 N·m, net torque below 600,000 N·m, and the angular increment below 20 million rad/s at minimum inertia. The ratio product is at most 10,000. With radius at least 0.05 m, the passed torque gives a finite force below \(5\times10^{10}\) N. No such estimate enters admission. The existing cap and strict stall branch leave a running speed in range or a stopped speed of zero.
8. **Force and view.** The sign of passed torque selects either drive or holding force, both nonnegative. At most one is positive. A stopped or turning engine only holds. Stalling preserves the force already made. View direction and selector follow the checked gear. Lamp values are total functions of ignition, phase and countdown.
9. **Refusal and cancellation.** A disallowed held attempt ends stopped with the lock failed, or with ignition off. Release removes the held level and unfinished turn. Either preserves the stopped shape. Cancelling an extended turn after its countdown expires already satisfies the waiting bound.
10. **Turning.** A newly permitted turn starts at one, with the current lamp condition. Consecutive ticks increment `k` and decrement positive `p`. Thus `p+k−1` is unchanged until expiry. An extended turn with an expired count has had at least two ticks. The count cannot overflow because firing occurs at the bounded duration. Lock loss cancels before increment.
11. **Firing and stall.** An off-start extended firing cannot precede `l`. An ordinary firing following expiry cannot precede `w+n`. An ordinary turn after a stall requires a previously running engine. The first firing therefore respects `F`, including a one-tick starter. A stall occurs no earlier than the first running step after firing, or the first step of a running start. This gives `B`, including a starter immediately turning on the stall tick. Firing installs the prescribed speed and clears hold and countdown.
12. **Age.** All other transitions increase age by one, weakening unchanged lower bounds. The special age-zero, first-step and earliest-firing rules have been established by the corresponding transitions. No subsequent transition needs to reconstruct those steps.

This argument starts from every admitted shape, including ones produced by editing a save. The tests below exercise that larger domain independently.

### 3.6 Formats, events and protocol

The current versions and the proposed changes are:

| Contract | Current | Proposed here |
|---|---:|---:|
| Snapshot, `C/snapshot.rs:10–20` | 12 | 13 |
| Protocol, `P/codec.rs:19` | 14 | 15 |
| Replay, `C/replay.rs:24–32` | 6 | unchanged |
| Checkpoint, `V/checkpoint.rs:11–25` | 3 | unchanged |
| Default rules, `S/data/rules/presets/default.toml:21` | 6 | unchanged |
| Country profile, `S/data/rules/countries/generic-right.toml:15` | 1 | unchanged |
| Settings, `G/settings.gd:23` | 1 | unchanged |

If preceding work takes either next version, increment its actual F0 version once. Preserve all earlier version history.

`S/crates/sim-core/build.rs:37–65` already hashes the simulation and road-network sources and manifests, workspace manifest and lock, build script and compiler. The code changes produce a new build identifier without a manual override. Input bytes and the outer recording layouts do not change.

Add independent wire types in `P/lib.rs:433–463,624–635`:

- `DrivetrainState { ignition, engine: EnginePhase, lamps: EngineLamps }`.
- `EnginePhase::{Stopped, Turning, Running}`.
- Four named booleans for battery, oil, engine and wait.
- `EngineStarted` and `StarterRefused(StarterRefusal)` with the five reasons above.

Add `StateUpdate.drivetrain`. Keep the existing selector and handbrake. The current automatic has no rev counter. Keep the manual direction's interim selector representation. No new input message or welcome table.

`V/convert.rs:142–164,412–430` converts these fields and events exhaustively. Update constructed state messages in `P/lib.rs:798–825` and `P/timeline.rs:106–149`. Check the other construction sites, including `V/host.rs:431–437` and `U/traffic_messages.rs:390–399`, which currently use struct updates.

Preserve compatibility refusals:

- `C/snapshot.rs:171–201` tests the next format. Add the actual immediate predecessor.
- `P/lib.rs:979–1008` retains version 9, the existing prior version 13 and the future-version check. Add F0's version 14 and update the named current version.
- `U/axles.rs:244–254` keeps the pre-cab hello and adds the immediate predecessor, checking both numbers.
- `U/replay.rs:670–709` keeps the nested format 11 case, adds the immediate predecessor and updates the reader version. Test both checkpoint and first replay frame, and the later-frame mismatch. Recompute the appropriate outer checksum.

`V/host.rs:201–245,306–324,494–520` continues to own atomic changes, held controls, pending presses and applied inputs. No production host change is expected.

## 4. Game

### 4.1 Startup, input and indication

In `B:1255–1294`, after `VehicleParams::from_toml` succeeds, set the game setup's `vehicle.engine_at_start = Some(EngineAtStart::Off)`. Both `start` and `start_world` enter here through `:86–113,1079–1101`.

Do not change the scenario default. Loading an accepted recording uses its own configuration. Taking it over and resetting it must retain that configuration.

In `B:132–167`, add `starter: bool` as the seventh script argument of `send_input`, after `look`. Keep ignition in `press`, which already resolves its name.

Add getters beside `B:311–345`:

- `ignition()` returns a boolean.
- `engine_phase()` returns `stopped`, `turning` or `running`.
- `engine_lamps()` returns the lit lamp names in the stable order `battery`, `oil`, `engine`, `wait`.

Before a state arrives, use off, stopped and empty. `take_events` at `:265–282` returns `EngineStarted` and `StarterRefused:<reason>`. Map reasons to stable lower-case keys with an exhaustive conversion.

`G/main.gd:49–52,323–329,451–484,623–644` adds ignition to the switch actions, reads the starter level and passes it with a default of false for scripts and the open menu. Keep the existing menu, list and timeline input rules.

At `:422–440,613–614`, show localized refusal messages. Use these five meanings, with keys under `drive.starter_refused`:

| Reason | English |
|---|---|
| `ignition_off` | Switch on the ignition first. |
| `running` | The engine is already running. |
| `selector` | Select P or N to start the engine. |
| `clutch` | Press the clutch to start the engine. |
| `neutral` | Select neutral to start the engine. |

An `EngineStarted` clears a still-current starter refusal. It must leave an intervening fault, replay, reset or other message intact. Keep message ownership explicit through `_say` and the existing replay-hint handling.

AC4 delivers the simulation and wire lamps, bridge readings, refusal feedback and help. Dashboard rendering is [T-2206](http://127.0.0.1:4400/t/T-2206), `project/tasks/T-2206.md:57–64`. No sound work under [D-0170](http://127.0.0.1:4400/decisions#D-0170).

### 4.2 Defaults and earlier saved settings

Add these rows immediately after `S/data/settings/controls.csv:36`:

```csv
ignition,gears,button,Y,right_stick,,,
starter,gears,button,U,left_stick,,,
```

Add `control.ignition` = `Ignition` and `control.starter` = `Starter (hold)` beside `S/data/text/texts.csv:273–274`. The existing stick-press names are at `:320–321`.

The proposed defaults are free in today's declaration. Record the new rows' design source, licence, date and grade D. Preserve the single plain date format and unquoted declaration required by `T/texts.rs:413–441,728–792`.

The help already reads `controls.actions()` and actual input names at `G/main.gd:668–706`. No hard-coded help or separate list of bindings.

**Earlier saved choices take precedence over newly introduced defaults.**

At `G/controls.gd:109–147`, while validating the existing bindings, retain which keys and pad inputs were explicitly and validly supplied for each row.

- Resolve keys and the pad independently.
- For ignition and starter only, remove each implicit default input already explicitly assigned to another drive control.
- Issue one warning per displaced input, naming its holder, input and displaced action.
- Do this before the existing duplicate-input warnings. Preserve existing handling of bad entries, removed actions, fixed controls, explicit hand-edited conflicts and list commands.
- An explicit empty key list stays empty. An invalid entry is not an explicit valid assignment.
- Freeing the old assignment makes the displaced default available again.

At `:159–186`, check the proposed input against the **current** resolved map as well as the candidate map. In particular a candidate must not steal an active new default by causing it to disappear during resolution. Preserve the existing exceptions for the action itself and its paired axis, and the list's reservations.

Loading performs no settings write. No settings-version bump or migration. A saved Y horn must never switch the ignition.

### 4.3 Scripted drivers and affected checks

Add a small, bounded `start_engine()` beside `G/main.gd:1088–1094`. For a scripted live drive, hold the brake, switch on once if needed, hold the starter until the bridge reports running, release it and leave the brake held. Return success or a named failure on timeout or lost simulation.

`drive_off()` awaits this helper before asking for D. Keep the selector acknowledgement. An already-running engine needs no toggle. Do not run this helper automatically for the player or on replay.

`drive_off()` covers the existing smoke, drawing, exercise, stop sign, district, instruments, wheels, vehicle model, settings, screen-size and screenshot drivers. Preserve their movement, timing, lamp, replay and geometry assertions.

Adapt the separate drivers:

| Site | Necessary change |
|---|---|
| `X/camera_epoch.gd:46–59,115` | Start before D. Supply false for the new argument on direct input. Preserve both camera jumps and reset acknowledgement. |
| `X/menu.gd:837–856` | Start before the move-off that produces the unread finish. |
| `X/rewind_finish.gd:83–125` | Add a bounded starting phase on both paths entering `off`, then D and the existing roll phase. Keep the other recording and six cases. |
| `X/row_gone.gd:38–58` | After the new attempt is observed, start and confirm running before D. Keep the original start tick, 60-tick guard and fault strictly before 180 ticks. |
| `X/contact_details.gd:110–127` | The same start and confirmation in `_move_off`. Keep the contact scenario, speed comparisons, units, replay and take-over unchanged. |
| `X/route_display_queries.gd:653–669,723–739` | Add false to direct input. Start and confirm running before D in `_paused_resize`, keeping query accounting and the move-off fault. |
| `X/screen_sizes.gd:685–711` | Before assigning the right stick to the shoulder through the actual page, free it by assigning ignition an unused button through the page. Preserve the long-input, collision and geometry tests. |

`X/exercise_change.gd:44–54` intentionally leaves a press unread when changing exercises. Keep it. `X/drive_help_bindings.gd:25–50` and `G/main.gd:1139` assign a long shoulder binding through settings. The new give-way rule handles these without weakening their checks.

Search again for every `send_input(` and direct `press("drive")` after the neighbouring handoff.

### 4.4 The controls check

Modify `X/controls.gd` surgically. Preserve the historical `BEFORE` inventory at `:65–96` and its comparison. Check the new defaults separately.

1. Part F (`:975–1109`) uses real Y and U before its existing selector sequence. Wait for ignition, turning and running, then release U. Preserve the recording, full rebind, numerical replay equality, take-over and accepted epoch checks. Include phase, ignition and lamps in the state comparison.
2. At `:102–109`, order `NEW_BUTTONS` so each destination is free. Keep the existing first six moves. Move `indicate_left` to MISC1 and `indicate_right` to PADDLE1. Then starter to RIGHT_SHOULDER, selector up to LEFT_STICK, ignition to DPAD_UP and selector down to RIGHT_STICK. Continue with the remaining moves in their existing relative order, omitting the moved entries. Check every non-fixed control is covered and function keys fit their range.
3. In finding F1 (`:734–752`), assign ignition MISC1 before the right-stick assignment to `look_right_shoulder`. Keep the complete longest-input test and Defaults.
4. In H (`:1269–1283`), assert `_holder(_named(_pad(JOY_BUTTON_MISC1)), ["fault_list"]) == ""` before taking it. Use MISC1 for the take and the press loop. Check the complete hint, including no-break spaces:

```gdscript
"Take over the replay [F14]   Close [F13 · Extra\u00a0button\u00a01]"
```

5. Keep J's hand-edited conflict checks and L's live/replay seeded walk. Preserve the replay wait introduced by [T-2327](http://127.0.0.1:4400/t/T-2327), `project/work/T-2327.md:28`.
6. Add part N after K and before M (`:239–246,1773–1848`). Change `PARTS` from 13 to 14.

**Part N1, earlier declaration.** After K frees its main, remove the two new rows from a copy of the current declaration. Clear their input events if present, keeping engine actions intact. Use a private store, declaration and main. On the real page assign horn Y, lights U and right shoulder RIGHT_STICK. Save `files/n.json` and copy its bytes to `files/n-before.json`. Free the main and wait for exit.

**Part N2, current declaration.** Start another main on exactly that file, without saving it first.

- Require exactly three displacement warnings. Horn keeps Y, lights keeps U, right shoulder keeps `right_stick`.
- Ignition has neither input. Starter has `left_stick` only. Check the map, page, help and actual input events. Y sounds the horn with ignition still off, U operates the lights, right-stick press looks over the right shoulder and left-stick press gives the ignition-off refusal.
- The help contains `Ignition [none]` and `Starter (hold) [Left stick press]`. The ignition row shows `none · none`.
- Refuse giving ignition Y, naming the horn. Refuse giving `look_left_mirror` the active left stick, naming the starter.
- Give lights M. Starter regains U and the warnings fall to two. Give ignition J. Y remains the horn's and the warning about right-stick press remains.
- Require exactly the four saved choices, restart on the same file and compare the entire map. Defaults restores both new controls and removes the known bindings.
- Free the main and leave M's player-file check intact.

Before changing the declaration or resolver, run N1 on today's code and retain its file. N2 should fail. At F2 compare N1's new file with the red run's file using `cmp`, byte for byte. `G/settings.gd:349` writes sorted JSON. Do not substitute parsed JSON equality.

## 5. Tests and implementation order

### 5.1 Red first

After an approved plan and a complete unedited F0:

1. Add the four drives, the behavioural drive tests and the game check. On the old implementation the ignition does nothing and the game already runs. Prove these failures with the existing interfaces first.
2. Add part N to the existing controls check before the new declaration. Preserve the old settings bytes. Run the entire check.
3. Add parameter and transition tests, observe the missing or accepted-invalid behaviours, then implement the table and state. A missing type or field is a compile-time red only where the new interface genuinely prevents a runnable test.
4. Add restoration counterexamples and independently generated cases before implementing the new predicates. Retain the passing real-save cases as regression guards.
5. Add wire tests, bridge tests, then game controls and scripted-driver changes. Run the relevant component tests after each layer. Do not report a compile failure as behavioural evidence.
6. Update documentation and run F2 only after the combined change is complete.

Capture command, exit code, named failing assertion, seed, machine, date and fingerprint at every stage. An unrelated failure is not a red result.

### 5.2 Tables, transitions and fixtures

Use `C/drivetrain/params_tests.rs`, `C/drivetrain/tests.rs` and a focused new `C/drivetrain/tests/start.rs` nested under the existing tests. Add the new test file to the exact compiler inventory at `T/drivetrain_alone.rs:39–49`. Preserve the isolation and production-word checks at `:52–119`, updating only the arithmetic comment to include `round`.

Update the existing state constructors, phase assertions, selector event names and compatibility tests at `C/drivetrain/tests.rs:26–56,103–125,181–204,713,810,876–915,1037–1115`. The old manual stopped cases become explicit phases. Test non-neutral taken/asked mismatch separately.

Fixture details:

- In `plain()` (`:78–92`), set the starter to 0.5 rpm **after** the last mutable use of `engine` at line 84 and before borrowing the clutch.
- In `params_tests.rs:207–225,311–323`, move the smallest whole-table stall case to a paired starter/stall test. The engine's own smallest positive stall remains legal. With both speeds at `from_bits(1)`, the refusal must name the starter's ordering. With stall `from_bits(2)` and starter `from_bits(1)` the table passes.
- In `CORNERS` (`tests.rs:918–1001`) keep the smallest torque-point spacing and pedal bounds. Use bits 2, 3 and 4 for the smallest whole-engine triple, and set starter speed to `stall.next_down()` in the speed helper. Keep the mixed and largest triples.
- In the existing seeded restart construction, set a consistent phase, speed, ignition, clutch predicate and hold. Keep the finite-number walk.
- Run `T/input.rs:52–96` before removing precisely the starter and ignition from its unread-input helper. Keep every other ignored field and the moving-car byte-equality test.

Named tests and minimum coverage:

| Test | Evidence |
|---|---|
| `a_starter_belongs_to_every_drivetrain` | Both schemes, each table omission, unselected bad variant, first and named substitution, ordering, wrong lock, manual-only speed, unknown fields and full refusal messages. |
| `starter_times_are_rounded_once` | Half ticks, smallest positive values, absent pair, maximum times and factor, NaN and infinities, 0.125 s → 8. `0.1 × 1.25` gives 6 → 8. Reject 0.125 × 1.04 and 0.01 × 2 when rounded durations coincide. |
| `ignition_and_starter_have_different_edges` | Off refusal, simultaneous ignition and hold, retry while held, release/repress, release one tick early, switch-off mid-turn, hold through firing, fresh press while running, force on the following tick. |
| `a_start_uses_the_lock_after_the_shift` | Automatic P/N acceptance and R/D refusal, brake interlock, simultaneous selector presses, moving neutral, manual neutral versus pending request, clutch threshold at raw values 42,597 and 42,598 for the fixture's 0.65 bite end, loss and recovery during a turn. |
| `the_first_turn_decides_the_duration` | Wait loading, countdown with no starter, first and last lit tick, first dark tick, cancellation, half-finished start, factor retained after expiry, ignition cycling and stall without preheat reload. |
| `a_wait_longer_than_the_extended_start_ends_with_the_start` | Firing clears a still-positive wait. A later stall and immediate restart use the ordinary duration. |
| `the_starting_lamps_are_the_state_of_the_engine` | Every phase and ignition combination, preheat expiry, firing, stall, release and reset. Automatic zero speed throughout. |
| `a_stall_can_start_again_in_the_same_tick` | Preserve stall-tick force. A permitted held starter turns immediately, including a one-tick firing. A release leaves stopped. |

Also keep the existing manual pull-away, shift, hold, reverse, coast, stall, ceiling and force tests. Run parameter and transition suites through the isolated drivetrain crate as well as `sim-core`.

### 5.3 Restoration regressions and class tests

**Classes under system-model rule 25:** rounded lookup coordinates, converted thresholds, inconsistent current phases, progress older than the attempt, and first-step gear selection. Each gets the specific witness and a generated family.

Use `C/lib.rs:612–670,823–889`'s real simulation and damage pattern. Extend the existing test-only drivetrain setters at `C/drivetrain/mod.rs:370–380` sufficiently to damage individual start fields. No production mutation API.

For each real or deliberately edited save, encode a proper snapshot with the current header and checksum. Exercise `Sim::from_snapshot` **and** `Sim::restore`. On acceptance, compare the re-encoded bytes, view and a common suffix of steps. On refusal, check the named reason and unchanged running state (§5.5).

#### Specific cases from the reviews

1. **Rounded torque collision.** On the manual fixture change only the full-torque table to:

   ```toml
   full_torque_nm = [[800.02515,120.0],[800.0252,600.0],[801.0,120.0]]
   ```

   Start running in neutral with the accelerator at raw 9,377, then 65,535. Assert consecutive distinct rpm points have identical converted angular speed. Pin the actual first and second speeds, approximately 83.77845001 and 133.775955 rad/s, using the existing `f32` step and bit comparisons. Restore both and continue. The old 128.775803 upper estimate must have no role.

2. **Smallest converted speeds.** With starter, stall, idle and maximum rpm at `f32::from_bits(1..=4)` respectively, prove all four convert to zero. From running, request first at rest with clutch and accelerator released. The slot fits, the clutch holds, and the engine runs at zero. Restore and continue. Reject a first-step hold on the ordinary positive-threshold fixture. Include neighbouring raw values that collapse or separate on conversion.

3. **Neutral after firing.** On the off-start manual, fire at age 180. Test actual neutral coast and full-throttle successors and the later firing at 181. The first two leave approximately 45.42957 and 56.8879 rad/s. A firing leaves converted stall with starter held.

   At age 181 change the released, running neutral state to 70 rad/s. Establish that the specified real transitions do not produce it. **Accept and continue the edited save.** At age 180 refuse 70 as a bad firing state. Also refuse `stall.next_down()`, `CEILING.next_up()`, infinity and NaN at later ages. This replaces plan 5's padded-window test.

4. **WN.** Use manual neutral lock, `n=3`, `l=6`, `w=12`, governor cap 10 N·m. Fire at 6. With the starter held and neutral taken, the coast stall produces ordinary turn 1 at 7 and turn 2 at 8. Refuse a stopped, ignition-on, neutral, starter-held edit at both ages and any later age. Keep released-starter and reverse-in-gear witnesses with their locks checked. An ordinary turn numbered 3 is invalid.

5. **Same-tick distinction.** Running-start manual, clutch lock, constant 600 N·m holding torque, ordinary 150 rpm fit window, first requested, clutch fully down and no accelerator. The engine can coast to a stall on step one. Held starter leaves a turn immediately. Released starter leaves stopped. A mutation postponing the starter until the next tick must fail this test.

6. **Strict stall boundary.** Use the six-tick firing fixture and governor caps 17.49, 17.5 and 17.51 N·m. Check the real step at 7 against the strict converted threshold. Preserve equality on the running side. These are behavioural tests, not restore-time torque limits.

7. **First reverse.** From an off start, simultaneous ignition, clutch down, starter and reverse give reverse taken on the first step. Refuse the edited pending reverse with `k=1`, `wait_lit=true`, `p=180`. Repeat for a one-tick starter which fires immediately. Repeat after a reset at tick 301. Check the corresponding neutral-lock refusal. Then drive the ordinary manual past 0.3 m/s using `T/drivetrain.rs:29–51`, request reverse with the clutch down, and restore the legitimate neutral/pending-reverse state immediately and five ticks later.

8. **Attempt age.** The off-start sedan may be at turn 1 after one step, never 2 or 47. At age 48 only a firing in P or N is valid. R or D becomes possible at 49. Repeat after a late reset with the start controls applied on the reset tick. At zero steps alter each configured field in turn. Refuse a countdown or starter progress copied from the preceding attempt.

9. **Ordinary manual stall.** Keep the real running-start sequence taking first with clutch open, then letting it in. Confirm the fixture's loaded stall at step 3 and neutral or a permitted new turn at step 4. These are positive witnesses. No general lower bound based on their torque is implied.

#### Seeded closure test

Add `every_admitted_drivetrain_steps_to_an_admitted_drivetrain`, with a fixed printed seed such as `0x5EED_2205_0001`. Extend the existing `Dice` and boundary walk at `C/drivetrain/tests.rs:544–562,876–1034`. Report seed, case, table, predecessor, age and input on failure.

Generate cases by construction from an independent test description of the rows in §3.4. Do not call the production validator to discard unwanted samples.

- Include every lock, both configured starts, ordinary and diesel tables, minimum and maximum durations, every gear count and valid requested/taken relationship.
- Include timing triples `(n,l,w)` of `(3,3,0)`, `(3,9,6)`, `(3,6,12)`, `(48,48,0)`, `(60,180,180)` and a one-tick starter. Include `w` immediately below, equal to and above the extended duration.
- Construct stopped, turning and running states independently, including artificial in-range speeds with no known history. Include deliberately unreachable states such as the 70 rad/s case.
- Choose zero, first, earliest-firing, just-later and large ages. Construct only the firing shape at the earliest firing age. Respect initially zero forward speed.
- Generate checked parameter corners and intermediate values. Include adjacent representable torque rpm values at the low, middle and high ends, identical converted coordinates, sharp changes in either direction and maximum 32-point curves.
- Exercise finite signed speeds including zero, both sides of 0.3 m/s, both sides of gear fit, very large values and the clamp. Exercise raw pedal endpoints, bite neighbours, all lever values, conflicting presses and combinations of ignition, hold and release.
- Check **the predecessor first**, round-trip its bytes, then step it. Require finite valid `Push`, correct sign exclusion and park lock, finite valid view, consistent gear and lamps, valid event sequence and successor admission at `a+1`. Exercise several further steps from generated predecessors.
- Include independently constructed invalid states in a separate test. Change one relationship at a time, require the intended reason and never a panic.

Use the small timing grids to walk every turn and countdown boundary. For automatics compare the integer phases against actual transitions for both starts and every selector. For manuals follow complete off-start and running-start prefixes with both slots retained in the recorded state. Walk all real paths through admission. Compare only shape-valid classes when checking age boundaries.

The manual walk establishes coverage and catches false refusals. It does not certify the minimum reachable age of every speed and gear combination.

### 5.4 Four recorded drives

Add these four files under `S/data/scenarios/`. No other recorded input changes.

Use seed 1, `exercise = "../exercises/free.toml"`, `rules = "../rules/presets/default.toml"`, `traffic = "none"`, `engine = "off"`, `expect_faults = []`, `expect_finished = false`. Use the sedan or `../../crates/sim-core/tests/vehicles/manual.toml` as indicated.

`V/scenario.rs:174–209` replaces held inputs at each entry. Repeat every continuing held field in the new entry. Presses last one tick. The schedule below uses zero-based **input** ticks. The resulting simulation tick is one greater.

| New file | Entries and expected results |
|---|---|
| `engine-start.toml` — sedan, 600 ticks | Brake from 0. Ignition 30. Starter 60–119. Fires 107. D and centre mirror 120, left shoulder 160, retaining brake. Throttle 0.5 at 200, brake 0.3 at 380. Prove no drive before firing and subsequent movement. |
| `engine-refused-in-gear.toml` — manual, 600 | First held from 0. Ignition 30. Starter 240–299 without clutch, one `Clutch` refusal and no turn. Clutch fully down from 330. Starter 360–479. Fires 419. Stands throughout. |
| `engine-wait-lamp.toml` — manual, 780 | Clutch down throughout, neutral. Ignition 30, wait lit 30–209. Starter 60–299, fires 239 after 180 ticks. Switch off 360, on 420. Wait expires after 599. Starter 630–719, fires 689 after 60 ticks. |
| `engine-stall-and-start.toml` — manual, 720 | Clutch down, ignition 30, starter 240–329, fires 299. First and centre mirror 330, left shoulder 370. Release clutch at 410 without throttle. Verify a stall and warning lamps. Clutch down again at 480, starter 510–599. Fires 569 without a renewed wait. Keep first requested. |

Give each file a short account of its purpose and replay command. Keep the existing manual stall drive's observations (`S/data/scenarios/manual-stall.toml:16–35`).

Add `U/engine_start_drives.rs`, using `U/drivetrain_drives.rs:16–42,177–253` as the example. Named tests should identify the four files and check their exact firing ticks, count of refusals and starts, speeds, lamp intervals, movement and stall. Compare the simulation's view to the server's decoded wire state at each tick.

`V/bin/sim-headless.rs:64–108` checks faults and finish only. Run its `--check` for all four **and** the assertions above. The existing general scenario suite at `U/scenarios.rs:54–100,431–457` must include them automatically.

### 5.5 Continuation, damage and atomic refusal

Add `every_start_phase_restores_and_continues` in `T/drivetrain.rs` and extend the server coverage.

Run the four drives twice. Save every tick of the short drives and restore every phase boundary, including the ticks before, on and after a transition. Keep the original 38 drives' restoration coverage.

Use one additional continuous drive long enough for multiple key frames. Arrange actual starts across the 300-tick boundary, one with an expired lamp but an extended turn still in progress. Include a stall, restart, reset at or after 301 and a new turn on that reset tick. Arrange one retained replay whose first frame itself is mid-turn.

For each selected boundary:

1. Save a snapshot, use both restore APIs and compare bytes. Apply identical remaining inputs. Compare successive snapshot bytes, hashes, drivetrain view, pose, applied events and faults with the uninterrupted run.
2. Through a real `Host`, round-trip a `Control::Snapshot` checkpoint, including a held starter, pending ignition press and a pending reset where applicable. Compare the suffix and the first applied input after restore. Include real-time pacing with supplied clock advances for pending-control cases.
3. Encode and decode the replay. Use `Replay::state_at` at the boundary, on each side and at the end. Verify the same simulation result.
4. Use `PlayReplay`, `PlayFrom` or `PlayMoment` and `TakeOver` with the correct epoch. A jump has no old events. The next live input must continue exactly as the equivalent uninterrupted drive.
5. Compare a recording with the same class and drawing but different starter configuration. Its original engine start, duration and lock survive load, take-over and reset. Preserve `U/replay.rs:748`'s recorded-vehicle behaviour.

For invalid saves, use test-only setters to make inconsistent in-memory state before encoding. For the server, construct a legal mid-turn recording with a distinctive duration, change its saved duration so the turn is already complete and repair the inner and outer checksums. Locate the encoded field unambiguously and assert a single match. This exercises the admission failure beyond the checksum.

Run through snapshot restore, checkpoint restore and replay load. Also test corruption, trailing bytes, unknown encoded enum, earlier format, wrong build, wrong setup and mismatch at a later key frame.

A failed `Sim::restore` preserves the receiver's snapshot byte for byte. Its next step agrees with an undamaged twin. Follow `U/replay.rs:575–636` for host refusal. Compare the epoch, live state, held input, pending reset, presses, replay bytes, pause state and next advance with the twin. Require `Declined` with the expected change and specific reason.

### 5.6 Protocol and game evidence

In `P/lib.rs:766–935`, cover every phase, lamp pattern and refusal, with selector and starter events together. Retain the input byte pins and existing press-bit tests. Use `P/timeline.rs:106–205` to test skipped intermediate states, accepted epoch changes, discarded old events and refusals.

`V/convert.rs:421–430,462–506` must preserve the starter level, ignition bit and representation of all five reasons. Confirm the existing look, handbrake, brake lamps and selector remain correct.

Add `X/engine_start.gd` and `X/engine_start.tscn` with their Godot-generated UID as appropriate. Start with a 6,000-frame cap. Require `ENGINE START OK` or a named `ENGINE START FAIL` and nonzero exit. The new scene uses `LocalHome`, a fresh `--run-dir`, private settings and replay, and the real game, bridge and server.

Use the same bounded input-event and wait technique as `X/controls.gd:169–246` and its helpers near the end. Keep `_held`, `_used`, `_place`, `_done`, `_shows` and `_finish` local to this scene. Release every input on exit, including failure. Await the state changed by each tap before the next tap.

| Part | Required evidence |
|---|---|
| A | Start free driving. Hold S, use F through R, N and D, observing each. Release S and hold W for 60 **simulation** ticks. Speed stays below 0.5 km/h. This is the first red on today's game. |
| B | For every mode in `modes.all()`, start its first exercise and wait for a drawn state. Ignition off, stopped, no lamps. Exercise changes and Backspace start fresh. |
| C | Check three binding cases at each of 1280×720 and 960×540. Defaults, ignition set to `Kp Multiply`, and lights set to U. Check the exact new help entries, including displaced starter. Require the viewport, 24-pixel instrument gap and instruction clearance of `X/drive_help_bindings.gd:39–50`. Defaults restores the complete original help. |
| D | New free drive. Hold U while off. See the ignition refusal. Press Y while holding U. Observe turning with exactly battery, oil and engine, then running with none. Release U and stay running. The starter message clears. |
| E | Y off, then Y on. Brake and select D. Hold U for 60 simulation ticks. See the selector refusal and a stopped engine. |
| F | Release U, select N with R, hold U. Observe turning then running, release and verify the lamps. |
| G | Select D, drive above 2 km/h and brake below 0.5 km/h. |
| H | Backspace. Confirm the attempt start changed, ignition off, stopped and no lamps. |
| I | Start a **new free exercise** to make a clean recording. Use the right-stick press for ignition and left-stick press for starter. Sample every physics frame by simulation tick. Observe turning and running, release, wait at least 40 simulation ticks, switch off and wait at least 40 more. |
| J | After releasing everything, save with K and play with P. Require the successful save and playback messages, a new accepted epoch, and a replay range containing the recorded interval. Compare ignition, phase and lamps at every common tick. Require overlapping samples for turning, running and stopped-after-running. |
| K | Write a no-starter sedan, a bad `slow` truck variant and a valid neighbour into private folders. Check the complete errors of §3.1 through `vehicle_files` and `start`. The start error is the path, `: ` and the exact reason. The valid menu entry remains usable. A failed start leaves no welcome or running server. |

In part C, normalize no-break spaces for text comparisons. Require `Ignition [Y · Right stick press]`, `Starter (hold) [U · Left stick press]`, `Ignition [Kp Multiply · Right stick press]` and the displaced `Starter (hold) [Left stick press]` as applicable.

Use a bounded `_sim_ticks(count)` which records the observed initial tick and waits for at least that tick plus `count`. The existing frame-count helper cannot establish a simulated duration. The bridge can skip ticks, so exact firing counts belong to the Rust drives. A replay without common samples in any of the three required phases fails.

### 5.7 Prove the tests discriminate

After green, deliberately introduce one fault at a time in this task's own changes. Run the named test, require failure, restore that exact hunk and verify the fingerprint. No fault is left in the final tree.

| Mutation | Test that must fail |
|---|---|
| Skip serialization of `starter_held` | Held continuation and refusal-edge tests. |
| Use the current wait lamp to choose duration every tick | Wait-lamp drive and latched-duration test. |
| Leave preheat positive at firing | Longer-wait test and successor admission. |
| Accept `k = duration` or remove countdown linkage | Invalid-state grid and generated boundary cases. |
| Use overall tick in place of attempt age | Late-reset invalid turn. |
| Allow pending first-step reverse | Creation and late-reset turning/firing regressions. |
| Reject every first-step clutch hold | Subnormal real save. |
| Delay a stall's starter until the next tick | The 600 N·m held/released witness. |
| Use the low end of the clutch bite for the lock | Half-pedal and adjacent-input tests. |
| Remove the game's off-start override | Engine-start parts A and B. |
| Disable saved-choice precedence | Controls N2. |
| Remove the current-map holder check | N2's attempt to take the starter's left stick. |

No mutation relies on a torque window or an inadmissible stopped-neutral witness.

## 6. Regression and evidence gates

### 6.1 Evidence rules

Use a fresh private evidence root for this task, with separate scripts, source copies, outputs, manifests, tagged drive captures and a final index. Keep evidence outside the tracked product. Never reuse another task's output directory.

Run from the repository root unless a command explicitly changes directory. Use `nix develop` for the build tools. Keep the simulator build and game checks serial. Use `H/T-2250/scripts/quiet.sh` before cargo and the gate, and `power.sh` before long runs. Record their results. Do not kill another session's processes.

Every result records the exact command, compiler, machine, UTC time, exit status, duration and before/after input fingerprints. Store stdout and stderr. Check the command's status separately from searching its output.

Use a checked manifest generator covering `crates`, `data`, `Cargo.toml` and `Cargo.lock`, with relative paths, SHA-256 per file, C-locale ordering and a full 64-hex digest. Verify every collection and hashing subprocess. The command in §1.2 defines the successful result.

Use a separate game-input manifest covering:

- `run.sh`, the project file and extension declaration.
- All source scripts, scenes, UIDs and all game-side TOMLs, excluding generated `.godot` contents.
- In particular `district_contact.toml`, `district_route_quiet.toml`, `traffic_frames.toml` and `traffic_frames_data.toml`.
- The settings page read by the screen-size check, the relevant data and the Godot executable identity.

Keep separate manifests for the ordinary and test-support bridge products. The latter replaces the same library. Keep the district pack's digest and the compiler identity with the result.

The scene inventory must equal the files actually present. At this read there are **27 scenes, 24 primary headless scenes**, plus the files-only mode of the picture scene. At F2 expect 28 and 25 respectively, subject to explained neighbouring changes.

### 6.2 Runner self-tests

The handover runner is evidence tooling. Write its tests before accepting its results. Preserve the earlier 44-case coverage described in `H/T-2205/plan-5.md:627–786` and extend it for the current inventory.

Use isolated temporary directories and controlled command outcomes for the runner's own failure tests. The product and regression checks use real dependencies.

Require failure on:

- A busy build or gate, power refusal, changed compiler, malformed or missing fingerprint, failed discovery, hash or sort, nonzero cargo status, or a changed tree.
- A missing or extra drive, stale capture, failed or partial `--check`, missing final tick, malformed rows, preparation failure, changed pack or binary, missing tag, failed comparison or unexpected historical line.
- A missing scene, unexpected scene, incomplete input manifest, changed game input, bridge or executable, wrong run-folder form, reused folder, missing OK, wrong OK, a printed OK followed by nonzero exit, script failure or failed log scan.
- A failed contact example, absent `contact.txt`, absent `district-contact.replay`, either empty or stale, and a failed contact run. Require a separately tested successful preparation and successful 40,000-frame launch.
- A screen-size run with either preparation missing, an incomplete route manifest, incorrect feature build or failed ordinary trace comparison.

Check that a failed run publishes no success tag. Include successful controls, row, contact, route and screen-size preparations. Record each case by name and the actual total. A runner whose self-tests fail supplies no evidence.

### 6.3 F0, F2 and the 38 drives

At F0 take the complete baseline **before any source, data or test edit**. At F2 repeat from the finished tree. Rebuild and capture again after any review fix, under a new tag.

From the root:

```sh
M=driving-simulator/Cargo.toml
nix develop --command cargo build --locked --manifest-path "$M" -p sim-server -p district-gen
nix develop --command cargo run --locked --manifest-path "$M" -q -p district-gen -- \
  driving-simulator/data/worlds/district.toml driving-simulator/local/worlds/district.network
```

For each tagged capture:

1. Save the input manifest. Require successful build and pack generation. Hash the resulting `sim-headless` and `district.network`.
2. Run `python3 -B project/reviews/T-2151/baseline/baseline.py capture "$capture"` inside `nix develop`. Use a new folder. Require exit zero and exactly one complete raw CSV per current scenario.
3. Independently validate the header, row count, tick sequence, single final marker and expected scenario inventory. Distinguish the eight nested starting-position files from drives.
4. Rehash source inputs, binary, compiler and pack. Require unchanged hashes through the capture. Invalidate a moving capture, investigate its cause and repeat in a fresh folder. Keep the failed evidence too.
5. Run both comparisons below. Publish a tag only after every check succeeds.

**Comparison A, the actual change.** Copy `Q/baseline.py` into private evidence before running its `derive` command. Its `:70–79` writes beside itself. Never derive over the historical files.

Derive F0's table there. Use its comparison logic at `:42–67,83–98`, selecting exactly the pinned 38 F0 names for F2. Check the two inventories separately. F2 adds precisely the four names in §5.4.

Require equality of every original path row, ordered fault record, finish, stop signal, input length and `final_tick`. Compare the raw named fields as well as the hashes. A changed final state hash is expected from the build and saved layout. It is not a reason to ignore another changed field.

Require the tagged F0 input manifest to equal the initial untouched F0 manifest. Compare F0 and F2 manifests against the reviewed edit list. Any unrelated difference is investigated and the affected baseline retaken.

**Comparison B, historical continuity.** Run:

```sh
nix develop --command python3 -B \
  project/reviews/T-2151/baseline/added-T-2202/added.py compare "$capture"
```

`Q/added-T-2202/added.py:34–50` compares the original 27 and four additional drives. Its expected exit is 1 with the exact known difference report. Require successful completion and the complete sorted report. An arbitrary nonzero exit does not pass.

I reproduced this F0 expectation in memory using `S/target/debug/sim-headless data/scenarios/<name>.toml --check` from the simulator folder, with the existing pack. All 38 passed, 86,725 path rows, 14 clean drives. Binary, pack, scenarios and both tables retained their hashes during the run.

```text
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

At F2 the only additions to that report are the four new drives, each `in neither table (a new drive)`. Expect 42 drives, 24 with faults and 18 clean if the F0 inventory stays as read.

An additional F0 difference needs the preceding task's handoff and an independently renewed F0 capture. Do not automatically bless whatever the first comparison prints. This planning-time prebuilt run is a cross-check. The builder must still produce a fresh, bracketed F0.

### 6.4 Rust gates and measurements

Run these on untouched F0 and final F2, recording all errors, failures and ignored tests:

```sh
M=driving-simulator/Cargo.toml
nix develop --command cargo fmt --manifest-path "$M" --all --check
nix develop --command cargo clippy --locked --manifest-path "$M" --workspace --all-targets -- -D warnings
nix develop --command cargo test --locked --manifest-path "$M" --workspace --no-fail-fast
```

During the build, run the focused core, isolated drivetrain, server and protocol suites. Run the new closure and numeric regressions in debug and release. A failure in a neighbour's untouched code is recorded separately. Do not reformat unrelated work.

Use the following cargo arguments with `nix develop --command cargo test --locked --manifest-path "$M"`:

```text
--release -p sim-core --test drivetrain a_manual_gearbox_costs -- --ignored --nocapture
--release -p sim-core --test axles an_axle_costs -- --ignored --nocapture
-p sim-core --test drawn nothing_drawn_is_read_by_the_simulation -- --nocapture
-p sim-core --test drawn cab_layout_bytes -- --ignored --nocapture
-p sim-server --test axles state_update_bytes -- --ignored --nocapture
--release -p sim-server --test traffic_messages the_size_of_a_state_message_with_0_50_and_200_vehicles_near -- --nocapture
--release -p sim-server --test recording what_a_recording_costs -- --ignored --nocapture
```

The measurement sites are `T/drivetrain.rs:291–318`, `T/axles.rs:174–196`, `T/drawn.rs:112–166,181–277`, `U/axles.rs:205–242`, `U/traffic_messages.rs:289–408` and `U/recording.rs:94–239`.

- Take three independent warmed timing runs, preserve their individual values and compare medians. Keep the same machine and comparable power conditions.
- Add an ignored release measurement in the integration tests, outside the deterministic drivetrain module. Measure ordinary and maximum-length torque tables and maximum starter durations, for running, turning, snapshot load and refusal. Use a measurement-only baseline after the untouched F0 capture if new instrumentation is needed. Prove its production inputs are unchanged.
- Report tick cost and whole-restore cost separately. Compare the valid ordinary and maximum table cases. No timing threshold derived from a single noisy run.
- Measure state bytes with ignition off, turning, running, a refusal and a firing. Separate fixed field cost from events and traffic. Retain the per-nearby-vehicle bounds.
- Measure snapshot bodies, checksums and other header bytes, both key frames and the 400-input replay. Reconcile bytes with the two embedded snapshots. Verify the input and welcome layouts remain unchanged.
- Recheck the 32 MiB retained-history policy with quiet and busy traffic. Record retained ticks, first eviction, memory, file size and restore cost. Include controls binding time and settings-file bytes from the game check.

The [T-2259 recording measurements](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/recording.md) at `:86–130` are a comparison point, including 2,743 and 2,750-byte key frames and a 12,377-byte replay. Refresh them from F0 before attributing any difference.

### 6.5 Complete headless game gates

At F0 run every existing check unmodified, including `controls`. At F2 run them all plus `engine_start`. Serialize the runs. Give each its own log, and each required run folder a fresh direct child of `driving-simulator/local/checks`.

`S/run.sh:20–38` builds the bridge and pack and imports changed scripts. Use it for every game check.

From `driving-simulator/`, the log and run-folder forms are:

```sh
mkdir -p local/checks
run="$(mktemp -d "$PWD/local/checks/$scene.XXXXXX")"
./run.sh --headless --log-file "$run/check.log" \
  "res://tests/$scene.tscn" --quit-after "$frames"
```

```sh
./run.sh --headless --log-file "$run/check.log" \
  "res://tests/$scene.tscn" --quit-after "$frames" -- --run-dir="$run"
```

Require exit zero, the current process's correctly named OK line, and no scene failure or script error. Examine expected intentional error output separately, including the screen-size test's blocked settings backup. Exiting at `--quit-after` alone proves nothing.

The inventory comes from [the game's checks](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/checks.md), `:44–116`.

| Scene | Frames | Form |
|---|---:|---|
| `smoke` | 1,200 | log |
| `drawing` | 900 twice | log, default and `-- --fps=120` |
| `camera_epoch` | 6,000 | run folder |
| `paths` | 60 | log |
| `exercise` | 9,000 | log |
| `exercise_change` | 1,500 | log |
| `stop_sign` | 3,000 | log |
| `rewind_finish` | 30,000 | log |
| `instruments` | 3,000 | log |
| `district` | 6,000 | log |
| `street_drawing` | 600 | log |
| `zebra_follows_road` | 600 | run folder |
| `traffic` | 40,000 | log |
| `wheels` | 2,400 | log |
| `vehicle_model` | 3,000 | run folder |
| `row_gone` | 3,000 | prepared run folder |
| `contact_details` | 40,000 | prepared run folder |
| `route_display_queries` | 200,000 and 400,000 | both builds, below |
| `menu` | 7,000 | run folder |
| `practice_profile_text` | 600 | run folder |
| `settings` | 10,000 | run folder |
| `controls` | 12,000 | run folder |
| `drive_help_bindings` | 600 | log |
| `screen_sizes` | 40,000 and 2,000,000 | both prepared cases, below |
| `engine_start` | 6,000 initially | run folder, red and F2 |

Run `controls` in full at both gates with the previously failing `--seed=194180` and fresh printed seeds. Preserve the pre-existing accepted-epoch wait. Investigate intermittent failures against the same seed at F0. Do not hide them by reporting only a passing retry.

**Row preparation**, `E/replay_after_a_fault.rs:1–31`:

```sh
run="$(mktemp -d "$PWD/local/checks/row_gone.XXXXXX")"
nix develop .. --command cargo run -q --example replay_after_a_fault -- "$run/after_a_fault.replay"
test -s "$run/after_a_fault.replay"
./run.sh --headless --log-file "$run/check.log" res://tests/row_gone.tscn \
  --quit-after 3000 -- --run-dir="$run"
grep '^ROW GONE OK ' "$run/check.log"
```

**Contact preparation at F0 and F2**, `E/contact_replay.rs:11–25,62–65`, `X/contact_details.gd:14–50,88–127`:

```sh
run="$(mktemp -d "$PWD/local/checks/contact_details.XXXXXX")"
nix develop .. --command cargo run -q --example contact_replay -- "$run"
test -s "$run/contact.txt"
test -s "$run/district-contact.replay"
./run.sh --headless --log-file "$run/check.log" res://tests/contact_details.tscn \
  --quit-after 40000 -- --run-dir="$run"
grep '^CONTACT DETAILS OK ' "$run/check.log"
```

The runner checks each status before proceeding. Both files must be regular, newly created and unlinked. Keep `X/district_contact.toml:1–9` in the input manifest. Keep the original contact replay, movement fault, recorded speed bits, units, jump and take-over assertions.

**Route preparation**, `E/route_display.rs:158–197`, `X/route_display_queries.gd:1–8,124–197,463–485`:

```sh
input="$(mktemp -d "$PWD/local/checks/route_display_input.XXXXXX")"
nix develop .. --command cargo run -q --example route_display -- "$input"
test -s "$input/input.txt"

run="$(mktemp -d "$PWD/local/checks/route_count.XXXXXX")"
BRIDGE_FEATURES=test-support ./run.sh --headless --log-file "$run/check.log" \
  res://tests/route_display_queries.tscn --quit-after 200000 -- \
  --run-dir="$run" --input="$input" --build=test-support
grep '^ROUTE DISPLAY QUERIES OK test-support count,measure,sweep' "$run/check.log"

run="$(mktemp -d "$PWD/local/checks/route_ordinary.XXXXXX")"
./run.sh --headless --log-file "$run/check.log" \
  res://tests/route_display_queries.tscn --quit-after 400000 -- \
  --run-dir="$run" --input="$input" --build=ordinary
grep '^ROUTE DISPLAY QUERIES OK ordinary trace,timing' "$run/check.log"
```

Save the ordinary F0 `"$run/files/route-trace.txt"` under its original checks folder. At F2 regenerate the input, run both builds and append `--baseline="$F0_TRACE"` to the ordinary command, using the absolute live F0 path. Require the complete trace comparison. Leave the ordinary build installed.

**Screen sizes**, `X/screen_sizes.gd:14,41–86`. Use the function below for headless and window runs. Both example outputs are required.

```bash
check_screens() (
  set -eu
  name=$1
  frames=$2
  shift 2
  unset BRIDGE_FEATURES
  mkdir -p local/checks
  run=$(mktemp -d "$PWD/local/checks/screens.XXXXXX")
  nix develop .. --command cargo run -q --example contact_replay -- "$run"
  nix develop .. --command cargo run -q --example replay_after_a_fault -- "$run/after_a_fault.replay"
  test -s "$run/contact.txt"
  test -s "$run/district-contact.replay"
  test -s "$run/after_a_fault.replay"
  ./run.sh "$@" --log-file "$run/check.log" res://tests/screen_sizes.tscn \
    --quit-after "$frames" -- --run-dir="$run" --case="$name" --seed=2327
  grep "^SCREEN SIZES OK $name " "$run/check.log"
)
check_screens regressions 40000 --headless
check_screens geometry 2000000 --headless
```

**Picture file handling**, `S/run.sh:39–71`, `X/picture_output.gd:125–134,178`:

```sh
run="$(mktemp -d "$PWD/local/checks/picture_files.XXXXXX")"
./run.sh --headless --log-file "$run/check.log" res://tests/picture_output.tscn \
  --quit-after 30000 -- --run-dir="$run" --case=files
grep '^PICTURE FILES OK ' "$run/check.log"
```

Retain the two expected failures in the checks page at `:216–225`. Run each in a new folder, require the specific missing-picture failure and nonzero exit. Never accept a stale image or log.

### 6.6 Window commands for the session

AC4's required game evidence is headless. These additional regressions need an unlocked graphical session. Use Bash, from `driving-simulator/`, with the ordinary bridge, serially. Capture comparable F0 and F2 pictures when available.

```bash
set -eu
unset BRIDGE_FEATURES
mkdir -p local/checks

for size in 1280x720 960x540; do
  run=$(mktemp -d "$PWD/local/checks/picture_output.XXXXXX")
  ./run.sh --resolution "$size" --log-file "$run/check.log" \
    res://tests/picture_output.tscn --quit-after 30000 -- --run-dir="$run"
  grep '^SCREENSHOTS OK ' "$run/check.log"
  grep '^PICTURE OUTPUT OK ' "$run/check.log"

  run=$(mktemp -d "$PWD/local/checks/contact_details.XXXXXX")
  nix develop .. --command cargo run -q --example contact_replay -- "$run"
  test -s "$run/contact.txt"
  test -s "$run/district-contact.replay"
  ./run.sh --resolution "$size" --log-file "$run/check.log" \
    res://tests/contact_details.tscn --quit-after 40000 -- --run-dir="$run"
  grep '^CONTACT DETAILS OK ' "$run/check.log"
done

run=$(mktemp -d "$PWD/local/checks/row_gone.XXXXXX")
nix develop .. --command cargo run -q --example replay_after_a_fault -- "$run/after_a_fault.replay"
test -s "$run/after_a_fault.replay"
./run.sh --resolution 1280x720 --log-file "$run/check.log" \
  res://tests/row_gone.tscn --quit-after 3000 -- --run-dir="$run"
grep '^ROW GONE OK ' "$run/check.log"

run=$(mktemp -d "$PWD/local/checks/zebra.XXXXXX")
./run.sh --resolution 1280x720 --log-file "$run/check.log" \
  res://tests/zebra_follows_road.tscn --quit-after 600 -- --run-dir="$run"
grep '^ZEBRA FOLLOWS ROAD OK ' "$run/check.log"

for scene in traffic_pictures traffic_frames; do
  run=$(mktemp -d "$PWD/local/checks/$scene.XXXXXX")
  ./run.sh --resolution 1280x720 --log-file "$run/check.log" \
    "res://tests/$scene.tscn" -- --run-dir="$run"
  case "$scene" in
    traffic_pictures) grep '^TRAFFIC PICTURES OK ' "$run/check.log" ;;
    traffic_frames) grep '^TRAFFIC FRAMES OK ' "$run/check.log" ;;
  esac
done
```

Using `check_screens` from §6.5, also run:

```bash
check_screens matrix 2000000 --resolution 1280x720
check_screens one 200000 --resolution 1280x720
check_screens two 200000 --resolution 2560x1440
```

Use a display capable of the requested scale. Follow [screen checks](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/screen-checks.md), lines 74–96, for the independent reading and density comparison.

Inspect the verified help, long assignment, hidden help, controls and driving pictures at both sizes. Verify the original vehicle views, movement, cluster, four contact pictures, fault rows and road crossings. Preserve the new controls' actual binding text.

If the desktop is locked or the display cannot provide a size, record the skipped command and reason. Do not claim a visual result from the headless checks.

## 7. Documentation

Measured at 2026-12-14 local time on arm64 macOS, using the tracker count in `project-tracker/packages/core/src/docshape.ts:39,832–849`. The limit is **20,000 counted characters per page**.

Measurement command from `project-tracker/`:

```sh
TSX_DISABLE_CACHE=1 NODE_DISABLE_COMPILE_CACHE=1 node --import tsx \
  ../.git/claude-handover-2026-12-06/sim-extra/T-2250/scripts/pagesize.ts \
  ../docs/driving-simulator/*.md \
  ../docs/driving-simulator/sim-{vehicles,core,game,rules}/*.md \
  ../docs/driving-simulator/sim-traffic/messages.md
```

Recount before editing and after the final edit. Preserve front matter, references, generated blocks and adjacent work. Replace outdated sentences on the nearly full pages. Keep the substantive refusal rules on one page.

| Page | Current | Change |
|---|---:|---|
| [Modules](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/modules.md) | 15,097 | At 146–163 and 184–213, update drivetrain events, view, admission arguments, bridge input and getters. Refresh measured production counts where applicable. |
| [Vehicle overview](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-vehicles/README.md) | 19,115 | At 55–75, 192–226 and 277, remove ignition and starter from the controls-to-come and unread lists. State the engine and lamp contract. |
| [Vehicle description](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-vehicles/description.md) | 17,961 | Explain mandatory starter tables for base and variants, required keys, custom-file incompatibility, reader refusals and link to the admission list. |
| [Drivetrain](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-vehicles/drivetrain.md) | 12,926 | Replace 37–65's incomplete state and restore account. Document §3's fields, timings, locks, tick order, stall, lamps, full admission rows, limits, tests and measurements. Add the four drives at 195 onward. |
| [Simulation overview](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/README.md) | 19,135 | Update snapshot version at 155, restore guarantee and drive counts at 108 and 226–230. With unchanged F0, 19 scripted and 23 hand-written drives. |
| [Messages](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/messages.md) | 9,404 | At 46–77, document the new protocol, phase, lamps, events, reason words, unchanged input and interim manual selector. Include measured state bytes. |
| [Recording](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/recording.md) | 9,392 | At 86–130, add current key-frame and replay measurements, retention and compatibility. Explain resumed starter progress and the first retained frame. |
| [Game overview](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/README.md) | 19,445 | Explain the off start and default controls. Refresh 144's counts to the verified inventory. |
| [Driving and bridge](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/drive.md) | 19,771 | Compress 58–69 and the existing help description near 257. State press versus hold, off setup and server-owned readings. Link to detail. |
| [Controls](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/controls.md) | 15,753 | Update defaults, precedence at 105–146, adding-a-control guidance at 160–172 and the controls proof at 225–250, including N and current-map protection. |
| [Game checks](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/checks.md) | 19,860 | Shorten duplicated prose before adding the new check, its cap, private folder and proof. Keep all current checks and preparation instructions. |
| [Rules overview](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-rules/README.md) | 19,993 | At 98, replace 38/24/14 by 42/24/18 if verified. The replacement is length-neutral. Only seven counted characters remain. |
| [Faults](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-rules/faults.md) | 11,179 | At 99–107, update the clean-drive count and name the four new clean drives. No new fault. |
| [Traffic messages](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-traffic/messages.md) | 4,986 | At 81–94, update whole-state sizes and rate from the new measurement. Preserve individual traffic record sizes. |

Read-only references unless a contract actually changes: [system model](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/system-model.md), 19,894, [settings](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/settings.md), 18,788, and [screen checks](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/screen-checks.md), 8,240.

Suggested wording for the drivetrain page's limit:

> The simulation checks a saved drivetrain against its own vehicle description and the number of ticks in the current attempt. The rules above hold when a drive starts and after a reset. Every step with valid inputs keeps them. A saved speed can meet those rules even if no sequence of pedals could have produced it at that tick. A recording carries a build identifier and a checksum. Neither proves who made it.

Include the transition argument in concise form beside the refusal list. The amended authorization paragraph remains as decided. No change to the spec's acceptance text.

Keep sentences under 35 words and paragraphs under 120 words. Every measured performance or size claim carries its command, machine and date.

Run the documentation lint from the repository root:

```sh
nix develop --command bash -c 'cd project-tracker && node --import tsx scripts/docs-lint.ts'
```

Require success and count every edited page again. Register the technical pages with `project-tracker/track docs touch T-2205 tech <page>` in the authorized implementation handoff.

## 8. Risks, remaining questions and delivery

| Risk | Control |
|---|---|
| Neighbouring work changes the setup or recording versions | Refresh after handoff and before first edit. Use the actual next versions and a newly measured F0. |
| A valid but extreme vehicle is refused | No inverse engine arithmetic. Preserve converted subnormal values, adjacent rpm points, strict limits and the independent closure test. |
| A crafted snapshot passes without a witness | This is explicitly allowed within the decided invariants. Keep admission, setup and recording checks. Do not imply authentication. |
| Existing custom vehicles stop loading | Mandatory table documented, clear first-field refusals through both readers, valid neighbours retained. |
| Settings changes silently take a player's inputs | Give-way on implicit new defaults only, actual earlier saved bytes, real presses and both map checks. |
| Timing hides a game failure | Untouched F0, bounded state waits, exact simulation ticks in Rust, accepted replay epochs, common samples, named OK lines, complete logs and repeatable seeds. |
| A game dependency changes during evidence collection | Serial bridge builds, full input manifests, fresh preparations, per-run feature and binary identity. |
| Tight documentation or module sizes | Reuse existing sections, keep detailed rules in the drivetrain page, recount and lint. |

**Scope still to communicate.** `project/work/T-2206.md:8–9` records the proposed follow-on allocation of gear-taken, gear-refused and engine-stalled events. The spec at `:903–906` explicitly names them. This build sends `EngineStarted` and `StarterRefused`. Record the remaining three events as outstanding in the handoff to [T-2206](http://127.0.0.1:4400/t/T-2206), together with its manual input and display work. Do not claim the entire future event list is complete.

**Choices for review.** The exact default bindings, starter duration and validation ceilings, the open-clutch predicate, the firing speed and the within-tick ordering are implementation choices made explicit in this plan. The spec assigns the lock types, off-start behaviour and indication. No further owner decision is needed for AC4 under the current delegation. An actual change to those product rules would require a decision.

This remains one medium build. Removing the analytical inverse calculation makes a separate restore project unnecessary.

After F2, prepare the scoped implementation diff against the real pre-edit copies, with every affected file represented. Supply the evidence index, both drive comparisons, before/after timings and bytes, headless results, window results or skips, seed list, deliberate-fault results and documentation counts.

The authorized implementation session records links, evidence for the single acceptance item, technical documentation and a three-part handoff. Run `project-tracker/track check --no-git`. Claude reviews the implementation, tests, documentation and any subsequent fixes independently. Keep the review record and unresolved findings visible. The builder does not approve, commit or push.

## 9. File references and SHA-256 prefixes

All line references are to my reads of the working checkout in this run. Prefixes are the first 16 hexadecimal digits of SHA-256. Paths in each block are relative to its heading.

`B` denotes `driving-simulator/crates/godot-bridge/src/lib.rs`. The new files proposed by this plan have no pre-edit hash. The two build products below identify the planning-time headless check only.

### Repository root

```text
c6c485c020233ca0 AGENTS.md
86b746a3ae01d63e project-tracker/track
ae2a7ef612c02c3c project-tracker/bin/plan-review
45d360bf3a92faf1 project-tracker/packages/core/src/docshape.ts
365b916ef01e2515 project-tracker/scripts/docs-lint.ts
1a9f4b6fe9253b63 tools/module-graph.py
```

### `project/`

```text
def2b074a4d55152 tasks/T-2205.md
804ce6c19afe9e78 work/T-2205.md
5499460b7e7daeb4 tasks/T-2204.md
6cb91b0d33da3efe tasks/T-2206.md
a808d2ee50305a4e work/T-2206.md
9ae5643c6c11b59e tasks/T-2182.md
4a6fe9ec026241db tasks/T-2222.md
9fec1b80d8ba242e tasks/T-2236.md
efbd451d06cfa608 tasks/T-2250.md
99df3d55febf75bc tasks/T-2259.md
984e57f8bbf5c368 work/T-2259.md
cf77f9e749efb7df tasks/T-2279.md
03d2967b733d28b2 tasks/T-2280.md
a5e00e61f0482aa8 tasks/T-2326.md
9b7a1df7a0f3e112 reviews/T-2326/plan-4.md
0f7165b635869be8 tasks/T-2327.md
ab8b0705f8a549f5 work/T-2327.md
3a351e70029039ac decisions/D-0098.md
fe4df0e9c2935b57 decisions/D-0170.md
6cdc2931f8a7a829 decisions/D-0183.md
6c4f89ddab87a4a6 decisions/D-0187.md
4618e3875d39e4ca decisions/D-0189.md
b1190aebb6610099 specs/SPEC-sim-vehicles.md
d45cc54d0ae9ce61 reviews/decisions/D-0189/round-1.answer.json
895e4089a4fa1095 reviews/T-2205/plan-1.answer.json
3d09d3c74f9a8e7c reviews/T-2205/plan-2.answer.json
8eb6f7906a890465 reviews/T-2205/plan-3.answer.json
7e6b8f60608945d5 reviews/T-2205/plan-4.answer.json
4ac2415bfbfc70ca reviews/T-2205/plan-5.answer.json
```

### `Q` — `project/reviews/T-2151/baseline/`

```text
173fa9ca2b591be2 README.md
d45133b703adc734 baseline.py
c5a25e1503bb6f36 drives.tsv
572560a82278c77e added-T-2202/added.py
27a2ecd895858583 added-T-2202/drives.tsv
```

### `H` — `.git/claude-handover-2026-12-06/sim-extra/`

```text
cad74836cde509ca T-2205/plan-5.md
d7e75af5e36ac799 T-2250/scripts/quiet.sh
ea88ec7dd0e7db65 T-2250/scripts/power.sh
87287ac678d25899 T-2250/scripts/pagesize.ts
```

### `D` — `docs/driving-simulator/`

```text
c69e5676a0873ba6 system-model.md
478687b3846d310f modules.md
e219dad7b37f9c16 sim-vehicles/README.md
18841a922f4846fd sim-vehicles/description.md
b3fbab1c2e519397 sim-vehicles/drivetrain.md
2f0b504cea251626 sim-core/README.md
4048100434c914d1 sim-core/messages.md
562c8333a335e140 sim-core/recording.md
2e6bdbfc5d16785f sim-game/README.md
569f429c5781fbe2 sim-game/drive.md
f1f34435936a7f82 sim-game/controls.md
c74b301b1219ee76 sim-game/checks.md
bda2a82d0f1bb37d sim-game/screen-checks.md
f95e43e1cb9bf9d2 sim-game/settings.md
85ca0db967c03adf sim-rules/README.md
7f22803eb2a68b35 sim-rules/faults.md
704ef2a7acc5c899 sim-traffic/messages.md
```

### `S` — `driving-simulator/`

```text
e6bd34d71d859b97 Cargo.toml
1d4c39c35a289de0 Cargo.lock
9712426fc0e0465d crates/sim-core/build.rs
90234d6f9ae3358d crates/sim-core/Cargo.toml
14bbe2f4efac5525 crates/road-network/Cargo.toml
296903e6c88738d2 crates/godot-bridge/src/lib.rs
411ce85e538642e1 data/vehicles/sedan.toml
2aa7b9132318163f data/settings/controls.csv
56163209f7c2b16d data/text/texts.csv
b54f5f484d4decaa data/rules/presets/default.toml
a2659581cdcc3948 data/rules/countries/generic-right.toml
0c480125980c66b9 data/exercises/free.toml
b2143cf3cb958361 data/worlds/district.toml
f780b26b0c6c80a8 data/scenarios/manual-stall.toml
64513402b241632a data/scenarios/manual-gears.toml
c113543e7812e926 data/scenarios/manual-brake-to-stand.toml
f21c40f285bdd16b data/scenarios/manual-move-off.toml
8f4cb072d3c2b7c8 data/scenarios/district-contact.toml
fb7aef47d464f11c data/scenarios/district-route-traffic-clean.toml
aace823ec139d608 data/scenarios/district-lane-change-clean.toml
919538013fe5a235 data/scenarios/district-lane-change-no-indicator.toml
63659b372ab8ba20 data/scenarios/district-lane-change-no-mirror.toml
3fc97fe716227093 data/scenarios/parallel-faults.toml
bc21b063514c81a4 run.sh
c01890caaa1d3b14 game/project.godot
f877aa25933df47f game/driving_simulator.gdextension
580ff13d4728f9fc target/debug/sim-headless
fc38b62172913592 local/worlds/district.network
```

### `C` — `driving-simulator/crates/sim-core/src/`

```text
4bd99cd34c12a248 input.rs
3fa0961673b18c9d lib.rs
846c631497556bd4 event.rs
db52d0d2f0950f6f judge.rs
f1c833c3aba5bd1b snapshot.rs
8803f3c8afe3674d replay.rs
055eb0023eab3a05 vehicle/mod.rs
b83638d6ea521c69 vehicle/params.rs
df06ac7edbdd9912 vehicle/params_tests.rs
d511dbd009585c51 vehicle/wheel_tests.rs
0a4cccca69c414f1 drivetrain/mod.rs
37786417b581ded4 drivetrain/params.rs
1818575e0791027b drivetrain/params_tests.rs
8d9b2f5eea5564c1 drivetrain/tests.rs
```

### `T` — `driving-simulator/crates/sim-core/tests/`

```text
aa94aba2fcb1a159 vehicles/manual.toml
5a0640952247fc7a vehicles/three-axle.toml
a3ccdb948ade99af axles.rs
b714337a4aef928e variants.rs
5cd5b69f7cd2f898 input.rs
39178954c7f9979c drivetrain.rs
a1c8d9fceaedeee1 drivetrain_alone.rs
df2e8a455d3b2d43 data_provenance.rs
ab7e2215fb58734b drawn.rs
c834fadccbe5ad64 texts.rs
```

### `P` — `driving-simulator/crates/sim-protocol/src/`

```text
96f0db444285fa88 codec.rs
4322e21abbf954f3 lib.rs
afde8de7780ec0c8 timeline.rs
```

### `V` — `driving-simulator/crates/sim-server/src/`

```text
d72e6cc58a5278b1 convert.rs
73d6cdf27ebd06dc scenario.rs
22e94d177b3d2617 host.rs
7dd408dd16e1a973 checkpoint.rs
bfef682dd824b23e bin/sim-headless.rs
```

### `U` — `driving-simulator/crates/sim-server/tests/`

```text
4a8ac4631636ac32 axles.rs
f1cd7995ec849bbb replay.rs
43cc2123af59c8f7 scenarios.rs
d37bb04934df6cea drivetrain_drives.rs
5a2aec5f0ddff3d6 traffic_messages.rs
007edf6c7a6e69b7 recording.rs
```

### `E` — `driving-simulator/crates/sim-server/examples/`

```text
5d5957390793c2e6 contact_replay.rs
0b7253e6a9e814cf replay_after_a_fault.rs
61e467688b66ac12 route_display.rs
```

### `G` — `driving-simulator/game/`

```text
2de8c088240961ce main.gd
534a6a315070a5cb controls.gd
280163c7a42efb26 settings.gd
182b3989c0f1b294 main.tscn
```

### `X` — `driving-simulator/game/tests/`

```text
b3fe808822b33529 camera_epoch.gd
9e61d33521281540 menu.gd
c0d3e270514854a6 row_gone.gd
21d45df73b4eee32 contact_details.gd
798276b78065c493 district_contact.toml
b0595d3527fcb61b district_route_quiet.toml
75ea95d731aa98ed traffic_frames.toml
df7cd3ffe1646455 traffic_frames_data.toml
aa3d8f9a47a0fbc6 controls.gd
fc91043e0f7fed4d drive_help_bindings.gd
767f116a23d00c3b rewind_finish.gd
d19ff4f0c8d26d51 route_display_queries.gd
064905ab4bf38e0d screen_sizes.gd
8d75a6f22eff905f exercise_change.gd
5a62a373fef7d423 picture_output.gd
ae326954f2b49a50 smoke.gd
f8a7dd17ea95a027 vehicle_model.gd
9ece20e304a72ffd camera_epoch.tscn
b0ffb273135882d8 contact_details.tscn
e4bfcadd9f947ccc controls.tscn
99d979a818082831 district.tscn
fe6648e5025291c8 drawing.tscn
63c7739c6b7e7781 drive_help_bindings.tscn
67f54c5c20c5753e exercise.tscn
944fd2f76b81b5dc exercise_change.tscn
91a7f921c3565177 instruments.tscn
bc010c8695412ea2 menu.tscn
b8c10c663b0b3f7e paths.tscn
68efed5eba0036e2 picture_output.tscn
a668639f3e16d939 practice_profile_text.tscn
f66efa00ffab22c6 rewind_finish.tscn
da51e660a159d9c0 route_display_queries.tscn
14864e3ccdb010c1 row_gone.tscn
8c2bdf62216c65d6 screen_sizes.tscn
31900aedc3103434 settings.tscn
20d63b4f71843433 smoke.tscn
882c44c0b52067d9 stop_sign.tscn
61d4b63e8545db0e street_drawing.tscn
8be46b662a2fee72 traffic.tscn
8fd3e4b9d6a6100c traffic_frames.tscn
e2c6d27c2e0fdb29 traffic_pictures.tscn
f557b5a8cf93a454 vehicle_model.tscn
906a8ee36945e570 wheels.tscn
ae1fddcb24a61a5d zebra_follows_road.tscn
```