# T-2265: the inputs shown beside the instruments, through the game's own settings and input map.
#   run="$(mktemp -d "$PWD/local/checks/drive_help_bindings.XXXXXX")"
#   ./run.sh --headless --log-file "$run/check.log" res://tests/drive_help_bindings.tscn --quit-after 600 -- --run-dir="$run"
extends Node

const LocalHome := preload("res://local_home.gd")
var _wrong := PackedStringArray()


func _ready() -> void:
	if not LocalHome.inside():
		_finish(LocalHome.outside())
		return
	var main: Node = load("res://main.tscn").instantiate()
	add_child(main)
	if main.sim == null or not main.start_exercise("free"):
		_finish("free driving did not start")
		return
	var help: Label = main._help
	var defaults := help.text
	_shows(help, ["Accelerate [W, Up · Right trigger]", "Handbrake [Space · A]", "Look in centre mirror [C]",
			"Look left (stick) [Right stick left]", "Fault list [Tab · Start]", "Take over the replay [T]",
			"1–6 exercises", "0 free driving", "Back or pause [Escape · Back]"])
	print("DRIVE HELP BINDINGS list ", main.fault_list._hint.text)
	var long_look := {"look_right_shoulder": {"keys": ["Kp Multiply"], "pad": "right_stick"}}
	main.settings.set_value("game", "show_keys", false)
	main.settings.set_value("controls", "bindings", long_look.merged({
		"save_replay": {"keys": []}, "take_over": {"keys": [], "pad": "paddle1"},
		"accelerate": {"keys": ["F13", "F14"], "pad": "left_y-"},
	}))
	if help.visible:
		_wrong.append("changing a control showed hidden help")
	main.settings.set_value("game", "show_keys", true)
	_shows(help, ["Look over right shoulder [Kp Multiply · Right stick press]", "Save the replay [none]",
			"Take over the replay [Paddle 1]", "Accelerate [F13, F14 · Left stick up]"])
	if not help.visible or help.text.contains("[T]") or help.text.contains("[K]"):
		_wrong.append("hidden or still naming default keys")
	main.settings.set_value("controls", "bindings", long_look)
	for size: Vector2i in [Vector2i(1280, 720), Vector2i(960, 540)]:
		get_window().size = size
		await get_tree().process_frame
		await get_tree().process_frame
		var rect := help.get_global_rect()
		var cluster: Rect2 = main._instruments.get_global_rect()
		print("DRIVE HELP BINDINGS ", size, " help ", rect, " font ", help.label_settings.font_size,
				" instruments ", cluster)
		if not Rect2(Vector2.ZERO, size).encloses(rect) or rect.end.x > cluster.position.x \
				or not is_equal_approx(rect.end.x, cluster.position.x - 24.0) \
				or rect.position.y < main._instruction.position.y + main._instruction.get_line_height():
			_wrong.append("the help does not fit beside the instruments at %s" % size)
	main.settings.reset_page("controls")
	if help.text != defaults:
		_wrong.append("Defaults did not restore the help")
	if not main.start_exercise("district") or help.text.contains("1–6 exercises") or not help.text.contains("top view for the map"):
		_wrong.append("the help did not follow the mode")
	_finish("; ".join(_wrong))


func _shows(help: Label, examples: Array) -> void:
	var words := help.text.replace("\u00a0", " ")
	for example: String in examples:
		if not words.contains(example):
			_wrong.append("missing " + example)


func _finish(problem: String) -> void:
	if problem != "":
		print("DRIVE HELP BINDINGS FAIL ", problem)
	else:
		print("DRIVE HELP BINDINGS OK keys, buttons, axes, multiple, unassigned, hidden and restored")
	get_tree().quit(0 if problem == "" else 1)
