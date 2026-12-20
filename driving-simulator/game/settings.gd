# The player's settings (T-2150): every setting's page, kind, default, values and preset values come from the
# description, data/settings/settings.csv; what the player changed is kept in user://settings.json, in Godot's folder
# for the user's data, as one JSON object: "version", then one object per page holding only the keys the player
# changed, so a default changed later reaches everyone who never changed that setting. Content the store does not
# know (a later version's keys and pages, a hand edit) is kept as Godot parsed it and written back with full precision.
#
# Every write is one verified replace: the bytes go to a temporary file beside the target, are read back and compared,
# and only then renamed over it, so a game that stops part-way leaves the old file or the new one, and a write that
# fails without saying so is caught before it replaces anything. Nothing forces the data onto the disk, so nothing is
# claimed about a power cut. A file that cannot be read, or that a newer game wrote, is left as it is, and the session's
# changes then take effect without being saved; a damaged file or page is kept as settings.damaged.json and replaced.
# `message` names the text that tells the player, and `detail` the error's words (file names only, no folders).
#
# Made by game/main.gd (or handed to it by a check); the screens (game/settings_menu.gd, game/controls_menu.gd) change
# it, and `changed` tells main, which puts each value into effect (game/settings_engine.gd, game/controls.gd, the game
# page in main). It knows nothing of the simulation.
extends RefCounted

## A setting changed: one signal per key, after the change was saved (or failed to be).
signal changed(page: String, key: String)

const FILE := "user://settings.json"
const VERSION := 1
const DESCRIPTION := "res://../data/settings/settings.csv"
## The international mile in kilometres, exactly: 1,609.344 m by the international yard and pound agreement of 1959
## (grade A, a definition).
const KM_PER_MILE := 1.609344
const CUSTOM := "custom"
const PRESETS: Array[String] = ["low", "medium", "high"]

## The settings file as a file system path, or "" for a store kept in memory.
var path := ""
## The text key of what the player must be told ("" when nothing), and the error's own words.
var message := ""
var detail := ""
## The page a damaged-page message is about.
var message_page := ""
## False while the session's changes are kept in memory only: after a file that could not be read, a newer file, or
## a failed backup.
var saving := true

var _pages: Array[String] = []
## Per page, its rows in order: {key, kind, default, values, presets}, the default and the preset values typed.
var _rows := {}
var _data := {"version": VERSION}


## A store on the settings file `file` (a path or a user:// path), or in memory when `file` is "", with the settings
## the description `description` lists.
func _init(file := "", description := DESCRIPTION) -> void:
	_read_description(description)
	if file != "":
		path = ProjectSettings.globalize_path(file)
		_load()


## The description's pages, in order.
func pages() -> Array[String]:
	return _pages.duplicate()


## The page's rows, in order, each {key, kind, default, values, presets}: a copy.
func rows(page: String) -> Array:
	return _rows.get(page, []).duplicate(true)


## The setting's value: the one kept when its kind accepts it, else its default; for the preset row, the preset.
func value(page: String, key: String):
	var row := _row(page, key)
	if row.is_empty():
		push_error("settings: no setting %s.%s" % [page, key])
		return null
	if row["kind"] == "preset":
		return preset(page)
	var stored = _data.get(page)
	if stored is Dictionary and stored.has(key) and _accepts(row, stored[key]):
		return _typed(row, stored[key])
	return _typed(row, row["default"])


## Changes one setting, saves, and tells. The preset row sets its preset's values. A setting the description lacks, or
## a value its kind refuses, is refused: nothing changes, and it returns false.
func set_value(page: String, key: String, new_value) -> bool:
	var row := _row(page, key)
	if not row.is_empty() and row["kind"] == "preset":
		if not row["values"].has(new_value):
			push_error("settings: %s.%s has no preset %s" % [page, key, new_value])
			return false
		return set_values(page, preset_values(page, new_value))
	return set_values(page, {key: new_value})


## Changes several settings of one page together: every value is checked first, then all are kept, saved once, and
## each told.
func set_values(page: String, values: Dictionary) -> bool:
	for key: String in values:
		var row := _row(page, key)
		if row.is_empty() or row["kind"] == "preset" or not _accepts(row, values[key]):
			push_error("settings: %s.%s refuses %s" % [page, key, values[key]])
			return false
	var stored := _writable_page(page)
	for key: String in values:
		stored[key] = _typed(_row(page, key), values[key])
	_save()
	for key: String in values:
		changed.emit(page, key)
	return true


## Every setting of the page back to its default: the keys the description names leave the file, a later version's
## stay; saved once, each told.
func reset_page(page: String) -> void:
	var stored = _data.get(page)
	for row: Dictionary in _rows.get(page, []):
		if stored is Dictionary:
			stored.erase(row["key"])
	_save()
	for row: Dictionary in _rows.get(page, []):
		if row["kind"] != "preset":
			changed.emit(page, row["key"])


## The page's preset: the first whose values every row it sets holds, else "custom"; "" on a page with no preset.
func preset(page: String) -> String:
	var names: Array = []
	for row: Dictionary in _rows.get(page, []):
		if row["kind"] == "preset":
			names = row["values"]
	if names.is_empty():
		return ""
	for name: String in names:
		var holds := true
		for row: Dictionary in _rows[page]:
			if row["presets"].has(name) and not _same(value(page, row["key"]), row["presets"][name]):
				holds = false
				break
		if holds:
			return name
	return CUSTOM


## The values the preset `name` sets on the page, by key.
func preset_values(page: String, name: String) -> Dictionary:
	var values := {}
	for row: Dictionary in _rows.get(page, []):
		if row["presets"].has(name):
			values[row["key"]] = row["presets"][name]
	return values


## A speed in km/h shown in `unit`: km/h, or mph by the international mile.
static func speed(kmh: float, unit: String) -> float:
	return kmh / KM_PER_MILE if unit == "mph" else kmh


## Reads the description as game/modes.gd reads the modes: lines by get_csv_line, columns by the header's names, short
## rows skipped; it also skips the comment's lines (the first field starts with #) and empty lines.
func _read_description(description: String) -> void:
	var file := FileAccess.open(ProjectSettings.globalize_path(description), FileAccess.READ)
	if file == null:
		push_error("settings: cannot read " + description.get_file())
		return
	var header := PackedStringArray()
	var columns := {}
	while not file.eof_reached():
		var line := file.get_csv_line()
		if line.is_empty() or line[0].strip_edges() == "" or line[0].begins_with("#"):
			continue
		if header.is_empty():
			header = line
			for name: String in ["page", "key", "kind", "default", "values", "low", "medium", "high"]:
				columns[name] = header.find(name)
				if columns[name] < 0:
					push_error("settings: %s has no column %s" % [description.get_file(), name])
					return
			continue
		if line.size() < header.size():
			continue
		var page: String = line[columns["page"]].strip_edges()
		var kind: String = line[columns["kind"]].strip_edges()
		var presets := {}
		for name: String in PRESETS:
			var preset_text: String = line[columns[name]].strip_edges()
			if preset_text != "":
				presets[name] = _typed_text(kind, preset_text)
		if not _pages.has(page):
			_pages.append(page)
			_rows[page] = []
		_rows[page].append({"key": line[columns["key"]].strip_edges(), "kind": kind,
				"default": _typed_text(kind, line[columns["default"]].strip_edges()),
				"values": Array(line[columns["values"]].strip_edges().split(" ", false)), "presets": presets})


## Reads the file, in the order the store's rules give: no file; a file that cannot be read; empty, not JSON, not an
## object or with no usable version, damaged; newer; damaged pages; refused values, which read as the defaults.
func _load() -> void:
	if not FileAccess.file_exists(path):
		return
	var read := _read_bytes()
	var bytes: PackedByteArray = read[0]
	if read[1] != "":
		saving = false
		_tell("settings.message.unreadable", read[1], true)
		return
	if bytes.is_empty():
		_damaged(bytes, "the file is empty")
		return
	var json := JSON.new()
	if json.parse(bytes.get_string_from_utf8()) != OK:
		_damaged(bytes, "%s, line %d" % [json.get_error_message(), json.get_error_line()])
		return
	var parsed = json.data
	if not parsed is Dictionary:
		_damaged(bytes, "the file holds no object")
		return
	var version = parsed.get("version")
	if not (version is int or version is float) or not is_finite(float(version)) \
			or float(version) != floorf(float(version)) or version < 1:
		_damaged(bytes, "its version is %s" % [version])
		return
	_data = parsed
	_warn_refused()
	if version > VERSION:
		saving = false
		_tell("settings.message.newer", "version %d" % int(version), false)
		return
	_data["version"] = VERSION
	var damaged: Array[String] = []
	for page: String in _pages:
		if _data.has(page) and not _data[page] is Dictionary:
			damaged.append(page)
	if not damaged.is_empty():
		_damaged_pages(bytes, damaged)


## The file's bytes, read whole, and "" or the reason the read failed: a file that would not open, fewer bytes than its
## length, or an error.
func _read_bytes() -> Array:
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return [PackedByteArray(), "%s: %s" % [path.get_file(), error_string(FileAccess.get_open_error())]]
	var length := file.get_length()
	var bytes := file.get_buffer(length)
	var error := file.get_error()
	file.close()
	if bytes.size() != length:
		return [bytes, "%s: %d of its %d bytes read" % [path.get_file(), bytes.size(), length]]
	if error != OK and error != ERR_FILE_EOF:
		return [bytes, "%s: %s" % [path.get_file(), error_string(error)]]
	return [bytes, ""]


## A damaged file: its bytes are kept as settings.damaged.json (an empty file holds nothing to keep, so an older copy
## stays), then a fresh file is written, and the defaults are in use. If the copy fails, the damaged file is left as it
## is and nothing is saved this session.
func _damaged(bytes: PackedByteArray, why: String) -> void:
	_data = {"version": VERSION}
	if not bytes.is_empty():
		var copied := _replace(_backup_path(), bytes)
		if copied != "":
			saving = false
			_tell("settings.message.not_backed_up", "%s; the copy: %s" % [why, copied], true)
			return
	var written := _replace(path, _bytes())
	if written != "":
		why += "; the new file: " + written
	_tell("settings.message.damaged" if not bytes.is_empty() else "settings.message.empty", why, written != "")


## Known pages that are not objects: the file is kept as settings.damaged.json, each such page becomes empty, the rest
## stays as it was, and the file is written. If the copy fails, the file is left as it is, the defaults are in use,
## and nothing is saved this session.
func _damaged_pages(bytes: PackedByteArray, damaged: Array[String]) -> void:
	var why := "%s not an object" % ", ".join(PackedStringArray(damaged))
	var copied := _replace(_backup_path(), bytes)
	if copied != "":
		saving = false
		_data = {"version": VERSION}
		_tell("settings.message.not_backed_up", "%s; the copy: %s" % [why, copied], true)
		return
	for page: String in damaged:
		_data[page] = {}
	var written := _replace(path, _bytes())
	if written != "":
		why += "; the new file: " + written
	_tell("settings.message.damaged_page", why, written != "")
	message_page = damaged[0]


## Names in the log each kept value its kind refuses: it reads as the default and stays in the file until the player
## changes that setting.
func _warn_refused() -> void:
	for page: String in _pages:
		var stored = _data.get(page)
		if not stored is Dictionary:
			continue
		for row: Dictionary in _rows[page]:
			if stored.has(row["key"]) and not _accepts(row, stored[row["key"]]):
				push_warning("settings: %s.%s = %s is refused, so its default is in use" % [page, row["key"],
						stored[row["key"]]])


## Writes the whole object, once, when the store has a file and may save; a failure says so, and the value stays in
## effect for the next change to save.
func _save() -> void:
	if path == "" or not saving:
		return
	var error := _replace(path, _bytes())
	if error != "":
		_tell("settings.message.unsaved", error, true)
	elif message == "settings.message.unsaved":
		message = ""
		detail = ""


## One verified replace of `target` by `bytes`: written to target.new, read back and compared, then renamed over the
## target. On a failure at any step the target is as it was, the temporary file is removed (never a folder that stands
## in its place), and the reason is given; "" when it worked.
func _replace(target: String, bytes: PackedByteArray) -> String:
	var temporary := target + ".new"
	var error := _write_bytes(temporary, bytes)
	if error == "" and FileAccess.get_file_as_bytes(temporary) != bytes:
		error = "it reads back otherwise"
	if error == "":
		var renamed := DirAccess.rename_absolute(temporary, target)
		if renamed != OK:
			error = "the rename onto %s failed: %s" % [target.get_file(), error_string(renamed)]
	if error != "" and FileAccess.file_exists(temporary):
		DirAccess.remove_absolute(temporary)
	return "" if error == "" else "%s: %s" % [temporary.get_file(), error]


## The store's one step that writes bytes: "" when the file opened, took every byte and reported no error.
func _write_bytes(target: String, bytes: PackedByteArray) -> String:
	var file := FileAccess.open(target, FileAccess.WRITE)
	if file == null:
		return error_string(FileAccess.get_open_error())
	var stored := file.store_buffer(bytes)
	var error := file.get_error()
	file.close()
	if not stored:
		return "the bytes were not stored"
	if error != OK:
		return error_string(error)
	return ""


func _bytes() -> PackedByteArray:
	return JSON.stringify(_data, "\t", true, true).to_utf8_buffer()


func _backup_path() -> String:
	return path.get_basename() + ".damaged.json"


func _tell(key: String, words: String, error: bool) -> void:
	message = key
	detail = words
	message_page = ""
	var line := "settings: %s (%s)" % [key, words]
	if error:
		push_error(line)
	else:
		push_warning(line)


func _row(page: String, key: String) -> Dictionary:
	for row: Dictionary in _rows.get(page, []):
		if row["key"] == key:
			return row
	return {}


## The page's object, made when it is missing or not an object.
func _writable_page(page: String) -> Dictionary:
	if not _data.get(page) is Dictionary:
		_data[page] = {}
	return _data[page]


## Whether the kind of `row` accepts `held`: a choice one of its values, a switch true or false, a volume a finite
## whole number from 0 to 100 in steps of 10, a language a column's name, bindings an object; a preset is never kept; a
## kind the store does not know keeps anything but null.
func _accepts(row: Dictionary, held) -> bool:
	match row["kind"]:
		"choice":
			return held is String and row["values"].has(held)
		"switch":
			return held is bool
		"volume":
			return (held is int or held is float) and is_finite(float(held)) and float(held) == floorf(float(held)) \
					and held >= 0 and held <= 100 and int(held) % 10 == 0
		"language":
			return held is String and held != ""
		"bindings":
			return held is Dictionary
		"preset":
			return false
	return held != null


## `held` as its kind holds it: a volume as a whole number; a list or an object as a copy, so that no caller changes the
## store's own.
func _typed(row: Dictionary, held):
	if held is Dictionary or held is Array:
		return held.duplicate(true)
	return int(held) if row["kind"] == "volume" else held


func _typed_text(kind: String, text: String):
	match kind:
		"switch":
			return text == "on"
		"volume":
			return int(text)
		"bindings":
			return {}
	return text


## Equal values, a number equal to a number whatever its type.
func _same(a, b) -> bool:
	if (a is int or a is float) and (b is int or b is float):
		return float(a) == float(b)
	return typeof(a) == typeof(b) and a == b
