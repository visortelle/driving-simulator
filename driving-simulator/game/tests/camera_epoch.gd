# T-2264: the very first picture of each change, through the real bridge. Seek while paused so even a short
# rewind has a known destination. A reset is answered there too, but the car resets only after Resume.
#   run="$(mktemp -d "$PWD/local/checks/camera_epoch.XXXXXX")"
#   ./run.sh --headless --log-file "$run/check.log" res://tests/camera_epoch.tscn --quit-after 6000 -- --run-dir="$run"
extends Node

const LocalHome := preload("res://local_home.gd")
const THREE := "res://../crates/sim-core/tests/vehicles/three-axle.toml"
const BRAKE := {"throttle": 0.0, "brake": 1.0, "steer": 0.0, "handbrake": false}
const LEFT := {"throttle": 0.6, "brake": 0.0, "steer": 0.1, "handbrake": false, "look": 1}
const RIGHT := {"throttle": 0.6, "brake": 0.0, "steer": 0.1, "handbrake": false, "look": 4}
var _main: Node
var _sim: Node
var _behind: Camera3D
var _driver: Camera3D
var _wrong := PackedStringArray()


func _ready() -> void:
	if not LocalHome.inside():
		_fail(LocalHome.outside())
		return
	var run := ""
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--run-dir="):
			run = arg.trim_prefix("--run-dir=").simplify_path()
	var checks := ProjectSettings.globalize_path("res://../local/checks").simplify_path()
	if run.get_base_dir() != checks or not DirAccess.dir_exists_absolute(run) or DirAccess.open(checks).is_link(run.get_file()) \
			or DirAccess.make_dir_absolute(run.path_join("files")) != OK:
		_fail("give --run-dir a fresh folder under local/checks")
		return
	Engine.max_fps = 120
	_main = load("res://main.tscn").instantiate()
	add_child(_main)
	if _main.sim == null or not _main.start_exercise("district", "res://tests/traffic_frames.toml"):
		_fail(_main.failure)
		return
	_sim = _main.sim
	# Find the views by the player's control, independently of how the cameras are mounted.
	_behind = get_viewport().get_camera_3d()
	var change := InputEventAction.new()
	change.action = "change_view"
	change.pressed = true
	_main._unhandled_input(change)
	_driver = get_viewport().get_camera_3d()
	_main.autopilot = BRAKE
	if not await _until("district", func(): return _sim.tick() > 0):
		return
	_picture("district start", 0)
	if not await _until("moving traffic", _moving):
		return
	var start: Vector3 = _sim.car_position()
	if not await _main.start_engine():
		_fail("engine did not start")
		return
	_sim.press("drive")
	if not await _until("drive", func(): return _sim.selector() == "D"):
		return
	_main.autopilot = LEFT
	if not await _until("left shoulder", func(): return start.distance_to(_sim.car_position()) > 1.5):
		return
	var early: int = _sim.tick()
	_main.autopilot = RIGHT
	if not await _until("right mirror", func(): return start.distance_to(_sim.car_position()) > 3.0):
		return
	var late: int = _sim.tick()
	var near: Vector3 = _sim.car_position()
	_main.autopilot = {"throttle": 0.6, "brake": 0.0, "steer": 0.1, "handbrake": false}
	if not await _until("long jump", func(): return near.distance_to(_sim.car_position()) > 6.0):
		return
	_sim.pause()
	var path := run.path_join("files/district.replay")
	if _sim.save_replay(path) != "":
		_fail("saving the drive")
		return
	_sim.play_from(late, _sim.epoch())
	if not await _change("long jump", late, 4):
		return
	_sim.play_from(early, _sim.epoch())
	if not await _change("short rewind", early, 1):
		return
	var distance := near.distance_to(_sim.car_position())
	if distance <= 0.1 or distance >= 5.0:
		_fail("short rewind was %.3f m" % distance)
		return
	if _sim.play_replay(path) != "":
		_fail("loading the drive")
		return
	if not await _change("replay load", 0, 0):
		return
	# A save reads queued updates while it waits. The paused server sends no further tick to wake the drawing.
	_sim.play_from(early, _sim.epoch())
	if _sim.save_replay(path) != "" or _sim.tick() != early:
		_fail("seek during save")
		return
	await get_tree().process_frame
	_picture("seek during save", 1)
	# Take over a different recorded pose before the game draws the seek.
	_sim.play_from(late, _sim.epoch())
	if _sim.save_replay(path) != "" or _sim.tick() != late:
		_fail("seek before take-over")
		return
	_sim.take_over()
	if not await _change("take-over", late, 4):
		return
	if _sim.replay_end() >= 0:
		_fail("take-over left a replay playing")
		return
	var attempt: int = _sim.attempt_started_at()
	_sim.reset()
	if not await _change("restart acknowledged", late, 4):
		return
	var epoch: int = _sim.epoch()
	if _sim.attempt_started_at() != attempt or near.distance_to(start) >= 5.0:
		_fail("expected a pending reset under 5 m")
		return
	_main.autopilot = BRAKE
	_sim.send_input(0.0, 1.0, 0.0, false, false, 0, false)
	_sim.resume()
	if not await _until("reset tick", func(): return _sim.attempt_started_at() != attempt):
		return
	if _sim.epoch() != epoch or _sim.attempt_started_at() != late + 1:
		_fail("the reset did not land on the next tick of the acknowledged epoch")
		return
	_picture("restart applied", 0, true)
	if not await _free_drive("exercise change"):
		return
	_main.autopilot = LEFT
	if not await _until("turn before vehicle change", func(): return _sim.look() == 1):
		return
	_main.autopilot = BRAKE
	_main.vehicle_file = ProjectSettings.globalize_path(THREE)
	if not await _free_drive("vehicle change"):
		return
	if not _wrong.is_empty():
		_fail("; ".join(_wrong))
		return
	print("CAMERA EPOCH OK first car, traffic, head, driver and chase transforms")
	get_tree().quit(0)


func _free_drive(label: String) -> bool:
	if not _main.start_exercise("free"):
		_fail(_main.failure)
		return false
	if not await _until(label, func(): return _sim.tick() > 0):
		return false
	_picture(label, 0)
	return true


func _change(label: String, tick: int, look: int) -> bool:
	var epoch: int = _sim.epoch()
	if not await _until(label, func(): return _sim.epoch() != epoch):
		return false
	if _sim.tick() != tick or _sim.epoch() != epoch + 1:
		_fail("%s expected tick %d in epoch %d" % [label, tick, epoch + 1])
		return false
	_picture(label, look, tick > 0)
	return true


## process_frame comes before main's next poll. Inspect the first frame it drew with the answer.
func _until(label: String, ready: Callable) -> bool:
	for frame in 2400:
		await get_tree().process_frame
		if _main.sim == null:
			break
		if ready.call():
			return true
	_fail("waiting for %s: %s" % [label, _main._message.text])
	return false


func _moving() -> bool:
	var records: PackedFloat64Array = _sim.vehicles_near()
	for i in range(0, records.size(), TrafficView.STRIDE):
		if records[i + TrafficView.SPEED] > 2.0:
			return true
	return false


## The expected first transforms use the state and the view's dimensions, never main's interpolation targets.
func _picture(label: String, look: int, moving := false) -> void:
	var car := Transform3D(Basis(_sim.car_rotation()), _sim.car_position())
	var angles: Vector3 = {0: Vector3.ZERO, 1: Vector3(-5, 150, 0), 4: Vector3(-8, -62, 0)}[look]
	var head := Transform3D(Basis.from_euler(angles * PI / 180.0), _sim.driver_eye())
	var back := Vector3(car.basis.z.x, 0.0, car.basis.z.z).normalized()
	var chase := Transform3D(Basis.IDENTITY, car.origin + back * 7.0 + Vector3.UP * 2.6)
	chase = chase.looking_at(car.origin + Vector3.UP * 0.8)
	if not _main._car.visible or _sim.look() != look:
		_wrong.append(label + " hidden car or wrong recorded look")
	_expect(label + " car", _main._car.global_transform, car)
	_expect(label + " driver", _driver.global_transform, car * head)
	_expect(label + " chase", _behind.global_transform, chase)
	var records: PackedFloat64Array = _sim.vehicles_near()
	var traffic: TrafficView = _main._traffic
	var count := 0 if traffic == null else traffic.boxes.size()
	if count * TrafficView.STRIDE != records.size() or (moving and not _moving()):
		_wrong.append(label + " missing traffic")
	for i in range(0, records.size(), TrafficView.STRIDE):
		var key := (int(records[i + TrafficView.ID_HIGH]) << 32) | int(records[i + TrafficView.ID_LOW])
		var at := Vector3(records[i + TrafficView.X], records[i + TrafficView.HEIGHT] / 2.0, records[i + TrafficView.Z])
		var heading := Vector3(records[i + TrafficView.HEADING_X], 0.0, records[i + TrafficView.HEADING_Z])
		var box: VehicleBox = traffic.boxes.get(key)
		if box == null or box.global_position.distance_to(at) > 0.0001 or (-box.global_basis.z).distance_to(heading) > 0.0001:
			_wrong.append("%s traffic %d expected %s facing %s" % [label, key, at, heading])
	print("CAMERA EPOCH %s tick %d epoch %d car %s look %d traffic %d" % [
			label, _sim.tick(), _sim.epoch(), car.origin, look, count])


func _expect(label: String, actual: Transform3D, expected: Transform3D) -> void:
	if actual.origin.distance_to(expected.origin) > 0.0001 or not actual.basis.is_equal_approx(expected.basis):
		_wrong.append("%s expected %s got %s" % [label, expected, actual])


func _fail(reason: String) -> void:
	print("CAMERA EPOCH FAIL ", reason)
	get_tree().quit(1)
