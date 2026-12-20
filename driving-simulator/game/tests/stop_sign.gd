# Review of slice 2, round 1, F3, without a screen, through the real bridge and server: the STOP sign follows the
# simulation's state, also after a jump in time. In the emergency stop (key 5) the car moves off with no look (an
# early fault), holds above 40 km/h until STOP appears; then, with the fault list opened during the drive, the
# early fault is chosen: the replay starts before the signal, so STOP must be hidden; the replay then reaches the
# signal again, so STOP must show again. Prints "STOP SIGN OK ..." and exits 0, or "STOP SIGN FAIL ..." and exits
# 1. Run from the driving-simulator folder:
#   ./run.sh --headless --log-file "$PWD/local/logs/stop_sign.log" res://tests/stop_sign.tscn --quit-after 3000
extends Node

const LocalHome := preload("res://local_home.gd")
var _main: Node
var _phase := ""
var _frames := 0
var _signal_tick := -1
var _report := ""
var _done := false


func _ready() -> void:
	if not LocalHome.inside():
		_finish(false, LocalHome.outside())
		return
	_main = load("res://main.tscn").instantiate()
	add_child(_main)
	if _main.sim == null or not _main.start_exercise("emergency_stop"):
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
	var sign: Label = _main._stop_sign
	match _phase:
		"drive":
			# Above 40 km/h and held there, so the signal is not called off.
			var throttle := 0.6 if sim.speed_kmh() < 44.0 else 0.05
			_main.autopilot = {"throttle": throttle, "brake": 0.0, "steer": 0.0, "handbrake": false}
			if sim.stop_signal_at() >= 0 and sign.visible:
				_signal_tick = sim.stop_signal_at()
				_report = "STOP shown at tick %d with %d faults" % [_signal_tick, sim.fault_count()]
				if sim.fault_count() < 1 or sim.fault_kind(0) != "observation_moving_off":
					_finish(false, _report + ", the first not the move-off")
					return
				# Tab during the drive, then Enter on the move-off fault, long before the signal.
				_main._open_fault_list("Faults so far")
				_main.fault_list.chosen.emit(0)
				_phase = "replay"
				_frames = 0
			elif _frames > 1500:
				_finish(false, "no STOP within 25 s; at %.1f km/h" % sim.speed_kmh())
		"replay":
			if _frames == 10:
				_report += "; replaying at tick %d: signal %d, STOP %s" % [sim.tick(), sim.stop_signal_at(), sign.visible]
				if sim.replay_end() < 0 or sim.stop_signal_at() >= 0 or sign.visible:
					_finish(false, _report)
					return
				_phase = "replay to the signal"
		"replay to the signal":
			if sim.stop_signal_at() >= 0:
				_report += "; the replay reached the signal at %d: STOP %s" % [sim.stop_signal_at(), sign.visible]
				_finish(sign.visible and sim.stop_signal_at() == _signal_tick, _report)
			elif _frames > 1500:
				_finish(false, _report + "; the replay never reached the signal")


func _finish(ok: bool, detail: String) -> void:
	_done = true
	print(("STOP SIGN OK " if ok else "STOP SIGN FAIL ") + detail)
	get_tree().quit(0 if ok else 1)
