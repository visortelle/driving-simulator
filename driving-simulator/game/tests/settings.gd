# The player's settings (T-2150), without a screen, through the real bridge and server, with real key and gamepad
# events through Godot's input routing. The check hands the game a store on a file of its own (files/settings.json in
# the run's folder) except where a part says otherwise. Checked, in this order:
# - A: the player's file is user://settings.json, in local/; a main the check makes with no store keeps the defaults in
#   memory and leaves the engine as the check set it; the store handed in is used; the audio buses exist; the main menu
#   reads Start, Settings, Quit;
# - B: the defaults are today's state: the engine-wide values as before any main, the sun's shadows in the mode of a
#   new light at 150 m, ambient occlusion, far planes of 3000 m, the buses at 0 dB, no file written;
# - C: from the main menu with the keys: the list, the game, graphics and sound pages and their rows (the Controls page
#   is the controls check's, tests/controls.gd); every setting of those pages stepped through every value, each change
#   read back from the store, the file, the row and the engine; the presets, custom, Enter wrapping; the D-pad on a
#   value and on Back, with nothing reaching the drive; the start view; the draw distance in the district, by the driver
#   camera's frustum;
# - D: a drive in the district recorded under S1 (the low preset, a cap of 30, scale 50, mph, the driver's view, the
#   helps off, master 30, engine 0, mute, full screen and vsync off asked), its replay saved and its state read;
# - E: S2 through the pause menu with the keys, every setting of those pages but the language moved to a value other
#   than S1's, the drive standing;
# - F: D's replay loaded and played under S2 in the same process: it reaches the same tick, pose, faults, finish and
#   road users nearby, field by field, the floats exactly;
# - G: the game started again in a new process (this scene with --restart) on S3, where every setting of those pages but
#   the language differs from its default, in a folder for the user's data of its own, which it proves before its main
#   exists: it finds S3 applied;
# - H: Defaults on each of those pages through the screen: the defaults, the page's keys gone from the file, the engine
#   as in B;
# - I: the store's edges on files of its own: unknown and nested content, numbers, damaged files, an empty file, a
#   file that cannot be read, damaged pages, newer versions, a missing file, refused values, failed writes and
#   backups, a setting added to a copy of the description, and the sound page with a failed backup's message within
#   the game's window;
# - J: a second language, from a copy of the texts: the language row, the texts it switches, the file;
# - K: the HUD's anchors, worked out in the game's window of 1280 by 720;
# - M: the player's own user://settings.json and its backup and temporary files are as they were before the run.
# Every file it writes goes under files/ (and G's under home/) in the folder given with --run-dir, and it refuses a
# folder another run has used. `-- --from=D` starts at a later part (A, B, C, D, G, H, I, J or K; E and F follow D):
# for working part by part, only the full run is evidence. Prints "SETTINGS OK ..." and exits 0, or "SETTINGS FAIL
# ..." and exits 1 (also when a step stalls). Run from the driving-simulator folder:
#   mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/settings.XXXXXX")" && ./run.sh --headless --log-file "$run/settings.log" res://tests/settings.tscn --quit-after 10000 -- --run-dir="$run"
extends Node

const LocalHome := preload("res://local_home.gd")
## Physics frames (60 a second) a step may wait for its state before the check fails with the step's name.
const STEP_LIMIT := 900
## The parts --from may name.
const FROM := ["A", "B", "C", "D", "G", "H", "I", "J", "K"]
const PARTS := ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K"]
const BRAKE := {"throttle": 0.0, "brake": 1.0, "steer": 0.0, "handbrake": false}
## D's drive: this throttle for this many ticks after moving off, then the brake.
const DRIVE_THROTTLE := 0.3
const DRIVE_TICKS := 360
const DESCRIPTION := "res://../data/settings/settings.csv"
const TEXTS := "res://../data/text/texts.csv"

var _settings_script: GDScript
var _texts_script: GDScript
var _main: Node
var _menu: Node
## The store the check hands the game, on files/settings.json.
var _store: RefCounted
var _run := ""
var _files := ""
var _from := "A"
var _report: Array[String] = []
var _done := false
var _started_usec := 0
## Read before any main exists: the engine-wide values (B), a new light's shadow mode (B), the player's files (M).
var _engine_before := {}
var _shadow_default := -1
var _player_files := {}
## D's state, and its replay.
var _state_a := {}
var _replay := ""


func _ready() -> void:
	if not LocalHome.inside():
		_finish(false, LocalHome.outside())
		return
	var restart := false
	var user_dir := ""
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--run-dir="):
			_run = arg.trim_prefix("--run-dir=")
		elif arg.begins_with("--from="):
			_from = arg.trim_prefix("--from=").to_upper()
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
	if not FROM.has(_from):
		_finish(false, "--from takes one of %s, not %s" % [FROM, _from])
		return
	# Made here, so that a folder another run has used is refused.
	_files = _run.path_join("files")
	if DirAccess.make_dir_absolute(_files) != OK:
		_finish(false, "%s could not be made: another run has used this folder; give a new one" % _files)
		return
	_settings_script = load("res://settings.gd")
	_texts_script = load("res://texts.gd")
	if _settings_script == null or not ResourceLoader.exists("res://settings_engine.gd"):
		_finish(false, "A: the store (game/settings.gd) and the engine's side (game/settings_engine.gd) are needed")
		return
	_started_usec = Time.get_ticks_usec()
	_player_files = _player_state()
	_engine_before = _engine_wide()
	var probe := DirectionalLight3D.new()
	_shadow_default = probe.directional_shadow_mode
	probe.free()
	if _from == "A" and not await _memory_main():
		return
	_store = _settings_script.new(_files.path_join("settings.json"))
	_main = load("res://main.tscn").instantiate()
	_main.settings = _store
	add_child(_main)
	if _main.get_script() == null:
		_finish(false, "game/main.gd did not load: its error is above")
		return
	if _main.sim == null:
		_finish(false, "the simulation did not start: " + _main.failure)
		return
	_menu = _main._menu
	if _at("A"):
		await _part_a()
	if not _done and _at("B"):
		_part_b()
	if not _done and _at("C"):
		await _part_c()
	if not _done and _at("D"):
		await _part_d()
	if not _done and _at("E"):
		await _part_e()
	if not _done and _at("F"):
		await _part_f()
	if not _done and _at("G"):
		_part_g()
	if not _done and _at("H"):
		await _part_h()
	if not _done and _at("I"):
		await _part_i()
	if not _done and _at("J"):
		await _part_j()
	if not _done and _at("K"):
		_part_k()
	if not _done:
		_part_m()
	if not _done:
		_finish(true, "; ".join(PackedStringArray(_report)) + "; %d frames, %.1f s" % [Engine.get_process_frames(),
				(Time.get_ticks_usec() - _started_usec) / 1000000.0])


## Whether the part `part` runs: from --from on (E and F only when D runs).
func _at(part: String) -> bool:
	return PARTS.find(part) >= PARTS.find(_from)


## A, in memory: a main the check makes as its own child, with no store handed in, keeps the defaults in memory and
## applies nothing that belongs to the whole engine: Engine.max_fps, set to 45 before it, is still 45 after its _ready.
func _memory_main() -> bool:
	var before := Engine.max_fps
	Engine.max_fps = 45
	var other: Node = load("res://main.tscn").instantiate()
	add_child(other)
	var kept := Engine.max_fps
	var store: RefCounted = other.get("settings")
	var place: String = store.path if store != null else "(no store)"
	other.queue_free()
	await other.tree_exited
	Engine.max_fps = before
	return _expect("A: a main with no store keeps the defaults in memory (its file \"%s\") and leaves Engine.max_fps at 45 (%d)"
			% [place, kept], store != null and store.path == "" and kept == 45)


## A: where the player's file is, the store handed in and used, the buses, and the main menu's rows.
func _part_a() -> void:
	var local := ProjectSettings.globalize_path("res://").path_join("../local").simplify_path() + "/"
	var file: String = _settings_script.FILE
	if not _expect("A: the player's file is user://settings.json (%s), in local/" % ProjectSettings.globalize_path(file),
			file == "user://settings.json" and ProjectSettings.globalize_path(file).begins_with(local)):
		return
	if not _expect("A: main uses the store handed in, on the run's file (%s)" % _store.path,
			_main.settings == _store and _store.path == _files.path_join("settings.json")):
		return
	for name: String in ["Engine", "Effects", "Interface"]:
		var index := AudioServer.get_bus_index(name)
		var send: String = AudioServer.get_bus_send(index) if index >= 0 else ""
		if not _expect("A: the bus %s exists (%d) and sends to Master (%s)" % [name, index, send], index >= 0 and send == "Master"):
			return
	var tick := _tick()
	if not await _until("A: the drive behind the main menu runs", func() -> bool: return _tick() > tick + 10):
		return
	if not _expect("A: the main menu reads Start, Settings, Quit, on Start", _menu.screen == "main"
			and _menu.row_ids() == ["start", "settings", "quit"] and _menu.focused_id() == "start"
			and _menu.row_title("settings") == _main.texts.text("menu.settings")):
		return
	_report.append("A: user://settings.json in local/; a main with no store kept the defaults in memory and Engine.max_fps 45; the store handed in used; the buses Engine, Effects and Interface send to Master; the main menu Start, Settings, Quit")


## B: the defaults are today's state.
func _part_b() -> void:
	var now := _engine_wide()
	if not _expect("B: the engine-wide values before any main %s are those after %s" % [_engine_before, now], now == _engine_before):
		return
	var engine: RefCounted = _main._settings_engine
	if not _expect("B: the interface follows the window", engine.read().get("ui_scale") == "auto"
			and engine.read().get("effective_scale") == 1.0):
		return
	if not _expect("B: asked of the display server %s: windowed and vsync enabled" % [engine.asked],
			engine.asked == {"window": "windowed", "vsync": "enabled"}):
		return
	var sun: DirectionalLight3D = _main._sun
	if not _expect("B: the sun's shadows on (%s), in a new light's mode %d (the sun's %d, high's %d), to 150 m (%.1f)" % [
			sun.shadow_enabled, _shadow_default, sun.directional_shadow_mode, engine.shadow_default,
			sun.directional_shadow_max_distance], sun.shadow_enabled and sun.directional_shadow_mode == _shadow_default
			and engine.shadow_default == _shadow_default and sun.directional_shadow_max_distance == 150.0):
		return
	if not _expect("B: ambient occlusion on, the far planes 3000 m and 3000 m (%.0f, %.0f)" % [_main._cameras[0].far,
			_main._cameras[1].far], _main._environment.ssao_enabled and _main._cameras[0].far == 3000.0
			and _main._cameras[1].far == 3000.0):
		return
	for name: String in ["Master", "Engine", "Effects", "Interface"]:
		var db := AudioServer.get_bus_volume_db(AudioServer.get_bus_index(name))
		if not _expect("B: the bus %s at 0 dB (%.2f)" % [name, db], db == 0.0):
			return
	if not _expect("B: Master not muted, and no file written", not AudioServer.is_bus_mute(AudioServer.get_bus_index("Master"))
			and not FileAccess.file_exists(_store.path)):
		return
	_report.append("B: the defaults are today's state: %s; a new light's shadow mode is %d; 150 m, ambient occlusion, far 3000 m, the buses at 0 dB, no file" % [now, _shadow_default])


## C: the screens from the main menu, with real keys, and what every value does.
func _part_c() -> void:
	var walked := 0
	for page: String in _store.pages():
		# Its one setting is every control's, and no row: the controls check covers it (tests/controls.gd, B, E and G).
		if page == "controls":
			continue
		if not await _open_page("C", page):
			return
		if not await _see_page("C", page):
			return
		for row: Dictionary in _shown_rows(page):
			if row["kind"] in ["preset", "language"]:
				continue
			if not await _walk("C", page, row["key"]):
				return
			walked += 1
		if page == "graphics":
			if not await _presets("C"):
				return
			if not await _dpad("C"):
				return
	# Back: Escape from a page to the list, on that page; Back on the list to the main menu, on Settings.
	await _key(KEY_ESCAPE)
	if not await _until("C: Escape on a page returns to the list, on that page",
			func() -> bool: return _menu.screen == "settings" and _menu.focused_id() == "sound"):
		return
	if not await _choose("C: Back on the list", "back"):
		return
	if not await _until("C: Back returns to the main menu, on Settings",
			func() -> bool: return _menu.screen == "main" and _menu.focused_id() == "settings"):
		return
	# The start view: the view each new drive starts in; keep leaves the view as it was.
	for pair: Array in [["driver", 1], ["top", 2], ["behind", 0], ["keep", 2]]:
		if pair[0] == "keep":
			_main._set_view(2)
		_store.set_value("game", "start_view", pair[0])
		if not _expect("C: a drive starts in the start view %s" % pair[0], _main.start_exercise("free")):
			return
		if not _expect("C: the start view %s gives the view %d (%d)" % [pair[0], pair[1], _main._view], _main._view == pair[1]):
			return
	_main._set_view(0)
	# The draw distance in the district: the main road ahead of the start at 335 m and 435 m (data/worlds/district.toml).
	if not _expect("C: the district starts", _main.start_exercise("district")):
		return
	if not await _until("C: the district's first state drawn", func() -> bool: return _tick() > 0 and _main._car.visible):
		return
	var seen := []
	for metres: String in ["300", "1000", "3000"]:
		_store.set_value("graphics", "draw_distance", metres)
		var camera: Camera3D = _main._driver_camera
		seen.append([metres, camera.far, camera.is_position_in_frustum(Vector3(0, 0, -500)),
				camera.is_position_in_frustum(Vector3(0, 0, -600))])
	if not _expect("C: the driver camera sees the points 500 m and 600 m north only beyond a draw distance of 300 m (%s)" % [seen],
			seen == [["300", 300.0, false, false], ["1000", 1000.0, true, true], ["3000", 3000.0, true, true]]):
		return
	if not _expect("C: the streets reach z = -600 (%s)" % _main._streets.bounds, _main._streets.bounds.position.y <= -600.0):
		return
	_report.append("C: the list and the pages through the keys; %d settings stepped through every value, each read back from the store, the file, the row and the engine; the presets, custom, Enter wrapping; the D-pad on a value and on Back, the wipers and hazard lights untouched; the start view; the draw distance cut the road at 300 m and drew it at 1000 m and 3000 m" % walked)


## The page `page` as the screen shows it: the description's rows (the language row only with two languages), then
## Defaults and Back, each row with its value's text.
func _see_page(step: String, page: String) -> bool:
	var ids: Array[String] = []
	for row: Dictionary in _shown_rows(page):
		ids.append(row["key"])
		var wanted := _value_text(page, row, _store.value(page, row["key"]))
		if not _expect("%s: %s.%s shows \"%s\" (\"%s\")" % [step, page, row["key"], _menu.row_value(row["key"]), wanted],
				_menu.row_value(row["key"]) == wanted):
			return false
	ids.append_array(["defaults", "back"])
	return _expect("%s: the page %s's rows %s are %s" % [step, page, _menu.row_ids(), ids], _menu.row_ids() == ids
			and _menu.heading_text() == _main.texts.text("settings." + page))


## Steps the row `key` through every value: Left to the first, Right to the last, Left back to where it started; Left
## on the first and Right on the last change nothing. After each step the setting holds what it should (_holds).
func _walk(step: String, page: String, key: String) -> bool:
	if not await _focus(step, key):
		return false
	var options := _options(_store_row(page, key))
	var start := options.find(_store.value(page, key))
	if not _expect("%s: %s.%s's value %s is one of %s" % [step, page, key, _store.value(page, key), options], start >= 0):
		return false
	var moves: Array = []
	for i in range(start - 1, -1, -1):
		moves.append([KEY_LEFT, i, true])
	moves.append([KEY_LEFT, 0, false])
	for i in range(1, options.size()):
		moves.append([KEY_RIGHT, i, true])
	moves.append([KEY_RIGHT, options.size() - 1, false])
	for i in range(options.size() - 2, start - 1, -1):
		moves.append([KEY_LEFT, i, true])
	for move: Array in moves:
		await _key(move[0])
		if not _holds("%s: %s on %s.%s" % [step, OS.get_keycode_string(move[0]), page, key], page, key, options[move[1]], move[2]):
			return false
	return true


## C: the presets: each sets its five rows and the preset row names it; a change to one of them shows custom; from
## custom Right gives low and Left high; Enter takes the next value, wrapping after the last.
func _presets(step: String) -> bool:
	var page := "graphics"
	if not await _focus(step, "preset"):
		return false
	for move: Array in [[KEY_LEFT, "medium"], [KEY_LEFT, "low"], [KEY_LEFT, "low"], [KEY_RIGHT, "medium"],
			[KEY_RIGHT, "high"], [KEY_RIGHT, "high"]]:
		await _key(move[0])
		if not _preset_holds("%s: %s on the preset" % [step, OS.get_keycode_string(move[0])], move[1]):
			return false
	for pair: Array in [[KEY_LEFT, KEY_RIGHT, "low"], [KEY_RIGHT, KEY_LEFT, "high"]]:
		if not await _focus(step, "scale"):
			return false
		await _key(pair[0])
		if not _expect("%s: a change to the scale (%s) makes the preset custom (%s, shown \"%s\")" % [step,
				_store.value(page, "scale"), _store.preset(page), _menu.row_value("preset")], _store.preset(page) == "custom"
				and _menu.row_value("preset") == _main.texts.text("settings.graphics.preset.custom")):
			return false
		if not await _focus(step, "preset"):
			return false
		await _key(pair[1])
		if not _preset_holds("%s: %s on custom" % [step, OS.get_keycode_string(pair[1])], pair[2]):
			return false
	for name: String in ["low", "medium", "high"]:
		await _key(KEY_ENTER)
		if not _preset_holds("%s: Enter on the preset" % step, name):
			return false
	if not await _focus(step, "draw_distance"):
		return false
	for metres: String in ["300", "1000", "3000"]:
		await _key(KEY_ENTER)
		if not _holds("%s: Enter on the draw distance" % step, page, "draw_distance", metres, true):
			return false
	return true


## The preset `name` holds: its five rows hold its values (each read back), and the preset row names it.
func _preset_holds(step: String, name: String) -> bool:
	var values: Dictionary = _store.preset_values("graphics", name)
	for key: String in values:
		if not _holds(step, "graphics", key, values[key], true):
			return false
	return _expect("%s: the preset reads %s (%s, shown \"%s\")" % [step, name, _store.preset("graphics"),
			_menu.row_value("preset")], _store.preset("graphics") == name
			and _menu.row_value("preset") == _main.texts.text("settings.graphics.preset." + name))


## C: the D-pad: its right on a value steps it, its left on Back does nothing; in a drive they are the wipers and the
## hazard lights, and neither reaches it.
func _dpad(step: String) -> bool:
	var sim: Node = _main.sim
	if not await _focus(step, "max_fps"):
		return false
	await _pad(JOY_BUTTON_DPAD_RIGHT)
	if not _holds(step + ": the D-pad's right on the frame rate cap", "graphics", "max_fps", "30", true):
		return false
	await _pad(JOY_BUTTON_DPAD_LEFT)
	if not _holds(step + ": the D-pad's left on the frame rate cap", "graphics", "max_fps", "0", true):
		return false
	if not await _focus(step, "back"):
		return false
	await _pad(JOY_BUTTON_DPAD_LEFT)
	await _ticks(30)
	return _expect("%s: the D-pad's left on Back does nothing, and no D-pad press reached the drive (wipers %s, hazard %s)"
			% [step, sim.wipers(), sim.hazard()], _menu.screen == "settings.graphics" and _menu.focused_id() == "back"
			and sim.wipers() == "off" and not sim.hazard())


## D: a drive recorded under S1.
func _part_d() -> void:
	get_window().size = Vector2i(960, 540)
	await _ticks(2)
	if not _expect("D: Larger is capped at the minimum", _store.set_value("graphics", "ui_scale", "larger")
			and _main._settings_engine.read().effective_scale == 1.0
			and _file_value(_store.path, "graphics", "ui_scale") == "larger"):
		return
	get_window().size = Vector2i(1280, 720)
	await _ticks(2)
	if not _expect("D: S1 set through the store", _store.set_value("graphics", "preset", "low")
			and _store.set_values("graphics", {"max_fps": "30", "scale": "50", "window": "full_screen", "vsync": false})
			and _store.set_values("game", {"units": "mph", "start_view": "driver", "show_goal": false,
					"show_look": false, "show_keys": false})
			and _store.set_values("sound", {"master": 30, "engine": 0, "mute": true})):
		return
	if not _expect("D: S1's preset reads custom (%s)" % _store.preset("graphics"), _store.preset("graphics") == "custom"):
		return
	if not _expect("D: saved Larger grows to 1.2 independently of the 50% 3D view",
			_interface("larger", 1.2) and is_equal_approx(get_viewport().scaling_3d_scale, 0.5)):
		return
	if not _expect("D: the district starts", _main.start_exercise("district")):
		return
	if not await _until("D: the district's first state drawn", func() -> bool: return _tick() > 0 and _main._car.visible):
		return
	if not _expect("D: the drive starts in the driver's view (%d)" % _main._view, _main._view == 1):
		return
	await _main.drive_off()
	_main.autopilot = {"throttle": DRIVE_THROTTLE, "brake": 0.0, "steer": 0.0, "handbrake": false}
	await _ticks(DRIVE_TICKS)
	_main.autopilot = BRAKE
	if not await _until("D: the car stands", func() -> bool: return absf(_main.sim.speed_kmh()) < 0.5):
		return
	await _key(KEY_ESCAPE)
	if not await _until("D: Escape opens the pause menu", func() -> bool: return _menu.screen == "pause"):
		return
	if not await _stands("D: the drive stands under the pause menu"):
		return
	_main.autopilot = null
	_replay = _files.path_join("replays/s1.replay")
	var error: String = _main.sim.save_replay(_replay)
	if not _expect("D: the replay saved (%s)" % error, error == ""):
		return
	_state_a = _drive_state()
	if not _expect("D: the drive has faults %s and road users near (%d), so the comparison is not empty" % [
			_state_a["faults"], _state_a["vehicles"].size()], _state_a["faults"].size() >= 1
			and _state_a["vehicles"].size() >= 1):
		return
	_report.append("D: under S1, the district driven at throttle %.2f for %d ticks after moving off, then braked: state A at tick %d with the faults %s and %d road users near" % [
			DRIVE_THROTTLE, DRIVE_TICKS, _state_a["tick"], _state_a["faults"], _state_a["vehicles"].size()])


## E: S2 through the pause menu with real keys, the drive standing throughout.
func _part_e() -> void:
	var tick := _tick()
	var right7 := [KEY_RIGHT, KEY_RIGHT, KEY_RIGHT, KEY_RIGHT, KEY_RIGHT, KEY_RIGHT, KEY_RIGHT]
	var moves := [["game", "units", [KEY_LEFT], "kmh"], ["game", "start_view", [KEY_LEFT, KEY_LEFT], "keep"],
			["game", "show_goal", [KEY_RIGHT], true], ["game", "show_look", [KEY_RIGHT], true],
			["game", "show_keys", [KEY_RIGHT], true], ["graphics", "window", [KEY_LEFT], "windowed"],
			["graphics", "vsync", [KEY_RIGHT], true], ["graphics", "max_fps", [KEY_LEFT], "0"],
			["graphics", "ui_scale", [KEY_LEFT], "auto"],
			["graphics", "preset", [KEY_LEFT], "high"], ["sound", "master", right7, 100], ["sound", "engine", right7, 70],
			["sound", "effects", [KEY_LEFT, KEY_LEFT, KEY_LEFT, KEY_LEFT, KEY_LEFT], 50],
			["sound", "interface", [KEY_LEFT, KEY_LEFT, KEY_LEFT, KEY_LEFT, KEY_LEFT, KEY_LEFT, KEY_LEFT, KEY_LEFT], 20],
			["sound", "mute", [KEY_LEFT], false]]
	for move: Array in moves:
		if _menu.screen != "settings." + move[0] and not await _open_page("E", move[0]):
			return
		if not await _focus("E", move[1]):
			return
		for key: Key in move[2]:
			await _key(key)
		var held := _preset_holds("E", "high") if move[1] == "preset" else _holds("E", move[0], move[1], move[3], true)
		if not held:
			return
	await _key(KEY_ESCAPE)
	if not await _until("E: Escape returns to the list", func() -> bool: return _menu.screen == "settings"):
		return
	await _key(KEY_ESCAPE)
	if not await _until("E: Escape on the list returns to the pause menu, on Settings",
			func() -> bool: return _menu.screen == "pause" and _menu.focused_id() == "settings"):
		return
	if not _expect("E: Automatic gives 1.0 at full 3D resolution", _interface("auto", 1.0)
			and get_viewport().scaling_3d_scale == 1.0):
		return
	if not _expect("E: the drive stood throughout (tick %d, then %d), paused" % [tick, _tick()], _tick() == tick and _main._paused):
		return
	_report.append("E: S2 through the pause menu's settings with the keys, each change read back; the drive stood at tick %d" % tick)


## F: D's recording, loaded and replayed under S2 in the same process, ends in the same state.
func _part_f() -> void:
	var sim: Node = _main.sim
	_main._message.text = ""
	var error: String = sim.play_replay(_replay)
	if not _expect("F: the bridge reads the replay (%s)" % error, error == ""):
		return
	if not await _until("F: the server takes the replay",
			func() -> bool: return _main.sim.replay_end() >= 0 or _main._message.text.contains("refused")):
		return
	if not _expect("F: the replay ends at A's tick %d (%d), not refused (message \"%s\")" % [_state_a["tick"], sim.replay_end(),
			_main._message.text], sim.replay_end() == _state_a["tick"] and not _main._message.text.contains("refused")):
		return
	if not await _stands("F: the replay stands under the pause menu"):
		return
	if not await _choose("F: Resume", "resume"):
		return
	if not await _until("F: Resume closes the menu", func() -> bool: return not _menu.visible):
		return
	var end: int = sim.replay_end()
	if not await _until_within("F: the replay reaches its end", _state_a["tick"] + 600,
			func() -> bool: return _main.sim.tick() == end):
		return
	if not await _stands("F: playback holds at its end"):
		return
	var state_b := _drive_state()
	if not _expect("F: state B equals state A field by field: A %s; B %s" % [_state_a, state_b], state_b == _state_a):
		return
	var engine: Dictionary = _main._settings_engine.read()
	var buses := {"Master": 0.0, "Engine": linear_to_db(0.7), "Effects": linear_to_db(0.5), "Interface": linear_to_db(0.2)}
	var under_s2: bool = _interface("auto", 1.0) and engine["max_fps"] == 0 and engine["scale"] == 1.0 and engine["msaa_3d"] == Viewport.MSAA_4X \
			and engine["shadow_mode"] == _shadow_default and engine["ssao"] and engine["far"] == [3000.0, 3000.0] \
			and engine["asked"] == {"window": "windowed", "vsync": "enabled"} and not engine["mute"]
	for name: String in buses:
		under_s2 = under_s2 and is_equal_approx(engine["buses"][name], buses[name])
	if not _expect("F: the replay ran under S2 (%s)" % engine, under_s2):
		return
	_report.append("F: D's replay, played under S2 in the same process, reached tick %d with the same pose, faults, finish and %d road users near, number for number" % [
			state_b["tick"], state_b["vehicles"].size()])


## G: the game started again in a new process, on S3, finds S3 applied.
func _part_g() -> void:
	var s3 := {
		"game": {"units": "mph", "start_view": "top", "show_goal": false, "show_look": false, "show_keys": false},
		"graphics": {"window": "full_screen", "vsync": false, "max_fps": "60", "ui_scale": "larger", "scale": "80", "antialiasing": "msaa_2x",
				"shadows": "medium", "draw_distance": "1000", "ambient_occlusion": false},
		"sound": {"master": 40, "engine": 30, "effects": 20, "interface": 10, "mute": true},
	}
	for page: String in s3:
		if not _expect("G: S3's %s page set through the store" % page, _store.set_values(page, s3[page])):
			return
	if not _expect("G: S3 reads custom, and was saved (%s)" % _store.message, _store.preset("graphics") == "custom"
			and _store.message == ""):
		return
	# The child's folder for the user's data: this process's, with its HOME at the start replaced by the run's home/.
	var home := _run.path_join("home")
	var parent_home := OS.get_environment("HOME")
	var parent_dir := OS.get_user_data_dir()
	if not _expect("G: the folder for the user's data %s starts with HOME %s" % [parent_dir, parent_home],
			parent_home != "" and parent_dir.begins_with(parent_home + "/")):
		return
	var user_dir := home + parent_dir.substr(parent_home.length())
	DirAccess.make_dir_recursive_absolute(user_dir)
	var seeded := user_dir.path_join("settings.json")
	var bytes := FileAccess.get_file_as_bytes(_store.path)
	var seed_file := FileAccess.open(seeded, FileAccess.WRITE)
	var stored := seed_file != null and seed_file.store_buffer(bytes)
	if seed_file != null:
		seed_file.close()
	if not _expect("G: the child's settings.json is the check's file, read back (%d bytes)" % bytes.size(), stored
			and not bytes.is_empty() and FileAccess.get_file_as_bytes(seeded) == bytes):
		return
	var args := PackedStringArray(["--headless", "--path", ProjectSettings.globalize_path("res://"), "--log-file",
			_run.path_join("restart.log"), "res://tests/settings.tscn", "--quit-after", "3000", "--", "--run-dir=" + _run,
			"--restart", "--user-dir=" + user_dir])
	var output := []
	OS.set_environment("HOME", home)
	var code := OS.execute(OS.get_executable_path(), args, output, true)
	OS.set_environment("HOME", parent_home)
	var report = null
	var lines: Array[String] = []
	for chunk in output:
		for line in String(chunk).split("\n"):
			lines.append(line)
			if line.begins_with("SETTINGS RESTART {"):
				report = JSON.parse_string(line.trim_prefix("SETTINGS RESTART "))
	if not _expect("G: the child exits 0 (%d) with its report (its last lines: %s)" % [code, lines.slice(-8)],
			code == 0 and report is Dictionary):
		return
	if not _expect("G: the child read %s from %s, its own folder %s (message \"%s\")" % [report["path"], report["user_dir"],
			user_dir, report["message"]], report["user_dir"] == user_dir and report["path"] == seeded and report["message"] == ""):
		return
	for page: String in s3:
		for key: String in s3[page]:
			if not _expect("G: the child holds %s.%s = %s (%s)" % [page, key, s3[page][key], report["values"][page][key]],
					_same(report["values"][page][key], s3[page][key])):
				return
	var engine: Dictionary = report["engine"]
	var buses := {"Master": linear_to_db(0.4), "Engine": linear_to_db(0.3), "Effects": linear_to_db(0.2),
			"Interface": linear_to_db(0.1)}
	var applied: bool = report["values"]["graphics"]["preset"] == "custom" and engine["max_fps"] == 60 \
			and engine.ui_scale == "larger" and is_equal_approx(engine.effective_scale, 1.2) \
			and is_equal_approx(report.root_scale, 1.2) and report.density == 1.0 \
			and is_equal_approx(engine["scale"], 0.8) and engine["msaa_3d"] == Viewport.MSAA_2X \
			and engine["screen_space_aa"] == Viewport.SCREEN_SPACE_AA_DISABLED and engine["shadow_enabled"] \
			and engine["shadow_mode"] == DirectionalLight3D.SHADOW_PARALLEL_2_SPLITS and engine["shadow_max_distance"] == 100.0 \
			and not engine["ssao"] and engine["far"] == [1000.0, 1000.0] \
			and engine["asked"] == {"window": "full_screen", "vsync": "disabled"} and engine["mute"]
	for name: String in buses:
		applied = applied and is_equal_approx(engine["buses"][name], buses[name])
	var instruments: Dictionary = report["instruments"]
	applied = applied and instruments["unit_name"] == _main.texts.text("settings.game.units.mph") \
			and instruments["dial_max"] == 120.0 and report["helps"] == [false, false, false] and report["view"] == 2
	if not _expect("G: the child found S3 applied: %s" % report, applied):
		return
	_report.append("G: a new process on S3, in its own folder for the user's data, found every value, the engine, the buses, the cluster in mph, the helps hidden and the top view as S3 asks")


## G's child, in a new process on the folder the parent seeded: its folder for the user's data must be the parent's
## choice before main exists; then main, the root's child with no store, opens the player's file as the game does, and
## it prints what it found applied.
func _restart_child(user_dir: String) -> void:
	if OS.get_user_data_dir() != user_dir:
		print("SETTINGS RESTART FAIL the folder for the user's data is %s, not %s" % [OS.get_user_data_dir(), user_dir])
		get_tree().quit(1)
		return
	get_window().size = Vector2i(1280, 720)
	await get_tree().process_frame
	if get_viewport().get_visible_rect().size != Vector2(1280, 720):
		get_tree().quit(1)
		return
	var main: Node = load("res://main.tscn").instantiate()
	get_tree().root.add_child(main)
	if main.sim == null:
		print("SETTINGS RESTART FAIL the simulation did not start: " + main.failure)
		get_tree().quit(1)
		return
	for i in STEP_LIMIT:
		if main.sim.tick() > 0 and main._car.visible:
			break
		await get_tree().physics_frame
	var store: RefCounted = main.settings
	var values := {}
	for page: String in store.pages():
		values[page] = {}
		for row: Dictionary in store.rows(page):
			values[page][row["key"]] = store.value(page, row["key"])
	var report := {"user_dir": OS.get_user_data_dir(), "path": store.path, "message": store.message, "values": values,
			"root_scale": main._ui.scale.x, "density": main._ui.density,
			"engine": main._settings_engine.read(), "instruments": main._instruments.shown(),
			"helps": [main._goal.visible, main._switches.visible, main._help.visible], "view": main._view,
			"tick": main.sim.tick()}
	print("SETTINGS RESTART " + JSON.stringify(report, "", true, true))
	get_tree().quit(0)


## H: Defaults on each page, through the screen.
func _part_h() -> void:
	if not _menu.visible:
		await _key(KEY_ESCAPE)
		if not await _until("H: Escape opens the pause menu", func() -> bool: return _menu.screen == "pause"):
			return
	for page: String in _store.pages():
		# As in C.
		if page == "controls":
			continue
		if not await _open_page("H", page):
			return
		if not await _choose("H: Defaults on " + page, "defaults"):
			return
		await _ticks(2)
		var data = JSON.parse_string(FileAccess.get_file_as_string(_store.path))
		for row: Dictionary in _shown_rows(page):
			if row["kind"] == "preset":
				continue
			if not _holds("H: Defaults on " + page, page, row["key"], row["default"], false):
				return
			if not _expect("H: %s.%s left the file (%s)" % [page, row["key"], data],
					data is Dictionary and data.get(page) is Dictionary and not data[page].has(row["key"])):
				return
	await _key(KEY_ESCAPE)
	if not await _until("H: Escape returns to the list", func() -> bool: return _menu.screen == "settings"):
		return
	await _key(KEY_ESCAPE)
	if not await _until("H: Escape returns to the pause menu", func() -> bool: return _menu.screen == "pause"):
		return
	if not _expect("H: the engine-wide values are B's again (%s)" % _engine_wide(), _engine_wide() == _engine_before):
		return
	_report.append("H: Defaults on each page put every value back, took the page's keys out of the file, and the engine as in B")


## I: the store's edges, on files of the check's own.
func _part_i() -> void:
	for step: Callable in [_unknown_content, _numbers, _damaged_files, _empty_file, _unreadable_file, _damaged_pages,
			_newer, _missing_file, _refused_values, _failed_writes, _failed_backups]:
		if not step.call():
			return
	if not await _added_setting():
		return
	if not await _message_fits():
		return
	_report.append("I: unknown, nested and numeric content kept; damaged files and pages backed up and replaced; an empty file replaced with the older backup kept; an unreadable and a newer file left alone and nothing saved; refused values read as defaults; failed writes and backups left every file as it was; a setting added to the description shown with no change to the store; the sound page with a failed backup's message within the window")


## I: unknown keys and pages and nested values survive a change, a preset, a reset of their page, and a reload.
func _unknown_content() -> bool:
	var file := _case("unknown").path_join("settings.json")
	var text := "{\"version\":1,\"game\":{\"units\":\"mph\",\"later_key\":[1,{\"x\":true}]},\"later_page\":{\"a\":[1,2,{\"b\":\"c\"}],\"n\":null}}"
	_write(file, text.to_utf8_buffer())
	var original = JSON.parse_string(text)
	var store: RefCounted = _settings_script.new(file)
	var read: bool = store.value("game", "units") == "mph"
	store.set_value("game", "show_goal", false)
	store.set_value("graphics", "preset", "low")
	store.reset_page("game")
	var again: RefCounted = _settings_script.new(file)
	var data = JSON.parse_string(FileAccess.get_file_as_string(file))
	return _expect("I: unknown content survives a change, a preset, a reset and a reload (%s)" % FileAccess.get_file_as_string(file),
			read and store.message == "" and again.message == "" and data is Dictionary
			and data["game"].get("later_key") == original["game"]["later_key"] and not data["game"].has("units")
			and data["later_page"] == original["later_page"] and data["graphics"]["scale"] == "60"
			and again.value("graphics", "scale") == "60" and again.value("game", "units") == "kmh")


## I: numbers the store does not know survive a change, a reset and a reload as the floats the parser made of them.
func _numbers() -> bool:
	var file := _case("numbers").path_join("settings.json")
	var text := ("{\"version\":1,\"later\":{\"a\":0.1,\"b\":0.3333333333333333,\"c\":0.30000000000000004,\"d\":1e-7,"
			+ "\"e\":123456.789,\"f\":9007199254740992,\"g\":9007199254740994,\"h\":9007199254740993,\"i\":1e99999,"
			+ "\"j\":-1e99999}}")
	_write(file, text.to_utf8_buffer())
	var store: RefCounted = _settings_script.new(file)
	store.set_value("sound", "master", 50)
	store.reset_page("sound")
	var again: RefCounted = _settings_script.new(file)
	again.set_value("game", "units", "mph")
	var data = JSON.parse_string(FileAccess.get_file_as_string(file))
	var later: Dictionary = data["later"] if data is Dictionary and data.get("later") is Dictionary else {}
	var wanted := {"a": 0.1, "b": 1.0 / 3.0, "c": 0.1 + 0.2, "d": 1e-7, "e": 123456.789, "f": 9007199254740992.0,
			"g": 9007199254740994.0, "h": 9007199254740992.0}
	for key: String in wanted:
		if not _expect("I: the number %s reads back as %s (%s, the file: %s)" % [key, wanted[key], later.get(key),
				FileAccess.get_file_as_string(file)], later.get(key) is float and later[key] == wanted[key]):
			return false
	return _expect("I: 1e99999 and -1e99999 read back as infinite, each with its sign (%s, %s)" % [later.get("i"), later.get("j")],
			later.get("i") is float and later.get("j") is float and is_inf(later["i"]) and later["i"] > 0.0
			and is_inf(later["j"]) and later["j"] < 0.0)


## I: a damaged file is kept as settings.damaged.json and replaced by a fresh one, and the defaults are in use.
func _damaged_files() -> bool:
	var cases := {"not-json": "{\"version\": 1,", "list": "[1, 2]", "no-version": "{\"game\": {}}",
			"version-text": "{\"version\": \"1\"}", "version-0": "{\"version\": 0}", "version-1.5": "{\"version\": 1.5}",
			"version-infinite": "{\"version\": 1e99999}", "version-minus-infinite": "{\"version\": -1e99999}"}
	for name: String in cases:
		var folder := _case("damaged-" + name)
		var file := folder.path_join("settings.json")
		_write(file, cases[name].to_utf8_buffer())
		var store: RefCounted = _settings_script.new(file)
		var fresh = JSON.parse_string(FileAccess.get_file_as_string(file))
		if not _expect("I: the damaged file %s is backed up and replaced (backup \"%s\", the file %s, message %s, detail \"%s\")" % [
				name, FileAccess.get_file_as_string(folder.path_join("settings.damaged.json")), fresh, store.message,
				store.detail], FileAccess.get_file_as_bytes(folder.path_join("settings.damaged.json")) == cases[name].to_utf8_buffer()
				and fresh == {"version": 1.0} and store.message == "settings.message.damaged" and store.detail != ""
				and store.saving and _defaults(store)):
			return false
	return true


## I: an empty file reads without error and is replaced; it holds nothing to keep, so an older backup stays.
func _empty_file() -> bool:
	var folder := _case("empty")
	var file := folder.path_join("settings.json")
	var backup := folder.path_join("settings.damaged.json")
	_write(file, PackedByteArray())
	_write(backup, "older backup\n".to_utf8_buffer())
	var store: RefCounted = _settings_script.new(file)
	var fresh = JSON.parse_string(FileAccess.get_file_as_string(file))
	return _expect("I: an empty file is replaced (%s, message %s), the older backup kept (\"%s\")" % [fresh, store.message,
			FileAccess.get_file_as_string(backup)], fresh == {"version": 1.0} and store.message == "settings.message.empty"
			and _defaults(store) and FileAccess.get_file_as_string(backup) == "older backup\n")


## I: a file that cannot be read is left as it is, and so is an older backup: the defaults are in use and nothing is
## saved; once it can be read again, a new store reads it. Its permissions are put back whatever happens.
func _unreadable_file() -> bool:
	var folder := _case("unreadable")
	var file := folder.path_join("settings.json")
	var backup := folder.path_join("settings.damaged.json")
	var text := "{\"version\":1,\"sound\":{\"master\":30}}"
	_write(file, text.to_utf8_buffer())
	_write(backup, "older backup\n".to_utf8_buffer())
	var permissions := FileAccess.get_unix_permissions(file)
	FileAccess.set_unix_permissions(file, 0)
	var refused := FileAccess.open(file, FileAccess.READ) == null
	var seen := {}
	if refused:
		var store: RefCounted = _settings_script.new(file)
		seen = {"message": store.message, "detail": store.detail, "saving": store.saving,
				"master": store.value("sound", "master")}
		store.set_value("sound", "master", 50)
		seen["after"] = store.value("sound", "master")
		store.reset_page("sound")
		seen["temporary"] = FileAccess.file_exists(file + ".new")
	FileAccess.set_unix_permissions(file, permissions)
	if not _expect("I: a file whose permissions are taken is refused by FileAccess.open (a run as root reads it anyway)", refused):
		return false
	if not _expect("I: the unreadable file: %s" % seen, seen["message"] == "settings.message.unreadable" and seen["detail"] != ""
			and not seen["saving"] and seen["master"] == 100 and seen["after"] == 50 and not seen["temporary"]):
		return false
	var again: RefCounted = _settings_script.new(file)
	return _expect("I: the unreadable file and the older backup kept their bytes, and read again: master %s, message \"%s\"" % [
			again.value("sound", "master"), again.message], FileAccess.get_file_as_string(file) == text
			and FileAccess.get_file_as_string(backup) == "older backup\n" and again.value("sound", "master") == 30
			and again.message == "")


## I: a known page that is not an object is backed up and replaced by an empty page; the rest stays as it was.
func _damaged_pages() -> bool:
	for pair: Array in [["null", "null"], ["list", "[1,2]"], ["text", "\"x\""], ["number", "5"]]:
		var folder := _case("damaged-page-" + pair[0])
		var file := folder.path_join("settings.json")
		var text := "{\"version\":1,\"game\":%s,\"sound\":{\"master\":30},\"later\":{\"a\":[1,{\"b\":0.1}]}}" % pair[1]
		_write(file, text.to_utf8_buffer())
		var store: RefCounted = _settings_script.new(file)
		var data = JSON.parse_string(FileAccess.get_file_as_string(file))
		var later = JSON.parse_string("{\"a\":[1,{\"b\":0.1}]}")
		if not _expect("I: the game page as %s is backed up and replaced by an empty page (%s, message %s on %s)" % [pair[0],
				FileAccess.get_file_as_string(file), store.message, store.message_page],
				FileAccess.get_file_as_string(folder.path_join("settings.damaged.json")) == text and data is Dictionary
				and data["game"] == {} and data["sound"] == {"master": 30.0} and data["later"] == later
				and store.message == "settings.message.damaged_page" and store.message_page == "game"
				and store.value("game", "units") == "kmh" and store.value("sound", "master") == 30):
			return false
		store.set_value("game", "units", "mph")
		store.reset_page("game")
		var again: RefCounted = _settings_script.new(file)
		if not _expect("I: after the game page as %s, a change, a reset and a reload work (%s)" % [pair[0],
				FileAccess.get_file_as_string(file)], again.message == "" and again.value("game", "units") == "kmh"
				and again.value("sound", "master") == 30):
			return false
	return true


## I: a file of a newer version is never written: a change lives in memory, and a malformed page reads as defaults.
func _newer() -> bool:
	var folder := _case("newer")
	var file := folder.path_join("settings.json")
	var text := "{\"version\":2,\"sound\":{\"master\":30},\"future\":{\"x\":1}}"
	_write(file, text.to_utf8_buffer())
	var store: RefCounted = _settings_script.new(file)
	var read: bool = store.value("sound", "master") == 30
	store.set_value("sound", "master", 50)
	if not _expect("I: a newer file: read (%s), a change in memory (%s), the bytes untouched, message %s, saving %s" % [read,
			store.value("sound", "master"), store.message, store.saving], read and store.value("sound", "master") == 50
			and FileAccess.get_file_as_string(file) == text and store.message == "settings.message.newer" and not store.saving
			and not FileAccess.file_exists(file + ".new") and not FileAccess.file_exists(folder.path_join("settings.damaged.json"))):
		return false
	var malformed := _case("newer-malformed").path_join("settings.json")
	var bad := "{\"version\":2,\"game\":null}"
	_write(malformed, bad.to_utf8_buffer())
	var other: RefCounted = _settings_script.new(malformed)
	return _expect("I: a newer file with a malformed page: untouched, no backup, message %s, the game page's defaults" % other.message,
			FileAccess.get_file_as_string(malformed) == bad and other.message == "settings.message.newer"
			and not FileAccess.file_exists(malformed.get_base_dir().path_join("settings.damaged.json"))
			and other.value("game", "units") == "kmh" and other.value("game", "show_goal") == true)


## I: no file: the defaults, and nothing written until the first change.
func _missing_file() -> bool:
	var file := _case("missing").path_join("settings.json")
	var store: RefCounted = _settings_script.new(file)
	var none: bool = not FileAccess.file_exists(file) and store.message == "" and _defaults(store)
	store.set_value("game", "units", "mph")
	return _expect("I: a missing file stays missing until the first change (%s), then holds it (%s)" % [none,
			FileAccess.get_file_as_string(file)], none and _file_value(file, "game", "units") == "mph")


## I: a value its kind refuses reads as the default and stays in the file.
func _refused_values() -> bool:
	var older := _case("no-interface-key").path_join("settings.json")
	var bytes := '{"version":1,"graphics":{"scale":"80"}}'.to_utf8_buffer()
	_write(older, bytes)
	var old: RefCounted = _settings_script.new(older)
	if not _expect("I: an older file keeps its 3D scale and defaults to Automatic",
			old.value("graphics", "ui_scale") == "auto" and old.value("graphics", "scale") == "80"
			and FileAccess.get_file_as_bytes(older) == bytes):
		return false
	for case: Array in [["game", "units", "\"furlongs\""], ["sound", "master", "55"], ["sound", "master", "30.5"],
			["sound", "master", "-10"], ["sound", "master", "\"loud\""], ["sound", "master", "1e99999"],
			["graphics", "ui_scale", '"unknown"'], ["graphics", "ui_scale", "false"], ["game", "show_goal", "null"]]:
		var file := _case("refused-%s-%s" % [case[1], case[2].md5_text().left(6)]).path_join("settings.json")
		var text := "{\"version\":1,\"%s\":{\"%s\":%s}}" % case
		_write(file, text.to_utf8_buffer())
		var store: RefCounted = _settings_script.new(file)
		var default = _store_row(case[0], case[1])["default"]
		if not _expect("I: %s.%s = %s reads as the default %s (%s) and stays in the file" % [case[0], case[1], case[2], default,
				store.value(case[0], case[1])], _same(store.value(case[0], case[1]), default)
				and FileAccess.get_file_as_string(file) == text and store.message == ""):
			return false
	return true


## I: a write that fails leaves the file as it was and no temporary file behind, keeps the value in memory and says
## so; the next change tries again.
func _failed_writes() -> bool:
	# A folder where settings.json.new would be: the temporary file cannot be opened.
	var file := _case("write-temporary").path_join("settings.json")
	_write(file, "{\"version\":1}".to_utf8_buffer())
	DirAccess.make_dir_absolute(file + ".new")
	var store: RefCounted = _settings_script.new(file)
	var accepted: bool = store.set_value("game", "units", "mph")
	if not _expect("I: a folder at settings.json.new: the value in memory (%s), the file as it was, message %s (%s)" % [
			store.value("game", "units"), store.message, store.detail], accepted and store.value("game", "units") == "mph"
			and FileAccess.get_file_as_string(file) == "{\"version\":1}" and store.message == "settings.message.unsaved"
			and store.detail != "" and DirAccess.dir_exists_absolute(file + ".new")):
		return false
	DirAccess.remove_absolute(file + ".new")
	store.set_value("game", "show_goal", false)
	if not _expect("I: once the folder is gone, the next change saves both (%s, message \"%s\")" % [
			FileAccess.get_file_as_string(file), store.message], store.message == ""
			and _file_value(file, "game", "units") == "mph" and _file_value(file, "game", "show_goal") == false):
		return false
	# A folder holding a file where settings.json would be: no file to read, and the rename fails.
	var folder := _case("write-rename")
	var blocked := folder.path_join("settings.json")
	DirAccess.make_dir_absolute(blocked)
	_write(blocked.path_join("inside.txt"), "inside\n".to_utf8_buffer())
	var renaming: RefCounted = _settings_script.new(blocked)
	var defaults: bool = renaming.message == "" and _defaults(renaming)
	renaming.set_value("game", "units", "mph")
	if not _expect("I: a folder at settings.json: the defaults (%s), then the rename fails (message %s, %s), the folder and its file kept, no temporary file" % [
			defaults, renaming.message, renaming.detail], defaults and renaming.message == "settings.message.unsaved"
			and renaming.value("game", "units") == "mph" and DirAccess.dir_exists_absolute(blocked)
			and FileAccess.get_file_as_string(blocked.path_join("inside.txt")) == "inside\n"
			and not FileAccess.file_exists(blocked + ".new")):
		return false
	# A write that fails without saying so: half the bytes written, success reported; the read-back catches it.
	var half_script := _half_writing_store()
	if not _expect("I: the half-writing store compiles", half_script != null):
		return false
	var silent := _case("write-silent").path_join("settings.json")
	_write(silent, "{\"version\":1}".to_utf8_buffer())
	var half: RefCounted = half_script.new(silent)
	half.set_value("game", "units", "mph")
	return _expect("I: a write that fails without saying so is caught by the read-back: message %s (%s), the file as it was, no temporary file" % [
			half.message, half.detail], half.message == "settings.message.unsaved" and half.value("game", "units") == "mph"
			and FileAccess.get_file_as_string(silent) == "{\"version\":1}" and not FileAccess.file_exists(silent + ".new"))


## I: a backup that fails leaves the damaged file as it is; the defaults are in use and nothing is saved.
func _failed_backups() -> bool:
	var folder := _case("backup-rename")
	var file := folder.path_join("settings.json")
	_write(file, "not json".to_utf8_buffer())
	DirAccess.make_dir_absolute(folder.path_join("settings.damaged.json"))
	_write(folder.path_join("settings.damaged.json/inside.txt"), "inside\n".to_utf8_buffer())
	var store: RefCounted = _settings_script.new(file)
	var first := [store.message, store.detail, store.saving, _defaults(store)]
	store.set_value("game", "units", "mph")
	if not _expect("I: a folder at settings.damaged.json: the damaged file kept, not saved (%s), a change in memory only" % [first],
			first[0] == "settings.message.not_backed_up" and first[1] != "" and not first[2] and first[3]
			and FileAccess.get_file_as_string(file) == "not json" and store.value("game", "units") == "mph"
			and not FileAccess.file_exists(file + ".new")):
		return false
	var silent_folder := _case("backup-silent")
	var silent := silent_folder.path_join("settings.json")
	_write(silent, "not json".to_utf8_buffer())
	var half: RefCounted = _half_writing_store().new(silent)
	return _expect("I: a backup that fails without saying so: message %s (%s), saving %s, the damaged file kept, no backup" % [
			half.message, half.detail, half.saving], half.message == "settings.message.not_backed_up" and not half.saving
			and FileAccess.get_file_as_string(silent) == "not json" and _defaults(half)
			and not FileAccess.file_exists(silent_folder.path_join("settings.damaged.json")))


## A store whose one step that writes bytes writes only the first half and reports success: what a failure that
## nothing reports (in FileAccess.close) would leave.
func _half_writing_store() -> GDScript:
	var script := GDScript.new()
	script.source_code = ("extends \"res://settings.gd\"\n\n\n"
			+ "func _write_bytes(target: String, bytes: PackedByteArray) -> String:\n"
			+ "\treturn super._write_bytes(target, bytes.slice(0, bytes.size() / 2))\n")
	return script if script.reload() == OK else null


## I: a setting added to a copy of the description shows in the store and on the game page's screen, with no change to
## either.
func _added_setting() -> bool:
	var description := _files.path_join("description.csv")
	var text := FileAccess.get_file_as_string(ProjectSettings.globalize_path(DESCRIPTION)).strip_edges(false, true)
	_write(description, (text + "\ngame,show_compass,switch,off,,,,\n").to_utf8_buffer())
	var file := _case("added").path_join("settings.json")
	var store: RefCounted = _settings_script.new(file, description)
	var keys: Array = store.rows("game").map(func(row: Dictionary) -> String: return row["key"])
	var read: bool = keys.has("show_compass") and store.value("game", "show_compass") == false
	var saved: bool = store.set_value("game", "show_compass", true) and _file_value(file, "game", "show_compass") == true
	var real: RefCounted = _main._settings_menu.store
	_main._settings_menu.store = store
	var opened: bool = await _open_page("I: the added setting", "game")
	var ids: Array = _menu.row_ids()
	var shown: String = _menu.row_value("show_compass")
	if opened:
		await _key(KEY_ESCAPE)
		await _key(KEY_ESCAPE)
		opened = await _until("I: back to the pause menu", func() -> bool: return _menu.screen == "pause")
	_main._settings_menu.store = real
	return _expect("I: the added setting show_compass in the store (%s, %s) and on the game page (%s, shown \"%s\")" % [keys,
			read, ids, shown], read and saved and opened and ids.has("show_compass")
			and shown == _main.texts.text("settings.switch.on"))


## I (external review round 1, F2): the store of a failed backup, whose message is among the longest, on the sound page,
## the tallest screen: the message shows in the note, and the menu stays within the game's window of 1280 by 720.
func _message_fits() -> bool:
	var folder := _case("backup-layout")
	var file := folder.path_join("settings.json")
	_write(file, "not json".to_utf8_buffer())
	DirAccess.make_dir_absolute(folder.path_join("settings.damaged.json"))
	_write(folder.path_join("settings.damaged.json/inside.txt"), "inside\n".to_utf8_buffer())
	var store: RefCounted = _settings_script.new(file)
	var start: String = _menu.screen
	var real: RefCounted = _main._settings_menu.store
	_main._settings_menu.store = store
	var opened: bool = await _open_page("I: the long message", "sound")
	# Until the wrapped lines have their places: the panel the same for three frames running.
	var panel: Rect2 = _menu.get_global_rect()
	var same := 0
	for i in 60:
		await get_tree().process_frame
		same = same + 1 if _menu.get_global_rect() == panel else 0
		panel = _menu.get_global_rect()
		if same >= 3:
			break
	var message: String = _main._settings_menu.message_text()
	var note: String = _menu.note_text()
	# The game's window (game/project.godot) where it would stand: without a screen the window is 64 by 64, and the
	# menu is centred on it, as in game/tests/menu.gd.
	var size := Vector2(ProjectSettings.get_setting("display/window/size/viewport_width"),
			ProjectSettings.get_setting("display/window/size/viewport_height"))
	var window := Rect2(get_viewport().get_visible_rect().get_center() - size / 2, size)
	if opened:
		await _key(KEY_ESCAPE)
		await _key(KEY_ESCAPE)
		opened = await _until("I: back to the " + start, func() -> bool: return _menu.screen == start)
	_main._settings_menu.store = real
	return _expect("I: the sound page with a failed backup's message (%s, the note \"%s\"): the panel %s within the window %s" % [
			store.message, note, panel, window], opened and store.message == "settings.message.not_backed_up"
			and message != "" and note.contains(message) and window.encloses(panel))


## J: a second language from a copy of the texts: the language row, the texts it switches, the file.
func _part_j() -> void:
	var copy := _files.path_join("texts-de.csv")
	var lines := FileAccess.get_file_as_string(ProjectSettings.globalize_path(TEXTS)).split("\n")
	var german := {"language.name": "Deutsch", "menu.settings": "Einstellungen", "settings.game": "Spiel"}
	var out: Array[String] = []
	for i in lines.size():
		var line: String = lines[i]
		if line == "":
			out.append(line)
		elif i == 0:
			out.append(line + ",de")
		else:
			var key := line.get_slice(",", 0)
			out.append(line + "," + ("\"%s\"" % german[key] if german.has(key) else ""))
	_write(copy, "\n".join(out).to_utf8_buffer())
	var texts: RefCounted = _texts_script.new("en", copy)
	if not _expect("J: the copy has English and Deutsch (%s)" % [texts.languages()], texts.languages() == ["en", "de"]):
		return
	_main.texts = texts
	_main._settings_menu.texts = texts
	if not await _open_page("J", "game"):
		return
	if not _expect("J: the game page shows the language row, English (%s, \"%s\")" % [_menu.row_ids(), _menu.row_value("language")],
			_menu.row_ids().has("language") and _menu.row_value("language") == "English"):
		return
	if not await _focus("J", "language"):
		return
	await _key(KEY_RIGHT)
	if not await _until("J: Right switches the texts: the page's heading reads Spiel",
			func() -> bool: return _menu.heading_text() == "Spiel"):
		return
	var again: RefCounted = _settings_script.new(_store.path)
	if not _expect("J: Deutsch: the texts' language %s, the row \"%s\", the file %s, a store opened again %s" % [
			_main.texts.language, _menu.row_value("language"), _file_value(_store.path, "game", "language"),
			again.value("game", "language")], _main.texts.language == "de" and _menu.row_value("language") == "Deutsch"
			and _menu.focused_id() == "language" and _file_value(_store.path, "game", "language") == "de"
			and again.value("game", "language") == "de"):
		return
	await _key(KEY_ESCAPE)
	if not await _until("J: the list's heading reads Einstellungen",
			func() -> bool: return _menu.screen == "settings" and _menu.heading_text() == "Einstellungen"):
		return
	await _key(KEY_ENTER)
	if not await _until("J: the game page again", func() -> bool: return _menu.screen == "settings.game"):
		return
	if not await _focus("J", "language"):
		return
	await _key(KEY_LEFT)
	if not await _until("J: Left switches back to English",
			func() -> bool: return _menu.heading_text() == "Game" and _main.texts.language == "en"):
		return
	await _key(KEY_ESCAPE)
	await _key(KEY_ESCAPE)
	if not await _until("J: back to the pause menu", func() -> bool: return _menu.screen == "pause"):
		return
	_main.texts = _texts_script.new()
	_main._settings_menu.texts = _main.texts
	_report.append("J: with a second language the game page showed the language row; Deutsch switched the page, the list and the file, and English came back")


## K: the HUD's anchors, so that full screen keeps the layout; in the game's window of 1280 by 720 each stands where it
## stood before the settings.
func _part_k() -> void:
	var cluster: Control = _main._instruments
	var help: Label = _main._help
	var stop: Label = _main._stop_sign
	var anchors := func(control: Control) -> Array:
		return [control.anchor_left, control.anchor_top, control.anchor_right, control.anchor_bottom]
	var offsets := func(control: Control) -> Array:
		return [control.offset_left, control.offset_top, control.offset_right, control.offset_bottom]
	if not _expect("K: the cluster anchored at the bottom right %s, offsets %s: at 1280 by 720, (698, 518) and 568 by 190" % [
			anchors.call(cluster), offsets.call(cluster)], anchors.call(cluster) == [1.0, 1.0, 1.0, 1.0]
			and offsets.call(cluster) == [-582.0, -202.0, -14.0, -12.0] and 1280.0 - 582.0 == 698.0 and 720.0 - 202.0 == 518.0):
		return
	if not _expect("K: the keys anchored %s, offsets %s, growing up: at 1280 their right edge at 674, 24 px left of the cluster" % [
			anchors.call(help), offsets.call(help)], anchors.call(help) == [0.0, 1.0, 1.0, 1.0]
			and offsets.call(help) == [24.0, -12.0, -606.0, -12.0] and help.grow_vertical == Control.GROW_DIRECTION_BEGIN
			and 1280.0 - 606.0 == 698.0 - 24.0):
		return
	if not _expect("K: STOP anchored at the middle %s, its top left at offsets %s: at 1280 by 720, (520, 260)" % [
			anchors.call(stop), offsets.call(stop)], anchors.call(stop) == [0.5, 0.5, 0.5, 0.5]
			and stop.offset_left == -120.0 and stop.offset_top == -100.0 and 640.0 - 120.0 == 520.0 and 360.0 - 100.0 == 260.0):
		return
	_report.append("K: the cluster, the keys and STOP anchored to the window's corner, bottom and middle, where 1280 by 720 puts them as before")


## M: the player's own files are as they were before the run.
func _part_m() -> void:
	var now := _player_state()
	if not _expect("M: the player's user://settings.json, its backup and its temporary file are as before (%s)" % [now.keys()],
			now == _player_files):
		return
	_report.append("M: the player's own settings files untouched (%s)" % [_player_files.values().map(
			func(bytes) -> String: return "absent" if bytes == null else "%d bytes" % bytes.size())])


## The player's own files in Godot's folder for the user's data: their bytes, or null when absent.
func _player_state() -> Dictionary:
	var state := {}
	for name: String in ["settings.json", "settings.damaged.json", "settings.json.new"]:
		var path := OS.get_user_data_dir().path_join(name)
		state[name] = FileAccess.get_file_as_bytes(path) if FileAccess.file_exists(path) else null
	return state


## The values that belong to the whole engine, which only the player's store or a store handed in changes.
func _engine_wide() -> Dictionary:
	var viewport := get_viewport()
	return {"max_fps": Engine.max_fps, "scale": viewport.scaling_3d_scale, "msaa_3d": viewport.msaa_3d,
			"screen_space_aa": viewport.screen_space_aa}


## After a step on a page: the store, the file read fresh from disk (when the step changed the value), the row's text
## and the engine (as the check works it out itself) hold `value`.
func _holds(step: String, page: String, key: String, value, changed: bool) -> bool:
	var row := _store_row(page, key)
	var stored = _store.value(page, key)
	var in_file = _file_value(_store.path, page, key)
	var shown: String = _menu.row_value(key)
	var wanted := _value_text(page, row, value)
	var mismatch := _engine_mismatch(page, key, value)
	return _expect("%s: %s.%s holds %s (the store %s, the file %s, shown \"%s\", %s)" % [step, page, key, value, stored,
			in_file, shown, mismatch if mismatch != "" else "the engine as asked"], _same(stored, value)
			and (not changed or _same(in_file, value)) and shown == wanted and mismatch == "")


## What the engine (or main's own display) holds for one setting, as the check works it out from the value: "" when it
## holds what the value asks for, else what it holds.
func _engine_mismatch(page: String, key: String, value) -> String:
	var engine: RefCounted = _main._settings_engine
	var viewport := get_viewport()
	match "%s.%s" % [page, key]:
		"game.units":
			var shown: Dictionary = _main._instruments.shown()
			var speed := "25 mph" if value == "mph" else "40 km/h"
			var goal: String = _main.texts.text("exercise.emergency_stop.goal")
			var why: String = _main.texts.text("fault.slow_reaction.why")
			var ok: bool = shown["unit_name"] == _main.texts.text("settings.game.units." + value) \
					and shown["dial_max"] == (120.0 if value == "mph" else 200.0) and goal.contains(speed) and why.contains(speed)
			return "" if ok else "the cluster %s; the goal \"%s\"; the why \"%s\"" % [shown, goal, why]
		"game.start_view", "game.language":
			return ""
		"game.show_goal":
			return "" if _main._goal.visible == value else "the goal shown %s" % _main._goal.visible
		"game.show_look":
			return "" if _main._switches.visible == value else "where the driver looks shown %s" % _main._switches.visible
		"game.show_keys":
			return "" if _main._help.visible == value else "the keys shown %s" % _main._help.visible
		"graphics.window":
			return "" if engine.asked.get("window") == value else "asked %s" % engine.asked
		"graphics.vsync":
			return "" if engine.asked.get("vsync") == ("enabled" if value else "disabled") else "asked %s" % engine.asked
		"graphics.max_fps":
			return "" if Engine.max_fps == int(value) else "Engine.max_fps %d" % Engine.max_fps
		"graphics.ui_scale":
			var expected := 1.2 if value == "larger" and get_window().size == Vector2i(1280, 720) else 1.0
			return "" if _interface(value, expected) else "interface %s" % engine.read()
		"graphics.scale":
			return "" if is_equal_approx(viewport.scaling_3d_scale, int(value) / 100.0) else "scale %f" % viewport.scaling_3d_scale
		"graphics.antialiasing":
			var looks := {"off": [Viewport.MSAA_DISABLED, Viewport.SCREEN_SPACE_AA_DISABLED],
					"fxaa": [Viewport.MSAA_DISABLED, Viewport.SCREEN_SPACE_AA_FXAA],
					"msaa_2x": [Viewport.MSAA_2X, Viewport.SCREEN_SPACE_AA_DISABLED],
					"msaa_4x": [Viewport.MSAA_4X, Viewport.SCREEN_SPACE_AA_DISABLED],
					"msaa_8x": [Viewport.MSAA_8X, Viewport.SCREEN_SPACE_AA_DISABLED]}
			var held := [viewport.msaa_3d, viewport.screen_space_aa]
			return "" if held == looks[value] else "MSAA and screen-space AA %s" % [held]
		"graphics.shadows":
			var sun: DirectionalLight3D = _main._sun
			var looks := {"off": [false], "low": [true, DirectionalLight3D.SHADOW_ORTHOGONAL, 60.0],
					"medium": [true, DirectionalLight3D.SHADOW_PARALLEL_2_SPLITS, 100.0],
					"high": [true, _shadow_default, 150.0]}
			var held: Array = [false] if not sun.shadow_enabled else [true, sun.directional_shadow_mode,
					sun.directional_shadow_max_distance]
			return "" if held == looks[value] else "the sun's shadows %s" % [held]
		"graphics.draw_distance":
			var held := [_main._cameras[0].far, _main._cameras[1].far]
			return "" if held == [float(value), float(value)] else "far %s" % [held]
		"graphics.ambient_occlusion":
			return "" if _main._environment.ssao_enabled == value else "SSAO %s" % _main._environment.ssao_enabled
		"sound.master", "sound.engine", "sound.effects", "sound.interface":
			var wanted := linear_to_db(value / 100.0) if value > 0 else -80.0
			var held := AudioServer.get_bus_volume_db(AudioServer.get_bus_index(key.capitalize()))
			return "" if is_equal_approx(held, wanted) else "the bus %s at %.3f dB" % [key.capitalize(), held]
		"sound.mute":
			var muted := AudioServer.is_bus_mute(AudioServer.get_bus_index("Master"))
			return "" if muted == value else "Master muted %s" % muted
	return "no reading for %s.%s" % [page, key]


func _interface(choice: String, expected: float) -> bool:
	var engine: Dictionary = _main._settings_engine.read()
	return engine.ui_scale == choice and _main._ui.density == 1.0 \
			and is_equal_approx(engine.effective_scale, expected) \
			and _main._ui.scale.is_equal_approx(Vector2.ONE * expected)


## The text a row shows for `value`, as the check works it out from the texts.
func _value_text(page: String, row: Dictionary, value) -> String:
	match row["kind"]:
		"choice", "preset":
			return _main.texts.text("settings.%s.%s.%s" % [page, row["key"], value])
		"switch":
			return _main.texts.text("settings.switch.on" if value else "settings.switch.off")
		"volume":
			return _main.texts.text("settings.volume.value").format({"value": value})
		"language":
			return _main.texts.language_name(value)
	return str(value)


## A row's values in their order, as the check works them out from its kind.
func _options(row: Dictionary) -> Array:
	match row["kind"]:
		"choice", "preset":
			return row["values"]
		"switch":
			return [false, true]
		"volume":
			return range(0, 101, 10)
		"language":
			return _main.texts.languages()
	return []


## The rows the page shows: the language row only once the texts have two languages.
func _shown_rows(page: String) -> Array[Dictionary]:
	var rows: Array[Dictionary] = []
	for row: Dictionary in _store.rows(page):
		if row["kind"] != "language" or _main.texts.languages().size() >= 2:
			rows.append(row)
	return rows


func _store_row(page: String, key: String) -> Dictionary:
	for row: Dictionary in _store.rows(page):
		if row["key"] == key:
			return row
	return {}


## Every setting of `store` reads as its default.
func _defaults(store: RefCounted) -> bool:
	for page: String in store.pages():
		for row: Dictionary in store.rows(page):
			if row["kind"] != "preset" and not _same(store.value(page, row["key"]), row["default"]):
				return false
	return true


## The value in the file `path` under `page` and `key`, read fresh, or null (also while there is no file yet).
func _file_value(path: String, page: String, key: String):
	if not FileAccess.file_exists(path):
		return null
	var data = JSON.parse_string(FileAccess.get_file_as_string(path))
	if not data is Dictionary or not data.get(page) is Dictionary:
		return null
	return data[page].get(key)


## Equal values, a number equal to a number whatever its type (the file's numbers read back as floats).
func _same(a, b) -> bool:
	if (a is int or a is float) and (b is int or b is float):
		return float(a) == float(b)
	return typeof(a) == typeof(b) and a == b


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
			"finished_at": sim.finished_at(), "vehicles": vehicles}


## Opens the page `page`: from the main menu or the pause menu by Settings, from another page by Escape to the list.
func _open_page(step: String, page: String) -> bool:
	if _menu.screen in ["main", "pause"]:
		if not await _choose(step + ": Settings", "settings"):
			return false
		if not await _until(step + ": the settings' list", func() -> bool: return _menu.screen == "settings"):
			return false
	elif _menu.screen.begins_with("settings."):
		await _key(KEY_ESCAPE)
		if not await _until(step + ": Escape to the list", func() -> bool: return _menu.screen == "settings"):
			return false
	var pages: Array[String] = _store.pages()
	pages.append("back")
	if not _expect("%s: the list's rows %s are the pages, then Back, under \"%s\"" % [step, _menu.row_ids(), _menu.heading_text()],
			_menu.row_ids() == pages and _menu.heading_text() == _main.texts.text("menu.settings")):
		return false
	if not await _choose(step + ": the page " + page, page):
		return false
	return await _until(step + ": the page " + page, func() -> bool: return _menu.screen == "settings." + page)


## Up or Down to the row `id`, by the rows' order.
func _focus(step: String, id: String) -> bool:
	var ids: Array = _menu.row_ids()
	if not _expect("%s: the row %s is there (%s)" % [step, id, ids], ids.has(id)):
		return false
	var moves: int = ids.find(id) - ids.find(_menu.focused_id())
	for i in absi(moves):
		await _key(KEY_DOWN if moves > 0 else KEY_UP)
	return await _until(step + ": the focus on " + id, func() -> bool: return _menu.focused_id() == id)


## The row `id`, then Enter.
func _choose(step: String, id: String) -> bool:
	if not await _focus(step, id):
		return false
	await _key(KEY_ENTER)
	return true


## The drive stands: the tick read ten frames from now is the tick sixty frames after that.
func _stands(step: String) -> bool:
	await _ticks(10)
	var tick := _tick()
	await _ticks(60)
	return _expect("%s (tick %d, then %d)" % [step, tick, _tick()], _tick() == tick)


func _case(name: String) -> String:
	var folder := _files.path_join("i").path_join(name)
	DirAccess.make_dir_recursive_absolute(folder)
	return folder


func _write(path: String, bytes: PackedByteArray) -> void:
	var file := FileAccess.open(path, FileAccess.WRITE)
	if file != null:
		file.store_buffer(bytes)
		file.close()


## Presses and releases `key`, a real key event through Godot's input routing, then waits until the game took it.
func _key(key: Key) -> void:
	for pressed: bool in [true, false]:
		var event := InputEventKey.new()
		event.keycode = key
		event.physical_keycode = key
		event.pressed = pressed
		Input.parse_input_event(event)
	await _taken()


## Presses and releases the gamepad's `button` (of device 0; the game binds every gamepad), then waits until the game
## took it.
func _pad(button: JoyButton) -> void:
	for pressed: bool in [true, false]:
		var event := InputEventJoypadButton.new()
		event.device = 0
		event.button_index = button
		event.pressed = pressed
		Input.parse_input_event(event)
	await _taken()


## Waits until the events just sent were taken, and at least two physics frames. Godot takes them at the start of its
## next frame, before that frame's physics steps; a frame may run several physics steps (two or three under a cap of
## 30 frames a second), so two physics frames alone can end before it. Two process frames always span that start.
func _taken() -> void:
	var physics := Engine.get_physics_frames()
	for i in 2:
		await get_tree().process_frame
	while Engine.get_physics_frames() < physics + 2:
		await get_tree().physics_frame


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
	_finish(false, "%s: not reached in %d frames; %s" % [step, limit, _shows()])
	return false


## Fails the check, naming `step` and what the game shows, unless `ok`.
func _expect(step: String, ok: bool) -> bool:
	if not ok and not _done:
		_finish(false, "%s; %s" % [step, _shows()])
	return ok and not _done


## What the game shows, for a failure's message.
func _shows() -> String:
	if _main == null or _menu == null:
		return "no main"
	return "screen \"%s\", rows %s, focus \"%s\", exercise %s, tick %d, paused %s, the store's message \"%s\" (%s)" % [
			_menu.screen, _menu.row_ids(), _menu.focused_id(), _main.exercise, _tick(), _main.get("_paused"),
			_store.message if _store != null else "", _store.detail if _store != null else ""]


func _tick() -> int:
	return _main.sim.tick() if _main != null and _main.sim != null else -1


func _finish(ok: bool, detail: String) -> void:
	if _done:
		return
	_done = true
	print(("SETTINGS OK " if ok else "SETTINGS FAIL ") + detail)
	get_tree().quit(0 if ok else 1)
