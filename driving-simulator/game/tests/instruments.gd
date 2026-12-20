# The instrument cluster without a screen, through the real bridge and server: in free driving the car moves off
# and the cluster must show the simulation's speed, limit and selector; then main beam, the handbrake, the hazard
# lights (all three lamps flashing with the simulation's flash, dark between flashes), the horn and the wipers
# must light their lamps and go dark again. With the live handbrake released, the paused replay must show the
# lamp lit and dark at the same ticks as the drive, both with normal polling and with polling delayed.
# Prints "INSTRUMENTS OK ..." and exits 0, or "INSTRUMENTS FAIL ..." and exits 1. Run from the driving-simulator
# folder:
#   mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/instruments.XXXXXX")"
#   ./run.sh --headless --log-file "$run/instruments.log" res://tests/instruments.tscn --quit-after 3000
extends Node

const LocalHome := preload("res://local_home.gd")
## Frames a phase may wait for what it expects before the test fails.
const PATIENCE := 240
const DELAY_FRAMES := 8
var _replays: DirAccess
var _main: Node
var _phase := ""
var _frames := 0
var _report := ""
var _done := false
var _seen_lit := false
var _seen_dark := false
var _held_tick := -1
var _released_tick := -1


# Observe the colour passed to the speed number by the real dial, also without a window.
class Dial extends "res://instruments.gd":
	var number_color := Color.TRANSPARENT

	func _text(centre: Vector2, words: String, font_size: int, color: Color) -> void:
		if font_size == 30:
			number_color = color
		super._text(centre, words, font_size, color)


func _warning() -> bool:
	var dial := Dial.new()
	add_child(dial)
	for unit: String in ["kmh", "mph"]:
		dial.unit = unit
		for limit: float in [0.0, 10.0, 30.0, 50.0]:
			dial.limit_kmh = limit
			for delta: float in [-0.1, 0.0, 0.1, 0.6, 5.0]:
				dial.speed_kmh = maxf(0.0, limit + delta)
				dial.number_color = Color.TRANSPARENT
				dial.queue_redraw()
				await get_tree().process_frame
				await get_tree().process_frame
				var expected := dial.OVER_LIMIT if limit > 0.0 and delta > 0.0 else dial.WHITE
				if dial.number_color != expected:
					_finish(false, "%s at %.1f km/h, limit %.1f, number %s, expected %s" % [
							unit, dial.speed_kmh, limit, dial.number_color, expected])
					return false
	dial.queue_free()
	_report += "unrounded warning in both units; "
	return true


func _ready() -> void:
	if not LocalHome.inside():
		_finish(false, LocalHome.outside())
		return
	if not await _warning():
		return
	_replays = DirAccess.create_temp("instruments-check")
	if _replays == null:
		_finish(false, "could not create a folder for the replay")
		return
	_main = load("res://main.tscn").instantiate()
	_main.replay_file = _replays.get_current_dir().path_join("instruments.replay")
	add_child(_main)
	if _main.sim == null or not _main.start_exercise("free"):
		_finish(false, "the simulation is not running: " + _main.failure)
		return
	await _main.drive_off()
	_main.autopilot = {"throttle": 1.0, "brake": 0.0, "steer": 0.0, "handbrake": false}
	_next("drive")


func _physics_process(_delta: float) -> void:
	if _done or _phase == "":
		return
	var sim: Node = _main.sim
	if sim == null:
		_finish(false, "the simulation stopped: " + _main.failure)
		return
	_frames += 1
	if _frames > PATIENCE and _phase != "drive":
		_finish(false, "%sno result in the phase \"%s\" after %d frames; lamps %s" % [_report, _phase, _frames,
				_cluster().lamps])
		return
	var cluster: Control = _cluster()
	var lamps: Dictionary = cluster.lamps
	match _phase:
		"drive":
			if _frames < 120:
				return
			var speed := absf(sim.speed_kmh())
			_report += "at %.1f km/h: cluster %.1f km/h, limit %d of %d, selector %s; " % [speed,
					cluster.speed_kmh, roundi(cluster.limit_kmh), roundi(sim.speed_limit_kmh()), cluster.selector]
			if (speed < 10.0 or absf(cluster.speed_kmh - speed) > 0.01 or cluster.limit_kmh != sim.speed_limit_kmh()
					or cluster.selector != "D"):
				_finish(false, _report)
				return
			sim.press("lights")
			_next("lights_once")
		"lights_once":
			if sim.lights() == "dipped" and lamps.dipped:
				sim.press("lights")
				_next("main_beam")
		"main_beam":
			if sim.lights() == "main" and lamps.main and not lamps.dipped:
				sim.press("lights")
				_next("lights_off")
		"lights_off":
			if sim.lights() == "off":
				if lamps.main or lamps.dipped:
					_finish(false, _report + "lights off, main beam lit %s, dipped lit %s" % [lamps.main, lamps.dipped])
					return
				_report += "main beam lit then dark; "
				_main.autopilot = {"throttle": 0.0, "brake": 1.0, "steer": 0.0, "handbrake": true}
				_next("handbrake_on")
		"handbrake_on":
			if sim.handbrake() and lamps.handbrake:
				_held_tick = sim.tick()
				_main.autopilot = {"throttle": 0.0, "brake": 1.0, "steer": 0.0, "handbrake": false}
				_next("handbrake_off")
		"handbrake_off":
			if not sim.handbrake() and not lamps.handbrake:
				_released_tick = sim.tick()
				_report += "handbrake lit at tick %d then dark at tick %d; " % [_held_tick, _released_tick]
				sim.press("hazard")
				_next("hazard")
		"hazard":
			# All three lamps follow the simulation's flash together, lit and dark.
			if not sim.hazard():
				return
			var all_lit: bool = lamps.left and lamps.right and lamps.hazard
			var all_dark: bool = not (lamps.left or lamps.right or lamps.hazard)
			if not (all_lit or all_dark) or all_lit != bool(sim.flash_on()):
				_finish(false, "%shazard lamps %s with the flash %s" % [_report, lamps, sim.flash_on()])
				return
			_seen_lit = _seen_lit or all_lit
			_seen_dark = _seen_dark or all_dark
			if _seen_lit and _seen_dark:
				_report += "hazard flashing; "
				sim.press("hazard")
				_next("hazard_off")
		"hazard_off":
			if not sim.hazard() and not lamps.hazard and not lamps.left and not lamps.right:
				_main.autopilot = {"throttle": 0.0, "brake": 1.0, "steer": 0.0, "handbrake": false, "horn": true}
				_next("horn")
		"horn":
			if lamps.horn:
				_main.autopilot = {"throttle": 0.0, "brake": 1.0, "steer": 0.0, "handbrake": false}
				sim.press("wipers")
				_next("wipers")
		"wipers":
			if sim.wipers() == "slow" and lamps.wipers and cluster.wipers == "slow" and not lamps.horn:
				sim.press("wipers")
				_next("wipers_fast")
		"wipers_fast":
			if sim.wipers() == "fast" and lamps.wipers and cluster.wipers == "fast":
				sim.press("wipers")
				_next("wipers_off")
		"wipers_off":
			if sim.wipers() == "off":
				if lamps.wipers or cluster.wipers != "off":
					_finish(false, _report + "wipers off, lamp lit %s, cluster shows %s" % [lamps.wipers, cluster.wipers])
					return
				_report += "horn, wipers lit at slow and fast then dark; "
				# A poll can skip the only tick with the handbrake held. Keep each sought state until drawn.
				sim.pause()
				var saved: String = sim.save_replay(_main.replay_file)
				var played: String = sim.play_replay(_main.replay_file)
				if saved != "" or played != "":
					_finish(false, "replay: %s %s" % [saved, played])
					return
				_next("replay")
		"replay":
			if sim.replay_end() < 0:
				return
			_phase = ""
			for delay: int in [0, DELAY_FRAMES]:
				if not await _replay_lamp(sim, _held_tick, true, delay):
					return
				if not await _replay_lamp(sim, _released_tick, false, delay):
					return
			sim.take_over()
			_finish(true, _report)


func _replay_lamp(sim: Node, tick: int, held: bool, delay: int) -> bool:
	var epoch: int = sim.epoch()
	sim.play_from(tick, epoch)
	if delay > 0:
		# Delay main's poll, not just the check. Its physics loop still sends the released input.
		_main.set_process(false)
		for frame in delay:
			await get_tree().physics_frame
		_main.set_process(true)
	for frame in PATIENCE:
		await get_tree().physics_frame
		if _main.sim == null:
			_finish(false, "the simulation stopped: " + _main.failure)
			return false
		if sim.epoch() != epoch:
			break
	var lit: bool = _cluster().lamps.handbrake
	var polling := "normal" if delay == 0 else "delayed %d frames" % delay
	_report += "%s replay tick %d, live %s, recorded %s, lamp %s; " % [polling, sim.tick(),
			_main.autopilot.handbrake, sim.handbrake(), "lit" if lit else "dark"]
	if (sim.epoch() != epoch + 1 or sim.replay_end() < 0 or sim.tick() != tick
			or _main.autopilot.handbrake or sim.handbrake() != held or lit != held):
		_finish(false, _report + "expected tick %d, handbrake %s" % [tick, held])
		return false
	return true


func _cluster() -> Control:
	return _main._instruments


func _next(phase: String) -> void:
	_phase = phase
	_frames = 0


func _finish(ok: bool, detail: String) -> void:
	_done = true
	print(("INSTRUMENTS OK " if ok else "INSTRUMENTS FAIL ") + detail)
	get_tree().quit(0 if ok else 1)
