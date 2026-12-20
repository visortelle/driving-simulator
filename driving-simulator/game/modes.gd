# The modes the menu offers, from data/modes/modes.csv, in its order: each with its key, the text keys of its title
# and description, its exercises (where there are several, the number keys start them by their place, from 0), the
# exercise a drive in it starts in, and the road network it drives on ("" for none). Columns are found by the header's
# names, so a later column changes no reader.
extends RefCounted

const FILE := "res://../data/modes/modes.csv"

var _modes: Array[Dictionary] = []


func _init(file := FILE) -> void:
	var csv := FileAccess.open(ProjectSettings.globalize_path(file), FileAccess.READ)
	if csv == null:
		push_error("cannot read " + ProjectSettings.globalize_path(file))
		return
	var header := csv.get_csv_line()
	while not csv.eof_reached():
		var line := csv.get_csv_line()
		if line.size() < header.size():
			continue
		var row := {}
		for i in header.size():
			row[header[i]] = line[i]
		_modes.append({"key": row.get("key", ""), "title": row.get("title", ""),
				"description": row.get("description", ""), "exercises": String(row.get("exercises", "")).split(" ", false),
				"first": row.get("first", ""), "world": row.get("world", "")})


## The modes, in the file's order: {key, title, description, exercises (a PackedStringArray), first, world}.
func all() -> Array[Dictionary]:
	return _modes


## The mode with the key `key`, or {}.
func get_mode(key: String) -> Dictionary:
	for mode in _modes:
		if mode["key"] == key:
			return mode
	return {}


## The first mode whose exercises hold `exercise`, or {}.
func mode_of(exercise: String) -> Dictionary:
	for mode in _modes:
		if (mode["exercises"] as PackedStringArray).has(exercise):
			return mode
	return {}
