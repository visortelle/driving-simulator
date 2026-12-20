# T-2276: the mode note and the drive's reminder follow the profile given to the real simulation.
#   run="$(mktemp -d "$PWD/local/checks/practice_profile_text.XXXXXX")"
#   ./run.sh --headless --log-file "$run/check.log" res://tests/practice_profile_text.tscn --quit-after 600 -- --run-dir="$run"
extends Node

const LocalHome := preload("res://local_home.gd")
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
	var folder := run.path_join("files")
	if run.get_base_dir() != checks or not DirAccess.dir_exists_absolute(run) \
			or DirAccess.open(checks).is_link(run.get_file()) or DirAccess.make_dir_absolute(folder) != OK:
		_finish("give --run-dir a fresh folder under local/checks")
		return
	get_window().size = Vector2i(960, 540)
	_main = load("res://main.tscn").instantiate()
	add_child(_main)
	if _main.sim == null:
		_finish(_main.failure)
		return
	_main.settings.set_value("game", "show_keys", false)
	_main.settings.set_value("game", "show_goal", false)
	if not await _check("district_route", true):
		return
	# The fault list's inputs share a line with the reminder. Try the long names from the controls check.
	_main.settings.set_value("controls", "bindings", {
			"fault_list": {"keys": ["On-screen keyboard"], "pad": "right_stick"}})
	if not await _check("district_route", true):
		return
	_main.settings.reset_page("controls")
	if not await _check("free", true):
		return
	# Both screens must follow a change to the text file.
	var copy := folder.path_join("texts.csv")
	var csv := FileAccess.open(copy, FileAccess.WRITE)
	if csv == null:
		_finish("could not write the test texts")
		return
	csv.store_string(FileAccess.get_file_as_string(ProjectSettings.globalize_path(_main.texts.file))
			.replace(_main.texts.text("menu.mode.practice"), "Test note")
			.replace(_main.texts.text("drive.practice_rules"), "Test reminder (%s)"))
	csv.close()
	_main.texts = load("res://texts.gd").new("en", copy)
	# Keep the same path, profile name and rules. Change the grade and description independently.
	var source := FileAccess.get_file_as_string(_main.profile_file)
	_main.profile_file = folder.path_join("profile.toml")
	for pair: Array in [["A", "sourced"], ["C", "sourced"], ["A", "placeholder"], ["C", "placeholder"]]:
		var file := FileAccess.open(_main.profile_file, FileAccess.WRITE)
		if file == null:
			_finish("could not write the test profile")
			return
		file.store_string(source.replace("Grade: C", "Grade: " + pair[0]).replace(
				"Description: placeholder", "Description: " + pair[1]))
		file.close()
		if not await _check("district", pair == ["C", "placeholder"]):
			return
	_finish("")


func _check(exercise: String, practice: bool) -> bool:
	_main._open_mode_menu()
	await get_tree().process_frame
	await get_tree().process_frame
	var window := get_viewport().get_visible_rect()
	var note: String = _main._menu.note_text()
	if note != (_main.texts.text("menu.mode.practice") if practice else "") \
			or _main._menu._note.is_visible_in_tree() != practice or not window.encloses(_main._menu.get_global_rect()):
		_finish("mode menu for %s, practice %s, got '%s'" % [exercise, practice, note])
		return false
	if not _main.start_exercise(exercise):
		_finish(_main.failure)
		return false
	await get_tree().process_frame
	await get_tree().process_frame
	var streets := exercise != "free"
	var key := "drive.practice_rules" if practice and streets else "drive.rules"
	var rules: String = _main.texts.text(key) % _main.sim.rules_id()
	var task: Label = _main._task
	print("PRACTICE PROFILE TEXT ", note, " | ", task.text, " | ", task.get_global_rect())
	if _main.started_with[4] != (_main.profile_file if streets else "") \
			or not task.is_visible_in_tree() or not window.encloses(task.get_global_rect()) or not task.text.ends_with(rules):
		_finish("expected %s on the drive with the selected profile" % rules)
		return false
	return true


func _finish(problem: String) -> void:
	if problem != "":
		print("PRACTICE PROFILE TEXT FAIL ", problem)
	else:
		print("PRACTICE PROFILE TEXT OK mode menu, both street drives, training ground and profile changes")
	get_tree().quit(0 if problem == "" else 1)
