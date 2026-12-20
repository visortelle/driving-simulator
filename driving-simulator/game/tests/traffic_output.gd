# Both window checks reserve a new directory before the drive. A reused run or a link cannot replace earlier evidence.
extends RefCounted


static func create_folder(args: PackedStringArray) -> String:
	var run := ""
	for arg in args:
		if arg.begins_with("--run-dir="):
			run = arg.trim_prefix("--run-dir=").simplify_path()
	var checks := ProjectSettings.globalize_path("res://../local/checks").simplify_path()
	if run.get_base_dir() != checks or not DirAccess.dir_exists_absolute(run) or DirAccess.open(checks).is_link(run.get_file()):
		return ""
	var folder := "res://../local/checks".path_join(run.get_file()).path_join("traffic")
	return folder if DirAccess.make_dir_absolute(folder) == OK else ""
