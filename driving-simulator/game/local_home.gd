# For the checks in tests/: whether Godot keeps its own folders (its settings, caches and the game's user data) in
# the project's git-ignored local/godot-home/, as it does when started through run.sh, which points HOME there
# before Godot starts (Godot builds those folders from HOME; tests/paths.tscn shows where they are). A check
# started any other way fails at once: Godot's start-up has then already used the real home, and the check must
# not add to that. The game itself never checks this: a player's data stays where Godot keeps it.
extends RefCounted


## Godot's own folders: settings, data, caches and the game's user data.
static func folders() -> Array[String]:
	return [OS.get_config_dir(), OS.get_data_dir(), OS.get_cache_dir(), OS.get_user_data_dir()]


## Whether all of Godot's own folders lie in the project's local/ folder.
static func inside() -> bool:
	var local := ProjectSettings.globalize_path("res://").path_join("../local").simplify_path() + "/"
	return folders().all(func(folder: String) -> bool: return folder.begins_with(local))


## The reason a check gives when it was not started through run.sh.
static func outside() -> String:
	return "started without run.sh: Godot's folders are outside local/ (%s)" % OS.get_user_data_dir()
