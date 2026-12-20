# Smoke test without a screen, through the real bridge and server: loads the main scene, moves the selector to D
# with the brake held, switches on the left indicator and the lights and looks in the left mirror, holds the
# accelerator for three seconds of real time and checks that the car moved forward and that the switches came
# back from the simulation; then saves the drive as a replay, plays it (the car must be back near its start,
# with the replay running), and takes over (live again).
# Prints "SMOKE OK ..." and exits 0, or "SMOKE FAIL ..." and exits 1. Run from the driving-simulator folder:
#   ./run.sh --headless --log-file "$PWD/local/logs/smoke.log" res://tests/smoke.tscn --quit-after 1200
extends Node

const LocalHome := preload("res://local_home.gd")
const DRIVE_FRAMES := 180
## Inside the project's git-ignored local/ folder, so a test run leaves nothing in the user's data folder.
const REPLAY_FILE := "res://../local/replays/smoke.replay"
var _main: Node
var _frames := 0
var _start := Vector3.ZERO
var _report := ""
var _done := false
var _driving := false


func _ready() -> void:
	if not LocalHome.inside():
		_finish(false, LocalHome.outside())
		return
	_main = load("res://main.tscn").instantiate()
	add_child(_main)
	# Free driving: from the middle crossing, facing north.
	if _main.sim == null or not _main.start_exercise("free"):
		return
	await _main.drive_off()
	_main.autopilot = {"throttle": 1.0, "brake": 0.0, "steer": 0.0, "handbrake": false, "look": 2}
	_main.sim.press("indicate_left")
	_main.sim.press("lights")
	_driving = true


func _physics_process(_delta: float) -> void:
	if _done:
		return
	var sim: Node = _main.sim
	if sim == null:
		_finish(false, "the simulation is not running: " + _main.failure)
		return
	if not _driving:
		return
	_frames += 1
	var position: Vector3 = sim.car_position()
	if _frames == 20:
		_start = position
		var switches := "selector %s, indicator %s, lights %s, look %d" % [
			sim.selector(), sim.indicator(), sim.lights(), sim.look()]
		_report = switches + "; "
		if switches != "selector D, indicator left, lights dipped, look 2":
			_finish(false, _report)
			return
	elif _frames == DRIVE_FRAMES:
		# Forward is -z; the car must also have stayed on its line.
		var moved := _start.z - position.z
		_report += "moved %.2f m forward, %.2f m sideways, %.1f km/h at tick %d" % [
			moved, position.x - _start.x, sim.speed_kmh(), sim.tick()]
		if moved < 5.0 or absf(position.x - _start.x) > 0.5 or sim.speed_kmh() < 10.0:
			_finish(false, _report)
			return
		var saved: String = sim.save_replay(ProjectSettings.globalize_path(REPLAY_FILE))
		var played: String = sim.play_replay(ProjectSettings.globalize_path(REPLAY_FILE))
		if saved != "" or played != "":
			_finish(false, "replay: %s %s" % [saved, played])
	elif _frames == DRIVE_FRAMES + 30:
		# Playing from the recording's start: early ticks, the car near where it began, the replay running and
		# covering most of the drive (the server's real-time ticks start a little after Godot's frames).
		var back := absf(position.z - _start.z)
		_report += "; replay at tick %d of %d, %.2f m from the start" % [sim.tick(), sim.replay_end(), back]
		if sim.replay_end() < DRIVE_FRAMES * 3 / 4 or sim.tick() > 90 or back > 5.0:
			_finish(false, _report)
			return
		sim.take_over()
	elif _frames == DRIVE_FRAMES + 40:
		_report += "; after the take-over replay_end %d" % sim.replay_end()
		var ok: bool = sim.replay_end() == -1 and sim.is_running() and _main.failure == ""
		_finish(ok, _report)


func _finish(ok: bool, detail: String) -> void:
	_done = true
	print(("SMOKE OK " if ok else "SMOKE FAIL ") + detail)
	get_tree().quit(0 if ok else 1)
