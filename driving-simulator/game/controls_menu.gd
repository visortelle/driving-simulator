# The Controls page of the settings (T-2231), on the game's menu (game/menu.gd): a row for every control of the game,
# under its group's heading, with the key and the gamepad input it works by, then Defaults and Back. A row that is
# chosen listens for a new key, button or stick; one that another control has already is refused, naming that control,
# and the row listens on; Escape, the gamepad's Back or a click leaves the row as it was. The controls come from
# game/controls.gd, which names the inputs and judges a change, so a control added to data/settings/controls.csv shows
# here with no change. What the player changes goes into the store (game/settings.gd), which tells main, and main puts
# it into effect. The settings' screens (game/settings_menu.gd) hand this page its choices.
extends RefCounted

## Back on the page: the settings' screens return to their list.
signal closed

## The store's page and its one setting, which holds the player's changed controls.
const PAGE := "controls"
const KEY := "bindings"
## A control's row is named by this and its action.
const ROW := "action:"

var store: RefCounted
var texts: RefCounted
var menu: Control
var controls: RefCounted
## Gives the store's message in words, or "" (game/settings_menu.gd).
var message: Callable


func _init(settings_store: RefCounted, game_texts: RefCounted, game_menu: Control, game_controls: RefCounted) -> void:
	store = settings_store
	texts = game_texts
	menu = game_menu
	controls = game_controls
	menu.heard.connect(heard)


## The page, with the focus on the row `focus`.
func open(focus := "") -> void:
	var rows: Array[Dictionary] = []
	var group := ""
	for row: Dictionary in controls.actions():
		var action: String = row["action"]
		var entry := {"id": ROW + action, "title": texts.text("control." + action),
				"value": controls.input_text(action, texts), "plain": true}
		if row["group"] != group:
			group = row["group"]
			entry["section"] = texts.text("control.group." + group)
		if row["fixed"] != "":
			entry["detail"] = texts.text("control.fixed." + row["fixed"])
		rows.append(entry)
	rows.append({"id": "defaults", "title": texts.text("settings.defaults"), "detail": _said("defaults.what")})
	rows.append({"id": "back", "title": texts.text("menu.back")})
	menu.open("settings." + PAGE, texts.text("settings." + PAGE), rows, focus, _note(), _said("keys"))


## Enter, Space, A or a click on a row: Back returns to the list, Defaults puts every control back, and a control's row
## listens, or says why it cannot change.
func chosen(id: String) -> void:
	if id == "back":
		closed.emit()
	elif id == "defaults":
		var kept: Dictionary = controls.defaults(store.value(PAGE, KEY))
		if kept.is_empty():
			store.reset_page(PAGE)
		else:
			store.set_value(PAGE, KEY, kept)
		_refresh()
	else:
		var row: Dictionary = controls.action(id.trim_prefix(ROW))
		if row["fixed"] != "":
			menu.set_note(_note(texts.text("control.fixed." + row["fixed"])))
		else:
			var asks := "listening_axis" if row["kind"] == "axis" else "listening"
			_listen(id, _said(asks).format({"action": texts.text("control." + row["action"])}))


## The row `id` heard `event`, or was left as it was (null).
func heard(id: String, event: InputEvent) -> void:
	if event != null:
		var action := id.trim_prefix(ROW)
		var change: Dictionary = controls.change(store.value(PAGE, KEY), action, event)
		if change["refused"] != "":
			_listen(id, _refusal(action, change))
			return
		store.set_value(PAGE, KEY, change["bindings"])
	_refresh()


## The row `id` listens, and says so; the note says `note`.
func _listen(id: String, note: String) -> void:
	menu.set_row(id, _said("press"))
	menu.set_note(_note(note))
	menu.listen(id, controls.action(id.trim_prefix(ROW))["kind"] == "axis")


## Why `change` refused an input for `action`, in words.
func _refusal(action: String, change: Dictionary) -> String:
	var holder: String = ("control.list." if change["refused"] == "held_list" else "control.") + change["holder"]
	return _said(change["refused"]).format({"input": controls.name_text(change["input"], texts),
			"pair": texts.text("control." + controls.action(action)["pair"]), "action": texts.text(holder)})


## Every row shows its control's inputs again, and the note the store's message.
func _refresh() -> void:
	for row: Dictionary in controls.actions():
		menu.set_row(ROW + row["action"], controls.input_text(row["action"], texts))
	menu.set_note(_note())


## The store's message, then `said`.
func _note(said := "") -> String:
	var lines := PackedStringArray()
	for line: String in [message.call(), said]:
		if line != "":
			lines.append(line)
	return "\n".join(lines)


func _said(key: String) -> String:
	return texts.text("settings.controls." + key)
