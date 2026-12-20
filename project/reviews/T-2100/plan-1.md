# Plan: T-2100, the game draws the other vehicles, on every view (plan 1)

Paths are under `driving-simulator/` unless they start with `docs/` or `project/`. Facts were read in this session at
the lines given; the working tree is uncommitted, so lines are of the working tree on 2026-12-07 01:30Z.

## What exists

- The wire and the bridge (T-2099, in review): every state carries `vehicles_near`; `SimBridge::vehicles_near`
  (`crates/godot-bridge/src/lib.rs:833-868`) returns one packed array of doubles, 15 per vehicle, documented at
  `lib.rs:812-831`: identity's high and low halves (the key, `(int(a[i]) << 32) | int(a[i + 1])`), kind, colour as
  0xRRGGBB, centre x and z, heading x and z (a unit vector toward its front), the kind's width, height and length,
  speed, braking (1/0), indicator (-1 left, 0, 1 right: the side only, the game flashes it from the state's tick),
  parked (1/0). Empty without a state, a welcome or traffic. The list is nearest first within 460 m
  (`crates/sim-core/src/traffic.rs`, `VIEW_RADIUS_M`); T-2099 measured at most 59 near in the district.
- The kinds (`data/traffic/default.toml:67-81`): car 4.4 × 1.8 × 1.45 m with five colours, van 5.4 × 2.0 × 2.2 m with
  two; the colour is drawn by the simulation from the kind's list, keyed by the identity (rule 2), so the game takes
  the record's colour as it is.
- How the player's car is drawn (`game/main.gd:221-248`): on a new state (`sim.poll()`), `_from` becomes the last
  `_to` (or the new state when the car was hidden), `_to` the new state; a move over 5 m is shown at once
  (`main.gd:231-232`); every frame the car's transform is `_from.interpolate_with(_to, alpha)` with
  `alpha = clamp((now - _arrived_usec) / TICK_USEC, 0, 1)` (`main.gd:247-248`). So the drawn car trails the newest
  state by at most a tick plus a frame.
- The model's conventions (`game/car_model.gd:1-3`): origin at the centre, +x right, +y up, -z forward; lamps are boxes
  with their own emissive material (`car_model.gd:83-90`), lit through `set_lamps` (`car_model.gd:67`); lamp colours
  at `car_model.gd:11-14`.
- The views (`game/main.gd:468-516`): behind (perspective), driver (a child of the car; culls the cabin layer), top
  (orthographic, 60 m above the car, `size` 150 m in the district, `main.gd:29-30, 485-490, 516`). The behind and
  driver cameras cull the streets' map layer (`streets.gd:10`, `MAP_LAYER := 3`; `main.gd:473, 478`). Anything on
  render layer 1 shows in all three: the vehicles need nothing per view.
- The player's indicator flashes with `sim.flash_on()` (`main.gd:431-438`), which is the player's own phase,
  counted from when the player's indicator or hazard was switched on (`crates/sim-core/src/controls.rs:160-176`;
  `lib.rs:339-341`). It is not a phase for other vehicles.
- Signals for a check: `head_count`, `head_position`, `head_facing`, `head_group`, `light(group)`
  (`lib.rs:687-714`); `game/tests/district.gd:42-46` finds a head that way.
- The drawing check (`game/tests/drawing.gd`): 30 frames per second, 30 frames' warm-up, 90 measured, the drawn car
  within `MAX_LAG_M = 1.0` of the newest state and at most 3 of 90 frames without movement.
- Replays in a check: `sim.save_replay`, `sim.play_replay`, `sim.play_from(tick, epoch)`, `sim.take_over()`
  (`game/tests/rewind_finish.gd:88, 143, 203, 223`; `main.gd:329-331`).
- Where a drive gets traffic: nowhere in the game yet. The bridge builds `WorldConfig::new(&map, profile)` with no
  traffic (`lib.rs:1058-1068`). Making the district's exercises carry traffic and the bridge load it is T-2101
  (its item 1). This plan needs that part of T-2101 built first.

## What is built

1. **`game/traffic_view.gd`** (new, `class_name TrafficView extends Node3D`, about 150 lines): the drawn vehicles,
   one child per identity, in a dictionary key → node.
   - `update(sim)`, on each new state: reads `sim.vehicles_near()` once. A key not drawn yet gets a node built from
     its kind's size and its colour and is shown at once at its place (from = to). A key drawn already keeps its
     node: from = its `to` of the last state, to = the new place; a move over 5 m (a replay, a take-over, a jump) is
     shown at once, as for the player's car. A key no longer in the list is freed in that frame. When `sim.epoch()`
     differs from the epoch of the last update, every vehicle is placed at once (no glide across a change of
     timeline).
   - `glide(alpha)`, every frame, with the alpha of the player's car: each node's transform is
     `from.interpolate_with(to, alpha)`.
   - Lamps: brake lamps lit while `braking`; the indicator's side flashes with the state's tick, on while
     `(tick / half) % 2 == 0`, `half` being the flash half period of the vehicle's data that the player's car uses
     too (read once through a new bridge function `flash_half_period_ticks()`, so the period is not a second
     constant in the game). Parked cars show no lamp.
   - Transform from the record: origin `(x, height / 2, z)` (the district is flat at y = 0), basis with -z along
     the heading `(hx, 0, hz)`.
   - Materials are shared: one body material per colour (seven in the data), one lit and one dark material per lamp
     kind; a node holds no material of its own. Nodes are built when a vehicle comes within 460 m and freed when it
     leaves; at the district's numbers (at most 59 near) no pool is needed. Cost per frame: one interpolation per
     vehicle; per state: one pass over the array.
2. **`game/vehicle_box.gd`** (new, `class_name VehicleBox extends Node3D`, about 70 lines): a box of the kind's size,
   a darker roof box over its front half (the cabin, which also shows from above which way it faces), two brake
   lamps and four indicators on its faces, the lamp boxes and colours as `car_model.gd:7-14, 40-52` place them.
3. **`game/main.gd`**, about 15 lines: `start_exercise` creates a `TrafficView` beside the `StreetsView` for a world
   (`main.gd:188-191`) and frees it on the next start; `_process` calls `update(sim)` in its new-state branch and
   `glide(alpha)` beside the car's line (`main.gd:247-248`). Nothing else changes. If the menu (T-2149) has moved
   these lines by then, the hooks go where the car's own update and glide are.
4. **`crates/godot-bridge/src/lib.rs`**, one function: `flash_half_period_ticks() -> i64`, the vehicle data's
   half period (`ControlParams::flash_half_period_ticks`, `crates/sim-core/src/vehicle/params.rs:24-34`), kept from
   the vehicle data the bridge reads at start (`lib.rs:1053`). No other bridge change.

## Checks without a screen (the evidence)

- **`game/tests/traffic.tscn` and `traffic.gd`** (new; prints `TRAFFIC OK ...` or `TRAFFIC FAIL ...`): the district's
  free drive with traffic, the player's car standing with the brake held at its start, rendering capped at 30 frames
  per second as in the drawing check. It reads only the game's own nodes (the `TrafficView`'s children) and the
  bridge.
  - Item 1: the set of drawn keys equals the keys of `vehicles_near` after every new state; a drawn vehicle stands
    (drawn place moves under 5 cm in a second) within 40 m before a signal head whose group shows red, and the same
    key moves on (over 1 m in a second) after that group turns green. It prints the key, the head, the ticks of red
    and green. Cap: 180 s; the lights of the main road are 227 m north of the start (`tests/district.gd:19-20`
    against `data/exercises/district.toml:8`), within the 460 m.
  - Item 3, the drawing check's two numbers with traffic, over 90 frames after a warm-up: for every drawn vehicle
    faster than 2 m/s, the worst distance between its drawn place and its newest state (bound: 1.0 m, the drawing
    check's), and the frames in which it did not move (bound: 3 of 90, the drawing check's); and in every frame in
    which a key came or went, no other vehicle moved more than twice its speed times the frame's time plus 5 cm.
- **The replay with traffic (item 4)**, a second part of the same check: drive (stand) 10 s, note at a tick T every
  drawn key and place; save the replay and play it from its start; at T the same keys at the same places (within
  1 mm); take over at T and, one second on, every key of T that is still within 460 m was drawn without a jump.
- The ten existing checks still pass, and `drawing.gd` unchanged (it drives on the training ground, which has no
  traffic).

## What this session cannot do: items 2 and 5

Both need the real renderer, so a window: pictures under `local/screenshots/` (`./run.sh -- --screenshots=...`,
`main.gd:140-142, 644`) and the frame time with 50 vehicles near on the Mac. Builders here run the game with
`--headless` only (no window opens on the owner's screen without the owner's word). The handoff leaves both items
open with the exact commands; the owner, or a session the owner lets open a window, runs them. A frame time measured
headless is not the frame time and is not offered as one.

## Documentation

How the game draws the traffic (keyed by identity, the glide, the jump rule, the flash from the state's tick, shared
materials) goes on the game's page (T-2096's) beside how it draws the player's car, and the frame time with it
(item 5). If that page is not published when this is built, the section goes into the traffic's
`messages.md`, "The game's side", and moves with T-2096.

## Performance, authorization, boundaries

- Performance: O(n) per frame and per state for n vehicles near (at most 59 measured in the district, 200 tested on
  the wire by T-2099); no allocation per frame; materials shared, so draw calls grow with vehicles, not with
  materials. The frame time is item 5's measurement.
- Authorization and privacy: none; a local game drawing local state.
- Boundaries: the game draws only what the newest state holds (as the instrument cluster does) and decides nothing:
  no traffic logic, no judging, no state kept that the simulation needs. `TrafficView` owns the drawn vehicles and
  consumes only the bridge's array (format at `lib.rs:812-831`) and `epoch`, `tick`, `flash_half_period_ticks`. A
  replacement renderer reads the same array.

## Order and risks

- Needs: T-2099 done (the list on the wire), and T-2101's part that gives the district's free drive its traffic in
  the game. Builds after both; the menu lane's changes to `main.gd` are merged by hand where they meet.
- Risk: with traffic in the district, a red light may not hold a vehicle within 180 s near the start; then the
  check picks the head with the longest queue in its first minute instead of the main road's.
- Risk: a lamp flash phase from the tick differs from the player's own phase; nothing judged depends on either.
