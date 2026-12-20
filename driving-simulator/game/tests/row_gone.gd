# The fault list through the real bridge and server (T-2251, T-2277). An early move-off after a restart, then
# parallel-faults recorded from tick 1600. With a window, also save the open list in the run's own folder.
#   mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/row_gone.XXXXXX")" && nix develop .. --command \
#     cargo run -q --example replay_after_a_fault -- "$run/after_a_fault.replay"
#   ./run.sh --headless --log-file "$run/row_gone.log" res://tests/row_gone.tscn --quit-after 3000 -- --run-dir="$run"
extends Node

const LocalHome := preload("res://local_home.gd")
const GONE := "that moment is no longer recorded"
## sim-headless data/scenarios/parallel-faults.toml --check: ticks 1577, 1720 and 1841.
const ROWS := ["Touched the kerb · 26.28 s · 1 yellow point",
		"Touched a parked car · 28.67 s · 1 red point",
		"Finished outside the space · 30.68 s · 1 yellow point"]
var _main: Node
var _sim: Node
var _wrong := PackedStringArray()


func _ready() -> void:
	if not LocalHome.inside():
		_finish(LocalHome.outside())
		return
	var run := ""
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--run-dir="):
			run = arg.trim_prefix("--run-dir=").simplify_path()
	var checks := ProjectSettings.globalize_path("res://../local/checks").simplify_path()
	if run.get_base_dir() != checks or not DirAccess.dir_exists_absolute(run) \
			or DirAccess.open(checks).is_link(run.get_file()):
		_finish("give --run-dir a folder under local/checks")
		return
	_main = load("res://main.tscn").instantiate()
	add_child(_main)
	if _main.sim == null or not _main.start_exercise("free"):
		_finish(_main.failure)
		return
	_sim = _main.sim
	# A nonzero start distinguishes the start of the attempt from that of the recording.
	_sim.reset()
	if not await _until("restart", func(): return _sim.attempt_started_at() > 0):
		return
	var start: int = _sim.attempt_started_at()
	if not await _main.start_engine():
		_finish("engine did not start")
		return
	_sim.press("drive")
	if not await _until("drive", func(): return _sim.selector() == "D" and _sim.tick() >= start + 60):
		return
	_main.autopilot = {"throttle": 0.5, "brake": 0.0, "steer": 0.0, "handbrake": false}
	if not await _until("move-off", func(): return _sim.fault_count() > 0):
		return
	var early: int = _sim.fault_tick(0) - start
	if early <= 0 or early >= 180 or _sim.fault_kind(0) != "observation_moving_off":
		_finish("expected a move-off in the first three seconds")
		return
	_open_list()
	var lead := String.num(early / 60.0, 2).trim_suffix(".0")
	_check("early row", _main.fault_list.item_text(0),
			"Moved off without looking · %.2f s · 1 yellow point" % (early / 60.0))
	_hint("Watch what led to this [Enter]")
	if not await _watch(0, start, lead, "Moved off without looking"):
		return
	_sim.play_from(_sim.replay_end(), _sim.epoch())
	if not await _until("early fault in replay", func(): return _sim.fault_count() > 0):
		return
	_open_list()
	_hint("Watch from %s s before the fault" % lead)

	if not _main.start_exercise("parallel"):
		_finish(_main.failure)
		return
	_sim.pause()
	var error: String = _sim.play_replay(run.path_join("after_a_fault.replay"))
	if error != "":
		_finish(error)
		return
	if not await _until("load parallel-faults", func(): return _sim.replay_end() >= 0):
		return
	var first: int = _sim.replay_start()
	var last: int = _sim.replay_end()
	if first != 1600 or last != 1900:
		_finish("expected parallel-faults from 1600 to 1900")
		return
	if not await _at_end(last):
		return
	var list: PanelContainer = _main.fault_list
	for i in ROWS.size():
		_check("parallel-faults", list.item_text(i), ROWS[i])
	_hint("This fault is no longer recorded")
	_select(1)
	_hint("Watch from 2 s before the fault")
	if DisplayServer.get_name() != "headless":
		_main._shots_folder = run.path_join("pictures")
		if DirAccess.make_dir_absolute(_main._shots_folder) != OK or not await _main._save_picture("fault-list.png") \
				or _main._save_manifest() != "":
			_finish("could not save the open list and its manifest")
			return
	if not await _watch(1, first, "2", "Touched a parked car") or not await _at_end(last):
		return
	_select(2)
	_hint("Watch from 3 s before the fault")
	if not await _watch(2, 1661, "3", "Finished outside the space") or not await _at_end(last):
		return

	# The server still decides. A refusal must survive the next hint refresh, with the same recording and epoch.
	var epoch: int = _sim.epoch()
	list.chosen.emit(0)
	if _main._message.text.begins_with("Watching"):
		_wrong.append("promised to play the lost row")
	if not await _until("refusal", func(): return _main._message.text.contains(GONE)):
		return
	_main._name_keys()
	await get_tree().process_frame
	print("ROW GONE refusal ", _main._message.text, " epoch ", _sim.epoch(), " ticks ", _sim.replay_start(),
			" to ", _sim.replay_end())
	if not _main._message.text.contains(GONE) or _sim.epoch() != epoch \
			or _sim.replay_start() != first or _sim.replay_end() != last:
		_wrong.append("lost the refusal or changed the recording")

	# Live after a take-over, the start of the recording is only known once the server accepts the choice.
	_sim.pause()
	_sim.take_over()
	if not await _until("take-over", func(): return _sim.replay_start() < 0):
		return
	_open_list()
	_select(1)
	_hint("Watch what led to this [Enter]")
	if not await _watch(1, first, "2", "Touched a parked car"):
		return
	_finish("")


func _open_list() -> void:
	var press := InputEventAction.new()
	press.action = "fault_list"
	press.pressed = true
	_main._unhandled_input(press)


func _at_end(last: int) -> bool:
	_sim.play_from(last, _sim.epoch())
	if not await _until("end of replay", func(): return _sim.tick() == last):
		return false
	_open_list()
	if not _main.fault_list.visible or _main.fault_list.item_count() != ROWS.size():
		_finish("expected all three faults")
		return false
	return true


func _select(index: int) -> void:
	_main.fault_list._items.select(index)
	_main.fault_list._items.item_selected.emit(index)


func _hint(wanted: String) -> void:
	var hint: String = _main.fault_list._hint.text
	print("ROW GONE hint ", hint)
	if not hint.contains(wanted):
		_wrong.append("missing " + wanted)


## Pause immediately after the choice to read the server's actual start.
func _watch(index: int, tick: int, lead: String, what: String) -> bool:
	var epoch: int = _sim.epoch()
	_main.fault_list.chosen.emit(index)
	_sim.pause()
	if not await _until("watch " + what, func(): return _sim.epoch() != epoch):
		return false
	if _sim.tick() != tick or _sim.replay_start() < 0:
		_finish("expected start %d, got %d" % [tick, _sim.tick()])
		return false
	_check("tick %d" % tick, _main._message.text,
			"Watching from %s s before “%s” · Take over the replay [T]" % [lead, what])
	return true


func _check(label: String, actual: String, wanted: String) -> void:
	print("ROW GONE ", label, " ", actual)
	if actual != wanted:
		_wrong.append("expected " + wanted)


func _until(label: String, ready: Callable) -> bool:
	for frame in 600:
		await get_tree().process_frame
		if _main.sim == null:
			break
		if ready.call():
			return true
	_finish("waiting for %s: %s" % [label, _main._message.text])
	return false


func _finish(problem: String) -> void:
	if problem != "":
		_wrong.append(problem)
	if _wrong.is_empty():
		print("ROW GONE OK early, shortened and lost, with all three parallel-faults rows")
	else:
		print("ROW GONE FAIL ", "; ".join(_wrong))
	get_tree().quit(0 if _wrong.is_empty() else 1)
