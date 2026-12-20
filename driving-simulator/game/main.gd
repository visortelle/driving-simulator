# The game's main scene. Starts the simulation through the SimBridge node (from the Rust library) with the chosen
# exercise, draws the training ground from that exercise (and on the streets the district from its road network),
# the car, the three views, the display and the instrument cluster, maps keyboard and gamepad to the car's controls
# (game/controls.gd), lists the faults, and draws the newest state. The menu (game/menu.gd) leads from Start to a mode
# (data/modes) and a vehicle (data/vehicles) and from Settings to the player's settings (game/settings_menu.gd), and
# Escape pauses a drive. The settings (game/settings.gd) are kept between runs and take effect at once: the graphics and
# sound pages through game/settings_engine.gd, the controls (game/controls_menu.gd) through game/controls.gd, the game
# page here. The driving and the judging happen in the simulation, not here.
#
# Command-line option (after `--`): --screenshots=<folder> saves the menu's four screens and the settings' list and
# pages, the drive's help shown and hidden with a long assignment, and for every exercise a
# picture from above and one from behind the car at its start, pictures of the
# district's lights, signs and map and of two draw distances, one picture per view while driving, and the cluster, into
# the folder; then it asks for full screen and windowed and for vsync off and on, reads each back from the display
# server (with a picture of full screen), and quits. It changes its settings in memory only.
extends Node3D

const Controls = preload("res://controls.gd")
const ControlsMenu = preload("res://controls_menu.gd")
const Texts = preload("res://texts.gd")
const FaultList = preload("res://fault_list.gd")
const Instruments = preload("res://instruments.gd")
const Menu = preload("res://menu.gd")
const UILayout = preload("res://ui_layout.gd")
const Modes = preload("res://modes.gd")
const Settings = preload("res://settings.gd")
const SettingsEngine = preload("res://settings_engine.gd")
const SettingsMenu = preload("res://settings_menu.gd")

## The vehicle of the drive behind the main menu, and of a drive started with no choice (the checks).
const DEFAULT_VEHICLE_FILE := "res://../data/vehicles/sedan.toml"
const RULES_FILE := "res://../data/rules/presets/default.toml"
const EXERCISE_FILE := "res://../data/exercises/%s.toml"
## A mode's road network: its pack, which ./run.sh generates into local/worlds/ from data/worlds/, and the rules
## profile of its country.
const WORLD_FILE := "res://../local/worlds/%s.network"
const PROFILE_FILE := "res://../data/rules/countries/generic-right.toml"
## The top view keeps this vertical span in metres. Its width follows the window's aspect ratio.
const TOP_SIZE := 45.0
const MAP_SIZE := 150.0
const TASK_FONT_SIZE := 19
## The file of the saved replay: in Godot's per-user data folder.
const REPLAY_FILE := "user://replays/last.replay"
## At most this many ticks before a chosen fault (3 s).
const REPLAY_LEAD_TICKS := 180
const TICK_USEC := 1000000.0 / 60.0
const VIEW_NAMES: Array[String] = ["behind", "driver", "top"]
## Switch actions and the press each sends.
const PRESS_ACTIONS := {
	"indicate_left": "indicate_left", "indicate_right": "indicate_right", "hazard": "hazard",
	"lights": "lights", "wipers": "wipers", "ignition": "ignition",
}
## The selector's positions from top to bottom, and the press for each.
const SELECTOR := ["P", "R", "N", "D"]
const SELECTOR_PRESSES := {"P": "park", "R": "reverse", "N": "neutral", "D": "drive"}
## Look actions in the bridge's numbering (1 left shoulder to 5 right shoulder; 0 is ahead).
const LOOK_ACTIONS: Array[String] = ["", "look_left_shoulder", "look_left_mirror", "look_centre_mirror",
		"look_right_mirror", "look_right_shoulder"]
## The driver's head for each look: yaw (positive to the left) and pitch, in degrees. The car is left-hand
## drive: the centre mirror is up and to the right, the right mirror far to the right.
const LOOK_ANGLES: Array[Vector2] = [Vector2(0, 0), Vector2(150, -5), Vector2(55, -8), Vector2(-28, 10),
		Vector2(-62, -8), Vector2(-150, -5)]

## Tests and screenshots set this to {throttle, brake, steer, handbrake} (and optionally look, horn, starter) to
## drive without a player; switches are pressed with `sim.press(name)`.
var autopilot = null
## The SimBridge node, or null when the simulation could not start.
var sim: Node = null
## Why the simulation could not start, or "".
var failure := ""
## The key of the exercise being driven.
var exercise := ""
## The fault list (game/fault_list.gd).
var fault_list: PanelContainer
var texts: RefCounted = Texts.new()
## The modes' description (game/modes.gd). A check may put another in its place.
var modes: RefCounted = Modes.new()
## The folder whose vehicle files the vehicle step lists. A check may point it at a folder of its own.
var vehicles_folder := "res://../data/vehicles"
## Where K saves the drive and P plays it from. A check may point it at a file of its own.
var replay_file := REPLAY_FILE
## The file system path of the vehicle file in use.
var vehicle_file := ProjectSettings.globalize_path(DEFAULT_VEHICLE_FILE)
## The profile shared by the street modes. A check may supply a copy.
var profile_file := ProjectSettings.globalize_path(PROFILE_FILE)
var _practice_rules := false
## The key of the mode being driven.
var mode := ""
## What the last start gave the simulation: the vehicle, exercise and rules files, the road network's pack and the
## rules profile ("" each off the streets), and the seed.
var started_with: Array = []
## The player's settings (game/settings.gd). A check may hand in a store of its own before main enters the tree;
## otherwise main opens the player's file when it is the game (the root's child, no screenshots), and else keeps the
## defaults in memory.
var settings: RefCounted = null
## The controls (game/controls.gd). A check may hand in others before main enters the tree.
var controls: RefCounted = null

var _car: CarModel
var _ground: TrainingGround
## The district, on the streets; null on the training ground.
var _streets: StreetsView
## The other road users, on the streets; null on the training ground.
var _traffic: TrafficView
## The menu (game/menu.gd), and the line with the route's next instruction.
var _menu: PanelContainer
var _instruction: Label
## The route's answer for the state shown, asked once per state.
var _route_next := {"key": "", "distance_m": -1.0}
## Under the menu and shown with it, a dark translucent layer over the whole window: the drive's display steps back.
var _shade: ColorRect
## A finish that came while the pause menu was open, shown by Resume.
var _finish_waiting := false
## The mode chosen on the menu, before its vehicle.
var _chosen_mode := ""
## The row chosen last on each screen of the menu, where the focus returns.
var _last_focus := {}
## Whether the pause menu holds the drive: from the pause menu until Resume, Restart or Main menu, its settings'
## screens included.
var _paused := false
## The settings' side in the engine (game/settings_engine.gd), their screens (game/settings_menu.gd) and the Controls page
## (game/controls_menu.gd).
var _settings_engine: RefCounted
var _settings_menu: RefCounted
var _controls_menu: RefCounted
## The two help entries used on the drive's other lines, and the choice awaiting or playing a replay.
var _take_over := ""
var _list_control := ""
var _watching := {}
var _starter_refusal := false
## The sun, the environment and the keys' help, which settings act on.
var _sun: DirectionalLight3D
var _environment: Environment
var _help: Label
## The description the car's model was built from.
var _car_description: Array = []
## A camera for the screenshot run's pictures of the district.
var _shot_camera: Camera3D
var _cameras: Array[Camera3D] = []
var _view := 0
var _view_before_list := 0
## The open fault list's heading, and the epoch of the timeline its rows come from.
var _list_heading := ""
var _list_epoch := -1
var _list_index := 0
var _list_inputs := ""
var _ui: UILayout
var _hud: Label
var _task: Label
var _goal: Label
var _message: Label
var _stop_sign: Label
## The instrument cluster (game/instruments.gd): speed, the limit, the selector and the lamps.
var _instruments: Control
## Where the driver looks, in words, while they look away from the road.
var _switches: Label
var _driver_camera: Camera3D
## The glide's clock: when the newest state is taken to have come, which is on time when it came within a tick of that.
var _arrived_usec := 0.0
## The last state drawn. A reset can change the epoch before the next tick starts the new attempt.
var _to_epoch := 0
var _attempt_start := 0
var _to_tick := 0
## Ticks to glide across, or zero to hold the new picture until another state arrives.
var _span := 0
var _from := Transform3D.IDENTITY
var _to := Transform3D.IDENTITY
var _shots_folder := ""
var _pictures := {}
## Where the top view looks when not at the car (a fault's place, the screenshot run's view of an exercise).
var _top_focus = null


func _ready() -> void:
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--screenshots="):
			if get_parent() != get_tree().root or arg == "--screenshots=":
				print("SCREENSHOTS FAIL start the main scene with a picture folder")
				get_tree().quit(1)
				return
			_shots_folder = arg.trim_prefix("--screenshots=")
	# The store: one handed in, else the player's file when this is the game, else the defaults in memory. Only the
	# first two put into effect at start what belongs to the whole engine (the window, the frame rate, the volumes), so
	# a check's main and the screenshot run keep what the check or the engine set.
	var global := settings != null or (get_parent() == get_tree().root and _shots_folder == "")
	if settings == null:
		settings = Settings.new(Settings.FILE if global else "")
	var language: String = settings.value("game", "language")
	if language != texts.language and texts.languages().has(language):
		texts = Texts.new(language, texts.file)
	if controls == null:
		controls = Controls.new()
	controls.bind(settings.value(ControlsMenu.PAGE, ControlsMenu.KEY), true)
	_add_light_and_sky()
	_build_hud()
	_settings_engine = SettingsEngine.new(get_window(), _sun, _environment)
	_settings_engine.ui = _ui
	SettingsEngine.make_buses()
	if global:
		_settings_engine.apply_global(settings)
	_settings_engine.apply_own(settings)
	_apply_game_page()
	settings.changed.connect(_on_setting_changed)
	if not ClassDB.class_exists("SimBridge"):
		_ground = TrainingGround.new()
		add_child(_ground)
		_fail("The simulation library did not load: build it with ./run.sh (see README.md).")
		return
	sim = ClassDB.instantiate("SimBridge")
	add_child(sim)
	if modes.all().is_empty():
		_fail("No mode to drive: data/modes/modes.csv lists none.")
		sim = null
		return
	# The first mode's first exercise runs behind the main menu, a drive to look at; the menu or a key starts another.
	mode = modes.all()[0]["key"]
	if not start_exercise(modes.all()[0]["first"]):
		return
	if _shots_folder == "":
		_open_main_menu()
	_build_cameras()
	if _shots_folder != "":
		get_tree().quit(0 if await _take_screenshots() else 1)


## Starts the exercise with the key `key` afresh (a new simulation, a new recording) with the vehicle in use, and draws
## its ground; from the file `exercise_file` when one is given (a check's own copy of an exercise), else from the
## exercise's file. Its mode is the one being driven if that lists it, else the first mode that does; the mode's world
## is the road network driven on. Returns false, with the reason shown, when it could not start.
func start_exercise(key: String, exercise_file := "") -> bool:
	var chosen: Dictionary = modes.get_mode(mode)
	if not chosen.get("exercises", PackedStringArray()).has(key):
		chosen = modes.mode_of(key)
	if chosen.is_empty():
		_fail("No mode in data/modes/modes.csv lists the exercise \"%s\"." % key)
		return false
	var file := exercise_file if exercise_file != "" else EXERCISE_FILE % key
	var files := [vehicle_file, ProjectSettings.globalize_path(file), ProjectSettings.globalize_path(RULES_FILE)]
	var world := ""
	var profile := ""
	if chosen["world"] != "":
		world = ProjectSettings.globalize_path(WORLD_FILE % chosen["world"])
		profile = profile_file
	var error: String
	if world != "":
		error = sim.start_world(files[0], files[1], files[2], world, profile, 1)
	else:
		error = sim.start(files[0], files[1], files[2], 1)
	if error != "":
		_menu.close()
		_fail(error)
		sim = null
		return false
	mode = chosen["key"]
	started_with = [files[0], files[1], files[2], world, profile, 1]
	_practice_rules = _is_practice_profile(profile)
	_finish_waiting = false
	_paused = false
	exercise = key
	_menu.close()
	if _ground != null:
		_ground.queue_free()
	if _streets != null:
		_streets.queue_free()
		_streets = null
	if _traffic != null:
		_traffic.queue_free()
		_traffic = null
	if world != "":
		_streets = StreetsView.new()
		_streets.build(sim)
		add_child(_streets)
		_traffic = TrafficView.new()
		add_child(_traffic)
	if _cameras.size() > 2:
		_cameras[2].size = MAP_SIZE if _streets != null else TOP_SIZE
	_ground = TrainingGround.new()
	# The exercise comes from the simulation, which judges it.
	var geometry := {"cones": sim.cones()}
	for kind in ["lines", "markings", "parked_cars", "bay", "kerb", "stop_line", "stop_zone", "finish"]:
		geometry[kind] = sim.exercise_rects(kind)
	_ground.exercise = geometry
	add_child(_ground)
	# The car's model fits the vehicle; it is shown again, at the new start, with the first state.
	_match_car_model()
	_car.visible = false
	_to_epoch = sim.epoch()
	_to_tick = sim.tick()
	_route_next = {"key": "", "distance_m": -1.0}
	_show_instruction()
	_close_fault_list()
	# The view the drive starts in, by the settings (keep leaves it as it was).
	if not _cameras.is_empty():
		_set_view(_start_view(_view))
	_stop_sign.visible = false
	_say("")
	_name_keys()
	_goal.text = texts.text("exercise.%s.goal" % key)
	return true


## Keep the model while the drawing, eye and mirrors match, even if the name or class changes.
## Transfer the camera to the new eye and keep the view before freeing the previous model.
func _match_car_model() -> void:
	var description := [sim.vehicle_parts(), sim.vehicle_axles(), sim.vehicle_lamps(), sim.driver_eye(),
			sim.vehicle_mirrors()]
	if _car != null and description == _car_description:
		return
	var model := CarModel.new()
	model.build(description[0], description[1], description[2])
	model.visible = false
	add_child(model)
	if _car != null:
		if _driver_camera != null:
			_driver_camera.reparent(model, false)
			_driver_camera.position = description[3]
		_car.queue_free()
	_car = model
	_car_description = description
	if not _cameras.is_empty():
		_set_view(_view)


func _physics_process(_delta: float) -> void:
	if sim == null:
		return
	# Nothing from the player reaches the car while the menu is open (a scripted driver still does).
	var held := _read_controls() if autopilot != null or not _menu.visible else {"throttle": 0.0,
			"brake": 0.0, "steer": 0.0, "handbrake": false}
	sim.send_input(held.throttle, held.brake, held.steer, held.handbrake, held.get("horn", false),
			held.get("look", 0), held.get("starter", false))


func _process(delta: float) -> void:
	if sim == null:
		return
	var newer: bool = sim.poll()
	# Saving a replay can already have read the answer, leaving nothing for this poll.
	var epoch: int = sim.epoch()
	var tick: int = sim.tick()
	var jump := false
	if newer or epoch != _to_epoch or tick != _to_tick:
		var started_at: int = sim.attempt_started_at()
		_from = _to
		_to = _state_transform()
		jump = not _car.visible or epoch != _to_epoch or started_at != _attempt_start \
				or _from.origin.distance_to(_to.origin) > 5.0
		if epoch != _to_epoch:
			_show_watching()
		_to_epoch = epoch
		_attempt_start = started_at
		# The glide's clock moves on by the ticks that came, instead of starting again at the frame that polled them:
		# a state polled a frame late is drawn as far along as if it had come on time, so nothing stands still for
		# that frame (T-2100, B2 at 120 frames per second). The clock starts again at this frame when it would be
		# after now, or a tick or more before it: the first state, a pause, a stall, a replay sought back.
		var now := float(Time.get_ticks_usec())
		_span = 0 if jump else maxi(tick - _to_tick, 1)
		var on_time := _arrived_usec + _span * TICK_USEC
		_arrived_usec = on_time if not jump and tick > _to_tick and on_time <= now and on_time > now - TICK_USEC else now
		_to_tick = tick
		_car.visible = true
		for i in _car.wheel_count():
			_car.set_wheel(i, sim.wheel_center(i), sim.wheel_steer(i), sim.wheel_spin(i))
		if _streets != null:
			_streets.update_lights(sim)
		if _traffic != null:
			_traffic.update(sim)
		_route_next = sim.route_next()
		_show_instruction()
	# Every frame, not only when a new state came: a refused change releases the events that waited for its answer
	# with no new state (review of slice 2, round 7, F1).
	for event: String in sim.take_events():
		_on_event(event)
	# A change of the timeline under an open list (a replay asked for, then Tab before its answer) changes what its
	# rows point at: they are filled again from the state now shown (round 7, F2).
	if fault_list.visible and epoch != _list_epoch:
		_fill_fault_list()
	# A tick before the newest state when it came, then on at the simulation's pace: the glide crosses the last of the
	# `_span` ticks between the two states as the next state is due.
	var alpha := 1.0
	if _span == 0:
		_car.transform = _to
	else:
		alpha = clampf((_span - 1 + (Time.get_ticks_usec() - _arrived_usec) / TICK_USEC) / _span, 0.0, 1.0)
		_car.transform = _from.interpolate_with(_to, alpha)
	if _traffic != null:
		_traffic.glide(alpha)
	_show_switches(jump)
	# STOP follows the state on screen (the signal given, the exercise not finished), so a replay or take-over
	# that jumps in time shows it exactly when it applies.
	_stop_sign.visible = sim.stop_signal_at() >= 0 and sim.finished_at() < 0
	_follow(delta, jump)
	_instruments.show_state(sim)
	_hud.text = texts.text("drive.tick") % tick
	var replay_end: int = sim.replay_end()
	if replay_end >= 0:
		_hud.text += "   " + texts.text("drive.replay") % [(tick - sim.replay_start()) / 60.0,
			(replay_end - sim.replay_start()) / 60.0, _take_over]
	var state: String = texts.text("drive.finished" if sim.finished_at() >= 0 else "drive.driving")
	# The exercise's number key, where its mode has several.
	var exercises: PackedStringArray = modes.get_mode(mode).get("exercises", PackedStringArray())
	var number := "%d. " % exercises.find(exercise) if exercises.size() > 1 else ""
	var rules: String = texts.text("drive.practice_rules" if _practice_rules else "drive.rules") % sim.rules_id()
	var task: String = texts.text("drive.task") % [number, texts.text("exercise.%s.name" % exercise), state,
			sim.fault_count(), _list_control, rules]
	if task != _task.text:
		_task.text = task
		_ui.invalidate()
	# The top camera looks straight down at the selected pin. Its extent scales with the map.
	var pin := Rect2()
	if fault_list.visible and _top_focus != null and not _cameras.is_empty():
		var top := _cameras[2]
		var radius := get_viewport().get_visible_rect().size.y * 0.25 / top.size
		pin = Rect2(top.unproject_position(_top_focus), Vector2.ZERO).grow(radius)
	_ui.place(pin)
	var problem: String = sim.take_error()
	if problem != "":
		_say(problem)
	if not sim.is_running():
		_fail(problem if problem != "" else "The simulation stopped.")
		sim = null


func _on_event(event: String) -> void:
	var parts := event.split(":")
	match parts[0]:
		"Reset":
			_say(texts.text("drive.reset"))
			_close_fault_list()
		"StarterRefused":
			_say(texts.text("drive.starter_refused." + parts[1]), true)
		"EngineStarted":
			if _starter_refusal:
				_say("")
		"SelectorRefused":
			_say(texts.text("drive.selector_refused"))
		"SelectorMoved":
			_say("")
		"Fault":
			_say(texts.text("fault.%s.what" % parts[1]))
		"Finished":
			# Under the pause menu, and the settings opened from it, the finish waits for Resume, which shows it: one
			# owner of the screen at a time.
			if _paused:
				_finish_waiting = true
			else:
				_open_fault_list(texts.text("drive.list_finished"))


## While the fault list is open, the commands that serve it act before the focused list sees their input: the window
## takes Tab to move the focus, finds no other control, and the game would never see the key.
func _input(event: InputEvent) -> void:
	if fault_list.visible and not _menu.visible and controls.list_command(event):
		_unhandled_input(event)
		get_viewport().set_input_as_handled()


func _unhandled_input(event: InputEvent) -> void:
	if event.is_action_pressed("change_view") and not _cameras.is_empty():
		_set_view((_view + 1) % _cameras.size())
	if sim == null:
		return
	# Escape or the gamepad's Back in a drive (an open menu takes them first): one step back, so the fault list
	# closes if it is open, and otherwise the pause menu opens.
	if event.is_action_pressed("back"):
		if fault_list.visible:
			_close_fault_list()
		else:
			_open_pause()
		return
	# In a mode with several exercises, the number keys start them by their place in its list.
	if event is InputEventKey and event.is_action_pressed("exercise_number"):
		var exercises: PackedStringArray = modes.get_mode(mode).get("exercises", PackedStringArray())
		var number: int = event.physical_keycode - KEY_0
		if exercises.size() > 1 and number >= 0 and number < exercises.size():
			start_exercise(exercises[number])
			return
	if event.is_action_pressed("fault_list"):
		if fault_list.visible:
			_close_fault_list()
		else:
			_open_fault_list(texts.text("drive.so_far"))
		return
	for action: String in PRESS_ACTIONS:
		if event.is_action_pressed(action):
			sim.press(PRESS_ACTIONS[action])
	for step: int in [-1, 1]:
		if event.is_action_pressed("selector_up" if step < 0 else "selector_down"):
			var wanted := SELECTOR.find(sim.selector()) + step
			if wanted >= 0 and wanted < SELECTOR.size():
				sim.press(SELECTOR_PRESSES[SELECTOR[wanted]])
	# Restarting, playing the saved replay and taking over close the fault list first, which lets the paused
	# drive run again.
	if event.is_action_pressed("reset"):
		_restart()
	elif event.is_action_pressed("save_replay"):
		var file := ProjectSettings.globalize_path(replay_file)
		var error: String = sim.save_replay(file)
		_say(error if error != "" else texts.text("drive.saved").format({"file": file}))
	elif event.is_action_pressed("play_replay"):
		_close_fault_list()
		var error: String = sim.play_replay(ProjectSettings.globalize_path(replay_file))
		_say(error if error != "" else texts.text("drive.playing"))
	elif event.is_action_pressed("take_over"):
		_close_fault_list()
		sim.take_over()
		_say(texts.text("drive.taken").format({"tick": sim.tick()}))


## Opens the fault list under `heading`: the drive pauses, the view goes to the map above the selected fault,
## and pins mark every fault's place.
func _open_fault_list(heading: String) -> void:
	sim.pause()
	_list_heading = heading
	_fill_fault_list()
	if not fault_list.visible:
		return
	_view_before_list = _view
	if not _cameras.is_empty():
		_set_view(2)
	_on_fault_selected(0)


## Fills the list from the state shown, and marks the faults' places.
func _fill_fault_list() -> void:
	_list_epoch = sim.epoch()
	fault_list.open(sim, texts, "%s: %s" % [_list_heading, texts.text("exercise.%s.name" % exercise)])
	_on_fault_selected(0)


func _close_fault_list() -> void:
	if fault_list == null or not fault_list.visible:
		return
	fault_list.close()
	_top_focus = null
	if _ground != null:
		_ground.show_marks([], [], -1)
	if not _cameras.is_empty():
		_set_view(_view_before_list)
	# Under the pause menu, and the settings opened from it, the drive stays paused: the menu resumes it when it closes.
	if sim != null and not _paused:
		sim.resume()


## A new attempt (Backspace, or Restart in the pause menu). The fault list closes first, which lets a paused drive
## run again unless the pause menu is open.
func _restart() -> void:
	_close_fault_list()
	sim.reset()


func _on_fault_selected(index: int) -> void:
	_list_index = index
	_show_list_hint()
	var places: Array[Vector2] = []
	var colors: Array[Color] = []
	for i in sim.fault_count():
		places.append(sim.fault_position(i))
		colors.append(FaultList.TIER_COLORS.get(sim.fault_tier(i), Color.BLACK))
	_ground.show_marks(places, colors, index)
	if index < places.size():
		_top_focus = Vector3(places[index].x, 0.0, places[index].y)
	else:
		_top_focus = null


func _requested_start(moment: int) -> int:
	return maxi(moment - REPLAY_LEAD_TICKS, sim.attempt_started_at())


func _lead_seconds(ticks: int) -> String:
	return String.num(ticks / 60.0, 2).trim_suffix(".0")


## Only a replay tells us its first tick. During live driving we cannot promise a duration.
func _show_list_hint() -> void:
	var watch := ""
	if fault_list.visible and _list_index < sim.fault_count():
		var moment: int = sim.fault_tick(_list_index)
		var first: int = sim.replay_start()
		var lead := moment - maxi(_requested_start(moment), first)
		var key := "drive.watch"
		if first < 0:
			key = "drive.watch_live"
		elif lead < 0:
			key = "drive.watch_gone"
		elif lead == 0:
			key = "drive.watch_at"
		watch = texts.text(key).format({"seconds": _lead_seconds(lead), "choose": controls.key_text("ui_accept", texts)})
	fault_list.set_hint(texts.text("drive.hint").format({"up": controls.key_text("ui_up", texts),
			"down": controls.key_text("ui_down", texts), "watch": watch,
			"take_over": _take_over, "fault_list": _list_inputs}))


func _on_fault_chosen(index: int) -> void:
	var moment: int = sim.fault_tick(index)
	var tick := _requested_start(moment)
	_say("")
	_watching = {"fault": "fault.%s.what" % sim.fault_kind(index), "moment": moment,
			"requested": tick, "epoch": _list_epoch + 1}
	_close_fault_list()
	# The row belongs to the drive the list was filled from: the server refuses it if that changed meanwhile
	# (review of slice 3, round 5, F2). The server plays from the first tick it still holds when `tick` lies
	# before it, and refuses a fault it no longer holds in plain words (T-2251).
	sim.play_moment(tick, moment, _list_epoch)


## Wait for the accepted replay. Its recording may start later than requested, and the newest tick may
## already be past the first frame of the jump.
func _show_watching() -> void:
	if _watching.is_empty() or sim.epoch() != _watching.epoch or sim.replay_start() < 0:
		return
	var lead: int = _watching.moment - maxi(_watching.requested, sim.replay_start())
	_message.text = texts.text("drive.watching_at" if lead == 0 else "drive.watching").format({
			"seconds": _lead_seconds(lead), "fault": texts.text(_watching.fault), "take_over": _take_over})


## Neither rebinding a replay hint nor starting the engine should overwrite a newer message.
func _say(words: String, starter_refusal := false) -> void:
	_watching.clear()
	_starter_refusal = starter_refusal
	_message.text = words


func _state_transform() -> Transform3D:
	return Transform3D(Basis(sim.car_rotation()), sim.car_position())


## The driver's held controls from the input map's actions (game/controls.gd): the keys, and every gamepad's buttons,
## sticks and triggers; or the autopilot.
func _read_controls() -> Dictionary:
	if autopilot != null:
		return autopilot
	var look := 0
	for i in range(1, LOOK_ACTIONS.size()):
		if Input.is_action_pressed(LOOK_ACTIONS[i]):
			look = i
	# The stick the driver looks with, with no dead zone: left or right for the side mirrors, further back (down) for the
	# shoulders, up for the centre mirror.
	var gaze := Vector2(
			Input.get_action_raw_strength("look_stick_right") - Input.get_action_raw_strength("look_stick_left"),
			Input.get_action_raw_strength("look_stick_back") - Input.get_action_raw_strength("look_stick_up"))
	if gaze.length() > 0.6:
		if gaze.y < -0.6:
			look = 3
		elif gaze.x < 0.0:
			look = 1 if gaze.y > 0.4 else 2
		else:
			look = 5 if gaze.y > 0.4 else 4
	return {"throttle": Input.get_action_strength("accelerate"), "brake": Input.get_action_strength("brake"),
			"steer": Input.get_axis("steer_left", "steer_right"), "handbrake": Input.is_action_pressed("handbrake"),
			"horn": Input.is_action_pressed("horn"), "look": look, "starter": Input.is_action_pressed("starter")}


## Shows the switches as the simulation holds them on the car (its lamps flash with its tick; the cluster shows
## them on the dashboard), where the driver looks in words, and the driver's head turned toward the look.
func _show_switches(jump: bool) -> void:
	var indicator: String = sim.indicator()
	var flash: bool = sim.flash_on()
	var left: bool = flash and (sim.hazard() or indicator == "left")
	var right: bool = flash and (sim.hazard() or indicator == "right")
	var look: int = sim.look()
	_switches.text = "" if look == 0 else "looking: " + LOOK_ACTIONS[look].trim_prefix("look_").replace("_", " ")
	_car.set_lamps(sim.lights(), sim.brake_lamps(), sim.selector() == "R", left, right)
	if _driver_camera != null:
		var angles := LOOK_ANGLES[look]
		var wanted := Vector3(deg_to_rad(angles.y), deg_to_rad(angles.x), 0.0)
		if jump:
			_driver_camera.rotation = wanted
			return
		var blend := 1.0 - exp(-get_process_delta_time() * 12.0)
		_driver_camera.rotation = Vector3(lerp_angle(_driver_camera.rotation.x, wanted.x, blend),
				lerp_angle(_driver_camera.rotation.y, wanted.y, blend), 0.0)


## Build the help and the shorter hints together when a drive starts or the controls or language change.
func _name_keys() -> void:
	var entries := PackedStringArray()
	_list_inputs = ""
	var group := ""
	for row: Dictionary in controls.actions():
		var action: String = row.action
		if action.begins_with("ui_"):
			continue
		var inputs: Array = controls.input_names(action)
		if action == "exercise_number":
			var count: int = mini(inputs.size(), modes.get_mode(mode).exercises.size())
			if count > 1:
				entries.append(texts.text("drive.exercises").format({"free": inputs[0], "first": inputs[1],
						"last": inputs[count - 1]}))
			continue
		# Multiple inputs read as on the Controls page. A lone input needs no empty slot beside it.
		var names: String = controls.input_text(action, texts) if inputs.size() > 1 \
				else controls.key_text(action, texts).replace(" ", "\u00a0")
		var entry: String = texts.text("drive.control").format({"action": texts.text("control." + action),
				"inputs": names})
		if row.group == "looks" and group != row.group:
			entries.append(texts.text("drive.hold"))
		group = row.group
		entries.append(entry)
		match action:
			"selector_down":
				entries.append(texts.text("drive.selector"))
			"change_view":
				if _streets != null:
					entries.append(texts.text("drive.map"))
			"take_over":
				_take_over = entry
			"fault_list":
				_list_control = entry
				_list_inputs = names
	_help.text = "   ".join(entries)
	_ui.invalidate()
	_show_list_hint()
	_show_watching()


func _build_cameras() -> void:
	var behind := Camera3D.new()
	behind.fov = 70.0
	behind.far = 3000.0
	add_child(behind)
	behind.set_cull_mask_value(StreetsView.MAP_LAYER, false)
	var driver := Camera3D.new()
	driver.fov = 75.0
	driver.near = 0.05
	driver.far = 3000.0
	driver.set_cull_mask_value(StreetsView.MAP_LAYER, false)
	# The driver's eyes, where the vehicle's file puts them. The glass around them is not drawn; the bonnet ahead is.
	driver.position = sim.driver_eye()
	driver.set_cull_mask_value(CarModel.CABIN_LAYER, false)
	_car.add_child(driver)
	_driver_camera = driver
	var top := Camera3D.new()
	top.projection = Camera3D.PROJECTION_ORTHOGONAL
	top.size = MAP_SIZE if _streets != null else TOP_SIZE
	top.far = 500.0
	top.rotation = Vector3(-PI / 2.0, 0.0, 0.0)
	add_child(top)
	_cameras = [behind, driver, top]
	# The draw distance is the far plane of the two cameras that look ahead; the top view keeps its own.
	var ahead: Array[Camera3D] = [behind, driver]
	_settings_engine.cameras = ahead
	_settings_engine.apply("graphics", "draw_distance", settings.value("graphics", "draw_distance"))
	_set_view(_start_view(0))
	_follow(1.0)


func _set_view(index: int) -> void:
	_view = index
	_cameras[index].current = true


## Moves the free cameras with the car: the chase camera trails behind (by the car's heading only, so the
## body's pitch and roll do not shake it), the top camera stays above.
func _follow(delta: float, jump := false) -> void:
	if _cameras.is_empty():
		return
	var car_position := _car.global_position
	var forward := -_car.global_basis.z
	forward.y = 0.0
	if forward.length() > 0.01:
		forward = forward.normalized()
	var behind := _cameras[0]
	var wanted := car_position - forward * 7.0 + Vector3.UP * 2.6
	behind.global_position = wanted if jump else behind.global_position.lerp(wanted, 1.0 - exp(-delta * 5.0))
	behind.look_at(car_position + Vector3.UP * 0.8)
	var focus: Vector3 = car_position if _top_focus == null else _top_focus
	_cameras[2].global_position = focus + Vector3.UP * 60.0


func _add_light_and_sky() -> void:
	var sun := DirectionalLight3D.new()
	sun.rotation_degrees = Vector3(-50.0, -35.0, 0.0)
	sun.light_energy = 1.2
	sun.shadow_enabled = true
	sun.directional_shadow_max_distance = 150.0
	add_child(sun)
	_sun = sun
	var environment := Environment.new()
	environment.background_mode = Environment.BG_COLOR
	environment.background_color = Color("#dfe6ed")
	environment.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	environment.ambient_light_color = Color("#e9eef3")
	environment.ambient_light_energy = 0.4
	environment.tonemap_mode = Environment.TONE_MAPPER_FILMIC
	environment.ssao_enabled = true
	environment.fog_enabled = true
	environment.fog_light_color = Color("#dfe6ed")
	environment.fog_density = 0.002
	var world := WorldEnvironment.new()
	world.environment = environment
	add_child(world)
	_environment = environment


func _build_hud() -> void:
	var canvas := CanvasLayer.new()
	add_child(canvas)
	_ui = UILayout.new()
	canvas.add_child(_ui)
	_hud = _label(_ui, 28, Color("#20252b"))
	_task = _label(_ui, TASK_FONT_SIZE, Color("#20252b"))
	_goal = _label(_ui, 16, Color("#40474f"))
	_message = _label(_ui, 19, Color("#c0392b"))
	_switches = _label(_ui, 17, Color("#20252b"))
	if _instruments == null:
		_instruments = Instruments.new()
	_ui.add_child(_instruments)
	_help = _label(_ui, 14, Color("#40474f"))
	_stop_sign = _label(_ui, 96, Color("#e8412c"))
	_stop_sign.text = "STOP"
	_stop_sign.visible = false
	_instruction = _label(_ui, 24, Color("#1d4fa8"))
	fault_list = FaultList.new()
	fault_list.selected.connect(_on_fault_selected)
	fault_list.chosen.connect(_on_fault_chosen)
	_ui.add_child(fault_list)
	# Drawn after the drive's display and before the menu, and shown exactly while the menu is: behind every screen of
	# it, the pause menu's too, the drive's texts and instruments step back, and the 3D picture shows through.
	_shade = ColorRect.new()
	_shade.color = Color(0, 0, 0, 0.6)
	_shade.set_anchors_preset(Control.PRESET_FULL_RECT)
	_shade.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_shade.visible = false
	_ui.add_child(_shade)
	_menu = Menu.new()
	_menu.chosen.connect(_on_menu_chosen)
	_menu.back.connect(_on_menu_back)
	_menu.visibility_changed.connect(func() -> void: _shade.visible = _menu.visible)
	_menu.set_keys_line(texts.text("menu.keys"))
	_ui.add_child(_menu)
	_ui.bind([_hud, _task, _goal, _message, _switches, _instruction], _help, _instruments, _stop_sign, fault_list, _menu)
	_menu.stepped.connect(_on_menu_stepped)
	_settings_menu = SettingsMenu.new(settings, texts, _menu)
	_settings_menu.closed.connect(_on_settings_closed)
	_controls_menu = ControlsMenu.new(settings, texts, _menu, controls)
	_controls_menu.message = _settings_menu.message_text
	_settings_menu.add_screen("bindings", _controls_menu)


## The main menu: Start, Settings and Quit, with the settings' message under them when there is one.
func _open_main_menu() -> void:
	var rows: Array[Dictionary] = [_row("start", "menu.start"), _row("settings", "menu.settings"),
			_row("quit", "menu.quit")]
	_menu.open("main", texts.text("menu.title"), rows, _last_focus.get("main", ""), _settings_menu.message_text())


## The mode picker's rows, from the modes' description in its order: id (the mode's key), title and detail. A mode
## whose first exercise has other drivers on the road says so in its title, as the exercise file says (read by the
## bridge, from the file the simulation starts from).
func mode_rows() -> Array[Dictionary]:
	var rows: Array[Dictionary] = []
	for each: Dictionary in modes.all():
		var title: String = texts.text(each["title"])
		if sim.exercise_has_traffic(ProjectSettings.globalize_path(EXERCISE_FILE % each["first"])):
			title = texts.text("menu.mode.in_traffic").format({"title": title})
		rows.append({"id": each["key"], "title": title, "detail": texts.text(each["description"])})
	return rows


## Read only the profile's opening comment. Grade C alone can also mean a tuned value.
func _is_practice_profile(profile: String) -> bool:
	if profile == "":
		return false
	var file := FileAccess.open(profile, FileAccess.READ)
	if file == null:
		return false
	var estimated := false
	var placeholder := false
	while not file.eof_reached():
		var line := file.get_line().strip_edges()
		if line == "":
			continue
		if not line.begins_with("#"):
			break
		match line.trim_prefix("#").strip_edges():
			"Grade: C": estimated = true
			"Description: placeholder": placeholder = true
	return estimated and placeholder


func _open_mode_menu() -> void:
	var rows := mode_rows()
	rows.append(_row("back", "menu.back"))
	var note: String = texts.text("menu.mode.practice") if _is_practice_profile(profile_file) else ""
	_menu.open("mode", texts.text("menu.mode.heading"), rows, _last_focus.get("mode", ""), note)


## The vehicle step: one row per file of `vehicles_folder` that the simulation's parser accepts, asked for each time
## the step opens; a file it refuses is left out and named in the game's log.
func _open_vehicle_menu() -> void:
	var rows: Array[Dictionary] = []
	for entry: Dictionary in sim.vehicle_files(ProjectSettings.globalize_path(vehicles_folder)):
		if entry["error"] != "":
			push_warning("%s: %s" % [entry["file"], entry["error"]])
			continue
		var numbers := {"mass": "%d" % roundi(entry["mass_kg"]), "wheelbase": "%.2f" % entry["wheelbase_m"],
				"power": "%d" % roundi(entry["power_kw"]), "drive": texts.text("menu.vehicle.drive." + entry["drive"])}
		rows.append({"id": entry["file"], "title": entry["name"],
				"detail": texts.text("menu.vehicle.numbers").format(numbers)})
	var note: String = "" if not rows.is_empty() else texts.text("menu.vehicle.none")
	rows.append(_row("back", "menu.back"))
	_menu.open("vehicle", texts.text("menu.vehicle.heading"), rows, _last_focus.get("vehicle", ""), note)


## The pause menu, on the row `focus`; the simulation pauses first, and stays paused (`_paused`) until Resume, Restart
## or Main menu, through the settings' screens too.
func _open_pause(focus := "resume") -> void:
	sim.pause()
	_paused = true
	var rows: Array[Dictionary] = [_row("resume", "menu.pause.resume"), _row("restart", "menu.pause.restart"),
			_row("settings", "menu.settings"), _row("main", "menu.pause.main")]
	_menu.open("pause", texts.text("menu.pause.heading"), rows, focus)


func _row(id: String, key: String) -> Dictionary:
	return {"id": id, "title": texts.text(key), "detail": ""}


func _on_menu_chosen(id: String) -> void:
	var screen: String = _menu.screen
	if _settings_menu.owns(screen):
		_settings_menu.chosen(id)
		return
	if screen in ["main", "mode", "vehicle"] and id != "back":
		_last_focus[screen] = id
	match screen:
		"main":
			if id == "start":
				_open_mode_menu()
			elif id == "settings":
				_settings_menu.open_list()
			elif id == "quit":
				get_tree().quit()
		"mode":
			if id == "back":
				_open_main_menu()
			else:
				_chosen_mode = id
				_open_vehicle_menu()
		"vehicle":
			if id == "back":
				_open_mode_menu()
			else:
				vehicle_file = id
				mode = _chosen_mode
				start_exercise(modes.get_mode(mode)["first"])
		"pause":
			match id:
				"resume":
					_resume()
				"restart":
					# The server gets the reset before the resume.
					_finish_waiting = false
					_restart()
					_paused = false
					_menu.close()
					sim.resume()
				"settings":
					_settings_menu.open_list()
				"main":
					_to_main_menu()


## Escape or the gamepad's Back on the menu: one step back; on the pause menu, Resume.
func _on_menu_back() -> void:
	if _settings_menu.owns(_menu.screen):
		_settings_menu.back()
		return
	match _menu.screen:
		"mode":
			_open_main_menu()
		"vehicle":
			_open_mode_menu()
		"pause":
			_resume()


## Closes the pause menu. A finish that came meanwhile shows now, the drive still paused under its list; otherwise the
## drive runs on.
func _resume() -> void:
	_paused = false
	_menu.close()
	if _finish_waiting:
		_finish_waiting = false
		_open_fault_list(texts.text("drive.list_finished"))
	else:
		sim.resume()


## Ends the drive: the default vehicle and the first mode's first exercise run behind the main menu, as at start-up.
func _to_main_menu() -> void:
	_finish_waiting = false
	vehicle_file = ProjectSettings.globalize_path(DEFAULT_VEHICLE_FILE)
	mode = modes.all()[0]["key"]
	if start_exercise(modes.all()[0]["first"]):
		_open_main_menu()


## Left or Right on a row of the menu: a setting's step, on the settings' screens.
func _on_menu_stepped(id: String, step: int) -> void:
	if _settings_menu.owns(_menu.screen):
		_settings_menu.stepped(id, step)


## The settings' list was left: back to the pause menu when it holds a drive, else to the main menu; on Settings.
func _on_settings_closed() -> void:
	if _paused:
		_open_pause("settings")
	else:
		_last_focus["main"] = "settings"
		_open_main_menu()


## A setting changed (game/settings.gd): the game page acts here, the controls in the input map, the graphics and sound
## pages in the engine.
func _on_setting_changed(page: String, key: String) -> void:
	if page == "game":
		_apply_game_page()
	elif page == ControlsMenu.PAGE:
		controls.bind(settings.value(page, key))
		_name_keys()
	else:
		_settings_engine.apply(page, key, settings.value(page, key))


## The game page in effect: the language (the texts made again, with the line of keys and an open settings' screen),
## the unit of speed (the cluster and every {kmh:N} in the texts) and the helps shown. The start view acts when a drive
## starts (start_exercise).
func _apply_game_page() -> void:
	var language: String = settings.value("game", "language")
	var relabel: bool = language != texts.language and texts.languages().has(language)
	if relabel:
		texts = Texts.new(language, texts.file)
		_menu.set_keys_line(texts.text("menu.keys"))
		_settings_menu.texts = texts
		_controls_menu.texts = texts
		_name_keys()
		_show_instruction()
	var unit: String = settings.value("game", "units")
	texts.set_units(unit)
	_instruments.unit = unit
	_instruments.unit_name = texts.text("settings.game.units." + unit)
	_instruments.queue_redraw()
	if exercise != "":
		_goal.text = texts.text("exercise.%s.goal" % exercise)
	_goal.visible = settings.value("game", "show_goal")
	_switches.visible = settings.value("game", "show_look")
	_help.visible = settings.value("game", "show_keys")
	if relabel and _settings_menu.owns(_menu.screen):
		_settings_menu.reopen()


## The view a new drive starts in, by the settings: behind, the driver's or from above; keep gives `current`.
func _start_view(current: int) -> int:
	var wanted := VIEW_NAMES.find(settings.value("game", "start_view"))
	return wanted if wanted >= 0 else current


## The route's next instruction, in words, with how far ahead it is; nothing off a route.
func _show_instruction() -> void:
	var key: String = _route_next["key"]
	_instruction.visible = key != ""
	if key == "":
		return
	var distance: float = _route_next["distance_m"]
	var words: String = texts.text(key)
	_instruction.text = words if distance < 0.0 else "%s   (%d m)" % [words, roundi(distance)]


func _label(parent: Node, size: int, color: Color) -> Label:
	var label := Label.new()
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	var look := LabelSettings.new()
	look.font_size = size
	look.line_spacing = 0
	look.font_color = color
	look.outline_size = 6
	look.outline_color = Color("#ffffffcc")
	label.label_settings = look
	parent.add_child(label)
	return label


func _fail(reason: String) -> void:
	if failure == "":
		push_error(reason)
	failure = reason
	_say(reason)
	if _shots_folder != "":
		print("SCREENSHOTS FAIL the simulation stopped")
		get_tree().quit(1)


## For scripted live drives only. Keep the brake on until the caller asks to move.
func start_engine() -> bool:
	autopilot = {"throttle": 0.0, "brake": 1.0, "steer": 0.0, "handbrake": false}
	for frame in 600:
		if sim == null or sim.replay_start() >= 0:
			break
		if sim.engine_phase() == "running":
			autopilot.erase("starter")
			return true
		if sim.tick() > 0 and not autopilot.has("starter"):
			if not sim.ignition():
				sim.press("ignition")
			autopilot.starter = true
		await get_tree().physics_frame
	autopilot.erase("starter")
	push_error("scripted drive lost the live simulation or timed out starting the engine")
	return false


## Hold the brake, start the engine and wait for the simulation to show D.
func drive_off() -> void:
	if not await start_engine():
		get_tree().quit(1)
		return
	sim.press("drive")
	while sim != null and sim.selector() != "D":
		await get_tree().physics_frame


## The screenshot run: the menu's main screen, modes and vehicles; the tests' vehicle of three axles from its side and
## its rear; every exercise from above and from behind the car at its start, with the pause menu over the first; the
## district's lights, stop sign and map; then, in the first exercise, a short drive and one picture per view; then
## checks the window settings and saves the manifest.
func _take_screenshots() -> bool:
	print("SCREENSHOTS START")
	if not DirAccess.dir_exists_absolute(_shots_folder) and DirAccess.make_dir_recursive_absolute(_shots_folder) != OK:
		return _picture_failed("could not create the folder for menu-main.png")
	replay_file = _shots_folder.path_join("test.replay")
	while sim.tick() == 0:
		await get_tree().process_frame
	if DisplayServer.get_name() == "headless":
		return _picture_failed("the first picture needs a window")
	_open_main_menu()
	if not await _save_picture("menu-main.png"):
		return false
	_open_mode_menu()
	if not await _save_picture("menu-modes.png"):
		return false
	_open_vehicle_menu()
	if not await _save_picture("menu-vehicles.png"):
		return false
	_settings_menu.open_list()
	if not await _save_picture("menu-settings.png"):
		return false
	for page: String in settings.pages():
		_settings_menu.open_page(page)
		if not await _save_picture("menu-settings-%s.png" % page):
			return false
	# The Controls page further: its end; a control that listens, and the horn's key refused to it.
	_settings_menu.open_page("controls", "back")
	if not await _save_picture("menu-settings-controls-end.png"):
		return false
	_settings_menu.open_page("controls")
	_settings_menu.chosen(ControlsMenu.ROW + "accelerate")
	if not await _save_picture("menu-settings-controls-listening.png"):
		return false
	_controls_menu.heard(ControlsMenu.ROW + "accelerate", Controls.input_event("G"))
	if not await _save_picture("menu-settings-controls-refused.png"):
		return false
	# The same long assignment on the Controls page and beside the instruments, then help turned off.
	var bindings: Dictionary = settings.value(ControlsMenu.PAGE, ControlsMenu.KEY)
	settings.set_value(ControlsMenu.PAGE, ControlsMenu.KEY,
			{"look_right_shoulder": {"keys": ["Kp Multiply"], "pad": "right_stick"}})
	_settings_menu.open_page("controls", ControlsMenu.ROW + "look_right_shoulder")
	if not await _save_picture("menu-settings-controls-long.png"):
		return false
	_menu.close()
	if not await _save_picture("drive-help.png"):
		return false
	settings.set_value("game", "show_keys", false)
	if not await _save_picture("drive-help-hidden.png"):
		return false
	settings.set_value("game", "show_keys", true)
	settings.set_value(ControlsMenu.PAGE, ControlsMenu.KEY, bindings)
	# The tests' vehicle of three axles, standing on the training ground a second after its model shows: from its right
	# side, whole, and from behind its rear right corner, low, by the run's own camera placed in the model's frame. Then
	# the sedan again, which the loop below starts.
	var three := ProjectSettings.globalize_path("res://../crates/sim-core/tests/vehicles/three-axle.toml")
	if FileAccess.file_exists(three):
		var sedan := vehicle_file
		vehicle_file = three
		if not start_exercise("free"):
			return false
		while not _car.visible:
			await get_tree().process_frame
		await get_tree().create_timer(1.0).timeout
		var model := _car.global_transform
		_shot_camera = Camera3D.new()
		_shot_camera.fov = 60.0
		_shot_camera.far = 3000.0
		_shot_camera.set_cull_mask_value(StreetsView.MAP_LAYER, false)
		add_child(_shot_camera)
		_shot_camera.look_at_from_position(model * Vector3(7.5, 0.5, 0.0), model * Vector3(0.0, 0.5, 0.0))
		_shot_camera.current = true
		if not await _save_picture("vehicle-three-axle-side.png"):
			return false
		_shot_camera.fov = 35.0
		_shot_camera.look_at_from_position(model * Vector3(2.6, -0.4, 8.5), model * Vector3(0.9, -0.5, 2.5))
		if not await _save_picture("vehicle-three-axle-rear.png"):
			return false
		_shot_camera.queue_free()
		_shot_camera = null
		vehicle_file = sedan
	else:
		return _picture_failed("vehicle-three-axle-side.png needs three-axle.toml")
	var paused_once := false
	for each: Dictionary in modes.all():
		for key: String in each["exercises"]:
			if not start_exercise(key):
				return false
			while sim.tick() == 0:
				await get_tree().process_frame
			_set_view(0)
			_follow(1.0)
			if not await _save_picture("exercise-%s-start.png" % key):
				return false
			if not paused_once:
				paused_once = true
				_open_pause()
				if not await _save_picture("menu-pause.png"):
					return false
				_resume()
			_frame_exercise()
			_set_view(2)
			if not await _save_picture("exercise-%s-above.png" % key):
				return false
			_top_focus = null
			_cameras[2].size = MAP_SIZE if _streets != null else TOP_SIZE
	# The district: the lights where the main road crosses Cross street seen from the south, the stop sign of
	# South street, the signs, an overview and the map with the route.
	if not start_exercise("district_route"):
		return false
	while sim.tick() == 0:
		await get_tree().process_frame
	_shot_camera = Camera3D.new()
	_shot_camera.fov = 60.0
	_shot_camera.far = 3000.0
	_shot_camera.set_cull_mask_value(StreetsView.MAP_LAYER, false)
	add_child(_shot_camera)
	_shot_camera.look_at_from_position(Vector3(5.5, 2.2, -362.0), Vector3(0.0, 2.0, -400.0))
	_shot_camera.current = true
	if not await _save_picture("district-lights.png"):
		return false
	_shot_camera.look_at_from_position(Vector3(-32.0, 1.8, -197.5), Vector3(-11.0, 1.4, -197.0))
	if not await _save_picture("district-stop-sign.png"):
		return false
	_shot_camera.look_at_from_position(Vector3(3.0, 1.5, -160.0), Vector3(7.5, 1.9, -189.0))
	if not await _save_picture("district-signs.png"):
		return false
	_shot_camera.look_at_from_position(Vector3(60.0, 70.0, -260.0), Vector3(0.0, 0.0, -400.0))
	if not await _save_picture("district-overview.png"):
		return false
	_shot_camera.queue_free()
	_shot_camera = null
	_set_view(2)
	if not await _save_picture("district-map.png"):
		return false
	# The draw distance, from behind the car at the route's start: the road ahead cut at 300 m, drawn to its end at
	# 3000 m (the settings check measures it by the driver camera's frustum).
	_set_view(0)
	_follow(1.0)
	for metres: String in ["300", "3000"]:
		settings.set_value("graphics", "draw_distance", metres)
		if not await _save_picture("settings-draw-%s.png" % metres):
			return false
	_set_view(0)
	await drive_off()
	autopilot = {"throttle": 0.35, "brake": 0.0, "steer": 0.0, "handbrake": false}
	await get_tree().create_timer(4.0).timeout
	if not await _save_picture("district-route-driving.png"):
		return false
	autopilot = null
	if not start_exercise("free"):
		return false
	await drive_off()
	autopilot = {"throttle": 0.6, "brake": 0.0, "steer": 0.05, "handbrake": false}
	sim.press("indicate_left")
	sim.press("lights")
	await get_tree().create_timer(3.0).timeout
	for i in _cameras.size():
		_set_view(i)
		if not await _save_picture("view-%s.png" % VIEW_NAMES[i]):
			return false
	# The cluster with its lamps lit: standing with the handbrake and the horn held, the hazard lights on, main
	# beam and fast wipers; taken while the hazard lights flash on.
	_set_view(0)
	autopilot = {"throttle": 0.0, "brake": 1.0, "steer": 0.0, "handbrake": true, "horn": true}
	# One press per tick: two of the same switch sent together would count once.
	for press: String in ["hazard", "lights", "wipers", "wipers"]:
		sim.press(press)
		for frame in 3:
			await get_tree().physics_frame
	if not await _save_picture("instruments.png") or not await _screen_read_back():
		return false
	var error := _save_manifest()
	if error != "":
		return _picture_failed(error)
	print("SCREENSHOTS OK %d verified pictures" % _pictures.size())
	return true


## Test the state of the frame just drawn. The physics body never sleeps, so even at rest its speed can be a
## few millionths of a km/h. Require both numerical zero and the dial's zero. No frame passes before capture.
func _wait_for_instruments(limit_ms := 10000, frame := RenderingServer.frame_post_draw) -> String:
	var deadline := Time.get_ticks_msec() + limit_ms
	await frame
	while Time.get_ticks_msec() < deadline:
		var lamps: Dictionary = _instruments.lamps
		if is_zero_approx(sim.speed_kmh()) and roundi(_instruments.shown().speed) == 0 and lamps.hazard \
				and lamps.main and lamps.handbrake and lamps.horn and _instruments.wipers == "fast":
			return ""
		await frame
	return "instruments.png timed out waiting for zero speed and lit lamps after %d ms (%.6f km/h)" % [
			limit_ms, sim.speed_kmh()]


## The screenshot run, with a window: full screen and then windowed, asked through the settings (in memory). Each is
## read back once the window holds the mode and its size has stayed the same for 1.5 s (within 20 s): macOS animates
## the change and ignores a mode asked during it. The rectangles of the cluster, the keys and STOP are checked against
## the window's size, and full screen is pictured; then vsync off and on, each read back, and last windowed asked
## during the change to full screen (_quick_toggle). Printed as SETTINGS SCREEN lines; "not taken" when the window did
## not change within its limit. STOP is read while hidden: _process sets its visibility every frame, and its rectangle
## follows its anchors either way.
func _screen_read_back() -> bool:
	var windowed_size := get_viewport().get_visible_rect().size
	for mode: String in ["full_screen", "windowed"]:
		var before := get_viewport().get_visible_rect().size
		var wanted := DisplayServer.WINDOW_MODE_FULLSCREEN if mode == "full_screen" else DisplayServer.WINDOW_MODE_WINDOWED
		settings.set_value("graphics", "window", mode)
		var took := false
		var last := before
		var since := Time.get_ticks_msec()
		var limit := since + 20000
		while Time.get_ticks_msec() < limit:
			await get_tree().process_frame
			var now := get_viewport().get_visible_rect().size
			if now != last:
				last = now
				since = Time.get_ticks_msec()
			if DisplayServer.window_get_mode() == wanted and now != before and Time.get_ticks_msec() - since >= 1500:
				took = true
				break
		var size := get_viewport().get_visible_rect().size
		if not took:
			print("SETTINGS SCREEN %s not taken within 20 s: the window's mode %d, its size %s" % [mode,
					DisplayServer.window_get_mode(), size])
			if mode == "full_screen":
				return _picture_failed("settings-full-screen.png timed out waiting for full screen")
			continue
		if mode == "windowed":
			print("SETTINGS SCREEN windowed: its size %s, %s" % [size, "the size before full screen" if size == windowed_size
					else "before full screen it was %s" % windowed_size])
		var cluster := _instruments.get_global_rect()
		var help := _help.get_global_rect()
		var stop := _stop_sign.get_global_rect()
		var factor := _ui.scale
		var cluster_wanted := Rect2(size - (Instruments.PANEL + Vector2(14, 12)) * factor, Instruments.PANEL * factor)
		var stop_wanted := size / 2.0 - Vector2(120, 100) * factor
		var anchored := cluster.is_equal_approx(cluster_wanted) and is_equal_approx(help.end.x, size.x - 606.0 * factor.x) \
				and stop.position.is_equal_approx(stop_wanted)
		print("SETTINGS SCREEN %s: the window's mode %d, its size %s; the cluster %s (wanted %s), the keys %s (their right edge wanted at %.0f), STOP %s (its top left wanted at %s): %s" % [
				mode, DisplayServer.window_get_mode(), size, cluster, cluster_wanted, help, size.x - 606.0 * factor.x, stop, stop_wanted,
				"as anchored" if anchored else "NOT AS ANCHORED"])
		if not anchored:
			return _picture_failed("window anchors")
		if mode == "full_screen":
			if not await _save_picture("settings-full-screen.png"):
				return false
	for vsync: bool in [false, true]:
		settings.set_value("graphics", "vsync", vsync)
		await get_tree().process_frame
		print("SETTINGS SCREEN vsync %s asked; the window reports vsync mode %d" % ["on" if vsync else "off",
				DisplayServer.window_get_vsync_mode()])
	await _quick_toggle()
	return true


## Windowed asked 0.25 s after full screen, while macOS still animates the change to full screen (the external review's
## round 1, F1). Once the window's mode and size have held for 3 s (within 20 s), the window must be windowed, as the
## store holds: "as stored", else "NOT AS STORED".
func _quick_toggle() -> void:
	settings.set_value("graphics", "window", "full_screen")
	await get_tree().create_timer(0.25).timeout
	settings.set_value("graphics", "window", "windowed")
	var mode := DisplayServer.window_get_mode()
	var size := get_viewport().get_visible_rect().size
	var since := Time.get_ticks_msec()
	var limit := since + 20000
	while Time.get_ticks_msec() - since < 3000 and Time.get_ticks_msec() < limit:
		await get_tree().process_frame
		if DisplayServer.window_get_mode() != mode or get_viewport().get_visible_rect().size != size:
			mode = DisplayServer.window_get_mode()
			size = get_viewport().get_visible_rect().size
			since = Time.get_ticks_msec()
	var settled := Time.get_ticks_msec() - since >= 3000
	var stored: String = settings.value("graphics", "window")
	print("SETTINGS SCREEN quick toggle, windowed asked 0.25 s after full screen: %s; the window's mode %d, its size %s, the store %s: %s" % [
			"settled" if settled else "not settled within 20 s", mode, size, stored,
			"as stored" if settled and stored == "windowed" and mode == DisplayServer.WINDOW_MODE_WINDOWED
			else "NOT AS STORED"])


## Points the top view at the exercise's whole area (on the streets, the district's).
func _frame_exercise() -> void:
	if _streets != null:
		_top_focus = Vector3(_streets.bounds.get_center().x, 0.0, _streets.bounds.get_center().y)
		_cameras[2].size = maxf(_streets.bounds.size.x * 0.75, _streets.bounds.size.y) + 20.0
		return
	var area := Rect2(sim.car_position().x, sim.car_position().z, 0.0, 0.0)
	for kind in ["lines", "markings", "parked_cars", "bay", "kerb", "stop_line", "stop_zone", "finish"]:
		for rect: Rect2 in sim.exercise_rects(kind):
			area = area.merge(rect)
	for cone: Vector3 in sim.cones():
		area = area.expand(Vector2(cone.x, cone.y))
	_top_focus = Vector3(area.get_center().x, 0.0, area.get_center().y)
	_cameras[2].size = maxf(area.size.x * 0.75, area.size.y) + 12.0


func _picture_failed(reason: String) -> bool:
	print("SCREENSHOTS FAIL ", reason)
	return false


func _save_picture(file_name: String) -> bool:
	if file_name == "instruments.png":
		var wait_error := await _wait_for_instruments()
		if wait_error != "":
			return _picture_failed(wait_error)
	else:
		await get_tree().create_timer(0.5).timeout
		await RenderingServer.frame_post_draw
	var image := get_viewport().get_texture().get_image()
	var error := _write_picture(file_name, image, get_window().size)
	if error != "":
		return _picture_failed(error)
	print("verified ", file_name)
	return true


## Only a PNG reopened at the window's size earns a row. Record the settings in memory and what the engine
## actually applied, since a picture run keeps the window and graphics options it started with.
func _write_picture(file_name: String, image: Image, size: Vector2i) -> String:
	var path := _shots_folder.path_join(file_name)
	if image == null or image.is_empty() or image.save_png(path) != OK:
		return file_name + " could not be saved"
	var saved := Image.new()
	if saved.load(path) != OK or saved.get_size() != size:
		return "%s could not be reopened at %s" % [file_name, size]
	var values := {}
	for page: String in settings.pages():
		values[page] = {}
		for row: Dictionary in settings.rows(page):
			values[page][row.key] = settings.value(page, row.key)
	var camera := get_viewport().get_camera_3d()
	if camera == null or (camera != _shot_camera and not _cameras.has(camera)):
		return file_name + " has no known view"
	var view := file_name.get_basename() if camera == _shot_camera else VIEW_NAMES[_cameras.find(camera)]
	_pictures[file_name] = {
		"width": size.x, "height": size.y, "view": view, "tick": sim.tick(), "exercise": exercise,
		"vehicle": vehicle_file.get_file(), "settings": values, "engine": _settings_engine.read(),
		"state": {"menu": _menu.screen, "focus": _menu.focused_id(), "listening": _menu.listening(),
				"note": _menu.note_text() if _menu.visible else "",
				"paused": _paused, "speed_kmh": sim.speed_kmh(), "display_speed": roundi(_instruments.shown().speed),
				"selector": sim.selector(), "lamps": _instruments.lamps.duplicate(), "wipers": sim.wipers()},
	}
	return ""


func _save_manifest() -> String:
	var path := _shots_folder.path_join("manifest.json")
	var file := FileAccess.open(path, FileAccess.WRITE)
	if file == null:
		return "manifest.json could not be opened for writing"
	var contents := JSON.stringify(_pictures, "\t", true, true)
	file.store_string(contents)
	file.close()
	if FileAccess.get_file_as_string(path) != contents:
		return "manifest.json did not read back as written"
	return ""
