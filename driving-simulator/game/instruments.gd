# The instrument cluster at the bottom right: the speedometer, with the speed limit where the car is marked on
# its dial and shown as a sign; the selector's position; and the lamps a dashboard shows (the indicators, the
# hazard lights, the handbrake, dipped and main beam, the wipers and the horn). It draws only what the
# simulation's newest state holds (`show_state`), never the player's keys, so it is right in a replay and after
# a take-over. There is no rev counter: the car is an automatic, and the simulation does not model its engine
# speed or gears yet. Speeds show in the unit the player chose (T-2150, `unit`), the dial, the limit and the number
# alike; what it read stays in km/h.
extends Control

const Settings = preload("res://settings.gd")

const PANEL := Vector2(568, 190)
const DIAL_CENTRE := Vector2(104, 98)
const DIAL_RADIUS := 84.0
## The dial's top speed: 200 km/h, or 120 mph (about 193 km/h).
const DIAL_MAX_KMH := 200.0
const DIAL_MAX_MPH := 120.0
## The dial runs clockwise from 0 km/h at the lower left to its top speed at the lower right, in degrees (on
## screen an angle grows clockwise from the right).
const SWEEP_START := 135.0
const SWEEP := 270.0
const SIGN_CENTRE := Vector2(260, 52)
const SELECTOR_Y := 124.0
const SELECTOR: Array[String] = ["P", "R", "N", "D"]
## The lamps in two rows of four, by name and caption; `show_state` lights them.
const LAMPS: Array = [["left", "left"], ["hazard", "hazard"], ["right", "right"], ["handbrake", "handbrake"],
		["dipped", "dipped"], ["main", "main beam"], ["wipers", "wipers"], ["horn", "horn"]]
const LAMP_LEFT := 344.0
const LAMP_STEP := 60.0
const LAMP_ROWS: Array[float] = [46.0, 128.0]
## A car's lamp colours: green for the indicators and dipped beam, blue for main beam, red for the hazard lights
## and the handbrake.
const LIT := {"left": Color("#2ecc71"), "right": Color("#2ecc71"), "hazard": Color("#ff4b3a"),
		"handbrake": Color("#ff4b3a"), "dipped": Color("#2ecc71"), "main": Color("#3d8bff"),
		"wipers": Color("#2ecc71"), "horn": Color("#ffb020")}
const UNLIT := Color("#454c55")
const NEEDLE := Color("#ff8a1f")
const OVER_LIMIT := Color("#ffb020")
const WHITE := Color("#f2f5f8")
const DIM := Color("#8d96a1")
const LIMIT_RED := Color("#e8412c")

## What is shown, as the last `show_state` read it (tests compare it with the simulation).
var speed_kmh := 0.0
## The speed limit where the car is, km/h; 0 when there is none.
var limit_kmh := 0.0
var selector := "P"
## Whether each lamp of `LAMPS` is lit, by name.
var lamps := {}
## The wipers' speed: "off", "slow" or "fast".
var wipers := "off"
## The unit speeds show in ("kmh" or "mph", game/settings.gd), and its name under the number; game/main.gd sets both.
var unit := "kmh"
var unit_name := "km/h"

var _panel := StyleBoxFlat.new()


func _init() -> void:
	size = PANEL
	custom_minimum_size = PANEL
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_panel.bg_color = Color("#15181ce6")
	_panel.set_corner_radius_all(16)
	for lamp: Array in LAMPS:
		lamps[lamp[0]] = false


## Reads the newest state from the simulation bridge and draws it.
func show_state(sim: Node) -> void:
	speed_kmh = absf(sim.speed_kmh())
	limit_kmh = sim.speed_limit_kmh()
	selector = sim.selector()
	wipers = sim.wipers()
	var flash: bool = sim.flash_on()
	var hazard: bool = sim.hazard()
	var indicator: String = sim.indicator()
	var lights: String = sim.lights()
	lamps = {
		"left": flash and (hazard or indicator == "left"),
		"right": flash and (hazard or indicator == "right"),
		"hazard": flash and hazard,
		"handbrake": sim.handbrake(),
		"dipped": lights == "dipped",
		"main": lights == "main",
		"wipers": wipers != "off",
		"horn": sim.horn(),
	}
	queue_redraw()


func _draw() -> void:
	draw_style_box(_panel, Rect2(Vector2.ZERO, PANEL))
	_draw_speedometer()
	_draw_limit_sign()
	_draw_selector()
	for i in LAMPS.size():
		var centre := Vector2(LAMP_LEFT + LAMP_STEP * (i % 4), LAMP_ROWS[int(i / 4.0)])
		var key: String = LAMPS[i][0]
		var color: Color = LIT[key] if lamps[key] else UNLIT
		_draw_lamp(key, centre, color)
		_text(centre + Vector2(0, 30), LAMPS[i][1], 11, DIM)
		if key == "wipers" and wipers != "off":
			_text(centre + Vector2(0, 44), wipers, 11, DIM)


func _draw_speedometer() -> void:
	var c := DIAL_CENTRE
	var speed := Settings.speed(speed_kmh, unit)
	var limit := Settings.speed(limit_kmh, unit)
	draw_arc(c, DIAL_RADIUS, deg_to_rad(SWEEP_START), deg_to_rad(SWEEP_START + SWEEP), 96, Color("#5b636d"), 2.0,
			true)
	# A tick every 10 of the unit, a number every 20.
	for mark in range(0, int(_dial_max()) + 1, 10):
		var direction := _direction(mark)
		var major := mark % 20 == 0
		var inner := DIAL_RADIUS - (11.0 if major else 6.0)
		draw_line(c + direction * inner, c + direction * DIAL_RADIUS, WHITE if major else DIM, 2.0 if major else 1.0,
				true)
		if major:
			_text(c + direction * (DIAL_RADIUS - 23.0), str(mark), 11, WHITE)
	if limit_kmh > 0.0:
		# The limit where the car is: a red stretch of the rim and a notch pointing at it.
		var at := clampf(limit, 0.0, _dial_max())
		draw_arc(c, DIAL_RADIUS + 3.0, _angle(at - 1.5), _angle(at + 1.5), 8, LIMIT_RED, 6.0, true)
		var direction := _direction(at)
		var side := Vector2(-direction.y, direction.x) * 5.0
		draw_colored_polygon(PackedVector2Array([c + direction * (DIAL_RADIUS - 2.0),
				c + direction * (DIAL_RADIUS + 9.0) + side, c + direction * (DIAL_RADIUS + 9.0) - side]), LIMIT_RED)
	# Changing the display unit or rounding the number must leave the warning unchanged.
	var over := limit_kmh > 0.0 and speed_kmh > limit_kmh
	_text(c + Vector2(0, 36), str(roundi(speed)), 30, OVER_LIMIT if over else WHITE)
	_text(c + Vector2(0, 60), unit_name, 11, DIM)
	var needle := _direction(clampf(speed, 0.0, _dial_max()))
	draw_line(c - needle * 10.0, c + needle * (DIAL_RADIUS - 6.0), NEEDLE, 3.5, true)
	draw_circle(c, 6.0, NEEDLE)
	draw_circle(c, 2.5, Color("#15181c"))


## The limit as a road sign: a white disc in a red ring with the number; nothing where there is no limit.
func _draw_limit_sign() -> void:
	if limit_kmh <= 0.0:
		return
	draw_circle(SIGN_CENTRE, 30.0, WHITE)
	draw_arc(SIGN_CENTRE, 26.5, 0.0, TAU, 48, LIMIT_RED, 7.0, true)
	_text(SIGN_CENTRE, str(roundi(Settings.speed(limit_kmh, unit))), 22, Color("#15181c"))
	_text(SIGN_CENTRE + Vector2(0, 44), "limit", 11, DIM)


## The selector's positions in a row, the one engaged on a light background.
func _draw_selector() -> void:
	for i in SELECTOR.size():
		var centre := Vector2(SIGN_CENTRE.x + (i - 1.5) * 26.0, SELECTOR_Y)
		var engaged := SELECTOR[i] == selector
		if engaged:
			var box := StyleBoxFlat.new()
			box.bg_color = WHITE
			box.set_corner_radius_all(5)
			draw_style_box(box, Rect2(centre - Vector2(11, 13), Vector2(22, 26)))
		_text(centre, SELECTOR[i], 20, Color("#15181c") if engaged else DIM)
	_text(Vector2(SIGN_CENTRE.x, SELECTOR_Y + 30.0), "selector", 11, DIM)


## One lamp's symbol, about 32 by 26 pixels around `c`.
func _draw_lamp(key: String, c: Vector2, color: Color) -> void:
	match key:
		"left", "right":
			var s := -1.0 if key == "left" else 1.0
			draw_colored_polygon(PackedVector2Array([c + Vector2(s * 16, 0), c + Vector2(0, -12),
					c + Vector2(0, -5), c + Vector2(-s * 14, -5), c + Vector2(-s * 14, 5), c + Vector2(0, 5),
					c + Vector2(0, 12)]), color)
		"hazard":
			for scale: float in [1.0, 0.5]:
				var points := PackedVector2Array([c + Vector2(0, -13) * scale, c + Vector2(15, 11) * scale,
						c + Vector2(-15, 11) * scale, c + Vector2(0, -13) * scale])
				draw_polyline(points, color, 3.0 if scale == 1.0 else 2.0, true)
		"handbrake":
			draw_arc(c, 11.0, 0.0, TAU, 32, color, 2.5, true)
			draw_arc(c, 16.0, deg_to_rad(125), deg_to_rad(235), 12, color, 2.5, true)
			draw_arc(c, 16.0, deg_to_rad(-55), deg_to_rad(55), 12, color, 2.5, true)
			_text(c, "P", 14, color)
		"dipped", "main":
			# A headlamp facing left with its beams: dipped beams slant down, main beams run straight.
			var lamp := PackedVector2Array()
			for step in 13:
				lamp.append(c + Vector2(2, 0) + Vector2.from_angle(deg_to_rad(-90 + step * 15)) * 10.0)
			draw_colored_polygon(lamp, color)
			var beams := [-7.0, -2.3, 2.3, 7.0] if key == "main" else [-6.0, 0.0, 6.0]
			for y: float in beams:
				var drop := 0.0 if key == "main" else 5.0
				draw_line(c + Vector2(-1, y), c + Vector2(-15, y + drop), color, 2.5, true)
		"wipers":
			draw_arc(c + Vector2(0, 10), 17.0, deg_to_rad(200), deg_to_rad(340), 16, color, 2.5, true)
			draw_line(c + Vector2(0, 10), c + Vector2(0, 10) + Vector2.from_angle(deg_to_rad(240)) * 16.0, color,
					2.5, true)
			if wipers == "fast":
				draw_line(c + Vector2(0, 10), c + Vector2(0, 10) + Vector2.from_angle(deg_to_rad(300)) * 16.0,
						color, 2.5, true)
		"horn":
			draw_colored_polygon(PackedVector2Array([c + Vector2(-13, -4), c + Vector2(-3, -4), c + Vector2(9, -12),
					c + Vector2(9, 12), c + Vector2(-3, 4), c + Vector2(-13, 4)]), color)
			draw_arc(c + Vector2(9, 0), 6.0, deg_to_rad(-50), deg_to_rad(50), 8, color, 2.0, true)


## What the dial shows, for the checks: the speed and the limit in the unit (the limit 0 where there is none), the
## unit's name, and the dial's top speed in the unit.
func shown() -> Dictionary:
	return {"speed": Settings.speed(speed_kmh, unit), "limit": Settings.speed(limit_kmh, unit), "unit_name": unit_name,
			"dial_max": _dial_max()}


## The dial's top speed in the unit.
func _dial_max() -> float:
	return DIAL_MAX_MPH if unit == "mph" else DIAL_MAX_KMH


## The point on a unit circle for the speed `shown` (in the unit) on the dial.
func _direction(shown: float) -> Vector2:
	return Vector2.from_angle(_angle(shown))


func _angle(shown: float) -> float:
	return deg_to_rad(SWEEP_START + SWEEP * shown / _dial_max())


## `words` centred on `centre`, both ways.
func _text(centre: Vector2, words: String, font_size: int, color: Color) -> void:
	var font := get_theme_default_font()
	var baseline := centre.y + (font.get_ascent(font_size) - font.get_descent(font_size)) / 2.0
	draw_string(font, Vector2(centre.x - 60.0, baseline), words, HORIZONTAL_ALIGNMENT_CENTER, 120.0, font_size, color)
