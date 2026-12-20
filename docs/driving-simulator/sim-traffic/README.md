---
id: 01a25175-312e-7737-9f73-9d5dfee78f58
title: The other drivers
visibility: internal
status: current
updated: 2026-12-13T21:39Z
rev: cb055619033addefab855db66998382a687cf82f
tasks:
  - T-2095
  - T-2100
  - T-2099
  - T-2101
  - T-2105
  - T-2104
  - T-2106
  - T-2098
  - T-2188
  - T-2230
  - T-2229
  - T-2190
  - T-2249
  - T-2250
  - T-2321
  - T-2322
  - T-2088
  - T-2279
spec: []
code:
  - driving-simulator/crates/sim-core/src/traffic.rs
  - driving-simulator/crates/sim-core/src/traffic_data.rs
  - driving-simulator/crates/sim-core/src/traffic_map.rs
  - driving-simulator/data/traffic
---
# The other drivers

## In short

The other drivers are the cars and vans that share the streets with the player's car. They arrive at the network's
entry lanes, follow their routes through lights, signs and junctions, and leave. Some parking bays hold parked
vehicles. Each driver follows the Intelligent Driver Model with numbers from one data file, and gives way by one table
that treats the player's car like any vehicle.

The traffic is part of the simulation's state. The simulation's tests and
the district's two drives in the game turn it on, and the game draws the vehicles near the player's car as boxes. The rule everyone must know: every draw comes from the drive's
traffic seed, so who arrives where and when never depends on the player.

## How it behaves

### Who is on the road

1. Vehicles arrive at the start of every lane of a main or side road that has nothing before it, on a schedule that the drive's traffic seed fixes. Where such lanes lie side by side going one way, each vehicle enters on the one its route needs. <!-- T-2229 -->
2. A blocked entry keeps its arrivals waiting in order, drops none, and lets in at most one vehicle a step. <!-- T-2087 -->
3. Each vehicle's route is drawn when it arrives. At each junction it takes a turn toward a way out, drawn by the turning shares among the turns its lanes offer, and after six junctions a path nearest a way out. <!-- T-2229 -->
4. A vehicle leaves where a lane ends with nothing after it, and the access road to the training ground is never a way out. <!-- T-2087 -->
5. The data gives each arrival a 75 % chance of being a car and 25 % of being a van. <!-- T-2087 -->
6. Each parking bay holds a parked vehicle with a seeded chance of 35 %, of a kind that fits the bay with the data's margin. <!-- T-2087 -->

### How they drive

7. A driver keeps to the centre lines of its lanes and junction paths, and never moves into the lane beside. <!-- T-2087 -->
8. A driver aims at the lane's limit times its own speed factor, and slows before a bend to the speed the bend allows. <!-- T-2087 -->
9. A driver follows the nearest road user ahead along its route, also one just ahead on another path from its own lane. <!-- T-2087 -->
10. A driver never moves into the road user ahead or past a line it must stop at. <!-- T-2087 -->
11. A driver never passes its line on red or on red with amber. <!-- T-2087 -->
12. At an amber a driver goes on only if, as it begins, the profile's rule excuses going on, the line is within the amber at its speed, and the road beyond has room. <!-- T-2087 -->
13. At a stop sign a driver stands at rest within 3 m of the line for 1 s before it may go. <!-- T-2087 -->
14. At a junction without lights a driver gives way by one table, and waits while a road user it gives way to is due within the accepted gap. <!-- T-2087 -->
15. Two road users are never on conflicting junction paths at once. <!-- T-2087 -->
16. Drivers held at their lines only by other road users go one at a time after 4 s: the first to have stopped, then the lower identity. <!-- T-2250 -->
17. A driver does not enter a junction without room after it for its length and gap. Where a queue or a line it may have to stop at lies beyond that, the room must also hold each road user already on the path ahead of it. It waits before a pedestrian crossing without room for its length and gap when it can still stop. A world where that would hold a driver for ever is refused when it is loaded. <!-- T-2249 -->
18. The simulation's view shows a driver's indicator from 40 m before a turn to the turn's end, and its brake lights while it brakes harder than 0.5 m/s² or stands. <!-- T-2087 -->

### The player among them

19. Drivers follow the player's car, give way to it and take priority over it exactly as they would a vehicle of its size in its place. <!-- T-2087 -->
20. A player's car that stands at its line without taking its turn is passed under [the standoff rule](driving.md#the-standoff), as a driver would be. <!-- T-2087 -->
21. No driver enters a junction while the middle of the player's car is inside it. <!-- T-2087 -->
22. A vehicle enters the road only with its box clear of the player's car. <!-- T-2087 -->
23. The player's car touching another vehicle, moving or parked, raises the fault `VehicleContact` once until they part, and the rules preset ends the drive. <!-- T-2087 -->

### In snapshots and replays

24. A drive in traffic comes through a snapshot and a replay unchanged: a restored snapshot and a take-over continue tick for tick like the drive. <!-- T-2103 -->

### What reaches the game

25. The district's free drive and its route have the shipped traffic with traffic seed 1, as their exercise files say, and the training ground's exercises have none. The game chooses an exercise, never its traffic, and its menu says which drives have traffic. <!-- T-2101 -->
26. Every state message lists the vehicles within 460 m of the player's car, parked cars included, nearest first, as [what the game is sent](messages.md) describes. <!-- T-2099 -->
27. The game draws every road user of the list as a box of its kind's size and colour, lit as the state says, gliding between two states as the player's car does. <!-- T-2100 -->

## Limits

The drivers are a model, not people. They follow their centre lines exactly, react at once, see the road users ahead
along their route out to 150 m, and keep the rules: none runs a red light or skips a stop. The room after a junction
path counts the road users on the driver's own path only. No generated world has two paths from one lane into one
lane, where a road user on the other path could take that room. Each follows one leader. A driving vehicle is a box
that the step moves, and a parked one is a box that never moves.

The traffic uses plain arithmetic only, by rule 21 of [the system model](../system-model.md#the-traffic). The time
between two arrivals is therefore a uniform draw between half and one and a half times its mean, not an exponential
one. A bend's radius comes from three points of its path.

The whole network is simulated, whatever a client shows. The simulation's view lists the vehicles within 460 m of the
player's car, nearest first. A client may come to draw fewer of them, never to simulate fewer: rule 24 of
[the system model](../system-model.md#the-traffic).

Every driver draws its values from the ranges of one data file once, when it arrives, and keeps them for its whole
drive.

## What exists

The traffic is one module of the simulation with one data file. Paths are under `driving-simulator/`.

- `crates/sim-core/src/traffic.rs` holds the draws, the step, the contacts, the view and the check of a restored state. Below it, `traffic_map.rs` holds the give-way table and what is worked out once from the network, and `traffic_data.rs` the data.
- `crates/sim-core/src/traffic_tests.rs` holds the tests that walk each rule, listed in [the traffic's checks](checks.md).
- `crates/sim-core/tests/traffic_replay.rs` holds the tests that carry a drive in traffic through a snapshot and a replay.
- `data/traffic/default.toml` holds the numbers, version 3. It states their sources, licence, dates and grades.
- `crates/sim-core/src/lib.rs` holds `WorldConfig::traffic`, the state's `traffic` field, the order of a tick and `Sim::traffic_view`.
- `crates/sim-core/src/judge.rs` and `data/rules/presets/default.toml` hold the fault `VehicleContact`.
- `crates/sim-protocol/src/lib.rs`, `crates/sim-server/src/convert.rs` and `crates/godot-bridge/src/lib.rs` carry the view to the game, as [what the game is sent](messages.md) describes.

## How it works

### Draws and identities

Every draw is `draw(seed, identity, counter)`, a `SplitMix64` mix that gives a number from 0 up to 1. This is how the
traffic keeps rule 19 of [the system model](../system-model.md#the-traffic). An arrival's identity is its entry's
index, shifted 32 bits left, plus its number at that entry. Entries are ordered by their start point, x first. A parked
vehicle's identity has all ones in its upper half and its bay's index below. Each identity's counters are fixed:

| Counter | What it draws |
|---|---|
| 0 | for an arrival, the wait before it; for a bay, whether it holds a parked vehicle |
| 1 and 2 | the vehicle's kind and its colour |
| 3 to 7 | the driver's speed factor, time gap, minimum gap, acceleration and comfortable deceleration |
| 8 | where the lanes a route may still take reach different junctions, which junction it goes on to |
| 9 | at the route's end, which of the lanes it may still take it ends on |
| 10 + n | the turn at the route's n-th junction |

### Arrivals and routes

An entry's mean wait between arrivals is an hour divided by its rate: 180 an hour on a main road, 80 on a side road
and none on the access road. An arrival enters on the lane its route needs, its entry or an entry beside it going the
same way, and waits there in order of its time and identity. [How arrivals and routes are drawn](routes.md) gives
when a waiting arrival enters and how its route is drawn.

On the district, the main road's inner lane takes only the vehicles that turn left at its first or second junction,
about a third of its arrivals, and the outer lane all the others. At these rates the district's two-hour run holds on
all five seeds: no vehicle is on the road longer than 630 s of the 900 allowed ([the traffic's
checks](checks.md#the-long-runs)). That measures the district and promises nothing for another world.

The 900 s belongs to the data the district is driven with: another network comes with traffic data of its own, its
rates and its limit together. On the measurement grid of 72 streets each way the limit is 1,800 s, since its slowest
vehicles wait at the lights of its edge's exits.

### What is worked out once

At setup and on restore, `TrafficMap` checks the traffic data. Each vehicle stores a byte per index, allowing
256 kinds and 256 colours per kind. The map keeps the entries, rates, choice of starting lanes, each lane's entry
and distance in junctions to an exit. Its limits come from signs or the rules profile's default for each road kind.
It keeps curve speeds, amber times and crossing spans projected on whole lanes, sorted once in travel order. A path's radius is that of the circle through its two ends
and its middle, and its curve speed is √(2 m/s² × radius).

### One step

`Traffic::step` runs in every tick, before the physics steps. It first takes a `Snapshot` of the step's start, as rule
20 of [the system model](../system-model.md#the-traffic) asks. The snapshot lists, for every lane and path, the road
users whose bodies cover it, with their front, rear and speed along it. The player's car is in it the same way: its
footprint is located on lanes and paths, a junction counting as all of its paths. Each vehicle's plan is made from the
snapshot alone, and only then written: its acceleration, the most it may move, and what it remembers of the junction
ahead.

A driver brakes for a lower speed ahead only where the desired speed changes from one link to the next, so a cut
between pieces with one limit adds no braking target. Other structural differences from cuts remain (T-2318, T-2319),
and the rounding of piece lengths is tracked with the rest of [rule 13](../system-model.md#the-road-network)'s gaps
under T-2306. <!-- T-2321 -->

Vehicles at the end of their route leave, their bodies removed in the order of their identities. The arrivals come
next. The vehicles are then stored in the order of their identities, and each box is moved to where the step put its
vehicle. After the physics steps, the contacts are read.

### What one step costs

On an Apple M4 Pro, in the release build, the typical step took 0.031 ms with 100 vehicles, 0.228 ms with 500 and
1.479 ms with 2,000, measured on 2026-12-07. [What one step costs](step-cost.md) gives the grid, the slowest steps, the
cost per vehicle, what the time goes to and what a phone would have to reach.

### How a driver decides

Each driver follows the Intelligent Driver Model with its own drawn values and one leader, gives way by one table built
for every pair of conflicting paths, and leaves a standoff by who stopped first. [How the other drivers
decide](driving.md) gives the model's formula and numbers, the give-way table with its accepted gaps, and the standoff.

### Lines and junctions

A driver brakes for its junction's line as for a standing obstacle when the light is red or red with amber, or amber
and decided as a stop. It does the same while it has not yet stood 1 s at a stop line, while the give-way table holds
it, and while the road after the junction has no room. The line is then a hard limit, also with the front exactly on
it. The stand made at a stop line and the time waited belong to the junction ahead: they are forgotten when the front
reaches its path, not where a piece of lane ends.

An amber is decided at its first tick and kept while it lasts. The driver goes on only if `street::amber_excused`
excuses it, the line is within its speed times the amber time, and the road after the junction has room. The fault
engine judges an amber with the same function, which holds the profile's rule: under "proceed" it always excuses, under
"stop if able" only a car too close to stop. A driver that first sees an amber after it began stops. At a stop
line, at rest means below `judge::REST_SPEED`, the fault engine's own measure of 0.005 m/s, so a creep is no stop for
either.

The road after a junction path has room when no road user's rear is within the driver's length and minimum gap,
moving or not. Each road user already on the path ahead makes that room longer by its length and minimum gap. In the
longer part, only a queue takes room: a road user slower than 3 m/s, the data's `queue_speed_mps`. A junction path
met within the room counts only where the driver goes through without stopping: a green light or a road with
priority (`through`). [How the other drivers decide](driving.md#the-room-after-a-junction) says why.

Beyond a pedestrian crossing, only road users slower than 3 m/s and such lines take room (`free_beyond`), so a moving
queue is followed over the crossing. Touching spans count as one crossing. A driver stopped exactly at its near edge still waits for room.

A world in which that rule would hold a driver for ever is refused when its traffic is set up, naming the line. That
is a stop, give-way or no-sign line too close behind a junction path's end or a crossing's far edge. Too close means
no further than the data's longest vehicle and its drivers' largest gap, plus 1 mm for the rounding of the sums
(`ROUNDING_M`). The road network's one walk ahead finds those lines (`RoadMap::paths_ahead`). A signal's line is left
out on purpose: lights whose greens never overlap are not looked for.

### Vehicles and the physics

A driving vehicle is a kinematic box in the physics, moved each step to where its vehicle is. A parked one is a fixed
box. A box lies along the line from its rear to its front, both on its route, as a car's body follows its axles. Laid
along the direction at its middle, its corners would swing out of the lane on a bend. Its rotation comes from the
half-angle of that line, by square roots.

A contact is read from the physics' contact pairs and raised as the fault `VehicleContact`. Its place is midway between
the two vehicles, and it carries both speeds in km/h. The player's speed is the size of its velocity as the car came
into the physics' step that met the other vehicle, sideways included. Read after that step, it would be what is left
once the step has absorbed the impact. A parked vehicle's speed is 0. It is raised once until they part. The rules
preset makes it red, one point, and the end of the drive.

### How it is kept

The [traffic tests](checks.md) include the long runs, `arrivals_follow_the_vehicle_shares` for rule 5 and
`indicators_and_brake_lamps_follow_the_thresholds` for rule 18.

The [window checks](../sim-game/checks.md#the-checks-that-need-a-window) on 2026-12-13 showed cars and vans in
all three views, red brake lamps and the left indicator lit and dark. On an M4 Pro Mac at 1280x720,
`traffic_frames` averaged 6.90 ms per frame in each view with at least 50 road users nearby.
The check uses four times the main road's usual arrivals to reach that count. <!-- T-2100 -->

### Who can reach it

Only the simulation and its tests. `WorldConfig::traffic` turns the traffic on, with its data and the drive's traffic
seed. Outside the tests only a drive's own data sets it: the `traffic` line of the exercise the game starts, or of a
scenario. The bridge's `start_server` reads an exercise's line with `traffic_of`, apart from the `Exercise` itself,
and `Scenario::load` reads a scenario's. A client cannot reach the traffic, as rule 18 of
[the system model](../system-model.md#the-traffic) asks: the messages carry only the view, and no client setting exists.

A [recording](../sim-core/README.md) holds the whole world configuration, the traffic's data and seed included. Rule 5 of
[the system model](../system-model.md#the-simulation) therefore refuses a recording driven under other traffic. A
restore checks every index the step and view use. Drivers must have entered by the saved tick.
A wait must start between entry and that tick, inclusive.

### Boundaries

The traffic owns the vehicles that are not the player's: their schedule, routes, driving and parked places. It reads,
and never changes:

- [the road network](../sim-world/README.md), through the queries of `RoadMap` and the network's ids;
- the rules profile: the limits, the driving side and the amber rule;
- two measures of [the fault engine](../sim-rules/README.md), `street::amber_excused` and `judge::REST_SPEED`, so that both judge alike.

In the physics world it keeps its own boxes: a fixed collider for each parked car, made with the traffic, and a
kinematic body for each driving vehicle. A body is put in on arrival, moved by the traffic every step and taken out
when its vehicle leaves. The physics never moves these boxes: the player's car meets them as solid, and the physics
reports where they touch.

It gives the state's `traffic` field, `Sim::traffic_view` for a client, the contacts for the fault engine, and
`Traffic::check` for a restore. Another implementation would keep rules 18 to 24 of
[the system model](../system-model.md#the-traffic), keep its boxes in the physics world in the same way, and give the
same view and contacts. The traffic judges no fault,
and the fault engine does not read its give-way table.

## Known gaps

- No setting chooses how many vehicles are drawn. <!-- T-2102 -->
- No step has been measured on a phone: the numbers of [what one step costs](step-cost.md) are a Mac's. <!-- T-2189 -->
- No lane changes: a driver keeps to the lanes its route follows. <!-- T-2107 -->
- No trucks. By the data file's own note, an 8.5 m box on a right turn of 6.6 m radius sweeps about 1.4 m into the lane beside. Long vehicles need wider turns than the district's junctions give, or a body that bends. <!-- T-2180 -->
- No people on foot, so nobody uses the crossings, and the fault engine does not read the give-way table, so giving way is not judged. <!-- T-2109 -->

## Where

- `driving-simulator/crates/sim-core/src/traffic.rs`: the traffic.
- `driving-simulator/crates/sim-core/src/traffic_data.rs` and `traffic_map.rs`: its data and its map, below it.
- `driving-simulator/crates/sim-core/src/traffic_tests.rs`: its tests.
- `driving-simulator/crates/sim-core/tests/traffic_replay.rs`: the traffic through a snapshot and a replay.
- `driving-simulator/data/traffic/default.toml`: the drivers' numbers.
- `driving-simulator/crates/sim-core/src/lib.rs`: the world's configuration, the state and the order of a tick.
- `driving-simulator/crates/sim-core/src/street.rs`: the amber rule both judge by.
- `driving-simulator/crates/sim-core/src/judge.rs`: the rest speed and the contact fault.
- `driving-simulator/data/rules/presets/default.toml`: the contact's tier, points and end of the drive.
- `driving-simulator/data/text/texts.csv`: the contact's words.

## Open work

<!-- track:begin open-work -->
17 open tasks for this page: 1 in review · 16 to do. The most urgent first:

- 👀 [T-2321](../../../project/tasks/T-2321.md) Keep an unchanged speed limit from triggering braking during a lane change · p2
- ☐ [T-2097](../../../project/tasks/T-2097.md) Other drivers\: the game shows them\, and what slice 4 left is built · p1
- ☐ [T-2108](../../../project/tasks/T-2108.md) People on foot\, and the faults that need another road user · p1
- ☐ [T-2109](../../../project/tasks/T-2109.md) People on foot and the faults that need another road user\: the design · p1
- ☐ [T-2102](../../../project/tasks/T-2102.md) Traffic detail can be reduced without hiding a road user or changing the drive · p2
- ☐ [T-2239](../../../project/tasks/T-2239.md) Kinds of people and animals\, each with its own behaviour\, place and hours\: the design · p2
- ☐ [T-2303](../../../project/tasks/T-2303.md) Other drivers change lanes on bends and wider roads and prepare more than one junction ahead · p2
- ☐ [T-2304](../../../project/tasks/T-2304.md) Other drivers slow to merge and let one another in · p2
- ☐ [T-2305](../../../project/tasks/T-2305.md) The cost of a traffic step is measured with lane changes · p2
- ☐ [T-2306](../../../project/tasks/T-2306.md) Keep each numerical discrepancy after a road cut as a reproducible regression · p2
- ☐ [T-2318](../../../project/tasks/T-2318.md) Apply the entry horizon to each vehicle’s rear on the first lane · p2
- ☐ [T-2319](../../../project/tasks/T-2319.md) Give way to the moving player when a road cut crosses the car · p2
- and 5 more (`project-tracker/track tree`, or the Tasks view)
<!-- track:end -->
