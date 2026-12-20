# Slice 3, review round 3: answers

Each finding was verified with a test written before the fix and run on the unchanged code. All six failed, so
all are confirmed; all are fixed, and none is deferred. After the fixes the district's drives were recorded again
with `crates/sim-server/examples/record_district.rs`: all eleven still raise exactly their faults, and the clean
route still finishes with none. The whole suite is green through the nix shell, clippy (with the examples) and
fmt are clean, and the nine Godot checks pass through `./run.sh`.

## F1 (medium): shared stop-line endpoints lose a valid stop

- **Verdict:** confirmed and fixed.
- **Test:** `a_stop_where_two_lines_meet_counts_for_the_line_passed` in `crates/sim-core/src/street_tests.rs`, on a
  crossing generated in the test (street A, two lanes each way with a broken divider, stops for street B).
  - The car's front is put exactly at x = 3.25, where A's two northbound stop lines meet.
  - It stops 1 m before the lines for 40 ticks, then goes on north.
  - On the unchanged code it raised StopSignNotStopped: the stop was recorded for the inner line, through the
    lane matching that gives a tie to the lower id, while the crossing passed the outer one. Now it raises
    nothing.
- **Change:** `crates/sim-core/src/street.rs` finds the line ahead of the front (`line_ahead`) by the same half-open
  span as passing, instead of by the lane the front is matched to. The line is one of a lane going the car's way,
  with the front on it or before it by no more than that lane's length. The stop at a stop sign or a light, and
  the amber seen at a light, are recorded for the line the front would then pass.

## F2 (medium): backing into an adjacent approach leaves a red-light verdict pending

- **Verdict:** confirmed and fixed.
- **Test:** `a_red_line_backed_out_of_into_the_lane_beside_is_a_red_light` in
  `crates/sim-core/src/street_tests.rs`. Turning on red is allowed, and the car stands on red at the outer
  northbound line with its front at x = 3.35.
  - Its front goes 1 m past the line.
  - The nose turns left, so the front, still past the line, is over the inner lane's approach.
  - The car backs along its own axis until the front is behind the line again, still over the inner lane's
    approach (the test asserts that position), and stands. The middle never enters the junction.
  - On the unchanged code: no red light, only the two solid-line faults of the drive. Now: one RedLight.
  - My first version of this test backed straight out and passed on the unchanged code: its front came back
    behind the line while still over the outer lane's approach, which the round-2 fix already caught. The path
    above is the reviewer's.
- **Change:** a line passed on red where turning on red is allowed is now a red light as soon as the front is back
  behind that line (on or behind its whole length, wherever across it), not only when the front is matched to the
  same lane.

## F3 (medium): a continuous crossing stops checking markings beyond one successor

- **Verdict:** confirmed and fixed.
- **Test:** `astride_a_line_through_several_stretches_the_solid_one_is_seen` in
  `crates/sim-core/src/street_tests.rs`. On a network built in the test, two northbound lanes run in three
  connected stretches of 50 m, the line between them broken over two and solid over the third. The car drives
  astride x = 3.25 from z = -20 to -120. On the unchanged code it raised nothing; now it raises one
  SolidLineCrossed, with the front where the solid line begins.
- **Change:** in `crates/sim-core/src/street.rs`, a crossing's origin goes on with the car. Each tick, of the lane
  it began from and its next and previous stretches, the one beside the car's middle becomes the origin, so the
  following stretch is always among those judged.

## F4 (medium): changing lanes through a bend creates spurious turn faults

- **Verdict:** confirmed and fixed.
- **Test:** `round_a_bend_into_the_lane_beside_is_no_turn` in `crates/sim-core/src/street_tests.rs`, on the
  two-lane bend of round 2's `a_bend_keeps_every_lane`, generated in the test. The car goes north into the bend in
  the inner lane and comes out east in the outer lane, with no indicator and no mirror look. On the unchanged code
  it raised `[WrongLaneForTurn, ObservationTurning, SignalTurning]`; now none of them.
- **Change:** `judge_passage` takes the path from the lane left to the lane come out in, or else a path from the
  lane left that ends in a lane beside it going the same way. A move into the lane beside on the way, round a bend
  or straight on, is no turn. Only where neither exists does the angle between the lanes decide. The test for
  that lane is `route::beside_or_same`, now shared with the route.

## F5 (medium): route generation still falls back to crossing a solid line

- **Verdict:** confirmed and fixed.
- **Test:** `a_route_that_could_only_change_lane_across_a_solid_line_is_refused` in
  `crates/district-gen/src/tests.rs`. The district's route is replaced by one starting 220 m along the main road
  (beside the left-turn lane, across its solid line) with a single left turn. On the unchanged generator it was
  accepted, with the move into the left-turn lane across the solid line. Now the description is refused, naming
  the route and the solid line.
- **Change:** `move_over` in `crates/district-gen/src/extras.rs` no longer falls back to moving over at the end;
  where no stretch allows the move, the route is refused ("needs a move into the lane beside that only a solid
  line allows here; start the route further back or choose another turn").

## F6 (medium): the new straddle lane is not validated when restoring state

- **Verdict:** confirmed and fixed.
- **Tests:**
  - `a_crossing_remembered_on_a_lane_not_in_the_network_is_refused` in `crates/sim-core/src/street_tests.rs`.
    Street memory holding a crossing begun on lane `u32::MAX` passed `StreetJudge::check` and
    `Judge::check_streets` on the unchanged code; now both refuse it.
  - `a_snapshot_remembering_a_lane_not_in_the_network_is_refused` in `crates/sim-core/src/lib.rs` takes it
    through the snapshot. A district drive with that memory is snapshotted; the restore refuses it as damaged,
    and a running simulation offered it keeps its state.
- **Change:** `StreetJudge::check` refuses a remembered crossing whose lane is not in the network. Two test-only
  hooks let the tests damage the memory: `Judge::street_mut` and `StreetJudge::damage_straddle`.
