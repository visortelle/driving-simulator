# T-2327. Share the real recording, tick/epoch waits and independent speed assertions with contact_details.
# See screen-checks.md for the two fixtures, the size table and the window runs.
extends "res://tests/contact_details.gd"

var _case := "geometry"
var _seed := 2327
var _run := ""
var _files := ""
var _menu: PanelContainer
var _errors := PackedStringArray()
var _where := ""
var _before := {}

const TABLE := "res://../../docs/driving-simulator/sim-game/settings.md"
const HEADER := "| Case | Pixels | Scale | Ratio | Reason | Source | Date |"
var _sizes := []
var _pictures := false
var _answers := {}
var _row := {}
var _random := RandomNumberGenerator.new()
var _smallest := 10000.0
var _checks := 0
var _contacts := 0
var _fonts := {}


class Dial extends "res://instruments.gd":
	var calls := []

	func _draw() -> void:
		calls.clear()
		super._draw()

	func _text(centre: Vector2, words: String, point: int, color: Color) -> void:
		calls.append([centre, words, point])
		super._text(centre, words, point, color)


func _ready() -> void:
	if not LocalHome.inside():
		_fail(LocalHome.outside())
		return
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--run-dir="):
			_run = arg.trim_prefix("--run-dir=").simplify_path()
		elif arg.begins_with("--case="):
			_case = arg.trim_prefix("--case=")
		elif arg.begins_with("--seed="):
			_seed = arg.trim_prefix("--seed=").to_int()
	var checks := ProjectSettings.globalize_path("res://../local/checks").simplify_path()
	_files = _run.path_join("files")
	if _run.get_base_dir() != checks or not DirAccess.dir_exists_absolute(_run) \
			or DirAccess.open(checks).is_link(_run.get_file()) or DirAccess.make_dir_absolute(_files) != OK:
		_fail("give --run-dir a fresh folder under local/checks")
		return
	for input in ["contact.txt", "district-contact.replay", "after_a_fault.replay"]:
		if DirAccess.open(_run).is_link(input) or not FileAccess.file_exists(_run.path_join(input)):
			_fail("missing or linked " + input)
			return
	if not _read_contact(_run.path_join("contact.txt")):
		return
	_before = _player_files()
	if not _read_sizes():
		return
	if not _pictures:
		get_window().size = _sizes[0].pixels
	_main = load("res://main.tscn").instantiate()
	_main.replay_file = _files.path_join("test.replay")
	_main._instruments = Dial.new()
	add_child(_main)
	_sim = _main.sim
	_menu = _main._menu
	_list = _main.fault_list
	if _sim == null:
		_fail(_main.failure)
		return
	var success := await _regressions() if _case == "regressions" else await _matrix()
	if not success:
		_fail("incomplete walk")
		return
	if _player_files() != _before:
		_issue("player files changed")
	if not _errors.is_empty():
		_fail("%d errors" % _errors.size())
		return
	print("SCREEN SIZES OK ", _case, " ", _sizes.size(), " sizes ", _answers.size(), " pictures seed=", _seed)
	get_tree().quit(0)


func _player_files() -> Dictionary:
	var files := {}
	for name in ["settings.json", "settings.damaged.json", "settings.json.new", "replays/last.replay"]:
		var path := "user://".path_join(name)
		if FileAccess.file_exists(path):
			files[name] = [FileAccess.get_sha256(path), FileAccess.get_modified_time(path)]
	return files


func _fail(reason: String) -> bool:
	print("SCREEN SIZES FAIL ", _case, " seed=", _seed, " ", _where, " ", reason)
	get_tree().quit(1)
	return false


func _issue(reason: String) -> void:
	var prefix := "%s %s seed=%d epoch=%d tick=%d " % [_where, get_window().size, _seed, _sim.epoch(), _sim.tick()]
	if _errors.size() < 30:
		print("SCREEN SIZES ", prefix, reason)
	_errors.append(prefix + reason)


func _frames(count := 5) -> void:
	for i in count:
		await get_tree().process_frame


func _inside(name: String, rect: Rect2, clip: Rect2) -> void:
	if not rect.has_area() or not clip.grow(0.1).encloses(rect):
		_issue("%s %s outside %s" % [name, rect, clip])


func _apart(a: String, first: Rect2, b: String, second: Rect2) -> void:
	if first.intersects(second):
		_issue("%s %s overlaps %s %s" % [a, first, b, second])


func _bindings() -> Dictionary:
	var bindings := {}
	for row: Dictionary in _main.controls.actions():
		if row.fixed == "":
			bindings[row.action] = {"keys": ["On-screen keyboard"],
					"pad": "trigger_right-" if row.kind == "axis" else "right_stick"}
	bindings.look_right_shoulder["keys"] = range(1, 36).map(func(i: int): return "F%d" % i)
	return bindings


func _load_contact() -> bool:
	if not _main.start_exercise("district", "res://tests/district_contact.toml"):
		return _fail(_main.failure)
	_sim.pause()
	var error: String = _sim.play_replay(_run.path_join("district-contact.replay"))
	if error != "":
		return _fail(error)
	if not await _jump("load", 0):
		return false
	if _case != "regressions" and not await _walk("loaded recording"):
		return false
	_sim.play_from(_end, _sim.epoch())
	if not await _jump("end", _end):
		return false
	_units("kmh")
	if not await _open() or not _check_contact(_end, "kmh"):
		return false
	_list.chosen.emit(0)
	_sim.pause()
	if not await _jump("row", _contact - 180):
		return false
	_sim.play_from(_contact, _sim.epoch())
	return await _jump("contact", _contact)


func _regressions() -> bool:
	_where = "bay_forwards"
	if not _main.start_exercise("bay_forwards"):
		return _fail(_main.failure)
	await _frames()
	var window := get_viewport().get_visible_rect()
	var goal: Label = _main._goal
	if window.size != Vector2(960, 540) or not goal.visible or not _main._help.visible:
		return _fail("expected goal and help at the minimum")
	_inside("goal", goal.get_global_rect(), window)
	_inside("last goal glyph", goal.get_global_transform() * goal.get_character_bounds(goal.text.length() - 1), window)
	_where = "contact"
	if not await _load_contact() or not await _open() or not _check_contact(_contact, "kmh"):
		return false
	await _frames()
	_inside("fault panel", _list.get_global_rect(), window)
	_apart("fault panel", _list.get_global_rect(), "help", _main._help.get_global_rect())
	_apart("fault panel", _list.get_global_rect(), "cluster", _main._instruments.get_global_rect())
	_main._close_fault_list()
	_sim.pause()
	_where = "Controls"
	_main._settings_menu.open_page("controls", "action:accelerate")
	_main._controls_menu.chosen("action:accelerate")
	for state in ["listening", "refused"]:
		if state == "refused":
			_main._controls_menu.heard("action:accelerate", _main.Controls.input_event("G"))
		await _frames()
		if _menu.listening() != "action:accelerate" or _menu.note_text() == "":
			return _fail("lost listening or note")
		var parts := {"heading": _menu._heading, "footer": _menu._keys, "note": _menu._note,
				"row": get_viewport().gui_get_focus_owner()}
		for part in parts:
			_inside(state + " " + part, parts[part].get_global_rect(), window)
	_where = "Graphics"
	_main._settings_menu.open_page("graphics")
	if not _menu.row_ids().has("ui_scale"):
		_issue("missing Interface size row")
	if not _main._settings_engine.read().has("ui_scale"):
		_issue("missing Interface size reading")
	return true


# No second dimension table. Validate both the row itself and the coverage of the whole set.
func _table(text: String) -> Array:
	var section := text.split(HEADER)
	if section.size() != 2:
		return []
	var lines := section[1].strip_edges().get_slice("\n\n", 0).split("\n")
	if lines.size() != 14:
		return []
	var ids := {}
	var sizes := {}
	var ratios := {}
	var rows := []
	var date := RegEx.new()
	date.compile("^20[0-9]{2}-[0-9]{2}-[0-9]{2}$")
	for line in lines.slice(1):
		var cells := line.split("|")
		if cells.size() != 9 or cells[0] != "" or cells[-1] != "":
			return []
		for i in range(1, 8):
			cells[i] = cells[i].strip_edges()
			if cells[i].is_empty():
				return []
		var id := cells[1]
		var pixels := cells[2].split("x")
		var aspect := cells[4].split(":")
		if ids.has(id) or sizes.has(cells[2]) or pixels.size() != 2 or aspect.size() != 2 \
				or cells[3] not in ["1", "2"] or date.search(cells[7]) == null:
			return []
		for number in pixels + aspect:
			if not number.is_valid_int() or number.to_int() <= 0:
				return []
		var dim := Vector2i(pixels[0].to_int(), pixels[1].to_int())
		if dim.x < 960 or dim.y < 540 or dim.x * aspect[1].to_int() != dim.y * aspect[0].to_int():
			return []
		ids[id] = dim
		sizes[cells[2]] = true
		ratios[cells[4]] = ratios.get(cells[4], 0) + 1
		rows.append({"id": id, "pixels": dim, "density": cells[3].to_float()})
	if ratios != {"16:9": 5, "16:10": 2, "4:3": 1, "3:2": 1, "64:27": 1, "21:9": 1, "20:9": 2} \
			or ids.get("minimum") != Vector2i(960, 540) or ids.get("reference") != Vector2i(1280, 720) \
			or ids.get("density") != ids.reference * 2:
		return []
	for row in rows:
		if (row.density == 2.0) != (row.id == "density"):
			return []
	return rows


func _read_sizes() -> bool:
	var text := FileAccess.get_file_as_string(ProjectSettings.globalize_path(TABLE))
	var rows := _table(text)
	if rows.is_empty():
		return _fail("invalid Settings table")
	var line := text.get_slice(HEADER, 1).split("\n")[2]
	for invalid in [text.replace(line + "\n", ""), text.replace("| laptop |", "| minimum |"),
			text.replace("960x540", "960x550"), text.replace("960x540", "unknown"), text.replace("2026-", "x-")]:
		if not _table(invalid).is_empty():
			return _fail("accepted a damaged table")
	for row in rows:
		if _case == "geometry" or (_case == "matrix" and row.id != "density") \
				or (_case == "one" and row.id == "reference") or (_case == "two" and row.id == "density") \
				or (_case == "regressions" and row.id == "minimum"):
			_sizes.append(row)
	_pictures = _case in ["matrix", "one", "two"]
	if _sizes.is_empty() or _pictures == (DisplayServer.get_name() == "headless"):
		return _fail("unknown case or wrong display")
	_random.seed = _seed
	return true


func _settled() -> bool:
	var previous := []
	var matches := 0
	for frame in 60:
		await get_tree().process_frame
		var now := [_main._ui.passes, _main._ui.size, _menu.get_global_rect(), _menu._scroll.size,
				_menu._scroll.scroll_vertical, _list.get_global_rect(), _list._why.get_global_rect(),
				_main._help.get_global_rect(), _main._goal.get_global_rect()]
		matches = matches + 1 if previous == now else 0
		if matches >= 3:
			return true
		previous = now
	return _fail("layout did not settle: %s" % [previous])


func _resize(row: Dictionary, choice: String) -> bool:
	_row = row
	var wanted: Vector2i = row.pixels
	get_window().size = wanted
	if not _pictures:
		_main._ui.set_density(row.density)
	if _main.settings.value("graphics", "ui_scale") != choice:
		_main.settings.set_value("graphics", "ui_scale", choice)
	var deadline := Time.get_ticks_msec() + 4000
	while get_window().size != wanted or get_viewport().get_visible_rect().size != Vector2(wanted):
		await get_tree().process_frame
		if Time.get_ticks_msec() > deadline:
			return _fail("wanted %s, window %s viewport %s" % [wanted, get_window().size, get_viewport().get_visible_rect()])
	if not await _settled():
		return false
	var d: float = _main._ui.density
	if _case != "matrix" and not is_equal_approx(d, row.density):
		return _fail("wrong density %s vs %s" % [d, row.density])
	var room := minf(wanted.x / 960.0, wanted.y / 540.0)
	var base := maxf(d, minf(wanted.x / 1280.0, wanted.y / 720.0))
	var factor := minf(room, base * (1.2 if choice == "larger" else 1.0))
	var ui: Control = _main._ui
	if not ui.scale.is_equal_approx(Vector2.ONE * factor) or not ui.get_global_rect().is_equal_approx(
			get_viewport().get_visible_rect()) or _main._settings_engine.read().ui_scale != choice:
		return _fail("expected %s at %s, got %s %s" % [wanted, factor, ui.scale, ui.get_global_rect()])
	return true


func _camera() -> void:
	var size := get_viewport().get_visible_rect().size
	var left := Vector2(0, size.y / 2)
	var right := Vector2(size.x, left.y)
	var fields := []
	for i in 2:
		var camera: Camera3D = _main._cameras[i]
		var angle := rad_to_deg(camera.project_ray_normal(left).angle_to(camera.project_ray_normal(right)))
		var vertical := 70.0 if i == 0 else 75.0
		var expected := rad_to_deg(2.0 * atan(tan(deg_to_rad(vertical / 2.0)) * size.aspect()))
		if camera.projection != Camera3D.PROJECTION_PERSPECTIVE or camera.keep_aspect != Camera3D.KEEP_HEIGHT \
				or camera.fov != vertical or absf(angle - expected) > 0.1:
			_issue("camera %d: %s vs %s" % [i, angle, expected])
		fields.append("%.2f" % angle)
	var top: Camera3D = _main._cameras[2]
	var span := top.project_position(left, 1.0).distance_to(top.project_position(right, 1.0))
	if top.projection != Camera3D.PROJECTION_ORTHOGONAL or top.keep_aspect != Camera3D.KEEP_HEIGHT \
			or absf(span - top.size * size.aspect()) > 0.01:
		_issue("top camera span %s" % span)
	print("FIELD ", _row.id, " ", _row.pixels, " viewport=", size, " density=", _main._ui.density,
			" ", _main._ui.choice, " scale=", _main._ui.scale.x, " perspective KEEP_HEIGHT 70/75 ",
			fields, " orthographic KEEP_HEIGHT ", top.size, " span=%.2f" % span)


# Collect actual rectangles in the viewport. Only rows outside the focus may scroll away.
func _clip(control: Control) -> Rect2:
	var clip := get_viewport().get_visible_rect()
	var parent := control.get_parent_control()
	while parent != null:
		if parent.clip_contents:
			clip = clip.intersection(parent.get_global_rect())
		parent = parent.get_parent_control()
	return clip


func _occupy(regions: Dictionary, name: String, rect: Rect2) -> void:
	for other: String in regions:
		_apart(name, rect, other, regions[other])
	regions[name] = rect


func _control(regions: Dictionary, name: String, control: Control) -> Rect2:
	if not control.is_visible_in_tree():
		_issue("hidden " + name)
	var rect := control.get_global_rect()
	_inside(name, rect, _clip(control))
	_occupy(regions, name, rect)
	return rect


func _type(name: String, control: Control, font: Font, point: int, words: String) -> void:
	var factor := control.get_global_transform().get_scale().abs()
	var physical := point * minf(factor.x, factor.y)
	if _row.pixels.x >= 960 and _row.pixels.y >= 540:
		_smallest = minf(_smallest, physical)
	if physical < 10.999 and _row.pixels.x >= 960 and _row.pixels.y >= 540:
		_issue("%s %.2fpx at %s" % [name, physical, control.get_global_rect()])
	var key := str(font.get_instance_id(), "/", point, "/", words)
	if _fonts.has(key):
		return
	_fonts[key] = true
	var line := TextLine.new()
	line.add_string(words.replace("\n", " "), font, point)
	var server := TextServerManager.get_primary_interface()
	for glyph in server.shaped_text_get_glyphs(line.get_rid()):
		if glyph.index == 0 or not glyph.font_rid.is_valid():
			_issue("%s missing glyph %s" % [name, words.substr(glyph.start, 1)])


func _label(regions: Dictionary, name: String, label: Label) -> int:
	var rect := _control(regions, name, label)
	var font := label.get_theme_font("font")
	var point := label.get_theme_font_size("font_size")
	var outline := label.get_theme_constant("outline_size")
	if label.label_settings != null:
		point = label.label_settings.font_size
		outline = label.label_settings.outline_size
		if label.label_settings.font != null:
			font = label.label_settings.font
	_type(name, label, font, point, label.text)
	if label.text == "" or label.get_visible_line_count() != label.get_line_count() or label.lines_skipped != 0 \
			or label.text_overrun_behavior != TextServer.OVERRUN_NO_TRIMMING or label.visible_ratio < 1:
		_issue("%s clipped or empty at %s (%d/%d)" % [name, rect, label.get_visible_line_count(), label.get_line_count()])
	var bands := {}
	var glyphs := Rect2()
	for i in label.text.length():
		if label.text[i] in [" ", "\n", "\u00a0", "\t"]:
			continue
		var glyph := label.get_character_bounds(i)
		if not glyph.has_area():
			_issue("%s missing character %d '%s' at %s" % [name, i, label.text[i], rect])
			continue
		bands[roundi(glyph.position.y)] = true
		glyphs = glyphs.merge(glyph) if glyphs.has_area() else glyph
	# Label reports each glyph's advance and line height. Include the stroke outside that box.
	var transform := label.get_global_transform()
	_inside("%s %.2fpx" % [name, point * transform.get_scale().y], transform * glyphs, rect.grow(1.0))
	var ink := transform * glyphs.grow(outline * 0.5)
	_inside(name + " outline", ink, _clip(label))
	if not rect.encloses(ink):
		regions.erase(name)
		_occupy(regions, name, rect.merge(ink))
	return bands.size()


func _menu_geometry() -> void:
	var panel := _control({}, _menu.screen, _menu)
	var parts := {}
	_label(parts, "heading", _menu._heading)
	if _menu._note.visible:
		_label(parts, "note", _menu._note)
	_label(parts, "keys", _menu._keys)
	var scroll := _control(parts, "rows", _menu._scroll)
	for key in parts:
		_inside(key, parts[key], panel)
	var bar: VScrollBar = _menu._scroll.get_v_scroll_bar()
	if bar.visible:
		scroll.end.x = bar.get_global_rect().position.x
	var id: String = _menu.focused_id()
	var button: Button = _menu._buttons[id]
	var box := button.get_parent_control().get_global_rect()
	_inside(id, box, scroll)
	var row := {}
	for pair in [[_menu._sections, "section"], [_menu._details, "detail"]]:
		if pair[0].has(id):
			_label(row, id + " " + pair[1], pair[0][id])
	var bounds := _control(row, id, button)
	for key in row:
		_inside(key, row[key], box)
	var font := button.get_theme_font("font")
	var point := button.get_theme_font_size("font_size")
	_type(id, button, font, point, button.text)
	var style := button.get_theme_stylebox("normal")
	var extent := font.get_string_size(button.text, HORIZONTAL_ALIGNMENT_LEFT, -1, point)
	var origin := Vector2(style.get_margin(SIDE_LEFT), (button.size.y - extent.y) / 2)
	var inside := {"title": button.get_global_transform() * Rect2(origin, extent)}
	if _menu._values.has(id):
		_label(inside, "value", _menu._values[id])
	if _menu._levels.has(id):
		_control(inside, "level", _menu._levels[id])
	for key in inside:
		_inside(id + " " + key, inside[key], bounds)


func _fault_geometry(regions: Dictionary) -> int:
	var panel := _control(regions, "fault panel", _list)
	var parts := {}
	_label(parts, "fault title", _list._title)
	var lines := _label(parts, "explanation", _list._why)
	_label(parts, "hint", _list._hint)
	var items: ItemList = _list._items
	var visible := _control(parts, "items", items)
	for key in parts:
		_inside(key, parts[key], panel)
	if items.item_count == 0:
		return lines
	var i: int = _main._list_index
	if items.get_selected_items() != PackedInt32Array([i]) or not items.has_focus():
		_issue("selection or focus lost")
	var scrollbar := items.get_v_scroll_bar()
	if scrollbar.visible:
		visible.end.x = scrollbar.get_global_rect().position.x
	var style := items.get_theme_stylebox("panel")
	var row := items.get_item_rect(i)
	row.position += style.get_offset() - Vector2(0, scrollbar.value)
	var font := items.get_theme_font("font")
	var point := items.get_theme_font_size("font_size")
	var words := items.get_item_text(i)
	_type("selected fault", items, font, point, words)
	var extent := font.get_string_size(words, HORIZONTAL_ALIGNMENT_LEFT, -1, point)
	var drawn := Rect2(row.position, extent)
	var transform := items.get_global_transform()
	_inside("selected " + words, transform * row, visible)
	_inside(words, transform * drawn, visible)
	_inside(words, transform * drawn, transform * row)
	if items.get_h_scroll_bar().visible:
		_issue("horizontal fault scroll " + words)
	var camera: Camera3D = _main._cameras[2]
	var mark: MeshInstance3D = _main._ground._marks[i]
	var centre := camera.unproject_position(mark.global_position)
	var radius: float = get_viewport().get_visible_rect().size.y * mark.mesh.top_radius / camera.size
	var pin := Rect2(centre, Vector2.ZERO).grow(radius + 2.0)
	_inside("pin", pin, get_viewport().get_visible_rect())
	_occupy(regions, "pin", pin)
	return lines


func _dial_geometry(regions: Dictionary) -> void:
	var dial: Dial = _main._instruments
	var panel := _control(regions, "cluster", dial)
	var font := dial.get_theme_default_font()
	var captions := []
	for call in dial.calls:
		var centre: Vector2 = call[0]
		var words: String = call[1]
		var point: int = call[2]
		_type("dial " + words, dial, font, point, words)
		var baseline := centre.y + (font.get_ascent(point) - font.get_descent(point)) / 2.0
		var extent := font.get_string_size(words, HORIZONTAL_ALIGNMENT_LEFT, -1, point)
		var rect := Rect2(Vector2(centre.x - extent.x / 2, baseline - font.get_ascent(point)), extent)
		_inside("dial " + words, dial.get_global_transform() * rect, panel.intersection(_clip(dial)))
		if extent.x > 120:
			_issue("instrument text wider than drawing width: " + words)
		captions.append([point, words])
	var divisor := 1.609344 if dial.unit == "mph" else 1.0
	if not captions.has([30, str(roundi(absf(_sim.speed_kmh()) / divisor))]) or not captions.has([11, dial.unit_name]) \
			or (_sim.speed_limit_kmh() > 0 and not captions.has([22, str(roundi(_sim.speed_limit_kmh() / divisor))])):
		_issue("missing speed, unit or limit: %s" % [captions])
	for entry in dial.SELECTOR:
		if not captions.has([20, entry]):
			_issue("missing selector " + entry)
	for lamp in dial.LAMPS:
		if not captions.has([11, lamp[1]]):
			_issue("missing lamp " + lamp[1])


func _drive_geometry() -> int:
	var regions := {}
	var controls := {"hud": _main._hud, "task": _main._task, "goal": _main._goal, "message": _main._message,
			"look": _main._switches, "instruction": _main._instruction, "help": _main._help, "STOP": _main._stop_sign}
	for name in controls:
		var label: Label = controls[name]
		if label.visible and label.text != "":
			_label(regions, name, label)
	if not regions.has("hud") or not regions.has("task") or regions.has("help") != _main.settings.value("game", "show_keys") \
			or regions.has("goal") != _main.settings.value("game", "show_goal") \
			or regions.has("instruction") != (_main._route_next.key != "") \
			or regions.has("STOP") != (_sim.stop_signal_at() >= 0 and _sim.finished_at() < 0) \
			or regions.has("look") != (_sim.look() != 0 and _main.settings.value("game", "show_look")):
		_issue("wrong drive content: %s" % [regions.keys()])
	if _main._practice_rules and not _main._task.text.ends_with(_main.texts.text("drive.practice_rules") % _sim.rules_id()):
		_issue("missing practice reminder")
	_dial_geometry(regions)
	return _fault_geometry(regions) if _list.visible else 0


# Hold a state while the real window, display metrics and player choice change around it.
func _walk(state: String, picture := "", minimum_only := false) -> bool:
	if _pictures and picture == "":
		return true
	var selection: int = _main._list_index
	var markers: Array = _main._ground._marks.duplicate()
	var focus := get_viewport().gui_get_focus_owner()
	var started := Time.get_ticks_usec()
	var passes: int = _main._ui.passes
	for row in _sizes:
		if minimum_only and row.id != "minimum":
			continue
		for option in ["auto", "larger"]:
			_where = "%s %s %s %sx" % [state, row.id, option, row.density]
			if not await _resize(row, option):
				return false
			if _menu.visible:
				if state == "graphics":
					_main._settings_menu.open_page("graphics", "ui_scale")
					if not await _settled():
						return false
				if not await _rows(state):
					return false
			else:
				if _list.visible and (selection != _main._list_index or markers != _main._ground._marks \
						or focus != get_viewport().gui_get_focus_owner()):
					return _fail("list changed while resizing")
				var lines := _drive_geometry()
				if state in ["bay_forwards", "district_route"]:
					_camera()
				if state.begins_with("contact-"):
					if (_sim.replay_end() >= 0) != state.begins_with("contact-replay") \
							or not _check_contact(_contact, state.get_slice("-", 2)) or not await _three_lines(lines):
						return false
			if picture != "" and (option == "auto" or state == "graphics"):
				var shot: String = picture + ("-" + option if state == "graphics" else "")
				if not _picture_state(shot):
					return _fail("unexpected state for " + shot)
				if _pictures and not await _capture(shot):
					return false
			_checks += 1
			if not _errors.is_empty():
				return false
	print("WALK ", state, " checks=", _checks, " passes=", _main._ui.passes - passes,
			" elapsed_us=", Time.get_ticks_usec() - started)
	return true


func _rows(state: String) -> bool:
	var original: String = _menu.focused_id()
	var screen := state
	if state in ["game", "graphics", "sound", "controls"]:
		screen = "settings." + state
	if state == "backup":
		screen = "settings.sound"
	if state in ["listening", "refusal", "long controls"]:
		screen = "settings.controls"
	if _menu.screen != screen:
		return _fail("expected " + screen + ", got " + _menu.screen)
	if original == "":
		return _fail("no focused button")
	if _menu.listening() != "" or _pictures:
		_menu_geometry()
		return true
	for id in _menu.row_ids():
		_menu._buttons[id].grab_focus()
		await _frames(2)
		if _menu.focused_id() != id:
			return _fail("lost focus on " + id)
		_menu_geometry()
	_menu._buttons[original].grab_focus()
	if state == "graphics":
		await _frames()
		var old: String = _main._ui.choice
		var point: Vector2 = _menu._buttons.ui_scale.get_global_rect().get_center()
		for pressed in [true, false]:
			var click := InputEventMouseButton.new()
			click.button_index = MOUSE_BUTTON_LEFT
			click.pressed = pressed
			click.position = point
			click.global_position = point
			get_viewport().push_input(click, true)
		if not await _settled() or _main._ui.choice == old or _menu.focused_id() != "ui_scale":
			return _fail("pointer missed scaled Graphics row %s" % point)
		_menu_geometry()
		await _tap(_main.Controls.input_event("Enter"))
		if _main._ui.choice != old:
			return _fail("Enter did not cycle back %s %s %s" % [old,_menu.focused_id(),_main._ui.choice])
	return true


func _tap(event: InputEvent) -> void:
	for down in [true, false]:
		var copy: InputEvent = event.duplicate()
		if event is InputEventKey:
			copy = InputEventKey.new()
			copy.keycode = event.physical_keycode
			copy.physical_keycode = event.physical_keycode
		else:
			copy.device = 0
		copy.pressed = down
		Input.parse_input_event(copy)
		Input.flush_buffered_events()
	await _frames()


func _menus() -> bool:
	_main._open_main_menu()
	if not await _walk("main", "main"):
		return false
	_main._open_mode_menu()
	if not await _walk("mode"):
		return false
	_main._open_vehicle_menu()
	if not await _walk("vehicle"):
		return false
	_main._open_pause()
	if not await _walk("pause"):
		return false
	_main._settings_menu.open_list()
	if not await _walk("settings"):
		return false
	for page in _main.settings.pages():
		_main._settings_menu.open_page(page, "ui_scale" if page == "graphics" else "")
		if not await _walk(page, "graphics" if page == "graphics" else ""):
			return false
		if page == "graphics" and not _pictures:
			for input in ["dpad_left", "dpad_right", "a", "Space"]:
				await _tap(_main.Controls.input_event(input))
				var wanted := "auto" if input in ["dpad_left", "a"] else "larger"
				if _main._ui.choice != wanted:
					return _fail(input + " did not set " + wanted)
				_menu_geometry()
	if not _pictures and not await _long_note():
		return false
	_main._settings_menu.open_page("controls", "action:accelerate")
	await _tap(_main.Controls.input_event("Enter"))
	if _menu.listening() == "" or not await _walk("listening"):
		return _fail("not listening")
	var listening: String = _menu.note_text()
	await _tap(_main.Controls.input_event("G"))
	if _menu.listening() == "" or listening == _menu.note_text() or not await _walk("refusal", "refused"):
		return _fail("missing refusal")
	await _tap(_main.Controls.input_event("Escape"))
	if not _pictures:
		_menu._buttons["action:ignition"].grab_focus()
		await _tap(_main.Controls.input_event("Enter"))
		await _tap(_main.Controls.input_event("misc1"))
		if not _main.controls.input_names("ignition").has("misc1"):
			return _fail("could not free the right stick press")
		var id := "action:look_right_shoulder"
		_menu._buttons[id].grab_focus()
		for input in ["right_stick", "Kp Multiply", "MediaPrevious"]:
			await _tap(_main.Controls.input_event("Enter"))
			await _tap(_main.Controls.input_event(input))
			if not _main.controls.input_names("look_right_shoulder").has(input):
				return _fail("missing assignment " + input)
			_menu_geometry()
		_main.settings.set_value("controls", "bindings", _bindings())
		_main._settings_menu.open_page("controls", id)
		if not await _walk("long controls"):
			return false
		_main.settings.reset_page("controls")
	_menu.close()
	return true


# The longest sound note after a failed backup, through the same file path as the settings check.
func _long_note() -> bool:
	var path := _files.path_join("settings.json")
	var damaged := FileAccess.open(path, FileAccess.WRITE)
	if damaged == null or DirAccess.make_dir_absolute(_files.path_join("settings.damaged.json")) != OK:
		return _fail("backup fixture")
	damaged.store_string("invalid json")
	damaged.close()
	var inside := FileAccess.open(_files.path_join("settings.damaged.json/inside.txt"), FileAccess.WRITE)
	if inside == null:
		return _fail("backup directory")
	inside.store_string("in use")
	inside.close()
	var screen: RefCounted = _main._settings_menu
	screen.store = _main.Settings.new(path)
	screen.open_page("sound")
	if screen.store.message != "settings.message.not_backed_up" or not _menu.note_text().contains(screen.message_text()):
		return _fail("missing failed-backup message")
	var success := await _walk("backup")
	screen.store = _main.settings
	return success


func _hold() -> bool:
	_sim.pause()
	var error: String = _sim.save_replay(_files.path_join("held.replay"))
	if error != "":
		return _fail(error)
	return await _until("paused state drawn", func(): return _sim.tick() == _main._to_tick and _sim.epoch() == _main._to_epoch)


func _start(key: String) -> bool:
	_main.autopilot = null
	if not _main.start_exercise(key):
		return _fail(_main.failure)
	return await _until("start " + key, func(): return _main.exercise == key and _main._car.visible and _sim.tick() >= 1)


func _exercises() -> bool:
	var exercises := 0
	for mode in _main.modes.all():
		for key in mode.exercises:
			exercises += 1
			if not await _start(key) or not await _hold():
				return false
			if not await _walk(key, "parking" if key == "bay_forwards" else ""):
				return false
			if key == "free":
				_main._open_fault_list(_main.texts.text("drive.so_far"))
				if _list.item_count() != 0 or not await _walk("empty list"):
					return _fail("empty list")
				_main._close_fault_list()
			if key == "district_route" and not _main._instruction.visible:
				return _fail("missing direction")
	if exercises != 9:
		return _fail("expected nine exercises")
	_main.settings.set_value("controls", "bindings", {"look_right_shoulder": {"keys": ["Kp Multiply"], "pad": "right_stick"},
			"save_replay": {"keys": []}})
	_sim.resume()
	await _main.drive_off()
	_main.autopilot = {"throttle": 0.6, "brake": 0.0, "steer": 0.0, "handbrake": false, "look": 3}
	if not await _until("moving", func(): return _sim.speed_kmh() > 5 and _sim.look() == 3):
		return false
	var passes: int = _main._ui.passes
	var tick: int = _sim.tick()
	var started := Time.get_ticks_usec()
	if not await _until("moving sample", func(): return _sim.tick() >= tick + 30):
		return false
	print("LAYOUT moving ticks=", _sim.tick() - tick, " passes=", _main._ui.passes - passes,
			" elapsed_us=", Time.get_ticks_usec() - started)
	if not await _hold() or not _check_bindings() or not await _walk("moving route", "route"):
		return false
	_main.settings.set_value("game", "show_keys", false)
	if not await _walk("hidden help"):
		return false
	_main.settings.reset_page("game")
	_main.settings.reset_page("controls")
	return true


func _stop_review() -> bool:
	if not await _start("emergency_stop"):
		return false
	await _main.drive_off()
	var until := Time.get_ticks_msec() + 25000
	while not _main._stop_sign.visible:
		_main.autopilot = {"throttle": 0.6 if _sim.speed_kmh() < 44.0 else 0.05, "brake": 0.0,
				"steer": 0.0, "handbrake": false}
		await get_tree().physics_frame
		if Time.get_ticks_msec() > until:
			return _fail("missing STOP")
	var tick: int = _sim.stop_signal_at()
	if not await _hold() or _sim.fault_count() == 0 or _sim.fault_kind(0) != "observation_moving_off":
		return _fail("missing move-off")
	if not await _walk("STOP"):
		return false
	_main._open_fault_list(_main.texts.text("drive.so_far"))
	if not _main._stop_sign.visible or not await _walk("STOP and list", "stop"):
		return false
	if not _pictures:
		_main.settings.set_value("controls", "bindings", _bindings())
		if not await _settled() or not _check_bindings() or not await _walk("STOP with long assignments", "", true):
			return false
		_main.settings.reset_page("controls")
	var epoch: int = _sim.epoch()
	_list.chosen.emit(0)
	if not await _until("early fault", func(): return _sim.epoch() > epoch and _sim.replay_end() > 0):
		return false
	if _main._stop_sign.visible or _list.visible:
		return _fail("warning survived jump")
	if not await _until("replayed STOP", func(): return _sim.stop_signal_at() >= 0):
		return false
	if tick != _sim.stop_signal_at() or not _main._stop_sign.visible:
		return _fail("signal changed")
	return true


func _multiple() -> bool:
	if not await _start("parallel"):
		return false
	_sim.pause()
	var error: String = _sim.play_replay(_run.path_join("after_a_fault.replay"))
	if error != "" or not await _until("start shortened recording", func(): return _sim.replay_start() == 1600):
		return _fail("parallel " + error)
	_sim.play_from(1900, _sim.epoch())
	if not await _until("end of parallel", func(): return _sim.tick() == 1900):
		return false
	_main._open_fault_list(_main.texts.text("drive.so_far"))
	if _list.item_count() != 3 or not _list._hint.text.contains("no longer") or not await _walk("unavailable"):
		return _fail("expected unavailable lead")
	for index in [1, 2, 1]:
		_list._items.select(index)
		_list._items.item_selected.emit(index)
		if not _list._hint.text.contains("%d s" % (index + 1)):
			return _fail("lead for row %d" % index)
		if index == 1 and not _pictures and not await _walk("two-second lead"):
			return false
		if index == 2 and not await _walk("full lead"):
			return false
	if not await _walk("multiple", "multiple"):
		return false
	_list.chosen.emit(1)
	_sim.pause()
	if not await _until("shortened", func(): return _sim.tick() == 1600 and not _main._watching.is_empty()):
		return false
	if not _main._message.text.contains("2 s") or not await _walk("shortened replay"):
		return _fail("missing shortened replay message")
	return true


func _entry(action: String) -> String:
	var keys := PackedStringArray()
	var buttons := PackedStringArray()
	for event in InputMap.action_get_events(action):
		var name: String = _main.Controls.name_text(_main.Controls.input_name(event), _main.texts)
		var group := keys if event is InputEventKey else buttons
		group.append(name.replace(" ", "\u00a0"))
	var none: String = _main.texts.text("settings.controls.none")
	var words := ", ".join(keys + buttons)
	if keys.size() + buttons.size() > 1:
		words = "%s · %s" % [none if keys.is_empty() else ", ".join(keys), none if buttons.is_empty() else ", ".join(buttons)]
	return "%s [%s]" % [_main.texts.text("control." + action), none if words == "" else words]


func _check_bindings() -> bool:
	var start := 0
	for row in _main.controls.actions():
		if row.action.begins_with("ui_") or row.action == "exercise_number":
			continue
		var words := _entry(row.action)
		var at: int = _main._help.text.find(words, start)
		if at < 0:
			return _fail("help omits " + words)
		start = at + words.length()
	if not _main._task.text.contains(_entry("fault_list")) or (_sim.replay_end() >= 0 \
			and not _main._hud.text.contains(_entry("take_over"))):
		return _fail("list or take-over binding")
	return true


func _three_lines(lines: int) -> bool:
	var label: Label = _list._why
	if label.get_line_count() != lines:
		return _fail("natural contact line count disagrees with visible glyphs")
	var content := label.text
	var width := label.size.x
	if lines != 3:
		# Use the production placement path. Keep the same window and selection.
		var font := label.get_theme_font("font")
		var point := label.get_theme_font_size("font_size")
		var speed_width := font.get_string_size(content.get_slice("\n", 1), HORIZONTAL_ALIGNMENT_LEFT, -1, point).x
		_list.explanation_width = ceilf(speed_width * 1.15)
		if not await _settled():
			return false
		lines = _drive_geometry()
	if lines != 3 or label.get_line_count() != 3 or label.text != content or _sim.tick() != _contact:
		return _fail("expected three glyph bands at %s: %s (%d)" % [label.get_global_rect(), content, lines])
	_contacts += 1
	if _list.explanation_width > 0:
		_list.explanation_width = 0.0
		if not await _settled() or not is_equal_approx(label.size.x, width):
			return _fail("natural contact width not restored")
		_drive_geometry()
	return true


func _contact_walk(long_names: bool) -> bool:
	if long_names:
		_main.settings.set_value("controls", "bindings", _bindings())
		if not await _start("free") or not await _hold() or not _check_bindings() or not await _walk("long drive", "", true):
			return false
	if not await _load_contact():
		return false
	if not _check_bindings() or not _main._message.text.contains(_entry("take_over")) \
			or not await _walk("watching", "", long_names):
		return _fail("watching hint")
	for phase in ["replay", "takeover"]:
		if phase == "takeover":
			_sim.take_over()
			if not await _jump("take-over", _contact, true):
				return false
		for unit in ["kmh", "mph"]:
			_units(unit)
			if not await _open() or not _check_contact(_contact, unit) or not _check_bindings():
				return false
			var state := "contact-%s-%s" % [phase, unit]
			if not await _walk(state, state, long_names):
				return false
			_main._close_fault_list()
			_sim.pause()
		if not await _walk(phase, "", long_names):
			return false
		_units("kmh")
	if long_names:
		_main.settings.reset_page("controls")
	return true


const SHOTS := ["main", "graphics-auto", "graphics-larger", "refused", "parking", "route", "stop",
		"multiple", "contact-replay-kmh", "contact-replay-mph", "contact-takeover-kmh", "contact-takeover-mph"]


func _answer(state: String) -> Dictionary:
	var unit: String = _main.settings.value("game", "units")
	var divisor := 1.609344 if unit == "mph" else 1.0
	var limit: float = _sim.speed_limit_kmh()
	var ui: Control = _main._ui
	var answer := {"state": state, "case": _row.id, "window": get_window().size,
			"drawable": get_viewport().get_visible_rect().size, "density": ui.density, "scale": ui.scale,
			"camera": _main._view, "epoch": _sim.epoch(), "tick": _sim.tick(), "menu": _menu.screen,
			"units": unit, "speed": roundi(absf(_sim.speed_kmh()) / divisor), "limit": roundi(limit / divisor) if limit > 0 else null,
			"help": _entry("look_right_shoulder"), "cluster": _main._instruments.get_global_rect(),
			"text": _main._task.get_global_rect(), "panel": _menu.get_global_rect() if _menu.visible else null}
	if _list.visible:
		var i: int = _main._list_index
		var kind: String = _sim.fault_kind(i)
		var points: int = _sim.fault_points(i)
		var speeds: PackedFloat32Array = _sim.fault_speeds_kmh(i)
		var tier: String = _sim.fault_tier(i)
		var elapsed: float = (_sim.fault_tick(i) - _sim.attempt_started_at()) / 60.0
		answer.row = _main.texts.text("drive.fault_one" if points == 1 else "drive.fault_many") % [
				_main.texts.text("fault." + kind + ".what"), elapsed, points, _main.texts.text("tier." + tier)]
		answer.kind = kind
		answer.explanation = _main.texts.text("fault." + kind + ".why")
		if speeds.size() == 2:
			var suffix := "mph" if unit == "mph" else "km/h"
			answer.explanation += "\nYour speed: %d %s. Other vehicle's speed: %d %s." % [
					roundi(_recorded.decode_float(0) / divisor), suffix, roundi(_recorded.decode_float(4) / divisor), suffix]
	return answer


func _picture_state(state: String) -> bool:
	match state:
		"main":
			return _menu.screen == "main"
		"graphics-auto", "graphics-larger":
			return _menu.screen == "settings.graphics" and _menu.focused_id() == "ui_scale" \
					and _main._ui.choice == state.get_slice("-", 1)
		"refused":
			return _menu.listening() == "action:accelerate" and _menu.note_text() != ""
		"parking":
			return _main.exercise == "bay_forwards" and _main._goal.is_visible_in_tree()
		"route":
			return _main.exercise == "district_route" and _sim.speed_kmh() > 5 and _sim.speed_limit_kmh() > 0
		"stop":
			return _list.visible and _main._stop_sign.visible
		"multiple":
			return _list.item_count() == 3 and _list.visible and _main._list_index == 1
	return state.begins_with("contact-") and _list.visible and _sim.tick() == _contact \
			and _main.settings.value("game", "units") == state.get_slice("-", 2) \
			and (_sim.replay_end() >= 0) == state.begins_with("contact-replay")


func _capture(state: String) -> bool:
	var key: String = _row.id + "/" + state
	var folder: String = _main._shots_folder
	var name := "%08x.png" % _random.randi()
	var before := _answer(state)
	if _answers.has(key) or FileAccess.file_exists(folder.path_join(name)) or before.drawable != Vector2(_row.pixels):
		return _fail("reused file or wrong size for " + key)
	await RenderingServer.frame_post_draw
	var image := get_viewport().get_texture().get_image()
	if not _picture_state(state) or _answer(state) != before:
		return _fail("capture state moved: " + key)
	var error: String = _main._write_picture(name, image, _row.pixels)
	if error != "":
		return _fail(error)
	before.file = name
	_answers[key] = before
	print("verified ", key, " ", name)
	return true


func _valid_set(folder: String, expected: Dictionary, answers: Dictionary) -> bool:
	var names := DirAccess.get_files_at(folder)
	if names.size() != expected.size() or answers.size() != expected.size():
		return false
	for key in expected:
		if not answers.has(key) or not names.has(answers[key].file):
			return false
		var file: String = answers[key].file
		if DirAccess.open(folder).is_link(file):
			return false
		var image := Image.new()
		if image.load(folder.path_join(file)) != OK or image.get_size() != expected[key]:
			return false
		names.remove_at(names.find(file))
	return names.is_empty()


func _picture_guards() -> bool:
	var expect := {"one": Vector2i(16, 8)}
	var answers := {"one": {"file": "one.png"}}
	var dir := _files.path_join("guard")
	if DirAccess.make_dir_absolute(dir) != OK or _valid_set(dir, expect, answers):
		return _fail("accepted a missing picture")
	var sample := Image.create_empty(16, 8, false, Image.FORMAT_RGBA8)
	if sample.save_png(dir.path_join("one.png")) != OK or not _valid_set(dir, expect, answers) \
			or _valid_set(dir, {"one": Vector2i(8, 16)}, answers) or _valid_set(dir, {"two": Vector2i(16, 8)}, answers) \
			or sample.save_png(dir.path_join("stale.png")) != OK or _valid_set(dir, expect, answers):
		return _fail("picture set guard")
	return true


func _verify_pictures() -> bool:
	var expected := {}
	for row in _sizes:
		for state in SHOTS:
			expected[row.id + "/" + state] = row.pixels
	if not _valid_set(_main._shots_folder, expected, _answers):
		return _fail("incomplete or unexpected pictures")
	var path := _files.path_join("answers.json")
	var output := FileAccess.open(path, FileAccess.WRITE)
	if output == null:
		return _fail("answers cannot be opened")
	var text := JSON.stringify(_answers, "\t", true, true)
	output.store_string(text)
	output.close()
	return FileAccess.get_file_as_string(path) == text or _fail("answers did not read back")


func _seeded_walk() -> bool:
	_where = "seeded resize"
	if not await _start("free"):
		return false
	var t0 := Time.get_ticks_usec()
	var begin: int = _main._ui.passes
	var tick: int = _sim.tick()
	if not await _until("numeric changes", func(): return _sim.tick() >= tick + 30):
		return false
	print("LAYOUT numeric ticks=", _sim.tick() - tick, " passes=", _main._ui.passes - begin,
			" elapsed_us=", Time.get_ticks_usec() - t0)
	if _main._ui.passes - begin > 2:
		return _fail("repeated layout on tick changes")
	if not await _hold() or not await _settled():
		return false
	t0 = Time.get_ticks_usec()
	begin = _main._ui.passes
	await _frames(30)
	print("LAYOUT paused frames=30 passes=", _main._ui.passes - begin, " elapsed_us=", Time.get_ticks_usec() - t0)
	if begin != _main._ui.passes:
		return _fail("paused layout did not settle")
	t0 = Time.get_ticks_usec()
	for i in 45:
		var w := _random.randi_range(960, 3400)
		var h := _random.randi_range(maxi(540, ceili(w / 2.4)), floori(w / 1.33))
		var pixels := Vector2i(w, h)
		if i < 5:
			pixels = [Vector2i(959, 539), Vector2i(961, 541), Vector2i(1280, 720), Vector2i(2560, 1440), Vector2i(1280, 720)][i]
		_main.settings.set_value("game", "show_keys", i % 4 != 0)
		_main.settings.set_value("game", "show_goal", i % 3 != 0)
		if i % 5 == 0:
			_main._open_fault_list(_main.texts.text("drive.so_far"))
		elif i % 5 == 2:
			_main._close_fault_list()
			_sim.pause()
		var row := {"id": "sample", "pixels": pixels, "density": 1.0 if i % 2 == 0 else 2.0}
		if not await _resize(row, "auto" if i % 3 == 0 else "larger"):
			return false
		_drive_geometry()
		if not _errors.is_empty():
			return false
	print("LAYOUT resizes=45 passes=", _main._ui.passes - begin, " elapsed_us=", Time.get_ticks_usec() - t0)
	_main.settings.reset_page("game")
	return true


func _matrix() -> bool:
	print("LAYOUT ", OS.get_processor_name(), " ", OS.get_name(), " ", OS.get_version(), " ", Time.get_date_string_from_system(true))
	if not _picture_guards():
		return false
	if _pictures:
		_main._shots_folder = _files.path_join("pictures")
		if DirAccess.make_dir_absolute(_main._shots_folder) != OK:
			return _fail("cannot create pictures")
	if not await _hold() or not await _menus() or not await _exercises() or not await _multiple() \
			or not await _contact_walk(false):
		return false
	if _contacts != _sizes.size() * 8:
		return _fail("contact coverage %s" % _contacts)
	print("CONTACT MATRIX ", _contacts, " combinations")
	if not _pictures and not await _contact_walk(true):
		return false
	if not await _stop_review():
		return false
	if _pictures:
		return _verify_pictures()
	if not await _seeded_walk():
		return false
	print("LAYOUT minimum supported nominal px=", _smallest)
	return true
