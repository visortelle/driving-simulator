# Slice 3, review round 6: answers

The last look at slice 3, handled before slice 4 because the other drivers stand on its answers. Each finding was
verified with a test written before the fix and run on the unchanged code; all six are confirmed. Five are fixed,
each as the rule of its class, which the tests of that class now walk. F6 is not fixed in the hour given to this
round and stays under "Known issues" in `PROGRESS.md`. The whole suite is green through the nix shell.

## F1 (medium): a stop line can obey another movement's signal

- **Class:** rule 3, a reference that points to something not its own. Here the stop line's group belongs to the
  right junction but not to its lane's paths. This is the second case of the class, after round 5's F4.
- **Verdict:** confirmed and fixed.
- **Test:** `a_stop_line_under_another_movements_signal_is_refused` in `crates/district-gen/src/tests.rs`. The
  district's outer northbound line at the lights is given the left-turn lane's group. On the unchanged code it was
  accepted; now it is refused.
- **Rule and change:** one source for the signal of an approach. `Network::check` refuses a stop line whose kind is
  not the control of every junction path from its lane: Signal(g) and Signal(g), stop and stop, give way and give
  way. The traffic will follow the paths' controls and the judge reads the line, so both read the same signal.

## F2 (medium): reciprocal references can connect geometrically disconnected roads

- **Class:** rule 3 again: a reference that its reciprocal names back, but whose geometry says otherwise.
- **Verdict:** confirmed and fixed.
- **Test:** `a_path_whose_ends_do_not_meet_its_lanes_is_refused` in `crates/road-network/src/tests.rs`, the
  reviewer's case. The straight path is sent to the eastbound lane with both lanes' links repaired. It was accepted;
  now it is refused.
- **Rule and change:** a connection is refused unless its ends meet within `JOIN_M` (5 cm):
  - a junction path starts at its lane's end and ends at its next lane's start;
  - a lane ends where the lane joined after it starts;
  - a stop line lies across its lane's end.
- **The class walk:** `every_reference_bent_with_its_reciprocals_repaired_is_refused`
  (`crates/district-gen/src/tests.rs`) is the seeded walk the reviewer asked for. It makes 300 corruptions of the
  district: a path sent to or from another lane, a lane joined to another, a stop line given another group or put on
  another lane, and a path given another group. Each sets another value in range, with every reciprocal reference
  repaired, and each must be refused. All are. It prints its seed if one is accepted.

## F3 (medium): lane cuts change matching over an area at bends

- **Class:** rule 1, answers that depend on how the lines are cut; here through ids at ties.
- **Verdict:** confirmed and fixed.
- **Test:** `outside_a_plain_bend_a_cut_changes_no_answer` in `crates/road-network/src/tests.rs`, the reviewer's
  bend: north at 30 km/h, then east at 50 km/h. It checks five points outside the bend, before and after cutting the
  first lane. On the unchanged code, at [-0.5, -0.5] the answer went from north/30 to east/50; now none changes.
- **Rule and change:** where two joined lanes are equally near, the matching decides by geometry and never by an id
  (`crates/road-network/src/locate.rs`):
  - Where two joined lanes meet, the place belongs to the later one (half-open).
  - Outside a bend, past one lane's end and before the next one's start, the line halving the bend decides.
  - Any other tie goes to the lane the point is on the left edge of, then by direction, and only then by id. On the
    line between two lanes, that is the lane on the right, as a stop line's half-open span gives.
  - The ends of a segment are returned exactly, so two joined lanes find the same point.
- **The class walk:** `the_networks_answers_do_not_depend_on_how_its_lines_are_cut` now also runs a network of four
  joined lanes, which the generator cannot make. It has a right-angled plain bend, a straight joint with a change of
  limit, and a 45-degree bend into a lane of two segments, each lane at another limit. The test now compares the
  direction too.

## F4 (medium): amber ownership disagrees with crossing ownership at shared endpoints

- **Class:** which line owns this place (rule 2), the second case after round 3's F1.
- **Verdict:** confirmed and fixed.
- **Test:** `on_the_line_between_two_groups_the_amber_and_the_crossing_name_one_line` in
  `crates/sim-core/src/street_tests.rs`, the reviewer's case. The one-group lights are given a 40 m left-turn lane.
  The front sits exactly on the line between it and the outer lane, 10 m back at 40 km/h when the outer group turns
  amber, then goes across. On the unchanged code it got one RedLight; now none.
- **Rule and change:** one function, `lane_under` in `crates/sim-core/src/street.rs`, answers which lane owns a
  place. All three checks call it:
  - the amber, from where the front was;
  - the crossing, at the point where the front crosses a line: a line is passed only if its lane owns that point;
  - the stop, which now reads the walk of rule 2 from that lane. That closes round 5's exception, where the stop used
    a half-open span of its own.

## F5 (medium): a cut beyond the route endpoint removes part of the finish zone

- **Class:** rule 1: the route's extent depended on where its last lane was cut.
- **Verdict:** confirmed and fixed.
- **Test:** `a_car_past_the_end_in_the_finish_zone_finishes_however_the_lane_is_cut` in
  `crates/sim-core/src/route.rs`, the reviewer's case. A route ends 30 m along a 60 m lane, and the car stands at
  35 m, uncut and cut at 31 m. Run against the old route code (put back for the run, then restored): on the cut lane
  `advance` gave None. Now both finish.
- **Rule and change:** the route ends at a point, and its finish zone runs along the lanes joined end to end around
  that point, however they are cut (`RoutePlan::past_end`, used by `advance` and `at_end`).

## F6 (medium): short lane stretches turn broken markings into continuous paint

- **Class:** rule 1, the drawing's dash rhythm. This was already a known issue; the reviewer shows it is worse than a
  change of spacing.
- **Verdict:** confirmed by reading `_line_along` in `game/streets.gd`: every lane starts its rhythm at 0, so a
  stretch shorter than a dash is painted whole. Not run: the street-drawing check's fixture cannot yet make extra
  stretches.
- **Not fixed** in the hour given to this round. It is under "Known issues" in `PROGRESS.md`, with the reviewer's
  reproduction and what the fix needs:
  - the bridge gives each lane's distance along the lanes joined end to end;
  - `_line_along` starts its rhythm there;
  - the lane that draws a shared line is chosen by geometry, not by the lower id;
  - the fixture gains a street cut into 1 m stretches.
