# T-2231 — plan 3: the Controls page

**Who does what.** The builder is Claude Opus 5.5 at effort max, working as `opus`. Stage: PLAN, round 3. The
reviewer is Codex gpt-6-astra at max (`RULES-SIM.md:14`).

**Level: key.** D-0160's table has a key task's plan written by Fable 5.2 and reviewed by Codex
(`project/decisions/D-0160.md:123-125`). Its thinking stage as a session of its own is step 4 of its order of work
(`:185-187`). This lane follows its brief instead: the builder writes the plan, Codex reviews it, and the builder builds
it.

**Size and design.** The task is size m. No design is needed: the page is built plain, in the settings screen's present
look.

**Sources.** Every fact below comes from a read made in this session, quoted as `file:line`. Paths are relative to
`driving-simulator/` unless they start with `docs/`, `project/`, `project-tracker/` or `driving-simulator/`, which are
from the repository's root. The lane's rules, cited as `RULES-SIM.md`, are in
`.git/claude-handover-2026-12-06/driving-simulator/lanes/`. The engine's own C++ code could not be read locally. What
I assume about it is listed in §8, and part A of the new check proves those assumptions before anything relies on
them.

## 0. Is it still worth doing?

Yes, as written. The work-log line is `project/work/T-2231.md:11-12`. The facts behind it:

- **No key or button can be changed today.** The bindings are three constants:
  - `KEYS` (`game/main.gd:47-73`);
  - `PAD_BUTTONS` (`game/main.gd:74-79`);
  - `MENU_PAD_BUTTONS` (`game/main.gd:82-83`).

  `_bind_inputs` (`game/main.gd:602-618`) binds them once at start (`game/main.gd:202`).
- **The pad's axes are not in the input map.** `_read_controls` reads the triggers, the left stick and the right stick
  raw from the first pad (`game/main.gd:555-572`), through `_dead` (`game/main.gd:596-599`).
- **The settings store is ready for a new kind.** A kind it does not know "keeps anything but null"
  (`game/settings.gd:381-397`), and the settings screen says such a row "belongs to a screen of its own"
  (`game/settings_menu.gd:13-14`).
- **Item 7 is conditional.** T-2155 is still todo, so unless it lands before the build, the handoff names item 7 as
  left out. The item allows that (`project/tasks/T-2231.md:68`).

The coordinator made the claim for me (`project/tasks/T-2231.md:52-54`). The size m stands, and I add no acceptance item
(one is proposed in §11).

## 1. What the acceptance asks (`project/tasks/T-2231.md:61-69`), and where each item is met

| # | Item, short | Where it is built | Evidence |
|---|---|---|---|
| 1 | A Controls page lists every bound action in six groups (driving, gears and engine, lights and signals, looks and views, the drive and its replays, the menu and pause), each with its key and pad input, read from the input map | §3.1, §3.3, §3.5 | check part B |
| 2 | Choose a row, then press the new key or button; one another action holds is refused, naming that action; Escape leaves the row; fixed rows show their reason | §3.3, §3.4, §3.5, §3.6 | parts C, D and H |
| 3 | An analog control takes a pad axis, and its direction can be turned | §3.3, §3.5 | parts D and I |
| 4 | Kept in the store and applied at start; Defaults; a binding for an action the game no longer has is ignored and stays in the file | §3.2, §3.5 | parts E, G and J |
| 5 | A drive recorded before every binding changed replays to the same faults | nothing to build: a replay holds controls and presses, not keys (§2) | part F |
| 6 | A new control gets its row by declaring its action; the check fails for an action with no row; the game's page says how | §3.1, §6 | parts B and K; the docs |
| 7 | Where T-2155's help has landed, it shows the new key | not built here (T-2155) | the handoff, unless T-2155 lands first (§9) |
| 8 | The texts are in `data/text/texts.csv` under stable keys; the game's page says what the page does, where bindings are kept and how an action is added | §3.8, §6 | the texts test; the page |

Item 1 is quoted as the coordinator amended it at 22:20Z on 2026-12-08 (`project/tasks/T-2231.md:56`, `:62`). The work
log gives the reason (`project/work/T-2231.md:17-18`).

## 2. Facts the design rests on

### The game today

- **The engine.** Godot 4.7.2 (`README.md:49`; `game/project.godot:2`, `:11`). `run.sh` runs it with HOME set to
  `local/godot-home` for every run (`run.sh:13`, `:33`), so the player and every check share one `user://` folder.
- **How the bindings are made today:**
  - each key is an `InputEventKey` with only `physical_keycode` set (`game/main.gd:606-609`);
  - the pad buttons have the default device (`game/main.gd:610-613`);
  - the menu's pad buttons are added only when the engine's action lacks them (`game/main.gd:614-618`), because "the
    engine's ui_accept answers to no gamepad button" (`game/main.gd:80-81`).
- **How `_read_controls` reads them.** It makes eleven action queries: four strengths (`game/main.gd:548-550`), the
  five look keys (`:552-554`), and the handbrake and the horn (`:573-574`). It also lists the connected pads (`:555`)
  and reads five raw axes of the first: two triggers, the left stick's x, the right stick's x and y (`:558-565`).
  - The triggers take the max with the keys (`:558-559`).
  - A left stick that is not zero replaces the keys' steering (`:560-562`).
  - The right stick's gaze rule works on the raw values, with no dead zone (`:563-572`).
  - `PAD_DEADZONE := 0.12` (`:84`) has no source written beside it.
- **The menu gate.** Nothing from the player reaches the car while the menu is open (`game/main.gd:327-329`). The local
  variable there is named `controls` (`:328-331`), so a member of that name would shadow it.
- **The number keys** are read raw, as `event.physical_keycode - KEY_0` from any key press (`game/main.gd:437-443`).
  Every other key the game acts on goes through an action (`:425-472`).
- **Four lines name a key the player will be able to change:**
  - the replay line, "T take over" (`game/main.gd:386-387`);
  - the task line, "Tab: list" (`:393-394`);
  - the fault-chosen message (`:536`);
  - the fault list's hint, which is a local label in `_init` with no setter (`game/fault_list.gd:38-41`).

  The first two are written on every frame, in `_process` (`game/main.gd:383-394`).
- **`HELP` is fixed.** It is a fixed text (`game/main.gd:42-46`), set once on its label (`:721-732`). Making it from
  the map is T-2155's item 3.
- **The replay file.**
  - Where K saves and P plays: `REPLAY_FILE := "user://replays/last.replay"`, "Godot's per-user data folder"
    (`game/main.gd:36-37`).
  - K writes it through the bridge, and P reads it (`game/main.gd:462-468`).
  - The bridge creates the folder and overwrites the file (`crates/godot-bridge/src/lib.rs:205-218`).
  - `vehicles_folder` is the pattern for a path a check redirects: "A check may point it at a folder of its own"
    (`game/main.gd:116-117`).
- **Who the store belongs to.** A store handed in by a check is used. Otherwise main opens the player's file only when
  it is the game, and keeps the defaults in memory when it is not (`game/main.gd:193-198`). That isolates the settings,
  but not the replay file.
- **The settings wiring.**
  - main makes the settings screen (`game/main.gd:761-762`) and routes the menu's choices, Escape and steps to it by
    screen name (`:822-826`, `:868-871`, `:903-905`).
  - `_on_setting_changed` sends every page but `game` to `_settings_engine.apply` (`:918-922`). That function matches
    `page.key` (`game/settings_engine.gd:90-91`) and reports no unknown key.
- **The screenshot run** already pictures every settings page through `settings.pages()` (`game/main.gd:1007-1011`).
  It keeps its settings in memory only (`:9-13`).
- **The fault list.**
  - It pauses the drive when it opens (`game/main.gd:444-448`, `:477-478`). The pause menu and the list are never open
    together (`docs/driving-simulator/sim-game/README.md:170-171`).
  - Its rows are an `ItemList`, and choosing one replays the drive from 3 s before that fault
    (`game/fault_list.gd:25-31`; `game/main.gd:529-536`). When it has rows, it selects the first and takes the focus
    (`game/fault_list.gd:65-68`).
  - While it holds the focus, the engine's `ui_up`, `ui_down` and `ui_accept` move and choose in it, Enter and the
    pad's A among them (`docs/driving-simulator/sim-game/README.md:162-164`). The focused list sees an event before
    main's `_unhandled_input` does.
  - Main's `_unhandled_input` checks no list for any command, so every command still acts while the list is open,
    unless the focused list took the event first (`game/main.gd:424-472`). Escape, Tab or Start close the list
    (`:431-436`, `:444-449`). Restart, P and T close it first, and K saves (`:458-472`). The list's own hint names
    Enter, T and Tab (`game/fault_list.gd:39`).
  - With the list open and focused, a real P key still reaches the game (`game/tests/exercise.gd:108-123`), since the
    list takes no typed search (`game/fault_list.gd:28-29`). No check presses a real Tab while the list holds the
    focus (a search for `KEY_TAB` under `game/tests`). The menu check opens and closes the list with Start just after
    a drive starts (`game/tests/menu.gd:748-759`). It opens the list with Tab, adds a row, gives the list the focus and
    closes it with Escape (`:353-365`).

### The menu (`game/menu.gd`)

- **Rows.** A row is a button in a box with a detail line, and Enter or a click emits `chosen(id)` (`:143-164`). The
  focus neighbours come from the buttons' order (`:165-172`).
- **Values.** A value row shows `"< %s >"` (`:205-210`). Left and Right step it through a `gui_input` handler
  (`:348`, `:351-360`).
- **Input.** `_unhandled_input` emits `back` on the action `back`. While the menu is open it marks every key and pad
  button handled (`:269-278`), but not stick motion.
- **Size.** `WIDTH` is 560 (`:21`). The rows' area scrolls beyond `ROWS_HEIGHT`, which is 440 (`:22-25`).

### The settings screen (`game/settings_menu.gd`)

- It owns every screen whose name starts with "settings" (`:31-32`).
- The list is made from `store.pages()` (`:37-44`).
- A page shows the rows of `KINDS` (`:147-152`), then Defaults and Back with the ids `defaults` and `back` (`:59-61`).
  Defaults is `store.reset_page` (`:86-88`), and Back returns to the list, on that page (`:100-104`).

### The store (`game/settings.gd`)

- **File and version.** `user://settings.json`, `VERSION := 1` (`:22-23`).
- **Sharing.** `value()` returns the stored value as it is (`:75-77`) or the row's default (`:78`). `set_values()`
  stores the value it was given (`:101-103`). So a Dictionary, kept or default, would be shared with the caller.
  `rows()` already deep-copies (`:63-64`).
- **Defaults.** `reset_page` erases the page's described keys and keeps any others (`:110-120`).
- **Unknown kinds.** `_typed_text` gives the text unchanged for a kind it does not know (`:404-410`), so a `bindings`
  row's default would be the String "".
- **Damage.** A known page that is not an object is repaired, with a backup (`:228-233`, `:273-287`). A refused value
  is named in the log and stays in the file (`:290-300`).
- **Every change writes the whole object.** It is sorted (`:348-349`), then written as one verified replace:
  - write `.new`;
  - read it back and compare;
  - rename (`:303-330`).

  The page says so, and sets "no bound … on the file's size or on how long a write takes"
  (`docs/driving-simulator/sim-game/settings.md:142-153`).

### The settings description (`data/settings/settings.csv`)

- The comment names the pages "(game, graphics, sound)" (`:1-2`), the kinds (`:12-15`) and the provenance (`:19-26`).
- The header is `page,key,kind,default,values,low,medium,high` (`:27`), and the rows are at `:28-47`.
- The reader skips a row shorter than the header (`game/settings.gd:177-178`).

### A replay holds controls, not keys

- `Input`, the simulation's input for one tick, is pedals, steering, held controls, where the driver looks, and
  presses (`crates/sim-core/src/input.rs:11-40`).
- The build id hashes only:
  - sim-core's and road-network's `src/` Rust files and manifests;
  - the workspace's manifest and lock file;
  - the build script;
  - the compiler's version (`crates/sim-core/build.rs:37-54`).

  GDScript, data files and `crates/sim-core/tests/` are outside it. So this change keeps every recorded replay playable,
  where "A replay plays only in the build that recorded it" (`README.md:110-111`).

### The checks that touch this

- **The texts test, `the_settings_and_their_texts`** (`crates/sim-core/tests/texts.rs:372-592`):
  - asks every row for its two texts (`:481-483`);
  - pins `["game", "graphics", "sound"]` (`:459`);
  - panics on an unknown kind (`:559`);
  - checks the provenance (`:378-411`), the system model's rule 8 (`:367-368`).
- **The menu check (`game/tests/menu.gd`):**
  - it pins the settings' list (`:175-176`) and walks those three pages (`:178`);
  - `_see` refuses a shown text beginning with menu., mode., settings. or language. (`:1000-1002`);
  - every screen's line of keys must write "D‑pad" with U+2011 (`:1087-1104`);
  - part A checks the menu's actions against their keys and buttons (`:108-124`).
- **The settings check (`game/tests/settings.gd`):**
  - parts C (`:229-231`) and H (`:626`) loop over `_store.pages()`. H needs a shown row value and an engine reading
    for every row (`:1118-1127`, `:1188`), which a `bindings` row has neither of.
  - G starts a child process with its own folder for the user's data (`:525-549`, `:590-617`).
  - D finds a common tick for the recording and the live state like this:
    - it brings the car to a stand;
    - it opens the pause menu and proves the drive stands;
    - only then does it save and read the state (`:414-427`).

    F then finds the replay's end at that tick (`:480-481`).
- **Real input events.** Only three checks send them: `exercise.gd`, `menu.gd` and `settings.gd` (a search for
  `parse_input_event` under `game/tests`). Their pad events use device 0 (`game/tests/settings.gd:1348-1356`).
- **A focused list in a check.** The menu and exercise checks open the list, add rows of their own and give it the
  focus (`game/tests/menu.gd:359-362`; `game/tests/exercise.gd:111-115`). Choosing a row with no fault behind it is
  safe: the bridge gives -1 for a fault it does not hold (`crates/godot-bridge/src/lib.rs:529-531`), so main replays
  from the attempt's start (`game/main.gd:530`).
- **One existing check writes the player's replay.** `game/tests/rewind_finish.gd:231` saves to `_main.REPLAY_FILE`.
  That is outside this task (§12, answer 6).
- **A check that never ends** exits 0 at `--quit-after`, so its printed OK line is the evidence (`README.md:171`).
- **There is no `Cargo.toml` at the repository's root.** The simulator's own is `driving-simulator/Cargo.toml`, and its
  README runs cargo from that folder with `--manifest-path` (`README.md:56-60`).

### Texts

- `texts.csv` has the header `key,en` (`:1`).
- The menu's line of keys (`:96`) and the settings' line of keys (`:116`) both write "D‑pad".

### Documentation rules and pages

- **Starting a page.** A new page starts from its type's template: `track docs new <page> "<title>" --type <type>`. It
  keeps that type's level-2 headings in order, with other headings between them as the page needs
  (`docs/tooling/documentation-rules.md:35-36`, `:45-46`). A reference page's are "What it covers" and "Reference"
  (`project-tracker/packages/core/test/docids.test.ts:83`), as `settings.md` has them (`:20`, `:29`).
- **Size.** A page stays within 20,000 characters, generated blocks and references' paths not counted
  (`documentation-rules.md:51`).
- **Gaps.** A gap whose task is done gives `docs.gap.closed`, and the task that closed it rewrites the bullet (`:53-56`).
- **After writing.** A page is recorded with `track docs touch` and checked with `track check` (`:38-39`). The docs lint
  is one step of `npm run verify`, and it runs alone as `node --import tsx scripts/docs-lint.ts` from
  `project-tracker`, inside nix develop for Vale (`docs/tooling/tracker/docs-lint.md:35-36`, `:63-67`). Its prose rules
  are at most 35 words a sentence and 120 a paragraph, no history phrase, and every acronym spelled out (`:50-51`).
- **Measurements.** "A claim of speed or cost comes with the command that measured it, the machine and the date"
  (`docs/driving-simulator/system-model.md:170-171`).
- **Plan verdicts.** A `build` verdict is logged on the task's work log before the first edit
  (`docs/tooling/reviews.md:151-152`).
- **Fields.** A task's fields, `links.code` and `links.tests` among them, are set with `track set`
  (`docs/tooling/reference/track.md:272-281`). A test path is written bare
  (`docs/tooling/tracker/test-references.md:39-40`).
- **The game's capability page** (`docs/driving-simulator/sim-game/README.md`) measured 20,304 bytes with its generated
  block; characters are measured at the build. These parts change:
  - item 15 says "a list of three pages" (`:57`);
  - item 17 says that "On a page, Left and Right or the D-pad change the value" (`:59`);
  - its sections "Who holds the input" (`:154`), "Adding a mode or a vehicle" (`:202`) and "Boundaries" (`:210`);
  - "Known gaps" (`:218-222`), whose T-2155 help gap is at `:220`.
- **The settings page** (`docs/driving-simulator/sim-game/settings.md`) measured 19,033 bytes. These parts change:
  - the kinds, which say a row of another kind "needs a screen of its own" (`:165-175`);
  - the settings screen's contract (`:213-226`);
  - the checks: H is "Defaults on each page" (`:248`).
- **The vehicles' page** (`docs/driving-simulator/sim-vehicles/README.md:222`) has a gap tagged T-2231, on a page
  outside my brief.
- **`driving-simulator/README.md`** names the keys (`:77-84`) and "Settings has three pages" (`:89`). It also says that
  "Left and Right change a value" (`:91-92`). It names Tab and T (`:103-106`) and K, P and T (`:108-111`), and lists the
  checks (`:113-169`).
- **`driving-simulator/docs/architecture.md`.**
  - Line `:117` says "its letters are the game's keys (P, T, the switches)". After this change P and T are only the
    defaults, so the line needs that qualification.
  - Lines `:33-34`, `:48-49`, `:62-63` and `:64-65` stay true: the game holds the keys and the input mapping, the
    number keys stay fixed, and the menu chooses the player's settings, never what the simulation computes.

### The specs and related tasks (read earlier in this session)

- SPEC-sim-vehicles' controls table lists:
  - a clutch (analog), a lever, gear up and down;
  - range and split;
  - ignition and a held starter (`project/specs/SPEC-sim-vehicles.md:359-372`).
- A unit's own controls show while a modifier is held (`:515-527`).
- T-2155 (todo), item 3: the HELP "is made from the same map or removed".
- T-2153 (todo): "a profile per device kept in the settings store … a clash between two mappings shown".

## 3. The design

### 3.1 One declared list: `data/settings/controls.csv` (new)

**Why a data file.** The brief asks for the list to move out of `main.gd` into a module of its own. The settings
description already works this way: data read by a small module (`data/settings/settings.csv` → `game/settings.gd`).
The controls follow it: `controls.csv` is read by `game/controls.gd`. A new control is then a row and its text, with no
change to the page's code (item 6).

**Columns:** `action,group,kind,keys,pad,pair,fixed,in_list`.

- **`action`** is the input map's action name, which the game's code reads. Today's names are kept.
- **`group`** is the heading the action stands under. Groups show in the order they first appear.
- **`kind`** is one of two:
  - `button`: pressed or not. It takes a key or a pad button.
  - `axis`: a strength from 0 to 1. It takes a key, a pad button, or a stick's or trigger's direction.
- **`keys`** are the default keys, by Godot's key names, separated by semicolons. A name may hold a space ("Kp
  Enter"), and none holds a semicolon.
- **`pad`** is the default pad input, or empty. `controls.gd` maps each name to its JOY_BUTTON_* or JOY_AXIS_* constant
  one by one, not by counting:
  - one of 21 buttons, 0 to 20: `a b x y back guide start left_stick right_stick left_shoulder right_shoulder
    dpad_up dpad_down dpad_left dpad_right misc1 paddle1 paddle2 paddle3 paddle4 touchpad`;
  - or one of 6 axes, 0 to 5, then `+` or `-`: `left_x left_y right_x right_y trigger_left trigger_right`.
- **`pair`**, on an axis action, names the action for the other direction of the same axis. Taking a direction for one
  half gives the other half the opposite direction, in the same change, so steering turns as one control.
- **`fixed`** is empty for a control the player can change. Otherwise it holds the key of the reason it cannot change:
  - `back`: Escape and the pad's Back always lead one step back, and out of listening;
  - `menu`: the menu's own moves stay as they are, so the menu can always be reached;
  - `number`: the number keys choose an exercise by its number.
- **`in_list`** is `yes` on a command the player gives while the fault list is open and holds the focus, and empty
  elsewhere. These are the ones that close the list or keep its drive: the list's own key, Escape, restart, K, P and
  T (`game/main.gd:431-436`, `:444-449`, `:458-472`; the list's hint, `game/fault_list.gd:39`). Such a command may not
  take an input the focused list moves or chooses with (§3.6).
- **An action whose name starts with `ui_` is the engine's own.** The game adds its declared pad input when the action
  lacks it and takes nothing away, as `game/main.gd:614-618` does today. It declares no keys: the engine's own keys
  stay.

**The rows (35).** Every default is today's binding, from `game/main.gd:47-83` and `:548-572`.

```
action,group,kind,keys,pad,pair,fixed,in_list
accelerate,driving,axis,W;Up,trigger_right+,,,
brake,driving,axis,S;Down,trigger_left+,,,
steer_left,driving,axis,A;Left,left_x-,steer_right,,
steer_right,driving,axis,D;Right,left_x+,steer_left,,
handbrake,driving,button,Space,a,,,
selector_up,gears,button,R,dpad_up,,,
selector_down,gears,button,F,dpad_down,,,
indicate_left,lights,button,Q,left_shoulder,,,
indicate_right,lights,button,E,right_shoulder,,,
hazard,lights,button,H,dpad_left,,,
lights,lights,button,L,x,,,
wipers,lights,button,I,dpad_right,,,
horn,lights,button,G,b,,,
look_left_shoulder,looks,button,Z,,,,
look_left_mirror,looks,button,X,,,,
look_centre_mirror,looks,button,C,,,,
look_right_mirror,looks,button,V,,,,
look_right_shoulder,looks,button,B,,,,
look_stick_left,looks,axis,,right_x-,look_stick_right,,
look_stick_right,looks,axis,,right_x+,look_stick_left,,
look_stick_up,looks,axis,,right_y-,look_stick_back,,
look_stick_back,looks,axis,,right_y+,look_stick_up,,
change_view,looks,button,O,y,,,
reset,drive,button,Backspace,,,,yes
fault_list,drive,button,Tab,start,,,yes
save_replay,drive,button,K,,,,yes
play_replay,drive,button,P,,,,yes
take_over,drive,button,T,,,,yes
exercise_number,drive,button,0;1;2;3;4;5;6;7;8;9,,,number,
back,menu,button,Escape,back,,back,yes
ui_up,menu,button,,dpad_up,,menu,
ui_down,menu,button,,dpad_down,,menu,
ui_left,menu,button,,dpad_left,,menu,
ui_right,menu,button,,dpad_right,,menu,
ui_accept,menu,button,,a,,menu,
```

**Why only these are `in_list`.** Main's `_unhandled_input` checks no list for any command, so every command still acts
while the list is open, unless the focused list took the event first (`game/main.gd:424-472`). The switches, the
selector and the view act on a drive the list has paused (`:477-478`), and the defaults already share the list's
inputs: the D-pad is the selector's, the hazard's and the wipers' as well as the menu's (`:75-78`, `:82-83`). The
column marks only the commands that serve the open list, so that its rule changes nothing the game does today. `back`
is fixed, so its `yes` only states a fact. The number keys also act while the list is open (`:438-443`), but they serve
no list, and they are fixed too.

**Five new actions in the map**, so that every input the game reads goes through it:

- **The right stick's four looks:** `look_stick_left`, `look_stick_right`, `look_stick_up` and `look_stick_back`. The old
  gaze rule (`game/main.gd:563-572`) stays word for word, reading their raw strengths, so the right stick's looks can be
  changed too.
- **The number keys** as one fixed action, `exercise_number`. Its row shows why the digits cannot change, and a digit
  given to another action is refused, naming it.

**The comment.** It says who reads the file, what the columns mean and how to add a control. Then the provenance:

- Source: main.gd's bindings before T-2231, on 2026-12-08;
- Licence: values written for this project;
- Date;
- Grade: D, a design choice (the keys a player had).

**Groups: the six of the first item** (`project/tasks/T-2231.md:62`), in its order. Their keys in `controls.csv` are
`driving`, `gears`, `lights`, `looks`, `drive` and `menu`. Each heading is a text, `control.group.<key>` (§3.8):

- `driving`: "Driving";
- `gears`: "Gears and engine";
- `lights`: "Lights and signals";
- `looks`: "Looks and views";
- `drive`: "The drive and its replays", for restart, the fault list, the two replay keys, take over and the exercise's
  number. The heading cannot be taken for the first group's, "Driving";
- `menu`: "The menu and pause".

A heading is data, so the owner changes one with one edit of `texts.csv`.

### 3.2 Where the bindings are kept: the store, one setting of a new kind

**The setting.** `data/settings/settings.csv` gets the row `controls,bindings,bindings,,,,,`, so the page comes last in
the list. The comment's list of pages (`:1-2`) becomes four, its sentence on the texts the test asks for (`:4-6`) says
that a `bindings` row has none, and the kinds (`:12-15`) gain one:

> bindings: the controls page's, an object of the player's changed bindings by action, read by game/controls.gd; its
> page is a screen of its own (game/controls_menu.gd); its default is empty, since the defaults are in
> data/settings/controls.csv.

**The shape in `user://settings.json`:**

```json
"controls": {
  "bindings": {
    "horn": {"keys": ["J"]},
    "accelerate": {"pad": "left_y-"},
    "steer_left": {"pad": "left_x+"}, "steer_right": {"pad": "left_x-"},
    "retired_action": {"keys": ["N"]}
  }
}
```

- An action's entry holds only the parts the player changed: `keys`, a list of key names, and `pad`, one input name.
  A missing part reads as the declared default.
- A part set back to its default leaves the entry, and an empty entry leaves the object. So a default changed later
  reaches every player who never changed that control: the store's own rule (`game/settings.gd:1-5`).

**What the store changes (`game/settings.gd`):**

- `_accepts`: `"bindings": return held is Dictionary`.
- `_typed_text`: `"bindings": return {}`.
- `value()` returns a deep copy of a Dictionary or Array, kept or default.
- `set_values()` keeps a deep copy, so no caller shares the store's data or a row's default.

Nothing else changes:

- A `bindings` value that is not an object is refused. It reads as `{}`, is named in the log, and stays in the file until
  the next change (`:290-300`).
- A `controls` page that is not an object is repaired, with a backup (`:228-233`).
- The file keeps version 1. A new key needs no new version (`docs/driving-simulator/sim-game/settings.md:173-175`), and
  T-2153's per-device mappings can be another key or a nested part of this page.

**What `controls.gd` checks when it reads the file.** These parts are refused: they read as the declared default, are
named once in the log at start, and stay in the file:

- `keys` that is not a list of known key names;
- a `pad` that is not a known name, or an axis on a button action;
- any entry for a fixed action.

A clash two hand edits make is applied as stored and named in the log. The page itself can never make one (§3.3).

**An action the game no longer declares** is never added to the map. It is named at start, and copied through every
change, so it stays in the file (item 4).

### 3.3 `game/controls.gd` (new, about 220 lines): the declaration, the input map, the names, the clash rule

A RefCounted. main makes it, or a check hands one to main, as with the store.

**Reading the declaration.**

- `Controls.new(declaration := DECLARATION)` reads the CSV as the store reads its description: `FileAccess` and
  `get_csv_line`, columns by the header's names, comment lines skipped (`game/settings.gd:156-191`).
- `actions()` gives the declared rows in order, each `{action, group, kind, keys, pad, pair, fixed, in_list}`.
  `action(name)` gives one.
- `DEADZONE := 0.12`, with its source beside it: main.gd's `PAD_DEADZONE` before T-2231, which had none
  (`game/main.gd:84`); grade D.
- `LIST_MOVES := ["ui_up", "ui_down", "ui_left", "ui_right", "ui_page_up", "ui_page_down", "ui_home", "ui_end",
  "ui_accept", "ui_select"]`. These are the engine's actions with which a focused `ItemList` moves its selection or
  chooses a row, and with which the viewport moves the focus away from it.
  - It is a superset on purpose. Part A reports which of them the focused fault list takes in this engine, and the rule
    keeps all ten, so that an engine update cannot open a clash. The cost is a limit: a list command cannot take Home,
    End, Page Up, Page Down or an input the engine gives `ui_select` (§10).
  - `ui_focus_next` and `ui_focus_prev` are not in it, since Tab is the list's own default key. Part A proves that the
    list's default keys and buttons reach main through the focused list. No check has pressed Tab there yet, so Tab is
    the one in doubt (§2; §4 step 2).

**`resolved(bindings) -> {inputs, warnings}`** is pure: it touches no engine state. It gives each declared action its
input names: the stored parts where valid, the declared parts otherwise. It also lists the warnings: refused parts,
fixed actions' entries, unknown actions, and clashes in either context of §3.6. Part J tests it without touching the
map.

**`bind(bindings, warn := false)`** builds the input map from `resolved`:

- A game action (not `ui_`) is added when missing, and an axis action's dead zone is `DEADZONE`.
- When its events differ from what the map holds, they are erased and added again, and then
  `Input.action_release(action)` runs, so no action stays held after a change. The events are:
  - keys: `InputEventKey` with `physical_keycode`, as today;
  - pad buttons: `InputEventJoypadButton`, device -1;
  - axes: `InputEventJoypadMotion`, value ±1.0, device -1.
- A `ui_` action gains its declared pad input only when `InputMap.event_is_action` says it lacks it, as today.
- With `warn`, the warnings go to the log once.

**Naming inputs.**

- `input_names(action)`: the names of the action's events, read from `InputMap.action_get_events`. Keys are named by
  `OS.get_keycode_string` of their `physical_keycode`, else of their `keycode`, as the engine's own events may set
  only the latter. Pad inputs are named by the names in §3.1.
- `input_text(action, texts)`: the row's value, read from the map. The keys are joined by ", ", then " · ", then the pad
  inputs by their texts. A side with nothing shows `settings.controls.none`. An example is "W, Up · Right trigger".
- `key_text(action)`: the first key's name from the map, else the first pad input's text.
- `heard_name(event, kind)`: the name of a heard event, or "" when it cannot be named:
  - a key, by `physical_keycode`, else `keycode`, with modifiers ignored;
  - a pad button, as one of the 21;
  - a stick or trigger, as one of the 12 axis directions, and only for an axis action.

**`change(bindings, action, event) -> {bindings, refused, input, holder}`.** The clash rule judges the bindings as they
would be after the change.

1. A name that cannot be heard is refused as `unknown`, and a fixed action as `fixed`.
2. It makes the result: a deep copy of `bindings` with the change applied.
   - A key replaces the action's keys. One key after a change is a limit (§10).
   - A pad button replaces its pad input.
   - An axis direction replaces its pad input. When the action has a pair, the pair's pad input becomes the opposite
     direction of the same axis, in the same result.
3. It lists the inputs the change brings: the heard one on the action, plus the opposite one on the pair for a pair
   move.
4. **The drive.** For each of those inputs in turn, the heard one first, it looks at every other declared action outside
   `ui_` (`back` included), with the inputs it would have in the result. That is `resolved(result)`, which equals the
   map for every action the change does not touch. If one holds the input, the change is refused as `held` (the heard
   input) or `held_pair` (the pair's), naming that input and that action. Nothing changes: not the store, not the
   file, not the map.
   - `ui_` actions are the menu's, not the drive's, so an input they hold is free for a drive action, such as Enter
     for the horn.
   - A clash a hand edit made elsewhere does not block a change that does not bring its input.
5. **The open fault list.** When the action is `in_list`, the heard input is also looked up among the events the live
   map gives the `LIST_MOVES` actions. If one holds it, the change is refused as `held_list`, naming the input and that
   action's row, and again nothing changes. An `in_list` action is a button, so it has no pair.
6. Parts equal to their default are dropped, and unknown actions' entries are kept.

So there is no exemption for the pair, and every refusal names the input that clashes:

- steer_left hearing D is refused through `held`, because steer_right keeps D in the result;
- a button the pair holds is refused the same way;
- steer_left hearing `left_x+` is accepted, because the result gives steer_right `left_x-`, and nothing else holds
  either;
- the heard input is judged first: steer_left hearing `right_x+` is refused through `held`, naming `look_stick_right`,
  which holds `right_x+` itself;
- with Accelerate moved to `left_y-`, steer_left hearing `left_y+` is refused through `held_pair`. `left_y+` is free,
  but its pair would take `left_y-`, which Accelerate holds. The note names the pair's input, the pair and the holder;
- the list's own key hearing Enter is refused through `held_list`, naming Enter and the `ui_accept` row, since no drive
  action holds Enter;
- take-over hearing Down is refused too, but through `held`, naming Brake, since the drive's rule is judged first;
- the pad's A is the handbrake's as well as `ui_accept`'s (`game/main.gd:75`, `:82-83`). So the list's key hearing A
  meets `held_list` only once the handbrake has another button. The D-pad is the same, with the selector, the hazard
  and the wipers.

**`defaults(bindings)`** returns only the unknown actions' entries: what Defaults keeps.

**What it may use.** `controls.gd` knows nothing of the simulation, the menu or the store's file. It uses only:

- `FileAccess` for its declaration;
- `InputMap`;
- `Input`, to release;
- `OS`, for key names.

### 3.4 Listening for the new input: `game/menu.gd`

**What is added:**

- `signal heard(id: String, event: InputEvent)`. `event` is null when the player left the row as it was.
- `listen(id, motion := false)` and `listening() -> String`. `open()` and `close()` end any listening.
- `_input(event)`, while listening on a visible menu. It runs before the GUI, so no key, button or stick moves the focus
  or chooses a row:
  - Escape, the pad's Back (the action `back`) or a mouse click gives `heard(id, null)`.
  - A key press that is not an echo, or a pad button press, gives `heard(id, event)`. So does, when `motion`, a stick or
    trigger moved past `HEARD_MOTION := 0.5`.
  - Listening ends before the signal, so the page decides whether to listen again.
  - Every key, pad button, mouse button and stick event is marked handled. A stick moved on a button row is heard by
    nothing and moves nothing.
- **Settling.** After an input is heard or listening is cancelled, the menu also swallows that input's way back:
  - the release of the key or button;
  - the stick's motion on that device and axis, until it is back within 0.2 of rest.

  So a captured Enter's release cannot press the row again, and a captured stick's return cannot move the focus,
  whatever the engine's button mode or its menu actions on the sticks.
- **Two row options:**
  - `plain`: the value shows without "< >", and Left and Right do not step it. `set_row` writes the plain text, and
    `_add_value` does not connect `_step`.
  - `section`: a heading label above the row's button, inside the row's box. The scroll then brings it into view with
    its row.

**What is unchanged:** `_unhandled_input`, its `back`, and its swallowing of keys and buttons when not listening.

### 3.5 The page and its seam

**`game/controls_menu.gd`** (new, about 190 lines) is a RefCounted.

- It holds `store`, `texts`, `menu`, `controls` and `message: Callable`, which is the settings screen's
  `message_text`.
- `PAGE := "controls"` and `KEY := "bindings"`.
- It has `signal closed`, and connects `menu.heard` to `heard`.

**`open(focus := "")`** shows the screen `"settings.controls"`:

- One row per declared action, in order. Its id is `action:<name>`, because `back` is both an action and the page's
  own Back row. Each row has:
  - the title `control.<name>`;
  - the value `input_text`, plain;
  - the section `control.group.<group>`, on the group's first row;
  - the detail `control.fixed.<reason>`, on a fixed action.
- Then Defaults (`settings.defaults`, `settings.controls.defaults.what`) and Back (`menu.back`).
- The heading is `settings.controls`. The note holds the store's message, then the listening or refusal text.
- The line of keys is `settings.controls.keys`, with "D‑pad" written with U+2011.

**`chosen(id)`:**

- Back emits `closed`.
- Defaults takes `kept := controls.defaults(bindings)`. If `kept` is empty, it calls `store.reset_page(PAGE)`, so the
  key leaves the file as on every other page. Otherwise it calls `store.set_value(PAGE, KEY, kept)`. Then the rows
  refresh.
- A fixed row puts its reason in the note.
- Any other row starts listening: `menu.listen(id, kind == "axis")`. The row shows `settings.controls.press`, and the
  note shows `settings.controls.listening` or `.listening_axis`, with `{action}`.

**`heard(id, event)`:**

- On null, listening ends, and the row and the note show their state again.
- Otherwise it calls `controls.change(store.value(PAGE, KEY), action, event)`.
  - If refused, the note says why, and listening goes on. The texts are `.held` (`{input}`, `{action}`), `.held_pair`
    (`{input}`, `{pair}`, `{action}`), `.held_list` (`{input}`, `{action}`) and `.unknown` (`{input}`).
  - If accepted, it calls `store.set_value(PAGE, KEY, result.bindings)`. The store saves and emits `changed`, and main
    rebinds the map at once (§3.7). The rows then refresh from the map.

**`back()`** emits `closed`. Escape while listening never reaches it: the menu takes it in `_input`.

**`stepped`** does nothing.

**The seam in `game/settings_menu.gd`:**

- `add_screen(kind, screen)` keeps a screen by the kind of row it shows, and connects its `closed` to `open_list(_page)`.
  So Escape lands on the list, on the Controls row.
- `open_page(page, focus)` opens that screen when one of the page's rows has its kind.
- `reopen`, `chosen`, `stepped` and `back` go to that screen while its page is shown.
- Nothing else changes. `owns()` already covers "settings.controls" (`:31-32`), so main's routing (`game/main.gd:822-826`,
  `:868-871`, `:903-905`) stays as it is.

### 3.6 Clash contexts, in one place

Three places read the player's input, and the rule of §3.3 keeps each free of a clash the page could make.

- **The drive:** every declared action outside `ui_`, `back` included. Within it, no input is held twice through the
  page.
- **The menu:** the `ui_` actions, which are the engine's, and `back`. While the menu is open, nothing from the player
  reaches the car (`game/main.gd:327-329`), and the menu swallows keys and buttons (`game/menu.gd:269-278`). So an input
  of both the menu and the drive acts in one at a time. Up is already Accelerate's and `ui_up`'s today
  (`game/main.gd:48`).
- **The open fault list, while it holds the focus:** the `LIST_MOVES` actions against the `in_list` commands.
  - The focused list sees an event before main does, and moves or chooses with the engine's `ui_` actions
    (`docs/driving-simulator/sim-game/README.md:162-164`; `game/fault_list.gd:65-68`). Main still acts there on the
    commands that close the list or keep its drive (§3.1).
  - An `in_list` command given a list move's input would then fail one way or the other. Either the list takes the
    input and main never sees it, or both act. The list's own key on Enter would close the list and also play the
    drive from a fault. So the page refuses it (§3.3, step 5).
  - Every other action may share the list's inputs, as the defaults already do: Up and Down accelerate and brake, the
    D-pad moves the selector and the switches, and A is the handbrake (`game/main.gd:48-51`, `:75-78`). The list pauses
    the drive (`:477-478`), and these are today's behaviour, which this task keeps.
- **A hand edit** can still put a clash in the file, in the drive or in the open list; the menu's rows are fixed, so
  an entry for them is ignored. A clash is applied as stored and named in the log at start (§3.2), as `resolved`
  lists it.

### 3.7 `game/main.gd`

**Removed:**

- `KEYS`, `PAD_BUTTONS`, `MENU_PAD_BUTTONS`, `PAD_DEADZONE`, `_dead` and `_bind_inputs` (`:47-84`, `:596-618`);
- the raw pad reads (`:555-572`).

**Added:**

- `const Controls = preload("res://controls.gd")` and `const ControlsMenu = preload("res://controls_menu.gd")`.
- `var controls: RefCounted = null`, which a check may hand in. `_ready` makes `Controls.new()` when it is null, as for
  the store (`:197-198`). It calls `controls.bind(settings.value(ControlsMenu.PAGE, ControlsMenu.KEY), true)` where
  `_bind_inputs()` was (`:202`).
- `var replay_file := REPLAY_FILE`, which a check may point at a file of its own, as `vehicles_folder` is pointed at a
  folder ("A check may point it at a folder of its own", `:116-117`). K, P and the saved message use it
  (`:462-468`). `REPLAY_FILE` itself stays, because `game/tests/rewind_finish.gd:231` reads it.
- `_key_names := {}`, which caches the take-over and fault-list keys after every bind, so the lines written each frame
  (`:386`, `:393`) read a dictionary and not the map.
- The local `controls` in `_physics_process` (`:328-331`) becomes `held`.

**`_read_controls`:**

- throttle and brake from `Input.get_action_strength`;
- steering from `Input.get_axis("steer_left", "steer_right")`;
- the five look keys, as now;
- the gaze from raw strengths. x is `look_stick_right` minus `look_stick_left`, and y is `look_stick_back` minus
  `look_stick_up`. The rule at `:566-572` stays word for word, and part I drives it with real stick events.

That is fourteen calls to `Input` per physics tick: two strengths, one `get_axis`, five look keys, four raw strengths,
the handbrake and the horn. Before, there were eleven action queries, a list of the connected pads and five raw axis
reads (§2).

**Two behaviour changes, stated on the page and covered by part D:**

- Steering adds the keys' and the stick's halves (right minus left), where a stick that was not zero used to replace
  the keys (`:560-562`).
- Every pad drives (device -1), where the buttons were device 0 and the axes came from the first pad. With two pads,
  each action takes the stronger of the two, as part A measures. So two sticks pushed opposite ways cancel.

**The number keys:** `if event.is_action_pressed("exercise_number")`, then `event.physical_keycode - KEY_0` as now
(`:438-443`).

**`_on_setting_changed`:** a branch for page `controls` calls `controls.bind(...)`, refreshes `_key_names`, and sets the
fault list's keys (§3.9).

**`_build_hud`:** after `_settings_menu` (`:761-762`), it makes
`_controls_menu = ControlsMenu.new(settings, texts, _menu, controls)`, sets
`_controls_menu.message = _settings_menu.message_text`, and calls `_settings_menu.add_screen("bindings", _controls_menu)`.

**The relabel (`:933-934`)** also sets `_controls_menu.texts`.

**The lines that name a key:**

- the replay line (`:386-387`), the task line (`:393-394`) and the fault-chosen message (`:536`), from `_key_names`;
- the fault list's hint through `fault_list.set_keys(take_over, close)` (§3.9).

**The screenshot run.** After the loop at `:1009-1011`, which already gives `menu-settings-controls.png`, it saves three
pictures:

- `menu-settings-controls-end.png`: the focus on Back, with the end of the page scrolled into view;
- `menu-settings-controls-listening.png`: listening on Accelerate;
- `menu-settings-controls-refused.png`: G heard for Accelerate, refused, naming the horn.

All of these run in memory (`:196`): the refusal changes nothing, and listening ends before the menu closes.

### 3.8 Texts (`data/text/texts.csv`)

The keys are stable; the wording is fixed at the build.

- **The page:**
  - `settings.controls` and `settings.controls.what`, the list row (`texts.rs:469-472` asks for them);
  - `settings.controls.keys`, with "D‑pad" written with U+2011;
  - `settings.controls.press`;
  - `settings.controls.listening` and `.listening_axis`, each with `{action}`;
  - `settings.controls.held` (`{input}`, `{action}`), `.held_pair` (`{input}`, `{pair}`, `{action}`) and
    `.held_list` (`{input}`, `{action}`), the last saying that the open fault list moves or chooses with that input;
  - `settings.controls.unknown` (`{input}`);
  - `settings.controls.none`;
  - `settings.controls.defaults.what`.
- **The actions:** `control.<action>` (35).
- **The groups:** `control.group.<group>` (6), with the headings of §3.1.
- **The reasons:** `control.fixed.<back|menu|number>` (3).
- **The pad inputs:** `control.button.<name>` (21) and `control.axis.<axis>.<plus|minus>` (12).
- **Rules for the wording:**
  - Titles are short enough that a title never runs into its value, and part B measures every row.
  - The `ui_` rows have short titles ("Menu up"), since the engine's own events may make their values long.
  - No word of `CLAIMS` (`texts.rs:21`).
  - "D‑pad" is always written with U+2011, as the rule at `texts.rs:213-220` asks.
- **Key names** are the engine's English names ("Space", "Backspace"), not translated: a limit (§10).
- **`data/text/README.md`** gets one bullet for `control.<...>`, beside the menu and settings bullets (`:14`, `:16`),
  and its sentence on what the texts' test checks (`:22-23`) names the controls.

### 3.9 The fault list's hint

The hint names T and Tab (`game/fault_list.gd:38-41`), which this task makes changeable. The coordinator allowed the
edit at 22:21Z on 2026-12-08, kept to the hint (§12, answer 2):

- the local label in `_init` (`:17`, `:38-41`) becomes a member, `_hint`;
- a new `set_keys(take_over, close)` of about five lines writes the hint with those keys' names;
- main calls it after every bind;
- parts F and H check the hint.

Nothing else in the file changes. The comment at `:28` names the default keys and stays true.

### 3.10 What the later work adds, with nothing to undo here

- **The vehicles' new controls** (SPEC-sim-vehicles `:359-372`). Each is a row in `controls.csv` with its texts, and
  its task reads the action.
  - A clutch is `axis`, and gets the axis capture for free.
  - The starter is a held button, the ignition a press.
  - The modifier-held unit controls (`:515-527`) need chords: their own task (§10).
- **T-2155.** The help builds its lines from `input_text` and `key_text` on the same map, and refreshes on `changed`.
- **T-2153.** Device profiles go into the same page as a new key, or as a nested part, with no new file version. Its
  clash display can use the same rule as `change()`.

## 4. The order of work: tests first

Every command runs from the repository's root through `nix develop --command …`, one command per call, and the tool's
result shows its exit code (`RULES-SIM.md:41-47`). A Godot check counts as passed only when it exits 0 **and** prints
its OK line, since one that never ends exits 0 at `--quit-after` (`README.md:171`).

0. **Before the first edit:**
   - the work log holds the plan review's `build` verdict (`docs/tooling/reviews.md:151-152`). If the driver has not
     logged it, `track log T-2231 --as opus "plan review round N: build"`;
   - every fact in §13 is read again.
1. **The texts test, red.** In `crates/sim-core/tests/texts.rs`:
   - the new `the_controls_and_their_texts` (§5.2);
   - the pages' assertion set to `["game", "graphics", "sound", "controls"]`;
   - an arm for the kind `bindings`, with no per-row texts.

   Run `nix develop --command cargo test --manifest-path driving-simulator/Cargo.toml -p sim-core --test texts`. It is
   red, since there is no `controls.csv`, no controls page and no texts.
2. **The Godot checks, red.**
   - Write `game/tests/controls.gd` and `controls.tscn` with parts A to M (§5.1).
   - Edit `game/tests/menu.gd` and `game/tests/settings.gd` (§5.3).

   Run the controls check (command below). It is red at B, since there is no Controls page.

   **Part A must be green already**, because it proves the engine's behaviour (§8). If A is red, I write `QUESTION.md`
   and stop the stage (`RULES-SIM.md:89`), and a revised plan goes to review before anything is built on the failed
   assumption.

   One step of A tests today's game as well as what the rule of §3.6 rests on: whether the list's default keys and
   buttons reach main through the focused fault list (§8, assumption 7). Tab is the one in doubt. If the viewport keeps the
   focus on the list when Tab finds no other control to move to, Tab never reaches main, and "Tab: close"
   (`game/fault_list.gd:39`) fails today whenever the list has rows. If A shows that, the fault is not this task's, so I
   do not fix it on my own. `QUESTION.md` then gives the finding and two ways on:
   - this task fixes it in `game/main.gd`: while the list is open and the menu closed, main takes the `in_list`
     commands in `_input`, before the list sees them, and marks them handled. The rule of §3.6 already keeps the list's
     own inputs apart from those commands, so nothing else changes order. Part H then proves it;
   - or a bug is filed for another session, and part H's Tab step waits for it.
3. **The data.** Write `controls.csv`, the `settings.csv` row and comment, and the texts. The texts test turns green.
4. **The store.** `game/settings.gd`: the kind `bindings` and the deep copies. The settings check stays green: its C and
   H skip the page, and its I covers the store's edges.
5. **`game/controls.gd`.**
6. **main's input side:**
   - the constants removed;
   - `controls` bound;
   - `_read_controls` from the actions;
   - `exercise_number`;
   - `replay_file`;
   - `_key_names`;
   - the `controls` branch.

   The smoke, exercise, menu and settings checks must stay green on the default bindings, since the map holds the same
   keys and buttons as before. The menu check's part A proves its own.
7. **`game/menu.gd`:** listening, settling, `plain` rows and `section` headings.
8. **The page and its wiring:** `game/controls_menu.gd`, `add_screen` in `game/settings_menu.gd`, and main.
9. **The lines that name a key:** main's three, and the fault list's hint (§3.9).
10. **The screenshot run's three new pictures.**
11. **The checks, green**, each by exit code and OK line:
    - the controls check (`CONTROLS OK`);
    - the menu (`MENU OK`) and settings (`SETTINGS OK`) checks;
    - every other check the README lists without a screen (`README.md:116-151`): smoke, drawing, paths, exercise,
      stop_sign, exercise_change, instruments, district and street_drawing;
    - the texts test (`test result: ok`);
    - `cargo fmt --check` and `cargo clippy` for sim-core, whose test file I change (`RULES-SIM.md:101`).

    Four scenes of `game/tests/` I do not run, and the handoff names them:
    - `rewind_finish` writes the player's `user://replays/last.replay` (`game/tests/rewind_finish.gd:231`), and my
      change leaves the paths it uses as they are (§12, answer 6);
    - `traffic` (its command at `game/tests/traffic.gd:23`) waits up to 360 s in one part and 180 s in another
      (`:12-16`), so it can pass the nine minutes a command of mine may run. It is left to the driver;
    - `traffic_pictures` and `traffic_frames` refuse to run without a window (`driving-simulator/docs/architecture.md:115-116`),
      and I open no window.
12. **The pictures**, only through the guarded `shots.sh`, with a timeout of 600000 ms and at most three runs a turn. I
    look at each changed picture with Read: the settings list and the four controls pictures. Its exits
    (`shots.sh:7-8`):
    - 0: pictures written, which I then look at;
    - 1 and 2: the run failed or did not end in time. That is a failure, which I find and fix before a new run;
    - 3: the owner is at the machine, and no window was opened;
    - 4: another picture run did not end in time, so this run took no picture and proves nothing.

    After a 3 or a 4, I go on with the documentation and try once more later in the same turn, within the three runs.
    If no run gives pictures, they are owed, and the handoff names them under Skipped.
13. **The documentation** (§6).
14. **Registry and hand-off:**
    - `track set T-2231 links.code=… links.tests=…` (`docs/tooling/reference/track.md:272-281`): every file of code,
      data or script I changed or made goes in links.code, and every test and check in links.tests, as paths only
      (`RULES-SIM.md:72-74`). The list form is read from `track set --help`;
    - `track tick T-2231 <n>` for each item whose evidence I produced: 1 to 6 and 8, never 7 (`RULES-SIM.md:73-74`);
    - `track docs touch T-2231 tech <page>` for each page of §6;
    - the docs lint on those pages (§6);
    - `track check --no-git`, which must name nothing on T-2231 or its pages. It also runs before every stop
      (`RULES-SIM.md:103`);
    - the handoff, `track log T-2231 --as opus --what "…" --verified "…" --skipped "…"` (`RULES-SIM.md:79-81`), with no
      backtick and no `<` in its text (`:71`):
      - What names the boundaries the change keeps and adds (§11), and says that Claude Opus 5.5 built it with Codex
        gpt-6-astra as reviewer;
      - Verified gives every command with its exit code, OK line and measurement, with the machine and the date;
      - Skipped names item 7 (§9), the four scenes not run (step 11), any picture owed (step 12), and the follow-up for
        `game/tests/rewind_finish.gd` with its two-line fix (§12, answer 6);
      - the rule-7 sentence of §6 is quoted whole, without its backticks.

    The driver then takes it to the external review.

**Commands** (from the repository's root):

```
nix develop --command cargo test --manifest-path driving-simulator/Cargo.toml -p sim-core --test texts
nix develop --command sh -c 'cd driving-simulator && mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/controls.XXXXXX")" && ./run.sh --headless --log-file "$run/controls.log" res://tests/controls.tscn --quit-after 12000 -- --run-dir="$run"'
nix develop --command sh -c 'cd driving-simulator && mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/menu.XXXXXX")" && ./run.sh --headless --log-file "$run/menu.log" res://tests/menu.tscn --quit-after 7000 -- --run-dir="$run"'
nix develop --command sh -c 'cd driving-simulator && mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/settings.XXXXXX")" && ./run.sh --headless --log-file "$run/settings.log" res://tests/settings.tscn --quit-after 10000 -- --run-dir="$run"'
nix develop --command sh -c 'cd driving-simulator && ./run.sh --headless --log-file "$PWD/local/logs/smoke.log" res://tests/smoke.tscn --quit-after 1200'
nix develop --command cargo fmt --manifest-path driving-simulator/Cargo.toml -p sim-core --check
nix develop --command cargo clippy --manifest-path driving-simulator/Cargo.toml -p sim-core --tests
nix develop --command sh -c 'cd project-tracker && node --import tsx scripts/docs-lint.ts'
nix develop --command project-tracker/track check --no-git
```

The other checks run the same way, by their README lines (`README.md:116-148`).

## 5. The checks

### 5.1 The new check: `game/tests/controls.gd` and `controls.tscn`

It runs without a screen, through the real bridge and server. Real key, pad-button and stick events are parsed into
Godot's input routing. It follows the frame of `game/tests/settings.gd`:

- `--run-dir`, refusing a folder another run used (`:88-98`);
- `LocalHome.inside()` (`:71-73`);
- `_until`, `_expect` and `_finish` (`:1378-1417`);
- a store on `files/settings.json`;
- the restart child (`:525-549`, `:590-617`).

It prints `CONTROLS OK …` and exits 0, or prints `CONTROLS FAIL …` and exits 1 (also when a step stalls). Its OK line
ends with two measurements, `Time.get_ticks_usec()` around a bind and around one change through the page, together with
the file's size after part F.

Its own state:

- **Its own inputs.** It has `_press` and `_release`, since some steps hold a key or a stick across frames.
- **Its own replay file.** Before main enters the tree it sets `_main.replay_file` to `files/replays/f.replay` in its
  run folder. So K and P write and read only there, and two runs at once never share a file.
- **The input map is restored.** The map belongs to the whole process, and freeing a main does not restore it. So:
  - every part that changes the map outside the game's own path puts it back: A's probe action, B's added event, and
    K's added action with its main;
  - every part that changes bindings through the page starts from the defaults and ends with Defaults. A case that
    needs fresh bindings, in D, H and I, starts with the page's Defaults, and the map is first compared with the
    declaration;
  - B's comparison runs again after each part, so a leak fails the check itself.
- **Its order:** A, B, C, D, E, F, G, H, I, J, K, then M. H and I need the first main, and K frees it.

| Part | What it proves | Item |
|---|---|---|
| A | **The engine, as relied on**, before any main exists (§8). The map's actions now are the engine's own; the snapshot is kept for B. **Strength:** on a probe action with a key and an axis (dead zone 0.12), a key press gives strength 1; axis 0.56 gives 0.5 (±1e-6) and raw 0.56. Then both orders: key held, axis added, key released first leaves the axis's 0.5; key pressed again, axis released first leaves 1, and the key's release then gives 0. Axis 0.05 gives strength 0 and raw 0.05. **The other direction:** on a probe event for the axis's minus side, -0.7 gives raw 0.7, and +0.7 straight after, with no rest between, leaves the minus side at 0, strength and raw. **Release:** after a held action's events are erased and added again, `Input.action_release` leaves it not held, also once its key is released. **Devices:** a pad event of device 0 and of device 3 both match a device -1 event. Device 0 at 0.56 and device 1 at 0.8 at once give 0.773 (±1e-3), the larger, and device 1 back at 0 leaves 0.5. **Key names:** every default key name, and every key the check binds, round-trips through `OS.find_keycode_from_string` and `OS.get_keycode_string`. **The focused fault list:** an instance of `game/fault_list.gd` under the root is shown with two rows, the first selected and its list holding the focus, beside a probe node that records what reaches `_unhandled_input`. Real presses of the list commands' defaults (Tab, Backspace, K, P, T and Escape; the pad's Start and Back) each reach the probe node and leave the first row selected. Tab is the one no check has pressed there (§4 step 2). Each event the live map gives a `LIST_MOVES` action is then pressed and released, and the check prints which ones the list took: those that moved the selection, emitted `chosen`, or never reached the probe node. Down and Enter must be among them. The probe action, the list and the node are removed at the end. | §8 |
| B | **The page against the map.** The page opens from the main menu with real keys, through Settings and then Controls. Its rows are the declared actions in order, then Defaults and Back, with the six headings on their groups' first rows. The game's actions in the map (the map's actions minus A's snapshot) are exactly the declared actions outside `ui_`, and each `ui_` row is an engine action. A probe action added to the map is reported by the check's own comparison as "has no row", so the comparison can fail; once the probe is erased it passes. An event added to the horn directly in the map shows on the reopened page, so the row reads the map, not the file or the declaration; it is then erased and the default shows again. Some rows are checked against literal English values ("W, Up · Right trigger"). Fixed rows show their reason as the detail. On the live map, the defaults hold no clash in a context of §3.6: no input in two drive actions, and no `in_list` action's input among the events of the `LIST_MOVES` actions. Each of the 33 pad input names has its text and round-trips to its event. No row's title runs into its value: the title's width plus a gap stays left of the value's label, measured after layout. The panel fits the window of 1280 by 720. | 1, 6 |
| C | **Keys and buttons.** Lights takes J, a free key: the store and the file hold it, the row shows "J · X", and in a drive a J press switches `sim.lights()` while L no longer does. Lights then hears G: refused, naming the horn, still listening; Escape leaves it, and the store and file bytes are as before. Escape on Wipers leaves the page open with the focus on Wipers. Wipers takes `left_stick`, a free pad button. The horn hears pad `y`: refused, naming Change view. The pad's Back cancels. Exercise number is fixed: no listening, and its reason shows. Enter is accepted for the horn (only the menu holds it), and its release presses no row and starts no listening. The release after a refusal and after a cancel acts on nothing. **No action stays held:** (a) Up is captured for Accelerate while Up is held through the change and released after it; (b) W is held while the pause menu opens, Accelerate is moved to another key, then W is released. Each time, after the menu closes, Accelerate's strength is 0 for 60 frames and the drive's throttle stays 0. It ends with Defaults. | 2 |
| D | **Axes, pairs, devices**, each case from fresh defaults. **Capture:** Accelerate, then the left stick pushed up past half: its pad input is `left_y-`. The stick's way back (0.8, 0.4, 0) leaves the focus on Accelerate. In a drive, `left_y` at -0.56 gives a throttle of 0.5 (±1e-3), -0.05 gives 0, and the right trigger gives none. **The pair's input alone clashes:** in that state, steer_left hearing `left_y+` is refused through `held_pair`, naming `left_y-`, Steer right and Accelerate, though `left_y+` itself is free. Both halves, the store, the file's bytes and the map are unchanged. **The heard input is judged first:** steer_left hearing `right_x+` is refused through `held`, naming Look right (stick), which holds it. **A turn:** steer_left hearing `left_x+` is accepted in one write, steer_left `left_x+` and steer_right `left_x-`, both in the file. `left_x` at +0.56 then gives steering -0.5. **The pair's key and button:** steer_left hearing D is refused, naming Steer right, with nothing changed. Steer_right takes `paddle1`, and steer_left hearing `paddle1` is refused the same way. **Others:** Brake hearing `right_x-` is refused, naming Look left (stick). The horn ignores a moved stick and keeps listening, and the focus does not move. An axis row also takes a key: steer_left takes N, then N gives -1, A gives 0, and Steer right keeps D and Right. **Keyboard and stick together, under the defaults:** A alone gives -1, `left_x` at +0.56 alone gives +0.5 (±1e-3), and both give -0.5, where the stick used to replace the keys. A released first leaves +0.5, the stick released first leaves -1, and both released give 0. **Devices, under the defaults:** `left_x` at +0.56 on device 1 alone gives +0.5, as on device 0. Device 0 at +0.56 with device 1 at +0.8 gives 0.773 (±1e-3), and device 0 at +0.56 with device 1 at -0.56 gives 0, by the rule part A measures. | 3, 2 |
| E | **Defaults, with no unknown entry.** Every declared action's events are the declaration's again, the rows show them, and `controls.bindings` has left the file. | 4 |
| F | **The replay.** The district is started as `game/tests/settings.gd:405-407` does, with the menu closed. It is driven with real input: S held, F pressed three times until `sim.selector()` is D, S released, then the right trigger at 0.384 (throttle 0.3) for 360 ticks, with Q and L pressed once on the way. Then the trigger is released and S held until the speed is below 0.5 km/h. Tab opens the fault list and the drive pauses, and the check proves it stands. K, through the open list, saves to the check's `replay_file`, and state A is read at that standing tick (`game/tests/settings.gd:1262-1273`), with at least one fault and one road user near so that the comparison is not empty. Through the pause menu's settings, all 28 changeable actions get a new key and a new pad input through the page, and each change takes an input that is free at that moment, so none is refused and no stopover is needed. Every new key is one no action holds. The axis halves move in the order looks, steering, then accelerate and brake, each onto an axis the change before it freed. The 20 button actions take the 20 buttons other than Back: each held button moves to the one the change before it freed, and the actions that had no button take those left. No `in_list` command takes a list move's input. Each change is read back from the map and the store, and at the end no changeable action keeps any of its default inputs. After Resume, the new play key plays the file: the replay ends at A's tick, not refused (as `game/tests/settings.gd:480-481`), reaches its end and stands, and state B equals state A field by field, the floats exact. The new take-over key takes over, the new accelerate key moves the car, and W gives strength 0. The replay line and the task line name the new keys; the new fault-list key and Enter on a fault give the message with the new take-over key; and the fault list's hint names the new keys (§3.9). | 5, 2 |
| G | **Kept between runs.** An unknown action's entry is seeded into a copy of the file. A child process (`--restart`, `--user-dir`, as `game/tests/settings.gd:525-549`), whose main is the root's child, opens it and binds. It prints `CONTROLS RESTART {json}`: every declared action's input names, the unknown action absent from the map, and the file's bytes unchanged. The parent finds the child's map equal to its own. Another change through the page keeps the unknown entry, and Defaults then keeps only it. | 4 |
| H | **The open fault list**, with real key and pad events through the focused list (§3.6). Each step opens the list in a drive, adds rows until it holds two, selects the first and gives the list the focus, as the menu check does (`game/tests/menu.gd:359-362`). The check counts `chosen` itself. **Defaults, keyboard:** Down selects the second row and Up the first, and the list stays open. Enter emits `chosen` once, for the selected row, and the list closes. K saves to the check's `replay_file`, and the list stays open. Tab closes the list. Backspace, P and T each close it, with their own effect: a new attempt, the saved replay asked for, and the take-over message. **Defaults, pad:** the D-pad's down moves the selection, A emits `chosen`, and Start closes the list. **Refused through the page**, by real events while listening, each time through `held_list`: the list's key hearing Enter, take-over hearing an input the live map gives `ui_page_down`, and P hearing one it gives `ui_home`. With the handbrake first moved to `paddle2`, the list's key hearing the pad's A is refused the same way, and with selector_down moved to `paddle3`, K hearing the D-pad's down. Each note names the input and the list's action, listening goes on, and the store, the file's bytes and the map are unchanged. Escape then leaves the row. Take-over hearing Down is refused through `held`, naming Brake, since the drive's rule comes first. **The list keeps its moves:** the horn takes Enter, and Enter on the focused list still emits `chosen` once. **Changed list commands:** the list's key takes J and the pad's `right_stick`, and take-over takes U. Through the focused list, J and the right stick each close it, Tab no longer does, and U closes it with the take-over message. The hint names J and U (§3.9). It ends with Defaults. | 2 |
| I | **The gaze**, with real right-stick events, from the defaults, the menu closed and no autopilot. The look is read from main's `_read_controls()`, and once from the simulation. **The sectors**, each position reached from rest, against the look the rule gives (`game/main.gd:566-572`; 1 is the left shoulder and 5 the right, `:94-95`): (0, 0) gives 0; (0.59, 0) gives 0; (0.61, 0) gives 4; (-0.61, 0) gives 2; (0, -0.61) gives 3; (0.3, -0.59) gives 4 and (0.3, -0.61) gives 3; (-0.6, 0.41) gives 1 and (-0.6, 0.39) gives 2; (0.6, 0.41) gives 5 and (0.6, 0.39) gives 4; (0, 0.7) gives 5 and (-0.01, 0.7) gives 1. Back at rest, each gives 0 again. **With the look keys:** X held gives 2; X held with the stick at (0.61, 0) gives 4, since the gaze overrides the keys; the stick back at rest gives 2 again, and X released gives 0. Z and B held together give 5, as the keys' loop does today (`:551-554`). **Changed:** Look left (stick) hearing `right_x+` turns its pair, so (0.61, 0) gives 2 and (-0.61, 0) gives 4. Look up (stick) hearing the left stick pushed up takes `left_y-`, and its pair `left_y+`. The left stick at (0, -0.61) then gives 3, and the right stick's up gives 0. **Through the simulation:** in a drive, the right stick at (-0.61, 0) makes `sim.look()` 2 within ten ticks, and at rest 0 again. It ends with Defaults. | 3 |
| J | **The store's edges**, on files of its own, through `resolved` and the store, with no change to the map: `bindings` not an object (it reads `{}`, is named, and stays until a change); `controls` not an object (repaired, with a backup); refused parts read as defaults and stay in the file; a fixed action's entry is ignored and named; a clash a hand edit made, in the drive and in the open list, is applied and named; `value()` and `set_values()` hand out copies, of kept values and of the default. | 4 |
| K | **Adding a control.** The first main is freed. A second main gets a copy of `controls.csv` with one added row (an axis action `probe_clutch`, key J) and a copy of the texts with its title, through `controls` and `texts`, and a store on its own file. The map holds the action, the page shows its row in its group, B's comparison passes, and the page changes its key, all with no change to the page's code. Then the main is freed and `probe_clutch` erased. | 6 |
| M | **The player's own files.** `user://settings.json` with its backup and temporary file, and `user://replays/last.replay`, are as they were before the run: the same bytes, or still absent. | safety |

The figure for `--quit-after` is set at the build from a first run, with room to spare, since the OK line is the
evidence. The check's line in `driving-simulator/README.md` sits beside the settings check's:

```
mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/controls.XXXXXX")" && ./run.sh --headless --log-file "$run/controls.log" res://tests/controls.tscn --quit-after 12000 -- --run-dir="$run"
```

### 5.2 The texts test: `crates/sim-core/tests/texts.rs`

**New: `the_controls_and_their_texts`.** It reads `data/settings/controls.csv` when it runs, as `:374-376` does, and
asks:

- **The file:** no double quote. Source, Licence, Date (YYYY-MM-DD) and Grade in the comment, as `:378-411` asks of the
  settings. Columns found by name, and every row the header's length.
- **Actions:** names unique and written `[a-z_]+`. Kind `axis` or `button`.
- **Groups:** never split, and pinned to `["driving", "gears", "lights", "looks", "drive", "menu"]`.
- **Fixed:** empty, `back`, `menu` or `number`. A `ui_` action is fixed `menu` and has no keys. Every other fixed action
  has keys.
- **Pairs:** only on axis actions, both ways, with default pad inputs on the same axis in opposite directions.
- **Pad inputs:** an axis input only on an axis action. Every pad name used has its text (`control.button.<n>` or
  `control.axis.<a>.<plus|minus>`).
- **`in_list`:** empty or `yes`, and `yes` only on a button action. The actions marked are pinned to `fault_list`,
  `reset`, `save_replay`, `play_replay`, `take_over` and `back`, with a comment that a command added to the open list
  is added there too.
- **Defaults never clash:** no key in two defaults outside `ui_`, and no pad input in two. No `in_list` action's
  default pad input is one a `ui_` row declares. The engine's own keys for its `ui_` actions are not in the file, so
  part B of the controls check holds the keys to the same rule on the live map.
- **Texts:** `control.<action>`, `control.group.<group>` and `control.fixed.<reason>`, and the page's texts with their
  placeholders (`{action}`, `{input}`, `{pair}`), `settings.controls.held_list` among them.

**Changed in `the_settings_and_their_texts`:**

- `:459` becomes `["game", "graphics", "sound", "controls"]`;
- the per-row texts (`:481-483`) are skipped for kind `bindings`;
- the kinds' match gains `"bindings" => assert_eq!(row[default], "", …)`.

### 5.3 Edits to the two existing Godot checks

**`game/tests/menu.gd`:**

- the list (`:175-176`) gains "controls", and the loop (`:178`) walks it, so `_see`, `_chosen_row_shows` and
  `_keys_keep_dpad` cover the page;
- `_see` refuses `control.` too (`:1000-1002`);
- "three pages" becomes four (`:9`, `:261`).

**`game/tests/settings.gd`:**

- C (`:231`) and H (`:626`) skip `controls`, with a comment naming `game/tests/controls.gd` parts B, E and G, which
  cover it;
- the header's lines for C (`:9-12`), E (`:15`) and H (`:21`) say "the game, graphics and sound pages", since they
  would otherwise claim every setting, the bindings included. E moves no language either, which this check's own part
  J covers, so its line says "every setting of those pages but the language";
- `_pad`'s comment (`:1348`) says the game binds every pad.

Its other parts need nothing. D, E and F set and compare only the three pages' settings (`:397-401`, `:440-447`), G's
S3 names them (`:513-518`), and `_open_page` already takes its list of pages from the store (`:1287-1291`). No other
assertion changes.

## 6. Documentation

**`docs/driving-simulator/sim-game/controls.md` (new).** It is made with
`track docs new docs/driving-simulator/sim-game/controls.md "Controls" --type reference` and keeps the template's
`## What it covers` and `## Reference`, as `settings.md` does. Under Reference, as level-3 sections:

- the declaration and its columns;
- the input map (dead zone, devices, `ui_` actions, release);
- the file's shape and what is refused;
- the clash rule and its three contexts, the open fault list's among them, with the inputs a list command cannot
  take;
- listening for an input, and how the menu swallows a captured input's way back;
- adding a control, step by step;
- "The module contracts", a level-3 heading as on `settings.md` (`:177-226`), in its form: `controls.gd`, with
  `FileAccess` among its dependencies, and `controls_menu.gd`, with the menu's `listen` and `heard` among its own;
- what the check proves;
- performance, privacy and boundaries.

The gaps go on the game's page, not here.

**`docs/driving-simulator/sim-game/README.md`.** The page is near its limit, so it gets compact items only:

- item 15 (`:57`) says four pages;
- item 17 (`:59`) says "on a page of settings", and the Controls page's own keys;
- one new behaviour item: what the Controls page does, where bindings are kept (`controls.bindings` in
  `user://settings.json`), and how a control is added (a row in `data/settings/controls.csv` and its text), with the
  detail on controls.md (item 8);
- "Who holds the input" (`:154-166`): listening and settling, and one sentence for the open fault list. While it holds
  the focus it takes the engine's moves (`:162-164`), so a command for the open list cannot take one of them;
- "Adding a mode or a vehicle" (`:202`): a line for a control;
- "Boundaries" (`:210`): a line;
- the behaviour changes, steering adding its halves and every pad driving, as one item;
- "Where": the new files.

Its Known gaps keep T-2155's help gap (`:220`). The T-2153 gap (`:222`) says there is "no gamepad button of its own for
a restart", which this task makes untrue, since the player can now give restart a button. The bullet keeps its tag and
says there is no default button for a restart: on the gamepad, Restart is in the pause menu unless the player gives it
one on the Controls page. I measure the characters first, without generated blocks or references' paths. If they
would pass 20,000, a sentence moves to controls.md.

**`docs/driving-simulator/sim-game/settings.md`** has about 900 characters of room:

- the kind `bindings` in the kinds (`:165-175`). The sentence after the list (`:173-174`) then says that the screens
  show the first five kinds, and that a row of another kind gets a screen of its own through `add_screen`;
- `add_screen(kind, screen)` in the settings screen's contract (`:213-226`), whose "Enforced by" (`:226`) gains part B
  of the controls check. The store's "Enforced by" (`:197`) gains its part J, which proves the copies;
- the checks (`:240-248`) are scoped to the pages they walk. C steps every setting of the game, graphics and sound
  pages (`:240`). D, E and F change every setting of those pages but the language, which the settings check's own
  part J covers (`:243-245`, `:254`). H is Defaults on each of those pages (`:248`). One sentence then says that the
  controls check proves the Controls page, with a link to controls.md.

**`driving-simulator/README.md`:**

- after the keys (`:77-84`): these are the defaults, and Settings → Controls lists and changes every control;
- `:89`: four pages, the controls named;
- `:91-92`: Left and Right change a value "on the other pages";
- the check's line and its comment among the checks (`:113-169`).

**`driving-simulator/docs/architecture.md`:** line `:117` reads "its letters are the game's keys (P, T and the switches,
by default)".

**`docs/driving-simulator/sim-vehicles/README.md`** is T-2203's page, so I read it again before the edit (§13). Two
changes, nothing else (§12, answer 1):

- the gap bullet tagged T-2231 (`:222`) is deleted. The first gap (`:218`) already says that the clutch and the other
  drivetrain controls do not exist yet;
- the fact is written once, as a numbered item at the end of "The controls to come" (today items 19 to 21,
  `:61-65`), tagged `<!-- T-2231 -->`. It starts from the coordinator's text, with the link and the path the page
  writes in full (`:231`): "Each of them gets its key, and its row on [the controls page](../sim-game/controls.md),
  when the task that reads it declares its action in `driving-simulator/data/settings/controls.csv`; until then it
  has no key." That is 30 words.

**`docs/driving-simulator/modules.md`:** the sentence at `:33-34` gains one clause, to read "…are on [the settings
page](sim-game/settings.md#the-module-contracts), and those of its controls modules on [the controls
page](sim-game/controls.md#the-module-contracts)." That is 29 words, and the anchor is controls.md's level-3 heading.

**`docs/driving-simulator/system-model.md`, rule 7** (`:130-138`): one sentence after "…a drive is the same at every
level." (`:135-136`), worded by what part F compares (§5.1):

> The controls check, `driving-simulator/game/tests/controls.gd` (part F), does the same for the key and gamepad
> bindings: a recorded drive reaches the same tick, pose, faults, finish and road users nearby after every binding was
> changed.

That is 34 words, and the handoff quotes the final text. Rule 2 already counts "the checks without a screen under
`game/tests/`" among what keeps it (`:81-83`), and it stays as it is.

**The docs lint** runs on every page I wrote or changed, by the command of the lane's rules (`RULES-SIM.md:101-102`):
`nix develop --command sh -c 'cd project-tracker && node --import tsx scripts/docs-lint.ts'`.

## 7. Files

**New:**

- `driving-simulator/data/settings/controls.csv`
- `driving-simulator/game/controls.gd`
- `driving-simulator/game/controls_menu.gd`
- `driving-simulator/game/tests/controls.gd` and `controls.tscn`
- `docs/driving-simulator/sim-game/controls.md`
- the `.uid` files Godot writes on import, which are tracked like the others

**Changed:**

- `driving-simulator/game/main.gd`, `game/menu.gd`, `game/settings_menu.gd` and `game/settings.gd`
- `driving-simulator/game/fault_list.gd`: the hint only (§3.9)
- `driving-simulator/data/settings/settings.csv`, `data/text/texts.csv` and `data/text/README.md`
- `driving-simulator/crates/sim-core/tests/texts.rs`
- `driving-simulator/game/tests/menu.gd` and `game/tests/settings.gd`
- `driving-simulator/README.md` and `driving-simulator/docs/architecture.md`
- `docs/driving-simulator/sim-game/README.md` and `docs/driving-simulator/sim-game/settings.md`
- `docs/driving-simulator/sim-vehicles/README.md`, `docs/driving-simulator/modules.md` and
  `docs/driving-simulator/system-model.md`: the edits §6 names, nothing else

**Not touched:**

- `crates/sim-core`'s source, `sim-server`, `sim-protocol` and `godot-bridge`;
- every recorded drive;
- `overview.md`;
- `game/tests/rewind_finish.gd`;
- every file of another session.

## 8. Assumptions about the engine, which part A proves first

I could not read Godot 4.7.2's source here. Each assumption below has a step in part A. A red A stops the build: I write
`QUESTION.md`, and a revised plan goes to review before any code that depends on it.

1. **Strength.** An action's strength is the max over its events, whatever order they are pressed and released in. An
   axis event's strength is rescaled past the dead zone, as `_dead` did: (|v| − dz) / (1 − dz). Its raw strength is |v|
   in its direction, with no dead zone; the gaze rule needs that. If this fails, the alternative is for `controls.gd` to
   compute the strengths from the map's events and the devices' state. That is a bigger change, and it goes back to
   review first.
2. **Release.** `Input.action_release(action)` clears an action's held state, including state held through an event
   that was erased.
3. **Devices.** A map event of device -1 matches every device, and an action's strength is the larger of the devices'.
   So two pads pushed the same way give the stronger push, and two pushed opposite ways cancel in steering, as part D
   expects.
4. **Key names.** `OS.find_keycode_from_string` and `OS.get_keycode_string` round-trip every key that the declaration
   and the check use.
5. **Parsed sticks.** A stick event parsed by a check moves action strengths. The old raw `get_joy_axis` reads could
   not be driven this way, so this change also makes the pad's axes testable.
6. **The other direction.** An axis event also reaches an action bound to the other direction of its axis, and sets
   that action's strength and raw strength to 0. Without it, a stick moved straight from left to right would leave the
   left half held, and the gaze would read both halves.
7. **The focused fault list.** It takes the engine's moves, Down and Enter at least, and lets the list commands'
   defaults through to main: Tab, Backspace, K, P, T and Escape, and the pad's Start and Back. Escape and P are proven
   already (`game/tests/menu.gd:353-365`; `game/tests/exercise.gd:108-123`). Tab is in doubt. The viewport moves the
   focus with `ui_focus_next`, and when it finds no other control it may keep the focus on the list, and the event with
   it. A red step there would be a fault of today's game, not of this task's design, and §4 step 2 says what then
   happens.

Settling (§3.4) removes what plan 1 assumed about when a Button presses. Part C proves the behaviour with real events
instead.

## 9. Item 7 and T-2155

T-2155 is todo. At the build I read its state again.

- **If it is not done,** the handoff names item 7 under Skipped, as the item allows and the coordinator agreed (§12,
  answer 4). HELP stays the fixed text, and the
  existing gap at `docs/driving-simulator/sim-game/README.md:220` already says it is not made from the bound keys.
- **If it is done,** the check gains one step: after a change, the help shows the new key with no other step.

## 10. Left out, and why

- **The help block (HELP):** T-2155's item 3, under item 7.
- **Devices, wheels, pedals, shifters, curves, force feedback and per-device profiles:** T-2153. The store's nesting is
  ready for it (§3.2).
- **A second key after a change.** Changing a control's key replaces its keys with one key, and Defaults brings both
  back. A limit, stated.
- **Key names** are the engine's US-layout names, by physical key, in English. A limit, stated.
- **Modifier chords** (SPEC-sim-vehicles `:515-527`): the vehicles' tasks.
- **Mouse buttons as controls, and unbinding a control:** not asked. A click while listening cancels and binds nothing.
- **Declaring the vehicles' controls now:** their tasks declare them, with the code that reads them.
- **Showing a clash on the page.** The page cannot make one. A clash a hand edit made is applied and logged. T-2153 asks
  for a shown clash between device mappings.
- **Sharing an input between the open list and its commands.** The list would have to give way to a command, or the
  command to the list, and `game/fault_list.gd` is kept to its hint (§12, answer 2). So the page refuses instead
  (§3.6). Since `LIST_MOVES` is a superset, a list command cannot take Home, End, Page Up, Page Down or an input of
  `ui_select` either, even where the focused list would not take it. A limit, stated.
- **Isolating the whole user folder of the check.** The replay was the one file at risk, and it is redirected instead
  (§3.7), as `vehicles_folder` already is.

## 11. Performance, authorization and privacy, boundaries

**Performance: the cost model.** Timings are measured, not claimed.

- **Binding.** One bind touches each declared action's events: 35 actions with one to ten events each. It runs at start
  and once per change, never per frame.
- **A change.**
  - one deep copy of the bindings;
  - `resolved()` over the declaration, and for a list command, the events of the ten `LIST_MOVES` actions;
  - one `store.set_value`, which writes the whole settings object as one verified replace: serialize, write, read back,
    compare, rename (`game/settings.gd:303-330`).

  So a change costs in proportion to the whole file, and the file has no bound (`settings.md:152-153`), since unknown
  content is kept. The bindings add only the parts the player changed. The check reports the file's size after part
  F, where every control was changed: one measurement of a file the game wrote, and no bound on a file the player
  edits by hand.
- **The page.** When it opens, it builds 37 rows that take the focus (35 actions, Defaults and Back), six of them with
  a group's heading above the button. A change updates the rows in place through `set_row`, with no rebuild.
- **Per physics tick,** `_read_controls` makes fourteen calls to `Input`, counting `get_axis` as one (§3.7). Before, it
  made eleven action queries, a list of the connected pads and five raw axis reads (§2).
- **Per frame,** the two lines that name a key read `_key_names`, cached after each bind, so the map is not read per
  frame.
- **Measurements.** The check's OK line carries the measured time of a bind and of a change through the page. The
  handoff gives them with the command, the machine and the date (`system-model.md:170-171`), and the pages publish no
  timing.

**Authorization and privacy.**

- No data leaves the machine. The file is the player's own under `user://`, and holds key and button names, not personal
  data.
- What a hand edit put in is checked by type and name before use. A refused part reads as its default, and is never run,
  never used as a path and never shown raw.
- The check writes only into its own run folder, and part M proves that the player's settings and replay are untouched.

**Boundaries.**

- `controls.gd` owns the declaration, the input map's making, the inputs' names and the clash rule, with the list of
  the engine's moves an open fault list takes (`LIST_MOVES`). It uses `FileAccess`, `InputMap`, `Input` and `OS`, and
  knows the fault list only as that list of action names and the `in_list` column.
- `controls_menu.gd` owns the page. It uses:
  - the store's `value`, `set_value` and `reset_page`;
  - `controls.gd`;
  - the menu's `open`, `set_row`, `set_note`, `listen` and `heard`;
  - the texts.
- `settings_menu.gd` gains one seam, `add_screen(kind, screen)`.
- `settings.gd` gains the kind `bindings`. The file's format and version are unchanged.
- `fault_list.gd` gains `set_keys(take_over, close)`, which main calls; the list still knows nothing of the map.
- `main.gd` composes: it makes `Controls`, binds at start and on `changed`, and reads the actions. `replay_file` is a
  check's seam, as `vehicles_folder` is.
- The simulation is untouched. A replay holds controls and presses (`crates/sim-core/src/input.rs:11-40`), and the build
  id does not change (`crates/sim-core/build.rs:37-54`).
- The game's scripts are not measured as modules (`docs/driving-simulator/modules.md:33-34`). That sentence will point
  to the controls modules' contracts on controls.md (§6). `main.gd` shrinks by about 50 lines.

**A proposed acceptance item, not added:** "The game's own lines that name a changeable key (the replay line, the task
line, the fault-chosen message and the fault list's hint) show the key bound now (evidence: parts F and H)." I add it
at the build if the reviewer agrees.

## 12. The coordinator's answers (22:21Z on 2026-12-08)

Round 1's seven questions are answered, none of them the owner's, and no question is open. Where each answer lands:

1. **The vehicles' page gap:** I rewrite it at the documentation step, as a numbered item and not a gap (§6). The page
   is T-2203's, so my build also waits until T-2203 is approved (the HOLD-BUILD file, condition 2), and I read the page
   again before the edit (§13).
2. **`game/fault_list.gd`:** yes, kept to the hint (§3.9). I read the file again after T-2150 is approved (§13).
3. **Groups:** six. The coordinator amended the first item at 22:20Z (`project/tasks/T-2231.md:62`). The headings are in
   §3.1, and the sixth's cannot be taken for "Driving".
4. **Item 7:** named in the handoff under Skipped while T-2155 is not done (§9).
5. **Two more pages, one edit each:** a clause in `docs/driving-simulator/modules.md:33-34`, and a sentence in rule 7
   of `docs/driving-simulator/system-model.md` (§6). Nothing else in either page changes.
6. **`game/tests/rewind_finish.gd`:** I do not change it. The handoff names it as a follow-up, which the coordinator
   files. Its case F saves to `_main.REPLAY_FILE` (`:231`), the player's `user://replays/last.replay` under the shared
   `local/godot-home` (`run.sh:13`). It then sends `play_replay` into main's `_unhandled_input` (`:236-240`), which
   plays main's file. With `replay_file` (§3.7) the fix is two lines, not one:
   - one line points `_main.replay_file` at a file of the check's own, anywhere before case F;
   - `:231` saves to `_main.replay_file`.

   Main's P then plays that same file.
7. **The docs lint:** yes, by the command of `RULES-SIM.md:101-102` (§6).

## 13. To read again before the first edit (HOLD-BUILD)

- **The hold**, as the HOLD-BUILD file sets it:
  - T-2150 approved;
  - T-2203's build and review ended, and T-2203 approved, since I edit its page;
  - no window of the other game lane's open.

  Also T-2155's state, for item 7.
- **The content of every line quoted in §2,** not only its number, since T-2203 may have changed them:
  - `game/main.gd`, `game/menu.gd`, `game/settings_menu.gd`, `game/settings.gd` and `game/fault_list.gd`, the last after
    T-2150 is approved (§3.9);
  - `data/settings/settings.csv` and `data/text/texts.csv`;
  - `crates/sim-core/tests/texts.rs`, including `check_shape` at `:71-113` and the D-pad rule at `:213-220`;
  - `game/tests/menu.gd` and `game/tests/settings.gd`.
- **Controls added meanwhile.** Any input T-2150 or T-2203 added: an action added to the map, a key or button the
  game reads, or a command `_unhandled_input` acts on while the list is open. Each gets its row in `controls.csv`,
  with `in_list` where it serves the open list, before the build goes on. Part B's comparison would fail on a missed
  one, and the texts test's pinned `in_list` set would need it named.
- **The three pages §6 edits outside my brief:**
  - `docs/driving-simulator/sim-vehicles/README.md`, which T-2203 will have changed;
  - `docs/driving-simulator/modules.md:33-34`;
  - rule 7 of `docs/driving-simulator/system-model.md`.
- **The pages' character counts**, without generated blocks or references' paths.
- **`git status` and `git diff`** for every path in §7, so I touch no file another session is editing.

## Changes since round 2

The reviewer's answer is `project/reviews/T-2231/plan-2.answer.json`: revise, with high confidence. I read every point
again against the repository before taking it, and the three claims of mine it found false too. Round 1's changes are
listed at the end of plan 2 (plan-2.md, in my scratch directory). This section replaces that list.

### Disagreements (both taken)

**1. Medium: the `ui_` exemption overlooks the focused fault list.** Confirmed by reading again:

- the list selects its first row and takes the focus when it has rows (`game/fault_list.gd:65-68`). Enter or the pad's
  A then choose a fault there (`docs/driving-simulator/sim-game/README.md:162-164`; `game/fault_list.gd:31`);
- main still acts on the list's commands meanwhile. Escape and the list's own key close it, and restart, P and T close
  it first (`game/main.gd:431-436`, `:444-449`, `:458-472`);
- so plan 2's rule, which left every input of a `ui_` action free for the drive, accepted the list's key on Enter. That
  key would then close the list and also play the drive from a fault.

Now:

- `controls.csv` has an eighth column, `in_list`, on the commands that serve the open list (§3.1);
- `controls.gd` holds `LIST_MOVES`, the engine's moves, a superset on purpose (§3.3);
- the clash rule has a third context. An `in_list` command cannot take an input the live map gives a `LIST_MOVES`
  action, and the page says so through `held_list` (§3.3 step 5, §3.6, §3.8);
- every other action keeps sharing those inputs, as the defaults already do (`game/main.gd:48-51`, `:75-78`,
  `:82-83`), so nothing the game does today changes;
- the new part H tests the list with real key and pad events through its focus: the defaults, the refusals, the
  list's moves kept after the horn takes Enter, and changed list commands (§5.1);
- part A probes the focused list before any main exists, and part B and the texts test hold the defaults to the rule
  (§5.1, §5.2).

Of the reviewer's two ways, I took the refusal; why the other is not taken is under "Not adopted".

Reading for this point, I found one thing the reviewer did not raise. No check presses Tab on a focused list: the menu
check closes one with Escape (`game/tests/menu.gd:353-365`), and presses Start on a list with no rows (`:754-759`). If
the viewport keeps Tab when it finds no other control to focus, "Tab: close" fails today whenever the list has rows.
Part A finds out first. §4 step 2 then says what happens: `QUESTION.md` with two ways on, since the fault would be
today's game, not this task's.

**2. Medium: part D's fixtures did not prove what they claimed.** Confirmed:

- plan 2 tested A with the stick after steer_left's keys had become N and its axis had turned, so the stick alone met
  the assertion;
- `right_x+` is `look_stick_right`'s own input (§3.1), so plan 2's `held_pair` case met a direct clash first.

Now each case of part D starts from fresh defaults (§5.1):

- keyboard alone, stick alone and both together are tested under the defaults, and released in both orders;
- the partner-only clash frees the heard input and keeps its opposite held. With Accelerate on `left_y-`, steer_left
  hearing `left_y+` is refused through `held_pair`, naming `left_y-`, Steer right and Accelerate, and nothing changes;
- `right_x+` stays as a case of its own: the heard input is judged first, and it is refused through `held`;
- §3.3's examples say the same.

### Missing points (all taken)

- **The gaze, with real events.** The new part I drives the right stick through the rule at `game/main.gd:566-572`:
  - every sector, with each edge tried 0.01 inside and 0.01 outside, and the 0.6 radius;
  - back to rest after each position;
  - the five look keys with and against the stick (`:551-554`);
  - a turned pair, and the vertical looks moved to the left stick;
  - one case through the simulation.

  Part A also proves that a stick moved straight to the other side leaves the first half at 0 (§8, assumption 6).
- **The settings page's checks.**
  - settings.md's C, D, E, F and H are scoped to the game, graphics and sound pages
    (`docs/driving-simulator/sim-game/settings.md:240-248`), and so is the settings check's header
    (`game/tests/settings.gd:9-12`, `:15`, `:21`).
  - E moves no language (`game/tests/settings.gd:440-447`). So the sentence for D, E and F says "but the language",
    which that check's own part J covers (`settings.md:254`). See §5.3 and §6.
- **The gap on restart.** The T-2153 bullet (`docs/driving-simulator/sim-game/README.md:222`) keeps its tag, and now
  says there is no default button for a restart, since the player can give it one (§6).
- **The counts.**
  - After the change, `_read_controls` makes fourteen calls to `Input` per tick. Before, it made eleven action queries,
    a list of the pads and five raw axis reads (`game/main.gd:548-574`; §3.7, §11).
  - The page has 37 rows that take the focus, six of them with a group's heading (§11).
- **Exit 4 of `shots.sh`** (`shots.sh:7-8`) is a run that took no picture. §4 step 12 tries once more later in the
  turn, within the three runs, and otherwise names the pictures as owed.

### Risks (all taken)

- **Part A stays a strict gate.** It now also proves the other side of an axis, the larger of two devices, and what the
  focused list takes (§5.1, §8). A red A still sends a revised plan to review (§4 step 2).
- **Capture and settling.** Parts C and D keep their real-event tests of acceptance, refusal, cancel and release.
  Part H adds refusals of the list's own inputs.
- **The map is global.** Every part that changes it puts it back, every part that binds through the page starts and
  ends at the defaults, and B's comparison runs after each part. Freeing a main does not restore the map, and §5.1 says
  so.
- **The hold.** §13 now also looks for controls T-2150 or T-2203 added. Each gets its row and its `in_list` value
  before the build goes on.
- **Measurements, not a bound.** §11 drops plan 2's estimate of 40 to 80 bytes per changed action. The file's size
  after part F is one measurement of a file the game wrote, and no bound on one the player edits by hand.

### Claims of plan 2 the reviewer found false, read again

- **"All `ui_` actions are menu-only."** False, as disagreement 1 shows. §3.3 and §3.6 now name the open list.
- **"Part D's stated sequence proves…"** False, as disagreement 2 shows. Part D is rewritten.
- **"Eight action queries … about eleven."** False. Read again, `game/main.gd` made eleven action queries before:
  - four strengths (`:548-550`);
  - the five look keys (`:552-554`);
  - the handbrake and the horn (`:573-574`).

  It also listed the pads (`:555`) and read five raw axes (`:558-565`). After the change there are fourteen calls.

### Not adopted

- **Arbitration in the open list**, the second way disagreement 1 offered. The list would have to give way to a
  command, or the command to the list, and the coordinator kept `game/fault_list.gd` to its hint (§12, answer 2). A
  refusal keeps everything the game does today. Its cost is the limit in §10: a list command cannot take an input the
  focused list or the viewport moves with, nor Home, End, Page Up, Page Down or an input of `ui_select`.

Every other point of the answer is taken as written.

### Also corrected, found while checking

- **Two pads.** Plan 2 said that with two pads "the stronger half wins". Steering is right minus left, so two pads
  pushed opposite ways cancel. §3.7, §8 assumption 3 and part D now say so.
- **Which commands act in the open list.** Main's `_unhandled_input` checks no list for any command
  (`game/main.gd:424-472`), so every command acts while the list is open. The column marks only the commands that
  serve the list (§3.1), and §2 says so; plan 2 counted five.
- **Shared pad inputs.** The pad's A and the D-pad are drive actions' as well as the list's (`game/main.gd:75-78`,
  `:82-83`). So a `held_list` refusal on them shows only once their drive holder has moved. Part H moves it first, and
  §3.3 says so.
- **No stopover in part F.** Nine buttons are free at the start, so each held button moves to the one the change
  before it freed. The axis halves move the same way, onto an axis the change before freed (§5.1).
- **Part letters.** Plan 2's H (the store's edges) and I (adding a control) are J and K now, and H and I are new. §1,
  §3.3 and §5.1 use the new letters.
- **The two "Enforced by" lines** of `docs/driving-simulator/sim-game/settings.md` (`:197`, `:226`) name the controls
  check's parts (§6).
- **The engine's own keys.** `input_names` names a key by its `keycode` when the engine's event sets no physical
  keycode (§3.3).
- **A focused list in a check.** Choosing a row the check added is safe, since the bridge gives -1 for a fault it does
  not hold (`crates/godot-bridge/src/lib.rs:529-531`; `game/main.gd:530`). Part H relies on it, and §2 says so.
