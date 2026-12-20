# Plan: T-2100, the game draws the other vehicles, on every view (plan 2)

Paths are under `driving-simulator/` unless they start with `docs/` or `project/`. Facts were read in this session at
the lines given, in the uncommitted working tree of 2026-12-07. Plan 1 was reviewed (`project/reviews/T-2100/plan-1.*`,
revise); what changed and why is at the end.

## What exists

- The wire and the bridge (T-2099, in progress: its code is reviewed, its page waits for T-2095): every state carries
  `vehicles_near`; `SimBridge::vehicles_near` (`crates/godot-bridge/src/lib.rs:833-868`, format at `lib.rs:812-831`)
  returns one new packed array of doubles per call, 15 per vehicle: identity's high and low halves, kind, colour as
  0xRRGGBB, centre x and z, heading x and z (a unit vector toward its front), the kind's width, height and length,
  speed, braking (1/0), indicator (-1 left, 0, 1 right; the side only), parked (1/0). A parked car's high half is
  0xFFFFFFFF. Empty without a state, a welcome or traffic. Nearest first within 460 m (`traffic.rs:49`); one seed of
  the district over ten simulated minutes had at most 59 near (a sample, not a bound).
- The kinds (`data/traffic/default.toml:67-81`): car 4.4 × 1.8 × 1.45 m, five colours; van 5.4 × 2.0 × 2.2 m, two.
  The simulation draws the colour by seed and identity (`traffic.rs:1423-1446`); the game takes it as sent.
- The player's car (`game/main.gd:224-248`): on a new state `_from` becomes the last `_to`, `_to` the new state; a
  move over 5 m is shown at once (`main.gd:231-232`); every frame `_from.interpolate_with(_to, alpha)` with alpha from
  the time since the state arrived (`main.gd:247-248`). `poll` drains every message that has arrived
  (`lib.rs:177-187`), so a client below 60 frames per second skips ticks, and not the same ones from run to run.
- Conventions (`game/car_model.gd:1-3`): +x right, +y up, -z forward. Its lamps mutate their own materials
  (`car_model.gd:76-90`); the traffic must not, since its materials are shared.
- Views (`main.gd:29-30, 468-516`; `streets.gd:10`): behind, driver and top (orthographic, 60 m above, 150 m wide in
  the district). Render layer 1 shows in all three.
- Flashing: the player's phase counts from when its indicator was switched on (`crates/sim-core/src/controls.rs:160-175`),
  so it is no phase for others. The sedan flashes 90 times a minute (`data/vehicles/sedan.toml:57`).
- Signals for a check: `head_count`, `head_position`, `head_facing`, `head_group`, `light(group)` (`lib.rs:687-724`).
- Timeline: `reset`, `pause`, `resume`, `save_replay`, `play_replay`, `play_from(tick, epoch)`, `take_over`, `epoch`
  (`lib.rs:163-238, 584`); a change of timeline is answered later, with a new epoch.
- The drawing check (`game/tests/drawing.gd:9-12, 27-39, 53-66`): 30 fps, 30 warm-up and 90 measured frames, lag
  under 1.0 m, at most 3 still frames; on the training ground, without traffic.
- Screenshots (`main.gd:140-142, 644-736`): district pictures soon after start; the three driving views on the
  training ground. Nothing waits for traffic or measures frame time.

## The prerequisite and when this is ready

The game has no traffic yet: the bridge builds the world without it (`lib.rs:1058-1068`). T-2101's item 1 gives the
district's free drive its traffic in the game. This task is ready when (a) T-2099 is done and (b) T-2101's item 1 is
built and ticked. Not a `depends_on` on T-2101: that task also waits for the start menu (its item 4, T-2149), which
this task does not need. Recorded on this task's work log with this plan's outcome, and `relates_to: T-2101`.

## What is built

1. **`game/traffic_view.gd`** (new, `class_name TrafficView extends Node3D`, about 170 lines):
   - `apply(records: PackedFloat64Array, tick: int, epoch: int)`: the whole drawing logic, with no bridge in it, so a
     check can feed it records it made. Key: `(int(hi) << 32) | int(lo)` as a 64-bit int; a parked car's key is
     negative (high half 0xFFFFFFFF), which a Dictionary key allows. A new key gets a `VehicleBox` placed at once
     (from = to). A kept key keeps its node: from = its last `to`, to = the record; a move over 5 m, or an epoch
     other than the last apply's, places it at once. A key not in the records is freed in that call.
   - `update(sim)`: on a new state only (`main.gd`'s new-state branch), `apply(sim.vehicles_near(), sim.tick(),
     sim.epoch())`, so one array is made per state, never per frame.
   - `glide(alpha)`: every frame, each node's transform `from.interpolate_with(to, alpha)`. Nothing allocated.
   - Lamps by `tick`: brake lamps lit while braking; the side indicated lit while `(tick / 20) % 2 == 0` (90 flashes
     a minute, the sedan's rate, as a fixed presentation convention: nothing judged depends on another vehicle's
     rhythm, and a replay draws the same flashes since the phase comes from the state's tick). Parked: all dark.
   - Transform: origin `(x, height / 2, z)` (the district is flat at y = 0), -z along `(hx, 0, hz)`.
2. **`game/vehicle_box.gd`** (new, `class_name VehicleBox extends Node3D`, about 80 lines): a body box of the kind's
   size, a darker roof box over its front half (shows from above which way it faces), two brake lamps and four
   indicators placed as `car_model.gd:40-52` places them. Materials are shared and never changed: one body material
   per colour, cached by colour; one lit and one dark material per lamp kind. A lamp is switched by assigning
   `material_override` to the lit or the dark one.
3. **`game/main.gd`**, about 15 lines: `start_exercise` makes a `TrafficView` beside the `StreetsView` for a world
   (`main.gd:188-191`) and frees the old one on every start, a training-ground exercise included; `_process` calls
   `update(sim)` in its new-state branch and `glide(alpha)` beside the car's line (`main.gd:247-248`). If the menu
   (T-2149) has moved these lines by then, the hooks go where the car's own update and glide are; the integration
   points are read again then.
4. No change to the bridge, the protocol, the server or the simulation.

## Checks without a screen

**`game/tests/traffic.tscn` and `traffic.gd`** (new; `TRAFFIC OK ...` or `TRAFFIC FAIL ...` with the seed and tick):

- **A. The drawing logic on records the check makes** (no simulation): a car, a van, a parked car (high half
  0xFFFFFFFF), one braking, one indicating left, one right. Each node: box size equal to its record's, -z within
  0.01 rad of its heading, body colour equal to its record's, brake lamps as braking, the indicated side lit at
  ticks 0 to 19 and dark at 20 to 39, the other side dark, a parked car's lamps dark; each key's halves come back as
  sent. Then a second set with one moved 0.3 m, one gone, one new, the order changed: the kept node is the same
  instance, `glide(0.5)` puts it half way, the gone node is freed, the new one is at its place at once; a move of
  6 m is placed at once; a new epoch places all at once.
- **B. The district with traffic** (the free drive, the player standing with the brake held), at 30 and then at 120
  frames per second (frames between states):
  - after every new state, the drawn keys equal the records' keys;
  - coverage, or the check fails: at least 5 vehicles faster than 2 m/s during the measured 90 frames, at least one
    key added, one removed, and one change of order;
  - a kept key keeps its node instance; between two frames no drawn vehicle moves more than twice its speed times
    the frame's time plus 5 cm (no jump, also in frames where keys come or go);
  - lag: each moving vehicle's drawn place within 1.0 m of its newest record; still frames: at most 3 of 90 per
    moving vehicle. Both numbers printed (item 3).
- **C. Red and green** (item 1): a vehicle on a head's approach (its heading within 25° of the head's facing
  reversed, 0 to 40 m in front of the head along that facing, within 8 m of the head's line sideways) stands (drawn
  place moves under 5 cm in a second) while the head's group shows red, and the same key moves over 1 m in a second
  after that group turns green. Prints the key, the head and both ticks. At most 180 s.
- **D. The replay** (item 4), compared on the records, not on drawn places: during 10 s of driving, keep each state's
  records by tick; save the replay, play it, wait for the new epoch; for every tick seen in both runs the records are
  equal number for number, and at least 30 ticks are common (each run skips ticks of its own). Then take over, wait
  for its epoch, and for 1 s the drawn keys equal the records' keys with no jump.
- **E. No stale vehicle**: after `reset`, after a refused change (playing a replay file that does not exist: the
  epoch stays, the vehicles stay), and on switching to the training ground (no `VehicleBox` left anywhere under the
  main scene) and back (drawn again).

The ten existing checks still pass; `drawing.gd` is unchanged (it drives on the training ground).

## Items 2 and 5: built here, run with a window

Both need the real renderer. Builders here run the game `--headless` only; no window opens on the owner's screen
without the owner's word. So the harness is built and checked to start, and the two items stay open until it is run:

- **`game/tests/traffic_pictures.tscn`** (refuses to run headless, by `DisplayServer.get_name()`): the district free
  drive with traffic, the player standing; it waits until at least 20 vehicles are near, one braking and one
  indicating within 60 m in front, then saves the behind, driver and top views, and the indicating one at a lit and
  a dark tick, to `local/screenshots/traffic-*.png`. Run: `./run.sh res://tests/traffic_pictures.tscn`.
- **`game/tests/traffic_frames.tscn`** (refuses headless): vsync off, no frame cap; waits until at least 50 vehicles
  are near (the district's busy minutes; it says so and stops after 10 minutes if never), 2 s warm-up, then 10 s in
  each of the three views; writes `local/measurements/traffic-frames.json` and prints one line: vehicles near (min,
  mean, max), view, window size, renderer and adapter (`RenderingServer.get_video_adapter_name()`), frame time mean,
  50th, 95th, 99th percentile and worst. Run: `./run.sh res://tests/traffic_frames.tscn`.

## Documentation

The renderer's contract (keyed by identity, the glide, the 5 m and epoch rules, the flash convention, shared
materials) and the checks go on the game's page (T-2096) if it is published when this is built; otherwise on the
traffic's `messages.md`, "The game's side", which T-2095 publishes before T-2099 can be done, so before this task is
ready. `track docs touch` on the page used. The frame time joins it when item 5 is run.

## Performance, authorization, boundaries

- Performance, client side only: per state, one array and one pass over n vehicles near; per frame, n
  interpolations and nothing allocated; nodes made and freed only as vehicles come and go within 460 m. Each vehicle
  is 8 meshes (body, roof, six lamps), so the draw calls grow with n; materials are shared. The district's sample
  maximum is 59; 200 was a wire-size test with repeated records, not a rendering test. Item 5 is the measurement.
- Authorization and privacy: none; a local game drawing local state.
- Boundaries: the game draws only what the newest state holds and decides nothing. `TrafficView` owns the drawn
  vehicles; it consumes the bridge's array (`lib.rs:812-831`), `tick` and `epoch`. A replacement renderer reads the
  same array.

## What changed from plan 1

- The replay is compared on records at common ticks, after the new epoch is acknowledged; the drawing is tested
  apart on records the check makes, with a set alpha (Codex D1).
- The live check demands moving vehicles, additions, removals and a change of order, checks node identity and
  continuity, and binds red and green to the vehicle's approach (D2).
- Items 2 and 5 get their harness and commands, and stay open until run with a window (D3).
- The flash period is a fixed presentation convention from the state's tick, so no bridge change and no stale value
  after a replay (risk 3); shared materials are assigned, never changed (risk 1); the cost statement is scoped and
  the 59 called a sample (risk 2, and "no allocation" corrected: one array per state).
- Per-vehicle checks, reset, refused change, the switch to the training ground, and 120 frames per second (missing
  2 and 3); the prerequisite on the work log with `relates_to` (missing 1); the page fallback is published by T-2095
  first (missing 4). T-2099's state is in progress, not in review.
