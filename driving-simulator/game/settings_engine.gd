# Puts the graphics and sound settings into the engine (T-2150): the root window and its viewport (full screen, vsync,
# the 3D resolution, anti-aliasing), the frame-rate cap, the sun's shadows, the environment's ambient occlusion, the far
# plane of the cameras behind the car and in the driver's seat, and the audio buses' volumes and mute. game/main.gd
# makes it with its window, sun and environment, hands it the cameras once they exist, and calls `apply` for every
# change; `read` gives what the engine holds, for the checks and the screenshot run. What it asked of the display server
# is kept in `asked`: without a window that is all there is to read, and it is no evidence that the request took. A
# window mode the display server does not report is asked again for a while (WATCH_MS).
extends RefCounted

## The buses a sound joins by name (a sound sets bus = "Engine"); each sends to Master. They are made in code, so the
## project's bus layout does not change.
const BUSES: Array[String] = ["Engine", "Effects", "Interface"]
## The sound page's volumes and the bus each sets.
const VOLUMES := {"master": "Master", "engine": "Engine", "effects": "Effects", "interface": "Interface"}
## A volume of 0: silence, since linear_to_db(0) is minus infinity.
const SILENT_DB := -80.0
## Each anti-aliasing choice: the viewport's MSAA, and whether FXAA is added.
const ANTIALIASING := {"off": [Viewport.MSAA_DISABLED, false], "fxaa": [Viewport.MSAA_DISABLED, true],
		"msaa_2x": [Viewport.MSAA_2X, false], "msaa_4x": [Viewport.MSAA_4X, false], "msaa_8x": [Viewport.MSAA_8X, false]}
## The sun's shadows below high: the mode, and how far from the camera they are drawn in metres.
const SHADOWS := {"low": [DirectionalLight3D.SHADOW_ORTHOGONAL, 60.0],
		"medium": [DirectionalLight3D.SHADOW_PARALLEL_2_SPLITS, 100.0]}
## High: the engine's default mode for a new light (`shadow_default`), to 150 m, as the sun was before the settings.
const HIGH_SHADOW_DISTANCE := 150.0
## The settings that belong to the whole engine, which main applies at start only from the player's store or one a
## check handed in; and those of main's own nodes, applied from any store.
const GLOBAL := {"graphics": ["window", "vsync", "max_fps", "scale", "antialiasing"],
		"sound": ["master", "engine", "effects", "interface", "mute"]}
const OWN := {"graphics": ["ui_scale", "shadows", "ambient_occlusion", "draw_distance"]}
## macOS animates the change to and from full screen and ignores a mode asked during it. So for WATCH_MS after the
## window setting is applied, a mode the display server has not reported for RE_ASK_MS running is asked again: long
## enough for an animation to end, and bounded, so that the engine never fights the display server, nor a change the
## player makes to the window after that time.
const WATCH_MS := 10000
const RE_ASK_MS := 1500

## What was last asked of the display server: {"window": "windowed" or "full_screen", "vsync": "enabled" or
## "disabled"}; empty until asked.
var asked := {}
var window: Window
var ui: Control
var sun: DirectionalLight3D
var environment: Environment
## The cameras whose far plane is the draw distance: behind the car and the driver's.
var cameras: Array[Camera3D] = []
## The shadow mode of a new DirectionalLight3D, the engine's default, which high keeps.
var shadow_default := -1
## The window's mode the window setting wants, when its watch ends, and since when the display server has reported
## another mode (-1 while it reports this one).
var _wanted := Window.MODE_WINDOWED
var _watch_end := 0
var _other_since := -1


func _init(root_window: Window, light: DirectionalLight3D, world_environment: Environment) -> void:
	window = root_window
	sun = light
	environment = world_environment
	var probe := DirectionalLight3D.new()
	shadow_default = probe.directional_shadow_mode
	probe.free()


## Makes the buses Engine, Effects and Interface where they are missing, each sending to Master at 0 dB: making them
## changes no sound.
static func make_buses() -> void:
	for name: String in BUSES:
		if AudioServer.get_bus_index(name) >= 0:
			continue
		AudioServer.add_bus()
		var index := AudioServer.bus_count - 1
		AudioServer.set_bus_name(index, name)
		AudioServer.set_bus_send(index, "Master")


## The settings that belong to the whole engine, from `store`.
func apply_global(store: RefCounted) -> void:
	for page: String in GLOBAL:
		for key: String in GLOBAL[page]:
			apply(page, key, store.value(page, key))


## The settings of main's own nodes, from `store`.
func apply_own(store: RefCounted) -> void:
	for page: String in OWN:
		for key: String in OWN[page]:
			apply(page, key, store.value(page, key))


## Puts one setting of the graphics or sound page into the engine.
func apply(page: String, key: String, value) -> void:
	match "%s.%s" % [page, key]:
		"graphics.window":
			asked["window"] = value
			_wanted = Window.MODE_FULLSCREEN if value == "full_screen" else Window.MODE_WINDOWED
			window.mode = _wanted
			_watch_end = Time.get_ticks_msec() + WATCH_MS
			_other_since = -1
			if not window.get_tree().process_frame.is_connected(_watch_window):
				window.get_tree().process_frame.connect(_watch_window)
		"graphics.vsync":
			asked["vsync"] = "enabled" if value else "disabled"
			DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_ENABLED if value else DisplayServer.VSYNC_DISABLED)
		"graphics.max_fps":
			Engine.max_fps = int(value)
		"graphics.ui_scale":
			ui.set_ui_scale(value)
		"graphics.scale":
			window.scaling_3d_scale = int(value) / 100.0
		"graphics.antialiasing":
			window.msaa_3d = ANTIALIASING[value][0]
			window.screen_space_aa = Viewport.SCREEN_SPACE_AA_FXAA if ANTIALIASING[value][1] \
					else Viewport.SCREEN_SPACE_AA_DISABLED
		"graphics.shadows":
			sun.shadow_enabled = value != "off"
			if value == "high":
				sun.directional_shadow_mode = shadow_default
				sun.directional_shadow_max_distance = HIGH_SHADOW_DISTANCE
			elif SHADOWS.has(value):
				sun.directional_shadow_mode = SHADOWS[value][0]
				sun.directional_shadow_max_distance = SHADOWS[value][1]
		"graphics.draw_distance":
			for camera: Camera3D in cameras:
				camera.far = float(value)
		"graphics.ambient_occlusion":
			environment.ssao_enabled = value
		"sound.master", "sound.engine", "sound.effects", "sound.interface":
			AudioServer.set_bus_volume_db(AudioServer.get_bus_index(VOLUMES[key]),
					linear_to_db(value / 100.0) if value > 0 else SILENT_DB)
		"sound.mute":
			AudioServer.set_bus_mute(AudioServer.get_bus_index("Master"), value)


## Once a frame while the window setting is watched: asks for its mode again once the display server has reported
## another one for RE_ASK_MS running, and stops at the watch's end. The two enums share their numbers.
func _watch_window() -> void:
	var now := Time.get_ticks_msec()
	if now >= _watch_end:
		window.get_tree().process_frame.disconnect(_watch_window)
	elif int(DisplayServer.window_get_mode()) == int(_wanted):
		_other_since = -1
	elif _other_since < 0:
		_other_since = now
	elif now - _other_since >= RE_ASK_MS:
		_other_since = now
		window.mode = _wanted


## What the engine holds for every setting of the graphics and sound pages, with what was asked of the display server
## and what it reports.
func read() -> Dictionary:
	var buses := {}
	for name: String in ["Master", "Engine", "Effects", "Interface"]:
		var index := AudioServer.get_bus_index(name)
		buses[name] = AudioServer.get_bus_volume_db(index) if index >= 0 else null
	var far := []
	for camera: Camera3D in cameras:
		far.append(camera.far)
	return {"asked": asked.duplicate(), "display_mode": DisplayServer.window_get_mode(),
			"display_vsync": DisplayServer.window_get_vsync_mode(), "max_fps": Engine.max_fps,
			"ui_scale": ui.choice, "effective_scale": ui.effective_scale,
			"scale": window.scaling_3d_scale, "msaa_3d": window.msaa_3d, "screen_space_aa": window.screen_space_aa,
			"shadow_enabled": sun.shadow_enabled, "shadow_mode": sun.directional_shadow_mode,
			"shadow_max_distance": sun.directional_shadow_max_distance, "ssao": environment.ssao_enabled, "far": far,
			"buses": buses, "mute": AudioServer.is_bus_mute(AudioServer.get_bus_index("Master"))}
