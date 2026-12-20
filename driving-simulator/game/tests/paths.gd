# Checks where this Godot build keeps its own folders (its settings, caches and the game's data): in local/ when it
# was started through run.sh, which points HOME into local/ before Godot starts. Prints "PATHS OK ..." with the
# four folders and exits 0, or "PATHS FAIL ..." and exits 1 when they are elsewhere (started without run.sh, so
# Godot's start-up has already used the real home). It writes nothing. On macOS, Godot 4.7.2 does not read
# XDG_CONFIG_HOME, XDG_DATA_HOME or XDG_CACHE_HOME; it builds its folders from HOME.
# Run from the driving-simulator folder:
#   ./run.sh --headless --log-file "$PWD/local/logs/paths.log" res://tests/paths.tscn --quit-after 60
extends Node

const LocalHome := preload("res://local_home.gd")


func _ready() -> void:
	var inside := LocalHome.inside()
	print(("PATHS OK %s" if inside else "PATHS FAIL %s: " + LocalHome.outside()) % [LocalHome.folders()])
	get_tree().quit(0 if inside else 1)
