# Slice 3, without a screen, through the real bridge and server: part of the route through the district. First
# (T-2101) the menu says which drives have other drivers on the road: the district's free drive and its route,
# not the exercises of the training ground; and the district's free drive has them: vehicles near the car within
# 10 s of its start. Then the route drive runs on the check's own copy of the route, without other drivers
# (tests/district_route_quiet.toml), since traffic would make the red light run on purpose another drive: once its
# first state has come, no vehicle is ever near the car, for at least 10 s.
# The route exercise starts on the main road; with the brake held the car goes into D, the driver looks in
# the centre mirror and over the left shoulder, then a lane keeper drives north at 30 km/h in the outer lane.
# Checked on the way:
# - the first instruction is "straight on at the next junction"; past that junction it becomes "left at the
#   lights";
# - the lights change, and the drawn lamps follow them: the car waits 35 m before the lights until its group shows
#   red;
# - then it drives straight through, leaving the route (which turns left), so the instruction becomes "off the
#   route";
# - the red light's row gives the event, time and points, its place is on the map, and choosing it opens
#   the replay from before it.
# Prints "DISTRICT OK ..." and exits 0, or "DISTRICT FAIL ..." and exits 1. Run from the driving-simulator folder:
#   ./run.sh --headless --log-file "$PWD/local/logs/district.log" res://tests/district.tscn --quit-after 6000
extends Node

const LocalHome := preload("res://local_home.gd")
## The outer northbound lane of the main road, and where the lights' stop line is.
const LANE_X := 4.875
const LINE_Z := -391.75
## The check's own copy of the route, without other drivers.
const QUIET_ROUTE := "res://tests/district_route_quiet.toml"
## How long the district's free drive may take to show other drivers near the car, and how long at least the quiet
## route is watched for none: milliseconds of real time.
const TRAFFIC_WAIT_MS := 10000
## Numbers per vehicle in the bridge's `vehicles_near`, and the one that is 1 for a parked car.
const NEAR_STRIDE := 15
const NEAR_PARKED := 14
var _main: Node
var _phase := ""
var _frames := 0
var _report := ""
var _done := false
## The signal head the car drives toward (the main road's straight group, northbound), and the lights it showed.
var _head := -1
var _seen: Array[String] = []
var _fault_tick := -1
## When the quiet route's first state was seen (Time.get_ticks_msec), or -1.
var _quiet_since := -1


func _ready() -> void:
	if not LocalHome.inside():
		_finish(false, LocalHome.outside())
		return
	_main = load("res://main.tscn").instantiate()
	add_child(_main)
	if _main.sim == null:
		_finish(false, "the simulation did not start: " + _main.failure)
		return
	# The mode picker says which drives have other drivers: the district's two, not the training ground.
	var in_traffic: Array[String] = []
	for row: Dictionary in _main.mode_rows():
		if row["title"].contains("in traffic"):
			in_traffic.append(row["id"])
	_report = "in traffic on the menu %s" % [in_traffic]
	if in_traffic != ["district", "district_route"]:
		_finish(false, _report)
		return
	# The district's free drive has other drivers: vehicles near the car within 10 s of its start.
	if not _main.start_exercise("district"):
		_finish(false, "the district did not start: " + _main.failure)
		return
	var since := Time.get_ticks_msec()
	while (_main.sim != null and _main.sim.vehicles_near().is_empty()
			and Time.get_ticks_msec() - since < TRAFFIC_WAIT_MS):
		await get_tree().physics_frame
	if _main.sim == null:
		_finish(false, "the district stopped: " + _main.failure)
		return
	var near: PackedFloat64Array = _main.sim.vehicles_near()
	var parked := 0
	for i in range(0, near.size(), NEAR_STRIDE):
		parked += int(near[i + NEAR_PARKED])
	_report += "; the district: %d vehicles near the car (%d parked) at tick %d, %d ms after its start" % [
			floori(near.size() / float(NEAR_STRIDE)), parked, _main.sim.tick(), Time.get_ticks_msec() - since]
	if near.is_empty():
		_finish(false, _report)
		return
	if not _main.start_exercise("district_route", QUIET_ROUTE):
		_finish(false, "the route did not start: " + _main.failure)
		return
	var sim: Node = _main.sim
	for i in sim.head_count():
		var at: Vector2 = sim.head_position(i)
		if sim.head_facing(i).y > 0.9 and at.x > LANE_X and absf(at.y - LINE_Z) < 1.0:
			_head = i
	if _head < 0:
		_finish(false, "no signal head at the lights for the outer northbound lane")
		return
	await _main.drive_off()
	_phase = "look"


func _physics_process(_delta: float) -> void:
	if _done or _phase == "":
		return
	var sim: Node = _main.sim
	if sim == null:
		_finish(false, "the simulation stopped: " + _main.failure)
		return
	_frames += 1
	if _frames > 4000:
		_finish(false, "stalled in the phase \"%s\": %s" % [_phase, _report])
		return
	# On the quiet route no other driver is ever near, once a state has come: before it the list is empty anyway.
	if sim.tick() > 0:
		if _quiet_since < 0:
			_quiet_since = Time.get_ticks_msec()
		if not sim.vehicles_near().is_empty():
			_finish(false, "%s; a vehicle near the car on the quiet route at tick %d" % [_report, sim.tick()])
			return
	var z: float = sim.car_position().z
	_note_light(sim)
	match _phase:
		"look":
			# Moving off is judged on its looks: a mirror, then a shoulder, within the 3 s before.
			_main.autopilot = {"throttle": 0.0, "brake": 1.0, "steer": 0.0, "handbrake": false,
					"look": 3 if _frames < 30 else 1}
			if _frames == 1:
				_report += "; first instruction %s" % sim.route_instruction()
				if sim.route_instruction() != "route.straight.junction":
					_finish(false, _report)
					return
			if _frames >= 60:
				_phase = "drive"
		"drive":
			_main.autopilot = _keep_lane(sim, 30.0)
			if z < -230.0 and not _report.contains("after the first junction"):
				_report += "; after the first junction %s" % sim.route_instruction()
				if sim.route_instruction() != "route.left.signal":
					_finish(false, _report)
					return
			if z < LINE_Z + 35.0:
				_phase = "wait for red"
		"wait for red":
			# Standing 35 m before the line until the group shows red.
			if sim.light(sim.head_group(_head)) == "red":
				_report += "; red at tick %d after %s" % [sim.tick(), _seen]
				_phase = "through on red"
			else:
				_main.autopilot = {"throttle": 0.0, "brake": 0.6, "steer": 0.0, "handbrake": false}
		"through on red":
			_main.autopilot = _keep_lane(sim, 30.0)
			if z < LINE_Z - 30.0:
				_main.autopilot = {"throttle": 0.0, "brake": 0.8, "steer": 0.0, "handbrake": false}
				if absf(sim.speed_kmh()) < 0.5:
					_phase = "list"
		"list":
			_report += "; then %s, faults %s" % [sim.route_instruction(), _kinds(sim)]
			if sim.route_instruction() != "route.off" or _kinds(sim) != ["red_light"]:
				_finish(false, _report)
				return
			if not _seen.has("green") or not _seen.has("red"):
				_finish(false, _report + "; the lights did not change")
				return
			var watched: int = Time.get_ticks_msec() - _quiet_since
			_report += "; no vehicle near on the quiet route for %.1f s" % (watched / 1000.0)
			if _quiet_since < 0 or watched < TRAFFIC_WAIT_MS:
				_finish(false, _report)
				return
			_fault_tick = sim.fault_tick(0)
			_main._open_fault_list("Faults so far")
			var row: String = _main.fault_list.item_text(0)
			var place: Vector2 = sim.fault_position(0)
			_report += "; the list shows \"%s\"" % row
			var seconds: float = (_fault_tick - sim.attempt_started_at()) / 60.0
			if row != "Drove through a red light · %.2f s · 1 red point" % seconds \
					or absf(place.y - LINE_Z) > 4.0 or _main._top_focus != Vector3(place.x, 0, place.y):
				_finish(false, _report)
				return
			_main.fault_list.chosen.emit(0)
			_phase = "replay"
			_frames = 0
		"replay":
			if _frames == 15:
				_report += "; chosen: replay at tick %d (fault at %d), ends %d" % [sim.tick(), _fault_tick,
						sim.replay_end()]
				_finish(sim.replay_end() >= 0 and sim.tick() < _fault_tick, _report)


## Keeps the car in the outer northbound lane at `kmh`.
func _keep_lane(sim: Node, kmh: float) -> Dictionary:
	var forward := -Basis(sim.car_rotation()).z
	var heading := atan2(forward.x, -forward.z)
	var error: float = sim.car_position().x - LANE_X
	var speed: float = sim.speed_kmh()
	var throttle := clampf(0.06 * (kmh - speed) + 0.12, 0.0, 0.6)
	var brake := 0.0
	if speed > kmh + 3.0:
		throttle = 0.0
		brake = 0.2
	return {"throttle": throttle, "brake": brake, "steer": clampf(-0.25 * error - 1.5 * heading, -1.0, 1.0),
			"handbrake": false}


## Remembers each new light the head showed, and checks its lamps are drawn so.
func _note_light(sim: Node) -> void:
	var light: String = sim.light(sim.head_group(_head))
	if light == "" or (not _seen.is_empty() and _seen[-1] == light):
		return
	_seen.append(light)
	var lamps: Dictionary = _main._streets._heads[_head]
	var wanted: Array[bool] = [light == "red" or light == "red_amber", light == "amber" or light == "red_amber",
			light == "green"]
	# The lamps change with the next frame's drawing: compare once a state has been drawn.
	await get_tree().process_frame
	await get_tree().process_frame
	var lit: Array[bool] = [lamps.red.emission_enabled, lamps.amber.emission_enabled,
			lamps.green.emission_enabled]
	if lit != wanted and sim.light(sim.head_group(_head)) == light:
		_finish(false, "the head shows %s but its lamps are %s" % [light, lit])


func _kinds(sim: Node) -> Array[String]:
	var kinds: Array[String] = []
	for i in sim.fault_count():
		kinds.append(sim.fault_kind(i))
	return kinds


func _finish(ok: bool, detail: String) -> void:
	if _done:
		return
	_done = true
	print(("DISTRICT OK " if ok else "DISTRICT FAIL ") + detail)
	get_tree().quit(0 if ok else 1)
