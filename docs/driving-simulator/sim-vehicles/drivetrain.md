---
id: 01a25dd8-e5f4-7049-a2c0-a4c6be1d2f4c
title: The drivetrain
type: topic
visibility: internal
status: current
updated: 2026-12-14T01:32Z
rev: cb055619033addefab855db66998382a687cf82f
tasks:
  - T-2204
  - T-2205
spec:
  - SPEC-sim-vehicles
code:
  - driving-simulator/crates/sim-core/src/drivetrain
  - driving-simulator/crates/sim-core/src/vehicle/mod.rs
---
# The drivetrain

## In short

The drivetrain turns the driver's pedals and lever into a force at the wheels. It is the ignition, starter, engine,
clutch and the gearbox, and all of it is the simulation's state, so a snapshot and a replay hold it. A vehicle's file
names its **scheme**:

- `automatic_v0`, the sedan's, has a selector, a largest force and a largest power, and no engine speed;
- `manual` has an engine with a speed of its own, a clutch pedal and a lever with slots, and its engine can stall.

No vehicle in the game has a manual gearbox yet. The rules are on [the vehicles page](README.md#the-drivetrain).

## The detail

The drivetrain is a module of its own, `crates/sim-core/src/drivetrain/`, below the vehicle's. There `mod.rs` holds its
state and its tick, and `params.rs` the `[drivetrain]` table of a vehicle's file. It knows nothing of the physics. The
vehicle gives it the tick's input, the forward speed and the driven wheels' radius, and gets back one force for those
wheels. Paths are under `driving-simulator/`.

### What it remembers

A snapshot saves ignition, engine phase and speed, wait ticks left, last starter level and gearbox.
While turning it also saves ticks turned and whether the wait lamp was lit on the first tick.
The manual saves both slots and whether the pedal opened the clutch or the clutch held.
The automatic saves the selector. <!-- T-2205 -->

### The engine at the start

The game starts with the engine off. A scenario starts running unless it sets `engine = "off"`.
Reset restores that choice before applying the same tick's controls. Running starts have ignition on
and the manual at idle. A vehicle file cannot choose the starting state. <!-- T-2205 -->

### Starting with the key

1. An ignition press toggles the ignition. Switching on loads the full wait. Each following tick counts down to zero. Switching off stops the engine and clears the turn, wait and clutch hold.
2. The selector or lever moves and the drivetrain gives its force. A stopped or turning engine can only hold. A stall preserves that tick's force.
3. The held starter reads the new state. An automatic needs P or N. A manual needs either the pedal at or above the top of the bite, or neutral taken, according to its file.
4. The first permitted tick counts as one. A lit wait lamp then selects the longer duration for the whole turn. Release or lock loss cancels the turn without reloading the lamp.
5. Firing clears wait and hold. The manual reaches the stall threshold and the governor can raise its speed toward idle. Drive can begin next tick. <!-- T-2205 -->

Holding through a refusal starts a turn as soon as the lock and ignition allow it. Holding through a stall can
turn or even fire the engine that same tick. The wait stays dark after a stall. <!-- T-2205 -->

A fresh press reports one refusal for a running engine, ignition off or a failed selector, clutch or neutral lock.
Losing a lock during a turn also reports one. Holding through firing reports none.
Starts and refusals follow any reset and selector events. <!-- T-2205 -->

Battery, oil pressure and engine lamps light while ignition is on and the engine is stopped or turning.
The wait lamp lights while the countdown is positive. All four go dark when running or switched off. <!-- T-2205 -->

### What a restored start must satisfy

After checking the saved vehicle, the simulation reports the first broken relationship.
These checks cover the drivetrain under [D-0189](../../../project/decisions/D-0189.md). <!-- T-2205 -->

- Gearbox and scheme match. Both manual slots exist. A taken gear other than neutral matches the request. With the clutch open only reverse may remain pending.
- A hold requires a running manual in gear with the pedal below the bite's end. An automatic has zero engine speed, no hold and no open clutch.
- Speeds are finite. A stopped engine has speed zero. It cannot have ignition on, starter held and lock satisfied together. Ignition off means stopped with zero wait.
- Running requires ignition on and zero wait. Manual speed lies between converted stall and ceiling inclusive. Conversion can merge speeds or round a positive value to zero.
- Turning requires ignition on, starter held and lock satisfied. Manual speed equals converted starter speed. The count starts at one and stays below the selected duration. Selecting one tick leaves no saved turn. <!-- T-2205 -->

In ticks, `n` is the ordinary duration, `l` the longer one, `w` the initial wait, `p` the wait left and `k` the count turned.
Without a wait, `w = 0` and `l = n`. Require `0 ≤ p ≤ w` and zero wait left for an ordinary turn.
A longer turn needs `w > 0` and either `p > 0` with `p + k − 1 ≤ w` or `p = 0` with `k ≥ 2`. <!-- T-2205 -->

Attempt age counts steps since creation or reset, including the reset tick. At zero require zero forward speed
and exactly the configured drivetrain in P or neutral, without hold, open clutch, starter input, turn or wait. <!-- T-2205 -->

The first step starts at rest. For selection, use converted idle only for a running start with ignition still on,
otherwise zero. Take a requested gear, including reverse, exactly when the clutch is open or that speed fits its
window. A first-step hold requires zero engine speed and zero converted stall threshold. <!-- T-2205 -->

The earliest ignition reload `o` is step one from off or two from running. The earliest firing from off is
`F = min(l, w + n)`. With ignition on and the engine stopped, the earliest dark wait lamp `B` is `o + w` for the automatic.
A manual may stall, giving `B = min(o + w, F + 1)` from off and `B = 1` from running. <!-- T-2205 -->

| After creation | Minimum age |
|---|---|
| Ignition off, or running from a running start | 1 |
| Positive wait left | `o + w − p` |
| Longer turn after expiry | `max(o + w, o + k − 1)` |
| Ordinary turn | `B + k − 1` |
| Stopped, ignition on and no wait left | `B` |
| Running from off | `F`. At equality require starter held, lock satisfied, no hold and manual speed exactly converted stall. |

Creation and reset satisfy these bounds. Shifting clears hold and leaves neutral for a pending gear.
While the lamp stays lit, decrementing the wait and increasing the turn preserve their sum. Expiry during
a turn needs at least two ticks. Firing replaces both counters with running state. The earliest stall then
comes one step later. Switching off clears progress. <!-- T-2205 -->

Each step preserves these rules for valid inputs, finite speed and checked radius. Torque interpolation uses
rising raw rpm points. When the two sides meet, the clutch divides by a nonzero speed change.
The ceiling and strict stall test bound the result. A finite force limit caps automatic power.
Neither scheme gives drive and holding force together. <!-- T-2205 -->

These checks cost constant work after parameter validation. They cannot prove a history of pedals.
Build and checksum checks detect incompatibility and damage. Neither authenticates the recording.
Physics library internals and the simulation's tick limit are separate constraints. <!-- T-2205 -->

### The table in a vehicle's file

Both schemes require a `[drivetrain.starter]` table. All numbers must be finite. <!-- T-2205 -->

| Key | Accepted |
|---|---|
| `lock` | `park_or_neutral` for the automatic, `clutch` or `neutral` for the manual |
| `time_s` | Above zero, up to 60 seconds |
| `speed_rpm` | Required on a manual, above zero and below raw `stall_rpm`. Forbidden on the automatic. |
| `wait_s`, `wait_factor` | Both absent or both present. Wait above zero through 60 seconds. Factor above one through ten. |

Multiply seconds by 60, round to the nearest tick with halves up and allow at least one tick.
Apply the factor to seconds before rounding. It must add at least one tick. The longest turn is 36,000 ticks.
The sedan takes 48 ticks. The test manual takes 60, or 180 if the lamp was lit when turning began. <!-- T-2205 -->

Under `automatic_v0` the `[drivetrain]` table also requires positive `max_force_n`, `max_power_kw` and
`reverse_max_speed_kmh`. A manual requires the `engine`, `clutch` and `gearbox` tables. A key of the
other scheme is refused. Speeds are in revolutions a minute (rpm) and torques in newton metres (N·m).

| Key | What it gives | Accepted |
|---|---|---|
| `engine.idle_rpm` | The speed the engine idles at. | above `stall_rpm` |
| `engine.stall_rpm` | A running engine that turns slower stops. | above 0 |
| `engine.max_rpm` | Above it the full torque is cut. | above `idle_rpm`, to 100,000 |
| `engine.inertia_kgm2` | How hard the engine is to speed up, in kg·m². | 0.001 to 1,000 |
| `engine.governor_nm_per_rad_s` | What the idle governor adds for each radian a second below idle. | 0 to 100,000 |
| `engine.governor_max_nm` | The most the governor adds. | 0 to 100,000 |
| `engine.full_torque_nm` | The torque with the accelerator all the way down: points of a speed and a torque. | 1 to 32 points of rising speed, each number 0 to 100,000 |
| `engine.holding_torque_nm` | The torque that holds the engine back with the accelerator released. | the same |
| `clutch.max_torque_nm` | The most torque the clutch passes. | above 0, to 100,000 |
| `clutch.bite_range` | Two travels of the pedal, from 0 released to 1 pressed. Up to the first the clutch passes all it can, and from the second nothing. | two rising numbers, 0 to 1 |
| `gearbox.ratios` | The forward gears' ratios, the first gear first. | 1 to 8, each 0.01 to 100 |
| `gearbox.reverse_ratio`, `gearbox.final_drive` | The ratios of reverse and of the final drive. | 0.01 to 100 |
| `gearbox.efficiency` | The share of the torque that reaches the wheels. | above 0, to 1 |
| `gearbox.window_rpm` | How near the engine must turn to a gear's speed for that gear to be taken without the clutch. | 0 to 100,000 |

An engine also asks that all the driven wheels have one radius, of 5 cm or more. A refusal names the key and what was
found, such as `drivetrain.engine.stall_rpm must be below idle_rpm, found 900 against 800`.

These conservative bounds keep the manual's tick finite for valid inputs, checked tables and finite
vehicle speed. They leave room for rounding and play no part in checking a saved speed. <!-- T-2205 -->

| Number | At most |
|---|---|
| The engine's speed | 100,000 rpm, its ceiling, which is 10,472 radians a second (rad/s) |
| The engine's turns for each of a wheel's | 10,000, and at least 0.0001 |
| The engine's net torque | 600,000 N·m |
| Clutch torque limit | 100,000 N·m |
| What a tick adds to the engine's speed, before the ceiling | 20,000,000 rad/s |
| The force on the vehicle | 5 × 10¹⁰ N |

### A tick of the automatic

An `automatic_v0` gives the drive [the vehicles page](README.md#drive-brakes-and-the-selector) describes, and none while
its engine is not running. It never holds the vehicle back.

### A tick of the manual

1. **The slot asked for.** A shifter's lever asks for the slot it stands in: neutral, a gear or reverse. A slot the
   gearbox does not have asks for neutral. Without a lever, gear up and gear down step along the row R, N, 1 to the last
   gear. They stop at its ends, and both in one tick do nothing.
2. **The gear taken.** When another slot is asked for, the gear taken is neutral at once. The slot is taken in the first
   tick in which the clutch is pressed to the end of its bite or past it, or the engine turns within `window_rpm` of that
   gear's speed. Reverse also asks that the vehicle moves at less than 0.3 m/s.
3. **What the clutch can pass.** Its largest torque up to the start of its bite, nothing from the end of it, and a
   straight line between. In neutral it passes nothing.
4. **The engine's torque.** It is `accelerator × full − (1 − accelerator) × holding + governor`. Straight lines join the
   points of the two tables, and past their ends the last point's torque holds. A tick reads it once, as it begins.
5. **The clutch.** It is open, slips or holds, as the next part says, and the engine's speed changes by it.
6. **The force.** It is the mean of the torque passed in the tick, times the engine's turns for each of a wheel's and the
   efficiency, over the wheel's radius. A mean toward the wheels is the **drive**: along the gear, whichever way the
   vehicle rolls. A mean toward the engine is the **holding force**, which works against the wheels' motion and never
   pushes.

### The clutch

The gearbox turns its side of the clutch at `v / r × i`: the forward speed over the wheel's radius, times the ratio of
the gear and of the final drive. It is above zero while the vehicle rolls the way of its gear.

- **Open**, the clutch passes nothing, and the engine's speed changes by `torque / inertia` a second.
- **Slipping**, it passes all it can, from the faster side to the slower. What it passes is taken from the engine's torque, or added to it.
- **Held**, the engine turns at the gearbox's speed, and the clutch passes the engine's own torque.

The two speeds may meet within a tick that begins slipping, and the tick is split there. From the meeting on the clutch
holds if it can pass the engine's torque. If it cannot, it slips on, the way that torque goes. A tick that begins held
first sets the engine's speed from the vehicle's, and goes on in the same way.

### Stalling

The engine stalls when its speed falls strictly below converted `stall_rpm`. Its speed drops to zero and the ignition
stays on. The tick of the stall gives the force it worked out. Until it restarts, the engine only holds the vehicle,
with its holding torque at zero speed, as far as the clutch passes it. <!-- T-2205 -->

### The forces at the wheels

The vehicle shares the drive and the holding force equally. With `automatic_v0` all the driven wheels take a share. With
an engine the driven wheels on the ground do, or all of them when none is. The physics library looks for the ground only
after the forces are given, so the vehicle casts the same rays itself, a moment sooner, for the tick's own answer.

Then one rule gives each wheel an engine force and a brake, whatever the scheme. The library ignores the brake of a wheel
that has an engine force, so a drive and a brake at one wheel are made into one of the two. In the table:

- `f` is the wheel's share of the drive, along the vehicle, and `h` its share of the holding force;
- `s` is its service brake and handbrake, `r` its rolling resistance, and `l` the lock of P;
- `d` is the gear's direction, 1 forwards and −1 backwards.

| At the wheel | Engine force | Brake |
|---|---|---|
| No drive | 0 | `s + r + l + h` |
| A drive, and neither brake | `f` | `r + l`, which the library ignores |
| Both, standing or rolling with the gear, the drive larger | `f − d × s` | `r + l`, ignored |
| Both, standing or rolling with the gear, the brake as large or larger | 0 | `s − \|f\| + r + l` |
| Both, rolling against the gear, the drive larger | `f + d × s` | `r + l`, ignored |
| Both, rolling against the gear, the brake as large or larger | 0 | `s + \|f\| + r + l` |

So a drive and a brake work against each other while the vehicle rolls with its gear, and together while it rolls
against it. The sedan meets only the first two rows, since its brake pedal cuts its drive and its handbrake is on the
axle that does not drive. Those two give the sedan's forces of before the drivetrain, to the bit. An `automatic_v0`
vehicle with the handbrake on a driven axle meets the others too.

### Its limits

- **Idling.** The governor adds torque only below `idle_rpm`, so an engine idles a little under it: the test vehicle's, set to 800 rpm, at 762.
- **Over-revving** does no damage. Above `max_rpm` only the holding torque is left, and wheels that would turn the engine past its ceiling leave it there.
- **The engine's inertia** is not added to the vehicle's mass, and no wheel spins.
- **An engine tuned badly** is not refused. One that cannot hold its own idle stalls in its first ticks.
- **The selector's word** of a manual is its gear's direction, N, D or R, and never P. So it cannot end an exercise whose goal is to park, which is for T-2210 and T-2214 to settle.
- **The list of vehicles** would show a manual's power as 0, since it reads `max_power_kw` (T-2210).
- **A slip in the file** can pass unseen. A third number in `bite_range` or in a point of a torque table is dropped, and one of the automatic's three numbers, written as 0 for a manual, counts as left out.

### What it costs

An Apple M4 Pro Mac ran the release tests in `crates/sim-core/tests/drivetrain.rs` on 2026-12-14.
Times in microseconds (µs) are medians of three measurements. In `a_manual_gearbox_costs` each measurement
takes the middle of 21 runs of 3,000 ticks. The manual took 1.46 µs per tick and the automatic 1.45 µs. <!-- T-2205 -->

In `starter_and_restoration_costs` each measurement takes the middle of 101 batches of 32 operations.
The larger manual has two 32-point curves and a 36,000-tick start. Restores include the checksum.
Refusal uses a zero clutch limit. Run both measurements from the repository root. <!-- T-2205 -->

```sh
nix develop --command cargo test --locked --release --manifest-path driving-simulator/Cargo.toml -p sim-core --test drivetrain -- --ignored --nocapture
```

| Manual | Tick | Restore | Refusal |
|---|---:|---:|---:|
| Ordinary, running | 1.397 | 11.888 | 10.729 |
| Ordinary, turning | 1.310 | 11.540 | 10.336 |
| Large, running | 1.414 | 20.523 | 19.250 |
| Large, turning | 1.398 | 20.480 | 19.270 |

### The tests

The test vehicle, `crates/sim-core/tests/vehicles/manual.toml`, is the sedan with an invented manual drivetrain. It
stays out of `data/vehicles/`, so the game does not offer it.

- `crates/sim-core/src/drivetrain/tests.rs` holds the engine's arithmetic, the gears, the stall and the state. It compares the clutch's tick with one walked in 4,096 small parts, and runs a thousand tables at their limits.
- `crates/sim-core/src/drivetrain/tests/start.rs` tests the three locks, timings, lamps and event order. A seeded walk steps independently constructed states and checks their forces, views and successors.
- `crates/sim-core/src/tests/starting.rs` exercises both snapshot readers, including late resets, tiny speeds and deliberately edited saves.
- `crates/sim-core/src/drivetrain/params_tests.rs` reads the two schemes' tables, and refuses each wrong value by its name.
- `crates/sim-core/src/vehicle/force_tests.rs` holds each row of the wheels' table, forwards and backwards, and the sharing. It also holds the vehicle's rays equal to the library's.
- `crates/sim-core/tests/drivetrain_alone.rs` compiles the drivetrain without the rest of the simulation, and fails on any word in it that could make two builds differ.
- `crates/sim-core/tests/drivetrain.rs` drives the test vehicle, restores its snapshots and measures what it costs.
- `crates/sim-server/tests/drivetrain_drives.rs` checks the first four recorded drives below, including continuation.
- `crates/sim-server/tests/engine_start_drives.rs` checks the next four through the simulation and its messages.

| Drive, in `data/scenarios/` | What it shows |
|---|---|
| `manual-move-off.toml` | The clutch slips as the car moves off, and then holds. The car stops with the engine running. |
| `manual-stall.toml` | The clutch let go at once stalls the engine. |
| `manual-gears.toml` | Up through the five gears and down again. |
| `manual-brake-to-stand.toml` | The brake with the clutch left alone stalls the engine, and the car stays. |
| `engine-start.toml` | The sedan starts in P, then moves off in D. |
| `engine-refused-in-gear.toml` | The manual refuses the starter in first until the clutch is pressed. |
| `engine-wait-lamp.toml` | The manual starts once with the wait lamp lit and once after it goes dark. |
| `engine-stall-and-start.toml` | The engine stalls in first and restarts without a new wait. |
