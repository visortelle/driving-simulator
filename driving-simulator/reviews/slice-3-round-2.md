# Slice 3, review round 2: answers

Each finding was verified with a test written before the fix and run on the unchanged code. All seven failed, so
all are confirmed; all are fixed, and none is deferred. After the fixes the district's drives were recorded again
with `crates/sim-server/examples/record_district.rs`: all eleven still raise exactly their faults, and the clean
route still finishes with none. The whole suite is green through the nix shell, clippy (with the examples) and
fmt are clean, and the nine Godot checks pass through `./run.sh`.

## F1 (medium): a shared stop-line endpoint produces two red-light faults

- **Verdict:** confirmed and fixed.
- **Test:** `a_line_crossed_where_two_lines_meet_counts_once` in `crates/sim-core/src/street_tests.rs`. At the
  lights at tick 2600, both northbound groups are red, and the car's front crosses exactly at x = 3.25, where the
  inner lane's stop line ends and the outer lane's begins. The car is placed so that its front lies exactly
  there in the outline's own arithmetic. On the unchanged code the drive raised
  `[SolidLineCrossed, RedLight, RedLight]`; now it raises one RedLight (the solid line is a separate, rightful
  fault).
- **Change:** `passes` in `crates/sim-core/src/street.rs` takes a line's span as half-open, from its first end up
  to but not including its second. Lines of lanes side by side meet end to end, so a crossing exactly where they
  meet belongs to one of them.

## F2 (medium): an abandoned turn-on-red crossing can disappear

- **Verdict:** confirmed and fixed.
- **Test:** `a_red_line_passed_and_backed_out_of_is_a_red_light` in `crates/sim-core/src/street_tests.rs`. With
  turning on red allowed:
  - the car stands at the outer northbound line on red;
  - its front goes 1 m past the line, the middle well behind;
  - it backs out (looking first), waits for green, indicates, looks in the mirror, and turns right.
  On the unchanged code the drive raised nothing: the pending verdict was settled by the later legal turn. Now it
  raises one RedLight, dated where the front passed the line.
- **Change:** `crates/sim-core/src/street.rs`. A line passed on red where turning on red is allowed now waits only
  while the car goes on into the junction:
  - once the front is back behind that line, it is a red light, dated at the crossing;
  - a pending one is also settled as a red light before any later line is judged, so it can never be taken by
    another manoeuvre.

## F3 (medium): crossing from the broken side of a directional marking is penalized

- **Verdict:** confirmed and fixed.
- **Test:** `a_line_crossed_from_its_broken_side_is_no_fault` in `crates/sim-core/src/street_tests.rs`, on a
  network built in the test. Two northbound lanes are side by side; the inner lane's right side is broken, the
  outer lane's left side is solid, and they name each other. The fixture `Drive` now carries its map, so a test
  can drive on such a network.
  - Moving smoothly from the inner lane into the outer one raised SolidLineCrossed on the unchanged code; now it
    raises nothing.
  - The opposite move still raises one.
- **Change:** in `crates/sim-core/src/street.rs`, the outline across a line between lanes (or a lane and a
  median) is one crossing.
  - It remembers the lane it began from and the side it crossed from.
  - It is judged by the line on that side, along the lanes it began in (that lane and its next and previous
    stretches), with one fault at most.
  - It ends once the outline is clear of every such line.
  - A crossing that began on a broken stretch and reaches the solid one ahead is still a fault (round 1, F5, whose
    test still passes).

## F4 (medium): the route overlay directs the lane change across the solid marking

- **Verdict:** confirmed and fixed.
- **Tests:**
  - `a_route_changes_lane_only_across_a_line_it_may_cross` in `crates/district-gen/src/tests.rs`. On the
    unchanged generator it failed with "route tour moves from lane 7 into 6 across a solid line": the route's own
    path moved over on the stretch beside the left-turn lane.
  - `the_tours_line_moves_over_where_the_line_may_be_crossed` in `crates/sim-core/src/route.rs`. The overlay was
    moved there from the bridge unchanged, so it can be tested; it failed with "the line moves over from
    [4.875, -351.75] to [1.625, -351.75]", as the reviewer read. Now the line moves over once, at least 5 m before
    the solid line begins.
- **Change:**
  - `crates/district-gen/src/extras.rs` (`move_over`) puts a route's move into the lane beside on the last
    stretch where every line crossed may be crossed from that side (for the tour, the stretch before the
    left-turn lane), then on along the lanes of that side.
  - `sim_core::route::overlay` draws a move into the lane beside across that stretch, from 30 m to 10 m before its
    end.
  - The bridge's `route_points` now returns this overlay.
  - The route test reads the new path: the outer and the inner lane of one stretch are both step 1, and the
    distance to the lights counts each stretch once.

## F5 (medium): multi-lane bends leave through lanes without successors

- **Verdict:** confirmed and fixed.
- **Test:** `a_bend_keeps_every_lane` in `crates/district-gen/src/tests.rs`. Two two-way streets with two lanes
  each way meet in a bend. On the unchanged generator there were 2 paths instead of 4; now there are 4, all
  Straight, lane by lane (inner to inner, outer to outer), and no lane is cut off.
- **Change:** `crates/district-gen/src/junctions.rs` joins the lanes at a bend lane by lane, as straight on,
  whichever way the bend turns, instead of choosing the lanes as for a turn.

## F6 (medium): signal validation accepts green during a conflicting amber interval

- **Verdict:** confirmed and fixed.
- **Test:** `a_green_during_a_conflicting_amber_is_refused` in `crates/road-network/src/tests.rs`. Two conflicting
  groups are given back-to-back greens, the second starting where the first's green ends, during its amber. The
  unchanged check accepted this. The test also accepts the same plan with the second green after the amber, and
  refuses an amber running past the cycle's end into a conflicting green at its start.
- **Change:** `Network::check` (`crates/road-network/src/lib.rs`) compares each group's green with the amber after
  it, as windows on the cycle (an amber may run past the end into the next cycle). Conflicting groups' windows
  may not meet. The district's plan has 2 s of all red after each amber and passes.

## F7 (medium): centre-line deduplication hides directional solid markings

- **Verdict:** confirmed and fixed.
- **Test:** the Godot check `game/tests/street_drawing.tscn`, third part. A 60 m two-way street from a stand-in
  for the bridge has a centre line that is broken for the northbound lane and solid for the southbound one,
  drawn with the lanes numbered both ways. Samples are taken 0.1 m either side of the centre.
  - On the unchanged drawing: `[[0, 0], [0, 0]]` of 116. One line of one lane's kind was drawn at the centre,
    the lower-numbered lane's.
  - Now: `[[58, 116], [58, 116]]`, broken toward the northbound lane and solid toward the southbound one, in both
    numberings.
- **Change:** `game/streets.gd` compares, at every boundary between two lanes (either way), each lane's line with
  the line the other lane has there.
  - The same: drawn once, from the lower-numbered lane (round 1, F9).
  - Different: each lane's own is drawn just inside it, side by side.
  - Toward a median: the lane's own.
