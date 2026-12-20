# T-2279: compare the contact's recorded speeds with the bridge and the open explanation, in both units,
# in replay and after taking over. With a window, save each open list. See sim-game/checks.md for the commands.
extends Node

const LocalHome := preload("res://local_home.gd")
var _main: Node
var _sim: Node
var _list: PanelContainer
var _contact: int
var _end: int
var _recorded := PackedByteArray()


func _ready() -> void:
	if not LocalHome.inside():
		_fail(LocalHome.outside())
		return
	var run := ""
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--run-dir="):
			run = arg.trim_prefix("--run-dir=").simplify_path()
	var checks := ProjectSettings.globalize_path("res://../local/checks").simplify_path()
	if run.get_base_dir() != checks or not DirAccess.dir_exists_absolute(run) \
			or DirAccess.open(checks).is_link(run.get_file()):
		_fail("give --run-dir a folder under local/checks")
		return
	if not _read_contact(run.path_join("contact.txt")):
		return
	# The headless display starts at 64 by 64. Use the smaller of the two picture sizes.
	if DisplayServer.get_name() == "headless":
		get_window().size = Vector2i(960, 540)
	_main = load("res://main.tscn").instantiate()
	add_child(_main)
	if _main.sim == null or not _main.start_exercise("free"):
		_fail(_main.failure)
		return
	_sim = _main.sim
	_list = _main.fault_list
	if not _sim.has_method("fault_speeds_kmh"):
		_fail("the bridge has no fault_speeds_kmh")
		return
	if not await _move_off():
		return
	if not _main.start_exercise("district", "res://tests/district_contact.toml"):
		_fail(_main.failure)
		return
	_sim.pause()
	var error: String = _sim.play_replay(run.path_join("district-contact.replay"))
	if error != "":
		_fail(error)
		return
	if not await _jump("load district-contact", 0):
		return
	_sim.play_from(_end, _sim.epoch())
	if not await _jump("end of recording", _end):
		return
	_units("kmh")
	if not await _open() or not _check_contact(_end, "kmh"):
		return

	# Wait for the accepted row choice before using its epoch to seek. No list during the lead-in.
	_list.chosen.emit(0)
	_sim.pause()
	if not await _jump("row choice", _contact - 180):
		return
	if _list.visible or _sim.fault_count() != 0:
		_fail("expected a closed list before the contact")
		return
	_sim.play_from(_contact, _sim.epoch())
	if not await _jump("contact", _contact):
		return
	if DisplayServer.get_name() != "headless":
		_main._shots_folder = run.path_join("pictures")
		if DirAccess.make_dir_absolute(_main._shots_folder) != OK:
			_fail("could not create the pictures folder")
			return
	if not await _both_units("replay"):
		return
	# Closing resumes playback. Pause and take over at the tick still on screen.
	_main._close_fault_list()
	_sim.pause()
	_sim.take_over()
	if not await _jump("take-over", _contact, true) or not await _both_units("takeover"):
		return
	if _main._shots_folder != "" and _main._save_manifest() != "":
		_fail("could not save the manifest")
		return
	print("CONTACT DETAILS OK move-off, contact in replay and after take-over, both units, ",
			Engine.get_process_frames(), " frames")
	get_tree().quit(0)


func _read_contact(path: String) -> bool:
	var lines := FileAccess.get_file_as_string(path).split("\n", false)
	if lines.size() != 2 or not lines[1].begins_with("end "):
		return _fail("expected contact.txt from contact_replay")
	var fields := lines[0].split(" ")
	if fields.size() != 4 or fields[1] != "vehicle_contact":
		return _fail("expected one vehicle contact")
	_contact = fields[0].to_int()
	_end = lines[1].trim_prefix("end ").to_int()
	if _contact <= 180 or _end <= _contact:
		return _fail("expected a lead-in and a recording past the contact")
	_recorded.resize(8)
	_recorded.encode_u32(0, fields[2].hex_to_int())
	_recorded.encode_u32(4, fields[3].hex_to_int())
	return true


func _move_off() -> bool:
	_sim.reset()
	if not await _until("restart", func(): return _sim.attempt_started_at() > 0):
		return false
	var start: int = _sim.attempt_started_at()
	if not await _main.start_engine():
		return _fail("engine did not start")
	_sim.press("drive")
	if not await _until("drive", func(): return _sim.selector() == "D" and _sim.tick() >= start + 60):
		return false
	_main.autopilot = {"throttle": 0.5, "brake": 0.0, "steer": 0.0, "handbrake": false}
	if not await _until("move-off", func(): return _sim.fault_count() > 0):
		return false
	if not await _open():
		return false
	if _sim.fault_kind(0) != "observation_moving_off" or not _sim.fault_speeds_kmh(0).is_empty() \
			or _list._why.text != _main.texts.text("fault.observation_moving_off.why"):
		return _fail("expected the move-off explanation alone, got " + _list._why.text)
	print("CONTACT DETAILS move-off without speeds: ", _list._why.text)
	return true


func _jump(label: String, tick: int, live := false) -> bool:
	var epoch: int = _sim.epoch() + 1
	if not await _until(label, func(): return _sim.epoch() == epoch and _sim.tick() == tick \
			and (_sim.replay_start() < 0 if live else _sim.replay_start() == 0 and _sim.replay_end() == _end)):
		return false
	print("CONTACT DETAILS ", label, " epoch ", epoch, " tick ", tick)
	return true


func _open() -> bool:
	if _list.visible:
		return _fail("expected the list to be closed")
	_list._why.text = "stale"
	var press := InputEventAction.new()
	press.action = "fault_list"
	press.pressed = true
	_main._unhandled_input(press)
	if not await _until("open list", func(): return _list.visible and _main._list_epoch == _sim.epoch()):
		return false
	var count: int = _sim.fault_count()
	if count != 1 or _list.item_count() != count or _list._why.text == "stale":
		return _fail("expected one fresh explanation")
	for index in [-1, count, count + 1]:
		if not _sim.fault_speeds_kmh(index).is_empty():
			return _fail("speeds at invalid index %d" % index)
	return true


func _units(unit: String) -> void:
	if _main.settings.value("game", "units") != unit:
		_main.settings.set_value("game", "units", unit)


func _both_units(phase: String) -> bool:
	_units("kmh")
	# Check the player's opening before a forced refill can replace its explanation.
	if not await _open() or not _check_contact(_contact, "kmh"):
		return false
	for unit: String in ["kmh", "mph"]:
		_units(unit)
		_main._fill_fault_list()
		await get_tree().process_frame
		await get_tree().process_frame
		if not _check_contact(_contact, unit):
			return false
		var window := get_viewport().get_visible_rect()
		for control: Control in [_list, _list._why, _list._hint]:
			if not control.is_visible_in_tree() or not window.encloses(control.get_global_rect()):
				return _fail("outside %s: %s %s" % [window, control.name, control.get_global_rect()])
		print("CONTACT DETAILS ", phase, " ", unit, " ", window.size, " explanation ", _list._why.get_global_rect(),
				" hint ", _list._hint.get_global_rect())
		if _main._shots_folder != "":
			var file := "contact-%s-%s.png" % [phase, unit]
			if not await _main._save_picture(file):
				return _fail("could not save " + file)
	return true


func _check_contact(tick: int, unit: String) -> bool:
	if not _list.visible or _main._list_epoch != _sim.epoch() or _sim.tick() != tick \
			or _sim.fault_kind(0) != "vehicle_contact" or _sim.fault_tick(0) != _contact:
		return _fail("expected the contact in the shown list at tick %d" % tick)
	var pair: PackedFloat32Array = _sim.fault_speeds_kmh(0)
	if pair.size() != 2 or pair.to_byte_array() != _recorded:
		return _fail("wrong recorded speeds: %s" % [pair])
	# Independent of the game's template and conversion. The recorded other vehicle was standing still.
	var mine := _recorded.decode_float(0)
	var other := _recorded.decode_float(4)
	var line := "Your speed: %d km/h. Other vehicle's speed: %d km/h." % [roundi(mine), roundi(other)]
	var example := "Your speed: 38 km/h. Other vehicle's speed: 12 km/h."
	var goal := "40 km/h"
	if unit == "mph":
		line = "Your speed: %d mph. Other vehicle's speed: %d mph." % [roundi(mine / 1.609344), roundi(other / 1.609344)]
		example = "Your speed: 23 mph. Other vehicle's speed: 8 mph."
		goal = "25 mph"
	if _list._why.text != _main.texts.text("fault.vehicle_contact.why") + "\n" + line:
		return _fail("expected %s, got %s" % [line, _list._why.text])
	if _main.texts.contact_speeds(PackedFloat32Array([37.5, 12.25])) != example \
			or _main.texts.text("exercise.emergency_stop.goal").count(goal) != 2:
		return _fail("wrong conversion for two moving cars or the emergency stop in " + unit)
	print("CONTACT DETAILS %08x %08x " % [_recorded.decode_u32(0), _recorded.decode_u32(4)], line)
	return true


func _until(label: String, ready: Callable) -> bool:
	var deadline := Time.get_ticks_msec() + 120000
	while Time.get_ticks_msec() < deadline:
		await get_tree().process_frame
		if _main.sim == null:
			break
		if ready.call():
			return true
	return _fail("waiting for %s at epoch %d tick %d: %s" % [label, _sim.epoch(), _sim.tick(), _main._message.text])


func _fail(reason: String) -> bool:
	print("CONTACT DETAILS FAIL ", reason)
	get_tree().quit(1)
	return false
