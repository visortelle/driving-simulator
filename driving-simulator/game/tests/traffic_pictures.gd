# T-2100, with a window only (the renderer draws the pictures): the other road users in the district's free drive,
# the player standing with the brake held. Waits until at least 20 road users are near the car, one braking and one
# indicating within 60 m in front of it, then saves the views from behind, from the driver's seat and from above, and
# the indicating road user close up with its indicator lit and dark, to the run's traffic/traffic-*.png, and quits.
# Refuses to run without a screen. Prints "TRAFFIC PICTURES OK ..." and exits 0, or "TRAFFIC PICTURES FAIL ..." and
# exits 1 (also when that scene does not come within 10 minutes). Run from the driving-simulator folder, with a window:
#   run="$(mktemp -d "$PWD/local/checks/traffic_pictures.XXXXXX")"
#   ./run.sh --resolution 1280x720 --log-file "$run/check.log" res://tests/traffic_pictures.tscn -- --run-dir="$run"
extends Node

## Emitted every frame once the main scene has drawn it.
signal looked

const LocalHome := preload("res://local_home.gd")
const TrafficOutput := preload("res://tests/traffic_output.gd")
const BRAKE := {"throttle": 0.0, "brake": 1.0, "steer": 0.0, "handbrake": false}
const NEAR := 20
const IN_FRONT_M := 60.0
const PATIENCE_MS := 600000
var _main: Node
var _done := false


func _ready() -> void:
	if not LocalHome.inside():
		_finish(false, LocalHome.outside())
		return
	if DisplayServer.get_name() == "headless":
		print("TRAFFIC PICTURES REFUSED: the pictures need a window and a fresh --run-dir under local/checks")
		get_tree().quit(1)
		return
	var folder := TrafficOutput.create_folder(OS.get_cmdline_user_args())
	if folder.is_empty():
		_finish(false, "give --run-dir a fresh folder under local/checks")
		return
	# After the main scene, so each frame's look sees what that frame draws.
	process_priority = 100
	_main = load("res://main.tscn").instantiate()
	_main.replay_file = folder.path_join("test.replay")
	add_child(_main)
	if _main.sim == null or not _main.start_exercise("district"):
		_finish(false, "the district did not start: " + _main.failure)
		return
	_main.autopilot = BRAKE
	var since := Time.get_ticks_msec()
	var most := 0
	while true:
		await looked
		var scene := _scene()
		most = maxi(most, _main._traffic.boxes.size())
		if Time.get_ticks_msec() - since > PATIENCE_MS:
			_finish(false, "within 10 minutes no moment with %d road users near, one braking and one indicating within %d m in front (at most %d near)" % [
					NEAR, roundi(IN_FRONT_M), most])
			return
		if scene.is_empty():
			continue
		var saved: Array[String] = []
		for i in _main.VIEW_NAMES.size():
			_main._set_view(i)
			var path := await _save(folder, "traffic-%s.png" % _main.VIEW_NAMES[i])
			if path.is_empty():
				return
			saved.append(path)
		_main._set_view(0)
		var close_ups := await _indicator_close_ups(folder, scene["indicating"], scene["side"])
		if _done:
			return
		if close_ups.is_empty():
			# The road user left or stopped indicating before both pictures: wait for another moment.
			continue
		saved.append_array(close_ups)
		_finish(true, "at tick %d: %d road users near, road user %d braking %.0f m and road user %d indicating %s %.0f m in front; saved %s" % [
				_main.sim.tick(), scene["near"], scene["braking"], scene["braking m"], scene["indicating"],
				scene["side"], scene["indicating m"], ", ".join(PackedStringArray(saved))])
		return


func _process(_delta: float) -> void:
	if _done or _main == null:
		return
	if _main.sim == null:
		_finish(false, "the simulation stopped: " + _main.failure)
		return
	looked.emit()


## The moment wanted, or an empty dictionary: at least NEAR road users near, the nearest one braking and the nearest
## one indicating within IN_FRONT_M in front of the car.
func _scene() -> Dictionary:
	var view: TrafficView = _main._traffic
	if view == null or view.boxes.size() < NEAR:
		return {}
	var records: PackedFloat64Array = _main.sim.vehicles_near()
	var car: Vector3 = _main._car.global_position
	var forward: Vector3 = -_main._car.global_basis.z
	var scene := {"near": view.boxes.size(), "braking": 0, "indicating": 0}
	for i in range(0, records.size(), TrafficView.STRIDE):
		if records[i + TrafficView.PARKED] != 0.0:
			continue
		var at := Vector3(records[i + TrafficView.X], car.y, records[i + TrafficView.Z])
		var distance := at.distance_to(car)
		if (at - car).dot(forward) <= 0.0 or distance > IN_FRONT_M:
			continue
		var key := _key(records, i)
		if records[i + TrafficView.BRAKING] != 0.0 and not scene.has("braking m"):
			scene["braking"] = key
			scene["braking m"] = distance
		var side := _side(records[i + TrafficView.INDICATOR])
		if side != "" and not scene.has("indicating m"):
			scene["indicating"] = key
			scene["indicating m"] = distance
			scene["side"] = side
	return scene if scene.has("braking m") and scene.has("indicating m") else {}


static func _key(records: PackedFloat64Array, i: int) -> int:
	return (int(records[i + TrafficView.ID_HIGH]) << 32) | int(records[i + TrafficView.ID_LOW])


static func _side(indicator: float) -> String:
	return "left" if indicator < 0.0 else ("right" if indicator > 0.0 else "")


## A dark lamp counts only while this same driver still signals the original turn.
static func _indicating(records: PackedFloat64Array, key: int, side: String) -> bool:
	for i in range(0, records.size(), TrafficView.STRIDE):
		if _key(records, i) == key:
			return records[i + TrafficView.PARKED] == 0.0 and _side(records[i + TrafficView.INDICATOR]) == side
	return false


## The road user `key` from behind it, on the side it indicates: once with that indicator lit, once dark. The two
## files, or none when it leaves the list or stops indicating first.
func _indicator_close_ups(folder: String, key: int, side: String) -> Array[String]:
	var camera := Camera3D.new()
	camera.fov = 50.0
	camera.far = 3000.0
	camera.set_cull_mask_value(StreetsView.MAP_LAYER, false)
	add_child(camera)
	camera.current = true
	var saved: Array[String] = []
	for lit: bool in [true, false]:
		var frames := 0
		while true:
			await looked
			frames += 1
			var box: VehicleBox = _main._traffic.boxes.get(key) if _main._traffic != null else null
			if box == null or frames > 120 or not _indicating(_main.sim.vehicles_near(), key, side):
				camera.queue_free()
				_main._set_view(0)
				return []
			var back := box.global_basis.z
			var across := box.global_basis.x * (-1.0 if side == "left" else 1.0)
			camera.look_at_from_position(box.global_position + back * 8.0 + across * 3.0 + Vector3.UP * 2.5,
					box.global_position)
			if box.lit(side) == lit:
				var path := await _save(folder, "traffic-indicator-%s.png" % ("lit" if lit else "dark"))
				if path.is_empty():
					camera.queue_free()
					return []
				saved.append(path)
				break
	camera.queue_free()
	_main._set_view(0)
	return saved


## Saves the frame being drawn now (called from a look, after the main scene's update) as `file_name`.
func _save(folder: String, file_name: String) -> String:
	await RenderingServer.frame_post_draw
	var path := folder.path_join(file_name)
	var image := get_viewport().get_texture().get_image()
	if image == null or image.is_empty() or image.save_png(path) != OK:
		_finish(false, path + " could not be saved")
		return ""
	var saved := Image.new()
	if saved.load(path) != OK or saved.get_size() != get_window().size:
		_finish(false, path + " could not be reopened at the window size")
		return ""
	return path


func _finish(ok: bool, detail: String) -> void:
	if _done:
		return
	_done = true
	print(("TRAFFIC PICTURES OK " if ok else "TRAFFIC PICTURES FAIL ") + detail)
	get_tree().quit(0 if ok else 1)
