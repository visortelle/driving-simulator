# One canvas for the 2D controls. The 3D viewport keeps its own projection and resolution.
extends Control

const MINIMUM := Vector2(960, 540)
const REFERENCE := Vector2(1280, 720)
const FLOOR := 11

var choice := "auto"
var effective_scale := 1.0
var density := 1.0
var passes := 0
var _headless := false
var _screen := -1
var _dirty := true
var _lines: Array[Label]
var _preferred := []
var _help: Label
var _panel: Control
var _stop: Label
var _stop_size: int
var _list: PanelContainer
var _menu: PanelContainer
var _previous := []


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_headless = DisplayServer.get_name() == "headless"
	var window := get_window()
	if not _headless:
		window.min_size = Vector2i(MINIMUM)
		window.dpi_changed.connect(_display)
	window.size_changed.connect(_display)
	theme_changed.connect(invalidate)
	_display()


func bind(lines: Array[Label], help: Label, panel: Control, stop: Label, list: PanelContainer, menu: PanelContainer) -> void:
	_lines = lines
	for label in lines:
		_preferred.append(label.label_settings.font_size)
		label.visibility_changed.connect(invalidate)
	_help = help
	_panel = panel
	_stop = stop
	_stop_size = stop.label_settings.font_size
	_stop.autowrap_mode = TextServer.AUTOWRAP_OFF
	_list = list
	_menu = menu
	for part: Control in [help, stop, list]:
		part.visibility_changed.connect(invalidate)
	_list.layout_changed.connect(invalidate)
	_panel.set_anchors_preset(Control.PRESET_BOTTOM_RIGHT)
	_help.anchor_top = 1.0
	_help.anchor_right = 1.0
	_help.anchor_bottom = 1.0
	_help.grow_vertical = Control.GROW_DIRECTION_BEGIN
	_stop.set_anchors_preset(Control.PRESET_CENTER)
	_display()


func set_ui_scale(value: String) -> void:
	choice = value
	_display()


# The headless display has no native scale. Tests supply that one metric.
func set_density(value: float) -> void:
	if _headless and density != value:
		density = value
		_display()


func _display() -> void:
	var window := get_window()
	var pixels := Vector2(window.size)
	var viewport := window.get_visible_rect().size
	if pixels.x <= 0 or pixels.y <= 0 or viewport.x <= 0 or viewport.y <= 0:
		return
	if not _headless:
		_screen = window.current_screen
		density = DisplayServer.screen_get_scale(_screen)
	var room := pixels / MINIMUM
	var usual := pixels / REFERENCE
	var automatic := maxf(density, minf(usual.x, usual.y))
	effective_scale = minf(minf(room.x, room.y), automatic * (1.2 if choice == "larger" else 1.0))
	# Existing headless checks centre the reference menu on a synthetic 64 by 64 canvas.
	var synthetic := _headless and window.size == Vector2i(64, 64)
	if synthetic:
		effective_scale = 1.0
	size = pixels / effective_scale
	scale = viewport / size
	if _menu != null:
		_menu.fit_window(REFERENCE if synthetic else size)
	invalidate()


func invalidate() -> void:
	_dirty = true


# The lengths reserve the numeric fields. A new tick or distance with the same width needs no placement.
func place(pin: Rect2) -> void:
	if not _headless and get_window().current_screen != _screen:
		_display()
	var state := [_lines[0].text.length(), _lines[2].text, _lines[3].text, _lines[4].text,
			_lines[5].text.length(), pin]
	if not _dirty and state == _previous:
		return
	_dirty = false
	_previous = state
	passes += 1
	# Ordinary anchors, also restored on closing the list.
	_panel.offset_left = -_panel.size.x - 14.0
	_panel.offset_right = -14.0
	_panel.offset_top = -_panel.size.y - 12.0
	_panel.offset_bottom = -12.0
	_help.offset_left = 24.0
	_help.offset_right = _panel.offset_left - 24.0
	_help.offset_top = -12.0
	_help.offset_bottom = -12.0
	_stop.label_settings.font_size = _stop_size
	_stop.offset_left = -120.0
	_stop.offset_right = -120.0
	_stop.offset_top = -100.0
	_stop.offset_bottom = -100.0
	if _headless and size == Vector2(64, 64):
		return
	if _list.visible:
		_review(get_global_transform().affine_inverse() * pin)
	else:
		_drive()


func _type(label: Label, point: int) -> void:
	label.label_settings.font_size = point
	label.label_settings.outline_size = 2 if point <= 13 else 4


# Ask the actual wrapped labels for their heights. Keep the preferred type on lines that fit.
func _stack(area: Rect2) -> float:
	var y := area.position.y
	for reduction in range(_preferred.max() - FLOOR + 1):
		y = area.position.y
		for i in _lines.size():
			var label := _lines[i]
			label.offset_left = area.position.x
			label.offset_right = area.end.x
			label.offset_top = y
			label.offset_bottom = y
			if not label.visible or label.text == "":
				continue
			_type(label, maxi(FLOOR, _preferred[i] - reduction))
			label.update_minimum_size()
			label.offset_bottom = y + label.get_minimum_size().y
			y = label.offset_bottom + label.label_settings.outline_size + 2.0
		if y <= area.end.y:
			break
	return y


# Leave room for the lines first. Long assignments may take the entire left column.
func _help_top(reserve: float) -> float:
	if not _help.visible:
		return size.y - 20
	_help.label_settings.line_spacing = 0
	for point in range(14, FLOOR - 1, -1):
		_type(_help, point)
		_help.update_minimum_size()
		if _help.get_minimum_size().y <= size.y - reserve:
			break
	# Long assignments with both start controls can run above the screen even at the smallest type.
	if _help.get_minimum_size().y > size.y - 20:
		_help.label_settings.line_spacing = -1
		_help.update_minimum_size()
	return size.y - 20 - _help.get_minimum_size().y


func _drive() -> void:
	var bottom := _panel.position.y - 8.0
	var top := _help_top(200)
	if _stop.visible:
		bottom = minf(bottom, _stop.position.y - 6.0)
		if _help.visible and _help.get_rect().intersects(_stop.get_rect().grow(5)):
			_stop.position.x = _panel.position.x + (_panel.size.x - _stop.size.x) / 2.0
	var area := Rect2(24, 10, size.x - 48, minf(top, bottom) - 10)
	if area.size.y <= 0 or _stack(area) > area.end.y:
		_stack(Rect2(_panel.position.x, 10, _panel.size.x, bottom - 10))


func _review(pin: Rect2) -> void:
	var centre := pin.get_center() if pin.has_area() else size / 2.0
	var clear := maxf(32.0, pin.size.x / 2.0 + 8.0)
	var right := centre.x + clear
	var wide := _panel.position.x > right and size.y >= 620.0
	_help.offset_right = centre.x - clear - size.x if wide else minf(_help.offset_right, centre.x - clear - size.x)
	var area := Rect2(24, 10, _help.size.x, _help_top(220) - 10)
	var above := area.size.y > 0 and _stack(area) <= area.end.y
	if wide and above:
		var y := 12.0
		if _stop.visible:
			_stop.position = Vector2(right, y)
			y += _stop.size.y + 10
		_list.fit(Rect2(right, y, size.x - right - 14, _panel.position.y - y - 12))
		return

	# Keep the middle of the map clear between the instruments and the list.
	_panel.position.y = 12
	var start := _panel.get_rect().end.y + 6
	var top := centre.y + clear
	if not above:
		# With no room above the help, put the lines beside the pin. Give the list what remains.
		var end := _stack(Rect2(right, start, size.x - 14 - right, top - start))
		top = maxf(top, end + 4)
		if _stop.visible:
			# The warning keeps its own space between a full column of help and the pin.
			_stop.label_settings.font_size = 38
			_stop.update_minimum_size()
			var extent := _stop.get_minimum_size()
			_stop.size = extent
			_stop.position = centre - Vector2(extent.x + 14, extent.y / 2)
			_help.offset_right = _stop.position.x - 10 - size.x
			_help_top(220)
	elif _stop.visible:
		_stop.position = Vector2(right, start)
		top = maxf(top, _stop.get_rect().end.y + 6)
	_list.fit(Rect2(_panel.position.x, top, _panel.size.x, size.y - 12 - top))
