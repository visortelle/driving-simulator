# T-2259 plan 1

## 1. Still needed

All five acceptance items of [T-2259](http://127.0.0.1:4400/t/T-2259) remain open (`project/tasks/T-2259.md:57–71`). Its [work log](http://127.0.0.1:4400/t/T-2259) records the source and claim only (`project/work/T-2259.md:5–9`). There is no earlier plan round.

- [T-2258](http://127.0.0.1:4400/t/T-2258) settled the cabin contract and class refusal. [T-2209](http://127.0.0.1:4400/t/T-2209) delivered the driven vehicle's exterior, lamps, eye and drawing comparison. Both are done. [D-0190](http://127.0.0.1:4400/decisions#D-0190) leaves trailer drawing, the variant key and steering wheel turns to other work.
- The class already exists in saved vehicle parameters. The cab holds only `eye_m`. The welcome omits class and mirrors, and the host compares that incomplete description.
- [D-0187](http://127.0.0.1:4400/decisions#D-0187) settles the question still worded as a prerequisite in the spec. Rule 5 includes the decision and explicitly marks its implementation missing.

The binding sections of [SPEC-sim-vehicles](http://127.0.0.1:4400/specs/SPEC-sim-vehicles) are lines 189–221, 238–271, 347–366, 434–463, 889–935, 995–1006, 1100–1113 and 1141–1170.

**Build gate.** This is KEY under [D-0160](http://127.0.0.1:4400/decisions#D-0160). Follow tonight's explicit delegation. A separate Codex run reviews this plan with `project-tracker/bin/plan-review T-2259 --plan <file>`. Record a build verdict before editing. Codex builds and Claude reviews the result. No commit or push.

Coordinate with [T-2327](http://127.0.0.1:4400/t/T-2327) and honour [T-2326](http://127.0.0.1:4400/t/T-2326)'s exclusive simulator window. Recheck the hashes, versions and overlapping changes before building. Preserve the completed [T-2236](http://127.0.0.1:4400/t/T-2236) and [T-2280](http://127.0.0.1:4400/t/T-2280) work.

## 2. Design and boundaries

Paths below are relative to `driving-simulator/`. `C`, `P`, `S` and `B` abbreviate `crates/sim-core`, `crates/sim-protocol`, `crates/sim-server` and `crates/godot-bridge`.

### One checked inventory

`C/src/vehicle/params.rs:24–85,194–200,291–355,379–412,545–598` owns the change.

- Give `Cab` a default-empty `mirror: Vec<Mirror>`. Each `Mirror` has exactly `look: Look`, `centre_m: [f32; 3]`, `normal: [f32; 3]`, `width_m: f32` and `height_m: f32`. Keep `deny_unknown_fields` on both tables, including rejection of `mirrors`, supplementary angles and missing fields.
- Reuse the six-value `Look` from `C/src/input.rs:45–72`. Only the three mirror values are legal entries, once each. Keep file order. A cab without entries and an absent cab both supply zero mirrors. Preserve the existing all-three-tables-or-none rule and fallback.
- Expose the checked records, their placed iterator and `VehicleClass` through the existing vehicle and crate exports (`C/src/vehicle/mod.rs:11–20`, `C/src/lib.rs:33–54`). Available mirror looks come directly from the records. Shoulders remain available independently. Store no derived inventory.
- Keep checks on the existing `check_unit` path, reached by parsing, `Sim::new_on` and restored `State::check` (`C/src/lib.rs:149–155,260–264,319–348`). Validate before accepting a simulation or constructing game objects.

**Validation order.** Check the count before deriving geometry. Walk entries in order, naming the one-based entry, field, component where applicable and offending value. Check the look and duplication, finite centre, finite nonzero and nonvertical normal, positive finite sizes, width at most the body's width, rectangle and reflecting side. Exercise multiple simultaneous errors to pin the first refusal. Preserve TOML's source location for structural errors.

For each rectangle, use the normal's direction. Form its horizontal axis from `(nz, 0, −nx)` and its upright axis from the normal crossed with that axis. Use normalized axes locally for the four corners. Require finite representable corners, noncollapsed edges and nonzero area at the precision sent to the game. Require `(eye − centre) · normal > 0`. Run the geometric checks in both frames, including after placement rounding. Widen operands to `f64` before products and differences, use fixed-order arithmetic and IEEE square root (`C/src/fmath.rs:1–5`). Preserve the supplied normal in storage and transmission.

Keep the existing eye-in-outline and opaque-part checks. Side mirrors may protrude. Seat travel is zero at this stage.

### One placement

`C/src/drawn.rs:187–205,330–355,376–428,439–468` already places the eye. Extract that expression into a plain-number `pub(crate)` point function used by the eye and by the vehicle's placed-mirror iterator.

```text
[x, y, z] → [x, y − centre_of_mass_height_m, origin + z]
```

Use `VehicleParams::origin()` unchanged (`C/src/vehicle/params.rs:490–528`). Translate centres exactly once. Keep directions and dimensions unchanged. The iterator yields transient placed records from the original cab. No second stored list and no `Look` dependency in the drawing leaf. Keep `C/tests/drawn_alone.rs:34–60,83–103` intact.

### Files and provenance

| File | Change |
|---|---|
| `data/vehicles/sedan.toml:5–29,110–132` | Add the three exact mirror records from spec lines 347–366. Keep the existing eye, exterior and lamps. |
| `C/tests/vehicles/manual.toml:6–14,67–107` | Copy the sedan's drawing, lamps and cab. Preserve the manual drivetrain, controls and name. |
| `C/tests/vehicles/three-axle.toml:9–22,114–142,151–181` | Add the two side records from spec lines 434–446. Keep its eye and both variants. |

Amend each first comment with the project-created geometry's source, licence, date 2026-12-13 and grade D. Preserve the previous numbers' dates and grades. Leave `data/scenarios/manual-move-off.toml:16–25` and every recorded input untouched.

### Welcome and bridge

- `P/src/lib.rs:102–112,232–247,284–300,359–397` gains a plain four-value `VehicleClass`, `VehicleInfo.class` and `VehicleInfo.cab: CabInfo`. `CabInfo` holds `mirrors: Vec<MirrorInfo>`. Each record carries the existing wire `Look`, placed centre, normal, width and height in metres where applicable. Keep the single existing `VehicleInfo.eye`. Leave traffic's `VehicleKind`, `StateUpdate` and inputs unchanged.
- `S/src/convert.rs:37–45,75–84,136–169,325–370` maps all four classes exhaustively and draws mirror looks from the existing look conversion. `vehicle_info` converts the checked placed records. Both the welcome and compatibility comparison continue using this function.
- Add **new** `B/src/cab.rs` for conversion from the welcome to Godot values. Register thin getters in `B/src/lib.rs:10–11,79–80,442–515`. `vehicle_class()` returns the snake-case class. `vehicle_mirrors()` returns fresh dictionaries containing `look`, `center`, `normal`, `width`, `height`, using the existing wire numbering 2, 3, 4 and `Vector3` conversion (`:31–47,399–405,1304–1306`). Empty results when stopped. Keep `driver_eye()` unchanged. The welcome's existing lifetime covers exercise changes and failed starts (`:113–124,1064–1085`).
- In `game/main.gd:301–320`, append the placed mirrors to the drawing comparison at exercise start. A changed mirror arrangement replaces the model through the existing camera-transfer and freeing path. Changing just the name or class with identical geometry keeps the model. No mirror meshes, views, interior, controls or per-frame getters.

### Recording compatibility

`S/src/host.rs:186–246,324–397` already constructs and checks a candidate before replacing the drive. Preserve that order.

Compare the complete converted `VehicleInfo` with names blanked. Compute class and mirror differences explicitly. Compare the remaining drawing with class equalized, retaining mirrors in that comparison. Report every applicable cause, including **“class”**, **“mirrors”** and **“other dimensions”** whenever drawing geometry differs. Class alone is sufficient for refusal. Preserve all exercise, full-preset, world, build and replay-integrity checks.

Keep standalone snapshot restoration's current contract of validating its own complete configuration. The cross-setup class refusal belongs to the host. A compatible change of engine power or name remains restorable.

| Layout | Current → proposed | Source |
|---|---|---|
| Protocol | 13 → 14 | `P/src/codec.rs:8–19,46–63` |
| Snapshot | 11 → 12 | `C/src/snapshot.rs:9–19,97–141` |
| Default preset | 6 unchanged | `data/rules/presets/default.toml:21,36–43` |
| Replay | 6 unchanged | `C/src/replay.rs:24–32` |
| Checkpoint | 3 unchanged | `S/src/checkpoint.rs:11–25` |

Take the next free versions if concurrent work has moved them. Update format histories, protocol test literals and the hard-coded diagnostic at `P/src/lib.rs:702–755,876–897`. Refuse incompatible files without migration. Explicit protocol versioning matters because `C/build.rs:37–65` excludes the protocol and vehicle data from the simulation build ID.

### [D-0098](http://127.0.0.1:4400/decisions#D-0098) and subsequent work

The vehicle owns schema, validation and availability. The drawing leaf consumes plain coordinates. The protocol owns the independent wire types. The server owns conversion and compatibility. The bridge exposes the server's answer read-only. The game owns model lifetime.

A replacement must reproduce the checked records, positions, diagnostics, welcome values and transactional refusals through those interfaces. The affected data are three vehicle descriptions and serialized cab bytes. There is no saved-data migration. The blast radius covers vehicle loading, the welcome and its consumers, saved drives, recorder capacity and drawing reuse.

| Subsequent task | Gets here | Remains there |
|---|---|---|
| [T-2222](http://127.0.0.1:4400/t/T-2222) | Class, checked mirror records and available looks | Six class-specific manoeuvre tables, whole-table fallback, filtering, impossible-group refusal at setup and restore, shared judging on ground and streets, preset and snapshot versions, absent-mirror credit tests. |
| [T-2260](http://127.0.0.1:4400/t/T-2260) | Shared placement, `Cab`, `CabInfo`, bridge conversion, comparison and test cases | Seat limits and combined extremes, interior parts, panel, wheel, obstruction checks, radians conversion, additional layout versions and measurements. |
| [T-2261](http://127.0.0.1:4400/t/T-2261) | Class and mirror welcome, stable setup guarantee | Send the simulation's effective groups once after class rules exist, version the welcome again, expose groups and explain them in localized fault rows with pictures. |

[ D-0185](http://127.0.0.1:4400/decisions#D-0185) keeps credit with explicit checks. This task changes neither the applied logical look nor its recording.

## 3. Performance and security

At most three records and twelve corners are checked per description. Placement and conversion cost linear time in that bounded count at setup, welcome and compatibility checks. Keep the tick, physics, judging, input encoding and state messages free of cabin work. No rendering cost is introduced.

Each mirror's postcard payload should be 33 bytes, comprising eight `f32` values and a one-byte look. With the class and list length, the sedan welcome should grow by 101 bytes. Its saved cab should grow by 100 bytes, the truck's by 67. Twelve additional sedan key frames per simulated minute should add roughly 1,200 bytes. Measure the actual headers, checksums and retained intervals.

Keep the 32 MiB recorder policy, including its newest-interval exception (`S/src/host.rs:28–33`, `C/src/replay.rs:146–150,396–435`). Replay verification still costs a run of the recording (`:296–330`). The largest-description measurement fixes the sedan's name length. It is not a bound on arbitrary strings.

One local player and the existing process or loopback connection retain their current authority. No new file references, assets, scripts, personal data or raw head movements cross the boundary. Reject oversized inventories before deriving or allocating their geometry. Avoid reserving memory from an unchecked declared count. Preserve existing file, frame, checksum and state checks. A checksum alone cannot establish that geometry is valid.

## 4. Tests and measurements

Capture the untouched baseline before **any** implementation or test edit. For each item, run its new assertions red first and retain the actual failure, then run them green.

### Acceptance 1 — parser and boundaries

Extend `C/src/vehicle/params_tests.rs:64–68,129–149,420–425,556–690,791–896`.

- Start with a valid mirror declaration rejected by today's parser. Exercise zero through three records, all look permutations, a fourth record, duplicate and unknown looks, `ahead`, both shoulders, `mirrors`, missing and extra fields and malformed triples.
- Seed a deterministic boundary walk with `2259`. Vary every numeric component, zeros, adjacent representable values, signed values, NaN, infinities, extreme scales, vertical and nearly vertical normals, positive normal rescaling, widths at and above body width, collapsed and overflowing corners, and an eye on either side of or exactly on the plane. Print seed, case and values on failure.
- Include cases valid in the file frame that fail only after translation. Assert field and value, including multi-error ordering, through parsing, direct configuration and checksummed damaged snapshots.
- Remove nested `[[cab.mirror]]` tables when constructing the existing missing-cab fixtures. Preserve the specific exterior overflow diagnostics at `:674–689,866–876`.
- Assert the three fixture inventories and fallback. Extend `C/tests/data_provenance.rs:9–53` to cover both test vehicles explicitly and check the new provenance.

### Acceptance 2 — placement and independence

Add `the_cab_is_placed_in_the_same_frame_as_the_eye` and `variants_keep_the_same_cab` using `C/tests/drawn.rs:12–55,107–158` and the variant helpers in `C/src/vehicle/params_tests.rs:100–127,898–938`.

Use independently calculated expectations within the existing `1e-5` m tolerance.

| Vehicle | Eye | Mirror centres |
|---|---|---|
| Sedan and manual | `[-.37,.62,.55]` | `[±1.01,.51,-.22]`, `[0,.77,-.28]` |
| Three-axle | `[-.55,1.30,-3.17]` | `[±1.34,1.18,-3.64]` |

Compare every original normal, look and size exactly. Check unchanged raw and placed cab values across steering and drivetrain variants, including both truck variants. Assert the manual's sedan drawing and manual transmission.

Extend the 600-tick drawing-independence test to compare vehicle, controls, events, faults and attempt including finish and stop signal (`C/src/lib.rs:493–523`). Use the same satisfiable shoulder-only test preset on both sides here and in the two no-drawing host cases specified at spec lines 459–463, including their stronger-engine controls. Leave the shipped preset untouched.

### Acceptance 3 — end to end

Extend `the_welcome_sends_what_the_vehicle_draws` (`S/src/convert.rs:566–658`), the real hello exchange (`S/tests/axles.rs:51–103`) and `game/tests/vehicle_model.tscn:3–6` through `game/tests/vehicle_model.gd:52–81,151–218,259–317`.

- Exercise all four classes and zero, one, two and three mirrors. Compare independent expected values against `VehicleInfo`, the encoded and decoded host welcome, and every bridge field. Preserve the existing eye and camera assertions.
- Run two lockstep hosts differing only in static information. Compare encoded state payloads for identical inputs, including each logical look. Check the state layout remains unchanged.
- Start successive real vehicles, edit returned dictionaries and reread, stop and restart. Verify no stale or mutable shared data. Change the actual vehicle name, class alone and mirror geometry separately. Assert model reuse or replacement, transferred camera and unchanged exterior node counts.
- Exercise the no-cab bridge case directly with the test preset through `SimBridge.start`, avoiding a dependency on the ordinary preset's future refusal.

### Acceptance 4 — restoration and refusal

Start with a same-drawing class-only case using the current TOML parser. Today's host accepts it, providing a behavioural red test.

Extend `S/tests/replay.rs:67–93,271–357` and `S/tests/axles.rs:16–49,105–192`. For each case offer both a real checkpoint and a replay.

- Cover all unequal ordered class pairs on an otherwise identical three-mirror body. Include `van` versus `truck` and `car` versus `van` explicitly for the equal and different check requirements in spec lines 802–824. Also exercise the two-side truck with another heavy class.
- Exercise mirror-only changes to each field with valid geometry, removal, reassignment, and combined class, mirror and exterior changes. Preserve existing wheel, lamp, eye, part and no-drawing cases.
- Require one `Declined`, the correct change and reason, unchanged nonzero epoch, simulation snapshot, checkpoint and replay bytes. Continue with the next input against an untouched twin to catch lost pending controls or recording state.
- Keep positive cases for identical setup, renamed vehicle and stronger engine. Confirm the recorded engine is actually restored. Retain the exercise, preset, world and build refusals.
- Cover raw and placed cab round trips, edited snapshots with recomputed checksums, old snapshot versions inside both containers, protocol 13 refusal at codec and hello, and a damaged later replay key frame. Keep `Sim::restore` atomic (`C/src/lib.rs:535–540`).

**Evidence limitation.** `C/src/rules.rs:130–138,161–172` currently has one observation table. Both class-only pairs therefore have identical effective checks at runtime today. Test the unconditional class refusal under each of two real test presets with different observation requirements, keeping the preset identical within each class-only comparison. Also verify the class diagnosis when both class and preset differ. Have [T-2222](http://127.0.0.1:4400/t/T-2222) rerun the class-only pairs with assertions on actual selected groups. Claiming different runtime groups within a single preset before that task would be false.

### Acceptance 5 — bytes and regressions

Three read-only prebuilt tests passed on this arm64 Mac on 2026-12-13. Their results are cross-checks for the fresh baseline.

| Measurement | Prebuilt result | Expected after, to verify |
|---|---:|---:|
| Sedan `VehicleInfo` | 434 B | 535 B |
| Five twin axles, 32 parts, ten lamps, sedan name | 1,651 B | 1,752 B |
| Sedan snapshot with / without drawing | 2,655 / 2,561 B | About 100 B added to the first |
| Snapshot difference | 94 B | About 194 B |
| First key frame of the 400-tick test | 2,642 B | About 2,742 B |
| 400-tick replay | 12,175 B | About 200 B growth |

Rebuild and run these commands **before and after**, from `driving-simulator/` in the repository's Nix shell.

```sh
cargo build --locked -p sim-server -p district-gen
cargo run --locked -q -p district-gen -- data/worlds/district.toml local/worlds/district.network
cargo test --locked -p sim-server --lib the_welcome_sends_what_the_vehicle_draws -- --nocapture
cargo test --locked -p sim-core --test drawn -- --nocapture
cargo test --locked -p sim-core --lib key_frames_come_exactly_every_interval_from_the_start -- --nocapture
cargo test --locked --release -p sim-server --test recording -- --ignored --nocapture
```

Keep the old pins red until measured. Update `S/src/convert.rs:658` and `C/tests/drawn.rs:141` with verified results, distinguishing the cab payload from variable-length checksum overhead. Report both key frames, the 400-tick file, quiet and busy district bytes per minute and hour, first eviction tick, retained ticks/minutes, held and file bytes, and replay-check cost. Use `C/src/replay.rs:487–498`, `S/tests/recording.rs:162–243` and retain `S/src/host_tests.rs:253–277`. Record build ID, compiler, machine, date and commands.

**All 38 drives.** Use the [T-2151](http://127.0.0.1:4400/t/T-2151) baseline helper (`project/reviews/T-2151/baseline/baseline.py:24–98`) from the repository root. Copy it to scratch because `derive` writes beside itself.

```sh
baseline=project/reviews/T-2151/baseline
scratch="$(mktemp -d)"
cp "$baseline/baseline.py" "$scratch/baseline.py"
python3 "$scratch/baseline.py" capture "$scratch/before"
python3 "$scratch/baseline.py" derive "$scratch/before"
```

After rebuilding the changed code:

```sh
python3 "$scratch/baseline.py" capture "$scratch/after"
python3 "$scratch/baseline.py" compare "$scratch/after"
```

Require 38 successful `--check` runs each way and identical drive sets. Independently match the original 27 rows of `drives.tsv` against the fresh table's first five columns. Require equal final ticks, paths, ordered fault fields, finishes and stop signals. Retain changed state hashes as evidence of the serialization change. Attach the comparison and investigate every other difference.

**Workspace gates.**

```sh
cargo test --locked --workspace --no-fail-fast
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
```

**Game gates.** Run the complete [headless matrix](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/checks.md) at lines 43–139 serially through `run.sh`. Include both drawing rates, the new vehicle model cases, camera epochs, wheels, replay and fault checks, generated contact and row recordings, settings and controls. Run both [screen checks](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/screen-checks.md) at lines 27–46 and `picture_output` with `--case=files`.

Capture the ordinary route trace before editing. Regenerate matching replay inputs after rebuilding. Run the test-support and ordinary route checks (`game/tests/route_display_queries.gd:1–8,124–158`), comparing the final ordinary run to that trace. Leave the ordinary bridge installed. Require unique run folders, exit zero, each scene's own OK line and no script errors.

The new scene's exact command is:

```sh
mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/vehicle_model.XXXXXX")" &&
./run.sh --headless --log-file "$run/check.log" res://tests/vehicle_model.tscn --quit-after 3000 -- --run-dir="$run" &&
grep '^VEHICLE MODEL OK' "$run/check.log"
```

No new visual feature requires window acceptance. For the session's supplementary camera and exterior regression, run from `driving-simulator/`:

```sh
for size in 1280x720 960x540; do
  run="$(mktemp -d "$PWD/local/checks/picture_output.XXXXXX")" || exit 1
  ./run.sh --resolution "$size" --log-file "$run/check.log" \
    res://tests/picture_output.tscn --quit-after 30000 -- --run-dir="$run" || exit 1
  grep '^PICTURE OUTPUT OK' "$run/check.log" || exit 1
done
```

Inspect the driver's view and both truck pictures against the previous drawing. Record separately whether the window run was performed.

## 5. Documentation

These are current tracker character counts, measured with `pageSize` on the body after frontmatter removal (`project-tracker/packages/core/src/docshape.ts:39,832–849`). Keep every page within **20,000 characters**. Replace obsolete statements and link to details.

| Page under `docs/driving-simulator/` | Characters | Change | SHA-256 prefix |
|---|---:|---|---|
| [system-model.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/system-model.md) | 19,930 | `111–129` Replace the rule 5 gap with the enforcing tests. Only 70 characters spare. | `d423c6f88957012a` |
| [modules.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/modules.md) | 14,847 | `164–210` Update placement and bridge contracts. | `8d592ecc52860844` |
| [sim-vehicles/README.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-vehicles/README.md) | 19,194 | `220–237` Welcome, access and host refusal. | `371fc4885edd4671` |
| [sim-vehicles/description.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-vehicles/description.md) | 16,132 | `47–70,117–170,186–203,226–237` Schema, placement, validation, fixtures, costs and evidence. | `1a22e3949737c58c` |
| [sim-core/README.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/README.md) | 19,292 | `89–93,156,189–192` Snapshot version, history and compatibility. | `5c22d85f56ac9457` |
| [sim-core/messages.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/messages.md) | 9,200 | `44–50,65–70` Protocol version and welcome fields. | `dadda6cad92e3156` |
| [sim-core/recording.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/recording.md) | 9,451 | `46–59,84–128` Fresh key-frame and history measurements. | `e8bdf90192d77041` |
| [sim-game/README.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/README.md) | 19,460 | `185–187` Model reuse. | `8dd5e8027c0a399c` |
| [sim-game/drive.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/drive.md) | 19,431 | `52–78` Bridge getters and lifetime. | `4b462f5fd605942f` |
| [sim-game/checks.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/checks.md) | 19,442 | `106` Extended vehicle-model evidence. | `f20a410ea2dd9ab6` |
| [sim-game/screen-checks.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/screen-checks.md) | 8,240 | Regression reference only. | `bda2a82d0f1bb37d` |

Fill the task's empty spec links with the cabin, welcome, recording compatibility, performance, authorization and boundaries sections. Record implementation paths and named tests. Touch each changed technical page with `project-tracker/track docs touch T-2259 tech <path>`. Public documentation remains unnecessary.

```sh
(cd project-tracker && node --import tsx scripts/docs-lint.ts)
project-tracker/track check --no-git
```

Recheck sizes after concurrent edits. Leave generated blocks and the approved spec alone. Tick only evidenced items and hand off changes, boundaries, verification, measurements and omissions for review.

## 6. Risks and open questions

1. **Different effective checks.** The sequencing limitation in acceptance 4 needs explicit acknowledgement in plan review. Bringing class selection forward would change the assigned scope.
2. **Implausible geometry.** The spec defines positive sizes, maximum width, valid direction, a nondegenerate rectangle and strict eye-side checks. It gives no numerical maximum height or distance from the vehicle, nor a minimum angle from vertical. Apply the stated constraints. Additional limits need a reviewed decision, including what protrusion is allowed for the centre mirror.
3. **Equality.** Preserve exact ordered record equality under the existing whole-description comparison. A reordered declaration or a rescaled normal would therefore invalidate a recording despite potentially identical optical geometry. Review this consequence explicitly if semantic equivalence is wanted.
4. **Concurrent work and measurement drift.** Refresh the baseline after the exclusive window. Recheck version availability, script interfaces and documentation headroom. Never substitute an old binary's measurements for the build's evidence.

## 7. Remaining SHA-256 prefixes

The documentation prefixes are in section 5. These identify the other repository files read for this plan. The proposed bridge `cab.rs` does not yet exist.

```text
c6c485c020233ca0  AGENTS.md
b2ee58abd645e92d  .claude/skills/track-work/SKILL.md
86b746a3ae01d63e  project-tracker/track
ae2a7ef612c02c3c  project-tracker/bin/plan-review
365b916ef01e2515  project-tracker/scripts/docs-lint.ts
45d360bf3a92faf1  project-tracker/packages/core/src/docshape.ts
effe6500b453080b  project-tracker/packages/core/src/markdown.ts

186ec015bb236a4a  project/tasks/T-2259.md
51ec67402f878bf2  project/work/T-2259.md
a816a33a17a2c4a8  project/tasks/T-2258.md
d8940ede393c35b4  project/tasks/T-2209.md
0310c48863d6028a  project/tasks/T-2222.md
5fef3b0cf4199524  project/tasks/T-2260.md
6785c5d715107576  project/tasks/T-2261.md
a5e00e61f0482aa8  project/tasks/T-2326.md
f1c609e0f98e0a98  project/tasks/T-2327.md
9fec1b80d8ba242e  project/tasks/T-2236.md
03d2967b733d28b2  project/tasks/T-2280.md
3a351e70029039ac  project/decisions/D-0098.md
0b7f75271ac8ab4c  project/decisions/D-0160.md
3ec049be716051d7  project/decisions/D-0185.md
6c4f89ddab87a4a6  project/decisions/D-0187.md
936fffe45fe950d5  project/decisions/D-0190.md
da32bde5a9bd6143  project/specs/SPEC-sim-vehicles.md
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
```

Planning was read-only. No checkout changes, builds, review invocation or network access were made.