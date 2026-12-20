# T-2280: one plan per route start, one answer per state drawn. Compare every replay tick with an ordinary
# run of the earlier game (--methods=none), passing its files/route-trace.txt as --baseline on the final run.
#   input="$(mktemp -d "$PWD/local/checks/route_display_input.XXXXXX")"
#   nix develop .. --command cargo run -q --example route_display -- "$input"
#   run="$(mktemp -d "$PWD/local/checks/route_display_queries.XXXXXX")"
#   ./run.sh --headless --log-file "$run/check.log" res://tests/route_display_queries.tscn --quit-after 400000 -- --run-dir="$run" --input="$input" --build=ordinary
#   run="$(mktemp -d "$PWD/local/checks/route_display_queries.XXXXXX")"
#   BRIDGE_FEATURES=test-support ./run.sh --headless --log-file "$run/check.log" res://tests/route_display_queries.tscn --quit-after 200000 -- --run-dir="$run" --input="$input" --build=test-support
extends Node

const LocalHome := preload("res://local_home.gd")
const Texts := preload("res://texts.gd")
const QUIET := "res://tests/district_route_quiet.toml"
const LIBRARY := "res://../target/debug/libgodot_bridge.dylib"
const REPLAYS := {"quiet": "district-route-clean", "traffic": "district-route-traffic-clean",
		"off": "district-route-off", "cut": "cut-route-clean"}
const METHODS := ["route_next", "route_work", "route_sweep"]
const QUERIES := ["no_route", "no_state", "no_progress", "off_route", "no_plan", "no_lane", "answered"]
const PREFIX := "ROUTE DISPLAY QUERIES "

signal observed

var _main: Node
var _sim: Node
var _run := ""
var _files := ""
var _input := ""
var _baseline := ""
var _build := ""
var _parts := PackedStringArray()
var _counted := false
var _combined := false
var _library := ""
var _manifest := PackedStringArray()
var _ends := {}
var _steps := {}
var _errors := {}
var _wrong_frames := {}

var _case := ""
var _last := {}
var _pair := []
var _drawn := false
var _stats := {}
var _empty := false
var _trace := PackedStringArray()


func _ready() -> void:
	if not LocalHome.inside():
		_error("setup.home", LocalHome.outside())
	elif _setup():
		Engine.max_fps = 120
		_main = load("res://main.tscn").instantiate()
		add_child(_main)
		_sim = _main.sim
		if _sim == null:
			_error("setup.main", _main.failure)
		else:
			print(PREFIX, "BUILD ", _sim.build_id())
			# Start the first case before main's first process pass. Every await resumes only after
			# the observer has charged the preceding pass to the case that ran it.
			get_tree().process_frame.connect(_observe)
			await observed
			for part in _parts:
				print(PREFIX, "PART ", part)
				if not await _run_part(part):
					break
				_case = ""
			get_tree().process_frame.disconnect(_observe)
	if _library != "" and _library_id() != _library:
		_error("library.changed", _library)
	var ids := _errors.keys()
	ids.sort()
	if _files != "":
		_write("failures.txt", ids)
	for id in ids:
		print(PREFIX, "FAIL ", id, " ", _errors[id], " ", _wrong_frames.get(id, ""))
	if ids.is_empty():
		print(PREFIX, "OK ", _build, " ", ",".join(_parts), " run=", _run.get_file())
	get_tree().quit(0 if ids.is_empty() else 1)


func _error(id: String, reason: String) -> bool:
	if not _errors.has(id):
		_errors[id] = reason
	return false


func _write(file: String, lines: Array) -> void:
	var out := FileAccess.open(_files.path_join(file), FileAccess.WRITE)
	if out == null:
		_error("write", file)
		return
	for line in lines:
		out.store_line(line)
	out.flush()
	if out.get_error() != OK:
		_error("write", file)


func _library_id() -> String:
	var file := FileAccess.open(LIBRARY, FileAccess.READ)
	if file == null:
		_error("library.read", LIBRARY)
		return ""
	var identity := "%s %d %d" % [FileAccess.get_sha256(LIBRARY), file.get_length(), FileAccess.get_modified_time(LIBRARY)]
	print(PREFIX, "LIBRARY ", identity)
	return identity


func _under_checks(path: String, root: String) -> bool:
	if not path.begins_with(root + "/"):
		return false
	var dir := root
	for entry in path.trim_prefix(root + "/").split("/"):
		var parent := DirAccess.open(dir)
		if parent == null or parent.is_link(entry):
			return false
		dir = dir.path_join(entry)
	return true


func _setup() -> bool:
	var args := {}
	for arg in OS.get_cmdline_user_args():
		args[arg.get_slice("=", 0)] = arg.get_slice("=", 1)
	var checks := ProjectSettings.globalize_path("res://../local/checks").simplify_path()
	_run = args.get("--run-dir", "").simplify_path()
	_input = args.get("--input", "").simplify_path()
	_baseline = args.get("--baseline", "").simplify_path()
	if _run.get_base_dir() != checks or not _under_checks(_run, checks) \
			or DirAccess.make_dir_absolute(_run.path_join("files")) != OK:
		return _error("setup.run", "give --run-dir a fresh folder under local/checks")
	_files = _run.path_join("files")
	if _baseline != "" and (not _under_checks(_baseline, checks) or not FileAccess.file_exists(_baseline)):
		return _error("setup.baseline", "give --baseline a trace under local/checks")
	if not _under_checks(_input.path_join("input.txt"), checks) or not _read_inputs(checks):
		return _error("setup.input", "give --input the route_display example's folder under local/checks")
	_library = _library_id()
	_build = args.get("--build", "ordinary")
	_counted = _build == "test-support"
	var allowed := "count,measure,sweep" if _counted else "trace,timing"
	_parts = args.get("--part", allowed).split(",")
	if _build not in ["ordinary", "test-support"] or not _errors.is_empty():
		return _error("parts", _build)
	for part in _parts:
		if part not in allowed.split(","):
			return _error("parts", part)
	var methods: String = args.get("--methods", ",".join(METHODS) if _counted else "route_next")
	var found := PackedStringArray()
	for method in METHODS:
		if ClassDB.class_has_method("SimBridge", method):
			found.append(method)
	var actual := "none" if found.is_empty() else ",".join(found)
	print(PREFIX, "API ", actual)
	_combined = "route_next" in found
	if actual != methods or _counted != ("route_work" in found) or ("sweep" in _parts and "route_sweep" not in found):
		return _error("api", "expected %s, found %s" % [methods, actual])
	return true


func _read_inputs(checks: String) -> bool:
	var manifest := _input.path_join("input.txt")
	if not FileAccess.file_exists(manifest):
		return false
	_manifest = FileAccess.get_file_as_string(manifest).split("\n", false)
	var hashes := {}
	for line in _manifest:
		var words := line.split(" ")
		match words[0]:
			"file":
				var name := words[1]
				var path := _input.path_join(name)
				if name.begins_with("data/") or name.begins_with("game/"):
					if ".." in name:
						return false
					path = ProjectSettings.globalize_path("res://../" + name)
				elif not _under_checks(path.simplify_path(), checks) or not path.simplify_path().begins_with(_input + "/"):
					return false
				if FileAccess.get_sha256(path) != words[3] or words[3].length() != 64:
					return _error("setup.input", name)
				hashes[name] = words[3]
			"network":
				_steps[words[1]] = int(words[7])
			"replay":
				_ends[words[1]] = int(words[5])
	for replay in REPLAYS.values():
		if not hashes.has(replay + ".replay") or _ends.get(replay, 0) <= 0:
			return false
	for pack in ["worlds", "cut"]:
		if not hashes.has(pack + "/district.network") or _steps.get(pack, 0) <= 0:
			return false
	if FileAccess.get_sha256("res://../local/worlds/district.network") != hashes["worlds/district.network"]:
		return _error("setup.pack", "main's district differs from the frozen pack")
	print(PREFIX, "INPUT ", FileAccess.get_sha256(manifest))
	return true


func _run_part(part: String) -> bool:
	match part:
		"count": return await _count()
		"sweep": return await _sweep()
		"timing": return await _timing()
		"trace", "measure":
			var rows := []
			for drive in REPLAYS:
				_begin(drive)
				if not await _play(drive, part == "trace"):
					return false
				rows.append(_summary())
			if part == "trace":
				return await _changes()
			_write("measure.txt", rows)
	return true


func _begin(label: String) -> void:
	_case = label
	_stats = {"frames": 0, "drawn": 0, "replay_ticks": 0, "start_plans": 0}
	if _counted:
		_last = _sim.route_work()
		for key in _last:
			_stats[key] = 0


func _summary() -> String:
	var line := _case
	for key in _stats:
		line += " %s=%d" % [key, _stats[key]]
	print(PREFIX, line)
	return line


func _delta() -> Dictionary:
	var now: Dictionary = _sim.route_work()
	var diff := {}
	for key in now:
		diff[key] = now[key] - _last[key]
	_last = now
	return diff


func _queries(diff: Dictionary) -> int:
	# beyond_lane is a subset of answered.
	var queries := 0
	for key in QUERIES:
		queries += diff[key]
	return queries


func _wrong(what: String, diff: Dictionary) -> void:
	var id := _case + ".frame_" + what
	_wrong_frames[id] = _wrong_frames.get(id, 0) + 1
	_error(id, "first frame %d drawn=%s work=%s, wrong frames" % [_stats.frames, _drawn, diff])


func _observe() -> void:
	if _case != "":
		var pair := [_main._to_epoch, _main._to_tick]
		_drawn = _main._car.visible and pair != _pair
		_stats.frames += 1
		if _drawn:
			_pair = pair
			_stats.drawn += 1
		if _counted:
			var diff := _delta()
			for key in diff:
				_stats[key] += diff[key]
			if _queries(diff) != int(_drawn):
				_wrong("queries", diff)
			if diff.plans != 0:
				_wrong("plans", diff)
	observed.emit()


func _until(what: String, ready: Callable) -> bool:
	for frame in 2400:
		await observed
		if _main.sim == null:
			break
		if ready.call():
			return true
	return _error(_case + ".wait", "%s: %s" % [what, _main._message.text])


func _showing(epoch: int, tick: int) -> bool:
	return _sim.epoch() == epoch and _sim.tick() == tick and _main._car.visible \
			and _main._to_epoch == epoch and _main._to_tick == tick


func _changed(epoch: int, tick: int) -> bool:
	return await _until("epoch %d tick %d" % [epoch + 1, tick], func(): return _showing(epoch + 1, tick))


func _seek(tick: int, save := false) -> bool:
	var epoch: int = _sim.epoch()
	_sim.play_from(tick, epoch)
	if save and (_sim.save_replay(_files.path_join("settle.replay")) != "" or _sim.tick() != tick):
		return _error(_case + ".save_seek", str(tick))
	return await _changed(epoch, tick)


# Drain states sent before the pause, including any that save_replay reads in place of main's poll.
func _settle() -> bool:
	_sim.pause()
	var error: String = _sim.save_replay(_files.path_join("settle.replay"))
	if error != "":
		return _error(_case + ".save", error)
	_empty = _sim.tick() == 0 and not _main._car.visible
	if _empty or _showing(_sim.epoch(), _sim.tick()):
		return true
	return await _until("settle", func(): return _showing(_sim.epoch(), _sim.tick()))


# Direct starts substitute a pack. Match main's start_exercise cleanup and hidden state before saving.
func _start(exercise: String, file: String, pack := "") -> bool:
	if _counted:
		_last = _sim.route_work()
	if pack == "":
		if not _main.start_exercise(exercise, file):
			return _error(_case + ".start", _main.failure)
	else:
		var paths: Array = _main.started_with
		var error: String = _sim.start_world(paths[0], ProjectSettings.globalize_path(file), paths[2],
				_input.path_join(pack + "/district.network"), paths[4], 1)
		if error != "":
			return _error(_case + ".start", error)
		if _main._streets != null:
			_main._streets.queue_free()
			_main._streets = null
		if _main._traffic != null:
			_main._traffic.queue_free()
			_main._traffic = null
		_main._car.visible = false
		_main._to_epoch = _sim.epoch()
		_main._to_tick = _sim.tick()
		if _main.get("_route_next") != null:
			_main._route_next = {"key": "", "distance_m": -1.0}
			_main._show_instruction()
	_pair = []
	_drawn = false
	if _combined and _main._instruction.visible:
		_error(_case + ".start_label", "instruction still visible")
	if _counted:
		var diff := _delta()
		_stats.start_plans += diff.plans
		if diff.plans != int(exercise == "district_route"):
			_error(_case + ".start_plans", str(diff))
		if _queries(diff) != 0:
			_error(_case + ".start_queries", str(diff))
	return true


func _live(exercise: String, file: String) -> bool:
	if not _start(exercise, file):
		return false
	if _case == "C1":
		if _getter("route_instruction", "no_state") != "":
			return _error("C1.no_state", "expected an empty instruction")
	return await _until("first live draw", func():
		if _case == "C1" and not _main._car.visible and _main._instruction.visible:
			_error("C1.hidden", "label before first draw")
		return _main._car.visible and _main._to_tick >= 1)


func _load_replay(drive: String, direct := false) -> bool:
	if direct or drive == "cut":
		if not _start("district_route", QUIET, "cut" if drive == "cut" else "worlds"):
			return false
		if not await _settle():
			return false
		print(PREFIX, _case, " startup=", "empty" if _empty else "drawn")
	else:
		if not await _live("district_route", "" if drive == "traffic" else QUIET):
			return false
		if _case == "C1":
			_check_label()
		if not await _settle():
			return false
	var epoch: int = _sim.epoch()
	var error: String = _sim.play_replay(_input.path_join(REPLAYS[drive] + ".replay"))
	if error != "":
		return _error(_case + ".load", error)
	if not await _changed(epoch, 0):
		return false
	if _sim.replay_start() != 0 or _sim.replay_end() != _ends[REPLAYS[drive]]:
		return _error(_case + ".bounds", str(_sim.replay_end()))
	return true


# Playback can skip ticks between polls. Keep every drawn answer, then seek to all the gaps.
func _play(drive: String, trace: bool) -> bool:
	if not await _load_replay(drive):
		return false
	var end: int = _sim.replay_end()
	var rows := {}
	if trace:
		rows[0] = _answer()
	_sim.resume()
	var stalled := 0
	var last := 0
	while last < end:
		await observed
		if _main.fault_list.visible:
			_main._close_fault_list()
		if _drawn:
			last = _main._to_tick
			stalled = 0
			if trace:
				rows[last] = _answer()
		else:
			stalled += 1
			if stalled == 2400:
				return _error(drive + ".play", "stalled at %d: %s" % [last, _main._message.text])
	if not await _settle():
		return false
	_stats.replay_ticks = last
	if not trace:
		return true
	var seeks := [0, end]
	var previous := ""
	print(PREFIX, drive, " playback=", rows.size(), " gaps=", end + 1 - rows.size())
	for tick in end + 1:
		if not rows.has(tick):
			if not await _seek(tick):
				return false
			rows[tick] = _answer()
		var key: String = rows[tick].get_slice("\t", 0)
		if tick > 0 and key != previous:
			seeks.append(tick)
		previous = key
		_trace.append("%s\t%d\t%s" % [drive, tick, rows[tick]])
	var random := RandomNumberGenerator.new()
	random.seed = 2280
	for i in 50:
		seeks.append(random.randi_range(0, end))
	seeks.sort()
	for tick in seeks:
		if not await _seek(tick):
			return false
		var answer := _answer()
		if answer != rows[tick]:
			return _error("trace.seek", "%s %d: %s vs %s" % [drive, tick, answer, rows[tick]])
		_trace.append("%s.seek\t%d\t%s" % [drive, tick, answer])
	return true


func _answer() -> String:
	if not _showing(_main._to_epoch, _main._to_tick):
		_error("trace.state", "%s tick %d" % [_case, _main._to_tick])
	var key: String = _sim.route_instruction()
	var distance: float = _sim.route_distance_m()
	var bits := PackedFloat32Array([distance]).to_byte_array().decode_u32(0)
	if _combined:
		var next: Dictionary = _sim.route_next()
		if next.key != key or PackedFloat32Array([next.distance_m]).to_byte_array().decode_u32(0) != bits:
			_error("trace.route_next", "%s tick %d: %s vs %s %s" % [_case, _sim.tick(), next, key, distance])
	var shown: bool = _main._instruction.visible
	return "%s\t%.9f\t%08x\t%s\t%s" % [key, distance, bits, shown, _main._instruction.text if shown else ""]


func _changes() -> bool:
	for exercise in ["free", "district", "district_route"]:
		_begin("changes." + exercise)
		if not await _live(exercise, QUIET if exercise == "district_route" else ""):
			return false
		if not await _settle() or not await _seek(0):
			return false
		_trace.append("%s\t0\t%s" % [_case, _answer()])
	_begin("changes")
	if not await _language(true):
		return false
	_write("route-trace.txt", _trace)
	print(PREFIX, "TRACE ", _trace.size(), " lines")
	if _baseline != "":
		var prior := FileAccess.open(_baseline, FileAccess.READ)
		if prior == null:
			return _error("trace.baseline", "cannot open trace")
		for i in _trace.size():
			var line := prior.get_line()
			if line != _trace[i]:
				return _error("trace.baseline", "line %d: %s vs %s" % [i + 1, line, _trace[i]])
		if prior.get_position() != prior.get_length():
			return _error("trace.baseline", "extra lines in baseline")
	return true


func _set_texts(texts: RefCounted) -> void:
	_main.texts = texts
	_main._settings_menu.texts = texts
	_main._controls_menu.texts = texts


func _language(trace: bool) -> bool:
	if not _main._instruction.visible:
		return _error(_case + ".label_shown", "expected an instruction")
	var english: String = _main._instruction.text
	var path := _files.path_join("texts-de.csv")
	var csv := FileAccess.open(ProjectSettings.globalize_path(Texts.FILE), FileAccess.READ)
	var copy := FileAccess.open(path, FileAccess.WRITE)
	var header := csv.get_csv_line()
	header.append("de")
	copy.store_csv_line(header)
	while not csv.eof_reached():
		var row := csv.get_csv_line()
		if row.size() >= 2:
			row.append("[de] " + row[1] if row[0].begins_with("route.") else "")
			copy.store_csv_line(row)
	copy.close()
	_set_texts(Texts.new("en", path))
	for language in ["de", "en"]:
		_main.settings.set_value("game", "language", language)
		await observed
		await observed
		var expected := "[de] " + english if language == "de" else english
		if not _main._instruction.visible or _main._instruction.text != expected:
			_error(_case + ".label_" + language, _main._instruction.text)
		if trace:
			_trace.append("changes.%s\t0\t%s" % [language, _answer()])
	_set_texts(Texts.new())
	return true


# Ordinary debug build only. Include extracting the fields, looking up the words and formatting the label.
func _timing() -> bool:
	var rows := ["drive tick key path median_us min_us max_us"]
	for drive in ["quiet", "cut"]:
		_begin("timing." + drive)
		if not await _load_replay(drive):
			return false
		for tick in [600, 2400, 4800, 7200, 9600, 12000, 14400]:
			if not await _seek(tick):
				return false
			for path in (["pair", "next"] if _combined else ["pair"]):
				var times := []
				var key := ""
				var label := ""
				var distance := -1.0
				for batch in 21:
					var start := Time.get_ticks_usec()
					for call_index in 200:
						if path == "next":
							var next: Dictionary = _sim.route_next()
							key = next.key
							distance = next.distance_m
						else:
							key = _sim.route_instruction()
							if key != "":
								distance = _sim.route_distance_m()
						if key != "":
							var words: String = _main.texts.text(key)
							label = words if distance < 0.0 else "%s   (%d m)" % [words, roundi(distance)]
					times.append((Time.get_ticks_usec() - start) / 200.0)
				if key == "" or label != _main._instruction.text:
					return _error("timing.label", "%s %d %s" % [drive, tick, label])
				times.sort()
				rows.append("%s %d %s %s %.3f %.3f %.3f" % [drive, tick, key, path, times[10], times[0], times[20]])
	_write("timing.txt", rows)
	return true


# Exclude the check's calls from main's work, even on the counted old build that constructs a plan per call.
func _getter(method: String, branch: String):
	_last = _sim.route_work()
	var answer = _sim.call(method)
	var diff := _delta()
	if diff[branch] != 1 or _queries(diff) != 1 or (_combined and diff.plans != 0):
		_error(_case + ".getter", "%s: %s" % [method, diff])
	return answer


func _check_label() -> void:
	var key: String = _getter("route_instruction", "answered")
	var distance: float = _getter("route_distance_m", "answered")
	var words: String = _main.texts.text(key)
	var expected := words if distance < 0.0 else "%s   (%d m)" % [words, roundi(distance)]
	if not _main._instruction.visible or _main._instruction.text != expected:
		_error(_case + ".label", "tick %d: %s vs %s" % [_sim.tick(), _main._instruction.text, expected])


func _refusals() -> bool:
	var epoch: int = _sim.epoch()
	var end: int = _sim.replay_end()
	var label: String = _main._instruction.text
	for refusal in ["range", "reset", "traffic", "stale"]:
		_main._say("")
		match refusal:
			"range": _sim.play_from(end + 10, epoch)
			"reset": _sim.reset()
			"traffic":
				var error: String = _sim.play_replay(_input.path_join(REPLAYS.traffic + ".replay"))
				if error != "":
					return _error("C6.traffic", error)
			"stale": _sim.play_from(600, epoch - 1)
		if not await _until(refusal, func(): return _main._message.text != ""):
			return false
		var text: String = _main._message.text
		var right := false
		match refusal:
			"range": right = text == "replay refused: tick %d is outside the recording (0 to %d)" % [end + 10, end]
			"reset": right = text == "a replay is playing: take over before resetting"
			"traffic": right = text.begins_with("replay refused: it was driven on the road network") and text.contains("holding other values")
			"stale": right = text.ends_with("choose it again")
		if not right or not _showing(epoch, 1200) or not _main._instruction.visible or _main._instruction.text != label:
			return _error("C6." + refusal, text)
	return true


func _count() -> bool:
	for tick in [0, 600, 1200]:
		if "on-route district-route-clean %d yes" % tick not in _manifest:
			return _error("setup.off_route_tick", str(tick))
	var rows := []
	_begin("C1")
	if not await _load_replay("quiet"):
		return false
	_check_label()
	rows.append(_summary())

	_begin("C4")
	var label: String = _main._instruction.text
	for frame in 120:
		await observed
		if _drawn or not _main._instruction.visible or _main._instruction.text != label:
			return _error("C4.pause", str(frame))
	rows.append(_summary())

	_begin("C5")
	for tick in [600, 1200]:
		if not await _seek(tick, tick == 600):
			return false
		_check_label()
		for frame in 10:
			await observed
	rows.append(_summary())

	_begin("C6")
	if not await _refusals():
		return false
	rows.append(_summary())

	_begin("C2")
	_main.autopilot = {"throttle": 0.0, "brake": 1.0, "steer": 0.0, "handbrake": false}
	var epoch: int = _sim.epoch()
	label = _main._instruction.text
	_sim.take_over()
	if not await _changed(epoch, 1200):
		return false
	if _sim.replay_end() >= 0 or not _main._instruction.visible or _main._instruction.text != label:
		return _error("C2.label", _main._instruction.text)
	rows.append(_summary())

	_begin("C3")
	var attempt: int = _sim.attempt_started_at()
	epoch = _sim.epoch()
	_sim.reset()
	if not await _changed(epoch, 1200):
		return false
	_check_label()
	if _sim.attempt_started_at() != attempt:
		return _error("C3.ack", str(_sim.attempt_started_at()))
	_sim.send_input(0.0, 1.0, 0.0, false, false, 0, false)
	_sim.resume()
	if not await _until("new attempt", func(): return _drawn and _sim.attempt_started_at() != attempt):
		return false
	if _sim.attempt_started_at() != 1201 or _sim.epoch() != epoch + 1:
		return _error("C3.reset", str(_sim.attempt_started_at()))
	_check_label()
	if not await _settle():
		return false
	rows.append(_summary())

	for exercise in ["free", "district", "district_route"]:
		_begin("C7." + exercise)
		var route: bool = exercise == "district_route"
		if not await _live(exercise, QUIET if route else ""):
			return false
		if not route:
			if not await _settle():
				return false
			await observed
			if _drawn:
				return _error(_case + ".settled", "expected an unchanged pass")
		if _main._instruction.visible != route:
			return _error(_case + ".label", str(_main._instruction.visible))
		rows.append(_summary())

	_begin("B")
	for attempt_index in 5:
		if not await _load_replay("quiet", true):
			return false
		if _empty:
			break
	if not _empty:
		return _error("B.empty_never_seen", "all five starts had a tick before the pause")
	rows.append(_summary())

	_begin("C8")
	if not await _language(false):
		return false
	rows.append(_summary())
	_begin("resize")
	if not await _paused_resize():
		return false
	rows.append(_summary())
	_write("count.txt", rows)
	return true


# Only the presentation changes. A refill would reset the selection or replace every pin.
func _review_state() -> Array:
	var list: PanelContainer = _main.fault_list
	var marks := []
	for mark: MeshInstance3D in _main._ground._marks:
		marks.append([mark.get_instance_id(), mark.position, mark.mesh.height])
	return [_sim.route_work(), _sim.epoch(), _sim.tick(), _main._to_epoch, _main._to_tick,
			_main._route_next.duplicate(), _main._instruction.text, _main._instruction.visible,
			_main._list_epoch, _main._list_index, list._items.get_selected_items(), list.item_text(0),
			get_viewport().gui_get_focus_owner(), list._why.text, list._hint.text, _main._top_focus, marks]


func _paused_resize() -> bool:
	_main.autopilot = {"throttle": 0.0, "brake": 1.0, "steer": 0.0, "handbrake": false}
	if not await _live("district_route", QUIET):
		return false
	if not await _main.start_engine():
		return _error("resize.setup", "engine did not start")
	_sim.press("drive")
	if not await _until("gear", func(): return _sim.selector() == "D" and _sim.tick() >= 60):
		return false
	_main.autopilot = {"throttle": 0.5, "brake": 0.0, "steer": 0.0, "handbrake": false}
	if not await _until("move-off", func(): return _sim.fault_count() > 0) or not await _settle():
		return false
	_main._open_fault_list(_main.texts.text("drive.so_far"))
	for frame in 5:
		await observed
	if not _showing(_sim.epoch(), _sim.tick()) or _main._list_epoch != _sim.epoch() \
			or _sim.fault_kind(0) != "observation_moving_off" or _main._ground._marks.is_empty() \
			or _main._top_focus == null or _main._route_next.key == "" or not _main._instruction.visible \
			or get_viewport().gui_get_focus_owner() != _main.fault_list._items:
		return _error("resize.setup", str(_review_state()))
	var before := _review_state()
	var original := get_window().size
	for dimensions in [Vector2i(960, 540), Vector2i(1280, 720), Vector2i(2560, 1080), original]:
		get_window().size = dimensions
		for option in ["larger", "auto"]:
			_main.settings.set_value("graphics", "ui_scale", option)
			for frame in 5:
				await observed
			if get_window().size != dimensions or _main._settings_engine.read().get("ui_scale") != option \
					or not _main.fault_list.visible or _review_state() != before:
				return _error("resize.changed", "%s %s %s vs %s" % [dimensions, option, before, _review_state()])
	print(PREFIX, "paused resize unchanged at ", _sim.tick(), " work=", _sim.route_work())
	_main._close_fault_list()
	_main.autopilot = null
	return true


func _sweep() -> bool:
	var rows := []
	for pack in ["worlds", "cut"]:
		_begin("sweep." + pack)
		if pack == "worlds":
			if not await _live("district_route", QUIET) or not await _settle():
				return false
		elif not await _load_replay("cut"):
			return false
		_last = _sim.route_work()
		var result: Dictionary = _sim.route_sweep()
		var diff := _delta()
		var steps: int = _steps[pack]
		rows.append("%s samples=%d beyond=%d mismatches=%d work=%s" % [
				pack, result.samples, result.beyond, result.mismatches.size(), diff])
		rows.append_array(Array(result.mismatches))
		if result.samples != 60 * steps + 4 or result.beyond < 1 or not result.mismatches.is_empty() \
				or diff.plans != 0 or diff.answered != 30 * steps or diff.off_route != 30 * steps + 2 \
				or diff.no_lane != 2 or diff.beyond_lane != result.beyond or _queries(diff) != result.samples:
			_error(_case + ".samples", str(result))
	_write("sweep.txt", rows)
	return true
