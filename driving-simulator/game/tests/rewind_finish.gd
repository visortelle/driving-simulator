# Finishes that meet a change of the timeline, without a screen, through the real bridge and server. In "bay parking
# forwards" (key 1) the car moves off, stops and goes into P, which finishes the exercise. Review of slice 2, round
# 5, F1 (cases A and B): while the game takes no events, the drive is played back from 2 s before the finish, after
# the bridge read the finish (A) or before (B, the finish and the rewind in one batch); the list must stay closed
# and the replay run on until it reaches the finish again, when the list opens for that. Round 6, F1 (case C): the
# saved drive is played to its end while the game takes no events, then a damaged replay file is asked for; once
# the game takes events again, the refusal must show with the drive's last state and its finish (the list opens).
# Round 6, F2 (case D): the finish waits unread, Backspace restarts and the game reads the old finish before the
# next tick; a new attempt must start, with no faults and the list closed. Round 7, F1 (case E): as C, but the
# replay asked for is of another exercise, whose check takes long enough that the last updates arrive in one poll
# and the refusal alone in a later one; the finish must still open the list. T-2264: in C and E the car and both
# driving cameras must still show that replay's finish, with no jump on refusal. Round 7, F2 (case F): from the open
# results, P (the saved replay) and Tab before the replay's answer; once it comes, the list must show the faults of
# the state now shown and the map must leave the old fault. Bug T-2252: the check's files, including main's replay, go into
# a folder made new for its run under local/checks/, and the player's own replay file, main's REPLAY_FILE, must be at
# the end as it was before the cases, absent or with the same MD5 and time of writing. Its review, round 1, F1: two
# runs share no file. After case F a folder is made the same way for another run, which writes its game replay there;
# this run's must stay as it was, and P must play it again. Prints "REWIND FINISH OK ..." and exits 0, or "REWIND
# FINISH FAIL ..." and exits 1 (also when a phase stalls). Run from the driving-simulator folder:
#   ./run.sh --headless --log-file "$PWD/local/logs/rewind_finish.log" res://tests/rewind_finish.tscn --quit-after 30000
extends Node

const LocalHome := preload("res://local_home.gd")
const BRAKE := {"throttle": 0.0, "brake": 1.0, "steer": 0.0, "handbrake": false}
## The check's files, by name, in the folder of its run (`_folder`): the drive saved and played back in C and E, the
## damaged replay file C asks for, the drive of another exercise E asks for, and the replay file of the game the check
## starts (main's replay_file), where K saves and P plays from.
const SAVED := "finish.replay"
const DAMAGED := "damaged.replay"
const OTHER := "free.replay"
const GAME_REPLAY := "game.replay"
var _main: Node
## The folder of this run's files (`_new_run_folder`).
var _folder := ""
var _case := "A"
var _phase := ""
var _frames := 0
var _start := Vector3.ZERO
var _still := 0
var _parked_at := 0
var _from := 0
var _finish := 0
var _old_start := 0
var _tick := 0
var _report := ""
var _done := false
## The player's replay file as it was before the cases (`_player_replay_state`), or "" before it was read.
var _player_replay := ""
## After case F: the MD5 of this run's game replay before another run wrote its own, that run's folder, and the epoch
## before P played this run's again.
var _own_md5 := ""
var _other := ""
var _epoch := -1
var _before_refusal := Vector3.ZERO


func _ready() -> void:
	if not LocalHome.inside():
		_finish_check(false, LocalHome.outside())
		return
	_folder = _new_run_folder()
	if _folder == "":
		_finish_check(false, "no folder of its own could be made under local/checks/ for the run's files")
		return
	_main = load("res://main.tscn").instantiate()
	_player_replay = _player_replay_state()
	_main.replay_file = _file(GAME_REPLAY)
	add_child(_main)
	if _main.sim == null or _main.exercise != "bay_forwards":
		_finish_check(false, "the simulation is not running in bay parking forwards: " + _main.failure)
		return
	# `-- --case=C` starts at a later case.
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--case="):
			_case = arg.trim_prefix("--case=")
	_begin()


## The current case from its start.
func _begin() -> void:
	_main.set_process(true)
	if _case == "E":
		# First a drive of another exercise to offer later.
		_main.start_exercise("free")
		_enter("record other")
		return
	if _main.exercise != "bay_forwards":
		_main.start_exercise("bay_forwards")
	_enter("start")


func _enter(phase: String) -> void:
	_phase = phase
	_frames = 0


func _note(text: String) -> void:
	_report += ("; " if _report != "" else "") + "case %s: %s" % [_case, text]


func _physics_process(_delta: float) -> void:
	if _done or _phase == "":
		return
	var sim: Node = _main.sim
	_frames += 1
	if _frames > 1500:
		_finish_check(false, "%s; case %s stalled in the phase \"%s\" at tick %d" % [_report, _case, _phase,
				sim.tick()])
		return
	match _phase:
		"record other":
			if _frames == 150:
				var error: String = sim.save_replay(_file(OTHER))
				if error != "":
					_finish_check(false, _report + "; case E could not save its other drive: " + error)
					return
				_main.start_exercise("bay_forwards")
				_enter("start")
		"start":
			if _frames == 1:
				if not await _main.start_engine():
					_finish_check(false, _report + "; case " + _case + " engine did not start")
					return
				_enter("off")
		"off":
			if _frames == 1:
				sim.press("drive")
			elif sim.selector() == "D":
				_start = sim.car_position()
				_main.autopilot = {"throttle": 0.3, "brake": 0.0, "steer": 0.0, "handbrake": false}
				_enter("roll")
		"roll":
			if sim.car_position().distance_to(_start) > 1.0:
				_main.autopilot = BRAKE
				_still = 0
				_enter("halt")
		"halt":
			_still = _still + 1 if absf(sim.speed_kmh()) < 0.5 else 0
			if _still == 10:
				# In cases A, B and D the game takes no events from here: only this check reads the bridge, if at all.
				_main.set_process(_case in ["C", "E", "F"])
				_parked_at = sim.tick()
				sim.press("park")
				_enter("park")
		"park":
			_park(sim)
		"jump":
			sim.poll()
			if sim.replay_end() >= 0:
				_main.set_process(true)
				_note("played from %d" % _from)
				_enter("after")
		"after":
			if _frames == 20:
				var list_open: bool = _main.fault_list.visible
				_report += ", 20 frames on at tick %d, list %s" % [sim.tick(), "open" if list_open else "closed"]
				if list_open or sim.tick() < _from + 10 or sim.finished_at() >= 0:
					_finish_check(false, _report)
					return
				_enter("again")
		"again":
			if _main.fault_list.visible:
				_report += ", the replay finished again at %d and the list opened" % sim.finished_at()
				_next()
		"replaying":
			if sim.replay_end() >= 0 and sim.tick() >= _finish - 40:
				# The game stops reading here; the replay runs on to its end, its last updates unread.
				_main.set_process(false)
				_epoch = sim.epoch()
				_before_refusal = _main._cameras[0].global_position
				_enter("to the end")
		"to the end":
			if _frames == 90:
				var asked := DAMAGED if _case == "C" else OTHER
				var error: String = sim.play_replay(_file(asked))
				if error != "":
					_finish_check(false, _report + "; the replay asked for could not be read: " + error)
					return
				if _case == "E":
					# The last updates now, the refusal later: checking a drive of another exercise runs it first.
					sim.poll()
				_enter("refused")
		"refused":
			# Draw with zero chase time through the refusal. Only a spurious jump could move the chase camera.
			_main._process(0.0)
			if _main._cameras[0].global_position != _before_refusal:
				_finish_check(false, _report + "; the refusal jumped the chase camera")
				return
			if _frames == 20:
				var message: String = _main._message.text
				var list_open: bool = _main.fault_list.visible
				_report += ", 20 frames on at tick %d of %d (finish %d), list %s, message \"%s\"" % [sim.tick(),
						sim.replay_end(), sim.finished_at(), "open" if list_open else "closed", message]
				if sim.tick() != sim.replay_end() or not list_open or not message.contains("refused"):
					_finish_check(false, _report)
					return
				var car := Transform3D(Basis(sim.car_rotation()), sim.car_position())
				var driver := car.translated_local(sim.driver_eye())
				var chase: Camera3D = _main._cameras[0]
				var target := car.origin + Vector3.UP * 0.8
				if sim.epoch() != _epoch or not _main._car.global_transform.is_equal_approx(car) \
						or not _main._driver_camera.global_transform.is_equal_approx(driver) \
						or not chase.global_transform.is_equal_approx(chase.global_transform.looking_at(target)):
					_finish_check(false, _report + "; the car or a camera left the original replay's finish")
					return
				_report += ", car and cameras kept epoch %d" % _epoch
				_next()
		"unread":
			if _frames == 30:
				# Backspace with the finish unread and the list closed; the game reads the finish before the next tick.
				_old_start = sim.attempt_started_at()
				var restart := InputEventAction.new()
				restart.action = "reset"
				restart.pressed = true
				_main._unhandled_input(restart)
				_main._process(0.0)
				_main.set_process(true)
				_enter("restarted")
		"restarted":
			if _frames == 20:
				_tick = sim.tick()
			elif _frames == 40:
				var list_open: bool = _main.fault_list.visible
				_note("restarted at tick %d with the finish unread: attempt from tick %d (was %d), %d faults, list %s, ticks %d to %d" % [
					_old_start, sim.attempt_started_at(), _old_start, sim.fault_count(),
					"open" if list_open else "closed", _tick, sim.tick()])
				if (sim.attempt_started_at() <= _old_start or sim.fault_count() != 0 or list_open
						or sim.tick() <= _tick):
					_finish_check(false, _report)
					return
				_next()
		"loading":
			if _frames == 30:
				var list: PanelContainer = _main.fault_list
				_report += ", 30 frames on: replay to %d, list %s with %d rows, %d faults shown" % [sim.replay_end(),
						"open" if list.visible else "closed", list.item_count(), sim.fault_count()]
				if sim.replay_end() < 0 or not list.visible or list.item_count() != sim.fault_count():
					_finish_check(false, _report)
					return
				var above: Vector3 = _main._cameras[2].global_position
				var car: Vector3 = _main._car.global_position
				if list.item_count() != 0 or _main._top_focus != null \
						or not Vector2(above.x, above.z).is_equal_approx(Vector2(car.x, car.z)):
					_finish_check(false, _report + "; map above %s, car at %s" % [above, car])
					return
				_report += ", map over the car"
				_enter("other run")
		"other run":
			# Review of T-2252, round 1, F1: two runs share no file. Another run at the same time makes its folder as
			# this one did and writes its game replay there, here a file that is not a replay. This run's must stay as
			# it was, and P must play it again: its own drive, which the server takes as a new timeline.
			_own_md5 = FileAccess.get_md5(_file(GAME_REPLAY))
			_other = _new_run_folder()
			var written: FileAccess = null
			if _other != "":
				written = FileAccess.open(_other.path_join(GAME_REPLAY), FileAccess.WRITE)
			if written == null:
				_finish_check(false, _report + "; files: no game replay could be written for another run (\"%s\")" % _other)
				return
			written.store_string("the game replay of another run")
			written.close()
			_epoch = sim.epoch()
			var key := InputEventAction.new()
			key.action = "play_replay"
			key.pressed = true
			_main._unhandled_input(key)
			if _main._message.text != "Playing the saved replay":
				_finish_check(false, _report + "; files: P gave \"%s\"" % _main._message.text)
				return
			_enter("own replay")
		"own replay":
			var message: String = _main._message.text
			var played: bool = sim.epoch() > _epoch
			if not played and not message.contains("refused"):
				return
			var md5 := FileAccess.get_md5(_file(GAME_REPLAY))
			var kept := md5 == _own_md5
			_report += "; files: this run's in %s; another run's game replay, written in %s, %s; P %s" % [
					_folder.get_file(), _other.get_file(),
					("left this run's as it was (MD5 %s)" % md5) if kept
							else ("changed this run's (MD5 %s before, %s after)" % [_own_md5, md5]),
					("played this run's drive again, to tick %d" % sim.replay_end()) if played
							else ("gave \"%s\"" % message)]
			_finish_check(kept and played, _report)


func _park(sim: Node) -> void:
	match _case:
		"A":
			sim.poll()
			if sim.finished_at() >= 0:
				_from = maxi(sim.finished_at() - 120, sim.attempt_started_at())
				sim.play_from(_from, sim.epoch())
				_enter("jump")
		"B":
			if _frames == 30:
				# Not read: the finish waits in the channel, and the rewind's answer will queue behind it.
				_from = maxi(_parked_at - 120, sim.attempt_started_at())
				sim.play_from(_from, sim.epoch())
			elif _frames == 35:
				_enter("jump")
		"C", "E":
			if _main.fault_list.visible:
				_finish = sim.finished_at()
				var error: String = sim.save_replay(_file(SAVED))
				var damaged := FileAccess.open(_file(DAMAGED), FileAccess.WRITE)
				if error != "" or damaged == null:
					_finish_check(false, _report + "; case %s could not write its replays: %s" % [_case, error])
					return
				damaged.store_string("not a replay")
				damaged.close()
				_main._close_fault_list()
				sim.play_replay(_file(SAVED))
				_note("finished at %d, saved and played back" % _finish)
				_enter("replaying")
		"D":
			_enter("unread")
		"F":
			if _main.fault_list.visible:
				# The results are open; the drive becomes the saved replay P plays, then P and Tab, before any poll.
				var error: String = sim.save_replay(ProjectSettings.globalize_path(_main.replay_file))
				if error != "":
					_finish_check(false, _report + "; case F could not save its replay: " + error)
					return
				_note("results open with %d faults; P, then Tab before the replay's answer" % sim.fault_count())
				for action: String in ["play_replay", "fault_list"]:
					var key := InputEventAction.new()
					key.action = action
					key.pressed = true
					_main._unhandled_input(key)
				if _main.fault_list.item_count() == 0:
					_finish_check(false, _report + "; no old fault selected before the answer")
					return
				# Select the last fault, away from the car's place at the start of the replay.
				_main._on_fault_selected(_main.fault_list.item_count() - 1)
				_enter("loading")


## The next case, from its start.
func _next() -> void:
	_case = {"A": "B", "B": "C", "C": "D", "D": "E", "E": "F"}[_case]
	_main.start_exercise("bay_forwards")
	_begin()


## The path of the check's file `name` in the folder of its run.
func _file(name: String) -> String:
	return _folder.path_join(name)


## A new folder for a run's files under local/checks/, named with the time and the process. It is made here, and a name
## that exists already is passed over, so no other run, before this one or at the same time, can have it. "" when none
## could be made.
func _new_run_folder() -> String:
	var checks := ProjectSettings.globalize_path("res://../local/checks").simplify_path()
	if DirAccess.make_dir_recursive_absolute(checks) != OK:
		return ""
	var stamp := Time.get_datetime_string_from_system().replace("-", "").replace(":", "")
	var base := checks.path_join("rewind_finish.%s.%d" % [stamp, OS.get_process_id()])
	for n in 100:
		var folder := base if n == 0 else "%s-%d" % [base, n]
		var made := DirAccess.make_dir_absolute(folder)
		if made == OK:
			return folder
		if made != ERR_ALREADY_EXISTS:
			return ""
	return ""


## The player's replay file, main's REPLAY_FILE in Godot's folder for the user's data: "absent", or its MD5 and the
## second it was last written, so that a write of the same bytes shows too.
func _player_replay_state() -> String:
	var path: String = _main.REPLAY_FILE
	if not FileAccess.file_exists(path):
		return "absent"
	return "MD5 %s, written at %d" % [FileAccess.get_md5(path), FileAccess.get_modified_time(path)]


func _finish_check(ok: bool, detail: String) -> void:
	_done = true
	if _player_replay != "":
		# Bug T-2252: whatever the cases gave, the player's replay must be as it was before them.
		var now := _player_replay_state()
		if now != _player_replay:
			ok = false
			detail += "; T-2252: the player's replay %s was written: %s before the cases, %s now" % [
					_main.REPLAY_FILE, _player_replay, now]
		else:
			detail += "; the player's replay %s untouched (%s)" % [_main.REPLAY_FILE, now]
	print(("REWIND FINISH OK " if ok else "REWIND FINISH FAIL ") + detail)
	get_tree().quit(0 if ok else 1)
