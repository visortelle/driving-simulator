# T-2327 plan 1

## 1. Still needed

[T-2327](http://127.0.0.1:4400/t/T-2327) is still needed as written. None of its four acceptance items is complete. There is no linked spec, earlier plan or review round (`project/tasks/T-2327.md:17–21,37–48,57–68`, `project/work/T-2327.md:5–9`).

I inspected the saved 960×540 pictures. The contact list intersects both the help and speedometer, the forward-parking goal runs off the right edge, and the Controls page loses its footer. The first two findings are recorded independently in the work logs of [T-2279](http://127.0.0.1:4400/t/T-2279) at line 19 and [T-2265](http://127.0.0.1:4400/t/T-2265) at line 22.

The existing checks explain why these escaped. `tests/contact_details.gd:164–181` checks enclosure of three controls individually. `tests/practice_profile_text.gd:24–39` hides the goal and help. `tests/drive_help_bindings.gd:39–50` checks the help against the instruments with the list closed. `tests/menu.gd:1153–1158` checks a synthetic 1280×720 window.

**The class of failure is independently positioned content competing for the same space.** Fix the allocation rule and test combinations of content and window dimensions, including a seeded walk, as required by [the system model](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/system-model.md), lines 273–277.

Paths below are relative to `driving-simulator/`, with game scripts relative to `game/`, unless otherwise qualified. All measurements and build commands below are proposed work. This planning run made no changes and ran no builds.

## 2. Supported sizes and their evidence

Put one machine-readable Markdown table on the [settings page](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/settings.md). Give each row a stable name, backing-pixel dimensions, display-scale condition, exact ratio, reason, source and date. The new check reads this table directly from the checkout. The shipped game has no documentation dependency.

| Pixels | Ratio | Reason and source |
|---|---|---|
| 960×540 | 16:9 | Proposed minimum. Both confirmed failures, 2026-12-13. |
| 1280×720 | 16:9 | Project default, `project.godot:13–20`. Mac M4 Pro picture run, `PROGRESS.md:1285,1316–1319`, 2026-11-15. |
| 1920×1080 | 16:9 | October 2026 Steam survey, 50.23% of primary displays in its sample. Repository research fetched 2026-11-15, `engine_rendering_platforms.md:3,215–216`. |
| 3840×2160 | 16:9 | Twice the dimensions of 1080p. Large-window and scaling coverage. |
| 1280×800 | 16:10 | Laptop shape at the reference width. |
| 1440×900 | 16:10 | Larger laptop window and fractional scaling. |
| 1024×768 | 4:3 | Narrowest required aspect, little horizontal room. |
| 1500×1000 | 3:2 | Taller laptop shape and fractional scaling. |
| 2560×1080 | 64:27 | Requested commercial “21:9” ultrawide. |
| 2520×1080 | 21:9 | Additional exact 21:9 case, separating aspect from the commercial name. |
| 1600×720 | 20:9 | Short landscape phone shape. |
| 2400×1080 | 20:9 | Same phone shape at 1.5 times the dimensions. |
| 2560×1440 at 2× | 16:9 | Native-density comparison against 1280×720 at 1×. |

For every otherwise undated row, the source is the task's coverage request of 2026-12-13, line 61. The exact 21:9 case and the paired 2× dimensions are this plan's derived choices of the same date. [D-0166](http://127.0.0.1:4400/decisions#D-0166), lines 6–15, establishes Mac and Android targets. It supplies no display dimensions. I found no independent simulator hardware survey in the repository supporting the other exact dimensions or their prevalence. Record those as grade D coverage choices. The Steam result is a dated, voluntary PC sample.

Support landscape client areas of at least **960×540 backing pixels**, including intermediate sizes. Set the desktop player's minimum client size. If the platform forces a smaller drawable area, fit the minimum layout uniformly inside it and document that the readability floor no longer holds. Treat a minimized or unavailable draw surface as pending. Retain the existing headless startup convention until a meaningful viewport is supplied.

## 3. Design

### One layout for the 2D interface

`main.gd:700–715,797–857` currently fits two labels independently, gives the goal a width of 960 starting at x=24, places subsequent lines at fixed heights, and anchors a 568×190 cluster. `fault_list.gd:18–43` independently requests a 760-pixel panel at (24,150).

Add `ui_layout.gd`, a `Control` under the existing `CanvasLayer`. Main constructs its existing controls under this root, retaining their references, signals, the shade immediately before the menu and the menu last. Main supplies the content. The layout owns available space, scale and placement. Keep the 3D viewport and project stretch mode unchanged.

Use one conversion between viewport coordinates and backing pixels. Read the actual window, viewport, display scale and render dimensions. Handle resize, DPI change and movement between displays. Never multiply a backing-pixel measurement by the display scale a second time.

Proposed sizing rule, with `P` the backing size, `d` the native display scale and `m` the player's multiplier:

```text
capacity = min(P.x / 960, P.y / 540)
automatic = max(d, min(P.x / 1280, P.y / 720))
scale = min(capacity, automatic * m)
layout size = P / scale
```

Use `m = 1` for Automatic and `1.2` for Larger. Apply the conversion from backing to viewport coordinates once to the root transform. At 1×, the minimum and reference windows use scale 1. At 1280×720 @1× and 2560×1440 @2×, corresponding layouts have identical dimensions in display points. The larger preference remains saved when room limits its effect.

Use **11 physical pixels minimum nominal font size** on supported windows, including every dial caption. This is a proposed floor based on `main.gd:710–715` and `instruments.gd:97–104,120–147`. Measure the effective font size after all transforms and check actual glyph bounds separately. Check native raster sharpness in the pictures.

### Arrange the existing content

- **Driving.** Replace `_fit_task` and `_fit_help` with a measured layout pass. Give each visible line its available width, wrap long content and advance by its measured height, including outline and spacing. Reserve the route instruction, emergency STOP and lower instruments before fitting the help. Use the existing preferred sizes where they fit. Preserve the reference cluster anchors, 24-unit gap to the help and STOP offsets during ordinary driving (`tests/settings.gd:1073–1096`). Use the existing display settings and rebound names from `main.gd:658–698,1052–1094`.
- **Fault review.** Give the list a constrained rectangle and measure its heading, selected explanation and hint before assigning the remaining height to whole scrollable rows. Keep `ItemList`, its keyboard and pointer behaviour, row order, `selected(index)` and `chosen(index)`. Reserve scrollbar width, allow measured multiline rows where necessary and ensure the complete selected row is visible. Preserve both contact speeds and their explicit newline (`fault_list.gd:47–95`).
- **Wide review layout.** Place the list to one side of the projected map focus, with separate space for the drive lines, instruments and help.
- **Narrow review layout.** Use an upper band with the wrapped drive lines and cluster side by side, a clear central map region, and a lower band with the short list and help side by side. At 960×540 start with roughly 200 units above and 220 below, then allocate by actual measured heights. Fit the selected row, its three-line contact explanation and hint together. Reserve the projected selected location and STOP explicitly. Try the wide arrangement first only when its measured content fits. Closing restores the ordinary arrangement. No hiding enabled help or required readings to pass a check.
- **Menus.** `menu.gd:79–138,376–404,412–476` already provides the scrolling and focus machinery. Calculate its height from the live logical space instead of the project's 720. Reserve margins, heading, note, footer and scrollbar before sizing the rows. Recompute wrapping widths, value/title clearance and the volume bar. Shrink and recenter after a resize. Keep whole row boxes together, including headings and details, and bring them fully into view as focus moves. Preserve listening, refusal messages, focus and input ownership.

Coalesce layout invalidations after content, visibility, theme, unit, binding, selection, scale or size changes. Reuse measured widths and heights while they remain valid. Reserve the changing numeric fields' space so a new tick alone does not trigger a complete layout. Recheck after Godot's container layout settles, with a bounded convergence test.

Update the physical-coordinate expectations in the screenshot readback at `main.gd:1324–1369`. Retain the same anchored geometry at reference scale. Keep the current screenshot names, counts, timing guards and display-mode checks.

### The graphics setting

Insert `graphics,ui_scale,choice,auto,auto larger,,,` before the preset in `data/settings/settings.csv:37–45`. Update its provenance comment at lines 19–29 with the source, project licence, date and grade D for this new choice.

Add the row name, explanation and both values in `data/text/texts.csv:149,165–166,189–203`. Show **Interface size**, **Automatic**, **Larger**, and the actual Left/Right and D-pad controls in the row detail. Explain the room limit. Enter/A and click retain the existing cycling behaviour.

Use the existing version-1 store, validation, per-page Defaults and `changed` signal (`settings.gd:19–24,68–120,124–148`). Leave the three preset columns empty. `settings_menu.gd:64–108` already builds and steps choice rows.

Extend `settings_engine.gd:25–29,82–106,148–161` through `OWN`, with a reference to the UI root supplied by main before `apply_own`. Apply the choice and expose the requested choice and effective transform through `read()`. Keep the existing 3D resolution setting independent. Apply on startup, while paused, on Defaults and immediately after a change.

### Measure the camera

Use the actual behind and driver cameras in `main.gd:718–746` at a held ordinary drive state. For each matrix row and both UI choices, measure the angle between `project_ray_normal` at the left and right edges of the viewport's horizontal centreline. Record the viewport, projection, `keep_aspect`, vertical setting and measured horizontal angle.

For a height-preserving perspective projection, independently compare against `2 atan(tan(vertical/2) × width/height)`, within 0.1°. These are **calculated targets** in degrees, pending measurement.

| Ratio | Behind, 70° | Driver, 75° |
|---|---:|---:|
| 16:9 | 102.45 | 107.51 |
| 16:10 | 96.50 | 101.67 |
| 4:3 | 86.07 | 91.31 |
| 3:2 | 92.81 | 98.03 |
| 64:27 | 117.86 | 122.40 |
| 21:9 | 117.06 | 121.63 |
| 20:9 | 114.54 | 119.22 |

The top camera is orthographic. Record its visible span separately. Exclude the construction camera at `main.gd:1242–1249`. Preserve camera choice, eye, pose, projection and FOV under [D-0185](http://127.0.0.1:4400/decisions#D-0185), lines 20 and 30, and [T-2263](http://127.0.0.1:4400/t/T-2263), lines 62–65.

## 4. Boundaries, performance and security

[The module map](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/modules.md), lines 44–46 and 182–209, and the settings contracts at lines 185–236 establish the boundary required by [D-0098](http://127.0.0.1:4400/decisions#D-0098), lines 26–37.

| Owns | Consumes and replacement contract |
|---|---|
| Game layout and menu geometry | Godot `Control`, `Window`, `Viewport`, `Rect2`, font metrics and existing visible controls. A replacement must provide the same transforms, layout guarantees, input coordinates, focus and visibility. |
| Fault-list geometry | Existing `ItemList`, labels, selected index and signals. A replacement must preserve row identity, explanation, selection and activation. |
| Settings engine's UI application | Existing store `value`, `changed`, and an injected UI root. A replacement must apply and report the same preference without knowing the file, texts, menu or simulation. |
| Screen check and picture evidence | Real game scene, bridge, recorded inputs and Godot drawing measurements. A replacement must retain independent coverage, failure diagnostics and comparable evidence. |

The only stored addition is an optional settings key. Old files default to Automatic. No migration of recordings, settings version, simulation data or protocol. Blast radius is the game's 2D presentation, graphics page and evidence tools.

Preserve `main.gd:285–295,329–372,384–403,493–546,578–605`. Resizing must never refill a fault list from a different epoch, select a row, rebuild marks, send input, advance the simulation, change the route answer or query `route_next` again. The existing camera jump, contact-speed and replay-lead behaviour remains intact.

**Performance.** Layout cost is proportional to the changed text and controls measured. Opening a list retains its existing linear cost in fault count. Resizing uses cached row metrics and the visible selection wherever possible. No per-frame tree walk, retained screenshot history in memory, or work proportional to the world or traffic. Measure layout passes and elapsed time on stationary, moving, paused and resizing runs, recording machine, command and date. Check that stationary frames settle and resizing does not accumulate deferred work.

**Security and privacy.** The player changes only local preferences. No new permission, network, telemetry or dependency. Keep the current safe settings-file handling and input capture. Checks use `LocalHome.inside()` (`local_home.gd:14–17`), fresh direct children of `local/checks/`, reject links and reused output folders, and use in-memory or isolated settings and replay paths. Verify the player's files before and after. Keep manifests and logs local. Give the reader only pictures with neutral names, excluding paths, settings files and answer data.

## 5. Tests and evidence

### Red first

After a separate `project-tracker/bin/plan-review` build verdict is recorded, capture the unchanged drive and route baselines. Add `tests/screen_sizes.gd` and `tests/screen_sizes.tscn` with the original game still in place.

Run the two original 960×540 cases independently and retain both failures.

1. Start `bay_forwards` with goal and help visible. The current goal rectangle starts at x=24 and requests 960 units. Require its text and last glyph to fit.
2. Open the recorded contact at its accepted tick with help and instruments visible. Require separate failures for the list intersecting the help and cluster.

Also demonstrate the Controls footer or oversized menu failure. Collect failures across cases so the first cannot mask the others. A broken import, missing replay or missing new preference does not count as a red layout test.

### Acceptance evidence

**AC1 — matrix.** Parse the settings table once. Validate its schema, unique cases, positive dimensions, exact ratios, dates, source fields and required coverage. Test malformed, duplicate and removed rows against temporary copies. Exercise both sides of the minimum, fractional scales, grow–shrink–restore, and a seeded resize/content walk (`--seed=2327`, overrideable and printed on failure).

**AC2 — all geometry.** Walk every matrix row under Automatic and Larger. Set the actual headless window size before opening the game, confirm the viewport and wait for stable layout. Use the real scene and real keyboard, gamepad and pointer events.

- Main, mode, vehicle, pause, Settings and every settings page. Focus every row, including scrolling, long notes, headers, Defaults, listening, refusal, long assignments and Back.
- All nine exercises from `data/modes/modes.csv:1–4`, including both street modes, long goals, practice notice, instruction, messages, looks, STOP, replay time, enabled/hidden help, long rebound names and both speed units.
- Empty and multiple-fault lists, changing selection, unavailable and shortened replay lead, loading, replay, take-over and resizing while each is open. Follow `tests/row_gone.gd:67–105,161–173` and `tests/stop_sign.gd:19–59`.
- Generate the real contact using `crates/sim-server/examples/contact_replay.rs:11–65`. Follow `tests/contact_details.gd:44–87,131–211` with `tests/district_contact.toml:1–9`. Wait for accepted epochs and ticks, inspect the first opened explanation before any forced refill, compare the recorded speed bits and independently formatted text, and repeat in both units after take-over. Require the three-line contact case at the narrow size.

The verifier must inspect **what Godot laid out**, independently of the layout's proposed rectangles.

- Transform controls and actual text bounds into backing pixels. Intersect every clipping ancestor. Check glyphs, wrapping, missing characters, ellipses, outlines, focused rows, scrollbar clearance and panel containment. Use the techniques in `tests/controls.gd:601–647` and `tests/menu.gd:1088–1117,1129–1150`.
- Check drawn instrument text through the real `_text` drawing path using the test subclass pattern in `tests/instruments.gd:28–55`. Include dial numbers, speed, units, limit, selector and lamp captions (`instruments.gd:92–161,226–230`). A panel rectangle alone cannot prove these fit.
- Compare independent visible regions pairwise. Document the permitted nesting of a control within its panel, dial artwork and the modal menu/shade over the drive. Scrolling may put unselected rows outside the scroll viewport. Every row must be completely readable when focused. No general exemption for the fault panel.
- Check the projected selected map location against occupied regions. Require all expected text and controls to be present. Print case, screen, seed, scale, epoch/tick where relevant, element names, both rectangles, clipping rectangle and effective text size on failure.

**AC3 — real windows.** Use the same cases and table. Capture twelve pictures per size covering main, both Graphics choices, Controls refusal, forward parking, a moving route with speed/limit/help, STOP, multiple faults, and contact in both units during replay and after take-over.

Wait for the requested native drawable size, stable state and `RenderingServer.frame_post_draw`. Use the verified writer in `main.gd:1444–1483` and independently reopen every expected PNG, following `tests/picture_output.gd:52–104,166–179`. Record actual dimensions, display scale, transform, state and FOV. Reject missing, stale, unexpected or wrongly sized pictures, failure to enter an expected state, or an incomplete run. Test these guards with deliberately bad inputs before relying on them.

**AC4 — choice and invariance.** First demonstrate the missing setting and engine reading. Add the new reading to `tests/settings.gd:1141–1197`. Its existing exhaustive walk at lines 232–247 and 309–329 otherwise rejects the new row. Extend the existing settings comparisons at lines 401–410, 442–473, 504–590 and 626–649 to cover changing size while paused, replay equality, process restart, invalid values and Defaults. Independently inspect the effective transform and unchanged 3D resolution. Verify the keyboard, D-pad, Enter and click, including pointer targeting after scaling. Retain every existing assertion and the five-value quality preset.

### Regressions

From `driving-simulator/`, before the first production edit and again after the build, generate the district pack and run the complete set of 38 recorded drives. Use separate fresh result folders. The following is the body of each run, with `out` set to its own folder.

```sh
set -eu
mkdir -p "$out/worlds" "$out/drives"
nix develop .. --command cargo run -q -p district-gen -- \
  data/worlds/district.toml "$out/worlds/district.network"
nix develop .. --command cargo build --bin sim-headless
set -- data/scenarios/*.toml
test "$#" -eq 38
for drive do
  target/debug/sim-headless "$drive" --check --worlds "$out/worlds" \
    > "$out/drives/${drive##*/}.csv"
done
```

Require `diff -ru "$before/drives" "$after/drives"` to be empty. Compare the pack and scenario inputs as well. This covers the full paths, faults, finish and hashes described in `crates/sim-server/src/bin/sim-headless.rs:1–13,87–104`. Never regenerate expected drives.

```sh
nix develop .. --command cargo fmt --all -- --check
nix develop .. --command cargo clippy --workspace --all-targets -- -D warnings
nix develop .. --command cargo test --workspace --no-fail-fast
```

Run the [game checks](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/checks.md) at lines 42–138 and 183–196, with their documented frame bounds, fresh folders, exit status and current-process success lines. All 23 existing headless scenes, drawing at both 30 and 120 fps, the picture file-only case and both expected command failures. Serialize the shared bridge builds and smoke replay.

For the route check, take an ordinary pre-change trace, then regenerate its fixtures after changing the CSVs. Both are fingerprinted in `crates/sim-server/examples/route_display.rs:169–178` and checked in `tests/route_display_queries.gd:163–183`. Verify only the intended input changes. Run the full test-support count, measurement and sweep, followed by the ordinary build with `--baseline="$before_route/files/route-trace.txt"` using lines 1–8 and 474–485 of that test. Leave the ordinary bridge installed.

### Exact commands for the new check

The new scene accepts the following cases. `geometry` walks all thirteen rows headlessly, including a supplied 2× metric. `matrix` captures the twelve distinct ordinary pixel sizes at the observed native scale. `one` and `two` require a real 1× and 2× display respectively. The scene must reject a mismatched native scale.

Define this helper from the repository root in each session that runs the check.

```sh
cd driving-simulator
mkdir -p local/checks

check_screen_sizes() (
  set -eu
  kind=$1
  sizes=$2
  pictures=$3
  shift 3
  run=$(mktemp -d "$PWD/local/checks/screen-sizes.XXXXXX")
  printf '%s\n' "$run"
  nix develop .. --command cargo run -q --example contact_replay -- "$run" \
    >"$run/contact.log"
  nix develop .. --command cargo run -q --example replay_after_a_fault -- \
    "$run/after_a_fault.replay"
  ./run.sh "$@" --log-file "$run/check.log" \
    res://tests/screen_sizes.tscn --quit-after 2000000 -- \
    --run-dir="$run" --case="$kind" --seed=2327 >"$run/output.log" 2>&1
  grep -Fx "SCREEN SIZES OK $kind $sizes sizes $pictures pictures" "$run/output.log"
)
```

Codex runs the geometry case.

```sh
check_screen_sizes geometry 13 0 --headless
```

Claude runs the following after the build, with the screen unlocked and the appropriate native display selected for each density run.

```sh
check_screen_sizes matrix 12 144 --resolution 1280x720
check_screen_sizes one 1 12 --resolution 1280x720
check_screen_sizes two 1 12 --resolution 2560x1440
```

Claude also repeats the existing window regressions from the same directory.

```sh
check_game_window() (
  set -eu
  scene=$1
  size=$2
  frames=$3
  marker=$4
  run=$(mktemp -d "$PWD/local/checks/$scene.XXXXXX")
  printf '%s\n' "$run"
  case "$scene" in
    contact_details)
      nix develop .. --command cargo run -q --example contact_replay -- "$run" \
        >"$run/contact.log" ;;
    row_gone)
      nix develop .. --command cargo run -q --example replay_after_a_fault -- \
        "$run/after_a_fault.replay" ;;
  esac
  ./run.sh --resolution "$size" --log-file "$run/check.log" \
    "res://tests/$scene.tscn" --quit-after "$frames" -- \
    --run-dir="$run" >"$run/output.log" 2>&1
  grep -E "^$marker OK([[:space:]]|$)" "$run/output.log"
)

for size in 1280x720 960x540; do
  check_game_window picture_output "$size" 30000 'PICTURE OUTPUT'
  check_game_window contact_details "$size" 40000 'CONTACT DETAILS'
done
check_game_window row_gone 1280x720 3000 'ROW GONE'
check_game_window zebra_follows_road 1280x720 600 'ZEBRA FOLLOWS ROAD'
```

For the picture-output runs also require `SCREENSHOTS OK` with the same verified count and inspect the full-screen readbacks. `run.sh:39–71` guards these existing picture commands.

**Independent reading.** The new scene writes a shuffled, neutrally named picture set and a separate answer manifest. A reader who did not build the change receives only the pictures. Before seeing any answer, record the reader, date, picture identifier, speed and unit, limit, fault row, full explanation including both speeds, and an assigned help entry where present. Record unreadable or uncertain text literally. Compare afterwards against the held state. Retain the original transcription.

Compare matching 1× and 2× pictures using actual scale readings and normalized bounds of the menu, cluster and text, within one display point. Verify apparent physical size on the displays, recording the display conditions. A headless scale injection or an enlarged PNG cannot establish native-density acceptance.

## 6. Documentation

Current character counts use the tracker's `pageSize` on the body, measured in this run. The limit is 20,000 (`project-tracker/packages/core/src/docshape.ts:39,833–849`).

| Page | Current | Change |
|---|---:|---|
| [Settings](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/settings.md) | 19,615 | Add the authoritative matrix, supported minimum, sizing rule, preference and engine contract at lines 38–61, 161–183, 207–219. |
| [Game overview](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/README.md) | 19,607 | Replace fixed-pixel limits at 110–118, update graphics behaviour and check counts at 78, 145–154. Keep detail on the linked pages. |
| [Menu](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/menu.md) | 5,651 | Replace the 720-pixel assumption at 36–40. Explain live layout, scrolling and preserved input ownership. |
| [Drive](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/drive.md) | 18,293 | Update lines 195–264 with layout regions, readable floor, review behaviour and measured horizontal FOV by ratio. |
| [Checks](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/checks.md) | 19,094 | Add the scene, command link and success conditions. Correct the settings link at 111 and qualify the old measurement at 206. |
| `docs/driving-simulator/sim-game/screen-checks.md` | New | Detailed settings and layout checks, reproduction commands, picture evidence and limits. |

Move the 3,800-character “What the checks prove” section of settings, lines 238–284, into the new reference page. That leaves approximately 15,815 characters before additions. Follow [Splitting a page](http://127.0.0.1:4400/docs/page?file=docs/tooling/tracker/split-a-page.md), lines 29–47, using `track docs new --type reference` and `track docs split` for the moved anchor. Update live links. Do not edit the alias file by hand.

Record each changed page with `project-tracker/track docs touch T-2327 tech <page>`. Recompute all six sizes, then from the repository root run:

```sh
(cd project-tracker && nix develop .. --command node --import tsx scripts/docs-lint.ts)
project-tracker/track check
```

Record actual commands, machine, dates, red and green evidence, remaining limitations and the independent window reading in the work log. Leave acceptance items unticked until their evidence exists.

## 7. Risks and open questions

- **Content ownership.** [D-0186](http://127.0.0.1:4400/decisions#D-0186), lines 18 and 28, fixes the content direction. [T-2256](http://127.0.0.1:4400/t/T-2256), [T-2274](http://127.0.0.1:4400/t/T-2274), [T-2275](http://127.0.0.1:4400/t/T-2275) and [T-2278](http://127.0.0.1:4400/t/T-2278) still own the shared design, message changes, compact instruments and fault-map interaction. This task fits the current information and supplies reusable measurements. If the minimum cannot accommodate it at the proposed floor, obtain a content/layout decision through that design before removing information or lowering the floor.
- **Key and sizing choices.** The task leaves the precise scale choices and typography floor open. Automatic/Larger, 120%, 11 pixels and the existing displayed settings controls are this plan's proposals. A dedicated new driving shortcut would require an owner choice about binding and input conflicts.
- **Meaning of unchanged checks.** Preserve all existing assertions, outcomes and regression coverage. The exhaustive settings check requires an additive readback for the new choice. If the requirement means byte-identical test sources, that conflicts with `tests/settings.gd:1141–1197` and needs clarification before building the setting.
- **Hardware evidence.** The available Mac's ability to supply an exact 4K drawable and native 1×/2× pair is unverified. An OS-clamped window or unavailable display leaves that case open. Landscape window coverage makes no real-phone performance or packaging claim. Those belong to [T-2113](http://127.0.0.1:4400/t/T-2113) and [T-2326](http://127.0.0.1:4400/t/T-2326).
- **Concurrent work.** Recheck the hashes before editing. The current picture guards, camera epochs, binding names, practice reminder, replay-lead handling, contact speeds and route-query cache must survive the change. Rebase the plan against any intervening edits before applying it.

## 8. SHA-256 snapshot

First 16 hex characters, rechecked against the checkout during this run. Proposed new files have no previous hash.

Prefixes are `P = project`, `S = driving-simulator`, `G = driving-simulator/game`, `X = driving-simulator/game/tests`, `E = driving-simulator/crates/sim-server/examples`, `D = docs/driving-simulator/sim-game`.

```text
df5db4bf240c2d2c  P/tasks/T-2327.md
44466b5779c654a3  P/work/T-2327.md
0ec3bbdec142685b  P/work/T-2265.md
23b6eb3973c2bfb3  P/work/T-2279.md
583c99213a940493  P/tasks/T-2113.md
2627e1df4b972cf8  P/tasks/T-2256.md
004985df37f2a500  P/tasks/T-2263.md
fd4c707bcc7f44d1  P/tasks/T-2265.md
f2f58704778b22d8  P/tasks/T-2274.md
4baaa802f0511957  P/tasks/T-2275.md
4e4477d5eaa9eabb  P/tasks/T-2278.md
03757439d2ba30a7  P/tasks/T-2279.md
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

4bd6e458753bfd2f  S/PROGRESS.md
92248f8d339e901d  S/research_notes/Driving simulator overview research/engine_rendering_platforms.md
bc21b063514c81a4  S/run.sh
c955e1c75c8d6ba5  S/data/modes/modes.csv
80f8f81285a08a18  S/data/settings/settings.csv
7b54b18e86841ac3  S/data/text/texts.csv
b2143cf3cb958361  S/data/worlds/district.toml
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
0dff52984d2aa5d0  G/local_home.gd

21d45df73b4eee32  X/contact_details.gd
dfd37d2c3083fef1  X/controls.gd
fc91043e0f7fed4d  X/drive_help_bindings.gd
19c9aa0af90b3f01  X/instruments.gd
9e61d33521281540  X/menu.gd
5a62a373fef7d423  X/picture_output.gd
bb37b675d0143a75  X/practice_profile_text.gd
7f61034a5a221698  X/route_display_queries.gd
c0d3e270514854a6  X/row_gone.gd
8d39fb627f681648  X/settings.gd
13f5ed39ed24a2aa  X/stop_sign.gd
798276b78065c493  X/district_contact.toml
68efed5eba0036e2  X/picture_output.tscn
b0ffb273135882d8  X/contact_details.tscn
14864e3ccdb010c1  X/row_gone.tscn
ae1fddcb24a61a5d  X/zebra_follows_road.tscn
da51e660a159d9c0  X/route_display_queries.tscn
31900aedc3103434  X/settings.tscn
```