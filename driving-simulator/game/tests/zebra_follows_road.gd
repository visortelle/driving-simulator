# Check the painted bars on four generated one-way streets and both two-way district crossings.
# With a window also save a close top view of each district crossing, without traffic or map labels.
#   run="$(mktemp -d "$PWD/local/checks/zebra.XXXXXX")"
#   ./run.sh --headless --log-file "$run/check.log" res://tests/zebra_follows_road.tscn --quit-after 600 -- --run-dir="$run"
extends Node

const LocalHome := preload("res://local_home.gd")
const WIDTHS := [2.5, 3.25, 3.75, 4.0]
const DISTRICT := [Vector2(0, -300), Vector2(75, -400)]
const SEED := 2269
const MM := 0.001
var _random := RandomNumberGenerator.new()
var _main: Node


func _ready() -> void:
	if not LocalHome.inside():
		_finish(LocalHome.outside())
		return
	var run := ""
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--run-dir="):
			run = arg.trim_prefix("--run-dir=").simplify_path()
	var checks := ProjectSettings.globalize_path("res://../local/checks").simplify_path()
	var folder := run.path_join("zebra")
	if run.get_base_dir() != checks or not DirAccess.dir_exists_absolute(run) or DirAccess.open(checks).is_link(run.get_file()) \
			or DirAccess.make_dir_absolute(folder) != OK:
		_finish("give --run-dir a fresh folder under local/checks")
		return
	_random.seed = SEED
	_main = load("res://main.tscn").instantiate()
	add_child(_main)
	if _main.sim == null:
		_finish(_main.failure)
		return
	var error := _one_way(folder)
	if error != "":
		_finish(error)
		return
	if not _main.start_exercise("district_route", "res://tests/district_route_quiet.toml"):
		_finish(_main.failure)
		return
	var areas: Array = _main.sim.polygons("crossing")
	if areas.size() != DISTRICT.size():
		_finish("expected both district crossings")
		return
	for i in areas.size():
		error = _check(_main._streets, areas[i], DISTRICT[i], [Vector2.UP, Vector2.RIGHT][i], [13.0, 6.5][i])
		if error != "":
			_finish(error)
			return
	if DisplayServer.get_name() != "headless":
		_main._shots_folder = folder
		_main._set_view(2)
		_main._cameras[2].size = 18.0
		_main._cameras[2].set_cull_mask_value(StreetsView.MAP_LAYER, false)
		for i in DISTRICT.size():
			_main._top_focus = Vector3(DISTRICT[i].x, 0, DISTRICT[i].y)
			if not await _main._save_picture(["main-road.png", "cross-street.png"][i]):
				_finish("could not save the crossing")
				return
		error = _main._save_manifest()
	_finish(error)


## Use the generator built by run.sh. Each street has a single lane, alternately northbound and southbound.
func _one_way(folder: String) -> String:
	var source := folder.path_join("streets.toml")
	var pack := folder.path_join("streets.network")
	var file := FileAccess.open(source, FileAccess.WRITE)
	if file == null:
		return "could not write the streets"
	file.store_line('name = "zebras"')
	for i in WIDTHS.size():
		var x := 20 * i
		var z := 30 if i % 2 == 0 else -30
		file.store_line('[[street]]\nname = "Street %d"\nkind = "side"\nlanes = 1\none_way = true\nspeed_kmh = 30' % i)
		file.store_line("from = [%d, %d]\nto = [%d, %d]\nlane_width_m = %s" % [x, z, x, -z, WIDTHS[i]])
		file.store_line("[[crossing]]\nat = [%d, 0]" % x)
	file.close()
	var generator := ProjectSettings.globalize_path("res://../target/debug/district-gen")
	if OS.execute(generator, [source, pack], [], true) != 0:
		return "could not generate the one-way network"
	var sim: Node = _main.sim
	var error: String = sim.start_world(_main.vehicle_file, ProjectSettings.globalize_path(_main.EXERCISE_FILE % "free"),
			ProjectSettings.globalize_path(_main.RULES_FILE), pack, _main.profile_file, SEED)
	if error != "":
		return error
	var areas: Array = sim.polygons("crossing")
	if areas.size() != WIDTHS.size() or sim.lane_count() != WIDTHS.size():
		return "expected one crossing and one lane per width"
	var view := StreetsView.new()
	view.build(sim)
	add_child(view)
	for i in WIDTHS.size():
		var lane: PackedVector2Array = sim.lane_centre(i)
		if sim.lane_width(i) != WIDTHS[i]:
			return "expected a %s m lane" % WIDTHS[i]
		error = _check(view, areas[i], (lane[0] + lane[-1]) / 2.0, lane[0].direction_to(lane[-1]), WIDTHS[i])
		if error != "":
			return error
	view.queue_free()
	return ""


## The road gives the axes independently of the corners. Check the original paint in the Lines mesh too.
func _check(view: StreetsView, area: PackedVector2Array, centre: Vector2, road: Vector2, width: float) -> String:
	for corner in area:
		var delta := corner - centre
		if absf(absf(delta.dot(road)) - 2.0) > MM or absf(absf(delta.cross(road)) - width / 2.0) > MM:
			return "unexpected crossing at %s: %s" % [centre, area]
	var lines := view.get_node_or_null("Lines") as MeshInstance3D
	if lines == null:
		return "no paint"
	var vertices: PackedVector3Array = lines.mesh.surface_get_arrays(0)[Mesh.ARRAY_VERTEX]
	for step in 9:
		var angle := 0.0 if step == 0 else _random.randf_range(-PI, PI)
		for reverse in [false, true]:
			var along := road.rotated(angle) * (-1.0 if reverse else 1.0)
			var corners := PackedVector2Array()
			for i in 4:
				var p := area[(i + 2) % 4 if reverse else i]
				corners.append(centre + (p - centre).rotated(angle))
			var bars: Array[PackedVector2Array] = []
			view._zebra(bars, corners)
			var which := "%s m at %s, rotation %s, reversed %s" % [width, centre, angle, reverse]
			if bars.is_empty():
				return which + ": no stripes"
			for bar in bars:
				if bar.size() != 4 or absf(bar[0].distance_to(bar[1]) - 0.5) > MM:
					return which + ": expected a half-metre stripe"
				if (bar[3] - bar[0]).distance_to(4.0 * along) > MM or (bar[2] - bar[1]).distance_to(4.0 * along) > MM:
					return which + ": bar across traffic %s" % [bar]
				for point in bar:
					var offset := point - centre
					if absf(offset.dot(along)) > 2.0 + MM or absf(offset.cross(along)) > width / 2.0 + MM:
						return which + ": bar outside crossing at %s" % point
					if step == 0 and not reverse and not vertices.has(Vector3(point.x, 0.02, point.y)):
						return which + ": missing paint at %s" % point
	print("checked ", width, " m at ", centre, " along ", road, " and in reverse")
	return ""


func _finish(error: String) -> void:
	print("ZEBRA FOLLOWS ROAD ", "OK" if error == "" else "FAIL " + error, " seed ", SEED)
	get_tree().quit(0 if error == "" else 1)
