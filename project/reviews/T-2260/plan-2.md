# T-2260 plan 2

## What changed from plan 1

I accept the revision requested in `project/reviews/T-2260/plan-1.answer.json:193–205`.

- **Corrected placed clearance.** Reconstruct the independently rounded bottom and top vertices before interpolating each face. Use the same calculation for the default eye and the entire seat range. I reproduced the reviewer's failing example, its passing neighbour and equivalent front and rear cases.
- **Extended the seeded regression.** Seed `2260` covers the rounding class, both sides of the boundary, glass exclusion, direct setup and checksummed atomic restore.
- **Closed the transport gap.** A test-only cab with three distinct, nonzero insets travels through core placement, encoded welcome and the Godot dictionary.
- **Settled panel geometry.** The reviewer accepted the physical 568:190 ratio. Document its source and test agreement independently of compact display layouts.
- **Strengthened compatibility evidence.** Verify that each proposed mismatch survives placement and conversion. Exercise both paused and running refusals for both recording types.
- **Updated coordination.** Both neighbouring layout changes now have build verdicts. Serialize the builds, refresh versions and measurements against the integrated checkout, and replace prose on the two documentation pages with only 106 characters remaining.
- **Corrected the history.** [T-2209](http://127.0.0.1:4400/t/T-2209) supplied the eye, `driver_eye()` and model matching. [T-2259](http://127.0.0.1:4400/t/T-2259) extended them with shared placement, placed-eye checks, class and mirrors.

The original handover and archived plan 1 are byte-identical. Their fingerprints and the review's are in section 8.

## 1. Still needed

**Partly delivered by earlier work. The interior and seat limits remain necessary.**

[T-2260](http://127.0.0.1:4400/t/T-2260) is in progress with four unchecked acceptance items, technical documentation pending and no linked code, tests or spec (`R/tasks/T-2260.md:6–31,56–69`, `R/work/T-2260.md:5–9`).

For paths below, `R` means `project/`, `K` means `project-tracker/`, `G` means `driving-simulator/`, and `D` means `docs/driving-simulator/`. `C`, `P`, `S` and `B` are the respective `sim-core`, `sim-protocol`, `sim-server` and `godot-bridge` directories under `G/crates/`.

| Existing work | What this plan builds on |
|---|---|
| [T-2209](http://127.0.0.1:4400/t/T-2209) | Eye, exterior description, bridge and model lifetime (`R/work/T-2209.md:35–44`). |
| [T-2259](http://127.0.0.1:4400/t/T-2259) | Checked mirrors, class, shared placement, recording comparison and bridge accessors (`R/work/T-2259.md:17–25`). |
| [T-2205](http://127.0.0.1:4400/t/T-2205) | Approved starter implementation, protocol 15, snapshot 13 and four additional drives (`R/work/T-2205.md:29–37`). |
| [T-2222](http://127.0.0.1:4400/t/T-2222) | Approved class tables, snapshot 14, preset 7 and effective observation groups (`R/work/T-2222.md:20–28`). |

`C/src/vehicle/params.rs:195–215` still gives `Cab` only the eye and mirrors. `P/src/lib.rs:284–327` gives `CabInfo` only mirrors. Neither admits or sends an interior.

The binding amendment is [T-2258](http://127.0.0.1:4400/t/T-2258), `R/tasks/T-2258.md:65–70`, in [SPEC-sim-vehicles](http://127.0.0.1:4400/specs/SPEC-sim-vehicles), lines 210–271, 280–463, 889–935, 995–1012, 1100–1113 and 1141–1173. The actual `links.spec` is empty. Add the relevant section links during implementation. The spec makes this work a prerequisite of AC9. Leave AC9 open.

### Review and coordination

The area defaults to KEY under [D-0160](http://127.0.0.1:4400/decisions#D-0160) (`R/areas.yaml:748–758`, `R/decisions/D-0160.md:118–138`). Follow the owner's simulator-specific delegation. A separate Codex run reviews this plan with the existing launcher (`K/bin/plan-review:6–18,57–67`).

```sh
EXTERNAL_REVIEW_MODEL=gpt-6.3-astra EXTERNAL_REVIEW_EFFORT=max \
  project-tracker/bin/plan-review T-2260 --plan <file>
```

Record the build verdict before editing. Codex builds, then Claude reviews the result.

**Shared with the starter work** (`R/tasks/T-2205.md:22–93`) are `C/src/lib.rs`, `C/src/vehicle/{mod,params_tests}.rs`, `C/src/snapshot.rs`, `C/src/tests/starting.rs`, `C/tests/drawn.rs`, both vehicle fixtures, `G/data/vehicles/sedan.toml`, `P/src/{lib,codec}.rs`, `S/src/convert.rs`, `S/tests/{axles,replay,replay/start_recording}.rs`, `B/src/lib.rs`, `G/game/main.gd` and the nine changed documentation pages below other than the system model. Preserve the starter fields, provenance, tests and input handling.

**Coordinate all three upcoming builds.** [T-2206](http://127.0.0.1:4400/t/T-2206) changes both layouts, drivetrain messages and instruments. [T-2261](http://127.0.0.1:4400/t/T-2261) changes the welcome, bridge and fault list. Both have build verdicts (`R/work/T-2206.md:14–15`, `R/work/T-2261.md:11–12`, respective plans at `:64–78,92` and `:32–54,304–310`).

Use an exclusive simulator build and measurement window. Read intervening handoffs and diffs, reconcile constructors, registrations, fixtures, versions, byte pins and documentation budgets. Capture the integrated baseline **before the first test edit**. Restart the paired comparison if shared inputs change during measurement.

## 2. Design

### 2.1 Vehicle description and admission

Extend `Cab` at `C/src/vehicle/params.rs:195–215`, keeping its current eye and mirror representation.

| Required field | Representation |
|---|---|
| `seat_up_m`, `seat_down_m`, `seat_forward_m`, `seat_back_m` | Four finite non-negative `f32` distances |
| `part` | Ordered `Vec<CabPart>`, one to 32 entries |
| `panel` | `centre_m`, positive `width_m`, finite `tilt_deg` |
| `wheel` | `centre_m`, positive `radius_m`, finite `tilt_deg` |

Each `CabPart` has `role`, `from_m`, `to_m` and optional `inset_front_m`, `inset_rear_m`, `inset_sides_m`, defaulting to zero. Its snake-case enum admits exactly `dashboard`, `pillar`, `roof`, `door`, `seat`, `rear_wall` and `trim`. Every part is opaque. Gaps are openings. Interior parts have no ground-coverage requirement.

Use `deny_unknown_fields` throughout. Generalise the strict triple reader at `params.rs:217–243` to all cab triples, including the eye. Preserve its fixed postcard tuple representation. Generalise the bounded sequence reader at `:245–281` within the crate. Reject a known excessive count before allocation and an uncounted 33rd entry before decoding its fields. Preserve the independent limits of three mirrors and 32 exterior parts.

Put the new geometry types, placement and validation in a private `C/src/vehicle/cab.rs`. Keep `VehicleParams` as the entry point. Re-export only the types consumers need through `C/src/vehicle/mod.rs:11–20` and `C/src/lib.rs:48–55`. Save the file-coordinate description.

Preserve the all-or-none drawing rule and fallback (`C/src/drawn.rs:151–232`). Without a drawing, supply one outline box, its top-face eye, no lamps, mirrors or interior, and both shoulders. A complete cab may have zero mirrors. Refuse an incomplete legacy cab.

Extend `VehicleParams::check_drawn` at `params.rs:744–793`. File admission, direct setup and restoration already reach the shared checks through `params.rs:444–464,486–508,532–566` and `C/src/lib.rs:106–132,353–357,434–436,633–637`.

Check in stable field and declaration order. Report the first bad field, entry or axis, offending value and, where applicable, the placed frame and obstructing part or mirror. Preserve the existing specific default-eye diagnostics.

### 2.2 One placement, checked in both frames

`C/src/vehicle/params.rs:643–654,677–717,731–742,800–814,931–943` supplies the origin, height, file outline, placed body box and mirrors. Add `VehicleParams::placed_interior() -> Option<PlacedInterior>`.

Factor the numeric box placement at `C/src/drawn.rs:419–454` into a shared helper. Compute `half=(to−from)/2`, then pass `from+half` through `drawn::point`, preserving the existing `f32` operation order. Apply `point` once to each panel and wheel centre too.

The resulting point in metres is `[x, y−height, origin+z]`. Travel, sizes, insets and directions are unchanged. Keep one eye in `Drawn` and `VehicleInfo`.

Reuse numeric box and inset checks from `drawn.rs:235–287`, independently of exterior roles. Check finite increasing corners, finite differences, non-negative insets and positive top width and length. Check containment against the actual file outline and again against the placed outline reconstructed from `body_box()`. Refuse overflow, collapse or inversion after placement. Keep exterior coverage and side-mirror exceptions.

The drawing leaf continues to take plain numbers and depend only on serde. Preserve standalone compilation and arithmetic restrictions (`C/tests/drawn_alone.rs:33–103,109–132`).

### 2.3 Continuous seat clearance, including rounded sloping faces

The class of finding under [system rule 25](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/system-model.md) (`D/system-model.md:274–279`) is **geometry that passes in file space but fails after reconstruction in the placed frame**. Cover the entire class with one numeric rule and a seeded walk.

For each frame, widen its actual eye and travel limits before calculating

```text
x = eye_x
Y = [eye_y − down, eye_y + up]
Z = [eye_z − forward, eye_z + back]
```

Require finite, representable derived positions. The closed rectangle must fit the outline, including its faces.

**Construct four horizontal edges at each height.** In file space use the declared corners and insets in widened arithmetic. In placed space reproduce the mesh operation order in `G/game/car_model.gd:40–50,103–125,141–146`. For half sizes `h`, centre `c`, side inset `s`, front inset `f` and rear inset `r`, in left/right/front/rear order:

```text
local_bottom = (-hx,     hx,     -hz,     hz)
local_top    = (−hx + s, hx − s, −hz + f, hz − r)    rounded to f32
offset       = (cx, cx, cz, cz)

B = f32(offset + local_bottom)
T = f32(offset + local_top)
y0 = f32(cy − hy)
y1 = f32(cy + hy)
```

Round each local vertex **before** adding its centre. Check finite, ordered, nondegenerate local and reconstructed faces and monotone narrowing. The zero-inset case gives the ordinary box.

Replace the placed path's reconstruction of a nominal-inset `Part` at `C/src/drawn.rs:372–417`. Use the same numeric intersection helper for the default eye as a zero-travel rectangle and for full travel. Preserve the field-specific reporting at `:335–369`. This removes the old nominal calculation as an independent source of acceptance or refusal.

**Determine intersection continuously.** A vertical overlap exists when `Ymax > y0` and `Ymin < y1`. Set `q=max(Ymin,y0)`. This is the lowest intersecting height or its lower limit when open. Each horizontal section above it is contained in the section at `q`.

For each of the four edges, widen the reconstructed endpoints before differences and products. Evaluate

```text
E(q) = B + (T − B) × (q − y0) / (y1 − y0)
```

Use equivalent cross-multiplied comparisons with positive denominator. An obstruction exists precisely when all hold:

```text
left(q) < x < right(q)
front(q) < Zmax
Zmin < rear(q)
```

Strict inequalities preserve face contact. Continuity covers an open lower limit. This also handles zero travel and thin obstructions lying between the seat corners. Use no sampling or epsilon.

Apply this to every interior part and every exterior part except `Glass`.

**Mirrors.** Preserve `Mirror::check` at `params.rs:283–353`, including its rounded rectangle, width and normal checks. In both frames require `dot(eye−centre, normal) > 0` at all four combined extremes. The expression is affine over the seat rectangle, so the four checks cover every intermediate eye. Equality is refused.

### 2.4 Panel and wheel containment

The accepted physical panel ratio is **568:190**, from the authored `PANEL` at `G/game/instruments.gd:12`, retained by `R/reviews/T-2206/plan-1.md:92` and accepted in `R/reviews/T-2260/plan-1.answer.json:199`.

Document the convention beside the containment rule. Physical height is `width × 190/568`. Compact instrument layouts do not change it.

For tilt `θ`, upright becomes `(0, cos θ, −sin θ)`. Positive tilt takes the top towards the front. Check whole-surface extremes about the centre in both frames.

| Surface | Extreme offsets in x, y, z |
|---|---|
| Panel rectangle | `width/2`, `abs(cos θ) × height/2`, `abs(sin θ) × height/2` |
| Wheel disk | `radius`, `abs(cos θ) × radius`, `abs(sin θ) × radius` |

Use the same finite `f32` degree-to-radian conversion as the server and deterministic `C/src/fmath.rs:1–9` trigonometry in `vehicle`. Widen subsequent extent arithmetic. Require representable nondegenerate surfaces and containment, including their rounded extreme positions. A zero projection on one axis is legal.

The spec assigns no thickness or collision volume to these surfaces. Seat exclusion applies to the declared opaque parts.

### 2.5 Data and provenance

Use the amended examples without changing the existing eyes, mirrors, physics, lamps, exterior, starter or variant tables.

| File | Interior |
|---|---|
| `G/data/vehicles/sedan.toml:27–30,120–146` | Ten parts and panel/wheel from spec lines 280–345. Travel up/down/forward/back `0.06/0.06/0.10/0.08` m. |
| `C/tests/vehicles/manual.toml:12–17,125–150` | Identical sedan cab. Retain the manual drivetrain and recorded inputs. |
| `C/tests/vehicles/three-axle.toml:9–14,82–88,123–144` | Eight parts from spec lines 375–432, including the two sloped pillars and rear wall. Travel `0.12/0.08/0.08/0.12` m. |

Add the four limits under the eye, then the new subtables before the contiguous mirror block used by the game tests.

Give each new group its own first-comment provenance naming the spec example, geometry invented for this project, licence for values written for the project, 2026-12-13 and grade D. Preserve the separate older eye and starter provenance.

### 2.6 Welcome, bridge and model lifetime

Extend `P/src/lib.rs:231–249,284–365,381–402` with independent protocol types.

```text
CabInfo
  mirrors: Vec<MirrorInfo>
  interior: Option<Box<InteriorInfo>>

InteriorInfo
  seat_up, seat_down, seat_forward, seat_back
  parts: Vec<CabPartInfo>
  panel: { center, width, tilt_rad }
  wheel: { center, radius, tilt_rad }

CabPartInfo
  role, center, half_extents, inset_front, inset_rear, inset_sides
```

Box the optional interior to keep its inline fields out of the largest `ServerMessage` variant (`P/src/lib.rs:192–196`). The postcard representation is unchanged by boxing. Measure the enum size.

`None` represents the no-drawing fallback. A fitted interior without mirrors remains `Some`. Use a separate wire role enum and bounded nonempty part decoding. Preserve the mirror decoder's protections.

`S/src/convert.rs:346–409` maps the ordered checked description exhaustively, converting degrees to radians at the wire boundary. `S/src/host.rs:115–141` sends it at hello. Leave the state conversion free of cabin geometry (`P/src/lib.rs:432–463`, `S/src/convert.rs:143–234`).

Add `vehicle_interior()` through `B/src/cab.rs:1–33` and `B/src/lib.rs:495–519,562–582`. Return a fresh nested dictionary with the four distances, parts, panel and wheel. Use the exterior dictionary's `center`, `half` and inset names, snake-case role strings, `Vector3` positions and explicit `tilt_rad`. Return `{}` for absent interior, stop or failed restart (`B/src/lib.rs:115–126,1131–1152`).

At `G/game/main.gd:284–285,302–324`, append the getter result to the startup drawing comparison. Keep the exterior builder arguments and eye index 3. An interior-only change replaces the model, transfers the driver's camera, preserves the view and frees the previous model. An identical drawing, including a name-only or class-only change, reuses it.

No interior rendering, mirror resources, seat adjustment, new input or per-frame interior query.

### 2.7 Recordings and versions

`Host::same_setup` at `S/src/host.rs:339–410` already compares the complete converted `VehicleInfo` after clearing the name and handling class separately. The new field participates in that existing exact comparison. Preserve ordered equality, including part order and each travel limit.

Keep “other dimensions” for an interior difference and the explicit class and mirror diagnostics for combined differences. Preserve build, exercise, entire preset and world checks. Changes to engine power and grip still restore.

| Layout | Current → proposed | Source |
|---|---|---|
| Protocol | 15 → **16** | `P/src/codec.rs:17–20` |
| Snapshot | 14 → **15** | `C/src/snapshot.rs:19–21` |
| Default preset | 7 unchanged | `G/data/rules/presets/default.toml:24` |
| Replay | 6 unchanged | `C/src/replay.rs:24–32` |
| Checkpoint | 3 unchanged | `S/src/checkpoint.rs:11–18` |

These are the next free numbers **in this checkout**. Increment each affected layout from its actual predecessor at build time. Update version histories and explicit diagnostic pins.

Refuse incompatible layouts without migration, including embedded snapshots. The build identifier covers core sources, while vehicle data and protocol changes require their own checks (`C/build.rs:37–65`).

## 3. Boundaries

Under [D-0098](http://127.0.0.1:4400/decisions#D-0098), preserve the [module contracts](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/modules.md) at `D/modules.md:170–218` and the spec boundaries at lines 1162–1173.

| Owner | Contract |
|---|---|
| `sim-core/vehicle` | Owns `Cab`, interior schema, admission and `PlacedInterior`. Consumes numeric placement and box checks. |
| `sim-core/drawn` | Owns shared translation and numeric geometry operations. Knows no vehicle state, rules, protocol or game. |
| `sim-protocol` | Owns `VehicleInfo`, `CabInfo`, interior message types and structural decoding bounds. |
| `sim-server` | Converts descriptions and owns recording compatibility. |
| `godot-bridge` | Converts the accepted welcome into fresh read-only values. |
| Game | Owns model lifetime and later presentation. Leaves admission and observation judgement to the simulation. |

A replacement must reproduce the same placements, field refusals, ordered welcome values, recording decisions and model-reuse behaviour. The affected data are the three vehicle descriptions, saved configuration, embedded key frames and welcome. Existing recordings become incompatible. Scenarios, settings, inputs and preset values need no migration.

[D-0185](http://127.0.0.1:4400/decisions#D-0185) keeps credit with deliberate logical checks. [D-0187](http://127.0.0.1:4400/decisions#D-0187) preserves class refusal. [D-0190](http://127.0.0.1:4400/decisions#D-0190) limits the drawing to the driven vehicle. Trailer drawing, variant identity and steering-wheel turns remain outside this task.

**Handoff to [T-2261](http://127.0.0.1:4400/t/T-2261).** Its two prerequisites have landed (`R/tasks/T-2261.md:13–16,57–68`). `Sim::observation_groups(Manoeuvre) -> Vec<Vec<Look>>` already supplies all six ordered effective groups, including class selection, fallback and filtering (`C/src/lib.rs:106–174,582–589`, `C/src/rules.rs:190–221`, `C/src/vehicle/params.rs:719–729`). It consumes that API and the existing class and mirrors. The interior is independent of group selection. Its separate welcome field, getter, fault wording and protocol increment remain its work, whichever build goes first.

## 4. Performance and authorization

The additional admission work is linear in at most 32 interior parts, 32 exterior parts and four comparisons per mirror for up to three mirrors, in each frame of reference. No seat-position search. No geometry work in an ordinary tick.

Build the description at setup, welcome and compatibility checks. Save it in snapshots and each 300-tick key frame. Keep the 32 MiB recorder policy and newest-interval exception (`S/src/host.rs:28–34`, `C/src/replay.rs:409–435`).

The proposed postcard layout adds `57 + 37n` saved bytes for `n` parts. The welcome adds one more byte for the option tag. An absent interior adds only the wire tag.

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

The largest case has five twin axles, 32 exterior and 32 interior parts, ten lamps and three mirrors. The name is variable length. Recalculate these predictions if an intervening change alters the measured layout.

I reproduced the following preflight using existing binaries for build `3e8fa25c3f7dd108` (`C/tests/drawn.rs:180–207,217–299`, `S/src/convert.rs:777–798`, `S/tests/axles.rs:203–288`).

| Recording | Body bytes | Total bytes |
|---|---:|---:|
| Ordinary sedan snapshot, tick 601 | 2,787 | 2,848 |
| Key frame, tick 50 | 2,775 | 2,835 |
| Key frame, tick 350 | 2,782 | 2,842 |
| 400-tick replay | 12,500 | 12,561 |

The replay contains 400 inputs of 17 bytes and 23 other body bytes besides the snapshots. Compare body, length encoding and variable-length checksums separately. Fresh paired measurements determine the final pins.

**Authorization and privacy.** One local player and the existing server connection. No account, personal data, new transport, cab-supplied paths, executable content, asset loading or dependency. Treat files and recordings as untrusted. Bound collections during decoding, check semantic geometry before installation and preserve the live simulation on refusal. A valid checksum establishes integrity only.

## 5. Acceptance evidence and regressions

### Before editing

After the build verdict, rebuild the agreed unchanged checkout and capture the measurements, drives, game checks and ordinary route trace below. Record the machine, compiler, date, build identifiers, commands, exit codes and raw output together.

Add each test group first. Record its expected failure against the missing behaviour, then the passing result. Where a new API prevents compilation, first demonstrate the missing behaviour through an existing entry point or dynamic method check.

### Acceptance 1 — parser and safe travel

Extend `C/src/vehicle/params_tests.rs:133–147,564–594,1142–1250,1252–1485`, the reader tests at `params.rs:1163–1199` and numeric tests at `C/src/drawn_tests.rs:299–368`.

- Initially the complete amended example fails admission and the old incomplete cab passes. Reverse both results.
- Exercise every required key, duplicate and unknown keys, all roles, malformed triples, omitted insets, zero/one/32/33 parts, simultaneous 32 exterior and 32 interior parts, uncounted sequences and an encoded `usize::MAX` count.
- Seed the boundary walk with `2260`. Print seed, case, edited values and expected first field on failure. Include two simultaneous faults, NaN, infinities, extreme finite values, inverted and collapsed boxes, inset limits, negative distances, non-positive sizes, translated overflow and one-ULP neighbours.
- Test full panel and wheel fit at positive, negative and zero tilt, offset bodies and rounded placement. Pin tight passing and failing panel fits using independently calculated height `width × 190/568`.
- Exercise individual and combined seat extremes, intermediate thin obstructions, sloped clearance, glass, opaque face contact, zero travel, mirror-plane equality and a mirror that faces the default eye but fails at one combined extreme.

**Rounding regression.** Append a third exterior `trim` box to the amended sedan. Use `y=[0.76,1.16]` and the following independently calculated cases. All numbers are metres. Unlisted insets are zero.

| Face | x interval | z interval | Failing inset | Passing inset |
|---|---|---|---:|---|
| Left | `[-0.384,0.65]` | `[0.0,0.5]` | sides `0.016` | `0.016_f32.next_up()` |
| Front | `[-0.5,-0.3]` | `[0.136,1.70]` | front `0.256` | `0.256_f32.next_up()` |
| Rear | `[-0.5,-0.3]` | `[-0.95,0.271]` | rear `0.104` | `0.104_f32.next_up()` |

For the first case, at full downward travel, I reproduced:

```text
eye x                         −0.370000004768
nominal left face             −0.370000003120
reconstructed left face       −0.370000027567
reconstructed passing face    −0.369999975413
```

The nominal calculation accepts the failing case. The reconstructed face puts the eye inside. Require a placed refusal naming `cab.seat_down_m` and `draw 3`. The front and rear cases also exercise the combined back and forward extremes respectively.

Use an independent vertex calculation in the test. Walk the adjacent representable values, reflect the lateral case for the right face, and exercise corresponding interior boxes and exterior glass. Prove the failing examples are red with the nominal calculation once the new schema is admitted.

Reuse `bad_cab` at `params_tests.rs:1182–1205` for semantic failures through TOML, `Sim::new_on`, a recomputed-checksum snapshot and atomic restore. Exercise the passing neighbours through admission and snapshot round trips. Test malformed encodings separately.

Update `without("[cab]")` to remove every child table. Scope the existing `trim` replacement to the exterior test part. Give the earlier single-eye rounding fixtures zero travel and an unobstructed test interior where necessary. Preserve their original refusal and neighbouring passing cases.

### Acceptance 2 — placement and variants

Extend `the_cab_is_placed_in_the_same_frame_as_the_eye` (`C/tests/drawn.rs:301–377`) and `variants_keep_the_same_cab` (`params_tests.rs:1417–1436`).

Use independently authored expectations for every role, centre, half size, inset, panel, wheel and limit.

| Vehicle | Eye | Panel centre | Wheel centre | Tilts |
|---|---|---|---|---|
| Sedan and manual | `[-.37,.62,.55]` | `[-.37,.36,-.11]` | `[-.37,.37,.13]` | 10°, 20° |
| Three-axle | `[-.55,1.30,-3.17]` | `[-.55,.96,-3.67]` | `[-.55,.99,-3.47]` | 15°, 40° |

Check the ten and eight declared parts respectively, the truck's two `0.33` m front insets and the positive tilt convention.

In a test-only sedan, give the dashboard front/rear/side insets **`0.03/0.07/0.02`** and travel up/down/forward/back **`0.04/0.05/0.09/0.07`**. Carry this exact case through acceptance 3. The stock examples alone cannot detect rear/side swaps.

Select the sedan's existing test variants and the truck's `standard` and `slow` variants (`params_tests.rs:99–130`, `C/tests/vehicles/three-axle.toml:173–211`). Add a test-only pair of valid steering/drivetrain variants for the manual fixture. Prove the selected tables actually differ while raw and placed cab geometry stays equal. Repeat after snapshot restoration. Keep `drawn_alone` passing.

### Acceptance 3 — end to end and refusal

**Transport and bridge**

- `P/src/lib.rs:678–711,778–843,1071–1099` — codec round trip, absent and present interior, malformed counts and role tags, prior protocol prefixes and damaged messages.
- `S/src/convert.rs:673–798` — extend `the_welcome_sends_what_the_vehicle_draws` with exhaustive role mapping, all three fixtures, independently calculated radians and the largest description.
- `S/tests/axles.rs:203–355,420–450` — use real encoded hello/welcome messages. Compare all fields, including the distinct-inset case. Hosts differing only in interior must send different welcomes and identical state payloads for all six looks, removing only the protocol prefix. Preserve starter measurements.
- `G/game/tests/vehicle_model.gd:15–24,273–348,351–443,462–478` — extend `vehicle_model.tscn` with all three fixtures and independent expected dictionaries, including the distinct-inset case. Check nested-copy mutation and reread, mirrorless complete cab, fallback, stop, malformed restart and successful replacement.
- Check `instruments.gd`'s authored `PANEL` against 568:190 in the scene. The core fit test and this agreement test must remain independent of resize and compact-layout behaviour.
- Change one interior field at a time. Verify model identity, camera transfer, preserved view, old-node release after the frame and unchanged exterior drawing. Retain name-only and class-only reuse.

First demonstrate the missing getter, then the failure to replace an interior-only changed model before extending the comparison.

**Recording compatibility**

Extend `S/tests/replay.rs:578–658,668–822`. Create valid alternatives differing separately in each travel distance, part role/order/count/position/size/inset, panel and wheel fields. Choose edits with margin, such as a centimetre of translation or one degree of tilt. Assert the intended converted values actually differ and the remaining description agrees after normalizing the intended change.

Exercise combined class and mirror differences. Retain positive name, engine and grip cases.

`refuses_both` currently reaches only `paused=false`. For each offered configuration, record the replay and checkpoint, then call `check_refusal` for **each** of `Control::Restore` and `Control::PlayReplay`, with **both** `paused=false` and `paused=true`.

Require exactly one correctly labelled `Declined`, unchanged nonzero epoch, pause state, snapshot, checkpoint and replay bytes. Advance against an untouched twin with pending reset, look, starter, held controls, hazard and ignition presses. A paused host must stay still until resume. Compare tick 2 and the subsequent saved history.

**Version and nested recording tests**

Add the immediately preceding protocol and snapshot to existing refusal lists. Update histories and explicit pins in `C/src/snapshot.rs:182–194`, `C/src/tests/starting.rs:436`, `S/tests/axles.rs:291–314`, `S/tests/replay/start_recording.rs:323–355`, `S/tests/replay.rs:710–765` and `P/src/lib.rs:1071–1099`.

Test previous-format snapshots with the current build identifier inside a checkpoint and at replay ticks 0 and 300, repairing outer checksums. Separately inject a valid changed interior into a later key frame, re-encode lengths and checksums and require the tick-300 divergence diagnostic from `C/src/replay.rs:296–330`. Verify atomic refusal.

### Acceptance 4 — provenance, independence and measurements

Extend `C/tests/data_provenance.rs:140–161` to check the interior's own provenance block in every file, independently of adjacent sources.

Extend `C/tests/drawn.rs:109–178,180–207,217–299`. Compare 600 identical driving ticks with and without drawing under the shoulder-only preset, and with two different valid interiors under the ordinary preset. Compare vehicle, controls, events, ordered faults, attempt, finish and stop signal. Preserve the ordinary preset's refusal of the mirrorless fallback.

Keep byte assertions red until measurements account for every difference.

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

Run the release measurement three times per build. Report medians and ranges for quiet and shipped traffic, bytes per minute and hour, first eviction tick, actual retained ticks and minutes after another 900 ticks, held and file bytes, verification cost, median and worst step times (`S/tests/recording.rs:94–242`).

The previous measured reference is 991,500 quiet ticks and 319,500 traffic ticks, or 275.42 and 88.75 minutes. Report fresh results and explain the change against key-frame growth. Preserve the interval and bound.

### Recorded drives

I ran the existing `sim-headless` with `--check` over all **42 drives, 89,425 ticks**. All passed.

| Set | Drives | Ticks |
|---|---:|---:|
| Requested original suite | 38 | 86,725 |
| Starter additions | 4 | 2,700 |

The original 27 match the historical table. Two subsequently archived scenarios already differ. `district-contact` has 4,335 ticks with contact and finish at 4,089. `district-route-traffic-clean` has 17,080 ticks and finishes at 16,989. Preserve these differences exactly across this change.

Use the [T-2151](http://127.0.0.1:4400/t/T-2151) baseline at `R/reviews/T-2151/baseline/baseline.py:24–98`. Derive the new table privately because the script writes beside itself.

From the repository root, before editing:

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

Also run both historical comparison scripts against both captures, including the [T-2202](http://127.0.0.1:4400/t/T-2202) additions at `added-T-2202/added.py:34–50`. Keep their expected nonzero diagnostics and require identical differences. Never rewrite their tables.

Require the same sorted scenario set and compare every CSV row, selector, ordered fault and points, finish, stop signal and `final_tick`. Exclude only the terminal `state_hash` value (`S/src/bin/sim-headless.rs:120–177`). The historical path hash omits selector and its comparison omits the final record. Attach raw captures, comparison output and per-drive hashes for the 38 and the four additions separately.

### Rust regressions

From `G`:

```sh
cargo test --locked --workspace --no-fail-fast
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
```

### Game regressions

Run the complete [headless matrix](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/checks.md) at lines 45–139 and 208–225 serially before and after. Include engine start, drawing at 30 and 120, camera epochs, instruments, traffic, wheels, menu, settings, controls, help, replay and fault cases. Run controls with seed `194180` and a fresh seed.

Regenerate the row and contact recordings for each build. Run both [screen checks](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/screen-checks.md) at lines 24–48 with seed `2327`, including all thirteen sizes. Run `picture_output` with `--case=files` and its two expected launcher failures.

Follow `G/game/tests/route_display_queries.gd:1–8` for ordinary and `test-support` runs. Capture the ordinary pre-change trace, regenerate inputs after the build, compare the final ordinary run using `--baseline`, and leave the ordinary bridge installed. Protect player files and serialize the fixed smoke recording.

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

Require matching verified counts for `SCREENSHOTS OK` and `PICTURE OUTPUT OK`. Inspect the manifests and compare `view-driver.png`, `vehicle-three-axle-side.png` and `vehicle-three-axle-rear.png` at both resolutions (`G/game/tests/picture_output.gd:24–66`, `G/run.sh:20–71`). No visual change is expected from this task.

The preceding window attempt aborted with exit 134 while locked (`R/work/T-2259.md:22`). Record unavailable comparisons explicitly as skipped, with the command and reason.

## 6. Documentation

Measured again using the tracker's `pageSize` on the body returned by `splitFrontmatter` (`K/packages/core/src/docshape.ts:39,833–849`, `K/packages/core/src/markdown.ts:14–20`). The limit is **20,000 characters per page**.

All paths below are under `D`. Sizes and SHA-256 prefixes are current.

| Page | Characters | Change | SHA-256 |
|---|---:|---|---|
| [modules.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/modules.md) | 16,044 | Lines 170–218, placement and bridge contracts | `e607acab884d413c` |
| [system-model.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/system-model.md) | 19,894 | Replace the rule 5 test listing at 126–129 to include interior refusal | `c69e5676a0873ba6` |
| [sim-vehicles/README.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-vehicles/README.md) | 19,412 | Lines 231–236, complete drawing and compatibility | `dd2524df842a097b` |
| [sim-vehicles/description.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-vehicles/description.md) | 19,061 | Lines 50, 121–181, 223–230, 258–271, schema, rounded clearance, panel ratio and source, fixtures and costs | `7ddfd5754c1cee26` |
| [sim-core/README.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/README.md) | 19,750 | Lines 85–86, 157, 195–201, snapshot and compatibility | `088da2df521dce29` |
| [sim-core/messages.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/messages.md) | 10,283 | Lines 47–54, 67–86, protocol, full field contract and byte comparison | `09c2e1604426466c` |
| [sim-core/recording.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/recording.md) | 9,766 | Lines 60–62, 91–141, correct stale format 13 and replace measurements | `2663f1231ecc31af` |
| [sim-game/README.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/README.md) | 19,345 | Lines 138, 188–190, getter and drawing lifetime | `497882e57971c545` |
| [sim-game/drive.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/drive.md) | 19,894 | Replace lines 72–74 with concise accessor and clearing behaviour | `30048e690437022b` |
| [sim-game/checks.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/checks.md) | 19,777 | Replace the vehicle-model row at line 107 | `c30d9eabf8a2374e` |
| [sim-game/screen-checks.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/screen-checks.md) | 8,240 | Regression reference only | `bda2a82d0f1bb37d` |

Keep the full wire table on the messages page and link to it. Replace overlapping prose on tight pages. Remeasure after all concurrent edits. Preserve generated blocks.

Add task links for `#the-driver-s-cabin`, its examples and fallback, `#what-the-game-is-sent`, `#recording-compatibility`, `#acceptance-criteria`, `#performance-notes`, `#authorization-notes` and `#boundaries-note` using the tracker's headings (`R/reviews/T-2260/plan-1.context.md:1386–1405`). Add actual code and test paths. No public page or new design is required.

Run `project-tracker/track docs touch T-2260 tech <page>` for every changed page. From the repository root, run the full docs lint (`K/scripts/docs-lint.ts:1–13`) and registry checks.

```sh
(cd project-tracker && nix develop .. --command node --import tsx scripts/docs-lint.ts)
project-tracker/track check --no-git
project-tracker/track check
```

Record pre-existing failures separately. Attach red/green evidence, measurements, drive comparisons, game results and explicit skips to the three-part handoff.

## 7. Risks and unsettled questions

1. **Placed rounding.** The reviewer's counterexample is confirmed. The shared reconstructed-edge calculation and seed-2260 regressions address the class. Reject a build that still uses nominal insets for placed clearance.
2. **Converted equality.** Raw edits can round to the same welcome value. Assert every intended mismatch after conversion, including radians and travel limits. Preserve ordered equality and the existing name exception.
3. **Concurrent work.** The next version numbers, byte measurements and remaining page budgets depend on build order. Recheck all three against the integrated predecessor. Preserve neighbouring drivetrain and observation fields and their tests.
4. **Fixture edits.** Broad substitutions can alter interior `trim` or remove required cab children. Isolate edited tables and require the intended diagnostic.
5. **Evidence.** Prebuilt results establish a useful reference. They cannot establish the previous planner's execution environment or replace fresh paired builds. Keep explicit records of versions, commands, timings and unavailable window checks.

**No unresolved product or technical decision blocks this plan.** The physical panel ratio is accepted. Cabin appearance, seat controls, mirror rendering and local camera preferences remain outside this delivery.

## 8. Source fingerprints

SHA-256 first 16 hexadecimal digits, recomputed from the checkout during this planning run. Documentation fingerprints are in section 6. The proposed new `C/src/vehicle/cab.rs` has no preimage.

```text
c6c485c020233ca0  AGENTS.md
fd160f35c7462881  R/tasks/T-2260.md
790cfaf584f6c999  R/work/T-2260.md
a816a33a17a2c4a8  R/tasks/T-2258.md
242d5e41b3e10483  R/work/T-2209.md
984e57f8bbf5c368  R/work/T-2259.md
38c482822cb51df9  R/tasks/T-2205.md
573c68531188ab50  R/work/T-2205.md
944463afe0a02c64  R/work/T-2222.md
a5846608720ccca3  R/tasks/T-2261.md
343891dd21ed7d3b  R/work/T-2206.md
b8b0d58bc4aee201  R/work/T-2261.md
53b3d5727a968047  R/areas.yaml
d3e12ecf64c89563  R/reviews/T-2206/plan-1.md
a2f4843979888f1e  R/reviews/T-2261/plan-1.md
3e710f99517af397  .git/claude-handover-2026-12-06/sim-extra/T-2260/plan-1.md
3e710f99517af397  R/reviews/T-2260/plan-1.md
b7a91743f47f8ee8  R/reviews/T-2260/plan-1.context.md
3fe4213a238141dc  R/reviews/T-2260/plan-1.answer.json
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
1d4c39c35a289de0  G/Cargo.lock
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
f0eea4ec53e160c7  C/src/rules.rs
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
6d6c5ba5806598e8  G/game/car_model.gd
9f237278eaa934ab  G/game/instruments.gd
84f23be3a907d579  G/game/tests/vehicle_model.gd
f557b5a8cf93a454  G/game/tests/vehicle_model.tscn
069ea231330b02a7  G/game/tests/route_display_queries.gd
5a62a373fef7d423  G/game/tests/picture_output.gd
68efed5eba0036e2  G/game/tests/picture_output.tscn
```

Local preflight artifacts, recorded separately from source:

```text
562e04b559bdd3e8  G/target/debug/sim-headless
fc38b62172913592  G/local/worlds/district.network
6341012952a121a3  G/target/debug/deps/drawn-9dd7738a2ba8a313
466935fee6de782c  G/target/debug/deps/axles-5f2446e4aefec3cd
9b196bffb88df3a3  G/target/debug/deps/sim_server-26db05810c23081b
```

This planning run made no checkout changes, performed no build and used no network. The numerical reproductions and prebuilt-binary checks were read-only. Plan review, implementation, paired measurements and game execution remain for the subsequent sessions.