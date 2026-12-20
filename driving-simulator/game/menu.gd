# The game's menu: one panel in the middle of the window that shows one screen at a time: a heading, a column of rows
# (each a button with its title and, under it, a line of detail when it has one; a row that holds a setting shows its
# value at its right, "< value >", over more lines when one is too short for it, with a level bar before it when it has
# a level; a row whose value the player does not step shows it plain, and the first of several may have a heading over
# it), a note when there is one, and the line of keys. The rows' area grows with its rows up to ROWS_HEIGHT (less where
# a long note needs the room) and scrolls beyond, keeping the row that holds the focus in view, its heading and its
# detail included; that row shows by its own background, and the panel's is opaque (the menu's theme). Up and Down or
# the D-pad move between the rows, Enter, Space, the gamepad's A or a click choose one (`chosen` gives its id), Left
# and Right or the D-pad's left and right step a row's value (`stepped`), and Escape or the gamepad's Back go one step
# back (`back`). A row can listen for an input (`listen`): the next key, button or stick is then given as `heard`, and
# does nothing else. While it is open it keeps every key and gamepad button from the game.
# It holds no text of its own and knows nothing of the simulation: game/main.gd fills its screens (the settings' screens
# through game/settings_menu.gd), lays a dark layer under it and acts on the choices.
extends PanelContainer

## A row was chosen: Enter, Space, the gamepad's A, or a click.
signal chosen(id: String)
## Escape or the gamepad's Back, while the menu is open.
signal back
## Left (-1) or Right (+1), from a key or a gamepad button, on a row that shows a value and not plain.
signal stepped(id: String, step: int)
## A row that listens heard `event`, and listens no more; null when it was left as it was, by Escape, the gamepad's Back
## or the mouse.
signal heard(id: String, event: InputEvent)

const WIDTH := 560.0
## Limit the list, leaving room for the rest of the screen and its margins.
const ROWS_HEIGHT := 440.0
## However long the note, the rows' area keeps the room for a row and its detail.
const ROWS_LEAST := 100.0
## The panel's margin on every side, the gap between its parts, and what it keeps clear at the top and the bottom of
## the game's window.
const MARGIN := 20
const GAP := 12
const WINDOW_EDGE := 20.0
## The row that holds the focus: this background over the row's own, with a light line along its foot, the colour of
## the engine's own focus line, which alone marked the row before.
const CHOSEN_BACKGROUND := Color("#3a6cc0")
const CHOSEN_LINE := Color(0.8, 0.8, 0.8)
## The panel's background, opaque: nothing of the drive behind shows through it, where it lies over the instrument
## cluster included.
const PANEL_BACKGROUND := Color(0.2, 0.2, 0.2)
## A row's level bar (a volume): its width, and its colours in the menu's own look.
const LEVEL_WIDTH := 160.0
const LEVEL_BACKGROUND := Color(0.12, 0.12, 0.12)
const LEVEL_FILL := CHOSEN_LINE
## A row that listens hears a stick or a trigger pushed past HEARD, more than a thumb at rest pushes it; it counts as
## let go once it is within AT_REST (both grade D, a design choice).
const HEARD := 0.5
const AT_REST := 0.2
## The screen shown, or "" while the menu is closed.
var screen := ""

var _window_height := 720.0
var _heading: Label
var _scroll: ScrollContainer
var _rows: VBoxContainer
var _note: Label
var _keys: Label
## Each row's id with its button, and with its detail's label where it has one, in the rows' order.
var _buttons := {}
var _details := {}
## Each row that shows a value: its label (the value's text in the meta "value") and, with a level, its bar.
var _values := {}
var _levels := {}
## Each row with a heading over it: the heading's label.
var _sections := {}
## The row that listens, or "", and whether it hears sticks and triggers.
var _listening := ""
var _hears_sticks := false
## The inputs that went down while a row listened, by _place, until each is let go: what is left of them is no one's.
var _settling := {}
## The line of keys of a screen that brings none of its own, and whether the screen shown brought its own.
var _default_keys := ""
var _own_keys := false


func _init() -> void:
	# Centred in the window and as large as what it shows: its anchors meet in the middle and it grows both ways.
	anchor_left = 0.5
	anchor_top = 0.5
	anchor_right = 0.5
	anchor_bottom = 0.5
	grow_horizontal = Control.GROW_DIRECTION_BOTH
	grow_vertical = Control.GROW_DIRECTION_BOTH
	custom_minimum_size = Vector2(WIDTH, 0)
	# The menu's look, in one place: its theme. Every button in the menu, on every screen, draws `focus_look` over its
	# own background while it holds the focus; the panel draws an opaque background.
	var focus_look := StyleBoxFlat.new()
	focus_look.bg_color = CHOSEN_BACKGROUND
	focus_look.border_color = CHOSEN_LINE
	focus_look.border_width_bottom = 2
	focus_look.set_corner_radius_all(3)
	var panel := StyleBoxFlat.new()
	panel.bg_color = PANEL_BACKGROUND
	panel.set_corner_radius_all(3)
	theme = Theme.new()
	theme.set_stylebox("focus", "Button", focus_look)
	theme.set_stylebox("panel", "PanelContainer", panel)
	# A row's level bar, so that it does not keep the engine's own look.
	for part: Array in [["background", LEVEL_BACKGROUND], ["fill", LEVEL_FILL]]:
		var look := StyleBoxFlat.new()
		look.bg_color = part[1]
		look.set_corner_radius_all(3)
		theme.set_stylebox(part[0], "ProgressBar", look)
	var margin := MarginContainer.new()
	for side in ["left", "top", "right", "bottom"]:
		margin.add_theme_constant_override("margin_" + side, MARGIN)
	add_child(margin)
	var box := VBoxContainer.new()
	box.add_theme_constant_override("separation", GAP)
	margin.add_child(box)
	_heading = Label.new()
	_heading.add_theme_font_size_override("font_size", 28)
	box.add_child(_heading)
	# Neither the area nor its scroll bar takes the focus (Godot's defaults), so it stays on the rows.
	_scroll = ScrollContainer.new()
	_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	box.add_child(_scroll)
	_rows = VBoxContainer.new()
	_rows.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_rows.add_theme_constant_override("separation", 6)
	_rows.minimum_size_changed.connect(_fit_rows)
	_scroll.add_child(_rows)
	_note = _wrapped_label(16)
	box.add_child(_note)
	_keys = _wrapped_label(14)
	box.add_child(_keys)
	for part: Control in [_heading, _note, _keys]:
		part.minimum_size_changed.connect(_fit_rows)
	visible = false


func _ready() -> void:
	# The rows' area follows the focus with the whole row that takes it, its button and its detail: the area's own
	# follow_focus would show the button alone.
	get_viewport().gui_focus_changed.connect(_show_row)
	_scroll.resized.connect(_keep_focus)
	_rows.sort_children.connect(_keep_focus)


func fit_window(available: Vector2) -> void:
	_window_height = available.y
	_fit_rows()


func _keep_focus() -> void:
	var holder := get_viewport().gui_get_focus_owner()
	if holder != null:
		_show_row(holder)


## Shows the screen `screen_name`: the heading, the rows (each {id, title, detail, value, level, plain, section}, all
## but id and title optional: a row with a value shows it at its right, to be stepped unless it is plain, and with a
## level from 0 to 1 a bar before it; a section is a heading over the row) with the focus on the row `focus_id` (or else
## the first), the note `note` under them when it is not empty, and the line of keys `keys` (or else the one
## set_keys_line gave).
func open(screen_name: String, heading: String, rows: Array[Dictionary], focus_id := "", note := "",
		keys := "") -> void:
	_listen_no_more()
	for child in _rows.get_children():
		# Out of the tree at once, freed later: the row chosen may be replaced while its own signal is delivered.
		_rows.remove_child(child)
		child.queue_free()
	_buttons.clear()
	_details.clear()
	_values.clear()
	_levels.clear()
	_sections.clear()
	_heading.text = heading
	_own_keys = keys != ""
	_keys.text = keys if _own_keys else _default_keys
	var order: Array[Button] = []
	for row: Dictionary in rows:
		var id: String = row["id"]
		# The row's heading, its button and its detail in one box, which the rows' area brings into view whole.
		var row_box := VBoxContainer.new()
		row_box.add_theme_constant_override("separation", 6)
		_rows.add_child(row_box)
		var section: String = row.get("section", "")
		if section != "":
			_sections[id] = Label.new()
			_sections[id].text = section
			_sections[id].add_theme_font_size_override("font_size", 18)
			_sections[id].add_theme_color_override("font_color", CHOSEN_LINE)
			row_box.add_child(_sections[id])
		var button := Button.new()
		button.text = row["title"]
		button.alignment = HORIZONTAL_ALIGNMENT_LEFT
		button.add_theme_font_size_override("font_size", 20)
		button.pressed.connect(func() -> void: chosen.emit(id))
		row_box.add_child(button)
		_buttons[id] = button
		order.append(button)
		if row.has("value"):
			_add_value(id, button, row)
		var detail: String = row.get("detail", "")
		if detail != "":
			var label := _wrapped_label(15)
			label.text = detail
			row_box.add_child(label)
			_details[id] = label
	# Up and Down move between the rows and stop at the ends; left, right, Tab and Shift+Tab keep the focus where it
	# is. So the focus never leaves the menu, and does not depend on the layout.
	for i in order.size():
		var button := order[i]
		button.focus_neighbor_top = button.get_path_to(order[maxi(i - 1, 0)])
		button.focus_neighbor_bottom = button.get_path_to(order[mini(i + 1, order.size() - 1)])
		for side in ["focus_neighbor_left", "focus_neighbor_right", "focus_next", "focus_previous"]:
			button.set(side, NodePath("."))
	_note.text = note
	_note.visible = note != ""
	_fit_rows()
	screen = screen_name
	visible = true
	_scroll.scroll_vertical = 0
	if not order.is_empty():
		var focus: Button = _buttons.get(focus_id, order[0])
		focus.grab_focus()
		_show_focus()


## Hides the menu. The focus leaves it when one of its rows held it, so that Space and the D-pad drive again; the
## focus of another control (the fault list's) is left alone.
func close() -> void:
	_listen_no_more()
	if is_inside_tree():
		var holder := get_viewport().gui_get_focus_owner()
		if holder != null and is_ancestor_of(holder):
			holder.release_focus()
	visible = false
	screen = ""


## The line of keys under every screen that brings none of its own.
func set_keys_line(text: String) -> void:
	_default_keys = text
	if not _own_keys:
		_keys.text = text


## Shows `value` (and the level, when the row has a bar and `level` is not negative) on the row `id` in place: the focus
## and the scroll stay.
func set_row(id: String, value: String, level := -1.0) -> void:
	if _values.has(id):
		_values[id].text = value if _values[id].get_meta("plain") else "< %s >" % value
		_values[id].set_meta("value", value)
	if _levels.has(id) and level >= 0.0:
		_levels[id].value = level


## The value the row `id` shows (without its arrows), or "".
func row_value(id: String) -> String:
	return _values[id].get_meta("value", "") if _values.has(id) else ""


## The level the row `id`'s bar shows, or -1 when it has none.
func row_level(id: String) -> float:
	return _levels[id].value if _levels.has(id) else -1.0


## Replaces the note under the rows; none when `text` is empty. A longer one may take room from the rows, so the focused
## one is brought into view again.
func set_note(text: String) -> void:
	_note.text = text
	_note.visible = text != ""
	_fit_rows()
	_show_focus()


## Has the row `id` listen for the next input, a key or a gamepad button, and with `sticks` a stick or a trigger too:
## `heard` gives it. Until then no input moves the menu or chooses a row.
func listen(id: String, sticks := false) -> void:
	_listening = id
	_hears_sticks = sticks


## The row that listens, or "".
func listening() -> String:
	return _listening


func heading_text() -> String:
	return _heading.text


func note_text() -> String:
	return _note.text if _note.visible else ""


func keys_text() -> String:
	return _keys.text


## The rows' ids, in their order.
func row_ids() -> Array[String]:
	var ids: Array[String] = []
	for id: String in _buttons:
		ids.append(id)
	return ids


func row_title(id: String) -> String:
	return _buttons[id].text if _buttons.has(id) else ""


func row_detail(id: String) -> String:
	return _details[id].text if _details.has(id) else ""


## The heading over the row `id`, or "".
func row_section(id: String) -> String:
	return _sections[id].text if _sections.has(id) else ""


## The id of the row that holds the focus, or "".
func focused_id() -> String:
	if not is_inside_tree():
		return ""
	var holder := get_viewport().gui_get_focus_owner()
	for id: String in _buttons:
		if _buttons[id] == holder:
			return id
	return ""


# Runs before the rows see an input. While a row listens, every input stops here: it is the one listened for, or it
# does nothing. And so does what is left of an input that went down meanwhile, after it was heard too: the repeats of a
# key that is held and the way of a stick back to rest, which would move the focus, as would the stick's other axis,
# pushed along with it. A key or a button pressed anew is its own input again.
func _input(event: InputEvent) -> void:
	var place := _place(event)
	if not visible or place == "":
		return
	var stick := event is InputEventJoypadMotion
	var down: bool = absf(event.axis_value) >= AT_REST if stick else event.is_pressed()
	var anew := down and not stick and not event.is_echo()
	if _listening == "" and (anew or not (_settling.has(place) or (stick and _stick_settles(event.device)))):
		_settling.erase(place)
		return
	if down:
		_settling[place] = true
	else:
		_settling.erase(place)
	get_viewport().set_input_as_handled()
	var left: bool = event.is_action_pressed("back") or (event is InputEventMouseButton and down)
	if _listening != "" and (left or anew or (stick and _hears_sticks and absf(event.axis_value) > HEARD)):
		var id := _listening
		_listening = ""
		heard.emit(id, null if left else event)


# While the menu is open, every key and gamepad button stops here: real events reach the open menu before the game
# (game/main.gd), so no key of the game acts behind it. It is marked handled after `back` was emitted, also when the
# handler closed the menu, so that the game does not take the same Escape for a new step.
func _unhandled_input(event: InputEvent) -> void:
	if not visible:
		return
	if event.is_action_pressed("back"):
		back.emit()
	if event is InputEventKey or event is InputEventJoypadButton:
		get_viewport().set_input_as_handled()


func _listen_no_more() -> void:
	_listening = ""
	_settling.clear()


## Which key, button, stick's axis or mouse button `event` is of; "" for any other event.
func _place(event: InputEvent) -> String:
	if event is InputEventKey:
		return "key %d" % (event.physical_keycode if event.physical_keycode != KEY_NONE else event.keycode)
	if event is InputEventJoypadButton:
		return "button %d of %d" % [event.button_index, event.device]
	if event is InputEventJoypadMotion:
		return "axis of %d, %d" % [event.device, event.axis]
	if event is InputEventMouseButton:
		return "mouse %d" % event.button_index
	return ""


## Whether a stick or a trigger of the gamepad `device` is still on its way back.
func _stick_settles(device: int) -> bool:
	return _settling.keys().any(func(place: String) -> bool: return place.begins_with("axis of %d," % device))


## The rows' area takes the rows' height, up to ROWS_HEIGHT and up to what the logical window
## leaves once the margins, the heading, the note, the keys and the gaps have their room, but never below ROWS_LEAST;
## called whenever one of those heights changes, also as wrapped lines find their places.
func _fit_rows() -> void:
	var others := 2.0 * MARGIN + 2.0 * GAP + _heading.get_combined_minimum_size().y \
			+ _keys.get_combined_minimum_size().y
	if _note.visible:
		others += _note.get_combined_minimum_size().y + GAP
	var room := clampf(floorf(_window_height) - 2.0 * WINDOW_EDGE - others, ROWS_LEAST, ROWS_HEIGHT)
	_scroll.custom_minimum_size.y = minf(_rows.get_combined_minimum_size().y, room)
	var height := others + _scroll.custom_minimum_size.y
	offset_top = -height / 2.0
	offset_bottom = height / 2.0


## Brings the focused row into view once the screen's new rows have their places. The rows' area follows the focus as
## it moves, but a row focused as its screen opens has no place yet. Godot places new rows while it processes a frame,
## after that frame's process_frame signal, so the second signal is the first sure to come after it.
func _show_focus() -> void:
	for i in 2:
		await get_tree().process_frame
	var holder := get_viewport().gui_get_focus_owner()
	if holder != null:
		_show_row(holder)


## Brings the row of `control` into view, with its heading and its detail, when `control` is one of the rows' buttons.
func _show_row(control: Control) -> void:
	if _rows.is_ancestor_of(control):
		# Keep scrolling in logical units. Rounding the transformed edges can lose a pixel.
		var row := control.get_parent_control().get_rect()
		if row.position.y < _scroll.scroll_vertical:
			_scroll.scroll_vertical = floori(row.position.y)
		elif row.end.y > _scroll.scroll_vertical + _scroll.size.y:
			_scroll.scroll_vertical = ceili(row.end.y - _scroll.size.y)


## The value at the right of the row `id`'s button: "< value >", or the value alone on a plain row, and before it a
## level bar when the row has a level. Neither takes the mouse or the focus; the value takes the title's colour, the
## focus's while the row holds it, so it reads as the title does. It keeps clear of the title: one too long for the
## room beside it takes more lines there, and the row grows with them (but not beside a bar, where it is short). Left
## and Right on the row step it, unless it is plain.
func _add_value(id: String, button: Button, row: Dictionary) -> void:
	var box := HBoxContainer.new()
	box.set_anchors_preset(Control.PRESET_FULL_RECT)
	box.offset_left = button.get_minimum_size().x + GAP
	box.offset_right = -12.0
	box.alignment = BoxContainer.ALIGNMENT_END
	box.add_theme_constant_override("separation", 12)
	box.mouse_filter = Control.MOUSE_FILTER_IGNORE
	button.add_child(box)
	if row.get("level", -1.0) >= 0.0:
		var level := ProgressBar.new()
		level.custom_minimum_size = Vector2(LEVEL_WIDTH, 10)
		level.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		level.show_percentage = false
		level.max_value = 1.0
		level.step = 0.0
		level.mouse_filter = Control.MOUSE_FILTER_IGNORE
		level.focus_mode = Control.FOCUS_NONE
		box.add_child(level)
		_levels[id] = level
	var label := Label.new()
	label.add_theme_font_size_override("font_size", 20)
	label.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	label.size_flags_vertical = Control.SIZE_FILL
	label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	if not _levels.has(id):
		label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		label.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
		label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		# A button does not grow with what it holds.
		label.minimum_size_changed.connect(func() -> void:
			button.custom_minimum_size.y = label.get_minimum_size().y \
					+ button.get_theme_stylebox("normal").get_minimum_size().y)
	box.add_child(label)
	_values[id] = label
	label.set_meta("plain", row.get("plain", false))
	set_row(id, row["value"], row.get("level", -1.0))
	var tint := func(focused: bool) -> void:
		label.add_theme_color_override("font_color", button.get_theme_color("font_focus_color" if focused
				else "font_color"))
	tint.call(false)
	button.focus_entered.connect(tint.bind(true))
	button.focus_exited.connect(tint.bind(false))
	if not row.get("plain", false):
		button.gui_input.connect(_step.bind(id, button))


## Left or Right on a value row, from a key or a gamepad button (a resting stick never steps): taken here, before the
## focus would move, and given as `stepped`.
func _step(event: InputEvent, id: String, button: Button) -> void:
	if not (event is InputEventKey or event is InputEventJoypadButton):
		return
	for pair: Array in [["ui_left", -1], ["ui_right", 1]]:
		if event.is_action_pressed(pair[0], true):
			button.accept_event()
			stepped.emit(id, pair[1])
			return


func _wrapped_label(size: int) -> Label:
	var label := Label.new()
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	# The scroll area gives details its remaining width after reserving the bar.
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	label.add_theme_font_size_override("font_size", size)
	return label
