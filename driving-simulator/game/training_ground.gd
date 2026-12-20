# The training ground: a flat 300 m square with roads and lane lines, and the chosen exercise drawn on it (painted
# lines, the bay to park in, the kerb, the stop line, the finish line, cones and parked cars), built from generated
# flat-colour meshes (no textures). Drawing only: the simulation's ground is a plane at y = 0, and the exercise
# comes from the simulation, which judges it, set before the node enters the tree. Pins mark the faults' places
# while the fault list is open.
class_name TrainingGround
extends Node3D

const HALF := 150.0          # half the side of the training ground, metres
const ROAD_HALF_WIDTH := 3.5 # two lanes of 3.5 m
const RING := 125.0          # centre line of the ring road, distance from the middle
const LINE := 0.15           # width of painted lines
const DASH := 3.0            # dashed centre lines: 3 m painted, 6 m gap
const GAP := 6.0
const PAVING_MARGIN := 6.0   # asphalt around the exercise's geometry
const CONE_HEIGHT := 0.7     # as the simulation's cones
const PARKED_CAR_HEIGHT := 1.45

const OUTSIDE_COLOR := Color("#dde1e5")
const PAD_COLOR := Color("#f1f1ef")
const ROAD_COLOR := Color("#9aa1a9")
const LINE_COLOR := Color("#ffffff")
const ACCENT_COLOR := Color("#e8412c")
const TARGET_COLOR := Color("#f6b3a8")
const KERB_COLOR := Color("#5b6168")
const ZONE_COLOR := Color("#bfe3c4")
const CONE_COLOR := Color("#ff7a1a")
const PARKED_COLOR := Color("#4f6d8f")
const PARKED_GLASS := Color("#2e3640")

## The exercise as the simulation judges it: "lines", "markings", "parked_cars", "bay", "kerb", "stop_line",
## "stop_zone" and "finish" are arrays of Rect2 on the ground (x, z, width along x, depth along z); "cones" is a
## PackedVector3Array of (x, z, base radius).
var exercise := {}
var _marks: Array[MeshInstance3D] = []


func _ready() -> void:
	_add_rects("Outside", [Rect2(-1000, -1000, 2000, 2000)], -0.02, OUTSIDE_COLOR)
	_add_rects("Pad", [Rect2(-HALF, -HALF, 2 * HALF, 2 * HALF)], 0.0, PAD_COLOR)
	var roads: Array[Rect2] = []
	var lines: Array[Rect2] = []
	# Two straight roads crossing in the middle, and a ring road joining their ends.
	for along_x in [false, true]:
		roads.append(_strip(along_x, 0.0, -RING, RING, ROAD_HALF_WIDTH))
		_road_lines(lines, along_x, 0.0, -RING + ROAD_HALF_WIDTH, RING - ROAD_HALF_WIDTH)
	for side in [-RING, RING]:
		for along_x in [false, true]:
			roads.append(_strip(along_x, side, -RING - ROAD_HALF_WIDTH, RING + ROAD_HALF_WIDTH, ROAD_HALF_WIDTH))
			_road_lines(lines, along_x, side, -RING + ROAD_HALF_WIDTH, RING - ROAD_HALF_WIDTH)
	_add_rects("Roads", roads, 0.01, ROAD_COLOR)
	_add_rects("Lines", lines, 0.02, LINE_COLOR)
	_draw_exercise()


## Puts a pin at each place (x, z on the ground) in its colour; the pin `highlight` stands taller.
func show_marks(places: Array[Vector2], colors: Array[Color], highlight: int) -> void:
	for mark in _marks:
		mark.queue_free()
	_marks.clear()
	for i in places.size():
		var pin := CylinderMesh.new()
		pin.top_radius = 0.25
		pin.bottom_radius = 0.05
		pin.height = 3.0 if i == highlight else 1.6
		var instance := MeshInstance3D.new()
		instance.mesh = pin
		instance.material_override = flat_material(colors[i])
		instance.position = Vector3(places[i].x, pin.height / 2.0, places[i].y)
		add_child(instance)
		_marks.append(instance)


func _draw_exercise() -> void:
	var all: Array[Rect2] = []
	for kind in ["lines", "markings", "parked_cars", "bay", "kerb", "stop_line", "stop_zone", "finish"]:
		all.append_array(_rects(kind))
	for cone: Vector3 in exercise.get("cones", PackedVector3Array()):
		all.append(Rect2(cone.x - cone.z, cone.y - cone.z, 2 * cone.z, 2 * cone.z))
	if all.is_empty():
		return
	var area := all[0]
	for rect in all:
		area = area.merge(rect)
	_add_rects("Paving", [area.grow(PAVING_MARGIN)], 0.005, ROAD_COLOR)
	_add_rects("Markings", _rects("markings"), 0.02, LINE_COLOR)
	_add_rects("Exercise lines", _rects("lines"), 0.021, ACCENT_COLOR)
	_add_rects("Bay", _rects("bay"), 0.015, TARGET_COLOR)
	_add_rects("Kerb", _rects("kerb"), 0.02, KERB_COLOR)
	_add_rects("Stop zone", _rects("stop_zone"), 0.015, ZONE_COLOR)
	_add_rects("Stop line", _rects("stop_line"), 0.022, LINE_COLOR)
	for finish in _rects("finish"):
		_add_rects("Finish", [finish], 0.02, LINE_COLOR)
		_add_rects("Finish squares", _checks(finish), 0.022, Color("#20252b"))
	for car in _rects("parked_cars"):
		_add_box(Vector3(car.get_center().x, 0.6, car.get_center().y), Vector3(car.size.x, 0.9, car.size.y),
				PARKED_COLOR)
		_add_box(Vector3(car.get_center().x, 1.25, car.get_center().y),
				Vector3(car.size.x * 0.9, PARKED_CAR_HEIGHT - 1.05, car.size.y * 0.55), PARKED_GLASS)
	for cone: Vector3 in exercise.get("cones", PackedVector3Array()):
		var mesh := CylinderMesh.new()
		mesh.top_radius = 0.03
		mesh.bottom_radius = cone.z
		mesh.height = CONE_HEIGHT
		var instance := MeshInstance3D.new()
		instance.mesh = mesh
		instance.material_override = flat_material(CONE_COLOR)
		instance.position = Vector3(cone.x, CONE_HEIGHT / 2.0, cone.y)
		add_child(instance)


func _rects(kind: String) -> Array[Rect2]:
	var rects: Array[Rect2] = []
	rects.assign(exercise.get(kind, []))
	return rects


## Black squares, every other 0.5 m along the long side of a finish line.
func _checks(rect: Rect2) -> Array[Rect2]:
	var squares: Array[Rect2] = []
	var along_x := rect.size.x >= rect.size.y
	var length := rect.size.x if along_x else rect.size.y
	var step := 0.5
	var at := 0.0
	while at + step <= length:
		if along_x:
			squares.append(Rect2(rect.position.x + at, rect.position.y, step, rect.size.y))
		else:
			squares.append(Rect2(rect.position.x, rect.position.y + at, rect.size.x, step))
		at += 2.0 * step
	return squares


## A road's markings: solid edge lines and a dashed centre line, leaving the crossing in the middle clear.
func _road_lines(rects: Array[Rect2], along_x: bool, offset: float, from: float, to: float) -> void:
	for side: float in [-1.0, 1.0]:
		var edge := offset + side * (ROAD_HALF_WIDTH - 0.3)
		for span in _spans_outside_crossings(offset, from, to):
			rects.append(_strip(along_x, edge, span.x, span.y, LINE / 2))
	for span in _spans_outside_crossings(offset, from, to):
		var start: float = span.x
		while start + DASH <= span.y:
			rects.append(_strip(along_x, offset, start, start + DASH, LINE / 2))
			start += DASH + GAP


## Splits a road's length so its lines stop at the middle crossing (only the two middle roads cross there).
func _spans_outside_crossings(offset: float, from: float, to: float) -> Array[Vector2]:
	var spans: Array[Vector2] = []
	if offset != 0.0:
		spans.append(Vector2(from, to))
	else:
		var clear := ROAD_HALF_WIDTH + 1.0
		spans.append(Vector2(from, -clear))
		spans.append(Vector2(clear, to))
	return spans


## A rectangle along x (or along z) centred on `offset` across, from `from` to `to` along.
func _strip(along_x: bool, offset: float, from: float, to: float, half_width: float) -> Rect2:
	if along_x:
		return Rect2(from, offset - half_width, to - from, 2 * half_width)
	return Rect2(offset - half_width, from, 2 * half_width, to - from)


func _add_box(center: Vector3, size: Vector3, color: Color) -> void:
	var box := BoxMesh.new()
	box.size = size
	var instance := MeshInstance3D.new()
	instance.mesh = box
	instance.position = center
	instance.material_override = flat_material(color)
	add_child(instance)


## One mesh of flat rectangles (x, z in metres) at height `y`, in one colour.
func _add_rects(node_name: String, rects: Array, y: float, color: Color) -> void:
	if rects.is_empty():
		return
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	st.set_normal(Vector3.UP)
	for r: Rect2 in rects:
		var a := Vector3(r.position.x, y, r.position.y)
		var b := Vector3(r.end.x, y, r.position.y)
		var c := Vector3(r.end.x, y, r.end.y)
		var d := Vector3(r.position.x, y, r.end.y)
		# Clockwise seen from above: Godot's front faces.
		for v in [a, b, c, a, c, d]:
			st.add_vertex(v)
	var instance := MeshInstance3D.new()
	instance.name = node_name
	instance.mesh = st.commit()
	instance.material_override = flat_material(color)
	add_child(instance)


static func flat_material(color: Color) -> StandardMaterial3D:
	var material := StandardMaterial3D.new()
	material.albedo_color = color
	material.roughness = 0.9
	material.cull_mode = BaseMaterial3D.CULL_DISABLED
	return material
