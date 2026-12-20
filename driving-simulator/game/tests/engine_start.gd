# Starting the engine with the player's keys and stick presses, through the real game and server (T-2205).
#   run="$(mktemp -d "$PWD/local/checks/engine_start.XXXXXX")"
#   ./run.sh --headless --log-file "$run/check.log" res://tests/engine_start.tscn --quit-after 6000 -- --run-dir="$run"
extends Node

const LocalHome := preload("res://local_home.gd")
const STEP_LIMIT := 600

var _main: Node
var _sim: Node
var _files := ""
var _held := {}
var _used := {}
var _done := false
var _sampling := false
var _samples := {}


func _ready() -> void:
	if not LocalHome.inside():
		_finish(false, LocalHome.outside())
		return
	var run := ""
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--run-dir="):
			run = arg.trim_prefix("--run-dir=").simplify_path()
	_files = run.path_join("files")
	var checks := ProjectSettings.globalize_path("res://../local/checks").simplify_path()
	if run.get_base_dir() != checks or not DirAccess.dir_exists_absolute(run) \
			or DirAccess.open(checks).is_link(run.get_file()) or DirAccess.make_dir_absolute(_files) != OK:
		_finish(false, "give --run-dir a fresh folder under local/checks")
		return
	_main = load("res://main.tscn").instantiate()
	_main.settings = load("res://settings.gd").new(_files.path_join("settings.json"))
	_main.replay_file = _files.path_join("drive.replay")
	add_child(_main)
	Engine.max_fps = 120
	_sim = _main.sim
	if not _expect("game starts", _sim != null) or not await _part_a():
		return
	if not await _part_b() or not await _part_c() or not await _part_d() or not await _drive_and_reset():
		return
	if await _record_and_play() and await _part_k():
		_finish(true, "A–K off starts, bindings and help, interlocks, movement, reset, stick presses, replay and vehicle files")


## A: asking for D and accelerating cannot move the car before the engine starts.
func _part_a() -> bool:
	if not await _drive("A", "free") or not await _brake_and_select_d("A"):
		return false
	_release(_key(KEY_S))
	_press(_key(KEY_W))
	var stayed := await _sim_ticks(60, func() -> bool: return absf(_sim.speed_kmh()) < 0.5)
	_release(_key(KEY_W))
	return _expect("A: with W held in D for 60 ticks the unstarted car stays below 0.5 km/h", stayed)


## B: both startup paths. Leave the ignition on for the next exercise to clear.
func _part_b() -> bool:
	for mode: Dictionary in _main.modes.all():
		if not await _drive("B", mode.first) or not _expect("B: " + mode.key + " starts off", _main.mode == mode.key
				and _stopped_off()):
			return false
		_tap(_key(KEY_Y))
		if not await _until("B: ignition on", _stopped_on):
			return false
		if not await _reset("B"):
			return false
		_tap(_key(KEY_Y))
		if not await _until("B: switch on before changing exercises", _stopped_on):
			return false
	return true


## C: actual bindings and clearances, with the original help restored after each change.
func _part_c() -> bool:
	if not await _drive("C", "free") or not _expect("C: changing to free starts off", _stopped_off()):
		return false
	var help: Label = _main._help
	var defaults := help.text
	for size: Vector2i in [Vector2i(1280, 720), Vector2i(960, 540)]:
		get_window().size = size
		for bindings: Dictionary in [{}, {"ignition": {"keys": ["Kp Multiply"]}}, {"lights": {"keys": ["U"]}}]:
			_main.settings.set_value("controls", "bindings", bindings)
			await get_tree().process_frame
			await get_tree().process_frame
			var key := "Kp Multiply" if bindings.has("ignition") else "Y"
			var starter := "" if bindings.has("lights") else "U · "
			var words := help.text.replace("\u00a0", " ")
			var rect := help.get_global_rect()
			var cluster: Rect2 = _main._instruments.get_global_rect()
			if not _expect("C: help at %s with %s" % [size, bindings], help.visible
					and words.contains("Ignition [%s · Right stick press]" % key)
					and words.contains("Starter (hold) [%sLeft stick press]" % starter)
					and get_window().size == size and Rect2(Vector2.ZERO, size).encloses(rect)
					and is_equal_approx(rect.end.x, cluster.position.x - 24.0)
					and rect.position.y >= _main._instruction.position.y + _main._instruction.get_line_height()):
				return false
			_main.settings.reset_page("controls")
			if not _expect("C: Defaults restores all help", help.text == defaults):
				return false
	return true


## D: keep holding through a refusal and a start. Only a fresh press while running is refused.
func _part_d() -> bool:
	if not await _drive("D", "free"):
		return false
	_press(_key(KEY_U))
	if not await _until("D: ignition refusal", func() -> bool:
			return _stopped_off() and _main._message.text == "Switch on the ignition first."):
		return false
	_tap(_key(KEY_Y))
	if not await _until("D: turning", _turning) or not await _until("D: running", _running):
		return false
	_release(_key(KEY_U))
	if not _expect("D: running after release with refusal cleared", await _sim_ticks(5, _running)
			and _main._message.text == ""):
		return false
	_press(_key(KEY_U))
	if not await _until("D: running refusal", func() -> bool:
			return _running() and _main._message.text == "The engine is already running."):
		return false
	# Keep holding. A replay message written during the next turn must survive that start.
	_tap(_key(KEY_Y))
	if not await _until("D: switch off while holding", _stopped_off):
		return false
	_tap(_key(KEY_Y))
	if not await _until("D: turning again", _turning):
		return false
	var original: String = _main.replay_file
	_main.replay_file = _files.path_join("during-turn.replay")
	_tap(_key(KEY_K))
	var saved: String = "Replay saved to " + _main.replay_file
	_main.replay_file = original
	if not _expect("D: saved during turn", _main._message.text == saved and _turning()) \
			or not await _until("D: started after saving", _running):
		return false
	_release(_key(KEY_U))
	return _expect("D: the start leaves the intervening message", _main._message.text == saved)


## E–H: an interlocked start, neutral, moving off, braking and a new attempt.
func _drive_and_reset() -> bool:
	_tap(_key(KEY_Y))
	if not await _until("E: switch off", _stopped_off):
		return false
	_tap(_key(KEY_Y))
	if not await _until("E: switch on", _stopped_on) or not await _brake_and_select_d("E"):
		return false
	_press(_key(KEY_U))
	if not await _until("E: selector refusal", func() -> bool:
			return _main._message.text == "Select P or N to start the engine.") \
			or not _expect("E: no turn in D for 60 ticks", await _sim_ticks(60, _stopped_on)):
		return false
	_release(_key(KEY_U))
	_tap(_key(KEY_R))
	if not await _until("F: neutral", func() -> bool: return _sim.selector() == "N"):
		return false
	_press(_key(KEY_U))
	if not await _until("F: turning", _turning) or not await _until("F: running", _running):
		return false
	_release(_key(KEY_U))
	if not _expect("F: still running after release", await _sim_ticks(5, _running)):
		return false
	_tap(_key(KEY_F))
	if not await _until("G: drive", func() -> bool: return _sim.selector() == "D"):
		return false
	_release(_key(KEY_S))
	_press(_key(KEY_W))
	if not await _until("G: moving", func() -> bool: return _sim.speed_kmh() > 2.0):
		return false
	_release(_key(KEY_W))
	_press(_key(KEY_S))
	if not await _until("G: standing", func() -> bool: return absf(_sim.speed_kmh()) < 0.5):
		return false
	_release(_key(KEY_S))
	return await _reset("H")


func _reset(step: String) -> bool:
	var start: int = _sim.attempt_started_at()
	_tap(_key(KEY_BACKSPACE))
	return await _until(step + ": Backspace starts a new attempt", func() -> bool:
			return _sim.attempt_started_at() > start) and _expect(step + ": reset leaves the engine off", _stopped_off())


func _stopped_off() -> bool:
	return _state() == [false, "stopped", []]


func _stopped_on() -> bool:
	return _state() == [true, "stopped", ["battery", "oil", "engine"]]


func _turning() -> bool:
	return _state() == [true, "turning", ["battery", "oil", "engine"]]


func _running() -> bool:
	return _state() == [true, "running", []]


func _state() -> Array:
	return [_sim.ignition(), _sim.engine_phase(), Array(_sim.engine_lamps())]


## I–J: save after a start on the two stick presses, play from the file and compare every common tick.
func _record_and_play() -> bool:
	if not await _drive("I", "free"):
		return false
	var first: int = _sim.tick()
	_sampling = true
	_tap(_pad(JOY_BUTTON_RIGHT_STICK))
	if not await _until("I: right stick switches on", _stopped_on):
		return false
	_press(_pad(JOY_BUTTON_LEFT_STICK))
	if not await _until("I: left stick turns", _turning) or not await _until("I: running", _running):
		return false
	_release(_pad(JOY_BUTTON_LEFT_STICK))
	if not _expect("I: running for 40 ticks", await _sim_ticks(40, _running)):
		return false
	_tap(_pad(JOY_BUTTON_RIGHT_STICK))
	if not await _until("I: right stick switches off", _stopped_off):
		return false
	var stopped: int = _sim.tick()
	if not _expect("I: off for 40 ticks", await _sim_ticks(40, _stopped_off)):
		return false
	var last: int = _sim.tick()
	_sampling = false
	var live := _samples
	_samples = {}
	if not _expect("J: all inputs released", _held.is_empty()):
		return false
	_tap(_key(KEY_K))
	if not _expect("J: saved", _main._message.text == "Replay saved to " + _main.replay_file
			and FileAccess.file_exists(_main.replay_file)):
		return false
	var epoch: int = _sim.epoch()
	_tap(_key(KEY_P))
	if not await _until("J: accepted replay", func() -> bool: return _sim.epoch() == epoch + 1 and _sim.replay_start() >= 0):
		return false
	if not _expect("J: replay covers the drive", _main._message.text == "Playing the saved replay"
			and _sim.replay_start() <= first and _sim.replay_end() >= last):
		return false
	_sampling = true
	if not await _until("J: replay through the switch-off", func() -> bool: return _sim.tick() >= last):
		return false
	_sampling = false
	var common := {"turning": 0, "running": 0, "stopped": 0}
	for tick: int in _samples:
		if live.has(tick):
			if not _expect("J: state at tick %d" % tick, live[tick] == _samples[tick]):
				return false
			var phase: String = live[tick][1]
			if phase != "stopped" or tick >= stopped:
				common[phase] += 1
	print("ENGINE START common samples ", common)
	return _expect("J: overlap for turning, running and stopped after running", not common.values().has(0))


func _physics_process(_delta: float) -> void:
	if _sampling and not _done and _main.sim != null:
		_samples[_sim.tick()] = _state()


func _pad(button: int) -> InputEventJoypadButton:
	var event := InputEventJoypadButton.new()
	event.device = 0
	event.button_index = button as JoyButton
	return event


## K: a missing base table and a wrong lock on an unselected variant fail both readers alike.
func _part_k() -> bool:
	var sedan := FileAccess.get_file_as_string(ProjectSettings.globalize_path(_main.DEFAULT_VEHICLE_FILE))
	var truck := FileAccess.get_file_as_string(ProjectSettings.globalize_path(
			"res://../crates/sim-core/tests/vehicles/three-axle.toml"))
	var start := sedan.find("[drivetrain.starter]")
	var slow := truck.find('key = "slow"')
	if not _expect("K: starter fixtures", start >= 0 and sedan.find("[brakes]") > start and slow >= 0):
		return false
	var folder := _files.path_join("vehicles")
	if not _expect("K: vehicle folder", DirAccess.make_dir_absolute(folder) == OK):
		return false
	var cases := {
		"base.toml": [sedan.left(start) + sedan.substr(sedan.find("[brakes]")), "drivetrain.starter must be given, found none"],
		"slow.toml": [truck.left(slow) + truck.substr(slow).replace("park_or_neutral", "clutch"),
				"variant slow: drivetrain.starter.lock must be park_or_neutral with the scheme automatic_v0, found clutch"],
		"valid.toml": [sedan, ""],
	}
	for name: String in cases:
		var file := FileAccess.open(folder.path_join(name), FileAccess.WRITE)
		if not _expect("K: write " + name, file != null):
			return false
		file.store_string(cases[name][0])
		file.close()
	var entries: Array = _sim.vehicle_files(folder)
	if not _expect("K: every file checked", entries.size() == cases.size()):
		return false
	var good := folder.path_join("valid.toml")
	var setup: Array = _main.started_with
	for entry: Dictionary in entries:
		var file: String = entry.file
		var why: String = cases[file.get_file()][1]
		if not _expect("K: menu reason for " + file.get_file(), entry.error == why):
			return false
		if why != "":
			if not _expect("K: valid neighbour starts", _sim.start(good, setup[1], setup[2], 1) == ""
					and _sim.is_running() and not _sim.vehicle_parts().is_empty()):
				return false
			var error: String = _sim.start(file, setup[1], setup[2], 1)
			if not _expect("K: exact start reason and no stale game for " + file.get_file(), error == file + ": " + why
					and not _sim.is_running() and _sim.exercise_key() == "" and _sim.vehicle_parts().is_empty()
					and _stopped_off()):
				return false
	_main.vehicles_folder = folder
	_main._open_mode_menu()
	_main._menu.chosen.emit("training_ground")
	if not _expect("K: only valid vehicle offered", _main._menu.row_ids() == [good, "back"]):
		return false
	_main._menu.chosen.emit(good)
	return await _until("K: valid neighbour drives", func() -> bool:
			return _main.vehicle_file == good and _sim.is_running() and _main._car.visible and _sim.tick() > 0)


func _drive(step: String, exercise: String) -> bool:
	return _expect(step + ": start " + exercise, _main.start_exercise(exercise)) and await _until(
			step + ": first state drawn", func() -> bool: return _sim.tick() > 0 and _main._car.visible)


func _brake_and_select_d(step: String) -> bool:
	_press(_key(KEY_S))
	if not await _until(step + ": brake applied", func() -> bool: return _sim.brake_lamps()):
		return false
	for place: String in ["R", "N", "D"]:
		_tap(_key(KEY_F))
		if not await _until(step + ": F moves the selector to " + place, func() -> bool: return _sim.selector() == place):
			return false
	return true


## Godot physics frames need not match simulation ticks. Check each available state for the whole interval.
func _sim_ticks(count: int, holds := Callable()) -> bool:
	var target: int = _sim.tick() + count
	var stayed := true
	for frame in STEP_LIMIT:
		if _main.sim == null:
			return false
		if holds.is_valid() and not holds.call():
			stayed = false
		if _sim.tick() >= target:
			return stayed
		await get_tree().physics_frame
	return false


func _until(step: String, condition: Callable) -> bool:
	for frame in STEP_LIMIT:
		if _main.sim == null:
			break
		if condition.call():
			return true
		await get_tree().physics_frame
	return _expect(step + " not reached", false)


func _key(code: int) -> InputEventKey:
	var event := InputEventKey.new()
	event.physical_keycode = code as Key
	event.keycode = code as Key
	return event


func _place(event: InputEvent) -> String:
	return "key %d" % event.physical_keycode if event is InputEventKey else "button %d" % event.button_index


func _press(input: InputEvent) -> void:
	_used[_place(input)] = input
	_held[_place(input)] = input
	_send(input, true)


func _release(input: InputEvent) -> void:
	_held.erase(_place(input))
	_send(input, false)


func _tap(input: InputEvent) -> void:
	_press(input)
	_release(input)


func _send(input: InputEvent, down: bool) -> void:
	var event: InputEvent = input.duplicate()
	event.pressed = down
	Input.parse_input_event(event)
	Input.flush_buffered_events()


func _expect(step: String, ok: bool) -> bool:
	if not ok:
		_finish(false, step + ", " + _shows())
	return ok and not _done


func _shows() -> String:
	if _main.sim == null:
		return "simulation stopped " + _main.failure
	return "tick %d, %s, %.3f km/h, %s" % [_sim.tick(), _sim.selector(), _sim.speed_kmh(), _main._message.text]


func _finish(ok: bool, detail: String) -> void:
	if _done:
		return
	_done = true
	for input: InputEvent in _held.values():
		_release(input)
	for input: InputEvent in _used.values():
		if (input is InputEventKey and Input.is_physical_key_pressed(input.physical_keycode)) \
				or (input is InputEventJoypadButton and Input.is_joy_button_pressed(input.device, input.button_index)):
			ok = false
			detail += ", still held " + _place(input)
	print(("ENGINE START OK " if ok else "ENGINE START FAIL ") + detail)
	get_tree().quit(0 if ok else 1)
