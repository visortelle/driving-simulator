# Slice 3, review round 1: answers

Each finding was verified with a test written before the fix and run on the unchanged code (it failed: confirmed).
It was then fixed, and the same test passes. All eleven are confirmed and fixed; none is deferred. After the
fixes the district's drives were recorded again with `crates/sim-server/examples/record_district.rs`: all eleven
still raise exactly their faults, and the clean route still finishes with none. The whole suite is green through
the nix shell, and the nine Godot checks pass through `./run.sh`.

## F1 (high): the generated signals give conflicting movements green together

- **Verdict:** confirmed and fixed.
- **Test:** `conflicting_paths_are_never_green_together` in `crates/district-gen/src/tests.rs`. On the unchanged
  generator it failed with "paths 33 and 37 (groups 4 and 5) are both green at tick 2580": the two Cross street
  approaches shared the minor phase, and each one's single group also turns left across the other's straight
  path. A second test, `conflicting_greens_and_one_sided_neighbours_are_refused` in
  `crates/road-network/src/tests.rs`, covers the network-level refusal described below.
- **Change:**
  - `crates/district-gen/src/junctions.rs`: the plan is built from the conflict table. Groups take green in
    order (major straight and right, major left-turn lanes, minor), and each joins the first phase of its kind
    in which none of its paths conflicts with a member's; otherwise it opens a phase of its own. In the district,
    each minor approach now has its own 12 s phase, and the cycle is 77 s instead of 60 s.
  - `crates/road-network/src/lib.rs`: `Network::check` refuses a plan whose green windows give two conflicting
    paths green together, including two conflicting paths under one group.
  - The crossing test now expects the 77 s cycle, and the street tests' red-and-amber case moved to the new
    window (4530 to 4620).

## F2 (high): replay and checkpoint compatibility omit the world configuration

- **Verdict:** confirmed and fixed.
- **Test:** `a_replay_or_checkpoint_of_another_world_is_refused` in `crates/sim-server/tests/replay.rs`. A host
  driving the district (same car, exercise and preset) is offered the replay and the checkpoint of a drive
  without the road network, then of a drive on it under a profile with another speed tolerance. On the
  unchanged code the replay without a network was taken: it played, its state carried no lights, and the
  streets went unjudged. After the fix all four are declined, the drive is unchanged, and the same world's replay
  and checkpoint are taken. The world tests in `crates/sim-core/tests/world.rs` gained the same case at the core
  level.
- **Change:**
  - `Sim::from_snapshot_on` (`crates/sim-core/src/lib.rs`) and `Replay::from_bytes_on`
    (`crates/sim-core/src/replay.rs`) refuse a file without a road network when one is given, instead of
    dropping the network. `SnapshotError::World` and `ReplayError::World` now name either side as "no road
    network".
  - `same_setup` (`crates/sim-server/src/host.rs`) compares the whole world: the network and the profile.
  - The refusal says which, for example "it was driven on the road network district under the rules profile
    generic-right v1 holding other values, this game drives on the road network district under the rules
    profile generic-right v1".

## F3 (medium): reaching a stop line is treated as passing it

- **Verdict:** confirmed and fixed.
- **Test:** `reaching_a_stop_line_is_not_passing_it` in `crates/sim-core/src/street_tests.rs`. It failed on its
  first assertion: `passes` counted a front moving onto the line as passing it.
  - It also checks the stop sign with the front stopped exactly on the line: no fault.
  - And the lights with the front stopped exactly on the line on green, then going on once red: a red light.
  - The car is placed so that its front lies exactly on the line in the outline's own arithmetic.
- **Change:** `passes` in `crates/sim-core/src/street.rs` counts a line as passed when the front goes from before
  it, or from on it, to strictly beyond it. Reaching it is not passing it.

## F4 (medium): junction speed limits can come from another approach

- **Verdict:** confirmed and fixed.
- **Test:** `in_a_junction_the_limit_is_the_one_of_the_lane_the_car_came_from` in
  `crates/sim-core/src/street_tests.rs`. From South street (30 km/h), the car stands at the stop line, then
  crosses the main road at 35 km/h for 2.6 s through [4.875, -198.375], where its path meets the main road's.
  On the unchanged code it raised no fault: at that point the main road's path, with the lower id, set the limit
  to 50 and reset the count. Now it raises one speeding fault.
- **Change:** `StreetJudge::limit_kmh` gives the limit of the lane the middle is on. Inside a junction it gives
  the limit of the lane the car came from: the one it left, else the last it was on. Only a car that was never
  on a lane falls back to its path's. The judging and the HUD both use it (`Judge::street_limit_kmh`,
  `Sim::speed_limit_kmh`). `Streets::limit_kmh`, which picked the nearest path's lane, is gone.

## F5 (medium): solid-line contacts disappear across lane-segment boundaries

- **Verdict:** confirmed and fixed.
- **Test:** `a_solid_line_ahead_of_the_middle_is_seen` in `crates/sim-core/src/street_tests.rs`. The car drives
  north astride the broken line between the main road's northbound lanes and stops with its middle at
  z = -350, its front past the start of the solid line at z = -351.75. On the unchanged code it raised nothing;
  now it raises one SolidLineCrossed.
- **Change:** `crates/sim-core/src/street.rs` measures each corner against the lane under it:
  - the lane the middle is on;
  - for a corner past that lane's end or before its start, its plain next or previous stretch;
  - on a junction path, the two lanes it joins;
  - in a junction off any path, the lane the car came from.

## F6 (medium): reversing through a no-entry entrance avoids its fault

- **Verdict:** confirmed and fixed.
- **Test:** `reversing_into_a_one_way_street_past_its_no_entry_sign` in `crates/sim-core/src/street_tests.rs`.
  From West street into the junction, the car turns to face west, looks over its shoulder and backs east into
  Mill lane at its no-entry end. On the unchanged code the passage was judged as a left turn: wrong lane for the
  turn, and turning without the mirror and the indicator. Now it raises one NoEntry.
- **Change:** `judge_passage` decides "into a lane against its direction" from the way the middle moved during
  the tick, not the way the car faces. A car backing out of a junction is no turn to signal. Wrong way stays a
  matter of driving forwards, since reversing round a corner legally moves against a lane for some metres.

## F7 (medium): closed junction sides contain pavement that is judged as carriageway

- **Verdict:** confirmed and fixed.
- **Test:** `a_junction_side_without_an_arm_ends_at_the_kerb_where_its_pavement_begins` in
  `crates/district-gen/src/tests.rs`. On the unchanged generator `on_carriageway([0, -605])` was true, inside
  the pavement drawn north of the T. The test also checks a 0.5 m grid over the whole district (off every edge)
  for points that are both pavement and carriageway; there are none now.
- **Also:** `the_pavement_beyond_a_t_junction_is_off_the_carriageway` in `crates/sim-core/src/street_tests.rs`
  drifts a car onto that pavement and gets one LeftCarriageway.
- **Change:** `crates/district-gen/src/junctions.rs` builds a junction's area side by side:
  - where a street leaves, the box reaches the setback as before;
  - where none does, it ends at the kerb of the street running past, where the pavement begins.

## F8 (medium, spec mismatch): the accepted turn-on-red setting has no effect

- **Verdict:** confirmed and fixed (implemented rather than refused, since the brief asks the profile to say it).
- **Test:** `turning_on_red_where_the_profile_allows_it` in `crates/sim-core/src/street_tests.rs`. On the
  unchanged code a right turn on red after a stop at the line raised RedLight even with `turn_on_red = true`.
  Now:
  - a turn to the kerb side after the stop is no fault;
  - the same turn with the setting false, the turn without the stop, and going straight on after the stop each
    raise RedLight.
- **Change:** `crates/sim-core/src/street.rs`.
  - The stop is recorded at signal lines too, as at stop signs: standing still with the front within the stop
    zone.
  - With `turn_on_red`, a line passed on red (or red and amber) after that stop is held until the car comes out
    of the junction. It is no fault for a turn to the kerb side of the profile's driving side; otherwise it is a
    red light, dated where the line was passed.
  - Coming back into the lane also raises it.

## F9 (medium): drawing broken centre lines twice can make them look solid

- **Verdict:** confirmed and fixed.
- **Test:** the Godot check `game/tests/street_drawing.tscn`, first part. It draws a 60 m two-way street with a
  broken centre line from a stand-in for the bridge and samples the painted centre line every half metre. On the
  unchanged drawing 116 of 116 samples were painted; now 58 of 116.
- **Change:**
  - `game/streets.gd` paints a centre line once, from the lower-numbered of its two lanes.
  - The bridge gives that lane's neighbour (`SimBridge.lane_neighbour`).
  - The lanes either side of a centre line now always cover the same stretch (F11), so the dashes of one
    drawing run its whole length.

## F10 (medium): continuous raised kerbs are drawn across parking-bay entrances

- **Verdict:** confirmed and fixed.
- **Test:** the Godot check `game/tests/street_drawing.tscn`, second part. Through the real bridge, it samples the
  kerb mesh's top faces along South street's north edge where its bays are, and along the bays' back edge. On
  the unchanged drawing there was a kerb across the entrances at 176 of 176 samples and none behind the bays;
  now there are none across and 176 of 176 behind.
- **Change:**
  - `game/streets.gd` lays kerbs along every edge of the carriageway (lane sides at a kerb, bays, junction
    areas) in half-metre pieces. It leaves out each piece where the ground just beyond is carriageway too: a bay
    beside a lane, the lane beside a bay, a bay beside a bay, a lane leaving a junction.
  - The generator had also left 0.5 m of plain ground between neighbouring bays, which was neither bay nor
    pavement. The network judged it off the carriageway, so a car parked a little off-centre would have "left the
    carriageway". `crates/district-gen/src/extras.rs` now lays the bays side by side, separated only by paint,
    and sets the pavement back over exactly their length.
- **Note on the check:** seen from above, a raised strip's walls are lines, and Godot's point-in-triangle test
  counts anything along such a line. The check therefore samples top faces only, off the bays' 6 m boundaries.

## F11 (medium): opposite-lane neighbours become inconsistent at approach splits

- **Verdict:** confirmed and fixed.
- **Test:** `every_lane_neighbour_runs_its_whole_length_and_names_it_back` in `crates/district-gen/src/tests.rs`.
  On the unchanged generator it failed with "lane 6's neighbour 8 does not name it back". The test checks that
  each neighbour names the lane back, and that half a metre in from each end of a lane, the point across lies
  beside the neighbour.
- **Change:**
  - `crates/district-gen/src/lanes.rs` cuts both directions of a street segment at every point where either
    direction's markings change (today, where a left-turn lane begins), so lanes side by side cover the same
    stretch, and the neighbours found for them are each other.
  - `Network::check` refuses a lane whose neighbour does not have it beside itself (the lines may still differ,
    as with a line that may be crossed from one side only).
