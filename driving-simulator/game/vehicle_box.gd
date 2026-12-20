# One other road user as the game draws it (game/traffic_view.gd places it): a box of its kind's size in its colour,
# a darker roof over its front half (which way it faces, seen from above), two brake lamps and four indicators, placed
# as on the player's car (game/car_model.gd). Its origin is the box's centre (+x right, +y up, -z forward).
# Meshes and materials are shared by every box and never changed once made: one body and one roof material per
# colour, one lit and one dark material per lamp kind; a lamp is switched by giving it the lit or the dark one.
class_name VehicleBox
extends Node3D

const BRAKE_COLOR := CarModel.BRAKE_COLOR
const INDICATOR_COLOR := CarModel.INDICATOR_COLOR
## How much darker the roof is than the body.
const ROOF_DARKER := 0.45
## The lamps' height above the ground, as a share of the box's height.
const LAMP_HEIGHT := 0.6

## The shared meshes by size, the body and roof materials by colour (0xRRGGBB), the lamps' by name ("brake lit", ...).
static var _meshes := {}
static var _bodies := {}
static var _roofs := {}
static var _lamp_materials := {}

## The road user's key (see TrafficView), its box's size (width, height, length) and its colour as 0xRRGGBB.
var key := 0
var size := Vector3.ZERO
var color := 0
## Where TrafficView glides it from and to: the box's centre and its turn about +y (0 faces -z).
var from_position := Vector3.ZERO
var to_position := Vector3.ZERO
var from_yaw := 0.0
var to_yaw := 0.0
var body: MeshInstance3D
## The lamps of each kind: "brake", "left", "right".
var _lamps := {"brake": [], "left": [], "right": []}
var _lit := {"brake": false, "left": false, "right": false}


## Builds the box for the road user `key`, of `box_size` (width, height, length) in the colour `rgb` (0xRRGGBB).
func build(road_user: int, box_size: Vector3, rgb: int) -> void:
	key = road_user
	size = box_size
	color = rgb
	var paint := Color.hex((rgb << 8) | 0xff)
	if not _bodies.has(rgb):
		_bodies[rgb] = TrainingGround.flat_material(paint)
		_roofs[rgb] = TrainingGround.flat_material(paint.darkened(ROOF_DARKER))
	var half := box_size / 2.0
	body = _add_box(Vector3.ZERO, box_size, _bodies[rgb])
	# A thin slab on the roof over the front half, slightly narrower than the body.
	_add_box(Vector3(0.0, half.y + 0.01, -half.z / 2.0), Vector3(0.92 * box_size.x, 0.02, 0.96 * half.z),
			_roofs[rgb])
	var lamp_y := (LAMP_HEIGHT - 0.5) * box_size.y
	var front := -half.z - 0.01
	var rear := half.z + 0.01
	for side: float in [-1.0, 1.0]:
		_add_lamp("brake", Vector3(side * 0.62 * half.x, lamp_y, rear), Vector3(0.30, 0.12, 0.04))
		var kind := "left" if side < 0.0 else "right"
		for z: float in [front, rear]:
			_add_lamp(kind, Vector3(side * 0.92 * half.x, lamp_y, z), Vector3(0.12, 0.10, 0.05))


## Lights the brake lamps and each side's indicators, or darkens them.
func set_lamps(brake: bool, left: bool, right: bool) -> void:
	_switch("brake", brake)
	_switch("left", left)
	_switch("right", right)


## Whether the lamps of a kind ("brake", "left", "right") show the lit material.
func lit(kind: String) -> bool:
	return _lamps[kind].all(func(lamp: MeshInstance3D) -> bool:
		return lamp.material_override == lamp_material(kind, true))


## The shared material of a lamp kind ("brake", "left" or "right"), lit or dark.
static func lamp_material(kind: String, on: bool) -> StandardMaterial3D:
	var glow := BRAKE_COLOR if kind == "brake" else INDICATOR_COLOR
	var label := "%s %s" % ["brake" if kind == "brake" else "indicator", "lit" if on else "dark"]
	if not _lamp_materials.has(label):
		var material := TrainingGround.flat_material(glow if on else glow.darkened(0.55))
		material.emission_enabled = on
		material.emission = glow
		material.emission_energy_multiplier = 2.5 if kind == "brake" else 3.0
		_lamp_materials[label] = material
	return _lamp_materials[label]


## The shared body material of the colour `rgb` (0xRRGGBB), once a box of that colour was built.
static func body_material(rgb: int) -> StandardMaterial3D:
	return _bodies.get(rgb)


func _switch(kind: String, on: bool) -> void:
	if _lit[kind] == on:
		return
	_lit[kind] = on
	var material := lamp_material(kind, on)
	for lamp: MeshInstance3D in _lamps[kind]:
		lamp.material_override = material


func _add_lamp(kind: String, center: Vector3, lamp_size: Vector3) -> void:
	_lamps[kind].append(_add_box(center, lamp_size, lamp_material(kind, false)))


func _add_box(center: Vector3, box_size: Vector3, material: Material) -> MeshInstance3D:
	if not _meshes.has(box_size):
		var mesh := BoxMesh.new()
		mesh.size = box_size
		_meshes[box_size] = mesh
	var instance := MeshInstance3D.new()
	instance.mesh = _meshes[box_size]
	instance.position = center
	instance.material_override = material
	add_child(instance)
	return instance
