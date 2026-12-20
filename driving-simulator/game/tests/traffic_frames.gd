# T-2100, with a window only (the frame time is the renderer's): the frame time with at least 50 road users near, in
# the district's free drive with the player standing in the main road 310 m north and four times the shipped arrivals
# on the main road (game/tests/traffic_frames.toml and its traffic data, traffic_frames_data.toml: with the shipped
# data fewer than 50 come near; with these, 50 are near after 131 s, which crates/sim-core/tests/exercise.rs checks
# without a screen). Vsync off and no frame cap. Waits until 50 road users are near
# (at most 10 minutes: a standing player may never see 50, and then nothing is measured), then 2 s to settle and 10 s in
# each view: behind, driver, top. A frame counts only while 50 or more are near; a view with fewer than 80 % of its
# frames counted is "not measured at 50". For each frame it also counts the road users inside the view's frustum
# (Camera3D.is_position_in_frustum): inside the frustum, which is not the same as seen (a building may hide them).
# Writes traffic/traffic-frames.json in the run folder and prints a line per view: the machine, date, command,
# renderer and adapter, the window size, the road users near and inside the frustum (least, mean, most) and the frame
# time (mean, 50th, 95th and 99th percentile, worst). Refuses to run without a screen. Prints "TRAFFIC FRAMES OK ..."
# and exits 0, or "TRAFFIC FRAMES not measured at 50 ..." or "TRAFFIC FRAMES FAIL ..." and exits 1. Run from the
# driving-simulator folder, with a window:
#   run="$(mktemp -d "$PWD/local/checks/traffic_frames.XXXXXX")"
#   ./run.sh --resolution 1280x720 --log-file "$run/check.log" res://tests/traffic_frames.tscn -- --run-dir="$run"
extends Node

## Emitted every frame once the main scene has drawn it.
signal looked

const LocalHome := preload("res://local_home.gd")
const TrafficOutput := preload("res://tests/traffic_output.gd")
## The district's free drive from the main road 310 m north with the harness's own traffic data, where 50 road users
## come near.
const DRIVE := "res://tests/traffic_frames.toml"
const BRAKE := {"throttle": 0.0, "brake": 1.0, "steer": 0.0, "handbrake": false}
const NEAR := 50
const WAIT_MS := 600000
const SETTLE_S := 2.0
const VIEW_S := 10.0
const COUNTED_SHARE := 0.8
var _main: Node
var _done := false
var _last_usec := 0
## The last frame's time in milliseconds, the road users near and those inside the frustum of the camera drawing.
var _frame_ms := 0.0
var _near := 0
var _inside := 0


func _ready() -> void:
	if not LocalHome.inside():
		_finish(false, LocalHome.outside())
		return
	if DisplayServer.get_name() == "headless":
		print("TRAFFIC FRAMES REFUSED: measuring frame time needs a window and a fresh --run-dir under local/checks")
		get_tree().quit(1)
		return
	var folder := TrafficOutput.create_folder(OS.get_cmdline_user_args())
	if folder.is_empty():
		_finish(false, "give --run-dir a fresh folder under local/checks")
		return
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
	Engine.max_fps = 0
	# After the main scene, so each frame's look sees what that frame draws.
	process_priority = 100
	_main = load("res://main.tscn").instantiate()
	_main.replay_file = folder.path_join("test.replay")
	add_child(_main)
	if _main.sim == null or not _main.start_exercise("district", DRIVE):
		_finish(false, "the district did not start: " + _main.failure)
		return
	_main.autopilot = BRAKE
	var since := Time.get_ticks_msec()
	var most := 0
	var said := since
	while _near < NEAR:
		await looked
		most = maxi(most, _near)
		var waited := Time.get_ticks_msec() - since
		if waited > WAIT_MS:
			_done = true
			print("TRAFFIC FRAMES not measured at %d: at most %d road users near in 10 minutes of the district's free drive with the player standing 310 m north; choose another place, seed or rate (game/tests/traffic_frames_data.toml)" % [
					NEAR, most])
			get_tree().quit(1)
			return
		if Time.get_ticks_msec() - said > 30000:
			said = Time.get_ticks_msec()
			print("TRAFFIC FRAMES waiting for %d road users near: %d now, at most %d in %d s" % [NEAR, _near, most,
					roundi(waited / 1000.0)])
	var settle := Time.get_ticks_msec()
	while Time.get_ticks_msec() - settle < SETTLE_S * 1000.0:
		await looked
	var size := DisplayServer.window_get_size()
	var about := {
		"machine": "%s, %s, %s %s" % [OS.get_model_name(), OS.get_processor_name(), OS.get_name(), OS.get_version()],
		"date": Time.get_datetime_string_from_system(true) + "Z",
		"command": './run.sh --resolution %dx%d --log-file "$run/check.log" res://tests/traffic_frames.tscn -- --run-dir="$run"' % [size.x, size.y],
		"renderer": "%s, %s %s, API %s" % [ProjectSettings.get_setting("rendering/renderer/rendering_method"),
				RenderingServer.get_video_adapter_vendor(), RenderingServer.get_video_adapter_name(),
				RenderingServer.get_video_adapter_api_version()],
		"window": [size.x, size.y],
		"views": [],
	}
	var not_measured: Array[String] = []
	for view in _main.VIEW_NAMES.size():
		_main._set_view(view)
		# The first frame drawn with this camera is the first measured.
		await looked
		var times: Array[float] = []
		var near: Array[int] = []
		var inside: Array[int] = []
		var frames := 0
		var start := Time.get_ticks_msec()
		while Time.get_ticks_msec() - start < VIEW_S * 1000.0:
			await looked
			frames += 1
			if _near >= NEAR:
				times.append(_frame_ms)
				near.append(_near)
				inside.append(_inside)
		var result := {"view": _main.VIEW_NAMES[view], "frames": frames, "counted": times.size(),
				"measured": times.size() >= COUNTED_SHARE * frames}
		var numbers := "no frame counted"
		if not times.is_empty():
			times.sort()
			result["near"] = _spread(near)
			result["inside the frustum"] = _spread(inside)
			var total := 0.0
			for ms in times:
				total += ms
			result["frame ms"] = {"mean": total / times.size(), "p50": _percentile(times, 0.5),
					"p95": _percentile(times, 0.95), "p99": _percentile(times, 0.99), "worst": times[-1]}
			var ms: Dictionary = result["frame ms"]
			numbers = ("frame time mean %.2f ms, 50th %.2f, 95th %.2f, 99th %.2f, worst %.2f; road users near %d, %.1f, %d "
					+ "(least, mean, most), inside the view's frustum %d, %.1f, %d") % [ms["mean"], ms["p50"], ms["p95"],
					ms["p99"], ms["worst"], result["near"]["least"], result["near"]["mean"], result["near"]["most"],
					result["inside the frustum"]["least"], result["inside the frustum"]["mean"],
					result["inside the frustum"]["most"]]
		about["views"].append(result)
		if not result["measured"]:
			not_measured.append(result["view"])
		print("TRAFFIC FRAMES %s view, %s (%d of %d frames counted at %d or more near): %s; %s; %s; %s; window %dx%d; %s" % [
				result["view"], "measured" if result["measured"] else "not measured at %d" % NEAR, times.size(), frames,
				NEAR, numbers, about["machine"], about["date"], about["renderer"], size.x, size.y, about["command"]])
	_main._set_view(0)
	var path := folder.path_join("traffic-frames.json")
	var file := FileAccess.open(path, FileAccess.WRITE)
	if file == null:
		_finish(false, "cannot write %s" % path)
		return
	var contents := JSON.stringify(about, "  ") + "\n"
	file.store_string(contents)
	file.close()
	if FileAccess.get_file_as_string(path) != contents:
		_finish(false, "could not read back %s as written" % path)
		return
	var written := "%s written; machine %s; %s; window %dx%d" % [path, about["machine"], about["renderer"], size.x,
			size.y]
	if not not_measured.is_empty():
		_done = true
		print("TRAFFIC FRAMES not measured at %d in the %s view: fewer than %d road users near in over a fifth of its frames; %s" % [
				NEAR, ", ".join(PackedStringArray(not_measured)), NEAR, written])
		get_tree().quit(1)
		return
	_finish(true, written)


func _process(_delta: float) -> void:
	if _done or _main == null:
		return
	if _main.sim == null:
		_finish(false, "the simulation stopped: " + _main.failure)
		return
	var now := Time.get_ticks_usec()
	_frame_ms = (now - _last_usec) / 1000.0 if _last_usec > 0 else 0.0
	_last_usec = now
	var view: TrafficView = _main._traffic
	_near = view.boxes.size() if view != null else 0
	_inside = 0
	var camera := get_viewport().get_camera_3d()
	if view != null and camera != null:
		for key: int in view.boxes:
			if camera.is_position_in_frustum(view.boxes[key].global_position):
				_inside += 1
	looked.emit()


## The least, mean and most of `counts`.
static func _spread(counts: Array[int]) -> Dictionary:
	var total := 0
	for count in counts:
		total += count
	return {"least": counts.min(), "mean": float(total) / counts.size(), "most": counts.max()}


## The percentile `share` (0 to 1) of the sorted `times`, by nearest rank.
static func _percentile(times: Array[float], share: float) -> float:
	return times[clampi(ceili(share * times.size()) - 1, 0, times.size() - 1)]


func _finish(ok: bool, detail: String) -> void:
	if _done:
		return
	_done = true
	print(("TRAFFIC FRAMES OK " if ok else "TRAFFIC FRAMES FAIL ") + detail)
	get_tree().quit(0 if ok else 1)
