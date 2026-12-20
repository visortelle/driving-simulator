# The fault list: what, when, why and the points of each fault of the attempt, from the simulation's fault
# records and the texts file. Arrow keys or a click select a fault (`selected` gives its place, for the map);
# Enter or a double click choose it (`chosen` gives its index, to replay the drive from a few seconds before).
extends PanelContainer

signal layout_changed
signal selected(index: int)
signal chosen(index: int)

const TIER_COLORS := {"yellow": Color("#b7860b"), "red": Color("#c0392b")}

var _title: Label
var _items: ItemList
var _why: Label
var _whys: Array[String] = []
var _hint: Label
var _longest := 0.0
var explanation_width := 0.0:
	set(value):
		explanation_width = value
		layout_changed.emit()


func _init() -> void:
	var box := VBoxContainer.new()
	add_child(box)
	_title = Label.new()
	_title.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	box.add_child(_title)
	_items = ItemList.new()
	_items.resized.connect(_reveal)
	# No search by typing: the game's letter keys (P, T, the switches) are not the list's.
	_items.allow_search = false
	_items.item_selected.connect(_on_selected)
	_items.item_activated.connect(func(index: int) -> void: chosen.emit(index))
	box.add_child(_items)
	_why = Label.new()
	_why.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_why.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	box.add_child(_why)
	_hint = Label.new()
	_hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	box.add_child(_hint)
	visible = false


## Main supplies the same control names as the help and the replay.
func set_hint(words: String) -> void:
	if words != _hint.text:
		_hint.text = words
		layout_changed.emit()


func _reveal() -> void:
	if _items.is_anything_selected():
		_items.ensure_current_is_visible()


## Keep the selected row together with its explanation. Only whole rows use the remaining height.
func fit(area: Rect2) -> void:
	var border := get_theme_stylebox("panel").get_minimum_size()
	var width := floorf(area.size.x - border.x)
	var row_border := _items.get_theme_stylebox("panel").get_minimum_size()
	var room := width - row_border.x - _items.get_v_scroll_bar().get_combined_minimum_size().x - 8
	var gaps := 3 * _title.get_parent_control().get_theme_constant("separation")
	var height := 0.0
	for point in range(17, 10, -1):
		# Reserve the widest row (measured once per opening), including a possible scroll bar.
		if point > 11 and ceilf(_longest * point / 17.0) > room:
			continue
		_items.add_theme_font_size_override("font_size", point)
		_items.max_text_lines = 2 if _longest * point / 17.0 > room else 1
		_title.add_theme_font_size_override("font_size", point + 1)
		_why.add_theme_font_size_override("font_size", point)
		_hint.add_theme_font_size_override("font_size", maxi(11, point - 2))
		_why.custom_minimum_size.x = minf(width, explanation_width) if explanation_width > 0 else width
		var fixed := border.y + gaps
		for label: Label in [_title, _why, _hint]:
			label.size = Vector2(_why.custom_minimum_size.x if label == _why else width, 0)
			label.update_minimum_size()
			label.size.y = label.get_minimum_size().y
			fixed += label.size.y
		var line := ceilf(_items.get_theme_font("font").get_height(point))
		var row := line * _items.max_text_lines + _items.get_theme_constant("v_separation") + 4
		var count := floori((area.size.y - fixed - row_border.y - 4) / row)
		if count < mini(3, maxi(1, item_count())) and point > 11:
			continue
		_items.custom_minimum_size.y = row_border.y + 4 + row * clampi(item_count(), 1, maxi(1, count))
		height = fixed + _items.custom_minimum_size.y
		break
	update_minimum_size()
	offset_left = area.position.x
	offset_right = area.end.x
	offset_top = area.end.y - height
	offset_bottom = area.end.y
	_reveal()


## Fills the list from the bridge `sim` with the texts `texts`, under the heading `heading`, and shows it.
func open(sim: Node, texts: RefCounted, heading: String) -> void:
	_items.clear()
	_whys.clear()
	_longest = 0.0
	var points := {"yellow": 0, "red": 0}
	var started: int = sim.attempt_started_at()
	for i in sim.fault_count():
		var kind: String = sim.fault_kind(i)
		var tier: String = sim.fault_tier(i)
		var score: int = sim.fault_points(i)
		points[tier] = points.get(tier, 0) + score
		var line: String = texts.text("drive.fault_one" if score == 1 else "drive.fault_many") % [
				texts.text("fault.%s.what" % kind), (sim.fault_tick(i) - started) / 60.0, score, texts.text("tier." + tier)]
		_longest = maxf(_longest, _items.get_theme_font("font").get_string_size(line, HORIZONTAL_ALIGNMENT_LEFT, -1, 17).x)
		_items.add_item(line)
		_items.set_item_custom_fg_color(i, TIER_COLORS.get(tier, Color.BLACK))
		var why: String = texts.text("fault.%s.why" % kind)
		var speeds: PackedFloat32Array = sim.fault_speeds_kmh(i)
		if speeds.size() == 2:
			why += "\n" + texts.contact_speeds(speeds)
		_whys.append(why)
	_title.text = texts.text("drive.list_title") % [heading, sim.fault_count(), points.yellow, points.red]
	visible = true
	if _items.item_count > 0:
		_items.select(0)
		_on_selected(0)
		_items.grab_focus()
	else:
		_why.text = texts.text("drive.no_faults")


func close() -> void:
	visible = false


func item_count() -> int:
	return _items.item_count


func item_text(index: int) -> String:
	return _items.get_item_text(index)


func _on_selected(index: int) -> void:
	_why.text = _whys[index]
	layout_changed.emit()
	selected.emit(index)
