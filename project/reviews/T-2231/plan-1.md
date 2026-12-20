# T-2231 — plan 1: the Controls page

Builder: Claude Opus 5.5 (effort max), as `opus`. Stage: PLAN. Level: key (D-0160): the builder plans, Codex reviews the
plan, the builder builds it. Size m, design not needed: the page is built plain, in the settings screen's present look.

Every fact below comes from a read made in this session and is quoted as `file:line`. Paths are relative to
`driving-simulator/` unless they start with `docs/`, `project/` or `crates/`. Facts I could not read locally (the
engine's own C++ code) are listed under Assumptions, and part A of the new check proves them before anything relies on
them.

## 0. Is it still worth doing?

Yes, as written. The work-log line is `project/work/T-2231.md:11-12`. The facts behind it:

- No key or button can be changed today. The keys are constants in `game/main.gd:47-73` (`KEYS`), `game/main.gd:74-79`
  (`PAD_BUTTONS`) and `game/main.gd:82-83` (`MENU_PAD_BUTTONS`). `_bind_inputs` (`game/main.gd:602-618`) binds them once
  at start (`game/main.gd:202`).
- The triggers, the left stick and the right stick are not in the input map at all. `_read_controls` reads them raw from
  the first pad (`game/main.gd:555-572`) through `_dead` (`game/main.gd:596-599`).
- The settings store is ready for this: a kind it does not know "keeps anything but null" (`game/settings.gd:381-397`).
  The settings screen says such a row "belongs to a screen of its own" (`game/settings_menu.gd:13-14`).
- Item 7 is conditional. T-2155 is todo, so unless it lands before the build, the handoff names item 7 as left out, which
  the item allows (`project/tasks/T-2231.md:68`).

The claim was made for me by the coordinator (`project/tasks/T-2231.md:52-54`). The size m stands, and I add no
acceptance item (one is proposed in §11).

## 1. What the acceptance asks (`project/tasks/T-2231.md:61-69`), and where each item is met

| # | Item, short | Where it is built | Evidence |
|---|---|---|---|
| 1 | A Controls page lists every bound action in groups, each with its key and pad input, read from the input map | §3.1, §3.3, §3.6 | check part B |
| 2 | Choose a row, press the new key or button; a held one is refused naming its holder; Escape leaves it; fixed rows show their reason | §3.4, §3.6 | check part C |
| 3 | An analog control takes a pad axis, and its direction can be turned | §3.3, §3.6 | check part D |
| 4 | Kept in the store, applied at start; Defaults; a binding for an unknown action is ignored and stays in the file | §3.2, §3.5, §3.6 | parts E, G, H |
| 5 | A drive recorded before every binding changed replays to the same faults | nothing to build: a replay holds presses, not keys | part F |
| 6 | A new control gets its row by declaring its action; the check fails for an action with no row; the page says how | §3.1, §6 | parts B and I; the docs |
| 7 | Where T-2155's help has landed, it shows the new key | not built here (T-2155) | the handoff, unless T-2155 lands first (§9) |
| 8 | Texts in `data/text/texts.csv` under stable keys; the game's page says what the page does, where bindings are kept, how an action is added | §3.8, §6 | the texts test; the page |

## 2. Facts the design rests on

### The game today

- **The engine.** Godot 4.7 (`game/project.godot:2`, `:11`). `run.sh` runs it with HOME set to `local/godot-home`
  (`run.sh:13`, `:33`), so `user://` is under `local/`.
- **Keys.** `_bind_inputs` adds each key as an `InputEventKey` with only `physical_keycode` set
  (`game/main.gd:606-609`). It adds the pad buttons with the default device (`game/main.gd:610-613`). It adds the
  menu's pad buttons only when the engine's action lacks them (`game/main.gd:614-618`). The comment above
  `MENU_PAD_BUTTONS` says why: "the engine's ui_accept answers to no gamepad button" (`game/main.gd:80-81`).
- **`_read_controls`.**
  - Throttle, brake and steering come from action strengths (`game/main.gd:548-550`).
  - The triggers take the max with the keys (`game/main.gd:558-559`).
  - A left stick that is not zero replaces the keys' steering (`game/main.gd:560-562`).
  - The right stick's gaze rule works on the raw values, with no dead zone (`game/main.gd:563-572`).
  - `PAD_DEADZONE := 0.12` (`game/main.gd:84`) has no source written beside it.
- **The menu gate.** Nothing from the player reaches the car while the menu is open (`game/main.gd:327-329`). The
  local variable there is named `controls` (`game/main.gd:328-331`), so a member of that name would shadow it (§3.7).
- **The number keys** are read raw, `event.physical_keycode - KEY_0`, from any key press (`game/main.gd:437-443`).
  Every other key the game acts on goes through an action (`game/main.gd:425-472`).
- **Four lines name a key the player will be able to change:**
  - the replay line, "T take over" (`game/main.gd:386-387`);
  - the task line, "Tab: list" (`game/main.gd:393-394`);
  - the fault-chosen message, "T: take over" (`game/main.gd:536`);
  - the fault list's hint, "then T to take over · Tab: close" (`game/fault_list.gd:38-41`). The hint is a local
    label in `_init`, so no other file can reach it.
- **The keys' help.** `HELP` is a fixed text (`game/main.gd:42-46`) set once on the help label
  (`game/main.gd:721-732`). Making it from the map is T-2155's item 3.
- **The settings wiring.**
  - main makes the settings screen (`game/main.gd:761-762`).
  - main hands the menu's choices, Escape and steps to it by screen name: `game/main.gd:822-826`, `:868-871`,
    `:903-905`.
  - `_on_setting_changed` sends every page but `game` to `_settings_engine.apply` (`game/main.gd:918-922`).
    `apply` matches `page.key` (`game/settings_engine.gd:90-91`); nothing in that file reports an unknown key.
- **The store's source.** A store handed in by a check is used. Otherwise main opens the player's file only when it is
  the game (the root's child, no screenshots), and else keeps the defaults in memory (`game/main.gd:193-198`). So
  every other check's main runs on the default bindings, whatever the player's file holds.
- **The screenshot run** already pictures every settings page through `settings.pages()` (`game/main.gd:1007-1011`).
  It keeps its settings in memory only (`game/main.gd:9-13`).

### The menu (`game/menu.gd`)

- Rows are buttons in a box with a detail line, and a click or Enter emits `chosen(id)` (`game/menu.gd:143-164`). The
  focus neighbours come from the buttons' order (`game/menu.gd:165-172`).
- A value row shows `"< %s >"` (`game/menu.gd:205-210`), and Left and Right step it through a `gui_input` handler
  (`game/menu.gd:348`, `:351-360`).
- `_unhandled_input` emits `back` on the action `back` and marks every key and pad button handled while the menu is
  open (`game/menu.gd:269-278`). Stick motion is not marked handled.
- `WIDTH` is 560 (`game/menu.gd:21`). The rows' area scrolls beyond `ROWS_HEIGHT` 440 (`game/menu.gd:22-25`).

### The settings screen (`game/settings_menu.gd`)

- It owns every screen whose name starts with "settings" (`:31-32`).
- The list is made from `store.pages()` (`:37-44`).
- A page shows the rows of `KINDS` (`:147-152`), then Defaults and Back with the ids `defaults` and `back` (`:59-61`).
  Defaults is `store.reset_page` (`:86-88`).
- Back on a page returns to the list, on that page (`:100-104`).

### The settings store (`game/settings.gd`)

- The file is `user://settings.json` at `VERSION := 1` (`:22-23`).
- `value()` returns the stored value as it is (`:75-77`), and `set_values()` stores the value it was given
  (`:101-103`), so a Dictionary would be shared with the caller. `rows()` already deep-copies (`:63-64`).
- `reset_page` erases the page's described keys from the file and keeps any others (`:110-120`).
- `_typed_text` gives the text unchanged for a kind it does not know (`:404-410`), so the default of a `bindings`
  row would be the String "", not a Dictionary.
- A known page that is not an object is repaired with a backup (`:228-233`). A refused value is named in the log and
  stays in the file (`:290-300`).
- `_bytes()` writes with its keys sorted (`:348-349`).

### The settings description (`data/settings/settings.csv`)

- The comment names the pages "(game, graphics, sound)" (`:1-2`) and the kinds (`:12-15`).
- The provenance is at `:19-26`, the header `page,key,kind,default,values,low,medium,high` at `:27`, and the rows at
  `:28-47`.
- The reader skips a row shorter than the header (`game/settings.gd:177-178`).

### The checks that touch this

- **The texts test, `the_settings_and_their_texts`** (`crates/sim-core/tests/texts.rs:372-592`):
  - it asks every row for its two texts (`:481-483`);
  - it pins the pages, `assert_eq!(pages, ["game", "graphics", "sound"]);` (`:459`);
  - it panics on an unknown kind (`:559`);
  - its provenance rules are at `:378-411`. Its doc comment ties them to the system model's rule 8 (`:367-368`).
- **The menu check (`game/tests/menu.gd`):**
  - it pins the list, `["game", "graphics", "sound", "back"]` (`:175-176`), and loops over those three pages (`:178`);
  - `_see` refuses a shown text that begins with menu., mode., settings. or language. (`:1000-1002`);
  - every screen's line of keys must write "D‑pad" with U+2011 (`:1087-1104`);
  - part A checks the menu's actions answer to Up, Down, Enter, Space, Escape and the pad's D-pad, A and Back
    (`:108-124`).
- **The settings check (`game/tests/settings.gd`):**
  - C loops over `_store.pages()` (`:229-231`), and so does H (`:626`). H then needs a shown row value and an engine
    reading for every row (`:1118-1127`, `:1188`), which a `bindings` row has neither of. So both loops must skip the
    controls page.
  - G starts a child process with its own folder for the user's data (`:525-549`). The child is in `:590-617`.
    `_open_page` checks the list against `_store.pages()` plus Back (`:1287-1290`).
- **Input events.** Only three checks send real key or pad events: `exercise.gd`, `menu.gd` and `settings.gd` (a
  search for KEY_ and JOY_ under `game/tests`). `exercise.gd:123` parses a key event. Their pad events use device 0
  (`game/tests/settings.gd:1348-1356`).
- **Texts.** `texts.csv` has the header `key,en` (`:1`). The menu's and the settings' lines of keys write "D‑pad"
  (`:96`, `:116`).

### Documentation (rules and pages read earlier in this session)

- A new page is made with `track docs new <page> "<title>" --type reference` (`docs/tooling/documentation-rules.md:35-38`).
- A page holds at most 20,000 characters, generated blocks not counted (`documentation-rules.md:51-52`).
- A gap whose task is done gives `docs.gap.closed`, and the task that closed it rewrites the bullet
  (`documentation-rules.md:53-56`).
- `docs/driving-simulator/sim-game/README.md` measured 20,304 bytes with its generated block. Its item 15 says
  "a list of three pages" (`:57`). Its sections are "Who holds the input" (`:154`), "Adding a mode or a vehicle"
  (`:202`), "Boundaries" (`:210`) and "Known gaps" (`:218-222`). The help gap tagged T-2155 is at `:220`.
- `docs/driving-simulator/sim-game/settings.md` measured 19,033 bytes. The kinds are at `:165-175`, and line 174-175
  reads "A new page or a new key needs no new version of the file". The contracts are at `:177-226` and the checks at
  `:228-270`.
- `docs/driving-simulator/sim-vehicles/README.md:222` is a gap tagged T-2231. That page is not in my brief (§12).
- `driving-simulator/README.md`:
  - keys `:77-84`;
  - "Settings has three pages" `:89`;
  - Tab and T `:103-106`;
  - K, P and T `:108-111`;
  - the checks `:113-169`.
- `driving-simulator/docs/architecture.md:34`, `:48`, `:62` and `:117` mention keys and input. Nothing there becomes
  false: they say the client maps input, and the fault list's letters are the game's keys.

### The specs and related tasks (read earlier in this session)

- SPEC-sim-vehicles' controls table lists a clutch (analog), a lever, gear up and down, range and split, ignition and a
  held starter (`project/specs/SPEC-sim-vehicles.md:359-372`). A unit's own controls are shown while a modifier is held
  (`:515-527`).
- T-2155 (todo), item 3: the HELP "is made from the same map or removed".
- T-2153 (todo): "a profile per device kept in the settings store … a clash between two mappings shown".

## 3. The design

### 3.1 One declared list: `data/settings/controls.csv` (new)

**Why a data file.** The brief asks for the list to move out of `main.gd` into a module of its own. The settings
description is data read by a small module (`data/settings/settings.csv` → `game/settings.gd`). The controls follow the
same shape: `controls.csv` is read by `game/controls.gd`. Adding a control is then a row and its text, with no change to
the page's code (item 6).

**Columns:** `action,group,kind,keys,pad,pair,fixed`.

- `action`: the input map's action name, which the game's code reads. The names stay as they are today.
- `group`: the heading the page shows the action under. The page shows groups in the order they first appear.
- `kind`:
  - `button`: pressed or not. It takes a key or a pad button.
  - `axis`: a strength from 0 to 1. It takes a key, a pad button, or a stick's or trigger's direction.
- `keys`: the default keys, by Godot's key names, separated by `;`. A name such as "Kp Enter" holds a space, and no
  name holds a `;`.
- `pad`: the default pad input. It is a button name or an axis name with its direction, or empty. Names and indices:

  | Inputs | Names |
  |---|---|
  | Buttons 0–20 | `a b x y back guide start left_stick right_stick left_shoulder right_shoulder dpad_up dpad_down dpad_left dpad_right misc1 paddle1 paddle2 paddle3 paddle4 touchpad` |
  | Axes 0–5, each with `+` or `-` | `left_x left_y right_x right_y trigger_left trigger_right` |

  `controls.gd` maps each name to its JOY_BUTTON_* or JOY_AXIS_* constant explicitly, not by counting.
- `pair`: for an axis action, the action that is the other direction of the same axis. Choosing a stick direction for
  one half sets the opposite direction on the other half, so steering turns as one control.
- `fixed`: empty for a control the player can change; otherwise the key of the reason it cannot change.
  - `back`: Escape and the pad's Back always lead one step back, and out of listening.
  - `menu`: the menu's own moves, so the menu can always be reached.
  - `number`: the number keys choose an exercise by its number.
- An action whose name starts with `ui_` is the engine's own. The game adds its declared pad input when the action
  lacks it and takes nothing away, as `game/main.gd:614-618` does today. It declares no keys; the engine's own keys
  stay.

**The rows (35).** Every default is today's binding. Source: `game/main.gd:47-83` and `:548-572`.

```
action,group,kind,keys,pad,pair,fixed
accelerate,driving,axis,W;Up,trigger_right+,,
brake,driving,axis,S;Down,trigger_left+,,
steer_left,driving,axis,A;Left,left_x-,steer_right,
steer_right,driving,axis,D;Right,left_x+,steer_left,
handbrake,driving,button,Space,a,,
selector_up,gears,button,R,dpad_up,,
selector_down,gears,button,F,dpad_down,,
indicate_left,lights,button,Q,left_shoulder,,
indicate_right,lights,button,E,right_shoulder,,
hazard,lights,button,H,dpad_left,,
lights,lights,button,L,x,,
wipers,lights,button,I,dpad_right,,
horn,lights,button,G,b,,
look_left_shoulder,looks,button,Z,,,
look_left_mirror,looks,button,X,,,
look_centre_mirror,looks,button,C,,,
look_right_mirror,looks,button,V,,,
look_right_shoulder,looks,button,B,,,
look_stick_left,looks,axis,,right_x-,look_stick_right,
look_stick_right,looks,axis,,right_x+,look_stick_left,
look_stick_up,looks,axis,,right_y-,look_stick_back,
look_stick_back,looks,axis,,right_y+,look_stick_up,
change_view,looks,button,O,y,,
reset,drive,button,Backspace,,,
fault_list,drive,button,Tab,start,,
save_replay,drive,button,K,,,
play_replay,drive,button,P,,,
take_over,drive,button,T,,,
exercise_number,drive,button,0;1;2;3;4;5;6;7;8;9,,,number
back,menu,button,Escape,back,,back
ui_up,menu,button,,dpad_up,,menu
ui_down,menu,button,,dpad_down,,menu
ui_left,menu,button,,dpad_left,,menu
ui_right,menu,button,,dpad_right,,menu
ui_accept,menu,button,,a,,menu
```

**Three new actions in the map**, so every input the game reads goes through it:

- **The right stick's four looks** (`look_stick_*`). The old gaze rule (`game/main.gd:563-572`) is kept as it is. It
  now reads the four actions' raw strengths, so the right stick's looks can be changed too.
- **The number keys**, as one fixed action, `exercise_number`. Their row shows why they cannot change, and a digit
  given to another action is refused, naming it.

**The comment.** It says who reads the file, the columns, how to add a control and the provenance:

- Source: main.gd's bindings before T-2231, on 2026-12-08;
- Licence: values written for this project;
- Date;
- Grade: D, a design choice (the keys a player had).

**Groups: six, one more than the five the acceptance names.** The five are driving, gears and engine, lights and
signals, looks and views, the menu and pause (`project/tasks/T-2231.md:62`). The sixth, `drive`, holds restart, the
fault list, the two replay keys, take over and the exercise's number. Folding those six into "the menu and pause" would
put twelve unlike rows under one heading. The group is one column of data, so the reviewer can ask for the fold and it
costs one edit per row (§12, question 3).

### 3.2 Where the bindings are kept: the store, one setting of a new kind

- **The setting.** `data/settings/settings.csv` gets the row `controls,bindings,bindings,,,,,`. The page comes last in
  the list.
- **The comment** gains the kind:
  > bindings: the controls page's, an object of the player's changed bindings by action, read by game/controls.gd;
  > its page is a screen of its own (game/controls_menu.gd); its default is empty, the defaults being in
  > data/settings/controls.csv.

  The pages' list in `:1-2` becomes four.
- **The shape in `user://settings.json`:**

  ```json
  "controls": {
    "bindings": {
      "horn": {"keys": ["J"]},
      "accelerate": {"pad": "left_y-"},
      "steer_left": {"pad": "right_x+"}, "steer_right": {"pad": "right_x-"},
      "retired_action": {"keys": ["N"]}
    }
  }
  ```

  - An action's entry holds only the parts the player changed: `keys` (a list of key names) and `pad` (one input
    name). A missing part reads as the declared default.
  - A part set back to its default leaves the entry, and an empty entry leaves the object. A later change to a default
    then reaches every player who never changed that control, the store's own rule (`game/settings.gd:1-5`).
- **The store changes (`game/settings.gd`):**
  - `_accepts`: `"bindings": return held is Dictionary`.
  - `_typed_text`: `"bindings": return {}`.
  - `value()` and `set_values()` deep-copy a Dictionary or Array, so no caller shares the store's data.
  - Nothing else changes. A `bindings` value that is not an object is refused, reads as `{}`, is named in the log and
    stays in the file until the next change (`:290-300`). A `controls` page that is not an object goes through the
    damaged-page repair (`:228-233`).
- **No new file version.** The store already keeps nested objects, so T-2153's per-device mappings can go into the same
  page as another key or a nested part, with no version change. That is `settings.md:174-175`'s rule.
- **Validation (in `controls.gd`, not the store).** A part of an entry that controls.gd refuses reads as that part's
  default, with one warning at start, and stays in the file. Refused are:
  - keys that are not a list of known key names;
  - a `pad` that is not a known name, or an axis on a button action;
  - any entry for a fixed action.

  Hand-edited clashes (two actions given the same key) are applied as stored and named in the log. The page itself can
  never make one.
- **Unknown actions.** An action the game no longer declares is never added to the map; it is warned about at start and
  copied through on every change, so it stays in the file (item 4).

### 3.3 `game/controls.gd` (new, about 200 lines): the declaration, the input map, the names

It is a RefCounted, made by main or handed to main by a check, as the store is. Its API:

- `Controls.new(declaration := DECLARATION)` reads the CSV the way the store reads its description:
  `get_csv_line`, columns by the header's names, comment lines skipped (`game/settings.gd:156-191`).
- `actions()` gives the declared rows in order: `{action, group, kind, keys, pad, pair, fixed}`.
  `action(name)` gives one row.
- `DEADZONE := 0.12`, with its source beside it: main.gd's `PAD_DEADZONE` before T-2231, which had none
  (`game/main.gd:84`); grade D.
- `bind(bindings: Dictionary, warn := false)` builds the input map:
  - A game action (not `ui_`) is added when missing. An axis action's dead zone is `DEADZONE`.
  - Its events are made from the stored parts, else the declared parts:
    - keys: `InputEventKey` with `physical_keycode`, as today (`game/main.gd:606-609`);
    - pad buttons: `InputEventJoypadButton` with device -1;
    - axes: `InputEventJoypadMotion` with axis and value ±1.0, device -1.
  - If the events differ from what the map holds, the action's events are erased and added again, and then
    `Input.action_release(action)` runs, so no action stays held after a change (§3.4 says when that matters).
  - A `ui_` action gains its declared pad input only when `InputMap.event_is_action` says it lacks it, as today.
  - With `warn`, refused parts, unknown actions and clashes are named in the log once.
- `input_names(action)` gives the names of the action's events, read from `InputMap.action_get_events`: key names by
  `OS.get_keycode_string`, pad inputs by the names above. These names are what the store keeps and what the clash rule
  compares.
- `input_text(action, texts)` is the row's value, read from the map: the keys joined by ", ", then " · ", then the pad
  inputs by their texts. A side with nothing shows `settings.controls.none`. Example: "W, Up · Right trigger".
- `key_text(action)` gives the first key's name from the map (for "T take over"), else the first pad input's text.
- `heard_name(event, kind)` gives the name of a heard event, or "" when it cannot be named:
  - a key: by `physical_keycode`, else `keycode`; modifiers are ignored;
  - a pad button: one of the 21 names;
  - a stick: one of the 12 axis directions, and only for an axis action.
- `holder(name, action)` gives the declared action that holds the input `name` in the drive. That is any action that is
  not `ui_` (`back` included), other than `action` and its pair, whose `input_names` (read from the map) include
  `name`. The `ui_` actions are the menu's: they are not in the drive, so an input they hold is free for a drive action
  (Enter for the horn, for example).
- `change(bindings, action, event)` returns `{bindings, refused, holder}`:
  - `refused` is "fixed", "unknown", "held" or "".
  - A key replaces the action's keys (one key after a change: a limit, §10).
  - A pad input replaces its pad input.
  - An axis direction on an action with a pair also gives the pair the opposite direction of the same axis, and the
    clash rule then judges both halves.
  - The result keeps every unknown action's entry, and drops any part equal to its default.
- `defaults(bindings)` returns only the unknown actions' entries (what Defaults keeps).

`controls.gd` knows nothing of the simulation, of the menu, or of the store's file. It reads only its declaration, and
touches only `InputMap`, `Input` (to release) and `OS` (names).

### 3.4 Listening for the new input: `game/menu.gd`

**Added:**

- `signal heard(id: String, event: InputEvent)`. `event` is null when the player left the row as it was.
- `listen(id, motion := false)` and `listening() -> String`. `open()` and `close()` end any listening.
- `_input(event)`, while listening on a visible menu. It runs before the GUI, so Up, Down, Enter and the D-pad do not
  move the focus or choose a row:
  - Escape, the pad's Back (the action `back`) or a mouse click gives `heard(id, null)`.
  - A key press that is not an echo, a pad button press, or, when `motion`, a stick or trigger past
    `HEARD_MOTION := 0.5` gives `heard(id, event)`. Listening ends before the signal, so the page decides whether to
    listen again.
  - Every key, pad button and mouse button is marked handled. A stick moved on a button row is ignored, and as today
    it is not marked handled.
- Two row options:
  - `plain`: the value shows without "< >" and Left and Right do not step it. `set_row` writes the plain text, and
    `_add_value` does not connect `_step`.
  - `section`: a heading label above the row's button, inside the row's box, so the scroll brings it into view with
    its first row.

**Unchanged:** `_unhandled_input`, its `back`, and its swallowing of keys and buttons when not listening.

**Why the release does not matter.** A Button emits `pressed` when Enter or A is released (the engine's default action
mode). So listening begins after the press that chose the row, and a release is never heard. If the player binds Enter
to the horn, the swallowed press means the following release cannot press the row again. Part C proves this
(assumption 3 below).

### 3.5 The page: `game/controls_menu.gd` (new, about 180 lines)

A RefCounted holding `store`, `texts`, `menu`, `controls` and `message: Callable` (the settings screen's
`message_text`), with `PAGE := "controls"`, `KEY := "bindings"` and `signal closed`. It connects `menu.heard` to
`heard`.

**`open(focus := "")`** shows the screen `"settings.controls"`:

- one row per declared action, in order. The row's id is `action:<name>`, since `back` is both an action and the
  page's own Back row. Each row has:
  - title: `control.<name>`;
  - value: `input_text`, plain;
  - section: `control.group.<group>`, on the group's first row;
  - detail: `control.fixed.<reason>`, for a fixed action;
- then Defaults (`settings.defaults`, `settings.controls.defaults.what`) and Back (`menu.back`);
- the heading `settings.controls`;
- the note: the store's message, then the listening or refusal text;
- the line of keys `settings.controls.keys`, which writes "D‑pad" with U+2011.

**`chosen(id)`:**

- **Back** emits `closed`.
- **Defaults:** `kept := controls.defaults(bindings)`. When `kept` is empty, `store.reset_page(PAGE)`, so the key leaves
  the file as on every other page. Otherwise `store.set_value(PAGE, KEY, kept)`. Then the rows refresh.
- **A fixed row** puts its reason in the note.
- **Any other row** starts listening: `menu.listen(id, kind == "axis")`. The row shows `settings.controls.press`, and
  the note shows `settings.controls.listening` or `.listening_axis`, with `{action}`.

**`heard(id, event)`:**

- **null:** listening ends, and the row and the note show their state again.
- **Otherwise:** `controls.change(store.value(PAGE, KEY), action, event)`.
  - **Refused:** the note says why, and listening goes on (`menu.listen` again). The texts are
    `settings.controls.held`, with `{input}` and `{action}` naming the holder by its title, or
    `settings.controls.unknown`.
  - **Accepted:** `store.set_value(PAGE, KEY, result.bindings)`. The store saves and emits `changed`, and main rebinds
    the map synchronously (§3.7). The rows then refresh from the map, so the row shows what the map now holds.

**`back()`** emits `closed`. Escape while listening never gets here: the menu takes it in `_input`.

**`stepped`** does nothing.

### 3.6 The seam in the settings screen: `game/settings_menu.gd`

- `add_screen(kind, screen)` keeps a screen by the kind of row it shows, and connects its `closed` to
  `open_list(_page)`, so Escape lands on the list, on the Controls row.
- `open_page(page, focus)`: when one of the page's rows has a kind with a screen, that screen opens instead of the rows
  of `KINDS`.
- `reopen`, `chosen`, `stepped` and `back` go to that screen while its page is shown.
- Nothing else changes. `owns()` already covers "settings.controls" (`:31-32`), so main's routing
  (`game/main.gd:822-826`, `:868-871`, `:903-905`) needs no change.

### 3.7 `game/main.gd`

**Removed:**

- `KEYS`, `PAD_BUTTONS`, `MENU_PAD_BUTTONS`, `PAD_DEADZONE`, `_dead` and `_bind_inputs` (`:47-84`, `:596-618`);
- the raw pad reads (`:555-572`).

**Added:**

- `const Controls = preload("res://controls.gd")` and `const ControlsMenu = preload("res://controls_menu.gd")`.
- `var controls: RefCounted = null`, a check may hand one in. `_ready` makes `Controls.new()` when it is null, as for
  the store (`:196-198`), and calls `controls.bind(settings.value(ControlsMenu.PAGE, ControlsMenu.KEY), true)` where
  `_bind_inputs()` was (`:202`).
- The local `controls` in `_physics_process` (`:328-331`) becomes `held`, so the member is not shadowed.

**`_read_controls`:**

- throttle and brake: `Input.get_action_strength`;
- steering: `Input.get_axis("steer_left", "steer_right")`;
- the five look keys, as now;
- the gaze: x is the raw strength of `look_stick_right` minus that of `look_stick_left`, y is `look_stick_back` minus
  `look_stick_up`. The rule at `:566-572` itself is kept word for word.

**Behaviour changes, stated in the docs:**

- Steering now adds the keys' and the stick's halves (right − left), where a stick that was not zero used to replace
  the keys (`:560-562`). It differs only while both steer at once.
- Every pad drives (device -1), where the buttons were device 0 and the axes the first pad.

**The number keys:** `if event.is_action_pressed("exercise_number")`, then `event.physical_keycode - KEY_0` as now
(`:438-443`). The same keys act, but now through the one list.

**`_on_setting_changed`:** a branch for page `controls` calls `controls.bind(...)`, then refreshes the lines that name
keys.

**`_build_hud`:**

- after `_settings_menu` (`:761-762`), `_controls_menu = ControlsMenu.new(settings, texts, _menu, controls)`;
- `_controls_menu.message = _settings_menu.message_text`;
- `_settings_menu.add_screen("bindings", _controls_menu)`.

**The relabel (`:933-934`)** also sets `_controls_menu.texts`.

**The lines that name a key read it from the map with `controls.key_text`:**

- the replay line (`:386-387`), the task line (`:393-394`) and the fault-chosen message (`:536`);
- the fault list's hint, through a setter in `fault_list.gd` (`set_keys(take_over, close)`), when that file is mine
  to change (§12, question 2).

**The screenshot run.** After the loop at `:1009-1011`, which already gives `menu-settings-controls.png`, it saves:

- `menu-settings-controls-end.png`: the focus on Back, the end of the list scrolled into view;
- `menu-settings-controls-listening.png`: listening on Accelerate;
- `menu-settings-controls-refused.png`: G heard for Accelerate, refused, naming the Horn.

All of these are in memory (`:196`): the refusal changes nothing, and listening ends before the menu closes.

### 3.8 Texts (`data/text/texts.csv`)

The keys are stable, and the wording is fixed at the build.

- **The page:**
  - `settings.controls` and `settings.controls.what`: the list row, asked by `texts.rs:469-472`;
  - `settings.controls.keys`: the line of keys, writing "D‑pad" with U+2011;
  - `settings.controls.press`;
  - `settings.controls.listening` and `.listening_axis`, each with `{action}`;
  - `settings.controls.held`, with `{input}` and `{action}`;
  - `settings.controls.unknown`, with `{input}`;
  - `settings.controls.none`;
  - `settings.controls.defaults.what`.
- **Each action:** `control.<action>` (35).
- **Each group:** `control.group.<group>` (6).
- **Each reason:** `control.fixed.<back|menu|number>` (3).
- **Each pad input:** `control.button.<name>` (21) and `control.axis.<axis>.<plus|minus>` (12).
- **Wording rules.**
  - Titles are kept short enough that title and value never overlap. Part B measures every row.
  - The `ui_` rows have short titles ("Menu up"), since the engine's own events may make their values long.
  - No text uses a word of `CLAIMS` (`texts.rs:21`).
  - "D‑pad" is always written with U+2011, as the D-pad rule asks (`texts.rs:213-220`).
- **Key names.** They are the engine's English names ("Space", "Backspace"), not translated: a limit (§10).
- **`data/text/README.md`** gets one bullet for `control.<...>`, beside the menu and settings bullets (`:14`, `:16`).

### 3.9 What the later work adds, with nothing to undo here

- **The vehicles' new controls** (SPEC-sim-vehicles `:359-372`): each adds one row to `controls.csv` and its texts. Its
  task reads the action. A clutch is `axis` and gets the axis capture for free; the starter is a held button, the
  ignition a press. The modifier-held unit controls (`:515-527`) would need chords: their own task (§10).
- **T-2155**: the help builds its lines from `controls.input_text` and `key_text`, the same map, and refreshes on
  `changed`.
- **T-2153**: device profiles go into the same page as a new key, or a nested part per device, with no file version.
  The clash display it asks for can use `holder()`.

## 4. The order of work: tests first

Each step names the check that must go red before the code and green after it. Every command runs through
`nix develop --command …` from the repository's root, one command per call, with its exit code captured.

1. **The texts test, red.** In `crates/sim-core/tests/texts.rs`:
   - add `the_controls_and_their_texts` (§5.2);
   - change the pages' assertion to `["game", "graphics", "sound", "controls"]`;
   - give the kind `bindings` its arm, and skip its per-row texts.

   Run `cargo test -p sim-core --test texts`: red (no `controls.csv`, no controls page, no texts).
2. **The Godot checks, red.**
   - Write `game/tests/controls.gd` and `controls.tscn` with parts A to M (§5.1).
   - Edit `game/tests/menu.gd` and `game/tests/settings.gd` (§5.3).

   Run the controls check: red at B, since no Controls page exists. Part A runs before any main and must be green
   here: it proves the engine's behaviour (§8). If A is red, I stop and write `QUESTION.md` instead of building on a
   false assumption.
3. **The data.** Write `data/settings/controls.csv`, the `settings.csv` row and its comment, and the texts. Run the
   texts test: green.
4. **The store.** In `game/settings.gd`: the kind `bindings` and the deep copies. Run the settings check: still green.
   Its C and H skip the controls page, and its I covers the store's edges.
5. **`game/controls.gd`.**
6. **`game/main.gd`'s input side:**
   - remove the constants;
   - bind through `controls`;
   - `_read_controls` from the actions;
   - the number keys through `exercise_number`;
   - the `controls` branch.

   Run the smoke, exercise, menu and settings checks. They must stay green on the default bindings: the map holds the
   same keys and buttons as before, and the menu check's part A proves its own.
7. **`game/menu.gd`:** listening, `plain` rows, `section` headings.
8. **The page:** `game/controls_menu.gd`, `add_screen` in `game/settings_menu.gd`, and main's wiring.
9. **The lines that name a key:** main's three, and the fault list's hint if allowed.
10. **The screenshot run's three new pictures.**
11. **The checks, green:**
    - the controls check (all parts), then menu, settings, smoke, exercise, instruments, district, stop_sign and
      exercise_change;
    - `cargo test -p sim-core --test texts`.

    Every exit code goes in the handoff.
12. **The pictures**, only through the guarded `shots.sh` (timeout 600000 ms; at most three runs a turn). I look at
    every changed picture with Read: the settings list and the four new controls pictures.
13. **The documentation** (§6), with the docs lint on every page I write.
14. **The handoff:** `track docs touch`, then `track log … --kind done` with the what, how it was verified and what
    was skipped. The driver takes it to the external review.

## 5. The checks

### 5.1 The new check: `game/tests/controls.gd` and `controls.tscn`

It runs without a screen, through the real bridge and server, with real key, pad-button and stick events parsed into
Godot's input routing. It follows `tests/settings.gd`'s frame:

- `--run-dir`, refusing a used folder (`:88-98`);
- `LocalHome.inside()` (`:71-73`);
- `_until`, `_expect` and `_finish` (`:1378-1417`);
- the store on `files/settings.json`;
- the restart child (`:525-549`, `:590-617`).

It prints `CONTROLS OK …` and exits 0, or `CONTROLS FAIL …` and exits 1 (also on a stalled step). It has its own
`_press(key)` and `_release(key)`, because two steps need a key held across frames.

| Part | What it proves | Item |
|---|---|---|
| A | **The engine as relied on**, before any main exists. The map's actions now are the engine's own (snapshot kept for B). On a probe action with a key and an axis, dead zone 0.12: a key press gives strength 1; axis 0.56 gives 0.5 (±1e-6) and raw 0.56; releasing the key while the axis holds leaves the axis's strength (the max over events); axis 0 gives 0. After erasing and re-adding a held action's events, `Input.action_release` leaves it not held, also once its key is released. A pad event of device 0 and of device 3 both match a device -1 event. Every default key name, and every key the check binds, round-trips through `OS.find_keycode_from_string` and `OS.get_keycode_string`. A parsed stick event moves an action's strength. | groundwork (§8) |
| B | **The page against the map.** The page opens from the main menu with real keys: Settings, then Controls. Its rows are the declared actions in order, then Defaults and Back, and the six headings stand on their groups' first rows. The game's actions in the map (the map's actions minus A's snapshot) are exactly the declared actions that are not `ui_`. Each `ui_` row is an engine action. A probe action added to the map is reported by the check's own comparison as "has no row", so the comparison can fail; once the probe is erased it passes. An event added to the horn directly in the map shows on the reopened page, so the row reads the map, not the file or the declaration. Some rows are checked against literal English texts ("W, Up · Right trigger"). Fixed rows show their reason as the detail. Every one of the 33 pad input names has its text and round-trips to its event. No row's title runs into its value: the title's width plus a gap stays within the value label's left edge, measured after layout. The panel fits the 1280×720 window. | 1, 6 |
| C | **Keys and buttons** (real events). Lights gets J, a free key: the store and the file hold it, the row shows "J · X", and in a drive a J press switches `sim.lights()` while L no longer does. Lights then hears G: refused, the note names the Horn, listening goes on, Escape leaves it, and the store and file are unchanged. Escape on Wipers leaves the page open with the focus on Wipers. Wipers gets `left_stick`, a free pad button. The Horn hears pad `y`: refused, naming Change view. The pad's Back cancels. Exercise number is fixed: no listening, its reason shown. Enter heard for the Horn is accepted (Enter is only the menu's), and its release does not start listening again. **Nothing stays held:** (a) Up is captured for Accelerate while Up is held through the change and released after it; (b) W is held while the pause menu opens, Accelerate is moved to another key, then W is released. Each time, after the menu closes, Accelerate's strength is 0 for 60 frames and the drive's throttle stays 0. | 2 |
| D | **Axes.** Accelerate, then the stick pushed up past half: its pad is `left_y-`. In a drive, `left_y` at -0.56 gives a throttle of 0.5 (±1e-3), and -0.05 gives 0. Steer left, then the stick pushed right: the pair turns, steer_left becomes `left_x+` and steer_right `left_x-`, and `left_x` at +0.56 gives steering of -0.5. Brake, then `right_x-`: refused, naming the right stick's look. The Horn ignores a moved stick and keeps listening; Escape. An axis row also takes a key: steer_left takes N, and the pair's keys are untouched. | 3 |
| E | **Defaults** with no unknown entry. Every declared action's events are the declaration's again, the rows show them, and `controls.bindings` has left the file. | 4 |
| F | **The replay.** A drive in the district is recorded with real keys (accelerate, steer, an indicator, the lights), saved with K, and its state read the way `tests/settings.gd:1262-1273` does. Through the pause menu, all 28 changeable actions get a new key and a new pad input through the page. The order is worked out so that no change ever clashes, with one spare button as a stopover where the changes form a cycle. The saved replay is then played with the new play key and reaches the same tick, pose, faults, finish and road users near, field by field, with the floats exact. Taking over with the new key, the new accelerate key drives and W does nothing. The three lines of main and the fault list's hint name the new keys. | 5, 2 |
| G | **Kept between runs.** An unknown action's entry is seeded into a copy of the file. A child process (`--restart`, `--user-dir`) whose main is the root's child opens it, binds, and prints `CONTROLS RESTART {json}`: every declared action's input names, the unknown action absent from the map, and the file's bytes unchanged. The parent finds the child's map equal to its own. Another change through the page keeps the unknown entry. Defaults then keeps only it. | 4 |
| H | **The store's edges**, on files of its own: `bindings` not an object (reads `{}`, warned, kept until a change); `controls` not an object (repaired with a backup); refused parts read as defaults and stay in the file; a fixed action's entry is ignored; a hand-made clash is applied and named; `value()` and `set_values()` deep-copy. | 4 |
| I | **Adding a control.** A copy of `controls.csv` with one added row (an axis action `probe_clutch`, key J) and a copy of the texts with its title go to a second main through `controls` and `texts`. The map holds the action, the page shows its row in its group, B's comparison passes, and the page changes its key, all with no change to the page's code. | 6 |
| M | **The player's own file:** the player's `user://settings.json`, its backup and its temporary files are as they were before the run. | safety |

The check runs with `--quit-after` about 12000; the exact figure is set at the build. Its line in
`driving-simulator/README.md`, beside the settings check's:

```
mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/controls.XXXXXX")" && ./run.sh --headless --log-file "$run/controls.log" res://tests/controls.tscn --quit-after 12000 -- --run-dir="$run"
```

### 5.2 The texts test: `crates/sim-core/tests/texts.rs`

**New: `the_controls_and_their_texts`.** It reads `data/settings/controls.csv` when it runs, as `:374-376` does.

- **The file's shape:**
  - no double quote;
  - Source, Licence, Date (YYYY-MM-DD) and Grade in the comment, as at `:378-411`;
  - columns found by name, every row the header's length.
- **Names and values:**
  - action names unique, written `[a-z_]+`;
  - groups never split, and pinned: `["driving", "gears", "lights", "looks", "drive", "menu"]`;
  - kind `axis` or `button`;
  - fixed empty, `back`, `menu` or `number`;
  - a `ui_` action is fixed `menu` and has no keys;
  - every other fixed action has keys.
- **Pairs.** Only on axis actions; mutual; the default pad inputs are the same axis in opposite directions.
- **Pad inputs.** An axis input only on an axis action. Every pad name used has its text: `control.button.<n>` or
  `control.axis.<a>.<plus|minus>`.
- **Defaults never clash.** No key in two non-`ui_` actions' defaults; no pad input in two.
- **Texts:**
  - `control.<action>`, `control.group.<group>` and `control.fixed.<reason>` all present;
  - the page's texts present with their placeholders: `{action}` in the listening texts and `.held`, and `{input}`
    in `.held` and `.unknown`.

**Changed in `the_settings_and_their_texts`:**

- the pages' assertion at `:459` becomes `["game", "graphics", "sound", "controls"]`;
- the per-row texts at `:481-483` are skipped for kind `bindings`;
- the kinds' match gains `"bindings" => assert_eq!(row[default], "", …)`.

### 5.3 Edits to the two existing Godot checks

**`game/tests/menu.gd`:**

- the list literal at `:175-176` gains "controls";
- the loop at `:178` walks it too, so `_see`, `_chosen_row_shows` and `_keys_keep_dpad` cover the page;
- `_see` refuses the prefix `control.` too (`:1000-1002`);
- "three pages" becomes four (`:9`, `:261`).

**`game/tests/settings.gd`:**

- C (`:231`) and H (`:626`) skip the page `controls`, with a comment pointing at `tests/controls.gd` E and G;
- the comment on `_pad` (`:1348`), "(device 0, as the game binds its buttons)", says the game binds every pad.

Nothing else changes, and every other assertion stands.

## 6. Documentation

**`docs/driving-simulator/sim-game/controls.md` (new).** Made with
`track docs new docs/driving-simulator/sim-game/controls.md "Controls" --type reference`. It holds the detail:

- In short;
- how it behaves (numbered, tagged T-2231);
- the limits;
- the declaration's columns;
- how the input map is built (dead zone, devices, `ui_` actions, release);
- the file's shape and refusals;
- adding a control, step by step;
- the contracts of `controls.gd`, `controls_menu.gd`, the menu's listening and the settings screen's `add_screen`;
- what the check proves;
- Performance, Authorization and privacy, Boundaries;
- known gaps;
- Where.

**`docs/driving-simulator/sim-game/README.md`.** This page is near its limit, so it gets compact items only:

- item 15 (`:57`) says four pages;
- one item: what the Controls page does, where bindings are kept (`controls.bindings` in `user://settings.json`), and
  that a control is added by declaring it in `data/settings/controls.csv` with its text, with the detail on
  controls.md (item 8);
- "Who holds the input" (`:154`) gains the listening rule;
- "Adding a mode or a vehicle" (`:202`) gains a line for a control;
- Boundaries (`:210`) gains a line;
- "Where" (`:224`) gains the new files;
- Known gaps keeps T-2155's help gap at `:220`, which already says the help is not made from the bound keys.

Before the edit I measure the characters with the generated blocks left out. If it would pass 20,000, a sentence moves
to controls.md.

**`docs/driving-simulator/sim-game/settings.md`** (about 900 characters of room):

- the kind `bindings` in the kinds (`:165-175`);
- `add_screen` in the settings screen's contract (`:177-226`);
- one line in what the checks prove, pointing at the controls check (`:228-270`).

**`driving-simulator/README.md`:**

- after the keys (`:77-84`), one sentence: these are the defaults, and Settings → Controls lists and changes every
  control;
- "three pages" (`:89`) becomes four, with the controls named;
- the check's line and comment under the checks (`:113-169`).

**Not changed:** `driving-simulator/docs/architecture.md`. Lines `:34`, `:48`, `:62` and `:117` stay true.

## 7. Files

**New:**

- `driving-simulator/data/settings/controls.csv`
- `driving-simulator/game/controls.gd`
- `driving-simulator/game/controls_menu.gd`
- `driving-simulator/game/tests/controls.gd` and `driving-simulator/game/tests/controls.tscn`
- `docs/driving-simulator/sim-game/controls.md`
- the `.uid` files Godot writes on import, which are tracked like the others

**Changed:**

- `driving-simulator/game/main.gd`, `game/menu.gd`, `game/settings_menu.gd`, `game/settings.gd`
- `driving-simulator/game/fault_list.gd`, only if allowed (§12)
- `driving-simulator/data/settings/settings.csv`, `data/text/texts.csv`, `data/text/README.md`
- `driving-simulator/crates/sim-core/tests/texts.rs`
- `driving-simulator/game/tests/menu.gd`, `game/tests/settings.gd`
- `driving-simulator/README.md`
- `docs/driving-simulator/sim-game/README.md`, `docs/driving-simulator/sim-game/settings.md`

**Not touched:**

- `crates/sim-core`'s source, `sim-server`, `sim-protocol` and `godot-bridge`;
- every recorded drive;
- `overview.md`;
- every file of another session.

## 8. Assumptions about the engine, which part A proves first

I could not read Godot 4.7's source locally. Each assumption has a check in part A, and a red A stops the build with a
`QUESTION.md`; nothing is built on top of a red A.

1. **Strength.** An action's strength is the max over its events. An axis event's strength is rescaled past the dead
   zone, as `_dead` did: (|v| − dz) / (1 − dz). Its raw strength is |v| in its direction, with no dead zone. The gaze
   rule needs the raw strength. Fallback, if A fails: `controls.gd` computes the strengths from the map's events and
   the devices' state, and the check tests that function instead. That is a bigger change, so I would raise it first.
2. **Release.** `Input.action_release(action)` clears an action's held state, including state held by an event that
   was erased.
3. **When a Button presses.** A Button emits `pressed` on the release of Enter or A, so listening starts after the
   press that chose the row. Nothing breaks if it is otherwise, since a release is never heard. Part C proves that
   Enter bound to the Horn does not start listening again.
4. **Devices.** A map event of device -1 matches every device.
5. **Key names.** `OS.find_keycode_from_string` and `OS.get_keycode_string` round-trip every key the declaration and
   the check use.
6. **Parsed stick events.** A stick event parsed by a check moves action strengths. The old raw `get_joy_axis` reads
   could not be driven by a check this way, so this change also makes the pad's axes testable.

## 9. Item 7 and T-2155

T-2155 is todo. At the build I read its state again:

- **Not done:** the handoff names item 7 as left out, as the item allows. HELP stays the fixed text, and the existing
  gap at `docs/driving-simulator/sim-game/README.md:220` already says it is not made from the bound keys.
- **Done:** the check gains one step. After a change, the help shows the new key with no other step, because it reads
  the same map.

## 10. Left out, and why

- **The help block (HELP).** It is T-2155's item 3; item 7 covers it.
- **Devices, wheels, pedals, shifters, curves, force feedback, per-device profiles.** They belong to T-2153, which the
  store's nesting is ready for (§3.2).
- **A second key after a change.** Changing a control's key replaces its keys with one. Defaults brings both back.
  Stated as a limit.
- **Key names.** They are the engine's US-layout names, by physical key, in English. Stated as a limit.
- **Modifier chords** (SPEC-sim-vehicles `:515-527`): the vehicles' tasks.
- **Mouse buttons as controls, and unbinding a control.** Not asked. A click while listening cancels; it binds nothing.
- **Declaring the vehicles' controls now.** Their tasks declare them with the code that reads them.
- **Showing a clash on the page.** The page cannot make one. A hand-edited clash is applied and logged. T-2153 asks for
  a shown clash between device mappings.
- **Two pads both drive (device -1).** Stated as a limit, and as a change from device 0 and the first pad.
- **Keys and the stick steering at once.** They now add, where the stick used to replace the keys. Stated as a change.
- **The sixth group.** Stated in §3.1 and asked in §12.

## 11. Performance, authorization and privacy, boundaries

**Performance.**

- Binding is about 35 actions with one to ten events each, at start and once per change: microseconds.
- The page builds about 43 rows when it opens. A change updates the rows in place through `set_row`, with no rebuild.
- Each physics tick reads about ten action strengths, where it read four plus six raw axes before.
- The file grows by at most a few kilobytes.
- Nothing runs per frame that did not before.

**Authorization and privacy.**

- No new data leaves the machine. The file is the player's own, under `user://`, and holds key and button names, not
  personal data.
- Hand-edited content is checked by type and name before use. A refused part reads as its default and is never
  executed, never used as a path, and never shown raw.
- No new surface: no network, no new file.

**Boundaries.**

- `controls.gd` owns the declaration, the input map's making and the inputs' names. It uses only the engine's
  `InputMap`, `Input` and `OS`.
- `controls_menu.gd` owns the page. It uses the store's `value`, `set_value` and `reset_page`, `controls.gd`, the menu's
  `open`, `set_row`, `set_note`, `listen` and `heard`, and the texts.
- `settings_menu.gd` gains one seam, `add_screen(kind, screen)`, by which any later kind with a screen of its own plugs
  in.
- `settings.gd` gains the kind `bindings`. The file format and version are unchanged.
- `main.gd` composes: it makes `Controls`, binds at start and on `changed`, and reads the actions.
- The simulation is untouched: a replay holds presses, which part F proves.
- The game's scripts are not measured as modules (`docs/driving-simulator/modules.md:33-34`). `main.gd` shrinks by
  about 60 lines.

**A proposed acceptance item, not added.** "The game's own lines that name a changeable key (the replay line, the task
line, the fault-chosen message, the fault list's hint) show the key bound now (evidence: part F)." I add it at the build
if the reviewer agrees.

## 12. Questions for the coordinator (none blocks the plan review)

1. **The vehicles page's gap.** `docs/driving-simulator/sim-vehicles/README.md:222` is tagged T-2231 and will give
   `docs.gap.closed` once T-2231 is done (`documentation-rules.md:53-56`). The page is not in my brief. A proposed
   rewrite, with whatever tag the planning session prefers:
   > The controls to come have no key in the game yet: each declares its action in data/settings/controls.csv with the
   > task that reads it, and the controls page then lists it and lets the player change it.
2. **`game/fault_list.gd:38-41`** is not named in my brief. With a five-line setter it names the bound keys. Without
   it, the hint keeps "T" and "Tab", and I add a gap bullet.
3. **The sixth group, `drive`** (restart, the fault list, the replays, take over, the exercise number), or fold it into
   "the menu and pause"? I recommend six.
4. **Item 7:** named as left out in the handoff while T-2155 is not done (§9).
5. **Optional:** `docs/driving-simulator/modules.md:33-34` and the system model's list of checks could name the
   controls check. Neither is in my brief, so I leave them unless told otherwise.

## 13. To read again before the first edit (HOLD-BUILD)

- The hold is lifted: T-2150 approved, and T-2203's build and review ended. Also T-2155's state.
- Every line quoted in §2, read again in `game/main.gd`, `game/menu.gd`, `game/settings_menu.gd`, `game/settings.gd`,
  `game/fault_list.gd`, `data/settings/settings.csv`, `data/text/texts.csv`, `crates/sim-core/tests/texts.rs`
  (including `check_shape` at `:71-113` and the D-pad rule at `:213-220`), `game/tests/menu.gd` and
  `game/tests/settings.gd`. T-2203 may have moved them.
- The two pages' character counts without generated blocks.
- `git status` for these paths, so I touch no file another session is editing.
