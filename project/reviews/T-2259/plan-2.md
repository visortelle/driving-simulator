# T-2259 plan 2

## What changed from plan 1

I accept both disagreements in `project/reviews/T-2259/plan-1.answer.json:181–197` and all five missing items.

- **Placed eye.** Check the eye against the actual placed outline and opaque parts, including their insets. I reproduced the reviewer's rounding example and found two additional boundary cases. All three become regression tests.
- **Comparable measurements.** Capture the untouched checkout first. Then run a measurement-only integration test against the old layout, measuring both key frames and the same shoulder-only preset used after implementation. Separate payload, checksum and remaining header costs.
- **Bounded decoding.** Enforce the three-mirror limit during deserialization and again for directly constructed configurations. Test malicious declared lengths in checksummed snapshots.
- **Compatibility.** Keep the class-only matrix on the default and controlled presets. Record the outstanding effective-group assertions against [T-2222](http://127.0.0.1:4400/t/T-2222). Pin ordered equality, including reordering and positive normal rescaling.
- **Regressions.** Compare `final_tick` explicitly from raw outputs. Check bridge data after a failed start. Establish the controls timing baseline independently.
- **Review.** Separate the tracker implementation cross-review from Claude's subsequent delegated review. Refresh the checkout fingerprints, versions, measurements and documentation headroom after the exclusive simulator window.

The original plan at `.git/claude-handover-2026-12-06/sim-extra/T-2259/plan-1.md` matches its archived copy byte for byte.

## 1. Still needed

All five acceptance items of [T-2259](http://127.0.0.1:4400/t/T-2259) remain open (`project/tasks/T-2259.md:6–32,57–71`). Its [work log](http://127.0.0.1:4400/t/T-2259) contains the origin and claim only (`project/work/T-2259.md:5–9`).

- [T-2258](http://127.0.0.1:4400/t/T-2258) settled the specification and recording decision (`project/tasks/T-2258.md:65–70`).
- [T-2209](http://127.0.0.1:4400/t/T-2209) delivered the driven vehicle's drawing (`project/tasks/T-2209.md:145–151`). [D-0190](http://127.0.0.1:4400/decisions#D-0190) leaves trailer drawing, the variant key and steering wheel turns to subsequent work.
- The saved vehicle already has a class. Its cab contains only the eye. The welcome omits class and mirrors, so the host accepts an otherwise identical vehicle of another class.
- [D-0187](http://127.0.0.1:4400/decisions#D-0187) settles the prerequisite still expressed prospectively in the spec. [System rule 5](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/system-model.md) explicitly records the missing implementation at lines 111–129.

The binding sections of [SPEC-sim-vehicles](http://127.0.0.1:4400/specs/SPEC-sim-vehicles) are lines 189–221, 238–271, 347–366, 434–463, 802–842, 889–935, 995–1006, 1100–1113 and 1141–1170.

### Build gate and coordination

This is KEY under [D-0160](http://127.0.0.1:4400/decisions#D-0160), lines 114–138 and `project/areas.yaml:748–758`. Follow the owner's explicit delegation for this session. Keep Claude's existing claim.

The separate plan reviewer runs from the repository root, with `$plan` pointing to this plan outside the review directory.

```sh
EXTERNAL_REVIEW_MODEL=gpt-6.3-astra EXTERNAL_REVIEW_EFFORT=max \
  project-tracker/bin/plan-review T-2259 --plan "$plan"
```

The launcher archives the round (`project-tracker/bin/plan-review:15–18,47–68`). Resolve a `revise` verdict before building. On `build`, record `project-tracker/track log T-2259 "plan 2 reviewed: build"` before the first implementation or test edit.

[T-2327](http://127.0.0.1:4400/t/T-2327) is now in review. Respect [T-2326](http://127.0.0.1:4400/t/T-2326)'s exclusive simulator window through final review (`project/reviews/T-2326/plan-4.md:95`). Coordinate overlapping simulation and protocol work with [T-2205](http://127.0.0.1:4400/t/T-2205). Preserve the completed [T-2236](http://127.0.0.1:4400/t/T-2236) and [T-2280](http://127.0.0.1:4400/t/T-2280) changes.

After the window, reread changed files, rerun the context and system commands, refresh the fingerprints below and capture a fresh pre-edit baseline. Reconcile any material change with the reviewed plan before proceeding. Work in the main checkout. Never commit or push.

## 2. Design

Paths below are relative to `driving-simulator/`. `C`, `P`, `S` and `B` abbreviate `crates/sim-core`, `crates/sim-protocol`, `crates/sim-server` and `crates/godot-bridge`.

### One vehicle-owned inventory

`C/src/vehicle/params.rs:24–62,77–85,194–200,293–355,379–412,545–598` owns the schema and checks.

Extend `Cab` with a default-empty `mirror: Vec<Mirror>`. Each `[[cab.mirror]]` has exactly these required fields.

| Field | Type |
|---|---|
| `look` | Existing `Look` |
| `centre_m` | `[f32; 3]` |
| `normal` | `[f32; 3]` |
| `width_m` | `f32` |
| `height_m` | `f32` |

Keep `deny_unknown_fields` on both tables. Reject plural `mirrors`, supplementary angles, missing fields and malformed triples.

Reuse `C/src/input.rs:45–72`. Only `LeftMirror`, `CentreMirror` and `RightMirror` may occur, once each, in declaration order. An absent cab or a cab without entries supplies zero mirrors. Both shoulder looks remain available.

Expose the records, a placed iterator and `VehicleClass` through `C/src/vehicle/mod.rs:11–20` and `C/src/lib.rs:33–54`. Derive mirror availability directly from the records. Store no second inventory.

**Bounded decoding.** `from_toml` deserializes before `check_unit`, and `C/src/snapshot.rs:119–145` decodes the body before `State::check`.

- Use a field-level Serde sequence visitor with `default` and `deserialize_with`. Reject a reported count above three immediately. Never allocate from an unchecked hint.
- For an absent or inaccurate hint, retain at most three records and reject an attempted fourth entry through a rejecting `DeserializeSeed`. Include the field and offending count in the visitor's error.
- Keep a separate length check in `check_unit` for programmatically constructed values. Mirror the bounded sequence policy in the independent wire decoder.
- Keep ordinary sequence serialization. Malformed postcard lengths must return a damaged-snapshot error without allocating the declared inventory. Semantic refusals on decoded records retain the offending field and value.

The existing validation path covers parsing, `Sim::new_on` and restored configurations (`C/src/lib.rs:149–155,260–264,316–348`). Validate before accepting a simulation or constructing game objects.

### One placement and two-frame validation

Extract the eye expression from `C/src/drawn.rs:376–428` into a plain-number `pub(crate)` point function used by the eye and the vehicle's placed-mirror iterator.

```text
[x, y, z] → [x, y − centre_of_mass_height_m, origin + z]
```

Keep `VehicleParams::origin()` unchanged (`C/src/vehicle/params.rs:490–528`). Translate each centre once from the original record. Preserve the normal and dimensions.

**Eye clearance.** `C/src/drawn.rs:330–374` checks the file-frame eye against the outline and opaque parts. `:439–468` currently checks only finiteness after placement.

1. Preserve the existing raw drawing checks, coverage rules and placed finiteness diagnostics.
2. For an explicit cab, pass the actual placed outline from `VehicleParams::body_box()` and the placed `Drawn` into the drawing leaf's clearance check. The outline sent by the server comes from `C/src/vehicle/params.rs:540–543,717–726` and `S/src/convert.rs:327–339`.
3. Reconstruct the outline and part bounds using their transmitted `f32` centres and half-extents. Check finite, increasing bounds and valid insets using the existing box checks at `C/src/drawn.rs:235–281`.
4. Reuse the eye predicate and height-dependent inset calculation. Outline faces and opaque-part faces are allowed. The interior of glass is allowed. Report `cab.eye_m`, the offending value, the frame and the offending part or outline.
5. Keep the synthetic no-cab fallback at `:172–205` intact, with its outline box, top-face eye, no lamps and no mirrors.

This checks the geometry the game receives, including rounding from centre-and-half-extents arithmetic. No seat travel or interior geometry is introduced.

**Mirror validation stays in `vehicle`.** Walk records in order. Check the look and duplication, finite centre, finite nonzero and nonvertical normal, positive finite sizes, width at most the body's width, rectangle and reflecting side. Name the one-based record, field, component where applicable and offending value. Preserve TOML source locations for structural errors.

For each mirror in both frames:

- Widen operands to `f64` before differences and products. Normalize the direction locally with fixed-order arithmetic and IEEE square root (`C/src/fmath.rs:1–5`).
- Form the horizontal unit axis from `(nz, 0, −nx)` and the upright axis from the unit normal crossed with that horizontal axis. This gives the projection of vehicle-up onto the glass.
- Form all four corners using the two half-sizes. Round them back to `f32`. Require finite corners, distinct adjacent vertices and nonzero, consistently oriented triangle areas computed from the rounded points.
- Require `(eye − centre) · normal > 0`, including after placement rounding. Keep the supplied normal unchanged in the file, snapshot and welcome.

Side mirrors may protrude. Keep `drawn.rs` independent of `Look`, vehicle state, rules and normalization. Retain the isolation test at `C/tests/drawn_alone.rs:34–60,83–103`.

### Fixtures and provenance

| File | Change |
|---|---|
| `data/vehicles/sedan.toml:5–38,110–132` | Add the three exact records from spec lines 347–366. Preserve the existing eye, exterior and lamps. |
| `C/tests/vehicles/manual.toml:6–24,67–107` | Copy the sedan's drawing, lamps and cab. Preserve the manual drivetrain, name and controls. |
| `C/tests/vehicles/three-axle.toml:9–22,114–142,151–181` | Add the two side records from spec lines 434–446. Preserve its eye and both variants. |

Amend each opening comment with the new geometry's source, licence, date 2026-12-13 and grade D. Preserve the existing dates and grades, including the sedan drawing's 2026-12-11 origin when copying it to the manual fixture.

Leave `data/scenarios/manual-move-off.toml:16–25` and all other recorded inputs unchanged.

### Welcome, bridge and model lifetime

- `P/src/lib.rs:102–112,232–249,284–300,359–397` gains independent plain wire types `VehicleClass`, `CabInfo` and `MirrorInfo`. Add `VehicleInfo.class` and `VehicleInfo.cab`. `CabInfo.mirrors` contains the existing wire `Look`, placed centre, original normal, width and height. Keep the single `VehicleInfo.eye`. Leave traffic's `VehicleKind`, `StateUpdate` and input layouts unchanged.
- `S/src/convert.rs:37–45,138–169,325–370` maps all four classes exhaustively. Share the existing look conversion. Convert the checked placed records in `vehicle_info`, which supplies both the welcome and compatibility comparison.
- Add **new** `B/src/cab.rs` for conversion from the welcome into Godot values. Register thin getters in `B/src/lib.rs:10–11,79–94,442–515`. `vehicle_class()` returns `car`, `van`, `truck` or `tractor_unit`. `vehicle_mirrors()` returns a fresh array of fresh dictionaries with `look`, `center`, `normal`, `width` and `height`. Reuse the existing numbering 2, 3, 4 and `Vector3` conversion (`:31–47,399–405,1304–1306`).
- Read the current welcome directly. Stopped getters return `""` and `[]`. Keep `driver_eye()` unchanged. `stop` and `start_with` already clear the old welcome (`B/src/lib.rs:113–128,1064–1085`).
- Append mirrors to the model comparison in `game/main.gd:283–320`. Preserve the existing eye index and camera-transfer path. A changed mirror arrangement replaces the model and frees the previous one. A name-only or class-only change with identical drawing keeps it.

No mirror meshes, views, new controls or per-frame cabin queries.

### Recording compatibility

`S/src/host.rs:102–141,186–246,324–415` already validates a candidate before replacing the running drive. Preserve that order.

Build both `VehicleInfo` descriptions through the existing conversion, ignoring their names. Determine class and mirror differences explicitly. Compare the remaining complete drawing with class equalized, retaining mirrors in that comparison.

| Difference | Required diagnostic |
|---|---|
| Class only | `class` |
| Mirrors only | `mirrors` and `other dimensions` |
| Other drawing geometry | `other dimensions` |
| Class and changed drawing | `class`, `other dimensions`, and `mirrors` when applicable |

Class alone is sufficient for refusal, regardless of observation requirements. Preserve exercise, full-preset, world, build and replay-integrity checks.

Use exact ordered structural equality. Reordering records or positively rescaling a normal changes the saved description and invalidates a recording. Document and test both consequences.

Standalone `Sim::restore` continues validating the snapshot's own complete configuration and assigning only on success (`C/src/lib.rs:525–540`). Cross-setup class refusal belongs to the host. A compatible change of name, engine power or grip remains restorable.

### Versions

| Layout | Current → proposed | Source |
|---|---|---|
| Protocol | 13 → 14 | `P/src/codec.rs:8–19,46–63` |
| Snapshot | 11 → 12 | `C/src/snapshot.rs:9–19,97–141` |
| Default preset | 6 unchanged | `data/rules/presets/default.toml:21,36–43` |
| Replay | 6 unchanged | `C/src/replay.rs:24–32` |
| Checkpoint | 3 unchanged | `S/src/checkpoint.rs:11–31` |

Take the next free versions if concurrent work has advanced them. Update format histories, the welcome fixture and protocol diagnostics at `P/src/lib.rs:702–755,876–897`.

Refuse incompatible files without migration. Explicit protocol versioning matters because `C/build.rs:37–65` excludes the protocol and vehicle data from the simulation build ID.

## 3. Boundaries

Under [D-0098](http://127.0.0.1:4400/decisions#D-0098), the replacement contracts are as follows.

| Module | Owns and consumes | Replacement obligation |
|---|---|---|
| `sim-core/vehicle` | `Cab`, `Mirror`, `VehicleClass`, existing `Look`, validation and availability | Same accepted records, order, refusals and placed values. |
| `sim-core/drawn` | Plain-number point placement, outline and part geometry, eye clearance | Same `Drawn`, translation, fallback and clearance predicates, without higher-layer dependencies. |
| `sim-protocol` | Independent `VehicleInfo`, `CabInfo`, `MirrorInfo` and class in `Welcome` | Same versioned wire representation and bounded decoding. |
| `sim-server` | Conversion, `Host::same_setup`, candidate restore and recording | Same welcome and atomic compatibility decisions. |
| `godot-bridge` | Read-only Godot conversion of the current welcome | Same values and lifetime through the getters. |
| Game | Model comparison, camera transfer and resource lifetime | Consume the welcome without interpreting observation rules. |

The affected persistent data are three vehicle descriptions and the serialized cab in snapshots and embedded key frames. No saved-data migration. The blast radius covers vehicle loading, the welcome and its consumers, saved drives, recorder capacity and model reuse.

The existing [module contracts](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/modules.md) at lines 164–230 remain binding.

### Subsequent work

| Task | Receives here | Remains there |
|---|---|---|
| [T-2222](http://127.0.0.1:4400/t/T-2222) | Class, checked mirror records, available looks and class-only refusal cases | Six class-specific manoeuvre tables, whole-table fallback, filtering, impossible-group refusal at setup and restore, shared judging on ground and streets, absent-mirror credit, preset and snapshot versions. |
| [T-2260](http://127.0.0.1:4400/t/T-2260) | Shared point placement, default-eye clearance, `Cab`, `CabInfo`, bridge conversion and comparison | Seat ranges and combined extremes, interior parts, panel, wheel, obstruction checks, radians conversion, additional versions and measurements. |
| [T-2261](http://127.0.0.1:4400/t/T-2261) | Class and mirror welcome with stable setup compatibility | Send the simulation's effective groups once, version the welcome again, expose the groups and explain them in localized fault rows with pictures. |

These boundaries follow `project/tasks/T-2222.md:13–16,59–66`, `project/tasks/T-2260.md:13–14,60–69` and `project/tasks/T-2261.md:13–15,57–68`.

[D-0185](http://127.0.0.1:4400/decisions#D-0185) keeps credit with explicit checks. Preserve the six logical looks, their application, recording and timing. No class selection, observation filtering or camera-based judgement in this task.

## 4. Performance and security

**Cost.** Add a bounded scan of at most three mirrors and twelve corners per frame of reference, plus one scan of at most 32 placed exterior parts for eye clearance. These checks occur during setup and restoration. Conversion occurs at welcome and compatibility checks. No cabin geometry enters the 60 Hz simulation, judging, input encoding or state messages.

Expected postcard costs, to verify:

- Each mirror carries eight `f32` values and a one-byte look, giving 33 bytes.
- The three-mirror sedan's `VehicleInfo` grows by 101 bytes, including class and count.
- An existing saved cab grows by 100 bytes for the sedan and 67 for the truck. Measure the manual's newly added drawing separately.
- Twelve recurring sedan key frames per simulated minute add approximately 1,200 payload bytes. The initial frame and encoding overhead are additional.

Keep the 32 MiB recorder policy. It counts snapshot bytes and in-memory inputs, excluding spare container capacity. The newest interval survives even when it exceeds the budget (`S/src/host.rs:28–34`, `C/src/replay.rs:146–150,396–435`). Report actual retained ticks independently of eviction time and file size.

Replay integrity verification still costs a simulation run through the last key frame (`C/src/replay.rs:296–330`). The largest-description measurement fixes the encoded name length. Arbitrary names remain outside that bound.

**Authorization and privacy.** One local player and the existing process or loopback connection retain their current authority. No new asset paths, scripts, personal data or raw head movements cross the boundary.

Treat file contents and saved states as untrusted. Bound the new sequence before allocating its records. Preserve existing file, frame, checksum and state checks. The visitor bounds the mirror inventory, while the TOML parser still processes the input document and snapshot decoding still reads its existing outer body. No broader parser-memory guarantee is implied.

## 5. Tests and measurements

### Order of execution

1. After the exclusive window, rebuild the untouched checkout. Capture the original pins, recorder measurements, all 38 raw drives, ordinary route trace and repeated controls outcomes **before any test edit**.
2. Add only the measurement probes described under acceptance 5, outside `sim-core/src`. Capture the old layout again with matched configurations and verify the build ID stayed unchanged.
3. Introduce the behavioural red tests for the five acceptance items. Record each failure before its corresponding implementation. Preserve the original byte pins until the new measurements are available.
4. Implement in dependency order, rerun the focused tests green, then repeat measurements and all regression gates on the final sources.

Record machine, date, compiler, build ID, input hashes, commands and complete outputs for both sides.

### Acceptance 1 — schema and boundary checks

Extend `C/src/vehicle/params_tests.rs:64–68,129–149,420–425,556–690,791–896`.

Start with a valid mirror declaration rejected by today's parser. Separately demonstrate that the current finite-only placed check accepts the following incorrect descriptions.

| Case | Expected refusal |
|---|---|
| Sedan plus opaque `trim` from `[-0.5,1.0,-1.93]` to `[-0.3,1.3,0.27999997]` | Raw eye clears the rear face. Placed eye z is `0.5500000715` and the reconstructed rear face is `0.5500001907`. Refuse `cab.eye_m` inside draw 3. |
| Sedan with `ground_clearance_m = 0.18` and eye y `1.45` | Raw eye lies on the roof. Placed eye y is `0.9000000358` and the reconstructed outline roof is `0.8999999762`. Refuse the placed eye. |
| Mirror with centre z `0.27999997`, normal `[0,0,1]`, ordinary positive dimensions | The original eye is strictly behind the reflecting plane. Both placed z values round to `0.5500000715`. Refuse the zero separation. |

Run these through parsing, direct `Sim::new_on`, damaged snapshots with recomputed checksums and atomic restore. Include positive controls for glass, opaque faces, inset clearance and adjacent valid heights.

Add a deterministic boundary walk with seed `2259`. Print seed, case and values on failure.

- Exercise every subset and permutation of zero through three legal looks, a fourth record, duplicates, unknown looks, `ahead`, both shoulders, `mirrors`, missing or extra fields and malformed triples.
- Perturb every numeric component. Cover signed zero, adjacent representable values, NaN, infinities, extreme scales, vertical and nearly vertical normals, positive normal rescaling, widths at and above body width, collapsed and overflowing corners, and both sides of the reflecting plane.
- Check multiple simultaneous errors for deterministic first-field diagnostics.
- Test the length guard with and without a sequence hint. For a checksummed snapshot, locate the unique encoded cab in the state body, replace the sequence length following its eye with an oversized postcard varint, recompute the checksum and envelope, and require early refusal. Also test four actual entries and a directly constructed oversized vector.
- Remove nested `[[cab.mirror]]` tables when building missing-cab fixtures. Preserve the existing partial-drawing and exterior-overflow diagnostics, including `draw 3` at `:674–689,866–876`.

Extend `C/tests/data_provenance.rs:9–53` to include both test vehicles explicitly. Check the new source, licence, date and grade alongside the existing shipped-data checks.

### Acceptance 2 — placement, variants and independence

Add `the_cab_is_placed_in_the_same_frame_as_the_eye` and `variants_keep_the_same_cab` using `C/tests/drawn.rs:12–55,107–158` and the variant helpers in `C/src/vehicle/params_tests.rs:100–127,898–938`.

Use independently calculated expectations within the existing `1e-5` m tolerance.

| Vehicle | Placed eye | Placed mirror centres |
|---|---|---|
| Sedan and manual | `[-.37,.62,.55]` | `[±1.01,.51,-.22]`, `[0,.77,-.28]` |
| Three-axle | `[-.55,1.30,-3.17]` | `[±1.34,1.18,-3.64]` |

Compare every original look, normal and size exactly. Check unchanged raw and placed cab values across steering and drivetrain variants, including both truck variants. Assert the manual's sedan drawing and distinct manual transmission.

Use the same satisfiable test preset throughout the three no-drawing comparisons specified at spec lines 459–463. Set each of the six observation fields to one group containing both shoulders (`C/src/rules.rs:161–172,254–269`). Preserve the rest of the preset identically on both sides.

- `C/tests/drawn.rs:110–141` compares the 600 ticks after selecting D. Extend equality to vehicle, controls, events, ordered faults and attempt, including finish and stop signal (`C/src/lib.rs:493–523`).
- `S/tests/replay.rs:271–309` uses that preset for both sides of the wide-car refusal and the stronger-engine control.
- `S/tests/axles.rs:141–192` uses it for both sides of the truck's no-drawing case and its positive control.

Retain the fallback assertions and `drawn_alone` isolation gate. Leave the shipped preset untouched.

### Acceptance 3 — end to end

Extend `the_welcome_sends_what_the_vehicle_draws` (`S/src/convert.rs:566–658`), the real hello exchange (`S/tests/axles.rs:51–103`) and `game/tests/vehicle_model.tscn:3–6` through `game/tests/vehicle_model.gd:52–81,151–218,259–317`.

- Exercise all four classes and zero, one, two and three mirrors. Compare independent expected values against `VehicleInfo`, the encoded and decoded host welcome, and every bridge field. Preserve the eye, camera, wheel, lamp and exterior assertions.
- Run two lockstep hosts differing only in class or mirror data. Compare serialized state payloads for identical inputs covering every logical look. Compare representative pre-change and final state payload bytes separately from the changed protocol prefix.
- Change the actual vehicle name, class alone and mirror arrangement separately. Assert model reuse or replacement, transferred camera, old-model disposal and unchanged exterior node counts.
- Start a real vehicle through a separate `SimBridge`. Mutate returned dictionaries and arrays, then reread. Immediately attempt a second start with malformed TOML **without stopping first**. Require a nonempty error, `is_running() == false`, `vehicle_class() == ""`, `vehicle_mirrors() == []` and a zero eye. Restart with another vehicle, verify its values, explicitly stop and repeat the empty-state checks.
- Use the shoulder-only test preset for direct bridge starts with absent or incomplete mirror inventories, so future class selection cannot invalidate these setup tests.

### Acceptance 4 — restoration and refusal

Start with a same-drawing class-only case using the current TOML parser. Today's host accepts it, providing a behavioural red test.

Extend `S/tests/replay.rs:67–93,271–367` and `S/tests/axles.rs:16–103,105–192`. Offer both a real checkpoint and a replay for every compatibility case.

- Cover all twelve unequal ordered class pairs on an otherwise identical three-mirror vehicle under the shipped default and controlled presets. Include a second controlled preset with different observation requirements. Keep the entire preset identical within each class-only comparison.
- Include `van` versus `truck` and `car` versus `van` explicitly. Exercise the two-side truck with another heavy class.
- Change each mirror field independently with valid geometry. Cover removal, reassignment, record reordering, doubling a normal and combined class, mirror and exterior changes. Retain wheel, lamp, eye, part and no-drawing cases.
- Require exactly one `Declined`, the correct `Change`, the applicable diagnostic words and an unchanged nonzero epoch. Compare simulation snapshot, checkpoint and replay bytes before and after each refusal.
- Exercise pending reset and real-time held controls and presses. Advance a deterministic clock with `Host::advance_to` (`S/src/host.rs:449–462`) and compare the next state and recording with an untouched twin.
- Keep identical setup, renamed vehicle and stronger engine as successful cases. Assert the recorded engine power is actually restored. Preserve exercise, differing preset contents under the same ID, preset version, world and build refusals. Check class diagnosis when both class and preset differ.
- Cover raw and placed cab round trips, edited snapshots with valid checksums, old snapshot versions inside both containers, a damaged later replay key frame, and the previous protocol at both codec and hello. Construct old-format fixtures with the current build ID and recompute surrounding checksums so the intended version check is reached.

**Deferred effective-group evidence.** The current `Rules` has one observation table (`C/src/rules.rs:130–138,161–172`). Different presets cannot demonstrate class-selected differences within one preset.

During implementation, add this explicit comment to the existing [T-2222 work log](http://127.0.0.1:4400/t/T-2222) (`project/work/T-2222.md:8–9`) and cross-reference it in this task's handoff.

> Rerun the same-drawing class-only checkpoint and replay matrix on the default three-mirror body. Assert the actual selected groups for all six manoeuvres. Van and truck must agree throughout. Car and van must differ for moving off and reversing. Both pairs must still refuse solely for class and preserve the current drive and epoch.

This completes the available unconditional-refusal evidence here. The class-selected relationship remains explicitly outstanding until class selection exists.

### Acceptance 5 — comparable byte measurements

The round-one reviewer reproduced these historical results with prebuilt binaries (`project/reviews/T-2259/plan-1.answer.json:142`). They are cross-checks for the fresh baseline.

| Measurement | Historical | Expected after, to verify |
|---|---:|---:|
| Sedan `VehicleInfo` | 434 B | 535 B |
| Five twin axles, 32 parts, ten lamps, fixed sedan name | 1,651 B | 1,752 B |
| Default-preset snapshot with / without drawing | 2,655 / 2,561 B | Measure separately from the matched preset |
| Drawing difference | 94 B | Approximately 194 B before checksum effects |
| First key frame of the 400-tick test | 2,642 B | Approximately 2,742 B |
| Second key frame | Previously unreported | Measure both layouts |
| 400-tick replay | 12,175 B | Approximately 200 B growth plus encoding effects |

**Untouched capture.** From `driving-simulator/` inside the repository's Nix shell, run before any test edit and again on the final implementation.

```sh
mkdir -p local/worlds local/checks
cargo build --locked -p sim-server -p district-gen
cargo run --locked -q -p district-gen -- data/worlds/district.toml local/worlds/district.network
cargo test --locked -p sim-server --lib the_welcome_sends_what_the_vehicle_draws -- --nocapture
cargo test --locked -p sim-core --test drawn -- --nocapture
cargo test --locked -p sim-core --lib key_frames_come_exactly_every_interval_from_the_start -- --nocapture
cargo test --locked --release -p sim-server --test recording -- --ignored --nocapture
```

**Matched old-layout capture.** After the untouched capture, add an ignored measurement test `cab_layout_bytes` in `C/tests/drawn.rs`. Use existing helpers at `C/tests/common/mod.rs:11–12,54–66,83–103`. Changes under `tests/` preserve the build ID. Changes under `src/`, including inline tests, do change it.

Run this identical probe before changing production code or data and after the final implementation.

```sh
cargo test --locked -p sim-core --test drawn cab_layout_bytes -- --ignored --nocapture
```

The probe produces two independent comparisons.

1. **Drawing.** Reproduce the independence drive, seed 1, D with brake followed by the same 600 inputs. Measure drawn and plain snapshots at tick 601 using the identical shoulder-only preset on both layouts. Also measure saved cab and drawing fields independently. Retain the untouched default-preset figures separately.
2. **Replay.** Reproduce `C/src/replay.rs:448–480` with the unchanged default preset, free exercise, seed 3, D with brake, 49 identical inputs of `(0.4, 0.0, 0.2, false)`, then 400 recorded inputs. Obtain both actual snapshot lengths at ticks 50 and 350. Verify them against `state_at`, the truncated recording at tick 50 and the full recording's `held_bytes` less its 400 in-memory inputs. Measure the complete replay through tick 450.

Decode the test envelopes using the layouts at `C/src/snapshot.rs:83–94` and `C/src/replay.rs:34–49,207–217`. Check the FNV checksum and absence of trailing bytes. Report body length, encoded checksum length, remaining header and length-prefix bytes, and total for each snapshot and replay. Reconcile the replay difference with its two embedded frames.

Keep the old pins red until measured. Update `S/src/convert.rs:658` with verified sizes, retaining the 13-byte encoded name. Update `C/tests/drawn.rs:141` to pin the measured drawing payload difference and check the whole-snapshot difference with its actual variable-length overhead accounted for.

**Retained history.** Use `S/tests/recording.rs:92–159,162–243` for the quiet and busy district on both builds. Report minute ranges, hour-held bytes, hour-file bytes, first eviction tick, actual retained ticks and minutes after the subsequent 900 ticks, held and file bytes at that point, replay verification cost and post-eviction tick timings. Retain the small-budget and newest-interval tests at `S/src/host_tests.rs:253–277`.

### All 38 recorded drives

Use the [T-2151](http://127.0.0.1:4400/t/T-2151) helper at `project/reviews/T-2151/baseline/baseline.py:24–98`. I counted 38 top-level scenario files. The eight nested starting-position files are inputs to scenarios.

From the repository root, after the untouched rebuild, copy the helper to scratch because `derive` writes beside itself.

```sh
baseline=project/reviews/T-2151/baseline
scratch="$(mktemp -d)"
cp "$baseline/baseline.py" "$scratch/baseline.py"
python3 "$scratch/baseline.py" capture "$scratch/before"
python3 "$scratch/baseline.py" derive "$scratch/before"
```

After rebuilding the final code:

```sh
python3 "$scratch/baseline.py" capture "$scratch/after"
python3 "$scratch/baseline.py" compare "$scratch/after"
```

Require 38 successful `--check` runs each way and identical drive sets. Independently compare all 27 original rows of `drives.tsv` with the fresh baseline's first five columns and parsed final tick.

The helper omits `final_tick` from its comparison. `S/src/bin/sim-headless.rs:118–185` emits it on the final line. Enforce the stronger raw comparison:

```sh
python3 - "$scratch" <<'PY'
import pathlib, re, sys
root = pathlib.Path(sys.argv[1])
before, after = root / "before", root / "after"
names = {p.name for p in before.glob("*.csv")}
assert len(names) == 38 and names == {p.name for p in after.glob("*.csv")}
for name in sorted(names):
    a, b = [(d / name).read_bytes().splitlines() for d in (before, after)]
    assert a[:-1] == b[:-1], name
    final = [re.fullmatch(rb"# final_tick=(\d+) state_hash=([0-9a-f]{16})", x[-1])
             for x in (a, b)]
    assert all(final) and final[0][1] == final[1][1], name
    print(name, *(m[1].decode() + " " + m[2].decode() for m in final))
PY
```

This also compares selector, path, ordered fault fields, finish and stop signal exactly. Retain both state hashes as serialization evidence. Investigate every other difference.

### Workspace and game gates

From `driving-simulator/`:

```sh
cargo test --locked --workspace --no-fail-fast
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
```

Run the complete [headless matrix](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/checks.md) at lines 43–139 serially through `run.sh`. Include both drawing rates, camera epochs, wheels, replay and fault checks, generated contact and row recordings, settings and controls. Run both [screen checks](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/screen-checks.md) at lines 27–46, plus `picture_output` with `--case=files` and its negative launcher checks at lines 211–224 of the headless matrix page.

Use fresh run folders and matching replay inputs. Require exit zero, each scene's own OK marker and no unexpected script errors. The two negative launcher cases must fail as documented.

The existing vehicle-model scene runs with:

```sh
mkdir -p local/checks &&
run="$(mktemp -d "$PWD/local/checks/vehicle_model.XXXXXX")" &&
./run.sh --headless --log-file "$run/check.log" \
  res://tests/vehicle_model.tscn --quit-after 3000 -- --run-dir="$run" &&
grep '^VEHICLE MODEL OK' "$run/check.log"
```

**Route regression.** Capture an ordinary trace before editing. Regenerate the input manifest and recordings separately for the final build (`game/tests/route_display_queries.gd:1–8,124–197`). Run the test-support count, measure and sweep checks, followed by the ordinary trace and timing checks with `--baseline` pointing to the original `files/route-trace.txt`. The script compares every trace line at `:474–485`. Both bridge builds replace the same library (`run.sh:20–29`). Leave the ordinary build installed.

**Controls regression.** [T-2327's work log](http://127.0.0.1:4400/t/T-2327) reports five failures in seven runs at line 22. The current `game/tests/controls.gd:1043–1066` already waits for replay acceptance. Recheck that file after concurrent work. Run seven full controls samples before and after under matching conditions, retaining every result, seed, assertion, message and timeline evidence. Distinguish an independently reproduced timing failure from a new refusal or state mismatch. Do not weaken the assertion or discard failed runs.

### Window commands for the session

No new rendering feature requires window acceptance. For the supplementary camera and exterior regression, run on an unlocked display from `driving-simulator/`, before and after the change.

```sh
unset BRIDGE_FEATURES
mkdir -p local/checks
for size in 1280x720 960x540; do
  run="$(mktemp -d "$PWD/local/checks/picture_output.XXXXXX")" || exit 1
  echo "$run"
  ./run.sh --resolution "$size" --log-file "$run/check.log" \
    res://tests/picture_output.tscn --quit-after 30000 -- --run-dir="$run" || exit 1
  grep '^SCREENSHOTS OK' "$run/check.log" || exit 1
  grep '^PICTURE OUTPUT OK' "$run/check.log" || exit 1
done
```

Check equal verified-picture counts and inspect `view-driver`, `vehicle-three-axle-side` and `vehicle-three-axle-rear` against the earlier pictures (`game/tests/picture_output.gd:24–66`). Record whether the window run and visual comparison were completed.

## 6. Documentation

The following counts were remeasured using `pageSize(splitFrontmatter(raw).content)` from `project-tracker/packages/core/src/docshape.ts:39,832–849` and `markdown.ts:14–20`.

The limit is **20,000 characters per page**. Replace obsolete statements and link to details. The system model has 70 characters spare. The checks page has 106 and changed during this planning run.

| Page under `docs/driving-simulator/` | Characters | Change | SHA-256 prefix |
|---|---:|---|---|
| [system-model.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/system-model.md) | 19,930 | `111–129` Replace rule 5's missing-implementation note with enforcing tests. | `d423c6f88957012a` |
| [modules.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/modules.md) | 14,847 | `164–210` Update placement, clearance and bridge contracts. | `8d592ecc52860844` |
| [sim-vehicles/README.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-vehicles/README.md) | 19,194 | `220–237` Welcome, access and host refusal. | `371fc4885edd4671` |
| [sim-vehicles/description.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-vehicles/description.md) | 16,132 | `47–70,117–170,186–203,226–237` Schema, placement, validation, fixtures, exact equality, costs and evidence. | `1a22e3949737c58c` |
| [sim-core/README.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/README.md) | 19,292 | `82–93,156,189–192` Snapshot version, history and compatibility. | `5c22d85f56ac9457` |
| [sim-core/messages.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/messages.md) | 9,200 | `44–50,65–70` Protocol version and welcome fields. | `dadda6cad92e3156` |
| [sim-core/recording.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/recording.md) | 9,451 | `46–59,83–128` Fresh key-frame, history and loading measurements. | `e8bdf90192d77041` |
| [sim-game/README.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/README.md) | 19,460 | `136,185–187` Bridge module and model reuse. | `8dd5e8027c0a399c` |
| [sim-game/drive.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/drive.md) | 19,431 | `52–78` Getters, failed starts and lifetime. | `4b462f5fd605942f` |
| [sim-game/checks.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/checks.md) | 19,894 | `106` Rewrite the existing vehicle-model row within budget. | `9c6acd87511de85b` |
| [sim-game/screen-checks.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/screen-checks.md) | 8,240 | Regression reference only. | `bda2a82d0f1bb37d` |

Fill the task's empty spec links with the cabin, welcome, recording compatibility, performance, authorization and boundaries sections. Record implementation paths and named tests. Touch each changed technical page with `project-tracker/track docs touch T-2259 tech <path>`. Public documentation remains unnecessary.

Remeasure after concurrent edits and after documentation touches. Preserve generated blocks and the approved specification.

```sh
(cd project-tracker && node --import tsx scripts/docs-lint.ts)
project-tracker/track check
```

## 7. Review, risks and outstanding questions

### Implementation review and handoff

Follow the [review procedure](http://127.0.0.1:4400/docs/page?file=docs/tooling/reviews.md) at lines 37–55, 102–126 and 128–153 and the [working loop](http://127.0.0.1:4400/docs/page?file=docs/tooling/workflow.md) at lines 189–216.

1. Codex builds the reviewed plan and attaches the red/green evidence, byte breakdown, provenance, independent driving comparisons, raw drive results, regression logs and omissions.
2. Run the separate scoped tracker implementation review through `/track-external-review T-2259`. Include the implementation, tests, spec sections, documentation changes and earlier findings. Check the complete scoped diff against the pre-edit checkout, including any truncated files and concurrent changes.
3. Rank and test each finding. Name its class under system rule 25 (`system-model.md:273–277`). At the second case of a class, add the general rule and a seeded walk. Fix confirmed required findings and obtain another round. Record each round, disposition and remaining follow-up in the tracker, respecting the five-round limit.
4. Tick only evidenced acceptance items. Record the three-part handoff with the changed boundaries, verification and skipped work. Set `status=review` and rerun `track check`.
5. Claude independently reviews the result and records the delegated verdict. The builder does not approve their own handoff.

### Remaining risks

- **Effective groups.** The class-only matrix can prove unconditional refusal now. Different actual groups within the same preset require the subsequent class-selection implementation. The explicit work-log follow-up preserves that obligation.
- **Geometry policy.** The spec supplies positive sizes, maximum width, valid direction, a nondegenerate rectangle and strict eye-side checks. It supplies no numerical maximum height, distance from the vehicle or minimum angle away from vertical. Apply the specified constraints. A further limit, including a specific centre-mirror protrusion policy, needs a reviewed decision.
- **Recording equivalence.** Exact ordered equality intentionally invalidates reordered records and rescaled normals. Semantic equivalence would require an amendment to the comparison policy.
- **Concurrent work.** Versions, controls behaviour, binaries and documentation headroom can change before implementation. Refresh the evidence after the exclusive window. Preserve unrelated work and report unresolved baseline failures separately.

No additional decision is needed for the specified implementation.

## 8. Remaining SHA-256 prefixes

The documentation prefixes are in section 6. The following identify the remaining cited repository files at the final read. The proposed bridge `cab.rs` does not yet exist.

```text
c6c485c020233ca0  AGENTS.md
bf392a0dfb16c348  PROJECT_MANAGEMENT.md
e4c9d4ad6936a351  docs/tooling/workflow.md
9c6c4287d918630a  docs/tooling/reviews.md
86b746a3ae01d63e  project-tracker/track
ae2a7ef612c02c3c  project-tracker/bin/plan-review
365b916ef01e2515  project-tracker/scripts/docs-lint.ts
45d360bf3a92faf1  project-tracker/packages/core/src/docshape.ts
effe6500b453080b  project-tracker/packages/core/src/markdown.ts

53b3d5727a968047  project/areas.yaml
186ec015bb236a4a  project/tasks/T-2259.md
51ec67402f878bf2  project/work/T-2259.md
a816a33a17a2c4a8  project/tasks/T-2258.md
d8940ede393c35b4  project/tasks/T-2209.md
0310c48863d6028a  project/tasks/T-2222.md
9ce3e9f414aa1c63  project/work/T-2222.md
5fef3b0cf4199524  project/tasks/T-2260.md
6785c5d715107576  project/tasks/T-2261.md
a5e00e61f0482aa8  project/tasks/T-2326.md
7a8726ba8f0fdaa4  project/tasks/T-2327.md
3b809d7aa391b09d  project/work/T-2327.md
def2b074a4d55152  project/tasks/T-2205.md
9fec1b80d8ba242e  project/tasks/T-2236.md
03d2967b733d28b2  project/tasks/T-2280.md
79a6bd347fe9f512  project/tasks/T-2151.md
3a351e70029039ac  project/decisions/D-0098.md
0b7f75271ac8ab4c  project/decisions/D-0160.md
3ec049be716051d7  project/decisions/D-0185.md
6c4f89ddab87a4a6  project/decisions/D-0187.md
936fffe45fe950d5  project/decisions/D-0190.md
da32bde5a9bd6143  project/specs/SPEC-sim-vehicles.md

5acc21dfc3575374  .git/claude-handover-2026-12-06/sim-extra/T-2259/plan-1.md
5acc21dfc3575374  project/reviews/T-2259/plan-1.md
cabd50887585f9b8  project/reviews/T-2259/plan-1.answer.json
9b7a1df7a0f3e112  project/reviews/T-2326/plan-4.md
d45133b703adc734  project/reviews/T-2151/baseline/baseline.py
c5a25e1503bb6f36  project/reviews/T-2151/baseline/drives.tsv
```

Under `driving-simulator/`, using the crate abbreviations from section 2:

```text
e6bd34d71d859b97  Cargo.toml
bc21b063514c81a4  run.sh
fde14d2699d58694  data/vehicles/sedan.toml
b54f5f484d4decaa  data/rules/presets/default.toml
f21c40f285bdd16b  data/scenarios/manual-move-off.toml
b2143cf3cb958361  data/worlds/district.toml
0c480125980c66b9  data/exercises/free.toml

9712426fc0e0465d  C/build.rs
96700614ff23ff92  C/src/vehicle/params.rs
4ca326dc0e29700f  C/src/vehicle/mod.rs
abd3f4063a3f8728  C/src/vehicle/params_tests.rs
05ee9e4c31b0b1de  C/src/lib.rs
0725d339580fe3bc  C/src/drawn.rs
4bd99cd34c12a248  C/src/input.rs
f07ccd0cb688810f  C/src/fmath.rs
c980b3440793fa3f  C/src/rules.rs
b230bcb72349bcbf  C/src/snapshot.rs
8803f3c8afe3674d  C/src/replay.rs
3b3e8effd0ef3863  C/tests/drawn.rs
3842ab3c36ea13ff  C/tests/common/mod.rs
6efe2062126b156f  C/tests/drawn_alone.rs
cdc6a538a12ab037  C/tests/data_provenance.rs
0e053a42c3fcb7c9  C/tests/vehicles/manual.toml
2cb705692cf0ab2e  C/tests/vehicles/three-axle.toml

bf8612a000e4ccfd  P/src/codec.rs
b0b9d7ef3d7d45e3  P/src/lib.rs
7dd408dd16e1a973  S/src/checkpoint.rs
9d4a65bffa36f3ad  S/src/convert.rs
34eeb3df43e9cb5b  S/src/host.rs
ffbe08955a42d628  S/src/host_tests.rs
bfef682dd824b23e  S/src/bin/sim-headless.rs
48a322763244161c  S/tests/replay.rs
bfe87a6e3e4f1954  S/tests/axles.rs
007edf6c7a6e69b7  S/tests/recording.rs
30885a8b903979d5  B/src/lib.rs

18aae61638412f6f  game/main.gd
f557b5a8cf93a454  game/tests/vehicle_model.tscn
555333d02b2c39cf  game/tests/vehicle_model.gd
68efed5eba0036e2  game/tests/picture_output.tscn
5a62a373fef7d423  game/tests/picture_output.gd
d19ff4f0c8d26d51  game/tests/route_display_queries.gd
dfd37d2c3083fef1  game/tests/controls.gd
```

Planning was read-only. No files were written, builds or reviews invoked, or network access used.