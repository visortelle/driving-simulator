# T-2262: the ordinary picture run, with a window. Reopen the expected files independently of the manifest.
# With --case=files instead, check the writer on real PNGs and the wait on a real drive, without a renderer.
#   run="$(mktemp -d "$PWD/local/checks/picture_output.XXXXXX")"
#   ./run.sh --resolution 1280x720 --log-file "$run/check.log" res://tests/picture_output.tscn --quit-after 30000 -- --run-dir="$run"
extends Node

const LocalHome := preload("res://local_home.gd")
var _files_only := OS.get_cmdline_user_args().has("--case=files")
var _scene := "PICTURE FILES" if _files_only else "PICTURE OUTPUT"
var _main: Node
var _folder := ""
var _before := {}
var _verified := 0


func _ready() -> void:
	if not LocalHome.inside():
		print(_scene, " FAIL ", LocalHome.outside())
		get_tree().quit(1)
		return
	_before = _player_files()
	var run := ""
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--run-dir="):
			run = arg.trim_prefix("--run-dir=").simplify_path()
	var checks := ProjectSettings.globalize_path("res://../local/checks").simplify_path()
	_folder = "res://../local/checks".path_join(run.get_file()).path_join("pictures")
	if run.get_base_dir() != checks or not DirAccess.dir_exists_absolute(run) or DirAccess.open(checks).is_link(run.get_file()) \
			or DirAccess.make_dir_absolute(_folder) != OK:
		_finish("give --run-dir a fresh folder under local/checks")
		return
	_main = load("res://main.tscn").instantiate()
	_main.replay_file = _folder.path_join("test.replay")
	add_child(_main)
	if _main.sim == null:
		_finish("the simulation did not start")
		return
	_main._shots_folder = _folder
	if _files_only:
		_finish(await _files())
		return
	if DisplayServer.get_name() == "headless":
		_finish("the pictures need a window")
		return
	var size := get_window().size
	if not await _main._take_screenshots():
		_finish("the picture run failed")
		return
	_finish(_check(_expected(), size))


func _expected() -> Array[String]:
	var names: Array[String] = ["menu-main", "menu-modes", "menu-vehicles", "menu-settings", "menu-pause",
			"menu-settings-controls-end", "menu-settings-controls-listening", "menu-settings-controls-refused",
			"menu-settings-controls-long", "drive-help", "drive-help-hidden",
			"vehicle-three-axle-side", "vehicle-three-axle-rear", "district-lights",
			"district-stop-sign", "district-signs", "district-overview", "district-map", "district-route-driving",
			"settings-draw-300", "settings-draw-3000", "view-behind", "view-driver", "view-top", "instruments",
			"settings-full-screen"]
	for page: String in _main.settings.pages():
		names.append("menu-settings-" + page)
	for mode: Dictionary in _main.modes.all():
		for key: String in mode.exercises:
			names.append("exercise-%s-start" % key)
			names.append("exercise-%s-above" % key)
	return names


func _check(names: Array[String], size: Vector2i) -> String:
	var manifest = JSON.parse_string(FileAccess.get_file_as_string(_folder.path_join("manifest.json")))
	if not manifest is Dictionary:
		return "missing or unreadable manifest.json"
	for name in names:
		var file := name + ".png"
		var row: Dictionary = manifest.get(file, {})
		if row.get("view", "") == "" or row.get("tick", 0) <= 0 or row.get("exercise", "") == "" \
				or row.get("settings", {}).is_empty() or row.get("state", {}).is_empty():
			return file + " lacks its drive in manifest.json"
		var expected := Vector2i(row.get("width", 0), row.get("height", 0))
		var image := Image.new()
		if name == "settings-full-screen":
			if expected == size or row.settings.graphics.window != "full_screen" \
					or row.engine.display_mode != DisplayServer.WINDOW_MODE_FULLSCREEN:
				return file + " lacks the full-screen dimensions"
		elif expected != size:
			return file + " has the wrong window dimensions"
		if image.load(_folder.path_join(file)) != OK or image.get_size() != expected:
			return file + " is missing, unreadable or the wrong size"
		if name in ["drive-help", "drive-help-hidden"] and (row.settings.game.show_keys != (name == "drive-help") \
				or row.settings.controls.bindings != manifest["menu-settings-controls-long.png"].settings.controls.bindings):
			return file + " lost the help setting or the long assignment"
		if name == "moving" and (row.state.speed_kmh <= 0 or row.view != "behind" \
				or row.settings.graphics.draw_distance != "300" or row.tick >= manifest["sample.png"].tick):
			return file + " lost the earlier view, tick, draw distance or speed"
		if name == "sample" and (row.view != "driver" or row.settings.graphics.draw_distance != "3000"):
			return file + " lost the driver's view or draw distance"
		if name in ["instruments", "sample"] and (not is_zero_approx(row.state.speed_kmh) or row.state.display_speed != 0 \
				or not row.state.lamps.hazard or not row.state.lamps.main or not row.state.lamps.handbrake \
				or not row.state.lamps.horn or row.state.wipers != "fast"):
			return file + " does not show the stationary car with its lamps lit"
		_verified += 1
	if manifest.size() != names.size():
		return "unexpected pictures in manifest.json"
	return ""


func _files() -> String:
	var random := RandomNumberGenerator.new()
	random.seed = 2262
	print("PICTURE FILES seed ", random.seed)
	var image := Image.create(random.randi_range(32, 64), random.randi_range(16, 31), false, Image.FORMAT_RGB8)
	if DirAccess.make_dir_absolute(_folder.path_join("blocked.png")) != OK:
		return "could not block the destination"
	var error: String = _main._write_picture("blocked.png", image, image.get_size())
	if not error.contains("blocked.png"):
		return "accepted an unwritable destination"
	print("PICTURE FILES ", error)
	for axis in 2:
		var wrong := image.get_size()
		wrong[axis] += random.randi_range(1, 10)
		error = _main._write_picture("wrong.png", image, wrong)
		if not error.contains("wrong.png"):
			return "accepted the wrong dimensions"
		print("PICTURE FILES ", error)
	if not _main.start_exercise("free"):
		return "could not start free driving"
	_main.settings.set_value("graphics", "draw_distance", "300")
	await _main.drive_off()
	_main.autopilot = {"throttle": 0.6, "brake": 0.0, "steer": 0.0, "handbrake": false}
	for press: String in ["hazard", "lights", "lights", "wipers", "wipers"]:
		_main.sim.press(press)
		for frame in 3:
			await get_tree().physics_frame
	while _main.sim.speed_kmh() < 30.0:
		await get_tree().process_frame
	_main.autopilot = {"throttle": 0.0, "brake": 1.0, "steer": 0.0, "handbrake": true, "horn": true}
	# Hold one real state with all the lamps lit. Speed alone must prevent the stationary picture.
	while not (_main._instruments.lamps.hazard and _main._instruments.lamps.horn):
		if _main.sim.speed_kmh() < 1.0:
			return "did not see the lamps lit while moving"
		await get_tree().process_frame
	_main.set_process(false)
	error = await _main._wait_for_instruments(100, get_tree().process_frame)
	_main.set_process(true)
	if not error.contains("instruments.png") or not error.contains("timed out"):
		return "missed the instruments.png timeout"
	print("PICTURE FILES ", error)
	error = _main._write_picture("moving.png", image, image.get_size())
	if error != "":
		return error
	_main._set_view(1)
	_main.settings.set_value("graphics", "draw_distance", "3000")
	error = await _main._wait_for_instruments(10000, get_tree().process_frame)
	if error != "" or not is_zero_approx(_main.sim.speed_kmh()):
		return "did not wait for zero, speed %s km/h" % _main.sim.speed_kmh()
	error = _main._write_picture("sample.png", image, image.get_size())
	if error != "":
		return error
	error = _main._save_manifest()
	return _check(["moving", "sample"], image.get_size()) if error == "" else error


func _player_files() -> Dictionary:
	var files := {}
	for file: String in ["settings.json", "settings.damaged.json", "settings.json.new", "replays/last.replay"]:
		var path := "user://".path_join(file)
		if FileAccess.file_exists(path):
			files[file] = [FileAccess.get_sha256(path), FileAccess.get_modified_time(path)]
	return files


func _finish(error: String) -> void:
	if _player_files() != _before:
		error = "the player's settings or replay changed"
	if error != "":
		print(_scene, " FAIL ", error)
	else:
		print(_scene, " OK ", _verified, " verified pictures")
	get_tree().quit(0 if error == "" else 1)
