# Slice 3, review round 4: answers

Each finding was verified with a test written before the fix and run on the unchanged code. All six failed, so
all are confirmed; all are fixed, and none is deferred. After the fixes the district's drives were recorded again
with `crates/sim-server/examples/record_district.rs`: all eleven still raise exactly their faults, and the clean
route still finishes with none. The whole suite is green through the nix shell, clippy (with the examples) and
fmt are clean, and the nine Godot checks pass through `./run.sh`.

## F1 (medium): changing lanes resets the obligation to stop for amber

- **Verdict:** confirmed and fixed.
- **Test:** `moving_into_the_lane_beside_under_the_same_amber_keeps_the_obligation_to_stop` in
  `crates/sim-core/src/street_tests.rs`. The lights are generated in the test without left-turn lanes, so both
  lanes of an approach share one group.
  - When the amber comes, the front is 40 m before the line at 40 km/h; stopping needs about 32 m.
  - The car then speeds up to 52 km/h, moves into the lane beside, and passes the line before red.
  - On the unchanged code: no fault, because the move decided the amber again at the shorter distance. Now: one
    RedLight.
- **Change:** `crates/sim-core/src/street.rs` remembers the amber per signal group, not per stop line. The
  decision taken when the car first saw that amber holds on any lane of the group for as long as the group shows
  amber, and is forgotten once it does not.

## F2 (medium): slight lateral movement after stopping loses a valid stop

- **Verdict:** confirmed and fixed.
- **Test:** `a_stop_counts_for_the_whole_stop_line_across_the_approach` in `crates/sim-core/src/street_tests.rs`,
  on round 3's stop crossing. The car stands with its front at x = 3.23, 1 m before the line, for 40 ticks, then
  sets off a little to the right and passes the line at about x = 3.3, in front of the lane beside. On the
  unchanged code it raised StopSignNotStopped; now nothing.
- **Change:** a stop counts for the whole line across the approach (`one_line`): the line stood at, or a line of
  the same kind at the end of a lane beside it going the same way. This applies at stop signs and to the stop that
  allows turning on red. Lanes of one approach under different signal groups, as with a left-turn lane, make
  different lines.

## F3 (medium): contact with a broken divider can suppress a different solid-line crossing

- **Verdict:** confirmed and fixed.
- **Test:** `from_one_line_onto_another_the_solid_one_is_seen` in `crates/sim-core/src/street_tests.rs`, with the
  reviewer's path in the district.
  - North in the outer lane, then diagonally across the broken divider and on over the solid centre line, then
    north.
  - The outline is never clear of a line between.
  - On the unchanged code: no SolidLineCrossed, because the one crossing kept judging the divider. Now: one.
- **Change:** the street judge keeps one crossing per line (`straddles`), each held while a corner is still over
  its line (seen from the lanes it began in, or from the lanes beyond that line) and released once clear of it.
  A corner reaching another line starts a crossing of its own, judged by that line.

## F4 (medium): the first straddling corner can hide a solid line under another corner

- **Verdict:** confirmed and fixed.
- **Test:** `a_solid_line_under_any_corner_is_seen` in `crates/sim-core/src/street_tests.rs`, on round 3's three
  stretches.
  - The car stands astride the line at z = -90, facing south.
  - It backs north to z = -99, so its rear is over the solid stretch beginning at z = -100 while its front is
    still over the broken one, and drives back.
  - On the unchanged code: no fault. Now: one SolidLineCrossed, dated when the rear reached the solid line.
- **Change:** a crossing is judged with every corner over its line on the side it began from (each measured
  against the stretch of its lanes beside that corner), not only the first corner found over a line.

## F5 (medium): a required route lane change can be placed before its declared start

- **Verdict:** confirmed and fixed.
- **Test:** `a_route_must_move_over_after_its_start` in `crates/district-gen/src/tests.rs`. The district's route
  is replaced by one starting at start_m = 201.7, 0.05 m before the solid line beside the left-turn lane, with one
  left turn. On the unchanged generator it was accepted, its move into the left-turn lane placed behind the start.
  Now it is refused.
- **Also:** `the_tours_line_begins_at_its_start` in `crates/sim-core/src/route.rs`: the map's line for the tour
  begins at its start, (4.875, -170), 20 m along the main road.
- **Change:**
  - A route now records where it starts on its first lane (`Route::start_s`; network pack format 2, checked by
    `Network::check`).
  - The generator moves a route over only on a stretch with 20 m of room after the start (`MOVE_OVER_M`, the
    length the map draws the move over); otherwise the route is refused.
  - `sim_core::route::overlay` draws the first lane from the start.

## F6 (medium): subdividing a lane centre line makes broken markings look solid

- **Verdict:** confirmed and fixed.
- **Test:** the Godot check `game/tests/street_drawing.tscn`, first part, extended: the same 60 m street with its
  centre lines given as a point every metre. On the unchanged drawing the broken centre line was painted at 116 of
  116 samples; now at 58, as with its two ends.
- **Change:** `_line_along` in `game/streets.gd` keeps the dashes' rhythm along the whole line, from one point of
  the centre line to the next, instead of starting a dash at every point.
