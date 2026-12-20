# Review of slice 2, round 3, F3, without a screen, through the real bridge and server: a new exercise starts
# clean. In the first one, with the brake held, the car is reset; the bridge reads the reset's update (its Reset
# event waiting, not yet taken), and D and the lights are pressed. Then, before the next input frame goes out,
# another exercise starts. Its car must stay in P with the lights off, and no event of the first exercise may be
# left for the game. Prints "EXERCISE CHANGE OK ..." and exits 0, or "EXERCISE CHANGE FAIL ..." and exits 1. Run
# from the driving-simulator folder:
#   ./run.sh --headless --log-file "$PWD/local/logs/exercise_change.log" res://tests/exercise_change.tscn --quit-after 1500
extends Node

const LocalHome := preload("res://local_home.gd")
const BRAKE := {"throttle": 0.0, "brake": 1.0, "steer": 0.0, "handbrake": false}
var _main: Node
var _phase := ""
var _frames := 0
var _left := PackedStringArray()
var _done := false


func _ready() -> void:
	if not LocalHome.inside():
		_finish(false, LocalHome.outside())
		return
	_main = load("res://main.tscn").instantiate()
	add_child(_main)
	if _main.sim == null:
		_finish(false, "the simulation is not running: " + _main.failure)
		return
	# Until the second exercise runs, this check reads the bridge itself and the game takes no events.
	_main.set_process(false)
	_main.autopilot = BRAKE
	_main.sim.reset()
	_phase = "first"


func _physics_process(_delta: float) -> void:
	if _done or _phase == "":
		return
	var sim: Node = _main.sim
	_frames += 1
	if _frames > 300:
		_finish(false, "stalled in the phase \"%s\"" % _phase)
		return
	match _phase:
		"first":
			sim.poll()
			if sim.attempt_started_at() > 0:
				sim.press("drive")
				sim.press("lights")
				if not _main.start_exercise("stop_line"):
					_finish(false, "the second exercise did not start: " + _main.failure)
					return
				_left = sim.take_events()
				_main.set_process(true)
				_phase = "second"
				_frames = 0
		"second":
			if _frames == 30:
				var report := "the new exercise at tick %d: selector %s, lights %s; events left from the first: %s" % [
					sim.tick(), sim.selector(), sim.lights(), _left]
				_finish(sim.tick() > 0 and sim.selector() == "P" and sim.lights() == "off" and _left.is_empty(),
						report)


func _finish(ok: bool, detail: String) -> void:
	_done = true
	print(("EXERCISE CHANGE OK " if ok else "EXERCISE CHANGE FAIL ") + detail)
	get_tree().quit(0 if ok else 1)
