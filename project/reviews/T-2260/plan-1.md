# T-2260 plan 1

## 1. Still needed

**Partly delivered by earlier work. The interior and seat limits remain necessary.**

[T-2260](http://127.0.0.1:4400/t/T-2260) has four unchecked acceptance items (`project/tasks/T-2260.md:62–65`). Its work log records the original cabin plan and the claim, with no earlier plan round (`project/work/T-2260.md:5–9`).

- [T-2259](http://127.0.0.1:4400/t/T-2259) delivered the eye, checked mirrors, shared placement, class and mirror compatibility, bridge accessors and drawing replacement. Keep those changes (`project/work/T-2259.md:17–25`).
- [T-2205](http://127.0.0.1:4400/t/T-2205) has since been built and approved. It added the starter, protocol 15, snapshot 13 and four recorded drives (`project/work/T-2205.md:29–37`).
- [T-2222](http://127.0.0.1:4400/t/T-2222) has also been approved. The current snapshot is **14**, the default preset **7** and the recorded suite **42 drives** (`project/work/T-2222.md:20–28`).

The current `Cab` still contains only `eye_m` and `mirror`. `CabInfo` contains only mirrors. Neither admits or sends the interior.

The binding amendment is [T-2258](http://127.0.0.1:4400/t/T-2258), `project/tasks/T-2258.md:65–70`, in [SPEC-sim-vehicles](http://127.0.0.1:4400/specs/SPEC-sim-vehicles), lines 210–271, 280–463, 889–935, 995–1012, 1100–1113 and 1141–1173. The task's actual `links.spec` is empty (`:18–23`). Add the relevant section links during implementation. The spec names this work as a prerequisite of AC9. Its four local acceptance items define this delivery. Leave AC9 open.

### Review and coordination

This is KEY work under [D-0160](http://127.0.0.1:4400/decisions#D-0160). A separate Codex run reviews this plan with `project-tracker/bin/plan-review T-2260 --plan <file>`. Record a build verdict before editing. Codex builds, then Claude reviews the result under the owner's delegation.

Below, `G` means `driving-simulator/`. `C`, `P`, `S` and `B` mean its `crates/sim-core`, `crates/sim-protocol`, `crates/sim-server` and `crates/godot-bridge` respectively.

**Shared with the engine work** (`project/tasks/T-2205.md:22–93`) are `C/src/lib.rs`, `C/src/vehicle/mod.rs`, `C/src/snapshot.rs`, `C/src/tests/starting.rs`, `C/src/vehicle/params_tests.rs`, `C/tests/drawn.rs`, both vehicle fixtures, `G/data/vehicles/sedan.toml`, `P/src/{lib,codec}.rs`, `S/src/convert.rs`, `S/tests/{axles,replay,replay/start_recording}.rs`, `B/src/lib.rs`, `G/game/main.gd` and the nine capability and module pages below. Preserve the starter fields, provenance, tests and input handling.

[T-2206](http://127.0.0.1:4400/t/T-2206) also plans changes to both layouts and the cluster (`project/reviews/T-2206/plan-1.md:72–92`). Coordinate an exclusive simulator build and measurement window. Recheck versions and file fingerprints immediately before starting. If another change lands, take a fresh integrated baseline and review any material change to this plan.

## 2. Design

### 2.1 Vehicle description

Extend `Cab` in `C/src/vehicle/params.rs:195–215`. Keep its existing eye and mirror fields, then add the following required fields.

| Field | Representation |
|---|---|
| `seat_up_m`, `seat_down_m`, `seat_forward_m`, `seat_back_m` | Four finite non-negative `f32` distances |
| `part` | Ordered `Vec<CabPart>`, one to 32 entries |
| `panel` | `centre_m`, positive `width_m`, finite `tilt_deg` |
| `wheel` | `centre_m`, positive `radius_m`, finite `tilt_deg` |

`CabPart` has `role`, `from_m`, `to_m` and the three optional top insets, defaulting to zero. Its own snake-case enum admits exactly `dashboard`, `pillar`, `roof`, `door`, `seat`, `rear_wall` and `trim`. Every part is opaque. Gaps are openings. There is no interior coverage requirement.

Use `deny_unknown_fields` throughout. Generalise the strict triple reader at `params.rs:217–243` to cover the eye and all cab triples. Preserve the fixed postcard tuple representation. Generalise the existing bounded sequence reader at `:245–281` within the crate. Reject a known excessive count before allocation and an uncounted 33rd entry before decoding its fields. Retain the independent mirror limit of three.

Put the new cab geometry types, placement and validation together in a new private `C/src/vehicle/cab.rs`. Keep `VehicleParams` as the entry point. Re-export the types consumers need through `C/src/vehicle/mod.rs:11–20` and `C/src/lib.rs:48–55`. Keep the saved representation in file coordinates.

Retain the all-or-none drawing rule and existing fallback (`C/src/drawn.rs:151–205`). A vehicle without a drawing has one exterior box, the top-face eye, no lamps, mirrors or interior. A complete cab may have zero mirrors. An incomplete legacy cab is refused.

### 2.2 One placement, checked in both frames

`C/src/vehicle/params.rs:678–717,731–814,933–943` already supplies the origin, height, file outline, placed body box and mirrors. Add `VehicleParams::placed_interior() -> Option<PlacedInterior>`.

Factor the numeric box placement at `C/src/drawn.rs:419–454` into a shared helper. Compute half sizes with `(to−from)/2`, then pass `from+half` through `drawn::point`. Preserve the existing exterior operation order. Apply `point` once to each panel and wheel centre too.

The resulting point in metres is `[x, y−height, origin+z]`. Travel, sizes and insets are unchanged. Keep one eye in the existing `Drawn` and `VehicleInfo`.

Reuse numeric box and inset checks from `drawn.rs:235–287`, independently of exterior roles. The leaf continues to take plain numbers and depend only on serde. Keep its standalone compilation and arithmetic restrictions (`C/tests/drawn_alone.rs:36–103`).

Extend `VehicleParams::check_drawn` at `params.rs:744–793`. This reaches file admission, direct setup and restored configurations through `params.rs:444–464,486–508,532–566` and `C/src/lib.rs:106–132,353–356,434–436,633–637`.

Check in stable field and declaration order, reporting the field, entry or axis, offending value and whether the failure occurred after placement.

1. Check the existing drawing and default eye. Validate limits, part count and every interior field. Require increasing finite box corners, finite differences, non-negative insets and a positive top in both directions.
2. Check containment against the actual file outline. Repeat against the placed body reconstructed from `body_box()`, using the actual rounded centres and half sizes the client receives. Refuse collapse, overflow or an inverted inset face after rounding. Keep side-mirror exceptions.
3. Check panel and wheel extents, including tilt, as described below.
4. Check the complete seat rectangle against the outline, opaque parts and every mirror in **both** frames. Derive each frame's range from that frame's eye and the unchanged limits. Reject non-finite derived positions.

Do not store a second placed description in the snapshot or introduce a drawing cache in the simulation's step.

### 2.3 Continuous seat clearance

The allowed eyes have fixed `x`, `y ∈ [eye_y−down, eye_y+up]` and `z ∈ [eye_z−forward, eye_z+back]`.

- **Outline.** The extrema must be inside or on its faces, preserving `drawn.rs:335–359`.
- **Opaque boxes.** Apply the existing strict-interior convention to every interior part and every exterior part except `Glass` (`drawn.rs:361–417`). Testing the four corners alone misses a thin obstruction between them.
- **Mirrors.** Retain `Mirror::check` at `params.rs:283–353`. Require `dot(eye−centre, normal) > 0` at all four combined extremes. The expression is affine over the rectangle, so these checks cover every intermediate eye.

For each opaque box, intersect the seat's closed y interval with the box's open vertical interval. If nonempty, use the lowest intersecting height, or its lower limit when open. At that height the inset box is widest. With `u=(y−bottom)/(top−bottom)`, collision exists exactly when all three hold:

```text
left + u*sides < eye_x < right - u*sides
seat_z_max > front + u*front_inset
seat_z_min < rear  - u*rear_inset
```

Strict inequalities and continuity handle an open lower face. Include zero travel and a single permitted height inside the box. Use widened arithmetic before differences and products, with cross-multiplication where useful. No sampling or arbitrary tolerance.

A refusal identifies the relevant seat limits and obstructing part or mirror. Preserve the more specific existing default-eye errors.

### 2.4 Panel and wheel fit

The spec requires the whole panel and wheel to fit, with positive tilt taking the top towards `−z`. A centre-only check is insufficient.

The current authored instrument rectangle is 568 × 190 (`G/game/instruments.gd:12`), retained by the cluster plan. **Proposed fit convention for review** is that physical panel height equals `width × 190/568`. Use that dimensionless ratio as a documented geometry constant, with a game-side agreement test. The core imports no game code.

For tilt `θ`, the upright direction becomes `(0, cos θ, −sin θ)`. Check the panel's extreme offsets `(width/2, |cos θ|×height/2, |sin θ|×height/2)` and the wheel disk's `(radius, |cos θ|×radius, |sin θ|×radius)`. Require finite, representable nondegenerate geometry in both frames.

Use the deterministic `C/src/fmath.rs:1–10` functions in `vehicle` for validation. Use the same degree-to-radian arithmetic as the server's conversion. Keep trigonometry out of `drawn`.

The spec does not assign a physical thickness or collision volume to these two surfaces. Apply the seat's opaque-part exclusion to the declared opaque boxes. The aspect-ratio question is recorded in section 7.

### 2.5 Data and provenance

Use the amended examples without changing the existing eyes, mirrors, physics, lamps or exterior.

| File | Change |
|---|---|
| `G/data/vehicles/sedan.toml:27–30,120–146` | Ten parts and panel/wheel from spec lines 280–345. Travel up/down/forward/back `0.06/0.06/0.10/0.08` m. |
| `C/tests/vehicles/manual.toml:12–17,125–150` | Identical sedan cab. Keep the manual drivetrain and starter. |
| `C/tests/vehicles/three-axle.toml:9–14,123–144` | Eight parts from spec lines 375–432, including the sloped pillars and rear wall. Travel `0.12/0.08/0.08/0.12` m. |

Add the four limits before the cab's subtables. Place the new subtables before the contiguous mirror block, which the game tests edit independently.

Give each new group its own first-comment provenance, naming the spec example, project-invented geometry, project licence, 2026-12-13 and grade D. Preserve the older eye and starter provenance.

### 2.6 Welcome, bridge and model lifetime

Extend `P/src/lib.rs:231–249,284–365,381–402` with independent protocol types.

```text
CabInfo
  mirrors: Vec<MirrorInfo>
  interior: Option<InteriorInfo>

InteriorInfo
  seat_up, seat_down, seat_forward, seat_back
  parts: Vec<CabPartInfo>
  panel: { center, width, tilt_rad }
  wheel: { center, radius, tilt_rad }

CabPartInfo
  role, center, half_extents, inset_front, inset_rear, inset_sides
```

`None` represents the no-drawing fallback. A fitted interior with no mirrors remains `Some`. Use a separate wire role enum and bounded nonempty part decoding. Retain the existing mirror decoder's protections.

`S/src/convert.rs:346–409` maps the ordered checked description exhaustively, converting degrees to radians at the wire boundary. `S/src/host.rs:125–139` sends it at hello. Leave `StateUpdate` and its conversion unchanged (`P/src/lib.rs:432–463`, `S/src/convert.rs:143–234`).

Add `vehicle_interior()` through `B/src/cab.rs:1–33` and `B/src/lib.rs:496–519,562–582`. Return a fresh nested dictionary with the four distances, parts, panel and wheel. Use the exterior dictionary's `center`, `half` and inset names, role strings, `Vector3` positions and explicit `tilt_rad`. Return `{}` for absent interior, stop or failed restart (`B/src/lib.rs:115–121,1131–1152`).

At `G/game/main.gd:284–285,302–324`, append the getter's result to the startup drawing comparison. Keep the current exterior builder's arguments and eye index. An interior-only change replaces the model, transfers the driver's camera and frees the previous model. An identical drawing, including a name-only or class-only change, reuses it.

No interior rendering, mirror resources, seat adjustment, new input or per-frame interior query.

### 2.7 Recordings and versions

`Host::same_setup` at `S/src/host.rs:339–409` already compares the complete converted `VehicleInfo` after excluding the name and handling class separately. The new field participates in that existing exact comparison. Preserve ordered equality, including part order and each travel limit.

Keep “other dimensions” for an interior difference and the existing explicit class and mirror diagnostics for combined differences. Preserve build, exercise, entire preset and world checks. Changes to engine power and grip still restore.

| Layout | Current → proposed | Source |
|---|---|---|
| Protocol | 15 → **16** | `P/src/codec.rs:17–20` |
| Snapshot | 14 → **15** | `C/src/snapshot.rs:19–21` |
| Default preset | 7 unchanged | `G/data/rules/presets/default.toml:24` |
| Replay | 6 unchanged | `C/src/replay.rs:24–32` |
| Checkpoint | 3 unchanged | `S/src/checkpoint.rs:11–14` |

Take the next free numbers if another change lands first. Update version histories and explicit diagnostic pins. Refuse prior layouts without migration, including embedded snapshots. The build identifier covers core sources, while vehicle data and protocol changes require their own compatibility checks (`C/build.rs:37–65`).

## 3. Boundaries

Under [D-0098](http://127.0.0.1:4400/decisions#D-0098), the contracts in [modules.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/modules.md), lines 170–218, remain binding.

| Owner | Contract |
|---|---|
| `sim-core/vehicle` | Owns `Cab`, interior schema, admission and `PlacedInterior`. Consumes numeric placement and box checks. |
| `sim-core/drawn` | Owns the shared translation and numeric geometry operations. Knows no vehicle state, rules, protocol or game. |
| `sim-protocol` | Owns `VehicleInfo`, `CabInfo`, interior message types and structural decoding bounds. |
| `sim-server` | Converts descriptions and owns recording compatibility. |
| `godot-bridge` | Converts the accepted welcome into fresh read-only values. |
| Game | Owns model lifetime and later presentation. No geometry admission or observation judgement. |

A replacement must produce the same placements, field refusals, ordered welcome values, recording decisions and model-reuse behaviour. The affected data are the three vehicle descriptions, saved configuration, embedded key frames and welcome. Existing recordings become incompatible. No migration of scenarios, settings, inputs or preset values.

[D-0185](http://127.0.0.1:4400/decisions#D-0185) keeps credit with deliberate logical checks. [D-0187](http://127.0.0.1:4400/decisions#D-0187) preserves class refusal. [D-0190](http://127.0.0.1:4400/decisions#D-0190) limits this drawing to the driven vehicle. Trailer drawing, variant identity and steering-wheel turns remain outside this task.

**Handoff to [T-2261](http://127.0.0.1:4400/t/T-2261).** Its prerequisite has landed. `Sim::observation_groups(Manoeuvre) -> Vec<Vec<Look>>` already gives the ordered effective groups for all six manoeuvres, with class selection, fallback and filtering (`C/src/lib.rs:106–174,582–589`). It receives that API, the existing class and mirrors, one eye and the complete interior. It owns the subsequent welcome version, groups accessor and fault-list wording (`project/tasks/T-2261.md:57–68`). Send no groups here.

## 4. Performance and authorization

The added admission work is linear in at most 32 interior parts, 32 exterior parts and three mirrors per frame of reference. There are four mirror-side comparisons per mirror. No seat-position search. No geometry work in an ordinary tick.

The description is built at setup, welcome and compatibility checks. It is saved in snapshots and each 300-tick key frame. Keep the recorder's 32 MiB policy and newest-interval exception (`S/src/host.rs:28–34`).

For the proposed postcard layout, the predicted saved increase is `57 + 37n` bytes for `n` parts. The welcome adds one more byte for the optional interior.

| Quantity | Current measurement | Predicted after |
|---|---:|---:|
| Sedan/manual saved cab | 113 | 540 |
| Sedan/manual saved drawing | 197 | 624 |
| Three-axle saved cab | 80 | 433 |
| Three-axle saved drawing | 238 | 591 |
| Sedan `VehicleInfo` | 535 | 963 |
| Largest `VehicleInfo`, 13-byte encoded name | 1,752 | 2,994 |
| Drawn versus plain sedan snapshot body | 194 | 621 |
| Six ordinary state payloads, each | 149 | 149 |

The largest case has five twin axles, 32 exterior and 32 interior parts, ten lamps and three mirrors. The name is variable length. These predictions are checks on the measurements, not replacement pins.

The read-only preflight used existing binaries for build `3e8fa25c3f7dd108`. The default snapshot at tick 601 measured 2,787 body bytes and 2,848 total. The key frames at ticks 50 and 350 measured 2,775/2,835 and 2,782/2,842 respectively. The 400-tick replay measured 12,500/12,561. Compare body, length encoding and checksum separately.

One local player and the existing server connection. No account, personal data, new transport, paths supplied by the cab, executable content or asset loading. Treat vehicle files and recordings as untrusted. Enforce collection bounds during decoding and validate semantic geometry before installation. Checksums detect damage. They confer no trust. Preserve the live simulation on every refusal.

No new dependency.

## 5. Acceptance evidence and regressions

### Before editing

After the build verdict, rebuild the agreed unchanged checkout and capture the measurements, drives, game checks and ordinary route trace below **before changing tests**. Keep the machine, compiler, date, build identifiers, commands, exit codes and raw output together.

Add each new test group first. Record its expected failure against the missing behaviour, then the passing result. Where a new API prevents compilation, first use an existing entry point or a dynamic bridge-method check to demonstrate the missing behaviour.

### Acceptance 1 — parser and safe travel

Extend `C/src/vehicle/params_tests.rs:133–147,564–594,1142–1205,1208–1250,1252–1413,1438–1485`, the sequence tests at `params.rs:1163–1199` and numeric geometry tests at `C/src/drawn_tests.rs:299–368`.

- Initially the complete amended example fails admission and the old incomplete cab passes. Reverse both results.
- Exercise every required key, duplicate and unknown keys, every role, malformed triples, absent insets, zero/one/32/33 parts, simultaneous 32 exterior and 32 interior parts, uncounted sequences and an encoded `usize::MAX` count.
- Seed the boundary walk with `2260`. Print seed, case, edited values and expected first field on failure. Include two simultaneous faults, NaN, infinities, extreme finite values, inverted and collapsed boxes, inset limits, negative distances, non-positive sizes, translated overflow and one-ULP boundary neighbours.
- Test full panel and wheel fit at positive, negative and zero tilt, offset bodies and rounded placement.
- Exercise individual and combined seat extremes, intermediate thin obstructions, sloped clearance, glass, opaque face contact, zero travel, mirror-plane equality and a mirror that faces the default eye but fails at one combined extreme.
- Reuse `bad_cab` for semantic failures through TOML, `Sim::new_on`, a recomputed-checksum snapshot and atomic restore. Exercise malformed encodings separately.

Update `without("[cab]")` to remove every child table. Scope the existing `trim` replacement to the exterior test part. Give the previous single-eye rounding fixtures zero seat travel and an unobstructed test interior where necessary. Preserve their original refusal and neighbouring passing cases.

### Acceptance 2 — placement and variants

Extend the named tests `the_cab_is_placed_in_the_same_frame_as_the_eye` (`C/tests/drawn.rs:301–377`) and `variants_keep_the_same_cab` (`params_tests.rs:1417–1436`).

Use independently authored expectations for every part, role, centre, half size, inset, panel, wheel and limit. Include a separate case with nonzero rear and side insets.

| Vehicle | Eye | Panel centre | Wheel centre |
|---|---|---|---|
| Sedan and manual | `[-.37,.62,.55]` | `[-.37,.36,-.11]` | `[-.37,.37,.13]` |
| Three-axle | `[-.55,1.30,-3.17]` | `[-.55,.96,-3.67]` | `[-.55,.99,-3.47]` |

Check the ten and eight declared parts respectively, the truck's `0.33` m front insets and the positive tilt convention.

Select every existing test variant. Add a test-only pair of valid steering/drivetrain variants for the manual fixture. Prove the selected tables actually differ while raw and placed cab geometry stays equal. Repeat after snapshot restoration. Keep `drawn_alone` passing.

### Acceptance 3 — end to end and refusal

- `P/src/lib.rs:680–711,778–843,1071–1099` — codec round trip, absent and present interior, malformed counts and role tags, prior protocol prefixes and damaged messages.
- `S/src/convert.rs:673–798` — extend `the_welcome_sends_what_the_vehicle_draws` with exhaustive role mapping, all fields for all three fixtures, independently calculated radians and the largest description.
- `S/tests/axles.rs:203–355,420–450` — use real encoded hello/welcome messages. Compare hosts differing only in interior. Require different welcome values and identical state payloads for all six looks, removing only the protocol prefix. Preserve the starter measurement.
- `G/game/tests/vehicle_model.gd:22–24,273–348,351–443,462–478` — extend `vehicle_model.tscn` with all three fixtures, independent expected dictionaries, nested-copy mutation and reread, mirrorless complete cab, fallback, stop, malformed restart and successful replacement. Change one interior field at a time. Verify camera transfer, model identity, old-node release and unchanged exterior drawing.
- `S/tests/replay.rs:579–658,710–822` — reuse `refuses_both` and `check_refusal`. Record valid alternatives differing separately in each travel distance, part role/order/count/position/size/inset, panel and wheel fields. Exercise combined class and mirror failures. Retain the positive name, engine and grip cases.
- Require exactly one correctly labelled `Declined`, unchanged nonzero epoch, pause state, snapshot, checkpoint and replay bytes. Advance against an untouched twin with pending reset, starter, held controls and presses. Compare the next state and history.

Add the immediately preceding protocol and snapshot to existing refusal lists. Update explicit pins in `C/src/snapshot.rs:182–194`, `C/src/tests/starting.rs:436`, `S/tests/axles.rs:291–314`, `S/tests/replay/start_recording.rs:327–355`, `S/tests/replay.rs:711–765` and `P/src/lib.rs:1071–1099`.

Test previous-format snapshots with the current build identifier inside a checkpoint and at replay ticks 0 and 300, repairing outer checksums. Also inject a valid changed interior into a later key frame and require replay verification to reject it.

### Acceptance 4 — provenance, independence and measurements

Extend `C/tests/data_provenance.rs:140–161` to check the interior's own provenance block in every file, independently of adjacent sources.

Extend `C/tests/drawn.rs:109–178,180–207,217–299`. Compare the same 600 driving ticks with and without drawing under the shoulder-only preset, and with two valid different interiors under the ordinary preset. Compare vehicle, controls, events, ordered faults, attempt, finish and stop signal. Preserve the ordinary preset's refusal of the mirrorless fallback.

Keep existing byte assertions failing until measurements account for every difference.

**Run before and after from `G` in the development shell.**

```sh
cargo build --locked -p sim-server -p district-gen
mkdir -p local/worlds
target/debug/district-gen data/worlds/district.toml local/worlds/district.network

cargo test --locked -p sim-server --lib the_welcome_sends_what_the_vehicle_draws -- --nocapture
cargo test --locked -p sim-core --test drawn -- --nocapture
cargo test --locked -p sim-core --test drawn cab_layout_bytes -- --ignored --nocapture
cargo test --locked -p sim-server --test axles state_update_bytes -- --ignored --nocapture --test-threads=1
cargo test --locked --release -p sim-server --test recording -- --ignored --nocapture
```

Run the release measurement three times. Report medians and ranges for quiet and shipped traffic, bytes per minute and hour, first eviction tick, actual retained ticks and minutes after another 900 ticks, held and file bytes, verification cost and step times (`S/tests/recording.rs:94–222`). The documented comparison starts at 275.42 quiet minutes and 88.75 with traffic. Preserve the 300-tick interval and account separately for the 400 recorded inputs.

### Recorded drives

The read-only preflight ran the existing `sim-headless` over **42 drives, 89,425 ticks**, all passing `--check`. The original 27 match the historical table. Two of the four subsequently archived scenarios already differ, `district-contact` and `district-route-traffic-clean`. Preserve these differences exactly across this change.

Use `project/reviews/T-2151/baseline/baseline.py:24–98` from the repository root. Derive the new comparison table in a private folder because the script writes beside itself.

```sh
evidence="$(mktemp -d)"
base=project/reviews/T-2151/baseline
cp "$base/baseline.py" "$evidence/baseline.py"
python3 -B "$evidence/baseline.py" capture "$evidence/before"
python3 -B "$evidence/baseline.py" derive "$evidence/before"
```

After rebuilding and regenerating the district pack:

```sh
python3 -B "$evidence/baseline.py" capture "$evidence/after"
python3 -B "$evidence/baseline.py" compare "$evidence/after"
```

Also run both historical comparison scripts against both captures. Keep their diagnostics separately and require identical historical differences. Never rewrite the historical tables.

Require the same sorted scenario set and compare every CSV row, selector, ordered fault and points, finish, stop signal and `final_tick`. Exclude only the final `state_hash` value (`S/src/bin/sim-headless.rs:135–177`). Attach the captures, comparison output and per-drive hashes for the original 38 and the four engine additions.

### Rust regressions

From `G`:

```sh
cargo test --locked --workspace --no-fail-fast
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
```

### Game regressions

Run the complete [headless matrix](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/checks.md) at lines 45–139 and 212–225 serially before and after, including engine start, drawing at 30 and 120, camera epochs, instruments, traffic, wheels, menu, settings, controls, help, replay and fault cases. Run controls with seed `194180` and a fresh seed.

Regenerate the row and contact recordings for each build. Run both [screen checks](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/screen-checks.md) at lines 24–48 with seed `2327`, including all thirteen sizes. Run `picture_output` with `--case=files` and its two expected launcher failures.

Follow `G/game/tests/route_display_queries.gd:1–8` for the ordinary and `test-support` runs. Capture the ordinary pre-change trace, regenerate inputs after the build, compare the final ordinary run using `--baseline`, and leave the ordinary bridge installed. Protect existing player files and serialize the fixed smoke recording.

The focused headless command from `G` is:

```sh
mkdir -p local/checks
run="$(mktemp -d "$PWD/local/checks/vehicle_model.XXXXXX")" &&
./run.sh --headless --log-file "$run/check.log" \
  res://tests/vehicle_model.tscn --quit-after 3000 -- --run-dir="$run" &&
grep '^VEHICLE MODEL OK' "$run/check.log"
```

Require exit zero and each scene's own success marker. A frame-limit exit alone is insufficient.

### Window commands for the session

Run on both builds with an unlocked display, from `G`. Retain the printed folders.

```sh
unset BRIDGE_FEATURES
mkdir -p local/checks
for size in 1280x720 960x540; do
  run="$(mktemp -d "$PWD/local/checks/picture_output.XXXXXX")" || exit 1
  echo "$run"
  ./run.sh --resolution "$size" --log-file "$run/check.log" \
    res://tests/picture_output.tscn --quit-after 30000 -- --run-dir="$run" || exit 1
done
```

Require matching verified counts for `SCREENSHOTS OK` and `PICTURE OUTPUT OK`. Inspect the manifests and compare `view-driver.png`, `vehicle-three-axle-side.png` and `vehicle-three-axle-rear.png` at both resolutions (`G/game/tests/picture_output.gd:24–66`, `G/run.sh:20–71`). No visual change is expected. The previous window run aborted with exit 134 while locked. Record any unavailable comparison as skipped.

## 6. Documentation

Measured with the tracker's `pageSize` on the body returned by `splitFrontmatter` (`project-tracker/packages/core/src/docshape.ts:833–849`). The limit is **20,000 characters per page**.

All paths below are under `docs/driving-simulator/`. The final column is the current SHA-256 prefix.

| Page | Characters | Change | SHA-256 |
|---|---:|---|---|
| [modules.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/modules.md) | 16,044 | Lines 170–218, placement and bridge contracts | `e607acab884d413c` |
| [system-model.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/system-model.md) | 19,894 | Lines 112–130, add the interior refusal test under rule 5 | `c69e5676a0873ba6` |
| [sim-vehicles/README.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-vehicles/README.md) | 19,412 | Lines 231–236, complete drawing and compatibility | `dd2524df842a097b` |
| [sim-vehicles/description.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-vehicles/description.md) | 19,061 | Lines 121–181, 226–230, 258–271, schema, clearance, fixtures and costs | `7ddfd5754c1cee26` |
| [sim-core/README.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/README.md) | 19,750 | Lines 85–86, 157, 195–200, snapshot and compatibility | `088da2df521dce29` |
| [sim-core/messages.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/messages.md) | 10,283 | Lines 47–54, 67–86, protocol, full field contract and byte comparison | `09c2e1604426466c` |
| [sim-core/recording.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/recording.md) | 9,766 | Lines 60–62, 91–141, correct stale format 13 and replace measurements | `2663f1231ecc31af` |
| [sim-game/README.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/README.md) | 19,345 | Lines 138, 189, getter and drawing lifetime | `497882e57971c545` |
| [sim-game/drive.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/drive.md) | 19,894 | Replace lines 72–74 with concise accessor and clearing behaviour | `30048e690437022b` |
| [sim-game/checks.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/checks.md) | 19,777 | Replace the vehicle-model row at line 107 | `c30d9eabf8a2374e` |
| [sim-game/screen-checks.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/screen-checks.md) | 8,240 | Regression reference only | `bda2a82d0f1bb37d` |

Replace overlapping prose on tight pages. Keep the complete wire table in the messages page and link to it. Remeasure after edits. Preserve generated blocks.

Add task links for the cabin, welcome, recording compatibility, performance, authorization and boundaries sections, plus code and test paths. Run `project-tracker/track docs touch T-2260 tech <page>` for every changed page. No public page is required.

From the repository root:

```sh
(cd project-tracker && nix develop .. --command node --import tsx scripts/docs-lint.ts)
project-tracker/track check --no-git
project-tracker/track check
```

Record pre-existing failures separately. Attach red/green evidence, measurements, drive comparisons, game results and explicit skips to the three-part handoff.

## 7. Risks and open question

1. **Panel aspect ratio.** The spec requires preservation of the instrument aspect ratio and supplies no numeric height. The current 568 × 190 drawing is concrete evidence for the proposed ratio. The reviewer must settle whether this is the permanent physical panel ratio independently of future compact screen layouts. If that convention is not accepted, obtain a reviewed technical decision before implementing panel containment. Do not silently accept centre-only fit or invent a square envelope.
2. **Floating-point boundaries.** A correct file-space box can collapse or cross a face when reconstructed in the placed frame. Test the actual transmitted representation, including sloped tops and intermediate seat positions.
3. **Concurrent layouts.** Recheck both versions and all byte pins immediately before building. Keep measurements attributable to one change.
4. **Fixture edits.** Broad string substitutions can now alter interior `trim` or remove required cab children. Isolate the edited table and require the intended diagnostic.
5. **Compatibility.** Exact equality means reordering interior declarations invalidates a recording. Pin this deliberately, as for mirrors. Local seat settings remain outside recording compatibility.

No product decision about cabin appearance, seat controls or mirror rendering belongs to this task.

## 8. Source fingerprints

SHA-256 first 16 hexadecimal digits, measured from the checkout during this planning run. Documentation fingerprints are in section 6. `R` means `project/`, `K` means `project-tracker/`. Other prefixes are defined in section 1. The proposed new source file has no preimage.

```text
c6c485c020233ca0  AGENTS.md
fd160f35c7462881  R/tasks/T-2260.md
790cfaf584f6c999  R/work/T-2260.md
a816a33a17a2c4a8  R/tasks/T-2258.md
984e57f8bbf5c368  R/work/T-2259.md
38c482822cb51df9  R/tasks/T-2205.md
573c68531188ab50  R/work/T-2205.md
944463afe0a02c64  R/work/T-2222.md
a5846608720ccca3  R/tasks/T-2261.md
d3e12ecf64c89563  R/reviews/T-2206/plan-1.md
3a351e70029039ac  R/decisions/D-0098.md
0b7f75271ac8ab4c  R/decisions/D-0160.md
3ec049be716051d7  R/decisions/D-0185.md
6c4f89ddab87a4a6  R/decisions/D-0187.md
936fffe45fe950d5  R/decisions/D-0190.md
b1190aebb6610099  R/specs/SPEC-sim-vehicles.md
d45133b703adc734  R/reviews/T-2151/baseline/baseline.py
c5a25e1503bb6f36  R/reviews/T-2151/baseline/drives.tsv
572560a82278c77e  R/reviews/T-2151/baseline/added-T-2202/added.py
27a2ecd895858583  R/reviews/T-2151/baseline/added-T-2202/drives.tsv
86b746a3ae01d63e  K/track
ae2a7ef612c02c3c  K/bin/plan-review
365b916ef01e2515  K/scripts/docs-lint.ts
45d360bf3a92faf1  K/packages/core/src/docshape.ts
effe6500b453080b  K/packages/core/src/markdown.ts
e6bd34d71d859b97  G/Cargo.toml
b2143cf3cb958361  G/data/worlds/district.toml
28c1268143f359b4  G/data/rules/presets/default.toml
b13ebf2bec67067f  G/data/vehicles/sedan.toml
8f4cb072d3c2b7c8  G/data/scenarios/district-contact.toml
fb7aef47d464f11c  G/data/scenarios/district-route-traffic-clean.toml
9712426fc0e0465d  C/build.rs
cab17eef90086977  C/src/lib.rs
e6321fba9f6958da  C/src/vehicle/mod.rs
b83638d6ea521c69  C/src/vehicle/params.rs
34b4fa5ba83101da  C/src/vehicle/params_tests.rs
a76834ecd739cdc5  C/src/drawn.rs
62bf2232e7c128a1  C/src/drawn_tests.rs
f07ccd0cb688810f  C/src/fmath.rs
2155ebdc55f0abe0  C/src/snapshot.rs
8803f3c8afe3674d  C/src/replay.rs
2dc99805140de7c1  C/src/tests/starting.rs
feba5ba93c259842  C/tests/drawn.rs
6efe2062126b156f  C/tests/drawn_alone.rs
df2e8a455d3b2d43  C/tests/data_provenance.rs
24b17d776ea612b8  C/tests/vehicles/manual.toml
bf3a4cd46ecd3219  C/tests/vehicles/three-axle.toml
0c2c8cd43edec17c  P/src/lib.rs
124b71a38fd0e17a  P/src/codec.rs
4cefee965b87757f  S/src/convert.rs
22e94d177b3d2617  S/src/host.rs
7dd408dd16e1a973  S/src/checkpoint.rs
bfef682dd824b23e  S/src/bin/sim-headless.rs
1d76ea30285c1abe  S/tests/axles.rs
140263f2ad98db86  S/tests/replay.rs
af1ada02b12493dd  S/tests/replay/start_recording.rs
007edf6c7a6e69b7  S/tests/recording.rs
739194f385c97c4d  B/src/cab.rs
ecefec356f59ee4b  B/src/lib.rs
bc21b063514c81a4  G/run.sh
dc5808ef04c520e1  G/game/main.gd
9f237278eaa934ab  G/game/instruments.gd
84f23be3a907d579  G/game/tests/vehicle_model.gd
f557b5a8cf93a454  G/game/tests/vehicle_model.tscn
069ea231330b02a7  G/game/tests/route_display_queries.gd
5a62a373fef7d423  G/game/tests/picture_output.gd
68efed5eba0036e2  G/game/tests/picture_output.tscn
```

This planning run made no checkout changes, performed no build and used no network. The measured preflight results came from existing binaries. Implementation, paired measurements and review remain for the subsequent sessions.