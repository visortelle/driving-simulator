# The player's controls (T-2231), without a screen, through the real bridge and server, with real key, gamepad-button
# and stick events through Godot's input routing, each taken at once. The check hands the game a store and a replay file
# of its own, in the run's folder, and counts the gamepad's inputs over the engine's own range. The keys it gives to the
# controls are function keys, which none of them has, so that a control added on a letter changes nothing here. Checked,
# in this order:
# - A: the engine as the controls rely on it, before any main exists: an action's strength over its events, devices and
#   directions, its release, the keys' names, the gamepad's range, who hears a press, and what the focused fault list
#   takes and lets through;
# - B: the Controls page against the input map: a row for every action of the game's and of the menu's and for no other,
#   under six headings, with the inputs the map holds, which are those of before the page for every control the game
#   had then, and the reason where one cannot change; an action with no row is found; every gamepad input the engine
#   names has its name and its text; no two controls clash; the rows fit;
# - C: a key or a button given to a control is kept, shown and used in a drive; one another control holds is refused,
#   naming it; Escape, the gamepad's Back and a click leave the row; every button of the gamepad; no control stays held;
#   the inputs with the longest names stay clear of the titles;
# - D: a stick or a trigger given to a control, a pair's two halves turned together, and their clashes; the keys and the
#   stick together, and two gamepads;
# - E: Defaults;
# - F: a drive recorded with the default controls; every control then changed on the page; and the drive replayed with
#   the new keys, to the same faults and the same state, number for number; the lines that name a key;
# - G: the game started again in a new process (this scene with --restart) has F's controls; the entry of a control the
#   game no longer has is ignored, named, and kept;
# - H: the open fault list: each of its commands acts once, Tab among them; its moves stay its own, and the page refuses
#   to give a command one of their inputs;
# - I: where the driver looks for each place of the right stick, with the look keys, and with its directions changed;
# - J: what a hand edit of the settings file may hold;
# - L: a seeded walk of changes on the page, checking the drive and replay hints and help against the map, by the rule of
#   docs/driving-simulator/sim-game/controls.md; it prints its seed, and `-- --seed=N` walks the same one again;
# - K: a control added to a copy of the declaration, with its text, gets its row with no change to the page, which
#   shows in a second language as soon as that is chosen;
# - N: a file saved before the start keys were added keeps its earlier choices through rebinds and a restart.
# - M: the player's own settings and replay files are as they were before the run.
# Every file it writes goes under files/ (and G's under home/) in the folder given with --run-dir, and it refuses a
# folder another run has used. Prints "CONTROLS OK ..." and exits 0, or "CONTROLS FAIL ..." and exits 1 (also when a
# step stalls). Run from the driving-simulator folder:
#   mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/controls.XXXXXX")" && ./run.sh --headless --log-file "$run/controls.log" res://tests/controls.tscn --quit-after 12000 -- --run-dir="$run"
extends Node

const LocalHome := preload("res://local_home.gd")
## Physics frames (60 a second) a step may wait for its state before the check fails with the step's name.
const STEP_LIMIT := 900
const DECLARATION := "res://../data/settings/controls.csv"
const TEXTS := "res://../data/text/texts.csv"
## The Controls page's screen, and what a control's row there is called before its action's name.
const PAGE := "settings.controls"
const ROW := "action:"
## The least gap between a row's title and its value, and the one after the value, in pixels.
const GAP := 12.0
const EDGE := 12.0
## How many changes L draws.
const WALK := 300
## The check's parts, A to N: each reports once it has passed.
const PARTS := 14
## The engine's actions with which a focused ItemList moves its selection or chooses a row, and with which the viewport
## moves the focus away from it.
const LIST_MOVES: Array[String] = ["ui_up", "ui_down", "ui_left", "ui_right", "ui_page_up", "ui_page_down", "ui_home",
		"ui_end", "ui_accept", "ui_select"]
## Keys of the game's controls and others, by the engine's names; and how many function keys it names, from F1.
const KEY_NAMES: Array[String] = ["W", "Up", "S", "Down", "A", "Left", "D", "Right", "Space", "R", "F", "Q", "E", "H",
		"L", "I", "G", "Z", "X", "C", "V", "B", "O", "Backspace", "Tab", "K", "P", "T", "0", "1", "2", "3", "4", "5",
		"6", "7", "8", "9", "Escape", "J", "N", "U", "Enter", "PageDown", "Home", "M", "Y", "Comma", "Period",
		"Slash", "Semicolon", "Minus", "Equal", "BracketLeft", "BracketRight", "Kp 1", "Kp 2", "Kp 3"]
const FUNCTION_KEYS := 35
## The controls as the game had them before the page (game/main.gd before T-2231): each one's keys, and its gamepad
## button (a number), its stick or trigger and which way (an axis and a sign), or nothing (-1).
const BEFORE := {
	"accelerate": [[KEY_W, KEY_UP], [JOY_AXIS_TRIGGER_RIGHT, 1.0]],
	"brake": [[KEY_S, KEY_DOWN], [JOY_AXIS_TRIGGER_LEFT, 1.0]],
	"steer_left": [[KEY_A, KEY_LEFT], [JOY_AXIS_LEFT_X, -1.0]],
	"steer_right": [[KEY_D, KEY_RIGHT], [JOY_AXIS_LEFT_X, 1.0]],
	"handbrake": [[KEY_SPACE], JOY_BUTTON_A],
	"selector_up": [[KEY_R], JOY_BUTTON_DPAD_UP],
	"selector_down": [[KEY_F], JOY_BUTTON_DPAD_DOWN],
	"indicate_left": [[KEY_Q], JOY_BUTTON_LEFT_SHOULDER],
	"indicate_right": [[KEY_E], JOY_BUTTON_RIGHT_SHOULDER],
	"hazard": [[KEY_H], JOY_BUTTON_DPAD_LEFT],
	"lights": [[KEY_L], JOY_BUTTON_X],
	"wipers": [[KEY_I], JOY_BUTTON_DPAD_RIGHT],
	"horn": [[KEY_G], JOY_BUTTON_B],
	"look_left_shoulder": [[KEY_Z], -1],
	"look_left_mirror": [[KEY_X], -1],
	"look_centre_mirror": [[KEY_C], -1],
	"look_right_mirror": [[KEY_V], -1],
	"look_right_shoulder": [[KEY_B], -1],
	"look_stick_left": [[], [JOY_AXIS_RIGHT_X, -1.0]],
	"look_stick_right": [[], [JOY_AXIS_RIGHT_X, 1.0]],
	"look_stick_up": [[], [JOY_AXIS_RIGHT_Y, -1.0]],
	"look_stick_back": [[], [JOY_AXIS_RIGHT_Y, 1.0]],
	"change_view": [[KEY_O], JOY_BUTTON_Y],
	"reset": [[KEY_BACKSPACE], -1],
	"fault_list": [[KEY_TAB], JOY_BUTTON_START],
	"save_replay": [[KEY_K], -1],
	"play_replay": [[KEY_P], -1],
	"take_over": [[KEY_T], -1],
	"exercise_number": [[KEY_0, KEY_1, KEY_2, KEY_3, KEY_4, KEY_5, KEY_6, KEY_7, KEY_8, KEY_9], -1],
	"back": [[KEY_ESCAPE], JOY_BUTTON_BACK],
}
## F's new stick directions, then buttons, one for each control with a gamepad input by default and for others, in an
## order in which each is free when its turn comes; each stick direction gives the pair of its control, where it has
## one, the other.
const NEW_STICKS := [["look_stick_left", JOY_AXIS_LEFT_Y, -0.8], ["look_stick_up", JOY_AXIS_RIGHT_X, -0.8],
		["steer_left", JOY_AXIS_RIGHT_Y, -0.8], ["accelerate", JOY_AXIS_LEFT_X, 0.8], ["brake", JOY_AXIS_LEFT_X, -0.8]]
const NEW_BUTTONS := {"fault_list": JOY_BUTTON_MISC2, "reset": JOY_BUTTON_MISC3, "save_replay": JOY_BUTTON_MISC4,
		"play_replay": JOY_BUTTON_MISC5, "take_over": JOY_BUTTON_MISC6, "handbrake": JOY_BUTTON_GUIDE,
		"indicate_left": JOY_BUTTON_MISC1, "indicate_right": JOY_BUTTON_PADDLE1,
		"starter": JOY_BUTTON_RIGHT_SHOULDER, "selector_up": JOY_BUTTON_LEFT_STICK,
		"ignition": JOY_BUTTON_DPAD_UP, "selector_down": JOY_BUTTON_RIGHT_STICK, "hazard": JOY_BUTTON_PADDLE2,
		"lights": JOY_BUTTON_PADDLE3, "wipers": JOY_BUTTON_PADDLE4, "horn": JOY_BUTTON_TOUCHPAD,
		"change_view": JOY_BUTTON_START,
		"look_left_shoulder": JOY_BUTTON_A, "look_left_mirror": JOY_BUTTON_B, "look_centre_mirror": JOY_BUTTON_X,
		"look_right_mirror": JOY_BUTTON_Y, "look_right_shoulder": JOY_BUTTON_LEFT_SHOULDER}
## An action the game has no more, as a settings file may hold it.
const RETIRED := {"retired_action": {"keys": ["N"]}}

var _run := ""
var _files := ""
var _seed := -1
var _report: Array[String] = []
var _done := false
var _started_usec := 0
var _main: Node
var _menu: Node
## The store the check hands the game, on files/settings.json, and the game's controls (game/controls.gd).
var _store: RefCounted
var _controls: RefCounted
## The declaration's rows, as the check reads them itself.
var _declared: Array[Dictionary] = []
## The inputs the check holds now, and those it used, by _place: each ends with _release.
var _held := {}
var _used := {}
## The map's actions before any main: the engine's own. The whole map as the first main made it, and as F left it.
var _engine_actions: Array[StringName] = []
var _map_start := {}
var _map_changed := {}
## The presses the game's parent, this node, heard after the game, and the rows the fault list gave as chosen (H).
var _past: Array[String] = []
var _chosen: Array[int] = []
## The player's own files before the run (M).
var _player_files := {}
## Measured for the last line: a bind that changes nothing, one that changes every control, and a change on the page,
## all in microseconds; the settings file with every control changed, in bytes; and the simulation's build.
var _measured := {}


## A node that hears presses as the game's own nodes do, and notes each one it acts on in `heard`, after its name. With
## `early` it acts in its _input and marks the press handled, as main does with the open fault list's commands; with
## `handles` it marks handled what it hears in its _unhandled_input, as the menu does. With an `action` it acts on that
## action's presses alone.
class Hearer:
	extends Node
	var heard: Array[Array] = []
	var action := &""
	var early := false
	var handles := false

	func _input(event: InputEvent) -> void:
		if early and _acts_on(event):
			_unhandled_input(event)
			get_viewport().set_input_as_handled()

	func _unhandled_input(event: InputEvent) -> void:
		if _acts_on(event):
			heard.append([String(name), event])
			if handles:
				get_viewport().set_input_as_handled()

	func _acts_on(event: InputEvent) -> bool:
		return event.is_pressed() if action == &"" else event.is_action_pressed(action)


func _ready() -> void:
	if not LocalHome.inside():
		_finish(false, LocalHome.outside())
		return
	var restart := false
	var user_dir := ""
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--run-dir="):
			_run = arg.trim_prefix("--run-dir=")
		elif arg.begins_with("--seed="):
			_seed = arg.trim_prefix("--seed=").to_int()
		elif arg == "--restart":
			restart = true
		elif arg.begins_with("--user-dir="):
			user_dir = arg.trim_prefix("--user-dir=")
	if restart:
		await _restart_child(user_dir)
		return
	if _run == "" or not DirAccess.dir_exists_absolute(_run):
		_finish(false, "the run's own folder is needed: -- --run-dir=<an existing folder>")
		return
	# Made here, so that a folder another run has used is refused.
	_files = _run.path_join("files")
	if DirAccess.make_dir_absolute(_files) != OK:
		_finish(false, "%s could not be made: another run has used this folder; give a new one" % _files)
		return
	if _seed < 0:
		_seed = int(Time.get_unix_time_from_system()) % 1000000
	print("CONTROLS seed=%d" % _seed)
	_started_usec = Time.get_ticks_usec()
	_player_files = _player_state()
	await get_tree().process_frame
	await _part_a()
	if _done:
		return
	if not ResourceLoader.exists("res://controls.gd"):
		_finish(false, "B: the controls (game/controls.gd) are needed")
		return
	_declared = _declaration(DECLARATION)
	_store = load("res://settings.gd").new(_files.path_join("settings.json"))
	_main = load("res://main.tscn").instantiate()
	_main.settings = _store
	_main.replay_file = _files.path_join("replays/f.replay")
	add_child(_main)
	if _main.get_script() == null:
		_finish(false, "game/main.gd did not load: its error is above")
		return
	if _main.sim == null:
		_finish(false, "the simulation did not start: " + _main.failure)
		return
	_menu = _main._menu
	_controls = _main.controls
	await _part_b()
	if not _done:
		await _part_c()
	if not _done:
		await _part_d()
	if not _done:
		await _part_e()
	if not _done:
		await _part_f()
	if not _done:
		await _part_g()
	if not _done:
		await _part_h()
	if not _done:
		await _part_i()
	if not _done:
		await _part_j()
	if not _done:
		await _part_l()
	if not _done:
		await _part_k()
	if not _done:
		await _part_n()
	if not _done:
		_part_m()
	# A part that an error in a script cut short neither failed nor reported.
	if not _done and _expect("%d of the %d parts passed: an error in a script is above" % [_report.size(), PARTS],
			_report.size() == PARTS):
		_finish(true, "; ".join(PackedStringArray(_report)) + "; measured: %s; %d frames, %.1f s" % [_measured,
				Engine.get_process_frames(), (Time.get_ticks_usec() - _started_usec) / 1000000.0])


## The presses that come past the game: main is this node's child, so the engine gives it each press first (A).
func _unhandled_input(event: InputEvent) -> void:
	if event.is_pressed() and not event.is_echo():
		_past.append(_named(event))


## A: the engine as the controls rely on it. Every step is tried, so that one run names all that an engine update
## changed.
func _part_a() -> void:
	_engine_actions = InputMap.get_actions()
	var wrong: Array[String] = []
	_engine_strength(wrong)
	_engine_devices(wrong)
	_engine_names(wrong)
	_engine_pad(wrong)
	await _engine_hearing(wrong)
	await _engine_list(wrong)
	print("CONTROLS A Godot %s, %d actions before any main" % [Engine.get_version_info()["string"],
			_engine_actions.size()])
	for each in wrong:
		print("CONTROLS A RED ", each)
	if not _expect("A: the engine is not as the controls rely on it (%d steps)" % wrong.size(), wrong.is_empty()):
		return
	_report.append("A: the engine as relied on")


## A: an action's strength is the largest over its events in whatever order they come and go; an axis's is rescaled past
## the dead zone and its raw strength is not; the other direction ends it; a release ends an action whose events
## changed.
func _engine_strength(wrong: Array[String]) -> void:
	var key := _key(KEY_J)
	var bound: Array[InputEvent] = [_map_key(KEY_J), _map_stick(JOY_AXIS_LEFT_X, 1.0)]
	InputMap.add_action("probe_plus", 0.12)
	for event in bound:
		InputMap.action_add_event("probe_plus", event)
	InputMap.add_action("probe_minus", 0.12)
	InputMap.action_add_event("probe_minus", _map_stick(JOY_AXIS_LEFT_X, -1.0))
	var reads := func(what: String, action: String, strength: float, raw: float) -> void:
		var got := [Input.get_action_strength(action), Input.get_action_raw_strength(action)]
		if absf(got[0] - strength) > 1e-6 or absf(got[1] - raw) > 1e-6:
			wrong.append("%s: %s at %s and raw %s, not %s and %s" % [what, action, got[0], got[1], strength, raw])
	_press(key)
	reads.call("the key pressed", "probe_plus", 1.0, 1.0)
	_release(key)
	reads.call("the key released", "probe_plus", 0.0, 0.0)
	_press(_stick(JOY_AXIS_LEFT_X, 0.56))
	reads.call("the axis at 0.56", "probe_plus", 0.5, 0.56)
	_press(key)
	reads.call("the key and the axis", "probe_plus", 1.0, 1.0)
	_release(key)
	reads.call("the key released first", "probe_plus", 0.5, 0.56)
	_press(key)
	_release(_stick(JOY_AXIS_LEFT_X, 0.0))
	reads.call("the axis released first", "probe_plus", 1.0, 1.0)
	_release(key)
	reads.call("both released", "probe_plus", 0.0, 0.0)
	_press(_stick(JOY_AXIS_LEFT_X, 0.05))
	reads.call("the axis at 0.05, in the dead zone", "probe_plus", 0.0, 0.05)
	_press(_stick(JOY_AXIS_LEFT_X, -0.7))
	reads.call("the axis at -0.7", "probe_minus", (0.7 - 0.12) / 0.88, 0.7)
	reads.call("the axis at -0.7", "probe_plus", 0.0, 0.0)
	_press(_stick(JOY_AXIS_LEFT_X, 0.7))
	reads.call("the axis at 0.7 straight after -0.7", "probe_minus", 0.0, 0.0)
	_release(_stick(JOY_AXIS_LEFT_X, 0.0))
	reads.call("the axis at rest", "probe_plus", 0.0, 0.0)
	_press(key)
	InputMap.action_erase_events("probe_plus")
	for event in bound:
		InputMap.action_add_event("probe_plus", event)
	Input.action_release("probe_plus")
	reads.call("the events erased and added, then released, the key held", "probe_plus", 0.0, 0.0)
	if Input.is_action_pressed("probe_plus"):
		wrong.append("probe_plus is pressed after its release")
	_release(key)
	reads.call("then the key released", "probe_plus", 0.0, 0.0)
	# The action's key taken away while it is held: its release reaches the action no more.
	_press(key)
	InputMap.action_erase_events("probe_plus")
	InputMap.action_add_event("probe_plus", _map_key(KEY_N))
	Input.action_release("probe_plus")
	_release(key)
	reads.call("the key taken away while held, then released", "probe_plus", 0.0, 0.0)
	InputMap.erase_action("probe_plus")
	InputMap.erase_action("probe_minus")


## A: an event of device -1 in the map answers to every device, and the action takes the strongest of them.
func _engine_devices(wrong: Array[String]) -> void:
	InputMap.add_action("probe_devices", 0.12)
	InputMap.action_add_event("probe_devices", _map_stick(JOY_AXIS_LEFT_X, 1.0))
	InputMap.action_add_event("probe_devices", _map_pad(JOY_BUTTON_PADDLE1))
	for device: int in [0, 3]:
		for event: InputEvent in [_stick(JOY_AXIS_LEFT_X, 0.56, device), _pad(JOY_BUTTON_PADDLE1, device)]:
			if not InputMap.event_is_action(event, "probe_devices"):
				wrong.append("%s of device %d is not the action's" % [event.get_class(), device])
	var reads := func(what: String, strength: float) -> void:
		var got := Input.get_action_strength("probe_devices")
		if absf(got - strength) > 1e-3:
			wrong.append("%s: the strength is %s, not %s" % [what, got, strength])
	_press(_stick(JOY_AXIS_LEFT_X, 0.56, 0))
	_press(_stick(JOY_AXIS_LEFT_X, 0.8, 1))
	reads.call("device 0 at 0.56 and device 1 at 0.8", 0.773)
	_release(_stick(JOY_AXIS_LEFT_X, 0.0, 1))
	reads.call("device 1 back at rest", 0.5)
	_release(_stick(JOY_AXIS_LEFT_X, 0.0, 0))
	reads.call("both at rest", 0.0)
	InputMap.erase_action("probe_devices")


## A: the keys' names, from a name to its key and back. The engine's one code for every key it cannot identify is only
## printed: it has a name too, so the controls refuse it by its code (game/controls.gd).
func _engine_names(wrong: Array[String]) -> void:
	for each: String in KEY_NAMES + Array(range(1, FUNCTION_KEYS + 1)).map(func(i: int) -> String: return "F%d" % i):
		var back := OS.get_keycode_string(OS.find_keycode_from_string(each))
		if back != each:
			wrong.append("the key name \"%s\" reads back as \"%s\"" % [each, back])
	var unknown := OS.get_keycode_string(KEY_UNKNOWN)
	print("CONTROLS A the key the engine cannot identify, %d, is named \"%s\", which reads back as %d" % [KEY_UNKNOWN,
			unknown, OS.find_keycode_from_string(unknown)])


## A: the gamepad's range, from the engine: an engine that names one more button or axis fails here first. Each button,
## in the map for every device, is pressed by its own number and by no other.
func _engine_pad(wrong: Array[String]) -> void:
	var range_named := [JOY_BUTTON_SDL_MAX, JOY_AXIS_SDL_MAX]
	if range_named != [26, 6]:
		wrong.append("the engine names %d buttons and %d axes of a gamepad, not 26 and 6" % range_named)
	for button in JOY_BUTTON_SDL_MAX:
		InputMap.add_action("probe_%d" % button)
		InputMap.action_add_event("probe_%d" % button, _map_pad(button))
	for button in JOY_BUTTON_SDL_MAX:
		_press(_pad(button))
		for other in JOY_BUTTON_SDL_MAX:
			if Input.is_action_pressed("probe_%d" % other) != (other == button):
				wrong.append("the button %d pressed: the action of %d is pressed %s" % [button, other, other != button])
		_release(_pad(button))
		if Input.is_action_pressed("probe_%d" % button):
			wrong.append("the button %d released: its action stays pressed" % button)
	for button in JOY_BUTTON_SDL_MAX:
		InputMap.erase_action("probe_%d" % button)


## A: who hears a press. A node hears it before its parent does, and the parent hears none that the node marks handled;
## a node that acts on it in its _input and marks it handled acts once, and its parent hears nothing. The open fault
## list's commands rely on it (game/main.gd), and part H counts by it.
func _engine_hearing(wrong: Array[String]) -> void:
	InputMap.add_action("probe_command")
	InputMap.action_add_event("probe_command", _map_key(KEY_J))
	var parent := Hearer.new()
	var node := Hearer.new()
	parent.name = "parent"
	node.name = "node"
	node.action = &"probe_command"
	node.heard = parent.heard
	parent.add_child(node)
	add_child(parent)
	await _frames(1)
	for case: Array in [["in its _input", true, false, ["node"]],
			["in its _unhandled_input", false, false, ["node", "parent"]],
			["in its _unhandled_input, marking it handled", false, true, ["node"]]]:
		parent.heard.clear()
		node.early = case[1]
		node.handles = case[2]
		await _tap(_key(KEY_J))
		var heard := parent.heard.map(func(each: Array) -> String: return each[0])
		if heard != case[3]:
			wrong.append("a press that a node acts on %s is heard by %s, not by %s" % [case[0], heard, case[3]])
	parent.queue_free()
	InputMap.erase_action("probe_command")
	await _frames(2)


## A: the fault list with three rows, focused as it opens, its middle row selected so that a move either way shows. Its
## commands, taken in a node's _input as main takes them, never come to it; and of every input the engine names it takes
## only those of its own moves (LIST_MOVES), and Tab, which its window takes to move the focus.
func _engine_list(wrong: Array[String]) -> void:
	var list: PanelContainer = load("res://fault_list.gd").new()
	var beside := Hearer.new()
	add_child(list)
	add_child(beside)
	for row: String in ["first", "second", "third"]:
		list._items.add_item(row)
		list._whys.append(row)
	list.visible = true
	var seen := {"chosen": 0, "list": 0}
	list.chosen.connect(func(_index: int) -> void: seen["chosen"] += 1)
	list._items.gui_input.connect(func(event: InputEvent) -> void: seen["list"] += int(event.is_pressed()))
	# What came of one press of `event` and its release: whether the selection moved, how often the list emitted
	# `chosen`, how many presses it was given, and how often the node beside it acted.
	var gives := func(event: InputEvent) -> Dictionary:
		list._items.select(1)
		list._on_selected(1)
		list._items.grab_focus()
		beside.heard.clear()
		seen["chosen"] = 0
		seen["list"] = 0
		_press(event)
		_release(event)
		return {"moved": list._items.get_selected_items() != PackedInt32Array([1]), "chosen": seen["chosen"],
				"list": seen["list"], "acted": beside.heard.size()}
	gives.call(_key(KEY_F13))
	await _frames(3)
	var commands: Array[InputEvent] = [_key(KEY_TAB), _key(KEY_BACKSPACE), _key(KEY_K), _key(KEY_P), _key(KEY_T),
			_key(KEY_ESCAPE), _pad(JOY_BUTTON_START), _pad(JOY_BUTTON_BACK)]
	var through: Array[String] = []
	for event in commands:
		beside.early = true
		var came: Dictionary = gives.call(event)
		await _frames(1)
		if came != {"moved": false, "chosen": 0, "list": 0, "acted": 1}:
			wrong.append("the list's command %s, taken in a node's _input: %s" % [_named(event), came])
		beside.early = false
		came = gives.call(event)
		await _frames(1)
		if came["acted"] == 1 and not came["moved"] and came["chosen"] == 0:
			through.append(_named(event))
	print("CONTROLS A left to the focused fault list, these of its commands reach the game: ", ", ".join(through))
	var moves := {}
	for action in LIST_MOVES:
		for mapped: InputEvent in InputMap.action_get_events(action):
			moves[_named(mapped)] = action
	var inputs: Array[InputEvent] = []
	for code in _engine_keys():
		for shift: bool in [false, true]:
			var key := _key(code)
			key.shift_pressed = shift
			inputs.append(key)
	var keys := inputs.size()
	for button in JOY_BUTTON_SDL_MAX:
		inputs.append(_pad(button))
	for axis in JOY_AXIS_SDL_MAX:
		for value: float in [1.0, -1.0]:
			inputs.append(_stick(axis, value))
	var taken: Array[String] = []
	for event in inputs:
		var came: Dictionary = gives.call(event)
		await _frames(1)
		if not came["moved"] and came["chosen"] == 0 and came["acted"] > 0:
			continue
		var what := _named(event)
		taken.append(what)
		if not moves.has(what) and what != "Tab":
			wrong.append("the focused fault list takes %s, which none of its moves holds: %s" % [what, came])
	for what: String in ["Down", "Enter"]:
		if not taken.has(what):
			wrong.append("the focused fault list does not take %s" % what)
	print("CONTROLS A of %d keys, with and without Shift, and %d gamepad inputs, the focused fault list takes: %s" % [
			keys, inputs.size() - keys, ", ".join(taken)])
	list.queue_free()
	beside.queue_free()
	await _frames(2)


## The keys the engine names: each whose name reads back as its code. For a code it does not know the engine writes an
## error to its log, which is kept out of the check's.
func _engine_keys() -> Array[int]:
	var keys: Array[int] = []
	Engine.print_error_messages = false
	for code: int in range(32, 256) + range(KEY_SPECIAL + 1, KEY_SPECIAL + 0x200):
		var text := OS.get_keycode_string(code)
		if text != "" and OS.find_keycode_from_string(text) == code:
			keys.append(code)
	Engine.print_error_messages = true
	return keys


## B: the page against the input map, opened from the main menu with real keys.
func _part_b() -> void:
	if not await _until("B: the drive behind the main menu runs", func() -> bool: return _tick() > 10) \
			or not await _to_page("B"):
		return
	_map_start = _map()
	if not _page_shows("B"):
		return
	for pair: Array in [["accelerate", "W, Up · Right\u00a0trigger"],
			["steer_left", "A, Left · Left\u00a0stick\u00a0left"],
			["selector_up", "R · D‑pad\u00a0up"], ["lights", "L · X"], ["look_left_shoulder", "Z · none"],
			["look_stick_back", "none · Right\u00a0stick\u00a0down"], ["back", "Escape · Back"]]:
		var shown: String = _menu.row_value(ROW + pair[0])
		if not _expect("B: the row %s shows \"%s\", not \"%s\"" % [pair[0], shown, pair[1]], shown == pair[1]):
			return
	# The controls of before the page, each with its inputs of before the page.
	var now := _inputs()
	for action: String in BEFORE:
		if not _expect("B: %s holds %s, and before the page %s" % [action, now.get(action), _before(action)],
				now.get(action) == _before(action)):
			return
	if not _expect("B: the start controls have their own defaults",
			_names("ignition") == ["Y", "right_stick"] and _names("starter") == ["U", "left_stick"]):
		return
	# An action with no row is found.
	if not _expect("B: the map and the page differ: %s" % [_unmatched()], _unmatched().is_empty()):
		return
	InputMap.add_action("probe_action")
	var found := _unmatched()
	InputMap.erase_action("probe_action")
	if not _expect("B: an action with no row is found (%s), and no more once it is gone (%s)" % [found, _unmatched()],
			found == ["probe_action has no row"] and _unmatched().is_empty()):
		return
	# The rows read the map itself, not the declaration or the file.
	InputMap.action_add_event("horn", _map_key(KEY_M))
	var reopened: bool = await _reopen("B")
	var with_m: String = _menu.row_value(ROW + "horn")
	InputMap.action_erase_event("horn", _map_key(KEY_M))
	if not reopened or not await _reopen("B", "back"):
		return
	if not _expect("B: the horn shows \"%s\" with M added to the map, and \"%s\" without" % [with_m,
			_menu.row_value(ROW + "horn")], with_m == "G, M · B" and _menu.row_value(ROW + "horn") == "G · B"):
		return
	# What the open fault list takes.
	if not _expect("B: the list's inputs %s are read once, for good, and are the map's %s" % [_controls.reserved,
			_controls.reserved_from_map()], _controls.reserved.is_read_only() and not _controls.reserved.is_empty()
			and _controls.reserved == _controls.reserved_from_map()):
		return
	if not _expect("B: the list's moves are %s, the check's %s" % [_controls.LIST_MOVES, LIST_MOVES],
			_controls.LIST_MOVES == LIST_MOVES):
		return
	for move in LIST_MOVES:
		var key := "control.list." + move
		if not _expect("B: no text for %s" % key, _main.texts.text(key) != key):
			return
	if not _expect("B: two of the defaults clash: %s" % [_conflicts()], _conflicts().is_empty()):
		return
	if not _pads_named() or not await _page_fits("B"):
		return
	if await _ends("B"):
		_report.append("B: the page's %d rows are the controls declared and the map's, each action has its row, and an action with none is found; the defaults are those of before the page and none clash; %d gamepad inputs named; every row and the panel fit" % [
				_declared.size(), JOY_BUTTON_SDL_MAX + 2 * JOY_AXIS_SDL_MAX])


## B: every button and every way of an axis in the engine's range has a name of its own, which makes that input again,
## and its text; the numbers past the range have none.
func _pads_named() -> bool:
	var inputs: Array[InputEvent] = []
	for button in JOY_BUTTON_SDL_MAX:
		inputs.append(_map_pad(button))
	for axis in JOY_AXIS_SDL_MAX:
		inputs.append(_map_stick(axis, 1.0))
		inputs.append(_map_stick(axis, -1.0))
	var names := {}
	for input in inputs:
		var name: String = _controls.input_name(input)
		names[name] = true
		var again: String = _exactly(_controls.input_event(name)) if name != "" else "nothing"
		if not _expect("B: %s is named \"%s\", which makes %s; its text is \"%s\"" % [_exactly(input), name, again,
				_text_of(input)], again == _exactly(input) and not _text_of(input).begins_with("control.")):
			return false
	var past: Array[String] = [_controls.input_name(_map_pad(JOY_BUTTON_SDL_MAX)),
			_controls.input_name(_map_stick(JOY_AXIS_SDL_MAX, 1.0))]
	return _expect("B: %d gamepad inputs have %d names; past the range, %s" % [inputs.size(), names.size(), past],
			inputs.size() == 38 and names.size() == 38 and past == ["", ""])


## The page as drawn: every row's value ends EDGE before the row does, clear of its title, inside its row, and with no
## input's name broken over two lines; the row with the focus is in view whole; and the panel stands in the game's
## window (game/project.godot) where it would stand: without a screen the window is 64 by 64, the menu centred on it.
func _page_fits(step: String) -> bool:
	await _frames(3)
	var tightest := 10000.0
	for id: String in _menu.row_ids():
		if not _menu._values.has(id):
			continue
		var button: Button = _menu._buttons[id]
		var words := _words_drawn(_menu._values[id])
		var value: Rect2 = words.reduce(func(all: Rect2, word: Rect2) -> Rect2: return all.merge(word))
		var line: float = _menu._values[id].get_line_height()
		var title := button.get_theme_font("font").get_string_size(button.text, HORIZONTAL_ALIGNMENT_LEFT, -1,
				button.get_theme_font_size("font_size")).x
		var row: Rect2 = button.get_global_rect()
		var gap := value.position.x - row.position.x - button.get_theme_stylebox("normal").get_margin(SIDE_LEFT) - title
		tightest = minf(tightest, gap)
		if not _expect("%s: the row \"%s\" at %s ends its title %.0f px before \"%s\", drawn at %s in the words %s" % [
				step, button.text, row, gap, _menu.row_value(id), value, words], gap >= GAP and row.encloses(value)
				and absf(row.end.x - EDGE - value.end.x) < 2.0
				and words.all(func(word: Rect2) -> bool: return word.has_area() and word.size.y < 1.5 * line)):
			return false
	var row_box: Control = _menu._buttons[_menu.focused_id()].get_parent_control()
	if not await _until("%s: the row %s in view" % [step, _menu.focused_id()],
			func() -> bool: return _menu._scroll.get_global_rect().encloses(row_box.get_global_rect())):
		return false
	var size := Vector2(ProjectSettings.get_setting("display/window/size/viewport_width"),
			ProjectSettings.get_setting("display/window/size/viewport_height"))
	var window := Rect2(get_viewport().get_visible_rect().get_center() - size / 2, size)
	var panel: Rect2 = _menu.get_global_rect()
	_measured["the least gap between a title and its value (px)"] = roundi(minf(tightest,
			_measured.get("the least gap between a title and its value (px)", 10000)))
	return _expect("%s: the panel %s stands in the window %s" % [step, panel, window], window.encloses(panel))


## Where `label` draws each word of its text: what stands between two spaces that a line may break at. A word on a line
## cut off for want of room has no area.
func _words_drawn(label: Label) -> Array[Rect2]:
	var words: Array[Rect2] = []
	var start := 0
	for word in label.text.split(" "):
		var drawn := label.get_character_bounds(start)
		for at in range(start + 1, start + word.length()):
			drawn = drawn.merge(label.get_character_bounds(at))
		words.append(label.get_global_transform() * drawn)
		start += word.length() + 1
	return words


## C: keys and buttons.
func _part_c() -> void:
	if not _at_defaults("C") or not await _to_page("C") or not await _listen("C", "lights"):
		return
	# A key no control holds: kept, shown, and used in a drive in the old one's place.
	var since := Time.get_ticks_usec()
	_press(_key(KEY_F13))
	_measured["a change on the page (us)"] = Time.get_ticks_usec() - since
	_release(_key(KEY_F13))
	if not _took("C: Lights hears F13", "lights", _key(KEY_F13)) or not _expect("C: Lights shows \"%s\""
			% _menu.row_value(ROW + "lights"), _menu.row_value(ROW + "lights") == "F13 · X") \
			or not await _to_drive("C"):
		return
	var lights: String = _main.sim.lights()
	await _tap(_key(KEY_L))
	await _ticks(30)
	if not _expect("C: L switches no lights any more (%s, then %s)" % [lights, _main.sim.lights()],
			_main.sim.lights() == lights):
		return
	await _tap(_key(KEY_F13))
	if not await _until("C: F13 switches the lights", func() -> bool: return _main.sim.lights() != lights):
		return
	# One another control holds is refused, naming it; Escape, the gamepad's Back and a click leave a row as it was.
	if not await _to_page("C") or not await _refuses("C: Lights hears G", "lights", _key(KEY_G), "held",
			{"input": "G", "action": _title("horn")}):
		return
	var click := InputEventMouseButton.new()
	click.button_index = MOUSE_BUTTON_LEFT
	click.position = get_viewport().get_visible_rect().get_center()
	for way: InputEvent in [_key(KEY_ESCAPE), _pad(JOY_BUTTON_BACK), click]:
		var before := _kept()
		if not await _listen("C", "wipers"):
			return
		await _tap(way)
		if not _left("C: %s leaves Wipers" % _named(way), "wipers", before):
			return
	if not await _refuses("C: the horn hears Y", "horn", _pad(JOY_BUTTON_Y), "held",
			{"input": _text_of(_pad(JOY_BUTTON_Y)), "action": _title("change_view")}) or not await _every_button():
		return
	if not await _refuses("C: Wipers hears a button past the range", "wipers", _pad(JOY_BUTTON_SDL_MAX), "unknown"):
		return
	# A fixed control does not listen, and says why.
	var fixed := _kept()
	if not await _choose("C: the number keys", ROW + "exercise_number") or not _expect("C: the number keys: \"%s\""
			% _menu.note_text(), _menu.listening() == "" and _kept() == fixed
			and _menu.note_text() == _main.texts.text("control.fixed.number")):
		return
	# Enter, which the menu holds and no control, is free for the horn; its release chooses no row.
	if not await _takes("C: the horn hears Enter", "horn", _key(KEY_ENTER)):
		return
	# The release of an input the menu heard or refused does nothing, even after the row was left.
	if not await _listen("C", "horn"):
		return
	_press(_key(KEY_SPACE))
	if not _refused("C: the horn hears Space", "horn", "held", {"input": "Space", "action": _title("handbrake")}):
		return
	var left := _kept()
	_press(_key(KEY_ESCAPE))
	_release(_key(KEY_SPACE))
	_release(_key(KEY_ESCAPE))
	await _frames(2)
	if not _left("C: Space let go after Escape", "horn", left):
		return
	# Keys with no name.
	for code: int in [KEY_NONE, KEY_UNKNOWN]:
		if not await _listen("C", "horn"):
			return
		_main._controls_menu.heard(ROW + "horn", _key(code))
		if not _refused("C: the horn hears the key %d" % code, "horn", "unknown", {}):
			return
		await _tap(_key(KEY_ESCAPE))
		if not _left("C: Escape after the key %d" % code, "horn", left):
			return
	if not await _reset("C") or not await _nothing_stays_held() or not await _reset("C") \
			or not await _finding_f1_long_inputs_stay_clear_of_the_title():
		return
	if await _ends("C"):
		_report.append("C: Lights on F13, in the store, the file and a drive; keys and buttons of other controls refused by name; Escape, Back and a click leave a row; nothing stays held; the longest inputs stay clear of the titles")


## C: finding F1 of the external review's round 1: a control's inputs stay clear of its title and inside its row,
## however long: the finding's own, given by real presses; then, as a hand edit of the file may give them, the longest
## there are on every control at once, and on the one with the longest title every function key.
func _finding_f1_long_inputs_stay_clear_of_the_title() -> bool:
	var step := "C: finding F1"
	var row := "look_right_shoulder"
	if not await _takes(step, "ignition", _pad(JOY_BUTTON_MISC1)) \
			or not await _takes(step, row, _pad(JOY_BUTTON_RIGHT_STICK)):
		return false
	for code: int in [KEY_KP_MULTIPLY, KEY_MEDIAPREVIOUS]:
		if not await _takes(step, row, _key(code)) or not await _page_fits(step):
			return false
	var bindings := {}
	for each in _declared:
		if each["fixed"] == "":
			bindings[each["action"]] = {"keys": ["On-screen keyboard"],
					"pad": "trigger_right-" if each["kind"] == "axis" else "right_stick"}
	bindings[row]["keys"] = range(1, FUNCTION_KEYS + 1).map(func(i: int) -> String: return "F%d" % i)
	_store.set_value("controls", "bindings", bindings)
	if not await _reopen(step) or not _page_shows(step):
		return false
	_menu._buttons[ROW + row].grab_focus()
	return await _page_fits(step) and await _reset(step)


## C: every button of the engine's range, given to Wipers in turn by a real press: the ones other controls hold are
## refused, naming them; the others are taken, act, and are then refused to the horn; Back leaves the row.
func _every_button() -> bool:
	var counts := {"taken": 0, "refused": 0, "its own": 0, "leaves": 0}
	for button in JOY_BUTTON_SDL_MAX:
		var event := _pad(button)
		var step := "C: Wipers hears %s" % _named(event)
		var holder := _holder(_named(event), ["wipers"])
		if button == JOY_BUTTON_BACK:
			counts["leaves"] += 1
			continue
		if holder != "":
			counts["refused"] += 1
			if not await _refuses(step, "wipers", event, "held", {"input": _text_of(event), "action": _title(holder)}):
				return false
			continue
		if not await _takes(step, "wipers", event):
			return false
		_press(event)
		var pressed := Input.is_action_pressed("wipers")
		_release(event)
		if not _expect(step + ": then a press of it is a press of Wipers", pressed):
			return false
		if button == JOY_BUTTON_DPAD_RIGHT:
			counts["its own"] += 1
			if not _expect(step + ": its default leaves no entry", not _file_bindings().has("wipers")
					and not _store.value("controls", "bindings").has("wipers")):
				return false
			continue
		counts["taken"] += 1
		if not await _refuses(step + ", then the horn", "horn", event, "held",
				{"input": _text_of(event), "action": _title("wipers")}):
			return false
	return _expect("C: the gamepad's %d buttons given to Wipers: %s" % [JOY_BUTTON_SDL_MAX, counts], counts["taken"] > 0
			and counts["refused"] > 0 and counts["its own"] == 1 and counts["leaves"] == 1)


## C: a control whose key is held while it changes ends with the key: Down, given to Brake and let go after, its repeats
## moving no focus; and both of Accelerate's keys, let go once it has another.
func _nothing_stays_held() -> bool:
	if not await _listen("C", "brake"):
		return false
	_press(_key(KEY_DOWN))
	var repeat := _key(KEY_DOWN)
	repeat.pressed = true
	repeat.echo = true
	_send(repeat)
	await _frames(2)
	if not _took("C: Brake hears Down, held", "brake", _key(KEY_DOWN)):
		return false
	_release(_key(KEY_DOWN))
	if not await _to_drive("C") or not await _rests("C: Down let go after the change", "brake", "brake"):
		return false
	if not await _reset("C") or not await _to_drive("C"):
		return false
	_press(_key(KEY_W))
	_press(_key(KEY_UP))
	if not await _to_page("C") or not await _takes("C", "accelerate", _key(KEY_F13)):
		return false
	_release(_key(KEY_W))
	_release(_key(KEY_UP))
	return await _to_drive("C") and await _rests("C: W and Up let go after the change", "accelerate", "throttle")


## Nothing holds the control `action`, nor the part `field` of main's reading that it gives, for 60 frames.
func _rests(step: String, action: String, field: String) -> bool:
	for i in 60:
		var strength := Input.get_action_strength(action)
		var read: float = _main._read_controls()[field]
		if not _expect("%s: %s at %s and the %s at %s" % [step, action, strength, field, read],
				strength == 0.0 and read == 0.0):
			return false
		await get_tree().process_frame
	return true


## D: sticks, triggers and pairs, each case from the defaults.
func _part_d() -> void:
	if not _at_defaults("D") or not await _to_page("D") or not await _listen("D", "accelerate"):
		return
	# A stick counts past half way; its way back moves no focus.
	_press(_stick(JOY_AXIS_LEFT_Y, -0.4))
	if not _expect("D: the stick less than half way is not heard", _menu.listening() == ROW + "accelerate"):
		return
	for value: float in [-0.8, -0.8, -0.4, 0.0]:
		_press(_stick(JOY_AXIS_LEFT_Y, value))
		await _frames(2)
		if not _took("D: Accelerate hears the left stick up, then at %s" % value, "accelerate",
				_stick(JOY_AXIS_LEFT_Y, -1.0)):
			return
	if not await _to_drive("D"):
		return
	for push: Array in [[JOY_AXIS_LEFT_Y, -0.56, 0.5], [JOY_AXIS_LEFT_Y, -0.05, 0.0],
			[JOY_AXIS_TRIGGER_RIGHT, 0.9, 0.0]]:
		_press(_stick(push[0], push[1]))
		if not _reads("D: axis %d at %s" % [push[0], push[1]], "throttle", push[2]):
			return
		_release(_stick(push[0], 0.0))
	# The pair's input clashes though the one heard does not; and the one heard is judged first.
	if not await _to_page("D"):
		return
	if not await _refuses("D: Steer left hears the left stick down", "steer_left", _stick(JOY_AXIS_LEFT_Y, 0.8),
			"held_pair", {"input": _text_of(_stick(JOY_AXIS_LEFT_Y, -1.0)), "pair": _title("steer_right"),
			"action": _title("accelerate")}):
		return
	if not await _refuses("D: Steer left hears the right stick right", "steer_left", _stick(JOY_AXIS_RIGHT_X, 0.8),
			"held", {"input": _text_of(_stick(JOY_AXIS_RIGHT_X, 1.0)), "action": _title("look_stick_right")}):
		return
	# A turn: one write changes both halves. The stick pushed askew, as a thumb does, and wavering on its way back moves
	# no focus.
	if not await _reset("D"):
		return
	var told := []
	var tells := func(page: String, key: String) -> void: told.append(page + "." + key)
	_store.changed.connect(tells)
	if not await _listen("D", "steer_left"):
		return
	_press(_stick(JOY_AXIS_LEFT_X, 0.8))
	_press(_stick(JOY_AXIS_LEFT_Y, -0.7))
	_release(_stick(JOY_AXIS_LEFT_X, 0.0))
	_press(_stick(JOY_AXIS_LEFT_Y, -0.4))
	_press(_stick(JOY_AXIS_LEFT_Y, -0.7))
	_release(_stick(JOY_AXIS_LEFT_Y, 0.0))
	await _frames(2)
	_store.changed.disconnect(tells)
	if not _took("D: Steer left hears the left stick right", "steer_left", _stick(JOY_AXIS_LEFT_X, 1.0)):
		return
	var turned := {"steer_left": {"pad": "left_x+"}, "steer_right": {"pad": "left_x-"}}
	var kept := [_store.value("controls", "bindings"), _file_bindings()]
	if not _expect("D: the turn, in one write (%s): the store and the file %s, Steer right shows \"%s\"" % [told, kept,
			_menu.row_value(ROW + "steer_right")], told == ["controls.bindings"] and kept == [turned, turned]
			and _menu.row_value(ROW + "steer_right") == _row_text("steer_right")):
		return
	if not await _to_drive("D"):
		return
	_press(_stick(JOY_AXIS_LEFT_X, 0.56))
	if not _reads("D: turned, the left stick right at 0.56", "steer", -0.5):
		return
	_release(_stick(JOY_AXIS_LEFT_X, 0.0))
	if not await _reset("D") or not await _pairs() or not await _reset("D") or not await _to_drive("D"):
		return
	# The keys and the stick together, and two gamepads: each half takes the stronger push, and steering is right less
	# left.
	var a := _key(KEY_A)
	var stick := _stick(JOY_AXIS_LEFT_X, 0.56)
	var other := _stick(JOY_AXIS_LEFT_X, 0.56, 1)
	for move: Array in [[true, a, -1.0], [true, stick, -0.5], [false, a, 0.5], [true, a, -0.5], [false, stick, -1.0],
			[false, a, 0.0], [true, other, 0.5], [false, other, 0.0], [true, stick, 0.5],
			[true, _stick(JOY_AXIS_LEFT_X, 0.8, 1), 0.773], [true, _stick(JOY_AXIS_LEFT_X, -0.56, 1), 0.0],
			[true, _stick(JOY_AXIS_LEFT_X, -0.8, 1), -0.273], [false, other, 0.5], [false, stick, 0.0]]:
		if move[0]:
			_press(move[1])
		else:
			_release(move[1])
		if not _reads("D: %s of device %d %s" % [_named(move[1]), move[1].device, "pressed" if move[0] else "let go"],
				"steer", move[2]):
			return
	if await _ends("D"):
		_report.append("D: Accelerate on the left stick; Steer left and right turned in one write; a pair's clash refused by name; the keys and the stick, and two gamepads, together")


## D: what a pair's halves hold apart, and what a button and an axis hear.
func _pairs() -> bool:
	if not await _refuses("D: Steer left hears D", "steer_left", _key(KEY_D), "held",
			{"input": "D", "action": _title("steer_right")}):
		return false
	if not await _takes("D: Steer right hears a paddle", "steer_right", _pad(JOY_BUTTON_PADDLE1)):
		return false
	if not _expect("D: Steer left keeps its inputs (%s)" % _inputs()["steer_left"],
			_inputs()["steer_left"] == _before("steer_left")):
		return false
	if not await _refuses("D: Steer left hears that paddle", "steer_left", _pad(JOY_BUTTON_PADDLE1), "held",
			{"input": _text_of(_pad(JOY_BUTTON_PADDLE1)), "action": _title("steer_right")}):
		return false
	if not await _refuses("D: Brake hears the right stick left", "brake", _stick(JOY_AXIS_RIGHT_X, -0.8), "held",
			{"input": _text_of(_stick(JOY_AXIS_RIGHT_X, -1.0)), "action": _title("look_stick_left")}):
		return false
	# A button hears no stick, which moves nothing.
	var before := _kept()
	if not await _listen("D", "horn"):
		return false
	await _tap(_stick(JOY_AXIS_LEFT_Y, 0.9))
	if not _expect("D: the horn listens on past a stick", _menu.listening() == ROW + "horn" and _kept() == before
			and _menu.focused_id() == ROW + "horn"
			and _menu.note_text() == _said("listening", {"action": _title("horn")})):
		return false
	await _tap(_key(KEY_ESCAPE))
	if not _left("D: Escape after the stick", "horn", before):
		return false
	# An axis takes a key as well, in its keys' place.
	if not await _takes("D: Steer left hears F13", "steer_left", _key(KEY_F13)):
		return false
	if not _expect("D: Steer right keeps its keys (%s)" % _inputs()["steer_right"],
			_inputs()["steer_right"]["keys"] == ["D", "Right"]):
		return false
	if not await _to_drive("D"):
		return false
	_press(_key(KEY_F13))
	if not _reads("D: F13", "steer", -1.0):
		return false
	_release(_key(KEY_F13))
	_press(_key(KEY_A))
	if not _reads("D: A", "steer", 0.0):
		return false
	_release(_key(KEY_A))
	return true


## E: Defaults, with no entry of a control the game does not know.
func _part_e() -> void:
	if not await _to_page("E") or not await _takes("E", "lights", _key(KEY_F13)) or not await _reset("E"):
		return
	var data = JSON.parse_string(FileAccess.get_file_as_string(_store.path))
	if not _expect("E: after Defaults the bindings have left the file (%s)" % data, data is Dictionary
			and data.get("controls") is Dictionary and not data["controls"].has("bindings")):
		return
	if await _ends("E"):
		_report.append("E: Defaults put every control back, and the file holds none")


## F: a drive recorded with the default controls replays the same once every control has changed.
func _part_f() -> void:
	if not _at_defaults("F") or not _expect("F: the district starts", _main.start_exercise("district")):
		return
	if not await _until("F: the district's first state drawn",
			func() -> bool: return _tick() > 0 and _main._car.visible):
		return
	_press(_key(KEY_S))
	await _ticks(10)
	await _tap(_key(KEY_Y))
	if not await _until("F: Y switches the ignition on", func() -> bool: return _main.sim.ignition()):
		return
	_press(_key(KEY_U))
	if not await _until("F: U turns the engine", func() -> bool: return _main.sim.engine_phase() == "turning") \
			or not await _until("F: the engine runs", func() -> bool: return _main.sim.engine_phase() == "running"):
		return
	_release(_key(KEY_U))
	for place: String in ["R", "N", "D"]:
		await _tap(_key(KEY_F))
		if not await _until("F: F moves the selector to " + place,
				func() -> bool: return _main.sim.selector() == place):
			return
	_release(_key(KEY_S))
	_press(_stick(JOY_AXIS_TRIGGER_RIGHT, 0.384))
	await _ticks(120)
	await _tap(_key(KEY_Q))
	await _ticks(60)
	await _tap(_key(KEY_L))
	await _ticks(180)
	_release(_stick(JOY_AXIS_TRIGGER_RIGHT, 0.0))
	_press(_key(KEY_S))
	if not await _until("F: the car stands", func() -> bool: return absf(_main.sim.speed_kmh()) < 0.5):
		return
	await _tap(_key(KEY_TAB))
	_release(_key(KEY_S))
	if not _expect("F: Tab opens the fault list", _main.fault_list.visible) or not await _stands("F: the drive stands"):
		return
	await _tap(_key(KEY_K))
	var replay: String = _main.replay_file
	if not _expect("F: K saves the drive, the list open (\"%s\")" % _main._message.text, _main.fault_list.visible
			and FileAccess.file_exists(replay) and _main._message.text == "Replay saved to " + replay):
		return
	var state_a := _drive_state()
	if not _expect("F: the drive has faults %s and road users near (%d), so that the comparison is not empty" % [
			state_a["faults"], state_a["vehicles"].size()], not state_a["faults"].is_empty()
			and not state_a["vehicles"].is_empty()):
		return
	await _tap(_key(KEY_TAB))
	if not _expect("F: Tab closes the list", not _main.fault_list.visible) or not await _to_page("F"):
		return
	# Every control the player can change, changed on the page, its keys to a function key, from F1 in their order.
	var keys := {}
	for row in _declared:
		if row["fixed"] == "":
			keys[row["action"]] = KEY_F1 + keys.size()
	if not _expect("F: enough function keys for the changeable controls", keys.size() <= FUNCTION_KEYS):
		return
	for action: String in keys:
		if not await _takes("F", action, _key(keys[action])):
			return
	for stick: Array in NEW_STICKS:
		if not await _takes("F", stick[0], _stick(stick[1], stick[2])):
			return
	for action: String in NEW_BUTTONS:
		if not await _takes("F", action, _pad(NEW_BUTTONS[action])):
			return
	_map_changed = _map()
	if not _all_changed("F") or not _page_shows("F") or not await _page_fits("F"):
		return
	_measured["the settings file with every control changed (bytes)"] = FileAccess.get_file_as_bytes(_store.path).size()
	var bindings: Dictionary = _store.value("controls", "bindings")
	var since := Time.get_ticks_usec()
	_controls.bind(bindings)
	_measured["a bind that changes nothing (us)"] = Time.get_ticks_usec() - since
	_controls.bind({})
	since = Time.get_ticks_usec()
	_controls.bind(bindings)
	_measured["a bind that changes every control (us)"] = Time.get_ticks_usec() - since
	# The replay, with the new keys.
	if not await _to_drive("F"):
		return
	_main._message.text = ""
	await _tap(_key(keys["play_replay"]))
	if not await _until("F: the new key plays the replay", func() -> bool: return _main.sim.replay_end() >= 0):
		return
	var end: int = _main.sim.replay_end()
	if not _expect("F: the replay ends at A's tick %d (%d), not refused (\"%s\")" % [state_a["tick"], end,
			_main._message.text], end == state_a["tick"] and _main._message.text == "Playing the saved replay"):
		return
	await _frames(2)
	var take_over := _drive_inputs("take_over")
	var list := _drive_inputs("fault_list")
	if not _expect("F: the lines \"%s\" and \"%s\" name %s and %s" % [_main._hud.text, _main._task.text, take_over,
			list], _main._hud.text.ends_with(" · Take over the replay [%s]" % take_over)
			and _main._task.text.contains(" · Fault list [%s] · " % list)):
		return
	if not await _until_within("F: the replay reaches its end", state_a["tick"] + 600,
			func() -> bool: return _main.sim.tick() == end) or not await _stands("F: the replay stands at its end"):
		return
	var state_b := _drive_state()
	if not _expect("F: state B is state A, number for number: A %s; B %s" % [state_a, state_b], state_b == state_a):
		return
	_measured["the build that recorded and replayed F's drive"] = String(_main.sim.build_id())
	# On from there with the new keys.
	await _tap(_key(keys["take_over"]))
	if not await _until("F: the new key takes over", func() -> bool: return _main.sim.replay_end() < 0):
		return
	_press(_key(keys["accelerate"]))
	if not await _until("F: the new key moves the car", func() -> bool: return absf(_main.sim.speed_kmh()) > 2.0):
		return
	_release(_key(keys["accelerate"]))
	_press(_key(KEY_W))
	if not _reads("F: W", "throttle", 0.0):
		return
	_release(_key(KEY_W))
	await _tap(_key(keys["fault_list"]))
	if not _expect("F: the new key opens the list, whose hint reads \"%s\"" % _main.fault_list._hint.text,
			_main.fault_list.visible and _main.fault_list.item_count() >= 1
			and _main.fault_list._hint.text.ends_with("Take over the replay [%s]   Close [%s]" % [take_over, list])):
		return
	var epoch: int = _main.sim.epoch()
	await _tap(_key(KEY_ENTER))
	var step := "F: Enter on a fault (seed=%d)" % _seed
	if not _expect(step + " closes the list", not _main.fault_list.visible):
		return
	# Enter clears the message. A refusal fills it without changing the epoch.
	if not await _until(step + ": the server answers", func() -> bool:
			return _main.sim.epoch() != epoch or _main._message.text != ""):
		return
	if not _expect("%s: expected replay epoch %d, got %d" % [step, epoch + 1, _main.sim.epoch()],
			_main.sim.epoch() == epoch + 1 and _main.sim.replay_start() >= 0):
		return
	if not _expect("%s says \"%s\"" % [step, _main._message.text], not _main.fault_list.visible
			and _main._message.text.ends_with(" · Take over the replay [%s]" % take_over)):
		return
	_store.reset_page("controls")
	if not _expect("F: Defaults refreshes the current watching message: " + _main._message.text,
			_main._message.text.ends_with(" · Take over the replay [T]")):
		return
	_store.set_value("controls", "bindings", bindings)
	if not _expect("F: reassigning refreshes the current watching message: " + _main._message.text,
			_main._message.text.ends_with(" · Take over the replay [%s]" % take_over)):
		return
	await _tap(_key(keys["take_over"]))
	if not await _until("F: the new key takes over again", func() -> bool: return _main.sim.replay_end() < 0):
		return
	if await _ends("F", _map_changed):
		_report.append("F: a drive of %d ticks recorded with the default controls, with the faults %s and %d road users near; all %d changed; replayed with the new keys to the same state, number for number; the lines name the new keys" % [
				state_a["tick"], state_a["faults"].map(func(fault: Array) -> String: return fault[0]),
				state_a["vehicles"].size(), keys.size()])


## Every control the player can change holds others in place of its default inputs, in the map and in the store, and the
## two halves of each pair hold the two ways of one axis.
func _all_changed(step: String) -> bool:
	var wrong: Array[String] = []
	var bindings: Dictionary = _store.value("controls", "bindings")
	for row in _declared:
		var action: String = row["action"]
		if row["fixed"] != "":
			continue
		for name in _names(action):
			if _default_names(row).has(name):
				wrong.append("%s still holds %s" % [action, name])
		var entry: Dictionary = bindings.get(action, {})
		if not entry.has("keys") or (row["pad"] != "" and not entry.has("pad")) \
				or _names(action) != entry["keys"] + ([entry["pad"]] if entry.has("pad") else []):
			wrong.append("%s holds %s, its entry %s" % [action, _names(action), entry])
		if row["pair"] != "":
			var pads: Array = [_inputs()[action]["pads"], _inputs()[row["pair"]]["pads"]]
			var one: String = pads[0][0]
			var two: String = pads[1][0]
			if one.left(-1) != two.left(-1) or one == two:
				wrong.append("%s and its pair hold %s" % [action, pads])
	return _expect("%s: every control changed: %s" % [step, wrong], wrong.is_empty() and _file_bindings() == bindings)


## G: the game started again, in a new process, has F's controls.
func _part_g() -> void:
	if not _all_changed("G"):
		return
	var edited: Dictionary = _store.value("controls", "bindings")
	edited.merge(RETIRED)
	if not _expect("G: an entry of no control's is kept, and changes nothing",
			_store.set_value("controls", "bindings", edited) and _map() == _map_changed):
		return
	# The child's folder for the user's data: this process's, with its HOME at the start replaced by the run's home/.
	var home := _run.path_join("home")
	var parent_home := OS.get_environment("HOME")
	var parent_dir := OS.get_user_data_dir()
	if not _expect("G: the folder for the user's data %s starts with HOME %s" % [parent_dir, parent_home],
			parent_home != "" and parent_dir.begins_with(parent_home + "/")):
		return
	var user_dir := home + parent_dir.substr(parent_home.length())
	var seeded := user_dir.path_join("settings.json")
	var bytes := FileAccess.get_file_as_bytes(_store.path)
	_write(seeded, bytes)
	if not _expect("G: the child's settings.json is the check's file, read back (%d bytes)" % bytes.size(),
			not bytes.is_empty() and FileAccess.get_file_as_bytes(seeded) == bytes):
		return
	var args := PackedStringArray(["--headless", "--path", ProjectSettings.globalize_path("res://"), "--log-file",
			_run.path_join("restart.log"), "res://tests/controls.tscn", "--quit-after", "3000", "--",
			"--run-dir=" + _run, "--restart", "--user-dir=" + user_dir])
	var output := []
	OS.set_environment("HOME", home)
	var code := OS.execute(OS.get_executable_path(), args, output, true)
	OS.set_environment("HOME", parent_home)
	var report = null
	var lines: Array[String] = []
	for chunk in output:
		for line in String(chunk).split("\n"):
			lines.append(line)
			if line.begins_with("CONTROLS RESTART {"):
				report = JSON.parse_string(line.trim_prefix("CONTROLS RESTART "))
	if not _expect("G: the child exits 0 (%d) with its report (its last lines: %s)" % [code, lines.slice(-8)],
			code == 0 and report is Dictionary):
		return
	if not _expect("G: the child read %s from %s, its own folder %s (message \"%s\")" % [report["path"],
			report["user_dir"], user_dir, report["message"]], report["user_dir"] == user_dir
			and report["path"] == seeded and report["message"] == ""
			and FileAccess.get_file_as_bytes(seeded) == bytes):
		return
	for row in _declared:
		var action: String = row["action"]
		var held = report["inputs"].get(action)
		if not _expect("G: the child's %s holds %s, the parent's %s" % [action, held, _names(action)],
				held == _names(action)):
			return
	if not _expect("G: the child has no action retired_action (%s) and names it (%s)" % [report["retired"],
			report["warnings"]], report["retired"] == false and report["warnings"].size() == 1
			and report["warnings"][0].contains("retired_action")):
		return
	# In the parent: the entry stays through a change and through Defaults.
	if not await _to_page("G") or not await _takes("G", "horn", _key(KEY_V)):
		return
	var entries := [_store.value("controls", "bindings").get("retired_action"), _file_bindings().get("retired_action")]
	if not _expect("G: after a change the entry is in the store and in the file (%s)" % [entries],
			entries == [RETIRED["retired_action"], RETIRED["retired_action"]]):
		return
	if not await _reset("G", RETIRED):
		return
	_store.reset_page("controls")
	if _at_defaults("G") and await _ends("G"):
		_report.append("G: a new process on F's file holds every key, button and turned pair of F's, and no retired_action, whose entry stays through a change and Defaults")


## G's child, in a new process on the folder the parent seeded: its folder for the user's data must be the parent's
## choice before main exists; then main, the root's child with no store, opens the player's file as the game does, and
## it prints the controls it holds.
func _restart_child(user_dir: String) -> void:
	if OS.get_user_data_dir() != user_dir:
		print("CONTROLS RESTART FAIL the folder for the user's data is %s, not %s" % [OS.get_user_data_dir(), user_dir])
		get_tree().quit(1)
		return
	await get_tree().process_frame
	var main: Node = load("res://main.tscn").instantiate()
	get_tree().root.add_child(main)
	if main.sim == null:
		print("CONTROLS RESTART FAIL the simulation did not start: " + main.failure)
		get_tree().quit(1)
		return
	var inputs := {}
	for row in _declaration(DECLARATION):
		inputs[row["action"]] = main.controls.input_names(row["action"])
	var bindings: Dictionary = main.settings.value("controls", "bindings")
	print("CONTROLS RESTART " + JSON.stringify({"user_dir": OS.get_user_data_dir(), "path": main.settings.path,
			"message": main.settings.message, "inputs": inputs, "retired": InputMap.has_action("retired_action"),
			"warnings": main.controls.resolved(bindings, main.controls.reserved)["warnings"]}))
	get_tree().quit(0)


## H: the open fault list, focused, with real keys and buttons.
func _part_h() -> void:
	if not _at_defaults("H"):
		return
	_main.replay_file = _files.path_join("replays/h.replay")
	_main.fault_list.chosen.connect(func(index: int) -> void: _chosen.append(index))
	# Its moves, by the defaults.
	for moves: Array in [[_key(KEY_DOWN), _key(KEY_UP), _key(KEY_ENTER)], [_pad(JOY_BUTTON_DPAD_DOWN),
			_pad(JOY_BUTTON_DPAD_UP), _pad(JOY_BUTTON_A)]]:
		if not await _open_list("H") or not await _selects("H", moves[0], 1) or not await _selects("H", moves[1], 0) \
				or not await _selects("H", moves[0], 1) or not await _picks("H", moves[2], 1):
			return
	if not _expect("H: the hint reads \"%s\"" % _main.fault_list._hint.text, _main.fault_list._hint.text.contains(
			"Take over the replay [T]   Close [Tab · Start]")) or not await _commands():
		return
	# What the page refuses a command of the list.
	if not await _to_page("H") or not await _takes("H", "handbrake", _pad(JOY_BUTTON_PADDLE2)) \
			or not await _takes("H", "selector_down", _pad(JOY_BUTTON_PADDLE3)):
		return
	for each: Array in [["fault_list", _key(KEY_ENTER), "ui_accept"], ["take_over", _key(KEY_PAGEDOWN), "ui_page_down"],
			["play_replay", _key(KEY_HOME), "ui_home"], ["fault_list", _pad(JOY_BUTTON_A), "ui_accept"],
			["save_replay", _pad(JOY_BUTTON_DPAD_DOWN), "ui_down"]]:
		if not await _refuses("H: %s hears %s" % [each[0], _named(each[1])], each[0], each[1], "held_list",
				{"input": _text_of(each[1]), "action": _main.texts.text("control.list." + each[2])}):
			return
	if not await _refuses("H: take_over hears Down", "take_over", _key(KEY_DOWN), "held",
			{"input": "Down", "action": _title("brake")}):
		return
	# The horn may have Enter, and the list keeps it too.
	if not await _takes("H: the horn hears Enter", "horn", _key(KEY_ENTER)) or not await _open_list("H") \
			or not await _selects("H", _key(KEY_DOWN), 1) \
			or not await _picks("H: Enter, the horn's too", _key(KEY_ENTER), 1):
		return
	# Commands on other inputs, Tab among them, which the window takes before the list.
	if not await _to_page("H") or not await _takes("H", "fault_list", _key(KEY_F13)) \
			or not _expect("H: Extra button 1 is free", _holder(_named(_pad(JOY_BUTTON_MISC1)), ["fault_list"]) == "") \
			or not await _takes("H", "fault_list", _pad(JOY_BUTTON_MISC1)) \
			or not await _takes("H", "take_over", _key(KEY_F14)) or not await _takes("H", "reset", _key(KEY_TAB)):
		return
	for press: Array in [["fault_list", _key(KEY_F13)], ["fault_list", _pad(JOY_BUTTON_MISC1)],
			["take_over", _key(KEY_F14)], ["reset", _key(KEY_TAB)]]:
		if not await _open_list("H"):
			return
		if not _expect("H: the hint reads \"%s\"" % _main.fault_list._hint.text, _main.fault_list._hint.text.ends_with(
				"Take over the replay [F14]   Close [F13 · Extra\u00a0button\u00a01]")):
			return
		if not await _acts("H: changed, the list open, %s" % _named(press[1]), press[0], press[1], true, 0):
			return
	if not await _reset("H"):
		return
	_main.replay_file = _files.path_join("replays/f.replay")
	if await _ends("H"):
		_report.append("H: in the open fault list Up, Down, Enter, the D-pad and A stay the list's; its six commands act once each, Tab among them, and only there before the list; the page refuses a command the list's inputs")


## H: the six commands that serve the open list, each by its key and its button, act once: in the list, before it, so
## that the game's parent hears nothing; with no list and no menu over the drive, as any press, which the parent hears
## once; and under the pause menu not at all.
func _commands() -> bool:
	var presses := [["fault_list", _key(KEY_TAB)], ["fault_list", _pad(JOY_BUTTON_START)], ["save_replay", _key(KEY_K)],
			["play_replay", _key(KEY_P)], ["take_over", _key(KEY_T)], ["reset", _key(KEY_BACKSPACE)],
			["back", _key(KEY_ESCAPE)], ["back", _pad(JOY_BUTTON_BACK)]]
	for press: Array in presses:
		if not await _open_list("H") \
				or not await _acts("H: the list open, %s" % _named(press[1]), press[0], press[1], true, 0):
			return false
	for press: Array in presses:
		if not await _new_drive("H") \
				or not await _acts("H: in a drive, %s" % _named(press[1]), press[0], press[1], false, 1):
			return false
	if not await _new_drive("H"):
		return false
	await _tap(_key(KEY_ESCAPE))
	if not await _stands("H: the drive stands under the pause menu"):
		return false
	_main._message.text = "as it was"
	var before := _drive_marks()
	_past.clear()
	for press: Array in presses:
		if press[0] != "back":
			await _tap(press[1])
	await _ticks(10)
	if not _expect("H: under the pause menu no command acts (%s, then %s), and none is heard past the menu (%s)" % [
			before, _drive_marks(), _past], _drive_marks() == before and _menu.screen == "pause" and _past.is_empty()):
		return false
	for way: InputEvent in [_key(KEY_ESCAPE), _pad(JOY_BUTTON_BACK)]:
		if not _menu.visible:
			await _tap(_key(KEY_ESCAPE))
		_past.clear()
		await _tap(way)
		if not _expect("H: %s on the pause menu resumes the drive, and is not heard past the menu (%s)" % [_named(way),
				_past], not _menu.visible and not _main.fault_list.visible and _past.is_empty()):
			return false
	return true


## What the six commands may change: the list, the drive's timeline and attempt, the message, and the saved replay.
func _drive_marks() -> Dictionary:
	return {"list": _main.fault_list.visible, "epoch": _main.sim.epoch(), "attempt": _main.sim.attempt_started_at(),
			"message": _main._message.text, "replay": FileAccess.get_md5(_main.replay_file)}


## The press `event` of the command `action`, with the list open or not (`listed`), does what the command does, and the
## game's parent hears it `past` times.
func _acts(step: String, action: String, event: InputEvent, listed: bool, past: int) -> bool:
	_main._message.text = ""
	var attempt: int = _main.sim.attempt_started_at()
	_past.clear()
	await _tap(event)
	if not _expect("%s: heard past the game %d times, not %d" % [step, _past.size(), past], _past.size() == past):
		return false
	var message: String = _main._message.text
	# Only the saving leaves an open list open; in a drive the list's own command opens it, and Back the pause menu.
	var did: bool = _main.fault_list.visible == (action == ("save_replay" if listed else "fault_list")) \
			and _menu.visible == (action == "back" and not listed)
	match action:
		"save_replay":
			did = did and message == "Replay saved to " + _main.replay_file \
					and FileAccess.file_exists(_main.replay_file)
		"play_replay":
			did = did and message == "Playing the saved replay"
		"take_over":
			did = did and message.begins_with("You have the wheel from tick ")
		"reset":
			return _expect("%s: the list closes" % step, did) and await _until(step + ": a new attempt",
					func() -> bool: return _main.sim.attempt_started_at() > attempt)
	return _expect("%s: the command acts (the list %s, the message \"%s\")" % [step, _main.fault_list.visible,
			message], did)


## `event` leaves the list open and on its row `index`.
func _selects(step: String, event: InputEvent, index: int) -> bool:
	await _tap(event)
	var selected: PackedInt32Array = _main.fault_list._items.get_selected_items()
	return _expect("%s: %s selects the row %d (%s), the list open" % [step, _named(event), index, selected],
			_main.fault_list.visible and selected == PackedInt32Array([index]))


## `event` chooses the list's row `index`, once, and the list closes.
func _picks(step: String, event: InputEvent, index: int) -> bool:
	_chosen.clear()
	await _tap(event)
	return _expect("%s: %s chooses the row %d, once (%s), and the list closes" % [step, _named(event), index, _chosen],
			_chosen == [index] and not _main.fault_list.visible)


## A new drive on the training ground, with nothing over it.
func _new_drive(step: String) -> bool:
	if not _expect(step + ": free driving starts", _main.start_exercise("free")):
		return false
	return await _until(step + ": the new drive runs", func() -> bool: return _tick() > 2 and _main._car.visible)


## A new drive with the fault list open over it, at least two rows in it, the first selected, and the focus on it.
func _open_list(step: String) -> bool:
	if not await _new_drive(step):
		return false
	_main._open_fault_list("Faults so far")
	var list: PanelContainer = _main.fault_list
	while list.item_count() < 2:
		list._items.add_item("A row for the check")
		list._whys.append("(a row for the check)")
	list._items.select(0)
	list._items.grab_focus()
	await _frames(2)
	return _expect(step + ": the list is open, with the focus", list.visible and list._items.has_focus())


## I: the gaze of the right stick (game/main.gd): 1 left shoulder, 2 left mirror, 3 centre mirror, 4 right mirror,
## 5 right shoulder.
func _part_i() -> void:
	if not _at_defaults("I") or not await _to_drive("I"):
		return
	for place: Array in [[0.0, 0.0, 0], [0.59, 0.0, 0], [0.61, 0.0, 4], [-0.61, 0.0, 2], [0.0, -0.61, 3],
			[0.3, -0.59, 4], [0.3, -0.61, 3], [-0.6, 0.41, 1], [-0.6, 0.39, 2], [0.6, 0.41, 5], [0.6, 0.39, 4],
			[0.0, 0.7, 5], [-0.01, 0.7, 1]]:
		if not _looks("I", JOY_AXIS_RIGHT_X, place[0], place[1], place[2]):
			return
	# With the look keys, which the stick overrides.
	_press(_key(KEY_X))
	var key_alone: int = _main._read_controls()["look"]
	_press(_stick(JOY_AXIS_RIGHT_X, 0.61))
	var both: int = _main._read_controls()["look"]
	_release(_stick(JOY_AXIS_RIGHT_X, 0.0))
	var again: int = _main._read_controls()["look"]
	_release(_key(KEY_X))
	_press(_key(KEY_Z))
	_press(_key(KEY_B))
	var two_keys: int = _main._read_controls()["look"]
	_release(_key(KEY_Z))
	_release(_key(KEY_B))
	if not _expect("I: X looks %d, with the stick %d, then %d; Z and B look %d" % [key_alone, both, again, two_keys],
			[key_alone, both, again, two_keys] == [2, 4, 2, 5]):
		return
	# Through the simulation.
	_press(_stick(JOY_AXIS_RIGHT_X, -0.61))
	if not await _until("I: the driver looks to the left mirror", func() -> bool: return _main.sim.look() == 2):
		return
	_release(_stick(JOY_AXIS_RIGHT_X, 0.0))
	if not await _until("I: the driver looks ahead again", func() -> bool: return _main.sim.look() == 0):
		return
	# With the directions changed: left and right turned, up and back on the left stick.
	if not await _to_page("I") or not await _takes("I", "look_stick_left", _stick(JOY_AXIS_RIGHT_X, 0.8)) \
			or not await _takes("I", "look_stick_up", _stick(JOY_AXIS_LEFT_Y, -0.8)) or not await _to_drive("I"):
		return
	for place: Array in [[JOY_AXIS_RIGHT_X, 0.61, 0.0, 2], [JOY_AXIS_RIGHT_X, -0.61, 0.0, 4],
			[JOY_AXIS_LEFT_X, 0.0, -0.61, 3], [JOY_AXIS_LEFT_X, 0.0, 0.7, 5], [JOY_AXIS_RIGHT_X, 0.0, -0.61, 0]]:
		if not _looks("I: changed", place[0], place[1], place[2], place[3]):
			return
	if await _reset("I") and await _ends("I"):
		_report.append("I: the right stick's places, the look keys and the changed directions look where they should")


## With the stick whose first axis is `axis` at (x, y) the driver looks `wanted`, and ahead again once it is at rest.
func _looks(step: String, axis: int, x: float, y: float, wanted: int) -> bool:
	_press(_stick(axis, x))
	_press(_stick(axis + 1, y))
	var look: int = _main._read_controls()["look"]
	_release(_stick(axis, 0.0))
	_release(_stick(axis + 1, 0.0))
	var rest: int = _main._read_controls()["look"]
	return _expect("%s: the stick of axis %d at (%s, %s) looks %d, not %d, and at rest %d" % [step, axis, x, y, look,
			wanted, rest], look == wanted and rest == 0)


## J: the store's edges, on files of the check's own and with no change to the map.
func _part_j() -> void:
	var reserved: Dictionary = _controls.reserved
	var plain: Dictionary = _controls.resolved({}, reserved)
	if not _expect("J: with no bindings nothing is named (%s)" % [plain["warnings"]], plain["warnings"].is_empty()):
		return
	# Bindings that are no object, and a page that is none.
	var list_file := _case("list", "{\"version\":1,\"controls\":{\"bindings\":[1,2]}}")
	var bytes := FileAccess.get_file_as_bytes(list_file)
	var store: RefCounted = load("res://settings.gd").new(list_file)
	if not _expect("J: a list for the bindings reads as none (%s) and stays in the file" % store.value("controls",
			"bindings"), store.value("controls", "bindings") == {} and store.message == ""
			and FileAccess.get_file_as_bytes(list_file) == bytes):
		return
	store.set_value("controls", "bindings", {"horn": {"keys": ["J"]}})
	var again: RefCounted = load("res://settings.gd").new(list_file)
	if not _expect("J: a change takes the list's place (%s)" % again.value("controls", "bindings"),
			again.value("controls", "bindings") == {"horn": {"keys": ["J"]}}):
		return
	var page_file := _case("page", "{\"version\":1,\"controls\":5,\"sound\":{\"master\":30}}")
	bytes = FileAccess.get_file_as_bytes(page_file)
	store = load("res://settings.gd").new(page_file)
	if not _expect("J: a number for the page is repaired, with a backup (%s, message %s on %s)" % [
			FileAccess.get_file_as_string(page_file), store.message, store.message_page],
			store.value("controls", "bindings") == {} and store.value("sound", "master") == 30
			and store.message == "settings.message.damaged_page" and store.message_page == "controls"
			and FileAccess.get_file_as_bytes(page_file.get_base_dir().path_join("settings.damaged.json")) == bytes):
		return
	# Refused parts read as the defaults, are named, and stay.
	for entry: Array in [["horn", 5], ["horn", {"keys": "J"}], ["horn", {"keys": [5]}],
			["horn", {"keys": ["J", "no key"]}], ["horn", {"keys": ["Shift+J"]}], ["horn", {"keys": ["Unknown"]}],
			["horn", {"pad": "no button"}], ["horn", {"pad": 3}], ["horn", {"pad": "left_x+"}],
			["accelerate", {"pad": "left_x"}], ["back", {"keys": ["J"]}], ["ui_accept", {"pad": "b"}],
			["exercise_number", {"keys": ["J"]}]]:
		var edit := {entry[0]: entry[1]}
		var read: Dictionary = _controls.resolved(edit, reserved)
		var after: Dictionary = _controls.change(edit, "wipers", _key(KEY_F13))
		if not _expect("J: the entry %s reads as the default, named (%s), and stays (%s)" % [edit, read["warnings"],
				after["bindings"]], read["inputs"] == plain["inputs"] and read["warnings"].size() == 1
				and read["warnings"][0].contains(entry[0]) and after["refused"] == ""
				and after["bindings"] == {entry[0]: entry[1], "wipers": {"keys": ["F13"]}}):
			return
	# A good entry, its key named twice, once in small letters; one of a control the game does not know.
	var good: Dictionary = _controls.resolved({"horn": {"keys": ["f13", "F13"], "pad": "paddle1"}}, reserved)
	if not _expect("J: the horn on F13 and a paddle (%s)" % good, good["inputs"]["horn"] == ["F13", "paddle1"]
			and good["warnings"].is_empty()):
		return
	var retired: Dictionary = _controls.resolved(RETIRED, reserved)
	if not _expect("J: an entry of no control's is named (%s), and is what Defaults keeps" % [retired["warnings"]],
			retired["inputs"] == plain["inputs"] and retired["warnings"].size() == 1
			and retired["warnings"][0].contains("retired_action")
			and _controls.defaults({"horn": {"keys": ["J"]}}.merged(RETIRED)) == RETIRED):
		return
	# A hand edit's clash, in the drive and in the open list: applied and named, the list's by the inputs handed over.
	var clash: Dictionary = _controls.resolved({"lights": {"keys": ["G"]}}, reserved)
	if not _expect("J: Lights on the horn's G is applied and named (%s)" % clash,
			clash["inputs"]["lights"] == ["G", "x"] and clash["inputs"]["horn"] == ["G", "b"]
			and clash["warnings"].size() == 1 and clash["warnings"][0].contains("lights")
			and clash["warnings"][0].contains("horn")):
		return
	for inputs: Array in [[{"Enter": "ui_accept"}, 1], [{}, 0], [reserved, 1]]:
		var listed: Dictionary = _controls.resolved({"fault_list": {"keys": ["Enter"]}}, inputs[0])
		if not _expect("J: the list's key on Enter, with the list's inputs %s, is named %s" % [inputs[0],
				listed["warnings"]], listed["inputs"]["fault_list"] == ["Enter", "start"]
				and listed["warnings"].size() == inputs[1]):
			return
	# Explicit clashes stay visible, an empty key list stays empty and invalid entries cannot take a default.
	var edited: Dictionary = _controls.resolved({"horn": {"keys": ["Y"], "pad": "left_stick"},
			"ignition": {"keys": ["Y"]}, "starter": {"keys": [], "pad": "bad"}}, reserved)
	if not _expect("J: explicit keys and a displaced pad %s" % edited, edited.inputs.ignition == ["Y", "right_stick"]
			and edited.inputs.starter == [] and edited.warnings.size() == 3):
		return
	var invalid: Dictionary = _controls.resolved({"horn": {"keys": ["Y", "no key"]}, "back": {"pad": "left_stick"}},
			reserved)
	if not _expect("J: invalid entries leave the defaults %s" % invalid, invalid.inputs == plain.inputs
			and invalid.warnings.size() == 2):
		return
	# The store hands out copies and keeps its own.
	store = load("res://settings.gd").new("")
	store.value("controls", "bindings")["horn"] = {"keys": ["J"]}
	var given := {"horn": {"keys": ["J"]}}
	store.set_value("controls", "bindings", given)
	given["horn"]["keys"].append("K")
	store.value("controls", "bindings")["horn"]["keys"].append("L")
	var kept: Dictionary = store.value("controls", "bindings")
	store.reset_page("controls")
	var default: Dictionary = store.value("controls", "bindings")
	if not _expect("J: the store keeps its own copy (%s), and its default (%s)" % [kept, default],
			kept == {"horn": {"keys": ["J"]}} and default == {}):
		return
	for given_to: Array in [["horn", InputEventKey.new(), "unknown"], ["horn", _stick(JOY_AXIS_LEFT_X, 1.0), "unknown"],
			["back", _key(KEY_J), "fixed"]]:
		var none: Dictionary = _controls.change({}, given_to[0], given_to[1])
		if not _expect("J: %s cannot have %s: %s" % [given_to[0], given_to[1], none], none["refused"] == given_to[2]
				and none["bindings"] == {}):
			return
	if _at_defaults("J") and await _ends("J"):
		_report.append("J: bindings and a page that are no object, refused parts, fixed and unknown entries, and clashes a hand edit made read as they should; the store hands out copies")


## L: a seeded walk of changes on the page, from the pause menu. Before each change the check foretells what it does
## from the live map, by the rule's words; after it, the note, the map, the store and the file must be what the rule
## says. Check the drive's labels first live, then over F's replay, all in this same game.
func _part_l() -> void:
	var step := "L seed=%d" % _seed
	if not _at_defaults(step) or not _main.start_exercise("district") or not await _to_page(step) \
			or not _drive_labels(step + " live"):
		return
	# Two steps from two conflicts that only a hand edit makes, and that the page neither mends nor adds to.
	var edit := {"lights": {"keys": ["G"]}, "fault_list": {"keys": ["Enter"]}}.merged(RETIRED)
	_store.set_value("controls", "bindings", edit)
	var before := _conflicts()
	var named: Array = _controls.resolved(edit, _controls.reserved)["warnings"]
	if not _expect("%s: the hand edit's conflicts %s, named %s" % [step, before, named], before.size() == 2
			and named.size() == 3):
		return
	var first := await _walk(step + " step=hand edit, 1", "wipers", _key(KEY_F13))
	var second := await _walk(step + " step=hand edit, 2", "wipers", _key(KEY_G)) if first != "" else ""
	if _done or not _expect("%s: from the hand edit: %s and %s, the conflicts %s" % [step, first, second, _conflicts()],
			first == "accepted" and second == "held" and _conflicts() == before):
		return
	if not await _reset(step, RETIRED) or not _drive_labels(step + " live Defaults"):
		return
	var live := await _changes(step + " live")
	if _done or not await _reset(step, RETIRED) or not _drive_labels(step + " live Defaults") or not await _to_drive(step):
		return
	await _tap(_key(KEY_P))
	if not await _until(step + " replay", func() -> bool: return _main.sim.replay_end() >= 0) \
			or not await _to_page(step) or not _drive_labels(step + " replay"):
		return
	var replay := await _changes(step + " replay")
	if _done or not _expect(step + ": the same changes live and in replay", live == replay and _main.sim.replay_end() >= 0) \
			or not await _reset(step, RETIRED) or not _drive_labels(step + " replay Defaults"):
		return
	_store.reset_page("controls")
	if _at_defaults(step) and await _ends(step):
		_report.append("L: seed=%d, live and replay hints and help, %d changes each: %s" % [_seed, WALK, live])


func _changes(step: String) -> String:
	var draws := RandomNumberGenerator.new()
	draws.seed = _seed
	var counts := {}
	var walked: Array[String] = []
	for i in WALK:
		var at := "%s step=%d" % [step, i + 1]
		if draws.randi_range(1, 25) == 1:
			_menu.chosen.emit("defaults")
			await _frames(2)
			if not _at_defaults(at + " Defaults", RETIRED) or not _drive_labels(at + " Defaults"):
				return ""
			counts["Defaults"] = counts.get("Defaults", 0) + 1
			walked.append("Defaults")
			continue
		var row: Dictionary = _declared[draws.randi_range(0, _declared.size() - 1)]
		var event := _drawn(draws, row["kind"])
		var outcome := await _walk(at, row["action"], event)
		if outcome == "":
			return ""
		counts[outcome] = counts.get(outcome, 0) + 1
		walked.append("%s %s %s" % [row["action"], _named(event), outcome])
	return "%s, digest %s" % [counts, "\n".join(PackedStringArray(walked)).sha256_text().left(16)]


## Independently read the events the engine holds. A single input stands alone in a hint.
func _drive_inputs(action: String) -> String:
	var events := InputMap.action_get_events(action)
	if events.size() == 1:
		return _text_of(events[0]).replace(" ", "\u00a0")
	return _said("none") if events.is_empty() else _row_text(action)


func _drive_labels(step: String) -> bool:
	var take := _drive_inputs("take_over")
	var list := _drive_inputs("fault_list")
	if not _expect(step + ": task " + _main._task.text, _main._task.text.contains(" · Fault list [%s] · " % list)) \
			or not _expect(step + ": list " + _main.fault_list._hint.text,
					_main.fault_list._hint.text.ends_with("Take over the replay [%s]   Close [%s]" % [take, list])):
		return false
	if _main.sim.replay_end() >= 0 and not _expect(step + ": replay " + _main._hud.text,
			_main._hud.text.ends_with(" · Take over the replay [%s]" % take)):
		return false
	for row in _declared:
		var action: String = row["action"]
		if action.begins_with("ui_") or action == "exercise_number":
			continue
		var entry := "%s [%s]" % [_title(action), _drive_inputs(action)]
		if not _expect(step + ": help lacks " + entry, _main._help.text.contains(entry)):
			return false
	return true


## An input for a control of the kind `kind`, drawn by its sort first: a key some control holds by default, a key of the
## open list's moves, a key no default holds, a button of the engine's range, or a way of one of its axes, which an axis
## draws half the time.
func _drawn(draws: RandomNumberGenerator, kind: String) -> InputEvent:
	var sort := draws.randi_range(0, 4)
	if kind == "axis":
		sort = 4 if draws.randi_range(0, 1) == 0 else draws.randi_range(0, 3)
	var codes: Array[int] = []
	match sort:
		0:
			for row in _declared:
				for name: String in row["keys"]:
					codes.append(OS.find_keycode_from_string(name))
		1:
			for move in LIST_MOVES:
				for mapped: InputEvent in InputMap.action_get_events(move):
					if mapped is InputEventKey:
						codes.append(mapped.keycode if mapped.keycode != KEY_NONE else mapped.physical_keycode)
		2:
			codes.append_array([KEY_F13, KEY_F14, KEY_F15, KEY_F16, KEY_F17])
		3:
			return _pad(draws.randi_range(0, JOY_BUTTON_SDL_MAX - 1))
		4:
			return _stick(draws.randi_range(0, JOY_AXIS_SDL_MAX - 1), 0.8 if draws.randi_range(0, 1) == 0 else -0.8)
	return _key(codes[draws.randi_range(0, codes.size() - 1)])


## What the rule says of `event` given to `action`, read from the live map: the outcome, the input that clashes, as an
## event, and what holds it. The control's own input of the event's kind goes; a stick's way on a half of a pair takes
## its other way to the other half.
func _foretold(action: String, event: InputEvent) -> Dictionary:
	var row := _row(action)
	if row["fixed"] != "":
		return {"outcome": "fixed"}
	if _inputs()["back"].values().any(func(inputs: Array) -> bool: return inputs.has(_named(event))):
		return {"outcome": "cancelled"}
	var pair := ""
	if event is InputEventJoypadMotion:
		if row["kind"] == "button":
			return {"outcome": "ignored"}
		pair = row["pair"]
	var but: Array[String] = [action, pair]
	var holder := _holder(_named(event), but)
	if holder != "":
		return {"outcome": "held", "input": event, "holder": holder}
	if pair != "":
		var opposite := _stick(event.axis, -event.axis_value)
		holder = _holder(_named(opposite), but)
		if holder != "":
			return {"outcome": "held_pair", "input": opposite, "holder": holder}
	if row["in_list"]:
		for move in LIST_MOVES:
			for mapped: InputEvent in InputMap.action_get_events(move):
				if _named(mapped) == _named(event):
					return {"outcome": "held_list", "input": event, "holder": move}
	return {"outcome": "accepted"}


## L: one change: `event` given to `action`, chosen as Enter on its row chooses it. Gives the outcome, or "" when the
## check has failed.
func _walk(step: String, action: String, event: InputEvent) -> String:
	step = "%s %s given %s" % [step, action, _named(event)]
	var wanted := _foretold(action, event)
	var outcome: String = wanted["outcome"]
	var inputs := _inputs()
	var conflicts := _conflicts()
	var kept := _kept()
	_menu.chosen.emit(ROW + action)
	if outcome != "fixed":
		if not _expect(step + ": it listens", _menu.listening() == ROW + action):
			return ""
		_press(event)
		_release(event)
	# The note, whole, and whether the row listens on.
	var places := {"action": _title(action)}
	var note := ""
	match outcome:
		"fixed":
			note = _main.texts.text("control.fixed." + _row(action)["fixed"])
		"ignored":
			note = _said("listening", places)
		"held", "held_pair", "held_list":
			places = {"input": _text_of(wanted["input"]), "pair": _title(_row(action)["pair"]),
					"action": _main.texts.text("control.list." + wanted["holder"]) if outcome == "held_list"
					else _title(wanted["holder"])}
			note = _said(outcome, places)
	var listens := ROW + action if outcome in ["ignored", "held", "held_pair", "held_list"] else ""
	if not _expect("%s is %s: the note \"%s\", not \"%s\", listening \"%s\"" % [step, outcome, _menu.note_text(), note,
			_menu.listening()], _menu.note_text() == note and _menu.listening() == listens and _plain_words(note)):
		return ""
	if listens != "":
		_press(_key(KEY_ESCAPE))
		_release(_key(KEY_ESCAPE))
		if not _expect(step + ": Escape leaves the row", _menu.listening() == "" and _menu.note_text() == ""):
			return ""
	# The rule's guarantees.
	var after := _inputs()
	if outcome == "accepted":
		var foretold := inputs.duplicate(true)
		if event is InputEventKey:
			foretold[action]["keys"] = [_named(event)]
		else:
			foretold[action]["pads"] = [_named(event)]
			if event is InputEventJoypadMotion and _row(action)["pair"] != "":
				foretold[_row(action)["pair"]]["pads"] = [_named(_stick(event.axis, -event.axis_value))]
		if not _expect("%s: the controls' inputs are %s, not %s" % [step, after, foretold], after == foretold):
			return ""
	elif not _expect("%s, %s, changed something: %s, then %s" % [step, outcome, kept["store"], _store.value("controls",
			"bindings")], _kept() == kept):
		return ""
	for conflict in _conflicts():
		if not _expect("%s: a new conflict, %s" % [step, conflict], conflicts.has(conflict)):
			return ""
	# The map against what the bindings ask for, and the engine's own actions.
	var bindings: Dictionary = _store.value("controls", "bindings")
	var asked: Dictionary = _controls.resolved(bindings, _controls.reserved)["inputs"]
	var map := _map()
	for row in _declared:
		var name: String = row["action"]
		if not _expect("%s: %s holds %s" % [step, name, _names(name)], map[name] == _map_start[name]
				if name.begins_with("ui_") else _names(name) == asked[name]):
			return ""
		if not _expect("%s: the row %s shows \"%s\"" % [step, name, _menu.row_value(ROW + name)],
				_menu.row_value(ROW + name) == _row_text(name)):
			return ""
	if not _expect("%s: the entry of no control's is kept: %s, the file %s" % [step, bindings, _file_bindings()],
			bindings.get("retired_action") == RETIRED["retired_action"] and _file_bindings() == bindings):
		return ""
	return outcome if await _rest(step) and _drive_labels(step) else ""


## K: a control added to a copy of the declaration, with its text, in a game of its own.
func _part_k() -> void:
	_main.queue_free()
	await _main.tree_exited
	var text := FileAccess.get_file_as_string(ProjectSettings.globalize_path(DECLARATION))
	var line := "\nhandbrake,driving,button,Space,a,,,\n"
	if not _expect("K: the declaration has the handbrake's row", text.contains(line)):
		return
	var declaration := _files.path_join("controls.csv")
	_write(declaration, text.replace(line, line + "probe_clutch,driving,axis,F13,,,,\n").to_utf8_buffer())
	var lines := FileAccess.get_file_as_string(ProjectSettings.globalize_path(TEXTS)).strip_edges(false, true) \
			.split("\n")
	lines.append("control.probe_clutch,\"Clutch\"")
	lines[0] += ",de"
	var german := {"settings.controls": "Steuerung", "control.horn": "Hupe", "control.axis.left_x.minus": "Links",
			"control.button.b": "Taste B", "control.fault_list": "Liste", "drive.hint": "Schließen [{fault_list}]"}
	for i in range(1, lines.size()):
		lines[i] += ",\"%s\"" % german.get(lines[i].get_slice(",", 0), "")
	var texts := _files.path_join("texts.csv")
	_write(texts, "\n".join(lines).to_utf8_buffer())
	_declared = _declaration(declaration)
	_store = load("res://settings.gd").new(_files.path_join("k.json"))
	_main = load("res://main.tscn").instantiate()
	_main.controls = load("res://controls.gd").new(declaration)
	_main.texts = load("res://texts.gd").new("en", texts)
	_main.settings = _store
	_main.replay_file = _files.path_join("replays/k.replay")
	add_child(_main)
	_menu = _main._menu
	_controls = _main.controls
	if not await _until("K: the drive behind the main menu runs", func() -> bool: return _tick() > 10) \
			or not await _to_page("K") or not _page_shows("K") or not _expect("K: the map and the page differ: %s"
			% [_unmatched()], _unmatched().is_empty()):
		return
	if not _expect("K: the clutch shows \"%s\" \"%s\" after the handbrake, under the first heading" % [
			_menu.row_title(ROW + "probe_clutch"), _menu.row_value(ROW + "probe_clutch")],
			_menu.row_title(ROW + "probe_clutch") == "Clutch" and _menu.row_value(ROW + "probe_clutch") == "F13 · none"
			and _menu.row_ids().find(ROW + "probe_clutch") == _menu.row_ids().find(ROW + "handbrake") + 1):
		return
	if not await _takes("K", "probe_clutch", _key(KEY_F14)) \
			or not await _takes("K", "probe_clutch", _stick(JOY_AXIS_LEFT_Y, 0.8)):
		return
	_store.set_value("game", "show_keys", false)
	_store.set_value("game", "language", "de")
	var said := [_menu.heading_text(), _menu.row_title(ROW + "horn"), _menu.row_value(ROW + "steer_left")]
	if not _expect("K: in the second language: %s" % [said], said == ["Steuerung", "Hupe", "A, Left · Links"]) \
			or not _page_shows("K: in the second language"):
		return
	await _frames(2)
	var help: Label = _main._help
	if not _expect("K: the hidden help and hints changed language", not help.visible
			and help.text.contains("Hupe [G · Taste\u00a0B]") and help.text.contains("Steer left [A, Left · Links]")
			and _main._task.text.contains("Liste [Tab · Start]") and _main.fault_list._hint.text == "Schließen [Tab · Start]"):
		return
	_store.set_value("game", "show_keys", true)
	_store.set_value("game", "language", "en")
	if not _expect("K: the help returned to English", help.visible and help.text.contains("Horn [G · B]")):
		return
	_press(_stick(JOY_AXIS_LEFT_Y, 0.56))
	var strength := Input.get_action_strength("probe_clutch")
	_release(_stick(JOY_AXIS_LEFT_Y, 0.0))
	if not _expect("K: the clutch at %s with the stick at 0.56" % strength, absf(strength - 0.5) < 1e-3) \
			or not await _rest("K"):
		return
	_main.queue_free()
	await _main.tree_exited
	_main = null
	InputMap.erase_action("probe_clutch")
	if await _ends("K"):
		_report.append("K: a control added to a copy of the declaration, with its title, has its action, its row and its changes, with no change to the page, which a second language relabels at once")


## N: a file saved before ignition and starter existed, then opened unchanged with today's declaration.
func _part_n() -> void:
	var old := PackedStringArray()
	for line in FileAccess.get_file_as_string(ProjectSettings.globalize_path(DECLARATION)).split("\n"):
		if line.get_slice(",", 0) not in ["ignition", "starter"]:
			old.append(line)
	var earlier := _files.path_join("n.csv")
	_write(earlier, "\n".join(old).to_utf8_buffer())
	for action: String in ["ignition", "starter"]:
		if InputMap.has_action(action):
			InputMap.action_erase_events(action)
	if not await _open_n("N1", earlier) or not await _takes("N1", "horn", _key(KEY_Y)) \
			or not await _takes("N1", "lights", _key(KEY_U)) \
			or not await _takes("N1", "look_right_shoulder", _pad(JOY_BUTTON_RIGHT_STICK)):
		return
	var before := FileAccess.get_file_as_bytes(_store.path)
	var copy := _files.path_join("n-before.json")
	_write(copy, before)
	if not _expect("N1: saved the earlier file", not before.is_empty() and FileAccess.get_file_as_bytes(copy) == before):
		return
	print("CONTROLS N1 saved ", before.size(), " bytes with the earlier declaration")
	_main.queue_free()
	await _main.tree_exited
	if not await _open_n("N2", DECLARATION) or not _expect("N2: opening left the file untouched",
			FileAccess.get_file_as_bytes(_store.path) == before):
		return
	var y := "horn keeps Y instead of the ignition default"
	var right := "look_right_shoulder keeps right_stick instead of the ignition default"
	var u := "lights keeps U instead of the starter default"
	if not _n_warnings([y, right, u]) or not _page_shows("N2"):
		return
	var help: String = _main._help.text.replace("\u00a0", " ")
	if not _expect("N2: the old choices, unbound ignition and starter on left stick only",
			_names("horn") == ["Y", "b"] and _names("lights") == ["U", "x"]
			and _names("look_right_shoulder") == ["B", "right_stick"] and _names("ignition") == []
			and _names("starter") == ["left_stick"] and _menu.row_value(ROW + "ignition") == "none · none"
			and help.contains("Ignition [none]") and help.contains("Starter (hold) [Left stick press]")
			and _conflicts().is_empty()) or not await _new_drive("N2"):
		return
	_press(_key(KEY_Y))
	if not await _until("N2: Y sounds the horn", func() -> bool: return _main.sim.horn()) \
			or not _expect("N2: Y leaves the ignition off", not _main.sim.ignition()):
		return
	_release(_key(KEY_Y))
	var lights: String = _main.sim.lights()
	await _tap(_key(KEY_U))
	if not await _until("N2: U changes the lights", func() -> bool: return _main.sim.lights() != lights):
		return
	_press(_pad(JOY_BUTTON_RIGHT_STICK))
	if not await _until("N2: right stick checks the shoulder", func() -> bool: return _main.sim.look() == 5) \
			or not _expect("N2: the ignition stays off and U did not try to start", not _main.sim.ignition()
			and _main._message.text == ""):
		return
	_release(_pad(JOY_BUTTON_RIGHT_STICK))
	_press(_pad(JOY_BUTTON_LEFT_STICK))
	if not await _until("N2: left stick tries to start", func() -> bool:
			return _main._message.text == "Switch on the ignition first."):
		return
	_release(_pad(JOY_BUTTON_LEFT_STICK))
	if not await _to_page("N2") or not await _refuses("N2", "ignition", _key(KEY_Y), "held",
			{"input": "Y", "action": _title("horn")}) \
			or not await _refuses("N2", "look_left_mirror", _pad(JOY_BUTTON_LEFT_STICK), "held",
			{"input": "Left stick press", "action": _title("starter")}):
		return
	if not await _takes("N2", "lights", _key(KEY_M)) or not _n_warnings([y, right]) \
			or not _expect("N2: freeing U restores it to the starter", _names("starter") == ["U", "left_stick"]) \
			or not await _takes("N2", "ignition", _key(KEY_J)) or not _n_warnings([right]) or not _page_shows("N2"):
		return
	var choices := {"horn": {"keys": ["Y"]}, "lights": {"keys": ["M"]},
			"look_right_shoulder": {"pad": "right_stick"}, "ignition": {"keys": ["J"]}}
	if not _expect("N2: exactly four choices saved", _file_bindings() == choices and _names("horn") == ["Y", "b"]
			and _names("ignition") == ["J"]):
		return
	var saved := _map()
	_main.queue_free()
	await _main.tree_exited
	if not await _open_n("N2 restart", DECLARATION) or not _expect("N2: complete map after restart",
			_map() == saved and _file_bindings() == choices) or not _n_warnings([right]) or not await _reset("N2"):
		return
	_main.queue_free()
	await _main.tree_exited
	_main = null
	if await _ends("N"):
		_report.append("N: the earlier file keeps Y, U and right stick, displaced defaults return when freed, rebind, restart and Defaults")


func _open_n(step: String, declaration: String) -> bool:
	_declared = _declaration(declaration)
	_store = load("res://settings.gd").new(_files.path_join("n.json"))
	_main = load("res://main.tscn").instantiate()
	_main.controls = load("res://controls.gd").new(declaration)
	_main.settings = _store
	_main.replay_file = _files.path_join("replays/n.replay")
	add_child(_main)
	_controls = _main.controls
	_menu = _main._menu
	return await _until(step + ": the drive behind the menu runs", func() -> bool: return _tick() > 2) \
			and await _to_page(step)


func _n_warnings(wanted: Array) -> bool:
	var read: Dictionary = _controls.resolved(_store.value("controls", "bindings"), _controls.reserved)
	return _expect("N2: expected displacement warnings %s, got %s" % [wanted, read["warnings"]], read["warnings"] == wanted)


## M: the player's own files are as they were before the run.
func _part_m() -> void:
	var now := _player_state()
	if _expect("M: the player's settings and replay files are as before (%s)" % [now.keys()], now == _player_files):
		_report.append("M: the player's own files untouched (%s)" % [_player_files.values().map(
				func(bytes) -> String: return "absent" if bytes == null else "%d bytes" % bytes.size())])


## The player's own files in Godot's folder for the user's data: their bytes, or null when absent.
func _player_state() -> Dictionary:
	var state := {}
	for name: String in ["settings.json", "settings.damaged.json", "settings.json.new", "replays/last.replay"]:
		var path := OS.get_user_data_dir().path_join(name)
		state[name] = FileAccess.get_file_as_bytes(path) if FileAccess.file_exists(path) else null
	return state


# The page: its steps with real keys, and what it must show.

## To the Controls page from wherever the game is: a drive, with the fault list open or not; the main or the pause menu;
## or the settings' list.
func _to_page(step: String) -> bool:
	for i in 2:
		if not _menu.visible:
			await _tap(_key(KEY_ESCAPE))
	for way: Array in [["main", "settings"], ["pause", "settings"], ["settings", "controls"]]:
		if _menu.screen == way[0] and not await _choose(step + ": to the Controls page", way[1]):
			return false
	return await _until(step + ": the Controls page opens", func() -> bool: return _menu.screen == PAGE)


## To a drive with no menu over it: the one under the pause menu goes on, and from the main menu a new one starts.
func _to_drive(step: String) -> bool:
	for i in 4:
		if _menu.screen == "main":
			return await _new_drive(step)
		if _menu.visible:
			await _tap(_key(KEY_ESCAPE))
	return await _until(step + ": a drive",
			func() -> bool: return not _menu.visible and _tick() > 0 and _main._car.visible)


## The page again: by Escape to the list, or by the row `row`, and Enter.
func _reopen(step: String, row := "") -> bool:
	if row == "":
		await _tap(_key(KEY_ESCAPE))
	elif not await _choose(step, row):
		return false
	return _expect(step + ": Escape and Back return to the list, on Controls", _menu.screen == "settings"
			and _menu.focused_id() == "controls") and await _to_page(step)


## Up or Down to the row `id` of the screen shown, then Enter.
func _choose(step: String, id: String) -> bool:
	var ids: Array = _menu.row_ids()
	if not _expect("%s: the row %s is there" % [step, id], ids.has(id)):
		return false
	var moves: int = ids.find(id) - ids.find(_menu.focused_id())
	var move := _key(KEY_DOWN if moves > 0 else KEY_UP)
	for i in absi(moves):
		_press(move)
		_release(move)
	await _frames(1)
	if not _expect("%s: the focus on %s" % [step, id], _menu.focused_id() == id):
		return false
	await _tap(_key(KEY_ENTER))
	return not _done


## Chooses the control `action`, which then listens, and says so.
func _listen(step: String, action: String) -> bool:
	if not await _choose(step, ROW + action):
		return false
	var text := "listening_axis" if _row(action)["kind"] == "axis" else "listening"
	return _expect("%s: %s listens, showing \"%s\" and the note \"%s\"" % [step, action, _menu.row_value(ROW + action),
			_menu.note_text()], _menu.listening() == ROW + action and _menu.row_value(ROW + action) == _said("press")
			and _menu.note_text() == _said(text, {"action": _title(action)}))


## `event`, given to `action` on the page, is taken.
func _takes(step: String, action: String, event: InputEvent) -> bool:
	if not await _listen(step, action):
		return false
	await _tap(event)
	return _took(step, action, event)


## `event` was taken for `action`: the row listens no more, holds the focus and shows the map; the map holds the input
## in place of the control's others of its kind; the store and the file hold its name, or nothing where it is the
## default.
func _took(step: String, action: String, event: InputEvent) -> bool:
	var row := _row(action)
	var part := "keys" if event is InputEventKey else "pad"
	var name: String = _controls.input_name(event)
	var entry = [name] if part == "keys" else name
	if entry == row[part]:
		entry = null
	var stored = _store.value("controls", "bindings").get(action, {}).get(part)
	var filed = _file_bindings().get(action, {}).get(part)
	var held: Array = _inputs()[action]["keys" if part == "keys" else "pads"]
	var shown: String = _menu.row_value(ROW + action)
	return _expect("%s: %s takes %s: the map %s, the store %s, the file %s, shown \"%s\"" % [step, action,
			_named(event), held, stored, filed, shown], held == [_named(event)] and stored == entry and filed == entry
			and shown == _row_text(action) and _menu.listening() == "" and _menu.focused_id() == ROW + action
			and _menu.note_text() == "")


## `event`, given to `action` on the page, is refused with the text `key`, whole, its places filled from `places`, and
## the page fits with that note; the row listens on, and Escape leaves it, with nothing changed.
func _refuses(step: String, action: String, event: InputEvent, key: String, places := {}) -> bool:
	var before := _kept()
	if not await _listen(step, action):
		return false
	await _tap(event)
	if not _refused(step, action, key, places) or not _expect(step + " changed something", _kept() == before) \
			or not await _page_fits(step):
		return false
	await _tap(_key(KEY_ESCAPE))
	return _left(step + ", then Escape", action, before)


func _refused(step: String, action: String, key: String, places: Dictionary) -> bool:
	return _expect("%s: refused: the note \"%s\", not \"%s\"" % [step, _menu.note_text(), _said(key, places)],
			_menu.note_text() == _said(key, places) and _menu.listening() == ROW + action
			and _plain_words(_menu.note_text()))


## The row `action` was left: it listens no more, holds the focus and shows its inputs, and all is as `before` (_kept).
func _left(step: String, action: String, before: Dictionary) -> bool:
	return _expect("%s: the row %s as it was (listening \"%s\", shown \"%s\")" % [step, action, _menu.listening(),
			_menu.row_value(ROW + action)], _menu.screen == PAGE and _menu.listening() == ""
			and _menu.focused_id() == ROW + action and _menu.note_text() == ""
			and _menu.row_value(ROW + action) == _row_text(action) and _kept() == before)


## Defaults on the page: every control is back, the page shows it, and the store and the file hold `kept` alone.
func _reset(step: String, kept := {}) -> bool:
	if not await _to_page(step) or not await _choose(step + ": Defaults", "defaults"):
		return false
	return _at_defaults(step + ": after Defaults", kept) and _page_shows(step + ": after Defaults")


## The page shows the declaration: each control's title, inputs (as they are, with no arrows to step them) and, where it
## is fixed, the reason, in their order, with its group's heading over the first; then Defaults and Back.
func _page_shows(step: String) -> bool:
	var ids: Array[String] = []
	var wrong: Array[String] = []
	var group := ""
	for row in _declared:
		var id: String = ROW + row["action"]
		ids.append(id)
		var section: String = _main.texts.text("control.group." + row["group"]) if row["group"] != group else ""
		group = row["group"]
		var reason: String = _main.texts.text("control.fixed." + row["fixed"]) if row["fixed"] != "" else ""
		var inputs := _row_text(row["action"])
		var shown := [_menu.row_section(id), _menu.row_title(id), _menu.row_value(id), _menu._values[id].text,
				_menu.row_detail(id)]
		var wanted := [section, _title(row["action"]), inputs, inputs, reason]
		if shown != wanted or not shown.all(_plain_words):
			wrong.append("%s shows %s, not %s" % [id, shown, wanted])
	ids.append_array(["defaults", "back"])
	return _expect("%s: the page \"%s\" with the rows %s; %s" % [step, _menu.heading_text(), _menu.row_ids(), wrong],
			_menu.screen == PAGE and _menu.heading_text() == _main.texts.text("settings.controls")
			and _menu.row_ids() == ids and wrong.is_empty())


## What the page's rows and the map's actions do not share, the engine's own actions left out but those of the rows.
func _unmatched() -> Array[String]:
	var wrong: Array[String] = []
	var rows: Array = _menu.row_ids()
	for action in InputMap.get_actions():
		if not _engine_actions.has(action) and not rows.has(ROW + action):
			wrong.append("%s has no row" % action)
	for id: String in rows:
		var action := id.trim_prefix(ROW)
		if id.begins_with(ROW) and (not InputMap.has_action(action) or action.begins_with("ui_") != _engine_actions.has(
				StringName(action))):
			wrong.append("the row %s has no action of its kind" % id)
	return wrong


## The page's text `key`, its places filled.
func _said(key: String, places := {}) -> String:
	return _main.texts.text("settings.controls." + key).format(places)


func _title(action: String) -> String:
	return _main.texts.text("control." + action)


## A text with no key of a text and no action's name in it.
func _plain_words(text: String) -> bool:
	return RegEx.create_from_string("\\b(control|settings)\\.[a-z]|\\bui_").search(text) == null


## An input as the page names it: a key by the engine's name, a gamepad's by its text.
func _text_of(event: InputEvent) -> String:
	if event is InputEventKey:
		return _named(event)
	var name: String = _controls.input_name(event)
	if event is InputEventJoypadMotion:
		return _main.texts.text("control.axis.%s.%s" % [name.left(-1), "plus" if name.ends_with("+") else "minus"])
	return _main.texts.text("control.button." + name)


## A control's inputs as its row shows them, from the map, each one's name with spaces that do not break.
func _row_text(action: String) -> String:
	var keys: Array[String] = []
	var pads: Array[String] = []
	for event: InputEvent in InputMap.action_get_events(action):
		(keys if event is InputEventKey else pads).append(_text_of(event).replace(" ", "\u00a0"))
	return "%s · %s" % [", ".join(PackedStringArray(keys)) if not keys.is_empty() else _said("none"),
			", ".join(PackedStringArray(pads)) if not pads.is_empty() else _said("none")]


# The controls: the map, the store and the file.

## The declaration's rows as the check reads them: by the header's names, its keys in a list, in_list true or false.
func _declaration(path: String) -> Array[Dictionary]:
	var rows: Array[Dictionary] = []
	var header := PackedStringArray()
	for line in FileAccess.get_file_as_string(ProjectSettings.globalize_path(path)).split("\n"):
		if line.begins_with("#") or line.strip_edges() == "":
			continue
		var cells := line.split(",")
		if header.is_empty():
			header = cells
			continue
		var row := {}
		for i in header.size():
			row[header[i]] = cells[i].strip_edges()
		row["keys"] = Array(String(row["keys"]).split(";", false))
		row["in_list"] = row["in_list"] == "yes"
		rows.append(row)
	return rows


func _row(action: String) -> Dictionary:
	for row in _declared:
		if row["action"] == action:
			return row
	return {}


## A control's default inputs, by name.
func _default_names(row: Dictionary) -> Array:
	return row["keys"] + ([row["pad"]] if row["pad"] != "" else [])


## A control's inputs of before the page, in the check's words.
func _before(action: String) -> Dictionary:
	var pad = BEFORE[action][1]
	var pads := []
	if pad is Array:
		pads.append(_named(_stick(pad[0], pad[1])))
	elif pad >= 0:
		pads.append(_named(_pad(pad)))
	return {"keys": BEFORE[action][0].map(func(code: int) -> String: return OS.get_keycode_string(code)), "pads": pads}


## Every control at its default: the game's hold the inputs the declaration gives them, the engine's own actions what
## they held when the game had started, and the store and the file the bindings `kept` alone.
func _at_defaults(step: String, kept := {}) -> bool:
	var wrong: Array[String] = []
	var map := _map()
	for row in _declared:
		var action: String = row["action"]
		var holds: bool = map.get(action) == _map_start.get(action) if action.begins_with("ui_") \
				else _names(action) == _default_names(row)
		if not holds:
			wrong.append("%s holds %s" % [action, _names(action)])
	var bindings := [_store.value("controls", "bindings"), _file_bindings()]
	return _expect("%s: not at the defaults: %s; the store and the file %s" % [step, wrong, bindings],
			wrong.is_empty() and bindings == [kept, kept])


## A control's inputs in the live map, by their names.
func _names(action: String) -> Array:
	return InputMap.action_get_events(action).map(func(event: InputEvent) -> String: return _controls.input_name(event))


## Every control's keys and gamepad inputs in the live map, in the check's own words (_named).
func _inputs() -> Dictionary:
	var inputs := {}
	for row in _declared:
		var held := {"keys": [], "pads": []}
		for event: InputEvent in InputMap.action_get_events(row["action"]):
			held["keys" if event is InputEventKey else "pads"].append(_named(event))
		inputs[row["action"]] = held
	return inputs


## The first control of the drive, in the declaration's order, that holds `input` (in the check's words) in the live
## map, those of `but` left out; "" when none does.
func _holder(input: String, but: Array[String]) -> String:
	for row in _declared:
		var action: String = row["action"]
		if action.begins_with("ui_") or but.has(action):
			continue
		for event: InputEvent in InputMap.action_get_events(action):
			if _named(event) == input:
				return action
	return ""


## The live map's conflicts: an input of two controls of the drive, and one of the open list's that a command of it has.
func _conflicts() -> Array[String]:
	var found: Array[String] = []
	var moves := {}
	for move in LIST_MOVES:
		for event: InputEvent in InputMap.action_get_events(move):
			moves[_named(event)] = move
	var holders := {}
	for row in _declared:
		var action: String = row["action"]
		if action.begins_with("ui_"):
			continue
		for event: InputEvent in InputMap.action_get_events(action):
			var input := _named(event)
			if holders.has(input):
				found.append("%s of %s and %s" % [input, holders[input], action])
			holders[input] = holders.get(input, action)
			if row["in_list"] and moves.has(input):
				found.append("%s of %s and the list's %s" % [input, action, moves[input]])
	return found


## The whole input map: every action's dead zone and events, the engine's own included.
func _map() -> Dictionary:
	var map := {}
	for action in InputMap.get_actions():
		map[String(action)] = [InputMap.action_get_deadzone(action)] + InputMap.action_get_events(action).map(_exactly)
	return map


## An event of the map, in full.
func _exactly(event: InputEvent) -> String:
	if event is InputEventKey:
		return "key %d, %d, %d with %d of %d" % [event.keycode, event.physical_keycode, event.key_label,
				event.get_modifiers_mask(), event.device]
	if event is InputEventJoypadButton:
		return "button %d of %d" % [event.button_index, event.device]
	if event is InputEventJoypadMotion:
		return "axis %d at %s of %d" % [event.axis, event.axis_value, event.device]
	return event.as_text()


## The bindings in the settings file, read fresh.
func _file_bindings() -> Dictionary:
	if not FileAccess.file_exists(_store.path):
		return {}
	var data = JSON.parse_string(FileAccess.get_file_as_string(_store.path))
	var page = data.get("controls") if data is Dictionary else null
	var bindings = page.get("bindings") if page is Dictionary else null
	return bindings if bindings is Dictionary else {}


## What a refusal must leave as it is: the store's bindings, the file's bytes and the map.
func _kept() -> Dictionary:
	var file := PackedByteArray()
	if FileAccess.file_exists(_store.path):
		file = FileAccess.get_file_as_bytes(_store.path)
	return {"store": _store.value("controls", "bindings"), "map": _map(), "file": file}


func _case(name: String, text: String) -> String:
	var file := _files.path_join("j").path_join(name).path_join("settings.json")
	_write(file, text.to_utf8_buffer())
	return file


func _write(path: String, bytes: PackedByteArray) -> void:
	DirAccess.make_dir_recursive_absolute(path.get_base_dir())
	var file := FileAccess.open(path, FileAccess.WRITE)
	if file != null:
		file.store_buffer(bytes)
		file.close()


# The drive.

## What the player's input gives the drive: `field` of main's reading, within a thousandth.
func _reads(step: String, field: String, wanted: float) -> bool:
	var got: float = _main._read_controls()[field]
	return _expect("%s: the %s is %.4f, not %.4f" % [step, field, got, wanted], absf(got - wanted) <= 1e-3)


## The drive's state shown: the tick, the car's pose, every fault, the finish, and the road users near (by identity).
func _drive_state() -> Dictionary:
	var sim: Node = _main.sim
	var faults := []
	for i in sim.fault_count():
		faults.append([sim.fault_kind(i), sim.fault_tick(i), sim.fault_tier(i), sim.fault_position(i)])
	var near: PackedFloat64Array = sim.vehicles_near()
	var vehicles := []
	for at in range(0, near.size(), 15):
		vehicles.append(Array(near.slice(at, at + 15)))
	vehicles.sort_custom(func(a: Array, b: Array) -> bool: return a[0] < b[0] or (a[0] == b[0] and a[1] < b[1]))
	return {"tick": sim.tick(), "position": sim.car_position(), "rotation": sim.car_rotation(), "faults": faults,
			"finished_at": sim.finished_at(), "vehicles": vehicles, "ignition": sim.ignition(),
			"engine": sim.engine_phase(), "lamps": sim.engine_lamps()}


## The drive stands: the tick read ten frames from now is the tick sixty frames after that.
func _stands(step: String) -> bool:
	await _ticks(10)
	var tick := _tick()
	await _ticks(60)
	return _expect("%s (tick %d, then %d)" % [step, tick, _tick()], _tick() == tick)


func _tick() -> int:
	return _main.sim.tick() if _main != null and _main.sim != null else -1


# The inputs: real events, and what the check holds.

## A key's event, as a keyboard gives it.
func _key(code: int) -> InputEventKey:
	var event := InputEventKey.new()
	event.keycode = code as Key
	event.physical_keycode = code as Key
	return event


func _pad(button: int, device := 0) -> InputEventJoypadButton:
	var event := InputEventJoypadButton.new()
	event.device = device
	event.button_index = button as JoyButton
	return event


func _stick(axis: int, value: float, device := 0) -> InputEventJoypadMotion:
	var event := InputEventJoypadMotion.new()
	event.device = device
	event.axis = axis as JoyAxis
	event.axis_value = value
	return event


## The same three as the input map holds them.
func _map_key(code: int) -> InputEventKey:
	var event := InputEventKey.new()
	event.physical_keycode = code as Key
	return event


func _map_pad(button: int) -> InputEventJoypadButton:
	return _pad(button, -1)


func _map_stick(axis: int, direction: float) -> InputEventJoypadMotion:
	return _stick(axis, direction, -1)


## An input in words: a key by its name, its modifiers left out; a gamepad's button or axis direction by its number.
func _named(event: InputEvent) -> String:
	if event is InputEventKey:
		return OS.get_keycode_string(event.physical_keycode if event.physical_keycode != KEY_NONE else event.keycode)
	if event is InputEventJoypadButton:
		return "button %d" % event.button_index
	if event is InputEventJoypadMotion:
		return "axis %d%s" % [event.axis, "+" if event.axis_value > 0.0 else "-"]
	return event.as_text()


## Which key, button or axis an event is about.
func _place(event: InputEvent) -> String:
	if event is InputEventKey:
		return "key %d" % event.physical_keycode
	if event is InputEventJoypadButton:
		return "button %d of %d" % [event.button_index, event.device]
	if event is InputEventJoypadMotion:
		return "axis %d of %d" % [event.axis, event.device]
	if event is InputEventMouseButton:
		return "mouse button %d" % event.button_index
	return event.as_text()


## Sends `input` pressed, a stick's at its value, and holds it.
func _press(input: InputEvent) -> void:
	var event: InputEvent = input.duplicate()
	if not event is InputEventJoypadMotion:
		event.pressed = true
	_held[_place(input)] = input
	_used[_place(input)] = input
	_send(event)


## Sends `input` released, a stick's at rest.
func _release(input: InputEvent) -> void:
	var event: InputEvent = input.duplicate()
	if event is InputEventJoypadMotion:
		event.axis_value = 0.0
	else:
		event.pressed = false
	_held.erase(_place(input))
	_send(event)


func _tap(input: InputEvent) -> void:
	_press(input)
	_release(input)
	await _frames(2)


## Gives Godot `event` and has it taken at once, so that no step waits for a frame to see what it did.
func _send(event: InputEvent) -> void:
	Input.parse_input_event(event)
	Input.flush_buffered_events()


## Lets go of every input the check still holds, by real events; then nothing the game reads is held, no key or button
## the check used is down, and no stick it moved is away from rest.
func _rest(step: String) -> bool:
	for input: InputEvent in _held.values():
		_release(input)
	await _frames(2)
	var found: Array[String] = []
	for row in _declared:
		var action: String = row["action"]
		if InputMap.has_action(action) and (Input.is_action_pressed(action)
				or Input.get_action_raw_strength(action) != 0.0):
			found.append(action)
	for input: InputEvent in _used.values():
		if (input is InputEventKey and Input.is_physical_key_pressed(input.physical_keycode)) \
				or (input is InputEventJoypadButton and Input.is_joy_button_pressed(input.device, input.button_index)) \
				or (input is InputEventJoypadMotion and Input.get_joy_axis(input.device, input.axis) != 0.0):
			found.append(_place(input))
	return _expect("%s: still held: %s" % [step, found], found.is_empty())


## The end of a part: nothing held, and the whole map as `map` has it, or as the game started with it.
func _ends(step: String, map := _map_start) -> bool:
	if not await _rest(step):
		return false
	var now := _map()
	var wrong: Array[String] = []
	for action: String in now.merged(map):
		if now.get(action) != map.get(action):
			wrong.append("%s holds %s, not %s" % [action, now.get(action), map.get(action)])
	return _expect("%s leaves the input map otherwise: %s" % [step, wrong], wrong.is_empty())


func _frames(count: int) -> void:
	for i in count:
		await get_tree().process_frame


## Waits `count` physics frames: about `count` ticks of the simulation, which runs on the clock.
func _ticks(count: int) -> void:
	for i in count:
		await get_tree().physics_frame


## Waits until `condition` holds, a physics frame at a time; after STEP_LIMIT frames the check fails, naming `step`.
func _until(step: String, condition: Callable) -> bool:
	return await _until_within(step, STEP_LIMIT, condition)


func _until_within(step: String, limit: int, condition: Callable) -> bool:
	for i in limit:
		if _done:
			return false
		if condition.call():
			return true
		await get_tree().physics_frame
	return _expect("%s: not reached in %d frames" % [step, limit], false)


## Fails the check, naming `step` and what the game shows, unless `ok`.
func _expect(step: String, ok: bool) -> bool:
	if not ok and not _done:
		_finish(false, "%s; %s" % [step, _shows()])
	return ok and not _done


## What the game shows, for a failure's message.
func _shows() -> String:
	if not is_instance_valid(_main) or not is_instance_valid(_menu):
		return "no main"
	return "screen \"%s\", focus \"%s\", listening \"%s\", note \"%s\", list %s, message \"%s\", exercise %s, tick %d" \
			% [_menu.screen, _menu.focused_id(), _menu.listening(), _menu.note_text(),
			"open" if _main.fault_list.visible else "closed", _main._message.text, _main.exercise, _tick()]


func _finish(ok: bool, detail: String) -> void:
	if _done:
		return
	_done = true
	print(("CONTROLS OK " if ok else "CONTROLS FAIL ") + detail)
	get_tree().quit(0 if ok else 1)
