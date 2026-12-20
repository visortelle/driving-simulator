# T-2222 plan 1

## 1. Still needed

**[T-2222](http://127.0.0.1:4400/t/T-2222) remains necessary.** Its sole acceptance item is AC15 of [SPEC-sim-vehicles](http://127.0.0.1:4400/specs/SPEC-sim-vehicles), lines 1000–1006 and 1090–1098. The task is in progress, size `m`, with technical documentation pending (`project/tasks/T-2222.md:5–30,59–66`). Its work log at lines 8–12 specifies the configuration boundary, fixtures and regressions.

[ T-2258](http://127.0.0.1:4400/t/T-2258) settled the amended specification. [T-2259](http://127.0.0.1:4400/t/T-2259) delivered the prerequisite mirror inventory, recording compatibility and bridge accessors. Its approved handoff is at `project/work/T-2259.md:17–25`. I also read its build report in full. Preserve that uncommitted work.

The remaining gaps are concrete:

- `default.toml:21,36–45` is still version 6 with one observation table.
- `rules.rs:161–172,254–269` has six fields and a generic empty-group check.
- `judge.rs:64–72` accepts any remembered member of a raw group. Neither judge checks mirror availability.
- `lib.rs:152–156,261–265` validates the vehicle and preset independently. A vehicle can therefore be admitted under impossible rules.

No earlier plan round exists for this task.

**Review gate.** This is KEY work under [D-0160](http://127.0.0.1:4400/decisions#D-0160). A separate Codex run reviews this plan. Record its `build` verdict before editing. Codex builds and Claude reviews the result under the owner's delegation.

```sh
EXTERNAL_REVIEW_MODEL=gpt-6.3-astra EXTERNAL_REVIEW_EFFORT=max \
  project-tracker/bin/plan-review T-2222 --plan "$plan"
```

This planning run is read-only. I made no edits, builds, review submissions or test runs.

## 2. Design

Paths below use `G` for `driving-simulator`, `C` for `G/crates/sim-core`, and `S` for `G/crates/sim-server`. All line numbers refer to the checkout I read.

### 2.1 Preset and representation

In `G/data/rules/presets/default.toml:5–45`, advance the default to **version 7**. Retain the six car fields, their order, tolerances and scores. Insert three independent, complete tables before `[faults]`, named `[observation.van]`, `[observation.truck]` and `[observation.tractor_unit]`.

The exact values follow the specification at 802–824. Each cell below represents one group unless joined by **and**.

| Manoeuvre | Car | Each of the other three classes |
|---|---|---|
| Moving off | Centre, left or right mirror **and** either shoulder | Left or right mirror **and** either shoulder |
| Reversing | Centre mirror **and** either shoulder | Left or right mirror **and** either shoulder |
| Turning left | Left mirror | Left mirror |
| Turning right | Right mirror | Right mirror |
| Changing lane left | Left mirror | Left mirror |
| Changing lane right | Right mirror | Right mirror |

Mark each table individually as a country-neutral placeholder. Extend the header's provenance and version history with the specification as source, project licence, implementation date and grade D for the newly prescribed design choices. Preserve the existing values' grades.

In `C/src/rules.rs:130–172,207–269`:

- Keep `Observation` as the root with its six existing mandatory fields. Add three `Option<ObservationTable>` fields. `ObservationTable` contains precisely the six mandatory fields, with no further class tables.
- Derive the existing equality and serialization traits and use `deny_unknown_fields` on both shapes. Keep the typed representation directly serializable by postcard. No flattening, recursive tables, open dictionary or per-field defaults.
- Introduce `Manoeuvre` with the six values, `ALL` in specification order and the exact snake-case field names. One accessor takes a manoeuvre and an optional borrowed override table and returns the corresponding group slice. Choose the override once for the whole table.
- Extend `Rules::check` to walk the car table and every supplied class table, including unused ones. Reject empty inner groups with the preset ID, source table, manoeuvre and one-based group number. Keep the existing tolerance and score checks. Preserve useful parser diagnostics for missing fields.
- Keep `VehicleClass` and all vehicle imports out of this module.

An old preset with only the required car table remains readable. A supplied class table missing even one field fails. The version bump belongs to the shipped preset, without imposing version 7 on other authors' presets.

### 2.2 One configuration boundary

`C/src/vehicle/params.rs:78–86,719–729` already provides exactly the four driven classes and `VehicleParams::has_check(Look)`. It accepts both shoulders, rejects `Ahead`, and checks the declared mirror looks. Reuse it unchanged.

At `C/src/lib.rs:48,72–84,150–156,253–266`:

1. Factor the common validation sequence into `SimConfig::check(map)`. Keep vehicle, exercise and preset validation, add observation feasibility, then retain `check_world`. Call it from both `Sim::new_on` and `State::check`.
2. Introduce a private, borrowed `DriveRules<'a>` constructed from `&Rules` and `&VehicleParams`. It carries the preset reference, the selected optional table and the vehicle reference. A single exhaustive match on `vehicle.class` selects the override. `Car` and a missing override use the root.
3. Its `groups(manoeuvre)` yields the raw groups in order, each as an iterator of `Look` filtered through `vehicle.has_check`. Preserve alternatives' order, group boundaries and multiplicity. Allocate nothing and retain no effective table in state.
4. Configuration validation visits **all six** manoeuvres and requires every effective group to have a member. Validate physical availability only for the selected table. An impossible unused class must not prevent a valid drive.
5. On refusal, identify the driven class even when it fell back to car. Include the source table when useful. For example, `default v7, van, reversing, group 1 has no available look (centre_mirror)`. Distinguish an empty raw group from one emptied by filtering. Carry driven-class context through configuration validation of raw errors as well.

Expose `Manoeuvre` and one read-only `Sim::observation_groups(manoeuvre) -> Vec<Vec<Look>>` alongside `config()` at `lib.rs:489–491`. Collect from that same iterator only when explicitly requested. Test it against independently specified expected groups. No production tick calls the collecting API.

This is the interface [T-2261](http://127.0.0.1:4400/t/T-2261) will receive. Its server can enumerate `Manoeuvre::ALL` once when constructing the welcome. The game will receive the filtered alternatives and group boundaries without deriving a rule itself (`project/tasks/T-2261.md:57–68`, specification 889–904).

### 2.3 Judgement and input

At `C/src/lib.rs:430–456`, pass the borrowed `DriveRules` in place of the current rules argument. Pass the same view through both judges, retaining the underlying `&Rules` for scoring and tolerances.

| Location | Change |
|---|---|
| `C/src/judge.rs:64–72,353–396` | `observed` takes a manoeuvre and the borrowed drive rules. Require every effective group to contain a member satisfying `looked_within`. Use it for moving off and reversing. |
| `C/src/judge.rs:403–452,490–522,593–598` | Select the turning manoeuvre by side. Preserve the first-roll record, confirmation, pending turns, exemptions and call into the street judge. |
| `C/src/street.rs:151–163,406–431,455–465` | Use the class-selected lane-change manoeuvre both at first contact and at middle crossing. Keep the two stored contact results and the existing logical OR with the crossing result. |
| `C/src/street.rs:530–545,662` | Record both class-selected turning results at junction entry. Retain the existing decision and dating when the turn is known. |

A lane change must satisfy the complete group requirement at one of its two permitted instants. Do not combine a mirror remembered only at contact with a shoulder remembered only at crossing.

Keep `C/src/input.rs:45–71`, `C/src/controls.rs:124–127,150–155,185–190` and the input path at `lib.rs:357–385` unchanged. The six logical looks, raw applied value and memory remain intact, including a deliberately submitted absent mirror. Filtering only controls which memory the judge consults.

Preserve [D-0185](http://127.0.0.1:4400/decisions#D-0185) and specification 834–851:

- One applied tick counts. Holding a check refreshes it. Missing every tick earns nothing. `Ahead` neither earns credit nor clears memory.
- A look at tick 100 counts at 280 and expires at 281.
- Check at first roll, confirm after more than 0.3 m. Preserve the original tick and place, however slowly confirmation comes.
- Preserve the forward restart exemption in traffic, first departures and bay starts, exercise turn requirements, junction entry, lane eligibility, margins and indicators.
- Reversing remains red. The other observation faults remain yellow, one point each (`default.toml:54–57`).

### 2.4 Saved state and compatibility

`C/src/lib.rs:72–84,317–354,526–540` saves the complete preset and validates a decoded state before replacing the running simulation.

| Format | Current | This change |
|---|---:|---|
| Snapshot, `C/src/snapshot.rs:9–26` | 12 | 13, or the next free version |
| Default preset | 6 | 7, or the next free version |
| Protocol, `G/crates/sim-protocol/src/codec.rs:17–19` | 14 | Unchanged |
| Replay, `C/src/replay.rs:25–32` | 6 | Unchanged |
| Checkpoint, `S/src/checkpoint.rs:14` | 3 | Unchanged |

Update the snapshot history and version together. No migration. Refuse incompatible embedded snapshots. Keep the existing build, header, checksum and key-frame verification (`snapshot.rs:99–117`, `replay.rs:296–331`).

`S/src/host.rs:201–245,342–385` already validates before replacing the drive, compares the full preset and enforces [D-0187](http://127.0.0.1:4400/decisions#D-0187). Derived equality will compare the additional tables, even when the selected groups are identical. Preserve class and mirror diagnostics, drawing checks, and acceptance of otherwise compatible recorded engine values.

The welcome continues to carry the preset ID at `host.rs:126–141`. No effective groups travel over the wire in this task.

## 3. Boundaries, performance and authorization

### Boundaries

Under [D-0098](http://127.0.0.1:4400/decisions#D-0098), specification 1162–1173 and the [module contracts](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/modules.md) at 165–213:

- `rules` owns preset shape, structural validation and manoeuvre names.
- `vehicle` owns class and available logical looks through `VehicleParams`. The drawing leaf remains independent of rules and ticks.
- `SimConfig` composes those inputs. `judge` and `street` consume the same borrowed answer and existing control memory.
- `snapshot` owns layout versioning. The host continues to own recording compatibility.
- A replacement must produce identical ordered effective groups, configuration refusals, observation faults, timing and replay results. No effective groups, geometry-derived availability or extra judge memory are persisted.
- The blast radius is preset loading, simulation admission and restoration, observation judgement, snapshot bytes, test fixtures and technical documentation. No physics, steering, traffic, country limits, game controls, camera, bridge or rendering change.

### Performance

The selected class costs one match. Admission scans supplied raw tables once and the six selected manoeuvres for feasibility. Judgement scans only requested groups, with at most three fitted mirrors per availability lookup. The default has at most two groups and three alternatives per group. Additional working storage is constant on the tick path. Custom preset cost remains linear in the supplied groups and alternatives.

The proposed postcard representation should add **81 body bytes** to a default snapshot: three option tags and three 26-byte tables. This is a prediction to verify. At twelve key frames per minute it predicts 972 additional body bytes per minute, before envelope effects. Measure actual key frames, recording size, verification time and retained history. Preserve the 32 MiB recorder policy (`S/src/host.rs:28–34`).

### Authorization and privacy

Treat files, decoded snapshots and client look values as untrusted. Validate the complete preset and the selected vehicle's feasibility before constructing or restoring a running drive. Preserve future-timestamp checks on control memory. Never credit an unavailable look through a client message, scenario or restored state.

No new authority, network endpoint, executable data, asset path, personal data or retention policy. The recorded look represents a deliberate declaration. It cannot establish what the player saw. Camera movement and device settings remain outside judgement.

## 4. Tests and evidence

### 4.1 Red first

Capture the unchanged baseline and measurement probes before the first edit. Then introduce the following named tests in small compiling steps. Record actual failing assertions and exits before their corresponding fixes. A missing Rust symbol alone is insufficient red evidence.

| Proposed test or existing test to extend | Evidence |
|---|---|
| `the_default_has_four_complete_observation_tables` in `C/src/rules.rs:311–345` | Pin version, four placeholder markers and all 24 ordered fields against literal expectations independent of production selection. Pin the six unchanged car requirements. |
| `only_an_absent_class_table_falls_back` | Parse a car-only preset, omit each override independently, and give all four classes distinguishable complete tables on a fully fitted vehicle. Compare all six results. Remove each field in turn from each table. Reject partial, empty, unknown and recursively nested tables, including unused ones. |
| `an_impossible_observation_group_is_refused_at_setup_and_restore` in `C/src/lib.rs:614–625,689–706` | A van with side mirrors and centre-only reversing fails with all four identifying fields. Repeat with absent van table, ordinary car without a cab, missing side mirror, a second group, an unused manoeuvre, `Ahead` alone and a genuinely empty inner group. Test successful mixed groups and physically impossible unused overrides. |
| `class_checks_follow_the_fitted_looks` | Seeded walk across all four classes, mirror subsets and declaration orders, fallback and mixed groups. Compute expectations independently from fixture contents. Print seed, class, manoeuvre and group on failure. |
| `a_side_mirror_and_a_shoulder_start_and_reverse_each_class` in `S/tests/replay.rs` | The real three-axle vehicle and copies changed only to van and tractor unit drive under the default preset. Each side mirror × each shoulder succeeds in both directions. |
| `missing_either_group_faults_in_each_class` | Repeat with only a mirror, only a shoulder and neither, for each class. Assert ordered faults, count, severity, points, first-roll tick and place. |
| `an_absent_mirror_earns_no_credit` | A satisfiable custom group containing centre and left mirror, plus a shoulder, on the two-mirror fixture. A direct centre input is applied and recorded unchanged and earns no credit. Left succeeds. Right is fitted but excluded and fails. Centre succeeds in the fitted control vehicle. |
| `class_checks_survive_a_replay_and_take_over` | Compare live input, applied look, replay input, faults and restored/continued snapshots, including a key-frame boundary, reset and take-over. |
| `another_class_alone_is_refused` and `another_mirror_arrangement_is_refused` | Extend existing compatibility tests with actual effective-group comparisons and unchanged-drive checks. |
| `the_saved_preset_includes_unused_class_tables` | Change just an unused override under the same name and version. Both replay and checkpoint must be declined as holding other values. |

For setup and restore, use the existing private-state pattern at `lib.rs:689–706`: begin with an admitted configuration, change the relevant stored field, serialize with a fresh checksum, then test `from_snapshot` and `restore`. Assert `SnapshotError::Corrupt` with the useful reason and byte-identical running state after refusal. Distinguish malformed presets from physical impossibility. Do not satisfy a negative test with an unrelated geometry or header error.

**Drive construction.** Reuse `C/tests/vehicles/three-axle.toml:14–15,117–132,167–181`, `G/data/exercises/free.toml:10–15` and the server helpers at `S/tests/replay.rs:15–26,55–96,319–330`. Use deterministic scenario input sequences with the engine running, a braked selection of D, deliberate looks, forward movement, a complete stop with a gap exceeding 180 ticks, selection of R and fresh checks. Assert the selector, signed movement beyond 0.3 m and absence of unrelated faults. A stationary clean result cannot pass.

Use `Scenario::parse` and `inputs()` (`S/src/scenario.rs:93–117,173–205`). Generate the corresponding test-only scenario and class-copy files in unique test scratch directories and also run them through `sim-headless --check`, following `S/tests/scenarios.rs:19–70`. Keep production vehicle and scenario catalogues unchanged. Give each generated drive a stable descriptive case name and print it on failure.

For the absent-look case, construct the custom group on the existing car-table representation first, so the current unfiltered judge produces a genuine red result. Repeat with a selected class override. Exercise both the direct host and scenario paths. Check the recorded input at `t` against applied state at `t + 1` (`C/src/replay.rs:153–186`, `S/src/convert.rs:37–69,155–170`). Test a held look, a one-tick look, `Ahead` afterwards, and two real-time frames replacing a check before any tick falls due (`S/src/host.rs:142–149,464–474`).

### 4.2 Timing, turns and streets

Adapt the test helpers at `C/src/judge_tests.rs:10–53,410–417` and `C/src/street_tests.rs:57–149` to supply the borrowed drive rules. Preserve their existing assertions.

- Run the exact-window, turn, late reverse, slow-start and pending-turn cases at `judge_tests.rs:133,279,706,741,813`. Add class-specific checks at ages 180 and 181 and at the movement threshold.
- Extend `street_tests.rs:339–383,1377–1460,1504–1565` with deliberately different class requirements for each turn and lane-change side. Clear or age the helper's pre-seeded looks at lines 97–98 so they cannot mask a failure.
- Prove contact alone and crossing alone can each succeed. Prove a split requirement across the two instants fails. Retain wrong-direction, opposing-lane, junction, line-tolerance and restored-straddle cases at 1566–1703.
- Cover the first street departure, subsequent forward traffic restart, bay departure and reversing. Preserve indicator judgement independently of observation.

These tests should fail if either judge silently uses the car table, even though the shipped turn and lane-change defaults happen to agree across classes.

### 4.3 Preserve the no-drawing and recording evidence

The specification at 449–463 requires a satisfiable common test preset.

- `C/tests/common/shoulders.rs:4–19` already replaces all six root fields. Clear all three optional tables too, deliberately exercising whole-table fallback.
- Retain `C/tests/drawn.rs:112–162` with its 600-tick equality and 194-byte drawing-body difference. In the ignored probe at 218–278, assert the ordinary-preset refusal for the plain vehicle and measure the remaining valid combinations.
- `C/tests/axles.rs:96–187,205` builds synthetic trucks without a cab. Use the same shoulders preset for the ignored axle measurement.
- `C/src/vehicle/params_tests.rs:1436–1482` currently starts the oversized-cab corruption test with one mirror and the ordinary preset. Start with the valid three-mirror sedan. Keep the four-entry and oversized-count corruptions, fresh checksums and unchanged-state assertions.
- Keep both sides of the wide-car, stronger-engine, no-drawing truck and mirror comparisons on matching shoulders presets (`S/tests/replay.rs:277–317,712–745`, `S/tests/axles.rs:9–31,152–201,318–392`). Keep a separate ordinary-preset impossibility test.
- Preserve the manual fixture's centre mirror and the original centre input (`C/tests/vehicles/manual.toml:116–134`, `G/data/scenarios/manual-move-off.toml:16–25`). Run all four manual drives and `S/tests/drivetrain_drives.rs:67–253`.

At `S/tests/replay.rs:574–709`, extend the existing real-time pending-drive and twin-host evidence. With identical drawings, car versus van must differ in precisely two of six effective requirements. Van versus truck must match in all six. Refuse both class mismatches for replay and checkpoint, retaining state, epoch, recording, pending controls and next tick.

Extend direct snapshot version tests and the nested old-version test. Preserve format 11 coverage, add 12 and the actual immediately preceding format. Recompute outer checksums. Test checkpoint, first replay frame and changed frame at tick 300. The latter must fail key-frame verification. Update the expected current format without weakening the diagnostic.

### 4.4 Baseline and regression commands

All commands in this section are for the subsequent build session, inside the repository's development shell.

**Before editing**, fingerprint the current `G/crates`, `G/data`, workspace manifest and lockfile, record the compiler and build ID, and capture all **38** top-level recorded drives. The historical [T-2151](http://127.0.0.1:4400/t/T-2151) baseline contains 27. Its script at `project/reviews/T-2151/baseline/baseline.py:24–39,47–98` writes derived files beside itself, so derive only from a scratch copy.

```sh
B=project/reviews/T-2151/baseline
R="$(mktemp -d)"
cp "$B/baseline.py" "$R/baseline.py"
mkdir -p driving-simulator/local/worlds

cargo build --locked --manifest-path driving-simulator/Cargo.toml \
  -p sim-server -p district-gen
driving-simulator/target/debug/district-gen \
  driving-simulator/data/worlds/district.toml \
  driving-simulator/local/worlds/district.network
python3 -B "$R/baseline.py" capture "$R/before"
python3 -B "$R/baseline.py" derive "$R/before"
```

After implementation, rebuild both binaries, regenerate the pack and run:

```sh
python3 -B "$R/baseline.py" capture "$R/after"
python3 -B "$R/baseline.py" compare "$R/after"
```

Require every `--check` and the fresh comparison to exit zero. Independently compare every raw output line, permitting only the 16-hex `state_hash` value on the final line to differ. Preserve final ticks, paths, selectors, ordered faults, places, points, finish and stop signal (`S/src/bin/sim-headless.rs:107–176`).

Run both archive comparisons on **both** captures:

```sh
python3 -B "$B/baseline.py" compare "$R/before"
python3 -B "$B/baseline.py" compare "$R/after"
python3 -B "$B/added-T-2202/added.py" compare "$R/before"
python3 -B "$B/added-T-2202/added.py" compare "$R/after"
```

Record their exit codes and diagnostics separately. Require all original 27 rows, including final ticks, to match. The [T-2202](http://127.0.0.1:4400/t/T-2202) extension contains four more rows. The prior approved report records two historical traffic differences in that extension, `district-contact` and `district-route-traffic-clean`. Confirm the actual before-run diagnostics and require identical after-run diagnostics. Neither historical difference excuses a fresh mismatch.

**Rust and measurements**, from `G`:

```sh
cargo test --locked --workspace --no-fail-fast
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings

cargo test --locked -p sim-core --test drawn cab_layout_bytes -- --ignored --nocapture
cargo test --locked -p sim-server --test axles state_update_bytes -- --ignored --nocapture
cargo test --locked --release -p sim-core --test axles an_axle_costs -- --ignored --nocapture
cargo test --locked --release -p sim-server --test recording -- --ignored --nocapture
```

Run the four probes before and after. Compare actual snapshot body, checksum and envelope separately. Check the six state payloads byte for byte, the existing vehicle-description pins (`S/src/convert.rs:585–712`), and quiet and traffic retention and loading (`S/tests/recording.rs:94–155,189–242`). Report machine, date, toolchain, build IDs, commands, results and any skipped check.

**Game integration.** No game or bridge edit is planned. Run the two relevant headless checks from `G` nonetheless. The existing shoulder-preset generator in `game/tests/vehicle_model.gd:355–365` replaces the complete observation section before `[faults]`.

```sh
mkdir -p local/checks
run="$(mktemp -d "$PWD/local/checks/vehicle_model.XXXXXX")"
./run.sh --headless --log-file "$run/vehicle_model.log" \
  res://tests/vehicle_model.tscn --quit-after 3000 -- --run-dir="$run"
grep '^VEHICLE MODEL OK' "$run/vehicle_model.log"

run="$(mktemp -d "$PWD/local/checks/wheels.XXXXXX")"
./run.sh --headless --log-file "$run/wheels.log" \
  res://tests/wheels.tscn --quit-after 2400
grep '^WHEELS OK' "$run/wheels.log"
```

Require exit zero, the success line and no failure or script error. If a game or bridge change becomes necessary, include the full [game headless checks](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/checks.md) at lines 46–134, with fresh run directories, prepared recordings, both route-check builds and the ordinary bridge restored afterwards. Review any resulting boundary expansion first.

**Window work:** none for AC15. The outstanding cabin pictures belong to the preceding task. The fault-list pictures belong to the subsequent explanation task.

## 5. Documentation

These are current tracker character counts, measured using `pageSize(splitFrontmatter(raw).content)` (`project-tracker/packages/core/src/docshape.ts:833–848` and `markdown.ts:14–21`). The limit is **20,000 characters per page**.

| Page | Current | Change |
|---|---:|---|
| [Rules overview](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-rules/README.md) | 19,993 | Replace lines 96, 147–150 and 230–236 with the current version and a shorter class-selection summary. Trim the boundary wording at 265–284. Link the detailed table below. |
| [Faults](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-rules/faults.md) | 11,179 | Update lines 28 and 63–66. Give the six-manoeuvre matrix, fallback, filtering, explicit timing, exemptions and named evidence. |
| [Vehicles](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-vehicles/README.md) | 19,115 | Correct lines 66–68, 217–219 and 239–259. Explain memory versus eligibility. Retain the gap for class-specific limits. |
| [Vehicle description](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-vehicles/description.md) | 17,961 | Correct lines 68, 131–136 and 177–179. Describe no-cab feasibility and the common test preset. Refresh the axle measurement at 225–234. |
| [Simulation](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/README.md) | 19,135 | Update lines 150–162 and 188–204 for the snapshot format, stored tables and restore checks. |
| [Recording costs](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/recording.md) | 9,392 | Replace the figures at 47–48 and 84–135 with measured sizes, growth, retention and load times. |
| [Modules](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/modules.md) | 15,097 | Qualify drawing independence at 182 with the common satisfiable preset. Preserve the drawing leaf's contract and generated blocks. |

Keep the amended specification as the design source. No public page is required by the task.

Record the technical touch for each changed page, link the named tests and code to the task, then remeasure pages and run:

```sh
project-tracker/track docs touch T-2222 tech <changed-page>
(cd project-tracker && node --import tsx scripts/docs-lint.ts)
project-tracker/track check
```

Record what changed, verification, skipped work and module boundaries in the handoff. Set review only after the required evidence is available. Leave approval to Claude. No commit or push.

## 6. Coordination, risks and unsettled questions

**Concurrent [T-2205](http://127.0.0.1:4400/t/T-2205).** Its work log at 14–18 records the continuing plan revision. Its earlier proposed file list (`project/reviews/T-2205/plan-2.md:1753–1768,1833–1933`) identifies the following overlap. Recheck against the actual build.

- Shared edits likely in `C/src/lib.rs`, `C/src/snapshot.rs`, `C/src/vehicle/params_tests.rs` and `C/tests/axles.rs`.
- Shared inputs or assertions include the sedan, manual and three-axle files, server replay tests, welcome measurements, protocol version and recorded scenarios.
- Shared documentation includes both vehicle pages, both rules pages and the simulation overview. Recording measurements depend on both builds.

Serialize the edits and measurements in the main checkout. If ignition lands first, reread the affected functions and fixtures, preserve its starter tables and engine-state validation, use the then-current snapshot version plus one, and capture the entire expanded scenario set before editing. Keep the new observation drives explicitly running. If ignition lands during the comparison, discard the mixed evidence and recapture on a stable checkout. Do not restore files from an earlier tree.

**One interpretation to make explicit.** Existing `rules.rs:254–269` rejects an empty inner group `[[]]` and permits a manoeuvre with zero groups `[]`. The amended specification requires six fields and rejects empty groups. I would preserve the distinction and test it. Requiring at least one group per manoeuvre would impose a new preset restriction. It needs an explicit specification choice if desired.

**Deferred decisions.** [D-0190](http://127.0.0.1:4400/decisions#D-0190) keeps this work on the driven vehicle. Assessed towing still needs the separate usable-view amendment required by D-0185. The current task cannot settle obstructed views for combinations. No decision blocks the four driven-class tables.

**Review risk.** The strongest false positive would be a passing test in which the wrong table happens to have the same default values. The deliberately different class tables, fitted-but-excluded mirror case, two timing windows and same-drawing class refusals are the safeguards. Apply rule 25 of the [system model](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/system-model.md) at 274–278 to subsequent findings.

## 7. SHA-256 evidence

First 16 hexadecimal characters of each cited repository file, measured in this checkout. `P` means `project`, `D` means `docs/driving-simulator`, `B` means `project/reviews/T-2151/baseline`. The external build report is outside the repository.

```text
c6c485c020233ca0  AGENTS.md
86b746a3ae01d63e  project-tracker/track
ae2a7ef612c02c3c  project-tracker/bin/plan-review
365b916ef01e2515  project-tracker/scripts/docs-lint.ts
45d360bf3a92faf1  project-tracker/packages/core/src/docshape.ts
effe6500b453080b  project-tracker/packages/core/src/markdown.ts

4a6fe9ec026241db  P/tasks/T-2222.md
20aaf0e177c5d09a  P/work/T-2222.md
a816a33a17a2c4a8  P/tasks/T-2258.md
99df3d55febf75bc  P/tasks/T-2259.md
984e57f8bbf5c368  P/work/T-2259.md
def2b074a4d55152  P/tasks/T-2205.md
804ce6c19afe9e78  P/work/T-2205.md
aaa8b5f7ed37c4d0  P/reviews/T-2205/plan-2.md
6785c5d715107576  P/tasks/T-2261.md
79a6bd347fe9f512  P/tasks/T-2151.md
dcba7d8fc9a35baa  P/tasks/T-2202.md
3a351e70029039ac  P/decisions/D-0098.md
0b7f75271ac8ab4c  P/decisions/D-0160.md
3ec049be716051d7  P/decisions/D-0185.md
6c4f89ddab87a4a6  P/decisions/D-0187.md
936fffe45fe950d5  P/decisions/D-0190.md
b1190aebb6610099  P/specs/SPEC-sim-vehicles.md

173fa9ca2b591be2  B/README.md
d45133b703adc734  B/baseline.py
c5a25e1503bb6f36  B/drives.tsv
572560a82278c77e  B/added-T-2202/added.py
27a2ecd895858583  B/added-T-2202/drives.tsv

c69e5676a0873ba6  D/system-model.md
478687b3846d310f  D/modules.md
85ca0db967c33adf  D/sim-rules/README.md
7f22803eb2a68b35  D/sim-rules/faults.md
e219dad7b37f9c16  D/sim-vehicles/README.md
18841a922f4846fd  D/sim-vehicles/description.md
2f0b504cea251626  D/sim-core/README.md
562c8333a335e140  D/sim-core/recording.md
c74b301b1219ee76  D/sim-game/checks.md

e6bd34d71d859b97  G/Cargo.toml
1d4c39c35a289de0  G/Cargo.lock
b2143cf3cb958361  G/data/worlds/district.toml
b54f5f484d4decaa  G/data/rules/presets/default.toml
411ce85e538642e1  G/data/vehicles/sedan.toml
0c480125980c66b9  G/data/exercises/free.toml
f21c40f285bdd16b  G/data/scenarios/manual-move-off.toml
bc21b063514c81a4  G/run.sh
f8a7dd17ea95a027  G/game/tests/vehicle_model.gd
f557b5a8cf93a454  G/game/tests/vehicle_model.tscn
c8c7414621446f94  G/game/tests/wheels.gd
906a8ee36945e570  G/game/tests/wheels.tscn
96f0db444285fa88  G/crates/sim-protocol/src/codec.rs

c980b3440793fa3f  C/src/rules.rs
3fa0961673b18c9d  C/src/lib.rs
db52d0d2f0950f6f  C/src/judge.rs
ebd055373e484ef9  C/src/street.rs
b83638d6ea521c69  C/src/vehicle/params.rs
4bd99cd34c12a248  C/src/input.rs
814393573ace2be7  C/src/controls.rs
f1c833c3aba5bd1b  C/src/snapshot.rs
8803f3c8afe3674d  C/src/replay.rs
cb7d0960a27b403e  C/src/judge_tests.rs
a1a02302e9f454ab  C/src/street_tests.rs
df06ac7edbdd9912  C/src/vehicle/params_tests.rs
c6b86298f915e134  C/tests/common/shoulders.rs
ab7e2215fb58734b  C/tests/drawn.rs
a3ccdb948ade99af  C/tests/axles.rs
5a0640952247fc7a  C/tests/vehicles/three-axle.toml
aa94aba2fcb1a159  C/tests/vehicles/manual.toml
df2e8a455d3b2d43  C/tests/data_provenance.rs

22e94d177b3d2617  S/src/host.rs
73d6cdf27ebd06dc  S/src/scenario.rs
bfef682dd824b23e  S/src/bin/sim-headless.rs
d72e6cc58a5278b1  S/src/convert.rs
7dd408dd16e1a973  S/src/checkpoint.rs
f1cd7995ec849bbb  S/tests/replay.rs
43cc2123af59c8f7  S/tests/scenarios.rs
4a8ac4631636ac32  S/tests/axles.rs
007edf6c7a6e69b7  S/tests/recording.rs
d37bb04934df6cea  S/tests/drivetrain_drives.rs
```