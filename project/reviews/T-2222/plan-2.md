# T-2222 plan 2

## What changed from plan 1

I accept the `revise` verdict in `project/reviews/T-2222/plan-1.answer.json`. The selection and filtering design stands. This revision closes the following gaps.

- **File-based refusals.** Add a simulation-owned preset loader that supplies the driven class when parsing fails before construction of `SimConfig`. Use it in both the scenario loader and the bridge. Test the actual headless and bridge startup paths, including a van inheriting an empty car group.
- **Independent judgement sites.** Give the exercise turns, junction turns and lane changes deliberately different non-car requirements. Test both directions. Specify exact ticks for a split-window lane-change failure and make every unrelated group satisfiable in the absent-mirror tests.
- **Regression evidence.** Compare historical final ticks independently of the archive scripts. I ran the existing headless binary against all 38 drives in memory and reproduced the two historical traffic differences. Require a fresh, clean comparison during the build. Include the full game headless gate because the bridge changes.
- **Measurements and coordination.** Separate the first key frame from subsequent growth, measure envelope effects and repeat the baseline and probes if ignition work intervenes. Update the overlap against its sixth plan.
- **Scope and completion.** Correct the towing attribution, explicitly tick acceptance item 1 and record the cross-model review of the final change.

This planning run made no repository changes, builds or review submissions. The commands below are for the subsequent review and build sessions.

## 1. Still needed

**[T-2222](http://127.0.0.1:4400/t/T-2222) remains necessary.** It is in progress, size `m`, with one unticked acceptance item and technical documentation pending (`project/tasks/T-2222.md:5–30,59–66`, `project/work/T-2222.md:8–12`).

Its prerequisites [T-2203](http://127.0.0.1:4400/t/T-2203), [T-2258](http://127.0.0.1:4400/t/T-2258) and [T-2259](http://127.0.0.1:4400/t/T-2259) are done. The last delivered the checked mirror inventory, class and mirror accessors, protocol 14, snapshot 12 and recording compatibility (`project/work/T-2259.md:17–25`). I read its handoff and external build report. Preserve that uncommitted work.

The remaining gaps are concrete.

- `default.toml:21,36–45` is version 6 with one observation table.
- `rules.rs:161–172,254–269` has six fields and a generic empty-group error.
- `judge.rs:64–72` accepts any remembered member of a raw group.
- `lib.rs:152–156,261–265` validates vehicles and presets independently.
- `scenario.rs:137–143` and the bridge at `lib.rs:1263–1270` return preset errors before configuration validation.

The binding requirements are [SPEC-sim-vehicles](http://127.0.0.1:4400/specs/SPEC-sim-vehicles), lines 449–463, 802–855, 889–935, 993–1006, 1090–1113 and 1141–1173.

**Review gate.** The unmarked area at `project/areas.yaml:748–758` makes this KEY work under [D-0160](http://127.0.0.1:4400/decisions#D-0160). The coordinating session submits this plan to a separate Codex run.

```sh
EXTERNAL_REVIEW_MODEL=gpt-6.3-astra EXTERNAL_REVIEW_EFFORT=max \
  project-tracker/bin/plan-review T-2222 --plan "$plan"
```

Log the actual `build` verdict before the first implementation edit. Address another `revise` verdict first. Codex builds and Claude reviews the resulting change under the owner's delegation.

## 2. Design

Path abbreviations throughout this plan:

| Prefix | Directory |
|---|---|
| `G` | `driving-simulator` |
| `C` | `G/crates/sim-core` |
| `S` | `G/crates/sim-server` |
| `X` | `G/game/tests` |
| `P` | `project` |
| `D` | `docs/driving-simulator` |
| `B` | `P/reviews/T-2151/baseline` |

Line numbers refer to the checkout read for this round.

### 2.1 Preset and representation

In `G/data/rules/presets/default.toml:5–45`, advance the default to **version 7**. Retain the six car fields, their order, tolerances and scores. Insert three independent complete tables before `[faults]`, named `[observation.van]`, `[observation.truck]` and `[observation.tractor_unit]`.

Use the exact alternatives and order in the specification at 802–824. Each cell represents one group unless joined by **and**.

| Manoeuvre | Car | Each of the other three classes |
|---|---|---|
| `moving_off` | Centre, left or right mirror **and** either shoulder | Left or right mirror **and** either shoulder |
| `reversing` | Centre mirror **and** either shoulder | Left or right mirror **and** either shoulder |
| `turning_left` | Left mirror | Left mirror |
| `turning_right` | Right mirror | Right mirror |
| `changing_lane_left` | Left mirror | Left mirror |
| `changing_lane_right` | Right mirror | Right mirror |

Mark all four tables individually as country-neutral placeholders. Extend the header's provenance and version history with the specification as source, project licence, implementation date and grade D for the new design choices. Qualify the existing grade C and date statements so they still describe the original values accurately (`C/tests/data_provenance.rs:9–52,87–101`).

In `C/src/rules.rs:130–172,207–269`:

- Keep `Observation` with its six mandatory root fields. Add three `Option<ObservationTable>` fields. Each child has precisely the six mandatory fields, with no further class tables.
- Derive the existing equality and serialization traits. Use `deny_unknown_fields` on both shapes. Keep the representation directly serializable by postcard, without flattening, skipped fields, recursive tables or per-field defaults.
- Introduce `Manoeuvre` with the six values, `ALL` in specification order and the matching snake-case field names. Provide one accessor for the corresponding group slice given a manoeuvre and an optional borrowed override.
- Extend `Rules::check` to inspect every supplied table, including unused ones. Reject empty inner groups with the preset ID, source table, manoeuvre and **one-based** group number. Retain the existing name, version and tolerance checks and strict score and table decoding.
- Keep `VehicleClass` and all vehicle imports out of `rules.rs`.

An old car-only preset remains readable. A supplied class table missing any field fails. The version increase applies to the shipped preset.

### 2.2 File loading and configuration admission

`Rules::from_toml` calls `Rules::check` immediately at `C/src/rules.rs:207–213`. Consequently, adding context exclusively in `SimConfig::check` loses the driven class for malformed groups loaded from files.

Add this public associated function beside `SimConfig` at `C/src/lib.rs:72–84`:

```rust
pub fn rules_from_toml(
    vehicle: &VehicleParams,
    text: &str,
) -> Result<Rules, String>
```

It calls the existing strict `Rules::from_toml` and adds driven-class context to its error. Use one private formatter for this and in-memory validation, spelling the four class keys exactly as in the vehicle files.

Replace the direct preset parse and remove the resulting unused `Rules` imports in:

- `S/src/scenario.rs:16,137–143,161–170`, using the vehicle already read.
- `G/crates/godot-bridge/src/lib.rs:21,1255–1270,1293–1299`, in `start_server`, shared by `start` and `start_world`.

Preserve each loader's file-path context and existing error propagation. Keep physical feasibility in configuration validation. Neither caller chooses a table.

At `C/src/lib.rs:72–84,150–171,253–266`:

1. Factor the common validation sequence into `SimConfig::check(map)`. Check vehicle, exercise and preset, add observation feasibility, then retain `check_world`. Call it from both `Sim::new_on` and `State::check`. Preserve the remaining restored-state checks.
2. Introduce a private borrowed `DriveRules<'a>` holding the preset, selected optional table and vehicle references. One exhaustive match on `vehicle.class` selects the override. `Car` and an absent override use the whole root.
3. Its `groups(manoeuvre)` yields each group as an iterator of eligible `Look` values. Filter through the existing `VehicleParams::has_check` at `C/src/vehicle/params.rs:719–729`. Preserve group boundaries, order and multiplicity. Allocate nothing and cache nothing.
4. Check every group of **all six** selected manoeuvres for an available member. An unused table must be structurally valid but need not be physically possible on this vehicle.

An inherited raw empty group should produce a reason equivalent to:

```text
probe v7, driven class van, observation.reversing, group 1 is empty
```

An impossible selected override should give:

```text
probe v7, driven class van, observation.van.reversing, group 1 has no available look
```

The file loaders retain the filename for parse failures. Keep the driven class distinct from the source table even when falling back.

### 2.3 Judgement and public answer

Re-export `Manoeuvre` from `C/src/lib.rs:48`. Add `Sim::observation_groups(m: Manoeuvre) -> Vec<Vec<Look>>` beside `config()` at 489–491. Collect the same filtered iterator only when explicitly requested.

This is the interface for [T-2261](http://127.0.0.1:4400/t/T-2261) (`P/tasks/T-2261.md:57–68`, specification 899–901). Its server can enumerate `Manoeuvre::ALL` once when constructing the welcome. The game will format the simulation's ordered alternatives and group boundaries. That task owns the welcome layout, protocol change, bridge accessor, words and pictures.

At `C/src/lib.rs:430–456`, pass the borrowed drive rules in place of the existing rules argument. Pass the same view through both judges, retaining access to the underlying preset for tolerances and scoring.

| Location | Change |
|---|---|
| `C/src/judge.rs:64–72,353–396` | `observed` takes a manoeuvre and the borrowed drive rules. Every effective group needs a member satisfying `looked_within`. Use it for moving off and reversing. |
| `C/src/judge.rs:403–452,490–522,593–598` | Select the turning manoeuvre by side. Preserve first-roll records, confirmation, pending turns, exemptions and the street call. |
| `C/src/street.rs:151–163,406–431,455–465` | Use the class-selected lane-change manoeuvre at first contact and middle crossing. Keep the two stored contact results and their existing OR with the crossing results. |
| `C/src/street.rs:530–545,657–667` | Store both class-selected turning results at junction entry. Preserve judgement and dating when the turn becomes known. |

A lane change must satisfy the **whole** requirement at one permitted instant. Never combine members remembered exclusively at different instants.

Keep the six logical looks, raw applied input and memory unchanged (`C/src/input.rs:45–71`, `C/src/controls.rs:124–127,150–156,169–174,185–190`, `C/src/lib.rs:357–385`). This includes a deliberately submitted absent mirror.

Preserve [D-0185](http://127.0.0.1:4400/decisions#D-0185) and specification 834–851:

- One applied tick counts. Holding refreshes memory. A press missing every tick earns nothing. `Ahead` earns nothing and clears no memory.
- A look at tick 100 counts at 280 and expires at 281.
- Judge at first roll and confirm after more than 0.3 m. Preserve the original tick and place, however slowly confirmation comes.
- Preserve the subsequent forward restart exemption in traffic, first departures, bay starts, exercise turn requirements, junction entry, lane eligibility, margins and indicators.
- Reversing remains red. The other observation faults remain yellow, all one point (`default.toml:54–57`).

### 2.4 Saved state and compatibility

`C/src/lib.rs:317–354,526–540` saves and checks the complete configuration before replacing a running simulation.

| Format | Current | Planned |
|---|---:|---:|
| Snapshot, `C/src/snapshot.rs:9–26` | 12 | 13 |
| Default preset | 6 | 7 |
| Protocol, `G/crates/sim-protocol/src/codec.rs:17–19` | 14 | 14 |
| Replay, `C/src/replay.rs:25–45` | 6 | 6 |
| Checkpoint, `S/src/checkpoint.rs:11–24` | 3 | 3 |

Recheck versions immediately before implementation. Take the next free snapshot and preset versions. Update the snapshot history. No migration. Refuse incompatible embedded snapshots and preserve header, build, checksum and key-frame verification (`C/src/snapshot.rs:85–124`, `C/src/replay.rs:296–331,409–434`).

`S/src/host.rs:201–245,342–389` already compares the full preset and enforces [D-0187](http://127.0.0.1:4400/decisions#D-0187). Derived equality includes unused overrides. Preserve named class and mirror refusals, drawing comparisons and acceptance of otherwise compatible recorded engine values.

The welcome continues to carry the preset ID at `S/src/host.rs:126–141`. No observation tables travel over the wire in this task.

## 3. Boundaries, performance and security

### Boundaries

Under [D-0098](http://127.0.0.1:4400/decisions#D-0098), specification 1162–1173 and the [module contracts](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/modules.md) at 165–213:

- `rules` owns preset shape, structural validation and manoeuvre names.
- `vehicle` owns class and logical availability through `VehicleParams`, `VehicleClass` and `has_check`. The drawing leaf retains its independent contract.
- `SimConfig` composes those inputs and owns contextual preset loading. `judge` and `street` consume the borrowed answer and existing control memory.
- `snapshot` owns layout versioning. The host owns recording compatibility. The scenario loader and bridge supply parsed vehicles and propagate errors.
- A replacement must provide identical ordered effective groups, configuration refusals, observation faults, timing and replay results. Preserve the checked vehicle description and existing input contract.

The persisted change is the optional class tables inside the preset. No effective groups, additional judge memory or geometry-derived eligibility are saved. Existing car-only TOML needs no migration. Old snapshots and recordings are refused according to their existing compatibility rules.

The blast radius covers preset loading, simulation admission and restoration, observation judgement, snapshot bytes, the two startup paths, fixtures, tests and technical documentation. Physics, traffic, country limits, camera, rendering, controls and message layouts stay unchanged.

### Performance

Admission scans the supplied tables for structure and the selected six manoeuvres for feasibility. Judgement scans only requested groups and alternatives. Each availability lookup examines at most three mirror tags. The default has at most two groups and three alternatives per group. Tick-path working storage is constant. Custom preset cost remains linear in supplied alternatives, with no new size limit proposed.

The proposed postcard encoding predicts **81 additional default snapshot body bytes**: three option tags and three tables of six field lengths, eight group lengths and twelve looks. That predicts 81 bytes for the initial frame and 972 additional body bytes per subsequent minute at twelve key frames per minute.

Measure the actual body, variable-length checksum, length prefix, header, whole replay and retained history separately. Preserve the 32 MiB recorder policy and its newest-interval exception (`S/src/host.rs:28–34`).

### Security and privacy

Treat files, decoded snapshots and client look values as untrusted. Validate the complete preset and selected vehicle's feasibility before admitting a drive. Preserve future-timestamp checks on control memory. An unavailable mirror can be applied and recorded but cannot satisfy an observation group.

No new authority, endpoint, executable data, asset path, personal data or retention policy. The recorded look represents a deliberate declaration. It cannot establish what the player saw. Camera movement, device settings and mirror imagery remain outside judgement.

## 4. Tests and evidence

### 4.1 Red first

Capture the unchanged baseline, measurements and game evidence before editing. Add the following tests in compiling increments. Retain the failing assertions and exits before their corresponding fixes. A missing Rust symbol alone is insufficient red evidence.

| Named test or extension | Required evidence |
|---|---|
| `the_default_has_four_complete_observation_tables` in `C/src/rules.rs:318–345` | Pin the version, four placeholder markers and all 24 ordered fields against literal expectations. Pin the six unchanged car requirements independently of production selection. |
| `only_an_absent_class_table_falls_back` | Parse a car-only preset, omit each override independently and give all four classes distinguishable complete tables on fully fitted vehicles. Compare every manoeuvre. Remove each field in turn from every table. Reject partial, empty, unknown and recursively nested tables, including unused ones. |
| `an_impossible_observation_group_is_refused_at_setup_and_restore` in `C/src/lib.rs:614–625,689–706` | Refuse a two-mirror van with centre-only reversing, an inherited centre-only group, no cab, a missing side, an impossible unused manoeuvre, `Ahead` alone, and raw empty first and second groups. Assert the four required identifiers and the correct reason. Admit mixed groups and physically impossible unused overrides. |
| `class_checks_follow_the_fitted_looks` | Seeded walk across all four classes, mirror subsets and declaration orders, fallback and mixed alternatives. Derive expectations independently from fixture contents. Print seed, class, manoeuvre and group on failure. |
| `an_inherited_empty_group_names_the_driven_class` in `S/tests/scenarios.rs` and part E of `X/vehicle_model.gd` | Exercise both actual file loaders, as detailed below. |
| `a_side_mirror_and_a_shoulder_start_and_reverse_each_class` in `S/tests/replay.rs` | Real three-axle truck and copies changed only to van and tractor unit. Each side mirror × each shoulder succeeds in both directions. |
| `missing_either_group_faults_in_each_class` | Repeat with only a mirror, only a shoulder and neither, for each class and direction. Assert ordered faults, count, tier, points, first-roll tick and place. |
| `an_absent_mirror_earns_no_credit` | Prove that the absent look is applied and recorded unchanged, and that only fitted, permitted alternatives earn credit. |
| `class_checks_survive_a_replay_and_take_over` | Compare live input, applied look, replay input, faults and continued snapshots across a key frame, reset, checkpoint restoration and take-over. |
| `another_class_alone_is_refused`, `another_mirror_arrangement_is_refused` | Extend existing compatibility tests with effective-group comparisons and unchanged-drive checks. |
| `the_saved_preset_includes_unused_class_tables` | Change just an unused override under the same name and version. Both replay and checkpoint must be declined as holding other values. |

**File-based negative tests.** Follow `S/tests/scenarios.rs:19–70`, `S/src/bin/sim-headless.rs:55–66` and `X/vehicle_model.gd:272–314,347–407`.

Use neutral filenames and a distinct preset ID such as `probe v7`, so the path cannot accidentally satisfy the assertions. Write fixtures only in exclusively created per-test scratch directories or the scene's private run directory.

1. Prove that the van starts with a complete, satisfiable root and no `[observation.van]`. Use the existing shoulder-preset construction, replacing the whole observation section before `[faults]`.
2. Change only `reversing` to `[[]]`. Repeat with `[["left_shoulder"], []]`. Require the preset ID, `driven class van`, `reversing`, correct group number and empty-group reason.
3. In Rust, invoke `Command::new(env!("CARGO_BIN_EXE_sim-headless"))` with the scenario and `--check`. Expect exit 1, the preset file and reason on stderr, and no drive output.
4. In Godot, check the error returned directly by `SimBridge.start`, after a successful start. Assert `_stopped`, including the cleared welcome, then a valid restart (`G/crates/godot-bridge/src/lib.rs:86–129,510–522,1079–1101`).
5. Exercise the filtered refusal with the two-mirror van, both through an explicit centre-only override and an inherited centre-only root. Check the same identifiers and the distinct unavailable-look reason.

Run the inherited raw-empty cases before changing the loaders. They must expose the current loss of class context.

**Checksum-valid restoration.** Follow `C/src/lib.rs:689–706`. Start from an admitted configuration, change the relevant stored field, serialize with a fresh checksum, then test `from_snapshot` and `restore`. Require `SnapshotError::Corrupt` with the useful reason, byte-identical running state after refusal and the next step equal to an undamaged twin. Keep the header and vehicle valid so unrelated failures cannot satisfy the test.

### 4.2 Real drives and explicit checks

Use `C/tests/vehicles/three-axle.toml:14–15,117–132,167–181`, `G/data/exercises/free.toml:10–15` and the helpers at `S/tests/replay.rs:15–26,55–96,319–330`.

Generate deterministic test-only scenarios through `Scenario::parse` and `inputs()` (`S/src/scenario.rs:93–117,173–205`). Set the engine running explicitly, select D under braking, apply deliberate looks, drive forward, stop completely with a gap exceeding 180 ticks, select R and make fresh checks. Assert selector, signed movement beyond 0.3 m and absence of unrelated faults. In each negative case keep the other leg clean.

Give each case a stable descriptive name. Run the generated files through `sim-headless --check` as well. Keep the production scenario and vehicle catalogues unchanged.

**Absent mirror.** On the two-side-mirror vehicle give **both** `moving_off` and `reversing` the groups `[centre_mirror, left_mirror]` and `[left_shoulder, right_shoulder]`. Keep the other four manoeuvres satisfiable by the fitted sides. First use a root-only preset to expose the current unfiltered judge, then repeat with the selected override.

With the shoulder satisfied, centre fails, left succeeds and fitted-but-excluded right fails. Centre succeeds on a fully fitted vehicle of the same class. Verify all six effective requirements before driving.

Exercise direct host input and scenarios. Compare `Replay::input_at(t)` with the applied look at `t + 1` (`C/src/replay.rs:153–186`, `S/src/convert.rs:37–69,155–170`). Test a held look, a one-tick look, `Ahead` afterwards, and two real-time frames replacing a check before any tick falls due (`S/src/host.rs:142–149,464–474`). Restore with the absent look still in memory and prove it still earns nothing.

### 4.3 Timing, exercise turns and streets

Adapt `C/src/judge_tests.rs:10–53,410–417` and `C/src/street_tests.rs:57–149` to supply the borrowed rules and a real vehicle description. Preserve existing assertions. Avoid repeatedly parsing the vehicle on the tick path of the test helpers.

- **Starts and reversing.** Extend the exact-window, late reverse and slow-start cases at `judge_tests.rs:133,706,741`. Test ages 180 and 181, the distance threshold, a late check after first roll and confirmation after the original look expires. Cover first street departure, subsequent forward traffic restart, bay departure and reversing.
- **Exercise turns.** Add `exercise_turns_use_the_driven_class` beside `judge_tests.rs:279–302,813–857`. Set `observe_turns = true`. Give a fully fitted van the opposite mirror for each turn. In fresh cases, each override-only look succeeds and each car-only look fails. Reverse those expectations on the car. Test `signal_turns` independently. Repeat the held-turn case with a separate satisfiable move-off requirement, preserving the turn begun at 100 and confirmed at 357. A late check cannot rescue or redate it.
- **Junctions.** Add `junction_entry_uses_the_driven_class` beside `street_tests.rs:339–383`. Use distinguishable non-car requirements for both directions, for example the corresponding shoulder. Start from the appropriate northbound lane, indicate correctly, and compare the required look before entry, the car-only mirror and the required look after entry. Assert the original entry tick and place.
- **Lane changes.** Add `lane_checks_must_be_complete_at_one_instant` beside `street_tests.rs:1389–1396,1415–1460,1499–1560`. Require the opposite mirror **and** the shoulder on the side of the change. Test both directions and the car-only look separately at each judgement site.

For the street cases, age or clear the centre and left-shoulder looks seeded at `street_tests.rs:97–98`. Make a clean initial departure, then allow its looks to expire before the tested manoeuvre.

Use the existing northbound `ahead` helper at 30 km/h in the straight two-lane stretch, starting in the appropriate lane at x = 4.875 or 1.625. Move laterally by ±0.05 m per tick. Verify first contact at lateral tick 15 and crossing at 33. Hold the matching indicator sufficiently early. Times below are relative to the beginning of lateral movement.

| Mirror tick | Shoulder tick | Expected |
|---:|---:|---|
| −165 | −164 | Clean through contact alone. Both have expired by crossing. |
| 20 | 21 | Clean through crossing alone. |
| −165 | 20 | `ObservationLaneChange`. Mirror age 180 at contact and 198 at crossing. Neither instant has both groups. |
| −166 | −165 | Fault at the 181-tick boundary without later looks. |

Keep the slower 71/165-tick crossing, wrong direction, opposing lanes, junction exclusions, line tolerances, repeated crossings and restored-straddle cases at `street_tests.rs:1541–1703`. Preserve independent indicator faults.

### 4.4 No-drawing and recording regressions

The specification at 449–463 requires a satisfiable common test preset.

- `C/tests/common/shoulders.rs:4–19` already replaces all six root fields. Clear the three overrides too, deliberately exercising fallback.
- Retain `C/tests/drawn.rs:112–162` with its 600-tick equality and 194-byte drawing-body difference. In the ignored probe at 218–278, assert the ordinary-preset refusal for the plain vehicle and measure the remaining valid combinations.
- `C/tests/axles.rs:96–187` builds synthetic trucks without a cab. Import the shared shoulder helper as `drawn.rs:6–8` does and use that preset for the ignored measurement.
- `C/src/vehicle/params_tests.rs:1436–1482` starts an oversized-cab corruption test with one mirror and the ordinary preset. Start instead with `drawing_config(sedan())` from lines 60–62 and 793–803. Keep four-entry and oversized-count corruptions, fresh checksums and unchanged-state assertions.
- Keep matching shoulder presets on both sides of wide-car, stronger-engine, no-drawing truck and mirror comparisons (`S/tests/replay.rs:277–317,712–745`, `S/tests/axles.rs:9–31,152–201,318–392`). Keep a separate ordinary-preset impossibility test.
- Preserve the manual fixture's centre mirror and original centre input (`C/tests/vehicles/manual.toml:116–134`, `G/data/scenarios/manual-move-off.toml:16–25`). Run all four manual drives and `S/tests/drivetrain_drives.rs:67–253`.

At `S/tests/replay.rs:574–709`, extend the real-time pending-drive and twin-host evidence. With identical three-mirror drawings, car versus van must differ in precisely two effective requirements. Van versus truck must match in all six. Refuse both class mismatches for replay and checkpoint. Preserve state, epoch, recording, held input, pending reset, presses and next advance. Retain the compatible recorded name, engine and grip cases at 747–765.

Extend `C/src/snapshot.rs:170–201` and the nested old-version test at `S/tests/replay.rs:670–709`. Preserve format 11 coverage, add 12 and the actual immediately preceding format. Recompute outer checksums. Test checkpoint, first replay frame and a changed frame at tick 300. The latter must fail key-frame verification. Preserve both version numbers in the earlier-frame diagnostic.

## 5. Regression commands and measurements

### 5.1 Recorded drives

**Planning-time evidence.** The 175 files from the fingerprint command at `B/README.md:14–18` currently hash to `4b9053e2abeb40d5`. I ran all 38 scenarios with the existing `G/target/debug/sim-headless` and district pack, using the in-memory connection and `--check`. All exited zero. I independently calculated the archived path and fault hashes and extracted final ticks.

All 27 [T-2151](http://127.0.0.1:4400/t/T-2151) rows matched. Two of the four additional [T-2202](http://127.0.0.1:4400/t/T-2202) rows matched. The remaining two reproduce the traffic changes recorded in `P/work/T-2229.md:99–103`.

| Drive | Archived → observed | Observed path / fault hashes |
|---|---|---|
| `district-contact` | Contact and finish 4087 → 4089. Final tick 4335 unchanged. | `cc57bd4c944310be` / `d98e2df8d951e356` |
| `district-route-traffic-clean` | Finish 17094 → 16989. Final tick 17185 → 17080. Still clean. | `8b14ed35b125dfc5` / `d058c3654a8a18af` |

The historical samples are at `B/added-T-2202/district-contact.sample.csv:75–78` and `district-route-traffic-clean.sample.csv:288–291`. The existing binary's provenance is insufficient for the build comparison. Recapture from freshly built sources.

**Before editing**, record the source and input fingerprints, compiler, machine, date and build ID. From the repository root in the development shell:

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

Require every `--check` and the fresh comparison to exit zero. Compare the exact scenario-name sets and every raw output line, permitting only the final 16-hex `state_hash` value to differ. Preserve all path rows, selectors, ordered faults, places, points, finish, stop signal and final ticks (`S/src/bin/sim-headless.rs:107–176`).

Run both archive comparisons on **both** captures, recording each exit and complete diagnostics separately.

```sh
python3 -B "$B/baseline.py" compare "$R/before"
python3 -B "$B/baseline.py" compare "$R/after"
python3 -B "$B/added-T-2202/added.py" compare "$R/before"
python3 -B "$B/added-T-2202/added.py" compare "$R/after"
```

`B/baseline.py:83–98` and `B/added-T-2202/added.py:34–50` compare columns 2–5. Neither checks the sixth column. Independently read both TSVs with `csv.reader(..., delimiter="\t")`, skip the headings, require six fields, 27 and four unique names respectively, disjoint tables and no missing captures. Use this exact extraction for each row and each capture:

```python
pattern = r"final_tick=(\d+) state_hash=[0-9a-f]{16}"
archived = int(re.fullmatch(pattern, row[5])[1])
last = (capture / f"{row[0]}.csv").read_text().splitlines()[-1]
actual = int(re.fullmatch(r"# " + pattern, last)[1])
```

Require `before == after == archived`, except for the reproduced 17185 → 17080 change above. Check every fresh drive's final tick independently, including additions.

For the present 38 drives, the first archive comparator should exit 1 for exactly 11 additions. The combined comparator should exit 1 for seven additions and the two established path/fault changes above. Compute the addition sets from filenames, classify each diagnostic and require identical before/after diagnostics. Admit historical differences only when reproduced before editing. No historical difference excuses a fresh mismatch.

### 5.2 Rust and measurements

From `G`, run the workspace and quality gates on the final state and capture the unchanged baseline beforehand.

```sh
cargo test --locked --workspace --no-fail-fast
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings

cargo test --locked -p sim-core --test drawn cab_layout_bytes -- --ignored --nocapture
cargo test --locked -p sim-server --test axles state_update_bytes -- --ignored --nocapture
cargo test --locked --release -p sim-core --test axles an_axle_costs -- --ignored --nocapture
cargo test --locked --release -p sim-server --test recording -- --ignored --nocapture
```

Run the four probes before and after, without competing builds or measurements.

- `C/tests/drawn.rs:180–201,252–278` measures the initial frame at tick 50, subsequent frame at 350 and 400-input replay separately. Report body, checksum, header, length and total. Reconcile replay growth with the two snapshots.
- `S/tests/axles.rs:203–242` prints all six encoded state payloads. Compare byte for byte. Preserve `S/src/convert.rs:585–712`'s 535-byte sedan and 1,752-byte largest vehicle-description pins.
- `C/tests/axles.rs:174–205` measures tick cost and snapshot size. Identify the fixture preset change when comparing figures.
- `S/tests/recording.rs:94–155,165–243` measures quiet and traffic recording growth, initial and subsequent frame costs, verification/loading time, retained history and first eviction. Report measured results against the 32 MiB policy.

Keep commands, exits, output, toolchain, machine, date, build IDs and unexplained differences with the handoff.

### 5.3 Game headless integration

The bridge changes, so run the complete [headless inventory](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/checks.md) at 46–135 and 212–225 before and after, serially from `G`. Use a fresh directory per command. Preserve any pre-existing smoke replay. `G/run.sh:20–71` rebuilds shared products.

The two command forms are:

```sh
mkdir -p local/checks
run="$(mktemp -d "$PWD/local/checks/$scene.XXXXXX")"
./run.sh --headless --log-file "$run/check.log" \
  "res://tests/$scene.tscn" --quit-after "$frames"
```

```sh
run="$(mktemp -d "$PWD/local/checks/$scene.XXXXXX")"
./run.sh --headless --log-file "$run/check.log" \
  "res://tests/$scene.tscn" --quit-after "$frames" -- --run-dir="$run"
```

Use the following scene names and frame limits. Append user arguments after `--`.

| Form | Scenes and frames |
|---|---|
| Log | `smoke` 1200, `drawing` 900 twice (default and `--fps=120`), `paths` 60, `exercise` 9000, `exercise_change` 1500, `stop_sign` 3000, `rewind_finish` 30000, `instruments` 3000, `district` 6000, `street_drawing` 600, `traffic` 40000, `wheels` 2400, `drive_help_bindings` 600 |
| Run folder | `camera_epoch` 6000, `zebra_follows_road` 600, `vehicle_model` 3000, `menu` 7000, `practice_profile_text` 600, `settings` 10000, `controls` 12000 with `--seed=194180` and a separate fresh seed |
| Prepared run folder | `row_gone` 3000, `contact_details` 40000, `screen_sizes` 40000 and 2000000, `route_display_queries` 200000 and 400000 |
| File handling | `picture_output` 30000 with `--case=files` |

For `row_gone`, prepare the first recording below. For `contact_details`, prepare the second, including `contact.txt` and `district-contact.replay`. For each `screen_sizes` run prepare both, then use `--case=regressions --seed=2327` and `--case=geometry --seed=2327` respectively ([screen checks](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/screen-checks.md), 29–56).

```sh
cargo run --locked -q -p sim-server --example replay_after_a_fault -- "$run/after_a_fault.replay"
cargo run --locked -q -p sim-server --example contact_replay -- "$run"
```

For the route check, follow `X/route_display_queries.gd:1–8,124–160,463–485`. Prepare fresh input in each phase.

```sh
input="$(mktemp -d "$PWD/local/checks/route_display_input.XXXXXX")"
cargo run --locked -q -p sim-server --example route_display -- "$input"
```

Use a fresh run folder for each build. First set `BRIDGE_FEATURES=test-support` for the 200000-frame command, with `--input="$input" --build=test-support`. Then unset it and use `--input="$input" --build=ordinary` for 400000 frames. Keep all default parts. Save the before ordinary run directory as `before_route` and add `--baseline="$before_route/files/route-trace.txt"` to the after ordinary run. Restore the ordinary bridge even if the feature run fails.

Run the two expected launcher failures at `D/sim-game/checks.md:216–225` in fresh directories. Require the correct missing-picture diagnostic. For every positive check require exit zero, its actual named `OK` line, and no unexpected failure or script error. A frame-limit exit alone is insufficient.

**Window work:** none for AC15. The bridge change concerns startup diagnostics and the new game assertions run headlessly. No rendering, camera, controls or fault-list presentation changes are planned. The predecessor's skipped window pictures remain disclosed separately. The fault-list pictures belong to T-2261.

## 6. Documentation

Current tracker character counts, remeasured with `pageSize(splitFrontmatter(raw).content)` from `project-tracker/packages/core/src/docshape.ts:39,833–848` and `markdown.ts:14–21`. The limit is **20,000 characters per page**.

| Page | Current | SHA-256 prefix | Planned change |
|---|---:|---|---|
| [Rules overview](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-rules/README.md) | 19,993 | `85ca0db967c33adf` | Replace 55, 96, 147–150 and 230–236 with the version and class-selection summary. Trim 265–284 and link the detail. |
| [Faults](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-rules/faults.md) | 11,179 | `7f22803eb2a68b35` | Update 28, 63–66 and 77. Give the six-manoeuvre matrix, fallback, filtering, explicit timing, exemptions and named evidence. |
| [Vehicles](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-vehicles/README.md) | 19,115 | `e219dad7b37f9c16` | Correct 66–68, 217–219 and 239–259. Explain memory and eligibility. Retain the gap for class-specific limits. |
| [Vehicle description](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-vehicles/description.md) | 17,961 | `18841a922f4846fd` | Update 44, 68, 131–136 and 177–179. Describe no-cab feasibility and the common test preset. Refresh 221–234's axle figures. |
| [Simulation](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/README.md) | 19,135 | `2f0b504cea251626` | Update 150–162 and 188–204 for the snapshot format, stored tables and restore checks. |
| [Recording costs](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/recording.md) | 9,392 | `562c8333a335e140` | Refresh 47–48 and 84–135 with measured sizes, growth, retention and load times. |
| [Modules](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/modules.md) | 15,097 | `478687b3846d310f` | Qualify drawing independence at 182 with the common satisfiable preset. Clarify the bridge's setup boundary at 205–207. |
| [Driving and bridge](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/drive.md) | 19,771 | `569f429c5781fbe2` | Compress 63–72 and describe class-aware setup refusals and cleared welcome. |
| [Game checks](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/checks.md) | 19,860 | `c74b301b1219ee76` | Replace the vehicle-model row at 107 with its expanded startup evidence. |

Recount before editing and after the final change. Preserve front matter, references and generated blocks. Replace stale text on nearly full pages. Keep the amended specification as the design source. No public page is required.

For every changed technical page, record its touch. Link the code and named tests to the task. Run:

```sh
project-tracker/track docs touch T-2222 tech <changed-page>
(cd project-tracker && node --import tsx scripts/docs-lint.ts)
project-tracker/track check
```

## 7. Coordination, risks and completion

### Concurrent ignition work

[T-2205](http://127.0.0.1:4400/t/T-2205)'s work log at `P/work/T-2205.md:14–18` and proposed `P/reviews/T-2205/plan-6.md:50–78,181–183,357–385,641–647,820–829,1047–1059` identify overlap. Its proposed sequence waits for this handoff. Confirm the actual sequence before editing.

- Shared edits include `C/src/lib.rs`, `C/src/snapshot.rs`, `C/src/vehicle/params_tests.rs`, `C/tests/axles.rs`, `S/tests/replay.rs` and `G/crates/godot-bridge/src/lib.rs`.
- Shared inputs or assertions include the sedan, manual and three-axle descriptions, `C/tests/drawn.rs`, `S/src/convert.rs`, `S/tests/axles.rs`, `S/tests/scenarios.rs`, `S/tests/drivetrain_drives.rs`, `S/tests/recording.rs`, protocol versions, game fixtures and the recorded scenarios.
- All nine documentation pages above overlap its proposed work. The bridge library, district pack, test directories and measurement conditions are shared too.

Serialize simulator edits, builds and measurements in the main checkout. Record a scoped pre-edit copy including existing uncommitted files for the eventual review diff.

If ignition lands first, reread affected functions and fixtures, preserve its starter tables and engine-state validation, take the next free versions, and capture all 38 existing drives plus its additions. Keep these new observation drives explicitly running. If ignition intervenes during comparison, discard the mixed evidence and repeat baseline, probes and headless checks against stable states. Never restore another session's files from an earlier tree.

### Unsettled questions and risks

**Empty lists.** `C/src/rules.rs:254–269` rejects an empty inner group `[[]]` and permits a manoeuvre with zero groups `[]`. The amended specification requires six fields and rejects empty groups. Preserve and test that distinction. Requiring at least one group per manoeuvre would need a further specification choice.

**Country and towing.** The driven-class scope comes from specification 826–855 and D-0185. [D-0190](http://127.0.0.1:4400/decisions#D-0190) settled the drawing scope of [T-2209](http://127.0.0.1:4400/t/T-2209). Scored towing still requires a separate amendment specifying usable views, side-mirror checks, the shoulder requirement and refusal of impossible combinations. The open first-country decision [D-0164](http://127.0.0.1:4400/decisions#D-0164) determines eventual values and does not block placeholders ([T-2112](http://127.0.0.1:4400/t/T-2112), lines 63–65).

**Review risks.** Coincident default values can hide a wrong lookup. Overlapping look windows can hide an incorrectly combined result. An unrelated impossible group can conceal the intended failing judgement. The custom tables, explicit timing witnesses, successful setup controls and case-specific diagnostics address those risks. Apply rule 25 of the [system model](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/system-model.md) at 274–278 to subsequent findings.

No unresolved decision blocks this implementation.

### Completion evidence

Follow `PROJECT_MANAGEMENT.md:123–130` and the [review procedure](http://127.0.0.1:4400/docs/page?file=docs/tooling/reviews.md) at 91–109 and 134–160.

1. Record the plan's `build` verdict, implementation scope, before/after fingerprints, named red and green evidence, archive diagnostics, fresh comparison, measurements, game results and documentation checks.
2. Once AC15 is proven, run `project-tracker/track tick T-2222 1`. Complete the code and test links and technical touches. Write the three-part handoff with `track log T-2222 --what … --verified … --skipped …`, including boundaries and any deviations.
3. Give Claude the scoped change from the actual pre-edit state, task, binding specification sections, system model, changed pages, evidence and earlier rounds. Record each change-review round through `track external record T-2222 --file <round.json>`, with the findings, their classes, ranked severity and confidence, test outcomes, fixes or linked follow-ups. Verify the resulting work-log and `review.external` entries.
4. Fix confirmed critical, high and qualifying medium findings. Retain confirming and refuting tests. Repeat affected checks and obtain Claude's review of the final state after any fix. Respect the five-round limit.
5. Set review with the completed evidence and run `project-tracker/track check` again. Under [D-0154](http://127.0.0.1:4400/decisions#D-0154), line 87, Claude may approve under the owner's delegation only after the final cross-model review is clean or low-only, nothing remains open and every acceptance item is ticked.

No commit, push, stash or worktree.

## 8. SHA-256 evidence

First 16 hexadecimal characters measured in this checkout. The nine edited documentation pages are hashed in §6. The external predecessor report is outside the repository. The three build products at the end identify the planning-time environment only.

```text
c6c485c020233ca0  AGENTS.md
bf392a0dfb16c348  PROJECT_MANAGEMENT.md
9c6c4287d918630a  docs/tooling/reviews.md
86b746a3ae01d63e  project-tracker/track
ae2a7ef612c02c3c  project-tracker/bin/plan-review
365b916ef01e2515  project-tracker/scripts/docs-lint.ts
45d360bf3a92faf1  project-tracker/packages/core/src/docshape.ts
effe6500b453080b  project-tracker/packages/core/src/markdown.ts

11ef51794b65561c  .git/claude-handover-2026-12-06/sim-extra/T-2222/plan-1.md
11ef51794b65561c  P/reviews/T-2222/plan-1.md
69644585a325f17a  P/reviews/T-2222/plan-1.answer.json
79b3a484b566c703  P/reviews/T-2205/plan-6.md
53b3d5727a968047  P/areas.yaml
4a6fe9ec026241db  P/tasks/T-2222.md
20aaf0e177c5d09a  P/work/T-2222.md
4fe43ed04df5e014  P/tasks/T-2203.md
a816a33a17a2c4a8  P/tasks/T-2258.md
99df3d55febf75bc  P/tasks/T-2259.md
984e57f8bbf5c368  P/work/T-2259.md
def2b074a4d55152  P/tasks/T-2205.md
804ce6c19afe9e78  P/work/T-2205.md
6785c5d715107576  P/tasks/T-2261.md
79a6bd347fe9f512  P/tasks/T-2151.md
dcba7d8fc9a35baa  P/tasks/T-2202.md
77338ad4eac400c2  P/work/T-2229.md
d8940ede393c35b4  P/tasks/T-2209.md
54d30c85cab350d5  P/tasks/T-2112.md
3a351e70029039ac  P/decisions/D-0098.md
51d233af9aa888ec  P/decisions/D-0154.md
0b7f75271ac8ab4c  P/decisions/D-0160.md
82d9214d4ed6436e  P/decisions/D-0164.md
3ec049be716051d7  P/decisions/D-0185.md
6c4f89ddab87a4a6  P/decisions/D-0187.md
936fffe45fe950d5  P/decisions/D-0190.md
b1190aebb6610099  P/specs/SPEC-sim-vehicles.md

173fa9ca2b591be2  B/README.md
d45133b703adc734  B/baseline.py
c5a25e1503bb6f36  B/drives.tsv
572560a82278c77e  B/added-T-2202/added.py
27a2ecd895858583  B/added-T-2202/drives.tsv
4aef3b96b14e1a1a  B/added-T-2202/district-contact.sample.csv
b700a694f4bd3439  B/added-T-2202/district-route-traffic-clean.sample.csv
c69e5676a0873ba6  D/system-model.md
bda2a82d0f1bb37d  D/sim-game/screen-checks.md

e6bd34d71d859b97  G/Cargo.toml
1d4c39c35a289de0  G/Cargo.lock
b2143cf3cb958361  G/data/worlds/district.toml
b54f5f484d4decaa  G/data/rules/presets/default.toml
411ce85e538642e1  G/data/vehicles/sedan.toml
0c480125980c66b9  G/data/exercises/free.toml
8f4cb072d3c2b7c8  G/data/scenarios/district-contact.toml
fb7aef47d464f11c  G/data/scenarios/district-route-traffic-clean.toml
aace823ec139d608  G/data/scenarios/district-lane-change-clean.toml
919538013fe5a235  G/data/scenarios/district-lane-change-no-indicator.toml
63659b372ab8ba20  G/data/scenarios/district-lane-change-no-mirror.toml
c113543e7812e926  G/data/scenarios/manual-brake-to-stand.toml
64513402b241632a  G/data/scenarios/manual-gears.toml
f21c40f285bdd16b  G/data/scenarios/manual-move-off.toml
f780b26b0c6c80a8  G/data/scenarios/manual-stall.toml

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
0b7253e6a9e814cf  S/examples/replay_after_a_fault.rs
5d5957390793c2e6  S/examples/contact_replay.rs
61e467688b66ac12  S/examples/route_display.rs
96f0db444285fa88  G/crates/sim-protocol/src/codec.rs
296903e6c88738d2  G/crates/godot-bridge/src/lib.rs

bc21b063514c81a4  G/run.sh
182b3989c0f1b294  G/game/main.tscn
f8a7dd17ea95a027  X/vehicle_model.gd
d19ff4f0c8d26d51  X/route_display_queries.gd
aa3d8f9a47a0fbc6  X/controls.gd
5a62a373fef7d423  X/picture_output.gd
20d63b4f71843433  X/smoke.tscn
fe6648e5025291c8  X/drawing.tscn
9ece20e304a72ffd  X/camera_epoch.tscn
b8c10c663b0b3f7e  X/paths.tscn
67f54c5c20c5753e  X/exercise.tscn
944fd2f76b81b5dc  X/exercise_change.tscn
882c44c0b52067d9  X/stop_sign.tscn
f66efa00ffab22c6  X/rewind_finish.tscn
91a7f921c3565177  X/instruments.tscn
99d979a818082831  X/district.tscn
61d4b63e8545db0e  X/street_drawing.tscn
ae1fddcb24a61a5d  X/zebra_follows_road.tscn
8be46b662a2fee72  X/traffic.tscn
906a8ee36945e570  X/wheels.tscn
f557b5a8cf93a454  X/vehicle_model.tscn
14864e3ccdb010c1  X/row_gone.tscn
b0ffb273135882d8  X/contact_details.tscn
da51e660a159d9c0  X/route_display_queries.tscn
bc010c8695412ea2  X/menu.tscn
a668639f3e16d939  X/practice_profile_text.tscn
31900aedc3103434  X/settings.tscn
e4bfcadd9f947ccc  X/controls.tscn
63c7739c6b7e7781  X/drive_help_bindings.tscn
8c2bdf62216c65d6  X/screen_sizes.tscn
68efed5eba0036e2  X/picture_output.tscn

580ff13d4728f9fc  G/target/debug/sim-headless
a21d1ba2661c54a1  G/target/debug/district-gen
fc38b62172913592  G/local/worlds/district.network
```