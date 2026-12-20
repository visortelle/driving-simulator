# T-2150, plan 3: settings for the game, the graphics and the sound

Builder: opus. Stage: plan, round 3, 2026-12-08. This stage changed nothing in the repository. Its registry writes are
three work-log lines: "Still needed as written" (00:58Z, round 1), "plan review round 1: revise; plan 2 written"
(01:57Z) and "plan review round 2: revise; plan 3 written" (this round).

Paths below are under `driving-simulator/` unless they start with `docs/`, `project/` or `crates/` (the last ones also
under `driving-simulator/`). Every `file:line` comes from a read made in this session. `game/main.gd` was read whole
after T-2100's change landed at 01:01Z (972 lines). This round its anchors were found again at the same lines (164,
334, 375, 463, 864, 948), so every `main.gd` number below still holds. Scratch files are named by their file name only:
the brief (`brief.md`), the run's rules (`RULES-SIM.md`), the hold (`HOLD-BUILD`) and the reviewer's answers
(`plan-1.answer.json`, `plan-2.answer.json`). The last section, "Changes since round 2", answers round 2 point by
point.

## 0. Is it still worth doing?

Yes, as written.

- The game has no setting of any kind. These are fixed in the code and in `game/project.godot`:
  - the window's size (`game/project.godot:15-16`), MSAA (`:24`) and the shadow atlas (`:25`). The file has no window
    mode, stretch mode, vsync or frame-rate entry (`:10-25`);
  - the sun's shadows (`game/main.gd:633-634`) and ambient occlusion (`:643`);
  - the cameras' far planes (`:581`, `:587`, `:598`).
- The main menu has the rows Start and Quit (`main.gd:702`). The pause menu has Resume, Restart and Main menu
  (`main.gd:745-746`).
- The game's page lists the gap: `- No Settings row on the main menu or the pause menu. <!-- T-2150 -->`
  (`docs/driving-simulator/sim-game/README.md:162`).
- T-2149's menu is done, with an approved review (`project/tasks/T-2149.md:6`, `:56`). Its theme was made so that "A
  screen added later, a settings page for one, gets both with no work" (`README.md:100`).
- System model rule 7 waits for this task: "The first settings (T-2150) come with a check that a drive recorded under
  one set of settings replays to the same faults under another" (`docs/driving-simulator/system-model.md:132-133`).
- Nothing overtook it. Decision G stays the owner's ("G the player's settings and what a scored drive locks | Yours",
  `development-plan.md:156`). No setting here can change a result, so none needs locking (task file, line 74).

## 1. What is built, in short

- **The store.** One store, `game/settings.gd`, keeps the player's settings in `user://settings.json`, which is in
  Godot's folder for the user's data. Every write is read back before it replaces the file.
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
  - A new check, `game/tests/settings.gd`, proves the store and its edges, every engine value, the defaults and the
    language. A child process starts the game again on settings that differ from every default and reports what it
    found applied. A drive recorded under one set of settings is loaded and replayed after every setting was changed,
    and ends in the same state.
  - The menu's check learns the new rows. It also proves that a finish arriving while a settings screen is open waits
    for Resume.
  - The texts' test holds the description and its texts.
  - The screenshot run, through the guarded script, takes the settings pages and reads full screen and vsync back from
    a real window.

## 2. Design

### 2.1 The store: `game/settings.gd` (new)

`extends RefCounted`, with `signal changed(page: String, key: String)`.

**Constants:** `FILE := "user://settings.json"`, `VERSION := 1`, `DESCRIPTION := "res://../data/settings/settings.csv"`
and `KM_PER_MILE := 1.609344`.

- Through `run.sh` the file lands under `local/godot-home/`, where the replays land too (`README.md:104-105`:
  `local/godot-home/Library/Application Support/Godot/app_userdata/Driving Simulator/`). A player who starts the game
  another way has it where Godot keeps that player's data.

**The file** is one JSON object: `"version": 1`, then one object per page (`"game"`, `"graphics"`, `"sound"`).

- A page's object holds only the keys the player changed. Any other key takes the description's default.
- So a default changed in a later version reaches every player who never changed that setting.
- **Why JSON.** It holds the plain data the store needs: strings, numbers, booleans, null, arrays and objects
  (`json.rs:17`). Nested values (T-2153) and lists per action (T-2231) are arrays and objects, which JSON holds
  without a new version.

**What the store keeps of a number** (the numeric model):

- Godot parses every JSON number with `to_float`, which is laxer than JSON (`json.rs:17`), into a 64-bit float. An
  exponent too large for a float gives infinity: `1e99999` reads as infinity.
- **Known values are checked before use.** A number must be finite before it is tested for being whole or turned into
  an int. So `version` and a volume are first finite, then whole, then in range. A number where a string or a boolean
  belongs is refused.
- **Unknown content** (a later version's keys and pages, or a hand edit) is kept as Godot parsed it, and written back
  with `full_precision` on, which the class says guarantees exact decoding (`json.rs:138`). Its default is off
  (`json.rs:372`). So:
  - a finite number comes back as the same 64-bit float;
  - infinity is written as `1e99999` and minus infinity as `-1e99999`, and both read back as infinite (`json.rs:138`);
  - a NaN would be written as null (`json.rs:138`).
- An integer above 2^53 is kept as the float the parser made of it. That float equals the integer only where the
  integer is exactly representable: 2^53 + 2 is, and 2^53 + 1 reads as 2^53.
- What is not kept: the file's spacing, its key order (keys are written sorted, the default, `json.rs:371`) and a
  number's spelling (a `3` may come back as `3.0`).

**Fields:**

- `path`: the file, or "" for a store kept in memory.
- `message` and `detail`: the text key of what the player must be told, and the error's own words.
- `saving`: false while the store keeps the session's changes in memory only (a newer file, a failed backup).

**`_init(file := "", description := DESCRIPTION)`** reads the description (2.2), then the file, in this order:

1. **The bytes** (`FileAccess.get_file_as_bytes`, `file_access.rs:118`). No file: the defaults, and nothing is written
   until the first change.
2. **The parse.** Not JSON, or a top level that is not an object: a damaged file.
3. **The version.** Missing, not a number, not finite, not whole, or below 1: a damaged file.
4. **A version above VERSION:** a newer game wrote it. From here nothing is repaired, backed up or written, not even a
   malformed known page. The store runs in memory for the session with `saving = false`: changes take effect but are
   not saved. `message = "settings.message.newer"`. A known page there that is not an object reads as the defaults.
5. **Version 1:** a known page (`game`, `graphics` or `sound`) that is there but is not an object (null, an array, a
   string or a number) is a damaged page. A page the description does not name is never looked into.
6. **The values:** a stored value its kind refuses (2.2), null included, gives the default. The value stays in the file
   until the player changes that setting, and `push_warning` names the page, the key and the value.

What the store does with damage:

- **A damaged file:**
  1. it backs the bytes read in step 1 up as `settings.damaged.json` beside the file, replacing an older copy, through
     the verified write below;
  2. it writes a fresh `{"version": 1}` at once;
  3. it sets `message = "settings.message.damaged"` and `detail` to the parser's error and line;
  4. it calls `push_warning`.
- **A damaged page:**
  1. it backs the file up the same way;
  2. it puts `{}` in that page's place and keeps everything else as it was, the other pages and unknown pages included;
  3. it writes at once;
  4. it sets `message = "settings.message.damaged_page"`, whose text holds `{page}`, and calls `push_warning`.
- **A failed backup**, of a damaged file or of a damaged page: the damaged file is left as it is. The store runs on the
  defaults in memory with `saving = false`, `message = "settings.message.damaged"` and `detail` naming what failed.

**Reading and changing:**

- `pages()` gives the description's pages in order. `rows(page)` gives each row's `key`, `kind`, `default`, `values`
  and preset values.
- `value(page, key)` gives the stored value when its kind accepts it, else the default.
- `set_value(page, key, value)` stores it, writes once and emits `changed`. A key the description lacks, or a value its
  kind refuses, is refused with `push_error`: nothing is stored and it returns false, so a typo in code shows up.
- `set_values(page, values)` checks every value first, stores them all, writes once and emits `changed` for each key.
  The presets use it.
- `reset_page(page)` erases the page's keys that the description names. Keys from a later version stay. It writes once
  and emits `changed` for each key.
- `preset(page)` gives `low`, `medium` or `high` when every row that preset sets holds the preset's value, else
  `custom`. `preset_values(page, name)` gives the preset's values.

**Writing: one verified replace,** `_replace(target, bytes)`, for the settings file and the backup alike, and only
while `saving` holds and `path` is not "":

1. `_write_bytes(target + ".new", bytes)`: `FileAccess.open(..., FileAccess.WRITE)`, where a null file is a failure
   and `FileAccess.get_open_error()` (`file_access.rs:87`) says why; then `store_buffer(bytes)`, which returns false on
   a failure (`file_access.rs:529`); then `get_error()` (`:418`); then `close()` (`:621`).
2. **The read-back.** The temporary file is read again (`FileAccess.get_file_as_bytes`, `file_access.rs:118`) and
   compared with `bytes`. `close()` sends out what was still buffered and reports nothing (`file_access.rs:620-621`),
   so a failure there shows only here. A file that cannot be read, or holds other bytes, is a failure.
3. `DirAccess.rename_absolute(target + ".new", target)` (`dir_access.rs:349`). Any error it returns is a failure.

- The settings file's bytes are `JSON.stringify(data, "\t", true, true).to_utf8_buffer()`: the whole object, unknown
  pages and keys as they were read. The backup's bytes are those read in step 1.
- **On a failure at any step** the target stays as it was, and the temporary file is removed (`DirAccess.remove_absolute`,
  `dir_access.rs:369`). `message = "settings.message.unsaved"`, whose text holds `{error}`, `detail` holds the error,
  and `push_error` is called. The values stay in memory and take effect. The next change tries again.
- **What this protects, and what not.** A game that stops part-way leaves the old file or the new one, never half of
  one. A write that fails without saying so is caught by the read-back before it replaces anything. Nothing forces the
  data onto the device (`flush`, `file_access.rs:147-148`, is no sync to the disk), so nothing is claimed about a power
  cut.
- `_write_bytes` is the store's one step that writes bytes. The check replaces it in a subclass to make a write fail
  without saying so (3.2, I).

**Speed:** `static func speed(kmh: float, unit: String) -> float` gives a speed in `kmh` or `mph`, by `KM_PER_MILE`.
The international mile is 1,609.344 m exactly, by the yard-and-pound agreement of 1959 (grade A, a definition, said in
the comment). The cluster and the texts use it (2.8).

### 2.2 The description: `data/settings/settings.csv` (new)

The defaults are data: the store and the screens read them, and the texts' test checks them.

**The comment header** (lines starting with `#`, and no double quote anywhere in the file):

- what the file is, who reads it (`game/settings.gd`) and who checks it (`crates/sim-core/tests/texts.rs`);
- the kinds, what the `low`, `medium` and `high` columns mean, and how a setting is added;
- `Source:` every default is the value the game had before T-2150 (`game/main.gd`, `game/project.godot`), and the
  presets and other values are design choices;
- `Licence: values written for this project.`, as `data/worlds/district.toml:22-23` says it;
- `Date: 2026-12-08`;
- `Grade: D` (a design choice) for every value. The grades are defined in `system-model.md:143`.

Rule 8 asks this of every number in a data file (`system-model.md:137-146`). `data_provenance.rs` checks only the
`.toml` files of five folders (`crates/sim-core/tests/data_provenance.rs:10`), so the texts' test checks this file's
header itself (3.1).

**The columns:** `page,key,kind,default,values,low,medium,high`.

**The kinds:**

- `choice`: one of `values` (ids separated by spaces, in order), stored as a string, numbers too (`"30"`, `"1000"`).
- `switch`: `on` or `off` in the description, stored as a boolean.
- `volume`: a finite whole number from 0 to 100 in steps of 10, stored as an int.
- `preset`: never stored. Its `values` name the presets. It shows the preset whose values all its rows hold, else
  custom.
- `language`: a column of the texts file, stored as a string. Main falls back to `en` when the texts lack it.
- A kind the store does not know is stored and given back as it is. That is room for a later page with its own
  screen and its own checks, such as T-2231's lists per action.

**The reader** works as `game/modes.gd` does: `get_csv_line()`, columns found by the header's names, short rows
skipped (`modes.gd:12`, `:20`). It also skips a row whose first field starts with `#`, which `modes.gd` does not do.
The file holds no double quote, so a comment cannot open a quoted field.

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
| start_view | the view when a drive starts: keep, or 0, 1 or 2 by `VIEW_NAMES` (`main.gd:34`) | keep: `start_exercise` leaves `_view` alone, and `_build_cameras` sets view 0 (`main.gd:602`) | `_main._view` after `start_exercise`, and at start-up |
| show_goal | `_goal.visible` | shown: `main.gd:657` | the same |
| show_look | `_switches.visible`: where the driver looks, its text set every frame (`main.gd:542`) | shown: `main.gd:661` | the same |
| show_keys | the help block, which becomes the field `_help` (`main.gd:666-675`) | shown | the same |
| language | `texts`, made again with that column | en | `texts.language`, the menu's texts |
| window | `get_window().mode`: `MODE_WINDOWED` or `MODE_FULLSCREEN` | windowed: `project.godot` has no window mode | with a window, `DisplayServer.window_get_mode()` (`display_server.rs:1748`) once it has changed (3.6). Without one only `asked`, which is no evidence that it took |
| vsync | `DisplayServer.window_set_vsync_mode` (`display_server.rs:2083`) | enabled: no entry in `project.godot`, so the engine's default | with a window, `window_get_vsync_mode()` (`:2104`) (3.6). Without one only `asked` |
| max_fps | `Engine.max_fps` (`engine.rs:88, 97`) | 0: no entry | `Engine.max_fps` |
| scale | `get_viewport().scaling_3d_scale` (`viewport.rs:1128, 1137`) | 1.0: no entry | the same |
| antialiasing | the viewport's `msaa_3d` (`viewport.rs:182, 191`) and `screen_space_aa` (`:200, 209`) | `msaa_3d=2` (`project.godot:24`), which is `MSAA_4X` (`viewport.rs:1659-1661`); no screen-space AA | both |
| shadows | the sun's `shadow_enabled`, `directional_shadow_mode` (`directional_light_3d.rs:173, 182`) and `directional_shadow_max_distance`: low is orthogonal at 60 m, medium 2 splits at 100 m, high 4 splits at 150 m | on, 150 m (`main.gd:633-634`), and the engine's default mode | all three |
| draw_distance | `far` of the behind and driver cameras | 3000 (`main.gd:581`, `:587`) | `_cameras[0].far`, `_cameras[1].far`, and in the district the driver camera's frustum (below) |
| ambient_occlusion | the environment's `ssao_enabled` | on (`main.gd:643`) | the same |
| master, engine, effects, interface | the volume of the buses Master, Engine, Effects and Interface (`audio_server.rs:124, 134`): `linear_to_db(v / 100)` above 0, and -80 dB at 0, since `linear_to_db(0)` is minus infinity | 100, which is 0 dB (the buses are new) | `AudioServer.get_bus_volume_db(...)` |
| mute | `AudioServer.set_bus_mute(0, ...)` (`audio_server.rs:204, 214`) | off | `is_bus_mute(0)` |

What the check reads is the value the engine holds. Whether the renderer then draws differently shows only in a
picture, and the screenshot run takes such pictures for the draw distance and full screen only (3.6). The page says so.

Two of these need a fact the build establishes:

- **The engine's default shadow mode.** The bindings list ORTHOGONAL, PARALLEL_2_SPLITS and PARALLEL_4_SPLITS
  (`directional_light_3d.rs:328-338`) but not which is the default. `_add_light_and_sky` sets none
  (`main.gd:630-635`). Part B prints the mode main's sun has. If it is not 4 splits, "high" takes that mode, so the
  defaults keep today's picture, and the page says which mode it is.
- **What the draw distance acts on.** Its effect shows only in the district: the district's streets are built only in
  a mode with a world (`main.gd:237-242`), and the training ground is the 300 m square around the origin
  (`data/worlds/district.toml:4`).
  - The district drive starts at x 4.875, z -165, heading 0 (`data/exercises/district.toml:13`), which faces north
    (`:4`).
  - The main road runs north along x = 0 to North street at z = -600, and Mill lane meets it at z = -500
    (`data/worlds/district.toml:7-10`).
  - So the points (0, -500) and (0, -600) lie about 335 m and 435 m ahead: cut at 300 m, drawn at 1000 m and 3000 m.
  - Part C checks that against the driver camera's own frustum (3.2), and the screenshot run takes the pair of
    pictures (3.6).

### 2.4 Dropped or left alone, with the reason

- **The directional shadow atlas size** (`project.godot:25`, 4096). It is set through
  `RenderingServer.directional_shadow_atlas_set_size` (`rendering_server.rs:1457`), which has no getter, so the check
  could not read it. It stays 4096. Shadow quality varies by mode and distance, which can be read.
- **The positional shadow atlas** (`viewport.rs:630`). The sun is the only light (`main.gd:629-635`). There is no omni
  or spot light, so it would act on nothing in today's scenes.
- **Soft-shadow quality** (`rendering_server.rs:1437, 1447`): no getter.
- **TAA, SMAA** (`viewport.rs:1903`) **and FSR or MetalFX scaling** (`set_scaling_3d_mode`, `viewport.rs:1110`): the
  list asks for anti-aliasing and a scale. FXAA and MSAA give the first. The default bilinear scaling gives the second,
  and it can be read.
- **The top view's far plane** (`main.gd:598`, 500 m). It looks down from 60 m (`main.gd:626`), so a draw distance does
  not concern it. The screenshot camera (`main.gd:900-906`) belongs to the picture run.
- **A restart note.** No setting needs a restart, so the "or says that it needs a restart" of acceptance 3 applies to
  none. The page says every setting takes effect at once.
- **Beyond the list: ambient occlusion.** It is a row the acceptance does not name.
  - It is kept because today's scenes draw it (`main.gd:643`), and a low preset that cannot turn it off cannot lower
    what it costs.
  - What it costs is not measured, here or anywhere in the repository. The page says so.
  - It is a single boolean on the environment, which the check reads. If the planning session wants it out, it is one
    row, its texts and three lines.

### 2.5 Putting values into the engine: `game/settings_engine.gd` (new) and `main.gd`

`settings_engine.gd` (`extends RefCounted`) holds the root window and viewport, the sun, the environment and, once they
exist, the cameras.

- `static func make_buses()` makes Engine, Effects and Interface, each sending to Master. It uses `add_bus`,
  `set_bus_name` and `set_bus_send` (`audio_server.rs:65, 84, 164`), and only when a bus is missing (`get_bus_index`
  gives -1, `:104`). A sound added later sets `bus = "Engine"` and obeys the page. The layout is made in code, so
  `project.godot` does not change.
- `apply(page, key, value)` puts one setting into the engine, as in 2.3.
- `apply_global(store)` covers what belongs to the whole engine: the window, vsync, the frame-rate cap, the viewport's
  scale and anti-aliasing, the volumes and mute.
- `apply_own(store)` covers main's own nodes: shadows, ambient occlusion and the draw distance.
- `asked := {"window": ..., "vsync": ...}` keeps what was last asked of the display server.
- `read() -> Dictionary` gives every value in the last column of 2.3, with `asked`, for the checks and for the
  screenshot run's print.

**Which store main uses.** There are three ways, and each has its check:

1. **Handed in.** A check sets `_main.settings = Settings.new(file)` before `add_child`. This is the pattern of `modes`
   and `vehicles_folder`, which "A check may put another in its place" and "point it at a folder of its own"
   (`main.gd:106-109`). Part A.
2. **The game's own.** Main is the root's child and there is no `--screenshots=`: main opens
   `Settings.new(Settings.FILE)`. That is how the game starts (`project.godot:10`, `run/main_scene="res://main.tscn"`).
   Part G's child process goes this way, after it has proved that its folder for the user's data is the run's own.
3. **In memory.** Any other main makes a store with the defaults and no file. That covers every check that makes main
   its own child (`tests/menu.gd:72-73`, `tests/drawing.gd:33-34`) and the screenshot run. Part A makes one such main
   and proves that it keeps a check's own engine values.

**What is applied at start:**

- `apply_own` runs from any store. Main builds those nodes with the defaults' values (`main.gd:581`, `:587`,
  `:633-634`, `:643`), so a store holding the defaults changes nothing there.
- `apply_global` runs only for the first two ways. A memory store that main made itself applies nothing global, so a
  check that set the engine before making main keeps what it set:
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
  - The menu's theme names the ProgressBar's `background` and `fill` in the menu's own colours, where the theme is set
    (`menu.gd:60-61`), so the bar does not keep the engine's look.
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

Every edit is an exact replacement of the lines named here. No edit touches `_process` (`:292-358`) or the fields at
155 to 163, which hold T-2100's glide.

- **Preloads** (`:12-16`): Settings, SettingsEngine and SettingsMenu.
- **New fields:**
  - `settings`, after `started_with` (`:114-116`), with the doc line "A check may hand in a store of its own before main
    enters the tree";
  - `_paused`, `_settings_engine`, `_settings_menu`, `_sun`, `_environment` and `_help`, after `_last_focus`
    (`:133-134`). The last three are locals today (`:630`, `:636`, `:666`).
- **`_ready`** (`:167-193`):
  - after the arguments are read (`:168-170`), choose the store (2.5). Make `texts` again with the stored language when
    it is not `en` (`texts` is built at `:105`), before `_build_hud` (`:173`) reads it (`:696`);
  - after `_build_hud`, make the buses, apply as 2.5 says, and apply the game page.
- **`start_exercise`** (`:200-259`): clear `_paused` beside `_finish_waiting` (`:226`), since a new simulation runs and
  the menu closes (`:228`). After `_close_fault_list()` (`:255`), set the start view when the cameras exist: keep,
  behind, driver or top.
- **`_build_cameras`** (`:578-603`): apply the draw distance to the behind and driver cameras (`:581`, `:587`). Replace
  `_set_view(0)` (`:602`) with the start view, where keep gives 0 as today.
- **The pause is main's own state, not the menu's screen.** The finish under the pause menu (`:375`) and the pause kept
  while the list closes (`:463`) test `_paused` instead of `_menu.screen == "pause"`. With a settings screen open over
  the pause menu, `screen` is a settings screen: the old tests would open the finish over it, and closing the list
  would let the drive run.
- **`_build_hud`** (`:652-697`) anchors three things so that full screen keeps the layout. At 1280 by 720 each stays
  where it is today:
  - the cluster is anchored bottom-right with offsets -582, -202, -14, -12, instead of
    `Vector2(1280, 720) - Instruments.PANEL - Vector2(14, 12)` (`:664`, with `PANEL` 568 by 190 at
    `instruments.gd:9`);
  - the help's right edge moves to anchor 1 with offset -606, instead of `_instruments.position.x - 24.0` (`:673`):
    698 − 24 = 674 = 1280 − 606;
  - STOP is anchored at the middle with offsets -120 and -100, instead of `Vector2(520, 260)` (`:676`):
    520 = 640 − 120 and 260 = 360 − 100.
  - The fault list stands at the top left (`fault_list.gd:18`) and the menu in the middle (`menu.gd:42-47`). Neither
    changes.
  - `_settings_menu` is made after `_menu` (`:692-697`).
- **The rows.**
  - `_open_main_menu` (`:700-703`): start, settings, quit. Its note is the store's message, when there is one.
  - `_open_pause(focus := "resume")` (`:742-747`): resume, restart, settings, main. It sets `_paused`.
  - `_on_menu_chosen` (`:754-788`): a `settings` screen goes to `_settings_menu`. The row `settings` on main or pause
    opens the list. On main, `_last_focus` already records the choice (`:756-757`).
  - `_on_menu_back` (`:791-799`): settings screens go to `_settings_menu`.
  - `_on_settings_closed`: `_open_pause("settings")` when `_paused`, else `_open_main_menu()`.
  - `_resume` (`:802-810`) and the restart branch (`:781-786`) clear `_paused`.
- **`_on_setting_changed(page, key)`:**
  - the game page goes to `_apply_game_page`, for the units, the helps and the language;
  - the graphics and sound pages go to `_settings_engine.apply`.
- **The screenshot run** (`:861-948`), as 3.6 describes:
  - after `menu-vehicles.png` (`:872-873`), the settings list and each page;
  - in the district, after `district-map.png` (`:916-917`), the pair of draw-distance pictures;
  - after `instruments.png` (`:945-947`) and before the quit (`:948`), full screen, windowed and vsync, each read back
    from the window;
  - `menu-main.png` and `menu-pause.png` (`:869`, `:887`) show the Settings row with no further change.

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
  for a text every frame (`main.gd:351-352`).

**`texts.csv`:** `:13` (the emergency stop's goal) and `:66` (`fault.slow_reaction.why`) write `{kmh:40}` instead of
"40 km/h". In mph they read 25. The fault list and the goal show texts only through `texts.text` (`main.gd:258`,
`:372`, `:449`).

**The language.** When it changes, main makes `texts = Texts.new(language, texts.file)` again. It then refreshes:

- the line of keys (`main.gd:696`);
- the goal (`:258`);
- the cluster's unit name;
- the open settings screen, which is reopened on the same row.

`_task` and `_instruction` are made again every frame (`:351-352`, `:822-830`).

### 2.9 The texts (in `data/text/texts.csv`, under stable keys)

- `menu.settings`: the row on main and pause, and the list's heading.
- `settings.keys`.
- `settings.defaults` and `.what`.
- `settings.<page>` and `.what`, for game, graphics and sound.
- `settings.sound.note`.
- `settings.switch.on` and `settings.switch.off`.
- `settings.volume.value`, which holds `{value}`.
- `settings.message.damaged`, `.damaged_page` (which holds `{page}`), `.newer` and `.unsaved` (which holds `{error}`).
- `language.name`: "English" in `en`.
- For each row: `settings.<page>.<key>` and `.what`.
- For each value of a choice: `settings.<page>.<key>.<value>`.
- For the preset: one text per preset, and `.custom`.

That is about 93 new rows. No text claims passing an exam (`texts.rs:20`, `:119-125`).

### 2.10 Room for the later tasks (none of them is built)

- **T-2231, the controls page.** A `controls` page in `settings.csv`, its rows of a kind the store keeps as given (a
  list of events per action). It gets its own screen: one function and one branch in `settings_menu.gd`. The file
  takes the new page with no new version.
- **T-2155, help under the pointer.** Every setting has stable keys a text can hang on: `settings.<page>.<key>` and
  `.what`.
- **T-2153, the controllers' design.** New pages and nested values are arrays and objects in the JSON file, with no new
  version.
- **T-2158, the weather.** It is never a setting. The description has no place for it.
- **The vehicles' design.** The unit of speed is `settings.value("game", "units")`, the one setting the cluster reads,
  and `Settings.speed()` converts.
- **T-2102, how many vehicles are drawn.** A row on the graphics page, and the code that acts on it, reading `value()`
  and listening to `changed`. The store does not change.

### 2.11 Performance, authorization and privacy, boundaries

- **Performance: the cost model.** Every figure here is an estimate. None is measured, and no fixed size or time is
  claimed.
  - At start: one read and one parse of the file, and one read of the description (about 30 rows). Both file steps
    cost in proportion to the file's size. The file holds the player's changes, a few hundred bytes, plus whatever a
    later version or a hand edit put there. The store keeps that content and sets it no bound, so the cost has none
    either.
  - Per change: the whole file is written, read back and compared, then renamed, each step in proportion to its size,
    plus a few property sets. A held arrow key repeats at the system's key-repeat rate, and each step is a change and a
    write. Presets and Defaults write once for all their keys (`set_values`, `reset_page`).
  - Per frame: the cluster converts two numbers when it draws, a multiplication each. The helps' visibility and the
    texts change only when a value changes (2.8).
  - What a setting costs the GPU (scale, MSAA, shadows, SSAO) is unmeasured. A measurement on the floor phone belongs
    to the device stage, not here. The page will say so.
- **Authorization and privacy.**
  - The file holds preferences only: no name, no account, no path to anything else. It stays on the device and nothing
    sends it anywhere.
  - The backup `settings.damaged.json` holds only what the file held, and lies beside it.
  - Anyone who can write the file is the player or already has the player's rights.
  - JSON gives only data. No value is ever run, loaded or used as a path. The language is only a column's name, looked
    up in the texts.
  - The check never opens the player's file: part G's child proves its own folder before main exists (3.2, G).
- **Boundaries.**
  - Nothing reaches sim-core, sim-server, the protocol or the bridge. The settings are the game's alone.
  - A setting never reaches what the simulation computes or who is on the road (rule 7, `system-model.md:129-136`):
    part F proves it.
  - The three new files keep to the contracts of 2.12. `main.gd` puts them together, as it does for the menu
    (`README.md:155`).

### 2.12 The module contracts and the sizes

The new page `docs/driving-simulator/sim-game/settings.md` holds these three contracts under the heading "The module
contracts", in the form of the simulator's module page (`docs/driving-simulator/modules.md:94-107`). That page measures
only the crates ("its count over every source file under `driving-simulator/crates/`", `modules.md:40`) and names none
of the game's scripts. A one-sentence pointer from it to these contracts is the third edit outside my files
(section 5). GDScript has no check of what a file may name, so review enforces the "must never know" lines, as for the
simulator's single-file modules (`modules.md:127-134`).

**Contract — game/settings (the store)**

- **Owns:** `game/settings.gd`: the description's reading, the file, its version, its checks, its backups and its
  verified writes.
- **Exposes:** `FILE`, `VERSION` and `DESCRIPTION`; `pages()`, `rows(page)` (each row's key, kind, default, values and
  preset values), `value`, `set_value`, `set_values`, `reset_page`, `preset` and `preset_values`; the signal
  `changed(page, key)`; `message`, `detail`, `path` and `saving`. Also `KM_PER_MILE` and the static
  `speed(kmh, unit)`, a helper that a replacement need not give. For the check only: `_write_bytes(path, bytes)`, the
  one step that writes bytes, which a subclass may replace.
- **Depends on:** Godot's `FileAccess`, `DirAccess` and `JSON`, and `data/settings/settings.csv`.
- **Must never know:** a node, the menu, the engine's rendering or audio, the texts, the simulation or the bridge.
- **How it is replaced:** by any object with the members and the signal above, a platform's own preferences for one.
  Main, the screens and the engine's side use nothing else.
- **Enforced by:** parts A, G and I of `game/tests/settings.gd`; review.

**Contract — game/settings_engine**

- **Owns:** `game/settings_engine.gd`: the audio buses, and putting the graphics and sound values into the engine.
- **Exposes:** `make_buses()`, `apply(page, key, value)`, `apply_global(store)`, `apply_own(store)`, `asked` and
  `read()`.
- **Depends on:** a store's `value` and `rows`; Godot's `Engine`, `DisplayServer`, the root window and viewport and
  `AudioServer`; the sun, the environment and the cameras main hands it.
- **Must never know:** the file, the menu, the texts or the simulation.
- **How it is replaced:** by another applier giving the same functions, and the same values from `read()`.
- **Enforced by:** parts B, C, E, G and H, which read the engine back; the screenshot run's read-back with a window;
  review.

**Contract — game/settings_menu**

- **Owns:** `game/settings_menu.gd`: the settings screens, that is the list of pages, each page's rows, Defaults and
  Back.
- **Exposes:** `owns(screen)`, `open_list(focus)`, `chosen(id)`, `stepped(id, step)`, `back()`, and the signal
  `closed`.
- **Depends on:** the store (`pages`, `rows`, `value`, `set_value`, `set_values`, `reset_page`, `preset`,
  `preset_values`, `message`, `changed`); the texts (`text`, `languages`); the menu (`open`, `set_row`, `stepped`).
- **Must never know:** the simulation, the bridge, the engine's values or main.
- **How it is replaced:** by other screens that give main the same functions and `closed`.
- **Enforced by:** the menu check's settings steps, and parts C, E and H of the settings check; review.

**Sizes, estimated.** Production lines are handwritten lines without tests, data or pages.

| file | production lines | test lines |
|---|---|---|
| `game/settings.gd` (new) | ~270 | |
| `game/settings_engine.gd` (new) | ~150 | |
| `game/settings_menu.gd` (new) | ~200 | |
| `game/main.gd` | +~130 (972 → ~1,100) | |
| `game/menu.gd` | +~70 (239 → ~310) | |
| `game/instruments.gd` | +~30 | |
| `game/texts.gd` | +~35 | |
| **all production** | **~885** | |
| `game/tests/settings.gd` (new) | | ~900 |
| `game/tests/menu.gd` | | +~120 |
| `crates/sim-core/tests/texts.rs` | | +~110 |

- Data: `data/settings/settings.csv` about 45 lines; `data/text/texts.csv` about 93 new rows.
- Pages: `settings.md` about 180 lines; the edits elsewhere about 45 lines.
- No file passes the module guide of about 1,500 handwritten production lines (`AGENTS.md`, section 7). `main.gd` is
  the largest, at about 1,100.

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
     ones. `settings.volume.value` holds `{value}`, `settings.message.unsaved` holds `{error}` and
     `settings.message.damaged_page` holds `{page}`.
  5. **The speeds.** No text but `settings.game.units.kmh` and `.mph` writes `km/h`, or `mph` as a whole word. Every
     `{kmh:` is followed by a number and `}`.
- **Red first.** Before the file and the texts exist, the new test fails on the missing file and
  `the_menu_and_the_modes_have_their_texts` fails on `menu.settings`. Both runs go into the work log.
- The existing test still holds the texts file to the header `["key", "en"]` and two fields a row (`:68`, `:71`).
  Part J's second language is the check's own copy, so this does not change.

### 3.2 `game/tests/settings.gd` and `settings.tscn` (new)

**The run** works as the menu check does:

- `LocalHome.inside()` (`tests/menu.gd:57-58`), which asks that all of Godot's folders lie in the project's `local/`
  (`game/local_home.gd`);
- `--run-dir`, with its folder `files/` made by the check and refused when it already exists (`tests/menu.gd:60-71`);
- waits by physics frames only, which keep the simulation's clock (`_ticks`, `_until`, `tests/menu.gd:1077-1092`),
  never a sleep, each wait with its own frame limit;
- real key and gamepad events (`_key`, `_pad`, `tests/menu.gd:1043-1058`).

Its options and its end:

- `-- --from=<part>` starts at a later part, as `rewind_finish` has `--case=` (`README.md:133`). It is for working part
  by part, and only the full run is evidence.
- `--restart` and `--user-dir=<folder>` are part G's child mode.
- The run ends with `SETTINGS OK` and a report (the frames and seconds used, A's tick, its faults and vehicles near),
  or with `SETTINGS FAIL`, the step and the state, and exit 1. A run counts only with its `SETTINGS OK` line, since a
  scene that stalls exits 0 at `--quit-after` (`README.md:158`).

The check hands main a store on `<run>/files/settings.json`, except where a part says otherwise.

- **A. Place, and the three ways main gets a store.**
  - `Settings.FILE == "user://settings.json"`, and its full path lies in `local/`.
  - **In memory.** The check sets `Engine.max_fps = 45` and makes a main as its own child with no store. That main's
    store has `path` "", and `Engine.max_fps` is still 45 after its `_ready`. The check frees it, waits until it is
    gone and restores the value it read before.
  - **Handed in.** The check's own main gets the store on the run's file, and uses it.
  - The buses Engine, Effects and Interface exist and send to Master.
  - The main menu reads Start, Settings, Quit.
  - The game's own way is part G's child.
- **B. The defaults are today's state.**
  - The engine-wide values read before the check's main was made equal those read after: `Engine.max_fps`, the root
    viewport's scale, `msaa_3d` and `screen_space_aa`.
  - Without a screen, `asked` holds windowed and enabled. The window itself is read only with a window (3.6).
  - Main's own nodes hold the defaults' values: the sun's shadow on, at 150 m, in the engine's default mode, which B
    prints and which "high" must equal (2.3); SSAO on; far 3000 and 3000.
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
  - **The draw distance in the district.** `_main.start_exercise("district")`, then its first state. With the store set
    to 300, 1000 and 3000 in turn, the driver camera's `is_position_in_frustum` gives false, true and true for
    (0, 0, -500) and for (0, 0, -600). `_streets.bounds` reaches z = -600. This is the evidence that the setting has
    something to act on (2.3).
- **D. A drive recorded under one set of settings** (S1).
  - Through the store: the low preset, a cap of 30, scale 50 (so the preset reads custom), mph, start view driver,
    every help off, master 30, engine 0, mute on, and full screen and vsync off asked for.
  - `start_exercise("district")`: it has traffic (`data/exercises/district.toml:16`) and nothing to finish (`:2`).
    `_main._view` is the driver's. Then `drive_off()`, and the autopilot drives for about 600 ticks.
  - Escape opens the pause menu, and the drive stands (`_stands`, `tests/menu.gd:864-869`). The replay is saved into
    the run's folder (`save_replay`, `godot-bridge/src/lib.rs:205-218`).
  - It reads state A: the tick, position and rotation; every fault's kind, tick, tier and position
    (`godot-bridge/src/lib.rs:521-554`); `finished_at` (`:568-574`); and `vehicles_near` sorted by identity
    (`:825-878`).
  - It requires at least one fault and at least one vehicle near, so the comparison is not empty. The build sets the
    throttle and length for such a drive, and the report prints them.
- **E. Every setting changed, through the pause menu, with real keys** (S2).
  - Settings opens from the pause menu. Every setting on the screens is moved to a value that differs from S1: the high
    preset, no cap, km/h, keep, the helps on, master 100, engine 70, effects 50, interface 20, mute off, windowed,
    vsync on.
  - After each change, part E reads the engine's value.
  - The drive stands throughout: the tick does not change, and `_paused` holds.
  - Back returns to the pause menu with the focus on Settings.
- **F. The recording, loaded and replayed under S2.**
  1. With the pause menu still open, `sim.play_replay(<D's file>)` returns "": the bridge read the file
     (`godot-bridge/src/lib.rs:220-233`).
  2. The check waits, as `_plays` does (`tests/menu.gd:851-861`), until `replay_end() >= 0` or the message holds
     "refused". The server checks a replay on its own thread and reports a refusal through `take_error`
     (`lib.rs:220-222`), which main shows (`main.gd:353-355`). It requires `replay_end() >= 0`, no refusal, and
     `replay_end() == A.tick`. A replay ends after its last recorded input (`crates/sim-core/src/replay.rs:130-133`),
     which equals the live tick when it was recorded (the debug check at `:372-377`).
  3. The drive still stands: the server takes the replay while paused and keeps its pause
     (`crates/sim-server/src/host.rs:214-229`; `restart`, `:365-369`, leaves `paused` alone). `_stands`.
  4. Resume by real keys: Up to Resume by the rows' order, as `_choose_row` moves (`tests/menu.gd:827-838`), then
     Enter. Main resumes the server (`main.gd:802-810`).
  5. The check waits until `tick() == replay_end()`, with a limit of A's tick plus 600 frames, then `_stands`. Playback
     holds at the end (`docs/driving-simulator/sim-core/README.md:52`), where the server stops its clock
     (`host.rs:390-396`).
  6. It reads state B, which must equal A field by field, the floats exactly: the same inputs give byte-equal states
     (`sim-core/README.md:42`). On a difference it prints both.
  7. `_settings_engine.read()` at B holds S2's values, so the replay ran under S2.
- **G. Starting the game again, in a new process, on settings that differ from every default.**
  1. **S3, set through the store.** Through the check's store, the one main uses, the check sets S3, in which every
     setting differs from its default:
     - game: mph, start view top, and the three helps off;
     - graphics: full screen and vsync off, a cap of 60, scale 80, `msaa_2x`, shadows medium, draw distance 1000 and
       ambient occlusion off, so the preset reads custom;
     - sound: master 40, engine 30, effects 20, interface 10, and mute on.
     It takes three `set_values`, so three writes, each read back.
  2. **The child's own folder.** The parent makes `<run>/home`. The child's folder for the user's data, U, is the
     parent's `OS.get_user_data_dir()` (`os.rs:739`) with the parent's HOME at its start (`OS.get_environment`,
     `os.rs:478`) replaced by `<run>/home`. If the parent's folder does not start with its HOME, part G fails and names
     both. The parent makes U and copies its settings file there as `settings.json`, byte for byte, through the same
     verified write.
  3. **The run.** The parent sets HOME to `<run>/home` (`OS.set_environment`, `os.rs:488`), then runs
     `OS.execute(OS.get_executable_path(), ["--headless", "--path", <res folder>, "--log-file", <run>/restart.log,
     "res://tests/settings.tscn", "--quit-after", "3000", "--", "--run-dir=" + <run>, "--restart",
     "--user-dir=" + U], output, true)` (`os.rs:326`, `:232`). Then it sets HOME back to what it was, whatever the
     result.
  4. **The child, before main exists.** It passes `LocalHome.inside()`, and its own `OS.get_user_data_dir()` must
     equal U. Otherwise it prints `SETTINGS RESTART FAIL` with both folders and quits 1, before main is made. So a
     HOME that did not take can never open or repair the player's file.
  5. **The child, then.** It makes main the root's child with no store handed in, so main goes the game's own way and
     opens `user://settings.json`. It waits for the first state and changes nothing. It prints one line:
     `SETTINGS RESTART ` and JSON holding its user folder, `settings.path` made absolute, every value, the preset row,
     `_settings_engine.read()`, `_instruments.shown()`, the helps' visibility and `_view`. It quits 0.
  6. **The parent** requires exit code 0 and one line beginning `SETTINGS RESTART {` that parses as JSON. In it:
     - the folder U, and the file the parent seeded;
     - the values S3, and the preset row custom;
     - the engine as S3 asks: `Engine.max_fps` 60, scale 0.8, `MSAA_2X`, no screen-space AA, the sun's shadows in 2
       splits at 100 m, no SSAO, far 1000 on both cameras, and without a window `asked` full screen and vsync off;
     - the buses at `linear_to_db` of 0.4, 0.3, 0.2 and 0.1, and Master muted;
     - the cluster in mph with a dial of 120, and the three helps hidden;
     - the view top (2), which the start view sets at start-up (`_build_cameras`, `main.gd:602`, as 2.7 changes it).
  - A new process means a new engine, so nothing could have survived in memory. If the child cannot run, part G fails.
    No same-process stand-in replaces it, and acceptance 1 stays unticked.
- **H. Defaults on each page, through the screen.** Each page's values return to their defaults. The page's keys
  leave the file. The engine returns to B's values.
- **I. The store's edges,** on files in the run's folder:
  - **Unknown and nested values.** An unknown key in a page, an unknown page and nested values (an array in an object)
    survive a change, a preset, `reset_page` and a reload, and read back equal.
  - **Numbers.** Unknown values survive a change, a reset and a reload:
    - 0.1, 1/3 (0.3333333333333333), 0.1 + 0.2 (0.30000000000000004), 1e-7, 123456.789, 2^53 and 2^53 + 2 as equal
      floats;
    - 2^53 + 1 as 2^53, the float the parser first made of it;
    - `1e99999` and `-1e99999` as infinite, each with its sign.
    - The build runs this step once with `full_precision` off and logs that 1/3 fails, then turns it on.
  - **Damaged files.** Not JSON, a list at the top, a missing version, the version as text, version 0, version 1.5,
    and versions `1e99999` and `-1e99999`, which are not finite. Each time `settings.damaged.json` holds the old bytes,
    a fresh file holds version 1 and nothing else, the message is set and the values are the defaults.
  - **Damaged pages.** `"game"` as null, `[1,2]`, `"x"` and `5`, each beside `"sound":{"master":30}` and an unknown
    page `"later":{"a":[1,{"b":0.1}]}`. Each time:
    - `settings.damaged.json` holds the old bytes;
    - in the new file `game` is `{}`, and `sound` and `later` are as they were;
    - the message names the game page;
    - the game page's values are the defaults, and master is 30;
    - a change, a reset of the game page and a reload then work.
  - **A newer version (2).** The bytes are untouched after a change, the value lives in memory and the message says so.
  - **A newer version with a malformed page.** `{"version":2,"game":null}`: the bytes are untouched, no
    `settings.damaged.json` is made, the message says newer, and the game page's values are the defaults.
  - **A missing file.** No file exists until the first change.
  - **Values a kind refuses.** Units "furlongs", master 55, master 30.5, master -10, master "loud", master `1e99999`
    and `show_goal` null each give the default, and the value stays in the file.
  - **Failed writes.** Each leaves the old file's bytes unchanged and no `.new` file behind, sets the message "unsaved"
    and keeps the value in memory:
    - a folder stands where `settings.json.new` would be, so the temporary file cannot be opened;
    - a folder holding a file stands where `settings.json` would be, so the rename fails;
    - **a write that fails without saying so:** a subclass of the store whose `_write_bytes` writes only the first half
      of the bytes and reports success. This is what a failure in `close()` would leave, which nothing reports
      (`file_access.rs:620-621`), and the read-back must catch it.
  - **Failed backups.** Each leaves the damaged file's bytes unchanged, keeps the store in memory, and sets the message
    damaged with what failed in `detail`:
    - a folder holding a file stands where `settings.damaged.json` would be, so the backup's rename fails;
    - the half-writing subclass, so the backup's read-back fails.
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
  - at 1280 by 720 those are today's places (2.7), and in full screen the run with a window reads them (3.6).
- **M. The player's own file** (`user://settings.json`, with `.damaged.json` and `.new`) has the same bytes after the
  run as before, or is still absent. The check never touches it: its files are in `files/`, and part G's child proves
  a folder of its own before main exists.

`--quit-after` is only a backstop for a stall the parts do not catch. Without a screen Godot runs more frames a second
than physics ticks (`tests/exercise.gd:8`), and part D's cap of 30 slows it, so a number of frames is no fixed time.
The first full run's report gives the frames it used, and the README line takes about twice that. Until then the guess
is 20,000.

### 3.3 `game/tests/menu.gd` learns the Settings rows (it must stay MENU OK)

- **B** (`:129-131`): the rows start, settings, quit. Down goes to settings, Down to quit, a third Down stays, Up to
  settings, Up to start (`:135-143` today walks the two-row list).
- **A new step after B.** Settings from the main menu: the list, each page, every screen through `_see()`, which checks
  texts, fit, the one look and the line of keys. Escape from a page returns to the list on that page. Back returns to
  main on Settings.
- **D** (`:255-256`): the pause rows resume, restart, settings, main. Settings from the pause menu:
  - the drive stands, and the game's keys and buttons, the D-pad's left and right among them, do nothing;
  - Escape on the list returns to the pause menu on Settings;
  - **a finish that arrives while the settings are open waits.** `_finish_under_the_pause_menu` (`:753-794`) gets a
    parameter. With it, the check keeps main's processing off through the Escape (`:786`) and while the pause menu
    opens. It chooses Settings (`_choose_row`), waits for the settings list, and only then turns processing on, in
    place of `:787`. So the bridge's finish reaches main while the settings list is open. Then:
    - for 30 frames the fault list stays closed, the settings list stays open, and the drive stands;
    - Escape returns to the pause menu with the focus on Settings;
    - Resume shows the finish: the list opens under "Finished".
    - Under the old test (`_menu.screen == "pause"`, `main.gd:375`) the list would open at once, over the settings.
      The build proves this: it runs the new step before it changes `main.gd:375` and `:463` (red), and again after
      (green), and logs both.
  - Restart stays the second row, so `:310-311`, `:344-345` and `:372-373` do not change.
- **`_to_main_menu`** (`:798-809`): it moves to `main` by the rows' order, as `_choose_row` does (`:828-838`), instead
  of Down, Down (`:804-805`).
- **G** (`:681-684`): the D-pad moves down to `main` by the rows' order: three presses now.
- **H** (`:697-699`): Down to Quit by the rows' order: two presses now.
- **`_see()`** (`:892-893`) also refuses texts that begin `settings.` and `language.`.
- **`_chosen_row_shows`** (`:911-943`): a row's value label takes `font_focus_color` while it has the focus and
  `font_color` otherwise, so its 4.5:1 is the title's.
- **The header** (`:1-26`) names the new rows. Its `--quit-after` rises from 7000 only if the run needs it, together
  with `README.md:151`. The run still counts only with its `MENU OK` line.

### 3.4 Other checks, after the build (without a screen, through `run.sh`)

- **Godot checks:** smoke, drawing, paths, exercise, stop_sign, exercise_change, rewind_finish, instruments, district,
  street_drawing, menu, settings and traffic. Each counts only with its OK line in its log, not with its exit code
  alone (`README.md:158`).
- **The traffic check, before and after.** TRAFFIC is timing-sensitive (its B2 counts still frames at 30 and 120
  frames per second, `tests/traffic.gd:13-15`), so it runs once before the first edit (step 1 of section 4) and once
  after the last. T-2100's five runs took about five minutes each (`project/work/T-2100.md:69`). Each run of mine has
  its own log file (`local/logs/traffic-t2150-before.log`, `-after.log`), so it cannot mix with another lane's.
  - The defect of B2 at 120 frames per second is fixed in this checkout: the glide's clock (`main.gd:304-312`), five
    TRAFFIC OK runs after it (`project/work/T-2100.md:69`), a review round (`:72`) and a new handoff (`:82`). So a B2
    failure is no longer T-2100's by its look.
  - A failure after the last edit that the run before did not show is this task's to investigate: run it again, and
    compare its phase and numbers with the run before.
  - A failure counts as older than this task only when the run before the first edit shows it too. Then the handoff
    names it with both runs, and the build does not chase it.
- **Owed, needing a screen.** `traffic_frames` and `traffic_pictures` refuse to run without one
  (`tests/traffic_frames.gd:43`, `tests/traffic_pictures.gd:27`), and starting a screen is not mine to do. Both make
  main their own child, so main applies nothing global to them (2.5).
- **Rust:** `nix develop --command cargo test --manifest-path driving-simulator/Cargo.toml -p sim-core --test texts`
  from the repository's root (`RULES-SIM.md:43-44`), then the workspace (`README.md:60`) if it finishes within nine
  minutes.

### 3.5 The recorded drives, before the first edit and after the last

Once `HOLD-BUILD` is gone, and before the first edit, from the repository's root inside its shell:

1. **Record what the build id hashes, by content.** The build id hashes every `.rs` file under the `src/` of sim-core
   and of the road network, their manifests, the workspace's `Cargo.toml` and `Cargo.lock`, `build.rs` itself
   (`crates/sim-core/build.rs:37-64`), and the compiler's version (`:15-23`). The record holds a SHA-256 of each of
   those files, one line a file, and `rustc -V`, in a scratch file. The baseline's README records its own content
   digest the same way (`project/reviews/T-2151/baseline/README.md:14-17`). The command, run in `driving-simulator/`:

```
nix develop --command sh -c 'cd driving-simulator && { find crates/sim-core/src crates/road-network/src -name "*.rs" -type f | LC_ALL=C sort | xargs shasum -a 256; shasum -a 256 crates/sim-core/Cargo.toml crates/road-network/Cargo.toml Cargo.toml Cargo.lock crates/sim-core/build.rs; rustc -V; } > <scratch>/inputs-before.txt'
```

   If the shell refuses that pipeline, a scratch script that writes the same lines takes its place.
2. **Capture and compare**, with the commands of `project/reviews/T-2151/baseline/README.md:23-26` and
   `added-T-2202/README.md:16-17`:

```
cargo build --manifest-path driving-simulator/Cargo.toml -p sim-server -p district-gen
cargo run --manifest-path driving-simulator/Cargo.toml -q -p district-gen -- driving-simulator/data/worlds/district.toml driving-simulator/local/worlds/district.network
python3 project/reviews/T-2151/baseline/baseline.py capture <scratch>/drives-before
python3 -B project/reviews/T-2151/baseline/added-T-2202/added.py compare <scratch>/drives-before
```

After the last edit: the same record into `inputs-after.txt`, a capture into `<scratch>/drives-after` compared the same
way, `diff` of the two records, and `diff -r <scratch>/drives-before <scratch>/drives-after`.

- All 31 drives must give the same path and the same faults.
- The final state hashes must match too, but only when the two records are equal, line for line. This task touches no
  file in them: its only file under the crates is `crates/sim-core/tests/texts.rs`, which the hash leaves out. If the
  records differ, another session changed a hashed input or the compiler meanwhile: the hash comparison is void, the
  handoff says so and names the files that differ, and the paths and faults still compare.
- Part F is the proof that no setting changes the simulation, whatever the baseline shows.
- If T-2202 leaves another command, its README is read again first.

### 3.6 The pictures and the run with a window

One run of the guarded `shots.sh` (`RULES-SIM.md:51-61`), within the limit of three a turn. It is the only run with a
window that this session may start.

- **Pictures:**
  - `menu-main.png` and `menu-pause.png`, with their Settings row;
  - the new `menu-settings.png`, `menu-settings-game.png`, `menu-settings-graphics.png` and
    `menu-settings-sound.png`;
  - `settings-draw-300.png` and `settings-draw-3000.png`: the district from behind the car at the route's start, at a
    draw distance of 300 and of 3000. The fog (`main.gd:644-646`) may make the difference faint. Part C's frustum step
    is the evidence; the pictures are what a person would see;
  - `settings-full-screen.png`: the drive in full screen.
- **Full screen, read back.** At the end of the run, through the run's own memory store:
  1. ask for full screen;
  2. wait, with a limit of 600 frames, until `DisplayServer.window_get_mode()` is full screen and the viewport's size
     has changed, then one frame more for the layout;
  3. print `SETTINGS SCREEN full_screen` with the mode, the size, the cluster's rectangle and the help's, and save the
     picture;
  4. ask for windowed, wait the same way for windowed and 1280 by 720, and print `SETTINGS SCREEN windowed` with what
     the window holds.
  - If either is not reached within its limit, the run prints `SETTINGS SCREEN full_screen not taken` with the mode
    and size it read, and goes on. Acceptance 3's full-screen part then stays unticked and is owed to a person:
    `./run.sh`, Settings, Graphics, Window, Full screen.
  - The change is asynchronous (on macOS full screen moves the window to a space of its own), hence the waits on what
    the window holds, never on what was asked.
- **Vsync, read back.** Ask for off, then on, printing `window_get_vsync_mode()` after each. A requested value that the
  window does not report keeps vsync's part of acceptance 3 unticked.
- **Looking.** I look at each picture: rows, values, bars, the one look on the focused row, nothing clipped, and in
  full screen the cluster and the help at the bottom corners. The prints are checked against 2.7's offsets: the
  cluster's bottom-right corner 14 and 12 pixels in from the window's, and the help ending 606 pixels from the right.
- **If the script gives no pictures** (exit 3, the owner at the machine, or a failure): the screenshot run's new parts
  are built and checked as far as they can be without a window, and the pictures and both read-backs are owed
  (`RULES-SIM.md:60-61`).

## 4. Build order

1. Wait until `HOLD-BUILD` is gone. Then, before the first edit:
   - read again `RULES-SIM.md`'s rule on windows (`:51-61`) and its section on a screen and a setting for everything
     (`:128-138`), as the coordinator asks, and the coordinator's latest notes;
   - read again what section 9 names;
   - record the design need: `track design need T-2150` (the reasons are in "Changes since round 2", item 3);
   - record what the build id hashes and capture the drives (3.5);
   - run the traffic check once (3.4).
2. Write the failing tests, and log each red run with its command and the line it failed on:
   - the texts' test (3.1);
   - `tests/settings.gd` and `.tscn` (fails at A, since there is no `settings.gd`);
   - the menu check's new expectations (fails at B on the rows).
3. `data/settings/settings.csv` and the new rows of `data/text/texts.csv`. The texts' test turns green.
4. `game/settings.gd`. Part A's store steps and part I, with the red run of the numbers step (3.2, I).
5. `game/settings_engine.gd`, and main's three ways to a store, the applying and the anchors. Parts A, B and K.
6. `menu.gd`'s row kinds, `game/settings_menu.gd`, and main's rows and delegation, with `main.gd:375` and `:463` still
   as they are. The menu check's late-finish step fails (red, logged). Then `_paused`, and it passes. Parts C, E and H,
   and the menu check.
7. `instruments.gd` and `texts.gd`: units and language. Part C's game page and part J.
8. Parts D, F, G and M.
9. The screenshot run's new parts. Then the documentation (section 5), `track docs new` and `track docs touch`, and
   `links.code` and `links.tests` through the tracker's own command (`RULES-SIM.md:79-81`). The three edits outside my
   files are made only with the planning session's grant; without it, QUESTION.md, and the stage stops (section 5).
10. Every check in 3.4, the traffic check after (3.4), the drives after (3.5), the guarded picture run (3.6),
    `track check --no-git` and the docs lint. Then the handoff. Its first part names the screens and the settings that
    work them; its third part lists what still has no screen or setting (`RULES-SIM.md:135-138`), and what is owed: a
    picture or read-back not taken, an edit not granted.

## 5. Documentation

**`docs/driving-simulator/sim-game/README.md`:**

- **In short** (`:22-25`): "a main menu with Start, Settings and Quit", and one sentence that the settings are kept
  between runs.
- **Rule 1** (`:34`): "Start, Settings and Quit". Its marker stays T-2149.
- **New rules** under "### The settings", each marked `<!-- T-2150 -->`:
  - Settings opens from the main menu and the pause menu. Back returns where it came from, and the drive stays paused
    under the pause menu, a finish included.
  - Left and Right change the focused value, Enter, A or a click take the next one, and every change takes effect at
    once.
  - Every change is written at once to `user://settings.json`, read back before it replaces the file, and read at the
    next start.
  - A damaged file or page is kept as `settings.damaged.json` and replaced by the defaults, and the main menu says so.
    A file from a newer version is left as it is, and the session's changes are not saved.
  - Each page has Defaults.
  - The game page: units, start view, helps, and a language once the texts have two.
  - The graphics page, as listed.
  - The sound page moves the audio buses, and the game has no sound yet.
  - No setting changes what the simulation computes or who is on the road.
- **Limits:**
  - full screen and vsync are read back only with a window, and owed to a person's look if the run with a window did
    not take them;
  - the graphics values are proven by what the engine holds; only the draw distance and full screen have pictures;
  - the HUD's fonts keep their pixel sizes in full screen;
  - in mph, a 50 km/h limit reads 31;
  - the file's spacing, key order and the spelling of its numbers are not kept, and an integer above 2^53 is kept as
    the float it was read as;
  - a write survives the game stopping, not a power cut;
  - the GPU cost of each setting is unmeasured;
  - the sound page acts on buses no sound uses yet.
- **What exists and Where:** the four new files, the description, the new check.
- **How it works:** a short "### The settings" paragraph (store, description, screens, applying, the replay proof),
  linking to the new page.
- **The screens** (`:88-92`): pause holds Resume, Restart, Settings and Main menu.
- **Known gaps:** remove `:162`, the T-2150 gap. No new gap unless the planning session wants one for decision G or for
  the full-screen look (section 8).
- **Budget.** The page is 14,078 bytes with its generated block (`wc -c`, this round). The budget is 20,000 characters
  without the generated blocks (`docs/tooling/documentation-rules.md:51`). The settings' table therefore goes to its
  own page.

**`docs/driving-simulator/sim-game/settings.md`** (new), made with
`project-tracker/track docs new docs/driving-simulator/sim-game/settings.md "<title>" --type reference`
(`documentation-rules.md:35-36`). It holds:

- every setting: page, values, default, what it does, what in the engine it moves, at once or not;
- the presets;
- the file: where it is, its shape, the version, unknown keys, what is kept of a number (finite, infinite, integers
  above 2^53), damaged files and pages, the backup, newer files, and the verified write with its failures;
- how a setting is added: one row, its texts, and the code that reads `value()` and listens to `changed`;
- what later pages add with no new version;
- "The module contracts" (2.12);
- what the check proves and what remains owed.

**`README.md`** (the game's README):

- `:74-75`: the game's data under `local/godot-home/` includes the player's settings.
- `:86-89`: the main menu holds Settings, and the pause menu Resume, Restart, Settings and Main menu, with one sentence
  on what the settings hold.
- The checks' list: the settings check's line after the menu's (`:148-151`), with the measured `--quit-after` (3.2):

```
mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/settings.XXXXXX")" && ./run.sh --headless --log-file "$run/settings.log" res://tests/settings.tscn --quit-after 20000 -- --run-dir="$run"
```

- The screenshot line's comment (`:152-155`) names the settings pages, the draw-distance pair and the full-screen
  read-back.

**`docs/architecture.md`** (`:61-62`): "**The menu** (Start, a mode, a vehicle, the settings; Escape pauses a drive)
chooses files and the player's settings, never what the simulation computes". It points to the game's page as today.

Then `track docs touch T-2150 tech docs/driving-simulator/sim-game/README.md`, and the same for `settings.md`. Then the
docs lint (`node --import tsx scripts/docs-lint.ts` in `project-tracker`).

**Three edits outside my files, needed before the task is complete.** None of these files is in my brief
(`brief.md:19-32`), so `RULES-SIM.md:93-96` sends them to QUESTION.md. They are completion steps of this plan: the build
makes them with the planning session's grant, or the planning session makes them. Without either, step 9 writes
QUESTION.md with these texts and stops the stage, and the handoff does not claim the task complete.

1. `docs/driving-simulator/system-model.md:132-134`, rule 7's "Kept by".
   - Today: "no client setting exists today. The first settings (T-2150) come with a check that a drive recorded under
     one set of settings replays to the same faults under another."
   - Then: "the settings check, `driving-simulator/game/tests/settings.gd` (part F): a drive recorded under one set of
     settings is loaded and replayed after every setting was changed, and it reaches the same tick, pose, faults,
     finish and road users nearby."
   - The sentence on T-2102 stays.
2. `driving-simulator/data/text/README.md`:
   - after the item on `menu.<...>` (`:14-15`), a new item: "`settings.<...>` for the settings screens
     (`game/settings_menu.gd`): `settings.<page>` and `.what` for a page, `settings.<page>.<key>` and `.what` for a
     setting, `settings.<page>.<key>.<value>` for a value of a choice, and the shared rows, notes and messages. The
     settings themselves are described in `data/settings/settings.csv`. `language.name` is a language's own name, in
     its column.";
   - after "The game reads it at start (`game/texts.gd`)" (`:17`): "A speed is written `{kmh:N}`, N in km/h, and the
     game shows it in the unit the player chose.";
   - in the list of what the test checks (`:17-18`), "every setting" beside "every text of the menu".
3. `docs/driving-simulator/modules.md`, a pointer and nothing more, after "The rules every task keeps are on [the
   system model](system-model.md)." (`:30`), outside the generated block (`:39-50`): "The game's scripts under
   `driving-simulator/game/` are not measured here. The contracts of its settings modules, the store, the engine's
   side and the screens, are on [the settings page](sim-game/settings.md#the-module-contracts)." Then
   `track docs touch T-2150 tech docs/driving-simulator/modules.md`. The page changed at 01:26Z today (its `updated`,
   `:7`), so the edit is made on a fresh read, by exact replacement.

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
- with the planning session's grant only: `docs/driving-simulator/system-model.md`, `data/text/README.md` and
  `docs/driving-simulator/modules.md` (section 5)
- the task's registry records, through the tracker: the design need (section 4, step 1), the work log, the links and
  the documentation records

**Not changed:**

- `game/project.godot`: the buses are made in code, `ui_left` and `ui_right` are the engine's, and no default changes
  (`brief.md:25-26` allows only declarations a setting needs);
- every recorded drive;
- sim-core's sources, sim-server, sim-protocol and godot-bridge.

## 7. Left out, and why

- The atlas size, the positional atlas, soft-shadow quality, TAA, SMAA, FSR and MetalFX: see 2.4.
- A tick-counter switch. The "tick N" line (`main.gd:341`) is not a help the task names. The route's directions are
  needed to drive a route, so they are not a help to hide.
- Units of distance (the route's "(N m)", `main.gd:830`): not asked. The task names the units of speed.
- Restart machinery: no setting needs a restart.
- The weather: T-2158 says it is never a setting.
- Which settings a scored drive locks: decision G, the owner's (`development-plan.md:156`). No setting here can change
  a result.
- First sounds: D-0170. The sound page says the game has none yet.
- The controls page (T-2231) and help under the pointer (T-2155): their own tasks. Section 2.10 leaves room for both.
- A UI scale for large screens: not asked. It is in Limits.
- A bound on the file's size, or a pause between writes while a key is held: not asked, and the cost model says what
  each write costs (2.11).
- A sync to the disk after each write: not asked, and the page claims nothing about a power cut.
- Pictures of every graphics value: only the draw distance and full screen get pictures; the rest are proven by the
  engine's values (2.3).
- Sharing the menu check's look helpers with the new check. The settings screens' look and fit are checked inside the
  menu check (3.3), so nothing is duplicated, and the approved check changes only where it learns the new rows.

## 8. Asks of the planning session

1. **The three edits outside my files** (section 5): grant them, or make them.
2. **The design need** is recorded at the build's start (section 4, step 1), and the screens are built plain in the
   menu's look meanwhile. If you want no design for these screens, say so before the build: `track design none T-2150`
   then takes its place (`docs/tooling/reference/track-documents.md:186-191`).
3. **Full screen in the screenshot run.** The run will switch its window to full screen for a few seconds at its end,
   inside the guarded script. If that is unwanted on this machine, say so: the part is then left out, and full screen
   is owed to a person.
4. **Ambient occlusion** (2.4): kept unless you say drop it.
5. **Owed to a screen:** `traffic_frames` and `traffic_pictures`; and full screen with its HUD if the guarded run
   cannot take it.
6. **Known gaps** for decision G and, if it is owed, the full-screen look: whether the game's page lists them, and
   under which task marker.

## 9. To read again before the first edit

- The files: `game/menu.gd`, `game/main.gd`, `game/tests/menu.gd`, `game/instruments.gd`, `game/texts.gd`,
  `game/project.godot`, `data/text/texts.csv`, `crates/sim-core/tests/texts.rs`, the replay and state functions of
  `godot-bridge/src/lib.rs`, the game's page and `README.md`'s checks.
- What other sessions left under `driving-simulator/` and `docs/driving-simulator/` (`git status` and `git diff`): the
  T-2202 build, T-2100's work and the traffic lane may have moved any of these. Also `docs/driving-simulator/modules.md`
  before its edit.
- The restrictions in force: `RULES-SIM.md`, the coordinator's latest notes, `HOLD-BUILD`, and T-2100's work log for
  the state of the glide.
- The baseline's READMEs for their commands.
- Every line number above is read again before it is edited.

## 10. Risks

- **Without a screen the display server holds no window mode or vsync.** Handled by the run with a window (3.6). If it
  cannot take full screen or does not report vsync, that part is owed, not claimed.
- **Window changes are asynchronous.** The screenshot run waits for what the window holds, with a limit, never for
  what was asked, and prints the HUD's rectangles for the look.
- **Part G starts a Godot process from inside a check.** It is headless, its log goes in the run's folder, and its HOME
  is the run's own. If the environment refuses it, part G fails loudly and acceptance 1 stays unticked. There is no
  stand-in.
- **The child's folder is worked out from HOME, which is platform-dependent.** The child compares its own folder with
  the one the parent worked out before main exists, so a HOME that did not take fails the part before anything can
  open or repair the player's file.
- **The store's choice depends on where main sits and on `--screenshots=`.** Each of the three ways has a check (2.5).
- **Writes.** The temporary file's opening, writing and closing, the read-back, the rename and the backup can each
  fail. Each failure keeps the old file and is tested, a silent one included (3.2, I). Nothing is claimed across a
  power cut.
- **A newer file is never repaired.** The version is checked before any page, and the test with a malformed page in a
  newer file proves that no backup or write follows (3.2, I).
- **Every change rewrites the whole file** and reads it back, and a held key does so at the repeat rate. Presets and
  Defaults write once. No fixed cost is claimed (2.11).
- **The replay comparison** relies on equal states from equal inputs (`sim-core/README.md:42`). A difference would be a
  real finding, not noise.
- **The traffic check is timing-sensitive.** Its result before the first edit is the bar; a failure only after is
  investigated, not excused (3.4).
- **Frame budgets.** The menu check's 7000 frames may need more for the settings screens. If so, the README line rises
  with it, and only the OK line counts.
- **The checkout changes meanwhile.** Other sessions change files under `driving-simulator/` and `docs/`. Section 9
  covers the files and the restrictions; 3.5 records the hashed inputs by content at both captures. What cannot be
  done or seen (a picture, a read-back, an edit not granted) is left unticked and named, never claimed.

## 11. The size

The registry says m (`project/tasks/T-2150.md:7`), and a size is a leaf's effort in sessions
(`docs/tooling/reference/README.md:52`). I keep m.

- Each part is of a kind the game already has: a store of a few hundred lines, screens on T-2149's menu, and a check on
  the menu check's helpers.
- The tests are about the size of the menu check (1,173 lines, `brief.md:82`). T-2149, which built that check, is m
  (`project/tasks/T-2149.md:7`).
- The production code is larger than the menu's: about 885 lines (2.12).
- If the build shows more than this plan says (a change outside the game, or part F or G needing more), it stops and
  says so (`RULES-SIM.md:77`).

## Changes since round 2

The reviewer's verdict was "revise", with high confidence. I checked each point against the repository in this
session. Plan 2's lines are cited as `plan-2.md:<line>`; they match the reviewed copy.

### Adopted

1. **A write that fails without saying so** (disagreement 1; refuted claims at `plan-2.md:138` and `:762`). `close()`
   sends out what was still buffered and reports nothing (`file_access.rs:620-621`), so checking `get_error()` before
   it proved nothing about the last bytes. Now every write is read back (`FileAccess.get_file_as_bytes`,
   `file_access.rs:118`) and compared with the bytes asked for, before the rename. The backup goes through the same
   verified write, in place of `DirAccess.copy_absolute` (2.1). Part I adds a write that fails silently, for the file
   and for the backup (3.2, I).
2. **The traffic exemption is gone** (disagreement 2; refuted claim at `plan-2.md:828`). The glide's fix is in
   `main.gd:304-312`, with five TRAFFIC OK runs after it (`project/work/T-2100.md:69`), a review round (`:72`) and a
   new handoff (`:82`). The coordinator's note came before those runs. Now TRAFFIC runs before the first edit and after
   the last, a failure only after is mine to investigate, and an older one is named only with the run before as
   evidence (3.4).
3. **The design need is recorded** (missing point 3; refuted claim at `plan-2.md:1192`). Read again: `not-needed` is
   the tracker's default (`docs/tooling/tracker/registry/designs.md:31`), not a decision anyone recorded. The loop
   says a task that builds a screen needs a design (`docs/tooling/specs-and-designs.md:79-80`), and `AGENTS.md:73`
   says such a task gets `track design need`. The brief's "no drawn design first" (`brief.md:15-17`) is Pass 1:
   built plain until a design is approved (`specs-and-designs.md:106-107`), and a design never blocks done (`:120`).
   The task's own records are mine (`RULES-SIM.md:94-95`), and this write is none of those refused to me
   (`RULES-SIM.md:69-70`, `:119-122`). So the build records it as its first step. The planning session can say no
   before the build (section 8, item 2).
4. **The restart child gets settings that differ from every default** (missing point 1; refuted claim at
   `plan-2.md:697` and `:735`). S2 had put every game and graphics setting back to its default. Part G now sets S3
   through the store, copies the file, and the child checks every effect before it changes anything, the sound's
   included (3.2, G).
5. **Numbers** (missing point 2; refuted claim at `plan-2.md:83`, its sentences on infinity and 2^53 at `:90-91`). Godot parses numbers with the lax `to_float`
   (`json.rs:17`), so `1e99999` reads as infinity, and the writer writes infinity as `1e99999` and NaN as null
   (`json.rs:138`). Known values are now checked for being finite before they are tested for being whole or turned into
   an int. Unknown content keeps what Godot parsed, infinity included. The 2^53 sentence now says that a float equals
   the integer only where the integer is representable. Part I adds `1e99999` cases for the version, a volume and
   unknown content, and 2^53 + 1 and 2^53 + 2 (2.1, 3.2 I).
6. **The contracts are found from the module page** (missing point 4). A one-sentence pointer from
   `docs/driving-simulator/modules.md` to the settings page's contracts, without copying them, is the third edit
   outside my files (2.12, section 5).
7. **The hashed inputs are recorded by content** (missing point 5; refuted claim at `plan-2.md:842`). HEAD and
   `git status` do not show a change to a file already dirty. Now each capture records a SHA-256 of every file the
   build id hashes (`build.rs:37-64`) and the compiler's version (`:15-23`), as the baseline's README records its own
   digest (`project/reviews/T-2151/baseline/README.md:14-17`) (3.5).
8. **The child proves its folder before main exists** (risk 2). It compares its user folder with the one the parent
   worked out, passed as `--user-dir`, and fails before main is made when they differ (3.2, G).
9. **A newer file is checked before any repair** (risk 3). The version comes before the pages in `_init`'s order, and
   part I adds a newer file with a malformed page that must stay untouched, with no backup (2.1, 3.2 I).
10. **The cost of the read-back** (risk 4). The cost model now counts the read and comparison of every write (2.11).
11. **A changing checkout** (risks 1 and 5). Section 9 now names the restrictions in force as well as the files, and
    section 4's last step lists what stays owed rather than claimed. The vsync read-back, like full screen, keeps its
    part unticked when the window does not report it (3.6).
12. **ConfigFile.** The sentence on what ConfigFile might load (`plan-2.md:76`) was a guess its documentation does not
    support: `config_file.rs:17` documents Variant values in an INI-style file and says nothing of loading objects. The
    sentence is gone. JSON is justified by what it holds (2.1).
13. **The page's size.** It is 14,078 bytes now (`wc -c`, this round), not 14,181 (`plan-2.md:962`).

### Adopted in part, or not adopted, and why

1. **The silent write's test** (disagreement 1). Adopted with a simulated failure, not a real one: a subclass's
   `_write_bytes` writes half the bytes and reports success. A real failure at close needs a full disk or a device that
   fails on flush. Neither can be made on this machine within my rules (no new tool, `RULES-SIM.md:119-122`). The
   read-back is the code under test, and it cannot tell the two apart.
2. **The module-page pointer** (missing point 4). Adopted as an edit that waits for the planning session's grant, like
   the edits to rule 7 and the texts' README. None of the three files is mine (`brief.md:19-32`), and
   `RULES-SIM.md:93-96` sends them to QUESTION.md.
3. **The coordinator's note on B2** (disagreement 2). Kept for one case: a failure that the run before my first edit
   shows too is named in the handoff and not chased, as the note asks. Only a failure that the run before did not show
   is this task's.

The reviewer's other findings held true and needed no change: the boundaries, the injected store, the Button rows and
their styling, the D-pad's isolation, the HUD offsets, the explicit pause, the late-finish test, the units and the
texts, the replay's load, wait and resume, the harness, the child's process calls, the cost model's honesty, the size
comparison and the separate settings page.
