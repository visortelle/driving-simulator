# The driven vehicle's model, built from the description the simulation sends (T-2209): its parts, its wheels with
# their tyres, and its lamps (head lamps, brake lamps, reversing lamps, indicators). Every place and size comes from
# the vehicle's file through the simulation; this script gives only the look: each role's colour, the lamps' glow and
# how a tyre is drawn. Its origin is the vehicle's centre of mass (+x right, +y up, -z forward); the wheels steer and
# turn with the simulation's wheel states, and the lamps light as the simulation says.
class_name CarModel
extends Node3D

const BODY_COLOR := Color("#e8412c")
const GLASS_COLOR := Color("#2e3640")
const CARGO_COLOR := Color("#e6e8eb")
const BED_COLOR := Color("#6b7178")
const FRAME_COLOR := Color("#33383e")
const TRIM_COLOR := Color("#1f2327")
const TYRE_COLOR := Color("#33383e")
const HUB_COLOR := Color("#d9dde2")
const HEAD_COLOR := Color("#fff6d8")
const BRAKE_COLOR := Color("#ff1a1a")
const REVERSING_COLOR := Color("#ffffff")
const INDICATOR_COLOR := Color("#ffa000")
## Render layer of the glass, which the driver's camera does not draw (it sits inside the cabin).
const CABIN_LAYER := 2
## Each part's colour by its role, and each lamp's by its kind.
const ROLE_COLORS := {"body": BODY_COLOR, "glass": GLASS_COLOR, "cargo": CARGO_COLOR, "bed": BED_COLOR,
		"frame": FRAME_COLOR, "trim": TRIM_COLOR}
const LAMP_COLORS := {"head": HEAD_COLOR, "brake": BRAKE_COLOR, "reversing": REVERSING_COLOR,
		"left": INDICATOR_COLOR, "right": INDICATOR_COLOR}

var _steer_pivots: Array[Node3D] = []
var _spinners: Array[Node3D] = []
## Lamp materials by kind: "head", "brake", "reversing", "left", "right".
var _lamps := {}


## Builds the model from the vehicle's description as the bridge gives it (`vehicle_parts`, `vehicle_axles`,
## `vehicle_lamps`), every place in the vehicle's frame: each part a box `{role, center, half}` whose top face is
## narrowed by `inset_front`, `inset_rear` and `inset_sides`; each axle `{center, track, radius, width, tyres}` two
## wheels, left then right, each with a tyre at every place in `tyres`, sideways from the wheel's middle; each lamp a box
## `{kind, center, half}`. The wheels stand at their axles' places until the first `set_wheel` calls move them.
func build(parts: Array, axles: Array, lamps: Array) -> void:
	for part: Dictionary in parts:
		var material := TrainingGround.flat_material(ROLE_COLORS[part["role"]])
		var insets := Vector3(part["inset_front"], part["inset_rear"], part["inset_sides"])
		var instance: MeshInstance3D
		if insets == Vector3.ZERO:
			instance = _add_box(part["center"], 2.0 * part["half"], material)
		else:
			instance = _add_inset_box(part["center"], part["half"], insets, material)
		if part["role"] == "glass":
			instance.layers = 1 << (CABIN_LAYER - 1)
	for axle: Dictionary in axles:
		for side: float in [-1.0, 1.0]:
			var place: Vector3 = axle["center"] + Vector3(side * axle["track"] / 2.0, 0.0, 0.0)
			_add_wheel(place, axle["radius"], axle["width"], axle["tyres"])
	for lamp: Dictionary in lamps:
		_add_lamp(lamp["kind"], lamp["center"], 2.0 * lamp["half"], LAMP_COLORS[lamp["kind"]])


## How many wheels the model has: `set_wheel` takes an index below it.
func wheel_count() -> int:
	return _spinners.size()


## Applies one wheel state: centre in the car's frame, steering angle (positive right), spin (positive rolling
## forward).
func set_wheel(index: int, center: Vector3, steer: float, spin: float) -> void:
	var pivot := _steer_pivots[index]
	pivot.position = center
	# A positive rotation about +y turns left, so a right turn is a negative angle.
	pivot.rotation = Vector3(0.0, -steer, 0.0)
	# Rolling forward turns the wheel's top toward -z: a negative rotation about +x.
	_spinners[index].rotation = Vector3(-spin, 0.0, 0.0)


## Lights the lamps: headlights "off", "dipped" or "main"; brake and reversing lights; each side's indicators.
func set_lamps(headlights: String, brake: bool, reversing: bool, left: bool, right: bool) -> void:
	var head_energy := {"off": 0.0, "dipped": 1.5, "main": 4.0}
	_light("head", head_energy.get(headlights, 0.0))
	_light("brake", 2.5 if brake else 0.0)
	_light("reversing", 2.0 if reversing else 0.0)
	_light("left", 3.0 if left else 0.0)
	_light("right", 3.0 if right else 0.0)


## The lamps of one kind glow with `energy`, or show their dark glass at 0; a kind the model has no lamp of is nothing.
func _light(kind: String, energy: float) -> void:
	for material: StandardMaterial3D in _lamps.get(kind, []):
		material.emission_energy_multiplier = energy
		material.albedo_color = material.emission.darkened(0.55 if energy == 0.0 else 0.0)


func _add_lamp(kind: String, center: Vector3, size: Vector3, color: Color) -> void:
	var material := TrainingGround.flat_material(color)
	material.emission_enabled = true
	material.emission = color
	_add_box(center, size, material)
	if not _lamps.has(kind):
		_lamps[kind] = []
	_lamps[kind].append(material)
	_light(kind, 0.0)


func _add_box(center: Vector3, size: Vector3, material: Material) -> MeshInstance3D:
	var box := BoxMesh.new()
	box.size = size
	return _add_mesh(box, center, material)


## A box whose top face is narrowed by the insets (x the front's, y the rear's, z each side's), so that its front, rear
## and sides slope: one mesh of its eight corners, six flat faces of two triangles, each face with its own normal.
func _add_inset_box(center: Vector3, half: Vector3, insets: Vector3, material: Material) -> MeshInstance3D:
	var h := half
	var bottom: Array[Vector3] = [Vector3(-h.x, -h.y, -h.z), Vector3(h.x, -h.y, -h.z), Vector3(h.x, -h.y, h.z),
			Vector3(-h.x, -h.y, h.z)]
	var top: Array[Vector3] = [Vector3(-h.x + insets.z, h.y, -h.z + insets.x),
			Vector3(h.x - insets.z, h.y, -h.z + insets.x), Vector3(h.x - insets.z, h.y, h.z - insets.y),
			Vector3(-h.x + insets.z, h.y, h.z - insets.y)]
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	_add_face(st, bottom)
	_add_face(st, top)
	for i in 4:
		var j := (i + 1) % 4
		_add_face(st, [bottom[i], bottom[j], top[j], top[i]])
	return _add_mesh(st.commit(), center, material)


## One flat face of four corners in order around it, as two triangles with the face's normal, pointing away from the
## box's middle (the mesh's origin), and wound as the engine takes a front face: clockwise seen from where the normal
## points.
func _add_face(st: SurfaceTool, corners: Array[Vector3]) -> void:
	var turned := (corners[1] - corners[0]).cross(corners[2] - corners[0])
	var middle := (corners[0] + corners[1] + corners[2] + corners[3]) / 4.0
	var out := turned.normalized() if turned.dot(middle) > 0.0 else -turned.normalized()
	var order := [0, 1, 2, 0, 2, 3] if turned.dot(out) < 0.0 else [0, 2, 1, 0, 3, 2]
	st.set_normal(out)
	for i: int in order:
		st.add_vertex(corners[i])


func _add_mesh(mesh: Mesh, center: Vector3, material: Material) -> MeshInstance3D:
	var instance := MeshInstance3D.new()
	instance.mesh = mesh
	instance.position = center
	instance.material_override = material
	add_child(instance)
	return instance


## A wheel at `place`: a pivot that steers, a spinner in it that rolls, and under the spinner a tyre at each of
## `tyres` (sideways from the wheel's middle), the first the spinner's first child, each with a light bar across its
## face so its turning shows.
func _add_wheel(place: Vector3, radius: float, width: float, tyres: PackedFloat32Array) -> void:
	var pivot := Node3D.new()
	pivot.position = place
	add_child(pivot)
	var spinner := Node3D.new()
	pivot.add_child(spinner)
	for at in tyres:
		var tyre := CylinderMesh.new()
		tyre.top_radius = radius
		tyre.bottom_radius = radius
		tyre.height = width
		tyre.radial_segments = 24
		var tyre_instance := MeshInstance3D.new()
		tyre_instance.mesh = tyre
		tyre_instance.position = Vector3(at, 0.0, 0.0)
		# The cylinder's axis is y; the axle is x.
		tyre_instance.rotation = Vector3(0.0, 0.0, PI / 2.0)
		tyre_instance.material_override = TrainingGround.flat_material(TYRE_COLOR)
		spinner.add_child(tyre_instance)
		var hub := BoxMesh.new()
		hub.size = Vector3(width * 1.02, radius * 1.5, radius * 0.25)
		var hub_instance := MeshInstance3D.new()
		hub_instance.mesh = hub
		hub_instance.position = Vector3(at, 0.0, 0.0)
		hub_instance.material_override = TrainingGround.flat_material(HUB_COLOR)
		spinner.add_child(hub_instance)
	_steer_pivots.append(pivot)
	_spinners.append(spinner)
