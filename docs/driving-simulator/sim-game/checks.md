---
id: 01a26a29-9303-77f6-b476-062dd5f066db
title: "The game's checks: what each proves and how to run it"
type: reference
visibility: internal
status: current
updated: 2026-12-14T03:36Z
rev: cb055619033addefab855db66998382a687cf82f
tasks:
  - T-2096
  - T-2262
  - T-2264
  - T-2265
  - T-2277
  - T-2276
  - T-2296
  - T-2307
  - T-2325
  - T-2088
  - T-2100
  - T-2269
  - T-2279
  - T-2280
  - T-2327
  - T-2259
  - T-2205
  - T-2222
spec: []
code:
  - driving-simulator/game/tests
  - driving-simulator/run.sh
  - driving-simulator/game/main.gd
  - driving-simulator/crates/sim-server/examples/replay_after_a_fault.rs
---
# The game's checks: what each proves and how to run it

## What it covers

Each `driving-simulator/game/tests/` scene checks [how the game behaves](README.md#how-it-behaves).
Most use the real bridge and server without a screen. The tables summarize the scripts, their commands and
frame limits. The picture run and measurements follow.

## Reference

### Running a check

From `driving-simulator/` use `run.sh`. It builds the bridge, writes the district network in `local/worlds/`,
imports changed scripts and starts Godot with its [home in `local/`](drive.md#godots-own-folders).
Checks refuse another home.

`BRIDGE_FEATURES=test-support ./run.sh` builds the bridge with the test getters for the route check. It replaces
the library every run loads, so keep other builds and checks idle until the ordinary build runs again.

A check marked "log" needs only a log path. Give each run its own log under `local/checks/`.

```sh
mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/<name>.XXXXXX")" && ./run.sh --headless --log-file "$run/<name>.log" res://tests/<name>.tscn --quit-after <frames>
```

Most of these checks write no other file. `smoke` saves its drive to `local/replays/smoke.replay`, so two runs at once
can play each other's drive. `rewind_finish` makes a new folder for each run under `local/checks/`.
`instruments`, `exercise` and `traffic` each use a private replay folder that Godot removes when the check ends.

A check marked "run folder" takes a new folder for its run under `local/checks/`, given with `--run-dir`:

```sh
mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/<name>.XXXXXX")" && ./run.sh --headless --log-file "$run/<name>.log" res://tests/<name>.tscn --quit-after <frames> -- --run-dir="$run"
```

`camera_epoch`, `vehicle_model`, `menu`, `practice_profile_text`, `settings`, `controls` and `engine_start` require a fresh folder for their files.
`row_gone` and `contact_details` play the replay their first command wrote there. With a window they also save pictures of the open list.
`route_display_queries` reads the packs and replays the `route_display` example wrote under `local/checks/`.

Require the check's name in capitals with OK and exit 0. A failed or stalled step prints `FAIL` and exits 1.
Reaching `--quit-after` can exit 0 without OK. Caps allow for headless frames outpacing simulation ticks.

Options go after `--`. `--fps=N` sets the drawing check's cap, `--case=C` starts the rewind check at a later case,
`--from=D` starts the settings check at a later part, and `--seed=N` walks the controls check's seeded walk again. A run
that starts later helps while working, and only the full run is evidence.

For the route check, `--build` and `--methods` specify the build and expected getters. Use `--part` to select
parts, `--input` for the example's folder and `--baseline` for an earlier trace.

Each check runs alone, on its own command. No command runs them all, and none belongs to an automated suite.

### The checks without a screen

"Log" is the first form of command, and "run folder" the second, with the frames given to `--quit-after`.

| Scene | Form, frames | What it proves |
|---|---|---|
| `smoke.tscn` | log, 1,200 | The simulation shows D with the brake held, left indicator, lights and mirror look. Three seconds of throttle move the car forward. Replay starts near the beginning and take-over resumes live driving. |
| `engine_start.tscn` | run folder, 6,000 | All modes and reset start off. Keys and stick presses start the engine. Checks refusals, help after rebinding at both sizes, ignition, phase and lamps against replay, and bad vehicle files beside a usable one. Uses private settings and replay. <!-- T-2205 --> |
| `drawing.tscn` | log, 900 | Run once at 30 frames a second and again with `-- --fps=120`. After a second to accelerate, the drawn car stays within 1 m of the simulated one and moves at least 1 cm in at least 87 of 90 frames. |
| `camera_epoch.tscn` | run folder, 6,000 | The first frame places the car and traffic where the simulation puts them. The driver's camera faces the recorded direction from the vehicle's eye and the chase camera follows the car's new heading. The cases cover short and long rewinds, loading a replay, seeking during a save, taking over, changing exercise or vehicle and restarting. Pausing separates the restart's acknowledgement from the tick that resets the car. |
| `paths.tscn` | log, 60 | Godot's four folders, for its settings, its data, its caches and the game's user data, lie in `local/`. It writes nothing. |
| `exercise.tscn` | log, 9,000 | Stopping at a line, driven badly on purpose. The simulation reports the three expected faults in order. Each of the three rows shows its fault's description and exact point count. Choosing the first plays a replay, which a moment later stands before the fault and no earlier than 3 s before it. A take-over ends the replay with the simulation running. A restart with the list open starts a new attempt, with no faults and the list closed. P in the focused list closes it and asks for the missing replay in this run's folder. |
| `exercise_change.tscn` | log, 1,500 | A new exercise starts clean: switches pressed and events not yet taken in the first one never reach it, and its car stands in P with the lights off. |
| `stop_sign.tscn` | log, 3,000 | In the emergency stop, `STOP` shows exactly while the state on screen holds the signal, also while a fault from before the signal is replayed. |
| `rewind_finish.tscn` | log, 30,000 | Finishes that meet a change of the timeline, in six cases. A rewind drops the finish it replaced. A refused replay keeps the original finish, car and camera views without a jump. Restarting with the finish unread starts a new attempt. The list shows the faults of the state now shown. When the list empties, the map returns to the car. The player's replay file is as it was before, and two runs share no file. |
| `instruments.tscn` | log, 3,000 | In both units the number turns amber only above the unrounded limit. The check covers 10, 30 and 50 km/h and no limit. After moving off the cluster shows the simulation's speed, limit and D. Dipped beam gives way to main beam, then both lamps go dark. It checks both wiper speeds, the handbrake and horn on and off, and all three hazard lamps against the flash and after switching off. With the live handbrake released, the paused replay shows its lamp lit then dark at the recorded ticks under normal and delayed polling. |
| `district.tscn` | log, 6,000 | The menu names the two modes with other drivers, and the district's free drive has vehicles near the car within 10 s. Then part of the route runs on the check's own copy without traffic. It proves the directions, the lights changing and drawn so, and the drive through on red. The row gives the event, time and points, the map centres on the fault and the replay opens. |
| `street_drawing.tscn` | log, 600 | A broken centre line is painted in dashes, and a line one side may cross shows each direction its own marking, side by side. No kerb crosses the entrance of a bay, and one runs behind it. |
| `zebra_follows_road.tscn` | run folder, 600 | Stripes run along traffic and stay inside each crossing on generated one-way streets 2.5, 3.25, 3.75 and 4 m wide and both two-way district streets. The check reads the painted mesh and repeats the geometry check after seeded rotations and reversals. |
| `traffic.tscn` | log, 40,000 | On test records and in the district, each road user has one box moving within its speed bound. Drivers come, go, change order, stop at red and go on green. It measures lag and still frames at 30 and 120 frames a second. The fast run must draw a frame between updates. Five replay ticks match the drive exactly. It checks take-over, reset, a refused replay and a trip to the training ground and back. |
| `wheels.tscn` | log, 2,400 | In the tests' vehicle of three axles and in the sedan, the drawn car has one wheel for each of the simulation's, of its axle's size and in its place. Every wheel rolls, and steers by its axle's share. |
| `vehicle_model.tscn` | run folder, 3,000 | Checks [the drawing](../sim-vehicles/description.md#what-is-drawn), all four classes and zero to three mirrors. A new drawing transfers the camera and frees the old model. A name or class change keeps it. For empty or impossible groups the refusal names the preset, driven class, manoeuvre and group. The failed start clears the welcome and a valid restart replaces it. <!-- T-2222 --> |
| `row_gone.tscn` | run folder, 3,000 | Checks the rows, hints, replay starts and messages for an early move-off after a restart and all three faults in `parallel-faults`. The recording starts at tick 1600. The kerb is lost, the parked car has two seconds before it and the finish has three. The refusal stays visible and leaves the recording unchanged. Taking over and choosing the parked car again still gives two seconds. |
| `contact_details.tscn` | run folder, 40,000 | Compares both speeds in `district-contact` bit for bit with the bridge, then reads the explanation in km/h and mph at the contact tick, in replay and after take-over. Checks a move-off without speeds, invalid indices, two moving vehicles and the emergency stop's fixed speed. |
| `route_display_queries.tscn` | run folder, 400,000, or 200,000 with `BRIDGE_FEATURES=test-support` | The bridge builds one plan per route start. The game asks once per state drawn. The test build counts work by branch in every frame. Resizing a paused review must preserve counters, focus, selection, pins and directions. The ordinary build compares keys, distance bits and visible labels with the earlier trace. It seeks to ticks missed in playback. The script opens with the commands. |
| `menu.tscn` | run folder, 7,000 | The menu with real key and gamepad events: every screen and a step back from each, the pause menu and the number keys. Then the vehicle step on folders of its own, the look of the focused row, the dark layer, and Quit. It prints its OK line once the game has quit by its Quit row. |
| `practice_profile_text.tscn` | run folder, 600 | At 960 by 540 the mode note and drive reminder follow the profile's grade and description and a change to the text file. The check covers both street modes and the training ground with the goal and key help hidden. The reminder fits even with long key and button names for the fault list. |
| `settings.tscn` | run folder, 10,000 | Every setting of the game, graphics and sound pages, read back from the store, the file and the engine; a drive replayed the same under other settings; the file's edges. See [the settings checks](screen-checks.md#what-the-checks-prove). |
| `controls.tscn` | run folder, 12,000 | Checks the input map, saved bindings, identical replay after rebinding every control and a seeded walk. Part F waits up to 900 physics frames for the selected fault's replay to start before checking the new take-over key. See [all parts](controls.md#what-the-check-proves). |
| `drive_help_bindings.tscn` | log, 600 | Driving help shows keys, buttons, axes, several inputs and unassigned actions. It stays hidden through a change when disabled. The long assignment fits beside the instruments at 1280 by 720 and 960 by 540. Defaults restores the original text. |
| `screen_sizes.tscn` | run folder, 2,000,000 | [Two recordings and the settings table](screen-checks.md#screen-sizes) drive the geometry check. It covers both interface sizes, every screen, the camera fields, contact speeds, selected pin and emergency warning. [Pictures](screen-checks.md#pictures-and-independent-reading) need a window. |

The row check's two commands:

```sh
mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/row_gone.XXXXXX")" && nix develop .. --command cargo run -q --example replay_after_a_fault -- "$run/after_a_fault.replay"
./run.sh --headless --log-file "$run/row_gone.log" res://tests/row_gone.tscn --quit-after 3000 -- --run-dir="$run"
```

For the picture, repeat both commands in a new folder, replacing `--headless` with `--resolution 1280x720`.
Look for `verified fault-list.png` and `ROW GONE OK`. Compare the three rows in `pictures/fault-list.png` with
`sim-headless data/scenarios/parallel-faults.toml --check`. The selected parked car should offer two seconds before impact.

For the contact check, `crates/sim-server/examples/contact_replay.rs` writes the replay and `contact.txt` in a fresh folder.
It checks the client's speeds against the simulation and prints them in km/h.

```sh
mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/contact_details.XXXXXX")" && nix develop .. --command cargo run -q --example contact_replay -- "$run"
./run.sh --headless --log-file "$run/contact_details.log" res://tests/contact_details.tscn --quit-after 40000 -- --run-dir="$run" && grep '^CONTACT DETAILS OK' "$run/contact_details.log"
```

Repeat both commands in fresh folders with `--resolution 1280x720` and `--resolution 960x540` in place of `--headless`.
Each run must exit 0 and print `CONTACT DETAILS OK`. Look for `verified` for each of `contact-replay-kmh.png`,
`contact-replay-mph.png`, `contact-takeover-kmh.png` and `contact-takeover-mph.png` under `pictures/`.
Compare the displayed speeds with the pair in `contact.txt`, printed in decimal by the example.
The manifest gives the current frame's speed. Check that the explanation and hint fit without clipping at both sizes.

### The checks that need a window

For overhead pictures of the two district crossings, repeat `zebra_follows_road` in a fresh run folder with
`--resolution 1280x720` in place of `--headless`. Look for `verified main-road.png`, `verified cross-street.png`
and `ZEBRA FOLLOWS ROAD OK`. In the folder's `zebra/` pictures the stripes should run north–south on Main road
and east–west on Cross street.

Each windowed traffic check needs a fresh run folder and writes under `$run/traffic/`.
Look for `TRAFFIC PICTURES OK` and `TRAFFIC FRAMES OK`, each with exit 0.

```sh
mkdir -p local/checks
for scene in traffic_pictures traffic_frames; do
  run="$(mktemp -d "$PWD/local/checks/$scene.XXXXXX")" || break
  ./run.sh --resolution 1280x720 --log-file "$run/check.log" "res://tests/$scene.tscn" -- --run-dir="$run" || break
done
```

`traffic_pictures` waits up to 10 minutes for at least 20 road users nearby, one braking and one indicating within 60 m ahead.
It saves all three views and two close-ups of the same turn signal, lit and dark.
If the driver leaves, cancels or changes sides, it retries.
It reopens all five `traffic-*.png` files at the window size before reporting success.
A failed write, unreadable file or wrong size stops the run and names the file.

`traffic_frames` uses four times the district's main road arrivals, without vsync or a frame cap.
It records 10 s per view in `traffic-frames.json`. At least 80 % of frames must have 50 or more road users nearby.
Only those frames count.

The 2026-12-13 run predates private folders. Its five pictures are in `local/screenshots/`.
On an Apple M4 Pro Mac at 1280x720 (`forward_plus`), `./run.sh res://tests/traffic_frames.tscn`
counted every frame. These times in milliseconds come from `local/measurements/traffic-frames.json`.

| View | Nearby | Counted | Mean | 50th | 95th | 99th | Worst |
|---|---:|---:|---:|---:|---:|---:|---:|
| Behind | 50–53 | 1450 | 6.90 | 6.985 | 7.611 | 8.147 | 11.989 |
| Driver | 53–54 | 1450 | 6.90 | 6.972 | 7.670 | 8.344 | 9.971 |
| Top | 54–56 | 1450 | 6.90 | 6.926 | 7.991 | 8.580 | 11.555 |

### The picture run

Run `picture_output` in a new folder under `local/checks/`. It runs the game and checks the pictures in the
folder's `pictures/` directory.

```sh
mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/picture_output.XXXXXX")"
./run.sh --resolution 1280x720 --log-file "$run/check.log" res://tests/picture_output.tscn --quit-after 30000 -- --run-dir="$run"
```

For the narrower window, repeat in a fresh folder with `--resolution 960x540`. At both sizes compare
`menu-settings-controls-long.png` with `drive-help.png`. The right shoulder check should show Kp Multiply and
Right stick press beside the instruments. In `drive-help-hidden.png` the help should be absent.

Compare `menu-modes.png` and `district-route-driving.png` with the earlier pictures. The menu should explain that
the streets are made up and the rules are for practice. The exercise line should show “Practice rules” beside the preset.

The game saves the menu's screens and the settings' list and pages, and the tests' vehicle of three axles from its side and its
rear. Then come every exercise from above and from behind the car, the district's lights, signs and map, two draw
distances, one picture per view while driving, and the cluster with its lamps lit. Last it asks for full screen and
windowed, and for vsync off and on, reads each back from the display server, and quits by itself.

The game reopens each picture and checks its size against the window. A failed save or read names the file and stops the run.
`manifest.json` records each picture's size, view, tick, exercise, vehicle, settings and state. For `instruments.png`
the game waits up to ten seconds for zero on the dial, a speed within Godot's zero tolerance and the lit lamps.
It keeps the unrounded speed too.

The check reopens every expected picture, including the full-screen one, and checks its size against the manifest.
Look for `SCREENSHOTS OK` and `PICTURE OUTPUT OK`, each with the same count of verified pictures. A person still
judges what the pictures show.

Without a window, add `--headless` before the scene and `--case=files` after `--` in a fresh run.
This checks a blocked write, wrong dimensions, a timeout while moving and two sample images with different drive states.
It checks that the player's settings and replay stayed untouched. Only this part prints `PICTURE FILES OK`.

The game alone takes `-- --screenshots="$run/pictures"` and prints only the first success line.
For picture commands, `run.sh` rejects a missing success line even when Godot exits zero. These two commands must
fail in the terminal, the first for the wrong scene and the second for ending before the first picture.

```sh
run="$(mktemp -d "$PWD/local/checks/wrong.XXXXXX")"
./run.sh --headless res://tests/paths.tscn --quit-after 60 -- --screenshots="$run/pictures"
run="$(mktemp -d "$PWD/local/checks/early.XXXXXX")"
./run.sh --headless res://main.tscn --quit-after 1 -- --screenshots="$run/pictures"
```

### What the checks measured

The [drive page](drive.md#the-routes-answers) gives the route check's work counts and timings.

The menu's check timed `vehicle_files`: the one file of `data/vehicles/` took 0.4 to 5.0 ms, and a folder of twenty
files 5 to 22 ms. That was on an Apple M4 Pro with the bridge's debug build that `run.sh` makes, with up to three checks
running at once, on 2026-12-07.

Those menu measurements cover the 1280 by 720 reference alone. The sound page with a note took 647 pixels
and twenty vehicles took 586. The settings' check also measures the sound page with a failed
backup's message.

It holds every row of every screen it opens to the menu's one look for the focused row. It wants the blue 3 to 1
against another row as drawn, that row's translucent grey over the panel's, the line 3 to 1 against the blue and the
text 4.5 to 1. They measure 3.03, 3.20 and 4.60.

The settings' check proves a graphics value by what the engine holds, not by what it draws. Without a window it cannot
read full screen or vsync back: only the picture run reads them.

### What no check proves yet

- Nobody has driven with the instrument cluster by hand, and no task asks for it yet.
- The menu's check can fail by timing: one part asks too early whether a row is in view, and another loses its keys below 60 frames a second ([T-2246](../../../project/tasks/T-2246.md)).
