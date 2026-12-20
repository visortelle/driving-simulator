# Review of slice 3, round 1, F9 and F10, and round 2, F7, without a screen, through the real drawing code
# (game/streets.gd):
# - a broken centre line is painted once, in dashes with gaps: a 60 m two-way street drawn from a stand-in for the
#   bridge, its painted centre line sampled every half metre;
# - a centre line that may be crossed from one side only shows each direction its own marking, side by side, however
#   the two lanes are numbered: broken toward the northbound lane, solid toward the southbound one;
# - no kerb stands across the entrances of parking bays, and one runs behind them: in the district (through the
#   real bridge and server), the kerb mesh sampled along South street's north edge where its bays are, and along
#   the bays' back edge.
# Prints "STREET DRAWING OK ..." and exits 0, or "STREET DRAWING FAIL ..." and exits 1. Run from the
# driving-simulator folder:
#   ./run.sh --headless --log-file "$PWD/local/logs/street_drawing.log" res://tests/street_drawing.tscn --quit-after 600
extends Node

const LocalHome := preload("res://local_home.gd")
## South street's bays (north side, x from -130 to -40) and their depth.
const BAY_FROM := -130.0
const BAY_TO := -40.0
const KERB_Z := -203.25
const BAY_DEPTH := 2.4


## The bridge's drawing questions for one straight two-way street, 60 m long along z, one lane each way, and
## nothing else: the centre line is `northbound` as the northbound lane has it and `southbound` as the other has it;
## with `swapped`, lane 0 is the southbound lane.
class Street:
	extends Node

	var northbound := "broken"
	var southbound := "broken"
	var swapped := false
	## Centre lines as a point every metre instead of their two ends.
	var fine := false

	func _north(lane: int) -> bool:
		return (lane == 0) != swapped

	func lane_count() -> int:
		return 2

	func lane_centre(lane: int) -> PackedVector2Array:
		var points := PackedVector2Array()
		var steps := 60 if fine else 1
		for k in steps + 1:
			var z := -60.0 * k / steps
			points.append(Vector2(1.625, z) if _north(lane) else Vector2(-1.625, -60.0 - z))
		return points

	func lane_width(_lane: int) -> float:
		return 3.25

	func lane_beyond(_lane: int, side: String) -> String:
		return "opposite" if side == "left" else "kerb"

	func lane_line(lane: int, side: String) -> String:
		if side != "left":
			return "none"
		return northbound if _north(lane) else southbound

	func lane_neighbour(lane: int, side: String) -> int:
		return (1 - lane) if side == "left" else -1

	func polygons(_kind: String) -> Array[PackedVector2Array]:
		return []

	func stop_line_count() -> int:
		return 0

	func head_count() -> int:
		return 0

	func sign_count() -> int:
		return 0

	func street_count() -> int:
		return 0

	func route_points() -> PackedVector2Array:
		return PackedVector2Array()

	func light(_group: int) -> String:
		return ""


var _main: Node
var _frames := 0
var _report := ""
var _done := false


func _ready() -> void:
	if not LocalHome.inside():
		_finish(false, LocalHome.outside())
		return
	# The centre line: painted samples along x = 0, half a metre apart, away from its ends.
	var stub := Street.new()
	add_child(stub)
	var view := StreetsView.new()
	view.build(stub)
	add_child(view)
	var painted := 0
	var samples := 0
	var z := -1.25
	while z > -58.8:
		samples += 1
		if _covered(view, "Lines", Vector2(0.0, z)):
			painted += 1
		z -= 0.5
	# Dashes and gaps of 3 m paint about half.
	var dashed := painted >= samples * 0.35 and painted <= samples * 0.65
	_report = "centre line painted at %d of %d samples" % [painted, samples]
	# The same street with its centre lines given as a point every metre (review of slice 3, round 4, F6).
	var fine := Street.new()
	fine.fine = true
	add_child(fine)
	var fine_view := StreetsView.new()
	fine_view.build(fine)
	add_child(fine_view)
	var fine_painted := 0
	z = -1.25
	while z > -58.8:
		fine_painted += 1 if _covered(fine_view, "Lines", Vector2(0.0, z)) else 0
		z -= 0.5
	dashed = dashed and fine_painted >= samples * 0.35 and fine_painted <= samples * 0.65
	_report += ", with a point every metre at %d" % fine_painted
	# Broken toward the northbound lane, solid toward the southbound one, whichever lane is lane 0: sampled 0.1 m
	# either side of the centre.
	var sides := []
	for swapped in [false, true]:
		var one_way := Street.new()
		one_way.northbound = "broken"
		one_way.southbound = "solid"
		one_way.swapped = swapped
		add_child(one_way)
		var drawn := StreetsView.new()
		drawn.build(one_way)
		add_child(drawn)
		var east := 0
		var west := 0
		z = -1.25
		while z > -58.8:
			east += 1 if _covered(drawn, "Lines", Vector2(0.1, z)) else 0
			west += 1 if _covered(drawn, "Lines", Vector2(-0.1, z)) else 0
			z -= 0.5
		sides.append([east, west])
	var marked := true
	for pair: Array in sides:
		marked = marked and pair[0] >= samples * 0.35 and pair[0] <= samples * 0.65 and pair[1] == samples
	_report += "; one-sided line painted east and west of the centre %s of %d samples (lanes numbered both ways)" % [
			sides, samples]
	# The district's kerbs, through the real bridge.
	_main = load("res://main.tscn").instantiate()
	add_child(_main)
	if _main.sim == null or not _main.start_exercise("district"):
		_finish(false, "the district did not start: " + _main.failure)
		return
	var streets: StreetsView = _main._streets
	var across := 0
	var behind := 0
	var tested := 0
	# Off the bays' 6 m boundaries, where two strips meet edge to edge.
	var x := BAY_FROM + 1.25
	while x < BAY_TO - 1.0:
		tested += 1
		if _covered(streets, "Kerbs", Vector2(x, KERB_Z - 0.09)):
			across += 1
		if _covered(streets, "Kerbs", Vector2(x, KERB_Z - BAY_DEPTH - 0.09)):
			behind += 1
		x += 0.5
	_report += "; at the bays a kerb across their entrances at %d of %d samples, behind them at %d" % [across,
			tested, behind]
	_finish(dashed and marked and across == 0 and behind == tested, _report)


## Whether the point (x, z) on the ground lies under a triangle of the mesh called `node_name` in `view` (its tops:
## the walls of a raised strip, seen from above, are lines, which Godot's test would count anywhere along them).
func _covered(view: Node3D, node_name: String, p: Vector2) -> bool:
	var instance := view.get_node_or_null(node_name) as MeshInstance3D
	if instance == null:
		return false
	var vertices: PackedVector3Array = instance.mesh.surface_get_arrays(0)[Mesh.ARRAY_VERTEX]
	for i in range(0, vertices.size(), 3):
		var a := Vector2(vertices[i].x, vertices[i].z)
		var b := Vector2(vertices[i + 1].x, vertices[i + 1].z)
		var c := Vector2(vertices[i + 2].x, vertices[i + 2].z)
		if absf((b - a).cross(c - a)) < 1e-6:
			continue
		if Geometry2D.point_is_inside_triangle(p, a, b, c):
			return true
	return false


func _finish(ok: bool, detail: String) -> void:
	if _done:
		return
	_done = true
	print(("STREET DRAWING OK " if ok else "STREET DRAWING FAIL ") + detail)
	get_tree().quit(0 if ok else 1)
