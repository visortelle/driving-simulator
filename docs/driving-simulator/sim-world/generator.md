---
id: 01a2518d-72e2-7cc9-b378-c705d1c4bb9c
title: How the district generator lays out a district
type: topic
visibility: internal
status: current
updated: 2026-12-12T20:23Z
rev: cb055619033addefab855db66998382a687cf82f
tasks:
  - T-2094
  - T-2237
spec: []
code:
  - driving-simulator/crates/district-gen/src
  - driving-simulator/data/worlds
---
# How the district generator lays out a district

## In short

How `district-gen` turns a short description into a network pack: the order it puts the description in, what it
lays out, the signal plans it gives and how a route is placed. The rules the generator keeps are on
[the road network's page](README.md). The source is `driving-simulator/crates/district-gen/src/`.

## The detail

`district-gen` is a tool apart, never part of the game or the server. Its description is short: streets (from, to,
lanes each way, lane width, limit, kind, one way, centre line), junction controls, crossings, parking, areas, and routes
as the turn taken at each junction.

It first puts the description in one order, as rule 16 of [the system model](../system-model.md#the-road-network)
asks. Streets and routes go by name, junctions and crossings by place, parking by street, side and start, and areas by
kind and place. Where the order would decide which of two was meant, the description is refused, and so is parking that
overlaps. A route's turns keep their order, which carries meaning.

It then lays out:

- straight streets along x or z, meeting in junction areas;
- lanes for each direction, ending 5 m before the carriageway they meet, where the stop lines are, so that a right turn curves at about 6.6 m, which a car can follow;
- stretches where the markings change: before lights the main road's inner lane becomes a left-turn lane with a solid line beside it, 40 m long in the district;
- both directions of a street cut at every such point, so lanes side by side cover the same stretch and each names the other;
- junction areas that reach the set-back where a street leaves, and only the kerb of the street running past where none does, so no pavement lies on the carriageway;
- parking bays side by side, separated only by paint, with the pavement set back over their length;
- junction paths as cubic Bézier arcs close to a quarter circle: right turns outer lane to outer lane, left turns inner to inner, straight on and through a bend lane by lane;
- signal heads, signs, zebras, pavements, the blocks between streets, speed zones, the training ground and routes.

A street may name the width of its lanes, `lane_width_m`. A street that names none takes the district's, 3.25 m unless
the description gives another. All that is laid out along a street follows its width: its lanes, stop lines, signal
heads and signs, its zebras, bays, pavements, blocks and speed zone.

Where streets of two widths meet, each keeps its own:

- a street's lanes end 5 m before the widest carriageway they meet, at the edge of the junction's area;
- a side of the junction that no street leaves ends at the kerb of the widest street running past, where the pavement begins;
- a junction path takes the narrower width of the two lanes it joins;
- where a street goes on in line as a street of another width, the kerb steps at the junction, and the straight paths run aslant from lane to lane.

A path as wide as the wider lane would reach past the narrower street's kerb on a turn into its outer lane. At the
narrower width, a path is never wider than the lane at either of its ends.

The generator refuses a lane width that a network does not take: it must be more than 0.5 m and less than 10 m. A
width that is not a number, infinite, zero or negative is among those refused. The refusal names the street, or the
district for its own width, as in `street "Mill lane": a lane width of 12 m is not one a network takes (more than 0.5 m
and less than 10 m)`. These bounds are those of the network's check, and a test holds the two to the same bounds.

A width can also leave no room. A junction's area grows with the streets that cross there. A street left with less than
1 m of lane between two of its junctions, or a junction and its end, is refused. So is a bay or a crossing that a
junction's area reaches into, even in part, and a bay whose middle is beside no lane. Each refusal names the street,
the parking or the crossing.

A crossing's signs stand 1.2 m and half the carriageway beyond the middle of the outer lane, and a network takes a sign
at most 12 m from its lane. So a crossing on a street whose kerb lies more than 10.8 m from its axis is refused, naming
the street and the crossing.

A plan gives green in order: the main road's straight and right turns for 25 s, its left-turn lanes for 8 s, the
minor roads for 12 s. Each green is followed by 3 s of amber and 2 s of all red. A group joins the first phase of its
kind in which none of its paths conflicts with a member's, or opens a phase of its own. A signalled crossing of the
district's shape so gets four phases and a cycle of 77 s: each minor approach's one group turns left across the other's
straight path.

A route moves into the lane beside on the last stretch where every line crossed may be crossed from its side. On its
first lane only the part after its start counts, and the move needs 20 m. A route records where it starts on its first
lane.

The generator uses plain arithmetic only, so that one description gives the same bytes on every machine. The test
compares two runs on one machine.

### How the lane widths are kept

These tests walk rules 20 to 25 of [the road network's page](README.md#the-generator). Most use a test network of
narrow and wide streets, with lanes of 2.5 m and 3.75 m, written in the tests.

| Test | What it walks |
|---|---|
| `every_lane_is_as_wide_as_its_street_names_or_else_as_the_districts_lanes` | Rule 20: each lane's width, and its centre line a half, one and a half or more widths from its street's axis. |
| `a_street_naming_its_lane_width_is_laid_out_as_a_district_of_that_width` | Rule 20: the district with each street naming 3.75 m gives the same pack, byte for byte, as the district whose lanes are all 3.75 m. |
| `where_streets_of_two_widths_meet_each_keeps_its_width_and_a_path_takes_the_narrower` | Rule 21: every junction path, stop line, signal head, sign at a kerb, zebra and bay. At the T where the avenue goes on as the narrower alley, the straight paths from lane to lane. |
| `a_junction_side_without_an_arm_ends_at_the_kerb_where_its_pavement_begins` | Rule 22: nowhere is both pavement and carriageway, on a 0.5 m grid over the district and over the test network. |
| `a_lane_width_a_network_does_not_take_is_refused_naming_the_street_or_the_district` | Rule 23: eight widths outside the bounds, given by a street and by the district. At the bounds, the network's own check agrees. |
| `a_lane_width_that_leaves_no_room_for_a_junction_or_a_bay_is_refused` | Rules 24 and 25: a street wide enough to leave another no room between two junctions, or to reach a bay's middle with its junction. |
| `a_lane_width_that_puts_a_crossing_in_a_junction_or_its_signs_too_far_is_refused` | Rules 24 and 25: a junction grown over a crossing, and a street of 5.5 m lanes, whose crossing's signs would stand 12.2 m from their lane. |
| `finding_f1_a_crossing_or_a_bay_reaching_partly_into_a_junction_is_refused` | Rule 24: a crossing and a bay that a junction's area, grown by a wide street, reaches into only in part. |

Rule 13 of [the system model](../system-model.md#the-road-network) is walked on the test network too, by
`the_networks_answers_do_not_depend_on_how_its_lines_are_cut`.
