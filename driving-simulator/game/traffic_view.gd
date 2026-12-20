# The other road users, drawn from the newest state the simulation sent (the bridge's `vehicles_near`): one VehicleBox
# per road user, kept by its identity from state to state, gliding between the two newest states as the player's car
# does. The game decides nothing about them (system model, rule 18): who is drawn, where, and which lamps are lit all
# come from the state; only the indicators' rhythm is the game's, from the state's tick. On the streets only: main.gd
# makes one beside the StreetsView and frees it at every start.
#
# Cost: per state, one array from the bridge and one pass over the vehicles near; that pass, the membership and the
# boxes coming and going allocate. Per frame, `glide` walks an array `apply` made and sets each box's place and turn:
# it makes no object, array or dictionary (tests/traffic.gd measures it).
class_name TrafficView
extends Node3D

## Numbers per vehicle in the bridge's `vehicles_near` (crates/godot-bridge/src/lib.rs), and where each is.
const STRIDE := 15
const ID_HIGH := 0
const ID_LOW := 1
const COLOUR := 3
const X := 4
const Z := 5
const HEADING_X := 6
const HEADING_Z := 7
const WIDTH := 8
const HEIGHT := 9
const LENGTH := 10
const SPEED := 11
const BRAKING := 12
const INDICATOR := 13
const PARKED := 14
## A road user that moved further than this between two states is shown at its new place at once, as the player's car.
const JUMP_M := 5.0
## The indicators' rhythm: lit for this many ticks, then dark for as many (at 60 ticks a second, 90 flashes a minute,
## the sedan's rate). A drawing convention: the state says which side a road user indicates, not when its lamp is lit;
## counted from the state's tick, a replay flashes alike.
const FLASH_TICKS := 20

## The drawn road users by key: the identity's high half shifted up by 32 bits, or'ed with its low half. A parked
## car's high half is 0xFFFFFFFF, so its key is negative.
var boxes := {}
## The same boxes, in the order of the newest state: glide walks this rather than making an array of `boxes`.
var _drawn: Array[VehicleBox] = []
## The epoch of the last state applied; -1 before the first.
var _epoch := -1


## On a new state only: draws its road users.
func update(sim: Node) -> void:
	apply(sim.vehicles_near(), sim.tick(), sim.epoch())


## Draws the road users of `records` (the bridge's format) as of tick `tick` in epoch `epoch`. A road user drawn
## before keeps its box and glides on from where the last state put it; a new one, one that moved over JUMP_M, or all
## of them in another epoch than the last state's (a restart, replay, rewind or take-over), are placed at once. A box
## whose road user is not in `records` is freed here.
func apply(records: PackedFloat64Array, tick: int, epoch: int) -> void:
	var new_epoch := epoch != _epoch
	_epoch = epoch
	var flash := tick % (2 * FLASH_TICKS) < FLASH_TICKS
	var kept := {}
	var drawn: Array[VehicleBox] = []
	for i in range(0, records.size(), STRIDE):
		var key: int = (int(records[i + ID_HIGH]) << 32) | int(records[i + ID_LOW])
		var at := Vector3(records[i + X], records[i + HEIGHT] / 2.0, records[i + Z])
		# -z toward the front: a turn about +y by this angle points -z along the heading.
		var yaw := atan2(-records[i + HEADING_X], -records[i + HEADING_Z])
		var box: VehicleBox = boxes.get(key)
		if box == null:
			box = VehicleBox.new()
			box.build(key, Vector3(records[i + WIDTH], records[i + HEIGHT], records[i + LENGTH]),
					int(records[i + COLOUR]))
			add_child(box)
			_place_at_once(box, at, yaw)
		elif new_epoch or box.to_position.distance_to(at) > JUMP_M:
			_place_at_once(box, at, yaw)
		else:
			box.from_position = box.to_position
			box.from_yaw = box.to_yaw
			box.to_position = at
			box.to_yaw = yaw
		# A parked car shows no lamp.
		var driving := records[i + PARKED] == 0.0
		var indicator := records[i + INDICATOR]
		box.set_lamps(driving and records[i + BRAKING] != 0.0, driving and flash and indicator < 0.0,
				driving and flash and indicator > 0.0)
		kept[key] = box
		drawn.append(box)
	for key: int in boxes:
		if not kept.has(key):
			boxes[key].free()
	boxes = kept
	_drawn = drawn


## Every frame: each box at `alpha` (0 to 1) of the way from where the state before put it to where the newest one
## does, its place along the straight line and its turn the shorter way.
func glide(alpha: float) -> void:
	for box in _drawn:
		box.position = box.from_position.lerp(box.to_position, alpha)
		box.rotation = Vector3(0.0, lerp_angle(box.from_yaw, box.to_yaw, alpha), 0.0)


func _place_at_once(box: VehicleBox, at: Vector3, yaw: float) -> void:
	box.from_position = at
	box.to_position = at
	box.from_yaw = yaw
	box.to_yaw = yaw
	box.position = at
	box.rotation = Vector3(0.0, yaw, 0.0)
