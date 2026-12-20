# T-2231 — plan 7: the Controls page

**Who does what.** The builder is Claude Opus 5.5 at effort max, working as `opus`. The reviewer is Codex gpt-6-astra
at max (`RULES-SIM.md:14`).

**Why there is a plan 7.** Round 5 answered `build`, and the build stopped at its gate on 2026-12-09: in the open fault
list, Tab never reaches the game (§8, point 7). Plan 6 wrote the fix into the design, and the coordinator has since
chosen that fix (§12, answer 8). Round 6 answered `revise` (`project/reviews/T-2231/plan-6.answer.json`): it supports
the fix, and found that the plan takes 21 of the 26 gamepad buttons the engine names. Plan 7 takes all 26, and its
check asks the engine for them. The last section, "Changes since round 6", lists every place that changed.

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
the design relies on in it is listed in §8, with what was measured in the running engine on 2026-12-09.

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
| 2 | Choose a row, then press the new key or button; one another action holds is refused, naming that action; Escape leaves the row; fixed rows show their reason | §3.3, §3.4, §3.5, §3.6 | parts C, D, H and L |
| 3 | An analog control takes a pad axis, and its direction can be turned | §3.3, §3.5 | parts D, I and L |
| 4 | Kept in the store and applied at start; Defaults; a binding for an action the game no longer has is ignored and stays in the file | §3.2, §3.5 | parts E, G, J and L |
| 5 | A drive recorded before every binding changed replays to the same faults | nothing to build: a replay holds controls and presses, not keys (§2) | part F, recorded and played in one run of the build it verifies |
| 6 | A new control gets its row by declaring its action; the check fails for an action with no row; the game's page says how | §3.1, §6 | parts B and K; the docs |
| 7 | Where T-2155's help has landed, it shows the new key | not built here (T-2155) | the handoff, unless T-2155 lands first (§9) |
| 8 | The texts are in `data/text/texts.csv` under stable keys; the game's page says what the page does, where bindings are kept and how an action is added | §3.8, §6 | the texts test; the page |

Item 1 is quoted as the coordinator amended it at 22:20Z on 2026-12-08 (`project/tasks/T-2231.md:56`, `:62`). The work
log gives the reason (`project/work/T-2231.md:17-18`).

## 2. Facts the design rests on

### The game today

- **The engine.** Godot 4.7.2 (`README.md:49`; `game/project.godot:2`, `:11`). `run.sh` runs it with HOME set to
  `local/godot-home` for every run (`run.sh:13`, `:33`), so the player and every check share one `user://` folder.
- **The gamepad, as the engine names it.** 26 buttons, numbered 0 to 25, and 6 axes, 0 to 5. The last five buttons,
  MISC2 to MISC6, are 21 to 25, after the touch pad's 20. `JOY_BUTTON_SDL_MAX` is 26 and `JOY_AXIS_SDL_MAX` is 6. The
  numbers from there up to `JOY_BUTTON_MAX` (128) and `JOY_AXIS_MAX` (10) have no name. Read in the API that the Rust
  binding generated from the pinned engine (`target/debug/build/godot-core-8149aae0a98b0890/out/central.rs:2447`,
  `:2587`), and measured in the running engine (§8, point 8).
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
  - Its rows are an `ItemList`, `_items`, and each row's why is kept in `_whys`, one entry per row
    (`game/fault_list.gd:12-14`, `:59-61`). Selecting a row shows `_whys[index]` (`:85-86`), and choosing one replays
    the drive from 3 s before that fault (`:31`; `game/main.gd:529-536`). When it has rows, it selects the first and
    takes the focus (`game/fault_list.gd:65-68`).
  - While it holds the focus, the engine's `ui_up`, `ui_down` and `ui_accept` move and choose in it, Enter and the
    pad's A among them (`docs/driving-simulator/sim-game/README.md:162-164`). The focused list sees an event before
    main's `_unhandled_input` does.
  - Main's `_unhandled_input` checks no list for any command, so every command still acts while the list is open,
    unless the focused list took the event first (`game/main.gd:424-472`). Escape, Tab or Start close the list
    (`:431-436`, `:444-449`). Restart, P and T close it first, and K saves (`:458-472`). The list's own hint names
    Enter, T and Tab (`game/fault_list.gd:39`).
  - With the list open and focused, a real P key still reaches the game (`game/tests/exercise.gd:108-123`), since the
    list takes no typed search (`game/fault_list.gd:28-29`).
  - **A real Tab does not reach it (measured on 2026-12-09, §8).** With rows and the focus, Tab leaves the list open in
    today's game, though the hint says "Tab: close". With no rows the list takes no focus, and Tab closes it. No check
    pressed Tab there before (a search for `KEY_TAB` under `game/tests`). The menu check opens and closes the list with
    Start just after a drive starts (`game/tests/menu.gd:748-759`). It opens the list with Tab, adds a row, gives the
    list the focus and closes it with Escape (`:353-365`).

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

  GDScript, data files and `crates/sim-core/tests/` are outside it, so this change adds nothing to the build id. A
  replay "plays only in the build that recorded it" (`README.md:110-111`), and other work merged before the build may
  still change the id. So the evidence for item 5 is part F's: it records and plays its drive in one run of the build
  under test, and its OK line prints that build's id. The bridge gives it as `build_id()`, "for display and bug
  reports" (`crates/godot-bridge/src/lib.rs:891-899`).

### The checks that touch this

- **The texts test, `the_settings_and_their_texts`** (`crates/sim-core/tests/texts.rs:373-593`):
  - asks every row for its two texts (`:482-484`);
  - pins `["game", "graphics", "sound"]` (`:460`);
  - panics on an unknown kind (`:560`);
  - checks the provenance (`:379-412`), the system model's rule 8 (`:369-370`).
- **The menu check (`game/tests/menu.gd`):**
  - it pins the settings' list (`:175-176`) and walks those three pages (`:178`);
  - `_see` refuses a shown text beginning with menu., mode., settings. or language. (`:1000-1002`);
  - every screen's line of keys must write "D‑pad" with U+2011 (`:1087-1104`);
  - part A checks the menu's actions against their keys and buttons (`:108-124`).
- **The settings check (`game/tests/settings.gd`):**
  - parts C (`:229-231`) and H (`:626`) loop over `_store.pages()`. H needs a shown row value and an engine reading
    for every row (`:1118-1127`, `:1188`), which a `bindings` row has neither of.
  - **Its G.** The parent copies the check's settings file into the child's own folder for the user's data and reads
    the copy back (`:525-542`). The child is the same scene with `--restart` and `--user-dir` (`:543-545`). Its main is
    the root's child with no store, so it opens the player's file as the game does. It prints one JSON line, which the
    parent reads (`:555-556`, `:587-617`).
  - **Its arguments** come from `OS.get_cmdline_user_args()`: `--run-dir=`, `--from=`, `--restart` and `--user-dir=`
    (`:76-84`). No check under `game/tests` takes a seed: a search for "seed" there finds only the simulation's seed and
    G's seeded file.
  - **Its header** says what each part covers: C "every setting stepped through every value" (`:9-12`), E "every
    setting moved" (`:15`), G "every setting but the language differs from its default" (`:18-20`), and H "Defaults on
    each page" (`:21`).
  - D finds a common tick for the recording and the live state like this:
    - it brings the car to a stand;
    - it opens the pause menu and proves the drive stands;
    - only then does it save and read the state (`:414-427`).

    F then finds the replay's end at that tick (`:480-481`).
- **Real input events.** Before this task three checks sent them: `exercise.gd`, `menu.gd` and `settings.gd`. Part A of
  the new check, built for the gate, is the fourth (`game/tests/controls.gd:315-316`; a search for `parse_input_event`
  under `game/tests`). The pad events of the first three use device 0 (`game/tests/settings.gd:1348-1356`).
- **A focused list in a check.** The menu and exercise checks open the list, add a row and append its why, and give
  the list the focus (`game/tests/menu.gd:359-362`; `game/tests/exercise.gd:111-115`). A row with no fault behind it is
  safe:
  - selecting it marks the faults the simulation holds and moves the view only for an index it holds
    (`game/main.gd:517-525`);
  - choosing it replays from the attempt's start, since the bridge gives -1 for a fault it does not hold
    (`crates/godot-bridge/src/lib.rs:537-541`; `game/main.gd:530`).
- **One existing check writes the player's replay.** `game/tests/rewind_finish.gd:231` saves to `_main.REPLAY_FILE`.
  That is outside this task (§12, answer 6).
- **A check that never ends** exits 0 at `--quit-after`, so its printed OK line is the evidence (`README.md:171`).
- **There is no `Cargo.toml` at the repository's root.** The simulator's own is `driving-simulator/Cargo.toml`, and its
  README runs cargo from that folder with `--manifest-path` (`README.md:56-60`).

### Texts

- `texts.csv` has the header `key,en` (`:1`).
- The menu's line of keys (`:96`) and the settings' line of keys (`:117`) both write "D‑pad".
- **A missing text reads as its key.** `text(key)` gives "the key itself when the file has none"
  (`game/texts.gd:50-52`). So a note that names something with no text shows a raw identifier.
- **`data/text/README.md`** lists the key families (`:14-19`). It says the texts' test checks that "every text of the
  menu, every setting and every mode has its texts" (`:22-23`).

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
- **Rule 25.** "A finding is answered by its class. … At the second case of a class, do not patch the case. Write the
  rule that covers the class and make the code keep it. Add a seeded test that walks the class and prints its seed
  when it fails" (`docs/driving-simulator/system-model.md:264-266`). It is kept by the review: "each round's answers …
  name the class of every finding" (`:268`).
- **Rule 7's "Kept by"** names the settings check's parts D to F: "A drive recorded under one set of settings is played
  after every setting was changed, and it reaches the same tick, pose, faults, finish and road users nearby"
  (`docs/driving-simulator/system-model.md:133-135`).
- **Plan verdicts.** A `build` verdict is logged on the task's work log before the first edit
  (`docs/tooling/reviews.md:151-152`).
- **Fields.** A task's fields, `links.code` and `links.tests` among them, are set with `track set`
  (`docs/tooling/reference/track.md:272-281`). A test path is written bare
  (`docs/tooling/tracker/test-references.md:39-40`).
- **The game's capability page** (`docs/driving-simulator/sim-game/README.md`) measures 20,402 bytes with its generated
  block, and 17,926 characters as `docs.size` counts them (§13). These parts change:
  - item 15 says "a list of three pages" (`:57`);
  - item 17 says that "On a page, Left and Right or the D-pad change the value" (`:59`);
  - "What exists" (`:104-120`): `:117` names the texts' key prefixes, `:118` what the texts' test checks, and `:120`
    says the settings check "changes every setting with real keys";
  - its sections "Who holds the input" (`:154`), "Adding a mode or a vehicle" (`:202`) and "Boundaries" (`:210`);
  - "Known gaps" (`:218-222`), whose T-2155 help gap is at `:220`;
  - "Where" (`:224-236`), which lists the files a second time.
- **The settings page** (`docs/driving-simulator/sim-game/settings.md`) measured 19,033 bytes. These parts change:
  - "What it covers" promises "Every setting of the game: its page, its values, its default and what it moves in the
    engine" (`:22`), and the table lists each setting (`:36-54`);
  - step 2 of "Adding a setting" says that the texts' test "refuses a setting without them" (`:159-161`);
  - the kinds, which say a row of another kind "needs a screen of its own" (`:165-175`);
  - the settings screen's contract (`:213-226`);
  - the checks: C is "every setting stepped through every value" (`:240`), D to F "every setting then changed"
    (`:243-245`), and H "Defaults on each page" (`:248`).
- **The vehicles' page** (`docs/driving-simulator/sim-vehicles/README.md:242`) has a gap tagged T-2231, on a page
  outside my brief.
- **`driving-simulator/README.md`** names the keys (`:77-84`) and "Settings has three pages" (`:89`). It also says that
  "Left and Right change a value" (`:91-92`). It names Tab and T (`:103-106`) and K, P and T (`:108-111`), and lists the
  checks (`:113-169`). The settings check's comment says "every setting changed on its page" (`:157-161`).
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
  - one of 26 buttons, 0 to 25: `a b x y back guide start left_stick right_stick left_shoulder right_shoulder
    dpad_up dpad_down dpad_left dpad_right misc1 paddle1 paddle2 paddle3 paddle4 touchpad misc2 misc3 misc4 misc5
    misc6`;
  - or one of 6 axes, 0 to 5, then `+` or `-`: `left_x left_y right_x right_y trigger_left trigger_right`.

  That is every button and axis the engine names (§2): 38 inputs, each axis counting both ways. A script cannot ask
  the engine for such a list (§8, point 8), so the table is written by hand, and the check holds it to the engine's
  own range (§5.1).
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
while the list is open, unless the focused list took the event first, or the window did, as it takes Tab
(`game/main.gd:424-472`; §2). The switches, the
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

**What `controls.gd` checks when it reads the file.** A stored key name is normalized by a round trip through the
engine, `OS.find_keycode_from_string` and then `OS.get_keycode_string`, so it compares with the engine's own names. These
parts are refused: they read as the declared default, are named once in the log at start, and stay in the file:

- `keys` that is not a list, or holds a name that is no key's (§3.3);
- a `pad` that is not one of the 38 names, or an axis on a button action;
- any entry for a fixed action.

A clash two hand edits make is applied as stored and named in the log. The page itself can never make one (§3.3).

**An action the game no longer declares** is never added to the map. It is named at start, and copied through every
change, so it stays in the file (item 4).

### 3.3 `game/controls.gd` (new, about 240 lines): the declaration, the input map, the names, the clash rule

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
  - It is a superset on purpose. The focused fault list takes the inputs of only some of them, and the rule keeps all
    ten, so that an engine update cannot open a clash. Part A gives the list every input the engine names, and fails
    when the list takes one that none of the ten holds, Tab apart (§8, point 7). The cost is a limit: a list command
    cannot take Home, End, Page Up, Page Down or an input the engine gives `ui_select` (§10).
  - `ui_focus_next` and `ui_focus_prev` are not in it, since Tab is the list's own default key. The window takes Tab
    from the focused list (§2), so main acts on the list's commands before the list sees them (§3.7).
- `list_command(event)` says whether an event presses an `in_list` action. main asks it while the list is open (§3.7).

**One naming function, `input_name(event)`.** It gives the name of one event, or "" when the event has none:

- a key by its `physical_keycode`, else its `keycode` (the engine's own events may set only the latter), through
  `OS.get_keycode_string`, with modifiers ignored. A key has a name only when the name reads back as that key: for a
  code it does not know, the engine gives "�" and not an empty text. `KEY_UNKNOWN`, its one code for any key it
  cannot identify, has no name here either, though the engine calls it "Unknown" (both measured on 2026-12-09);
- a pad button as one of the 26 names;
- a stick or trigger event as one of the 12 axis directions.

The map's events, a heard event, the snapshot below and the stored parts (through the round trip of §3.2) are all
named this way, so every comparison in this module is a comparison of names.

**The list's inputs: one snapshot, `reserved`.**

- `reserved` is a read-only Dictionary from an input's name to the `LIST_MOVES` action that holds it in the live map.
  `reserved_from_map()` reads it, and `bind()` keeps it at its first call, after the `ui_` actions have their declared
  pad inputs, then calls `make_read_only()` on it. main binds in `_ready`, before the page exists, so `change()` never
  runs without it.
- One reading serves the whole run. Nothing in the game changes a `LIST_MOVES` action's events after the first bind:
  the five `ui_` rows are fixed (§3.1), the other five actions have no row, and a fixed action's stored entry is refused
  (§3.2).
- The startup warnings and `change()` both judge against this one snapshot, through `resolved`. Part B compares it with
  a fresh reading of the map, part J passes snapshots of its own, and part L checks every step against it.

**`resolved(bindings, reserved) -> {inputs, warnings}`** is pure. It reads only the declaration, loaded when the object
was made, and its two arguments, never the input map or a device. It gives each declared action its input names: the
stored parts where valid, the declared parts otherwise. For a `ui_` action that is only its declared pad input: the
engine owns its keys, which the declaration does not list (§3.1), and `bind` keeps them (step 1 below). So the map
equals `resolved` for the game's actions only, outside `ui_`. The `ui_` actions' events are compared with their own
snapshot instead (§3.6, §5.1). It also lists the warnings:

- refused parts, and fixed actions' entries;
- unknown actions;
- an input in two drive actions (§3.6);
- an `in_list` action holding an input that `reserved` names.

Part J tests it with snapshots of its own, without touching the map.

**`bind(bindings, warn := false)`**, in this order:

1. Each `ui_` action gains its declared pad input when `InputMap.event_is_action` says it lacks it, as today.
2. At the first call, `reserved` is read and made read-only.
3. `resolved(bindings, reserved)` gives the inputs and the warnings.
4. A game action (not `ui_`) is added when missing, and an axis action's dead zone is `DEADZONE`. When its events differ
   from its inputs, they are erased and added again, and then `Input.action_release(action)` runs, so no action stays
   held after a change. The events are:
   - keys: `InputEventKey` with `physical_keycode`, as today;
   - pad buttons: `InputEventJoypadButton`, device -1;
   - axes: `InputEventJoypadMotion`, value ±1.0, device -1.
5. With `warn`, the warnings go to the log once.

**Naming inputs.**

- `input_event(name)`: the map's event for a name, the way back from `input_name`. `bind` makes its events with it.
- `input_names(action)`: `input_name` of each of the action's events, read from `InputMap.action_get_events`.
- `input_text(action, texts)`: the row's value, read from the map. The keys are joined by ", ", then " · ", then the pad
  inputs by their texts. A side with nothing shows `settings.controls.none`. An example is "W, Up · Right trigger".
- `key_text(action)`: the first key's name from the map, else the first pad input's text.
- `heard_name(event, kind)`: `input_name(event)`, and "" for a stick or trigger heard on a button action.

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
   `ui_` (`back` included), with the inputs it would have in the result. That is `resolved(result, reserved)`, which
   equals the map for every action outside `ui_` that the change does not touch. If one holds the input, the change is
   refused as `held` (the heard input) or `held_pair` (the pair's). The note names that input and the first action in
   the declaration's order that holds it; two hold one only after a hand edit. Nothing changes: not the store, not the
   file, not the map.
   - `ui_` actions are the menu's, not the drive's, so an input they hold is free for a drive action, such as Enter
     for the horn.
   - A clash a hand edit made elsewhere does not block a change that does not bring its input.
5. **The open fault list.** When the action is `in_list`, the heard input is also looked up in `reserved`. If it is
   there, the change is refused as `held_list`, naming the input and what that `LIST_MOVES` action does in the open
   list (its label, `control.list.<action>`, §3.8), and again nothing changes. An `in_list` action is a button, so it
   has no pair.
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
- the list's own key hearing Enter is refused through `held_list`, naming Enter and the label of `ui_accept`, since no
  drive action holds Enter;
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
    (`{input}`, `{pair}`, `{action}`), `.held_list` (`{input}`, `{action}`) and `.unknown`, which has no placeholder,
    since such an input has no name to show.
  - If accepted, it calls `store.set_value(PAGE, KEY, result.bindings)`. The store saves and emits `changed`, and main
    rebinds the map at once (§3.7). The rows then refresh from the map.
- **Every name a note shows is a text.** A drive action is named by its row's title, `control.<action>`, and a
  `LIST_MOVES` action by its label, `control.list.<action>`. A pad input is named by its text, and a key by the engine's
  name. No note holds an identifier (§3.8), and parts H and L compare the notes whole.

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
  - main acts first on the commands that close the list or keep its drive (§3.1, §3.7). Every other event goes to the
    focused list before main, and the list moves or chooses with the engine's `ui_` actions
    (`docs/driving-simulator/sim-game/README.md:162-164`; `game/fault_list.gd:65-68`).
  - An `in_list` command given a list move's input would take that move from the list: with the list's own key on Down,
    the player could not reach the second fault. So the page refuses it (§3.3, step 5).
  - Every other action may share the list's inputs, as the defaults already do: Up and Down accelerate and brake, the
    D-pad moves the selector and the switches, and A is the handbrake (`game/main.gd:48-51`, `:75-78`). The list pauses
    the drive (`:477-478`), and these are today's behaviour, which this task keeps.
- **A hand edit** can still put a clash in the file, in the drive or in the open list; the menu's rows are fixed, so
  an entry for them is ignored. A clash is applied as stored and named in the log at start (§3.2), as `resolved` lists
  it against the same snapshot `change()` uses.

**The rule as transition guarantees.** What a change through the page does to the state it finds, in the reviewer's
words (`project/reviews/T-2231/plan-4.answer.json:404`):

- "an accepted axis assignment updates both paired halves atomically": an axis direction taken by an action with a
  pair gives the pair the opposite direction of the same axis, in the same write. Accelerate and Brake have no pair,
  and change alone;
- "a button assignment updates only its selected half": a pad button taken by one half of a pair replaces that half's
  pad input and leaves the other's as it was, so a pair may hold a button on one half and an axis direction on the
  other (part D's Steer right on `paddle1`);
- "keys preserve pad bindings": a key replaces the action's keys and leaves its pad input, and its pair's inputs, as
  they were;
- "changes introduce no new conflicts": every conflict after an accepted change was there before it. A conflict is an
  input in two drive actions, or an `in_list` action on an input `reserved` names. One a hand edit made stays until a
  change takes its input from one of the actions holding it (§3.2);
- "refusals preserve the complete prior state": after a refusal, the map, the store's value and the file's bytes are
  as they were.

Two equalities hold beside them, each for what it covers:

- the map's game actions, outside `ui_`, hold what `resolved(stored bindings, reserved)` gives;
- the engine's `ui_` actions keep the events B's snapshot holds (§5.1). The game only adds their declared pad inputs
  where missing, and never removes an engine event (§3.3, `bind` step 1), so no comparison is made to pass by removing
  one.

Part L checks every step against these, and controls.md states them (§6).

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
- Every pad drives (device -1), where the buttons were device 0 and the axes came from the first pad. Each half of an
  axis takes the stronger push on it, as part A measures. Steering is right minus left, so two sticks pushed opposite
  ways give the difference of their strengths, which is 0 only when the two are equal.

**The number keys:** `if event.is_action_pressed("exercise_number")`, then `event.physical_keycode - KEY_0` as now
(`:438-443`).

**The open list's commands come first.** While the list is open and the menu closed, main takes the `in_list` commands
in `_input`, which runs before any control sees an event:

```gdscript
## While the fault list is open, the commands that serve it act before the focused list sees their input: the window
## takes Tab to move the focus, finds no other control, and the game would never see the key.
func _input(event: InputEvent) -> void:
	if fault_list.visible and not _menu.visible and controls.list_command(event):
		_unhandled_input(event)
		get_viewport().set_input_as_handled()
```

- **Each command acts exactly once, and early only while the list is open and the menu closed.** It is the condition
  round 6 asks to keep (`project/reviews/T-2231/plan-6.answer.json:464`), and part H counts it. With the list open, the
  press acts in `_input` and, marked handled, goes no further; acting twice, the list's key would close the list and
  open it again. With the list closed, or the menu open, `_input` does nothing, and the press goes the way it goes
  today.
- **Nothing else changes order.** The commands act as they do now, through `_unhandled_input`, and the rule of §3.6
  keeps the list's own moves apart from them. Every other event reaches the focused list as before.
- **A held key acts once,** since `is_action_pressed` ignores echoes.
- **It works for whatever key the player gives them.** A list command moved to Tab, or to any key the window takes for
  its focus, still acts (part H gives Tab to Restart).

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
  - `settings.controls` and `settings.controls.what`, the list row (`texts.rs:470-473` asks for them);
  - `settings.controls.keys`, with "D‑pad" written with U+2011;
  - `settings.controls.press`;
  - `settings.controls.listening` and `.listening_axis`, each with `{action}`;
  - `settings.controls.held` (`{input}`, `{action}`), `.held_pair` (`{input}`, `{pair}`, `{action}`) and
    `.held_list` (`{input}`, `{action}`), the last saying that the open fault list moves or chooses with that input;
  - `settings.controls.unknown`, with no placeholder;
  - `settings.controls.none`;
  - `settings.controls.defaults.what`.
- **The actions:** `control.<action>` (35).
- **The list's moves:** `control.list.<action>` (10), one for each `LIST_MOVES` action, saying what it does in the open
  fault list. Examples: "choose a fault" for `ui_accept`, "move a page down" for `ui_page_down`, "go to the first
  fault" for `ui_home`. Five of the ten have no row, and a row's title says what it does in the menu ("Menu up"), not
  in the list. So `held_list` takes this label for every one of them.
- **The groups:** `control.group.<group>` (6), with the headings of §3.1.
- **The reasons:** `control.fixed.<back|menu|number>` (3).
- **The pad inputs:** `control.button.<name>` (26) and `control.axis.<axis>.<plus|minus>` (12).
- **Rules for the wording:**
  - Titles are short enough that a title never runs into its value, and part B measures every row.
  - The `ui_` rows have short titles ("Menu up"), since the engine's own events may make their values long.
  - No shown text is an identifier: every placeholder takes a text or an engine key name (§3.5).
  - No word of `CLAIMS` (`texts.rs:21`).
  - "D‑pad" is always written with U+2011, as the rule at `texts.rs:214-221` asks.
- **Key names** are the engine's English names ("Space", "Backspace"), not translated: a limit (§10).
- **`data/text/README.md`:**
  - one bullet for `control.<...>`, with `control.list.<...>` named in it, beside the menu and settings bullets
    (`:14-19`);
  - its sentence on what the texts' test checks (`:22-23`) says "every setting but the controls page's bindings, every
    control", since a `bindings` row has no texts of its own and each control has its own.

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
   - every fact in §13 is read again. Done on 2026-12-09, with a baseline of the texts test and of the menu, settings
     and smoke checks, all green.
1. **The texts test, red.** In `crates/sim-core/tests/texts.rs`:
   - the new `the_controls_and_their_texts` (§5.2);
   - the pages' assertion set to `["game", "graphics", "sound", "controls"]`;
   - an arm for the kind `bindings`, with no per-row texts.

   Run `nix develop --command cargo test --manifest-path driving-simulator/Cargo.toml -p sim-core --test texts`. It is
   red, since there is no `controls.csv`, no controls page and no texts.
2. **The Godot checks, red.**
   - Write `game/tests/controls.gd` and `controls.tscn` with parts A to M, L being the seeded walk (§5.1).
   - Edit `game/tests/menu.gd` and `game/tests/settings.gd` (§5.3).

   Run the controls check (command below). It is red at B, since there is no Controls page.

   **Part A must be green already**, because it proves the engine's behaviour (§8). It ran first, alone, on 2026-12-09,
   and only Tab was red. So I revise it first, as §5.1 says: its list step asks for what §3.7 relies on, and it gains
   the pad's range and who hears a press. It then runs alone again, and is green before anything else is built. If it
   is red, I write `QUESTION.md` and stop the stage (`RULES-SIM.md:89`), and a revised plan goes to review before
   anything is built on the failed assumption.

   Tab is a fault of today's game: "Tab: close" (`game/fault_list.gd:39`) fails whenever the list has rows. This task
   fixes it, as the coordinator decided (§12, answer 8): its page shows Tab as the list's key, its hint names it, and a
   player may move any list command to Tab. Part H's Tab step is the failing test: red today, green with §3.7's
   `_input`.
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
   - the `controls` branch;
   - `_input`, for the open list's commands.

   The smoke, exercise, menu and settings checks must stay green on the default bindings, since the map holds the same
   keys and buttons as before. The menu check's part A proves its own.
7. **`game/menu.gd`:** listening, settling, `plain` rows and `section` headings.
8. **The page and its wiring:** `game/controls_menu.gd`, `add_screen` in `game/settings_menu.gd`, and main.
9. **The lines that name a key:** main's three, and the fault list's hint (§3.9).
10. **The screenshot run's three new pictures.**
11. **The checks, green**, each by exit code and OK line:
    - the controls check (`CONTROLS OK`), twice. The first run draws its seed. The second gets `-- --seed=` with the
      seed the first printed, and must print the same digest of the walk (§5.1, part L);
    - the menu (`MENU OK`) and settings (`SETTINGS OK`) checks;
    - every other check the README lists without a screen (`README.md:116-151`): smoke, drawing, paths, exercise,
      stop_sign, exercise_change, instruments, district and street_drawing;
    - the texts test (`test result: ok`);
    - `cargo fmt --check` and `cargo clippy` for sim-core, whose test file I change (`RULES-SIM.md:101`).

    Four scenes of `game/tests/` I do not run, and the handoff names them:
    - `rewind_finish` writes the player's `user://replays/last.replay` (`game/tests/rewind_finish.gd:231`), and my
      change leaves the paths it uses as they are (§12, answer 6);
    - `traffic` (its command at `game/tests/traffic.gd:23`) waits up to 540 s in one part and 180 s in another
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
      - Verified gives every command with its exit code, OK line and measurement, with the machine and the date. It
        gives the walk's seed and digest from both runs, and the build id part F printed, as the build the replay
        evidence belongs to;
      - Skipped names item 7 (§9), the four scenes not run (step 11), any picture owed (step 12), and the follow-up for
        `game/tests/rewind_finish.gd` with its two-line fix (§12, answer 6);
      - the rule-7 sentence of §6 is quoted whole, without its backticks.

    The driver then takes it to the external review.

**Commands** (from the repository's root; `N` in the second controls run is the seed the first printed):

```
nix develop --command cargo test --manifest-path driving-simulator/Cargo.toml -p sim-core --test texts
nix develop --command sh -c 'cd driving-simulator && mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/controls.XXXXXX")" && ./run.sh --headless --log-file "$run/controls.log" res://tests/controls.tscn --quit-after 12000 -- --run-dir="$run"'
nix develop --command sh -c 'cd driving-simulator && mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/controls.XXXXXX")" && ./run.sh --headless --log-file "$run/controls.log" res://tests/controls.tscn --quit-after 12000 -- --run-dir="$run" --seed=N'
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
- the restart child (`:525-561`, `:587-617`).

It prints `CONTROLS OK …` and exits 0, or prints `CONTROLS FAIL …` and exits 1 (also when a step stalls). Its OK line
ends with what the handoff quotes:

- `Time.get_ticks_usec()` around a bind and around one change through the page;
- the file's size after part F;
- part L's seed, its count of each outcome and its digest;
- the build id part F read from `sim.build_id()`.

Its own state:

- **Its own inputs.** It has `_press` and `_release`, since some steps hold a key, a button or a stick across frames.
  They record what the check holds. Each gives Godot a real event and has it taken at once (`Input.parse_input_event`,
  then `Input.flush_buffered_events`), so no step loses a key or asks too early. The two timing patterns T-2246 reports
  in the menu check are not copied: what takes time is waited for by its own condition.
- **Its pad inputs come from the engine's range.** Wherever it walks or draws the pad's buttons and axes (parts A, B, C
  and L), it counts up to `JOY_BUTTON_SDL_MAX` and `JOY_AXIS_SDL_MAX`, never over `controls.gd`'s table. So an input the
  table lacks fails the check.
- **Its own replay file.** Before main enters the tree it sets `_main.replay_file` to `files/replays/f.replay` in its
  run folder. So K and P write and read only there, and two runs at once never share a file.
- **Its seed.** `--seed=<n>` among its user arguments, read as `game/tests/settings.gd:76-84` reads its own. Without
  it, the seed is drawn from the clock at start. Either way it is printed at once, as `CONTROLS seed=<n>`.
- **The input map and the held inputs are put back.** The map belongs to the whole process, and freeing a main restores
  nothing. So:
  - every part that changes the map outside the game's own path puts it back: A's probe action and list, B's added
    event, and K's added action with its main;
  - every part ends with `_rest()`. It releases by real events whatever the check still holds: keys and buttons up,
    every stick it moved back to 0 on its device. After two frames it asserts that no declared action is pressed or has
    strength, that no key or pad button the check used is still down, and that every axis it moved reads 0. It never
    calls `Input.action_release`, which would hide a held action instead of finding it;
  - then the whole map, every action with its events, the engine's own included, is compared with the snapshot B
    takes. After F it is compared with F's map instead, which G then proves.
- **The defaults, as the check asserts them.** The game's actions, outside `ui_`, hold the inputs the declaration gives
  them, and the `ui_` actions hold the events B's snapshot holds. The declaration lists no key of a `ui_` action, so
  the engine's keys are compared with the snapshot, never with the declaration, and never removed (§3.6).
- **The fixture rule.** Every part that changes bindings starts from the defaults and ends at them, except F, whose
  bindings G restarts on. G ends at the defaults with no entry left.
  - Every case first asserts the state it starts from: the map, at the defaults or at F's, and the store's value.
  - A case about a change first asserts that the state it tests differs from the defaults, and only then that the
    state was kept.

  It is the rule for the fixtures' class in plan 4's "Changes since round 3".
- **Its order:** A, B, C, D, E, F, G, H, I, J, L, K, then M. H, I and L need the first main, and K frees it.

| Part | What it proves | Item |
|---|---|---|
| A | **The engine, as relied on**, before any main exists (§8). The map's actions now are the engine's own; the snapshot is kept for B. **Strength:** on a probe action with a key and an axis (dead zone 0.12), a key press gives strength 1; axis 0.56 gives 0.5 (±1e-6) and raw 0.56. Then both orders: key held, axis added, key released first leaves the axis's 0.5; key pressed again, axis released first leaves 1, and the key's release then gives 0. Axis 0.05 gives strength 0 and raw 0.05. **The other direction:** on a probe event for the axis's minus side, -0.7 gives raw 0.7, and +0.7 straight after, with no rest between, leaves the minus side at 0, strength and raw. **Release:** after a held action's events are erased and added again, `Input.action_release` leaves it not held, also once its key is released. **Devices:** a pad event of device 0 and of device 3 both match a device -1 event. Device 0 at 0.56 and device 1 at 0.8 at once give 0.773 (±1e-3), the larger, and device 1 back at 0 leaves 0.5. **The pad's range:** `JOY_BUTTON_SDL_MAX` is 26 and `JOY_AXIS_SDL_MAX` is 6, so an engine that names one more fails here first. Each of the 26 buttons, in the map with device -1, is pressed by a real press of its number on device 0 and of no other number. **Who hears a press:** a probe node with an action on a key, under a parent that listens too. Acting in `_input` and marking the press handled, the node acts once and the parent hears no press. Left to `_unhandled_input`, it acts once and the parent hears the press once, after it, or not at all when the node marks it handled. **Key names:** every default key name, and every key the check binds, round-trips through `OS.find_keycode_from_string` and `OS.get_keycode_string`. **The focused fault list:** an instance of `game/fault_list.gd` under the root is shown with three rows. Each row is added with its why, as the menu check does (`game/tests/menu.gd:359-362`). Before each press the middle row is selected, so that a move either way shows, and the list gets the focus as `open` gives it (`game/fault_list.gd:65-68`). A probe node beside it records what reaches `_unhandled_input`, and can take an event in `_input` as main does (§3.7). Real presses of the list commands' defaults (Tab, Backspace, K, P, T and Escape; the pad's Start and Back) each reach its `_input`. Taken there and marked handled, each leaves the middle row selected, emits no `chosen`, and reaches neither the list nor `_unhandled_input`. The check prints which of them the focused list would let through untaken: on 4.7.2, all but Tab. **What the list takes**, of every input the engine names: each key whose name reads back as its key, alone and with Shift, and the pad's 26 buttons and 12 axis directions, each pressed and put back to rest. The list takes an input when it moves the selection, makes the list emit `chosen`, or never reaches the probe node. Each input taken must be one the live map gives a `LIST_MOVES` action, or Tab, which the window takes; Down and Enter must be among them. The check prints them. The probe actions, the list and the nodes are removed at the end. | §8 |
| B | **The page against the map.** The page opens from the main menu with real keys, through Settings and then Controls. Once it is open, and before B's own probes, B takes the snapshot of the whole map that every later part is compared with. The page's rows are the declared actions in order, then Defaults and Back, with the six headings on their groups' first rows. The game's actions in the map (the map's actions minus A's snapshot) are exactly the declared actions outside `ui_`, and each `ui_` row is an engine action. A probe action added to the map is reported by the check's own comparison as "has no row", so the comparison can fail; once the probe is erased it passes. An event added to the horn directly in the map shows on the reopened page, so the row reads the map, not the file or the declaration; it is then erased and the default shows again. Some rows are checked against literal English values ("W, Up · Right trigger"). Fixed rows show their reason as the detail. **The list's inputs:** `controls.reserved` is read-only, and equals a fresh `reserved_from_map()`. Every `LIST_MOVES` action has its label in the running game: `texts.text("control.list.<action>")` is not the key itself (`game/texts.gd:50-52`). On the live map, the defaults hold no clash in a context of §3.6: no input in two drive actions, and no `in_list` action's input in `reserved`. **The pad's names, against the engine's range:** every button below `JOY_BUTTON_SDL_MAX` and every axis below `JOY_AXIS_SDL_MAX`, each way, has a name, 38 in all and no two alike. Each name has its text, which is not the key itself, and the event made from it is that button or that direction. A number past the range has no name. No row's title runs into its value: the title's width plus a gap stays left of the value's label, measured after layout. The panel fits the window of 1280 by 720. | 1, 6 |
| C | **Keys and buttons.** Lights takes J, a free key: the store and the file hold it, the row shows "J · X", and in a drive a J press switches `sim.lights()` while L no longer does. Lights then hears G: refused, naming the horn, still listening; Escape leaves it, and the store and file bytes are as before. Escape on Wipers leaves the page open with the focus on Wipers. The horn hears pad `y`: refused, naming Change view. **Every pad button of the engine's range**, 0 to `JOY_BUTTON_SDL_MAX` - 1, is pressed for Wipers in turn, by a real press. Back cancels. The ten that other actions hold are refused, each naming its holder. The 14 that no action holds, MISC2 to MISC6 among them, are taken. For each of those, the map then holds that number, the store and the file its name, and the row its text; a real press of it presses Wipers in the map; and the horn hearing it is refused, naming Wipers, with the map, the store's value and the file's bytes as they were. Wipers' own default, the D-pad's right, is taken back and leaves no entry. None of the 26 is refused as `unknown`; button 26, past the range, is. Exercise number is fixed: no listening, and its reason shows. Enter is accepted for the horn (only the menu holds it), and its release presses no row and starts no listening. The release after a refusal and after a cancel acts on nothing. **An input with no name:** the page's `heard`, given a key event that sets neither keycode and then one of `KEY_UNKNOWN`, refuses each as `unknown`. The note is the text of `settings.controls.unknown`, and nothing changes. **No action stays held:** (a) Up is captured for Accelerate while Up is held through the change and released after it; (b) W is held while the pause menu opens, Accelerate is moved to another key, then W is released. Each time, after the menu closes, Accelerate's strength is 0 for 60 frames and the drive's throttle stays 0. It ends with Defaults. | 2 |
| D | **Axes, pairs, devices**, each case from fresh defaults. **Capture:** Accelerate, then the left stick pushed up past half: its pad input is `left_y-`. The stick's way back (0.8, 0.4, 0) leaves the focus on Accelerate. In a drive, `left_y` at -0.56 gives a throttle of 0.5 (±1e-3), -0.05 gives 0, and the right trigger gives none. **The pair's input alone clashes:** in that state, steer_left hearing `left_y+` is refused through `held_pair`, naming `left_y-`, Steer right and Accelerate, though `left_y+` itself is free. Both halves, the store, the file's bytes and the map are unchanged. **The heard input is judged first:** steer_left hearing `right_x+` is refused through `held`, naming Look right (stick), which holds it. **A turn:** steer_left hearing `left_x+` is accepted in one write, steer_left `left_x+` and steer_right `left_x-`, both in the file. `left_x` at +0.56 then gives steering -0.5. **The pair's key and button:** steer_left hearing D is refused, naming Steer right, with nothing changed. Steer_right takes `paddle1`, and steer_left hearing `paddle1` is refused the same way. **Others:** Brake hearing `right_x-` is refused, naming Look left (stick). The horn ignores a moved stick and keeps listening, and the focus does not move. An axis row also takes a key: steer_left takes N, then N gives -1, A gives 0, and Steer right keeps D and Right. **Keyboard and stick together, under the defaults:** A alone gives -1, `left_x` at +0.56 alone gives +0.5 (±1e-3), and both give -0.5, where the stick used to replace the keys. A released first leaves +0.5, the stick released first leaves -1, and both released give 0. **Devices, under the defaults:** `left_x` at +0.56 on device 1 alone gives +0.5, as on device 0. Device 0 at +0.56 with device 1 at +0.8 gives 0.773 (±1e-3), the stronger push. Opposite pushes give the difference of the two halves: device 0 at +0.56 with device 1 at -0.56 gives 0, and device 0 at +0.56 with device 1 at -0.8 gives -0.273 (±1e-3), which is 0.5 less 0.773. | 3, 2 |
| E | **Defaults, with no unknown entry.** The map is at the defaults again, as §5.1 defines them, the rows show them, and `controls.bindings` has left the file. | 4 |
| F | **The replay.** It first proves the defaults: the map is at them, and the store holds no bindings. The district is started as `game/tests/settings.gd:405-407` does, with the menu closed. It is driven with real input: S held, F pressed three times until `sim.selector()` is D, S released, then the right trigger at 0.384 (throttle 0.3) for 360 ticks, with Q and L pressed once on the way. Then the trigger is released and S held until the speed is below 0.5 km/h. Tab opens the fault list and the drive pauses, and the check proves it stands. K, through the open list, saves to the check's `replay_file`, and state A is read at that standing tick (`game/tests/settings.gd:1262-1273`), with at least one fault and one road user near so that the comparison is not empty. Through the pause menu's settings, all 28 changeable actions get a new key and a new pad input through the page, and each change takes an input that is free at that moment, so none is refused and no stopover is needed. Every new key is one no action holds. The axis halves move in the order looks, steering, then accelerate and brake, each onto an axis the change before it freed. The 20 button actions take 20 of the 25 buttons that are not Back, each one free at that moment. The five list commands a player can change take MISC2 to MISC6, so all five are among them. No `in_list` command takes a list move's input. Each change is read back from the map and the store, and at the end no changeable action keeps any of its default inputs. After Resume, the new play key plays the file: the replay ends at A's tick, not refused (as `game/tests/settings.gd:480-481`), reaches its end and stands, and state B equals state A field by field, the floats exact. The new take-over key takes over, the new accelerate key moves the car, and W gives strength 0. The replay line and the task line name the new keys; the new fault-list key and Enter on a fault give the message with the new take-over key; and the fault list's hint names the new keys (§3.9). F reads `sim.build_id()` for the OK line: the drive was recorded and replayed by that build, in this run. **F does not end at the defaults:** G restarts on its bindings. | 5, 2 |
| G | **Kept between runs, on F's bindings.** It starts from F's state and proves it first: in the map and in the store, every changeable action has none of its declared default inputs, and each pair holds opposite directions of one axis. The check adds an unknown action's entry (`retired_action`, with the key N) to the bindings through its own store, as a hand edit would, and the map does not change. It copies the file into the child's own folder for the user's data and reads the copy back, as `game/tests/settings.gd:525-542` does. The child is this scene with `--restart` and `--user-dir` (`:543-545`); its main is the root's child with no store, and binds at start (`:587-617`). It prints `CONTROLS RESTART {json}`: the file and the folder it read, the store's message, every declared action's input names read from its map, whether `retired_action` is an action in its map, and the warnings `resolved` gives. The parent then finds four things. The child read its own copy. The child's input names equal the parent's, action by action, so every key, button and turned pair F set came back, MISC2 to MISC6 among the buttons. `retired_action` is not in the child's map, and its warnings name it. The copy's bytes are as written. Back in the parent, the horn takes another key no action holds, through the page: the unknown entry stays in the store and the file. Defaults then leaves only it, and the map is at the defaults. Last, the check's own `store.reset_page("controls")` removes it, so H starts with no entry. | 4 |
| H | **The open fault list**, with real key and pad events through the focused list (§3.6). Each step opens the list in a drive, adds rows until it holds two, each row with its why, as the menu check does (`game/tests/menu.gd:359-362`; `game/tests/exercise.gd:111-115`). It then selects the first and gives the list the focus. The check counts `chosen` itself. It also counts the presses that get past main. It is main's parent, so the engine gives it a press after main (part A), and main marks none handled in `_unhandled_input` (`game/main.gd:424-472`). **Defaults, keyboard:** Down selects the second row and Up the first, and the list stays open. Enter emits `chosen` once, for the selected row, and the list closes. K saves to the check's `replay_file`, and the list stays open. Tab closes the list, which it does not today (§2), and Tab again opens it. Escape closes it, and no pause menu opens. Backspace, P and T each close it, with their own effect, once: a new attempt, the saved replay asked for, and the take-over message. **Defaults, pad:** the D-pad's down moves the selection, A emits `chosen`, and Start and Back each close the list. **Once each, and early only there (§3.7):** the six commands, each by its key and by its pad button where it has one, in three states. With the list open, as above, the check hears none of their presses: main had them in `_input` alone. With the list and the menu closed, it hears each once, and each has its usual effect. With the pause menu open, it hears none, and none acts on the drive: the list stays closed, and the epoch, the attempt's start, the message and the replay file's bytes stay as they were. Escape and Back come last there, and resume the drive, which is the menu's own answer. **Refused through the page**, by real events while listening, each time through `held_list`: the list's key hearing Enter, take-over hearing an input the live map gives `ui_page_down`, and P hearing one it gives `ui_home`. With the handbrake first moved to `paddle2`, the list's key hearing the pad's A is refused the same way, and with selector_down moved to `paddle3`, K hearing the D-pad's down. Each note is compared whole with the text it must show: `settings.controls.held_list` with the input's name and the label of the list's action, for example PageDown, the engine's name, with the label of `ui_page_down`. No note holds `control.`, `settings.` or `ui_`. Listening goes on, and the store, the file's bytes and the map are unchanged. Escape then leaves the row. Take-over hearing Down is refused through `held`, naming Brake, since the drive's rule comes first. **The list keeps its moves:** the horn takes Enter, and Enter on the focused list still emits `chosen` once. **Changed list commands:** the list's key takes J and the pad's `right_stick`, take-over takes U, and Restart takes Tab, which no action holds now. Through the focused list, J and the right stick each close it, U closes it with the take-over message, and Tab closes it with a new attempt. The hint names J and U (§3.9). It ends with Defaults. | 2 |
| I | **The gaze**, with real right-stick events, from the defaults, the menu closed and no autopilot. The look is read from main's `_read_controls()`, and once from the simulation. **The sectors**, each position reached from rest, against the look the rule gives (`game/main.gd:566-572`; 1 is the left shoulder and 5 the right, `:94-95`): (0, 0) gives 0; (0.59, 0) gives 0; (0.61, 0) gives 4; (-0.61, 0) gives 2; (0, -0.61) gives 3; (0.3, -0.59) gives 4 and (0.3, -0.61) gives 3; (-0.6, 0.41) gives 1 and (-0.6, 0.39) gives 2; (0.6, 0.41) gives 5 and (0.6, 0.39) gives 4; (0, 0.7) gives 5 and (-0.01, 0.7) gives 1. Back at rest, each gives 0 again. **With the look keys:** X held gives 2; X held with the stick at (0.61, 0) gives 4, since the gaze overrides the keys; the stick back at rest gives 2 again, and X released gives 0. Z and B held together give 5, as the keys' loop does today (`:551-554`). **Through the simulation, still under the defaults:** in a drive, the right stick at (-0.61, 0) makes `sim.look()` 2 within ten ticks, and at rest 0 again. **Changed:** Look left (stick) hearing `right_x+` turns its pair, so (0.61, 0) gives 2 and (-0.61, 0) gives 4. Look up (stick) hearing the left stick pushed up takes `left_y-`, and its pair `left_y+`. The left stick at (0, -0.61) then gives 3, and the right stick's up gives 0. It ends with Defaults. | 3 |
| J | **The store's edges**, on files of its own, through `resolved` and the store, with no change to the map: `bindings` not an object (it reads `{}`, is named, and stays until a change); `controls` not an object (repaired, with a backup); refused parts read as defaults and stay in the file; a fixed action's entry is ignored and named; a clash a hand edit made, in the drive and in the open list, is applied and named; `value()` and `set_values()` hand out copies, of kept values and of the default. **The snapshot is the only source:** `resolved` given an `in_list` entry on Enter names a list clash with the snapshot `{"Enter": "ui_accept"}`, names none with an empty one, and with `controls.reserved` names the clash that start would log. **No name:** `change()` given a key event that sets neither keycode is refused as `unknown`. | 4 |
| L | **The seeded walk** of the clash rule's class, described below: two fixed steps from conflicts a hand edit left, then 300 drawn changes through the page, each predicted from the live map and judged by the transition guarantees of §3.6. Its seed is printed, and `-- --seed=<n>` walks the same steps. | 2, 3, 4 |
| K | **Adding a control.** The first main is freed. A second main gets a copy of `controls.csv` with one added row (an axis action `probe_clutch`, key J) and a copy of the texts with its title, through `controls` and `texts`, and a store on its own file. The map holds the action, the page shows its row in its group, B's comparison passes, and the page changes its key, all with no change to the page's code. Then the main is freed and `probe_clutch` erased. | 6 |
| M | **The player's own files.** `user://settings.json` with its backup and temporary file, and `user://replays/last.replay`, are as they were before the run: the same bytes, or still absent. | safety |

#### Part L: the seeded walk

Rule 25 asks for "a seeded test that walks the class and prints its seed when it fails"
(`docs/driving-simulator/system-model.md:264-266`). The class is the one rounds 1 to 3 found three times: a change
judged against only part of what holds an input (plan 4's "Changes since round 3"). L walks it on the first main, with
the page open from the pause menu, and judges every step by the transition guarantees and the two equalities of §3.6.

- **The seed.** A `RandomNumberGenerator` with the seed makes every draw, and the walk reads nothing else that varies,
  so `-- --seed=<n>` walks the same steps.
- **Its start, from conflicts a hand edit left.** From the defaults, proven, the check writes a hand edit through its
  own store, as G does. It holds two conflicts the page itself never makes: Lights on G, which the horn also holds, and
  the list's key on Enter, an input of `ui_accept`. Beside them is an unknown action's entry. Main rebinds and keeps
  both conflicts as stored (§3.2), and `resolved` names them. Two fixed steps follow, judged as every drawn step is:
  1. Wipers takes U, a key no action holds: an unrelated accepted change. Wipers' keys alone changed, and the two
     conflicts are still the only ones;
  2. Wipers hears G: refused through `held`, naming G and Lights, the first holder in the declaration's order. The map,
     the store's value and the file's bytes are as they were, the two conflicts with them.

  Defaults then keeps only the unknown entry, and the drawn steps start from the defaults, proven.
- **300 steps.** One step in 25 is Defaults, through the menu's `chosen("defaults")`. Every other step draws an action
  and an input:
  - an action of the 35, fixed ones included, chosen through the menu's `chosen` signal, as Enter on its row gives it;
  - an input, by its kind first and then within it: a key a declared action holds by default; a key the live map gives
    a `LIST_MOVES` action; one of five keys no default holds; a pad button of the engine's range, 0 to
    `JOY_BUTTON_SDL_MAX` - 1, MISC2 to MISC6 with the rest; or an axis direction of its range, at ±0.8 on device 0. On
    an axis action, half the draws are axis directions.

  The input goes in as a real event, and then back to rest: a key or button released, a stick back to 0.
- **The prediction.** Before the event, the check reads the rule on the live map, in about 20 lines of its own. It
  predicts the outcome, with its input and its holder, the first in the declaration's order (§3.3, step 4):
  - fixed: no listening, and nothing is sent;
  - cancelled: an input of `back`;
  - ignored: a stick heard on a button row;
  - held, held_pair, held_list or accepted.

  The page must give that outcome. So a difference between `resolved` and the map, or between `change()` and the rule,
  fails a step. No step predicts `unknown`, since the engine names every input drawn, so an input that the table of §3.1
  lacks fails its step too.
- **After every step**, against the state before it:
  - the note is the expected text whole, with no `control.`, `settings.` or `ui_` in it;
  - **the transition guarantees of §3.6:**
    - an accepted axis direction on an action with a pair changed that action's and its pair's pad inputs alone, to
      the heard direction and its opposite; on Accelerate or Brake, that action's pad input alone;
    - an accepted pad button changed that action's pad input alone;
    - an accepted key changed that action's keys alone, to the heard key, and kept its pad input;
    - no other action's inputs changed, and every conflict after the step was there before it;
    - a step that changed nothing (fixed, cancelled, ignored or refused) left the map, the store's value and the
      file's bytes as they were. A refusal keeps listening, and the check's Escape then ends it, changing nothing
      either;
  - after a Defaults step, the map is at the defaults (§5.1), and the store holds the unknown entry alone;
  - **the two equalities of §3.6:** the game's actions hold what `resolved(stored bindings, controls.reserved)` gives,
    and the `ui_` actions' events equal B's snapshot of them;
  - the unknown entry is still in the store and in the file;
  - `_rest()` finds nothing held.
- **Its report.** Every failure in L prints `CONTROLS FAIL L seed=<n> step=<i> …`. The OK line gives the seed, the
  count of each outcome, and a digest: the hash of every step's action, input and outcome, in order. The counts are
  printed, not required, since parts C, D and H give each outcome on purpose.
- **Its end.** Defaults, then the check's own `store.reset_page("controls")`, which removes the unknown entry.

The figure for `--quit-after` is set at the build from a first run, with room to spare, since the OK line is the
evidence. The check's line in `driving-simulator/README.md` sits beside the settings check's:

```
mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/controls.XXXXXX")" && ./run.sh --headless --log-file "$run/controls.log" res://tests/controls.tscn --quit-after 12000 -- --run-dir="$run"
```

### 5.2 The texts test: `crates/sim-core/tests/texts.rs`

**New: `the_controls_and_their_texts`.** It reads `data/settings/controls.csv` when it runs, as `:375-377` does, and
asks:

- **The file:** no double quote. Source, Licence, Date (YYYY-MM-DD) and Grade in the comment, as `:379-412` asks of the
  settings. Columns found by name, and every row the header's length.
- **Actions:** names unique and written `[a-z_]+`. Kind `axis` or `button`.
- **Groups:** never split, and pinned to `["driving", "gears", "lights", "looks", "drive", "menu"]`.
- **Fixed:** empty, `back`, `menu` or `number`. A `ui_` action is fixed `menu` and has no keys. Every other fixed action
  has keys.
- **Pairs:** only on axis actions, both ways, with default pad inputs on the same axis in opposite directions.
- **Pad inputs:** an axis input only on an axis action, and every pad name used is one of the 38 of §3.1. Those are
  written here too, with a comment naming `game/controls.gd`, and each has its text (`control.button.<n>` or
  `control.axis.<a>.<plus|minus>`). Part B of the controls check holds the same names to the engine's range.
- **`in_list`:** empty or `yes`, and `yes` only on a button action. The actions marked are pinned to `fault_list`,
  `reset`, `save_replay`, `play_replay`, `take_over` and `back`, with a comment that a command added to the open list
  is added there too.
- **Defaults never clash:** no key in two defaults outside `ui_`, and no pad input in two. No `in_list` action's
  default pad input is one a `ui_` row declares. The engine's own keys for its `ui_` actions are not in the file, so
  part B of the controls check holds the keys to the same rule on the live map.
- **Texts:**
  - `control.<action>`, `control.group.<group>` and `control.fixed.<reason>`;
  - `control.list.<action>` for the ten names of `LIST_MOVES`, pinned here with a comment naming `game/controls.gd`.
    Part B of the controls check proves, in the running game, that every name of `LIST_MOVES` has its label;
  - the page's texts with their placeholders: `{action}`, `{input}` and `{pair}` where §3.8 gives them, and none in
    `settings.controls.unknown`.

**Changed in `the_settings_and_their_texts`:**

- `:460` becomes `["game", "graphics", "sound", "controls"]`;
- the per-row texts (`:482-484`) are skipped for kind `bindings`;
- the kinds' match gains `"bindings" => assert_eq!(row[default], "", …)`;
- its comment says that "every page, setting, value and message has its text" (`:371`). It will say every page, value
  and message, and every setting but a `bindings` row, whose page shows the controls with texts of their own.

**The file's header** makes the same promise: "a text for every page, setting, value and message" (`:5-6`). It gets the
same exception, and nothing else in it changes.

### 5.3 Edits to the two existing Godot checks

**`game/tests/menu.gd`:**

- the list (`:175-176`) gains "controls", and the loop (`:178`) walks it, so `_see`, `_chosen_row_shows` and
  `_keys_keep_dpad` cover the page;
- `_see` refuses `control.` too (`:1000-1002`);
- "three pages" becomes four (`:9`, `:261`);
- `_pad`'s comment says "device 0, as the game binds its buttons" (`:1169`). It will say that the check uses device 0
  and the game binds every pad, as in the settings check (below).

**`game/tests/settings.gd`:**

- C (`:231`) and H (`:626`) skip `controls`, with a comment naming `game/tests/controls.gd` parts B, E and G, which
  cover it;
- the header's lines for C (`:9-12`), E (`:15`), G (`:18-20`) and H (`:21`) say "the game, graphics and sound pages",
  since they would otherwise claim every setting, the bindings included. E moves no language either, which this
  check's own part J covers, so its line says "every setting of those pages but the language". G's line already says
  "but the language";
- `_pad`'s comment (`:1348`) says the game binds every pad.

Its other parts need nothing. D, E and F set and compare only the three pages' settings (`:397-401`, `:440-447`), G's
S3 names them (`:513-518`), and `_open_page` already takes its list of pages from the store (`:1287-1291`). `_defaults`
walks every page, the Controls page too (`:1235-1241`), and still holds: this check never changes the bindings, and
`_same` compares the two empty objects by type and content (`:1255-1258`). No other assertion changes.

## 6. Documentation

Every scoped sentence below answers one question: which pages or parts does the check it names cover? A search for
"every setting" under `docs/driving-simulator/` and `driving-simulator/` (outside `target/` and `local/`) found these,
and §6 and §5.3 scope each one that the bindings would make untrue. The other hits stay true with the bindings:

- `docs/driving-simulator/sim-game/settings.md:33` (a change of binding takes effect at once) and `:138` ("every
  settings page");
- `docs/driving-simulator/sim-game/README.md:188`: every setting is on the settings page, the controls row included
  (§6), and the contracts it names are the settings modules';
- `game/settings.gd:1` and `:110`;
- `game/settings_engine.gd:146`, which names the graphics and sound pages;
- `game/tests/settings.gd:1235`;
- `crates/sim-core/tests/texts.rs:348` ("every settings screen");
- `data/text/texts.csv:118`, the shared Defaults text, since the Controls page has its own (§3.5).

**`docs/driving-simulator/sim-game/controls.md` (new).** It is made with
`track docs new docs/driving-simulator/sim-game/controls.md "Controls" --type reference` and keeps the template's
`## What it covers` and `## Reference`, as `settings.md` does. Under Reference, as level-3 sections:

- the declaration and its columns;
- the input map (dead zone, devices, `ui_` actions, release);
- the file's shape, how its names are read, and what is refused;
- the clash rule, stated as the transition guarantees and the two equalities of §3.6, with its three contexts, the
  snapshot of the list's inputs, and the inputs a list command cannot take;
- listening for an input, and how the menu swallows a captured input's way back;
- adding a control, step by step;
- "The module contracts", a level-3 heading as on `settings.md` (`:177-226`), in its form: `controls.gd`, with
  `FileAccess` among its dependencies, and `controls_menu.gd`, with the menu's `listen` and `heard` among its own;
- what the check proves, with part L's seed and how to walk one again;
- performance, privacy and boundaries.

The gaps go on the game's page, not here.

**`docs/driving-simulator/sim-game/README.md`.** The page is near its limit, so it gets compact items only:

- item 15 (`:57`) says four pages;
- item 17 (`:59`) says "on a page of settings", and the Controls page's own keys;
- one new behaviour item: what the Controls page does, where bindings are kept (`controls.bindings` in
  `user://settings.json`), and how a control is added (a row in `data/settings/controls.csv` and its text), with the
  detail on controls.md (item 8);
- "What exists" (`:104-120`):
  - one bullet each for `game/controls.gd`, `game/controls_menu.gd`, `data/settings/controls.csv` and
    `game/tests/controls.tscn`;
  - `:117` adds `control.` to the texts' key prefixes, and `:118` adds the controls' declaration to what the texts'
    test checks;
  - `:120` says the settings check changes "every setting of the game, graphics and sound pages";
- "Who holds the input" (`:154-166`): listening and settling, and two sentences for the open fault list. Main acts first
  on the commands that serve it, Tab among them. The focused list takes the engine's moves (`:162-164`), so a command
  for the open list cannot take one of them;
- "Adding a mode or a vehicle" (`:202`): a line for a control;
- "Boundaries" (`:210`): a line;
- the behaviour changes, steering adding its halves and every pad driving, as one item;
- "Where" (`:224-236`): the new files.

Its Known gaps keep T-2155's help gap (`:220`). The T-2153 gap (`:222`) says there is "no gamepad button of its own for
a restart", which this task makes untrue, since the player can now give restart a button. The bullet keeps its tag and
says there is no default button for a restart: on the gamepad, Restart is in the pause menu unless the player gives it
one on the Controls page. I measure the characters first, without generated blocks or references' paths. If they
would pass 20,000, the four "What exists" bullets become one, pointing to controls.md, and a sentence of the
behaviour item moves there too.

**`docs/driving-simulator/sim-game/settings.md`** had about 900 characters of room. I measure first, as above:

- the table (`:36-54`) gains one row, controls and `bindings`: the player's changed keys and gamepad inputs, by
  action, none by default, with a link to controls.md. "What it covers" (`:22`) promises every setting, and the row
  keeps that true;
- step 2 of "Adding a setting" (`:159-161`) gains one sentence: a `bindings` row needs no texts of its own, since its
  page shows the controls, each with its own texts (link to controls.md);
- the kind `bindings` in the kinds (`:165-175`). The sentence after the list (`:173-174`) then says that the screens
  show the first five kinds, and that a row of another kind gets a screen of its own through `add_screen`;
- `add_screen(kind, screen)` in the settings screen's contract (`:213-226`), whose "Enforced by" (`:226`) gains part B
  of the controls check. The store's "Enforced by" (`:197`) gains its part J, which proves the copies;
- the checks (`:240-248`) are scoped to the pages they walk. C steps every setting of the game, graphics and sound
  pages (`:240`). D, E and F change every setting of those pages but the language, which the settings check's own
  part J covers (`:243-245`, `:254`). H is Defaults on each of those pages (`:248`). One sentence then says that the
  controls check proves the Controls page, with a link to controls.md.

If the page would pass 20,000 characters, the kinds' bullet keeps only the kind's name, its default and the link, and
the sentence on the controls check keeps only its link.

**`driving-simulator/README.md`:**

- after the keys (`:77-84`): these are the defaults, and Settings → Controls lists and changes every control;
- `:89`: four pages, the controls named;
- `:91-92`: Left and Right change a value "on the other pages";
- the settings check's comment (`:157`) says "every setting of the game, graphics and sound pages changed on its
  page";
- in the list of checks, the wheels check T-2203 left out: its comment and its line, `./run.sh --headless --log-file
  "$PWD/local/logs/wheels.log" res://tests/wheels.tscn --quit-after 2400`. The coordinator's notes of 21:20Z on
  2026-12-09 agree it;
- after the settings check's line (`:162`), the controls check's comment and line. The comment says what it walks: the
  Controls page against the input map, every control changed and kept, refusals that name the holder, the open fault
  list, a drive replayed the same after every binding changed, a seeded walk of changes that `-- --seed=N` repeats,
  and a control added from a copy of the declaration. It ends with its own folder for each run, the player's files
  never written, and CONTROLS OK or CONTROLS FAIL.

**`driving-simulator/docs/architecture.md`:** line `:117` reads "its letters are the game's keys (P, T and the switches,
by default)".

**`driving-simulator/data/text/README.md`:** the bullet and the sentence of §3.8.

**`docs/driving-simulator/sim-vehicles/README.md`** is T-2203's page, read again on 2026-12-09 once that task was
approved. Two changes, nothing else (§12, answer 1):

- the gap bullet tagged T-2231 (`:242`) is deleted. The first gap (`:232`) already says that the clutch and the other
  drivetrain controls do not exist yet;
- the fact is written once, as item 22, at the end of "The controls to come" (items 19 to 21, `:64-68`), tagged
  `<!-- T-2231 -->`. T-2203 added items 22 to 28 after them (`:70-78`), so those become 23 to 29. A search of the
  simulator's pages found nothing that names one of them by its number. It starts from the coordinator's text, with
  the link and the path the page writes in full (`:253`): "Each of them gets its key, and its row on [the controls page](../sim-game/controls.md),
  when the task that reads it declares its action in `driving-simulator/data/settings/controls.csv`; until then it
  has no key." That is 30 words.

**`docs/driving-simulator/modules.md`:** the sentence at `:33-34` gains one clause, to read "…are on [the settings
page](sim-game/settings.md#the-module-contracts), and those of its controls modules on [the controls
page](sim-game/controls.md#the-module-contracts)." That is 29 words, and the anchor is controls.md's level-3 heading.

**`docs/driving-simulator/system-model.md`, rule 7** (`:130-138`): one sentence, right after "…road users nearby."
(`:133-135`). It says which check changes what, so that the sentence before it no longer reads as the settings check
changing the bindings:

> The settings check leaves the key and gamepad bindings at their defaults; the controls check,
> `driving-simulator/game/tests/controls.gd` (part F), changes every one the player can change, and the drive it
> recorded reaches the same state.

That is 33 words, and the handoff quotes the final text. Nothing else in rule 7 changes. Rule 2 already counts "the
checks without a screen under `game/tests/`" among what keeps it (`:81-83`), and it stays as it is.

**The docs lint** runs on every page I wrote or changed, by the command of the lane's rules (`RULES-SIM.md:101-102`):
`nix develop --command sh -c 'cd project-tracker && node --import tsx scripts/docs-lint.ts'`.

## 7. Files

**New:**

- `driving-simulator/data/settings/controls.csv`
- `driving-simulator/game/controls.gd`
- `driving-simulator/game/controls_menu.gd`
- `driving-simulator/game/tests/controls.gd` and `controls.tscn` (written for the gate, with part A alone)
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

## 8. What the design relies on in the engine, measured

I could not read Godot 4.7.2's source here, so each point has a step in part A, and a red A stops the build (§4 step 2).
Part A ran on 2026-12-09 on Godot 4.7.2-stable (official), on the Mac the lane works on, without a screen. The command
is §4's for the controls check; that run's output is kept in my scratch directory (gate/gate-out.txt). Points 1 to 6
hold, and 7 holds for every command but Tab.

Points 8 and 9, the first item of 7 and `KEY_UNKNOWN` were measured the same day, after round 6, by two scripts of my
scratch directory run through `run.sh` without a screen (gate/probe-7.gd and gate/probe-7b.gd, their output in
gate/probe-7-out.txt). The revised part A repeats them.

1. **Strength.** An action's strength is the max over its events, whatever order they are pressed and released in. An
   axis event's strength is rescaled past the dead zone, as `_dead` did: (|v| − dz) / (1 − dz). Its raw strength is |v|
   in its direction, with no dead zone; the gaze rule needs that.
2. **Release.** `Input.action_release(action)` clears an action's held state, including state held through an event
   that was erased.
3. **Devices.** A map event of device -1 matches every device, and an action's strength is the larger of the devices'.
   So two pads pushed the same way give the stronger push. Pushed opposite ways, each half takes its own push, and
   steering gives their difference, which is 0 only when the two are equal (part D).
4. **Key names.** `OS.find_keycode_from_string` and `OS.get_keycode_string` round-trip every key that the declaration
   and the check use, and every other key the engine names. Two more facts came out of it:
   - a code the engine does not know gets the text "�", so a name counts only when it reads back as its key, and
     `KEY_UNKNOWN` reads back as "Unknown", so it is refused by its code (§3.3);
   - the Alt key is "Option" on a Mac, so a modifier's name depends on the system (§10).
5. **Parsed sticks.** A stick event parsed by a check moves action strengths. The old raw `get_joy_axis` reads could
   not be driven this way, so this change also makes the pad's axes testable.
6. **The other direction.** An axis event also reaches an action bound to the other direction of its axis, and sets
   that action's strength and raw strength to 0. Without it, a stick moved straight from left to right would leave the
   left half held, and the gaze would read both halves.
7. **The focused fault list.**
   - Of every input the engine names (190 keys, alone and with Shift, 26 pad buttons and 12 axis directions), it takes
     these alone. As moves: Up, Down, Page Up, Page Down, and the up and down of the D-pad and of the left stick. As a
     choice: Enter, the keypad's Enter and Space. And Tab (below). All but Tab are inputs of `LIST_MOVES` actions.
   - Once the game has run, the pad's A is a choice too. The list does not mark a choice handled, so Enter reaches main
     as well.
   - It lets Backspace, K, P, T, Escape, Start and Back through to main.
   - **Tab it does not let through.** With rows and the focus, Tab never reaches `_unhandled_input`, the focus stays on
     the list, and in the real game the list stays open. With no rows, and so no focus, Tab closes it. The cause is the
     window's own focus move, the engine's `ui_focus_next`, which holds Tab: with that action emptied for one press, Tab
     reached the game, and with it put back, it did not.
   - A node that takes an event in `_input` and marks it handled has it before the list: measured with Tab, Escape,
     Enter and Start, each taken once, with nothing done by the list. §3.7 relies on this.
8. **The pad's range.** In the running engine too, `JOY_BUTTON_SDL_MAX` is 26, `JOY_AXIS_SDL_MAX` is 6, and MISC2 to
   MISC6 are 21 to 25. Each of the 26 buttons, in the map with device -1, is pressed by a press of its number and of no
   other. A script cannot list the names: the engine refuses it with 'Global enum "JoyButton" cannot be used on its
   own'.
9. **Who hears a press.** A node hears an unhandled press before its parent does, and its parent hears none that the
   node marks handled. A node that acts on a press in `_input` and marks it handled acts once, and its parent hears only
   the release. Left to `_unhandled_input`, the node acts once and the parent hears the press as well. Part H counts by
   this.

Settling (§3.4) removes what plan 1 assumed about when a Button presses. Part C proves the behaviour with real events
instead.

## 9. Item 7 and T-2155

T-2155 is todo. At the build I read its state again.

- **If it is not done,** the handoff names item 7 under Skipped, as the item allows and the coordinator agreed (§12,
  answer 4). HELP stays the fixed text, and the existing gap at `docs/driving-simulator/sim-game/README.md:220` already
  says it is not made from the bound keys.
- **If it is done,** the check gains one step: after a change, the help shows the new key with no other step.

## 10. Left out, and why

- **The help block (HELP):** T-2155's item 3, under item 7.
- **Devices, wheels, pedals, shifters, curves, force feedback and per-device profiles:** T-2153. The store's nesting is
  ready for it (§3.2).
- **A second key after a change.** Changing a control's key replaces its keys with one key, and Defaults brings both
  back. A limit, stated.
- **Key names** are the engine's US-layout names, by physical key, in English. A limit, stated. A modifier's name
  depends on the system ("Option" on a Mac), so a file taken to another system reads that key as refused, and the
  control has its default there.
- **A pad button or axis the engine has no name for** (§2). Its press is refused as `unknown`. A device the engine has no
  layout for can send one, such as a wheel: T-2153. A limit, stated.
- **A pair on a trigger.** The two halves of a pair share one axis (§3.1), and the game reads a trigger one way only
  (`game/main.gd:558-559`). So Steer left on a trigger gives Steer right the trigger's other way, which nothing pushes.
  Both rows show it, and a stick or Defaults puts it right. A limit, stated.
- **Freeing Tab by emptying the engine's `ui_focus_next`.** It would let Tab through in one line, but the game takes
  nothing from an engine action (§3.1, §3.6), and any later screen with a text field would lose Tab.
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
  and once per change, never per frame. The first bind also reads the ten `LIST_MOVES` actions' events once, for the
  snapshot.
- **A change.**
  - one deep copy of the bindings;
  - `resolved()` over the declaration, and for a list command, a lookup of the heard name in the snapshot;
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
- **Per input event,** main's `_input` asks whether the list is open, and only then tests the event against the six
  `in_list` actions.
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
  the engine's moves an open fault list takes (`LIST_MOVES`). It uses `FileAccess`, `InputMap`, `Input` and `OS`. It
  knows the fault list only as that list of action names, the snapshot of their inputs it reads at the first bind, and
  the `in_list` column.
- `controls_menu.gd` owns the page. It uses:
  - the store's `value`, `set_value` and `reset_page`;
  - `controls.gd`;
  - the menu's `open`, `set_row`, `set_note`, `listen` and `heard`;
  - the texts.
- `settings_menu.gd` gains one seam, `add_screen(kind, screen)`.
- `settings.gd` gains the kind `bindings`. The file's format and version are unchanged.
- `fault_list.gd` gains `set_keys(take_over, close)`, which main calls; the list still knows nothing of the map.
- Which command serves the open list is the declaration's (`in_list`), and that it acts before the list is main's
  (`_input`, §3.7). The list is not told.
- `main.gd` composes: it makes `Controls`, binds at start and on `changed`, and reads the actions. `replay_file` is a
  check's seam, as `vehicles_folder` is.
- The simulation is untouched. A replay holds controls and presses (`crates/sim-core/src/input.rs:11-40`), and this
  change adds nothing to the build id's inputs (`crates/sim-core/build.rs:37-54`).
- The game's scripts are not measured as modules (`docs/driving-simulator/modules.md:33-34`). That sentence will point
  to the controls modules' contracts on controls.md (§6). `main.gd` shrinks by about 50 lines.

**A proposed acceptance item, not added:** "The game's own lines that name a changeable key (the replay line, the task
line, the fault-chosen message and the fault list's hint) show the key bound now (evidence: parts F and H)." I add it
at the build if the reviewer agrees.

## 12. The coordinator's answers (22:21Z on 2026-12-08, the eighth on 2026-12-09)

Round 1's seven questions and the gate's one are answered, none of them the owner's, and no question is open. Where
each answer lands:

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
8. **Tab in the open fault list:** this task fixes it. A page that names Tab as the list's key cannot ship with Tab
   dead in the list. §3.7 is the fix, and part H proves it. There is no other design in this plan.

## 13. Read again before the first edit: done on 2026-12-09

The hold ended at 21:20Z on 2026-12-09: T-2150, T-2203 and T-2190 are approved. Everything plan 5 listed here was read
again by its text: the five scripts, the two data files, the texts test, the two Godot checks, the pages §6 edits and
their character counts, and `git status` for the paths of §7. What it changed:

- **No control was added** by T-2150 or T-2203: no action, no key or button, and no command that acts while the list is
  open. The 35 rows of §3.1 stand.
- **The vehicles' page** has new items after the controls to come (§6).
- **The README's list of checks** lacks T-2203's wheels check (§6).
- **T-2155 is still todo,** so item 7 is named under Skipped (§9).
- **The pages have room** for what §6 adds. As `docs.size` counts, of 20,000: the game's page 17,926, the settings page
  18,534, the vehicles' page 17,195, the modules' page 8,094 and the system model 19,273.

After round 6, every line this plan quotes was read again at its place. No file it quotes had changed since plan 6; the
line numbers that were stale before that are corrected ("Changes since round 6").

Before the first edit of each file I still read it again, since another session may have changed it meanwhile.

## Changes since round 6

Round 6's verdict is `revise`, with one disagreement, one missing point and six risks
(`project/reviews/T-2231/plan-6.answer.json:457-471`). I checked each against the repository and the running engine.
All are adopted. None is refused. What plan 6 changed after round 5 is in its own last section (plan-6.md).

### The disagreement: five gamepad buttons were missing

It is right. The engine names 26 buttons, and the plan had 21, from memory. A press of MISC2 to MISC6 would have been
refused as `unknown`, against acceptance item 2.

- **§2 and §8, point 8:** the range, read in the generated API and measured in the running engine.
- **§3.1, §3.2, §3.3, §3.8 and §5.2:** 26 buttons and 12 axis directions, 38 names, in the table, the validation, the
  naming, the texts and the texts test.
- **§5.1, part F:** 20 of the 25 buttons that are not Back, MISC2 to MISC6 among them.

### What was missing: coverage tied to the engine's range

§5.1 states the rule: the check counts over the engine's range, never over the table it tests. Where each point lands:

- **The range itself:** part A holds it to 26 and 6, and part B asks every number for its name, its text and its event.
- **Real capture, and a refused clash:** part C presses all 26 for one control, and has a second control refused each
  button the first took.
- **Persistence and the restart:** part F binds MISC2 to MISC6, and part G finds them again in the child.
- **The seeded walk:** part L draws from the range, and never predicts `unknown`.

### The facts that no longer held

- **§2:** four checks send real events since the gate, not three.
- **§4, step 11:** the traffic check's first wait is 540 s.
- **§2:** the game's page measures 20,402 bytes.
- **Found on reading every quoted line again:** the texts test's lines are one further down (§2, §3.8, §5.2, §6), the
  settings' line of keys too (§2), and two of the bridge's functions about ten (§2).

### The six risks

1. **Early dispatch, exactly once and only there.** §3.7 states it as a condition. Part A measures who hears a press,
   and part H counts each of the six commands in three states: the list open, both closed, the pause menu open. The
   populated list's Tab, the ordinary moves and the engine's own bindings stay tested, and Restart on Tab now tests a
   changed key that the window takes.
2. **Part A again, before the rest.** §4, step 2.
3. **The map and the held inputs.** Kept as they were: §5.1, `_rest()` and the map compared after every part.
4. **The cost of a change.** Kept as it was: §11, measured and with no bound.
5. **Replay evidence.** Kept as it was: §2, and §4, steps 11 to 14.
6. **The unresolved alternative.** Gone: §12, answer 8.

### What else changed

- **§3.3 and part A:** `LIST_MOVES` is a list of ours about the engine as well. So part A now gives the focused list
  every input the engine names, where it gave the ten actions' own. Measured, the list takes none that the ten lack,
  Tab apart.
- **§3.2, §3.3, §8 and part C:** `KEY_UNKNOWN` has no name. The engine names it "Unknown" and reads that back, so plan
  6's rule would have taken every key the engine cannot identify for one and the same key.
- **§3.3:** `input_event(name)`, the way back that part B tests, is named.
- **§10:** two limits written down, inputs the engine has no name for and a pair on a trigger. The way not taken for Tab
  moved there from plan 6's last section.

### The class (rule 25)

Something the engine has or does, written from memory and never asked of it. Tab was the first case and the pad's
buttons are the second, so it gets a rule: what the design takes from the engine, the check asks of the running engine,
over the engine's own range. What falls under it:

- the pad's buttons and axes: parts A, B and C, and part L, the seeded walk, which prints its seed;
- what the focused list takes: part A;
- the keys' names: part A, read back from the engine;
- the `ui_` actions: part B, each one an action of the engine.
