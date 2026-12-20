# The driven vehicle's model, built from the description the simulation sends (T-2209), without a screen. Checked, in
# this order:
# - A: a description of the check's own, without a simulation: a part of each role, one with all three insets, an
#   axle of three tyres and one lamp. The model holds exactly that and no other node: each part a mesh at its box in
#   its role's colour, the glass alone on the cabin's layer; each of the two wheels at its axle's place, with a tyre of
#   the radius and width sent and the bar that shows it turning at each place sent; the lamp of its kind at its place,
#   lit by the state though the model has no lamp of the other kinds. The inset part's surface is read back from the
#   engine: twelve triangles on the eight corners its numbers give, two in each of its six faces, each with its face's
#   normal pointing out and wound as the engine winds its own box.
# - A2: the most a file can ask, five axles of twin tyres, 32 parts and ten lamps: 103 nodes and 82 meshes; the time
#   the model took to build is printed.
# - B: the tests' vehicle of three axles, through the real bridge and server: the model holds what the bridge gives,
#   four parts, one tyre a wheel on the first two axles and two on the third, ten lamps, and the driver's camera at the
#   file's eye; the brake lamps light with the brake, the head lamps with the lights and the left indicators with their
#   flash.
# - C: the sedan: two parts, body and glass, four wheels of one tyre, ten lamps and the driver's camera where it was,
#   within 0.1 mm of what the bridge gives and 1 mm of the formulas the game drew every car by before.
# - D: a name or class change keeps the model. A change to the glass, lamps, eye, tyres or mirrors replaces it
#   and transfers the same camera. B to E check the fitted mirrors and all four vehicle classes.
# - E: independent mirror reads, inherited and explicit impossible looks. Failure, restart and stop clear the welcome.
# Every file it writes goes under files/ in the folder given with --run-dir, and it refuses a folder another run has
# used. Prints "VEHICLE MODEL OK ..." and exits 0, or "VEHICLE MODEL FAIL ..." and exits 1 (also when a step stalls).
# Run from the driving-simulator folder:
#   mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/vehicle_model.XXXXXX")" && ./run.sh --headless --log-file "$run/vehicle_model.log" res://tests/vehicle_model.tscn --quit-after 3000 -- --run-dir="$run"
extends Node

const LocalHome := preload("res://local_home.gd")
const TEST_VEHICLES := "res://../crates/sim-core/tests/vehicles"
const THREE_AXLE_FILE := "three-axle.toml"
const SEDAN := "res://../data/vehicles/sedan.toml"
const CAR_MIRRORS := [
	[2, Vector3(-1.01, 0.51, -0.22), Vector3(0.301, 0.018, 0.953), 0.18, 0.11],
	[3, Vector3(0.00, 0.77, -0.28), Vector3(-0.186, -0.130, 0.974), 0.24, 0.07],
	[4, Vector3(1.01, 0.51, -0.22), Vector3(-0.472, -0.005, 0.882), 0.18, 0.11],
]
const TRUCK_MIRRORS := [
	[2, Vector3(-1.34, 1.18, -3.64), Vector3(0.465, -0.012, 0.886), 0.24, 0.42],
	[4, Vector3(1.34, 1.18, -3.64), Vector3(-0.590, -0.058, 0.806), 0.24, 0.42],
]
## Physics frames (60 a second) a step may wait for its state before the check fails with the step's name.
const STEP_LIMIT := 600
## In metres: a place or size placed from the description, within a tenth of a millimetre; one the formulas of before
## gave, within a millimetre; a corner read back from the engine, within a hundredth of one.
const NEAR := 1e-4
const OLD := 1e-3
const FINE := 1e-5
## For a normal read back from the engine, which keeps it in a shorter form than a corner.
const NORMAL := 1e-3
const ROLE_COLOURS := {"body": CarModel.BODY_COLOR, "glass": CarModel.GLASS_COLOR, "cargo": CarModel.CARGO_COLOR,
		"bed": CarModel.BED_COLOR, "frame": CarModel.FRAME_COLOR, "trim": CarModel.TRIM_COLOR}
const LAMP_COLOURS := {"head": CarModel.HEAD_COLOR, "brake": CarModel.BRAKE_COLOR,
		"reversing": CarModel.REVERSING_COLOR, "left": CarModel.INDICATOR_COLOR, "right": CarModel.INDICATOR_COLOR}

var _main: Node
## The run's own folder for the files the check writes.
var _files := ""
var _report: Array[String] = []
var _done := false


func _ready() -> void:
	if not LocalHome.inside():
		_finish(false, LocalHome.outside())
		return
	var run := ""
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--run-dir="):
			run = arg.trim_prefix("--run-dir=")
	if run == "" or not DirAccess.dir_exists_absolute(run):
		_finish(false, "the run's own folder is needed: -- --run-dir=<an existing folder>")
		return
	# Made here, so that a folder another run has used is refused.
	_files = run.path_join("files")
	if DirAccess.make_dir_absolute(_files) != OK:
		_finish(false, "%s could not be made: another run has used this folder; give a new one" % _files)
		return
	if not _part_a() or not _part_a2():
		return
	_main = load("res://main.tscn").instantiate()
	add_child(_main)
	if _main.get_script() == null:
		_finish(false, "game/main.gd did not load: its error is above")
		return
	if _main.sim == null:
		_finish(false, "the simulation is not running: " + _main.failure)
		return
	var lit: bool = await _part_b()
	if not lit or not _part_c() or not await _part_d() or not _part_e():
		return
	_finish(true, "; ".join(_report))


## A: a description of the check's own, built without a simulation.
func _part_a() -> bool:
	var parts := []
	var roles: Array = ROLE_COLOURS.keys()
	for i in roles.size():
		parts.append(_part(roles[i], Vector3(0.1 * i - 0.25, 0.2 * i - 0.3, 0.15 * i - 0.4), Vector3(0.6, 0.1, 0.9)))
	# The glass with all three insets: sloped at the front and at the rear, and narrowed at the sides.
	parts[1]["inset_front"] = 0.3
	parts[1]["inset_rear"] = 0.2
	parts[1]["inset_sides"] = 0.05
	var axles := [{"center": Vector3(0.05, -0.25, -1.1), "track": 1.6, "radius": 0.33, "width": 0.22,
			"tyres": PackedFloat32Array([-0.26, 0.0, 0.26])}]
	var lamps := [{"kind": "brake", "center": Vector3(0.5, 0.2, 2.4), "half": Vector3(0.15, 0.06, 0.02)}]
	var model := CarModel.new()
	model.build(parts, axles, lamps)
	add_child(model)
	var wrong := _model_wrong(model, parts, axles, lamps)
	if wrong == "":
		wrong = _surface_wrong(model.get_child(1) as MeshInstance3D, parts[1])
	if wrong == "":
		# Every kind lit, though the model has a brake lamp alone.
		model.set_lamps("dipped", true, true, true, true)
		if _energies(model, "brake") != [2.5]:
			wrong = "the brake lamp glows by %s with the brake on, not [2.5]" % [_energies(model, "brake")]
	model.free()
	if not _right("A", wrong):
		return false
	_report.append("A: a part of each role, the glass with three insets and its surface read back as twelve triangles"
			+ " on its eight corners; an axle of three tyres; one lamp; nothing else")
	return true


## A2: the most a file can ask: five axles of twin tyres, 32 parts, all with insets, and the ten lamps.
func _part_a2() -> bool:
	var parts := []
	var roles: Array = ROLE_COLOURS.keys()
	for i in 32:
		var part := _part(roles[i % roles.size()], Vector3(0.0, 0.1 * i, 0.0), Vector3(1.2, 0.05, 4.0))
		part["inset_front"] = 0.4
		part["inset_rear"] = 0.3
		part["inset_sides"] = 0.1
		parts.append(part)
	var axles := []
	for i in 5:
		axles.append({"center": Vector3(0.0, -0.5, 1.4 * i - 3.0), "track": 1.8, "radius": 0.5, "width": 0.3,
				"tyres": PackedFloat32Array([-0.17, 0.17])})
	var lamps := []
	for kind: String in ["head", "brake", "reversing", "left", "left", "head", "brake", "reversing", "right", "right"]:
		lamps.append({"kind": kind, "center": Vector3(0.0, 0.5, 4.0), "half": Vector3(0.15, 0.06, 0.02)})
	var model := CarModel.new()
	var started := Time.get_ticks_usec()
	model.build(parts, axles, lamps)
	var took := (Time.get_ticks_usec() - started) / 1000.0
	add_child(model)
	var nodes := model.find_children("*", "", true, false).size() + 1
	var meshes := model.find_children("*", "MeshInstance3D", true, false).size()
	var wrong := _model_wrong(model, parts, axles, lamps)
	model.free()
	if wrong == "" and (nodes != 103 or meshes != 82):
		wrong = "%d nodes and %d meshes, not 103 and 82" % [nodes, meshes]
	if not _right("A2", wrong):
		return false
	_report.append("A2: five axles of twin tyres, 32 parts and ten lamps: %d nodes and %d meshes, built in %.2f ms"
			% [nodes, meshes, took])
	return true


## B: the tests' vehicle of three axles, through the real bridge and server.
func _part_b() -> bool:
	if not _start("B", ProjectSettings.globalize_path(TEST_VEHICLES.path_join(THREE_AXLE_FILE))):
		return false
	var sim: Node = _main.sim
	var car: CarModel = _main._car
	var parts: Array = sim.vehicle_parts()
	var axles: Array = sim.vehicle_axles()
	var lamps: Array = sim.vehicle_lamps()
	if not _right("B", _cab_wrong(sim, "truck", TRUCK_MIRRORS)):
		return false
	if not _right("B", _model_wrong(car, parts, axles, lamps)):
		return false
	# Against the file: the frame, the cab below its windows, the windows and the cargo box; one tyre a wheel on the
	# first two axles and two on the third, 0.184 m either side of its middle; ten lamps; the driver's eye.
	var roles := parts.map(func(part: Dictionary) -> String: return part["role"])
	var tyres := axles.map(func(axle: Dictionary) -> int: return (axle["tyres"] as PackedFloat32Array).size())
	var wrong := ""
	if roles != ["frame", "body", "glass", "cargo"] or tyres != [1, 1, 2] or lamps.size() != 10:
		wrong = "parts %s, tyres %s and %d lamps, not the file's" % [roles, tyres, lamps.size()]
	else:
		var twin: PackedFloat32Array = axles[2]["tyres"]
		if absf(twin[0] + 0.184) > NEAR or absf(twin[1] - 0.184) > NEAR:
			wrong = "the twin tyres at %s, not 0.184 m either side" % twin
	if wrong == "":
		wrong = _camera_wrong(Vector3(-0.55, 1.30, -3.17))
	if not _right("B", wrong):
		return false
	# The lamps light with the state: the brake lamps while the brake is held, the head lamps with the lights, and the
	# left indicators with their flash.
	await _main.drive_off()
	var braked := func() -> bool: return sim.brake_lamps() and _energies(car, "brake") == [2.5, 2.5] \
			and _energies(car, "head") == [0.0, 0.0]
	if not await _until("B: the brake lamps lit with the brake", braked):
		return false
	sim.press("lights")
	var dipped := func() -> bool: return sim.lights() == "dipped" and _energies(car, "head") == [1.5, 1.5]
	if not await _until("B: the head lamps lit with the lights", dipped):
		return false
	sim.press("indicate_left")
	for flash: bool in [true, false]:
		var energy := 3.0 if flash else 0.0
		var flashing := func() -> bool: return sim.indicator() == "left" and sim.flash_on() == flash \
				and _energies(car, "left") == [energy, energy] and _energies(car, "right") == [0.0, 0.0]
		if not await _until("B: the left indicators %s with their flash" % ("lit" if flash else "dark"), flashing):
			return false
	_report.append("B: the three axles' four parts, six wheels of eight tyres, ten lamps and the eye as the bridge gives"
			+ " them; the brake, head and left lamps lit with the state")
	return true


## C: the sedan, as the bridge gives it and as the game drew every car before (game/car_model.gd before T-2209).
func _part_c() -> bool:
	if not _start("C", ProjectSettings.globalize_path(SEDAN)):
		return false
	var sim: Node = _main.sim
	var car: CarModel = _main._car
	var parts: Array = sim.vehicle_parts()
	var axles: Array = sim.vehicle_axles()
	var lamps: Array = sim.vehicle_lamps()
	if not _right("C", _cab_wrong(sim, "car", CAR_MIRRORS)):
		return false
	if not _right("C", _model_wrong(car, parts, axles, lamps)):
		return false
	var roles := parts.map(func(part: Dictionary) -> String: return part["role"])
	var one := PackedFloat32Array([0.0])
	var single := axles.all(func(axle: Dictionary) -> bool: return axle["tyres"] == one)
	if roles != ["body", "glass"] or axles.size() != 2 or not single or lamps.size() != 10:
		return _right("C", "parts %s, %d axles, tyres of one each %s and %d lamps" % [roles, axles.size(), single,
				lamps.size()])
	if not _right("C", _camera_wrong(Vector3(-0.37, 0.62, 0.55))):
		return false
	# The formulas of before, from the body's box (1.80 by 4.70 m, from 0.15 to 1.45 m up) and the wheels' radius, the
	# centre of mass 0.55 m up and 0.27 m ahead of the box's middle: the body, the cabin, then each side's head, brake
	# and reversing lamps and its indicators at the front and the rear.
	var half_width := 0.90
	var half_length := 2.35
	var roof := 1.45
	var height := 0.55
	var middle := 0.27
	var bottom := 0.15 + 0.85 * 0.32
	var belt := bottom + 0.45 * (roof - bottom)
	var lamp_y := bottom + 0.7 * (belt - bottom) - height
	var old := [[Vector3(0.0, (bottom + belt) / 2.0 - height, middle),
			Vector3(2.0 * half_width, belt - bottom, 2.0 * half_length)],
			[Vector3(0.0, (belt + roof) / 2.0 - height, middle + 0.08 * half_length),
			Vector3(1.8 * half_width, roof - belt, 1.05 * half_length)]]
	var front := middle - half_length - 0.01
	var rear := middle + half_length + 0.01
	for side: float in [-1.0, 1.0]:
		old.append([Vector3(side * 0.62 * half_width, lamp_y, front), Vector3(0.32, 0.12, 0.04)])
		old.append([Vector3(side * 0.62 * half_width, lamp_y, rear), Vector3(0.30, 0.12, 0.04)])
		old.append([Vector3(side * 0.30 * half_width, lamp_y, rear), Vector3(0.12, 0.10, 0.04)])
		for z: float in [front, rear]:
			old.append([Vector3(side * 0.92 * half_width, lamp_y, z), Vector3(0.12, 0.10, 0.05)])
	# The parts are the model's first two children and the lamps its last ten, leaving out the driver's camera.
	var children := car.get_children().filter(func(node: Node) -> bool: return not (node is Camera3D))
	var boxes: Array = children.slice(0, 2) + children.slice(children.size() - 10)
	for i in old.size():
		var instance := boxes[i] as MeshInstance3D
		var size := instance.mesh.get_aabb().size
		if instance.position.distance_to(old[i][0]) > OLD or size.distance_to(old[i][1]) > OLD:
			return _right("C", "box %d at %s of %s, where the formulas of before give %s of %s" % [i, instance.position,
					size, old[i][0], old[i][1]])
	for axle: Dictionary in axles:
		if absf(axle["radius"] - 0.32) > OLD or absf(axle["width"] - 0.21) > OLD:
			return _right("C", "tyres of %f by %f, not 0.32 by 0.21 as before" % [axle["radius"], axle["width"]])
	_report.append("C: the sedan's body, glass, four wheels and ten lamps within 0.1 mm of the bridge's and 1 mm of the"
			+ " formulas of before; the driver's camera where it was")
	return true


## D: the model kept for the same description and built anew for another, in files written from the sedan's text.
func _part_d() -> bool:
	var sedan := ProjectSettings.globalize_path(SEDAN)
	var text := FileAccess.get_file_as_string(sedan)
	# Each file: its name, the words its edit is looked for after, the words it changes and what they become.
	var edits := [["copy.toml", "", "Family sedan", "Renamed sedan"],
			["class.toml", "", 'class = "car"', 'class = "van"'],
			["mirror.toml", "[[cab.mirror]]", "width_m = 0.18", "width_m = 0.19"],
			["glass.toml", "", "to_m = [0.81, 1.45, 1.422]", "to_m = [0.81, 1.40, 1.422]"],
			["lamps.toml", "", "front_m = 0.746", "front_m = 0.80"],
			["eye.toml", "", "eye_m = [-0.37, 1.17, 0.28]", "eye_m = [-0.37, 1.22, 0.28]"],
			["twin.toml", "group = \"rear\"", "tyres = \"single\"", "tyres = \"twin\""]]
	for edit: Array in edits:
		var name_of: String = edit[0]
		var file_text := text
		if edit[2] != "":
			# The engine finds an empty text nowhere, so an edit without words to look after looks from the start.
			var after := text.find(edit[1]) if edit[1] != "" else 0
			var at := text.find(edit[2], after) if after >= 0 else -1
			if at < 0:
				return _right("D", "%s: the sedan's text has no \"%s\" after \"%s\"" % [name_of, edit[2], edit[1]])
			file_text = text.substr(0, at) + edit[3] + text.substr(at + (edit[2] as String).length())
		var path := _files.path_join(name_of)
		var file := FileAccess.open(path, FileAccess.WRITE)
		if file == null:
			return _right("D", "%s could not be written" % path)
		file.store_string(file_text)
		file.close()
		if not _start("D: the sedan before %s" % name_of, sedan):
			return false
		var before: CarModel = _main._car
		var camera: Camera3D = _main._driver_camera
		if not _start("D: " + name_of, path):
			return false
		var car: CarModel = _main._car
		var sim: Node = _main.sim
		var wrong := ""
		if name_of in ["copy.toml", "class.toml"]:
			if car != before:
				wrong = "a change of name or class got a new model"
			elif name_of == "class.toml":
				wrong = _cab_wrong(sim, "van", CAR_MIRRORS)
		elif car == before:
			wrong = "the sedan's model was kept"
		else:
			wrong = _model_wrong(car, sim.vehicle_parts(), sim.vehicle_axles(), sim.vehicle_lamps())
			if wrong == "":
				wrong = _camera_wrong(sim.driver_eye())
			if camera != _main._driver_camera or not before.is_queued_for_deletion():
				wrong = "the old model or its camera was left behind"
			await get_tree().process_frame
			if is_instance_valid(before):
				wrong = "the old model survived the frame"
		if not _right("D: " + name_of, wrong):
			return false
	_report.append("D: name and class kept the model, glass, lamps, eye, tyres and mirrors replaced it and kept the camera")
	return true


func _cab_wrong(sim: Node, kind: String, expected: Array) -> String:
	if not sim.has_method("vehicle_class") or not sim.has_method("vehicle_mirrors"):
		return "the bridge lacks the class or mirrors"
	var mirrors: Array = sim.vehicle_mirrors()
	if sim.vehicle_class() != kind or mirrors.size() != expected.size():
		return "expected %s with %d mirrors, got %s with %d" % [kind, expected.size(), sim.vehicle_class(), mirrors.size()]
	for i in expected.size():
		var m: Dictionary = mirrors[i]
		var want: Array = expected[i]
		if m.size() != 5 or not m.has_all(["look", "center", "normal", "width", "height"]) \
				or m.look != want[0] or m.center.distance_to(want[1]) > FINE or m.normal != want[2] \
				or not is_equal_approx(m.width, want[3]) or not is_equal_approx(m.height, want[4]):
			return "mirror %d gave %s, expected %s" % [i, m, want]
	return ""


func _stopped(sim: Node) -> bool:
	return not sim.is_running() and sim.driver_eye() == Vector3.ZERO and _cab_wrong(sim, "", []) == ""


## E: independent reads of the current welcome. A failed start must drop the previous one.
func _part_e() -> bool:
	var sim: Node = ClassDB.instantiate("SimBridge")
	add_child(sim)
	var exercise := ProjectSettings.globalize_path("res://../data/exercises/free.toml")
	var rules := _files.path_join("shoulders.toml")
	var preset := FileAccess.get_file_as_string("res://../data/rules/presets/default.toml")
	var groups := "[observation]\n"
	for key in ["moving_off", "reversing", "turning_left", "turning_right", "changing_lane_left", "changing_lane_right"]:
		groups += key + ' = [["left_shoulder", "right_shoulder"]]\n'
	var file := FileAccess.open(rules, FileAccess.WRITE)
	if file == null:
		return _right("E", "could not write the preset")
	file.store_string(preset.left(preset.find("[observation]")) + groups + preset.substr(preset.find("[faults]")))
	file.close()
	var sedan := ProjectSettings.globalize_path(SEDAN)
	var error: String = sim.start(sedan, exercise, rules, 2259)
	if not _right("E", error) or not _right("E", _cab_wrong(sim, "car", CAR_MIRRORS)):
		return false
	var copy: Array = sim.vehicle_mirrors()
	copy[0].center = Vector3.ZERO
	copy.clear()
	if not _right("E: reread", _cab_wrong(sim, "car", CAR_MIRRORS)):
		return false

	var path := _files.path_join("cab.toml")
	var text := FileAccess.get_file_as_string(sedan)
	var first := text.find("[[cab.mirror]]")
	var second := text.find("[[cab.mirror]]", first + 1)
	var lamps := text.find("[lamps]", second)
	if first < 0 or second < 0 or lamps < 0:
		return _right("E", "missing sedan mirror tables")
	var one := text.left(second) + text.substr(lamps)
	var none := text.left(first) + text.substr(lamps)
	var plain := text.left(text.find("[cab]"))
	for description: String in ["[cab", one, none, plain]:
		file = FileAccess.open(path, FileAccess.WRITE)
		if file == null:
			return _right("E", "could not write the cab")
		file.store_string(description.replace('class = "car"', 'class = "tractor_unit"'))
		file.close()
		error = sim.start(path, exercise, rules, 2259)
		if description == "[cab":
			if error.is_empty() or not _stopped(sim):
				return _right("E", "failed start kept a welcome")
			continue
		var expected := CAR_MIRRORS.slice(0, 1) if description == one else []
		if not _right("E: restart", error) or not _right("E", _cab_wrong(sim, "tractor_unit", expected)):
			return false
		if description == one and sim.driver_eye().distance_to(Vector3(-0.37, 0.62, 0.55)) > FINE:
			return _right("E", "wrong eye after restart")
		sim.stop()
		if not _stopped(sim):
			return _right("E", "stop kept a welcome")
	# A two-mirror van can inherit the whole root. Neither an empty group nor a
	# group it cannot satisfy may leave the previous drive's welcome behind.
	file = FileAccess.open(path, FileAccess.WRITE)
	if file == null:
		return _right("E", "could not write the vehicle")
	var truck := FileAccess.get_file_as_string(TEST_VEHICLES.path_join(THREE_AXLE_FILE))
	file.store_string(truck.replace('class = "truck"', 'class = "van"'))
	file.close()
	var good := preset.left(preset.find("[observation]")).replace('name = "default"', 'name = "probe"')
	var scores := preset.substr(preset.find("[faults]"))
	var reverse := 'reversing = [["left_shoulder", "right_shoulder"]]'
	for test: Array in [["[[]]", "group 1 is empty", false],
			['[["left_shoulder"], []]', "group 2 is empty", false],
			['[["centre_mirror"]]', "group 1 has no available look", false],
			['[["centre_mirror"]]', "group 1 has no available look", true]]:
		var bad := groups.replace(reverse, "reversing = " + str(test[0]))
		if test[2]:
			bad = groups + bad.replace("[observation]", "[observation.van]")
		for table: String in [groups, bad, groups]:
			file = FileAccess.open(rules, FileAccess.WRITE)
			if file == null:
				return _right("E", "could not write the preset")
			file.store_string(good + table + scores)
			file.close()
			error = sim.start(path, exercise, rules, 2222)
			if table == groups:
				if not _right("E: van", error) or not _right("E: van", _cab_wrong(sim, "van", TRUCK_MIRRORS)):
					return false
			else:
				for part: String in ["probe v7", "driven class van", "reversing", test[1]]:
					if not error.contains(part):
						return _right("E", "missing %s in refusal: %s" % [part, error])
				if not _stopped(sim):
					return _right("E", "refused preset kept the van's welcome")
	sim.stop()

	sim.queue_free()
	_report.append("E: independent mirrors, refused observation groups, restarted and stopped bridge")
	return true


func _part(role: String, center: Vector3, half: Vector3) -> Dictionary:
	return {"role": role, "center": center, "half": half, "inset_front": 0.0, "inset_rear": 0.0, "inset_sides": 0.0}


## Starts free driving in the vehicle of `file`, as the menu's choice of a vehicle does.
func _start(step: String, file: String) -> bool:
	_main.vehicle_file = file
	if _main.sim == null or not _main.start_exercise("free"):
		return _right(step, "free driving did not start: " + _main.failure)
	return true


## Where the model differs from the description it was built from (as the bridge gives it: parts, axles and lamps, each
## a dictionary), before the first state moves its wheels; or "". The model's children are its parts in their order,
## two wheels an axle (left, then right) and its lamps in their order, and it has no other node but the driver's
## camera, which the game puts in it (`_camera_wrong` checks that).
func _model_wrong(car: CarModel, parts: Array, axles: Array, lamps: Array) -> String:
	var tyres := 0
	for axle: Dictionary in axles:
		tyres += 2 * (axle["tyres"] as PackedFloat32Array).size()
	var nodes := 1 + parts.size() + 4 * axles.size() + 2 * tyres + lamps.size()
	var meshes := parts.size() + 2 * tyres + lamps.size()
	var drawn := func(node: Node) -> bool: return not (node is Camera3D)
	var found_nodes := car.find_children("*", "", true, false).filter(drawn).size() + 1
	var found_meshes := car.find_children("*", "MeshInstance3D", true, false).size()
	if found_nodes != nodes or found_meshes != meshes:
		return "%d nodes and %d meshes, not %d and %d" % [found_nodes, found_meshes, nodes, meshes]
	var children := car.get_children().filter(drawn)
	if children.size() != parts.size() + 2 * axles.size() + lamps.size():
		return "%d nodes under the model, not its %d parts, %d wheels and %d lamps" % [children.size(), parts.size(),
				2 * axles.size(), lamps.size()]
	var cabin := 1 << (CarModel.CABIN_LAYER - 1)
	for i in parts.size():
		var part: Dictionary = parts[i]
		var instance := children[i] as MeshInstance3D
		var wrong := "not a mesh" if instance == null else _box_wrong(instance, part["center"], part["half"])
		if wrong == "" and _colour(instance) != ROLE_COLOURS[part["role"]]:
			wrong = "not in its role's colour"
		if wrong == "" and instance.layers != (cabin if part["role"] == "glass" else 1):
			wrong = "on the layers %d" % instance.layers
		if wrong != "":
			return "part %d (%s): %s" % [i, part["role"], wrong]
	var wheel := 0
	for axle: Dictionary in axles:
		var places: PackedFloat32Array = axle["tyres"]
		for side: float in [-1.0, 1.0]:
			var pivot := children[parts.size() + wheel] as Node3D
			if pivot == null or wheel >= car.wheel_count() or pivot != car._steer_pivots[wheel]:
				return "the model's child %d is not its wheel %d" % [parts.size() + wheel, wheel]
			var rest: Vector3 = axle["center"] + Vector3(side * axle["track"] / 2.0, 0.0, 0.0)
			if pivot.position.distance_to(rest) > NEAR:
				return "wheel %d stands at %s before the first state, not at its axle's place %s" % [wheel,
						pivot.position, rest]
			var spinner: Node3D = car._spinners[wheel]
			if spinner.get_parent() != pivot or spinner.get_child_count() != 2 * places.size():
				return "wheel %d has not a tyre and its bar at each of its %d places" % [wheel, places.size()]
			for t in places.size():
				var tyre := spinner.get_child(2 * t) as MeshInstance3D
				var bar := spinner.get_child(2 * t + 1) as MeshInstance3D
				if tyre == null or bar == null or not (tyre.mesh is CylinderMesh) or not (bar.mesh is BoxMesh):
					return "wheel %d, tyre %d: not a tyre and its bar" % [wheel, t]
				var place := Vector3(places[t], 0.0, 0.0)
				if tyre.position.distance_to(place) > NEAR or bar.position.distance_to(place) > NEAR:
					return "wheel %d, tyre %d at %s, not %s" % [wheel, t, tyre.position, place]
				var cylinder := tyre.mesh as CylinderMesh
				var size := Vector3(cylinder.top_radius, cylinder.bottom_radius, cylinder.height)
				if size.distance_to(Vector3(axle["radius"], axle["radius"], axle["width"])) > NEAR:
					return "wheel %d, tyre %d of radius %f and width %f, not %f and %f" % [wheel, t,
							cylinder.top_radius, cylinder.height, axle["radius"], axle["width"]]
				if _colour(tyre) != CarModel.TYRE_COLOR or _colour(bar) != CarModel.HUB_COLOR or tyre.layers != 1 \
						or bar.layers != 1:
					return "wheel %d, tyre %d: not in the tyres' colours on the first layer" % [wheel, t]
			wheel += 1
	if car.wheel_count() != wheel:
		return "%d wheels, not %d" % [car.wheel_count(), wheel]
	for i in lamps.size():
		var lamp: Dictionary = lamps[i]
		var instance := children[parts.size() + wheel + i] as MeshInstance3D
		var wrong := "not a mesh" if instance == null else _box_wrong(instance, lamp["center"], lamp["half"])
		if wrong == "":
			var material := instance.material_override as StandardMaterial3D
			var of_kind: Array = car._lamps.get(lamp["kind"], [])
			if material == null or material.emission != LAMP_COLOURS[lamp["kind"]] or not of_kind.has(material) \
					or instance.layers != 1:
				wrong = "not lit as a lamp of its kind"
		if wrong != "":
			return "lamp %d (%s): %s" % [i, lamp["kind"], wrong]
	return ""


## Where a box's mesh differs from the box at `center` of half its size `half`, or "".
func _box_wrong(instance: MeshInstance3D, center: Vector3, half: Vector3) -> String:
	if instance.mesh == null:
		return "no mesh"
	if instance.position.distance_to(center) > NEAR or not instance.basis.is_equal_approx(Basis.IDENTITY):
		return "at %s, turned by %s, not at %s" % [instance.position, instance.rotation, center]
	var box := instance.mesh.get_aabb()
	if box.position.distance_to(-half) > NEAR or box.size.distance_to(2.0 * half) > NEAR:
		return "of %s from %s, not %s from %s" % [box.size, box.position, 2.0 * half, -half]
	return ""


## Where the surface of a part with insets, read back from the engine, differs from its numbers, or "": twelve
## triangles on its eight corners (the bottom face whole, the top narrowed by the insets), two in each of its six faces,
## each with its face's normal at every corner, pointing away from the part's middle, and wound as the engine winds the
## faces of its own box.
func _surface_wrong(instance: MeshInstance3D, part: Dictionary) -> String:
	var winding := _winding(BoxMesh.new())
	if winding == 0.0:
		return "the engine's own box cannot be read back"
	var triangles := _triangles(instance.mesh)
	if triangles.size() != 12:
		return "the inset part's surface reads back as %d triangles, not 12" % triangles.size()
	var h: Vector3 = part["half"]
	var front: float = part["inset_front"]
	var rear: float = part["inset_rear"]
	var sides: float = part["inset_sides"]
	var corners: Array[Vector3] = [Vector3(-h.x, -h.y, -h.z), Vector3(h.x, -h.y, -h.z), Vector3(h.x, -h.y, h.z),
			Vector3(-h.x, -h.y, h.z), Vector3(-h.x + sides, h.y, -h.z + front), Vector3(h.x - sides, h.y, -h.z + front),
			Vector3(h.x - sides, h.y, h.z - rear), Vector3(-h.x + sides, h.y, h.z - rear)]
	# The faces by their corners: the bottom, the top, the front, the rear, the left side and the right.
	var faces := [[0, 1, 2, 3], [4, 5, 6, 7], [0, 1, 5, 4], [3, 2, 6, 7], [0, 3, 7, 4], [1, 2, 6, 5]]
	var in_face := [[], [], [], [], [], []]
	for t in triangles.size():
		var triangle: Array = triangles[t]
		var at := []
		for k in 3:
			var place: Vector3 = triangle[k][0]
			for c in corners.size():
				if place.distance_to(corners[c]) < FINE:
					at.append(c)
			if at.size() != k + 1:
				return "triangle %d has a corner at %s, not one of the eight" % [t, place]
		var face := -1
		for f in faces.size():
			if at[0] != at[1] and at[1] != at[2] and at[0] != at[2] and faces[f].has(at[0]) and faces[f].has(at[1]) \
					and faces[f].has(at[2]):
				face = f
		if face < 0:
			return "triangle %d, on the corners %s, lies in no face" % [t, at]
		in_face[face].append_array(at)
		var a: Vector3 = triangle[0][0]
		var b: Vector3 = triangle[1][0]
		var c: Vector3 = triangle[2][0]
		var turned := (b - a).cross(c - a)
		var out := turned.normalized()
		if out.dot((a + b + c) / 3.0) < 0.0:
			out = -out
		for k in 3:
			var normal: Vector3 = triangle[k][1]
			if normal.distance_to(out) > NORMAL:
				return "triangle %d has the normal %s at a corner, not its face's %s pointing out" % [t, normal, out]
		if signf(turned.dot(out)) != winding:
			return "triangle %d is wound the other way from the engine's own box" % t
	for f in faces.size():
		var seen := {}
		for corner: int in in_face[f]:
			seen[corner] = true
		if in_face[f].size() != 6 or seen.size() != 4:
			return "face %d holds %d triangles on %d corners, not two on its four" % [f, in_face[f].size() / 3,
					seen.size()]
	return ""


## The way the engine winds a triangle's corners about its normal, from a mesh of its own: 1.0 or -1.0, or 0.0 when the
## mesh cannot be read back or its triangles disagree.
func _winding(mesh: Mesh) -> float:
	var signs := {}
	for triangle: Array in _triangles(mesh):
		var a: Vector3 = triangle[0][0]
		var b: Vector3 = triangle[1][0]
		var c: Vector3 = triangle[2][0]
		var normal: Vector3 = triangle[0][1]
		signs[signf((b - a).cross(c - a).dot(normal))] = true
	return signs.keys()[0] if signs.size() == 1 else 0.0


## The triangles of a mesh's one surface as the engine gives them back, each three [corner, normal] pairs; none when
## the surface cannot be read.
func _triangles(mesh: Mesh) -> Array:
	if mesh == null or mesh.get_surface_count() != 1:
		return []
	var arrays := mesh.surface_get_arrays(0)
	if arrays.size() != Mesh.ARRAY_MAX or arrays[Mesh.ARRAY_VERTEX] == null or arrays[Mesh.ARRAY_NORMAL] == null:
		return []
	var vertices: PackedVector3Array = arrays[Mesh.ARRAY_VERTEX]
	var normals: PackedVector3Array = arrays[Mesh.ARRAY_NORMAL]
	var order := PackedInt32Array(range(vertices.size()))
	if arrays[Mesh.ARRAY_INDEX] != null:
		order = arrays[Mesh.ARRAY_INDEX]
	if normals.size() != vertices.size() or order.size() % 3 != 0:
		return []
	var triangles := []
	for i in range(0, order.size(), 3):
		var triangle := []
		for k in 3:
			triangle.append([vertices[order[i + k]], normals[order[i + k]]])
		triangles.append(triangle)
	return triangles


## Where the driver's camera is not in the model at `eye`, the bridge's eye, or "".
func _camera_wrong(eye: Vector3) -> String:
	var camera: Camera3D = _main._driver_camera
	if camera == null or camera.get_parent() != _main._car:
		return "the driver's camera is not in the model"
	var given: Vector3 = _main.sim.driver_eye()
	if camera.position.distance_to(eye) > NEAR or camera.position.distance_to(given) > NEAR:
		return "the driver's camera at %s, not the eye at %s (the bridge's %s)" % [camera.position, eye, given]
	return ""


func _colour(instance: MeshInstance3D) -> Color:
	var material := instance.material_override as StandardMaterial3D
	return Color.TRANSPARENT if material == null else material.albedo_color


## How brightly the model's lamps of `kind` glow, in their order.
func _energies(car: CarModel, kind: String) -> Array:
	var energies := []
	for material: StandardMaterial3D in car._lamps.get(kind, []):
		energies.append(material.emission_energy_multiplier)
	return energies


## Waits up to STEP_LIMIT physics frames for `condition`; false, with the check failed by `what`, when it never holds.
func _until(what: String, condition: Callable) -> bool:
	for frame in STEP_LIMIT:
		if condition.call():
			return true
		await get_tree().physics_frame
	return _right(what, "not within %d physics frames" % STEP_LIMIT)


## Whether `wrong` is empty; otherwise the check fails with the step's name and it.
func _right(step: String, wrong: String) -> bool:
	if wrong != "":
		_finish(false, "%s: %s" % [step, wrong])
	return wrong == ""


func _finish(ok: bool, detail: String) -> void:
	if _done:
		return
	_done = true
	print(("VEHICLE MODEL OK " if ok else "VEHICLE MODEL FAIL ") + detail)
	get_tree().quit(0 if ok else 1)
