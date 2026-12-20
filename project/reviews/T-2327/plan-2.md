# T-2327 plan 2

## What changed from plan 1

I accept both disagreements and all five missing items in `project/reviews/T-2327/plan-1.answer.json:1`.

- Require a rendered three-line contact explanation at **every size, both interface choices, both speed units, in replay and after take-over**. Check the natural layout first, then constrain the real explanation where necessary.
- Restore both traffic window regressions, protect their existing fixed-path evidence and require fresh results.
- Specify the `game/ui_layout` contract and the task's code and test links.
- Carry the simultaneous long-binding fixture through driving, fault review, replay and take-over. Make its fit at the minimum size an early feasibility check.
- Add a paused resize case to the existing instrumented route check. Hold STOP and the fault list open together before choosing a row.
- Extend invalid-setting, restart and capped-scale tests. Measure actual transformed text, including the in-tree instrument cluster, and record independent answers for the blind picture reading.

The remaining review risks are addressed in the corresponding design and verification sections below. I rechecked all 69 file hashes from plan 1. They still match.

This is a read-only plan. No files were changed, builds run or network requests made. A separate `project-tracker/bin/plan-review` run must return `build`, and that verdict must be logged before implementation.

## 1. Still needed

[T-2327](http://127.0.0.1:4400/t/T-2327) is **still needed as written**. All four acceptance items remain open. There is no linked spec or design prerequisite (`project/tasks/T-2327.md:17–30,55–68`, `project/work/T-2327.md:5–9`).

I inspected the three saved 960×540 pictures listed in §8. The contact panel covers the help and speedometer, the forward-parking goal loses text at the right edge, and the Controls refusal screen loses its heading and footer. The first two failures also appear in the work logs of [T-2279](http://127.0.0.1:4400/t/T-2279), line 19, and [T-2265](http://127.0.0.1:4400/t/T-2265), line 22.

The existing checks explain the gap. `tests/contact_details.gd:164–181` checks individual enclosure, `tests/practice_profile_text.gd:24–39` hides competing labels, `tests/drive_help_bindings.gd:38–50` checks help with the list closed, and `tests/menu.gd:1153–1158` constructs a reference window around the headless viewport.

**The failure class is independently positioned content competing for the same space.** Allocate that space together and walk combinations of content and dimensions with a reproducible seed, following [the system model](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/system-model.md), lines 273–277.

Paths below are relative to `driving-simulator/`, with game scripts relative to `game/`, unless otherwise qualified.

## 2. Supported sizes

Put one machine-readable Markdown table on the [Settings page](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/settings.md). Each row has an identifier, backing-pixel dimensions, display-scale condition, exact ratio, reason, source and date. The check reads this table directly. The shipped game has no documentation dependency.

| Backing pixels | Ratio | Reason | Source and date |
|---|---|---|---|
| 960×540 | 16:9 | Proposed minimum, both reported failures | Saved pictures and work logs, 2026-12-13 |
| 1280×720 | 16:9 | Reference window, native 1× comparison | `project.godot:13–20`, Mac M4 Pro run in `PROGRESS.md:1285,1316–1319`, 2026-11-15 |
| 1920×1080 | 16:9 | Common desktop resolution | October 2026 Steam survey, 50.23% of sampled primary displays, repository research fetched 2026-11-15 |
| 3840×2160 | 16:9 | Twice the dimensions of 1080p, large-window scaling | Task, 2026-12-13 |
| 1280×800 | 16:10 | Laptop shape at reference width | Task, 2026-12-13 |
| 1440×900 | 16:10 | Larger laptop, fractional scaling | Task, 2026-12-13 |
| 1024×768 | 4:3 | Narrowest requested aspect | Task, 2026-12-13 |
| 1500×1000 | 3:2 | Taller window, fractional scaling | Task, 2026-12-13 |
| 2560×1080 | 64:27 | Commercial “21:9” ultrawide | Task, 2026-12-13 |
| 2520×1080 | 21:9 | Exact requested aspect | Derived from 21:9 at 1080 high, 2026-12-13 |
| 1600×720 | 20:9 | Short landscape phone shape | Task, 2026-12-13 |
| 2400×1080 | 20:9 | Same phone shape at 1.5 times the dimensions | Task, 2026-12-13 |
| 2560×1440 @2× | 16:9 | Same logical client area as 1280×720 @1× | Derived density pair, 2026-12-13 |

The task source is line 61. The Steam source is `research_notes/Driving simulator overview research/engine_rendering_platforms.md:3,215–216,238`, a voluntary PC survey. [D-0166](http://127.0.0.1:4400/decisions#D-0166), lines 6–15, establishes Mac development, Android emulator work now and real-phone measurements later. It supplies no display dimensions.

I found no independent repository survey establishing the other exact dimensions or their prevalence. Record those as grade D coverage choices.

Support landscape client areas of at least **960×540 backing pixels**, including intermediate sizes. Set the desktop player's minimum client size in the window system's corresponding units. If a platform forces a smaller positive drawable area, fit the minimum layout uniformly inside it and document that the readability floor no longer holds. Defer layout while minimized or without a drawable area.

## 3. Design

### One layout for the 2D interface

`main.gd:700–715,797–857` fits two labels independently, gives the goal a width of 960 starting at x=24, places following lines at fixed heights and anchors the 568×190 cluster. `fault_list.gd:18–43` independently requests a 760-wide panel at (24,150).

Add `ui_layout.gd`, a `Control` under the existing `CanvasLayer`. Main constructs its existing controls under this root, retaining references, signals, the shade immediately before the menu and the menu last. Main supplies content. The layout owns available space, scale and placement. Leave the 3D viewport and project stretch mode unchanged.

Read the window, viewport, drawable dimensions and native display scale. Recompute on resize, DPI change and movement between displays. Convert backing pixels to viewport coordinates once when applying the root transform.

Proposed sizing rule, with `P` the backing size, `d` the native display scale and `m` the requested multiplier:

```text
capacity  = min(P.x / 960, P.y / 540)
automatic = max(d, min(P.x / 1280, P.y / 720))
scale     = min(capacity, automatic * m)
layout    = P / scale
```

Automatic uses `m = 1`, Larger uses `1.2`. At the minimum both give 1. At 1280×720 @1× and 2560×1440 @2×, Automatic gives 1 and 2, Larger gives 1.2 and 2.4. The preference remains saved when available room caps the transform.

Use **11 physical pixels minimum nominal font size** on supported windows, based on `main.gd:710–715` and `instruments.gd:97–104,120–147`. Measure effective font size after transforms, glyph bounds separately, and native raster quality in the pictures.

Preserve the existing 64×64 headless startup convention. In that initial synthetic case retain scale 1, the actual viewport-sized shade and centred reference menu sizing. An explicitly supplied headless window size must exercise the real layout. Keep the existing assertions in `tests/menu.gd:1067–1085,1153–1158`, `tests/controls.gd:601–647` and `tests/settings.gd:1073–1096`.

### Allocate space by measured content

**First establish feasibility at 960×540.** The current ordinary anchors leave 330 logical pixels for help. [T-2265](http://127.0.0.1:4400/t/T-2265)'s work log, line 17, measured 330×324 at 13 pixels for its long assignment. The simultaneous fixture is considerably longer. Measure its complete text, the replay line, hint, task, contact and minimum cluster before settling the narrow arrangement.

- **Ordinary driving.** Replace `_fit_task` and `_fit_help` with a measured layout pass. Wrap each visible line within its assigned width and advance by its actual height, including spacing and outline. Reserve the route instruction, STOP and instruments before placing help. Keep preferred font sizes where they fit. Preserve the reference cluster offsets, help's 24-unit gap and STOP anchors in the ordinary arrangement (`tests/settings.gd:1073–1096`, `tests/drive_help_bindings.gd:38–50`).
- **Fault review.** Give the list a constrained rectangle. Measure heading, explanation and hint before assigning the remainder to whole scrollable rows. Keep `ItemList`, row order, keyboard and pointer behaviour, selected index and `selected(index)` and `chosen(index)` signals. Account for the scrollbar and multiline rows. Keep the entire selected row, explanation and hint visible together, including both contact speeds (`fault_list.gd:47–95`).
- **Wide review.** Put the list beside a clear projected map region. Allocate separate space for the drive lines, cluster and help.
- **Narrow review.** Place the short list below the projected map focus. Start with an upper area for wrapped drive lines and the cluster, a clear middle area for the map and urgent warning, and a lower area for help and list. When help needs more height, let its left column extend upward and allocate the other controls in the remaining width. Choose between these arrangements by measured fit. Reserve the selected pin's projected bounds and STOP independently. Closing restores ordinary geometry.
- **Menus.** Adapt `menu.gd:79–138,146–208,376–404,412–476` to live logical dimensions. Reserve margins, heading, note, keys and scrollbar first. Recompute wrapping widths, title/value clearance and volume-bar room. Shrink and recenter after resize. Bring the focused row, its heading and detail into view together. Preserve listening, refusal messages, focus and input ownership.

If neither narrow arrangement accommodates the measured simultaneous fixture at the floor, record the offending strings, requirements and rectangles and invoke the content decision in §7. Never silently omit bindings, truncate required information or lower the floor.

Coalesce invalidations from content, visibility, selection, theme, unit, binding, preference or dimensions. Reserve room for changing numeric fields so a new tick alone does not force full layout. Reuse valid measurements. Check convergence after Godot's containers settle, with a bounded wait.

Update the physical-coordinate expectations in `main.gd:1324–1369` for the transformed logical anchors. Preserve the existing full-screen, windowed, toggle and vsync guards, picture names and counts. Treat `NOT AS ANCHORED` as a failed regression.

### Graphics setting

Insert this row before Quality in `data/settings/settings.csv:37–45`:

```csv
graphics,ui_scale,choice,auto,auto larger,,,
```

Update the provenance comment at lines 19–29 with the new choice's source, project licence, date and grade D.

Add `settings.graphics.ui_scale`, its `.what`, `.auto` and `.larger` texts in `data/text/texts.csv:149,165–166,189–203`. Show **Interface size**, **Automatic**, **Larger**, the room limit and the actual Left/Right and D‑pad controls in the row detail. Enter, Space, A and click retain their existing cycling behaviour (`data/settings/controls.csv:59–64`, `settings_menu.gd:64–110,139–157`).

Use the version-1 store, validation, Defaults and `changed` signal (`settings.gd:19–24,68–148,174–191`). Empty preset columns leave Quality's five values independent.

Extend `settings_engine.gd:25–29,82–106,148–161` through `OWN`. Main supplies the UI root before `apply_own` (`main.gd:179–199`). Apply the preference through a narrow method and report requested choice and effective scale through `read()`. Apply on startup, while paused, on Defaults and immediately after a change. Leave `graphics.scale` and `scaling_3d_scale` independent.

### Camera measurements

For every matrix entry and both choices, hold an ordinary drive state and measure the angle between `Camera3D.project_ray_normal` at the two horizontal edges of the viewport's centreline. Record backing dimensions, viewport, projection, `keep_aspect`, vertical setting and measured horizontal angle.

For height-preserving perspective, compare against `2 atan(tan(vertical/2) × width/height)` within 0.1°. I recalculated these **targets**, pending runtime measurement.

| Ratio | Behind, 70° | Driver, 75° |
|---|---:|---:|
| 16:9 | 102.45° | 107.51° |
| 16:10 | 96.50° | 101.67° |
| 4:3 | 86.07° | 91.31° |
| 3:2 | 92.81° | 98.03° |
| 64:27 | 117.86° | 122.40° |
| 21:9 | 117.06° | 121.63° |
| 20:9 | 114.54° | 119.22° |

Measure the orthographic top camera's visible horizontal span separately. Exclude the construction camera at `main.gd:1242–1249`. Preserve the camera choices, eye, pose, projection and FOV at `main.gd:718–746,754–769`, under [D-0185](http://127.0.0.1:4400/decisions#D-0185), lines 20 and 30, and [T-2263](http://127.0.0.1:4400/t/T-2263), lines 62–65.

## 4. Boundaries, performance and security

[The module map](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/modules.md), lines 44–46,182–210,223–230, and [D-0098](http://127.0.0.1:4400/decisions#D-0098), lines 26–37, require explicit replacement boundaries.

### Contract — game/ui_layout

- **Owns** the 2D root, conversion between backing and logical dimensions, scale, placement and invalidation.
- **Exposes** `set_ui_scale(choice: String)`, effective scale and logical size readings, and a placement pass consuming visible `Control` references, measured content and a reserved map `Rect2`. Main supplies these after constructing the HUD.
- **Depends on** Godot `Window`, `Viewport`, `Control`, `Vector2`, `Rect2`, transforms, font and theme metrics, and the geometry interfaces of menu and fault list.
- **Must never know** `SimBridge`, route queries, fault judgement, replay timing, vehicle state, settings files, action bindings or text keys. Main remains responsible for the meaning and visibility of content.
- **Replacement** must reproduce scaling, containment, clearance, input coordinates, focus, ordinary anchors and stable selection without altering the drive.
- **Enforced by** the new screen check, existing menu, settings, controls and drive-help checks, and instrumented route check. Review enforces dependency direction.

Put this contract on the Menu capability page and link it from the game overview.

The menu and fault list own their internal geometry and existing signals. The settings engine consumes only the preference application and readback interface. The store remains independent of nodes and rendering. The check owns its geometry observations and evidence files.

The sole stored addition is an optional settings key. Old files default to Automatic. No settings-version, recording, simulation-data or protocol migration. Blast radius is the game's 2D presentation, Graphics page, checks and documentation.

Preserve `main.gd:285–295,329–403,493–604,658–698,1042–1094`. Resizing must never refill a list, select a row, rebuild marks, send extra input, advance the simulation, change the route answer or request it again. Keep the epoch and camera behaviour, practice reminder, assigned names, replay lead and contact speeds delivered by the concurrent work.

**Performance.** Layout cost is proportional to changed controls and measured text. Opening the list retains its existing linear cost in fault count. Resizing reuses row metrics and the selected content wherever possible. No per-frame tree walk, retained picture history in memory, or work proportional to the world or traffic. Measure layout passes and elapsed time while stationary, moving, paused and resizing. Verify that stationary layout settles and repeated resizes accumulate no deferred work. Record machine, command and date.

**Security and privacy.** Only the local player changes preferences. No new permission, network, telemetry or dependency. Preserve input capture and safe file handling. Checks use `LocalHome.inside()` (`local_home.gd:14–17`), fresh direct children of `local/checks/`, reject links and reused output directories, and use in-memory or isolated settings and replays. Verify the player's files before and after, following `tests/picture_output.gd:163–179` and `tests/route_display_queries.gd:112–139`. Keep logs and answer manifests local. Give the reader only neutral picture files.

## 5. Tests and evidence

### Red first

After the recorded build verdict, recheck §8 against the shared checkout. Capture the unchanged drive and route baselines before production edits. Add `tests/screen_sizes.gd` and `tests/screen_sizes.tscn` with a regression case that works against the current game without requiring the new preference or layout module.

Run three independent 960×540 cases, collecting failures so none masks another.

1. Start `bay_forwards` with goal and help visible. The current goal requests an end at x=984. Require its rectangle and last rendered glyph to fit.
2. Open the recorded contact at its accepted tick with help and instruments visible. Require separate failures for intersection with the help and the cluster.
3. Enter Controls listening and refusal. Require the heading, focused row, note and footer inside the window.

Retain the failing diagnostics and repeat unchanged after the fix. A failed import, missing replay or missing setting does not establish a red geometry case. Separately demonstrate the missing setting and engine reading before adding them.

### AC1 — one matrix

Parse the Settings table once. Validate schema, unique identifiers and dimensions, positive values, exact ratios, dates, sources, required coverage and the native-density pair. Reject malformed, duplicate and removed rows using temporary copies.

Exercise either side of the minimum, fractional scales, grow–shrink–restore, and a seeded resize/content walk. Default to `--seed=2327`, allow replay with another seed and print it on failure.

### AC2 — every screen and actual rendered geometry

Walk all 13 rows under Automatic and Larger. Supply the headless density through the layout's metric input. Set the real headless window size before opening the game, confirm the viewport and wait for stable layout. Use the real scene, bridge, keyboard, gamepad and pointer routing.

Cover the following at each entry and choice.

- Main, mode, vehicle, pause, Settings and every settings page. Focus every row, including scrolling, headings, long notes, Defaults, listening, refusal, long assignments and Back.
- All nine exercises in `data/modes/modes.csv:1–4`, including both street modes, long goals, the practice reminder, instruction, messages, looks, STOP, replay time, enabled and hidden help, and both speed units.
- Empty and multiple-fault lists, changing selection, unavailable and shortened replay lead, loading, replay, take-over and resizing while each is open. Follow `tests/row_gone.gd:67–115,161–173` and `crates/sim-server/examples/replay_after_a_fault.rs:12–55`.

**Three-line contact.** Generate the real recording with `crates/sim-server/examples/contact_replay.rs:11–65`. Use `tests/district_contact.toml:1–9` and the transition sequence in `tests/contact_details.gd:44–87,131–211`.

For every size × preference × unit × phase, **104 combinations**, require the following.

1. Reach the accepted epoch and contact tick. Select the unit before opening. Inspect the first fresh explanation before any forced refill.
2. Compare both recorded `f32` speed bit patterns with `contact.txt`, independently format the two speeds and check the complete explanation, including its explicit newline (`fault_list.gd:62–70`, `data/text/texts.csv:85–86,102`).
3. Check natural layout and its actual line count. If it differs from three, additionally constrain the explanation column through the same production placement path. Choose the width using the real font and text so the explanation wraps twice and the speed line once. Keep the window, scale, content and selected state unchanged.
4. After settling, require `get_line_count() == 3`, three nonempty rendered glyph bands, complete text and both speeds, no clipping or ellipsis, and clearance from title, selected row, hint, help and instruments. Restore and recheck natural layout. A constrained pass cannot excuse a defective natural layout.

**Simultaneous bindings.** Reproduce `tests/controls.gd:62,731–752` in the new scene. Exercise Right stick press, Kp Multiply and MediaPrevious, then assign `On-screen keyboard` and `trigger_right-` for axes or `right_stick` for buttons to every unfixed action, with F1–F35 on `look_right_shoulder`. Keep the fixture active through ordinary driving, fault review, replay, the watching message and take-over at 960×540 under both choices. Also probe long `fault_list` and `take_over` assignments together.

Compare against the actual input map and declared action order, including unassigned inputs and nonbreaking spaces (`controls.gd:78–102,205–229,325–337`). Use named actions to reach states where the deliberately conflicting hand edit prevents unique physical presses. Reset only after measuring the drive. An overfull result invokes §7.

**STOP and review together.** Follow `tests/stop_sign.gd:19–69` through the real emergency-stop signal and earlier move-off fault. Open the list while STOP is visible. Hold both through settled layout, verify the warning, selected fault, explanation, help, cluster and unobstructed selected map location, then activate the early fault. Verify STOP disappears on the accepted jump and returns at its recorded tick. The existing test chooses immediately after opening.

**Independent geometry verifier.**

- Transform actual controls and text bounds into backing pixels, intersect every clipping ancestor, and check outlines, effective font sizes, missing glyphs, wrapping, ellipses, scrollbar clearance and focused rows. Use `tests/controls.gd:601–647` and `tests/menu.gd:1088–1117,1129–1150`, including the U+2011 fallback.
- For buttons and `ItemList`, use actual content rectangles, style margins, scroll offsets and shaped text. Check the complete selected row.
- Observe the real in-tree instrument drawing with a test subclass that records `_text` calls and calls `super._text`. Allow main to accept that instance before `_build_hud`. Measure the actual transform, baseline, width and clipping of speed, dial numbers, unit, limit, selector and lamp captions (`tests/instruments.gd:28–55`, `instruments.gd:92–161,226–230`).
- Compare independently occupied regions pairwise. Document the permitted nesting of content in its panel, intentional dial artwork and the modal shade/menu over the drive. Unselected rows may scroll out of view. Every row must be fully readable when focused. No general exemption for the fault panel.
- Verify every expected element exists and is visible in the relevant state. Check real pointer targeting after scaling. Fail on nonconvergence. Print case, screen, seed, dimensions, density, preference, epoch/tick where relevant, element names, both rectangles, clipping rectangle and effective text size.

### AC3 — window evidence and independent reading

Use the same table. Capture twelve natural-layout pictures per size covering main, both Graphics choices, Controls refusal, forward parking, a moving route with speed/limit/rebound help, STOP with the list open, multiple faults, and contact in both units during replay and after take-over.

Wait for the requested native drawable dimensions, stable state and `RenderingServer.frame_post_draw`. Use the verified writer in `main.gd:1444–1483` and independently reopen every expected PNG, following `tests/picture_output.gd:52–104`. Reject missing, stale, unexpected or wrongly sized pictures, incorrect states and incomplete runs. Exercise these guards with deliberately bad inputs first.

The existing manifest lacks the limit, selected explanation and assigned help entry. Write a separate answer manifest from the held simulation and input state.

- Record actual window and drawable sizes, scale, transform, camera, epoch and tick.
- Derive speed and limit from `abs(speed_kmh())` and `speed_limit_kmh()`, including absence of a positive limit. Independently convert and round using 1.609344.
- Derive the selected fault's kind, elapsed time, points, tier, explanation and recorded speeds from the bridge, text catalogue and recording. Derive the expected assigned help entry from the input map and control declaration.
- Check the held state before and after capture. Do not use the labels being tested as the expected answers.

A reader who did not build the change receives only shuffled, neutrally named, uncropped pictures. Before seeing any answer, record reader, date, picture identifier, speed and unit, limit, fault row, full explanation including both speeds and an assigned help entry where present. Preserve uncertainty and unreadable text literally. Retain the original transcription and compare it with the independent manifest afterwards.

For the native pair, compare corresponding menu, cluster and text bounds divided by display scale within one display point under both choices. Record actual scale, display conditions and apparent physical size on the displays. A synthetic headless scale or enlarged PNG cannot establish native-density acceptance.

### AC4 — setting and invariance

Extend `tests/settings.gd` additively.

| Existing lines | Additional evidence |
|---|---|
| 203–251,309–329,1127–1197 | Default, exhaustive choice walk and engine readback, including actual root transform, store, file and row. Preserve the existing five-value preset. |
| 401–410,442–473,476–513 | Record under S1 with Larger and 50% 3D resolution. Switch through the paused menu to S2 with Automatic and 100%. Prove the same tick, pose, faults, finish and nearby vehicles. |
| 517–623 | Seed S3 with Larger and 80% 3D resolution. In the restart child set and verify a meaningful 1280×720 headless viewport at density 1 before main starts. Assert the actual 1.2 root transform and independent 0.8 3D scale. |
| 626–649,848–862 | Defaults, older files missing the key, unknown choice and wrong-type values. Invalid stored values read as Automatic and the original file bytes remain unchanged. |
| 1073–1096 | Keep every existing anchor assertion. |

At 960×540 save Larger, verify its capped effective scale, enlarge to 1280×720 @1× and require 1.2 without another preference change. Repeat across density changes. Verify arrows, D-pad, Enter, A and click, including focus and pointer geometry immediately after scaling.

**Paused resize with route counters.** Add a case at the end of `_count()` in `tests/route_display_queries.gd:610–704`, retaining its existing observer, measurement and sweep. Use `_live("district_route", QUIET)` and a real move-off without looking to obtain an active instruction and a fault, following `tests/contact_details.gd:110–127`.

Pause and drain outstanding states with `_settle()` (`tests/route_display_queries.gd:258–315,355–364`). Open the list and wait until the accepted epoch/tick and visible frame agree. Require nonempty markers and an actual route answer before taking the baseline.

Resize through minimum, reference, wide and restored dimensions and change UI scale while paused. At every settled state assert:

- The entire `route_work()` dictionary is unchanged, including plans and every query branch. Make no route getters during the interval.
- The accepted epoch/tick, shown epoch/tick, cached answer and instruction are unchanged.
- `_list_epoch`, `_list_index`, actual selection, focused control, row, explanation, hint and `_top_focus` survive.
- The same marker instance IDs, positions and highlight survive. `training_ground.gd:56–71` rebuilds every marker when called, so identity catches an accidental refill.

Repeat the selection-preservation check with a nonzero selected row in the ordinary multiple-fault case. Keep `test-support` exclusive to the existing route scene.

### Regression commands

From `driving-simulator/`, before the first production edit and again after the build, use fresh result folders. I counted 38 current scenario files.

```sh
set -eu
mkdir -p local/checks

record_drives() (
  out=$1
  mkdir "$out/worlds" "$out/drives"
  nix develop .. --command cargo run -q -p district-gen -- \
    data/worlds/district.toml "$out/worlds/district.network"
  nix develop .. --command cargo build --bin sim-headless
  set -- data/scenarios/*.toml
  test "$#" -eq 38
  shasum -a 256 "$@" >"$out/inputs.sha256"
  for drive do
    target/debug/sim-headless "$drive" --check --worlds "$out/worlds" \
      >"$out/drives/${drive##*/}.csv"
  done
)

before=$(mktemp -d "$PWD/local/checks/drives-before.XXXXXX")
record_drives "$before"
```

After implementation, in the same shell or with the saved `before` path:

```sh
after=$(mktemp -d "$PWD/local/checks/drives-after.XXXXXX")
record_drives "$after"
cmp "$before/inputs.sha256" "$after/inputs.sha256"
cmp "$before/worlds/district.network" "$after/worlds/district.network"
diff -ru "$before/drives" "$after/drives"

nix develop .. --command cargo fmt --all -- --check
nix develop .. --command cargo clippy --workspace --all-targets -- -D warnings
nix develop .. --command cargo test --workspace --no-fail-fast
```

Require byte-identical drive output, including paths, faults, finish, timing and final hashes (`crates/sim-server/src/bin/sim-headless.rs:1–13,87–120`). Never regenerate expectations.

Run all 23 existing headless scenes in [Checks](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/checks.md), lines 42–138, with their documented frame bounds, fresh folders, exit statuses and current-process success lines. Run drawing at both 30 and 120 fps, the picture file-only case and both expected command failures at lines 183–196. Serialize the shared library builds and protect any existing `local/replays/smoke.replay` before smoke.

For the route check, take the ordinary pre-change trace using `tests/route_display_queries.gd:3–6`. Regenerate the input folder after changing the CSVs, since `crates/sim-server/examples/route_display.rs:161–178` fingerprints them. Verify only the intended input differences. Run the full test-support command at lines 7–8, including the new paused case, then the ordinary command with `--baseline="$before_route/files/route-trace.txt"`.

Require `ROUTE DISPLAY QUERIES OK test-support count,measure,sweep` and `ROUTE DISPLAY QUERIES OK ordinary trace,timing`, unchanged library identity during each run and the ordinary getter set restored (`tests/route_display_queries.gd:49–80,145–159,474–485`).

### Exact screen and window commands

Define this Bash helper from the repository root in each session. Run one command at a time with the ordinary bridge.

```bash
cd driving-simulator
unset BRIDGE_FEATURES
mkdir -p local/checks

check_game_scene() (
  set -eu
  scene=$1
  display=$2
  frames=$3
  marker=$4
  shift 4
  run=$(mktemp -d "$PWD/local/checks/$scene.XXXXXX")
  printf '%s\n' "$run"
  case "$scene" in
    screen_sizes|contact_details)
      nix develop .. --command cargo run -q --example contact_replay -- "$run" \
        >"$run/contact.log" ;;
  esac
  case "$scene" in
    screen_sizes|row_gone)
      nix develop .. --command cargo run -q --example replay_after_a_fault -- \
        "$run/after_a_fault.replay" >"$run/parallel.log" ;;
  esac
  options=(--resolution "$display")
  if [[ $display == headless ]]; then options=(--headless); fi
  ./run.sh "${options[@]}" --log-file "$run/check.log" \
    "res://tests/$scene.tscn" --quit-after "$frames" -- \
    --run-dir="$run" "$@" >"$run/output.log" 2>&1
  grep -E "^$marker([[:space:]]|$)" "$run/output.log"
  if [[ $scene == picture_output ]]; then
    grep -Fx 'SCREENSHOTS OK 48 verified pictures' "$run/output.log"
    grep -Fx 'PICTURE OUTPUT OK 48 verified pictures' "$run/output.log"
    if grep -F 'NOT AS ANCHORED' "$run/output.log"; then exit 1; fi
  fi
)
```

Codex runs the first command before and after the fix, expecting the specific failures before it. The second runs the complete headless matrix.

```bash
check_game_scene screen_sizes headless 40000 \
  'SCREEN SIZES OK regressions 1 sizes 0 pictures' \
  --case=regressions --seed=2327

check_game_scene screen_sizes headless 2000000 \
  'SCREEN SIZES OK geometry 13 sizes 0 pictures' \
  --case=geometry --seed=2327
```

Claude runs the following after the build, on an unlocked screen. `matrix` walks the twelve ordinary sizes at observed native scale. `one` and `two` require a real 1× and 2× display respectively. Select the appropriate display before each density command. Reject mismatched native scale or drawable size.

```bash
check_game_scene screen_sizes 1280x720 2000000 \
  'SCREEN SIZES OK matrix 12 sizes 144 pictures' \
  --case=matrix --seed=2327

check_game_scene screen_sizes 1280x720 200000 \
  'SCREEN SIZES OK one 1 sizes 12 pictures' \
  --case=one --seed=2327

check_game_scene screen_sizes 2560x1440 200000 \
  'SCREEN SIZES OK two 1 sizes 12 pictures' \
  --case=two --seed=2327

for size in 1280x720 960x540; do
  check_game_scene picture_output "$size" 30000 'PICTURE OUTPUT OK'
  check_game_scene contact_details "$size" 40000 'CONTACT DETAILS OK'
done
check_game_scene row_gone 1280x720 3000 'ROW GONE OK'
check_game_scene zebra_follows_road 1280x720 600 'ZEBRA FOLLOWS ROAD OK'
```

Inspect the full-screen and windowed readbacks, toggles, help shown/hidden, rebound names and practice reminder. Check the four verified contact PNGs against `contact.txt`, the three rows and two-second lead in `fault-list.png`, and both crossing pictures and stripe directions. Require the documented verified filenames as well as success markers (`tests/picture_output.gd:52–104`, `tests/zebra_follows_road.gd:16–59`, `run.sh:39–71`).

### Exact traffic window commands

Both fixed output locations already contain evidence. Run the following in Bash from `driving-simulator/`, with the screen unlocked, the ordinary bridge, and all other builds and traffic runs idle. The wrapper moves only the six named files, archives fresh results, and restores originals on success, failure or interruption. A pre-existing lock requires investigation before another run.

```bash
check_traffic_windows() (
  set -eu
  unset BRIDGE_FEATURES
  for dir in local local/checks local/screenshots local/measurements; do
    test -d "$dir"
    test ! -L "$dir"
  done
  files=(local/screenshots/traffic-{behind,driver,top,indicator-lit,indicator-dark}.png
         local/measurements/traffic-frames.json)
  for f in "${files[@]}"; do
    test ! -L "$f"
    test ! -e "$f" || test -f "$f"
  done
  run=$(mktemp -d "$PWD/local/checks/traffic-windows.XXXXXX")
  printf '%s\n' "$run"
  mkdir "$run/old" "$run/new"
  lock=local/checks/traffic-windows.lock
  mkdir "$lock"
  started=0
  restore_traffic_files() {
    result=$?
    trap - EXIT
    trap '' HUP INT TERM
    for f in "${files[@]}"; do
      name=${f##*/}
      if [[ $started == 1 && -f $f ]]; then
        mv "$f" "$run/new/$name"
      fi
      if [[ -f $run/old/$name ]]; then
        test ! -e "$f"
        test ! -L "$f"
        mv "$run/old/$name" "$f"
      fi
    done
    if [[ -s $run/original.sha256 ]]; then
      shasum -a 256 -c "$run/original.sha256"
    fi
    rmdir "$lock"
    exit "$result"
  }
  trap restore_traffic_files EXIT
  trap 'exit 1' HUP INT TERM
  for f in "${files[@]}"; do
    if [[ -f $f ]]; then
      shasum -a 256 "$f" >>"$run/original.sha256"
      mv "$f" "$run/old/${f##*/}"
    fi
  done
  started=1
  ./run.sh --resolution 1280x720 --log-file "$run/pictures.log" \
    res://tests/traffic_pictures.tscn >"$run/pictures.out" 2>&1
  grep -E '^TRAFFIC PICTURES OK ' "$run/pictures.out"
  for f in "${files[@]:0:5}"; do
    test -s "$f"
    sips -g pixelWidth -g pixelHeight "$f"
  done
  ./run.sh --resolution 1280x720 --log-file "$run/frames.log" \
    res://tests/traffic_frames.tscn >"$run/frames.out" 2>&1
  grep -E '^TRAFFIC FRAMES OK ' "$run/frames.out"
  test -s local/measurements/traffic-frames.json
  cat local/measurements/traffic-frames.json
)
check_traffic_windows
```

Inspect all five fresh 1280×720 PNGs in `new/`. Confirm behind, driver and top views, braking traffic and the same indicator lit and dark. `tests/traffic_pictures.gd:42–67,139–152` waits up to ten minutes for at least 20 nearby road users and the required braking and indicating vehicles. Its writer does not independently verify the PNGs.

Inspect the fresh report against `tests/traffic_frames.gd:24–31,63–149,185–190`. Require the actual 1280×720 window, machine, date, command, renderer, all three views, positive frame counts, at least 80% counted at 50 or more nearby, `measured=true`, near/frustum statistics and mean, p50, p95, p99 and worst frame times. A timeout, `not measured`, missing view or stale file leaves the regression incomplete. Compare with the prior report under its recorded conditions.

## 6. Documentation

I measured the current bodies with the tracker's `pageSize`. The limit is 20,000 characters (`project-tracker/packages/core/src/docshape.ts:39,833–849`).

| Page | Current | Change |
|---|---:|---|
| [Settings](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/settings.md) | 19,615 | Matrix, minimum, sizing rule, choice, engine contract and costs at lines 38–61,80–90,161–219,286–300. |
| [Game overview](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/README.md) | 19,607 | Update graphics, fixed-size assumptions, layout ownership and check counts at 78,110–118,133–154. Add a concise rule attributed to the task. |
| [Menu](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/menu.md) | 5,651 | Replace the 720 assumption at 36–40, explain resize, focus, input and fallback fonts at 47–49,61–77,90–96. Add `### Contract — game/ui_layout`. |
| [Drive](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/drive.md) | 18,293 | Update lines 195–264 with measured FOV and orthographic span, layout, font floor and review behaviour. |
| [Checks](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/checks.md) | 19,094 | Add screen check and paused route case, link commands, correct line 111 and qualify the 1280-only measurements at 206–208. |
| [Screen checks](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/screen-checks.md) | New | Detailed settings and layout checks, reproduction commands, picture evidence and limits. |
| `driving-simulator/README.md` | 19,076 | Update the Graphics summary and ordinary cluster description at 91–103. |

Move the 3,800-character “What the checks prove” section of Settings, lines 238–284, to the new reference page. That leaves approximately 15,815 characters before additions. Follow [Splitting a page](http://127.0.0.1:4400/docs/page?file=docs/tooling/tracker/split-a-page.md), lines 29–47, using `track docs new --type reference` and `track docs split` for the moved anchor. Update live links. Let the tracker maintain `project/docs-aliases.yaml`.

Update `links.code` and `links.tests` on [T-2327](http://127.0.0.1:4400/t/T-2327) with the actual changed scripts, data and tests. Record each changed tracker page with `project-tracker/track docs touch T-2327 tech <page>`. Recompute sizes and run from the repository root:

```sh
(cd project-tracker && nix develop .. --command node --import tsx scripts/docs-lint.ts)
project-tracker/track check
```

Record actual commands, machine, dates, red and green evidence, remaining limitations and the independent window reading in the work log. Keep acceptance items unticked until their evidence exists. Claude reviews the implementation afterwards.

## 7. Risks and open questions

- **Content and minimum fit.** [D-0186](http://127.0.0.1:4400/decisions#D-0186), lines 18,28,70, fixes the content direction and STOP precedence. [T-2256](http://127.0.0.1:4400/t/T-2256), [T-2274](http://127.0.0.1:4400/t/T-2274), [T-2275](http://127.0.0.1:4400/t/T-2275) and [T-2278](http://127.0.0.1:4400/t/T-2278) own the shared design, on-demand help and message changes, compact instruments and fault-map interaction. This task fits today's information. If the measured simultaneous bindings cannot fit, raise the affected content and layout choice through that shared design before changing visibility, binding limits or typography.
- **Preference and floor.** Automatic/Larger, 120%, 11 physical pixels and the displayed existing settings keys are proposals. The task leaves these precise values open. A dedicated driving shortcut would require an owner choice about binding and conflicts.
- **Hardware evidence.** The unlocked Mac previously reported 3024×1898 in full screen ([T-2262](http://127.0.0.1:4400/t/T-2262), work log line 22). Exact 4K and native 1×/2× availability remain unverified. Record clamped dimensions and leave affected evidence open until measured. Landscape-window coverage makes no real-phone performance or packaging claim. Those belong to [T-2113](http://127.0.0.1:4400/t/T-2113) and [T-2326](http://127.0.0.1:4400/t/T-2326).
- **Existing checks.** Preserve every existing assertion, outcome and regression. The exhaustive settings check needs an additive reading for the new choice. The route check needs an additive counter case. If byte-identical test sources are required, that conflicts with the exhaustive reading at `tests/settings.gd:1141–1197`.
- **Concurrent work.** Recheck affected hashes immediately before editing. Preserve the picture guards, epoch transitions, assigned bindings, practice reminder, lead-in, recorded speeds and route caching from [T-2262](http://127.0.0.1:4400/t/T-2262), [T-2264](http://127.0.0.1:4400/t/T-2264), [T-2265](http://127.0.0.1:4400/t/T-2265), [T-2276](http://127.0.0.1:4400/t/T-2276), [T-2277](http://127.0.0.1:4400/t/T-2277), [T-2279](http://127.0.0.1:4400/t/T-2279) and [T-2280](http://127.0.0.1:4400/t/T-2280). Reconcile intervening edits before applying the plan. Serialize all bridge feature changes and fixed-output runs.

## 8. SHA-256 snapshot

First 16 hex characters, recomputed and rechecked during this run. Proposed new files have no previous hash. The local pictures and traffic report are included to identify the evidence inspected or protected.

`P = project`, `S = driving-simulator`, `G = driving-simulator/game`, `X = driving-simulator/game/tests`, `E = driving-simulator/crates/sim-server/examples`, `D = docs/driving-simulator/sim-game`, `L = driving-simulator/local/checks`.

```text
5605f97e5d6f8a52  .git/claude-handover-2026-12-06/sim-extra/T-2327/plan-1.md
8387e80787319bcc  P/reviews/T-2327/plan-1.answer.json
df5db4bf240c2d2c  P/tasks/T-2327.md
44466b5779c654a3  P/work/T-2327.md
63036b2200878519  P/work/T-2262.md
66450f2e21ec5f06  P/work/T-2264.md
0ec3bbdec142685b  P/work/T-2265.md
24d6f2f750ae4eff  P/work/T-2276.md
703d6ba45b195176  P/work/T-2277.md
23b6eb3973c2bfb3  P/work/T-2279.md
18c95a39d3c3e9a9  P/work/T-2280.md
583c99213a940493  P/tasks/T-2113.md
2627e1df4b972cf8  P/tasks/T-2256.md
004985df37f2a500  P/tasks/T-2263.md
f2f58704778b22d8  P/tasks/T-2274.md
4baaa802f0511957  P/tasks/T-2275.md
4e4477d5eaa9eabb  P/tasks/T-2278.md
a5e00e61f0482aa8  P/tasks/T-2326.md
3a351e70029039ac  P/decisions/D-0098.md
c630f526fbf98d3d  P/decisions/D-0166.md
3ec049be716051d7  P/decisions/D-0185.md
8dcafe55ea54d259  P/decisions/D-0186.md
d6a7f5c4d05aacf6  P/docs-aliases.yaml

d423c6f88957012a  docs/driving-simulator/system-model.md
8d592ecc52860844  docs/driving-simulator/modules.md
c8b4b770a003f71e  D/README.md
ccf1b78b5c576b76  D/menu.md
61ce258ae302c7d4  D/settings.md
6037a136cfb4c338  D/drive.md
dffdae5a886ec755  D/checks.md
1815964301d2dc0e  docs/tooling/tracker/split-a-page.md
ae2a7ef612c02c3c  project-tracker/bin/plan-review
86b746a3ae01d63e  project-tracker/track
45d360bf3a92faf1  project-tracker/packages/core/src/docshape.ts
365b916ef01e2515  project-tracker/scripts/docs-lint.ts

62498e80b0777bc7  S/README.md
4bd6e458753bfd2f  S/PROGRESS.md
92248f8d339e901d  S/research_notes/Driving simulator overview research/engine_rendering_platforms.md
bc21b063514c81a4  S/run.sh
c955e1c75c8d6ba5  S/data/modes/modes.csv
2aa7b9132318163f  S/data/settings/controls.csv
80f8f81285a08a18  S/data/settings/settings.csv
7b54b18e86841ac3  S/data/text/texts.csv
b2143cf3cb958361  S/data/worlds/district.toml
8f4cb072d3c2b7c8  S/data/scenarios/district-contact.toml
3fc97fe716227093  S/data/scenarios/parallel-faults.toml
c834fadccbe5ad64  S/crates/sim-core/tests/texts.rs
bfef682dd824b23e  S/crates/sim-server/src/bin/sim-headless.rs
61e467688b66ac12  E/route_display.rs
5d5957390793c2e6  E/contact_replay.rs
0b7253e6a9e814cf  E/replay_after_a_fault.rs

c01890caaa1d3b14  G/project.godot
6e779dc2fcf6a541  G/main.gd
182b3989c0f1b294  G/main.tscn
860c58811971f43a  G/menu.gd
78f59ef2563611a2  G/fault_list.gd
9f237278eaa934ab  G/instruments.gd
280163c7a42efb26  G/settings.gd
11d28f83614a7c39  G/settings_engine.gd
dd2d49197d405a3c  G/settings_menu.gd
534a6a315070a5cb  G/controls.gd
441bb597f3b107ff  G/training_ground.gd
0dff52984d2aa5d0  G/local_home.gd

21d45df73b4eee32  X/contact_details.gd
dfd37d2c3083fef1  X/controls.gd
1d111c229a078a76  X/drawing.gd
fc91043e0f7fed4d  X/drive_help_bindings.gd
19c9aa0af90b3f01  X/instruments.gd
9e61d33521281540  X/menu.gd
5a62a373fef7d423  X/picture_output.gd
bb37b675d0143a75  X/practice_profile_text.gd
7f61034a5a221698  X/route_display_queries.gd
c0d3e270514854a6  X/row_gone.gd
8d39fb627f681648  X/settings.gd
ae326954f2b49a50  X/smoke.gd
13f5ed39ed24a2aa  X/stop_sign.gd
54c9c475580328af  X/traffic_frames.gd
a64d6d53cca530d7  X/traffic_pictures.gd
4477df582d11f15f  X/zebra_follows_road.gd
798276b78065c493  X/district_contact.toml
b0595d3527fcb61b  X/district_route_quiet.toml
b0ffb273135882d8  X/contact_details.tscn
fe6648e5025291c8  X/drawing.tscn
b8c10c663b0b3f7e  X/paths.tscn
68efed5eba0036e2  X/picture_output.tscn
da51e660a159d9c0  X/route_display_queries.tscn
14864e3ccdb010c1  X/row_gone.tscn
31900aedc3103434  X/settings.tscn
20d63b4f71843433  X/smoke.tscn
8fd3e4b9d6a6100c  X/traffic_frames.tscn
e2c6d27c2e0fdb29  X/traffic_pictures.tscn
ae1fddcb24a61a5d  X/zebra_follows_road.tscn

d23d8bc110a286fc  L/contact_details.fatuOC/pictures/contact-replay-kmh.png
f2c152d653564391  L/T-2276-pictures-960x540.cdb5swph/pictures/exercise-bay_forwards-start.png
817e634b89086be9  L/T-2276-pictures-960x540.cdb5swph/pictures/menu-settings-controls-refused.png
b0749be0eea47581  S/local/screenshots/traffic-behind.png
a7d63e39fb546167  S/local/screenshots/traffic-driver.png
265f40be2327270e  S/local/screenshots/traffic-top.png
33d5eb0622c0b865  S/local/screenshots/traffic-indicator-lit.png
bd817dc218d3484a  S/local/screenshots/traffic-indicator-dark.png
f772d4e779e17d1b  S/local/measurements/traffic-frames.json
```