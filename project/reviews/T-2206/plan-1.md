# T-2206 plan 1

2026-12-14 · KEY · [T-2206](http://127.0.0.1:4400/t/T-2206) · [SPEC-sim-vehicles, AC5](http://127.0.0.1:4400/specs/SPEC-sim-vehicles#acceptance-criteria)

## 1. Still needed, partly delivered

**Partly delivered.** The simulation already has most of the readings. The game still draws the original automatic's instruments.

- [T-2205](http://127.0.0.1:4400/t/T-2205) delivered the three engine phases, ignition, starter, warning lamps, protocol 15 and snapshot 13. Its approved handoff is `P/work/T-2205.md:29–37`. I read its separate build report too.
- [T-2259](http://127.0.0.1:4400/t/T-2259) delivered the class, mirrors and recording compatibility checks (`P/work/T-2259.md:17–25`). Preserve both uncommitted changes.
- `C/src/drivetrain/mod.rs:129–145,425–447` exposes engine speed, the gear taken, the slot requested and the lamps. `W/src/lib.rs:432–470` drops the speed and slots. `X/instruments.gd:1–35,69–105` draws PRND and eight lamps. The four engine lamps reach the bridge but stop there.
- The task's sole acceptance item remains open (`P/tasks/T-2206.md:57–64`). Its work log at `P/work/T-2206.md:8–12` assigns the interim direction display, events and missing input question to this plan. There is no earlier plan round.

**One sequencing issue affects completion.** The only implemented schemes are `AutomaticV0` and `Manual` (`C/src/drivetrain/params.rs:24–31`). [T-2207](http://127.0.0.1:4400/t/T-2207) owns sequential and automated gearboxes. [T-2208](http://127.0.0.1:4400/t/T-2208) owns range and split. Neither depends on this task (`P/tasks/T-2207.md:13–14,57–64`, `P/tasks/T-2208.md:13–14,57–64`).

I recommend building the common path and the two existing schemes first, then completing the remaining scheme checks against those tasks' actual simulations before accepting AC5. Section 7 explains the alternative if the session needs to close AC5 earlier.

### Reading convention

`P` = `project`, `G` = `driving-simulator`, `D` = `docs/driving-simulator`, `X` = `G/game`, `R` = `P/reviews/T-2151/baseline`.

`C`, `W`, `S`, `B` are respectively `G/crates/sim-core`, `sim-protocol`, `sim-server`, `godot-bridge`. Line numbers and hashes refer to the working checkout I read.

## 2. Design

The binding passages are `P/specs/SPEC-sim-vehicles.md:560–569,590–657,889–935,1046–1053,1100–1114,1128–1205`. Keep rules 2–7 and 25 of the [system model](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/system-model.md) and the [module contracts](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/modules.md) at 148–166 and 188–216.

### 2.1 What the player sees

| Scheme | Instruments |
|---|---|
| `automatic_v0` | Preserve PRND with the engaged position highlighted. No rev counter, red line, numbered gear, range, split or clutch. |
| Manual | RPM, red line, taken gear and requested slot separately, including N and R. |
| Sequential | RPM, red line, gear taken and the requested gear where the simulation holds one. |
| Automated | RPM, red line, R/N/D selector and the gearbox's actual gear and pending choice during a change. No invented pedal. |
| Manual with range or splitter | Manual readings plus separate taken and chosen values for each fitted switch. Support either switch alone and both together. |

Every scheme retains speed, limit, indicators, hazard, handbrake, dipped and main beam, wipers with their speed, and horn. Add battery, oil pressure, engine and wait. The automatic's exemption is resolved by the explicit sedan rule at spec 655–657. It still gets the warning lamps.

Send applied clutch travel for vehicles with a pedal, as required at 650–653. Give it a small travel indication alongside the geared readings. Do not equate pedal travel with torque transfer or the clutch holding.

### 2.2 Simulation state and events

**One source of pedal travel.** `C/src/input.rs:18–19,42,195–197` already has the exact `u16` input and its conversion. Replace the saved `clutch_open` boolean at `C/src/drivetrain/mod.rs:98–99` with the last applied pedal value. Initialise it to zero. A reset constructs the configured start and then applies that tick's input (`C/src/lib.rs:361–388`). Automatic input leaves the value zero.

Use one conversion and the existing inclusive upper bite threshold everywhere openness matters, including `locked`, the manual step, admission, the first-step check and earliest firing (`mod.rs:215–225,345–364,451–515,573–605,629–635`). Keep `held` separately. Reject nonzero automatic pedal state. Preserve the existing valid-state relationships and all force arithmetic.

Expose the optional applied pedal through `DrivetrainView`. Give that view an RPM conversion using the existing `RPM` constant at 27–30. Give the checked parameters a small instrument description containing scheme, forward gear count, idle and red-line RPM where applicable. Use the effective parameters after variant selection. `engine.max_rpm` is the torque cutoff (`mod.rs:755–761`), while `MAX_RPM` is the safety bound (`params.rs:9–10,286–301`).

**Events.** Complete the protocol promise at spec 905 and the work-log request. Append `GearTaken(Gear)`, `GearRefused(Gear)` and `EngineStalled` to the appropriate local, simulation and wire enums. Map them through `C/src/vehicle/mod.rs:257–279`, `C/src/event.rs:8–25`, `S/src/convert.rs:439–455` and `B/src/lib.rs:269–295`.

Proposed manual event rule for review:

1. Emit `GearTaken` once when the taken gear changes, including a change to neutral.
2. Emit `GearRefused` once when a new valid request cannot be taken and remains pending. A held request generates no repeated refusal. Its eventual engagement generates one taken event.
3. Preserve the existing lever priority, missing-slot normalization, simultaneous presses and end stops (`mod.rs:695–730`). An ignored request generates no new event.

Order events as reset, selector or gear outcomes, stall, then starter outcome, followed by the existing judgement events. Detect a stall after the running engine's manual step and before `start` (`mod.rs:185–205,391–402`). Ignition-off and starter cancellation are separate transitions.

This ordering matters. `C/src/drivetrain/tests/start.rs:371–407` already constructs a stall followed by turning or firing **in the same tick**. Comparing only the two final engine phases would lose it.

### 2.3 Protocol, server and replay

At `W/src/lib.rs:232–249,432–486,657–672` add:

- `Welcome.drivetrain`, a plain description distinguishing the current automatic from a geared engine with its scheme, gear count, idle and red line.
- A typed reading in `DrivetrainState`. The automatic carries no geared values. A manual carries RPM, taken and requested `Gear` and applied pedal travel. Extend the reading with the other schemes and independent optional low/high pairs when their producers land. Preserve the existing ignition, phase and lamp fields.
- An optional replacement instrument description in `StateUpdate`, present in the answer to a successful timeline change. Ordinary ticks carry no description.

Keep the existing selector field for direction consumers, including the reversing lamps at `X/main.gd:664` and the recorded-drive CSV. The geared instrument reads the gear fields.

**Recording compatibility is the reason for the replacement description.** `S/src/host.rs:342–410` compares the drawing, mirrors, class, exercise, rules and world. Rule 5 permits other values to come from the recording. A same-drawing replay can therefore have a different engine or gearbox. Adding drivetrain metadata to the compared `VehicleInfo`, or retaining the initial red line forever, would break that rule.

Convert the checked description at hello (`host.rs:126–141`) and at `changed` (`420–435`) from the simulation now installed. Preserve the eventless jump. Convert ordinary readings from `sim.vehicle().drivetrain` at `S/src/convert.rs:143–168`. Reuse the same conversion for all paths.

Seed `W/src/timeline.rs:20–61` from the welcome. Accept replacement metadata with its new epoch, after rejecting older epochs. Retain it when several ticks arrive in one poll. A declined change preserves it. Clear it on stop or a new connection. Keep event buffering and release at 65–96 unchanged.

Take the next free protocol and snapshot versions. In this checkout those would be **16 and 14** (`W/src/codec.rs:17–20`, `C/src/snapshot.rs:9–20`). Recheck immediately before editing. The saved pedal and events change the snapshot. Replay 6, checkpoint 3, input layout, vehicle files and scenario defaults require no change. Refuse incompatible embedded snapshots without migration.

### 2.4 Bridge and game

Expose a fresh, read-only instrument dictionary from the timeline's current description and shown state, with no readings before either is available. Keep conversions in a small proposed `B/src/instruments.rs`. Register the getter in `B/src/lib.rs:355–396`, initialise the timeline at 1131–1149 and preserve the common receive path at 1224–1252. Keep the existing `engine_lamps()` names.

Use real recorded inputs for the manual game check. `B/src/lib.rs:138–173` already accepts gear-step presses but omits clutch and lever levels. [T-2324](http://127.0.0.1:4400/t/T-2324) now explicitly owns keyboard and gamepad controls, rebinding and help (`P/tasks/T-2324.md:55–61`). Leave the production input API and bindings alone here.

In `X/main.gd:230–299,334–393,411–421,1041–1045`:

- Clear or hide stale readings on a new start, a failed start or a stopped server.
- Refresh the cluster alongside the other state-dependent drawing when `poll` changes the state or the shown epoch or tick changes. Saving a replay can already have consumed the answer.
- Preserve event draining every frame, unit changes while paused, and the independent camera interpolation.

In `X/instruments.gd:1–35,43–105,107–161,165–211,226–230` retain the 568 × 190 panel, left speed dial and limit sign. Use the selector area for labelled **Now** and **Chosen** gear, range and split rows on equipped vehicles. Fit a horizontal rev counter, numerical RPM and marked red zone above the right-hand lamps. Arrange the eight existing symbols and four additional labelled warning lights within that area. Keep captions at least the existing 11 pixels and measure actual text rectangles.

Scale the counter from the configured red line with room beyond it. Clamp drawing coordinates only. Keep the numerical reading truthful above the red line. Use finite, bounded drawing arithmetic for the smallest and largest accepted engine parameters. No smoothing across ticks or epochs.

Retain the unrounded speed warning and both speed units. One drawing serves later layouts. [D-0186](http://127.0.0.1:4400/decisions#D-0186) requires all applicable readings at both sizes. [T-2256](http://127.0.0.1:4400/t/T-2256) and [T-2275](http://127.0.0.1:4400/t/T-2275) own the paired redesign, automatic compact fallback and settings (`P/tasks/T-2256.md:57–62`, `P/tasks/T-2275.md:57–69`).

## 3. Boundaries

Under [D-0098](http://127.0.0.1:4400/decisions#D-0098):

| Owner | Consumes and supplies |
|---|---|
| `sim-core/drivetrain` | `Input`, forward speed, driven-wheel radius, `DT` and checked parameters. Supplies unchanged `Push`, serialisable state, `DrivetrainView`, description and local events. No vehicle, physics, protocol or game types. |
| `sim-core/vehicle`, simulation | Own application, public view, event conversion and restored-state validation. The attempt age stays with `State`. |
| `sim-protocol` | Plain messages, codec and client timeline. No dependency on simulation types. |
| `sim-server` | Converts descriptions, readings and events. Owns compatibility and successful change answers. |
| `godot-bridge` | Converts accepted protocol values to Godot types. No judgement, gear selection, engine model or timeline policy. |
| Game | Owns presentation, units, labels, drawing and pictures. |

A replacement drivetrain must preserve the force and lock contract, admitted-state closure, readings, event order and deterministic continuation. A replacement client must show the same accepted epoch and readings.

The blast radius includes snapshot hashes, embedded recordings, wire compatibility, byte measurements, bridge accessors and the cluster. No change to Rapier, judgement, observation, traffic, cab placement or the catalogue. Variant keys and steering wheel turns remain allocated by [D-0190](http://127.0.0.1:4400/decisions#D-0190).

## 4. Performance and authorization

- Constant work and bounded data per vehicle tick. No torque-table search for display, drawing-description copy per tick, history scan or new allocation in the simulation's normal instrumental readings. Measure the incremental encoded bytes for both schemes, each event, welcome and jump separately.
- Count the applied pedal's postcard width, key-frame body, checksum and envelope separately. Measure retained history and first eviction at 32 MiB. Keep the 50 µs simulation mark. Measure ordinary and paused cluster redraws and avoid constructing new style resources per frame.
- One local player and the existing local server. No new transport, account, personal data, assets or executable configuration. Derive readings from validated simulation state. Preserve the named refusals for incompatible drawings, class and mirrors under [D-0187](http://127.0.0.1:4400/decisions#D-0187).
- Apply [D-0189](http://127.0.0.1:4400/decisions#D-0189) to the changed representation. Check structural relationships against the saved vehicle, including pedal, held clutch, pending gear, lock and first-step constraints. Check any new saved gear-event payload against the gearbox. Preserve seeded successor tests over independently constructed admitted states. Checksums provide damage detection, with no authentication claim.
- Test recordings, pictures and settings stay in fresh private run directories. Reject reused output directories, links and writes outside the existing local test boundary. Preserve player files.

## 5. Evidence and regressions

### 5.1 Red first

Capture the unchanged build and game evidence before production edits. For new interfaces, introduce compiling test scaffolding and preserve the first failing behavioural assertion. A compilation failure alone does not demonstrate the defect.

| Named check to add or extend | Red case and required result |
|---|---|
| `applied_clutch_is_the_saved_reading` | Two distinct travels on the same side of the bite currently collapse to one boolean. Preserve both exactly across snapshot, checkpoint, replay, seek, take-over and reset. Check zero, full, adjacent threshold values and automatic input independence. |
| `gear_outcomes_are_edges` | Exercise lever and step requests, repeated holds, pending changes, cancellation, delayed engagement, rolling reverse, neutral and end stops. Assert exact events and unchanged forces. |
| `a_stall_can_start_again_in_the_same_tick` | Extend `C/src/drivetrain/tests/start.rs:371–407`. Require stall before turning, firing or refusal, including the running-to-running case. Exclude ignition-off and release. |
| `every_admitted_drivetrain_steps_to_an_admitted_drivetrain` | Extend `start.rs:618–745,804–936` with arbitrary pedal values, valid unreachable states, malformed snapshots and exact event order. Preserve the isolated compilation check at `C/tests/drivetrain_alone.rs:27–57`. |
| `the_cluster_receives_the_simulations_readings` | For every tick compare direct `Sim`, encoded host response and decoded values. Use the existing manual and starter drives. Check effective variant parameters, ignition, engine phase, lamp bits, slots, RPM and raw pedal independently. |
| `a_new_epoch_replaces_the_instrument_scale` | Same drawing with changed engine/red line and a changed scheme. Exercise successful replay, checkpoint, seek, take-over, reset acknowledgement and actual reset tick, delayed polling, multiple answers, older epochs and declined changes. Preserve eventless jumps and release on refusal. |
| `old_cluster_formats_are_refused` | Previous protocol envelope and hello, snapshot, checkpoint and replay's first and later key frames with repaired outer checksums. Confirm a refusal preserves the drive and displayed state. Keep earlier-version coverage. |
| `drivetrain_cluster.tscn` | Exercise the actual game, bridge and renderer without a screen, then capture its verified pictures as described below. |

Relevant existing assertions are at `C/src/drivetrain/tests.rs:109–141,453–506`, `C/src/tests/starting.rs:221–249,436`, `S/tests/engine_start_drives.rs:13–75,129–170`, `S/tests/drivetrain_drives.rs:107–128,205–249`, `S/tests/replay.rs:398–485,695–739`, `S/tests/replay/start_recording.rs:13–21,324–355`, `W/src/lib.rs:1072–1099` and `S/tests/axles.rs:290–310`.

### 5.2 AC5 in the game

Add `S/examples/cluster_replays.rs` to create same-build replays and a plain expected-readings file from direct simulation views in the check's private directory. Follow the lockstep recording pattern at `S/examples/route_display.rs:65–119`. Compare its inputs and results with independently named transition expectations. No production fixture switch or alternate simulation.

Add `X/tests/drivetrain_cluster.gd` and `.tscn`. Inject a drawing observer as in `X/tests/screen_sizes.gd:27–36,67–70` and `X/tests/instruments.gd:28–57`. Observe the production text, marker positions, warning colours and symbols. Use the ordinary `SimBridge` and actual main scene.

**Required witnesses**

- Automatic off, bulb check, turning, running and reset. PRND present, all four engine lamps follow the transmitted bits, geared drawing absent throughout.
- Manual fixture `C/tests/vehicles/manual.toml:73–102`. Five forward gears, idle 800, red line 6,000, starter 250 RPM. Verify the actual firing speed of 400 RPM before the rise toward idle (`params.rs:273–277`). Include stationary engine-speed changes and overrun above a test red line.
- `G/data/scenarios/manual-gears.toml:42–70` gives an especially strong witness. At shown tick 450 the car is in second. At 451–456 it is in **N with 3 chosen**, then at 457 third is taken. Check the two readings, pedal and resulting event edges. I confirmed the six neutral rows with the existing binary.
- `G/data/scenarios/engine-stall-and-start.toml:14–24` supplies preheat, turning, start, first gear, stall and restart. Input ticks 299 and 569 fire the engine, so the resulting displayed ticks are 300 and 570. Check both sides of the actual stall and wait-lamp expiry.
- Sequential steps, automated change-in-progress and selector, range alone, split alone and both switches. Show unequal chosen and engaged values, the neutral crossing, the clutch transition, all sixteen ratios and low-range refusal at speed against their actual producers. Until then, isolated renderer cases may check geometry but cannot earn the corresponding simulation evidence.

Repeat readings live where the available controls permit, from paused replays, with normal and eight-frame delayed polling, after take-over, and across exercise and vehicle changes. Use deliberately different live controls during replay. Check both units, both interface sizes and narrow-window geometry. Extend `X/tests/screen_sizes.gd:504–530` so its PRND assertion applies to the automatic and all applicable captions are checked.

For pictures, use the existing PNG reopen and manifest machinery (`X/main.gd:1429–1484`, `X/tests/picture_output.gd:28–104`). Capture settled, paused states after `frame_post_draw`. Include epoch, tick, scheme, actual and chosen values, RPM, red line and lamp bits. Require the exact expected set and dimensions. Independently inspect the pictures for readable values, distinct warnings, red-line placement and clipping.

### 5.3 Recorded drives and Rust gates

**Read-only evidence from this run.** The existing binary passed all **42/42** `--check` runs, **89,425** path rows. The prebuilt binary and district pack stayed unchanged, SHA-256 prefixes `a90748d931a69393` and `fc38b62172913592`. Their provenance is insufficient for the build comparison.

My independent archive comparison matched all 27 original drives and two of the four additional archived drives. The other two reproduce the known differences in the previous handoff.

| Drive | Observed path / faults SHA-256 | Final tick |
|---|---|---:|
| `district-contact` | `cc57bd4c944310be` / `d98e2df8d951e356` | 4,335 |
| `district-route-traffic-clean` | `8b14ed35b125dfc5` / `d058c3654a8a18af` | 17,080 |

For the build, record source, scenario, fixture, game and toolchain fingerprints, machine, date, build ID and versions. Capture all 38 earlier drives plus the four starter drives and any intervening additions. From the repository root in the development shell:

```sh
archive=project/reviews/T-2151/baseline
evidence="$(mktemp -d)"
cp "$archive/baseline.py" "$evidence/baseline.py"
mkdir -p driving-simulator/local/worlds

capture_cluster_drives() {
  cargo build --locked --manifest-path driving-simulator/Cargo.toml \
    -p sim-server -p district-gen &&
  driving-simulator/target/debug/district-gen \
    driving-simulator/data/worlds/district.toml \
    driving-simulator/local/worlds/district.network &&
  python3 -B "$evidence/baseline.py" capture "$evidence/$1"
}

capture_cluster_drives before
python3 -B "$evidence/baseline.py" derive "$evidence/before"
```

After implementation, rebuild and regenerate through the same function.

```sh
capture_cluster_drives after
python3 -B "$evidence/baseline.py" compare "$evidence/after"
```

Require every fresh capture and comparison to exit zero. Compare exact filename sets and raw CSV lines independently, permitting only the last `state_hash` value to differ. Preserve selectors, every path row, ordered faults, points, finish, stop signal and final ticks (`S/src/bin/sim-headless.rs:109–185`). Also run both historical comparisons on both captures, recording missing newer drives and the existing differences separately (`R/baseline.py:24–39,47–98`, `R/added-T-2202/added.py:34–50`).

From `G`, run the final workspace gates and the following measurements before and after the change, serially.

```sh
cargo test --locked --workspace --no-fail-fast
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings

cargo test --locked -p sim-core --test drawn cab_layout_bytes -- --ignored --nocapture
cargo test --locked -p sim-server --test axles state_update_bytes -- --ignored --nocapture
cargo test --locked -p sim-server the_welcome_sends_what_the_vehicle_draws -- --nocapture
cargo test --locked --release -p sim-core --test axles an_axle_costs -- --ignored --nocapture
cargo test --locked --release -p sim-core --test drivetrain -- --ignored --nocapture
cargo test --locked --release -p sim-server --test recording -- --ignored --nocapture
cargo test --locked --release -p sim-server --test traffic_messages \
  the_size_of_a_state_message_with_0_50_and_200_vehicles_near -- --nocapture
```

Preserve the existing 535/1,752-byte `VehicleInfo` pins unless intervening cabin work changes them (`S/src/convert.rs:790–797`). Measure full welcome growth separately. Extend `S/tests/axles.rs:203–285` for ordinary, pending, firing, stall and jump payloads. Reconcile all growth with the intended fields.

### 5.4 Headless game regressions

Run the complete [game check inventory](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/checks.md) at 45–135 and 212–225 before and after. The current handoff has 32 runs including two expected failures. Add the cluster check after implementation.

Use the documented frames and fresh directories, preserving the existing smoke replay. Include drawing at 30 and 120 fps, controls with seed 194180 and a fresh seed, engine start, instruments, camera epochs, vehicle model, exercise changes, replay, fault details, menus, settings, traffic and both screen-size walks with seed 2327. Prepare both required recordings for each screen walk.

Run the route feature build alone, then the ordinary build, preserving the earlier ordinary trace for `--baseline` (`X/tests/route_display_queries.gd:1–8`). Restore the ordinary bridge even after a failure. Require unchanged route traces, exit zero and each positive check's actual success line. Require the two documented missing-picture commands to fail for their intended reasons.

New check, from `G` in its development shell:

```sh
mkdir -p local/checks
run="$(mktemp -d "$PWD/local/checks/drivetrain_cluster.XXXXXX")"
cargo run --locked -q -p sim-server --example cluster_replays -- "$run"
./run.sh --headless --log-file "$run/check.log" \
  res://tests/drivetrain_cluster.tscn --quit-after 60000 -- --run-dir="$run"
grep '^DRIVETRAIN CLUSTER OK ' "$run/check.log"
```

### 5.5 Window commands for the session

Run on an unlocked display, serially, from `G` in its development shell. Capture the ordinary picture run before editing too. The new scene's `--case=pictures` must refuse a headless display. `G/run.sh:20–71` rebuilds shared products and guards the existing picture scene's completion.

```bash
set -eu
unset BRIDGE_FEATURES
mkdir -p local/checks

for size in 1280x720 960x540; do
  run="$(mktemp -d "$PWD/local/checks/picture_output.XXXXXX")"
  ./run.sh --resolution "$size" --log-file "$run/check.log" \
    res://tests/picture_output.tscn --quit-after 30000 -- --run-dir="$run"
  grep '^SCREENSHOTS OK ' "$run/check.log"
  grep '^PICTURE OUTPUT OK ' "$run/check.log"

  run="$(mktemp -d "$PWD/local/checks/drivetrain_cluster.XXXXXX")"
  cargo run --locked -q -p sim-server --example cluster_replays -- "$run"
  ./run.sh --resolution "$size" --log-file "$run/check.log" \
    res://tests/drivetrain_cluster.tscn --quit-after 60000 -- \
    --run-dir="$run" --case=pictures
  grep '^DRIVETRAIN CLUSTER OK ' "$run/check.log"
done

check_cluster_screens() (
  set -eu
  run="$(mktemp -d "$PWD/local/checks/screens.XXXXXX")"
  cargo run --locked -q -p sim-server --example contact_replay -- "$run"
  cargo run --locked -q -p sim-server --example replay_after_a_fault -- "$run/after_a_fault.replay"
  ./run.sh --resolution "$3" --log-file "$run/check.log" \
    res://tests/screen_sizes.tscn --quit-after "$2" -- \
    --run-dir="$run" --case="$1" --seed=2327
  grep "^SCREEN SIZES OK $1 " "$run/check.log"
)

check_cluster_screens matrix 2000000 1280x720
check_cluster_screens one 200000 1280x720
check_cluster_screens two 200000 2560x1440
```

Apply the independent reading procedure and picture counts in [screen checks](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/screen-checks.md) at 75–96. A clamped window cannot prove the requested density. If the screen remains locked, record exactly which commands and picture evidence remain outstanding. AC5 explicitly requires pictures.

## 6. Documentation

The following are current tracker character counts, measured with `pageSize` on the parsed body (`project-tracker/packages/core/src/docshape.ts:833–849`). The limit is 20,000. Replace stale statements on the nearly full pages, putting detailed wire and replay explanations on the pages with room.

| Page | Characters | SHA-256 prefix | Change |
|---|---:|---|---|
| [Modules](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/modules.md) | 15,815 | `9f6952781a72e465` | 72–73, 148–166, 188–216. Contracts and measured sizes. |
| [Vehicles](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-vehicles/README.md) | 19,330 | `6e0effa64bb05f88` | 97, 129, 246, 257–259. Readings, events and remaining controls gap. |
| [Vehicle description](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-vehicles/description.md) | 18,823 | `5afc3f9056e7bd5f` | 173–180, 236–243. Description and updated measurements. |
| [Drivetrain](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-vehicles/drivetrain.md) | 19,819 | `ada9cfb80113d67a` | 40–43, 52–74, 174–184, 244. Replace pedal, event and direction wording. |
| [Simulation](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/README.md) | 19,402 | `382a3092636e72a1` | 156–172. Snapshot format and admission. |
| [Messages](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/messages.md) | 10,283 | `09c2e1604426466c` | 47, 74–90, 110–137. Wire types, epoch changes, events and bytes. |
| [Recording](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/recording.md) | 9,694 | `3093c619ec9b8354` | 56–59, 95–138. Continuation, sizes and retention. |
| [Game](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/README.md) | 19,345 | `497882e57971c545` | 97, 233. Replace obsolete instrument gap. |
| [Driving](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/drive.md) | 19,703 | `1f1d54a93bb08b47` | 63–69, 234–246. Bridge and scheme displays. |
| [Game checks](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/checks.md) | 19,631 | `4924faa05cf16669` | 100, 180–225. Named headless and picture checks. |
| [Screen checks](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/screen-checks.md) | 8,240 | `bda2a82d0f1bb37d` | 75–96. Detailed instrument picture matrix and independent reading. |
| [Traffic messages](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-traffic/messages.md) | 5,167 | `e7edc527415cc012` | 82–97. Remeasured message sizes and rates. |

Correct `G/README.md:108–111,150–153` too. It is currently 20,008 raw characters, outside the tracker page count. Shorten the obsolete explanation.

Recount after concurrent edits and again at handoff. Preserve generated blocks. Link the named tests and changed code to the task. Record each changed technical page with `project-tracker/track docs touch T-2206 tech <page>`. Run:

```sh
(cd project-tracker && node --import tsx scripts/docs-lint.ts)
project-tracker/track check
```

No public page or separate design approval is required by the current task record.

## 7. Coordination, risks and unsettled questions

**Shared files.** [T-2222](http://127.0.0.1:4400/t/T-2222)'s reviewed plan at `P/reviews/T-2222/plan-2.md:155–165,275–284,427–435,451–459` predates the starter build. [T-2260](http://127.0.0.1:4400/t/T-2260) is being planned (`P/tasks/T-2260.md:57–69`). Its exact edit list remains provisional.

| Parallel work | Shared files or evidence |
|---|---|
| Class observation | `C/src/lib.rs`, `C/src/snapshot.rs`, `C/tests/axles.rs`, `C/tests/drawn.rs`, `S/src/convert.rs`, `S/tests/axles.rs`, `S/tests/replay.rs`, `S/tests/drivetrain_drives.rs`, `S/tests/recording.rs`, `B/src/lib.rs`, manual fixture, recorded drives. |
| Cab interior | Expect `C/src/lib.rs`, `C/src/snapshot.rs`, `C/tests/drawn.rs`, manual fixture, `W/src/lib.rs`, `W/src/codec.rs`, `S/src/convert.rs`, `S/src/host.rs`, `S/tests/axles.rs`, `S/tests/replay.rs`, `B/src/lib.rs` and vehicle-model integration. |
| Both | Modules, vehicles, description, simulation, messages, recording, driving and game-check pages where applicable. Shared bridge library, district pack, game import and measurement conditions. |

Coordinate ownership before shared edits and serialize the measurement and game runs. Re-read changed functions, versions and fixtures. If another build intervenes between captures, repeat the comparison against stable sources. Preserve all unrelated changes.

**Two questions for plan review.**

1. **When can AC5 be accepted?** The task promises a game check for each scheme. The registry does not require the other gearbox tasks first, yet their state does not exist. My recommendation is to sequence the remaining integration evidence after those producers. If AC5 must close with the two current schemes, obtain an explicit reviewed decision and amend the spec and affected tasks to place the remaining proof with the gearbox work. The existing delegation of other scope in [D-0190](http://127.0.0.1:4400/decisions#D-0190) does not settle this question.
2. **Does a temporarily pending gear count as refused?** The spec defines the pending behaviour and requires a refusal event, without specifying the event edge or retry policy. Section 2.2 proposes one refusal on initial failure and one subsequent taken event. Confirm that interpretation in review. If refusal is reserved for permanently rejected requests, settle the event contract explicitly before implementing it.

Other risks are stale red lines after restoring a recording, missed same-tick stalls, contradictory pedal representations, invisible readings in the narrow panel and treating a successful Godot timeout as evidence. The tests above target each directly.

Follow [D-0160](http://127.0.0.1:4400/decisions#D-0160) and the specified night-session review arrangement. Record the separate plan review's build verdict before implementation. Apply rule 25 to findings. Hand off the final diff, red and green evidence, measurements, pictures and any omissions for Claude's review. No commit or push.

## 8. SHA-256 inventory

First 16 hex digits of the working files. Documentation hashes are in section 6. Proposed new files have no current hash.

```text
c6c485c020233ca0 AGENTS.md
86b746a3ae01d63e project-tracker/track
ae2a7ef612c02c3c project-tracker/bin/plan-review
365b916ef01e2515 project-tracker/scripts/docs-lint.ts
45d360bf3a92faf1 project-tracker/packages/core/src/docshape.ts
c69e5676a0873ba6 D/system-model.md

9e53f8ae48cbdeb2 P/tasks/T-2206.md
3069a3dc3e435a02 P/work/T-2206.md
b1190aebb6610099 P/specs/SPEC-sim-vehicles.md
38c482822cb51df9 P/tasks/T-2205.md
573c68531188ab50 P/work/T-2205.md
99df3d55febf75bc P/tasks/T-2259.md
984e57f8bbf5c368 P/work/T-2259.md
c3b892d6a1f4ffd2 P/tasks/T-2207.md
cdfb33a9d5ae154f P/tasks/T-2208.md
6867073c0cc6903b P/tasks/T-2222.md
d81ff4f5aa571e33 P/reviews/T-2222/plan-2.md
5fef3b0cf4199524 P/tasks/T-2260.md
2627e1df4b972cf8 P/tasks/T-2256.md
4baaa802f0511957 P/tasks/T-2275.md
8b78263d691daa04 P/tasks/T-2324.md
3a351e70029039ac P/decisions/D-0098.md
0b7f75271ac8ab4c P/decisions/D-0160.md
8dcafe55ea54d259 P/decisions/D-0186.md
6c4f89ddab87a4a6 P/decisions/D-0187.md
4618e3875d39e4ca P/decisions/D-0189.md
936fffe45fe950d5 P/decisions/D-0190.md

d45133b703adc734 R/baseline.py
c5a25e1503bb6f36 R/drives.tsv
572560a82278c77e R/added-T-2202/added.py
27a2ecd895858583 R/added-T-2202/drives.tsv
448c5d54d7bac346 G/README.md
e6bd34d71d859b97 G/Cargo.toml
1d4c39c35a289de0 G/Cargo.lock
bc21b063514c81a4 G/run.sh
b2143cf3cb958361 G/data/worlds/district.toml
64513402b241632a G/data/scenarios/manual-gears.toml
0524a8323f4917dd G/data/scenarios/engine-stall-and-start.toml
8f4cb072d3c2b7c8 G/data/scenarios/district-contact.toml
fb7aef47d464f11c G/data/scenarios/district-route-traffic-clean.toml

1f8bad265e9d82fe C/src/drivetrain/mod.rs
53bd87b43c3cd5d9 C/src/drivetrain/params.rs
08ea08694a9e823a C/src/drivetrain/tests.rs
1bfb35fbeaadc2da C/src/drivetrain/tests/start.rs
4bd99cd34c12a248 C/src/input.rs
560b402aaaba67a4 C/src/event.rs
e6321fba9f6958da C/src/vehicle/mod.rs
72bb3f2b5c94015d C/src/lib.rs
5101bb77b1ba3d4d C/src/snapshot.rs
8424e646ffb0c33e C/src/tests/starting.rs
24b17d776ea612b8 C/tests/vehicles/manual.toml
de0c181050071ed6 C/tests/drivetrain_alone.rs
c0ad748ac7fdc98d C/tests/axles.rs
cbd23a7700f0df1a C/tests/drivetrain.rs
861dc17167250bf1 C/tests/drawn.rs
3a5ab9f7ebd601bf C/tests/input.rs

0c2c8cd43edec17c W/src/lib.rs
646fe2df4eb717e0 W/src/timeline.rs
124b71a38fd0e17a W/src/codec.rs
4cefee965b87757f S/src/convert.rs
22e94d177b3d2617 S/src/host.rs
bfef682dd824b23e S/src/bin/sim-headless.rs
ec476f25dc0ced39 S/tests/engine_start_drives.rs
d37bb04934df6cea S/tests/drivetrain_drives.rs
1d76ea30285c1abe S/tests/axles.rs
007edf6c7a6e69b7 S/tests/recording.rs
5a2aec5f0ddff3d6 S/tests/traffic_messages.rs
26018ae05998aebd S/tests/replay.rs
3bb653a59ab9b899 S/tests/replay/start_recording.rs
61e467688b66ac12 S/examples/route_display.rs
5d5957390793c2e6 S/examples/contact_replay.rs
0b7253e6a9e814cf S/examples/replay_after_a_fault.rs

e0627b2357b06010 B/src/lib.rs
9f237278eaa934ab X/instruments.gd
dc5808ef04c520e1 X/main.gd
19c9aa0af90b3f01 X/tests/instruments.gd
b3953625770cfffc X/tests/engine_start.gd
8bd12bae4b5e49ee X/tests/screen_sizes.gd
5a62a373fef7d423 X/tests/picture_output.gd
069ea231330b02a7 X/tests/route_display_queries.gd
68efed5eba0036e2 X/tests/picture_output.tscn
8c2bdf62216c65d6 X/tests/screen_sizes.tscn
514fefa6fc7bfbba X/tests/engine_start.tscn
91a7f921c3565177 X/tests/instruments.tscn
```

This planning run was read-only. No checkout files changed, no build or window run was performed, and no acceptance or review status was changed.