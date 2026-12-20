# T-2100, without a screen, through the real bridge and server: the other road users as the game draws them
# (game/traffic_view.gd). Rendering is capped at 30 frames per second, as in the drawing check, and the check looks at
# the drawn boxes in every frame after the main scene has drawn them. In order:
# - A, the drawing on records the check makes, without a simulation: each box's size, heading, colour, lamps and key;
#   then one road user moved, one gone, one new and the order changed; a jump over 5 m and a new epoch placed at once;
#   and what `glide`, the work of every frame, makes and uses.
# - The training ground's free drive for a second, saved: the readable replay of another drive that E asks for.
# - B, the district's free drive in traffic, the player standing with the brake held. In every frame from here on:
#   the drawn road users are those of the state shown, one box each; a road user drawn in two frames of one timeline
#   (one epoch of one drive) keeps its box and moves no further than its speed allows over the ticks those frames
#   drew; a road user coming into the list, and every one on the first frame of a new timeline, is drawn at its record.
#   B1 waits for road users faster than 2 m/s, one coming, one going and a change of order (at most 540 s: the first
#   to leave the list, after crossing the district, leaves it at about 396 s, see COVERAGE_S). B2 measures
#   the drawing check's numbers, the lag behind the newest record and the frames without movement, at 30 and at 120
#   frames per second, 3 s each. The fast window must include a frame between simulation updates.
# - C, a road user standing at a red light and going on green, bound to the signal line that holds it (at most 180 s).
# - D, the replay: the lists of five ticks of the drive, then the drive's replay sought to each of those ticks while
#   paused, equal number for number; then a take-over.
# - E, a reset (waited for until applied), a refused replay (the training ground's, refused by the server), and a
#   switch to the training ground (no box left) and back (drawn again).
# Prints a line per phase, then "TRAFFIC OK ..." and exits 0, or "TRAFFIC FAIL <phase>: ..." and exits 1. A frame much
# longer than the cap is printed as a stall, with its tick. Run from the driving-simulator folder:
#   ./run.sh --headless --log-file "$PWD/local/logs/traffic.log" res://tests/traffic.tscn --quit-after 40000
extends Node

## Emitted every frame once this check has looked at that frame's drawing.
signal observed

const LocalHome := preload("res://local_home.gd")
const COMMAND := ("./run.sh --headless --log-file \"$PWD/local/logs/traffic.log\" res://tests/traffic.tscn"
		+ " --quit-after 40000")
const BRAKE := {"throttle": 0.0, "brake": 1.0, "steer": 0.0, "handbrake": false}
## The seed main.gd starts every simulation with; the district's exercise file gives its traffic the seed 1 as well.
const SEED := 1
const FPS := 30
const FAST_FPS := 120
const TICKS_PER_SECOND := 60
## Faster than this a road user counts as moving.
const MOVING_MPS := 2.0
## The drawing check's numbers: the drawn place within MAX_LAG_M of the newest record, and at most 3 frames in 90
## in which a moving road user moves less than STILL_M.
const MAX_LAG_M := 1.0
const STILL_M := 0.01
const STILLS_PER_90 := 3
const WINDOW_S := 3.0
const WARM_UP_S := 1.0
const MIN_ELIGIBLE := 90
## B1's limit. The district fills from empty: road users arrive only at the main road's south end, and each crosses
## six junctions (data/traffic/default.toml, max_junctions) before heading for its way out, back at that end. The
## player stands in the outer of that end's two entry lanes: two arrivals queue behind the car, and after them only
## those whose route needs the inner lane come in (an arrival waits for the lane its route needs, T-2229). With the
## shipped 180 arrivals an hour the first leaves the list at tick 23753, about 396 s (measured 2026-12-09; before
## T-2229 it was tick 15399, about 257 s), so the plan's 120 s cannot hold. The limit is that time and about a third
## more. A change of the shipped traffic data moves that time: run this check again after one.
const COVERAGE_S := 540.0
## Drawn at a record: within this.
const PLACED_M := 0.001
## Room beyond a road user's speed times the ticks drawn between two frames.
const SLACK_M := 0.05
## A frame this many times longer than the cap's period is a stall.
const STALL_PERIODS := 3.0
## How long one wait may take, in frames.
const WAIT_FRAMES := 300
## Red and green: a road user held by a signal line is 0 to HELD_M before it along its heading, with its heading
## within HELD_DEG of the line's normal; standing is moving under STAND_M in a second, going is over GO_M in a second.
const HELD_M := 40.0
const HELD_DEG := 25.0
const STAND_M := 0.05
const GO_M := 1.0
const GO_WITHIN_TICKS := 600

## The replays of the training ground's free drive (the readable replay of another drive) and of the district's
## drive go to a folder of this run's own, which Godot removes when the check ends: two runs share no file.
var _replays := DirAccess.create_temp("traffic-check")
var _main: Node
var _phase := "start"
var _done := false
var _report: Array[String] = []
var _last_usec := 0
var _last_period := 1.0 / FPS
var _stalls: Array[String] = []
## What this frame shows: the records, each road user's offset in them by key and their order, and each drawn road
## user's place on the ground (x, z) and how far it moved since the last frame (within one timeline only).
var _records := PackedFloat64Array()
var _index := {}
var _order: Array[int] = []
var _places := {}
var _moves := {}
## The last frame's view, epoch and tick, the tick its boxes glided from, and per road user its box, place and speed.
var _view: TrafficView = null
var _epoch := -1
var _tick := -1
var _from_tick := -1
var _nodes := {}
var _last_places := {}
var _speeds := {}
var _last_order: Array[int] = []
## Totals over the district's frames.
var _frames := 0
var _states := 0
var _timeline_changes := 0
var _added := 0
var _removed := 0
var _reordered := 0
var _most := 0
var _pairs := 0
var _closest := 0.0


func _ready() -> void:
	if not LocalHome.inside():
		_fail(LocalHome.outside())
		return
	if _replays == null:
		_fail("no folder of its own for the replays: " + error_string(DirAccess.get_open_error()))
		return
	Engine.max_fps = FPS
	# After the main scene: every look sees this frame's drawing.
	process_priority = 100
	_main = load("res://main.tscn").instantiate()
	add_child(_main)
	if _main.sim == null:
		_fail("the simulation did not start: " + _main.failure)
		return
	_phase = "A"
	var made := _drawing_on_made_records()
	if made != "":
		_fail(made)
		return
	if not await _other_drive():
		return
	if not await _coverage():
		return
	if not await _measure():
		return
	if not await _red_and_green():
		return
	if not await _replay():
		return
	if not await _stale_and_refused():
		return
	_phase = "end"
	_report.append("in the district %d frames looked at, %d states, %d changes of the timeline, at most %d road users drawn, %d moves between frames checked (the largest %.0f %% of its bound), %d stalls%s" % [
			_frames, _states, _timeline_changes, _most, _pairs, 100.0 * _closest, _stalls.size(),
			"" if _stalls.is_empty() else " (%s)" % "; ".join(PackedStringArray(_stalls.slice(0, 5)))])
	_done = true
	print("TRAFFIC OK " + "; ".join(PackedStringArray(_report)))
	get_tree().quit(0)


func _process(_delta: float) -> void:
	if _done or _main == null:
		return
	var now := Time.get_ticks_usec()
	var frame_s := (now - _last_usec) / 1000000.0
	var period := maxf(_last_period, 1.0 / Engine.max_fps)
	var first := _last_usec == 0
	_last_usec = now
	_last_period = 1.0 / Engine.max_fps
	var sim: Node = _main.sim
	if sim == null:
		_fail("the simulation stopped: " + _main.failure)
		return
	if not first and frame_s > STALL_PERIODS * period:
		var stall := "a frame of %d ms at tick %d in %s, capped at %d per second" % [roundi(frame_s * 1000.0),
				sim.tick(), _phase, Engine.max_fps]
		_stalls.append(stall)
		print("TRAFFIC stall: " + stall)
	if not _look(sim):
		return
	observed.emit()


## Looks at this frame's drawn road users; false when that fails the check.
func _look(sim: Node) -> bool:
	var view: TrafficView = _main._traffic
	var tick: int = sim.tick()
	var epoch: int = sim.epoch()
	_records = sim.vehicles_near() if view != null else PackedFloat64Array()
	_index = {}
	_order = []
	_places = {}
	_moves = {}
	for i in range(0, _records.size(), TrafficView.STRIDE):
		var key := _key(_records, i)
		_index[key] = i
		_order.append(key)
	if view == null:
		_view = null
		return true
	_frames += 1
	var boxes: Dictionary = view.boxes
	if boxes.size() != _index.size() or view.get_child_count() != boxes.size():
		return _fail("%d boxes drawn (%d nodes) for the %d road users of the state shown" % [boxes.size(),
				view.get_child_count(), _index.size()])
	for key: int in _index:
		var box: VehicleBox = boxes.get(key)
		if box == null or not is_instance_valid(box) or box.key != key:
			return _fail("road user %s of the state shown has no box of its own" % _name(key))
		_places[key] = Vector2(box.position.x, box.position.z)
	_most = maxi(_most, boxes.size())
	if view != _view or epoch != _epoch:
		# A start or a change of the timeline: every road user at its record at once; continuity starts again.
		if view == _view:
			_timeline_changes += 1
		for key: int in _index:
			var off: float = _places[key].distance_to(_place(key))
			if off > PLACED_M:
				return _fail("on the first frame of epoch %d road user %s is drawn %.3f m from its record" % [
						epoch, _name(key), off])
		_from_tick = tick
	else:
		var kept := 0
		for key: int in _index:
			if _nodes.has(key):
				kept += 1
		if tick != _tick:
			_states += 1
			# Coming and going, and a change of order among those that stay, while some stay.
			if kept > 0:
				_added += _index.size() - kept
				_removed += _nodes.size() - kept
			if kept > 1:
				var before := _last_order.filter(func(key: int) -> bool: return _index.has(key))
				var after := _order.filter(func(key: int) -> bool: return _nodes.has(key))
				if before != after:
					_reordered += 1
		# Both frames' boxes lie on the way from the tick the last frame glided from to the newest tick.
		var span := tick - _from_tick
		for key: int in _index:
			var at: Vector2 = _places[key]
			if not _nodes.has(key):
				var off := at.distance_to(_place(key))
				if off > PLACED_M:
					return _fail("road user %s came into the list drawn %.3f m from its record" % [_name(key), off])
				continue
			if _nodes[key] != boxes[key]:
				return _fail("road user %s changed its box between two frames of one timeline" % _name(key))
			var moved := at.distance_to(_last_places[key])
			var speed := maxf(_records[_index[key] + TrafficView.SPEED], _speeds[key])
			var bound := speed * span / TICKS_PER_SECOND + SLACK_M
			_pairs += 1
			_closest = maxf(_closest, moved / bound)
			if moved > bound:
				return _fail("road user %s moved %.3f m between two frames, over its %.3f m (%.2f m/s over %d ticks, and 5 cm)" % [
						_name(key), moved, bound, speed, span])
			_moves[key] = moved
		if tick != _tick:
			_from_tick = _tick
	_view = view
	_epoch = epoch
	_tick = tick
	_nodes = boxes.duplicate()
	_last_places = _places
	_last_order = _order
	_speeds = {}
	for key: int in _index:
		_speeds[key] = _records[_index[key] + TrafficView.SPEED]
	return true


## A: the drawing on records the check makes. Returns "" or what is wrong.
func _drawing_on_made_records() -> String:
	var view := TrafficView.new()
	add_child(view)
	var car := Vector3(1.8, 1.45, 4.4)
	var van := Vector3(2.0, 2.2, 5.4)
	# A car (its low half with the top bit set), a van, a parked car whose record says braking and indicating (a parked
	# car shows no lamp), one braking, one indicating left, one right; the first and the braking one share a colour.
	var made: Array[PackedFloat64Array] = [
		_record(7, 0x80000001, 0xb02020, Vector2(10, -20), Vector2(0, -1), car, 8.0, false, 0, false),
		_record(7, 2, 0xf0f0f0, Vector2(-5, -40), Vector2(1, 0), van, 6.0, false, 0, false),
		_record(0xffffffff, 3, 0x24488c, Vector2(-20, -60), Vector2(0.6, 0.8), car, 0.0, true, 1, true),
		_record(0, 4, 0xb02020, Vector2(3, -80), Vector2(-0.8, -0.6), car, 5.0, true, 0, false),
		_record(0, 5, 0xdeba3c, Vector2(30, -100), Vector2(0, 1), van, 4.0, false, -1, false),
		_record(0, 6, 0x284628, Vector2(-30, -120), Vector2(-1, 0), car, 3.0, false, 1, false),
	]
	var records := _join(made)
	view.apply(records, 0, 1)
	for record in made:
		var wrong := _drawn_as_made(view, record, 0)
		if wrong != "":
			view.free()
			return "the first records: " + wrong
	var first: VehicleBox = view.boxes[_key(made[0], 0)]
	if first.body.material_override != view.boxes[_key(made[3], 0)].body.material_override:
		view.free()
		return "two road users of one colour have two body materials"
	# The indicators' rhythm, every other lamp steady: at ticks 0 to 19 the indicated side lit, at 20 to 39 dark.
	var shared := _lamp_materials()
	for tick in 40:
		view.apply(records, tick, 1)
		for record in made:
			var wrong := _drawn_as_made(view, record, tick)
			if wrong != "":
				view.free()
				return "at tick %d: %s" % [tick, wrong]
	if _lamp_materials() != shared:
		view.free()
		return "switching the lamps changed the shared lamp materials"
	# The next state: the first road user 0.3 m further along its heading, the van gone, a new one, the order reversed.
	var van_box: VehicleBox = view.boxes[_key(made[1], 0)]
	var was := first.position
	var moved := made[0].duplicate()
	moved[TrafficView.Z] -= 0.3
	var newcomer := _record(9, 7, 0xd2d2d6, Vector2(50, -50), Vector2(0, -1), car, 7.0, false, 0, false)
	var second: Array[PackedFloat64Array] = [newcomer, made[5], made[4], made[3], made[2], moved]
	view.apply(_join(second), 40, 1)
	var new_box: VehicleBox = view.boxes.get(_key(newcomer, 0))
	var order: Array[int] = []
	for box in view._drawn:
		order.append(box.key)
	var wanted_order: Array[int] = []
	for record in second:
		wanted_order.append(_key(record, 0))
	var problem := ""
	if view.boxes.get(_key(moved, 0)) != first:
		problem = "the road user that moved 0.3 m got another box"
	elif is_instance_valid(van_box):
		problem = "the box of the road user gone was not freed"
	elif view.boxes.size() != second.size() or view.get_child_count() != second.size():
		problem = "%d boxes (%d nodes) for %d road users" % [view.boxes.size(), view.get_child_count(), second.size()]
	elif new_box == null or new_box.position.distance_to(_record_place(newcomer)) > PLACED_M:
		problem = "the new road user is not at its record at once"
	elif order != wanted_order:
		problem = "glide's boxes are not in the new state's order"
	elif first.position != was:
		problem = "the road user that moved was moved before glide"
	if problem != "":
		view.free()
		return problem
	view.glide(0.5)
	var half_way := was + (_record_place(moved) - was) / 2.0
	if first.position.distance_to(half_way) > PLACED_M:
		view.free()
		return "glide(0.5) puts the road user that moved 0.3 m at %s, not half way at %s" % [first.position, half_way]
	if new_box.position.distance_to(_record_place(newcomer)) > PLACED_M:
		view.free()
		return "glide moved the new road user off its record"
	# A jump of 6 m: placed at once.
	var jumped := moved.duplicate()
	jumped[TrafficView.Z] -= 6.0
	second[5] = jumped
	view.apply(_join(second), 41, 1)
	if first.position.distance_to(_record_place(jumped)) > PLACED_M:
		view.free()
		return "a jump of 6 m was not placed at once"
	view.glide(0.3)
	if first.position.distance_to(_record_place(jumped)) > PLACED_M:
		view.free()
		return "after a jump of 6 m glide moved the road user off its record"
	# Another epoch: every road user placed at once, though each moved only 0.3 m.
	var shifted: Array[PackedFloat64Array] = []
	for record in second:
		var copy := record.duplicate()
		copy[TrafficView.X] += 0.3
		shifted.append(copy)
	view.apply(_join(shifted), 42, 2)
	for glided: bool in [false, true]:
		if glided:
			view.glide(0.5)
		for record in shifted:
			var box: VehicleBox = view.boxes[_key(record, 0)]
			if box.position.distance_to(_record_place(record)) > PLACED_M:
				view.free()
				return "in a new epoch road user %s is not placed at once" % _name(box.key)
	view.free()
	# What glide makes and uses: 1,000 calls over 60 road users, after a few to warm up.
	var many: Array[PackedFloat64Array] = []
	var later: Array[PackedFloat64Array] = []
	for n in 60:
		var record := _record(1, n, 0xb02020, Vector2(n * 7.0, -20.0), Vector2(0, -1), car, 10.0, n % 3 == 0,
				n % 3 - 1, false)
		many.append(record)
		var next := record.duplicate()
		next[TrafficView.Z] -= 0.2
		later.append(next)
	view = TrafficView.new()
	add_child(view)
	view.apply(_join(many), 0, 1)
	view.apply(_join(later), 1, 1)
	for n in 10:
		view.glide(n / 10.0)
	var objects := Performance.get_monitor(Performance.OBJECT_COUNT)
	var memory := OS.get_static_memory_usage()
	for n in 1000:
		view.glide(n / 1000.0)
	var object_change := roundi(Performance.get_monitor(Performance.OBJECT_COUNT) - objects)
	var memory_change := OS.get_static_memory_usage() - memory
	view.free()
	var line := ("A: six road users drawn from made records (size, heading, colour, lamps by tick, keys); moved 0.3 m, "
			+ "gone, new and reordered; 6 m and a new epoch placed at once; glide, 1,000 calls over 60 road users: "
			+ "%+d objects, %+d bytes of Godot's static memory (of %d)") % [object_change, memory_change, memory]
	print("TRAFFIC " + line)
	if object_change != 0 or memory_change != 0:
		return "glide made objects or used memory: " + line
	_report.append(line)
	return ""


## Whether the box of `record` is drawn as made: its size, heading, colour, place, lamps at `tick` and key.
func _drawn_as_made(view: TrafficView, record: PackedFloat64Array, tick: int) -> String:
	var key := _key(record, 0)
	var box: VehicleBox = view.boxes.get(key)
	if box == null:
		return "no box for road user %s" % _name(key)
	var size := Vector3(record[TrafficView.WIDTH], record[TrafficView.HEIGHT], record[TrafficView.LENGTH])
	var heading := Vector3(record[TrafficView.HEADING_X], 0.0, record[TrafficView.HEADING_Z])
	var paint := Color.hex((int(record[TrafficView.COLOUR]) << 8) | 0xff)
	var material := box.body.material_override as StandardMaterial3D
	var parked := record[TrafficView.PARKED] != 0.0
	var flash := tick % 40 < 20
	var lamps := [box.lit("brake"), box.lit("left"), box.lit("right")]
	var wanted := [not parked and record[TrafficView.BRAKING] != 0.0,
			not parked and flash and record[TrafficView.INDICATOR] < 0.0,
			not parked and flash and record[TrafficView.INDICATOR] > 0.0]
	var halves := _halves(key)
	if not (box.body.mesh as BoxMesh).size.is_equal_approx(size):
		return "road user %s is a box of %s, not %s" % [_name(key), (box.body.mesh as BoxMesh).size, size]
	if (-box.global_basis.z).angle_to(heading) > 0.01:
		return "road user %s faces %s, not %s" % [_name(key), -box.global_basis.z, heading]
	if material != VehicleBox.body_material(int(record[TrafficView.COLOUR])) or not material.albedo_color.is_equal_approx(paint):
		return "road user %s is painted %s, not %s" % [_name(key), material.albedo_color, paint]
	if box.position.distance_to(_record_place(record)) > PLACED_M:
		return "road user %s is drawn at %s, not %s" % [_name(key), box.position, _record_place(record)]
	if lamps != wanted:
		return "road user %s shows its brake, left and right lamps %s, not %s" % [_name(key), lamps, wanted]
	if halves != [int(record[TrafficView.ID_HIGH]), int(record[TrafficView.ID_LOW])]:
		return "the key %d gives the halves %s, not those sent" % [key, halves]
	return ""


## The shared lamp materials' looks, to see that switching lamps changes none of them.
func _lamp_materials() -> Array:
	var looks := []
	for kind: String in ["brake", "left"]:
		for on: bool in [false, true]:
			var material := VehicleBox.lamp_material(kind, on)
			looks.append([material, material.albedo_color, material.emission_enabled, material.emission,
					material.emission_energy_multiplier])
	return looks


## The training ground's free drive for a second, saved: the readable replay of another drive, for E.
func _other_drive() -> bool:
	_phase = "the training ground's drive"
	if not _main.start_exercise("free"):
		return _fail("the free drive did not start: " + _main.failure)
	_main.autopilot = BRAKE
	if await _wait_until("a second of the free drive", func() -> bool:
			return _main.sim.tick() >= TICKS_PER_SECOND) < 0:
		return false
	var error: String = _main.sim.save_replay(_replay_file("free.replay"))
	if error != "":
		return _fail("its replay could not be saved: " + error)
	return true


## B1: the district's free drive, the player standing, until road users faster than 2 m/s, one coming, one going and a
## change of order have been drawn.
func _coverage() -> bool:
	_phase = "B1"
	if not _main.start_exercise("district"):
		return _fail("the district did not start: " + _main.failure)
	_main.autopilot = BRAKE
	var since := Time.get_ticks_msec()
	var counts := [_added, _removed, _reordered]
	var moving := {}
	# The tick at which each was first seen: 5 moving, one came, one left, the order changed.
	var firsts := [-1, -1, -1, -1]
	while true:
		if not await _next_frame():
			return false
		for key: int in _index:
			if _records[_index[key] + TrafficView.SPEED] > MOVING_MPS:
				moving[key] = true
		var seen := [moving.size() >= 5, _added > counts[0], _removed > counts[1], _reordered > counts[2]]
		for n in firsts.size():
			if seen[n] and firsts[n] < 0:
				firsts[n] = _tick
		var seconds := (Time.get_ticks_msec() - since) / 1000.0
		var line := ("B1: %d road users drawn faster than 2 m/s (the fifth by tick %d), %d came into the list (the first "
				+ "at tick %d), %d left it (the first at tick %d), %d changes of order (the first at tick %d), in %.1f s "
				+ "(tick %d)") % [moving.size(), firsts[0], _added - counts[0], firsts[1], _removed - counts[1], firsts[2],
				_reordered - counts[2], firsts[3], seconds, _tick]
		if not firsts.has(-1):
			print("TRAFFIC " + line)
			_report.append(line)
			return true
		if seconds > COVERAGE_S:
			return _fail("not covered within %d s: %s" % [roundi(COVERAGE_S), line])
	return false


## B2: the drawing check's numbers in traffic, at 30 and at 120 frames per second; a window with too few moving road
## users is taken again, twice at most.
func _measure() -> bool:
	_phase = "B2"
	var machine := "%s, %s, %s %s" % [OS.get_model_name(), OS.get_processor_name(), OS.get_name(), OS.get_version()]
	for fps: int in [FPS, FAST_FPS]:
		Engine.max_fps = fps
		var window := {}
		for attempt in 3:
			window = await _window(fps)
			if window.is_empty():
				return false
			if window["eligible"] >= MIN_ELIGIBLE:
				break
			print("TRAFFIC B2 window at %d frames per second had %d vehicle-frames faster than 2 m/s%s" % [fps,
					window["eligible"], ", taken again" if attempt < 2 else ""])
		var worst_stills := 0
		var worst_road_user := ""
		for key: int in window["stills by"]:
			if window["stills by"][key] > worst_stills:
				worst_stills = window["stills by"][key]
				worst_road_user = "%s, %d of its %d frames" % [_name(key), worst_stills, window["frames by"][key]]
		var line := "B2 at %d frames per second: %.1f measured over %.1f s, %d of %d frames between states; %d vehicle-frames faster than 2 m/s (%d road users); worst lag %.2f m (%s); %d still frames of %d (%s)" % [
				fps, window["frames"] / window["seconds"], window["seconds"], window["between"], window["frames"],
				window["eligible"], window["frames by"].size(), window["worst lag"], window["worst"], window["stills"],
				window["pairs"], "worst " + worst_road_user if worst_stills > 0 else "none"]
		print("TRAFFIC " + line)
		_report.append(line)
		if window["eligible"] < MIN_ELIGIBLE:
			return _fail("three windows with fewer than %d vehicle-frames faster than 2 m/s: %s" % [MIN_ELIGIBLE, line])
		if fps == FAST_FPS and window["between"] == 0:
			return _fail("no frame between simulation updates: " + line)
		if window["worst lag"] >= MAX_LAG_M or window["stills"] * 90 > STILLS_PER_90 * window["pairs"]:
			return _fail(line)
	Engine.max_fps = FPS
	var where := "B2 measured on %s, %s UTC, with %s" % [machine, Time.get_datetime_string_from_system(true), COMMAND]
	print("TRAFFIC " + where)
	_report.append(where)
	return true


## One window of B2: a second to settle at the cap, then WINDOW_S measured.
func _window(fps: int) -> Dictionary:
	var start := Time.get_ticks_usec()
	while Time.get_ticks_usec() - start < WARM_UP_S * 1000000.0:
		if not await _next_frame():
			return {}
	var numbers := {"fps": fps, "frames": 0, "between": 0, "eligible": 0, "pairs": 0, "stills": 0, "worst lag": 0.0,
			"worst": "", "frames by": {}, "stills by": {}}
	var last_tick := _tick
	start = Time.get_ticks_usec()
	while Time.get_ticks_usec() - start < WINDOW_S * 1000000.0:
		if not await _next_frame():
			return {}
		numbers["frames"] += 1
		if _tick == last_tick:
			numbers["between"] += 1
		last_tick = _tick
		for key: int in _index:
			var speed := _records[_index[key] + TrafficView.SPEED]
			if speed <= MOVING_MPS:
				continue
			numbers["eligible"] += 1
			numbers["frames by"][key] = numbers["frames by"].get(key, 0) + 1
			var lag: float = _places[key].distance_to(_place(key))
			if lag > numbers["worst lag"]:
				numbers["worst lag"] = lag
				numbers["worst"] = "road user %s at %.1f m/s, tick %d" % [_name(key), speed, _tick]
			if _moves.has(key):
				numbers["pairs"] += 1
				if _moves[key] < STILL_M:
					numbers["stills"] += 1
					numbers["stills by"][key] = numbers["stills by"].get(key, 0) + 1
	numbers["seconds"] = (Time.get_ticks_usec() - start) / 1000000.0
	return numbers


## C: a road user standing at a red light and going on green, bound to the signal line that holds it.
func _red_and_green() -> bool:
	_phase = "C"
	var sim: Node = _main.sim
	# The signal lines: their ends and their group; a stop or give-way line has none.
	var lines: Array[Array] = []
	for i in sim.stop_line_count():
		var group: int = sim.stop_line_group(i)
		var kind: String = sim.stop_line_kind(i)
		if (kind == "signal") != (group >= 0):
			return _fail("stop line %d is a %s line with the group %d" % [i, kind, group])
		if group >= 0:
			var ends: PackedVector2Array = sim.stop_line_ends(i)
			lines.append([i, ends[0], ends[1], group])
	if lines.is_empty():
		return _fail("no signal line in the district")
	## Per road user held at a line while its group shows red: the line, the place it has stayed within STAND_M of and
	## since which tick, and the last red tick it stood at. Then, once green, those that stood: their places since.
	var standing := {}
	var going := {}
	var stood := 0
	var dropped: Array[String] = []
	var since := Time.get_ticks_msec()
	while true:
		if not await _next_frame():
			return false
		if Time.get_ticks_msec() - since > 180000:
			return _fail("no road user stood at a red light and went on green within 180 s (%d stood at red; %s)" % [
					stood, ", ".join(PackedStringArray(dropped)) if not dropped.is_empty() else "none dropped"])
		for key: int in going.keys():
			var watch: Dictionary = going[key]
			if not _index.has(key):
				dropped.append("%s left the list before going" % _name(key))
				going.erase(key)
				continue
			var at: Vector2 = _places[key]
			var trail: Array = watch["trail"]
			trail.append([_tick, at])
			for n in range(trail.size() - 1, -1, -1):
				if trail[n][0] <= _tick - TICKS_PER_SECOND:
					var moved: float = at.distance_to(trail[n][1])
					if moved > GO_M:
						var line := "C: road user %s held by signal line %d (group %d) stood at red from tick %d to tick %d, green at tick %d, then moved %.2f m in the second to tick %d" % [
								_name(key), watch["line"][0], watch["line"][3], watch["stood from"], watch["red"],
								watch["green"], moved, _tick]
						print("TRAFFIC " + line)
						_report.append(line)
						return true
					break
			if _tick - watch["green"] > GO_WITHIN_TICKS:
				dropped.append("%s did not go within 10 s of green" % _name(key))
				going.erase(key)
		for key: int in _index:
			var i: int = _index[key]
			if _records[i + TrafficView.PARKED] != 0.0 or going.has(key):
				continue
			var line := _holding_line(lines, i)
			if line.is_empty():
				standing.erase(key)
				continue
			var light: String = sim.light(line[3])
			var at: Vector2 = _places[key]
			var held: Dictionary = standing.get(key, {})
			if held.is_empty() or held["line"] != line:
				held = {"line": line, "anchor": at, "since": _tick, "red": -1}
				standing[key] = held
			if light == "red":
				if at.distance_to(held["anchor"]) >= STAND_M:
					held["anchor"] = at
					held["since"] = _tick
					held["red"] = -1
				elif _tick - held["since"] >= TICKS_PER_SECOND:
					if held["red"] < 0:
						stood += 1
					held["red"] = _tick
			elif light == "green":
				if held["red"] >= 0:
					going[key] = {"line": line, "stood from": held["since"], "red": held["red"], "green": _tick,
							"trail": [[_tick, at]]}
				standing.erase(key)
			elif light != "red_amber":
				standing.erase(key)
	return false


## The signal line holding the road user at offset `i` of this frame's records: the road user is 0 to HELD_M before it
## along its heading, its centre between the line's ends sideways, its heading within HELD_DEG of the line's normal
## (on the side it drives toward). The line's entry, or an empty array.
func _holding_line(lines: Array[Array], i: int) -> Array:
	var centre := Vector2(_records[i + TrafficView.X], _records[i + TrafficView.Z])
	var heading := Vector2(_records[i + TrafficView.HEADING_X], _records[i + TrafficView.HEADING_Z])
	for line: Array in lines:
		var a: Vector2 = line[1]
		var b: Vector2 = line[2]
		var across := b - a
		var sideways := (centre - a).dot(across) / across.length_squared()
		if sideways < 0.0 or sideways > 1.0:
			continue
		var normal := across.orthogonal().normalized()
		if normal.dot(heading) < 0.0:
			normal = -normal
		var facing := normal.dot(heading)
		if facing < cos(deg_to_rad(HELD_DEG)):
			continue
		var ahead := (a - centre).dot(normal) / facing
		if ahead >= 0.0 and ahead <= HELD_M:
			return line
	return []


## D: the replay shows the drive's road users at the drive's ticks, and taking it over keeps drawing them.
func _replay() -> bool:
	_phase = "D"
	var sim: Node = _main.sim
	var start: int = sim.tick()
	var anchors: Array[Array] = []
	var moving := 0
	for n in 5:
		var at: int = start + n * 150
		if await _wait_until("tick %d of the drive" % at, func() -> bool: return sim.tick() >= at) < 0:
			return false
		var near: PackedFloat64Array = sim.vehicles_near()
		anchors.append([sim.tick(), near])
		for i in range(0, near.size(), TrafficView.STRIDE):
			if near[i + TrafficView.SPEED] > MOVING_MPS:
				moving += 1
	var path := _replay_file("district.replay")
	var error: String = sim.save_replay(path)
	if error != "":
		return _fail("the drive could not be saved: " + error)
	var epoch: int = sim.epoch()
	error = sim.play_replay(path)
	if error != "":
		return _fail("the drive's replay could not be read: " + error)
	var loaded := await _wait_until("the replay's epoch", func() -> bool: return sim.epoch() > epoch)
	if loaded < 0:
		return false
	sim.pause()
	var ticks: Array[int] = []
	var compared := 0
	for anchor: Array in anchors:
		var tick: int = anchor[0]
		var asked: int = sim.epoch()
		sim.play_from(tick, asked)
		if await _wait_until("tick %d of the replay" % tick, func() -> bool:
				return sim.epoch() > asked and sim.tick() == tick) < 0:
			return false
		var shown: PackedFloat64Array = sim.vehicles_near()
		if shown != anchor[1]:
			return _fail("at tick %d the replay's road users differ from the drive's: %s" % [tick,
					_difference(anchor[1], shown)])
		ticks.append(tick)
		compared += floori(shown.size() / float(TrafficView.STRIDE))
	sim.resume()
	epoch = sim.epoch()
	sim.take_over()
	if await _wait_until("the take-over's epoch", func() -> bool: return sim.epoch() > epoch) < 0:
		return false
	var taken: int = sim.tick()
	epoch = sim.epoch()
	var since := Time.get_ticks_msec()
	while Time.get_ticks_msec() - since < 1000:
		if not await _next_frame():
			return false
	if sim.epoch() != epoch or sim.replay_end() >= 0 or sim.tick() < taken + 30:
		return _fail("after the take-over at tick %d: epoch %d (was %d), replay end %d, tick %d" % [taken, sim.epoch(),
				epoch, sim.replay_end(), sim.tick()])
	var line := "D: anchors at ticks %s of the drive (%d road users listed, %d of them moving); the replay loaded in %d frames, then sought to each anchor while paused: the same lists, number for number (%d road users); taken over at tick %d and drawn live for 1 s to tick %d" % [
			ticks, compared, moving, loaded, compared, taken, sim.tick()]
	print("TRAFFIC " + line)
	_report.append(line)
	return true


## E: no road user left over after a reset, a refused replay or a switch to the training ground.
func _stale_and_refused() -> bool:
	_phase = "E"
	var sim: Node = _main.sim
	# A reset is answered at once with a new epoch and applied at the next live tick.
	var asked_at: int = sim.tick()
	var epoch: int = sim.epoch()
	sim.reset()
	if await _wait_until("the reset applied", func() -> bool:
			return sim.epoch() > epoch and sim.attempt_started_at() > asked_at) < 0:
		return false
	var view: TrafficView = _main._traffic
	var line := "E: reset asked at tick %d, applied at tick %d: %d road users drawn, those of the state" % [asked_at,
			sim.attempt_started_at(), view.boxes.size()]
	# The training ground's replay: readable, so sent, and refused by the server.
	epoch = sim.epoch()
	var before: Dictionary = view.boxes.duplicate()
	var error: String = sim.play_replay(_replay_file("free.replay"))
	if error != "":
		return _fail("the training ground's replay could not be read: " + error)
	if await _wait_until("the refusal", func() -> bool: return _main._message.text.contains("refused")) < 0:
		return false
	var message: String = _main._message.text
	var refused_at: int = sim.tick()
	var since := Time.get_ticks_msec()
	while Time.get_ticks_msec() - since < 1000:
		if not await _next_frame():
			return false
	if sim.epoch() != epoch or sim.tick() < refused_at + 30:
		return _fail("after the refusal: epoch %d (was %d), tick %d (refused at %d)" % [sim.epoch(), epoch,
				sim.tick(), refused_at])
	var kept := 0
	for key: int in before:
		if view.boxes.has(key):
			if view.boxes[key] != before[key]:
				return _fail("road user %s got another box across the refused replay" % _name(key))
			kept += 1
	line += "; the training ground's replay refused (\"%s\") at tick %d, epoch %d kept: %d of the %d road users drawn before kept their boxes, %d came, the traffic went on to tick %d" % [
			message, refused_at, epoch, kept, before.size(), view.boxes.size() - kept, sim.tick()]
	# The training ground: no road user left; then the district again: drawn again.
	if not _main.start_exercise("free"):
		return _fail("the free drive did not start: " + _main.failure)
	for n in 2:
		if not await _next_frame():
			return false
	var left := _count_boxes(_main)
	if left != 0 or _main._traffic != null:
		return _fail("on the training ground %d boxes are left" % left)
	if not _main.start_exercise("district"):
		return _fail("the district did not start again: " + _main.failure)
	_main.autopilot = BRAKE
	if await _wait_until("road users drawn again", func() -> bool: return not _index.is_empty()) < 0:
		return false
	line += "; on the training ground no box left; back in the district %d road users drawn again (%d boxes)" % [
			_index.size(), _count_boxes(_main)]
	print("TRAFFIC " + line)
	_report.append(line)
	return true


## The next frame, once looked at; false when the check has ended.
func _next_frame() -> bool:
	await observed
	return not _done


## Waits at most WAIT_FRAMES frames until `ready` holds; returns the frames waited, or -1 having failed.
func _wait_until(what: String, ready: Callable) -> int:
	for n in WAIT_FRAMES:
		if not await _next_frame():
			return -1
		if ready.call():
			return n + 1
	_fail("%s: not within %d frames" % [what, WAIT_FRAMES])
	return -1


## A replay's path in this run's own folder.
func _replay_file(file: String) -> String:
	return _replays.get_current_dir().path_join(file)


func _fail(detail: String) -> bool:
	if _done:
		return false
	_done = true
	var where := ""
	if _main != null and _main.sim != null:
		where = " (seed %d, tick %d, epoch %d)" % [SEED, _main.sim.tick(), _main.sim.epoch()]
	print("TRAFFIC FAIL %s: %s%s" % [_phase, detail, where])
	get_tree().quit(1)
	return false


## The key of the record at offset `i`: the identity's high half shifted up by 32 bits, or'ed with its low half.
static func _key(records: PackedFloat64Array, i: int) -> int:
	return (int(records[i + TrafficView.ID_HIGH]) << 32) | int(records[i + TrafficView.ID_LOW])


## A key's two halves, as sent. (Godot refuses to shift a negative number, and a parked car's key is negative.)
static func _halves(key: int) -> Array[int]:
	var high := (key & 0x7fffffff00000000) >> 32
	if key < 0:
		high |= 0x80000000
	var halves: Array[int] = [high, key & 0xffffffff]
	return halves


static func _name(key: int) -> String:
	var halves := _halves(key)
	return "%08x:%08x" % [halves[0], halves[1]]


## Where the record at offset `i` of this frame's records is, on the ground (x, z).
func _place(key: int) -> Vector2:
	var i: int = _index[key]
	return Vector2(_records[i + TrafficView.X], _records[i + TrafficView.Z])


## Where TrafficView puts a road user of `record`: its centre, half its height above the ground.
static func _record_place(record: PackedFloat64Array) -> Vector3:
	return Vector3(record[TrafficView.X], record[TrafficView.HEIGHT] / 2.0, record[TrafficView.Z])


## A record in the bridge's format (kind 0).
static func _record(high: int, low: int, colour: int, at: Vector2, heading: Vector2, size: Vector3, speed: float,
		braking: bool, indicator: int, parked: bool) -> PackedFloat64Array:
	return PackedFloat64Array([high, low, 0, colour, at.x, at.y, heading.x, heading.y, size.x, size.y, size.z, speed,
			1 if braking else 0, indicator, 1 if parked else 0])


static func _join(records: Array[PackedFloat64Array]) -> PackedFloat64Array:
	var joined := PackedFloat64Array()
	for record in records:
		joined.append_array(record)
	return joined


## Where two lists first differ.
static func _difference(wanted: PackedFloat64Array, shown: PackedFloat64Array) -> String:
	for n in mini(wanted.size(), shown.size()):
		if wanted[n] != shown[n]:
			return "%d and %d numbers; first difference at road user %d, number %d: %s against %s" % [wanted.size(),
					shown.size(), floori(n / float(TrafficView.STRIDE)), n % TrafficView.STRIDE, wanted[n], shown[n]]
	return "%d and %d numbers" % [wanted.size(), shown.size()]


static func _count_boxes(node: Node) -> int:
	var count := 1 if node is VehicleBox else 0
	for child in node.get_children():
		count += _count_boxes(child)
	return count
