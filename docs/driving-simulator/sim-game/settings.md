---
id: 01a25646-b8d3-73b2-b338-d2c5e1eb4740
title: "The game's settings: the file, the values and the screens"
type: reference
visibility: internal
status: current
updated: 2026-12-13T20:22Z
rev: cb055619033addefab855db66998382a687cf82f
tasks:
  - T-2150
  - T-2231
  - T-2279
  - T-2327
spec: []
code:
  - driving-simulator/data/settings/settings.csv
  - driving-simulator/game/settings.gd
  - driving-simulator/game/settings_engine.gd
  - driving-simulator/game/settings_menu.gd
---
# The game's settings: the file, the values and the screens

## What it covers

Every setting of the game: its page, its values, its default and what it moves in the engine. Then the file that keeps
the player's settings, how a setting is added, the contracts of the three modules that hold the settings, and what
their check proves. The sources are `driving-simulator/data/settings/settings.csv` (the description),
`driving-simulator/game/settings.gd` (the store), `driving-simulator/game/settings_engine.gd` (the engine's side),
`driving-simulator/game/settings_menu.gd` (the screens) and `driving-simulator/game/main.gd`, which puts them together.
How the menu shows them, and the rules every task keeps, are on [the game's page](README.md#the-settings).

## Reference

### The settings

Every setting takes effect at once, and none needs a restart. The graphics page's Quality sets five settings at once;
the table gives each one's value under low, medium and high.

| Page | Setting | Values | Default | What it moves |
| --- | --- | --- | --- | --- |
| game | `units` | km/h, mph | km/h | the speedometer's numbers, dial and unit, the limit sign, and every speed in the texts |
| game | `start_view` | as it was, behind the car, driver's seat, from above | as it was | the view a new drive starts in |
| game | `show_goal` | on, off | on | the line under the exercise's name that says what to do |
| game | `show_look` | on, off | on | the words naming the mirror or shoulder the driver looks at |
| game | `show_keys` | on, off | on | the list of keys at the bottom left |
| game | `language` | the texts' languages | English | the texts; the row shows once the texts have two languages |
| graphics | `window` | in a window, full screen | in a window | the root window's mode |
| graphics | `vsync` | on, off | on | the display server's vsync mode |
| graphics | `max_fps` | no cap, 30, 60, 120 a second | no cap | `Engine.max_fps` |
| graphics | `ui_scale` | Automatic, Larger | Automatic | the size of the menus and driving display |
| graphics | `preset` (Quality) | low, medium, high; Custom when the five differ from each | high | the five settings below |
| graphics | `scale` | 50 to 100 percent in steps of 10; 60, 80, 100 | 100 percent | the root viewport's `scaling_3d_scale` |
| graphics | `antialiasing` | `off`, `fxaa`, `msaa_2x`, `msaa_4x`, `msaa_8x`; `fxaa`, `msaa_2x`, `msaa_4x` | `msaa_4x` | the viewport's `msaa_3d` and `screen_space_aa` |
| graphics | `shadows` | off, low, medium, high; low, medium, high | high | the sun's shadows: on or off, their mode and distance |
| graphics | `draw_distance` | 300, 1000 and 3000 m; 300, 1000, 3000 | 3000 m | the far plane of the cameras behind the car and in the driver's seat |
| graphics | `ambient_occlusion` | on, off; off, on, on | on | the environment's `ssao_enabled` |
| sound | `master`, `engine`, `effects`, `interface` | 0 to 100 percent in steps of 10 | 100 percent | the volume of the buses Master, Engine, Effects and Interface |
| sound | `mute` | on, off | off | the Master bus's mute |
| controls | `bindings` | the changed controls, by action | none changed | the engine's input map: [the controls](controls.md) |

The original settings keep the values the game used before it had settings. The window, vsync, the frame rate, the 3D resolution and
anti-aliasing come from `game/project.godot`; the sun's shadows, the far planes and ambient occlusion from
`game/main.gd`.

**Anti-aliasing.** The `msaa_` values are multi-sample anti-aliasing (MSAA) at 2, 4 or 8 samples, the viewport's
`msaa_3d`. The value `fxaa` turns MSAA off and adds the engine's screen-space filter, which costs less and blurs more.

**Shadows.** Low draws orthogonal shadows to 60 m, and medium two splits to 100 m. High keeps the mode the engine gives
a new light, to 150 m, as the sun had before the settings; the check reads that mode as 2, four splits. Off turns
the sun's shadows off.

**Volumes.** A volume v above 0 sets its bus to `linear_to_db(v / 100)` decibels: 100 is 0 dB and 50 about -6 dB. A
volume of 0 sets -80 dB, since `linear_to_db(0)` is minus infinity. The game has no sounds yet, and the sound page says
so. The buses Engine, Effects and Interface are made in code at start, each sending to Master at 0 dB, so the sounds
to come can join them by name (`make_buses` in `settings_engine.gd`).

**Units.** Mph converts by the international mile, 1.609344 km. A fixed speed in `data/text/texts.csv` uses
`{kmh:N}`, with N in whole km/h. The game rounds it in the chosen unit, giving "40 km/h" or "25 mph".
For a contact, `contact_speeds` fills `{mine}` and `{other}` with the speeds the simulation recorded, in the same unit.
The cluster shows the speed and limit in that unit. The dial ends at 200 km/h or 120 mph, with a tick every 10.

### Supported windows

The smallest supported landscape window is **960 by 540 backing pixels**. Desktop windows request that minimum.
If the platform forces a smaller drawing area, the whole layout shrinks to fit. Text may then fall below the
11 physical pixel minimum for nominal font sizes. A zero-sized area waits for a drawable window.

The [screen check](screen-checks.md) reads this table directly. The dimensions describe the drawing area inside
the frame. The first twelve cases use 1× in the headless check and the display's own scale for pictures.
The reference also runs at a real 1× for comparison with the last row.

| Case | Pixels | Scale | Ratio | Reason | Source | Date |
| --- | --- | --- | --- | --- | --- | --- |
| minimum | 960x540 | 1 | 16:9 | Goal and contact regressions | Saved window pictures, T-2276 and T-2279 | 2026-12-13 |
| reference | 1280x720 | 1 | 16:9 | Original window and density reference | Project window and Mac run in `PROGRESS.md` | 2026-11-15 |
| desktop | 1920x1080 | 1 | 16:9 | Common primary display | October Steam survey in the platform research | 2026-11-15 |
| large | 3840x2160 | 1 | 16:9 | Double both desktop dimensions | T-2327 | 2026-12-13 |
| laptop | 1280x800 | 1 | 16:10 | More height at reference width | T-2327 | 2026-12-13 |
| laptop-wide | 1440x900 | 1 | 16:10 | Fractional laptop scale | T-2327 | 2026-12-13 |
| narrow | 1024x768 | 1 | 4:3 | Least width per unit of height | T-2327 | 2026-12-13 |
| tall | 1500x1000 | 1 | 3:2 | Taller fractional layout | T-2327 | 2026-12-13 |
| ultrawide | 2560x1080 | 1 | 64:27 | Monitor sold as 21:9 | T-2327 | 2026-12-13 |
| exact | 2520x1080 | 1 | 21:9 | Exact 21:9 at desktop height | Derived from T-2327 | 2026-12-13 |
| phone | 1600x720 | 1 | 20:9 | Short landscape phone | T-2327 | 2026-12-13 |
| phone-large | 2400x1080 | 1 | 20:9 | Same phone shape at 1.5 times the size | T-2327 | 2026-12-13 |
| density | 2560x1440 | 2 | 16:9 | Same display points as the reference | Derived from T-2327 | 2026-12-13 |

These are grade D coverage choices. The Steam survey covers volunteers' computers.
D-0166 gives the platform context. The phone rows check shape only.

In Graphics, Left and Right or the D‑pad step **Interface size** between Automatic and Larger.
Automatic takes the greater of the display scale and the scale that fits 1280 by 720 into the window.
Larger asks for 20% more. Both stop at the scale that fits 960 by 540.
The saved choice still applies when the window grows. Neither changes the 3D resolution or Quality. <!-- T-2327 -->

### When a setting acts

- The window, vsync, the frame cap, the 3D resolution, anti-aliasing, the volumes and mute belong to the whole engine.
  Main puts them into the engine at start only from the player's file, or from a store a check hands it.
- A main started with a store kept in memory, as a check or the screenshot run does, leaves those as they are until
  one of them changes.
- Interface size, shadows, draw distance and ambient occlusion belong to main's own nodes, and are set at start from any store.
- The game page acts in main: the language makes the texts again, and the unit, the helps and the start view follow.
- The controls go into the input map at start from any store, and again after every change of theirs.
- Every change after start reaches the engine at once, through the store's `changed` signal.
- macOS animates the change to and from full screen and ignores a mode asked during it. So for 10 s after the window
  setting is applied, a mode the display server has not reported for 1.5 s running is asked again. After those 10 s a
  change made outside the game, with the window's own button, stands.

### The file

**Where.** `user://settings.json`, in Godot's folder for the user's data. Started through `run.sh`, that folder is under
`driving-simulator/local/godot-home/`, beside the replays.

**Its shape.** One JSON object: `"version": 1`, then one object per page that holds only the keys the player changed.
A setting never changed is not in the file, so a default changed later reaches the player. A choice is kept as its
value's text, a switch as true or false, and a volume as a whole number. The file is written with tabs, its keys sorted:

```json
{
	"game": {
		"units": "mph"
	},
	"graphics": {
		"draw_distance": "1000",
		"shadows": "medium"
	},
	"version": 1
}
```

**What is kept.** Keys and pages the store does not know, from a later version or a hand edit, are kept as Godot parsed
them and written back. Every number is read as a float and written in full precision. A finite number comes back
equal, an infinite one is written `1e99999`, and an integer above 2^53 comes back as the float it was read as. The
file's spacing, its key order and the spelling of its numbers are not kept.

**Refused values.** A value its setting does not accept reads as the default, is named in the game's log, and stays in
the file until the player changes that setting. A choice accepts one of its values, a switch true or false, a volume a
whole number from 0 to 100 in steps of 10, and the language any text that is not empty. The bindings accept any object,
and [the controls' own rules](controls.md#the-players-file) say which of its entries count.

### Reading the file

The store reads the file once, at start, and stops at the first of these that holds:

1. No file: the defaults are in use, and the first change writes one.
2. A file that cannot be read is left as it is. The defaults are in use, the session's changes take effect without
   being saved, and the menu says so (`settings.message.unreadable`).
3. An empty file is replaced by a fresh one, and the menu says the defaults are in use (`settings.message.empty`).
4. A damaged file, one that is not JSON, holds no object or has no whole version of 1 or more, is kept as
   `settings.damaged.json` beside it. A fresh file replaces it, and the menu says so with the error
   (`settings.message.damaged`).
5. A file from a newer version is left as it is. Its values are read, the session's changes are not saved, and the
   menu says so (`settings.message.newer`).
6. A page of this version that is not an object: the file is kept as `settings.damaged.json`, that page becomes empty,
   the rest stays, and the menu names the page (`settings.message.damaged_page`).

When the copy aside fails in 4 or 6, the damaged file is left as it is, the defaults are in use, and nothing is saved
this session (`settings.message.not_backed_up`). The message shows under the main menu's rows, the settings' list and
every settings page. The texts are in `data/text/texts.csv`; the error's words name files only, never folders.

### Writing the file

Every change writes the whole object once, and a preset or Defaults writes once for all its settings. A write is one
verified replace:

1. the bytes go to `settings.json.new` beside the file;
2. they are read back and compared;
3. only then is the temporary file renamed over `settings.json`.

A game that stops part-way therefore leaves the old file or the new one, and a write that fails without saying so is
caught before it replaces anything. On a failure the file is as it was and the temporary file is removed. The change
stays in effect, the menu says so (`settings.message.unsaved`), the next change tries again, and a write that works
clears the message. Nothing forces the data onto the disk, so nothing is claimed about a power cut. No bound is set on
the file's size or on how long a write takes.

### Adding a setting

1. One row in `data/settings/settings.csv`: its page, key, kind, default and values, and its value under each preset
   when the page's preset sets it. A new page is a new page name.
2. Its texts in `data/text/texts.csv`: `settings.<page>.<key>` and `settings.<page>.<key>.what`, and
   `settings.<page>.<key>.<value>` for each value of a choice. A new page also needs `settings.<page>` and
   `settings.<page>.what`. The texts' test, `crates/sim-core/tests/texts.rs`, refuses a setting without them. A
   `bindings` row needs none, since its page shows the controls, with texts of their own.
3. The code that acts on it reads `settings.value(page, key)` and listens to `changed`. On the graphics or sound page
   that is a branch of `apply` in `settings_engine.gd`; on the game page, `_apply_game_page` in `main.gd`.

The kinds:

- `choice`: one of its values, kept as text;
- `switch`: on or off, kept as true or false;
- `volume`: 0 to 100 percent in steps of 10, kept as a whole number;
- `preset`: never kept. It shows the first preset whose values all hold, else Custom, and choosing one sets its values;
- `language`: a language of the texts' file, kept as its code;
- `bindings`: the player's changed controls, kept as an object, and empty by default.

The screens show a row of the first five kinds with no change to them. The store keeps a row of a kind it does not know
as given. A page with a row of `bindings` or of such a kind has a screen of its own, which main adds with `add_screen`.
A new page or a new key needs no new version of the file. Only a change to what an existing key means does.

### The module contracts

The game's scripts are not measured on [the simulator's module page](../modules.md), so these contracts take its
form here. GDScript has no check of what a file may name: review holds the "must never know" lines.

**Contract — game/settings (the store)**

- **Owns:** `game/settings.gd`: reading the description and the file, the version, the check of every value, the
  backup and the verified write.
- **Exposes:**
  - `FILE`, `VERSION` and `DESCRIPTION`;
  - `pages()`, `rows(page)`, `value`, `set_value`, `set_values`, `reset_page`, `preset` and `preset_values`;
  - the signal `changed(page, key)`;
  - `path`, `saving`, `message`, `detail` and `message_page`;
  - also `KM_PER_MILE` and the static `speed(kmh, unit)`, a helper a replacement need not give;
  - for the check only, `_write_bytes(target, bytes)`, the one step that writes bytes, which a subclass may replace.
- **Depends on:** Godot's `FileAccess`, `DirAccess` and `JSON`, and `data/settings/settings.csv`.
- **Must never know:** a node, the menu, the engine's rendering or audio, the texts, the simulation or the bridge.
- **How it is replaced:** by any object with the members and the signal above, a platform's own preferences for one.
  Main, the screens and the engine's side use nothing else.
- **Enforced by:** parts A, G and I of `game/tests/settings.gd` and part J of `game/tests/controls.gd`; review.

**Contract — game/settings_engine (the engine's side)**

- **Owns:** `game/settings_engine.gd`: the audio buses, and putting the graphics and sound values into the engine.
- **Exposes:** `BUSES`, `GLOBAL` and `OWN`; the static `make_buses()`; `apply(page, key, value)`, `apply_global(store)`
  and `apply_own(store)`; `cameras`, which main sets; `asked`, `shadow_default` and `read()`.
- **Depends on:**
  - a store's `value`;
  - Godot's `Engine`, `DisplayServer`, the root window, its viewport and its scene tree's frames, and `AudioServer`;
  - the sun, environment, cameras and [interface root](menu.md#contract--gameui_layout) main supplies.
    The root takes `set_ui_scale`. The engine reports `ui_scale` and `effective_scale` through `read()`.
- **Must never know:** the file, the menu, the texts or the simulation.
- **How it is replaced:** by another applier with the same functions, giving the same values from `read()`.
- **Enforced by:** parts B, C, E, F, G and H of the settings check, which read the engine back; the screenshot run's
  read-back with a window; review.

**Contract — game/settings_menu (the screens)**

- **Owns:** `game/settings_menu.gd`: the settings' screens, that is the list of pages, each page's rows, Defaults and
  Back. A page with a screen of its own is that screen's.
- **Exposes:** `owns(screen)`, `add_screen(kind, screen)`, `open_list(focus)`, `open_page(page, focus)`, `reopen()`,
  `chosen(id)`, `stepped(id, step)`, `back()` and `message_text()`; the signal `closed`; `texts`, which main replaces
  when the language changes.
- **Depends on:**
  - a screen it was given: `open`, `chosen` and the signal `closed`;
  - the store: `pages`, `rows`, `value`, `set_value`, `reset_page`, `message`, `detail` and `message_page`;
  - the texts: `text`, `languages` and `language_name`;
  - the menu: `open`, `set_row`, `set_note` and `focused_id`.
- **Must never know:** the simulation, the bridge, the engine's values or main.
- **How it is replaced:** by other screens that give main the same functions and `closed`.
- **Enforced by:** the menu check's settings steps, parts C, E, H and J of the settings check, and part B of the
  controls check; review.

### What the checks prove

The [screen and settings checks](screen-checks.md#what-the-checks-prove) cover the file, the menus,
the engine readings and replay under changed settings.

### Performance, privacy and boundaries

- **At start:** one read and one parse of the file, and one read of the description, each in proportion to its size.
  The store sets no bound on the content it keeps, so the cost has none either.
- **Per change:** the whole file is written, read back, compared and renamed. A held arrow key repeats at the system's
  rate, and every step is a write.
- **Per frame:** the cluster converts two numbers. Layout follows changes to content, the drawing area and display scale.
- **The graphics processor:** what each setting costs it (the 3D resolution, MSAA, shadows, ambient occlusion) is not
  measured.
- **Privacy:** the file holds preferences only. It stays on the device and nothing sends it anywhere. No value is run,
  loaded or used as a path, and the language is only a column's name. A file the game cannot read is never
  overwritten or copied.
- **Boundaries:** nothing of the settings reaches sim-core, sim-server, the protocol or the bridge. No setting changes
  what the simulation computes or who is on the road, as rule 7 of [the system model](../system-model.md) requires; part
  F proves it on a replay.
