# Drawing test without a screen: with rendering capped at 30 frames per second (half the simulation's 60 ticks;
# `-- --fps=N` sets another cap), holds the accelerator and checks, every frame, that the drawn car stays close
# behind the simulated one and moves on every frame. Prints "DRAWING OK ..." and exits 0, or "DRAWING FAIL ..."
# and exits 1. Run from the driving-simulator folder:
#   ./run.sh --headless --log-file "$PWD/local/logs/drawing.log" res://tests/drawing.tscn --quit-after 900
extends Node

const LocalHome := preload("res://local_home.gd")
const MEASURED_FRAMES := 90
## The drawn car may trail the newest state by a few ticks of travel, never by metres.
const MAX_LAG_M := 1.0
var _main: Node
var _frames := 0
var _start_usec := 0
var _worst_lag := 0.0
var _stalls := 0
var _last_drawn := Vector3.ZERO
var _done := false
var _driving := false


func _ready() -> void:
	if not LocalHome.inside():
		_finish(false, LocalHome.outside())
		return
	Engine.max_fps = 30
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--fps="):
			Engine.max_fps = int(arg.trim_prefix("--fps="))
	# Runs after the main scene has drawn this frame's car.
	process_priority = 100
	_main = load("res://main.tscn").instantiate()
	add_child(_main)
	# Free driving: from the middle crossing, facing north.
	if _main.sim == null or not _main.start_exercise("free"):
		return
	await _main.drive_off()
	_main.autopilot = {"throttle": 1.0, "brake": 0.0, "steer": 0.0, "handbrake": false}
	_driving = true


func _process(_delta: float) -> void:
	if _done:
		return
	var sim: Node = _main.sim
	if sim == null:
		_finish(false, "the simulation is not running: " + _main.failure)
		return
	if not _driving:
		return
	_frames += 1
	var drawn: Vector3 = _main._car.global_position
	# Give the car a second to get going at either cap. At 120 fps, after only 30 frames it still travels
	# less than the 1 cm we count as movement per frame.
	var warm_up := maxi(30, Engine.max_fps)
	if _frames == warm_up:
		_start_usec = Time.get_ticks_usec()
	elif _frames > warm_up:
		_worst_lag = maxf(_worst_lag, drawn.distance_to(sim.car_position()))
		# Driving north (-z) at several metres per second: every frame must move the drawn car on.
		if _last_drawn.z - drawn.z < 0.01:
			_stalls += 1
	_last_drawn = drawn
	if _frames == warm_up + MEASURED_FRAMES:
		var seconds := (Time.get_ticks_usec() - _start_usec) / 1000000.0
		var detail := "%.1f frames per second, worst lag %.2f m, %d of %d frames without movement, %.1f km/h" % [
			MEASURED_FRAMES / seconds, _worst_lag, _stalls, MEASURED_FRAMES, sim.speed_kmh()]
		_finish(_worst_lag < MAX_LAG_M and _stalls <= 3, detail)


func _finish(ok: bool, detail: String) -> void:
	_done = true
	print(("DRAWING OK " if ok else "DRAWING FAIL ") + detail)
	get_tree().quit(0 if ok else 1)
