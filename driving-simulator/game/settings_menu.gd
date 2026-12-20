# The settings' screens (T-2150) on the game's menu (game/menu.gd): the list of the description's pages, each with what
# it holds, then Back; and a page: its settings, each with its value and what it does, then Defaults and Back. It builds
# them from the store (game/settings.gd), so a setting of a known kind added to data/settings/settings.csv shows with no
# change here; it steps the values the player moves and changes the store, which tells main (game/main.gd). Every
# screen's name starts with "settings", which is how main hands a screen's choices, steps and Escape to it. A page with
# a screen of its own (game/controls_menu.gd) opens that one instead (`add_screen`). It knows nothing of the simulation.
extends RefCounted

## Back or Escape on the list: main reopens the screen the list came from, on its Settings row.
signal closed

const LIST := "settings"
## The kinds a page shows; a row of another kind belongs to a screen of its own.
const KINDS: Array[String] = ["choice", "switch", "volume", "preset", "language"]
const VOLUMES := [0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100]

var store: RefCounted
var texts: RefCounted
var menu: Control
## The page shown, or "" on the list.
var _page := ""
## The screens of the pages that have their own, by the kind of setting each shows.
var _screens := {}


func _init(settings_store: RefCounted, game_texts: RefCounted, game_menu: Control) -> void:
	store = settings_store
	texts = game_texts
	menu = game_menu


## Whether the menu's screen `screen` is one of these.
func owns(screen: String) -> bool:
	return screen == LIST or screen.begins_with(LIST + ".")


## Has `screen` show each page that holds a setting of the kind `kind`: it opens in the page's place, gets its choices,
## and returns to the list when it is `closed`.
func add_screen(kind: String, screen: RefCounted) -> void:
	_screens[kind] = screen
	screen.closed.connect(back)


## The list: the pages in the description's order, each with its title and what it holds, then Back; the store's
## message under them; the focus on the row `focus`.
func open_list(focus := "") -> void:
	_page = ""
	var rows: Array[Dictionary] = []
	for page: String in store.pages():
		rows.append({"id": page, "title": texts.text("settings." + page),
				"detail": texts.text("settings.%s.what" % page)})
	rows.append({"id": "back", "title": texts.text("menu.back")})
	menu.open(LIST, texts.text("menu.settings"), rows, focus, message_text(), texts.text("settings.keys"))


## The page `page`: its settings, each with its value and what it does (the language only once the texts have two
## languages), then Defaults and Back; the focus on the row `focus`.
func open_page(page: String, focus := "") -> void:
	_page = page
	if _own_screen() != null:
		_own_screen().open(focus)
		return
	var rows: Array[Dictionary] = []
	for row: Dictionary in _shown_rows():
		var key: String = row["key"]
		var entry := {"id": key, "title": texts.text("settings.%s.%s" % [page, key]),
				"detail": texts.text("settings.%s.%s.what" % [page, key]), "value": _value_text(row)}
		if row["kind"] == "volume":
			entry["level"] = _level(row)
		rows.append(entry)
	rows.append({"id": "defaults", "title": texts.text("settings.defaults"),
			"detail": texts.text("settings.defaults.what")})
	rows.append({"id": "back", "title": texts.text("menu.back")})
	menu.open(LIST + "." + page, texts.text("settings." + page), rows, focus, _note(), texts.text("settings.keys"))


## The screen shown, again: with the texts as they are now, the focus on the row that held it.
func reopen() -> void:
	var focus: String = menu.focused_id()
	if _page == "":
		open_list(focus)
	else:
		open_page(_page, focus)


## Enter, Space, A or a click on a row: on the list a page opens; on a page Defaults puts the page's settings back,
## Back returns to the list, and a setting takes its next value, going round after the last.
func chosen(id: String) -> void:
	if _page == "":
		if id == "back":
			closed.emit()
		else:
			open_page(id)
		return
	if _own_screen() != null:
		_own_screen().chosen(id)
		return
	match id:
		"back":
			back()
		"defaults":
			store.reset_page(_page)
			_refresh()
		_:
			_step(id, 1, true)


## Left (-1) or Right (+1) on a setting: its value moves and stops at the ends.
func stepped(id: String, step: int) -> void:
	if _page != "":
		_step(id, step, false)


## Escape or the gamepad's Back: from a page to the list, on that page; from the list, `closed`.
func back() -> void:
	if _page == "":
		closed.emit()
	else:
		open_list(_page)


## The store's message in words, or "".
func message_text() -> String:
	if store.message == "":
		return ""
	var page: String = store.message_page
	return texts.text(store.message).format({"error": store.detail,
			"page": texts.text("settings." + page) if page != "" else ""})


## The screen of its own that the page has, or null.
func _own_screen() -> RefCounted:
	for row: Dictionary in store.rows(_page):
		if _screens.has(row["kind"]):
			return _screens[row["kind"]]
	return null


## Moves the setting `id` by `step` through its values: stopping at the ends, or going round when `wrap`. The preset
## row from custom: forward gives the first preset, back the last.
func _step(id: String, step: int, wrap: bool) -> void:
	var row := _shown_row(id)
	var options := _options(row)
	if options.is_empty():
		return
	var at := options.find(store.value(_page, id))
	var next: int
	if at < 0:
		next = 0 if step > 0 else options.size() - 1
	elif wrap:
		next = posmod(at + step, options.size())
	else:
		next = clampi(at + step, 0, options.size() - 1)
	if next == at:
		return
	store.set_value(_page, id, options[next])
	_refresh()


## Every row of the page shows its value again (a preset and Defaults change several), and the note.
func _refresh() -> void:
	if _page == "":
		return
	for row: Dictionary in _shown_rows():
		menu.set_row(row["key"], _value_text(row), _level(row))
	menu.set_note(_note())


## The rows the page shows, of the kinds a page shows; the language only once the texts have two languages.
func _shown_rows() -> Array[Dictionary]:
	var shown: Array[Dictionary] = []
	for row: Dictionary in store.rows(_page):
		if KINDS.has(row["kind"]) and (row["kind"] != "language" or texts.languages().size() >= 2):
			shown.append(row)
	return shown


func _shown_row(id: String) -> Dictionary:
	for row: Dictionary in _shown_rows():
		if row["key"] == id:
			return row
	return {}


## A row's values in their order.
func _options(row: Dictionary) -> Array:
	match row.get("kind", ""):
		"choice", "preset":
			return row["values"]
		"switch":
			return [false, true]
		"volume":
			return VOLUMES
		"language":
			return texts.languages()
	return []


## The text of a row's value.
func _value_text(row: Dictionary) -> String:
	var value = store.value(_page, row["key"])
	match row["kind"]:
		"choice", "preset":
			return texts.text("settings.%s.%s.%s" % [_page, row["key"], value])
		"switch":
			return texts.text("settings.switch.on" if value else "settings.switch.off")
		"volume":
			return texts.text("settings.volume.value").format({"value": value})
		"language":
			return texts.language_name(value)
	return str(value)


## A volume's bar, from 0 to 1; -1 for any other row.
func _level(row: Dictionary) -> float:
	return store.value(_page, row["key"]) / 100.0 if row["kind"] == "volume" else -1.0


## The page's note: the store's message, and on the sound page that the game has no sounds yet.
func _note() -> String:
	var lines := PackedStringArray()
	if message_text() != "":
		lines.append(message_text())
	if _page == "sound":
		lines.append(texts.text("settings.sound.note"))
	return "\n".join(lines)
