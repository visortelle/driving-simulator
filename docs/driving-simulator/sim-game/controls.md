---
id: 01a25d4a-39c4-780b-891b-1727f8b703c3
title: "The game's controls: the declaration, the input map and the Controls page"
type: reference
visibility: internal
status: current
updated: 2026-12-14T01:27Z
rev: cb055619033addefab855db66998382a687cf82f
tasks:
  - T-2231
  - T-2265
  - T-2205
spec: []
code:
  - driving-simulator/data/settings/controls.csv
  - driving-simulator/game/controls.gd
  - driving-simulator/game/controls_menu.gd
---
# The game's controls: the declaration, the input map and the Controls page

## What it covers

Every control of the game: how it is declared, how it reaches the engine, what the player can change and where that is
kept. Then the rule that an input does one thing at a time, how a control is added, the contracts of the two modules
that hold the controls, and what their check proves. The sources are `driving-simulator/data/settings/controls.csv`
(the declaration), `driving-simulator/game/controls.gd` (the input map), `driving-simulator/game/controls_menu.gd` (the
page), `driving-simulator/game/menu.gd` (a row that listens) and `driving-simulator/game/main.gd`, which puts them
together. The rules every task keeps are on [the game's page](README.md#the-settings).

## Reference

### The Controls page

The page opens from Settings, under the main menu or the pause menu. It has a row for each control, under six headings,
then Defaults and Back. A row shows the control's keys and its gamepad input, as the engine's input map holds them.
Where they are too long for the room beside the control's title, they take more lines there, each input's name on one.

**Changing a control.** Enter, Space, A or a click on a row makes it listen, and the next key or gamepad button becomes
the control's. A control that is pushed further or less, such as the steering or the accelerator, takes a stick or a
trigger as well. Escape, the gamepad's Back or a mouse button leaves the row as it was.

**What gives way.** A key takes the place of the control's keys, both of them where it had two. A gamepad input takes
the place of its gamepad input. Defaults gives every control its own inputs back.

**Turning a direction.** Two controls that are the two ways of one stick, such as Steer left and Steer right, are a
pair. A stick's way given to one of them gives the other the opposite way.

**What is refused.** The row then listens on, and the note under the rows says why:

- another control has the input, and the note names that control;
- the pair would get the opposite way, which another control has;
- the control is a command of the open fault list, and the list moves or chooses with the input;
- the engine has no name for the input.

**What cannot change.** Escape and Back, the number keys and the menu's own moves stay. Their rows say why, and
choosing one shows the reason.

### The declaration

`data/settings/controls.csv` has a row for each control, in the order the page shows them. Its comment holds the
columns in full.

| Column | What it holds |
| --- | --- |
| `action` | the control's name in the input map, in the player's file and in its text, `control.<action>` |
| `group` | the heading it stands under: `driving`, `gears`, `lights`, `looks`, `drive` or `menu` |
| `kind` | `button`, pressed or held, or `axis`, pushed further or less |
| `keys` | its default keys, separated by semicolons |
| `pad` | its default gamepad input |
| `pair` | on an axis, the control on the other way of the same stick |
| `fixed` | why the player cannot change it, `back`, `menu` or `number`; else empty |
| `in_list` | `yes` for a command that serves the open fault list; else empty |

An action whose name begins with `ui_` is the engine's own, for its menus. It declares a gamepad input only, since its
keys are the engine's.

**The inputs' names.** A key has the engine's name, such as `W` or `Kp Enter`. A gamepad button is one of `a`, `b`,
`x`, `y`, `back`, `guide`, `start`, `left_stick`, `right_stick`, `left_shoulder`, `right_shoulder`, `dpad_up`,
`dpad_down`, `dpad_left`, `dpad_right`, `misc1` to `misc6`, `paddle1` to `paddle4` and `touchpad`. A stick or a trigger
is `left_x`, `left_y`, `right_x`, `right_y`, `trigger_left` or `trigger_right`, then `+` or `-` for the way it is
pushed. These are all the buttons and axes the engine names.

### The input map

Each control is an action of the engine's input map. At the start and after every change main has `bind` put the
controls on the player's inputs or the declared defaults.

With the defaults, tap Y or press the right stick in to switch ignition. Hold U or hold the left stick in to
start the engine in P or N. The Y button on the gamepad changes the view. <!-- T-2205 -->

- A key is bound by its place on the keyboard, so a control stays in place on every layout.
- A gamepad input is bound for every gamepad. An action takes the strongest push on it, whichever gamepad gives it.
- A stick or a trigger counts from 0.12 of its way on (grade D), and its strength grows from 0 there to 1 at the end.
  The looks of the right stick have no such dead zone.
- The steering is Steer right less Steer left, so the keys and the stick add up.
- A control whose inputs change is let go, so that a key held through the change holds nothing after it.
- The engine's own actions keep their inputs, and gain the declared gamepad input where they lack it.

The [driving display](drive.md#the-display) and the Controls page read the same input map. In `main.gd`,
`_name_keys` walks the declaration in order, including the looks. It uses `input_text` for several inputs and
`key_text` for a single input or the word for none. The task line, replay line, fault list and message after
choosing a fault share those names.

Starting a drive, changing a binding, choosing Defaults or switching languages rebuilds the labels, even while the
help is hidden. Drawing a frame reuses them.

### The player's file

The changed controls are one setting of [the settings' store](settings.md#the-file), `bindings` on the page `controls`
of `user://settings.json`. It is an object of the changed controls, by action:

```json
"controls": {
	"bindings": {
		"accelerate": {"pad": "left_y-"},
		"horn": {"keys": ["J"]}
	}
}
```

- **Only what was changed.** An entry holds `keys`, a list of keys' names, or `pad`, a gamepad input's name, or both.
  What is back at the declared input leaves the file, so a default changed later reaches the player.
- **What the game cannot use.** The control has its declared input instead, and the game's log names the entry at the
  start. The entry stays in the file until the player changes that input or takes Defaults. Such an entry holds a name
  that is no input's, a stick or a trigger for a `button`, or anything for a control that cannot change.
- **A control the game does not have.** Its entry does nothing, the log names it, and it stays through every change
  and Defaults.
- **A hand edit giving two controls the same input** makes both work. The log names the clash.

**Earlier choices.** A valid saved assignment takes precedence over an implicit ignition or starter default.
Keys and gamepad inputs count separately. For example, a saved Y for Horn leaves ignition on the right stick
alone. A saved empty key list stays empty. An invalid entry claims nothing. Opening the file leaves its bytes
and version alone. The log names each displaced input, the control keeping it and the control losing it.

Freeing that input restores the displaced default. The game resolves these choices when binding or changing
controls. The help and the page then show the inputs in use. <!-- T-2205 -->

### An input does one thing at a time

An input may be used in more than one of these places, since the game listens in one at a time:

- **In a drive,** no two controls have the same input.
- **In a menu,** the engine's own actions move and choose, and Escape and Back go back. No control of the drive works
  meanwhile, so Up may both accelerate and move up.
- **In the open fault list,** the engine's own actions move and choose as well. The commands that serve the list act
  first, before it sees their input, so none of them may have an input of the list's. Any other control may.

The list's inputs are those of the ten actions that `LIST_MOVES` names in `controls.gd`, read from the map once, at
the first `bind`.

A change on the page keeps four guarantees:

1. A key replaces the control's keys and a gamepad button its gamepad input. A freed default can return.
2. A stick's way changes the control's gamepad input, and in the same write its pair's, to the opposite way.
3. The page checks the proposed inputs against both the current and proposed maps, except for the controls
   changing together. This protects active defaults. It checks the input given first, then its pair, then the list's
   reservations. <!-- T-2205 -->
4. A change that is refused leaves the map, the store and the file as they were.

After every change the game's own controls hold in the map what the file and the declaration give them, and the
engine's own actions hold what they held at the start. A clash from a hand edit stays until a change takes the input
from one of the two.

### Listening for an input

The menu's `listen` has a row listen, and its signal `heard` gives the event, or null when the row was left. Until
then every key, button, stick and click stops at the menu before a row sees it, so a captured Enter chooses nothing.

What is left of an input that went down meanwhile does nothing either, until it is let go: the release, a held key's
repeats, and a stick's way back to rest. While a stick is on its way back, the gamepad's other axes move nothing, since
a thumb seldom pushes one alone. A stick is heard past 0.5 of its way and is at rest within 0.2, both grade D.

### Adding a control

1. A row in `data/settings/controls.csv`, among its group's rows. No other control may have its default inputs.
2. Its text in `data/text/texts.csv`, `control.<action>`, and for a new group `control.group.<group>`.
3. The code that reads the action in `main.gd`: `_read_controls` for a control that is held, `_unhandled_input` for one
   that is pressed.

The page and file already handle another row. Check whether a player could have saved its defaults for other
controls. If so, extend the precedence rule in `resolved` and the earlier-file check in part N. <!-- T-2205 -->

Two checks hold this. The texts' test, `crates/sim-core/tests/texts.rs`, fails for a control with no text. It lists the
groups and the commands that serve the open fault list, so a new one of either goes into it too. The controls check,
`game/tests/controls.gd`, fails for an action of the game's that has no row. Its part F gives every control other
inputs, and a new control with a default gamepad input needs another in its `NEW_STICKS` or `NEW_BUTTONS`.

### Limits

- A changed control has one key. Its second comes back with Defaults.
- An input is one key, one button or one way of a stick, never two together and never a mouse button.
- The page cannot clear a control. Earlier choices can displace both inputs for ignition or starter. If the row
  shows `none · none`, give it a free key or choose Defaults. <!-- T-2205 -->
- The keys' names are the engine's, in English, by their places on an American keyboard. A modifier's name is the
  system's own, so a file taken to another system may have that key refused.
- A pair with a trigger works one way only, since a trigger is pushed one way. A stick or Defaults puts it right.
- A command of the open fault list cannot have Home, End or another input of `LIST_MOVES` that the list does not use
  today.
- The check sends the engine the events a gamepad would give. No gamepad in hand has been tried.

### The module contracts

These take the form of [the simulator's module page](../modules.md), which does not measure the game's scripts.

**Contract — game/controls (the input map)**

- **Owns:** `game/controls.gd` and the declaration: putting the controls into the input map, the inputs' names, and
  the rule that an input does one thing at a time.
- **Exposes:**
  - `actions()`, `action(name)` and `list_command(event)`;
  - `bind(bindings, warn)`, `resolved(bindings, list_inputs)`, `change(bindings, name, event)` and
    `defaults(bindings)`;
  - `reserved` and `reserved_from_map()`;
  - `input_names(name)`, `input_text(name, texts)` and `key_text(name, texts)`;
  - the static `heard_name`, `input_name`, `input_event` and `name_text`;
  - `DECLARATION`, `DEADZONE`, `LIST_MOVES`, `EVERY_GAMEPAD`, `BUTTONS` and `AXES`.
- **Depends on:** Godot's `FileAccess`, `InputMap`, `Input` and `OS`, the declaration, and a texts object's `text`.
- **Must never know:** a node, the menu, the store or its file, the simulation or the bridge.
- **How it is replaced:** by any object with the members above. Main, the page and the check use nothing else.
- **Enforced by:** `game/tests/controls.gd`; `the_controls_and_their_texts` in `crates/sim-core/tests/texts.rs`;
  review.

**Contract — game/controls_menu (the Controls page)**

- **Owns:** `game/controls_menu.gd`: the page's rows, what choosing one does, and the words of a refusal.
- **Exposes:** `PAGE`, `KEY` and `ROW`; `open(focus)`, `chosen(id)` and `heard(id, event)`; the signal `closed`; and
  for main to set, `texts` and `message`, which gives the store's message in words.
- **Depends on:**
  - the store: `value`, `set_value` and `reset_page`;
  - the controls: `actions`, `action`, `change`, `defaults`, `input_text` and `name_text`;
  - the menu: `open`, `set_row`, `set_note`, `listen` and `heard`;
  - the texts: `text`.
- **Must never know:** the input map, the file, the simulation, the bridge or main.
- **How it is replaced:** by another screen with `open`, `chosen` and `closed`, which main gives the settings' screens
  with `add_screen`.
- **Enforced by:** parts B to H, K, L and N of `game/tests/controls.gd`; review.

### What the check proves

The controls check, `game/tests/controls.tscn`, runs without a screen, through the real bridge and server, with real
key, button and stick events. Its command is in the game's README. The game it starts has a settings file and a replay
file in the check's own folder. Its parts:

- **A:** the engine as the controls rely on it: an action's strength, its devices and its release, the keys' names,
  who hears a press first, and every input the focused fault list takes. An engine update that changes one fails here.
- **B:** the page against the input map: a row for every action and for no other, each with the inputs the map holds.
  An action with no row is found. Every gamepad input the engine names has its name and its text.
- **C:** a key given to a control is kept, shown and used in a drive. Each of the gamepad's buttons is taken, or
  refused by the name of the control that has it. Escape, Back and a click leave a row, and nothing stays held. The
  inputs with the longest names stay clear of the titles.
- **D:** a stick given to a control, a pair turned in one write, and its clashes. The keys and the stick together, and
  two gamepads.
- **E:** Defaults.
- **F:** Y and U start the car in traffic. The drive is recorded, then every changeable control gets new inputs.
  Replay matches the tick, pose, faults, finish, nearby traffic, ignition, engine phase and lamps. <!-- T-2205 -->
- **G:** the game started again in a new process has F's controls. An entry of a control it does not have is ignored,
  named and kept.
- **H:** in the open fault list each command acts once, Tab among them, the list's moves stay its own, and the page
  refuses a command one of them.
- **I:** where the driver looks for each place of the right stick, also with its ways changed.
- **J:** what a hand edit may hold.
- **K:** a control added to a copy of the declaration gets its row. Changing language updates the rows, hidden help and hints together.
- **L:** the same 300 seeded changes run over a live drive and its replay. Each step checks the note, map, store,
  file, help and hints, including after Defaults. The check prints its seed. Use `-- --seed=N` to repeat the walk.
- **N:** the page saves Y for Horn, U for Lights and right stick press for the right shoulder with the earlier
  declaration. The current game opens the same bytes and warns three times. The map, page, help and actual
  events agree. Neither Horn nor Starter loses an active input to another row. Freeing U restores it. A rebind
  survives restart and Defaults restores both new controls. <!-- T-2205 -->
- **M:** the player's own files are as they were before the run.

### Performance, privacy and boundaries

- **At the start:** one read of the declaration and one `bind`, which goes over every control's inputs once.
- **Per change:** copies of the bindings, a few passes over the controls and one write of the whole settings file, all
  before the next frame. The check prints what one change took. The file keeps what it does not know, so
  [its size has no bound](settings.md#performance-privacy-and-boundaries), and neither has the time of the copies and
  the write.
- **Per tick:** the game reads sixteen controls from the input map, including the starter. Ignition is a press event.
  While the fault list is open, the game checks each event against its commands. <!-- T-2205 -->
- **Privacy:** the file holds the names of controls and inputs only, and stays on the device. Nothing in it is run,
  loaded or used as a path, and an entry is used only once its type and its names are right.
- **Boundaries:** the controls stay in the game. The simulation gets the pedals, the steering and the presses, never a
  key, so a replay holds what the driver did and not which key did it. No control changes what the simulation computes
  or who is on the road, as rule 7 of [the system model](../system-model.md) requires; part F proves it on a replay.
