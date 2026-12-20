# The game's menu (T-2149), without a screen, through the real bridge and server, with real key and gamepad events
# through Godot's input routing. The game opens on the main menu (Start, Settings, Quit) in front of a running drive;
# Start leads to the modes, a mode to the vehicles, a vehicle into the drive; Settings (T-2150) leads to the settings'
# list and its pages, from the main menu and from the pause menu (Resume, Restart, Settings, Main menu); Escape or the
# gamepad's Back goes one step back, and in a drive opens the pause menu. What the settings do is the settings check's
# (tests/settings.gd); this one walks their screens. Checked, in this order:
# - A: the engine's actions the menu moves with (ui_up, ui_down, ui_accept) and the game's `back` answer to the keys
#   and buttons the menu names;
# - B: the keyboard alone through every step, the settings' list and its four pages among them; the focus stays in the
#   menu, and the game's keys do nothing there;
# - C: a drive started from the menu gives the simulation the same files and seed as the keys did before, on the
#   training ground and in the district, and a replay recorded in one plays in the other;
# - D: the pause menu: the drive stands and the game's keys do nothing, on its settings too, the D-pad's left and right
#   among them; Escape closes the fault list before it opens the pause menu; a finish that comes while it is open, or
#   while its settings are, waits for Resume; Restart is a new attempt, and is refused over a replay; Main menu;
# - E: the number keys on the training ground, and none in the district;
# - F: the vehicle step on folders the check writes: one file, two (the second chosen: the car's model and the driver's
#   camera follow it), twenty (more than the window holds: the focused row, its detail included, stays in view on
#   every row down to Back with the keys and up again with the D-pad, and when the step opens again on the last one
#   chosen), a broken file and a text file left out, a missing folder; the time `vehicle_files` takes;
# - G: a fourth mode from the check's own copy of the modes, walked with the gamepad alone;
# - H: every text shown is a text and not a key, every screen fits the game's window of 1280 by 720, the row that
#   holds the focus shows by the menu's one look for it on every screen, a dark layer lies under every screen and goes
#   with it, the panel is opaque, the line of keys keeps "D-pad" whole (written with the non-breaking hyphen), and Quit
#   ends the game.
# Every file it writes goes under files/ in the folder given with --run-dir, and it refuses a folder another run has
# used. Prints "MENU OK ..." once the game has quit by its Quit row, or "MENU FAIL ..." and exits 1 (also when a step
# stalls). Run from the driving-simulator folder:
#   mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/menu.XXXXXX")" && ./run.sh --headless --log-file "$run/menu.log" res://tests/menu.tscn --quit-after 7000 -- --run-dir="$run"
extends Node

const LocalHome := preload("res://local_home.gd")
## Physics frames (60 a second) a step may wait for its state before the check fails with the step's name.
const STEP_LIMIT := 900
const MODES_FILE := "res://../data/modes/modes.csv"
const VEHICLES := "res://../data/vehicles"
const SEDAN := "res://../data/vehicles/sedan.toml"
const BRAKE := {"throttle": 0.0, "brake": 1.0, "steer": 0.0, "handbrake": false}
var _main: Node
var _menu: Node
## The run's own folder for the files the check writes.
var _files := ""
var _report: Array[String] = []
## How many texts the screens showed, the screens seen, and each screen's tallest panel in pixels.
var _texts_seen := 0
var _screens_seen := {}
var _tallest := {}
## The look of the row that holds the focus, as the first screen's rows take it, the rows checked against it, and the
## least contrasts measured: the look against another row as drawn, a row's text on the look, and its line on it.
var _chosen_look: StyleBoxFlat = null
var _rows_looked := 0
var _least_against := 21.0
var _least_reads := 21.0
var _least_line := 21.0
var _quit_sent := false
var _done := false


func _ready() -> void:
	if not LocalHome.inside():
		_finish(false, LocalHome.outside())
		return
	var run := ""
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--run-dir="):
			run = arg.trim_prefix("--run-dir=")
	if run == "" or not DirAccess.dir_exists_absolute(run):
		_finish(false, "the run's own folder is needed: -- --run-dir=<an existing folder>")
		return
	# Made here, so that a folder another run has used is refused.
	_files = run.path_join("files")
	if DirAccess.make_dir_absolute(_files) != OK:
		_finish(false, "%s could not be made: another run has used this folder; give a new one" % _files)
		return
	_main = load("res://main.tscn").instantiate()
	add_child(_main)
	if _main.get_script() == null:
		_finish(false, "game/main.gd did not load: its error is above")
		return
	if _main.sim == null:
		_finish(false, "the simulation did not start: " + _main.failure)
		return
	_menu = _main._menu
	_part_a()
	if _done:
		return
	await _part_b()
	if _done:
		return
	await _part_c()
	if _done:
		return
	await _part_d()
	if _done:
		return
	await _part_e()
	if _done:
		return
	await _part_f()
	if _done:
		return
	await _part_g()
	if _done:
		return
	await _part_h()


## A (E1, E4): the actions the menu moves with answer to the keys and buttons the menu names.
func _part_a() -> void:
	var wanted := [["ui_up", _key_event(KEY_UP)], ["ui_down", _key_event(KEY_DOWN)],
			["ui_accept", _key_event(KEY_ENTER)], ["ui_accept", _key_event(KEY_SPACE)], ["back", _key_event(KEY_ESCAPE)],
			["ui_up", _pad_event(JOY_BUTTON_DPAD_UP)], ["ui_down", _pad_event(JOY_BUTTON_DPAD_DOWN)],
			["ui_accept", _pad_event(JOY_BUTTON_A)], ["back", _pad_event(JOY_BUTTON_BACK)]]
	for pair: Array in wanted:
		var action: String = pair[0]
		var event: InputEvent = pair[1]
		if not InputMap.has_action(action) or not InputMap.event_is_action(event, action):
			var events: Array[String] = []
			if InputMap.has_action(action):
				for each: InputEvent in InputMap.action_get_events(action):
					events.append(each.as_text())
			_finish(false, "A: %s does not answer to %s; its events: %s" % [action, event.as_text(), events])
			return
	_report.append("A: ui_up, ui_down, ui_accept and back answer to Up, Down, Enter, Space, Escape and the pad's D-pad, A and Back")


## B (items 1 to 4; E2): the keyboard alone through every step.
func _part_b() -> void:
	var tick := _tick()
	if not await _until("B: the drive behind the main menu runs", func() -> bool: return _tick() > tick + 10):
		return
	if not _expect("B: at start the main menu, Start, Settings and Quit, on Start, in front of the first mode's first exercise",
			_menu.screen == "main" and _menu.row_ids() == ["start", "settings", "quit"] and _menu.focused_id() == "start"
			and _main.exercise == "bay_forwards" and _main.mode == "training_ground" and _main.failure == ""):
		return
	if not await _see():
		return
	await _key(KEY_DOWN)
	if not await _until("B: Down moves to Settings", func() -> bool: return _menu.focused_id() == "settings"):
		return
	await _key(KEY_DOWN)
	if not await _until("B: Down moves to Quit", func() -> bool: return _menu.focused_id() == "quit"):
		return
	await _key(KEY_DOWN)
	await _ticks(10)
	if not _expect("B: Down on the last row stays there", _menu.focused_id() == "quit"):
		return
	await _key(KEY_UP)
	if not await _until("B: Up moves to Settings", func() -> bool: return _menu.focused_id() == "settings"):
		return
	await _key(KEY_UP)
	if not await _until("B: Up moves to Start", func() -> bool: return _menu.focused_id() == "start"):
		return
	await _key(KEY_ESCAPE)
	await _ticks(10)
	if not _expect("B: Escape on the main menu does nothing", _menu.screen == "main" and _menu.focused_id() == "start"):
		return
	# The game's keys do nothing while a menu is open.
	var view: int = _main._view
	for key in [KEY_O, KEY_3, KEY_TAB]:
		await _key(key)
	await _ticks(10)
	if not _expect("B: O, 3 and Tab on the main menu change nothing", _main._view == view
			and _main.exercise == "bay_forwards" and not _main.fault_list.visible and _menu.screen == "main"
			and _menu.focused_id() == "start"):
		return
	# Settings (T-2150): the list and each of its pages, every screen seen; Escape on a page returns to the list on that
	# page, and Back on the list to the main menu on Settings.
	if not await _choose_row("B: Settings", "settings"):
		return
	if not await _until("B: Enter on Settings opens the settings' list", func() -> bool: return _menu.screen == "settings"):
		return
	if not await _see():
		return
	if not _expect("B: the settings' list: the pages game, graphics, sound and controls, then Back (%s)" % [
			_menu.row_ids()], _menu.row_ids() == ["game", "graphics", "sound", "controls", "back"]
			and _menu.focused_id() == "game"):
		return
	for page: String in ["game", "graphics", "sound", "controls"]:
		if not await _choose_row("B: the page " + page, page):
			return
		if not await _until("B: the page %s opens" % page, func() -> bool: return _menu.screen == "settings." + page):
			return
		if not await _see():
			return
		await _key(KEY_ESCAPE)
		if not await _until("B: Escape on the page %s returns to the list, on that page" % page,
				func() -> bool: return _menu.screen == "settings" and _menu.focused_id() == page):
			return
	if not await _choose_row("B: Back on the settings' list", "back"):
		return
	if not await _until("B: Back on the settings' list returns to the main menu, on Settings",
			func() -> bool: return _menu.screen == "main" and _menu.focused_id() == "settings"):
		return
	await _key(KEY_UP)
	if not await _until("B: Up moves to Start again", func() -> bool: return _menu.focused_id() == "start"):
		return
	# Start: the modes as the description lists them (read here, not through game/modes.gd), then Back.
	await _key(KEY_ENTER)
	if not await _until("B: Enter on Start opens the modes", func() -> bool: return _menu.screen == "mode"):
		return
	if not await _see():
		return
	var ids: Array[String] = []
	for row: Dictionary in _read_modes(MODES_FILE):
		var key: String = row["key"]
		ids.append(key)
		var title: String = _main.texts.text(row["title"])
		var shown: String = _menu.row_title(key)
		var in_traffic: bool = key in ["district", "district_route"]
		if not _expect("B: the mode %s reads \"%s\" with the detail \"%s\" (its title \"%s\", in traffic %s)" % [key,
				shown, _menu.row_detail(key), title, in_traffic], shown.begins_with(title)
				and shown.ends_with(", in traffic") == in_traffic
				and _menu.row_detail(key) == _main.texts.text(row["description"])):
			return
	ids.append("back")
	if not _expect("B: the modes in the description's order, then Back (%s)" % [ids], _menu.row_ids() == ids):
		return
	await _key(KEY_ESCAPE)
	if not await _until("B: Escape on the modes returns to the main menu, on Start",
			func() -> bool: return _menu.screen == "main" and _menu.focused_id() == "start"):
		return
	await _key(KEY_ENTER)
	if not await _until("B: Enter opens the modes again", func() -> bool: return _menu.screen == "mode"):
		return
	await _key(KEY_ENTER)
	if not await _until("B: Enter on the first mode opens the vehicles", func() -> bool: return _menu.screen == "vehicle"):
		return
	if not await _see():
		return
	# The vehicles are the .toml files of data/vehicles, listed here, then Back; each with a title and a detail.
	var files := _toml_files(VEHICLES)
	files.append("back")
	if not _expect("B: the vehicles are the files of data/vehicles, then Back (%s)" % [files], _row_paths() == files):
		return
	for id: String in _menu.row_ids():
		if id != "back" and not _expect("B: the vehicle %s has a title and a detail" % id,
				_menu.row_title(id) != "" and _menu.row_detail(id) != ""):
			return
	for i in files.size() - 1:
		await _key(KEY_DOWN)
	if not await _until("B: Down reaches Back", func() -> bool: return _menu.focused_id() == "back"):
		return
	await _key(KEY_ENTER)
	if not await _until("B: Back on the vehicles returns to the modes, on the mode chosen",
			func() -> bool: return _menu.screen == "mode" and _menu.focused_id() == "training_ground"):
		return
	await _key(KEY_ENTER)
	if not await _until("B: Enter opens the vehicles again", func() -> bool: return _menu.screen == "vehicle"):
		return
	if not _expect("B: the focus on the sedan", _menu.focused_id().simplify_path() == _simple(SEDAN)):
		return
	var before := _tick()
	await _key(KEY_ENTER)
	if not await _drive_runs("B: Enter on the sedan"):
		return
	if not _expect("B: Enter on the sedan starts a new drive of bay_forwards (tick %d, was %d), no row holding the focus"
			% [_tick(), before], _tick() < before and get_viewport().gui_get_focus_owner() == null
			and _main.exercise == "bay_forwards" and _main.sim.exercise_key() == "bay_forwards"
			and _main.mode == "training_ground"):
		return
	_report.append("B: the keyboard walked main, the settings' list and its four pages, the modes and the vehicles, Back and Escape one step each, into bay_forwards")


## C (item 6): a drive started from the menu is the drive the keys started before: the same files and seed, and a
## replay recorded in one plays in the other.
func _part_c() -> void:
	# The training ground with the sedan, started through the menu in part B.
	if not await _same_as_keys("C: the training ground", "bay_forwards", false):
		return
	# The district through the menu: the second mode.
	if not await _to_main_menu("C"):
		return
	if not await _to_vehicles("C: the district", "district"):
		return
	if not await _choose_row("C: the sedan for the district", _row_with_path(_simple(SEDAN))):
		return
	if not await _drive_runs("C: the district through the menu"):
		return
	if not await _same_as_keys("C: the district", "district", true):
		return
	_report.append("C: through the menu and by the key, bay_forwards and the district got the same files and seed, and each replay played across")


## D (item 5; E3): the pause menu.
func _part_d() -> void:
	if not _expect("D: bay_forwards starts", _main.start_exercise("bay_forwards")):
		return
	if not await _drive_runs("D: a drive"):
		return
	var sim: Node = _main.sim
	await _key(KEY_ESCAPE)
	if not await _until("D: Escape opens the pause menu", func() -> bool: return _menu.screen == "pause"):
		return
	if not _expect("D: the pause menu: Resume, Restart, Settings and Main menu, on Resume",
			_menu.row_ids() == ["resume", "restart", "settings", "main"] and _menu.focused_id() == "resume"):
		return
	if not await _see():
		return
	if not await _stands("D: the drive stands under the pause menu"):
		return
	# The game's keys and buttons do nothing under the pause menu.
	var before := [_main.exercise, _main.fault_list.visible, sim.attempt_started_at(), _main._view, sim.lights(),
			sim.tick()]
	for key in [KEY_3, KEY_M, KEY_L, KEY_O, KEY_BACKSPACE, KEY_TAB]:
		await _key(key)
	for button in [JOY_BUTTON_START, JOY_BUTTON_X, JOY_BUTTON_Y]:
		await _pad(button)
	await _ticks(10)
	var after := [_main.exercise, _main.fault_list.visible, sim.attempt_started_at(), _main._view, sim.lights(),
			sim.tick()]
	if not _expect("D: 3, M, L, O, Backspace, Tab and the pad's Start, X and Y change nothing under the pause menu (%s, then %s)"
			% [before, after], after == before and _menu.screen == "pause" and _menu.focused_id() == "resume"):
		return
	# The settings from the pause menu (T-2150): the drive stands, and the game's keys and buttons do nothing there, the
	# D-pad's left and right (the hazard lights and the wipers in a drive) among them; Escape on the list returns to the
	# pause menu, on Settings.
	if not await _choose_row("D: Settings on the pause menu", "settings"):
		return
	if not await _until("D: Settings opens the settings' list", func() -> bool: return _menu.screen == "settings"):
		return
	if not await _see():
		return
	for key in [KEY_3, KEY_M, KEY_L, KEY_O, KEY_BACKSPACE, KEY_TAB, KEY_LEFT, KEY_RIGHT]:
		await _key(key)
	for button in [JOY_BUTTON_START, JOY_BUTTON_X, JOY_BUTTON_Y, JOY_BUTTON_DPAD_LEFT, JOY_BUTTON_DPAD_RIGHT]:
		await _pad(button)
	await _ticks(10)
	var on_settings := [_main.exercise, _main.fault_list.visible, sim.attempt_started_at(), _main._view, sim.lights(),
			sim.tick()]
	if not _expect("D: those keys and buttons, Left, Right and the D-pad's left and right change nothing on the settings (%s, then %s; hazard %s, wipers %s)"
			% [before, on_settings, sim.hazard(), sim.wipers()], on_settings == before and not sim.hazard()
			and sim.wipers() == "off" and _menu.screen == "settings" and _menu.focused_id() == "game"):
		return
	await _key(KEY_ESCAPE)
	if not await _until("D: Escape on the settings' list returns to the pause menu, on Settings",
			func() -> bool: return _menu.screen == "pause" and _menu.focused_id() == "settings"):
		return
	if not await _stands("D: the drive stands after the settings"):
		return
	await _key(KEY_ESCAPE)
	if not await _until("D: Escape closes the pause menu", func() -> bool: return not _menu.visible):
		return
	await _ticks(10)
	if not _expect("D: the pause menu stays closed", not _menu.visible and _menu.screen == ""):
		return
	if not _shade_follows("D: the pause menu closed"):
		return
	if not await _runs("D: the drive runs again"):
		return
	await _ticks(30)
	if not _expect("D: the lights are off (%s): L and X never reached the drive" % sim.lights(), sim.lights() == "off"):
		return
	# Escape closes the fault list first, focused as the player leaves it (E3).
	await _key(KEY_TAB)
	if not await _until("D: Tab opens the fault list", func() -> bool: return _main.fault_list.visible):
		return
	if not await _stands("D: the drive stands under the fault list"):
		return
	var list: PanelContainer = _main.fault_list
	list._items.add_item("A row for the check")
	list._whys.append("(a row for the check)")
	list._items.grab_focus()
	await _key(KEY_ESCAPE)
	if not await _until("D: Escape with the list focused closes it", func() -> bool: return not _main.fault_list.visible):
		return
	if not _expect("D: closing the list does not open the pause menu", not _menu.visible):
		return
	if not await _runs("D: the drive runs once the list is closed"):
		return
	await _key(KEY_ESCAPE)
	if not await _until("D: Escape again opens the pause menu", func() -> bool: return _menu.screen == "pause"):
		return
	# Restart: a new attempt.
	var started: int = sim.attempt_started_at()
	await _key(KEY_DOWN)
	await _key(KEY_ENTER)
	if not await _until("D: Restart starts a new attempt",
			func() -> bool: return not _menu.visible and _main.sim.attempt_started_at() > started):
		return
	if not _expect("D: the new attempt has no faults, the list closed",
			sim.fault_count() == 0 and not _main.fault_list.visible):
		return
	if not _shade_follows("D: Restart"):
		return
	if not await _runs("D: the new attempt runs"):
		return
	# A finish that comes while the pause menu is open waits for Resume, which shows it.
	if not await _finish_under_the_pause_menu("D: Resume"):
		return
	await _key(KEY_ENTER)
	if not await _until("D: Resume shows the finish that waited", func() -> bool: return _main.fault_list.visible):
		return
	if not _expect("D: the list is the finish's (\"%s\"), the pause menu closed" % _main._list_heading,
			_main._list_heading == "Finished" and not _menu.visible):
		return
	if not _shade_follows("D: Resume with the finish shown"):
		return
	if not await _stands("D: the drive still stands, the finish shown"):
		return
	await _key(KEY_ESCAPE)
	if not await _until("D: Escape closes the finish's list", func() -> bool: return not _main.fault_list.visible):
		return
	if not await _runs("D: the drive runs after the finish's list"):
		return
	# The same with the pause menu's settings open when the finish comes (T-2150): it waits for Resume as well.
	if not await _finish_under_the_pause_menu("D: Resume after the settings", true):
		return
	if not await _choose_row("D: Resume after the settings", "resume"):
		return
	if not await _until("D: Resume after the settings shows the finish that waited",
			func() -> bool: return _main.fault_list.visible):
		return
	if not _expect("D: after the settings the list is the finish's (\"%s\"), the pause menu closed" % _main._list_heading,
			_main._list_heading == "Finished" and not _menu.visible):
		return
	await _key(KEY_ESCAPE)
	if not await _until("D: Escape closes the finish's list after the settings",
			func() -> bool: return not _main.fault_list.visible):
		return
	if not await _runs("D: the drive runs after the finish's list that waited through the settings"):
		return
	# The same, with Restart instead of Resume: a new attempt, and the finish never shows.
	if not await _finish_under_the_pause_menu("D: Restart"):
		return
	var finished_attempt: int = sim.attempt_started_at()
	await _key(KEY_DOWN)
	await _key(KEY_ENTER)
	if not await _until("D: Restart with a finish waiting starts a new attempt",
			func() -> bool: return not _menu.visible and _main.sim.attempt_started_at() > finished_attempt):
		return
	await _ticks(30)
	if not _expect("D: after Restart the finish does not show, and the attempt has no faults",
			not _main.fault_list.visible and sim.fault_count() == 0 and sim.finished_at() < 0):
		return
	_main.autopilot = null
	# Over a replay: the pause menu stops it; Restart is refused, as Backspace is, and the replay goes on. The replay is
	# of a new drive that only stands: a replay holds the drive from its start, and on a busy machine a finish in it (the
	# attempts above end with P) came before the steps below and took the screen.
	if not _expect("D: bay_forwards starts again, for a replay with no finish", _main.start_exercise("bay_forwards")):
		return
	await _ticks(240)
	var replay := _files.path_join("replays/pause.replay")
	var error: String = sim.save_replay(replay)
	if not _expect("D: a replay saved (%s)" % error, error == ""):
		return
	if not await _plays("D: the replay plays", replay):
		return
	await _key(KEY_ESCAPE)
	if not await _until("D: Escape over the replay opens the pause menu", func() -> bool: return _menu.screen == "pause"):
		return
	if not await _stands("D: the replay stands under the pause menu"):
		return
	_main._message.text = ""
	await _key(KEY_DOWN)
	await _key(KEY_ENTER)
	if not await _until("D: Restart over the replay is refused",
			func() -> bool: return _main._message.text.contains("replay is playing")):
		return
	if not _expect("D: the replay goes on, the menu closed", not _menu.visible and sim.replay_end() >= 0):
		return
	if not await _runs("D: the replay runs again"):
		return
	# Main menu: the start-up state again.
	if not await _to_main_menu("D"):
		return
	if not _expect("D: Main menu: the first mode's first exercise with the default vehicle",
			_main.exercise == "bay_forwards" and _main.mode == "training_ground"
			and _main.vehicle_file.simplify_path() == _simple(SEDAN)):
		return
	if not await _runs("D: the drive behind the main menu runs"):
		return
	_report.append("D: the pause menu stood the drive and kept every key, on its settings too; Escape closed the list first; a finish waited for Resume, also through the settings, and went with Restart; Restart was refused over a replay; Main menu")


## E (item 4): the number keys start the training ground's exercises by their place; in the district none does.
func _part_e() -> void:
	if not _expect("E: bay_forwards starts", _main.start_exercise("bay_forwards")):
		return
	for pair: Array in [[KEY_3, "parallel"], [KEY_0, "free"]]:
		await _key(pair[0])
		if not await _until("E: the key %s starts %s" % [OS.get_keycode_string(pair[0]), pair[1]],
				func() -> bool: return _main.exercise == pair[1] and not _menu.visible):
			return
	for key in [KEY_7, KEY_8, KEY_M]:
		await _key(key)
	await _ticks(10)
	if not _expect("E: the keys 7, 8 and M change nothing", _main.exercise == "free" and not _menu.visible):
		return
	if not _expect("E: the district starts", _main.start_exercise("district")):
		return
	await _key(KEY_1)
	await _ticks(10)
	if not _expect("E: in the district the key 1 changes nothing", _main.exercise == "district" and not _menu.visible):
		return
	_report.append("E: 3 parallel, 0 free; 7, 8 and M nothing; 1 nothing in the district")


## F (item 3): the vehicle step lists the files the simulation's parser accepts, from folders the check writes.
func _part_f() -> void:
	var sedan_text := FileAccess.get_file_as_string(ProjectSettings.globalize_path(SEDAN))
	var test_text := sedan_text
	for change: Array in [["name = \"Family sedan\"", "name = \"Test vehicle\""],
			["mass_kg = 1450.0", "mass_kg = 1600.0"], ["radius_m = 0.32", "radius_m = 0.34"],
			["driven = true", "driven = swap"], ["driven = false", "driven = true"], ["driven = swap", "driven = false"]]:
		var changed := test_text.replace(change[0], change[1])
		if not _expect("F: the test vehicle's text changes %s" % change[0], changed != test_text):
			return
		test_text = changed
	var folders := _files.path_join("vehicles")
	var writes := {"one/sedan.toml": sedan_text, "two/sedan.toml": sedan_text, "two/test.toml": test_text,
			"odd/broken.toml": "not a vehicle\n", "odd/notes.txt": "not a vehicle file\n", "odd/sedan.toml": sedan_text}
	for n in range(1, 21):
		writes["many/vehicle-%02d.toml" % n] = sedan_text.replace("name = \"Family sedan\"", "name = \"Vehicle %02d\"" % n)
	for name: String in writes:
		var path := folders.path_join(name)
		DirAccess.make_dir_recursive_absolute(path.get_base_dir())
		var file := FileAccess.open(path, FileAccess.WRITE)
		if not _expect("F: %s is written" % path, file != null):
			return
		file.store_string(writes[name])
		file.close()
	# One file: one row and Back; the step is not skipped.
	_main.vehicles_folder = folders.path_join("one")
	if not await _to_main_menu("F"):
		return
	if not await _to_vehicles("F: one file", "training_ground"):
		return
	if not await _see():
		return
	var one: Array[String] = [folders.path_join("one/sedan.toml").simplify_path(), "back"]
	if not _expect("F: one file is one row, then Back", _row_paths() == one):
		return
	# In a drive of that sedan, the driver's view.
	if not await _choose_row("F: the sedan of one/", _row_with_path(one[0])):
		return
	if not await _drive_runs("F: the sedan of one/"):
		return
	for i in 3:
		if _main._view == 1:
			break
		await _key(KEY_O)
	if not _expect("F: the driver's view", _main._view == 1):
		return
	var cars: Array[int] = [_main._car.get_instance_id()]
	var camera: Camera3D = _main._driver_camera
	# Two files, in their paths' order; the test vehicle with its numbers.
	_main.vehicles_folder = folders.path_join("two")
	if not await _to_main_menu("F"):
		return
	if not await _to_vehicles("F: two files", "training_ground"):
		return
	if not await _see():
		return
	var two: Array[String] = [folders.path_join("two/sedan.toml").simplify_path(),
			folders.path_join("two/test.toml").simplify_path(), "back"]
	if not _expect("F: two files are two rows in their paths' order, then Back", _row_paths() == two):
		return
	var test_id := _row_with_path(two[1])
	var detail: String = _menu.row_detail(test_id)
	if not _expect("F: the test vehicle reads \"%s\", \"%s\"" % [_menu.row_title(test_id), detail],
			_menu.row_title(test_id) == "Test vehicle" and detail.contains("1600") and detail.contains("2.70")
			and detail.contains("85") and detail.contains(_main.texts.text("menu.vehicle.drive.rear"))):
		return
	if not _expect("F: the driver's view before the choice", _main._view == 1):
		return
	if not await _choose_row("F: the test vehicle", test_id):
		return
	if not await _drive_runs("F: the test vehicle"):
		return
	if not _expect("F: the test vehicle drives: wheel radius %.3f, file %s, a model of its own, the driver's camera in it and current"
			% [_main.sim.wheel_radius(), _main.vehicle_file], absf(_main.sim.wheel_radius() - 0.34) < 0.01
			and _main.vehicle_file.simplify_path() == two[1] and not cars.has(_main._car.get_instance_id())
			and camera.get_parent() == _main._car and get_viewport().get_camera_3d() == camera and _main._view == 1):
		return
	cars.append(_main._car.get_instance_id())
	# Back to the sedan: Main menu (the default vehicle), then the steps.
	if not await _to_main_menu("F"):
		return
	if not await _to_vehicles("F: back to the sedan", "training_ground"):
		return
	if not await _choose_row("F: the sedan of two/", _row_with_path(two[0])):
		return
	if not await _drive_runs("F: the sedan again"):
		return
	if not _expect("F: the sedan again: wheel radius %.3f, a third model, the driver's camera in it and current"
			% _main.sim.wheel_radius(), absf(_main.sim.wheel_radius() - 0.32) < 0.01
			and not cars.has(_main._car.get_instance_id()) and camera.get_parent() == _main._car
			and get_viewport().get_camera_3d() == camera):
		return
	# Twenty files, more rows than the window holds (external review, round 1, F2, and round 2, F2): the focused row,
	# its button and its detail, stays in view on every row down to Back with the keys and back up with the D-pad, and
	# when the step opens again on the vehicle chosen last; the panel fits the window.
	_main.vehicles_folder = folders.path_join("many")
	if not await _to_main_menu("F"):
		return
	if not await _to_vehicles("F: twenty files", "training_ground"):
		return
	var many: Array[String] = []
	for n in range(1, 21):
		many.append(folders.path_join("many/vehicle-%02d.toml" % n).simplify_path())
	many.append("back")
	if not _expect("F: twenty files are twenty rows in their paths' order, then Back", _row_paths() == many):
		return
	if not await _in_view("F: twenty files, the first row"):
		return
	for i in many.size() - 1:
		await _key(KEY_DOWN)
		if not await _in_view("F: twenty files, Down %d" % (i + 1)):
			return
	if not _expect("F: Down reaches Back", _menu.focused_id() == "back"):
		return
	if not await _see():
		return
	for i in many.size() - 1:
		await _pad(JOY_BUTTON_DPAD_UP)
		if not await _in_view("F: twenty files, D-pad up %d" % (i + 1)):
			return
	if not _expect("F: the D-pad reaches the first vehicle", _menu.focused_id() == _row_with_path(many[0])):
		return
	var twentieth := _row_with_path(many[19])
	if not await _choose_row("F: the twentieth vehicle", twentieth):
		return
	if not await _drive_runs("F: the twentieth vehicle"):
		return
	if not await _to_main_menu("F"):
		return
	if not await _to_vehicles("F: twenty files again", "training_ground"):
		return
	if not _expect("F: the step opens again on the twentieth vehicle", _menu.focused_id() == twentieth):
		return
	if not await _in_view("F: twenty files again, the twentieth row"):
		return
	await _key(KEY_ESCAPE)
	if not await _until("F: Escape on the twenty returns to the modes", func() -> bool: return _menu.screen == "mode"):
		return
	await _key(KEY_ESCAPE)
	if not await _until("F: Escape on the modes returns to the main menu", func() -> bool: return _menu.screen == "main"):
		return
	var since_many := Time.get_ticks_usec()
	var listed_many: Array = _main.sim.vehicle_files(ProjectSettings.globalize_path(folders.path_join("many")))
	var spent_many := Time.get_ticks_usec() - since_many
	# A broken file and a text file are left out; the bridge names the broken file with the parser's reason.
	_main.vehicles_folder = folders.path_join("odd")
	if not await _to_main_menu("F"):
		return
	if not await _to_vehicles("F: odd files", "training_ground"):
		return
	var odd: Array[String] = [folders.path_join("odd/sedan.toml").simplify_path(), "back"]
	if not _expect("F: of broken.toml, notes.txt and sedan.toml only the sedan is a row", _row_paths() == odd):
		return
	var names: Array[String] = []
	var broken := ""
	for entry: Dictionary in _main.sim.vehicle_files(ProjectSettings.globalize_path(folders.path_join("odd"))):
		var file_name: String = String(entry["file"]).get_file()
		names.append(file_name)
		if file_name == "broken.toml":
			broken = entry["error"]
	if not _expect("F: the bridge lists %s, broken.toml with its reason \"%s\"" % [names, broken],
			names == ["broken.toml", "sedan.toml"] and broken != ""):
		return
	# A folder that is not there: the note, and Back alone.
	await _key(KEY_ESCAPE)
	if not await _until("F: Escape on the vehicles returns to the modes", func() -> bool: return _menu.screen == "mode"):
		return
	_main.vehicles_folder = folders.path_join("missing")
	await _key(KEY_ENTER)
	if not await _until("F: the vehicles of a missing folder", func() -> bool: return _menu.screen == "vehicle"):
		return
	if not await _see():
		return
	if not _expect("F: no vehicle: the note \"%s\" and Back alone" % _menu.note_text(),
			_menu.note_text() == _main.texts.text("menu.vehicle.none") and _menu.row_ids() == ["back"]):
		return
	var since := Time.get_ticks_usec()
	var listed: Array = _main.sim.vehicle_files(ProjectSettings.globalize_path(VEHICLES))
	var spent := Time.get_ticks_usec() - since
	_main.vehicles_folder = VEHICLES
	await _key(KEY_ENTER)
	if not await _until("F: Back to the modes", func() -> bool: return _menu.screen == "mode"):
		return
	await _key(KEY_ESCAPE)
	if not await _until("F: Escape to the main menu", func() -> bool: return _menu.screen == "main"):
		return
	_report.append("F: one file one row; two in order, the test vehicle chosen (radius 0.34, its own model, the driver's camera kept) and the sedan again; twenty with the focused row and its detail in view on all 21 rows, down with the keys and up with the D-pad, and on opening at the twentieth; broken.toml and notes.txt left out; a missing folder gives the note; vehicle_files on data/vehicles: %d file(s) in %d microseconds, on the twenty: %d in %d microseconds"
			% [listed.size(), spent, listed_many.size(), spent_many])


## G (items 2 and 4; E4): a fourth mode from the check's own copy of the modes, walked with the gamepad alone.
func _part_g() -> void:
	var text := FileAccess.get_file_as_string(ProjectSettings.globalize_path(MODES_FILE))
	# A valid copy: stop_line leaves the training ground for a mode of its own, so every exercise is in one mode.
	var copy := text.replace(" stop_line,bay_forwards,", ",bay_forwards,")
	if not _expect("G: the copy takes stop_line from the training ground", copy != text):
		return
	copy += "stop_line_only,exercise.stop_line.name,exercise.stop_line.goal,stop_line,stop_line,\n"
	var path := _files.path_join("modes.csv")
	var file := FileAccess.open(path, FileAccess.WRITE)
	if not _expect("G: %s is written" % path, file != null):
		return
	file.store_string(copy)
	file.close()
	var modes_script: GDScript = load("res://modes.gd")
	_main.modes = modes_script.new(path)
	_main._message.text = ""
	await _pad(JOY_BUTTON_A)
	if not await _until("G: A on Start opens the modes", func() -> bool: return _menu.screen == "mode"):
		return
	if not await _see():
		return
	var wanted: Array[String] = ["training_ground", "district", "district_route", "stop_line_only", "back"]
	if not _expect("G: four modes in the copy's order, then Back", _menu.row_ids() == wanted):
		return
	if not _expect("G: the fourth mode with the texts the copy names",
			_menu.row_title("stop_line_only") == _main.texts.text("exercise.stop_line.name")
			and _menu.row_detail("stop_line_only") == _main.texts.text("exercise.stop_line.goal")):
		return
	for i in wanted.find("stop_line_only") - wanted.find(_menu.focused_id()):
		await _pad(JOY_BUTTON_DPAD_DOWN)
	if not await _until("G: the D-pad moves to the fourth mode", func() -> bool: return _menu.focused_id() == "stop_line_only"):
		return
	await _pad(JOY_BUTTON_A)
	if not await _until("G: A opens the vehicles", func() -> bool: return _menu.screen == "vehicle"):
		return
	await _pad(JOY_BUTTON_BACK)
	if not await _until("G: Back returns to the modes, on the fourth",
			func() -> bool: return _menu.screen == "mode" and _menu.focused_id() == "stop_line_only"):
		return
	await _pad(JOY_BUTTON_A)
	if not await _until("G: A opens the vehicles again", func() -> bool: return _menu.screen == "vehicle"):
		return
	var rows: Array = _menu.row_ids()
	for i in rows.size() - 1 - rows.find(_menu.focused_id()):
		await _pad(JOY_BUTTON_DPAD_DOWN)
	if not await _until("G: the D-pad reaches Back", func() -> bool: return _menu.focused_id() == "back"):
		return
	await _pad(JOY_BUTTON_A)
	if not await _until("G: A on Back returns to the modes, on the fourth",
			func() -> bool: return _menu.screen == "mode" and _menu.focused_id() == "stop_line_only"):
		return
	await _pad(JOY_BUTTON_A)
	if not await _until("G: A opens the vehicles once more", func() -> bool: return _menu.screen == "vehicle"):
		return
	# The D-pad moved the focus and nothing else: no selector move reached the drive behind the menu.
	if not _expect("G: on the sedan, and the D-pad moved no selector (selector %s, message \"%s\")" % [
			_main.sim.selector(), _main._message.text], _menu.focused_id().simplify_path() == _simple(SEDAN)
			and _main.sim.selector() == "P" and _main._message.text == ""):
		return
	await _pad(JOY_BUTTON_A)
	if not await _drive_runs("G: A on the sedan"):
		return
	if not _expect("G: the drive of the fourth mode, the selector in P",
			_main.mode == "stop_line_only" and _main.exercise == "stop_line" and _main.sim.selector() == "P"):
		return
	await _pad(JOY_BUTTON_START)
	if not await _until("G: Start opens the fault list", func() -> bool: return _main.fault_list.visible):
		return
	await _pad(JOY_BUTTON_START)
	if not await _until("G: Start closes it", func() -> bool: return not _main.fault_list.visible):
		return
	await _pad(JOY_BUTTON_BACK)
	if not await _until("G: Back opens the pause menu", func() -> bool: return _menu.screen == "pause"):
		return
	var pause_rows: Array = _menu.row_ids()
	for i in pause_rows.find("main") - pause_rows.find(_menu.focused_id()):
		await _pad(JOY_BUTTON_DPAD_DOWN)
	if not await _until("G: the D-pad reaches Main menu", func() -> bool: return _menu.focused_id() == "main"):
		return
	await _pad(JOY_BUTTON_A)
	if not await _until("G: Main menu", func() -> bool: return _menu.screen == "main" and _menu.focused_id() == "start"):
		return
	_main.modes = modes_script.new()
	_report.append("G: the gamepad alone walked four modes into stop_line_only, Start toggled the list, Back and Main menu")


## H (items 1 and 7; E5): every text shown was a text, every screen fitted the window; Quit ends the game.
func _part_h() -> void:
	_report.append("H: %d texts on the screens %s, none empty or a key, each screen centred and within 1280 by 720, the tallest panels %s"
			% [_texts_seen, _screens_seen.keys(), _tallest])
	_report.append("H: the row holding the focus on the menu's one look for it, %s with a %d px line, on all %d rows looked at (%.2f:1 against the other rows as drawn, text %.2f:1, line %.2f:1); the dark layer under every screen, the panel opaque, both gone with the menu; D‑pad whole on one line of the keys"
			% [_chosen_look.bg_color.to_html(false), _chosen_look.border_width_bottom, _rows_looked, _least_against,
			_least_reads, _least_line])
	var rows: Array = _menu.row_ids()
	for i in rows.find("quit") - rows.find(_menu.focused_id()):
		await _key(KEY_DOWN)
	if not await _until("H: Down to Quit", func() -> bool: return _menu.focused_id() == "quit"):
		return
	_report.append("Quit sent at frame %d" % Engine.get_process_frames())
	_quit_sent = true
	await _key(KEY_ENTER)
	await _ticks(120)
	_quit_sent = false
	_finish(false, "H: the game still runs 120 frames after Quit")


func _exit_tree() -> void:
	if _done:
		return
	_done = true
	if _quit_sent:
		print("MENU OK " + "; ".join(PackedStringArray(_report)))
	else:
		print("MENU FAIL the game ended before the check did; " + "; ".join(PackedStringArray(_report)))


## The drive running was started through the menu: it got what the key of `exercise` gave before (on the streets the
## district's pack and profile too); a replay of it plays in the same exercise started as the key starts it.
func _same_as_keys(step: String, exercise: String, streets: bool) -> bool:
	var wanted := _today(exercise, streets)
	if not _expect("%s through the menu gives %s, as the key did (%s)" % [step, _simple_all(_main.started_with), wanted],
			_simple_all(_main.started_with) == wanted and _main.exercise == exercise):
		return false
	await _ticks(60)
	var replay := _files.path_join("replays/%s.replay" % exercise)
	var error: String = _main.sim.save_replay(replay)
	if not _expect("%s: the replay is saved (%s)" % [step, error], error == ""):
		return false
	if not await _to_main_menu(step):
		return false
	if not _expect("%s: started as its key starts it" % step, _main.start_exercise(exercise)):
		return false
	if not _expect("%s by the key gives the same (%s)" % [step, _simple_all(_main.started_with)],
			_simple_all(_main.started_with) == wanted):
		return false
	return await _plays(step + ": the menu's drive plays in the key's", replay)


## What a start by the keys gave the simulation before T-2149 (game/main.gd: VEHICLE_FILE, EXERCISE_FILE, RULES_FILE,
## on the streets WORLD_FILE of the district and PROFILE_FILE, and the seed 1), with the paths made simple.
func _today(exercise: String, streets: bool) -> Array:
	return [_simple("res://../data/vehicles/sedan.toml"), _simple("res://../data/exercises/%s.toml" % exercise),
			_simple("res://../data/rules/presets/default.toml"),
			_simple("res://../local/worlds/district.network") if streets else "",
			_simple("res://../data/rules/countries/generic-right.toml") if streets else "", 1]


## In a new drive of bay_forwards: moves off, rolls a metre and stops, as rewind_finish does; then, with the game
## taking no events, P finishes the exercise and the check waits until the bridge holds the finish, unread; a real
## Escape opens the pause menu, and the game takes events again. The finish must wait: the list closed, the pause
## menu open on Resume, the drive standing. With `settings`, the game takes events again only once Settings on the pause
## menu has opened the settings' list, so the finish reaches it there: for 30 frames the list stays closed and the
## settings open, the drive standing, and Escape returns to the pause menu on Settings.
func _finish_under_the_pause_menu(step: String, settings := false) -> bool:
	if not _expect(step + ": bay_forwards starts", _main.start_exercise("bay_forwards")):
		return false
	var sim: Node = _main.sim
	if not await _main.start_engine():
		return _expect(step + ": engine starts", false)
	sim.press("drive")
	if not await _until(step + ": the selector in D", func() -> bool: return _main.sim.selector() == "D"):
		return false
	var start: Vector3 = sim.car_position()
	_main.autopilot = {"throttle": 0.3, "brake": 0.0, "steer": 0.0, "handbrake": false}
	if not await _until(step + ": a metre rolled", func() -> bool: return _main.sim.car_position().distance_to(start) > 1.0):
		return false
	_main.autopilot = BRAKE
	var still := 0
	for i in STEP_LIMIT:
		still = still + 1 if absf(sim.speed_kmh()) < 0.5 else 0
		if still >= 10:
			break
		await get_tree().physics_frame
	if not _expect(step + ": the car stands", still >= 10):
		return false
	_main.set_process(false)
	sim.press("park")
	var finished := false
	for i in STEP_LIMIT:
		sim.poll()
		if sim.finished_at() >= 0:
			finished = true
			break
		await get_tree().physics_frame
	if not finished:
		_main.set_process(true)
		return _expect(step + ": P finishes the exercise", false)
	await _key(KEY_ESCAPE)
	if settings:
		var opened: bool = await _until(step + ": Escape opens the pause menu", func() -> bool: return _menu.screen == "pause")
		if opened:
			opened = await _choose_row(step + ": Settings", "settings")
		if opened:
			opened = await _until(step + ": the settings' list", func() -> bool: return _menu.screen == "settings")
		_main.set_process(true)
		if not opened:
			return false
		await _ticks(30)
		if not _expect(step + ": the finish waits through the settings: the list closed, the settings' list open (screen \"%s\")"
				% _menu.screen, not _main.fault_list.visible and _menu.screen == "settings"):
			return false
		if not await _stands(step + ": the drive stands under the settings, the finish waiting"):
			return false
		await _key(KEY_ESCAPE)
		if not await _until(step + ": Escape on the settings' list returns to the pause menu, on Settings",
				func() -> bool: return _menu.screen == "pause" and _menu.focused_id() == "settings"):
			return false
		return _expect(step + ": the finish still waits: the list closed", not _main.fault_list.visible)
	_main.set_process(true)
	if not await _until(step + ": Escape opens the pause menu", func() -> bool: return _menu.screen == "pause"):
		return false
	await _ticks(5)
	if not _expect(step + ": the finish waits: the list closed, the pause menu on Resume",
			not _main.fault_list.visible and _menu.screen == "pause" and _menu.focused_id() == "resume"):
		return false
	return await _stands(step + ": the drive stands, the finish waiting")


## From a drive or a menu: Escape until the pause menu shows, then Main menu (Down to it by the rows' order, Enter).
func _to_main_menu(step: String) -> bool:
	if _menu.screen == "main":
		return true
	await _key(KEY_ESCAPE)
	if not await _until(step + ": Escape opens the pause menu", func() -> bool: return _menu.screen == "pause"):
		return false
	if not await _choose_row(step + ": Main menu on the pause menu", "main"):
		return false
	return await _until(step + ": Main menu", func() -> bool: return _menu.screen == "main" and _menu.focused_id() == "start")


## From the main menu, on Start: Enter, Up or Down to the mode `mode_key`, Enter: the vehicle step.
func _to_vehicles(step: String, mode_key: String) -> bool:
	await _key(KEY_ENTER)
	if not await _until(step + ": Start opens the modes", func() -> bool: return _menu.screen == "mode"):
		return false
	var ids: Array = _menu.row_ids()
	var moves: int = ids.find(mode_key) - ids.find(_menu.focused_id())
	for i in absi(moves):
		await _key(KEY_DOWN if moves > 0 else KEY_UP)
	if not await _until(step + ": the focus on " + mode_key, func() -> bool: return _menu.focused_id() == mode_key):
		return false
	await _key(KEY_ENTER)
	return await _until(step + ": the vehicles", func() -> bool: return _menu.screen == "vehicle")


## On a screen of the menu: Up or Down to the row `id`, then Enter.
func _choose_row(step: String, id: String) -> bool:
	var ids: Array = _menu.row_ids()
	if not _expect("%s: the row %s is there" % [step, id], ids.has(id)):
		return false
	var moves: int = ids.find(id) - ids.find(_menu.focused_id())
	for i in absi(moves):
		await _key(KEY_DOWN if moves > 0 else KEY_UP)
	if not await _until(step + ": the focus on " + id, func() -> bool: return _menu.focused_id() == id):
		return false
	await _key(KEY_ENTER)
	return true


## The drive a choice started: the menu closed, its dark layer gone, and the simulation's ticks running.
func _drive_runs(step: String) -> bool:
	if not await _until(step + ": the menu closes", func() -> bool: return not _menu.visible):
		return false
	if not _shade_follows(step):
		return false
	var tick := _tick()
	return await _until(step + ": the ticks run", func() -> bool: return _tick() > tick + 5)


## Plays the replay in the file `replay` in the drive running: the bridge reads it, and the server plays it with no
## refusal shown.
func _plays(step: String, replay: String) -> bool:
	_main._message.text = ""
	var error: String = _main.sim.play_replay(replay)
	if not _expect("%s: the bridge reads the replay (%s)" % [step, error], error == ""):
		return false
	if not await _until(step, func() -> bool: return _main.sim.replay_end() >= 0 or _main._message.text.contains("refused")):
		return false
	return _expect("%s (replay to %d, message \"%s\")" % [step, _main.sim.replay_end(), _main._message.text],
			_main.sim.replay_end() >= 0 and not _main._message.text.contains("refused"))


## The drive stands: the tick read ten frames from now is the tick sixty frames after that.
func _stands(step: String) -> bool:
	await _ticks(10)
	var tick := _tick()
	await _ticks(60)
	return _expect("%s (tick %d, then %d)" % [step, tick, _tick()], _tick() == tick)


## The drive runs: its tick grows.
func _runs(step: String) -> bool:
	var tick := _tick()
	return await _until(step, func() -> bool: return _tick() > tick + 5)


## Notes the screen on show, after its layout: every text it shows (a setting's value among them) is not empty and not
## a key (a key without its text shows as the key), and its panel is centred and fits the game's window.
func _see() -> bool:
	await get_tree().process_frame
	await get_tree().process_frame
	var screen: String = _menu.screen
	var texts: Array[String] = [_menu.heading_text(), _menu.keys_text()]
	for id: String in _menu.row_ids():
		texts.append(_menu.row_title(id))
		if _menu.row_detail(id) != "":
			texts.append(_menu.row_detail(id))
		if _menu._values.has(id):
			texts.append(_menu.row_value(id))
	if _menu.note_text() != "":
		texts.append(_menu.note_text())
	for text in texts:
		if not _expect("H: the %s screen shows \"%s\"" % [screen, text], text != "" and not text.begins_with("menu.")
				and not text.begins_with("mode.") and not text.begins_with("settings.")
				and not text.begins_with("language.") and not text.contains("control.")):
			return false
	_texts_seen += texts.size()
	_screens_seen[screen] = true
	var panel: Rect2 = _menu.get_global_rect()
	var window := _window()
	var tallest: int = _tallest.get(screen, 0)
	_tallest[screen] = maxi(tallest, roundi(panel.size.y))
	if not _expect("H: the %s screen's panel %s is centred in the game's window %s and inside it" % [screen, panel,
			window], panel.get_center().is_equal_approx(window.get_center()) and window.encloses(panel)):
		return false
	return _chosen_row_shows(screen) and _shade_follows("H: the %s screen" % screen) and _keys_keep_dpad(screen)


## The row that holds the focus shows at a glance, the same way on every screen: every row's button takes its look for
## the focus from the menu's theme, one look for all, which fills the row with an opaque background of at least 3:1
## against another row as drawn (its own translucent colour over the panel's), keeps a light line along its foot, and
## carries the row's text at 4.5:1 or more; and only the row that holds the focus draws it.
func _chosen_row_shows(screen: String) -> bool:
	var focused: String = _menu.focused_id()
	if not _expect("H: on the %s screen a row holds the focus" % screen, focused != ""):
		return false
	var panel := _menu.get_theme_stylebox("panel") as StyleBoxFlat
	for id: String in _menu.row_ids():
		var button: Button = _menu._buttons[id]
		var look := button.get_theme_stylebox("focus") as StyleBoxFlat
		var normal := button.get_theme_stylebox("normal") as StyleBoxFlat
		if _chosen_look == null:
			_chosen_look = look
		if not _expect("H: the %s screen's row %s takes the menu's look for the focus (%s, the first screen's %s)" % [screen,
				id, look, _chosen_look], look != null and look == _chosen_look and normal != null):
			return false
		var text: Color = button.get_theme_color("font_focus_color")
		# Another row as drawn: its own background, translucent, over the panel's.
		var row: Color = panel.bg_color.blend(normal.bg_color) if panel != null else normal.bg_color
		var against := _contrast(look.bg_color, row)
		var reads := _contrast(text, look.bg_color)
		var line := _contrast(look.border_color, look.bg_color)
		if not _expect("H: the look for the focus on the %s screen fills the row (%s, opaque %s), %.2f:1 against another row as drawn %s, its text %s at %.2f:1, a line of %d px along its foot at %.2f:1"
				% [screen, look.bg_color, look.bg_color.a == 1.0, against, row, text, reads,
				look.border_width_bottom, line], look.draw_center and look.bg_color.a == 1.0 and against >= 3.0
				and reads >= 4.5 and look.border_width_bottom >= 2 and line >= 3.0):
			return false
		if not _expect("H: on the %s screen only the row %s holds the focus (the row %s: %s)" % [screen, focused, id,
				button.has_focus()], button.has_focus() == (id == focused)):
			return false
		# A setting's value, at the row's right, takes its title's colour, the focus's while the row holds it, so that it
		# reads as the title does.
		if _menu._values.has(id):
			var value: Label = _menu._values[id]
			var title: Color = button.get_theme_color("font_focus_color" if id == focused else "font_color")
			if not _expect("H: on the %s screen the value of the row %s is in its title's colour (%s, the title's %s)" % [
					screen, id, value.get_theme_color("font_color"), title], value.get_theme_color("font_color") == title):
				return false
		_rows_looked += 1
		_least_against = minf(_least_against, against)
		_least_reads = minf(_least_reads, reads)
		_least_line = minf(_least_line, line)
	return true


## The dark layer under the menu (game/main.gd) shows exactly while the menu does; then it covers the whole window,
## dark and translucent, drawn right under the menu and over everything else on the game's one canvas layer, and the
## panel's own background is opaque, so nothing of the drive shows through the panel either.
func _shade_follows(step: String) -> bool:
	var shade: ColorRect = _main._shade
	if not _expect("%s: the dark layer is %s and the menu %s" % [step, "shown" if shade.visible else "hidden",
			"open" if _menu.visible else "closed"], shade.visible == _menu.visible):
		return false
	if not _menu.visible:
		return true
	var layer := _menu.get_parent()
	if not _expect("%s: the dark layer %s (alpha %.2f) covers the window %s with %s, at %d of the layer's %d, the menu at %d"
			% [step, shade.color, shade.color.a, get_viewport().get_visible_rect(), shade.get_global_rect(),
			shade.get_index(), layer.get_child_count(), _menu.get_index()],
			shade.color.srgb_to_linear().get_luminance() < 0.01 and shade.color.a > 0.0 and shade.color.a < 1.0
			and shade.get_global_rect().is_equal_approx(get_viewport().get_visible_rect())
			and shade.get_parent() == layer and _menu.get_index() == layer.get_child_count() - 1
			and shade.get_index() == _menu.get_index() - 1):
		return false
	var panel := _menu.get_theme_stylebox("panel") as StyleBoxFlat
	return _expect("%s: the panel's background %s is opaque, so nothing of the drive shows through it" % [step,
			panel.bg_color if panel != null else "(none)"], panel != null and panel.draw_center and panel.bg_color.a == 1.0)


## The line of keys writes D‑pad with the non-breaking hyphen (U+2011), never with a hyphen-minus a wrapped line may
## break at; the fonts, with the text server's fallbacks, have a glyph for every character of it; and laid out at the
## panel's width the word stands on one line.
func _keys_keep_dpad(screen: String) -> bool:
	var label: Label = _menu._keys
	var text := label.text
	var at := text.find("D‑pad")
	if not _expect("H: the %s screen's line of keys writes D‑pad with the non-breaking hyphen: \"%s\"" % [screen,
			text], at >= 0 and not text.to_lower().contains("d-pad")):
		return false
	var missing := _missing_glyphs(text, label.get_theme_font("font"), label.get_theme_font_size("font_size"))
	if not _expect("H: the fonts draw every character of the line of keys (missing: %s)" % [missing], missing.is_empty()):
		return false
	var first := label.get_character_bounds(at)
	var last := label.get_character_bounds(at + 4)
	return _expect("H: on the %s screen D‑pad stands on one line of the line of keys (D at %s, d at %s, %d lines at %.0f px)"
			% [screen, first, last, label.get_line_count(), label.size.x], first.has_area() and last.has_area()
			and is_equal_approx(first.position.y, last.position.y))


## The characters of `text` that `font` at `size`, with the fallbacks the text server finds, has no glyph for.
func _missing_glyphs(text: String, font: Font, size: int) -> Array[String]:
	var line := TextLine.new()
	line.add_string(text, font, size)
	var server := TextServerManager.get_primary_interface()
	var missing: Array[String] = []
	for glyph: Dictionary in server.shaped_text_get_glyphs(line.get_rid()):
		if glyph["index"] == 0 or not glyph["font_rid"].is_valid():
			missing.append("U+%04X" % text.unicode_at(glyph["start"]))
	return missing


## The contrast of two colours as WCAG defines it: from 1 (none) to 21 (black on white).
func _contrast(a: Color, b: Color) -> float:
	var la := a.srgb_to_linear().get_luminance()
	var lb := b.srgb_to_linear().get_luminance()
	return (maxf(la, lb) + 0.05) / (minf(la, lb) + 0.05)


## The row holding the focus is in view, after the layout: its button and its detail, each inside the game's window and
## inside every control around it that clips what it holds.
func _in_view(step: String) -> bool:
	await get_tree().process_frame
	await get_tree().process_frame
	var holder := get_viewport().gui_get_focus_owner()
	if not _expect(step + ": a row of the menu holds the focus", holder != null and _menu.is_ancestor_of(holder)):
		return false
	var id: String = _menu.focused_id()
	var parts: Array[Control] = [holder]
	if _menu._details.has(id):
		parts.append(_menu._details[id])
	for part in parts:
		var view := _window()
		var around := part.get_parent_control()
		while around != null:
			if around.clip_contents:
				view = view.intersection(around.get_global_rect())
			around = around.get_parent_control()
		var rect := part.get_global_rect()
		if not _expect("%s: the %s of the row %s at %s is in view, %s" % [step, "button" if part == holder else "detail",
				id, rect, view], view.grow(0.5).encloses(rect)):
			return false
	return true


## The game's window (game/project.godot) where it would stand: without a screen the window is 64 by 64, so the game's
## is centred on it, as the menu is.
func _window() -> Rect2:
	var size := Vector2(ProjectSettings.get_setting("display/window/size/viewport_width"),
			ProjectSettings.get_setting("display/window/size/viewport_height"))
	return Rect2(get_viewport().get_visible_rect().get_center() - size / 2, size)


## Presses and releases `key`, a real key event through Godot's input routing, then waits two physics frames.
func _key(key: Key) -> void:
	for pressed: bool in [true, false]:
		var event := _key_event(key)
		event.pressed = pressed
		Input.parse_input_event(event)
	await _ticks(2)


## Presses and releases the gamepad's `button` (of device 0; the game binds every gamepad), then waits two physics frames.
func _pad(button: JoyButton) -> void:
	for pressed: bool in [true, false]:
		var event := _pad_event(button)
		event.pressed = pressed
		Input.parse_input_event(event)
	await _ticks(2)


func _key_event(key: Key) -> InputEventKey:
	var event := InputEventKey.new()
	event.keycode = key
	event.physical_keycode = key
	event.pressed = true
	return event


func _pad_event(button: JoyButton) -> InputEventJoypadButton:
	var event := InputEventJoypadButton.new()
	event.device = 0
	event.button_index = button
	event.pressed = true
	return event


## Waits `count` physics frames: about `count` ticks of the simulation, which runs on the clock.
func _ticks(count: int) -> void:
	for i in count:
		await get_tree().physics_frame


## Waits until `condition` holds, a physics frame at a time; after STEP_LIMIT frames the check fails, naming `step`.
func _until(step: String, condition: Callable) -> bool:
	for i in STEP_LIMIT:
		if _done:
			return false
		if condition.call():
			return true
		await get_tree().physics_frame
	_finish(false, "%s: not reached in %d frames; %s" % [step, STEP_LIMIT, _state()])
	return false


## Fails the check, naming `step` and what the game shows, unless `ok`.
func _expect(step: String, ok: bool) -> bool:
	if not ok and not _done:
		_finish(false, "%s; %s" % [step, _state()])
	return ok and not _done


## What the game shows, for a failure's message.
func _state() -> String:
	return "screen \"%s\", rows %s, focus \"%s\", exercise %s, mode %s, tick %d, list %s, failure \"%s\", message \"%s\"" % [
			_menu.screen, _menu.row_ids(), _menu.focused_id(), _main.exercise, _main.mode, _tick(),
			"open" if _main.fault_list.visible else "closed", _main.failure, _main._message.text]


func _tick() -> int:
	return _main.sim.tick() if _main.sim != null else -1


## The modes' description as the check reads it itself: one dictionary per row, by the header's names.
func _read_modes(path: String) -> Array[Dictionary]:
	var rows: Array[Dictionary] = []
	var csv := FileAccess.open(ProjectSettings.globalize_path(path), FileAccess.READ)
	if csv == null:
		return rows
	var header := csv.get_csv_line()
	while not csv.eof_reached():
		var line := csv.get_csv_line()
		if line.size() == header.size():
			var row := {}
			for i in header.size():
				row[header[i]] = line[i]
			rows.append(row)
	return rows


## The .toml files directly in `folder`, as simple file system paths, in their order.
func _toml_files(folder: String) -> Array[String]:
	var found: Array[String] = []
	var path := ProjectSettings.globalize_path(folder)
	for name in DirAccess.get_files_at(path):
		if name.get_extension() == "toml":
			found.append(path.path_join(name).simplify_path())
	found.sort()
	return found


## The menu's row ids, the paths among them made simple.
func _row_paths() -> Array[String]:
	var ids: Array[String] = []
	for id: String in _menu.row_ids():
		ids.append(id if id == "back" else id.simplify_path())
	return ids


## The id of the row whose path is `path` (simple), or "".
func _row_with_path(path: String) -> String:
	for id: String in _menu.row_ids():
		if id.simplify_path() == path:
			return id
	return ""


func _simple(path: String) -> String:
	return ProjectSettings.globalize_path(path).simplify_path() if path != "" else ""


func _simple_all(values: Array) -> Array:
	var simple := []
	for value in values:
		simple.append(_simple(value) if value is String else value)
	return simple


func _finish(ok: bool, detail: String) -> void:
	if _done:
		return
	_done = true
	print(("MENU OK " if ok else "MENU FAIL ") + detail)
	get_tree().quit(0 if ok else 1)
