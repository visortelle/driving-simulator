---
id: 01a26a38-08b2-725a-8194-4703d378cb22
title: "The game's menu: the screens, the input, the pause and the font"
type: topic
visibility: internal
status: current
updated: 2026-12-13T20:21Z
rev: cb055619033addefab855db66998382a687cf82f
tasks:
  - T-2096
  - T-2276
  - T-2327
spec: []
code:
  - driving-simulator/game/menu.gd
  - driving-simulator/game/main.gd
---
# The game's menu: the screens, the input, the pause and the font

## In short

How the menu is built and drawn, how it keeps the input from the drive while it is open, how the pause menu holds a
drive, and what the menu's font lacks. The menu's rules, and how it starts a drive, are on
[the game's page](README.md#the-menu). The settings' screens are on [the settings page](settings.md) and the Controls
page on [the controls page](controls.md).

## The detail

### The screens

The menu is one panel in the middle of the window, built in code. The main scene opens a screen with a heading, rows,
an optional note and the line of keys. Each row is a button with its title, and a line of detail under it where it has
one. The screen `main` holds Start, Settings and Quit, `mode` the modes and Back, `vehicle` the vehicles and Back, and
`pause` Resume, Restart, Settings and Main menu. On the main, mode and vehicle screens the focus returns to the row
chosen last. The pause menu opens on Resume, and on Settings when the settings close back to it.

The menu uses the [scaled interface](settings.md#supported-windows). The heading, note, keys, gaps and margins
take their measured heights first. The rows have up to 440 logical pixels and at least 100 available.
The panel shrinks and recentres as the window or text changes. A long assignment wraps beside the button title.
The rows scroll independently of the note and keys.

The focused button, its detail and its section heading travel together. The menu scrolls them into view on
focus or resize, and two frames after opening when new rows have found their places.
Resizing keeps the same buttons, focus, listening state and refusal message. Godot maps pointer positions through
the same transform as the visible controls. <!-- T-2327 -->

The menu's look is its theme, set in one place in `menu.gd`. Every button in the menu draws the theme's focus look over
its own background while it holds the focus: blue (#3a6cc0), with a light line of 2 pixels along its foot. The panel
draws an opaque dark grey. The settings' screens get both with no work, as any screen added later will. The menu's check
holds every row of every screen it opens to the same look, by [the contrasts it measures](checks.md#what-the-checks-measured).

`main.gd` lays a black layer at 60 percent over the whole window. It sits after the drive's display and before the
menu in the game's one canvas layer, and it follows the menu's visibility, so it shows behind every screen. The line of
keys writes "D‑pad" with the non-breaking hyphen U+2011, so a wrapped line keeps the word whole. The texts' test
refuses a plain hyphen there.

A mode's title says it is in traffic when the bridge's `exercise_has_traffic` finds traffic in its first exercise's
file. The vehicle step asks the bridge's `vehicle_files` each time it opens. A vehicle row's id is the file's path:
choosing it makes that file the vehicle in use and starts the mode's first exercise.

The mode menu explains that the streets are made up and the rules are for practice. The note appears when the
selected profile's opening comment has both `Grade: C` and `Description: placeholder` on separate lines.
The game reads that comment when the menu opens and again when a [street drive](drive.md#the-display) starts.
Only the simulation reads the rule values. <!-- T-2276 -->

### Who holds the input

While the menu is open its rows hold the focus. Their neighbours are set so that only Up and Down move it, and it never
leaves the menu. The menu's `_unhandled_input` marks every key and gamepad button handled while it is open. It sees
each event before the main scene, which sits above it in the tree, so no key of the game acts behind it. The player's
controls send nothing to the car either. When the menu closes it gives up the focus, so Space and the D-pad drive
again.

The engine's own `ui_up`, `ui_down` and `ui_accept` move and choose. The engine binds the D-pad to the first two, but
no gamepad button to `ui_accept`, so the game adds A to it. A therefore also chooses a fault in the fault list when the
list holds the focus, as Enter does. On a settings page `ui_left` and `ui_right`, the arrows and the D-pad, step the
value of the row that holds the focus. The row's button takes them before the engine would move the focus, through its
`gui_input`, and gives them to main as the menu's `stepped`.

A row of the controls page that listens [takes the next input](controls.md#listening-for-an-input) before anything else
sees it. While the fault list is open, main acts on the commands that serve it before the list sees them, since the
window would keep Tab from the game, to move the focus.

### The pause

The pause menu and the fault list are never open together, and while the pause menu is open it alone takes the input.
Escape in a drive closes an open fault list first. The pause menu pauses the server, and a `Finished` event that comes
meanwhile is kept until Resume shows it. Main keeps that the drive is paused in `_paused`, from the pause menu until
Resume, Restart or Main menu, so the settings opened from the pause menu keep it paused too.

Restart sends the reset before the resume: over a replay the server declines it with its message, as it declines
Backspace. Main menu starts the first mode's first exercise afresh with the default vehicle, which is the state at
start-up.

### The font

The game's font has no glyph for the non-breaking hyphen in "D‑pad", so the text server draws it from a system font.
That was Helvetica on the Mac checked, on 2026-12-07. A system with no font that has it would show a box, and the
menu's check fails on a missing glyph. The menu's look reaches its buttons, check boxes included, since the engine
counts those as buttons. A row of another kind, a slider for one, keeps the engine's focus line until the menu's theme
names its type too.

### Contract — game/ui_layout

The root control owns the 2D transform and placement of the driving display and menus.
Main supplies the controls, their text and visibility, and the selected map mark's projected rectangle.
The settings engine calls `set_ui_scale` and reads the choice and effective scale.
The menu sizes its own rows. The fault panel measures its contents inside the rectangle it gets.

The root uses Godot's window, viewport, transforms, control rectangles and font and theme metrics.
It knows no bridge, route, judgement, replay, vehicle, file, binding or text key.
Changes to dimensions, display, preference or content share a placement pass. A tick with the same reserved
number length needs none. Placement visits the controls and their text, independent of traffic or world size.

A replacement must keep the [size rule](settings.md#supported-windows), clearance, anchors, input positions,
focus and selection. It has no authority to advance a drive or query a route.
The [screen check](screen-checks.md), menu, settings, controls, drive help and route checks exercise those promises.
Review checks the dependency direction. <!-- T-2327 -->
