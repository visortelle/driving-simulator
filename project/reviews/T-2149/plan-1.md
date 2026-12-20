# T-2149, plan 1: the game opens on a menu, and a drive starts by choosing a mode and then a vehicle

Planner: Claude Fable 5.2 (effort max), 2026-12-06. Builder: Claude Opus 5.5. Plan reviewer: Codex gpt-6-astra.

Every path is relative to the repository's root. A fact is quoted as `file:line` from a read made in the planning
session on 2026-12-06. Inside `driving-simulator/` the short forms `game/…`, `crates/…` and `data/…` are used.

## 1. Is the task still worth doing as written?

**Still needed, as written.** Nothing has delivered any part of it, and no decision or spec has overtaken it.

- The task is `todo`, unclaimed, with all eight items open (`project/tasks/T-2149.md:6`, `:50-52`, `:62-69`).
- The start menu is still one panel with three buttons whose words are written in the script
  (`game/main.gd:578-600`), shown at start-up (`game/main.gd:156`) and by M (`game/main.gd:293-297`).
- The exercises are still a constant list on the number keys (`game/main.gd:20-21`, `:298-302`), the worlds a
  constant (`:25`), the first exercise a constant (`:22`) and the vehicle one file named as a constant (`:16`).
- No description of modes exists: `data/` holds `exercises`, `vehicles` (one file, `sedan.toml`), `worlds`, `text`
  and others, and no `modes` folder (file search of `driving-simulator/data/{modes,vehicles,worlds,exercises}/*`).
- The bridge offers no list of vehicles: its functions run from `start` (`crates/godot-bridge/src/lib.rs:77`) to
  `build_id` (`:814`), and none lists files.
- `game/tests/` holds ten checks (smoke, drawing, paths, exercise, stop_sign, exercise_change, rewind_finish,
  instruments, district, street_drawing); none walks a menu.
- No spec of the game exists (`project/specs/SPEC-sim*`: no file). The vehicles' design is still being written
  (`project/tasks/T-2151.md:6`: in-progress) and the controllers' design has not started (`project/tasks/T-2153.md:6`).
- What the task leans on exists: the bridge's `pause` and `resume` (`crates/godot-bridge/src/lib.rs:167-175`) and the
  server's pause (`crates/sim-server/src/host.rs:149-153`).

The owner's words behind it: `project/reviews/T-2148/words.md:8-12` and "Proceed with building the game." (`:42`).
The task stays size m: about 150 lines of menu, 40 of mode reading, 40 in the bridge, a net 100 in `main.gd`, one
check of some 400 lines, 23 rows of text, one test and one page.

## 2. What is built, in short

1. **One description of the modes**, `data/modes/modes.csv`, with a `README.md` beside it. The three ways to drive
   of today are its first three rows.
2. **A list of vehicle files in the bridge**: one new function, `vehicles(folder)`, which reads every `.toml` file
   of a folder with the simulation's own parser and returns the name and the four numbers a player chooses by.
3. **A menu panel**, `game/menu.gd`: rows that take the focus, a heading, a hint. It knows nothing of the simulation.
4. **The flow in `game/main.gd`**: main menu (Start, Quit) → mode → vehicle → drive; a pause menu on Escape (resume,
   restart, main menu) that pauses the server; `back` (Escape, the pad's Back button) goes one step back.
5. **Texts** for all of it in `data/text/texts.csv`, and the texts' test extended to the menu's keys and the modes.
6. **One new check without a screen**, `game/tests/menu.tscn`, written first, which walks the flow with real key
   and gamepad events. The ten existing checks are not edited and must pass as they are.
7. **The game's page**, `docs/driving-simulator/sim-game/README.md`, and the sentences of
   `driving-simulator/README.md` and `driving-simulator/docs/architecture.md` that the change makes false.

Not touched: `crates/sim-core/src`, `crates/sim-server`, `crates/sim-protocol`, every recorded drive, every existing
check, `Cargo.toml`, `Cargo.lock`, `run.sh`, `game/project.godot`, `game/fault_list.gd`, `game/texts.gd`.

## 3. The facts the plan rests on

### 3.1 The game today (`driving-simulator/game/main.gd`, 737 lines)

- Scripts it uses are preloaded as constants (`:12-14`); `CarModel`, `TrainingGround` and `StreetsView` are named
  classes.
- The bridge is never named in the script: `ClassDB.class_exists("SimBridge")` and `ClassDB.instantiate` (`:146-152`),
  so a missing library is a message and not a script error (`:149`).
- `_ready` (`:139-163`): binds the inputs (`:143`), builds the display (`:145`), starts the first exercise behind the
  menu (`:153-155`), shows the menu unless this is the screenshot run (`:156`), builds the car's model once from the
  simulation's answer (`:157-160`), then the cameras (`:161`).
- `start_exercise(key)` (`:168-208`) is the one place that starts a simulation: `sim.start_world(vehicle, exercise,
  rules, pack, profile, 1)` for a key in `WORLDS`, else `sim.start(vehicle, exercise, rules, 1)` (`:172-176`); the
  seed is the literal 1. A failed start is final: the reason is shown and `sim` becomes null (`:177-180`). It hides
  the menu (`:182`), rebuilds the ground and the streets (`:183-200`) and closes the fault list (`:204`).
- While the menu is visible, no control of the player reaches the car, a scripted driver's still does (`:214-216`).
- `_unhandled_input` (`:288-332`): the view key (`:289-290`); nothing more without a simulation (`:291-292`); M
  toggles the menu and closes the fault list (`:293-297`); a number key starts `EXERCISES[number]` (`:298-302`); Tab
  opens or closes the fault list (`:303-308`); Backspace (`reset`) closes the list and resets (`:319-321`).
- The fault list pauses the server when it opens (`:337-338`) and resumes it when it closes (`:356-366`).
- Keys and gamepad buttons are bound in one place: `KEYS` (`:42-68`, with `"menu": [KEY_M]` at `:67` and
  `"reset": [KEY_BACKSPACE]` at `:61`), `PAD_BUTTONS` (`:69-74`, with `"reset": JOY_BUTTON_BACK` and
  `"fault_list": JOY_BUTTON_START` at `:71`, `"horn": JOY_BUTTON_B` at `:70`), and `_bind_inputs` (`:454-465`).
  `game/project.godot` has no input section (its sections are at `:6`, `:13`, `:18`, `:22`); the window is 1280 by
  720 (`:15-16`).
- The help block is one constant (`:37-41`); its fourth line names the number keys and M (`:40`). The line with the
  task shows the exercise's number from `EXERCISES` (`:262-263`).
- The driver's camera is a child of the car's model (`:481-484`).
- The screenshot run walks `EXERCISES` (`:646`) and is the only user of a window.
- The fault list is a panel built in code that starts hidden (`game/fault_list.gd:17-42`); it takes the focus only
  when it has rows (`:65-68`); its wrapped label is the pattern for wrapped text (`:33-36`).
- Texts are read from the CSV by column name, a short row is skipped, and a missing key gives the key itself
  (`game/texts.gd:10-29`).

### 3.2 What the ten existing checks need from the game (they pass unchanged)

- `game/tests/rewind_finish.gd:42-46`: right after the scene enters the tree, `sim` exists and `exercise ==
  "bay_forwards"`. Its first case does not start the exercise again (`:55-64`), so it **drives the simulation the
  game started at start-up**, with the start-up menu still open, by a scripted driver (`:95-100`). Later cases start
  the exercise afresh (`:245-248`), but `-- --case=D` or `F` begins there (`driving-simulator/README.md:130`), and
  those cases call `_main._unhandled_input` directly with `reset`, `play_replay` and `fault_list`
  (`game/tests/rewind_finish.gd:166-170`, `:236-240`) while the start-up menu is open.
- `game/tests/exercise_change.gd:23-31` resets the start-up simulation and waits for its new attempt (`:45-46`): the
  start-up simulation must run, not stand paused.
- Seven checks call `_main.start_exercise("<key>")` right after the scene enters the tree: `smoke.gd:29`,
  `drawing.gd:36`, `instruments.gd:31`, `exercise.gd:34`, `stop_sign.gd:25`, `district.gd:38`,
  `street_drawing.gd:154`. The keys used across all checks: `free`, `stop_line`, `emergency_stop`, `district`,
  `district_route`, `bay_forwards`.
- `game/tests/exercise.gd:108-125` sends a real P key through `Input.parse_input_event` with the fault list focused,
  and it must reach the game. This also shows that Godot routes injected keys through its controls without a screen.
- The members the checks read or call (search for `_main.` in `game/tests`): `sim`, `start_exercise`, `failure`,
  `drive_off`, `autopilot`, `exercise`, `texts`, `fault_list`, `_open_fault_list`, `_close_fault_list`,
  `_unhandled_input`, `_process`, `set_process`, `_message`, `_car`, `_streets`, `_instruments`, `_stop_sign`,
  `REPLAY_FILE`, `REPLAY_LEAD_TICKS`. None reads `_menu`, `EXERCISES`, `WORLDS`, `VEHICLE_FILE` or `FIRST_EXERCISE`
  (their only uses are in `game/main.gd`).
- The checks' shape: `extends Node`, `LocalHome.inside()` first (`game/local_home.gd:14-22`), the main scene
  instantiated and added, `<NAME> OK`/`<NAME> FAIL` printed and `get_tree().quit(0 or 1)` (`game/tests/smoke.gd:22-27`,
  `:84-87`); a stall fails with the state (`game/tests/exercise.gd:49-54`); a scene of six lines
  (`game/tests/smoke.tscn:1-6`); test files go under the git-ignored `local/` (`game/tests/smoke.gd:12-13`,
  `driving-simulator/.gitignore:32`). A scene that never ends exits 0 at `--quit-after`, so only the `OK` line counts
  (`driving-simulator/README.md:149`).

### 3.3 The server and the bridge

- Pause is a flag: `Control::Pause` sets it, `Control::Resume` clears it and the schedule
  (`crates/sim-server/src/host.rs:149-153`). No tick runs while it is set (`:388-395`, `:414-417`). Input that arrives
  meanwhile is only held (`:123-127`).
- A reset while a replay plays is declined with a message (`:155-160`); otherwise it is answered at once and applied
  with the next live tick (`:161-166`).
- Starting a simulation stops the one before (`crates/godot-bridge/src/lib.rs:823-832`); leaving the tree stops it
  too (`:66-68`).
- The bridge reads the files itself and parses the vehicle with `VehicleParams::from_toml` (`:992-996`).
- What the bridge answers about a running simulation: `exercise_key` (`:446-454`), `rules_id` (`:509-517`),
  `world_name` and `profile_id` (`:588-600`), the car's size from the welcome: `body_center`, `body_half_extents`,
  `wheel_radius`, `wheel_width` (`:417-444`). It has no getter for the vehicle's name, though the welcome holds it
  (`crates/sim-protocol/src/lib.rs:230-238`).
- A function that returns a typed list exists as a pattern (`crates/godot-bridge/src/lib.rs:470-495`).
- The crate depends on `godot`, `sim-core`, `sim-protocol` and `sim-server` only
  (`crates/godot-bridge/Cargo.toml:13-17`); `toml` and `serde` belong to sim-core (`crates/sim-core/Cargo.toml:16-17`).
- "`godot-bridge` is the only crate that knows Godot. It holds no game logic."
  (`driving-simulator/docs/architecture.md:60`); sim-core "parses data files' text but never reads files" (`:54-56`).

### 3.4 A vehicle file and its parser

- `VehicleParams` with public fields (`crates/sim-core/src/vehicle/params.rs:8-19`): `name` (`:9`), `body.mass_kg`
  (`:42`), `wheels.wheelbase_m` (`:62`), `wheels.drive` (`:66`), an enum `Drive { Front, Rear, All }` written in lower
  case in the file (`:51-57`), `engine.max_power_kw` (`:89`). `from_toml` parses and checks (`:116-121`); the check
  refuses, among others, a wheel radius above the centre of mass (`:212-214`). `Drive` and `VehicleParams` are
  exported from the crate (`crates/sim-core/src/lib.rs:44`).
- The only vehicle file: `data/vehicles/sedan.toml`, with `name = "Family sedan"` (`:10`), `mass_kg = 1450.0` (`:13`),
  `centre_of_mass_height_m = 0.55` (`:18`), `wheelbase_m = 2.70` (`:22`), `radius_m = 0.32` (`:24`), `drive = "front"`
  (`:26`) and `max_power_kw = 85.0`, which its comment calls "power at the wheels" (`:40`).
- sim-core's own tests change the sedan's text by replacement to make another vehicle
  (`crates/sim-core/src/vehicle/params.rs:250-263`).

### 3.5 Texts and their test

- `data/text/texts.csv`: header `key,en` (`:1`), one row per key, every row plain ASCII today (a search for a
  non-ASCII character finds none). `route.off` tells the player to "press M for the menu" (`:32`).
- `crates/sim-core/tests/texts.rs`: the file is included at compile time (`:11`), a small CSV reader (`:14-34`), one
  test (`:36-97`) that asks for two fields a row and each key once (`:41-49`), the exercises' texts through
  `common::EXERCISES` (`:56-64`) and that no text contains "exam", "licence", "license", "lesson" or "driving test"
  (`:91-96`). The check is on substrings, so "example" would fail it.
- `crates/sim-core/tests/common/mod.rs:18-52`: the nine exercise files by name.
- Reading a data folder at run time in a test has a precedent in sim-server's tests
  (`crates/sim-server/tests/scenarios.rs:15-18`), none in sim-core's.

### 3.6 Documentation and the tracker

- No page exists under `docs/driving-simulator/` but the system page, whose list of parts is written by `track build`
  (`docs/driving-simulator/README.md:30-34`).
- A README in a folder directly under a project's docs root is a capability page by its position
  (`project-tracker/packages/core/src/docids.ts:82-90`); the folder is named by an area, and `sim-game` is the area
  of `driving-simulator/game` and `driving-simulator/crates/godot-bridge` (`project/areas.yaml:682-690`).
- `track docs new <page> <title>` takes `--type`, `--visibility` and `--feature` and no `--as`
  (`project-tracker/packages/cli/src/program.ts:731-751`); `track docs touch <id> <side> <page>` (`:710-721`).
- A capability page's sections, in order: In short, How it behaves, Limits, What exists, How it works, Known gaps,
  Where, then the generated Open work (`project-tracker/packages/core/src/docids.ts:205-213`, `:251-256`).
- The rules a page is held to: its type's sections in that order, 20,000 characters, each Known gaps bullet ends
  with the task that closes it, Open work is never edited (`docs/tooling/documentation-rules.md:45-60`); each rule of
  How it behaves ends with the task that built it (`project-tracker/packages/core/src/docids.ts:207`).
- The areas the change touches: `sim-game` (above), `sim-packs` = `driving-simulator/data`
  (`project/areas.yaml:698-705`), `sim-rules`, which lists `data/text` (`:722-737`), `sim-vehicles`, which lists
  `data/vehicles` (`:748-757`), `sim-core`, which lists the three simulation crates (`:672-681`).
- Godot writes a `.uid` file beside each new script when the project is imported (`driving-simulator/README.md:157-158`;
  `driving-simulator/run.sh:28-31`); the existing scripts have theirs beside them, and `.gitignore` does not ignore
  them (`driving-simulator/.gitignore:5-32`).

### 3.7 gdext 0.5.5 (read in its own source, as cargo keeps it in its registry)

- `pub type VarDictionary = Dictionary<Variant, Variant>` (`godot-core-0.5.5/src/builtin/collections/dictionary.rs:127`),
  made with `VarDictionary::new()` and filled with `dict.set("key", value)` (`:39-41`, `:321`).
- `pub type VarArray = Array<Variant>` (`godot-core-0.5.5/src/builtin/collections/array.rs:228`), filled with `push`
  (`:338`). A typed array cannot hold arrays or dictionaries (`godot-core-0.5.5/src/meta/traits.rs:144-150`), so a
  list of dictionaries is a `VarArray`.
- `&str`, numbers and `bool` are accepted where a `Variant` is wanted, and so are `&GString`, `&Array<T>` and
  `&Dictionary<K, V>` (`godot-core-0.5.5/src/meta/args/as_arg.rs:793-803`, `:819-826`): `list.push(&entry)` works.

### 3.8 What could NOT be read in this session: how the engine routes menu input

A probe that prints Godot's default bindings and walks a column of buttons without a screen was written
(`probe.gd` in the planner's scratch directory) and could not be run: a Godot run needed an approval this session
cannot get, and a fetch of the engine's source was refused. So the following are **assumptions from knowledge of
Godot 4, not facts read here**. The new check proves each one before it relies on it (section 6, part A).

- E1. `_unhandled_input` reaches the nodes from the bottom of the tree upward and stops once a node calls
  `get_viewport().set_input_as_handled()`. The menu sits below `Main` in the tree, so it sees a key first.
- E2. A focused `Button` answers the action `ui_accept` by emitting `pressed`, consumes the event, and with its
  default setting does so when the key or button is **released**.
- E3. The actions `ui_up` and `ui_down` move the focus between focusable controls and are consumed by the focused one.
- E4. A focused `Button`, and a focused `ItemList`, let Escape and the gamepad's Back button pass on to
  `_unhandled_input`.
- E5. A gamepad button injected with `Input.parse_input_event` is routed like an injected key (shown for a key by
  `game/tests/exercise.gd:108-125`).
- E6. `get_tree().quit()` ends the run and the tree's nodes get `_exit_tree` on the way out.
- E7. API names: `InputMap.action_has_event`, `InputEvent.is_action`, `Viewport.gui_get_focus_owner`,
  `Viewport.gui_release_focus`, `Control.grab_focus`, `String.format` with a dictionary, `FileAccess.get_csv_line`
  (this one is used today, `game/texts.gd:15`).

Which keys the engine binds to `ui_up`, `ui_down` and `ui_accept` by default is also unread. The plan does not depend
on it: `_bind_inputs` adds what the menu needs where it is missing (section 4.6).

**If the check shows E1 to E6 false, the builder stops and writes QUESTION.md with the check's output**: the input
design rests on them. A wrong name under E7 with the same behaviour under another name is the builder's to correct.

## 4. The design

### 4.1 The modes' description: `data/modes/modes.csv`

One row per mode, one header row, columns found by the header's names (as `game/texts.gd:15-17` finds its columns),
so a later column changes no reader:

```
key,title,description,exercises,first,world
training_ground,mode.training_ground.title,mode.training_ground.description,free bay_forwards bay_reverse parallel slalom emergency_stop stop_line,bay_forwards,
district,mode.district.title,mode.district.description,district,district,district
district_route,mode.district_route.title,mode.district_route.description,district_route,district_route,district
```

- `key`: the mode's stable name.
- `title`, `description`: text keys in `data/text/texts.csv`.
- `exercises`: the keys of the exercise files the mode drives, separated by spaces. The place in the list is the
  exercise's number key, from 0: the training ground's list is today's keys 0 to 6 in today's order
  (`game/main.gd:20-21`).
- `first`: the exercise a drive in this mode starts in. The training ground starts in `bay_forwards`, as the old
  button did (`game/main.gd:592`), although key 0 is free driving.
- `world`: empty on the training ground; otherwise the name of the road network's pack, `local/worlds/<world>.network`
  (`game/main.gd:26`). The rules profile stays the one constant of today (`game/main.gd:27`): it is not a property
  of a mode today.

Why CSV, when the other data files are TOML: the game reads CSV itself (`game/texts.gd`), and the Rust test already
has a CSV reader (`crates/sim-core/tests/texts.rs:14-34`). TOML would need a parser in the bridge, which means a new
dependency of that crate (section 3.3), or a parser of modes inside sim-core, which is the simulation and not ours.

`data/modes/README.md` (new, the builder writes it): what the file is, the six columns, how a mode is added (a row;
its two texts; its exercises must have files under `data/exercises/`; its world must be a pack `run.sh` generates,
today only `district`, `driving-simulator/run.sh:20-23`), that `game/modes.gd` reads it and
`crates/sim-core/tests/texts.rs` checks it.

### 4.2 `game/modes.gd` (new)

A `RefCounted` like `game/texts.gd`: reads the file once, in its `_init(file: String = FILE)` with
`const FILE := "res://../data/modes/modes.csv"`; a row shorter than the header is skipped.

- `all() -> Array[Dictionary]`: the modes in the file's order, each `{key, title, description, exercises, first,
  world}` with `exercises` as an `Array[String]`.
- `mode(key) -> Dictionary`: the mode with that key, or `{}`.
- `of_exercise(exercise) -> Dictionary`: the first mode whose list holds the exercise, or `{}`.

### 4.3 The bridge: `vehicles(folder)` in `crates/godot-bridge/src/lib.rs`

One new `#[func]` inside the `#[godot_api] impl SimBridge` block, an instance method that reads no state of the
node (an instance method, so that the script still never names the class, section 3.1):

```rust
/// The vehicle files in the folder at the file system path `folder`: every file directly in it whose name ends in
/// ".toml", in the order of the file names, each read by the simulation's own parser. One dictionary a file:
/// "file" (its path), "key" (its name without ".toml"), "error" ("" or why the simulation cannot use it), "name",
/// "mass_kg", "wheelbase_m", "power_kw" (at the wheels) and "drive" ("front", "rear" or "all"). For a file with an
/// error the name is "" and the numbers are 0. A folder that cannot be read gives an empty list.
#[func]
fn vehicles(&self, folder: GString) -> VarArray
```

- `std::fs::read_dir`, regular files with the extension `toml` only, no sub-folders, paths sorted; each read with
  `std::fs::read_to_string` and parsed with `VehicleParams::from_toml`, as `start_server` does (`:992-996`).
- `name` = `params.name`, `mass_kg` = `params.body.mass_kg`, `wheelbase_m` = `params.wheels.wheelbase_m`,
  `power_kw` = `params.engine.max_power_kw`, `drive` from `params.wheels.drive` by a `match` over `Drive`.
  `Drive` joins the import from `sim_core` (`:15-18`).
- Built with `VarDictionary::new()`, `set`, `VarArray::new()`, `push(&entry)` (section 3.7).
- No game logic: which file is chosen, shown or refused is the game's. No new dependency.
- No Rust unit test: the crate has none, it is a library Godot loads, and `-p godot-bridge` is not among the
  builders' test commands. The function is tested through the real engine by the new check, with real files
  (section 6, part F).

### 4.4 Texts: 23 new rows in `data/text/texts.csv`, one changed

Plain ASCII, as every row is today. None may contain "exam" (so not "example"), "licence", "license", "lesson" or
"driving test".

```
menu.title,"Driving Simulator"
menu.start,"Start"
menu.quit,"Quit"
menu.back,"Back"
menu.keys,"Up and Down: choose. Enter: select. Escape: one step back. Gamepad: D-pad, A and Back."
menu.mode.heading,"Where do you want to drive?"
menu.vehicle.heading,"Which vehicle?"
menu.vehicle.numbers,"{mass} kg, wheelbase {wheelbase} m, {power} kW at the wheels, {drive}"
menu.vehicle.drive.front,"front-wheel drive"
menu.vehicle.drive.rear,"rear-wheel drive"
menu.vehicle.drive.all,"all-wheel drive"
menu.vehicle.none,"No vehicle file was found."
menu.vehicle.unreadable,"The simulation cannot read this file: {error}"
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

Changed, because M goes: `route.off` (`data/text/texts.csv:32`) becomes
`"You have left the route. Find your way back to it when it is safe, or press Escape for the menu."`

The placeholders are filled in the script with `String.format({...})`: mass and power as whole numbers, the
wheelbase with two decimals, `{drive}` with the text of `menu.vehicle.drive.<drive>`. A parser's error (`{error}`)
is the simulation's own English sentence, as the reasons of a failed start are today (`game/main.gd:177-178`).

**The vehicle's name is the one thing the menu shows that is not in the texts file**: item 3 of the task asks for
the name "read from the file by the simulation's own parser". The texts' test therefore also checks every vehicle
file's name for the five claims (step 2 of section 5).

### 4.5 The menu panel: `game/menu.gd` (new)

A `PanelContainer` built in code and hidden at first, like `game/fault_list.gd:17-42`, in the default theme (the
game's present look: the old menu and the fault list use it). It holds no text of its own and calls nothing of the
simulation.

```gdscript
signal chosen(id: String)   # a row was chosen: Enter, Space, the pad's A, or a click
signal back                 # the action "back" was pressed while the menu is open
var screen := ""            # the name of the screen shown, "" while closed
var hint := ""              # the line under the rows; Main sets it once from the text "menu.keys"
func open(name: String, heading: String, rows: Array[Dictionary], focus_id: String = "") -> void
func close() -> void
# For the check: what is on the screen.
func heading_text() -> String
func row_ids() -> Array[String]
func row_title(index: int) -> String
func row_detail(index: int) -> String
func row_disabled(index: int) -> bool
func focused_id() -> String   # the id of the row that holds the focus, or ""
```

- A row is `{id, title, detail (optional), disabled (optional)}`. It is drawn as one `Button` with the title and,
  when it has a detail, a wrapped label under the button with the detail in a smaller size (the wrapped label of
  `game/fault_list.gd:33-36` is the pattern). A disabled row's button is disabled and takes no focus.
- `open` replaces the rows (the old ones leave the tree at once and are freed with `queue_free`, never `free`,
  because a row may be replaced while its own `pressed` signal is being delivered), sets `screen`, shows the panel
  and gives the focus to the row `focus_id`, or to the first row that can be chosen.
- `close` hides the panel, sets `screen = ""` and **releases the focus explicitly**
  (`get_viewport().gui_release_focus()`), so that the D-pad and Space belong to the drive again.
- Up and Down move the focus between the rows that can be chosen and stop at the first and the last. Enter, Space,
  the pad's A and a click choose: these are the engine's focus and `ui_accept` on plain buttons, with nothing written
  for them beyond the bindings of section 4.6.
- While the menu is open it keeps every other key and gamepad button from the game:

  ```gdscript
  func _unhandled_input(event: InputEvent) -> void:
      if not visible:
          return
      if event.is_action_pressed("back"):
          back.emit()
      if event is InputEventKey or event is InputEventJoypadButton:
          get_viewport().set_input_as_handled()
  ```

  The event is marked handled after `back` is emitted, also when the handler closed the menu: otherwise `Main` would
  see the same Escape with no menu open and open the pause menu again.
- Size and place: 1280 by 720 window (section 3.1); start from a panel about 640 wide, centred, 110 from the top,
  heading in size 30 as the old title (`game/main.gd:587`). The builder cannot see it (no window): the pictures the
  planning session takes later decide the numbers.

Why the gate is in the menu and not at the top of `Main._unhandled_input`: the existing checks call
`Main._unhandled_input` directly while the start-up menu is open and expect it to act (section 3.2). So `Main`'s
handler keeps acting whenever it is called, and the open menu simply takes real events before they get there (E1).

### 4.6 Keys and buttons: all bound in `_bind_inputs`, as today

- `KEYS`: `"menu": [KEY_M]` goes; `"back": [KEY_ESCAPE]` comes.
- `PAD_BUTTONS`: `"reset": JOY_BUTTON_BACK` goes; `"back": JOY_BUTTON_BACK` comes. Backspace stays `reset`; on the
  gamepad a restart is the pause menu's second row.
- What the menu needs of the engine's own actions is named in two new constants and made sure of in `_bind_inputs`:

  ```gdscript
  ## What the menu's rows answer to: the engine's actions for moving the focus and choosing. The engine binds some
  ## of these itself; _bind_inputs adds what is missing, so the menu depends on no default.
  const MENU_KEYS := {"ui_up": [KEY_UP], "ui_down": [KEY_DOWN], "ui_accept": [KEY_ENTER]}
  const MENU_PAD_BUTTONS := {"ui_up": JOY_BUTTON_DPAD_UP, "ui_down": JOY_BUTTON_DPAD_DOWN, "ui_accept": JOY_BUTTON_A}
  ```

  For each, `_bind_inputs` builds the event as it does today (`game/main.gd:459-465`) and adds it only where
  `InputMap.action_has_event(action, event)` says it is missing.
- The D-pad and A keep their meaning in a drive (selector, handbrake: `game/main.gd:69-72`): with no menu open no
  control holds the focus, so the engine's focus actions do nothing and the event reaches the game as today.
- `back` is the game's own action; the engine's `ui_cancel` is not used. The pad's B is not `back`: it is the horn,
  which the game polls (`game/main.gd:425-426`).

This keeps T-2155's condition: the keys stay bound in the one place it reads them from.

### 4.7 The flow in `game/main.gd`

**Constants and state.** Removed: `VEHICLE_FILE`, `EXERCISES`, `FIRST_EXERCISE`, `WORLDS` (`:16-25`), `_build_menu`
(`:577-600`). `RULES_FILE`, `EXERCISE_FILE`, `WORLD_FILE`, `PROFILE_FILE` stay. New:

```gdscript
const Menu = preload("res://menu.gd")
const Modes = preload("res://modes.gd")
## The vehicle of the drive behind the main menu, and of a drive started with no choice (the checks).
const DEFAULT_VEHICLE_FILE := "res://../data/vehicles/sedan.toml"
## The steps of Start, in order. A later step (a trailer) is one more name here, with its rows and its choice.
const START_STEPS: Array[String] = ["mode", "vehicle"]

## The modes' description (game/modes.gd). A check may put another in its place.
var modes: RefCounted = Modes.new()
## The folder whose vehicle files the picker lists. A check may point it at a test folder.
var vehicles_folder := "res://../data/vehicles"
## The file system path of the vehicle file in use.
var vehicle_file: String = ProjectSettings.globalize_path(DEFAULT_VEHICLE_FILE)
## The key of the mode being driven.
var mode := ""
```

plus private state: what was chosen so far in the flow (`_choice`, by step name) and the vehicle file the car's
model was built from. `_menu` keeps its name and becomes the new panel.

The default vehicle is a named file and not "the first file by name": with a second vehicle file, "the first by
name" would silently move the start-up drive and every existing check to another vehicle.

**Start-up** (`_ready`). As today, with these changes: with no mode in the description, `_fail` with a sentence that
names `data/modes/modes.csv` and return; start the first mode's `first` exercise (`bay_forwards`) where
`FIRST_EXERCISE` was started (`:153-155`); then, unless this is the screenshot run, open the main menu where the old
menu was shown (`:156`). The car's model is built inside `start_exercise` (below), so lines `:157-160` go; the
cameras are built after that first start, once, as today (`:161`). The simulation behind the main menu **runs, unpaused**,
exactly as the first exercise runs behind the start menu today: two existing checks drive it (section 3.2).

**`start_exercise(key) -> bool`** stays the one function that starts a simulation, with one argument, the same
return and the same seed 1. Its changes:

- the mode is `modes.of_exercise(key)`; with none, `_fail` ("no mode lists the exercise …") and return false with
  the running simulation untouched;
- the vehicle's path is `vehicle_file` (already a file system path), where `VEHICLE_FILE` was;
- `WORLDS.has(key)` becomes "the mode has a world", `WORLDS[key]` the mode's `world` (`:172-174`, `:188`);
- after a successful start: `mode` = the mode's key; `_menu.close()` where the menu was hidden (`:182`);
- the car's model: built when there is none, or when `vehicle_file` differs from the file the model was built from.
  A rebuild frees the old model, builds a new `CarModel` from the bridge's answers as `:157-160` do, and moves the
  driver's camera (the same node, which `_cameras` holds) under the new model at the same local place. With the
  default vehicle, as in every existing check, the model is built once, as today.

**The menu's screens.** `Main` builds the rows; the texts come from `texts.text(...)`.

- `main`: heading `menu.title`; rows `start`, `quit`. `back` does nothing here. Start opens step 0; Quit calls
  `get_tree().quit()`.
- A step of Start (`START_STEPS[i]`): its rows, then a row `back` with `menu.back`. The focus goes to the row chosen
  the last time, if it is there. Choosing a row records it in `_choice` and opens the next step; after the last step
  the drive starts. The row `back` and the action `back` open the step before, or `main` from step 0.
  - `mode`: heading `menu.mode.heading`; one row per mode of `modes.all()`, in order: id = the mode's key, title and
    detail = the texts of its `title` and `description` keys.
  - `vehicle`: heading `menu.vehicle.heading`; one row per entry of
    `sim.vehicles(ProjectSettings.globalize_path(vehicles_folder))`, **asked for each time the step opens**: id = the
    entry's `file`, title = its `name`, detail = `menu.vehicle.numbers` filled in. An entry with an error: title = its
    `key`, detail = `menu.vehicle.unreadable` filled in, disabled. No entry at all: one disabled row with
    `menu.vehicle.none`. One vehicle is still shown as one row: the step is never skipped.
  - Starting the drive: `vehicle_file` = the chosen file; `start_exercise(<the chosen mode's first>)`.
- `pause`: heading `menu.pause.heading`; rows `resume`, `restart`, `main`.

A later step is one more name in `START_STEPS` with its rows and its choice; a filter (which vehicles a mode admits)
is a condition where the vehicle rows are built, reading `_choice`; a new property of a mode is one more column of
the description; a new property of a vehicle is one more key of the bridge's dictionary.

**The pause menu.**

- In `_unhandled_input`, where M was handled (`:293-297`): `back` pressed with no menu open opens the pause menu.
  The order: `sim.pause()`; `_menu.open("pause", …)`; `_close_fault_list()`.
- `_close_fault_list` resumes only when the pause menu is not open: its last lines (`:365-366`) become "if a
  simulation exists and `_menu.screen != "pause"`, resume". So opening the pause menu over an open fault list closes
  the list and no tick slips through. (The old menu also closed the list when it opened, `:295-296`.)
- Resume (the row, or `back` on this screen): `_menu.close()`; then `sim.resume()` unless the fault list is open
  (the list holds its own pause; this covers a finish that arrives in the frame the menu opened).
- Restart: `_menu.close()`; then exactly what Backspace does, through one shared function holding today's two lines
  (`:320-321`: close the fault list, `sim.reset()`); then `sim.resume()`. Reset before resume, so no tick of the old
  attempt runs after the choice. While a replay plays the server declines the reset with its message, as it does for
  the key (section 3.3), and the replay goes on.
- Main menu: `_menu.close()`; `vehicle_file` back to the default; start the first mode's `first` exercise; open the
  main menu. This is the start-up state again: one main-menu state, not two.
- With `sim == null` nothing of this exists, as today (`:291-292`): a failed start stays final (`:177-180`).

**Number keys** (`:298-302`). In a mode whose list has more than one exercise, key n starts the n-th exercise of the
list with the vehicle in use. In a mode with one exercise no number key does anything. So 0 to 6 work on the
training ground as today, 7 and 8 are gone (the district and the route are modes, chosen in the menu), and M is gone
(Escape opens the pause menu, which leads to the main menu). While a menu is open no number key reaches the game.

**What tells the player.**

- The help block's fourth line (`:40`) becomes
  `"On the training ground: 1-6 exercises, 0 free driving · Esc pause and menu · Backspace restart\n"`.
- The task's line (`:262-263`) shows the exercise's number in its mode only where the mode has several exercises.
- The script's header comment (`:1-9`) and the comment at `:110` are corrected where they name the start menu and M.
- `driving-simulator/README.md` names the keys that stay and the keys that are gone (section 7).

### 4.8 The screenshot run (built, not run)

`_take_screenshots` (`:644-712`) walks the modes' description where it walked `EXERCISES` (`:646`): the same nine
exercises in the same order, the same file names. Before that it saves four pictures of the menu, each through the
functions the check exercises: `menu-main.png`, `menu-modes.png`, `menu-vehicles.png`, and `menu-pause.png` over
the first exercise; then it closes the menu and resumes. **It is not run**: it needs a window.

### 4.9 How the later tasks add to this, without a rewrite

- T-2150 (settings): one more row in the rows of `main` and of `pause`, and its pages as more screens of the same
  panel.
- T-2155 (help under the pointer): rows are plain buttons, which answer to the mouse already; a row dictionary takes
  one more key for its help text; the keys are read from the input map, where `_bind_inputs` puts every one of them.
- The vehicles' design (T-2151): a class is one more key of the bridge's dictionary and one more column of the
  modes' description; the filter and the trailer step go where section 4.7 says.
- The controllers' design (T-2153): the menu answers to four actions (`ui_up`, `ui_down`, `ui_accept`, `back`); a
  wheel's buttons are more events on them.

## 5. The order of work, each step with its test first

The driver holds the build turn until the commit file that brings `driving-simulator/` into the repository is cut;
no file under it changes before. Every command runs from the repository's root, one per call, through
`nix develop --command …`; a check without a screen runs as
`nix develop --command sh -c 'cd driving-simulator && ./run.sh --headless --log-file "$PWD/local/logs/<name>.log" res://tests/<name>.tscn --quit-after <frames>'`.
**Never a run with a window.**

0. **Before the first edit.** Claim the task and write the "still worth doing" line (section 1 is its content). Run
   the ten existing checks with the commands of `driving-simulator/README.md:106-143` and
   `cargo test --manifest-path driving-simulator/Cargo.toml -p sim-core --test texts`; note each `OK` line in the
   work log. This is the "before".
1. **The modes' description.** Create `data/modes/modes.csv` (section 4.1) and `data/modes/README.md`.
2. **The texts' test, red, then the texts.** In `crates/sim-core/tests/texts.rs`, leave the existing test's
   assertions as they are (the list of the five claims may become a constant both tests use) and add one test:
   - every key of section 4.4 has a text (the list of the menu's keys is written in the test, with a comment that
     `game/main.gd` uses them);
   - the modes' description, included at compile time and read with the file's own `rows`, columns found by name:
     the six columns exist; every row has as many fields as the header; each key appears once; the first three keys
     are `training_ground`, `district`, `district_route`; each mode's `title` and `description` are keys with a
     text; each exercise it lists is the key of an exercise file (`common::EXERCISES`, parsed as the existing test
     does at `:56-57`); no exercise is listed by two modes and every exercise file is listed by one; `first` is one
     of the mode's exercises; a `world` that is not empty has its description `data/worlds/<world>.toml`;
   - every `.toml` file directly in `data/vehicles`, read at run time from
     `concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/vehicles")` as sim-server's test reads its folders
     (`crates/sim-server/tests/scenarios.rs:15-18`), parses with `VehicleParams::from_toml`, and its name contains
     none of the five claims.

   Run it: **red** on the first missing text. Add the rows of section 4.4 and change `route.off`. Run it: green.
3. **The new check, red.** Write `game/tests/menu.gd` and `game/tests/menu.tscn` (section 6), in the shape of the
   existing checks. Run it: **red** (no `MENU OK`: the game has no such menu). Keep the output's last lines for the
   work log.
4. **The bridge.** Add `vehicles` (section 4.3). `cargo clippy` for `godot-bridge` must pass; `run.sh` builds the
   library on the next check run.
5. **The game.** `game/modes.gd`, `game/menu.gd`, then `game/main.gd` (sections 4.5 to 4.8). Run the new check until
   it prints `MENU OK`. Set its `--quit-after` to at least twice the frames a passing run takes
   (`game/tests/exercise.gd:8-9` tells why), and run it five times in a row: an input test that passes once proves
   little.
6. **Nothing else moved.** The ten existing checks again, unedited, each with its `OK` line. Then:
   - `cargo test --manifest-path driving-simulator/Cargo.toml -p sim-core`
   - `cargo test --manifest-path driving-simulator/Cargo.toml -p sim-server` (every recorded drive raises exactly its
     faults: `crates/sim-server/tests/scenarios.rs:51-69`)
   - the baseline, with the commands of `project/reviews/T-2151/baseline/README.md:22-26`, each as its own call, the
     capture into a folder of the builder's scratch directory given by its full path: all 27 drives "the same path
     and the same faults as the baseline"
   - `cargo fmt --check` and `cargo clippy` for `godot-bridge` and `sim-core`.
7. **Documentation** (section 7), then the docs lint
   (`nix develop --command sh -c 'cd project-tracker && node --import tsx scripts/docs-lint.ts'`).
8. **The registry.** `track set T-2149 links.code=… links.tests=…` with the files of section 8; tick items 2 to 8,
   each with its evidence; leave item 1 unticked; `track check --no-git`; the three-part handoff. Under Skipped:
   the menu's pictures are owed (the screenshot run's part is built and was not run); `data/text/README.md` does not
   list the new keys (section 8); anything `track check --no-git` reports that only `track build` clears (the list
   of parts on the system page, the page's Open work block).

## 6. The new check: `game/tests/menu.tscn` prints `MENU OK` or `MENU FAIL`

It instantiates the main scene as the others do and drives it **only with real events**: `Input.parse_input_event`
with an `InputEventKey` (keycode and physical keycode set, as `game/tests/exercise.gd:117-123`) or an
`InputEventJoypadButton`, always **press, then release**, then a wait in frames until the expected state or a stall
limit. It never calls a function of the menu to move it. A linear walk with `await` helpers is easier to read than a
table of phases (`_take_screenshots` is written so, `game/main.gd:644-712`); either is fine, as long as a watchdog
in `_physics_process` fails the check with the step's name when a step does not finish (the rule of
`game/tests/exercise.gd:49-54`). Its test files go under `local/menu-check/` and `local/replays/`, written afresh
each run under fixed names; nothing is deleted.

**A. The engine's part, proven first.** After the scene entered the tree: an Up key, a Down key, Enter, the D-pad's
up and down and the pad's A each match their action (`ui_up`, `ui_down`, `ui_accept`), and Escape and the pad's Back
match `back` (`event.is_action(...)`); on a miss the check fails with the events it found in the input map. E1 to E5
are then proven by parts B to E as marked, E6 by part H.

**B. The main menu and the walk by keyboard alone** (items 1, 4).
- At start: no failure; `exercise == "bay_forwards"`, `mode == "training_ground"`; the menu shows `main` with the
  rows `start`, `quit`, the focus on `start`; the tick of the simulation behind it grows.
- Down → focus on `quit`; Down again → still `quit`; Up → `start` (E3). Escape → still `main`.
- Enter (press and release) → screen `mode` (E2). Its rows are the description's keys in its order, then `back`, and
  each title and detail is the text of the key the description names: the check reads `data/modes/modes.csv` itself,
  with its own few lines, not through `game/modes.gd` (item 2).
- Escape → `main`, focus on `start` (E4). Enter, Enter → screen `vehicle`: its rows are the `.toml` files of
  `data/vehicles/`, which the check lists itself (`DirAccess`), in name order, then `back`; each has a title and a
  detail and can be chosen (item 3).
- Down to the row `back`, Enter → `mode`. Enter → `vehicle`. Enter on the default vehicle → the drive: the menu is
  closed, nothing holds the focus, `exercise == "bay_forwards"`, `sim.exercise_key() == "bay_forwards"`, ticks run.

**C. The same simulation as by the keys of today** (item 6).
- In the drive started through the menu, note: `sim.exercise_key()`, `sim.rules_id()`, `sim.world_name()`,
  `sim.profile_id()`, `sim.body_half_extents()`, `sim.wheel_radius()`, `sim.wheel_width()` and `vehicle_file` (made
  simple with `simplify_path()`); save a replay to `local/replays/menu.replay`.
- Call `_main.start_exercise("bay_forwards")`, which is what key 1 does today (`game/main.gd:298-301`): the same eight
  values. Play the saved replay in it: the bridge returns no error, the replay runs (`sim.replay_end() >= 0`) and no
  refusal is shown. The server accepts a replay only for the same exercise, rules, world and car size
  (`crates/sim-server/src/host.rs:298-361`).
- The same pair for the district: through the menu (second mode) and by `start_exercise("district")`:
  `world_name == "district"` and the same profile on both sides.
- The seed needs no observation: there is one place that starts a simulation, with the literal 1.

**D. The pause menu** (item 5; E1, E4).
- In a running drive: Escape → screen `pause`, rows `resume`, `restart`, `main`. Ten frames later read the tick;
  sixty frames later it is the same.
- With the pause menu open, real keys `3`, `M`, `L`, Backspace, Tab and the pad's Start and X: after ten frames the
  exercise is the same, the fault list is closed, the attempt's start is the same, the tick is the same (E1).
- Escape → the menu is closed and stays closed ten frames later (the Escape was not seen twice); the tick grows;
  thirty frames later `sim.lights() == "off"` (the L never reached the simulation).
- Restart: note `sim.attempt_started_at()`; Escape, Down, Enter → the menu is closed, a later attempt has started,
  ticks run.
- Over the fault list: Tab → the list is open and the tick stands; give the list a row and the focus as
  `game/tests/exercise.gd:111-115` does; Escape → the pause menu is open and the list closed (E4 for an `ItemList`),
  and sixty frames later the tick is the same; Enter on `resume` → ticks run.
- Over a replay: save a replay and play it; Escape → the tick stands; Down, Enter (restart) → the message names the
  replay, the replay still plays and runs on.
- Main menu: Escape, Down, Down, Enter → screen `main`, `exercise == "bay_forwards"`, `mode == "training_ground"`,
  the default vehicle, ticks run.

**E. The shortcuts** (item 4).
- In a drive on the training ground: key `3` → `exercise == "parallel"`, no menu; key `0` → `free`; key `7` → no
  change; key `M` → no menu opens.
- In a drive in the district: key `1` → still `district`.

**F. The vehicles, from test folders** (item 3). The check writes the folders before the scene is instantiated.
- `one/`: `sedan.toml`, the real file's text. `vehicles_folder` = it → the vehicle step shows that one row and
  `back`: the step is not skipped.
- `two/`: `sedan.toml` and `test.toml`, the sedan's text with four replacements, each asserted to have changed the
  text: `name = "Family sedan"` → `name = "Test vehicle"`, `mass_kg = 1450.0` → `mass_kg = 1600.0`,
  `radius_m = 0.32` → `radius_m = 0.34`, `drive = "front"` → `drive = "rear"` (section 3.4; 0.34 is below the centre
  of mass, 0.55). The rows are `sedan`, `test`, `back`; the test row's title is "Test vehicle" and its detail holds
  "1600", "2.70", "85" and the text of `menu.vehicle.drive.rear`. Choosing it starts a drive in which
  `sim.wheel_radius()` is 0.34 within a hundredth (the simulation's own answer that the chosen file reached it),
  `_car` is another instance than before, and the driver's camera hangs under it.
- `odd/`: `broken.toml` ("not a vehicle"), `notes.txt`, `sedan.toml` → the rows are `broken` (disabled, its detail
  holds the parser's reason), `sedan`, `back`; the focus is on a row that can be chosen; `notes.txt` is not listed.
- A folder that does not exist → one disabled row with the text of `menu.vehicle.none`, and `back`.
- If the parser refuses the test vehicle, the check keeps to what the parser accepts and the work log says so: the
  parser is never changed for the check.

**G. The modes, from a test description, and the gamepad alone** (items 2, 4; E5).
- A copy of the description with a fourth row (it may reuse two existing text keys) is written to
  `local/menu-check/`; `_main.modes` is replaced by `Modes.new(<that file>)`; the mode step shows four rows in the
  file's order, then `back`. Then the real description is put back.
- With gamepad buttons only: A → `mode`; D-pad down → the focus on the second row; Back → `main`; A, A, A → a drive;
  Start → the fault list opens, Start → it closes (the gamepad still drives the game with no menu open); Back → the
  pause menu; D-pad down twice, A → `main`.

**H. The texts, and Quit** (items 1, 7; E6).
- Every heading, title, detail and hint read in parts B to G is not empty and does not begin with `menu.` or
  `mode.` (a key without its text shows as the key, `game/texts.gd:27-29`).
- Last: on `main`, Down, Enter on `quit`. The check marks that Quit was sent. In its `_exit_tree`, when Quit was sent
  and the check had not finished otherwise, it prints `MENU OK <report>`; the run then ends with the game's own exit
  code. If the tree still runs 120 frames after Quit was sent, `MENU FAIL` and exit 1.
  If the run ends with code 0 and the line is not in the log (E6 false for the print), the allowed second way: `Main`
  sets a public flag just before `get_tree().quit()`, and the check prints its `OK` line from `_process` when it
  reads the flag. No third way without a question.

The check's command joins the list in `driving-simulator/README.md`, after `street_drawing` (`:141-143`), with a
comment in the style of its neighbours.

## 7. Documentation

- **The game's page.** `docs/driving-simulator/sim-game/README.md` does not exist; make it with
  `nix develop --command project-tracker/track docs new docs/driving-simulator/sim-game/README.md "The game: the Godot client, its views and the bridge to the simulation" --type capability`
  (the title is the area's, `project/areas.yaml:683`; the command takes no `--as`, section 3.6; if it asks who is
  writing, put `env TRACK_AUTHOR=opus` in front of `project-tracker/track`). If it exists by then, add to it instead.
  Write **only what this task built**, in the template's sections, and leave the Open work block alone:
  - *In short*: 60 to 120 words: the game opens on a menu; Start, the mode, the vehicle, the drive; Escape pauses.
    The rule to know: the menu chooses files and never changes what the simulation computes.
  - *How it behaves*, numbered, one sentence each, each ending `<!-- T-2149 -->`. The rules to write, in the builder's
    words and only as built: (1) the game opens on a main menu with Start and Quit, in front of the first mode's
    first exercise, which already runs; (2) Start leads to the modes, a mode to the vehicles, a vehicle into the
    drive, and Back, Escape or the gamepad's Back button goes one step back; (3) the modes offered are the rows of
    `driving-simulator/data/modes/modes.csv`, in its order, with their texts from the texts file; (4) the vehicles
    offered are the `.toml` files directly in `driving-simulator/data/vehicles/`, in name order, each with its name,
    mass, wheelbase, power at the wheels and driven wheels as the simulation's parser reads them; (5) a file the
    parser refuses is listed with the reason and cannot be chosen; (6) Up, Down and Enter, or the D-pad and A, move
    and choose, and while a menu is open no other key or button reaches the drive; (7) Escape or the gamepad's Back
    button in a drive opens the pause menu and pauses the simulation through the server until it closes; (8) Restart
    does what Backspace does, and Main menu ends the drive; (9) in a mode with several exercises the number keys
    start them by their place in the mode's list, from 0, with the vehicle in use; (10) a drive started from the
    menu starts through the same function, with the same files and seed, as one started by a number key.
  - *Limits*, in prose: the vehicle's name comes from its file and not from the texts file; only files directly in
    the folder are listed; the list does not scroll; a start that fails is final, as before; Escape does nothing on
    the main menu.
  - *What exists*, *How it works*: the three scripts, the bridge's function, the description, the texts, who calls
    whom, how the open menu keeps events from the game, how a mode and a vehicle are added (a row; a file), where a
    later step and a filter go.
  - *Known gaps*, each ending with its task: no settings entry `<!-- T-2150 -->`; no help under the pointer for the
    rows `<!-- T-2155 -->`; no vehicle class, no filter by mode, no variants and no trailer step `<!-- T-2151 -->`;
    no steering wheel's buttons in the menu, and no gamepad button of its own for a restart `<!-- T-2153 -->`.
  - *Where*: the files of section 8 and the check.
  - The frontmatter's `code:` list names `driving-simulator/game` and `driving-simulator/crates/godot-bridge`.
  Then `nix develop --command project-tracker/track docs touch T-2149 tech docs/driving-simulator/sim-game/README.md`.
- **`driving-simulator/README.md`**, only the sentences made false: the gamepad's line (`:82-84`: Back is the pause
  menu, and one step back in a menu, no longer the restart); the paragraph on the start menu and the number keys
  (`:86-88`: the main menu, the three steps, Escape; the number keys 1 to 6 and 0 on the training ground only; keys 7,
  8 and M are gone); the list of checks (the new check; `:144-146`: the screenshot run also saves the menu's four
  pictures).
- **`driving-simulator/docs/architecture.md`**, the two points at `:748-751`: an exercise starts from the menu or, on
  the training ground, by its number key; the menu, the modes' description, the vehicles from the bridge, the first
  mode's first exercise running behind the main menu, the pause through the server.
- Not edited: `driving-simulator/PROGRESS.md` (`:465-466` describe the start menu as it was built then: a record),
  `driving-simulator/overview.md` (the owner's), `docs/driving-simulator/README.md` (its list of parts is written by
  `track build`).

## 8. Files

**Created**

- `driving-simulator/data/modes/modes.csv`, `driving-simulator/data/modes/README.md`
- `driving-simulator/game/modes.gd`, `driving-simulator/game/menu.gd`
- `driving-simulator/game/tests/menu.gd`, `driving-simulator/game/tests/menu.tscn`
- the three `.uid` files Godot writes beside the new scripts at the next import (kept, as the existing scripts'
  are; named in the handoff)
- `docs/driving-simulator/sim-game/README.md` (through `track docs new`)

**Changed**

- `driving-simulator/game/main.gd`
- `driving-simulator/crates/godot-bridge/src/lib.rs` (the one function and one name in an import)
- `driving-simulator/data/text/texts.csv` (23 rows added, `route.off` changed)
- `driving-simulator/crates/sim-core/tests/texts.rs`
- `driving-simulator/README.md`, `driving-simulator/docs/architecture.md` (section 7)
- the task's records: `project/tasks/T-2149.md`, `project/work/T-2149.md`

**Named, and left as it is:** `driving-simulator/data/text/README.md` lists the families of keys (`:6-9`) and will not
list `menu.` and `mode.`. The brief does not give the builder this file, and the list is incomplete today already
(it has no `route.` keys, which the file holds at `data/text/texts.csv:18-32`). The handoff names it under Skipped.

`links.code`: `main.gd`, `menu.gd`, `modes.gd`, the bridge's `lib.rs`, `modes.csv`, `texts.csv`.
`links.tests`: `game/tests/menu.gd`, `game/tests/menu.tscn`, `crates/sim-core/tests/texts.rs`.

## 9. Module boundaries

- **Stays in the game** (area `sim-game`: `driving-simulator/game` and `driving-simulator/crates/godot-bridge`). Inside
  it, two new scripts with one job each: `menu.gd` draws rows and reports choices and knows no simulation;
  `modes.gd` reads one file; `main.gd` stays the place where they are put together.
- **Adds one function at the bridge's edge.** It uses sim-core's parser through the dependency the bridge has
  today, pointing the same way. Reading files stays the bridge's, parsing stays sim-core's (section 3.3). The bridge
  still decides nothing.
- **Adds one data file** under `driving-simulator/data` (area `sim-packs`), read by the game and checked by a test.
- **Touches `data/text`** (area `sim-rules`) with rows only, and **one integration test of sim-core**, which gains
  reads of two data folders at run time (new for sim-core's tests, section 3.5). No source file of sim-core changes.
- **Crosses nothing else**: no change in `crates/sim-core/src`, `crates/sim-server`, `crates/sim-protocol`, no
  recorded drive, no message of the protocol, no dependency, no pin, no tool.

Cost and safety, asked first as the project's guidelines want: the menu adds no work to a frame of a drive beyond
one test of the menu's visibility; the vehicle step reads and parses the folder's files each time it opens (one
file today, a handful soon; when variants multiply, the vehicles' design should decide whether to list once). The
bridge's function reads the folder the game names, never a path a player types; nothing is written, nothing leaves
the machine, no personal data is touched, and nothing is stored between runs. A drive's vehicle, exercise, rules and
seed are chosen by files only, so no device setting can change who is in the simulation or what it computes.

## 10. Left out, and why

- **Settings** (the main menu's third entry, the store, the pages): T-2150.
- **Help under the pointer, and the help block made from the input map**: T-2155. This task changes one line of the
  block.
- **A vehicle's class, the filter by mode, variants, the trailer step, the driver's eye place per vehicle**
  (`game/main.gd:481` stays the sedan's): the vehicles' design, T-2151.
- **A steering wheel's buttons, changing the keys, the gamepad's layout as a whole**: the controllers' design, T-2153.
- **The pictures themselves**: no window on the owner's screen. Item 1 stays unticked for the planning session.
- **A picker of exercises** as a third step: the task asks for mode, then vehicle; the training ground's exercises
  stay on its number keys.
- **Remembering the last choice between runs**: it needs the settings store.
- **Recovery from a failed start** (back to the menu with the reason): today's behaviour is kept.
- **A drawn design**: the task says the menu is built plain, and a design first is the owner's call.
- **Scrolling a long list, sub-folders of vehicles, a vehicle's name in several languages**: nothing needs them with
  the files of today; they belong to the vehicles' design.

## 11. Not the builder's to decide

A point where the builder would build otherwise is a question (QUESTION.md), not a silent change:

- the format, the columns and the three rows of the modes' description;
- what the gamepad's Back button does, which keys go (M, 7, 8) and which stay (0 to 6 on the training ground);
- that the first mode's first exercise runs, unpaused, behind the main menu;
- what Resume, Restart and Main menu do, and the order pause → open → close the list;
- the default vehicle, and that `start_exercise(key)` keeps its one argument and its meaning;
- the keys and the wording of the texts beyond a correction of a mistake;
- any edit of an existing check, of `crates/sim-core/src`, `crates/sim-server`, `crates/sim-protocol` or a recorded
  drive; any new dependency; a Rust test target for `godot-bridge`;
- what to do when one of E1 to E6 proves false (section 3.8);
- a window, for any reason.

Free to the builder: private names, the layout's numbers, how the check is laid out inside, the number for
`--quit-after`, the page's wording.

## 12. The acceptance items and their evidence

| Item | Evidence | Ticked by the builder |
| --- | --- | --- |
| 1. Main menu; Start, mode, vehicle, drive; a way back from every step | the check, parts B and H; the pictures | **no**: the pictures are owed |
| 2. The modes come from one description | the check, parts B and G; the texts' test | yes |
| 3. Every vehicle file, with name and numbers through the parser | the check, parts B and F | yes |
| 4. Keyboard alone, gamepad alone; back; the old keys | the check, parts A, B, E, G; the help block and `driving-simulator/README.md` | yes |
| 5. The pause menu pauses through the server | the check, part D; the ten existing checks | yes |
| 6. The same simulation as by today's keys | the check, part C; sim-server's tests; the baseline's 27 drives; the ten existing checks | yes |
| 7. Every text of the menu in the texts file, no claim | the texts' test; the check, part H | yes |
| 8. The page | the page; the docs lint; `track check --no-git` | yes |

## 13. The choices this plan makes where the task leaves room (for the reviewer)

1. **The gamepad's Back button** becomes `back` (one step back in a menu, the pause menu in a drive) and stops
   being the restart, which moves into the pause menu. "The pad's back button" is read as that button; B stays the
   horn.
2. **Keys**: 0 to 6 stay, on the training ground only, as the mode's list of exercises; 7, 8 and M go. The help
   block names what works; the README names both lists.
3. **A drive runs behind the main menu**, as one runs behind the start menu today, because two existing checks drive
   that start-up simulation and must pass unchanged.
4. **The vehicle's name comes from its file** (item 3), so it is the one text of the menu outside the texts file
   (item 7); the texts' test checks the names for the claims instead.
5. **CSV** for the modes, with a `first` column; the rules profile stays a constant of the script.
6. **Only files directly in the folder** are vehicles; a file the parser refuses is shown, not hidden.
7. **A failed start stays final**, as today.
8. **Quit is proven by ending the run**, with the `OK` line printed on the way out.
9. **The engine's input routing was not read** (section 3.8): the check proves it first, and a failure is a question.
10. **The texts' test reads two data folders at run time**, which sim-core's tests have not done before.
