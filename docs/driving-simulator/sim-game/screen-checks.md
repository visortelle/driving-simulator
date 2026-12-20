---
id: 01a270a6-2cf0-7b00-8b45-ae41f5c3807e
title: Checking the screens and settings
type: reference
visibility: internal
status: current
updated: 2026-12-13T20:36Z
rev: cb055619033addefab855db66998382a687cf82f
tasks:
  - T-2327
spec: []
code: []
---
# Checking the screens and settings

## What it covers

How to check the menus, driving display and saved settings with Godot and the real simulation server.

## Reference

### Screen sizes

Run from the repository root. Use a fresh folder each time to protect the player's settings, replay and earlier pictures.
The [settings table](settings.md#supported-windows) supplies every size. Only this check reads the page.

```bash
check_screens() (
  set -eu
  name=$1
  frames=$2
  shift 2
  unset BRIDGE_FEATURES
  mkdir -p driving-simulator/local/checks
  run=$(mktemp -d "$PWD/driving-simulator/local/checks/screens.XXXXXX")
  echo "$run"
  nix develop --command cargo run --manifest-path driving-simulator/Cargo.toml -q --example contact_replay -- "$run"
  nix develop --command cargo run --manifest-path driving-simulator/Cargo.toml -q --example replay_after_a_fault -- "$run/after_a_fault.replay"
  cd driving-simulator
  ./run.sh "$@" --log-file "$run/check.log" res://tests/screen_sizes.tscn --quit-after "$frames" -- \
    --run-dir="$run" --case="$name" --seed=2327
  grep "^SCREEN SIZES OK $name " "$run/check.log"
)
check_screens regressions 40000 --headless
check_screens geometry 2000000 --headless
```

Require exit zero and a final `SCREEN SIZES OK` line. The first run covers one window, the second thirteen.
The first reproduces the forward parking goal, the contact panel beside the help and instruments, and Controls
while listening and after refusing an input. Both also check the Graphics choice.

The second walks every menu row, all nine exercises, the paused fault map, replay and take-over under both choices.
It uses the real contact recording, speed bits and timeline waits from [the contact check](checks.md#the-checks-without-a-screen).
Both units and phases must show the two speeds at every size and choice. The check measures the natural
explanation first. If it has another line count, the same panel must also fit a narrower explanation with
three complete lines. The shortened recording exercises unavailable and shortened lead times.

At the minimum, one action has 35 function keys while the others have long key and gamepad names.
The emergency stop keeps the warning and the map open together before replay, including with these assignments.
The sound page shows the real error from a deliberately blocked settings backup inside the run folder.
The corresponding log entry is expected.

The check measures in backing pixels after all transforms. It checks glyphs, focus, clipping parents, row content
and the cluster's drawing calls. Text belongs inside its own panel. Dial artwork shares the dial.
The open menu and its dark layer cover the drive. Unfocused rows may scroll away.
Other occupied areas must stay separate, including the selected pin and the fault panel.
Repeat a failing walk with the printed seed.

On 2026-12-13, the geometry run above on an Apple M4 Pro with macOS 26.5.2 and Godot 4.7.2
checked 104 combinations of contact, units, phase, size and choice. The smallest nominal text was 11 physical pixels.
During 30 moving ticks it made no placement passes. A stationary sample of 30 ticks took one.
Thirty paused frames needed none. Forty-five resizes took 45 passes in 1.26 seconds including the frames
spent waiting for the layout to settle. This measures the walk, including waits. It gives no rendering time. <!-- T-2327 -->

### Pictures and independent reading

With a window, use the same function on an unlocked desktop. Run each density comparison on a display
that gives the requested scale. A clamped window cannot supply the evidence for that size.

```bash
check_screens matrix 2000000 --resolution 1280x720
check_screens one 200000 --resolution 1280x720
check_screens two 200000 --resolution 2560x1440
```

The expected counts are 12 sizes and 144 pictures, then one size and 12 pictures in each density run.
Each folder holds the original pictures separately from the answers.
Give an independent reader only the shuffled, uncropped pictures with neutral names.
Before revealing the answers, save the date, reader, picture name, speed and unit, limit, one fault row,
its full explanation with speeds and an assigned help entry where present.
Keep uncertain and unreadable answers as given.

Compare the transcription to the recorded answers. For both preferences compare corresponding menu, cluster
and text bounds divided by display scale within one display point. Record both displays, actual scale
and whether the interface kept its apparent size. Headless measurements alone cannot establish readability.

### What the checks prove

The settings check, `game/tests/settings.tscn`, runs without a screen, through the real bridge and server, with real
key and gamepad events. Its command is in the game's README. It hands the game a store on a file in its own folder.
It reads the player's file, its copy and its temporary file before and after the run to prove them unchanged (part M).

- **A** checks that the player's file is `user://settings.json` inside `local/`. A main with no store keeps the
  defaults in memory and leaves the engine as it was. The store handed in is used, the buses exist, and the main menu
  reads Start, Settings and Quit.
- **B** checks the defaults, including Automatic, the engine-wide values, shadows, ambient occlusion, far planes and
  buses. No file is written until a change.
- **C** steps every setting of the game, graphics and sound pages through every value with the keys from the main
  menu. Each change is read back from the store, the file, the row and the engine. It also checks the presets and
  Custom, Enter going round, the D-pad and the start view. In the district, the driver camera's frustum cuts the road
  335 m ahead at 300 m and draws it at 1000 m.
- **D, E and F** record a drive in the district and change every setting on those pages except language through the
  pause menu. Interface size goes from Larger to Automatic at 1280 by 720, while 3D resolution goes from 50% to 100%.
  The replay reaches the same tick, pose, faults, finish and road users nearby, number for number.
- **G** starts the game again with its own folder for the user's data. It finds Larger at 1.2 with 80% 3D resolution.
  It checks the values, engine, cluster in mph, helps hidden and view from above.
- **H** uses Defaults on each of those pages through the screen to put every value back and take the page's keys
  out of the file.
- **I** checks the store on files of its own. Unknown, nested and numeric content is kept. Damaged and empty files,
  damaged pages, files that cannot be read and newer versions go as [Reading the file](settings.md#reading-the-file) says.
  Refused values read as the defaults. Failed writes and failed copies leave every file as it was. A setting added to a
  copy of the description shows on its page with no change to the store. The sound page with a failed backup's message,
  one of the longest, stays within the window of 1280 by 720.
- **J** adds a second language from a copy of the texts and checks the language row, the texts it switches and the file.
- **K** checks where the cluster, the keys and the stop signal are anchored in the window of 1280 by 720.
- **M** checks that the player's own file, its copy and its temporary file are as they were before the run.

The controls page has [a check of its own](controls.md#what-the-check-proves).

The menu's check walks the settings' screens from the main menu and the pause menu with real keys and gamepad buttons,
and holds them to the menu's look and to the window's size. Under the pause menu a finish waits through the settings
until Resume.

Only the [picture run](checks.md#the-picture-run) reads full screen and vsync back with a window and prints
`SETTINGS SCREEN` lines. It asks for full screen and then windowed, and reads each once the window's size has held
for 1.5 s, since macOS animates the change and ignores a mode asked during it. It also takes the settings' screens,
the draw distance at 300 m and 3000 m, and full screen as pictures. A person must look at those pictures.

Last, the screenshot run asks for windowed 0.25 s after full screen, during that animation. Once the window's mode and
size have held for 3 s, the window must be windowed, as the store holds.
