---
id: 01a25172-6d7c-7b7b-9b46-86bb0208eefb
title: The road network
visibility: internal
status: current
updated: 2026-12-13T17:10Z
rev: cb055619033addefab855db66998382a687cf82f
tasks:
  - T-2094
  - T-2106
  - T-2192
  - T-2237
  - T-2307
  - T-2269
  - T-2328
  - T-2236
spec: []
code:
  - driving-simulator/crates/road-network/src
  - driving-simulator/crates/district-gen/src
  - driving-simulator/data/worlds
  - driving-simulator/crates/sim-core/src/road.rs
  - driving-simulator/crates/sim-core/src/route.rs
  - driving-simulator/game/streets.gd
---
# The road network

## In short

The road network is the streets the car drives on: lanes with their centre lines, the paths through junctions, stop and
give-way lines, pedestrian crossings, traffic lights, signs, parking bays, areas and routes. The simulation reads it
through one map, `RoadMap`, which says which lane a point is on, how far along it and how far from its centre. Today
one network exists: a small invented district that a generator writes from a short description, with one route that an
exercise follows. The rule everyone must know: the network's answers never depend on how its lines are cut into pieces.

## How it behaves

### The map

1. A point is matched to the lane whose band holds it, with its distance along the lane and its offset from the centre line, positive to the right. <!-- T-2087 -->
2. Between lanes equally near, geometry decides: where joined lanes meet, the later lane; outside a bend, the line halving it; otherwise, the lane the point is on the left edge of. <!-- T-2087 -->
3. The map gives the same answers however a lane's centre line is cut into pieces or given by more points. <!-- T-2087 -->
4. Whatever looks along the lanes walks the lanes joined end to end by distance, never one piece ahead or behind. <!-- T-2087 -->
5. One walk lists the stop lines and the junction paths ahead of a place along every branch, each once at its shortest distance, out to a stated horizon. <!-- T-2106 -->
6. One question says which lane owns a place, and on the line between two lanes it is the lane on the right. <!-- T-2087 -->
7. A point is on the carriageway when it is on a lane, a junction path, a junction, a parking bay, a median or the training ground. <!-- T-2087 -->
8. Every tick the simulation matches the car's centre and the middle of its front, and keeps both in the state. <!-- T-2087 -->

### What a network must be

9. A network is refused unless every reference is in range and points to something of its own, and the refusal names what holds the reference. <!-- T-2087 -->
10. A network is refused where a stop line names another control than the paths from its lane, or where the ends of a connection are more than 5 cm apart. <!-- T-2087 -->
11. A network is refused where its plan shows two conflicting paths green together, or one green while the other shows amber. <!-- T-2087 -->
12. A pack is refused unless its magic, format version and fingerprint match and its network passes the same check. <!-- T-2087 -->
13. A snapshot or a replay restores only on the network its fingerprint names, and one made without a network only where none is given. <!-- T-2087 -->

### The lights

14. A light is worked out from the ticks since its plan started: green, then amber, then red, and red with amber before green where the rules profile shows it. <!-- T-2087 -->
15. A snapshot or a replay shows the same lights at the same tick. <!-- T-2087 -->

### The generator

16. One description gives the same network, byte for byte, whatever order it lists its parts in. <!-- T-2087 -->
17. A description is refused where only its order could tell two parts apart: two streets or routes of one name, or two junctions or crossings at one place. <!-- T-2087 -->
18. A route moves into the lane beside only on a stretch where every line it crosses may be crossed from its side, with 20 m of room after the route's start. <!-- T-2087 -->
19. A route that could only move over across a solid line is refused. <!-- T-2087 -->
20. A street may name its lanes' width, and one that names none takes the district's. <!-- T-2237 -->
21. Where streets of two widths meet, each keeps its own, and a junction path takes the narrower lane's width. <!-- T-2237 -->
22. A junction's side that no street leaves ends at the kerb of the widest street past it, where the pavement begins. <!-- T-2237 -->
23. A lane width a network would not take is refused, naming the street or the district that gives it. <!-- T-2237 -->
24. A street with less than 1 m of lane between two of its junctions or ends is refused, as is a bay or a crossing reaching into a junction's area, even in part. <!-- T-2237 -->
25. A bay whose middle is beside no lane is refused, as is a crossing whose signs would stand over 12 m from their lane. <!-- T-2237 -->

### Routes

26. The car is on the route while its middle is in a lane of the route, or one beside it going the same way, from where it was to the junction after next. <!-- T-2087 -->
27. Inside a junction progress holds, so a car that crosses a junction wide of its path is still on the route when it comes out in the right lane. <!-- T-2087 -->
28. Leaving the route is no fault: the game says so, and progress resumes when the car is back on the route. <!-- T-2087 -->
29. The route is finished when the car stands still past its last junction, within 15 m of its end along the route, also on the lanes joined after that end. <!-- T-2087 -->
30. Directions name the next junction's turn and control, or a bend, with its distance, and after the last junction ask the driver to pull up. <!-- T-2087 -->

## Limits

The streets are straight and meet at right angles. There are no curves, slopes, roundabouts or kerb radii: a junction's
area is a rectangle. A street's lanes share one width, which does not change along it: 3.25 m in the district.
The generator lays out streets for traffic on the right only.

The lights run fixed-time plans. There are no detectors and no coordination between junctions: every plan's cycle
counts from tick 0.

Directions are words on the screen, with no sound.

The map and the generator use plain arithmetic only, with no sine or cosine, so that a network and its answers are the
same on every device.

The district is invented. It was written from an empty file, with no map data and no real place, as rule 10 of
[the system model](../system-model.md#the-simulation) asks of the designed city's file.

## What exists

- `crates/road-network/` holds types, checks, map, pack, lights and test helpers apart from Godot and the generator.
  Test cuts must cross all neighbouring lanes in order and leave at least 0.5 m per piece by default.
  Pieces pair in travel order, reversed for opposing lanes. <!-- T-2328 -->
- `crates/district-gen/` is the generator, a command-line tool: `district-gen <description.toml> <network pack>`.
- `data/worlds/district.toml` describes the district: seven streets, the controls of seven junctions, two zebra
  crossings, two stretches of parking, the training ground and the route `tour`.
- `crates/sim-core/src/road.rs` keeps the car's place on the network and the lights' clock in the state.
- `crates/sim-core/src/route.rs` follows a route, and `data/exercises/district_route.toml` is the exercise that drives
  `tour`.
- The pack is a build product, kept out of the repository: `run.sh` writes `local/worlds/district.network` before every
  start, and the tests generate their own.

## How it works

### What a network holds

Everything is indexed by plain integer ids into the network's lists. Coordinates are metres on the ground, x east and
z south, and every centre line runs in its lane's direction of travel.

A lane holds its centre line, width and kind of road: main, side or access. It has a signposted limit or none, and then
the rules profile's default for its kind, today 50 km/h on a main road and 30 on the others. It names its street, what
lies beside each side with the line there, its successors and predecessors, and whether it may be entered.

A junction path runs from one lane's end to another lane's start, with its centre line, its turn and its control: a
signal group, stop, give way, priority or none. A junction holds its area and the pairs of its paths that cross or
merge. The rest are stop and give-way lines across lane ends, pedestrian crossings, signal groups with fixed-time plans
and heads, signs from a small neutral vocabulary, speed zones, parking bays, areas and routes.

### The map

`RoadMap::new` checks the network, takes its fingerprint and builds a grid of 8 m cells. Each cell lists the
centre-line segments near it, in a fixed order. A query reads one cell's list with plain arithmetic. The map also
finds each signal group's plan once, the first the network lists for the group's junction (`RoadMap::plan_of`).

A point is projected on a whole centre line. A point past a lane's end, or before its start, is that lane's only where
another lane is joined to it there and lies farther away. Outside a bend the bisector decides which direction
applies, whether the bend lies within a lane or joins two lanes.

Among lanes still equally near, the point goes to the lane it is on the left edge of, so a line between two lanes
belongs to the lane on its right. Then the direction decides. An id decides only between lanes of one direction with
the point on the left edge of both, which lanes side by side never give.

Whatever looks along the lanes walks them by distance. `run_around` lists the lanes joined end to end with a lane, each
way, while those walked are together shorter than the reach asked. `locate_along` measures a point against the line
they make. `stop_lines_ahead` and `paths_ahead` share one walk over the lanes and paths that follow on every branch,
out to a horizon; [the traffic's set-up check](../sim-traffic/README.md#lines-and-junctions) reads the second. This is how
rule 13 of [the system model](../system-model.md#the-road-network) is kept.

### What it costs

The map's grid covers the network's whole bounding rectangle in 8 m cells, so its
memory grows with that rectangle's area, not with the number of lanes. Finding the lane or the junction path under a
point reads one cell, and finding a light's plan reads one index, however many plans there are. Whether a point is on the carriageway also tries every junction, bay and area in turn, and the
fault engine asks it for the car's four corners every tick.

The walk ahead takes the nearest lane end first. Lengths are nonnegative, so no later arrival can be shorter.
It expands each lane once, even at merges and loops. The trees for the queue, visited lanes and results use 64-bit
keys. Each step down a tree tests a different bit, so an operation follows at most 64 branches and adds at most one.
Time and memory grow at most linearly with the number of successor entries within reach. <!-- T-2236 -->

### A verdict at a line

[The fault engine](../sim-rules/README.md) reads the stop lines ahead through that one query: at an amber with the stopping distance as its
horizon, and at a stop within the stop zone. Lines of one kind at the ends of lanes side by side going the same way
count as one line across the approach. Which lane owns a place is one question, `lane_under`: the amber asks it where
the front was, the stop where the front is, and a crossed line where the front crossed it. This is rule 14 of
[the system model](../system-model.md#the-road-network).

Distances run to the paint, which may lie 5 cm either side of the lane end. At a crossing or in the gap before
the paint, the judge checks 10 cm back, even across a cut. <!-- T-2307 -->

### What a network must be

`Network::check` runs whenever a map is built, and so whenever a pack is read. It refuses values out of range, lines
without two distinct points, references out of range, and plans that do not fit their cycle. It also refuses a plan
that shows conflicting paths green together, or one green during the amber after the other's, counted across the end
of the cycle.

Then it refuses a reference that points to something not of its own, as rule 15 of
[the system model](../system-model.md#the-road-network) asks. A lane's successors and predecessors, the paths from and
into it, and the lane beside it must name it back. A path's signal group and a plan's greens must be their junction's,
and a stop line's group that of the junction its lane leads into. A sign or bay must stand within 12 m of its lane.
A route's steps must follow one another.

A zebra crossing must name at least one lane. Its first edge runs across every lane it names and its last edge
along each lane where it meets the crossing. <!-- T-2269 -->

Each lane end takes at most one stop line matching every outgoing path's control. Its ends must meet opposite
lane edges within 5 cm, in either order. The same tolerance applies where lanes and paths join.
Each refusal names the part holding the bad reference.

### The pack and the fingerprint

A pack is the magic `DNET`, the format version 2, a fingerprint of the network's bytes (`fnv1a64`), then the network in
postcard. Reading one refuses another magic, another version, a fingerprint that does not match, and a network that
fails the check.

The simulation's configuration names the network by its name and fingerprint, with the rules profile (`WorldConfig`).
The network is too large to repeat in every key frame, so it is given beside the state, never inside it. [Snapshots and
replays](../sim-core/README.md) name it by its fingerprint in their headers, and a server's checkpoint holds a snapshot. Each restores only on
that network, and the refusal names the network, as rule 5 of [the system model](../system-model.md#the-simulation)
asks.

### The lights

The state holds, for each plan, the tick its cycles count from. A group's light is worked out from the ticks since then:
green in its windows, amber for the amber time after one, and red with amber before one where the profile shows it.
Otherwise it is red, and a group the plan never gives green stays red. The light is a function of the tick, so a
snapshot or a replay shows the same lights at the same tick.

### The generator

`district-gen` is a tool apart, never part of the game or the server: it reads a short description and writes a
network pack. [How the district generator lays out a district](generator.md) gives its order, its layout, its lane
widths and its signal plans.

### Routes

A route is the network's: the generator writes it as lanes and junction paths, with where it starts on its first lane
and where it ends on its last. An exercise follows it with the goal `route`.

Progress is a step, the index of a lane of the route. Each tick the judge takes the lane under the car's middle. It
moves to the first step from the current one that the lane counts as, the same lane or one beside it going the same
way. The search stops at the second junction ahead. It counts junctions, not lanes, so a cut changes nothing.

When the lane under the car's middle is one no step counts, the car is off the route. The judge records it and raises
no fault, and the game shows the words "You have left the route". Off every lane, in a junction, a bay or beyond the
carriageway, progress holds and so does that mark, so a car that leaves its lane for the pavement keeps the
directions it had. The finish zone follows every branch without another junction, by shortest distance.
The first tick out of the last junction can land past the end and still count.

Directions are worked out for the step the car is on: the next junction's turn and control, or "follow the road" at a
bend, with its distance. After the last junction comes the distance to the end. A move into the lane beside counts
once. The bridge gives the game the key of the words, `route.<turn>.<control>`, `route.bend` or `route.end`, and the
distance. The words, in the texts file, are what an examiner would say.

### How it is kept

These tests walk the rules over seeded or listed cases:

| Test | What it walks |
|---|---|
| `the_networks_answers_do_not_depend_on_how_its_lines_are_cut` | Rule 13: the district, two small networks, joined lanes with plain bends and the network of narrow and wide streets, each given with a point every metre, cut at 24 seeded places, and both. At 1,500 seeded points: the same place within 1 mm, carriageway, limit, line beside, and stop lines ahead to 150 m. |
| `every_district_drive_is_judged_the_same_however_the_lines_are_cut` | Rule 13: every recorded district drive, at least 11, driven again on the district given finely and cut at 60 seeded places raises the same faults at the same ticks and places. |
| `an_amber_is_judged_by_where_and_how_fast_the_car_was_when_it_came_however_the_road_is_cut` | Rule 14: seeded drives, the verdict worked out by the test from the profile. |
| `every_line_moved_within_the_tolerance_is_still_judged` and `every_line_at_the_end_of_a_short_piece_is_still_judged` | Rule 14: a line moved within the 5 cm tolerance, or at the end of a piece 1 cm to 60 cm long, is still judged. |
| `every_reference_out_of_range_or_not_its_own_is_refused_by_name` | Rule 15: for each kind of reference, one out of range and one not its own, each refused by name. |
| `every_reference_bent_with_its_reciprocals_repaired_is_refused` | Rule 15: 300 seeded corruptions of the district, with every reference that names one back repaired; six kinds, each at least 40 times. |
| `a_path_whose_ends_do_not_meet_its_lanes_is_refused` | Rule 15: ends more than 5 cm apart. |
| `the_network_does_not_depend_on_the_order_of_its_description` | Rule 16: 12 seeded shuffles of the district's description, the same pack byte for byte. |
| `conflicting_paths_are_never_green_together` | No two conflicting paths green at any tick of a generated plan. |
| `the_tour_is_followed_lane_by_lane_with_its_instructions_and_end` | The route `tour`: progress, the lane beside, the directions and the end. |

This page's rules 20 to 25 are tested on [the generator's page](generator.md#how-the-lane-widths-are-kept).

### Who can reach it

A network is a file on the device. The game reads the pack of its world from `local/worlds/`, which `run.sh` fills,
and the recorded drives read the pack of the world they name. Both go through the same reading, which refuses a damaged
or inconsistent pack. Nothing changes
a network once it is built: a drive only reads it.

### Boundaries

`road-network` owns the network's types, its check, the pack, the map and the lights, and depends on nothing of the
simulation. The simulation reads it through `RoadMap`, `Location`, `Link` and `Light`. The verdicts at lines and the
routes are the simulation's own (`street.rs`, `route.rs`).

Any maker of networks provides a `Network` that passes `Network::check`, written with `pack`; nothing in the game
depends on how a network was made. The generator is one maker. Rule 17 of
[the system model](../system-model.md#the-road-network), that a row of the fault list belongs to one recording, is the
server's timeline's to keep, not the network's.

## Known gaps

- No roundabout: step 7 of slice 3's brief was not started. The hand-drawn district gives every item of the first
  country's exam checklist a place, or lists it as missing. <!-- T-2114 -->
- A broken line's dashes restart at each lane's end, so a lane cut into pieces is painted with another rhythm. A piece shorter than a 3 m dash looks solid, and where two lanes share a line, the lower-numbered one draws it. To see it, give the street drawing check's 60 m two-way street as one-metre lanes joined end to end, their neighbours named both ways: all 116 samples are then painted instead of about 58. <!-- T-2179 -->
- Only one network exists, the generated district; a hand-drawn district of about one square kilometre is planned. <!-- T-2114 -->

## Where

- `driving-simulator/crates/road-network/src/lib.rs`: the network and its check.
- `driving-simulator/crates/road-network/src/locate.rs`: the map.
- `driving-simulator/crates/road-network/src/pack.rs`: the pack and the fingerprint.
- `driving-simulator/crates/road-network/src/signals.rs`: the lights.
- `driving-simulator/crates/road-network/src/transform.rs`: a network cut or given more points, for the tests.
- `driving-simulator/crates/district-gen/src/`: the generator and its tests.
- `driving-simulator/data/worlds/district.toml`: the district's description.
- `driving-simulator/crates/sim-core/src/road.rs`: the car's place and the lights' clock.
- `driving-simulator/crates/sim-core/src/route.rs`: following a route.
- `driving-simulator/game/streets.gd`: the drawing of the streets and their lines.

## Open work

<!-- track:begin open-work -->
22 open tasks for this page: 2 in progress · 20 to do. The most urgent first:

- ◐ [T-2309](../../../project/tasks/T-2309.md) Design how road\-network maps each piece to its original line · p2
- ◐ [T-2179](../../../project/tasks/T-2179.md) The game paints a broken line with one rhythm however its lanes are cut · p3
- ☐ [T-2114](../../../project/tasks/T-2114.md) One hand\-drawn district of about one square kilometre\, and the manoeuvre ground · p2
- ☐ [T-2157](../../../project/tasks/T-2157.md) Weather and the time of day\: set from a panel\, felt on the road\, seen in the city\, counted by the rules · p2
- ☐ [T-2158](../../../project/tasks/T-2158.md) Weather and the time of day in the simulation\, the rules\, the city and the picture\: the design · p2
- ☐ [T-2233](../../../project/tasks/T-2233.md) The city holds every driving situation a learner meets\: hills\, bridges\, tunnels\, car parks\, roundabouts\, railways\, road borders\, people and animals · p2
- ☐ [T-2234](../../../project/tasks/T-2234.md) The city\'s roads\: heights\, levels\, curves\, changing widths\, lane kinds\, areas\, borders\, solid things and roundabouts\: the design · p2
- ☐ [T-2235](../../../project/tasks/T-2235.md) The driving situations as data\, and a check that every one has a place and every route passes what it claims · p2
- ☐ [T-2244](../../../project/tasks/T-2244.md) Buildings\, posts\, signs\, signals\, barriers and trees are solid\: the car stops against them\, and the contact is judged and replayed · p2
- ☐ [T-2299](../../../project/tasks/T-2299.md) Pedestrian crossing signs stand the intended distance beyond the kerb on each approach · p2
- ☐ [T-2300](../../../project/tasks/T-2300.md) A parking bay beside a T junction stays clear of the pavement on its closed side · p2
- ☐ [T-2301](../../../project/tasks/T-2301.md) The network and the district generator use one rule for valid lane widths · p2
- and 10 more (`project-tracker/track tree`, or the Tasks view)
<!-- track:end -->
