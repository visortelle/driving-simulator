# T-2150, plan 1: settings for the game, the graphics and the sound

Builder: opus. Stage: plan, 2026-12-08. This stage changed nothing in the repository. Its one registry write is the
work-log line of 00:58Z: "Still needed as written".

Paths below are under `driving-simulator/` unless they start with `docs/`, `project/` or `crates/` (the last ones also
under `driving-simulator/`). Every `file:line` comes from a read made in this session.

## 0. Is it still worth doing?

Yes, as written.

- The game has no setting of any kind. These are fixed in the code and in `game/project.godot`:
  - the window's size (`game/project.godot:15-16`), MSAA (`:24`) and the shadow atlas (`:25`);
  - the sun's shadows (`game/main.gd:618-619`) and ambient occlusion (`:628`);
  - the cameras' far planes (`:566`, `:572`, `:583`).
- The main menu has the rows Start and Quit (`main.gd:687`). The pause menu has Resume, Restart and Main menu
  (`main.gd:730-731`).
- The game's page lists the gap: `- No Settings row on the main menu or the pause menu. <!-- T-2150 -->`
  (`docs/driving-simulator/sim-game/README.md:162`).
- T-2149's menu is built and approved. Its theme was made so that "A screen added later, a settings page for one,
  gets both with no work" (`README.md:100`).
- System model rule 7 waits for this task: "The first settings (T-2150) come with a check that a drive recorded under
  one set of settings replays to the same faults under another" (`docs/driving-simulator/system-model.md:132-133`).
- Nothing overtook it. Decision G stays the owner's ("G the player's settings and what a scored drive locks | Yours",
  `development-plan.md:156`). No setting here can change a result, so none needs locking (task file, line 74).

## 1. What is built, in short

- **The store.** One store, `game/settings.gd`, keeps the player's settings in `user://settings.json`, which is in
  Godot's folder for the user's data.
- **The defaults as data.** They live in a new description, `data/settings/settings.csv`: one row per setting, with
  its page, kind, default, values and the graphics presets.
- **The screens.** `game/settings_menu.gd` builds them from that description, in the menu's one look, and the menu
  gets rows that show a value. A Settings row joins the main menu and the pause menu.
- **What reads the values.**
  - `game/settings_engine.gd` puts the graphics and sound values into the engine: the window, the viewport, the sun,
    the environment, the cameras and new audio buses.
  - `game/main.gd` applies the game page: units, the start view, the helps and the language.
  - The instrument cluster and the texts show speeds in the chosen unit.
- **The checks.**
  - A new check, `game/tests/settings.gd`, proves the store, every engine value, a restart, the defaults, the
    language, and that a drive recorded under one set of settings replays the same under another.
  - The menu's check learns the new rows and holds the settings screens to the menu's look.
  - The texts' test holds the description and its texts.

## 2. Design

### 2.1 The store: `game/settings.gd` (new)

`extends RefCounted`, with `signal changed(page: String, key: String)`.

- `const FILE := "user://settings.json"`, `const VERSION := 1`,
  `const DESCRIPTION := "res://../data/settings/settings.csv"`.
  - Through `run.sh` the file lands under `local/godot-home/`. The README says how replays land there
    (`README.md:104-105`: `local/godot-home/Library/Application Support/Godot/app_userdata/Driving Simulator/`).
- **The file** is one JSON object: `"version": 1`, then one object per page (`"game"`, `"graphics"`, `"sound"`).
  - A page's object holds only the keys the player changed. Any other key takes the description's default.
  - So a default changed in a later version reaches every player who never changed that setting.
- **Why JSON and not ConfigFile.**
  - JSON holds only strings, numbers, booleans, arrays and dictionaries.
  - ConfigFile reads Godot's own value syntax, which, as I understand the engine, can also name engine objects and
    resources. I have not checked this in this session, and the reviewer may. With JSON the question does not arise.
  - Nested values (T-2153) and lists per action (T-2231) are arrays and dictionaries, which JSON holds without a new
    version.
  - Numbers come back as floats. The store turns a whole float into an int where the kind wants an int.
- `var path := ""`: the file, or "" for a store kept in memory.
- `var message := ""` and `var detail := ""`: the text key of what the player must be told, and the error's own words.
- **`_init(file := "", description := DESCRIPTION)`** reads the description (2.2), then the file:
  - **No file:** the defaults. Nothing is written until the first change.
  - **A damaged file:** JSON that does not parse, a top level that is not an object, or a `version` that is missing
    or is not a whole number of 1 or more. The store:
    - copies it byte for byte to `settings.damaged.json` beside it, replacing an older copy;
    - writes a fresh `{"version": 1}` at once;
    - sets `message = "settings.message.damaged"` and `detail` to the parser's error and line;
    - calls `push_warning`.
  - **A version above VERSION:** a newer game wrote it. The file is left untouched. The store runs in memory for the
    session: changes take effect but nothing is written. `message = "settings.message.newer"`.
  - **A stored value its kind refuses (2.2):** the default is used, and the value stays in the file until the player
    changes that setting. `push_warning` names the page, the key and the value.
- **Reading and changing:**
  - `value(page, key)` gives the stored value when its kind accepts it, else the default.
  - `set_value(page, key, value)` writes at once and emits `changed`. A key the description lacks is refused with
    `push_error` and nothing is stored, so a typo in code shows up.
  - `set_values(page, values)` writes once, for a preset, and emits `changed` for each key.
  - `reset_page(page)` erases the page's keys that the description names. Keys from a later version stay. It writes
    once and emits `changed` for each key.
  - `preset(page)` gives `low`, `medium` or `high` when every row that preset sets holds the preset's value, else
    `custom`. `preset_values(page, name)` gives the preset's values.
- **Writing:**
  - The whole object is written, unknown pages and keys as they were read: `JSON.stringify(data, "\t")` into
    `<file>.new`, renamed over the file with `DirAccess.rename_absolute`. A crash part-way leaves the old file or the
    new one, never half of one.
  - If a write fails: `message = "settings.message.unsaved"`, `detail` holds the error, `push_error`. The values stay
    in memory.
  - What is not kept: the file's own spacing. Values and keys are kept.
- **Speed:** `static func speed(kmh: float, unit: String) -> float` gives a speed in `kmh` or `mph`, with
  `const KM_PER_MILE := 1.609344`. The international mile is 1,609.344 m exactly, by the yard-and-pound agreement of
  1959 (grade A, a definition, said in the comment). The cluster and the texts use it (2.8).

### 2.2 The description: `data/settings/settings.csv` (new)

The defaults are data: the store and the screens read them, and the texts' test checks them.

**The comment header** (lines starting with `#`, and no double quote anywhere in the file):

- what the file is, who reads it (`game/settings.gd`) and who checks it (`crates/sim-core/tests/texts.rs`);
- the kinds, what the `low`, `medium` and `high` columns mean, and how a setting is added;
- `Source:` every default is the value the game had before T-2150 (`game/main.gd`, `game/project.godot`), and the
  presets and other values are design choices;
- `Licence: values written for this project.`, as `data/worlds/district.toml:23` says it;
- `Date: 2026-12-08`;
- `Grade: D` (a design choice) for every value. The grades are defined in `system-model.md:143`.

Rule 8 asks this of every number in a data file (`system-model.md:137-146`). `data_provenance.rs` checks only the
`.toml` files of five folders (`crates/sim-core/tests/data_provenance.rs:10`), so the texts' test checks this file's
header itself (3.1).

**The columns:** `page,key,kind,default,values,low,medium,high`.

**The kinds:**

- `choice`: one of `values` (ids separated by spaces, in order), stored as a string.
- `switch`: `on` or `off` in the description, stored as a boolean.
- `volume`: 0 to 100 in steps of 10, stored as an int.
- `preset`: never stored. Its `values` name the presets. It shows the preset whose values all its rows hold, else
  custom.
- `language`: a column of the texts file, stored as a string.
- A kind the store does not know is stored and given back as it is. That is room for a later page with its own
  screen and its own checks, such as T-2231's lists per action.

**The reader** works as `game/modes.gd` does: `get_csv_line()`, columns found by the header's names, short rows
skipped (`modes.gd:20`). It also skips a row whose first field starts with `#`. The file holds no double quote, so a
comment cannot open a quoted field.

**The rows.** Defaults are in bold.

| page | key | kind | values | low | medium | high |
|---|---|---|---|---|---|---|
| game | units | choice | **kmh** mph | | | |
| game | start_view | choice | **keep** behind driver top | | | |
| game | show_goal | switch | **on** off | | | |
| game | show_look | switch | **on** off | | | |
| game | show_keys | switch | **on** off | | | |
| game | language | language | **en** (the texts' columns) | | | |
| graphics | window | choice | **windowed** full_screen | | | |
| graphics | vsync | switch | **on** off | | | |
| graphics | max_fps | choice | **0** 30 60 120 (0: no cap) | | | |
| graphics | preset | preset | low medium **high** (custom) | | | |
| graphics | scale | choice | 50 60 70 80 90 **100** | 60 | 80 | 100 |
| graphics | antialiasing | choice | off fxaa msaa_2x **msaa_4x** msaa_8x | fxaa | msaa_2x | msaa_4x |
| graphics | shadows | choice | off low medium **high** | low | medium | high |
| graphics | draw_distance | choice | 300 1000 **3000** (metres) | 300 | 1000 | 3000 |
| graphics | ambient_occlusion | switch | **on** off | off | on | on |
| sound | master | volume | 0 … **100** | | | |
| sound | engine | volume | 0 … **100** | | | |
| sound | effects | volume | 0 … **100** | | | |
| sound | interface | volume | 0 … **100** | | | |
| sound | mute | switch | on **off** | | | |

The defaults of the five rows the presets set are the `high` column, so the game opens on High, which is today's
picture. The presets leave the window, vsync and the frame-rate cap alone: those are about the screen and the battery,
not about quality.

### 2.3 What each setting acts on, its default against today, and what the check reads

| setting | acts on | today, which is the default | the check reads |
|---|---|---|---|
| units | the cluster's numbers, dial and unit, and every `{kmh:N}` in the texts (2.8) | km/h: the literal at `instruments.gd:121` | `_instruments.shown()`, `texts.text(...)` |
| start_view | the view when a drive starts: keep, or 0, 1 or 2 by `VIEW_NAMES` (`main.gd:34`) | keep: `start_exercise` leaves `_view` alone, and `_build_cameras` sets view 0 (`main.gd:587`) | `_main._view` after `start_exercise` |
| show_goal | `_goal.visible` | shown: `main.gd:642` | the same |
| show_look | `_switches.visible` (where the driver looks, `main.gd:527`) | shown: `main.gd:646` | the same |
| show_keys | the help block, which becomes the field `_help` (`main.gd:651-660`) | shown | the same |
| language | `texts`, made again with that column | en | `texts.language`, the menu's texts |
| window | `get_window().mode`: `MODE_WINDOWED` or `MODE_FULLSCREEN` | windowed: `project.godot` has no window mode (`:13-16` holds the size only) | with a screen `DisplayServer.window_get_mode()` (`display_server.rs:1748`); without one, `asked` (2.5) |
| vsync | `DisplayServer.window_set_vsync_mode` (`display_server.rs:2083`) | enabled: no entry in `project.godot`, so the engine's default | with a screen `window_get_vsync_mode()` (`:2104`); without one, `asked` |
| max_fps | `Engine.max_fps` (`engine.rs:88, 97`) | 0: no entry | `Engine.max_fps` |
| scale | `get_viewport().scaling_3d_scale` (`viewport.rs:1128, 1137`) | 1.0: no entry | the same |
| antialiasing | the viewport's `msaa_3d` (`viewport.rs:182, 191`) and `screen_space_aa` (`:200, 209`) | `msaa_3d=2` (`project.godot:24`), which is `MSAA_4X` (`viewport.rs:1659-1661`); no screen-space AA | both |
| shadows | the sun's `shadow_enabled`, `directional_shadow_mode` (`directional_light_3d.rs:173, 182`) and `directional_shadow_max_distance`: low is orthogonal at 60 m, medium 2 splits at 100 m, high 4 splits at 150 m | on, 150 m (`main.gd:618-619`), and the engine's default mode | all three |
| draw_distance | `far` of the behind and driver cameras | 3000 (`main.gd:566`, `:572`) | `_cameras[0].far`, `_cameras[1].far` |
| ambient_occlusion | the environment's `ssao_enabled` | on (`main.gd:628`) | the same |
| master, engine, effects, interface | the volume of the buses Master, Engine, Effects and Interface (`audio_server.rs:124, 134`): `linear_to_db(v / 100)` above 0, and -80 dB at 0, since `linear_to_db(0)` is minus infinity | 100, which is 0 dB (the buses are new) | `AudioServer.get_bus_volume_db(...)` |
| mute | `AudioServer.set_bus_mute(0, ...)` (`audio_server.rs:204, 214`) | off | `is_bus_mute(0)` |

Two of these need a check the build makes:

- **The engine's default shadow mode.** The bindings list ORTHOGONAL, PARALLEL_2_SPLITS and PARALLEL_4_SPLITS
  (`directional_light_3d.rs:328-338`) but not which is the default. Part B reads it. If it is not 4 splits, "high"
  takes whatever the engine's default is, so the defaults keep today's picture, and the page says which mode it is.
- **Whether the draw distance matters in today's scenes.** From the training ground, the district's far end
  (`z = -600`, `data/worlds/district.toml:62-63`) is about 600 m north. So 300 m and 1000 m draw different things.

### 2.4 Dropped or left alone, with the reason

- **The directional shadow atlas size** (`project.godot:25`, 4096). It is set through
  `RenderingServer.directional_shadow_atlas_set_size` (`rendering_server.rs:1457`), which has no getter, so the check
  could not read it. It stays 4096. Shadow quality varies by mode and distance, which can be read.
- **The positional shadow atlas** (`viewport.rs:630`). The sun is the only light (`main.gd:614-620`). There is no omni
  or spot light, so it would act on nothing in today's scenes.
- **Soft-shadow quality** (`rendering_server.rs:1437, 1447`): no getter.
- **TAA, SMAA** (`viewport.rs:1903`) **and FSR or MetalFX scaling** (`set_scaling_3d_mode`, `viewport.rs:1110`): the
  list asks for anti-aliasing and a scale. FXAA and MSAA give the first. The default bilinear scaling gives the second,
  and it can be read.
- **The top view's far plane** (`main.gd:583`, 500 m). It looks down from 60 m (`main.gd:611`), so a draw distance does
  not concern it. The screenshot camera (`main.gd:887`) belongs to the picture run.
- **A restart note.** No setting needs a restart, so the "or says that it needs a restart" of acceptance 3 applies to
  none. The page says every setting takes effect at once.
- **Beyond the list: ambient occlusion.** It is a row the acceptance does not name, and I flag it for the reviewer.
  The task's reason is "The weakest phone the game is meant for needs a lower quality than a desktop" (task file, line
  60). SSAO is one of the two costliest effects in today's scenes. A low preset that left it on would not lower the
  cost much. It is a single boolean on the environment, which the check reads. If the reviewer wants it out, it is one
  row, its texts and three lines.

### 2.5 Putting values into the engine: `game/settings_engine.gd` (new) and `main.gd`

`settings_engine.gd` (`extends RefCounted`) holds the root viewport, the sun, the environment and, once they exist,
the cameras.

- `static func make_buses()` makes Engine, Effects and Interface, each sending to Master. It uses `add_bus`,
  `set_bus_name` and `set_bus_send` (`audio_server.rs:65, 84, 164`), and only when a bus is missing (`get_bus_index`
  gives -1, `:104`). A sound added later sets `bus = "Engine"` and obeys the page. The layout is made in code, so
  `project.godot` does not change.
- `apply(page, key, value)` puts one setting into the engine, as in 2.3.
- `apply_global(store)` covers what belongs to the whole engine: the window, vsync, the frame-rate cap, the viewport's
  scale and anti-aliasing, the volumes and mute.
- `apply_own(store)` covers main's own nodes: shadows, ambient occlusion and the draw distance.
- `asked := {"window": ..., "vsync": ...}` keeps what was last asked of the display server.
- `read() -> Dictionary` gives every value in the last column of 2.3, for the checks and for the screenshot run's
  print.

**Which store main uses, and what it applies at start** (in `_ready`, `main.gd:163-189`):

- **The store:**
  - A check may hand one in (`_main.settings = Settings.new(file)` before `add_child`). This is the pattern of
    `modes` and `vehicles_folder`, which "A check may put another in its place" / "point it at a folder of its own"
    (`main.gd:106-109`).
  - Otherwise, when main is the root's child and there is no `--screenshots=`, main opens `Settings.new(Settings.FILE)`:
    that is the game itself.
  - Otherwise main makes a store in memory with the defaults. That covers every check that makes main its own child
    (`tests/menu.gd:72-73`, `tests/drawing.gd:33-34`) and the screenshot run.
- **What is applied at start:**
  - `apply_own` runs from any store. Main builds those nodes with the defaults' values (`main.gd:566`, `:572`,
    `:618-619`, `:628`), so a store holding the defaults changes nothing there.
  - `apply_global` runs only from a store with a file or one a check handed in. A memory store that main made itself
    applies nothing global, so a check that set the engine before making main keeps what it set:
    - `tests/drawing.gd:27` sets `Engine.max_fps = 30` before main (`:33-34`);
    - `tests/traffic.gd:114` does the same before `:117-118`;
    - `tests/traffic_frames.gd:48-49` turns vsync off and the cap off before `:52-53`.
  - The screenshot run's pictures therefore never depend on what a person has set.
  - The buses are made at start whatever the store, since making them changes no sound.
  - Every later change applies at once, global or not: the player made it.

### 2.6 The screens: `game/settings_menu.gd` (new) and row kinds in `game/menu.gd`

**`menu.gd`: rows with a value, in the one look.** Every row stays a Button, so the theme's focus look holds
(`menu.gd:60`). The page's warning that a slider "keeps the engine's focus line until the menu's theme names its type
too" (`README.md:67-69`) does not arise, because no row is a slider.

- **A row may carry `"value"` (short text) and `"level"` (0 to 1).**
  - The button then holds, at its right, a label reading `< value >`. With a level, it also holds a 160-pixel
    ProgressBar before the label. Neither takes the mouse or the focus.
  - The label takes the button's `font_focus_color` while the button has the focus, and `font_color` otherwise. On the
    blue its contrast is the title's, 4.60:1 (`README.md:101-103`).
- **`signal stepped(id: String, step: int)`.** Left or Right on a value row steps it. These are the engine's `ui_left`
  and `ui_right`, which include the D-pad's left and right.
  - It is taken from a key or a gamepad button only, so a resting stick does not step.
  - It is accepted in the button's `gui_input`, so it neither moves the focus nor goes on.
  - The neighbours already keep Left and Right on the row (`menu.gd:127-132`).
  - Enter, Space, A or a click still emit `chosen` (`menu.gd:115`).
- **`set_row(id, value, level := -1.0)`** updates a row in place, so the focus and the scroll stay. `row_value(id)` and
  `row_level(id)` are for the checks.
- **`open(..., keys := "")`.** A screen may carry its own line of keys. Without one, it gets the line `set_keys_line`
  gave (`menu.gd:156-157`, which also keeps it as the default).
- **The D-pad in a drive.** The D-pad's left and right are the hazard lights and the wipers (`main.gd:71`). On a value
  row the row's `gui_input` takes them. On any other row the menu marks them handled (`menu.gd:202-208`). Part C proves
  that neither reaches the drive.

**`settings_menu.gd`.** It is a RefCounted that knows the store, the texts and the menu, and nothing of the simulation.

- **The screens:**
  - `settings` lists the description's pages in order, each with its title and a detail saying what it holds, then
    Back.
  - `settings.<page>` shows the page's rows, then Defaults and Back.
  - Every screen name starts with `settings`, which is how main hands a screen's input to this file.
- **On a page:**
  - Left and Right step the value and stop at the ends. Enter, A or a click take the next value, wrapping after the
    last.
  - The preset row shows `custom` when no preset matches. From custom, Right and Enter give low, and Left gives high.
  - Defaults calls `reset_page`. Back or Escape returns to the list with the focus on that page.
  - On the list, Back or Escape emits `closed`. Main reopens the screen it came from with the focus on Settings.
- **A row's detail** is the setting's what-text. After every change, each row of the page is updated with `set_row`,
  which covers presets and Defaults.
- **The language row** is left out while `texts.languages()` holds fewer than two languages.
- **A screen's note** is the store's message when there is one, and on the sound page the note that the game has no
  sound yet.
- **Adding to it later.** A page is built from the description's rows, so a setting of a known kind added to
  `settings.csv` appears with no code change. A later page whose rows are of its own kind (T-2231's) adds its own
  screen function and one branch where the list opens a page.
- **The line of keys** is `settings.keys`, with "D‑pad" written with U+2011 as the texts' test asks
  (`texts.rs:156-163`).

### 2.7 `main.gd`, change by change

- **Preloads** (`:12-16`): Settings, SettingsEngine and SettingsMenu.
- **New fields:**
  - `settings`, with the doc line "A check may hand in a store of its own before main enters the tree";
  - `_settings_engine`, `_settings_menu` and `_paused`;
  - `_sun`, `_environment` and `_help`, which are locals today (`:615`, `:621`, `:651`).
- **`_ready`** (`:163-189`): choose the store first (2.5). Make `texts` again with the stored language when it is not
  `en` (`texts` is built at `:105`). After `_build_hud` (`:169`), make the buses and apply as 2.5 says.
- **`start_exercise`** (`:196-255`): clear `_paused`, since a new simulation runs. After `_close_fault_list()` (`:251`),
  set the start view: keep, behind, driver or top.
- **`_build_cameras`** (`:563-588`): apply the draw distance to the behind and driver cameras. Replace
  `_set_view(0)` (`:587`) with the start view, where keep gives 0 as today.
- **The finish under the pause menu** (`:360`) and the pause kept while the list closes (`:448`) test `_paused` instead
  of `_menu.screen == "pause"`. With a settings screen open over the pause menu, `screen` is a settings screen.
- **`_build_hud`** (`:637-682`) anchors three things so that full screen keeps the layout. At 1280 by 720 each stays
  where it is today:
  - the cluster is anchored bottom-right with offsets -582, -202, -14, -12, instead of
    `Vector2(1280, 720) - Instruments.PANEL - Vector2(14, 12)` (`:649`, with `PANEL` 568 by 190 at
    `instruments.gd:9`);
  - the help's right edge moves to anchor 1 with offset -606, instead of `_instruments.position.x - 24.0` (`:658`):
    698 − 24 = 674 = 1280 − 606;
  - STOP is anchored at the middle with offsets -120 and -100, instead of `Vector2(520, 260)` (`:661`):
    520 = 640 − 120 and 260 = 360 − 100.
  - The fault list stands at the top left (`fault_list.gd:18`) and the menu in the middle (`menu.gd:42-47`). Neither
    changes.
  - `_settings_menu` is made after `_menu` (`:677-682`).
- **The rows.**
  - `_open_main_menu` (`:686-688`): start, settings, quit. Its note is the store's message, when there is one.
  - `_open_pause(focus := "resume")` (`:728-732`): resume, restart, settings, main. It sets `_paused`.
  - `_on_menu_chosen` (`:739-773`): a `settings` screen goes to `_settings_menu`. The row `settings` on main or pause
    opens the list. On main, `_last_focus` already records the choice (`:741-742`).
  - `_on_menu_back` (`:777-784`): settings screens go to `_settings_menu`.
  - `_on_settings_closed`: `_open_pause("settings")` when `_paused`, else `_open_main_menu()`.
  - `_resume` (`:789-795`) and the restart branch (`:766-771`) clear `_paused`.
- **`_on_setting_changed(page, key)`:**
  - the game page goes to `_apply_game_page`, for the units, the helps and the language;
  - the graphics and sound pages go to `_settings_engine.apply`.
- **The screenshot run** (`:849-933`):
  - After `menu-vehicles.png` (`:857-858`), it opens Settings and each page, saving `menu-settings.png`,
    `menu-settings-game.png`, `menu-settings-graphics.png` and `menu-settings-sound.png`.
  - `menu-main.png` and `menu-pause.png` (`:854`, `:872`) show the Settings row with no further change.
  - With a window, it asks for vsync off and then on through `_settings_engine` and prints what the display server
    holds each time.

### 2.8 The chosen unit on the cluster and in the texts; the language

**`instruments.gd`:**

- `var unit := "kmh"` and `var unit_name := "km/h"`, set by main from the store and the texts.
- **The dial.** The shown speed and limit are `Settings.speed(...)` of `speed_kmh` and `limit_kmh`.
  - The dial runs to 200 km/h (`DIAL_MAX_KMH`, `:12`) or to 120 mph, which is about 193 km/h.
  - Ticks fall every 10 of the unit and numbers every 20 (`:103-110`).
  - The limit's mark and sign show the shown limit (`:111-118`, `:134`).
- **The amber number** compares the shown whole numbers, so it agrees with what the player reads. In km/h this is
  exactly today's `roundi(speed_kmh) > roundi(limit_kmh)` (`:119`).
- **The unit label** is `unit_name`, not the literal "km/h" (`:121`).
- **`speed_kmh` and `limit_kmh` stay in km/h.** The instruments' check compares `cluster.speed_kmh` with
  `sim.speed_kmh()` (`tests/instruments.gd:58-61`).
- **`shown() -> Dictionary`** gives `{speed, limit, unit_name, dial_max}` for the checks.
- The captions "limit", "selector" and the lamp names (`:135`, `:149`, `:21-22`) stay literals. They are not speeds and
  not this task's.

**`texts.gd`:**

- `_init(language := "en", path := FILE)`, with the fields `file`, `language` and `units := "kmh"`.
- `languages()` gives the header's columns after `key`. Today's per-cell fallback to English stays (`:18-19`, `:24`).
- `{kmh:N}` in a text is written "N km/h", or N turned into mph and rounded to the nearest whole number, with the
  unit's name from `settings.game.units.<unit>`.
- Texts are formatted once, when they are read and when `set_units` is called, not on every lookup. `_task.text` asks
  for a text every frame (`main.gd:336-337`).

**`texts.csv`:** `:13` (the emergency stop's goal) and `:66` (`fault.slow_reaction.why`) write `{kmh:40}` instead of
"40 km/h". In mph they read 25. The fault list and the goal show texts only through `texts.text`
(`main.gd:254`, `:357`, `:434`).

**The language.** When it changes, main makes `texts = Texts.new(language, texts.file)` again. It then refreshes:

- the line of keys (`main.gd:681`);
- the goal (`:254`);
- the cluster's unit name;
- the open settings screen, which is reopened on the same row.

`_task` and `_instruction` are made again every frame (`:336-337`, `:814-815`).

### 2.9 The texts (in `data/text/texts.csv`, under stable keys)

- `menu.settings`: the row on main and pause, and the list's heading.
- `settings.keys`.
- `settings.defaults` and `.what`.
- `settings.<page>` and `.what`, for game, graphics and sound.
- `settings.sound.note`.
- `settings.switch.on` and `settings.switch.off`.
- `settings.volume.value`, which holds `{value}`.
- `settings.message.damaged`, `.newer` and `.unsaved` (the last holds `{error}`).
- `language.name`: "English" in `en`.
- For each row: `settings.<page>.<key>` and `.what`.
- For each value of a choice: `settings.<page>.<key>.<value>`.
- For the preset: one text per preset, and `.custom`.

That is about 92 new rows. No text claims passing an exam (`texts.rs:20`, `:119-125`).

### 2.10 Room for the later tasks (none of them is built)

- **T-2231, the controls page.** A `controls` page in `settings.csv`, its rows of a kind the store keeps as given (a
  list of events per action). It gets its own screen: one function and one branch in `settings_menu.gd`. The file
  takes the new page with no new version.
- **T-2155, help under the pointer.** Every setting has stable keys a text can hang on: `settings.<page>.<key>` and
  `.what`.
- **T-2153, the controllers' design.** New pages and nested values are arrays and dictionaries in the JSON file, with
  no new version.
- **T-2158, the weather.** It is never a setting. The description has no place for it.
- **The vehicles' design.** The unit of speed is `settings.value("game", "units")`, the one setting the cluster reads,
  and `Settings.speed()` converts.
- **T-2102, how many vehicles are drawn.** A row on the graphics page, and the code that acts on it, reading `value()`
  and listening to `changed`. The store does not change.

### 2.11 Performance, authorization and privacy, boundaries

- **Performance.**
  - At start: one file under 2 KB and a description of about 30 lines.
  - Per change: one write under 2 KB and a few property sets. A held arrow key repeats about 30 times a second for a
    moment.
  - Per frame: nothing. The helps' visibility changes only when a value changes, and the texts are formatted when the
    unit changes (2.8).
  - What a setting costs the GPU (scale, MSAA, shadows, SSAO) is unmeasured. A measurement on the floor phone belongs
    to the device stage, not here. The page will say so.
- **Authorization and privacy.**
  - The file holds preferences only: no name, no account, no path to anything else. It stays on the device and nothing
    sends it anywhere.
  - Anyone who can write it is the player or already has the player's rights.
  - JSON gives only data. No value is ever run, loaded or used as a path. The language is only a column's name, looked
    up in the texts.
- **Boundaries.**
  - Nothing reaches sim-core, sim-server, the protocol or the bridge. The settings are the game's alone.
  - A setting never reaches what the simulation computes or who is on the road (rule 7, `system-model.md:129-136`):
    part F proves it.
  - The store knows no node. `settings_engine.gd` knows the engine, not the store's file. `settings_menu.gd` knows the
    menu and the store, not the simulation. `main.gd` puts them together, as it does for the menu (`README.md:155`).
  - A replacement store (a platform's own preferences, say) must give `value`, `set_value`, `set_values`,
    `reset_page`, `preset`, the `changed` signal and `message`.

## 3. Tests, failing first

### 3.1 `crates/sim-core/tests/texts.rs`

- **`MENU_KEYS`** (`:22-40`) gains `"menu.settings"`, becoming `[&str; 18]`.
- **New test `the_settings_and_their_texts`.** It reads `data/settings/settings.csv` with `std::fs::read_to_string`
  when it runs, not with `include_str!`. So while the file is missing it fails with a message rather than a compile
  error that would stop the file's other tests. It checks:
  1. **The header.** The first comment gives `Source:`, `Licence:`, `Date:` (written YYYY-MM-DD) and `Grade:` or
     `Grades:`, which are rule 8's labels (`system-model.md:140-141`). The file holds no double quote.
  2. **The shape.**
     - The columns are found by name, and every row is as long as the header.
     - The pages are game, graphics and sound, in that order, and no key appears twice in a page.
  3. **The kinds.**
     - Every kind is known.
     - A choice's default and every preset value are among its values. A switch reads on or off.
     - A volume's default is a multiple of 10 from 0 to 100.
     - There is at most one preset row per page. Its values are low, medium and high, and the three presets differ.
     - The language row's default is `en`.
  4. **The texts.** Every text of 2.9 exists: per page, per row, per value of each choice and preset, and the shared
     ones. `settings.volume.value` holds `{value}` and `settings.message.unsaved` holds `{error}`.
  5. **The speeds.** No text but `settings.game.units.kmh` and `.mph` writes `km/h`, or `mph` as a whole word. Every
     `{kmh:` is followed by a number and `}`.
- **Red first.** Before the file and the texts exist, the new test fails on the missing file and
  `the_menu_and_the_modes_have_their_texts` fails on `menu.settings`. Both runs go into the work log.
- The existing test still holds the texts file to the header `["key", "en"]` and two fields a row (`:68`, `:71`).
  Part J's second language is the check's own copy, so this does not change.

### 3.2 `game/tests/settings.gd` and `settings.tscn` (new)

**The run** works as the menu check does:

- `LocalHome.inside()` (`tests/menu.gd:57-58`);
- `--run-dir`, with its folder `files/` made by the check and refused when it already exists (`:60-71`);
- waits on frames only (`_until`, `_ticks`, `:1078-1092`), never a sleep;
- real key and gamepad events (`_key`, `_pad`, `:1044-1058`).

`-- --from=<part>` starts at a later part, as `rewind_finish` has `--case=` (`README.md:133`). It is for working part
by part, and the full run is the evidence. `--restart` is part G's child mode. It prints `SETTINGS OK` with a report,
or `SETTINGS FAIL` with the step and the state and exits 1.

The check hands main a store on `<run>/files/settings.json`.

- **A. Place and setup.**
  - `Settings.FILE == "user://settings.json"`, and its full path lies in `local/`.
  - The store handed in is the one main uses.
  - The buses Engine, Effects and Interface exist and send to Master.
  - The main menu reads Start, Settings, Quit.
- **B. The defaults are today's state.**
  - The engine-wide values read before main was made equal those read after: `Engine.max_fps`, the root viewport's
    scale, `msaa_3d` and `screen_space_aa`, and, with a screen, the window mode and vsync.
  - Without a screen, `asked` holds windowed and enabled.
  - Main's own nodes hold the defaults' values: the sun's shadow on, the engine's default mode (asserted to be 4 splits,
    see 2.3) and 150 m; SSAO on; far 3000 and 3000.
  - The buses are at 0 dB and Master is not muted.
  - No file has been written yet.
- **C. From the main menu, with real keys** (the drive behind the menu runs):
  - **The screens.** Settings opens the list: game, graphics, sound, back. Each page shows its rows in the
    description's order, with the language row left out while there is one language. Each value's text is shown.
  - **Every value.** Each setting is stepped through every value with Right, and back to the start with Left. After
    each change, part C reads the engine's value (2.3) and the file's value, read fresh from disk.
  - **The presets.** Each preset sets its five values and the preset row names it. A change to one of those rows then
    shows custom. Enter wraps after the last value.
  - **The game page's effects:**
    - mph: the cluster's `shown()` gives the unit "mph" and a dial of 120. `texts.text("exercise.emergency_stop.goal")`
      holds "25 mph", and `fault.slow_reaction.why` too. Back in km/h, both read "40 km/h".
    - start view: driver, top, behind and keep, each followed by `_main.start_exercise("free")` and its `_view`.
    - helps: off hides each label, on shows it again.
  - **The D-pad.** Its right on a value row steps the value. Its left on Back does nothing. Over the next 30 frames the
    drive's wipers stay "off" and its hazard lights false.
- **D. A drive recorded under one set of settings** (S1).
  - Through the store: the low preset, a cap of 30, scale 50, mph, start view driver, every help off, master 30,
    engine 0, mute on, full screen and vsync off asked for.
  - `start_exercise("district")`, which has traffic (`tests/menu.gd:170`), then `drive_off()`, then the autopilot
    drives for about 600 ticks.
  - Escape opens the pause menu, and the drive stands (`_stands`, `tests/menu.gd:865-869`). The replay is saved into
    the run's folder.
  - It reads state A: the tick, position and rotation; every fault's kind, tick, tier and position
    (`godot-bridge/src/lib.rs:521-554`); `finished_at` (`:568-574`); and `vehicles_near` sorted by identity
    (`:825-878`).
  - It requires at least one fault and at least one vehicle near, so the comparison is not empty. The build sets the
    throttle and length for a drive with no contact, and prints them.
- **E. Every setting changed, through the pause menu, with real keys** (S2).
  - Settings opens from the pause menu. Every setting is moved to a value that differs from S1: the high preset, no
    cap, km/h, keep, the helps on, master 100, engine 70, effects 50, interface 20, mute off, windowed, vsync on.
  - After each change, part E reads the engine's value.
  - The drive stands throughout: the tick does not change.
  - Back returns to the pause menu with the focus on Settings.
- **F. The replay under S2.**
  - Enter on Resume, then the autopilot holds the brake. The replay plays and holds at its end
    (`tick() == replay_end()`, then `_stands`). Playback holds at the end (`docs/driving-simulator/sim-core/README.md:51`).
  - It reads state B, which must equal A in everything.
  - A's tick is the replay's end: the replay ends "after the last recorded input" (`crates/sim-core/src/replay.rs:130-133`),
    which equals the live tick when it was recorded (the debug check at `:372-377`).
  - Equal bytes are what sim-core promises for the same inputs (`sim-core/README.md:41`).
- **G. Starting the game again.** A child process:
  `OS.execute(OS.get_executable_path(), ["--headless", "--path", <res folder>, "--log-file", <run>/restart.log,
  "res://tests/settings.tscn", "--quit-after", "2000", "--", "--run-dir=" + <run>, "--restart"], output, true)`.
  - The child inherits HOME, which `run.sh` set (`run.sh:33`). It hands a new main a store on the same file and lets it
    apply.
  - It reads the store's values, `_settings_engine.read()`, `_instruments.shown()`, the helps' visibility and the
    start view after `start_exercise("free")`. It prints `SETTINGS RESTART <json>` and quits 0.
  - The parent wants exit code 0, and values and engine values equal to S2 and to what S2 asks of the engine.
  - A new process means a new engine, so nothing could have survived in memory.
- **H. Defaults on each page, through the screen.** Each page's values return to their defaults. The page's keys
  leave the file. The engine returns to B's values.
- **I. The store's edges,** on files in the run's folder:
  - **Unknown and nested values.** An unknown key in a page, an unknown page and nested values (an array in a
    dictionary) survive a change and `reset_page`, and read back equal.
  - **Damaged files.** Not JSON, a list at the top, a missing version, the version as text, or version 0. Each time
    `settings.damaged.json` holds the old bytes, a fresh file holds version 1, the message is set and the values are
    the defaults.
  - **A newer version (2).** The bytes are untouched after a change, the value lives in memory and the message says so.
  - **A missing file.** No file exists until the first change.
  - **Values a kind refuses.** Units "furlongs", master 55 and master "loud" each give the default, and the value stays
    in the file.
  - **A failed write.** A folder stands where the file should be. The message is "unsaved" and the value lives in
    memory.
  - **A setting added later.** A copy of the description with one more row (`game,show_compass,switch,off,,,,`) shows
    in `rows`, in `value` and `set_value`, and on the game page's screen, with no change to the store. This is
    acceptance 2's "A later task adds its own setting without a change to the store".
- **J. The language.**
  - A copy of `texts.csv` with a column `de`: `language.name` "Deutsch", `menu.settings` "Einstellungen", other cells
    empty, which fall back to English per cell (`texts.gd:24`).
  - `_main.texts = Texts.new("en", copy)`, as part G of the menu check swaps in `modes` (`tests/menu.gd:620-621`).
  - The game page shows the language row with English and Deutsch. Right switches it: the heading reads
    "Einstellungen" and the file holds "de". A store opened again gives "de". Then back to English.
- **K. The HUD follows the window,** at its size as it is (64 by 64 without a screen, `tests/menu.gd:1035-1040`):
  - the cluster's bottom-right corner is 14 and 12 pixels in from the window's;
  - the help ends 606 pixels from the right;
  - STOP's top left is 120 and 100 pixels left of and above the middle;
  - at 1280 by 720 those are today's places (2.7), which the pictures show.
- **M. The player's own file** (`user://settings.json`, with `.damaged.json` and `.new`) has the same bytes after the
  run as before, or is still absent. The check never touches it.

`--quit-after 20000` is a backstop for a stall the parts do not catch. Without a screen the main loop runs at about the
low-processor rate, and slower under part D's cap of 30, so 20,000 frames is minutes. Each wait has its own frame
limit.

### 3.3 `game/tests/menu.gd` learns the Settings rows (it must stay MENU OK)

- **B** (`:129-131`): the rows start, settings, quit. Down goes to settings, Down to quit, a third Down stays, Up to
  settings, Up to start (`:135-143` today walks the two-row list).
- **A new step after B.** Settings from the main menu: the list, each page, every screen through `_see()`, which checks
  texts, fit, the one look and the line of keys. Escape from a page returns to the list on that page. Back returns to
  main on Settings.
- **D** (`:255-256`): the pause rows resume, restart, settings, main. Settings from the pause menu:
  - the drive stands, and the game's keys and buttons, the D-pad's left and right among them, do nothing;
  - Escape on the list returns to the pause menu on Settings;
  - a finish that comes while the settings are open waits. This reuses `_finish_under_the_pause_menu`
    (`:753-794`), then Down, Down, Enter for Settings, 30 frames with the list closed, Escape, then Resume, which shows
    it.
  - Restart stays the second row, so `:310-311`, `:344-345` and `:372-373` do not change.
- **`_to_main_menu`** (`:798-809`): it moves to `main` by the rows' order, as `_choose_row` does (`:828-838`), instead
  of Down, Down (`:804-805`).
- **G** (`:681-683`): the D-pad moves down to `main` by the rows' order: three presses now.
- **H** (`:697-699`): Down to Quit by the rows' order: two presses now.
- **`_see()`** (`:892-893`) also refuses texts that begin `settings.` and `language.`.
- **`_chosen_row_shows`** (`:911-943`): a row's value label takes `font_focus_color` while it has the focus and
  `font_color` otherwise, so its 4.5:1 is the title's.
- **The header** (`:1-26`) names the new rows. Its `--quit-after` rises from 7000 only if the run needs it, together
  with `README.md:151`.

### 3.4 Other checks, after the build (without a screen, through `run.sh`)

- **Godot checks:** smoke, drawing, paths, exercise, stop_sign, exercise_change, rewind_finish, instruments, district,
  street_drawing, menu and settings. traffic too, if it finishes within nine minutes (`tests/traffic.gd:23` gives
  `--quit-after 40000`).
- **Owed, needing a screen.** `traffic_frames` and `traffic_pictures` refuse to run without one
  (`tests/traffic_frames.gd:43`, `tests/traffic_pictures.gd:27`), and starting a screen is not mine to do. Both make
  main their own child, so main applies nothing global to them (2.5).
- **Rust:** `nix develop .. --command cargo test --manifest-path Cargo.toml -p sim-core --test texts`, run from
  `driving-simulator/`, then the workspace (`README.md:60`) if it finishes within nine minutes.

### 3.5 The recorded drives, before the first edit and after the last

Once `HOLD-BUILD` is gone, and before the first edit, from the repository's root inside its shell (the commands of
`project/reviews/T-2151/baseline/README.md:23-26` and `added-T-2202/README.md:16-17`):

```
cargo build --manifest-path driving-simulator/Cargo.toml -p sim-server -p district-gen
cargo run --manifest-path driving-simulator/Cargo.toml -q -p district-gen -- driving-simulator/data/worlds/district.toml driving-simulator/local/worlds/district.network
python3 project/reviews/T-2151/baseline/baseline.py capture <scratch>/drives-before
python3 -B project/reviews/T-2151/baseline/added-T-2202/added.py compare <scratch>/drives-before
```

After the last edit:

- capture into `<scratch>/drives-after` and compare the same way;
- `diff -r <scratch>/drives-before <scratch>/drives-after`.

All 31 drives must give the same path and the same faults. Even the final state hash must match, because no file the
build id hashes changes: it hashes the crates' `src/`, their manifests, `Cargo.toml`, `Cargo.lock` and `build.rs`
(`crates/sim-core/build.rs:26-27`, `:38`, `:46-54`), and this task touches only `crates/sim-core/tests/texts.rs`.
If T-2202 leaves another command, its README is read again first.

### 3.6 Pictures

One run of the guarded `shots.sh`, within the limit of three a turn:

- `menu-main.png` and `menu-pause.png` with their Settings row;
- the new `menu-settings.png`, `menu-settings-game.png`, `menu-settings-graphics.png` and `menu-settings-sound.png`;
- the printed vsync read back with a window.

I look at each one for rows, values, bars, the one look on the focused row, nothing clipped, and the cluster, help and
STOP where they were. Full screen is owed to a person's look: `./run.sh`, Settings, Graphics, Window, Full screen. The
cluster and help should then stand at the bottom corners, STOP and the menu in the middle. A window is not mine to
open.

## 4. Build order

1. Wait until `HOLD-BUILD` is gone. Read again what section 9 names. Capture the drives (3.5).
2. Write the failing tests:
   - the texts' test (3.1);
   - `tests/settings.gd` and `.tscn` (fails at A, since there is no `settings.gd`);
   - the menu check's new expectations (fails at B on the rows).
   Log each red run with its command and the line it failed on.
3. `data/settings/settings.csv` and the new rows of `data/text/texts.csv`. The texts' test turns green.
4. `game/settings.gd`. Parts A and I.
5. `game/settings_engine.gd`, and main's choice of store, applying and anchors. Parts B and K.
6. `menu.gd` row kinds, `game/settings_menu.gd`, and main's rows, `_paused` and delegation. Parts C, E and H, and the
   menu check.
7. `instruments.gd` and `texts.gd`: units and language. Part C's game page and part J.
8. Parts D, F, G and M.
9. The screenshot run's new pictures, then the documentation (section 5), `track docs touch`, and `links.code` and
   `links.tests` through the tracker's own command, its form read in `docs/tooling/reference` first.
10. Every check in 3.4, the drives after (3.5), the pictures (3.6), `track check --no-git` and the docs lint. Then the
    handoff.

## 5. Documentation

**`docs/driving-simulator/sim-game/README.md`:**

- **In short** (`:22-25`): "a main menu with Start, Settings and Quit", and one sentence that the settings are kept
  between runs.
- **Rule 1** (`:34`): "Start, Settings and Quit". Its marker stays T-2149.
- **New rules** under "### The settings", each marked `<!-- T-2150 -->`:
  - Settings opens from the main menu and the pause menu. Back returns where it came from, and the drive stays paused
    under the pause menu.
  - Left and Right change the focused value, Enter, A or a click take the next one, and every change takes effect at
    once.
  - Every change is written at once to `user://settings.json` and read at the next start.
  - A damaged file is kept as `settings.damaged.json` and replaced by the defaults, and the main menu says so. A file
    from a newer version is left as it is, and the session's changes are not saved.
  - Each page has Defaults.
  - The game page: units, start view, helps, and a language once the texts have two.
  - The graphics page, as listed.
  - The sound page moves the audio buses, and the game has no sound yet.
  - No setting changes what the simulation computes or who is on the road.
- **Limits:**
  - full screen and vsync are not read back without a screen, and full screen awaits a person's look;
  - the HUD's fonts keep their pixel sizes in full screen;
  - in mph, a 50 km/h limit reads 31;
  - the file's spacing is not kept;
  - the GPU cost of each setting is unmeasured;
  - the sound page acts on buses no sound uses yet.
- **What exists and Where:** the four new files, the description, the new check.
- **How it works:** a short "### The settings" paragraph (store, description, screens, applying, the replay proof),
  linking to the new page.
- **The screens** (`:88-92`): pause holds Resume, Restart, Settings and Main menu.
- **Known gaps:** remove `:162`, the T-2150 gap. No new gap unless the planning session wants one for decision G or for
  the full-screen look (section 8).
- **Budget.** The page is 14,181 characters with its generated block (`wc -c`). The budget is 20,000 without the
  generated blocks (`docs/tooling/documentation-rules.md:51`). The settings' table therefore goes to its own page.

**`docs/driving-simulator/sim-game/settings.md`** (new), made with
`project-tracker/track docs new docs/driving-simulator/sim-game/settings.md "<title>" --type reference`
(`documentation-rules.md:36`). It holds:

- every setting: page, values, default, what it does, what in the engine it moves, at once or not;
- the presets;
- the file: where it is, its shape, the version, unknown keys, damaged and newer files, the write;
- how a setting is added: one row, its texts, and the code that reads `value()` and listens to `changed`;
- what later pages add with no new version;
- what the check proves and what remains owed.

**`README.md`** (the game's README):

- `:74-75`: the game's data under `local/godot-home/` includes the player's settings.
- `:86-89`: the main menu holds Settings, and the pause menu Resume, Restart, Settings and Main menu, with one sentence
  on what the settings hold.
- The checks' list: the settings check's line after the menu's (`:148-151`):

```
mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/settings.XXXXXX")" && ./run.sh --headless --log-file "$run/settings.log" res://tests/settings.tscn --quit-after 20000 -- --run-dir="$run"
```

- The screenshot line's comment (`:152-155`) names the settings pages.

**`docs/architecture.md`** (`:61-62`): "**The menu** (Start, a mode, a vehicle, the settings; Escape pauses a drive)
chooses files and the player's settings, never what the simulation computes". It points to the game's page as today.

Then: `track docs touch T-2150 tech docs/driving-simulator/sim-game/README.md`, and the same for `settings.md`. Then
the docs lint (`node --import tsx scripts/docs-lint.ts` in `project-tracker`).

## 6. Files

**Created:**

- `data/settings/settings.csv`
- `game/settings.gd`, `game/settings_engine.gd`, `game/settings_menu.gd`, and their `.uid` files from Godot's import
  (`run.sh:28-31` imports when a script is newer)
- `game/tests/settings.gd`, `game/tests/settings.tscn`, and the `.uid` file
- `docs/driving-simulator/sim-game/settings.md`

**Changed:**

- `game/main.gd`, `game/menu.gd`, `game/instruments.gd`, `game/texts.gd`
- `game/tests/menu.gd`
- `data/text/texts.csv`
- `crates/sim-core/tests/texts.rs`
- `docs/driving-simulator/sim-game/README.md`, `README.md`, `docs/architecture.md`
- the task's registry records through the tracker

**Not changed:**

- `game/project.godot`: the buses are made in code, `ui_left` and `ui_right` are the engine's, and no default changes;
- every recorded drive;
- sim-core's sources, sim-server, sim-protocol and godot-bridge.

## 7. Left out, and why

- The atlas size, the positional atlas, soft-shadow quality, TAA, SMAA, FSR and MetalFX: see 2.4.
- A tick-counter switch. The "tick N" line (`main.gd:326`) is not a help the task names. The route's directions are
  needed to drive a route, so they are not a help to hide.
- Units of distance (the route's "(N m)", `main.gd:815`): not asked. The task names the units of speed.
- Restart machinery: no setting needs a restart.
- The weather: T-2158 says it is never a setting.
- Which settings a scored drive locks: decision G, the owner's (`development-plan.md:156`). No setting here can change
  a result.
- First sounds: D-0170. The sound page says the game has none yet.
- The controls page (T-2231) and help under the pointer (T-2155): their own tasks. Section 2.10 leaves room for both.
- A UI scale for large screens: not asked. It is in Limits.
- Sharing the menu check's look helpers with the new check. The settings screens' look and fit are checked inside the
  menu check (3.3), so nothing is duplicated, and the approved check changes only where it learns the new rows.

## 8. Asks of the planning session, and open questions

1. **System model rule 7** (`docs/driving-simulator/system-model.md:132-134`) says "no client setting exists today".
   That is false after this task. The page is not mine. Please amend its "Kept by" to name `game/tests/settings.gd`
   part F, or grant me the sentence.
2. **`data/text/README.md`** is not named in the brief. Its list of keys (`:5-15`) would lack `settings.`,
   `language.name` and the `{kmh:N}` placeholder. Please grant two sentences, or say it stays as it is.
3. **The size.** About 1,900 lines with tests and documentation, of which the new check is about 700 and the texts
   about 100. That is the top of m, or l. The registry says m.
4. **Ambient occlusion** (2.4): keep it or drop it.
5. **Owed to a screen:** full screen seen by a person, and the `traffic_frames` and `traffic_pictures` checks.
6. **Whether the game's page should list known gaps** for decision G and for the full-screen look, and under which task
   marker.

## 9. To read again before the first edit

`game/menu.gd`, `game/main.gd`, `game/tests/menu.gd`, `game/instruments.gd`, `game/texts.gd`, `game/project.godot`,
`data/text/texts.csv`, `crates/sim-core/tests/texts.rs`, the game's page, and `README.md`'s checks. Also whatever
T-2202's build changed under `driving-simulator/` (`git status` and `git diff`), since any of these may have moved, and
the baseline's READMEs for their commands. Every line number above is re-read before it is edited.

## 10. Risks

- **Without a screen the display server holds no window mode or vsync.** Handled: `asked` without a screen, the read-back
  in the picture run with one, and full screen owed to a person.
- **Part G starts a Godot process from inside a check.**
  - It is headless, its log goes in the run's folder, and it inherits HOME.
  - If the environment refuses it, part G fails loudly. The handoff then says so, and the fallback is a new main in the
    same process reading the file anew. That is weaker, since it shares the engine.
- **The replay comparison** relies on equal states from equal inputs (`sim-core/README.md:41`). A difference would be a
  real finding, not noise.
- **Frame budgets.** The menu check's 7000 frames may need more for the settings screens. If so, the README line rises
  with it.
- **T-2202** may change `texts.rs`, `texts.csv` or the game before this build starts. Section 9 covers it.
