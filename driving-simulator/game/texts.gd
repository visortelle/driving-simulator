# The game's texts: reads data/text/texts.csv (one row per stable key, one column per language) and looks texts up by
# key, falling back cell by cell to English and then to the key itself. Both fixed speeds ({kmh:N}, N whole km/h)
# and the recorded contact speeds use speed_text. Fixed speeds are formatted at load and when the unit changes.
extends RefCounted

const Settings = preload("res://settings.gd")
const FILE := "res://../data/text/texts.csv"

## The texts' file, and the language whose column is in use: English when the file has no column for the one asked.
var file := FILE
var language := "en"
## The unit {kmh:N} shows in: "kmh" or "mph".
var units := "kmh"

## The texts as the file has them, and as they show.
var _raw := {}
var _texts := {}
## The file's languages (its columns after the key), and each one's own name, from language.name in its column.
var _columns: Array[String] = []
var _names := {}


func _init(wanted := "en", path := FILE) -> void:
	file = path
	var csv := FileAccess.open(ProjectSettings.globalize_path(path), FileAccess.READ)
	if csv == null:
		push_error("cannot read " + ProjectSettings.globalize_path(path))
		return
	var header := csv.get_csv_line()
	for i in range(1, header.size()):
		_columns.append(header[i])
	var english := header.find("en")
	var column := header.find(wanted)
	if column < 1:
		column = english
	language = header[column] if column >= 1 else "en"
	while not csv.eof_reached():
		var row := csv.get_csv_line()
		if row.size() <= english or row[0] == "":
			continue
		_raw[row[0]] = row[column] if column < row.size() and row[column] != "" else row[english]
		if row[0] == "language.name":
			for i in range(1, mini(row.size(), header.size())):
				if row[i] != "":
					_names[header[i]] = row[i]
	_format()


## The text under `key`, or the key itself when the file has none.
func text(key: String) -> String:
	return _texts.get(key, key)


## The file's languages, in its columns' order.
func languages() -> Array[String]:
	return _columns.duplicate()


## A language's own name (language.name in its column), or its code when it has none.
func language_name(code: String) -> String:
	return _names.get(code, code)


## Shows every {kmh:N} in `unit` from now on: "kmh" or "mph".
func set_units(unit: String) -> void:
	units = unit
	_format()


func speed_text(kmh: float) -> String:
	var name: String = _raw.get("settings.game.units." + units, units)
	return "%d %s" % [roundi(Settings.speed(kmh, units)), name]


func contact_speeds(pair: PackedFloat32Array) -> String:
	return text("drive.contact_speeds").format({"mine": speed_text(pair[0]), "other": speed_text(pair[1])})


func _format() -> void:
	for key: String in _raw:
		var rest: String = _raw[key]
		var shown := ""
		var at := rest.find("{kmh:")
		while at >= 0 and rest.find("}", at) >= 0:
			var end := rest.find("}", at)
			var kmh := float(rest.substr(at + 5, end - at - 5))
			shown += rest.substr(0, at) + speed_text(kmh)
			rest = rest.substr(end + 1)
			at = rest.find("{kmh:")
		_texts[key] = shown + rest
