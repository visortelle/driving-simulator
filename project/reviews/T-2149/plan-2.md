# T-2149, plan 2: the game opens on a menu, and a drive starts by choosing a mode and then a vehicle

Planner and builder: Claude Opus 5.5 (effort max), 2026-12-07. Plan 1 was written by Claude Fable 5.2 on 2026-12-06.
Plan reviewer: Codex gpt-6-astra (round 1: `revise`, `project/reviews/T-2149/plan-1.answer.json`).

Every path is relative to the repository's root. Inside `driving-simulator/` the short forms `game/…`, `crates/…` and
`data/…` are used. Every `file:line` comes from a read made in this session on 2026-12-07, after the traffic tasks
(T-2098 to T-2101) and the page tasks (T-2090 to T-2095) changed the code and the pages. Nothing is carried over from
plan 1 without a new read. This plan replaces plan 1 whole; section 14 says what changed and why.

## 1. Is the task still worth doing as written?

**Still needed, as written; size m.** The line is on the work log (`project/work/T-2149.md`, 2026-12-07).

- Nothing has built the menu. The start menu is still one panel with three buttons whose words are in the script
  (`game/main.gd:593-617`), shown at start-up (`:161`) and by M (`:309-313`). The exercises are a constant on the
  number keys (`:19-21`, `:314-318`); the worlds (`:23-25`), the first exercise (`:22`) and the vehicle (`:16`) are
  constants.
- What changed since the task was filed, and what this plan keeps of it:
  - T-2101 (status `review`, `project/tasks/T-2101.md:6`) marks the drives in traffic on the old menu.
    `_name_drives_in_traffic` (`game/main.gd:620-627`) asks the bridge's `exercise_has_traffic`
    (`crates/godot-bridge/src/lib.rs:891-900`) and writes ", in traffic" into the buttons kept in `menu_choices`
    (`game/main.gd:104-105`, filled at `:615`). Its district check reads that list (`game/tests/district.gd:56-64`).
    The mode picker keeps the mark (section 4.7). The check's reading needs three changed lines and two changed
    comments in a file that is not this task's; the coordinator allowed exactly that edit (section 11, question 1).
  - The district's two exercises now start traffic (`data/exercises/district.toml:11`,
    `data/exercises/district_route.toml:12`), and the bridge refuses traffic without a road network
    (`crates/godot-bridge/src/lib.rs:1084-1089`). The modes' description must start them on their world, and its test
    says so (section 5, step 2).
  - The vehicles' design is a draft spec now (`project/specs/SPEC-sim-vehicles.md:7`). It puts the classes each mode
    admits into this task's description of the modes (`:466-470`). Of the catalogue that will feed the menu it says
    "A file that fails its check is left out and named in the game's log; it never stops the menu" (`:490`, and
    `:658`). The vehicle picker follows that rule now (section 4.7).
- No decision or spec amendment has overtaken the task. The owner's words are quoted in the task
  (`project/tasks/T-2149.md:58`) and kept in `project/reviews/T-2148/words.md`.

## 2. What is built, in short

1. **One description of the modes**, `data/modes/modes.csv`: the three ways to drive of today are its three rows.
2. **One function in the bridge**, `vehicle_files(folder)`: the vehicle files of a folder, each read by the
   simulation's own parser, with the name and the four numbers a player chooses by.
3. **A menu panel**, `game/menu.gd`: a heading, rows that take the focus, a note and a line of keys. It knows nothing
   of the simulation, and while it is open it keeps every key and gamepad button from the game.
4. **A reader of the modes**, `game/modes.gd`.
5. **The flow in `game/main.gd`**: main menu (Start, Quit) → mode → vehicle → drive; Escape or the pad's Back goes one
   step back. In a drive, Escape opens the pause menu (Resume, Restart, Main menu); the simulation is paused through
   the server, and only one panel owns the screen at a time (section 4.7).
6. **Texts** in `data/text/texts.csv`, and the texts' test extended to them, to the modes' description and to the
   vehicle files.
7. **A new check without a screen**, `game/tests/menu.tscn`, written before the game changes, with its files in a
   folder made for each run.
8. **The game's page**, `docs/driving-simulator/sim-game/README.md`, and the sentences of
   `driving-simulator/README.md` and `driving-simulator/docs/architecture.md` that the change makes false.

Not touched: `crates/sim-core/src`, `crates/sim-server`, `crates/sim-protocol` (no message, and the protocol's version
stays), the recorded drives, `Cargo.toml`, `Cargo.lock`, `run.sh`, `game/project.godot`, `game/fault_list.gd`,
`game/texts.gd`, `game/car_model.gd`, and every existing check, except three lines and two comments of
`game/tests/district.gd`, which the coordinator allowed (section 11, question 1).

## 3. The facts the plan rests on

### 3.1 The game today: `game/main.gd`, 762 lines

- Preloads (`:12-14`). Constants: `VEHICLE_FILE` (`:16`), `RULES_FILE` (`:17`), `EXERCISE_FILE` (`:18`), `EXERCISES`
  with nine keys in number-key order (`:19-21`), `FIRST_EXERCISE := "bay_forwards"` (`:22`), `WORLDS` (`:23-25`),
  `WORLD_FILE` (`:26`), `PROFILE_FILE` (`:27`), `REPLAY_FILE := "user://replays/last.replay"` (`:32`), `VIEW_NAMES`
  (`:36`).
- The help block (`:37-41`). Its fourth line is
  `"1-6 exercises, 0 free driving, 7 district, 8 route · M menu · Backspace restart\n"` (`:40`).
- Keys and buttons are bound in one place. `KEYS` (`:42-68`) holds `"reset": [KEY_BACKSPACE]` (`:61`),
  `"fault_list": [KEY_TAB]` (`:62`), `"change_view": [KEY_O]` (`:63`) and `"menu": [KEY_M]` (`:67`). `PAD_BUTTONS`
  (`:69-74`): A handbrake, B horn, X lights, Y view, Back reset, Start fault list, D-pad up and down the selector, D-pad
  left hazard, D-pad right wipers, the shoulders the indicators. `_bind_inputs` (`:470-481`) adds a `KEYS` action when
  it is missing (`:472-473`) and binds the pad's buttons to the same actions (`:478-481`).
- Public members: `autopilot` (`:95`), `sim` (`:97`), `failure` (`:99`), `exercise` (`:101`), `fault_list` (`:103`),
  `menu_choices` (`:104-105`), `texts` (`:106`). Private: `_car: CarModel` (`:108`), `_streets` (`:111`),
  `_traffic: TrafficView` (`:113`), `_menu: PanelContainer` (`:114-115`), `_cameras` (`:119`), `_view` (`:120`),
  `_driver_camera` (`:134`), `_shots_folder` (`:138`).
- `_ready` (`:143-168`): the inputs (`:147`); the display (`:149`); the bridge made by name through `ClassDB`
  (`:150-156`); `_name_drives_in_traffic()` (`:157`); `start_exercise(FIRST_EXERCISE)` (`:158-160`); the menu shown
  unless this is the screenshot run (`:161`); the car's model built once from the bridge's sizes, hidden (`:162-165`);
  the cameras (`:166`).
- `start_exercise(key: String, exercise_file := "") -> bool` (`:171-220`) is the one place that starts a simulation.
  It builds the three file paths (`:175-177`). For a key in `WORLDS` it calls `start_world(…, pack, profile, 1)`, else
  `start(…, 1)` (`:179-183`). A failure is final: the reason is shown and `sim = null` (`:184-187`). Then
  `exercise = key` (`:188`), the menu hidden (`:189`), the ground, streets and traffic rebuilt (`:190-212`), the car
  hidden until its first state (`:213-215`), the fault list closed (`:216`). The second parameter is used by
  `game/tests/district.gd:85` and `game/tests/traffic_frames.gd:54`.
- `_physics_process` sends zero controls while the menu is visible, unless an autopilot drives (`:223-230`).
- `_process` (`:233-285`) gives the bridge's events to `_on_event` every frame (`:255-256`) and writes the task's line
  with `EXERCISES.find(exercise)` (`:277-279`).
- `_on_event` (`:288-301`): "Reset" closes the fault list (`:291-293`); "Finished" opens it (`:300-301`).
- `_unhandled_input` (`:304-348`): the view (`:305-306`); nothing more without a simulation (`:307-308`); M toggles the
  menu (`:309-313`); a number key starts `EXERCISES[number]` (`:314-318`); Tab opens or closes the list (`:319-324`);
  the switches and the selector (`:325-332`); Backspace closes the list and resets (`:335-337`); K, P and T
  (`:338-348`).
- The fault list pauses the server when it opens (`:353-362`) and resumes it when a visible list closes (`:372-382`,
  the resume at `:381-382`). Choosing a fault plays from before it (`_on_fault_chosen`, `:397-404`).
- The driver's camera is a child of the car's model, at `(-0.37, 0.62, 0.55)` (`:497-500`); `_set_view` (`:512-514`).
- `_build_hud` ends with `_build_menu(layer)` (`:590`); `_build_menu` (`:593-617`); `_name_drives_in_traffic`
  (`:620-627`); `_fail` (`:653-657`); `drive_off` (`:661-665`).
- The screenshot run walks `EXERCISES` (`:670-738`, the loop at `:672`); `_save_picture` (`:757-762`).
- Helpers. The fault list is a panel built in code, hidden at first, with the signals `selected` and `chosen`
  (`game/fault_list.gd:6-7`, `:17`); `open(sim, texts, heading)` (`:46`) gives its list the focus when it has rows
  (`:68`); `close()` (`:73`). Texts are read by column name (`game/texts.gd:10-21`); `text(key)` (`:28`) gives the
  key itself when it is missing. `CarModel.build(body_center, body_half, wheel_radius, wheel_width)`
  (`game/car_model.gd:26`) adds children; it has no rebuild. `LocalHome.inside()` (`game/local_home.gd:15`).
- `game/project.godot` has no input section; the window is 1280 by 720 (`:15-16`).

### 3.2 What the existing checks need

- Ten checks without a screen are listed in `driving-simulator/README.md:108-144`. An eleventh,
  `game/tests/traffic.tscn`, has its command in its header (`game/tests/traffic.gd:23`, `--quit-after 40000`, about
  five minutes in T-2100's work log). Two more refuse to run without a window and are not run here:
  `traffic_pictures` and `traffic_frames` (`game/tests/traffic_pictures.gd:28`, `game/tests/traffic_frames.gd:44`).
- `rewind_finish` needs the start-up simulation running in `bay_forwards` (`game/tests/rewind_finish.gd:44`). It drives
  it with an autopilot behind the start-up menu (`:94-114`) and expects the fault list to open there on the finish
  (`:131-134`). It calls `_main._unhandled_input` directly with actions (`:166-169`, `:237-240`).
- `exercise_change` resets the start-up simulation with `sim.reset()` and needs it running
  (`game/tests/exercise_change.gd:29-31`, `:45-46`).
- Only one check sends a real event, `game/tests/exercise.gd:123`, after `start_exercise("stop_line")` (`:34`) has
  closed the menu.
- The keys the checks give `start_exercise`: free, bay_forwards, stop_line, emergency_stop, district and district_route
  (a search for `start_exercise(` in `game/tests`). Two calls pass their own exercise file (`district.gd:85`,
  `traffic_frames.gd:54`).
- The members the checks use (a search for `_main.` in `game/tests`): `sim`, `failure`, `exercise`, `autopilot`,
  `texts`, `fault_list`, `start_exercise`, `drive_off`, `_open_fault_list`, `_close_fault_list`, `_unhandled_input`,
  `_process`, `set_process`, `_message`, `_car`, `_streets`, `_traffic`, `_instruments`, `_stop_sign`, `_set_view`,
  `VIEW_NAMES`, `REPLAY_FILE`, `REPLAY_LEAD_TICKS`; and `menu_choices`, at `game/tests/district.gd:58` only. No check
  reads `EXERCISES`, `WORLDS`, `VEHICLE_FILE`, `FIRST_EXERCISE` or `_menu` (a search for those names in `game/`).
- The checks' shape: `LocalHome.inside()` first, the main scene instantiated, `<NAME> OK` or `<NAME> FAIL` printed, then
  `quit(0)` or `quit(1)`. A scene that never ends exits 0 at `--quit-after`, so only the OK line counts
  (`driving-simulator/README.md:150`). The traffic check keeps its replays in a temporary folder of its own
  (`game/tests/traffic.gd:71`).
- `run.sh` builds the bridge (`driving-simulator/run.sh:20`), writes the district's pack on every run (`:21-23`), and
  imports the project when a script is newer than the class cache (`:28-31`).

### 3.3 The server and the bridge

- Pause sets a flag (`crates/sim-server/src/host.rs:150`); Resume clears it and the schedule (`:151-154`). A live tick
  runs only when the server is not paused (`:389-395`). Input that arrives in real time is only held (`:124-128`).
- A reset while a replay plays is declined with "a replay is playing: take over before resetting" (`:155-161`).
  Otherwise it is answered at once and applied at the next live tick (`:162-167`).
- Pause holds back no event the server has already sent: a "Finished" computed before the pause still reaches the game
  (the reviewer's finding in round 1).
- A contact with another vehicle ends the attempt, as the default preset says (`driving-simulator/README.md:98-99`,
  since 2026-12-07). It ends it with the same event as any finish: the judge sets the finish and pushes
  `Event::Finished` (`crates/sim-core/src/judge.rs:627-633`), which the bridge gives the game as "Finished"
  (`crates/godot-bridge/src/lib.rs:270`), and `main.gd` opens the fault list on it (`game/main.gd:300-301`).
- The protocol is at version 9 since 2026-12-07 (`crates/sim-protocol/src/codec.rs:15`: a contact's fault carries two
  speeds). Neither the bridge nor `main.gd` changed for it, and this task changes no message and no version.
- A replay is accepted only for the same setup (`same_setup`, `:303`): the car's dimensions, the exercise, the rules
  and the world. Other vehicle parameters may differ, so a replay accepted is not proof of the same vehicle file.
- The bridge: `exit_tree` stops the server (`crates/godot-bridge/src/lib.rs:66-71`). `start` (`:78-88`) and
  `start_world` (`:92-105`) go through `start_with`, which stops the running simulation first (`:905-923`). `stop` drops
  the welcome, the timeline and the presses (`:107-117`). `reset`, `pause` and `resume` send one control each
  (`:164-177`). `vehicles_near` gives the other drivers (`:843-879`). `exercise_has_traffic` reads an exercise file "for
  the start menu" and starts nothing (`:891-900`). `start_server` parses the vehicle with `VehicleParams::from_toml`
  (`:1076-1077`) and refuses traffic without a world (`:1084-1089`).
- The bridge's import from sim-core (`:16-19`) holds `VehicleParams`, `TrafficChoice` and `traffic_of`, but not `Drive`;
  sim-core exports `Drive` and `VehicleParams` (`crates/sim-core/src/lib.rs:45-46`).
- The bridge says of itself "No game logic" (`crates/godot-bridge/src/lib.rs:1-4`). It depends on godot and the three
  simulation crates (`crates/godot-bridge/Cargo.toml:13-17`) and has no tests of its own.

### 3.4 A vehicle file and its parser

- `VehicleParams` (`crates/sim-core/src/vehicle/params.rs`): `name` (`:9`); `body` (`:10`) with `mass_kg` (`:42`);
  `wheels` (`:11`) with `wheelbase_m` (`:62`) and `drive` (`:66`), whose enum `Drive` is written in lower case
  (`:52-53`); `engine` (`:14`) with `max_power_kw` (`:89`). `from_toml(text) -> Result<VehicleParams, String>` parses
  and checks (`:117`).
- `data/vehicles/` holds one file, `sedan.toml`: `name = "Family sedan"` (`:10`), `mass_kg = 1450.0` (`:13`),
  `centre_of_mass_height_m = 0.55` (`:18`), `wheelbase_m = 2.70` (`:22`), `radius_m = 0.32` (`:24`),
  `drive = "front"` (`:26`), and `max_power_kw = 85.0`, "power at the wheels" (`:40`).
- `data/exercises/` holds nine files and `data/worlds/` one, `district.toml`. There is no `data/modes/` (a file search).

### 3.5 Texts and their test

- `data/text/texts.csv`: the header `key,en` (`:1`); `route.off` says "…or press M for the menu." (`:32`). No key begins
  with `menu.` or `mode.`.
- `crates/sim-core/tests/texts.rs`: the file is included at compile time (`:11`); a CSV reader, `rows` (`:14`); the test
  `every_fault_kind_and_exercise_has_its_texts_once` (`:36-37`) takes the exercises from `common::EXERCISES` (`:56`)
  and refuses five claims (`:90-93`): "exam", "licence", "license", "lesson" and "driving test", as substrings.
- `data/text/README.md` lists the families of keys (`:6-13`, the route's included) and what the test checks (`:15-16`).

### 3.6 The tasks and the spec around this one

- SPEC-sim-vehicles, a draft. The classes a mode admits and whether it takes a trailer are data in this task's
  description of the modes (`:466-470`). Free driving in the district will not offer the rigid truck or the
  semi-trailer; the training ground's exercises are laid out for a car; free driving on the training ground takes every
  vehicle (`:478-483`). The catalogue is one function in sim-server; a file that fails its check is left out and named
  in the game's log (`:487-490`); one bad file never fails the menu (`:658`). The catalogue and the trailer step are
  T-2215's (`:621`).
- T-2150 (settings) adds a Settings entry to the main menu and the pause menu. T-2155 (help under the pointer) reads
  the keys from the input map and gives help to the rows of both menus. T-2151 (the vehicles' design) and T-2153 (the
  controllers) come after.
- T-2101 is in review, after two external rounds with one finding open (`project/tasks/T-2101.md:6`, `:64`, `:68`). The
  open finding is the menu's picture.

### 3.7 Documentation and the tracker

- No page exists under `docs/driving-simulator/sim-game/` (a file search). The area `sim-game` covers
  `driving-simulator/game` and `driving-simulator/crates/godot-bridge` (`project/areas.yaml:682-690`).
- `track docs new <page> <title> --type …` (`project-tracker/packages/cli/src/program.ts:731-751`);
  `track docs touch <id> <side> <page>` (`:710-721`). A capability page's sections, in order: In short, How it behaves,
  Limits, What exists, How it works, Known gaps, Where, and the generated Open work
  (`project-tracker/packages/core/src/docids.ts:205-212`, `:254`). A page's `code:` list drives the stale detection
  (`docs/tooling/documentation-rules.md:80`).
- `driving-simulator/README.md`: the gamepad's line (`:82-84`), the start menu paragraph (`:86-88`), the checks
  (`:106-148`), the screenshot run (`:145-147`).
- `driving-simulator/docs/architecture.md`: the game (`:33-36`); the exercise keys (`:59-60`, still true after this
  change); the start menu with M and keys 7 and 8 (`:61-63`, false after it).
- `docs/driving-simulator/sim-traffic/README.md:74` (T-2101's) says the start menu names the drives in traffic. The
  mode picker still does, so the sentence stays true.
- A plan's `build` verdict is logged before the first edit; where the code contradicts the plan, the code wins and the
  handoff says so (`docs/tooling/reviews.md:150-153`). The cross-review follows the build (`:41`).

### 3.8 The engine's input routing: what is read, what the check proves

Read by the reviewer in the pinned engine's source (round 1): `_unhandled_input` goes from the last node in tree order
upward, so the menu, which sits below Main, sees an event before Main does; a Button answers `ui_accept` on release.

Not read by anyone, so the check proves each before anything rests on it (section 6, parts A, B, D, G and H):

- E1. The engine's own `ui_up`, `ui_down` and `ui_accept` are bound to the arrows, Enter and Space, the D-pad and A.
  The project has no input section, so the engine's defaults apply.
- E2. Escape and the pad's Back pass a focused Button on to `_unhandled_input`.
- E3. Escape passes the fault list's focused ItemList on to `_unhandled_input`.
- E4. An injected gamepad button reaches the controls and `_unhandled_input` as an injected key does.
- E5. `get_tree().quit()` lets the check's `_exit_tree` print.

If E1 fails for an action, `_bind_inputs` adds the missing event to that engine action (one loop). If E3 fails, a
short `Main._input` takes `back` while the fault list is open, since `_input` comes before the controls. If anything
else is false, the builder writes QUESTION.md with the check's output.

## 4. The design

### 4.1 The modes' description: `data/modes/modes.csv`

```
key,title,description,exercises,first,world
training_ground,mode.training_ground.title,mode.training_ground.description,free bay_forwards bay_reverse parallel slalom emergency_stop stop_line,bay_forwards,
district,mode.district.title,mode.district.description,district,district,district
district_route,mode.district_route.title,mode.district_route.description,district_route,district_route,district
```

- `key`: the mode's stable name. `title` and `description`: text keys in `data/text/texts.csv`.
- `exercises`: the keys of exercise files, separated by spaces. In a mode with several, the place in the list is the
  number key, from 0: the training ground's list is today's keys 0 to 6 in today's order (`game/main.gd:19-21`).
- `first`: the exercise a drive in this mode starts in. The training ground starts in `bay_forwards`, as the start-up
  and the old button do (`:22`, `:608`).
- `world`: the name of the road network's pack, `local/worlds/<world>.network` (`:26`); empty for none.
- Columns are found by the header's names, so a later column (the classes a mode admits,
  `project/specs/SPEC-sim-vehicles.md:466-467`) changes no reader.
- The rules profile stays the one constant (`game/main.gd:27`): it is not a property of a mode today.
- The test of section 5 (step 2) holds the file to these rules: the first three keys are today's three; every exercise
  file under `data/exercises/` is listed by exactly one mode, and every listed key is a file; `first` is in its mode's
  list; a world has its description `data/worlds/<world>.toml`; an exercise with traffic sits in a mode with a world,
  since the bridge refuses traffic without one (`crates/godot-bridge/src/lib.rs:1084-1089`); the training ground's list
  is today's order.
- Why CSV, when the other data files are TOML: GDScript reads CSV as it reads the texts (`game/texts.gd:15-21`), and the
  Rust test already has a CSV reader (`crates/sim-core/tests/texts.rs:14`). TOML would need a reader in GDScript, or a
  function in the bridge that parses modes, which is game logic in the bridge, or a parser in sim-core, which is not
  this task's. When T-2215's catalogue in sim-server reads the modes, it may move them to TOML; the readers are two,
  `game/modes.gd` and the test.
- No README beside it, which plan 1 had: the game's page says where the modes are and how one is added (section 7), and
  its `code:` list names `driving-simulator/data/modes`, so the stale detection covers the file.

### 4.2 `game/modes.gd` (new)

A `RefCounted`, like `game/texts.gd`. `_init(file := FILE)` reads the file once, with
`const FILE := "res://../data/modes/modes.csv"`; a row shorter than the header is skipped.

- `all() -> Array[Dictionary]`: the modes in the file's order, each `{key, title, description, exercises, first,
  world}`, with `exercises` as a `PackedStringArray`.
- `get_mode(key) -> Dictionary`: that mode, or `{}`.
- `mode_of(exercise) -> Dictionary`: the first mode whose list holds the exercise, or `{}`.

Main keeps it in a public `modes`, which a check may replace with one read from another file.

### 4.3 The bridge: `vehicle_files(folder)` in `crates/godot-bridge/src/lib.rs`

One `#[func]` in the `#[godot_api] impl SimBridge` block, right after `exercise_has_traffic` (`:891-900`), its sibling
for the menu:

```rust
/// The vehicle files directly in the folder at the file system path `folder`, for the menu: every file whose name
/// ends in ".toml", in the order of their paths, each read and checked by the simulation's own parser (as `start`
/// does). One dictionary a file: "file" (its path), "error" ("" or why the simulation cannot use it), and, for a file
/// without an error, "name", "mass_kg", "wheelbase_m", "power_kw" (at the wheels) and "drive" ("front", "rear" or
/// "all"). A folder that cannot be read gives an empty list. It starts nothing and changes nothing.
#[func]
fn vehicle_files(&self, folder: GString) -> VarArray
```

- `std::fs::read_dir`, regular files with the extension `toml` only, the paths sorted; each read with `read_to_string`
  and parsed with `VehicleParams::from_toml`, as `start_server` does (`:1076-1077`).
- `name` = `params.name`, `mass_kg` = `params.body.mass_kg`, `wheelbase_m` = `params.wheels.wheelbase_m`,
  `power_kw` = `params.engine.max_power_kw`, `drive` by a `match` over `Drive`, which joins the import (`:16-19`).
- It returns a `VarArray` of `VarDictionary`. (A typed array of dictionaries would do as well: plan 1 was wrong to
  call the untyped list necessary. GDScript iterates either.)
- The name `vehicle_files` keeps it apart from `vehicles_near`, the other drivers (`:843-879`).
- No game logic: which file is shown, left out or chosen is the game's. No new dependency.
- The seam: SPEC-sim-vehicles puts the catalogue in sim-server (`project/specs/SPEC-sim-vehicles.md:487-490`, T-2215).
  This function is the smallest step that serves today's folder. T-2215 replaces its body, or the function, with the
  catalogue's, and the game's rows read the same keys. Building the catalogue now would change sim-server, which is not
  this task's.
- Cost: every file is read and parsed each time the vehicle step opens, about the files' bytes plus the sort of V
  paths. One file today; the check times the call (section 6, part F). The step's opening is not constant in the number
  of files; that is fine for a local folder of a few files, and the catalogue may list once.
- Tested through the real engine by the check (part F), with real files. The crate has no Rust tests, and none is
  added: it is a library Godot loads, and the check exercises it where it runs.

### 4.4 Texts: 23 new rows in `data/text/texts.csv`, one changed

Plain ASCII, as every row is today. None contains "exam" (so no "example"), "licence", "license", "lesson" or
"driving test".

```
menu.title,"Driving Simulator"
menu.start,"Start"
menu.quit,"Quit"
menu.back,"Back"
menu.keys,"Up and Down: choose. Enter: select. Escape: one step back. Gamepad: D-pad, A and Back."
menu.mode.heading,"Where do you want to drive?"
menu.mode.in_traffic,"{title}, in traffic"
menu.vehicle.heading,"Which vehicle?"
menu.vehicle.numbers,"{mass} kg, wheelbase {wheelbase} m, {power} kW at the wheels, {drive}"
menu.vehicle.drive.front,"front-wheel drive"
menu.vehicle.drive.rear,"rear-wheel drive"
menu.vehicle.drive.all,"all-wheel drive"
menu.vehicle.none,"No vehicle file that the simulation can read was found."
menu.pause.heading,"Paused"
menu.pause.resume,"Resume"
menu.pause.restart,"Restart"
menu.pause.main,"Main menu"
mode.training_ground.title,"Exercises on the training ground"
mode.training_ground.description,"Parking, the slalom, the emergency stop and stopping at a line. Keys 1 to 6 change the exercise, 0 is free driving."
mode.district.title,"Free driving in the district"
mode.district.description,"Drive anywhere in the streets, by their signs, lights and limits."
mode.district_route.title,"A route through the district"
mode.district_route.description,"Follow the directions from junction to junction to the end of the route."
```

Changed, because M goes: `route.off` (`:32`) becomes
`"You have left the route. Find your way back to it when it is safe, or press Escape for the menu."`

The script fills the placeholders with `String.format`: mass and power as whole numbers, the wheelbase with two
decimals, `{drive}` with the text of `menu.vehicle.drive.<drive>`, `{title}` with the mode's title. No message of the
parser or the file system reaches the screen (section 4.7, the vehicle step). The vehicle's name is the one thing the
menu shows that is not in the texts file: item 3 asks for the name read from the file. The texts' test checks every
vehicle file's name for the five claims instead (section 5, step 2).

### 4.5 The menu panel: `game/menu.gd` (new)

A `PanelContainer` built in code and hidden at first, like the fault list (`game/fault_list.gd:17`), in the default
theme (the game's present look), centred in the window. It holds no text of its own and calls nothing of the
simulation.

```gdscript
signal chosen(id: String)   # a row was chosen: Enter, Space, the pad's A, or a click
signal back                 # Escape or the pad's Back, while the menu is open
var screen := ""            # the screen shown, "" while closed
func open(screen_name: String, heading: String, rows: Array[Dictionary], focus_id := "", note := "") -> void
func close() -> void
func set_keys_line(text: String) -> void
# For the check: what is on the screen.
func heading_text() -> String
func note_text() -> String
func row_ids() -> Array[String]
func row_title(id: String) -> String
func row_detail(id: String) -> String
func focused_id() -> String   # the id of the row that holds the focus, or ""
```

- A row is `{id, title, detail}`, the detail optional. It is drawn as a `Button` with the title and, when it has a
  detail, a wrapped label under it in a smaller size.
- `open` replaces the rows: the old ones leave the tree at once and are freed with `queue_free`, never `free`, because a
  row may be replaced while its own `pressed` signal is being delivered. It sets `screen`, shows the panel and gives the
  focus to the row `focus_id`, or else to the first row.
- The rows' focus neighbours are set explicitly: up and down to the row before and after, the first row's up and the
  last row's down to the row itself, and left, right, next and previous to the row itself. The focus therefore never
  leaves the menu, only Up and Down move it (Tab, which is also the engine's `ui_focus_next`, does nothing in a menu),
  and moving it does not rest on the layout's geometry.
- `close` hides the panel, sets `screen = ""` and releases the focus explicitly when one of its rows holds it (the
  focus owner, `get_viewport().gui_get_focus_owner()`, inside the panel), so that Space and the D-pad belong to the
  drive again. It never takes the focus from another control, such as the fault list's.
- While the menu is open it keeps every key and gamepad button from the game:

  ```gdscript
  func _unhandled_input(event: InputEvent) -> void:
      if not visible:
          return
      if event.is_action_pressed("back"):
          back.emit()
      if event is InputEventKey or event is InputEventJoypadButton:
          get_viewport().set_input_as_handled()
  ```

  The event is marked handled after `back` was emitted, also when the handler closed the menu: otherwise Main would see
  the same Escape with no menu open and open the pause menu again.
- Why the gate is in the menu and not at the top of `Main._unhandled_input`: checks call `Main._unhandled_input`
  directly behind the start-up menu and expect it to act (`game/tests/rewind_finish.gd:166-169`, `:237-240`). Main's
  handler keeps acting whenever it is called; real events reach the open menu first.
- No scrolling: a Limit. The check measures each screen's panel inside the 1280 by 720 viewport; the pictures decide
  the look (section 12).

### 4.6 Keys and buttons: all bound in `_bind_inputs`, as today

- `KEYS`: `"menu": [KEY_M]` (`game/main.gd:67`) goes; `"back": [KEY_ESCAPE]` comes.
- `PAD_BUTTONS`: `"reset": JOY_BUTTON_BACK` (`:71`) goes; `"back": JOY_BUTTON_BACK` comes. Backspace stays the
  restart. On the gamepad the restart is the pause menu's second row; a button of its own is a Known gap (T-2153).
- The menu moves with the engine's `ui_up`, `ui_down` and `ui_accept` (E1). If the check finds one of them missing,
  `_bind_inputs` adds it. Every binding stays in `_bind_inputs`, the place T-2155 reads the keys from.
- The D-pad and A keep their meaning in a drive: with no menu open no control holds the focus, so the engine's focus
  actions do nothing and the event reaches the game as today.
- B stays the horn, which the game polls (`:441-442`). The engine's `ui_cancel` is not used.

### 4.7 The flow in `game/main.gd`

Functions changed: `_ready`, `start_exercise`, `_process` (the task's line only), `_on_event`, `_unhandled_input`,
`_close_fault_list` (one condition), `_build_hud` (its last line), `_take_screenshots`. Removed: `_build_menu`,
`_name_drives_in_traffic`. Added: the menu's handlers and helpers named below. Nothing else is touched or reformatted.

**Constants and state.** Removed: `VEHICLE_FILE`, `EXERCISES`, `FIRST_EXERCISE`, `WORLDS` (`:16`, `:19-25`) and
`menu_choices` (`:104-105`). `RULES_FILE`, `EXERCISE_FILE`, `WORLD_FILE` and `PROFILE_FILE` stay. Added:

```gdscript
const Menu = preload("res://menu.gd")
const Modes = preload("res://modes.gd")
## The vehicle of the drive behind the main menu, and of a drive started with no choice (the checks).
const DEFAULT_VEHICLE_FILE := "res://../data/vehicles/sedan.toml"

## The modes' description (game/modes.gd). A check may put another in its place.
var modes: RefCounted = Modes.new()
## The folder whose vehicle files the picker lists. A check may point it at its own folder.
var vehicles_folder := "res://../data/vehicles"
## The file system path of the vehicle file in use.
var vehicle_file := ProjectSettings.globalize_path(DEFAULT_VEHICLE_FILE)
## The key of the mode being driven.
var mode := ""
## What the last start gave the bridge: the vehicle, exercise and rules files, the pack, the profile, the seed.
var started_with: Array = []
```

Private: `_finish_waiting := false`, `_chosen_mode := ""`, `_last_focus := {}` (by screen) and `_car_size: Array`
(the four sizes the car's model was built from). `_menu` keeps its name and becomes the new panel, made in
`_build_hud` where `_build_menu(layer)` was (`:590`), with its two signals connected and its keys line set from
`menu.keys`.

The default vehicle is a named file and not "the first file by name": with a second file, "the first by name" would
silently move the start-up drive and every existing check to another vehicle.

**Start-up (`_ready`).** `_name_drives_in_traffic()` (`:157`) goes. With no mode in the description: `_fail` with a
sentence that names `data/modes/modes.csv`, and return. `mode` becomes the first mode, and its `first` exercise
(`bay_forwards`) starts where `FIRST_EXERCISE` did (`:158-160`), so `rewind_finish` finds what it needs. Unless this is
the screenshot run, the main menu opens (`:161`). The car's model is built inside `start_exercise` (below), so
`:162-165` go; the cameras are built after that first start, as today (`:166`). The drive behind the main menu runs,
unpaused, as the first exercise runs behind the start menu today: two checks drive it (section 3.2).

**`start_exercise(key, exercise_file := "") -> bool`** keeps its two parameters, its return and the seed 1.

- The mode: the current `mode` if its list holds `key`, else `modes.mode_of(key)`. With none: `_fail` ("No mode in
  data/modes/modes.csv lists the exercise …") and return false, with the running simulation untouched.
- The vehicle's path is `vehicle_file`, where `VEHICLE_FILE` was (`:176`). The world is the mode's `world`, where
  `WORLDS[key]` was (`:179-181`, `:198`).
- On a failure (`:184-187`) it also closes the menu, so the reason shows. The failure stays final, as today.
- On success: `mode` = the mode's key; `started_with` = the six values; `_finish_waiting = false`; `_menu.close()`
  where `_menu.visible = false` was (`:189`); the rest as today; `_match_car_model()` where the car was hidden
  (`:213-215`).

**The car's model, `_match_car_model()`.** It reads the bridge's four sizes, as `:163` does.

- No model yet: it builds one, hidden, and adds it (what `:162-165` did).
- The same sizes as the model's: nothing. So with the default vehicle, in every existing check, the model is built
  once and `_car` stays the same object, as today.
- Other sizes: it builds the new model hidden and adds it. Then it moves `_driver_camera` under it with
  `reparent(new_model, false)`, which keeps the camera's local place, **before** it frees the old model with
  `queue_free`. Then `_car` = the new model, and `_set_view(_view)` keeps the view.
- The driver's eye place stays the sedan's (`:497`); one per vehicle is the vehicles' design's (T-2151).

**The screens.** Main builds the rows and takes the texts from `texts.text(...)`. `_last_focus` remembers the row chosen
last on `main`, `mode` and `vehicle`, and the focus returns to it.

- `main`: heading `menu.title`; rows `start` and `quit`. Start opens `mode`; Quit calls `get_tree().quit()`. Back does
  nothing here.
- `mode`: heading `menu.mode.heading`; the rows of `mode_rows()`, then `back`. A mode is kept in `_chosen_mode` and
  opens `vehicle`; Back opens `main`.

  ```gdscript
  ## The mode picker's rows, from the modes' description in its order: id (the mode's key), title and detail. A mode
  ## whose first exercise has other drivers on the road says so in its title, as the exercise file says (read by the
  ## bridge).
  func mode_rows() -> Array[Dictionary]
  ```

  It is public because the district check reads it (section 11, question 1). The mark uses `menu.mode.in_traffic` and
  the same bridge function as today's mark.
- `vehicle`: heading `menu.vehicle.heading`. One row per entry of
  `sim.vehicle_files(ProjectSettings.globalize_path(vehicles_folder))` without an error, **asked for each time the step
  opens**: id = the entry's `file`, title = its `name`, detail = `menu.vehicle.numbers` filled in. An entry with an
  error is left out and named in the game's log with `push_warning("<file>: <error>")`
  (`project/specs/SPEC-sim-vehicles.md:490`). With no row at all, the note `menu.vehicle.none` and only `back`. One
  vehicle is still one row: the step is never skipped. A vehicle sets `vehicle_file` to its file and `mode` to
  `_chosen_mode`, then calls `start_exercise(<that mode's first>)`. Back opens `mode`.
- `pause`: heading `menu.pause.heading`; rows `resume`, `restart` and `main`, the focus on `resume`.
- The keys line, `menu.keys`, is under every screen.

**The pause menu: one owner of the screen at a time.** The rule: the pause menu and the fault list are never open
together, and while the pause menu is open it alone takes the input.

1. `back` in a drive, with no menu open (Main's `_unhandled_input`, where M was, `:309-313`): if the fault list is
   open, it closes, one step back, and resumes as Tab's close does. Otherwise `_open_pause()`: `sim.pause()`, then
   `_menu.open("pause", …)`.
2. While the pause menu is open, every key and button stops at the menu (section 4.5), so Tab, Backspace, K, P, T, the
   number keys and the pad's Start can neither open the list nor act. A "Finished" event (`_on_event`, `:300-301`) does
   not open the list: it sets `_finish_waiting`. This covers a contact with another vehicle that ends the attempt too,
   since it comes as the same event (section 3.3). Only the pause screen defers: behind the main menu the list still
   opens on a finish, which `rewind_finish` needs (`game/tests/rewind_finish.gd:131-134`), and a player cannot drive
   there (`game/main.gd:227`). A "Reset" event finds the list closed, and its close does nothing.
3. Resume (its row, or `back`): `_menu.close()`; then, if a finish waits, `_open_fault_list("Finished")`, which pauses
   (already paused) and takes the focus; else `sim.resume()`.
4. Restart: `_finish_waiting = false`; then `_restart()`, which holds today's two lines of Backspace (`:336-337`: close
   the list, `sim.reset()`) and is shared with Backspace, while the menu is still open; then `_menu.close()`; then
   `sim.resume()`. The server gets Reset before Resume. While a replay plays it declines the reset with its message, as
   for Backspace (section 3.3), and the replay goes on.
5. Main menu: `_finish_waiting = false`; `vehicle_file` back to the default; `mode` = the first mode; `start_exercise`
   of its first exercise, a new simulation that runs; then the main menu. This is the start-up state again: one
   main-menu state, not two.
6. Belt and braces for the order of Reset and Resume: `_close_fault_list` resumes only when the pause menu is not open
   (its last line, `:381`, becomes `if sim != null and _menu.screen != "pause":`).

Why the rule holds: the list opens on Tab, on a finish, by a direct call (checks only), or from itself (a fault's
replay, `:397-404`). With the pause menu open, Tab is stopped, a finish waits, and the game makes no direct call. The
pause menu opens only when the list is closed (1).

**Number keys** (`:314-318`). In a mode whose list has more than one exercise, key n starts the n-th exercise of the
list, with the vehicle in use. In a mode with one exercise no number key does anything. So 0 to 6 work on the
training ground as today; 7 and 8 are gone (the district and the route are modes, chosen in the menu), and so is M
(Escape opens the pause menu, which leads to the main menu). A number key never reaches an exercise its mode does not
list, so a later filter of vehicles by mode cannot be bypassed by a key.

**What tells the player.**

- The help block's fourth line (`:40`) becomes
  `"On the training ground: 1-6 exercises, 0 free driving · Esc pause and menu · Backspace restart\n"`.
- The task's line (`:277-279`) shows the exercise's number in its mode only where the mode has several exercises.
- The script's header comment (`:4`) and the comments at `:104`, `:114` and `:158` are corrected where they name the
  old menu or M.
- `driving-simulator/README.md` names the keys that stay and the keys that are gone (section 7).

### 4.8 The screenshot run (built, not run)

`_take_screenshots` (`:670-738`) walks the exercises of `modes.all()` in their order where it walked `EXERCISES`
(`:672`): the same nine, the same file names. Before them it saves `menu-main.png`, `menu-modes.png` and
`menu-vehicles.png`, and after the first exercise `menu-pause.png`, each opened through the functions the check walks.
`menu-modes.png` shows the district's two drives marked "in traffic": it is also the picture T-2101's open finding asks
for. It needs a window, so it is not run here (section 12).

### 4.9 How the later tasks add to this, without a rewrite

- T-2150 (settings): one more row on `main` and on `pause`; its pages are more screens of the same panel.
- T-2155 (help under the pointer): rows are buttons, which answer the mouse; a row takes one more key for its help;
  every binding is in the input map through `_bind_inputs`.
- T-2151 and T-2215 (the vehicles' design and its catalogue): the classes a mode admits are one more column of
  `modes.csv`; a vehicle's class is one more key of the bridge's dictionary, or the catalogue replaces
  `vehicle_files`; the filter is a condition where the vehicle rows are built, reading `_chosen_mode`; the trailer step
  is one more screen between `vehicle` and the start.
- T-2153 (controllers): the menu answers to four actions (`ui_up`, `ui_down`, `ui_accept`, `back`); a wheel's buttons
  are more events on them.

## 5. The order of work, each step with its test first

**The coordinator's hold.** After the `build` verdict no repository file changes until the coordinator says the build
starts. The hold stays until this plan has passed its review and the coordinator has told the session of T-2101 that
this build starts; the traffic tasks' review rounds on `main.gd`, the bridge, `README.md` and `architecture.md` are
already recorded (the coordinator's answer, 2026-12-07). If the code moved meanwhile, the lines of section 3 are read
again before the first edit, and a contradiction goes into the work log.

Every command runs from the repository's root, one per call, through `nix develop --command …`. A check runs as
`nix develop --command sh -c 'cd driving-simulator && ./run.sh --headless --log-file "$PWD/local/logs/<name>.log" res://tests/<name>.tscn --quit-after <frames>'`.
**Never a run with a window.**

0. **Before.** Log the plan review's verdict. Run the ten checks with the commands of
   `driving-simulator/README.md:111-144` and `traffic.tscn` with its own (`game/tests/traffic.gd:23`), and note each OK
   line in the work log. Run `cargo test --manifest-path driving-simulator/Cargo.toml -p sim-core` and `-p sim-server`.
   Run the baseline with the commands of `project/reviews/T-2151/baseline/README.md:20-27`, each as its own call, the
   capture into a folder of my scratch directory, and note what the compare prints. This is the "before".
1. **The modes' description**: `data/modes/modes.csv` (section 4.1).
2. **The texts' test, red, then the texts.** In `crates/sim-core/tests/texts.rs` the five claims become one constant,
   `CLAIMS`, which the existing test uses with its name and its assertions unchanged. Two tests are added:
   - `the_menu_and_the_modes_have_their_texts`:
     - every menu key of section 4.4 has a text. The list of keys is written in the test, with a comment that
       `game/main.gd` uses them. `menu.vehicle.numbers` holds `{mass}`, `{wheelbase}`, `{power}` and `{drive}`;
       `menu.mode.in_traffic` holds `{title}`.
     - the modes' description, included at compile time and read with the file's own `rows`, columns found by name:
       the six columns; every row as long as the header; each key once; the first three keys `training_ground`,
       `district` and `district_route`; each mode's title and description are keys with a text.
     - every exercise file directly under `data/exercises/`, read at run time as sim-server's scenario test reads its
       folders (`crates/sim-server/tests/scenarios.rs:17-27`), is listed by exactly one mode, and every listed key is
       such a file; `first` is in its mode's list; a world that is not empty has `data/worlds/<world>.toml`; an
       exercise whose file has traffic (`sim_core::traffic_of`) sits in a mode with a world; the training ground's
       list is `free bay_forwards bay_reverse parallel slalom emergency_stop stop_line`.
   - `every_vehicle_file_parses_and_names_no_claim`: every `.toml` file directly in `data/vehicles/` parses with
     `VehicleParams::from_toml`, and its name is not empty and holds no claim.

   Run: red, on the first missing text. Add the rows of section 4.4 and change `route.off`. Run: green.
3. **The new check, red.** Write `game/tests/menu.gd` and `game/tests/menu.tscn` (section 6), in the shape of the
   existing checks. Run it once: red (no menu of that shape). Keep the output's last lines for the work log.
4. **The bridge.** Add `vehicle_files` (section 4.3). `cargo fmt --check` and `cargo clippy` for `godot-bridge` pass;
   `run.sh` builds the library on the next run of a check.
5. **The game.** `game/modes.gd`, `game/menu.gd`, then `game/main.gd` (sections 4.6 to 4.8).
6. **The district check's reading**: the edit the coordinator allowed, exactly as section 11 writes it (the comments
   at `game/tests/district.gd:7` and `:56`, the lines `:58-60`), and nothing more. No `menu_choices` list is kept for
   it.
7. **The check, green.** Run it until it prints `MENU OK`. Set its `--quit-after` to twice the frames a passing run
   takes. Run it five times in a row, each in a run folder of its own. Then, once, run two at the same time (one as a
   background call), after a lone run has built and imported. `run.sh` writes the district's pack on every run with a
   plain write (`driving-simulator/run.sh:21-23`), so a concurrent reader may meet a half-written pack: a risk older
   than this task. If the pair fails there, the work log says so with both logs, and it becomes a follow-up, not a
   change of this task.
8. **Nothing else moved.**
   - The eleven checks of step 0 again, each with its OK line; none is edited but for step 6.
   - `cargo test --manifest-path driving-simulator/Cargo.toml -p sim-core`, and `-p sim-server`: every recorded drive
     raises exactly its faults.
   - The baseline's capture and compare: the 27 drives keep their path and faults, and the compare prints what it
     printed in step 0.
   - `cargo fmt --check` and `cargo clippy` for `godot-bridge` and `sim-core`.
   - The log of a menu run is searched for the warning that names part F's broken file.
9. **Documentation** (section 7), then the docs lint
   (`nix develop --command sh -c 'cd project-tracker && node --import tsx scripts/docs-lint.ts'`) and
   `track check --no-git`.
10. **The registry and the handoff.** `track set T-2149 links.code=… links.tests=…` with the files of section 8:
    `game/tests/district.gd` among the tests, so that the review's diff shows its lines, and `data/text/README.md`
    among the code. Tick items 2 to 8, each with its evidence; leave item 1 unticked. The three-part handoff:
    - What: the module boundaries kept, crossed and added (section 9); that T-2101's district check changed by the
      three lines and two comments of section 11, because the old menu's `menu_choices` is gone and the mode picker
      now carries the mark; built by Claude Opus 5.5, with Codex gpt-6-astra as reviewer.
    - Verified: every run, with its exit code or its OK line, the district check's OK line among them.
    - Skipped: the menu's pictures, which the coordinator owes (the screenshot run's part is built and was not run);
      `npm run verify` and `track build`, the coordinating session's; anything `track check --no-git` reports that only
      `track build` clears.

    The lane then runs the external review (`docs/tooling/reviews.md:41`). Each finding is verified by a test, fixed
    when it must be, and the handoff is restated whole after any fix.

## 6. The new check: `game/tests/menu.tscn` prints `MENU OK` or `MENU FAIL`

Its command, also its line in `driving-simulator/README.md`:

```sh
mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/menu.XXXXXX")" && ./run.sh --headless --log-file "$run/menu.log" res://tests/menu.tscn --quit-after <frames> -- --run-dir="$run"
```

- **One folder per run** (AGENTS.md, Testing: every resource named per run). The check needs `--run-dir`. It creates
  `<run-dir>/files` and refuses to start when that folder exists, so no two runs share a file. Its vehicle folders,
  its copy of the modes and its replays go there, the log beside them. It saves and plays replays through the bridge
  with paths in its folder, never with K or P, so it never writes `user://`. It deletes nothing.
- **Only real events**: `Input.parse_input_event` with an `InputEventKey` (keycode and physical keycode set, as
  `game/tests/exercise.gd:123` does) or an `InputEventJoypadButton` (device 0); always press, then release, then frames
  until the expected state or the step's limit. A watchdog fails the check with the step's name. It never calls the
  menu's functions to move it; it reads the menu's accessors and Main's public members.

**A. The engine's part, proven first (E1, E4).** Up, Down, Enter, Space, the D-pad's up and down, and A each match
their action (`ui_up`, `ui_down`, `ui_accept`); Escape and the pad's Back match `back`. On a miss the check fails with
the events it found in the input map.

**B. The keyboard alone (items 1 to 4; E2).**

- At start: no failure; the screen `main` with the rows `start` and `quit`, the focus on `start`;
  `exercise == "bay_forwards"` and `mode == "training_ground"`; the tick of the drive behind it grows.
- Down → the focus on `quit`; Down again → still `quit`; Up → `start`. Escape → still `main`. O, 3 and Tab → the view,
  the exercise, the fault list and the focus are unchanged.
- Enter → the screen `mode`. Its rows are the description's keys in its order, then `back`; the check reads
  `data/modes/modes.csv` itself, with a few lines of its own, not through `game/modes.gd`. Each title and detail is the
  text of the key the description names; the district's two titles end in ", in traffic", the training ground's does
  not.
- Escape → `main`, the focus on `start`. Enter, Enter → the screen `vehicle`. Its rows are the `.toml` files of
  `data/vehicles/`, which the check lists itself with `DirAccess`, then `back`; each has a title and a detail.
- Down to `back`, Enter → `mode`, the focus on the mode chosen before. Enter → `vehicle`. Enter on the sedan → the
  drive: the menu closed, no control holding the focus, `exercise == "bay_forwards"`,
  `sim.exercise_key() == "bay_forwards"`, ticks running.

**C. The same simulation as by today's keys (item 6).**

- In the drive started through the menu (the training ground, the sedan), the check notes `started_with`, with the
  paths made simple (`simplify_path()`), and saves a replay into its folder.
- It compares them with what key 1 passes today, written in the check from today's constants and call
  (`game/main.gd:16-18`, `:175-183`): the sedan's file, `bay_forwards`' file, the rules preset, no pack, no profile,
  the seed 1. Equal.
- Escape, Main menu (the default vehicle again), then `_main.start_exercise("bay_forwards")`, which is what key 1 does:
  the same `started_with`. The saved replay plays in it: the bridge returns no error, `sim.replay_end() >= 0`, and no
  refusal is shown (the server's `same_setup`, `crates/sim-server/src/host.rs:303`).
- The same for the district: through the menu (the second mode), compared with what key 7 passes today (`start_world`
  with the district's pack and the profile, `game/main.gd:179-181`), then by `start_exercise("district")` after Main
  menu, with the replay played across.

**D. The pause menu (item 5; E3).**

- In a running drive: Escape → the screen `pause`, the rows `resume`, `restart` and `main`, the focus on `resume`. Ten
  frames later the tick is read; sixty frames later it is the same.
- With the pause menu open, the keys 3, M, L, O, Backspace and Tab, and the pad's Start, X and Y: ten frames later the
  exercise, the fault list, the attempt's start, the view, the lights and the tick are unchanged.
- Escape → the menu is closed and still closed ten frames later; the tick grows; thirty frames later
  `sim.lights() == "off"`.
- Tab → the fault list is open and the tick stands. The check gives the list a row and the focus, as
  `game/tests/exercise.gd:111-115` does; Escape → the list is closed, the pause menu is not open, and ticks run (E3).
  Escape again → the pause menu.
- Restart: Down, Enter → the menu closed, a later `attempt_started_at()`, no faults, ticks running.
- **A finish that comes while paused** (the reviewer's regression). In `bay_forwards`: drive off, roll a metre and stop,
  as `rewind_finish` does (`game/tests/rewind_finish.gd:94-114`). Then `_main.set_process(false)`;
  `sim.press("park")`; `sim.poll()` each frame until `sim.finished_at() >= 0`, the finish now waiting in the bridge
  unread; a real Escape, which opens the pause menu; `_main.set_process(true)`. Then:
  - the fault list stays closed, the screen stays `pause`, the focus stays on `resume`, and the tick stands for sixty
    frames;
  - Enter → the list opens with the heading "Finished", and the tick still stands;
  - Escape → the list closes, and ticks run.

  Again, with Restart chosen instead of Resume: a new attempt, the list closed, no faults.
- Over a replay: a saved replay plays; Escape → the tick stands; Restart → the message is the server's refusal, and
  the replay runs on.
- Main menu: Escape, Down, Down, Enter → the screen `main`, `exercise == "bay_forwards"`,
  `mode == "training_ground"`, the default vehicle, ticks running.

**E. The shortcuts (item 4).** In a drive on the training ground: key 3 → `exercise == "parallel"`, no menu; key 0 →
`free`; keys 7, 8 and M → no change and no menu. In a drive in the district: key 1 → still `district`.

**F. The vehicles, from folders the check writes in its run folder (item 3).**

- `one/`: `sedan.toml`, the real file's text. With `vehicles_folder` pointed there, the vehicle step shows that one row
  and `back`: the step is not skipped.
- `two/`: `sedan.toml`, and `test.toml`, the sedan's text with four replacements, each asserted to have changed the
  text: `name = "Test vehicle"`, `mass_kg = 1600.0`, `radius_m = 0.34`, `drive = "rear"` (0.34 is below the centre of
  mass, 0.55). The rows are in path order; the test row's title is "Test vehicle" and its detail holds "1600",
  "2.70", "85" and the text of `menu.vehicle.drive.rear`.
  - Before it is chosen, the driver's view is on.
  - Choosing it starts a drive where `sim.wheel_radius()` is 0.34 within a hundredth (the simulation's own word that
    the chosen file reached it), `vehicle_file` is the test file, `_car` is another object than before,
    `_driver_camera` hangs under it, and the driver's camera is still the current one.
  - Back to the sedan through the pause menu, Main menu, and the steps: the radius is 0.32 again, `_car` a third
    object, the camera under it.
- `odd/`: `broken.toml` ("not a vehicle"), `notes.txt` and `sedan.toml`. The rows are `sedan` and `back`. The bridge's
  list for that folder holds `broken.toml` with an error, and no `notes.txt`. (The warning in the log is read after the
  run, section 5, step 8.)
- `missing/`, a folder the check does not make: the note is the text of `menu.vehicle.none`, and the only row is
  `back`.
- `vehicle_files` on `data/vehicles/` is timed; the microseconds go into the report.
- If the parser refuses the test vehicle, the check keeps to what the parser accepts and the work log says so: the
  parser is never changed for the check.

**G. The modes, from a test description, and the gamepad alone (items 2 and 4; E4).**

- A copy of the description with a fourth row,
  `stop_line_only,exercise.stop_line.name,exercise.stop_line.goal,stop_line,stop_line,`, written into the run folder;
  `_main.modes = Modes.new(<that file>)`.
- With gamepad buttons only:
  - A → `mode`: four modes in the file's order, then `back`, each with the texts the copy names.
  - D-pad down three times, A → `vehicle`. The pad's Back → `mode`, the focus on `stop_line_only`.
  - A → `vehicle`. D-pad down to `back`, A → `mode`. A → `vehicle`. A on the sedan → the drive:
    `mode == "stop_line_only"`, `exercise == "stop_line"`, and the selector still P (the D-pad moved the focus, not the
    selector).
  - Start → the fault list opens; Start → it closes (the gamepad drives the game with no menu open).
  - The pad's Back → `pause`. D-pad down twice, A → `main`.
- The real description is put back.

**H. The texts, the size, and Quit (items 1 and 7; E5).**

- Every heading, title, detail, note and keys line read in parts B to G is not empty and does not begin with `menu.`
  or `mode.` (a key without its text shows as the key, `game/texts.gd:28`).
- Each screen's panel lies inside the viewport.
- Last: on `main`, Down, Enter on `quit`. The check notes that it sent Quit. In its `_exit_tree`, when Quit was sent and
  nothing failed, it prints `MENU OK <report>`; otherwise `MENU FAIL`. If the tree still runs 120 frames after Quit was
  sent, `MENU FAIL` and exit 1.
- If E5 proves false (exit 0, and no line in the log), Main sets a public `quitting` flag just before
  `get_tree().quit()`, and the check prints its line from its `_process` when it reads the flag. No third way without a
  question.

## 7. Documentation

- **The game's page.** `docs/driving-simulator/sim-game/README.md` does not exist. It is made with
  `nix develop --command project-tracker/track docs new docs/driving-simulator/sim-game/README.md "The game: the Godot client, its views and the bridge to the simulation" --type capability`
  (the title is the area's, `project/areas.yaml:682-690`). If T-2096 made it first, this task adds to it. It holds
  **only what this task built**, in the template's sections, and the Open work block is left alone:
  - *In short*, 60 to 120 words: the game opens on a menu; Start, a mode, a vehicle, the drive; Escape pauses. The rule
    to know: the menu chooses files and never what the simulation computes.
  - *How it behaves*, one sentence a rule, each ending `<!-- T-2149 -->`:
    1. the game opens on a main menu with Start and Quit, in front of the first mode's first exercise, which runs;
    2. Start leads to the modes, a mode to the vehicles, a vehicle into the drive; Back, Escape or the gamepad's Back
       goes one step back;
    3. the modes are the rows of `driving-simulator/data/modes/modes.csv`, in its order, with their texts, and a mode
       whose exercise file has other drivers says so;
    4. the vehicles are the files of `driving-simulator/data/vehicles/` the simulation's parser accepts, in path
       order, each with its name, mass, wheelbase, power at the wheels and driven wheels;
    5. a file the parser refuses is left out and named in the game's log;
    6. Up, Down and Enter, or the D-pad and A, move and choose, and while a menu is open no other key or button reaches
       the drive;
    7. Escape or the gamepad's Back in a drive opens the pause menu, which pauses the simulation through the server;
    8. a finish that comes while it is open waits until Resume, which shows it;
    9. Restart does what Backspace does, and Main menu ends the drive;
    10. in a mode with several exercises the number keys start them by their place, from 0;
    11. a drive started from the menu goes through the same function, with the same files and seed, as one started by
        a key.
  - *Limits*, in prose: the vehicle's name comes from its file, not from the texts file; only files directly in the
    folder; the lists do not scroll; the driver's eye is the sedan's in every vehicle; a start that fails is final, as
    before; the vehicle step reads every file each time it opens.
  - *What exists* and *How it works*: the three scripts, the bridge's function, the description, the texts; who calls
    whom; how the open menu holds the input; how a mode is added (a row and its two texts) and a vehicle (a file).
  - *Known gaps*, each ending with its task: no Settings entry `<!-- T-2150 -->`; no help under the pointer for the
    rows `<!-- T-2155 -->`; no vehicle class, filter by mode, variants or trailer step `<!-- T-2151 -->`; the
    catalogue in sim-server that replaces the bridge's list `<!-- T-2215 -->`; no steering wheel's buttons in the menu,
    and no gamepad button of its own for a restart `<!-- T-2153 -->`.
  - *Where*: the files of section 8 and the check.
  - The frontmatter's `code:` list: `driving-simulator/game`, `driving-simulator/crates/godot-bridge`,
    `driving-simulator/data/modes`, `driving-simulator/data/text/texts.csv`.

  Then `nix develop --command project-tracker/track docs touch T-2149 tech docs/driving-simulator/sim-game/README.md`.
- **`driving-simulator/README.md`**, only the sentences made false: the gamepad's line (`:82-84`: Back is one step back
  and the pause menu, no longer the restart); the start menu paragraph (`:86-88`: the main menu, the mode, the
  vehicle, Escape; the number keys 1 to 6 and 0 on the training ground only; keys 7, 8 and M are gone); the new check's
  entry after `:144`, with a comment in the style of its neighbours; the screenshot run (`:145-147`: it also saves the
  menu's four pictures).
- **`driving-simulator/docs/architecture.md`**: the bullet at `:61-63` becomes a short pointer: the menu (Start, a mode,
  a vehicle; Escape pauses) chooses files only, on the game's page. `:59-60` stays: it is true on the training ground.
- **`driving-simulator/data/text/README.md`**: the edit the coordinator allowed, exactly as section 11 writes it (the
  new bullet after `:13`, the `;` that then ends the bullet at `:13`, the sentence at `:15-16`). It is not a page under
  `docs/`, so no `track docs touch` for it; it goes into `links.code`.
- Not edited: `driving-simulator/overview.md` (the owner's), `docs/driving-simulator/README.md` (its list of parts is
  written by `track build`), `docs/driving-simulator/sim-traffic/README.md:74` (still true),
  `driving-simulator/PROGRESS.md` (a record of what was built then).
- Then the docs lint and `track check --no-git`. `npm run verify` and `track build` belong to the coordinating session:
  the builder's rules forbid both.

## 8. Files

**Created**

- `driving-simulator/data/modes/modes.csv`
- `driving-simulator/game/modes.gd`, `driving-simulator/game/menu.gd`
- `driving-simulator/game/tests/menu.gd`, `driving-simulator/game/tests/menu.tscn`
- the three `.uid` files Godot writes beside the new scripts at the next import (kept, as the others are; named in the
  handoff)
- `docs/driving-simulator/sim-game/README.md` (through `track docs new`)

**Changed**

- `driving-simulator/game/main.gd` (the functions of section 4.7)
- `driving-simulator/crates/godot-bridge/src/lib.rs` (one function; one name in the import)
- `driving-simulator/data/text/texts.csv` (23 rows added; `route.off` changed)
- `driving-simulator/crates/sim-core/tests/texts.rs` (one constant, two tests)
- `driving-simulator/README.md`, `driving-simulator/docs/architecture.md` (section 7)
- `driving-simulator/game/tests/district.gd` (the comments at `:7` and `:56`, the lines `:58-60`; allowed by the
  coordinator, question 1)
- `driving-simulator/data/text/README.md` (one bullet, one `;`, one sentence; allowed by the coordinator, question 2)
- the task's records: `project/tasks/T-2149.md`, `project/work/T-2149.md`

`links.code`: `main.gd`, `menu.gd`, `modes.gd`, the bridge's `lib.rs`, `modes.csv`, `texts.csv`,
`data/text/README.md`.
`links.tests`: `game/tests/menu.gd`, `game/tests/menu.tscn`, `crates/sim-core/tests/texts.rs`,
`game/tests/district.gd`.

## 9. Module boundaries, cost and safety

- **Stays in the game** (the area `sim-game`: `driving-simulator/game` and `driving-simulator/crates/godot-bridge`).
  Two new scripts with one job each: `menu.gd` draws rows and reports choices and knows no simulation; `modes.gd` reads
  one file. `main.gd` stays the place where they are put together.
- **Adds one function at the bridge's edge.** It uses sim-core's parser through the dependency the bridge has today,
  pointing the same way. Reading files stays the bridge's, parsing stays sim-core's, and the bridge still decides
  nothing. The function is the seam T-2215's catalogue in sim-server will take over.
- **Adds one data file** under `driving-simulator/data` (the area `sim-packs`), read by the game and checked by a test.
- **Touches `data/text`** (the area `sim-rules`) with rows and two families named in its README, and **one
  integration test of sim-core**, which reads three data folders at run time; no source file of sim-core changes.
- **Touches one check of another task**, T-2101's district check, by three lines and two comments the coordinator
  allowed: it reads the mode picker's rows instead of the old menu's list, and proves what it proved.
- **Crosses nothing else**: no change in `crates/sim-core/src`, `crates/sim-server` or `crates/sim-protocol`; no message
  and no version of the protocol; no recorded drive; no dependency; no pin; no tool.
- **Cost.** A frame of a drive gains one test of the menu's visibility, as today. The vehicle step reads and parses the
  folder's files each time it opens (section 4.3; one file today; measured by the check). The mode step asks the
  bridge, once per mode, whether its first exercise has traffic: one small file read each, as T-2101's menu does at
  start-up.
- **Safety and privacy.** The bridge reads the folder the game names, never a path a player types. Nothing is written,
  nothing leaves the machine, no personal data is touched, nothing is kept between runs. A vehicle offered is one the
  simulation's own check accepts.
- **The ground rules.** The menu adds no clock, thread or state to sim-core, which it does not touch. The seed stays the
  literal 1 in the one function that starts a simulation, so the same inputs give the same states, and faults are
  judged by the same simulation. A drive's vehicle, exercise, rules and world are chosen by files only, so no device
  setting decides which vehicles exist or what the simulation computes. No text claims exam, lesson or licence help,
  and the test says so.

## 10. Left out, and why

- **Settings** (the main menu's third row, the store, the pages): T-2150.
- **Help under the pointer, and the help block made from the input map**: T-2155. This task changes one line of the
  block.
- **A vehicle's class, the filter by mode, variants, the trailer step, the driver's eye place per vehicle**: the
  vehicles' design (T-2151); **the catalogue in sim-server**: T-2215.
- **A steering wheel's buttons, changing the keys, the gamepad's layout as a whole, a pad button of its own for a
  restart**: the controllers' design, T-2153.
- **The pictures themselves**: no window on the owner's screen. The coordinator owes them, and item 1 stays unticked
  until they exist.
- **A picker of exercises** as a third step: the task asks for a mode, then a vehicle; the training ground's exercises
  stay on its number keys.
- **Remembering the last choice between runs**: it needs the settings' store.
- **Recovery from a failed start** (back to the menu with the reason): today's behaviour, final, is kept.
- **A drawn design**: the task says the menu is built plain; a design first is the owner's call.
- **Scrolling a long list, sub-folders of vehicles, a vehicle's name in several languages**: nothing needs them with
  today's files; they belong to the vehicles' design.
- **The race in `run.sh`'s pack write** (section 5, step 7): older than this task, and not its file.

## 11. Questions, and what is not the builder's to decide

Two questions went to the coordinator, each with its exact edit. **Both answers are yes (2026-12-07), each for exactly
that edit and nothing more.**

1. **T-2101's district check.** `game/tests/district.gd:58-60` reads `_main.menu_choices`, which this task removes with
   the old menu; the comment at `:7` names key 8, which goes, and the comment at `:56` names the old menu. The edit,
   when the build reaches step 6:
   - `:7`: `# The route exercise (key 8) starts on the main road; …` becomes
     `# The route exercise starts on the main road; …`, the rest of the line as it is;
   - `:56`: the comment becomes
     `# The mode picker says which drives have other drivers: the district's two, not the training ground.`;
   - `:58-60` become

     ```gdscript
     	for row: Dictionary in _main.mode_rows():
     		if row["title"].contains("in traffic"):
     			in_traffic.append(row["id"])
     ```

   Lines `:57` and `:61-64` stay: the district's two modes have the keys `district` and `district_route`, the two keys
   the check compares, so what it proves does not change. No `menu_choices` list is kept for it. The file goes into
   `links.tests`, so that the review's diff shows the lines. The handoff's What says that T-2101's district check
   changed by those lines and why, and Verified that it passes. T-2101 belongs to another session and is in review:
   the coordinator tells that session before this build starts, and what T-2101's own record needs is settled between
   them, not by this task.
2. **`driving-simulator/data/text/README.md`** (the reviewer's missing point 4). The edit: after `:13`, one bullet,

   ```markdown
   - `menu.<...>` for the game's menu: its headings, rows, notes and line of keys (`game/main.gd`), and
     `mode.<key>.title` and `mode.<key>.description` for every mode of `data/modes/modes.csv`.
   ```

   with the bullet at `:13` then ending in `;` instead of `.`; and at `:15-16`, "checks that every exercise, every kind
   of fault and every instruction a route can give has its texts" becomes "checks that every exercise, every kind of
   fault, every instruction a route can give, every text of the menu and every mode has its texts". The file goes into
   `links.code`; it is not a page under `docs/`, so no `track docs touch` for it.

Not the builder's to decide; each is a question, never a silent change:

- what to do when one of E2, E4 or E5 proves false beyond the fallbacks of section 3.8;
- any edit of an existing check beyond question 1, of `crates/sim-core/src`, `crates/sim-server`, `crates/sim-protocol`
  or a recorded drive; any new dependency or pin; a Rust test target for `godot-bridge`;
- a change of the protocol;
- a window, for any reason.

Free to the builder: private names, the layout's numbers, how the check is laid out inside, the number for
`--quit-after`, the page's wording.

## 12. The acceptance items and their evidence

| Item | Evidence | Ticked by the builder |
| --- | --- | --- |
| 1. Main menu; Start, mode, vehicle, drive; a way back from every step | the check, parts B, G and H; the pictures | **no**: the pictures are owed |
| 2. The modes come from one description | the check, parts B and G; the texts' test | yes |
| 3. Every vehicle file, with name and numbers through the parser | the check, parts B and F; the texts' test | yes |
| 4. Keyboard alone, gamepad alone; back; the old keys | the check, parts A, B, E and G; the help block; `driving-simulator/README.md` | yes |
| 5. The pause menu pauses through the server | the check, part D; the eleven existing checks | yes |
| 6. The same simulation as by today's keys | the check, part C; sim-server's tests; the baseline's 27 drives; the eleven checks | yes |
| 7. Every text of the menu in the texts file, no claim | the texts' test; the check, part H | yes |
| 8. The page | the page; the docs lint; `track check --no-git` | yes |

The pictures are owed by the coordinator: the screenshot run when the machine is free, and a look at `menu-main.png`,
`menu-modes.png`, `menu-vehicles.png` and `menu-pause.png`, including the panel's size. Item 1 stays unticked until
they exist; `menu-modes.png` can also serve T-2101's open finding.

On item 5: "the existing checks pass unchanged" holds for ten of the eleven. The district check changes by the edit
the coordinator allowed (section 11, question 1), and the handoff says so.

## 13. The choices this plan makes where the task leaves room (for the reviewer)

1. **The gamepad's Back button** becomes `back`, one step back in a menu and the pause menu in a drive. It stops being
   the restart, which moves into the pause menu. "The pad's back button" is read as that button; B stays the horn.
2. **Keys**: 0 to 6 stay, on the training ground only, as the mode's list; 7, 8 and M go. The help block names what
   works; the README names both lists.
3. **A drive runs behind the main menu**, as one runs behind the start menu today, because two existing checks drive
   that start-up simulation.
4. **A vehicle file the parser refuses is left out and named in the log**, not shown. SPEC-sim-vehicles decides so
   for the catalogue (`project/specs/SPEC-sim-vehicles.md:490`, `:658`), and no message of the parser reaches the
   screen. Item 3's "every vehicle file" is read as every file the simulation can use. The new texts' test makes every
   file in `data/vehicles/` parse, so in the game as shipped every file is listed.
5. **The vehicle's name comes from its file** (item 3), so it is the one text of the menu outside the texts file
   (item 7); the texts' test checks the names for claims instead.
6. **CSV** for the modes, with a `first` column; the rules profile stays a constant of the script.
7. **Only the pause menu defers a finish**; behind the main menu the list still opens, as `rewind_finish` needs.
8. **Escape with the fault list open closes the list**, one step back, instead of opening the pause menu over it.
9. **A failed start stays final**, as today; the menu closes so that the reason shows.
10. **Quit is proven by ending the run**, the OK line printed on the way out.
11. **The texts' test reads three data folders at run time**, which sim-core's tests have not done before; sim-server's
    have (`crates/sim-server/tests/scenarios.rs:17-27`).

## 14. Changes since round 1

### What the reviewer raised, and what plan 2 does

**Disagreement 1 [High], the pause menu does not own the input when a finish arrives: adopted.** Section 4.7, "The
pause menu: one owner of the screen at a time", replaces plan 1's §4.7 ordering. While the pause menu is open a finish
waits (`_finish_waiting`) instead of opening the list (`game/main.gd:300-301`); Resume opens the waiting list or
resumes; Restart sends Reset before Resume, with the list closed; `_close_fault_list` never resumes under the pause menu
(`:381`). Escape with the list open closes the list, so the two are never open together. The regression is section 6,
part D: a real finish waiting unread in the bridge, a real Escape, then the drain; plus the same with Restart.

**Disagreement 2 [Medium], fixed test paths: adopted.** Plan 1's `local/menu-check/` and `local/replays/` under fixed
names are gone. Each run gets its own folder from `mktemp -d` under `local/checks/`; the check refuses a folder another
run has used, and never writes `user://` (section 6). Two runs at once are run once (section 5, step 7). The pre-existing
race in `run.sh`'s pack write (`driving-simulator/run.sh:21-23`) is named, not fixed: not this task's file.

**Disagreement 3 [Medium], raw parser text on screen: adopted, by leaving the file out.** `menu.vehicle.unreadable`
with `{error}`, the disabled row and the file stem as a title are gone. A refused file is left out and named in the
game's log, as the draft spec decides for the catalogue (`project/specs/SPEC-sim-vehicles.md:490`, `:658`). The
diagnostic is kept, in the log, apart from the screen. No acceptance amendment is needed, since nothing outside the
texts file but the vehicle's name reaches the screen; the reading of item 3 is choice 4 of section 13.

**Missing 1, the gamepad's evidence: adopted.** Part G now uses the pad's Back from the vehicle step, the Back row by
the pad, and launches the added mode (`mode == "stop_line_only"`, `exercise == "stop_line"`) before the real
description is put back.

**Missing 2, the pictures: adopted.** Section 12 assigns them to the coordinator, who owes them; item 1 stays unticked
until they exist, and the handoff names them under Skipped. `menu-modes.png` also serves T-2101's open finding.

**Missing 3, the external review and the documentation steps: adopted in part.** The external review after the
handoff is in section 5, step 10 (`docs/tooling/reviews.md:41`), with its findings verified by tests and the handoff
restated. `track docs touch`, the docs lint and `track check --no-git` are in. **Not adopted:** `npm run verify`
(`docs/tooling/documentation-rules.md:35-40`) and `track build`. The builder's rules for this lane forbid both; they
belong to the coordinating session, and the handoff says so.

**Missing 4, the texts' README and the page's code list: adopted.** The page's `code:` list now names
`driving-simulator/data/modes` and `driving-simulator/data/text/texts.csv` (section 7). The texts' README was not this
task's file, so its edit was question 2, which the coordinator answered yes (section 11); the README goes into
`links.code`. It has meanwhile gained the route's keys (`driving-simulator/data/text/README.md:10-13`), so the
reviewer's note that it omits them no longer holds.

**Risk 1, the camera under the car: adopted.** `_match_car_model` reparents the camera with its local place kept before
freeing the old model, then restores the view; part F switches to another vehicle and back with the driver's view on.

**Risk 2, overflow: adopted in part.** The check measures each panel inside the viewport, and the pictures decide.
**Not adopted:** a scroll container. Three modes and one vehicle need none; the vehicles' design (T-2151) changes how
many rows there are, and scrolling built now would be speculative (AGENTS.md, Simplicity First). It is a Limit on the
page.

**Risk 3, runtime proof of the engine's routing: kept.** Section 3.8 lists what the reviewer read and what the check
proves (parts A, B, D, G, H), with one fallback each for E1 and E3.

**Risk 4, the cost of reading the folder: adopted.** Stated in sections 4.3 and 9, measured in part F, and a Limit on
the page; no claim of constant time.

### Plan 1's claims the reviewer found false

- "main.gd has 737 lines": it has 762 now (section 3.1).
- "Typed arrays cannot hold arrays or dictionaries, so VarArray is necessary": wrong; `VarArray` is kept as a valid
  choice (section 4.3).
- "The pause/list ordering covers a finish after the pause menu opens": it did not (disagreement 1).
- "The vehicle name is the only text outside the catalogue": it was not, with the raw errors and file stems; now it is
  (disagreement 3).

### What moved in the code since plan 1, re-read

- `game/main.gd` grew from 736 to 762 lines; every line number in this plan is new. `start_exercise` is at `:171-220`
  and takes a second parameter, `exercise_file` (`:174`), used by two checks; `_unhandled_input` is at `:304-348`;
  `_build_menu` at `:593-617`; the screenshot run at `:670-738`.
- T-2101 added `menu_choices` (`:104-105`), `_name_drives_in_traffic` (`:620-627`) and the district check's reading of
  them (`game/tests/district.gd:56-64`): hence `mode_rows()` and question 1.
- `_traffic: TrafficView` (`:113`) is rebuilt in `start_exercise` (`:195-203`); `game/traffic_view.gd` and
  `game/vehicle_box.gd` are new, and this plan does not touch them.
- The bridge gained `vehicles_near` (`crates/godot-bridge/src/lib.rs:843-879`) and `exercise_has_traffic`
  (`:891-900`), and refuses traffic without a world (`:1084-1089`): hence the name `vehicle_files` and the modes'
  traffic rule.
- The district's exercises start traffic (`data/exercises/district.toml:11`, `data/exercises/district_route.toml:12`).
- `driving-simulator/docs/architecture.md` is 137 lines; the start menu's bullet is at `:61-63`, not at plan 1's
  `:748-751`.
- New checks: `traffic.tscn`, which runs without a screen and joins the before and after runs, and `traffic_pictures`
  and `traffic_frames`, which need a window and are not run.

### After the coordinator's answer, 2026-12-07, before round 2

- **Both questions answered yes**, each for exactly the edit written and nothing more. Section 11 now holds the two
  edits as allowed; sections 1, 2, 5 (steps 6 and 10), 7, 8 and 9 say so. `game/tests/district.gd` joins
  `links.tests` and `data/text/README.md` joins `links.code`. No `menu_choices` list is kept for the check. T-2101's
  own record is settled between the coordinator and T-2101's session, not by this task.
- **The hold** (section 5) stays only until this plan has passed its review and the coordinator has told T-2101's
  session that the build starts; the traffic tasks' review rounds are recorded.
- **The pictures** are owed by the coordinator (sections 10 and 12); `npm run verify` and `track build` stay with the
  coordinating session, as the coordinator confirmed.
- **Two changes made by another session, read again.** Neither makes a sentence of this plan false:
  - The protocol is at version 9 (`crates/sim-protocol/src/codec.rs:15`); the bridge and `main.gd` did not change for
    it. Plan 2 named no version number, and it still changes no message and no version. Section 3.3 states the fact.
  - `driving-simulator/README.md:98-99` now says that a contact with another vehicle ends the attempt. The sentence
    changed in place: every line of the README this plan cites (`:82-88`, `:106-150`) is where it was. Such a contact
    ends the attempt with the same "Finished" event as any finish (`crates/sim-core/src/judge.rs:627-633`,
    `crates/godot-bridge/src/lib.rs:270`), so the pause menu's waiting finish covers it; sections 3.3 and 4.7 (rule
    2) say so, and part D's finish by parking tests that one path.
  - `game/main.gd`, the bridge's functions and the server's lines this plan cites were read again and have not moved.

### What plan 2 drops or changes of plan 1's own design

- `MENU_KEYS` and `MENU_PAD_BUTTONS` (plan 1, §4.6): the engine's defaults serve; part A proves them, and
  `_bind_inputs` adds only what is missing.
- `START_STEPS` (plan 1, §4.7): explicit screens in a `match`; a later step is one more screen.
- `data/modes/README.md` (plan 1, §4.1): the page says it, and its `code:` list covers the file.
- The bridge's function is `vehicle_files`, not `vehicles`, and gives no `key`.
- `menu.vehicle.unreadable` is gone; `menu.mode.in_traffic` is new; `menu.vehicle.none` now says "that the simulation
  can read".
- The menu's rows have explicit focus neighbours, so the focus cannot leave the menu.
- `started_with` is new: the six values the last start gave the bridge, part C's direct evidence for item 6. A replay
  accepted alone would not prove the same vehicle file (`crates/sim-server/src/host.rs:303`).
- The task's line, the help line and the number keys follow the mode, not a global list.
- A failed start also closes the menu, so the reason shows.

### Kept from plan 1, checked again

The flow of screens; the pause through the server; CSV with the `first` column; the default vehicle as a named file; a
drive running behind the main menu; the gate in the menu's `_unhandled_input`; the texts' test extended; the check
driven by real events only; the screenshot run built and not run; the page through `track docs new`; and every claim
of plan 1 the reviewer marked as holding, re-read against today's lines above.
