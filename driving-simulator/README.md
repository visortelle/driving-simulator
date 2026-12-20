# Driving Simulator

A realistic 3D driving simulator for people preparing for a driving licence, practising parking, or interested in
taxi and delivery driving. The owner's words are in `overview.md`; the plan is `development-plan.md`.

The project's page in the repository's documentation is `docs/driving-simulator/README.md`, and its work is planned
in the tracker under the project's root task.

This folder holds the first three build slices:
- one car, driven in a window on macOS, on a training ground with six practice exercises (bay parking forwards and
  in reverse, parallel parking, a slalom, an emergency stop, stopping at a line);
- an invented district of streets north of the training ground, with lanes, lights, signs and a route;
- a fault engine that explains every fault, on the ground and on the streets.

It is practice, nothing more. The simulation is a Rust server (`crates/`); the Godot game (`game/`) is its client.
How it fits together and why: `docs/architecture.md`. What works and how it was checked: `PROGRESS.md`.

Slice 4 (other drivers) is in progress. The traffic runs in the simulation and its tests, and in the game on the
district's free drive and route, where the game draws it as boxes: see `PROGRESS.md`.

## Layout

| Path | What |
|---|---|
| `crates/sim-core` | the simulation: fixed step, Rapier physics, the car and its switches, exercises, the fault engine (also on the streets), routes, snapshots, replays |
| `crates/road-network` | the road network the simulation reads: lanes, junction paths, lines, signals, signs; lane matching; the network pack |
| `crates/district-gen` | the offline generator of small rectilinear districts (`district-gen <description.toml> <pack>`); never part of the game |
| `crates/sim-protocol` | messages between client and server, versioned, encoded with postcard |
| `crates/sim-server` | runs the simulation on its own thread; `sim-headless` runs scenarios without a screen |
| `crates/godot-bridge` | the GDExtension library the game loads |
| `game/` | the Godot 4.7 project |
| `data/vehicles/` | vehicle parameters (`sedan.toml`) |
| `data/exercises/` | the exercises: geometry, start, goal, limits |
| `data/rules/presets/` | rules presets: tier and points of every kind of fault, tolerances, looks (`default.toml`) |
| `data/rules/countries/` | rules profiles of a country's road rules: driving side, lights, speed tolerance, default limits (`generic-right.toml`) |
| `data/worlds/` | district descriptions for the generator (`district.toml`, invented); `run.sh` writes their packs to `local/worlds/` |
| `data/text/` | the texts the player reads about exercises and faults, one column per language (`texts.csv`) |
| `data/scenarios/` | recorded drives, each with the faults it must raise; tests and examples for `sim-headless` (`starts/`: start points in the district for the drives) |

## Pinned versions

| What | Version | Where it is pinned |
|---|---|---|
| Rust | rustc 1.98.1 | the repository's nix shell (`nix develop ..`) |
| Rapier 3D (`rapier3d`) | 0.36.1, features `enhanced-determinism`, `serde-serialize` | `Cargo.toml`, `=` |
| postcard | 1.1.3 | `Cargo.toml`, `=` |
| libm | 0.2.16 | `Cargo.toml`, `=` |
| gdext (`godot` crate) | 0.5.5, feature `api-4-7` | `Cargo.toml`, `=` |
| Godot | 4.7.2 stable, official build | `~/.local/share/driving-simulator/tools/godot` |

Exact pins (`=`) mark the libraries whose upgrade changes the simulation's results or the bytes of snapshots and
messages; upgrade them deliberately, never by `cargo update` alone. `Cargo.lock` pins the rest.

## Build and test

Rust runs only through the repository's nix shell. From this folder:

```sh
nix develop .. --command cargo build --workspace --manifest-path Cargo.toml
nix develop .. --command cargo test --workspace --manifest-path Cargo.toml
```

Add `-- --nocapture` to see what the vehicle tests measured (0 to 100 km/h, stopping distance, cornering).

## Run the game (macOS)

```sh
./run.sh
```

It builds `godot-bridge` in the nix shell, generates the district's network pack into `local/worlds/` (the
generator runs here, never in the game), imports the Godot project when a script changed, and opens the game.
Godot 4.7.2 is expected at `~/.local/share/driving-simulator/tools/godot` (set `GODOT` to use another path).
`run.sh` gives Godot a home inside this folder, `local/godot-home/` (git-ignored): Godot's settings and caches and
the game's data (replays, logs, the player's settings) go there, so nothing is written outside the project folder.

The car starts in P with the engine off, including after a reset. In P or N tap Y for ignition, then hold U for
about a second and release it. On a gamepad press the right stick in, then hold the left stick in to start.
Hold the brake to leave P. Tap F or D-pad down through R and N to D. Check your mirrors and shoulder before moving.

W or ↑ accelerates, S or ↓ brakes, A and D or ← and → steer. Space applies the handbrake. R and F move the selector
up and down. Q and E signal turns, which cancel the signal. H switches the hazards, L the lights (off, dipped,
main beam), I the wipers and G sounds the horn. Hold Z, X, C, V or B for the looks the exercise expects before
moving off, reversing or turning. They show the left shoulder, left mirror, centre mirror, right mirror and right
shoulder in order. O changes the view (behind, driver's seat, top). Backspace restarts the exercise.

On a gamepad the right trigger accelerates, the left brakes, the left stick steers and the right stick looks.
D-pad up and down move the selector. The shoulder buttons signal turns. A applies the handbrake, B sounds the horn,
X switches the lights and Y changes the view. Back takes one step back or pauses a drive. Start opens the fault list.
The Controls page shows every key and gamepad input and lets you change the defaults.

The game opens on a main menu: Start, Settings and Quit. Start leads to where to drive (the exercises on the training
ground, free driving in the district, or a route through it), then to the vehicle, one row per file in
`data/vehicles/`. Up and Down or the D-pad move, Enter or A chooses, and Escape or the gamepad's Back goes one step
back. In a drive, Escape opens the pause menu: Resume, Restart, Settings, Main menu. Settings has four pages: the
game (the unit of speed, the view a drive starts in, the helps on screen), the graphics (window or full screen,
vsync, a frame-rate cap, interface size and a quality preset with five values), the sound (the volumes and mute) and the
controls. On the controls page Enter on a control takes the next key, button or stick for it; on the other pages Left
and Right change a value. Every change takes effect at once and is kept in `user://settings.json` for the next run (the
settings are listed in `docs/driving-simulator/sim-game/settings.md`). On the training ground the number keys change
the exercise: 1 bay parking forwards, 2 bay parking in reverse, 3 parallel parking, 4 slalom, 5 emergency stop,
6 stopping at a line, 0 free driving. Keys 7, 8 and M do nothing now: the district and its route are chosen on the
menu. On the route the display gives the next direction ("At the lights, turn left.") and its distance, and the route
ends when you stop near its end. On the streets the road's rules are judged: lights, stop signs, lane limits, solid
lines, the way of the lanes and no-entry signs, the kerbs, the lane for a turn, and the indicator and mirror before
each turn; the top view is then the map, with the street names and the route. The display shows what to do and the number of
faults. Graphics offers Automatic and Larger for menus and driving information. Both fit windows from
960 by 540. The instrument cluster normally sits at the bottom right. It shows the speed (amber above the limit), the speed limit where
the car is (on the dial and as a sign), the selector's position, and the lamps: indicators, hazard lights,
handbrake, dipped and main beam, wipers and horn. It has no rev counter, because the sedan has no engine speed
and no gears. Tab opens the fault list (the drive pauses), and it opens by itself at the finish: each fault with what,
when, where (pins on the map) and why, and its points (yellow or red, from `data/rules/presets/default.toml`).
Enter on a fault plays the drive from 3 s before it; T takes over from the moment on screen. A very long drive's
recording forgets its oldest part: Enter then plays from the earliest moment still recorded, and for a fault from
before that the game says the moment is no longer recorded. A contact with another vehicle ends the attempt, as the
default preset says; no other mistake does. Backspace starts a new one.

Replays: K saves the drive so far to `user://replays/last.replay` (started through `run.sh`, that is
`local/godot-home/Library/Application Support/Godot/app_userdata/Driving Simulator/replays/`), P plays it from
its start, and T, while it plays, takes over at the tick on screen: you drive on from there. A replay plays only
in the build that recorded it, with the same rules preset and exercise; otherwise the game says why it refuses.

Checks of the game without playing it, from this folder, through `run.sh` so that Godot's files stay in `local/`:

```sh
# Without a screen: drives through the real input path, saves, plays and takes over a replay, and prints
# SMOKE OK (exit 0) or SMOKE FAIL (exit 1).
./run.sh --headless --log-file "$PWD/local/logs/smoke.log" res://tests/smoke.tscn --quit-after 1200
# Without a screen, rendering capped at 30 frames per second (add `-- --fps=60` for 60): the drawn car must stay
# within 1 m of the simulated one and move on every frame. Prints DRAWING OK or DRAWING FAIL.
./run.sh --headless --log-file "$PWD/local/logs/drawing.log" res://tests/drawing.tscn --quit-after 900
# Without a screen: Godot builds its folders from HOME (it ignores the XDG variables on macOS), which is how
# run.sh keeps them in local/. Prints PATHS OK with the four folders when they are in local/, PATHS FAIL when not.
./run.sh --headless --log-file "$PWD/local/logs/paths.log" res://tests/paths.tscn --quit-after 60
# Without a screen: drives "stopping at a line" badly on purpose and checks the fault list, the replay from 3 s
# before a fault, the take-over, restarting with the list open, and P from the focused list. Prints EXERCISE OK or
# EXERCISE FAIL.
./run.sh --headless --log-file "$PWD/local/logs/exercise.log" res://tests/exercise.tscn --quit-after 9000
# Without a screen: in the emergency stop, STOP shows exactly while the state on screen has the signal, also when
# a fault is replayed from before the signal. Prints STOP SIGN OK or STOP SIGN FAIL.
./run.sh --headless --log-file "$PWD/local/logs/stop_sign.log" res://tests/stop_sign.tscn --quit-after 3000
# Without a screen: a new exercise starts clean: switches pressed and events not yet taken in the previous one do
# not reach it. Prints EXERCISE CHANGE OK or EXERCISE CHANGE FAIL.
./run.sh --headless --log-file "$PWD/local/logs/exercise_change.log" res://tests/exercise_change.tscn --quit-after 1500
# Without a screen: finishes that meet a change of the timeline. A finish that a rewind replaced does not reach the
# game (read before the rewind, or arriving with it); a refused replay keeps the last update and its finish; a
# restart with the finish unread starts a new attempt. `-- --case=C` starts at a later case. Prints REWIND FINISH
# OK or REWIND FINISH FAIL.
./run.sh --headless --log-file "$PWD/local/logs/rewind_finish.log" res://tests/rewind_finish.tscn --quit-after 30000
# Without a screen: the instrument cluster shows the simulation's speed, limit and selector, and its lamps light
# and go dark with main beam, the handbrake, the hazard lights (with their flash), the horn and the wipers; in a
# replay the handbrake lamp follows the recording, not the keys. Prints INSTRUMENTS OK or INSTRUMENTS FAIL.
./run.sh --headless --log-file "$PWD/local/logs/instruments.log" res://tests/instruments.tscn --quit-after 3000
# Without a screen: the menu's modes say which drives are in traffic (the district's two); free driving in the
# district has vehicles near the car; then part of the route through the district, on the check's own copy of it
# without traffic: its directions, the lights changing (and drawn so), the drive through on red, the fault in the
# list with its place and words, and its replay. Prints DISTRICT OK or DISTRICT FAIL.
./run.sh --headless --log-file "$PWD/local/logs/district.log" res://tests/district.tscn --quit-after 6000
# Without a screen: the streets' drawing: a broken centre line painted in dashes, no kerb across the entrances of
# parking bays and one behind them. Prints STREET DRAWING OK or STREET DRAWING FAIL.
./run.sh --headless --log-file "$PWD/local/logs/street_drawing.log" res://tests/street_drawing.tscn --quit-after 600
# Without a screen, with real key and gamepad events: the main menu, the modes and the vehicles, a step back from
# each, the settings' screens from the main menu and the pause menu, the pause menu (a finish waits for Resume, also
# through the settings), the number keys, the vehicle step on folders of its own, and Quit. Its files go into a new
# folder for each run. Prints MENU OK or MENU FAIL.
mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/menu.XXXXXX")" && ./run.sh --headless --log-file "$run/menu.log" res://tests/menu.tscn --quit-after 7000 -- --run-dir="$run"
# Without a screen, with real key and gamepad events: every setting of the game, graphics and sound pages changed on its
# page and read back from the store, the file and the engine; a drive recorded under one set of settings replays the
# same under another; a new process finds the settings kept; the file's edges (damaged, empty, unreadable, newer, failed
# writes). Its files go into a new folder for each run; the player's own file it never writes, and reads only before and
# after, to prove it unchanged. `-- --from=D` starts at a later part, for working part by part. Prints SETTINGS OK or
# SETTINGS FAIL.
mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/settings.XXXXXX")" && ./run.sh --headless --log-file "$run/settings.log" res://tests/settings.tscn --quit-after 10000 -- --run-dir="$run"
# Without a screen, with real key, button and stick events: the controls page against the engine's input map; every
# control changed on it, kept and found again by a new process; an input another control has refused by name; the open
# fault list; a drive replayed the same after every control changed; a seeded walk of changes, which `-- --seed=N` walks
# again; a control added to a copy of the declaration. Its files go into a new folder for each run, and the player's own
# are never written. Prints CONTROLS OK or CONTROLS FAIL.
mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/controls.XXXXXX")" && ./run.sh --headless --log-file "$run/controls.log" res://tests/controls.tscn --quit-after 12000 -- --run-dir="$run"
# Starting with keys and stick presses, refusals, help and replay. Look for ENGINE START OK.
mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/engine_start.XXXXXX")" && ./run.sh --headless --log-file "$run/engine_start.log" res://tests/engine_start.tscn --quit-after 6000 -- --run-dir="$run"
# Without a screen: free driving in the tests' vehicle of three axles and in the sedan: the drawn car has a wheel for
# each of the simulation's, of its axle's size, in its place, rolling and steering as it does. Prints WHEELS OK or
# WHEELS FAIL.
./run.sh --headless --log-file "$PWD/local/logs/wheels.log" res://tests/wheels.tscn --quit-after 2400
# Without a screen: the driven vehicle's model, built from the description the simulation sends: a part of each role
# with its inset faces read back from the engine, the largest model a file can ask, the tests' vehicle of three axles
# with its twin tyres and lamps, and the sedan as the game drew it before. A file described the same keeps the model;
# one that differs in a part, a lamp, the eye or its tyres gets a new one. Its files go into a new folder for each run.
# Prints VEHICLE MODEL OK or VEHICLE MODEL FAIL.
mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/vehicle_model.XXXXXX")" && ./run.sh --headless --log-file "$run/vehicle_model.log" res://tests/vehicle_model.tscn --quit-after 3000 -- --run-dir="$run"
# Without a screen: a row of the fault list whose fault the recording no longer holds. The first command writes a
# replay that starts after a fault it lists. The check plays it, chooses that row and reads in the message line that
# the moment is no longer recorded, with the drive left as it was. Its files go into a new folder for each run.
# Prints ROW GONE OK or ROW GONE FAIL.
mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/row_gone.XXXXXX")" && nix develop .. --command cargo run -q --example replay_after_a_fault -- "$run/after_a_fault.replay"
./run.sh --headless --log-file "$run/row_gone.log" res://tests/row_gone.tscn --quit-after 3000 -- --run-dir="$run"
# With a screen: the menu's main screen, modes, vehicles, settings' list and pages, and pause menu, the tests' vehicle
# of three axles from its side and its rear (vehicle-three-axle-side.png, vehicle-three-axle-rear.png), every exercise
# from above and from behind the car, the district's lights, signs and map, the draw distance at 300 m and 3000 m, one
# picture per view, and the instrument cluster with its lamps lit (instruments.png); then full screen and windowed,
# each read back with the places of the cluster, the keys and STOP (SETTINGS SCREEN lines, settings-full-screen.png),
# and vsync off and on; quits by itself.
./run.sh --resolution 1280x720 --log-file "$PWD/local/logs/screenshots.log" -- --screenshots="$PWD/local/screenshots"
```

A scene that never reaches its end exits 0 at `--quit-after`, so read the printed `OK` line.

Started without `run.sh`, Godot writes its settings, caches and the game's data under
`~/Library/Application Support/Godot/` and `~/Library/Caches/Godot/`. Start everything through `run.sh`: only
then does Godot's start-up, which runs before any of this project's code, stay inside this folder. Started
directly, Godot makes sure the game's user folder exists under `~/Library` (creating it if it is missing), starts
its log there unless `--log-file` says otherwise, and, with a window, sets up its shader caches there. So a check
started without `run.sh` fails at once (`game/local_home.gd`), and an `OK` line means its Godot ran inside this
folder from the start. `run.sh` imports the project again after a script changed; Godot then adds a `.uid` file
(its resource id) next to each new script.

## Run without a screen

```sh
nix develop .. --command \
  cargo run --manifest-path Cargo.toml --bin sim-headless -- data/scenarios/pull-away-brake-turn.toml
```

It prints the car's path as CSV (`tick,x_m,y_m,z_m,heading_deg,speed_kmh,selector`), then one line per fault
(`# fault tick=… kind=… x=… z=… tier=… points=…`), the finish and stop-signal ticks, and, last,
`# final_tick=N state_hash=…`. Scenario files are described in `crates/sim-server/src/scenario.rs`; each names its
vehicle, exercise and rules preset and the faults it must raise. Add `--check` to fail (exit 1) unless the drive
raises exactly those faults and finishes as the file says (the tests run every file this way), and `--tcp` to run
the same scenario over a loopback TCP connection (the server listens on a free port of 127.0.0.1); the output is
the same. A drive in the district reads the network's pack from `--worlds <folder>` (by default `local/worlds`,
which `./run.sh` fills). The slalom drives are written by `cargo run --example record_slalom`, the district's by
`cargo run -p sim-server --example record_district` (see the files).

## Licences

Code that ships is MIT, BSD, Apache 2.0 or zlib, plus gdext under MPL-2.0 (unmodified). Every dependency and its
licence: `THIRD_PARTY.md`.
