# Wheels check without a screen, through the real bridge and server (T-2203): free driving with some steer, in the tests'
# vehicle of three axles, then in the sedan, then in the three axles again. Every frame the drawn car has one wheel for
# each of the simulation's, of its axle's radius and width, in its place and turned as far; every wheel rolls, and each
# axle's wheels steer by their axle's share. The menu also has words for the test vehicle's drive, which is at the front
# and at the rear but not on every axle.
# Prints "WHEELS OK ..." and exits 0, or "WHEELS FAIL ..." and exits 1. Run from the driving-simulator folder:
#   ./run.sh --headless --log-file "$PWD/local/logs/wheels.log" res://tests/wheels.tscn --quit-after 2400
extends Node

const LocalHome := preload("res://local_home.gd")
const TEST_VEHICLES := "res://../crates/sim-core/tests/vehicles"
const THREE_AXLE_FILE := "three-axle.toml"
## The vehicles' axles from the front, as their files say: the wheels' radius and width, and the share of the steering.
const THREE_AXLES := [[0.48, 0.30, 1.0], [0.46, 0.28, 0.7], [0.50, 0.32, 0.0]]
const SEDAN := [[0.32, 0.21, 1.0], [0.32, 0.21, 0.0]]
## A drive is compared in at least this many frames, however long they take to draw.
const MIN_FRAMES := 30
## The ticks of the simulation a drive has to roll every wheel and turn the first.
const MOVED_WITHIN := 300
## The last drive's frames a second: no drive may need a fast machine (external review, round 1, F2).
const SLOW_FPS := 5
## For a wheel's radius and width in metres, and for its steering angle in radians.
const FINE := 1e-6
## For a drawn wheel's place in metres, and for its turn in radians.
const NEAR := 1e-4

var _main: Node
## The axles the drawn car must have, compared every frame; empty while nothing is compared.
var _axles := []
var _frames := 0
## The wheels compared while more than a quarter turn from where they stood.
var _rolled := {}
var _report := PackedStringArray()
var _wrong := PackedStringArray()
var _done := false


func _ready() -> void:
	if not LocalHome.inside():
		_finish(false, LocalHome.outside())
		return
	# Runs after the main scene has set this frame's wheels.
	process_priority = 100
	_main = load("res://main.tscn").instantiate()
	add_child(_main)
	if _main.sim == null:
		_finish(false, "the simulation is not running: " + _main.failure)
		return
	var sedan: String = _main.vehicle_file
	var three := ProjectSettings.globalize_path(TEST_VEHICLES.path_join(THREE_AXLE_FILE))
	_check_menu()
	await _drive(three, THREE_AXLES)
	await _drive(sedan, SEDAN)
	Engine.max_fps = SLOW_FPS
	await _drive(three, THREE_AXLES)
	_finish(_wrong.is_empty(), "; ".join(_report if _wrong.is_empty() else _wrong))


## The words of the menu's vehicle step for the test vehicle's drive.
func _check_menu() -> void:
	for entry: Dictionary in _main.sim.vehicle_files(ProjectSettings.globalize_path(TEST_VEHICLES)):
		if entry["file"].get_file() != THREE_AXLE_FILE:
			continue
		var drive: String = entry.get("drive", entry["error"])
		var key := "menu.vehicle.drive." + drive
		var words: String = _main.texts.text(key)
		if drive != "mixed" or words == key:
			_wrong.append("the menu: %s's drive is \"%s\", shown as \"%s\"" % [THREE_AXLE_FILE, drive, words])
		_report.append("the menu: %s has \"%s\"" % [THREE_AXLE_FILE, words])
		return
	_wrong.append("the menu: %s is not listed" % THREE_AXLE_FILE)


## Starts free driving in the vehicle of `file`, as the menu's choice of a vehicle does, and drives it, turning right,
## while every frame is compared: until enough are, and every wheel has rolled and the first turned.
func _drive(file: String, axles: Array) -> void:
	var name_of := file.get_file()
	_main.vehicle_file = file
	if _main.sim == null or not _main.start_exercise("free"):
		_wrong.append("%s did not start: %s" % [name_of, _main.failure])
		return
	_axles = axles
	_frames = 0
	_rolled = {}
	await _main.drive_off()
	_main.autopilot = {"throttle": 1.0, "brake": 0.0, "steer": 0.5, "handbrake": false}
	var sim: Node = _main.sim
	var last_tick: int = sim.tick() + MOVED_WITHIN
	var moved := func() -> bool: return _rolled.size() == 2 * axles.size() and sim.wheel_steer(0) != 0.0
	while not _axles.is_empty() and (_frames < MIN_FRAMES or (not moved.call() and sim.tick() < last_tick)):
		await get_tree().process_frame
	if _axles.is_empty():
		return
	_axles = []
	var steer: float = sim.wheel_steer(0)
	if not moved.call():
		_wrong.append("%s: after %d ticks only wheels %s have rolled, and the first steers by %f" % [name_of,
				MOVED_WITHIN, _rolled.keys(), steer])
	for index in axles.size():
		for i: int in [2 * index, 2 * index + 1]:
			if absf(sim.wheel_steer(i) - axles[index][2] * steer) > FINE:
				_wrong.append("%s: wheel %d steers by %f, the first by %f" % [name_of, i, sim.wheel_steer(i), steer])
	_report.append("%s: %d wheels in %d frames, to tick %d" % [name_of, 2 * axles.size(), _frames, sim.tick()])


func _process(_delta: float) -> void:
	if _axles.is_empty() or not _main._car.visible:
		return
	_frames += 1
	var wrong := _difference()
	if wrong != "":
		_wrong.append("%s: %s" % [_main.vehicle_file.get_file(), wrong])
		_axles = []
	for i in 2 * _axles.size():
		if cos(_main.sim.wheel_spin(i)) < 0.0:
			_rolled[i] = true


## Where the drawn wheels differ from the simulation's, or "".
func _difference() -> String:
	var sim: Node = _main.sim
	var car: CarModel = _main._car
	if car.wheel_count() != 2 * _axles.size():
		return "%d wheels drawn, not %d" % [car.wheel_count(), 2 * _axles.size()]
	for index in _axles.size():
		var size := Vector2(_axles[index][0], _axles[index][1])
		for i: int in [2 * index, 2 * index + 1]:
			var pivot := car._steer_pivots[i]
			var spinner := car._spinners[i]
			var tyre: CylinderMesh = spinner.get_child(0).mesh
			var drawn := Vector2(tyre.top_radius, tyre.height)
			if drawn.distance_to(size) > FINE:
				return "wheel %d drawn %s by radius and width, not %s" % [i, drawn, size]
			if pivot.position.distance_to(sim.wheel_center(i)) > NEAR:
				return "wheel %d drawn at %s, not %s" % [i, pivot.position, sim.wheel_center(i)]
			if _apart(pivot.basis, Basis(Vector3.UP, -sim.wheel_steer(i))) > NEAR:
				return "wheel %d drawn steered by %s, not %f" % [i, pivot.rotation, sim.wheel_steer(i)]
			if _apart(spinner.basis, Basis(Vector3.RIGHT, -sim.wheel_spin(i))) > NEAR:
				return "wheel %d drawn rolled by %s, not %f" % [i, spinner.rotation, sim.wheel_spin(i)]
	return ""


## How far apart two turns take the unit axes, at most: for a small difference, its angle in radians. (The quaternions'
## own `angle_to` reads up to about 0.0005 for two equal turns.)
func _apart(a: Basis, b: Basis) -> float:
	return maxf((a.x - b.x).length(), maxf((a.y - b.y).length(), (a.z - b.z).length()))


func _finish(ok: bool, detail: String) -> void:
	if _done:
		return
	_done = true
	print(("WHEELS OK " if ok else "WHEELS FAIL ") + detail)
	get_tree().quit(0 if ok else 1)
