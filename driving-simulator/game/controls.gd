# The game's controls (T-2231): what the player can do, and on which key and gamepad input. data/settings/controls.csv
# declares every control, one row each, and each is an action of the engine's input map. `bind` puts them into the map,
# on the inputs declared or on those the player gave them: the bindings, an object of the changed controls by action,
# which the store keeps (game/settings.gd). `change` works out what a key or a button given to a control makes of the
# bindings, by the rule that an input does one thing at a time (docs/driving-simulator/sim-game/controls.md). What the
# game shows of a control is read from the map, so that it is what works.
#
# Made by game/main.gd (or handed to it by a check), which binds at the start and after every change; the Controls page
# (game/controls_menu.gd) shows and changes the controls. It knows nothing of the simulation, of the menu or of where
# the bindings are kept.
extends RefCounted

const DECLARATION := "res://../data/settings/controls.csv"
## How far from rest a stick or a trigger begins to count; its strength grows from 0 there to 1 at its end. The game's
## value from before the player could change the controls, which gave no source (grade D, a design choice).
const DEADZONE := 0.12
## The engine's actions that move or choose in a focused list, as the open fault list is, or move the focus out of it.
const LIST_MOVES: Array[String] = ["ui_up", "ui_down", "ui_left", "ui_right", "ui_page_up", "ui_page_down", "ui_home",
		"ui_end", "ui_accept", "ui_select"]
## The device of an input in the map that every gamepad gives.
const EVERY_GAMEPAD := -1
## The gamepad's buttons and axes, by the names the declaration and the player's file use: the engine's, in small
## letters. After an axis's name, + or - says which way it is pushed.
const BUTTONS := {
	"a": JOY_BUTTON_A, "b": JOY_BUTTON_B, "x": JOY_BUTTON_X, "y": JOY_BUTTON_Y, "back": JOY_BUTTON_BACK,
	"guide": JOY_BUTTON_GUIDE, "start": JOY_BUTTON_START, "left_stick": JOY_BUTTON_LEFT_STICK,
	"right_stick": JOY_BUTTON_RIGHT_STICK, "left_shoulder": JOY_BUTTON_LEFT_SHOULDER,
	"right_shoulder": JOY_BUTTON_RIGHT_SHOULDER, "dpad_up": JOY_BUTTON_DPAD_UP, "dpad_down": JOY_BUTTON_DPAD_DOWN,
	"dpad_left": JOY_BUTTON_DPAD_LEFT, "dpad_right": JOY_BUTTON_DPAD_RIGHT, "misc1": JOY_BUTTON_MISC1,
	"paddle1": JOY_BUTTON_PADDLE1, "paddle2": JOY_BUTTON_PADDLE2, "paddle3": JOY_BUTTON_PADDLE3,
	"paddle4": JOY_BUTTON_PADDLE4, "touchpad": JOY_BUTTON_TOUCHPAD, "misc2": JOY_BUTTON_MISC2,
	"misc3": JOY_BUTTON_MISC3, "misc4": JOY_BUTTON_MISC4, "misc5": JOY_BUTTON_MISC5, "misc6": JOY_BUTTON_MISC6,
}
const AXES := {
	"left_x": JOY_AXIS_LEFT_X, "left_y": JOY_AXIS_LEFT_Y, "right_x": JOY_AXIS_RIGHT_X, "right_y": JOY_AXIS_RIGHT_Y,
	"trigger_left": JOY_AXIS_TRIGGER_LEFT, "trigger_right": JOY_AXIS_TRIGGER_RIGHT,
}

## The inputs of the open fault list, by name, each with the action of LIST_MOVES that holds it: read from the map by
## the first bind, and then for good.
var reserved := {}

## The declaration's rows, in order: {action, group, kind, keys, pad, pair, fixed, in_list}, keys a list of names and
## in_list true or false.
var _rows: Array[Dictionary] = []


func _init(declaration := DECLARATION) -> void:
	_read_declaration(declaration)


## The declared controls, in order, each as `action` gives it.
func actions() -> Array[Dictionary]:
	return _rows.duplicate(true)


## The declared control whose action is `name`, {action, group, kind, keys, pad, pair, fixed, in_list}: a copy; empty
## when the game has no such control.
func action(name: String) -> Dictionary:
	for row in _rows:
		if row["action"] == name:
			return row.duplicate(true)
	return {}


## Whether `event` presses a command that serves the open fault list.
func list_command(event: InputEvent) -> bool:
	for row in _rows:
		if row["in_list"] and event.is_action_pressed(row["action"]):
			return true
	return false


## Puts every control into the input map on the inputs `bindings` gives it, and lets go of each one whose inputs
## changed, so that a key held through the change holds nothing after it. The engine's own actions (ui_) keep what
## they have and gain the gamepad input declared for them where they lack it. With `warn`, what is wrong with the
## bindings goes to the log.
func bind(bindings: Dictionary, warn := false) -> void:
	for row in _rows:
		if _is_engines(row["action"]) and not InputMap.event_is_action(input_event(row["pad"]), row["action"]):
			InputMap.action_add_event(row["action"], input_event(row["pad"]))
	if not reserved.is_read_only():
		reserved = reserved_from_map()
		reserved.make_read_only()
	var wanted := resolved(bindings, reserved)
	for row in _rows:
		var name: String = row["action"]
		if _is_engines(name):
			continue
		if not InputMap.has_action(name):
			InputMap.add_action(name)
		if row["kind"] == "axis":
			InputMap.action_set_deadzone(name, DEADZONE)
		if input_names(name) == wanted["inputs"][name]:
			continue
		InputMap.action_erase_events(name)
		for input: String in wanted["inputs"][name]:
			InputMap.action_add_event(name, input_event(input))
		Input.action_release(name)
	if warn:
		for warning: String in wanted["warnings"]:
			push_warning("controls: " + warning)


## The inputs each control has under `bindings`, by name, its keys before its gamepad input: the player's where they
## are inputs a control of its kind takes, else the declared ones (of an engine's own action only the gamepad input is
## declared). And what is wrong with the bindings, a line each: what they hold that is not used, and the inputs that do
## two things at once, in the drive or in the open list, whose inputs are `list_inputs` (as `reserved`).
func resolved(bindings: Dictionary, list_inputs: Dictionary) -> Dictionary:
	var inputs := {}
	var assigned := {}
	var start_defaults := {}
	var warnings: Array[String] = []
	for row in _rows:
		var name: String = row["action"]
		var keys: Array = row["keys"]
		var pad: String = row["pad"]
		var chosen := []
		var entry = bindings.get(name, {})
		if not entry is Dictionary or (row["fixed"] != "" and not entry.is_empty()):
			warnings.append("%s cannot be %s: it keeps its inputs" % [name, entry])
			entry = {}
		if entry.has("keys"):
			var names = _key_names(entry["keys"])
			if names is Array:
				keys = names
				chosen.append_array(keys)
			else:
				warnings.append("%s cannot have the keys %s: it keeps its own" % [name, entry["keys"]])
		if entry.has("pad"):
			if _takes_pad(row["kind"], entry["pad"]):
				pad = entry["pad"]
				chosen.append(pad)
			else:
				warnings.append("%s cannot have the gamepad input %s: it keeps its own" % [name, entry["pad"]])
		inputs[name] = keys + ([pad] if pad != "" else [])
		for input: String in chosen:
			assigned[input] = assigned.get(input, name)
		if name in ["ignition", "starter"]:
			for input: String in inputs[name]:
				if not chosen.has(input):
					start_defaults[input] = name
	# A player may already have given another control a new default. Only an implicit input gives way.
	for input: String in start_defaults:
		if assigned.has(input):
			inputs[start_defaults[input]].erase(input)
			warnings.append("%s keeps %s instead of the %s default" % [assigned[input], input, start_defaults[input]])
	for name: String in bindings:
		if action(name).is_empty():
			warnings.append("the game has no control %s: its entry is kept, and does nothing" % name)
	var holders := {}
	for row in _rows:
		var name: String = row["action"]
		if _is_engines(name):
			continue
		for input: String in inputs[name]:
			if holders.has(input):
				warnings.append("%s does two things: %s and %s" % [input, holders[input], name])
			holders[input] = holders.get(input, name)
			if row["in_list"] and list_inputs.has(input):
				warnings.append("%s does two things in the open fault list: %s and %s" % [input, name,
						list_inputs[input]])
	return {"inputs": inputs, "warnings": warnings}


## What giving the input of `event` to the control `name` makes of `bindings`: {bindings, refused, input, holder}. A key
## takes the place of the control's keys, a gamepad input that of its gamepad input; a stick's way given to a control
## with a pair gives the pair the opposite way. `refused` says why it cannot be, and then `bindings` is as given:
## - unknown: the event has no name, or none a control of its kind takes;
## - fixed: the control cannot be changed;
## - held: the control `holder` of the drive has this `input` already;
## - held_pair: the same of the pair's new `input`;
## - held_list: the open fault list moves or chooses with this `input`, by the engine's action `holder`, and the control
##   serves that list.
func change(bindings: Dictionary, name: String, event: InputEvent) -> Dictionary:
	var row := action(name)
	var input := heard_name(event, row["kind"])
	if input == "":
		return _refused(bindings, "unknown")
	if row["fixed"] != "":
		return _refused(bindings, "fixed")
	var changed := bindings.duplicate(true)
	var brought := [[name, input, "held"]]
	if event is InputEventKey:
		_set_part(changed, row, "keys", [input])
	else:
		_set_part(changed, row, "pad", input)
	if event is InputEventJoypadMotion and row["pair"] != "":
		var opposite := input.left(-1) + ("-" if input.ends_with("+") else "+")
		_set_part(changed, action(row["pair"]), "pad", opposite)
		brought.append([row["pair"], opposite, "held_pair"])
	# Check the current map too, before the proposed assignment can displace an active default.
	var current: Dictionary = resolved(bindings, reserved)["inputs"]
	var inputs: Dictionary = resolved(changed, reserved)["inputs"]
	for part: Array in brought:
		for other in _rows:
			var holder: String = other["action"]
			if _is_engines(holder) or holder == name or (brought.size() == 2 and holder == row["pair"]):
				continue
			if current[holder].has(part[1]) or inputs[holder].has(part[1]):
				return _refused(bindings, part[2], part[1], holder)
	if row["in_list"] and reserved.has(input):
		return _refused(bindings, "held_list", input, reserved[input])
	return {"bindings": changed, "refused": "", "input": input, "holder": ""}


## What Defaults keeps of `bindings`: the entries of controls the game does not have.
func defaults(bindings: Dictionary) -> Dictionary:
	var kept := {}
	for name: String in bindings:
		if action(name).is_empty():
			kept[name] = bindings[name]
	return kept


## The inputs of LIST_MOVES in the map now, by name, each with the first action that holds it.
func reserved_from_map() -> Dictionary:
	var inputs := {}
	for move in LIST_MOVES:
		for input: String in input_names(move):
			inputs[input] = inputs.get(input, move)
	return inputs


## The names of the inputs the map holds for the action `name`.
func input_names(name: String) -> Array:
	return InputMap.action_get_events(name).map(input_name)


## The inputs of the action `name` in words, as its row shows them: its keys, then its gamepad inputs
## ("W, Up · Right trigger"). The spaces within an input's name do not break, so that a line ends between two inputs.
func input_text(name: String, texts: RefCounted) -> String:
	var keys := PackedStringArray()
	var pads := PackedStringArray()
	for event: InputEvent in InputMap.action_get_events(name):
		var words := name_text(input_name(event), texts).replace(" ", "\u00a0")
		if event is InputEventKey:
			keys.append(words)
		else:
			pads.append(words)
	var none: String = texts.text("settings.controls.none")
	return "%s · %s" % [", ".join(keys) if not keys.is_empty() else none,
			", ".join(pads) if not pads.is_empty() else none]


## The first input of the action `name` in words, a key before a gamepad's, for a line that says what to press.
func key_text(name: String, texts: RefCounted) -> String:
	var inputs := input_names(name)
	return name_text(inputs[0], texts) if not inputs.is_empty() else texts.text("settings.controls.none")


## The name of the input of `event` for a control of the kind `kind`: "" for a stick or a trigger on a button.
static func heard_name(event: InputEvent, kind: String) -> String:
	return "" if event is InputEventJoypadMotion and kind == "button" else input_name(event)


## The name of the input of `event`: a key's is the engine's, whatever is held with it; a gamepad button's; or the way a
## stick or a trigger is pushed ("left_x+"). "" for an input with no name.
static func input_name(event: InputEvent) -> String:
	if event is InputEventKey:
		return _key_name(event.physical_keycode if event.physical_keycode != KEY_NONE else event.keycode)
	if event is InputEventJoypadButton and BUTTONS.values().has(event.button_index):
		return BUTTONS.find_key(event.button_index)
	if event is InputEventJoypadMotion and AXES.values().has(event.axis):
		return AXES.find_key(event.axis) + ("-" if event.axis_value < 0.0 else "+")
	return ""


## The input named `name`, as the map holds it: the way back from `input_name`.
static func input_event(name: String) -> InputEvent:
	if BUTTONS.has(name):
		var button := InputEventJoypadButton.new()
		button.device = EVERY_GAMEPAD
		button.button_index = BUTTONS[name]
		return button
	if _is_way(name):
		var motion := InputEventJoypadMotion.new()
		motion.device = EVERY_GAMEPAD
		motion.axis = AXES[name.left(-1)]
		motion.axis_value = -1.0 if name.ends_with("-") else 1.0
		return motion
	var key := InputEventKey.new()
	key.physical_keycode = OS.find_keycode_from_string(name)
	return key


## The input named `name` in words: a key by the engine's name, a gamepad's input by its text.
static func name_text(name: String, texts: RefCounted) -> String:
	if BUTTONS.has(name):
		return texts.text("control.button." + name)
	if _is_way(name):
		return texts.text("control.axis.%s.%s" % [name.left(-1), "minus" if name.ends_with("-") else "plus"])
	return name


## Reads the declaration as game/settings.gd reads its description: columns by the header's names, the comment's lines
## and empty ones skipped.
func _read_declaration(declaration: String) -> void:
	var file := FileAccess.open(ProjectSettings.globalize_path(declaration), FileAccess.READ)
	if file == null:
		push_error("controls: cannot read " + declaration.get_file())
		return
	var header := PackedStringArray()
	while not file.eof_reached():
		var line := file.get_csv_line()
		if line[0].strip_edges() == "" or line[0].begins_with("#"):
			continue
		if header.is_empty():
			header = line
			continue
		if line.size() < header.size():
			continue
		var row := {}
		for i in header.size():
			row[header[i]] = line[i].strip_edges()
		row["keys"] = Array(String(row["keys"]).split(";", false))
		row["in_list"] = row["in_list"] == "yes"
		_rows.append(row)


## Whether the action `name` is the engine's own.
static func _is_engines(name: String) -> bool:
	return name.begins_with("ui_")


## Whether `name` is a way of a stick or a trigger.
static func _is_way(name: String) -> bool:
	return AXES.has(name.left(-1)) and (name.ends_with("+") or name.ends_with("-"))


## Whether `held` names a gamepad input that a control of the kind `kind` takes.
static func _takes_pad(kind: String, held) -> bool:
	return held is String and (BUTTONS.has(held) or (kind == "axis" and _is_way(held)))


## The engine's name of the key `code`; "" where that does not read back as the key, for a key together with others, and
## for the one code the engine gives every key it cannot tell.
static func _key_name(code: int) -> String:
	var name := OS.get_keycode_string(code as Key)
	if code == KEY_UNKNOWN or (code & KEY_MODIFIER_MASK) != 0 or OS.find_keycode_from_string(name) != code:
		return ""
	return name


## `held`, a control's keys as the player's file has them, by the engine's names, each once; null when it is no list of
## keys' names.
static func _key_names(held):
	if not held is Array:
		return null
	var names := []
	for each in held:
		var name := _key_name(OS.find_keycode_from_string(each)) if each is String else ""
		if name == "":
			return null
		if not names.has(name):
			names.append(name)
	return names


## Gives the control `row` the part `part` (keys or pad) in `bindings`. A part that is the declared one leaves its
## entry, and an empty entry leaves the bindings, so that a default changed later reaches the player.
static func _set_part(bindings: Dictionary, row: Dictionary, part: String, value) -> void:
	var entry = bindings.get(row["action"])
	if not entry is Dictionary:
		entry = {}
	entry[part] = value
	if value == row[part]:
		entry.erase(part)
	bindings[row["action"]] = entry
	if entry.is_empty():
		bindings.erase(row["action"])


static func _refused(bindings: Dictionary, why: String, input := "", holder := "") -> Dictionary:
	return {"bindings": bindings, "refused": why, "input": input, "holder": holder}
