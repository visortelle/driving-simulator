# Walks through one exercise by script without a screen, through the real bridge and server: "stopping at a
# line" (key 6), driven badly on purpose: four seconds standing, then moving off with no look and no signal, then
# running the stop line at about 15 km/h, then stopping. Checks that the game's fault list then shows exactly those
# three faults with their texts and points, that choosing the first one plays the drive from three seconds before
# it (the wait makes that later than the attempt's start), that a take-over hands the wheel back, that restarting
# with the list open starts a new attempt, and that P reaches the game from the focused list. Prints "EXERCISE OK
# ..." and exits 0, or "EXERCISE FAIL ..." and exits 1 (also when a phase stalls). Run from the driving-simulator
# folder (without a screen Godot runs more frames a second than physics ticks: 3000 frames ran out before the
# check's 25 s were over, 9000 leave room):
#   mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/exercise.XXXXXX")"
#   ./run.sh --headless --log-file "$run/exercise.log" res://tests/exercise.tscn --quit-after 9000
extends Node

const LocalHome := preload("res://local_home.gd")
const EXPECTED: Array[String] = ["observation_moving_off", "signal_moving_off", "not_stopped_at_line"]
## Longer than the replay's lead (main.gd's REPLAY_LEAD_TICKS, three seconds), so the replay of the first fault
## starts after the attempt's start.
const STANDING_FRAMES := 240
var _replays: DirAccess
var _main: Node
var _phase := ""
var _frames := 0
var _replay_from := 0
var _fault_tick := 0
var _old_start := 0
var _report := ""
var _done := false


func _ready() -> void:
	if not LocalHome.inside():
		_finish(false, LocalHome.outside())
		return
	_replays = DirAccess.create_temp("exercise-check")
	if _replays == null:
		_finish(false, "could not create a folder for the replay")
		return
	_main = load("res://main.tscn").instantiate()
	_main.replay_file = _replays.get_current_dir().path_join("exercise.replay")
	add_child(_main)
	if _main.sim == null or not _main.start_exercise("stop_line"):
		_finish(false, "the simulation is not running: " + _main.failure)
		return
	await _main.drive_off()
	_phase = "drive"


func _physics_process(_delta: float) -> void:
	if _done or _phase == "":
		return
	var sim: Node = _main.sim
	if sim == null:
		_finish(false, "the simulation stopped: " + _main.failure)
		return
	_frames += 1
	# No phase takes 40 s; a check that stalls fails with the state rather than running out of frames.
	if _frames > 2400:
		_finish(false, "%s; stalled in the phase \"%s\": tick %d, z %.1f, %.1f km/h, finished at %d, %d faults" % [
			_report, _phase, sim.tick(), sim.car_position().z, sim.speed_kmh(), sim.finished_at(),
			sim.fault_count()])
		return
	match _phase:
		"drive":
			# Four seconds on the brake, then about 15 km/h north, until the car's front (2.1 m ahead of its
			# centre) is past the line at z = 40.
			var standing := _frames <= STANDING_FRAMES
			var throttle := 0.35 if not standing and sim.speed_kmh() < 15.0 else 0.0
			_main.autopilot = {"throttle": throttle, "brake": 1.0 if standing else 0.0, "steer": 0.0,
					"handbrake": false}
			if sim.car_position().z < 36.0:
				_phase = "stop"
		"stop":
			_main.autopilot = {"throttle": 0.0, "brake": 1.0, "steer": 0.0, "handbrake": false}
			if sim.finished_at() >= 0 and _main.fault_list.visible:
				_check_the_list(sim)
		"replay":
			# A few frames later the replay plays from where it was asked to, before the first fault (whose
			# record the replayed state does not hold yet).
			if _frames == 20:
				var tick: int = sim.tick()
				_report += "; replay from tick %d at tick %d (fault at %d), ends %d" % [_replay_from, tick,
						_fault_tick, sim.replay_end()]
				if sim.replay_end() < 0 or tick < _replay_from or tick >= _fault_tick:
					_finish(false, _report)
					return
				sim.take_over()
				_phase = "taken over"
				_frames = 0
		"taken over":
			if _frames == 10:
				_report += "; after the take-over replay_end %d" % sim.replay_end()
				if not (sim.replay_end() == -1 and sim.is_running() and _main.failure == ""):
					_finish(false, _report)
					return
				# Review of slice 2, round 1, F4: Tab (the drive pauses), then Backspace: the list closes and a new
				# attempt starts, its faults cleared.
				_old_start = sim.attempt_started_at()
				_main._open_fault_list("Faults so far")
				var restart := InputEventAction.new()
				restart.action = "reset"
				restart.pressed = true
				_main._unhandled_input(restart)
				_phase = "restarted"
				_frames = 0
		"restarted":
			if _frames == 30:
				_report += "; restarted with the list open: attempt from tick %d (was %d), %d faults, list %s" % [
					sim.attempt_started_at(), _old_start, sim.fault_count(),
					"open" if _main.fault_list.visible else "closed"]
				var ok: bool = (sim.attempt_started_at() > _old_start and sim.fault_count() == 0
						and not _main.fault_list.visible)
				if not ok:
					_finish(false, _report)
					return
				# Review of slice 2, round 2, F5: with the list open and focused, holding an entry that begins with
				# P, a real P key through Godot's input routing must reach the game: the list closes and the saved
				# replay is asked for (no saved replay here, so the message names the missing file).
				_main._open_fault_list("Faults so far")
				var list: PanelContainer = _main.fault_list
				list._items.add_item("Passed a cone on the wrong side")
				list._whys.append("(an entry for the test)")
				list._items.grab_focus()
				_main._message.text = ""
				for pressed: bool in [true, false]:
					var key := InputEventKey.new()
					key.keycode = KEY_P
					key.physical_keycode = KEY_P
					key.unicode = "p".unicode_at(0)
					key.pressed = pressed
					Input.parse_input_event(key)
				_phase = "P pressed"
				_frames = 0
		"P pressed":
			if _frames == 10:
				var message: String = _main._message.text
				var asked := message.begins_with("cannot read " + _main.replay_file + ":")
				_report += "; P with the list open: list %s, asked for this run's replay %s" % [
					"open" if _main.fault_list.visible else "closed", asked]
				_finish(not _main.fault_list.visible and asked, _report)


func _check_the_list(sim: Node) -> void:
	var kinds: Array[String] = []
	for i in sim.fault_count():
		kinds.append(sim.fault_kind(i))
	var list: PanelContainer = _main.fault_list
	_report = "faults %s; list of %d" % [kinds, list.item_count()]
	if kinds != EXPECTED or list.item_count() != EXPECTED.size():
		_finish(false, _report)
		return
	for i in EXPECTED.size():
		var what: String = _main.texts.text("fault.%s.what" % EXPECTED[i])
		var points: int = sim.fault_points(i)
		var row: String = list.item_text(i)
		_report += "; row %d: %s" % [i + 1, row]
		# Compare the whole number in the points field, never a digit in the time or a larger score.
		var fields := row.split(" · ")
		if what.begins_with("fault.") or fields.size() != 3 or fields[0] != what \
				or fields[2].get_slice(" ", 0) != str(points):
			_finish(false, _report + "; expected %s, simulation points %d" % [what, points])
			return
	_fault_tick = sim.fault_tick(0)
	_replay_from = maxi(_fault_tick - _main.REPLAY_LEAD_TICKS, sim.attempt_started_at())
	# Enter on the first fault.
	list.chosen.emit(0)
	_phase = "replay"
	_frames = 0


func _finish(ok: bool, detail: String) -> void:
	_done = true
	print(("EXERCISE OK " if ok else "EXERCISE FAIL ") + detail)
	get_tree().quit(0 if ok else 1)
