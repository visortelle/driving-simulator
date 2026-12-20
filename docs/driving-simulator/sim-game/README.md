---
id: 01a25227-806a-711c-b388-bba7ab5ae046
title: "The game: the Godot client, its views and the bridge to the simulation"
type: capability
visibility: internal
status: current
updated: 2026-12-14T01:26Z
rev: cb055619033addefab855db66998382a687cf82f
tasks:
  - T-2149
  - T-2150
  - T-2231
  - T-2209
  - T-2096
  - T-2262
  - T-2264
  - T-2265
  - T-2277
  - T-2276
  - T-2088
  - T-2100
  - T-2269
  - T-2279
  - T-2280
  - T-2327
  - T-2259
  - T-2205
spec: []
code:
  - driving-simulator/game
  - driving-simulator/crates/godot-bridge
  - driving-simulator/data/modes
  - driving-simulator/data/settings
  - driving-simulator/data/text/texts.csv
---
# The game: the Godot client, its views and the bridge to the simulation

## In short

The game is the window a player drives in. A main menu leads to a mode, a vehicle and the drive, and to the settings,
which take effect at once and are kept. In a drive the game shows three views, the instrument cluster and the faults,
all drawn from the newest state the simulation sends. A Rust bridge, the one part that knows Godot, runs the
simulation's server on a thread of its own and passes messages both ways.

The rule everyone must know: the game draws the state and chooses files, never what the simulation computes. A drive
started from the menu is the drive a key started before, with the same files and seed.

## How it behaves

### The menu

1. The game opens on a main menu with Start, Settings and Quit, in front of a drive of the first mode's first exercise, which runs. <!-- T-2149 -->
2. Start leads to the modes, a mode to the vehicles and a vehicle into the drive, and the Back row, Escape or the gamepad's Back goes one step back. <!-- T-2149 -->
3. The modes are the rows of `driving-simulator/data/modes/modes.csv` in its order, with their texts, and a mode whose first exercise has other drivers says so in its title. <!-- T-2149 -->
4. The vehicles are the files of `driving-simulator/data/vehicles/` that the simulation's parser accepts, in their paths' order, each with its name, mass, wheelbase, power at the wheels and driven wheels. <!-- T-2149 -->
5. A vehicle file the parser refuses is left out and named in the game's log, and with no vehicle at all the step says so and offers Back alone. <!-- T-2149 -->
6. Up, Down and Enter, or the D-pad and A, move and choose, and while a menu is open no other key or button reaches the drive. <!-- T-2149 -->
7. A list taller than the menu's area scrolls, and the row that holds the focus, its line of detail included, is always in view, also when a screen opens on a row further down. <!-- T-2149 -->
8. The row that holds the focus shows at a glance, on every screen alike: a blue background over the whole row, with a light line along its foot. <!-- T-2149 -->
9. While a menu is open, the pause menu included, a dark layer dims the whole window under its opaque panel: the drive's texts, its instruments and the 3D picture. <!-- T-2149 -->

### In a drive

10. Escape or the gamepad's Back in a drive closes the fault list when it is open, and otherwise opens the pause menu, which pauses the simulation through the server. <!-- T-2149 -->
11. A finish that comes while the pause menu is open waits until Resume, which shows it. <!-- T-2149 -->
12. Restart does what Backspace does, a new attempt, and Main menu ends the drive and opens the main menu. <!-- T-2149 -->
13. In a mode with several exercises the number keys start them by their place in its list, from 0, and in a mode with one exercise they do nothing. <!-- T-2149 -->
14. A drive started from the menu goes through the same function, with the same files and seed, as one started by a key. <!-- T-2149 -->

### The settings

15. Settings opens from the main menu and from the pause menu, on a list of four pages: the game, the graphics, the sound and the controls. Back, Escape or the gamepad's Back goes one step back: from a page to the list, on that page, and from the list to the screen Settings came from, on its Settings row. <!-- T-2150 -->
16. Under the pause menu the drive stays paused through the settings, and a finish that comes meanwhile waits until Resume. <!-- T-2150 -->
17. On a page of settings, Left and Right or the D-pad change the value of the setting that holds the focus, and stop at the ends. Enter, A or a click take its next value, going round after the last. <!-- T-2150 -->
18. Every change takes effect at once, and none needs a restart. <!-- T-2150 -->
19. Every change is written at once to the player's file, `user://settings.json`, which is read back before it replaces the old one, and the next start reads it. <!-- T-2150 -->
20. A damaged file, or a damaged page in it, is kept as `settings.damaged.json` and replaced by the defaults, and the menu says so. An empty file is replaced the same way, with nothing to keep. <!-- T-2150 -->
21. A file that cannot be read, and a file from a newer version of the game, are left as they are: the session's changes take effect without being saved, and the menu says so. <!-- T-2150 -->
22. Each page has Defaults, which puts the page's settings back to their defaults. <!-- T-2150 -->
23. The game page holds the unit of speed, the view a drive starts in, the goal, where the driver looks and the keys shown or hidden, and the language once the texts have two. <!-- T-2150 -->
24. Graphics has window mode, vsync, frame cap, interface size and a Quality preset for 3D resolution, anti-aliasing, shadows, draw distance and ambient occlusion. <!-- T-2150 -->
25. The sound page holds the volumes of everything, the engine, the effects and the menu, and mute. The game has no sound yet, and the page says so. <!-- T-2150 -->
26. No setting changes what the simulation computes or who is on the road: a drive recorded under one set of settings replays the same under another. <!-- T-2150 -->
27. The controls page lists every control in six groups, each with its keys and its gamepad input. <!-- T-2231 -->
28. Enter, A or a click on a control makes its row listen: the next key, button or stick becomes the control's, and Escape, Back or a click leaves it as it was. <!-- T-2231 -->
29. An input another control has is refused, naming that control, and a control that cannot change says why. <!-- T-2231 -->
30. A stick's way given to Steer left gives Steer right the opposite way, and so for the stick's looks. <!-- T-2231 -->
31. The changed controls are kept in `user://settings.json`, as `bindings` of the page `controls`. <!-- T-2231 -->
32. The keys and the stick steer together, and every gamepad drives. <!-- T-2231 -->

### The drive on screen

33. The game draws the newest state the simulation sent, never the keys, so all it shows is right in a replay and after a take-over. <!-- T-2087 -->
34. The car glides between the two newest states, about a tick behind the newest, and a move of more than 5 m is drawn at once. <!-- T-2087 -->
35. The training ground is drawn from the exercise the simulation judges, and the streets from the road network it drives on. <!-- T-2087 -->
36. One control steps through three views: from behind the car, from the driver's seat, where the head turns with the look held, and from above, which on the streets is the map. <!-- T-2087 -->
37. The instrument cluster shows the speed, the limit where the car is, the selector's position and the lamps of a dashboard. <!-- T-2087 -->
38. On the streets the other road users near the car are boxes of their kind's size and colour, which glide as the car does, with their lamps as the state says. With 50 or more near, a frame took 6.9 ms on average on an M4 Pro Mac on 2026-12-13 (traffic_frames). <!-- T-2100 -->
39. The fault list pauses the drive at the finish or on its key. Replay starts up to 3 s before the chosen fault. <!-- T-2277 -->
40. One key saves the drive so far as a replay, another plays it, and the key that takes over drives on from the moment on screen. <!-- T-2087 -->
41. The [picture run](checks.md#the-picture-run) counts only pictures it can open again at the expected size and records the state shown in each. <!-- T-2262 -->
42. A new drive, replay jump, take-over or restart moves the car, traffic and both driving cameras together on the first frame. A refusal keeps the current drive. <!-- T-2264 -->
43. The [driving help](controls.md#the-input-map) and replay hints follow the player's keys, gamepad inputs and language at once. <!-- T-2265 -->
44. A contact's explanation shows both recorded speeds in the chosen unit, even in replay and after take-over. <!-- T-2279 -->
45. The [interface](menu.md#contract--gameui_layout) scales with the window. Graphics offers Automatic and Larger. Both keep the [supported layouts](settings.md#supported-windows) clear of the selected pin. <!-- T-2327 -->

## Limits

The vehicle's name comes from its file, so it is the one text of the menu that is not in `data/text/texts.csv`. The
texts' test checks the names for claims instead. Only files directly in the vehicles' folder are listed, and the
vehicle step reads and parses every one of them each time it opens, at [the cost the menu's check
measured](checks.md#what-the-checks-measured).

The view from behind and the looks' angles suit a car, whatever the vehicle's length. A start that fails is final, as
it was before the menu: the reason shows, and no drive comes back. Both street modes share [one rules profile](menu.md#the-screens).

The game's font lacks a glyph the line of keys uses, and the menu's look reaches only its buttons:
[the menu page](menu.md#the-font) says what follows. In mph a limit is converted and rounded, so 50 km/h reads 31.

The settings' file keeps the values, not their spelling, and a write survives the game stopping, not a power cut. Its
other limits, and what each setting costs, are on [the settings page](settings.md#performance-privacy-and-boundaries).

The game reads its files from the project's `data/` folder beside `game/`, and the district's network from
`local/worlds/`, where `run.sh` writes it. A game exported from Godot would find neither. Godot's own files stay in
`local/godot-home/` only when the game starts through `run.sh`: started directly, Godot writes under the user's Library
folder from its start-up on, and the checks refuse to run. The game shows no credits yet, and the notice of the Mozilla
Public License 2.0 that names gdext and its source must be in it before any distribution.

## What exists

Paths are under `driving-simulator/`.

- `game/main.gd` puts the menu together with the drive: its screens, the choices, the pause, the start of a drive and the dark layer under the menu. It also sends the input and draws the drive.
- `game/training_ground.gd`, `game/streets.gd`, `game/traffic_view.gd` with `game/vehicle_box.gd`, `game/car_model.gd`, `game/instruments.gd` and `game/fault_list.gd` draw the ground, the streets, the other road users, the car, the cluster and the fault list.
- `game/menu.gd` draws one screen at a time and reports the row chosen, and its theme gives the menu its look. It knows nothing of the simulation.
- `game/modes.gd` reads the modes' description.
- `data/modes/modes.csv` is the modes' description: one row per mode, with its key, the text keys of its title and description, its exercises, the exercise it starts in and its world.
- `crates/godot-bridge/src/lib.rs` lists vehicle files through the simulation's parser. Beside it, `streets.rs` answers road questions and `cab.rs` exposes the class and mirrors.
- `crates/sim-protocol/src/timeline.rs` decides which state is shown and which events count.
- `game/settings.gd`, the store, `game/settings_engine.gd`, the engine's side, and `game/settings_menu.gd`, the screens, hold the settings that `data/settings/settings.csv` describes, as [their contracts](settings.md#the-module-contracts) say.
- `game/controls.gd` puts the controls that `data/settings/controls.csv` declares into the engine's input map, and `game/controls_menu.gd` is their page, as [their contracts](controls.md#the-module-contracts) say.
- `game/texts.gd` reads the menu, help and replay texts from `data/text/texts.csv`.
- `crates/sim-core/tests/texts.rs` checks the texts, the descriptions of the modes, the settings and the controls, and the vehicle files.
- `run.sh` builds the bridge and the district's network and starts Godot with its home in `local/`, which `game/local_home.gd` holds the checks to.
- Of [28 checks](checks.md), 25 run without a screen. Most use the real bridge and server.

## How it works

### The screens

The menu is one panel in the middle of the window, built in code, which shows one screen at a time: `main`, `mode`,
`vehicle`, `pause` and the settings' screens. Rows scroll within 440 logical pixels. The theme lives in
`menu.gd`, and `main.gd` lays a dark layer under it. How each of them works, and what the bridge tells the modes' and the
vehicles' screens, is on [the menu page](menu.md#the-screens).

### Who holds the input

While the menu is open its rows hold the focus, and it marks every key and gamepad button handled, so nothing of the
game acts behind it. While the fault list is open, main acts on the commands that serve it before the list sees them.
The detail, the engine's own actions among it, is on [the menu page](menu.md#who-holds-the-input).

### The pause

The pause menu pauses the server and alone takes the input, and a finish that comes meanwhile waits until Resume. How
the drive stays paused through the settings, and what Restart and Main menu send, is on [the menu page](menu.md#the-pause).

### Keeping and applying the settings

When main is the game, it makes the store at start on the player's file. Made by a check or the screenshot run, it
keeps a store in memory, and a check may hand it a store of its own. The store reads the settings' description, so a
setting of a known kind added there shows on its page with no code changed. The screens build each page from the store
and step its values.

Every change is written once, read back and then renamed over the file, and the store's `changed` signal tells main.
Main then puts the value into effect: through the engine's side for the graphics and sound pages, and itself for the
game page and the controls. Every setting, the file's rules and the modules' contracts are on
[the settings page](settings.md), and the controls' on [the controls page](controls.md).

### Starting a drive

The menu, number keys and checks call `start_exercise`. It prefers the current mode, then the first listing the exercise.
The menu check compares `started_with` across starts. It holds the vehicle, exercise and rules files, seed 1 and,
on streets, the network and profile.

Every mode starts with the engine off. In P or N tap Y, then hold U. On a gamepad press the right stick in,
then hold the left stick in. <!-- T-2205 -->

The model follows [the drawing in the welcome](../sim-vehicles/description.md#what-is-drawn).
A name or class change alone keeps it. Changing the drawing, including a mirror, transfers the driver's camera to
the new model at its eye and frees the previous model. <!-- T-2259 -->

### Drawing the drive

Each physics frame, main sends the held controls with the switches pressed since the last one. Each frame it asks the
bridge to take what has arrived, draws the newest state the timeline shows, and acts on the events it releases. The
bridge, the timeline and how each part of the drive is drawn are on [the drive page](drive.md).

### Adding a mode or a vehicle

A mode is one row of `data/modes/modes.csv` and two texts in `data/text/texts.csv`, its title and its description.
Columns are found by the header's names, so a new column changes no reader. The texts' test holds the file to four
rules. Every exercise file is in exactly one mode, and the first exercise is in its mode's list. A world exists, and
traffic is only in a mode with a world. A vehicle is one file in `data/vehicles/`, and the test makes every file there
parse. A control is one row of `data/settings/controls.csv`, its text and the code that reads its action:
[the steps](controls.md#adding-a-control).

### Who can reach it

Only the player reaches the game, through the keys, the gamepads and the window of their own machine. It opens no
network connection: the bridge runs the server in the same process and reaches it through the in-memory channel, as
[the simulation's page](../sim-core/README.md#who-can-reach-it) says. The game reads the project's files. In play it
writes only in Godot's user folder: the settings' files, the saved replay and Godot's own log. The picture run writes
into the folder its option names, and a check under `local/`. A replay the game plays is checked by the server, as any
recording is, before it runs.

### Boundaries

The menu stays in the game. `menu.gd` draws and reports, `modes.gd` reads one file, and `main.gd` puts them together.
The bridge's `vehicle_files` reads the files and leaves the parsing to sim-core, through the dependency the bridge
already has, and it decides nothing. It is the seam the catalogue in sim-server will take over. The menu changes no
message of the protocol, and nothing in sim-core, sim-server or the protocol. The settings stay in the game too: the
store knows no node, the engine's side knows no file, and the screens know no simulation. So do the controls: the
simulation gets pedals, steering and presses, never a key. Main puts them together.

So does the drive on screen: the bridge passes messages and answers the drawing from the network it keeps. The timeline
in `sim-protocol` alone decides what is shown, as rule 2 of [the system model](../system-model.md#the-game) asks.

## Known gaps

- The rows give no help under the pointer. <!-- T-2155 -->
- The vehicles are listed by the bridge, not by the catalogue in sim-server that the vehicles' design plans: a mode offers every vehicle, the menu lists no variants, and there is no trailer step. <!-- T-2215 -->
- No steering wheel's buttons in the menu, and no default gamepad button for a restart: on the gamepad, Restart is in the pause menu, unless the player gives it a button on the controls page. <!-- T-2153 -->
- The cluster has no rev counter and no gear: the game is sent no engine speed, and the sedan's drivetrain has none. <!-- T-2206 -->
- A broken line's rhythm starts again at each lane's end, so a lane cut into stretches shorter than a dash is painted solid. <!-- T-2179 -->
- Some [drive messages](drive.md#the-words) still assume English. The design of countries as data must account for them. <!-- T-2111 -->
- No setting says how many vehicles are drawn. <!-- T-2102 -->
- Each check runs on its own command, with the Godot that `run.sh` finds rather than one the development shell pins. <!-- T-2120 -->

## Where

- `driving-simulator/game/main.gd`: the screens, the choices, the pause, the start of a drive and its drawing.
- `driving-simulator/game/menu.gd`: the panel.
- `driving-simulator/game/modes.gd`: the modes' reader.
- `driving-simulator/data/modes/modes.csv`: the modes.
- `driving-simulator/game/settings.gd`, `settings_engine.gd` and `settings_menu.gd`: the settings' store, the engine's side and the screens.
- `driving-simulator/data/settings/settings.csv`: the settings' description.
- `driving-simulator/data/settings/controls.csv`, `driving-simulator/game/controls.gd` and `controls_menu.gd`: the controls and their page.
- `driving-simulator/crates/godot-bridge/src/lib.rs` and `streets.rs`: the bridge, `vehicle_files` among its calls.
- `driving-simulator/crates/sim-protocol/src/timeline.rs`: the timeline.
- `driving-simulator/game/training_ground.gd`, `streets.gd`, `traffic_view.gd` and `vehicle_box.gd`: the ground, the streets and the other road users.
- `driving-simulator/game/car_model.gd`, `instruments.gd` and `fault_list.gd`: the car's model, the cluster and the fault list.
- `driving-simulator/data/text/texts.csv` and `driving-simulator/game/texts.gd`: the texts.
- `driving-simulator/crates/sim-core/tests/texts.rs`: the texts' test.
- `driving-simulator/run.sh` and `driving-simulator/game/local_home.gd`: Godot's home in `local/`.
- `driving-simulator/game/tests/`: the checks, listed on [the checks page](checks.md).

## Open work

<!-- track:begin open-work -->
48 open tasks for this page: 3 in progress · 2 in review · 43 to do. The most urgent first:

- ◐ [T-2206](../../../project/tasks/T-2206.md) AC5\: The instrument cluster shows the drivetrain\: the rev counter with its red line\, the… · p1
- ◐ [T-2261](../../../project/tasks/T-2261.md) The fault list explains the checks the vehicle actually required · p2
- ◐ [T-2179](../../../project/tasks/T-2179.md) The game paints a broken line with one rhythm however its lanes are cut · p3
- 👀 [T-2096](../../../project/tasks/T-2096.md) The game\'s page\: the bridge\, the views\, the instrument cluster and the checks without a screen · p2
- 👀 [T-2327](../../../project/tasks/T-2327.md) The driving screen and menus fit every supported screen size and aspect ratio · p2
- ☐ [T-2111](../../../project/tasks/T-2111.md) Adding a country or a city without rewriting the game\: the design · p1
- ☐ [T-2148](../../../project/tasks/T-2148.md) The game opens on a menu\, with settings and a choice of mode and vehicle before a drive · p1
- ☐ [T-2152](../../../project/tasks/T-2152.md) Steering wheels\, pedals and gear shifters\: any controller\, set up from the menu · p1
- ☐ [T-2153](../../../project/tasks/T-2153.md) Steering wheels\, pedals\, shifters and force feedback\: the design · p1
- ☐ [T-2154](../../../project/tasks/T-2154.md) Help under the pointer\: each control\, part and object says what it is\, shows its key\, and works on a click · p1
- ☐ [T-2155](../../../project/tasks/T-2155.md) The instrument panel explains itself\: help at the top right\, each control\'s key\, and a click that works it · p1
- ☐ [T-2215](../../../project/tasks/T-2215.md) AC14\: The catalogue\, and the menu\'s trailer step\: the function of The catalogue\; what each… · p1
- and 36 more (`project-tracker/track tree`, or the Tasks view)
<!-- track:end -->
