---
id: 01a25172-428e-7dbb-9d31-07ba35093819
title: Exercises and the fault engine
visibility: internal
status: current
updated: 2026-12-14T03:36Z
rev: cb055619033addefab855db66998382a687cf82f
tasks:
  - T-2093
  - T-2101
  - T-2184
  - T-2188
  - T-2183
  - T-2204
  - T-2322
  - T-2205
  - T-2222
spec: []
code:
  - driving-simulator/crates/sim-core/src/judge.rs
  - driving-simulator/crates/sim-core/src/street.rs
  - driving-simulator/crates/sim-core/src/exercise.rs
  - driving-simulator/crates/sim-core/src/rules.rs
  - driving-simulator/crates/sim-core/src/profile.rs
  - driving-simulator/data/exercises
  - driving-simulator/data/rules
  - driving-simulator/data/text
  - driving-simulator/data/scenarios
---
# Exercises and the fault engine

## In short

The fault engine judges every drive. After each tick it reads the car's state against the exercise and the rules, and
records each fault with its tick, kind, place, tier and points. An exercise is a data file of painted lines, cones,
parked cars and a goal. On a road network the engine also judges the road's rules. The rules preset scores each kind
of fault, and the rules profile holds what differs between countries. Both are data. The rule everyone must know is
rule 6 of [the system model](../system-model.md#the-simulation): a fault comes from the simulation's state alone, so a
drive is judged the same on every device and in every replay.

## How it behaves

### Exercises

1. An exercise is one data file: its painted lines, cones, parked cars, markings, start, speed limit and goal, and the looks and indicators it asks for. <!-- T-2087 -->
2. A file with a value the engine could not judge, such as a rectangle turned inside out, is refused before a drive starts. <!-- T-2087 -->
3. Cones and parked cars are solid and the car stops against them, while painted lines and the kerb are flat and the car drives over them. <!-- T-2087 -->
4. Markings are drawn for orientation and never judged. <!-- T-2087 -->
5. A client draws the exercise from the geometry the engine judges, which the server sends in its welcome. <!-- T-2087 -->
6. An attempt ends only at its goal, or at a fault that the rules preset says ends the drive, and after that nothing more is judged until a reset. <!-- T-2087 -->

### Faults

7. Every fault is recorded with its tick, its kind, its place on the ground, and the tier and points the rules preset gives its kind. <!-- T-2087 -->
8. One event is one fault: a touch counts once until the car is clear again, a stretch over the limit once, a crossing of a solid line once. <!-- T-2087 -->
9. Two faults raised in one tick are listed in a fixed order. <!-- T-2087 -->
10. Moving off and reversing use the looks and indicator at first roll. Faults appear after more than 0.3 m. <!-- T-2222 -->
11. A turn uses the required looks and indicator at its start. Turning the wheels while standing is no turn. <!-- T-2222 -->
12. The hazard lights show no direction, so time under them does not count as indicating. <!-- T-2087 -->

### On the streets

13. On a road network the engine also judges lights, stop signs, solid lines, the lanes' direction, the carriageway and the lane for a turn. <!-- T-2087 -->
14. Reaching a stop line is not passing it, so a car may stop with its front on the line. <!-- T-2087 -->
15. An amber is judged by where the car was and how fast it went when the light turned amber. <!-- T-2087 -->
16. A stop at a stop sign counts with the car's front at most 3 m before the line. <!-- T-2087 -->
17. Inside a junction the speed limit is that of the lane the car came from. <!-- T-2087 -->
18. Moving off again from a stop in a lane or a junction needs no looks, but the attempt's first move-off does. <!-- T-2087 -->
19. A turn through a junction is judged as things were when the car's middle left its lane, and its faults carry that tick and place. <!-- T-2087 -->
20. Following the road round a bend is no turn and needs no indicator. <!-- T-2087 -->
21. A lane change into the lane beside going the same way needs the indicator and the mirror on that side. <!-- T-2183 -->

### The preset, the profile and the words

22. Every snapshot and replay carries the rules preset and the rules profile it was judged with, so a recording is never judged again under other values. <!-- T-2087 -->
23. Every kind of fault has a short name and one plain sentence that says why it is a fault. <!-- T-2087 -->

## Limits

The engine judges the body's outline, a box the size of the car, against lines, kerbs and the carriageway. That is
stricter than an examiner, who watches the wheels.

A car is at rest below 5 mm/s. This is a measurement in the code, not a rule, and no preset can change it: a braked car
moves under 1 mm/s in the solver, and any creep a driver can hold is faster.

Nothing about a country is written in code. The preset and the profile hold every number a country could set, so a country's rules come as
data, as rule 1 of [the system model](../system-model.md#the-game) asks.

## What exists

The engine is five modules of the simulation's core, with their data. Paths are under `driving-simulator/`.

- `crates/sim-core/src/judge.rs` holds the fault engine and the goals.
- `crates/sim-core/src/street.rs` holds the checks on a road network.
- `crates/sim-core/src/exercise.rs` holds exercises as data, their checks, and the geometry the engine asks about.
- `crates/sim-core/src/rules.rs` holds the 27 kinds of fault and the rules preset; `profile.rs` the rules profile.
- `data/exercises/` holds nine exercises, among them free driving on the training ground, the district's free drive and its route.
- `data/rules/presets/default.toml` is the preset, version 7. `data/rules/countries/generic-right.toml` is the profile, version 1.
- `data/text/texts.csv` holds the words the player reads.
- `data/scenarios/` holds 42 recorded drives, 24 with faults and 18 clean, and eight start files: the district's free drive from other places.

The preset's, the profile's and the exercises' files state the source, licence, date and grade of their values, as
rule 8 of [the system model](../system-model.md#the-simulation) asks. Every kind, with what it reads and its recorded drives, is in [the faults' reference](faults.md).

## How it works

### What the engine reads

The engine runs last in every tick, after the physics step, the contacts and the matching of the car to the road. It
reads the car through one record of the state reached. The record holds the tick, the body's outline on the ground,
its centre and its speed along its axis. It also holds the road-wheel angle, the selector, the brake pedal, the
switches with the look memory, and the contacts begun in the tick. It reads no clock and no drawing setting. Every
duration is a whole number of ticks, rounded from the preset's seconds.

Its memory of the attempt is part of the state, so a snapshot or a replay resumes it. It holds the faults so far, the
motion, the turn in progress, the stretch over the limit, one touch flag per thing that can be touched, the goal's
progress and the street checks' memory. A restored attempt is checked first: memory that does not fit the exercise or
the network, or a time after the current tick, is refused.

### Exercises

Each exercise is a file under `data/exercises/`, read and checked by `exercise.rs`. Its key names its texts. It gives
the start, the ground's speed limit, the painted lines, cones, parked cars and markings, and the goal. It also says
which looks and indicators it asks for: `observe_turns`, `signal_turns` and `move_off_signal`. Places are in metres on
the ground, x to the east and z to the south, and heading 0 faces north.

The exercise is part of the simulation's configuration, so a snapshot or a replay holds it, and the server's welcome
carries its geometry. Cones and parked cars are fixed bodies, put into the physics in the file's order, which keeps the
state small and the outcome clear. The kerb is painted.

- `bay_forwards` and `bay_reverse`: a bay 2.85 m between its lines and 5.35 m deep, in a row of seven, finished nose in or nose out, within 20 degrees. The first asks for the mirror and the indicator on every turn, the second for the mirror.
- `parallel`: reversing into a space 7.5 m long between two parked cars, about 1.6 car lengths, finished within 0.4 m of the kerb and within 10 degrees of it.
- `slalom`: five cones 12 m apart, passed on alternate sides, then a finish line.
- `emergency_stop`: the signal 1 to 3 s after the car reaches 40 km/h, a brake within 1 s, and standing still within 20 m.
- `stop_line`: pulling out with the left indicator, then stopping in the 2 m before the line.
- `free`, `district` and `district_route`: free driving on the training ground and on the district, and the district's route "tour".

### Moving, stopping and turning

A car is at rest below the rest speed of 5 mm/s. It has stopped once at rest for the preset's standing time of 0.5 s,
or at the instant its speed changes sign, so the few centimetres a braked car settles back count as nothing.

At first roll the simulation notes the tick, place, direction, looks and indicator.
It confirms the movement only after more than 0.3 m. Later checks come too late.
The original checks count even if they expire during a slow start. <!-- T-2222 -->

Each [group for the driven class](faults.md#required-looks) needs one available look in the last 3 s.
The simulation checks every group of all six manoeuvres at setup and again on restore. <!-- T-2222 -->

The indicator counts once shown for the minimum of 1 s, and one left on under the hazard lights counts from
when they go off. For moving off it is asked only on the attempt's first move-off, where the exercise names a side.

A turn begins when the car rolls forwards with the road wheels past the turn angle of 10 degrees. It goes on while they
stay turned toward its side by half that, moving or not, so a car that stops in a turn and drives on is in the same
turn. A turn begun in a movement not yet confirmed waits. Its faults are raised once the movement is confirmed, dated
where the turn began, and dropped with the movement if it is not. On the training ground a turn is judged only where
the exercise asks for the looks or the indicator.

### Touches, speed and order

A touch begins when the outline comes within the touch margin of 2 cm of a line, a cone, a parked car or the kerb. It
ends only beyond the release margin of 10 cm, so a car resting against a cone is one touch.

Speeding is the speed over the limit for longer than the preset's 2 s, one fault per stretch, raised as the time runs
out. On a road network the limit is the lane's plus the profile's tolerance, and off it the exercise's. The state
sent to a client carries the lane's limit as signposted, without the tolerance, or off the network the exercise's.

A fault is placed at the car's centre at its tick, except where it is dated earlier, and a contact where the traffic
says the two touched. The faults of one tick come in a fixed order. Those dated earlier come first: the movement's,
the turns held in it, then the street's. The tick's own follow: the training ground's turn, speed, lines, cones,
parked cars, the kerb, the street's, then the goal's. Contacts with other vehicles come last.

### The goals

- Park: the selector put into P after the car has moved finishes it. The whole outline must then lie inside the bay; along a kerb, its nearest corner within the exercise's distance; with a facing, the car turned no further than the tolerance.
- Slalom: a cone is passed when the car's centre reaches its line across the lane, on the side the exercise names for it. Crossing the finish line finishes it.
- Emergency stop: at the target speed a delay is drawn from the simulation's random source, between the exercise's two delays, and the stop signal comes after it. Dropping below the target first calls it off. After the signal, the reaction is late when no brake at the preset's pedal position of 0.1 came within the limit. The stopping distance is the path travelled since the signal, summed tick by tick, and standing still finishes it.
- Stop line: touching the line is the fault, once. Standing still in the zone finishes it, or standing anywhere once the line was run.
- Route: standing still near the route's end finishes it, and leaving the route is no fault. Progress along it is on [the road network's page](../sim-world/README.md).
- Free driving has no finish.

### On the streets

On a road network the street checks run in the same attempt, after the touches and before the goal. Their only time is
the tick, and every place comes from the network's queries, so rules 13 and 14 of
[the system model](../system-model.md#the-road-network) hold. [The road network's page](../sim-world/README.md) says how a line ahead is found
and which lane owns a place.

A line is passed when the car's front goes from before it, or from on it, to strictly beyond it. Passing a signal's
line on red or on red and amber is a red light. On amber it is one where the profile says to stop if able and the car
could still have stopped.

Whether the car could stop is decided at the first tick the engine sees the group show amber. A line of the group ahead
of where the front was as that tick began, and closer than the car then needed to stop, is one it could not stop at.
The need is the speed times the profile's reaction time, plus the speed squared over twice its braking. The decision is
kept per group, for the line across the approach on any lane of it, while the amber lasts.

Where the profile allows turning on red, a line passed on red after a stop at it waits for the car to come out of the
junction. A turn to the kerb side is no fault. Going another way, coming back into the lane, the front coming back
behind the line, or another line passed first is a red light, dated at the line.

A stop counts when the car has stopped with its front at most the stop zone of 3 m before a stop or signal line. It
counts for the whole line across the approach. Passing a stop sign's line without such a stop is a fault. A
give-way line has no verdict.

A corner of the outline past a side of its lane that is a line to another lane or a median begins a crossing, a touch
with the preset's margins. Each corner is measured along the lanes joined end to end within 12 m of the car. The
crossing is judged by the line on the side it began from, along the lanes it began in, which go on with the car
however long it stays astride. So a line that may be crossed from one side only is judged the right way round. A solid
line there is one fault, and each line crossed is a crossing of its own.

A crossing into the lane beside going the same way is also a lane change, judged for the indicator and the required looks
as [the faults' reference](faults.md#lane-changes) says.

A corner of the outline, moved out from the car's middle by the margin, that is off the carriageway is a fault, once
until the car is back on. What counts as carriageway is on [the road network's page](../sim-world/README.md).

When the car's middle leaves its lane into a junction, the engine keeps the lane, the tick, the place, and for each side
whether the indicator and the required looks were in place. When the middle comes out into another lane, it judges the
passage, dating a turn's faults where the middle left its lane:

- coming in against the lane's direction past its no-entry sign is a fault for that stretch, whether the car drives or backs in;
- backing through otherwise is no turn to judge;
- the turn is the path's from the lane left to the lane come out in, or to one beside it. With no path the angle decides: straight within 45 degrees, left or right up to 135;
- a lane with no path for that turn is the wrong lane. A left or right turn can earn separate faults for missing the indicator and the required looks.

Driving forwards with the car's middle moving against its lane's direction for more than 10 m in one stretch is one
fault. The stretch ends when the car moves along the lane again. A stretch begun past a no-entry sign raised
`no_entry` and raises no wrong-way fault.

### The rules preset

`data/rules/presets/default.toml` holds a name and a version, a tier and points for every kind, the tolerances and the
groups of looks by class. It rejects missing kinds, partial tables, empty groups, unknown keys and invalid values. The two tiers, yellow and red, stand for the owner's yellow points and red points. Every kind scores
one point; ten kinds are red, and only a contact with another vehicle ends the drive. The version goes up whenever a
value changes, and a drive names its preset with it, as `default v7`.

### The rules profile

`data/rules/countries/generic-right.toml` holds what differs between countries:

- the driving side, right;
- red and amber shown together before green;
- the amber rule, stop if able, judged with a braking of 3 m/s² and a reaction time of 1 s;
- a tolerance of 3 km/h over a lane's limit;
- no turning on red;
- the limits of lanes without a sign: 50 km/h on a main road, 30 on a side or access road.

The profile is part of the world's configuration, so it travels in every snapshot and replay, and the server's welcome
names it. Its checks refuse a value out of range.

### The words

`data/text/texts.csv` holds the words the player reads: one row per stable key and one column per language, in the
comma-separated form that translators and Godot's own translation import use. Each kind
has `fault.<kind>.what`, a short name, and `fault.<kind>.why`, one plain sentence; each exercise has its name and goal.
A test checks that every kind, exercise and route instruction has its texts, each key once, and that no text breaks
rule 11 of [the system model](../system-model.md#the-simulation).

### Recorded drives

The [faults page](faults.md#what-the-recorded-drives-cover) lists the clean drives and those that raise each fault.
`a_marking_is_clean_but_the_same_stripe_as_a_line_scores` checks rule 4 at tick 387 of `stop_line-clean`.

### Who can reach it

The exercise, the rules preset and the world are fixed when a simulation is created, and nothing changes them while a
drive runs. A client of the server sees the faults in every state update. It can bring in a recording only with the
same exercise, preset and world, by rule 5 of [the system model](../system-model.md#the-simulation). No client setting
exists that could change a verdict, as rule 7 there asks.

### Boundaries

The fault engine owns the judgement of a drive. It reads, and never changes:

- the car's state after the tick, through one record (`judge::Moment`);
- the road network, through the map's queries, with the car's matched place and the lights;
- the contacts [the traffic](../sim-traffic/README.md) reports;
- the exercise, preset, profile and available looks from the configuration. Both judges use the same filtered groups. <!-- T-2222 -->

It gives the faults, the attempt's start, finish and stop signal, the limit where the car is, and the route's progress.
It shares two measures with the traffic, `street::amber_excused` and `judge::REST_SPEED`, so that both judge alike.
Another implementation would keep rules 6, 13 and 14 of the system model and give every recorded drive the same faults
at the same ticks and places.

## Known gaps

- The preset's and the profile's values are placeholders chosen for no country, so the tiers add up to no verdict, and moving off accepts either shoulder whichever side the car pulls out to. <!-- T-2115 -->
- Cones do not move when hit, and the kerb is flat, so the car drives over it. <!-- T-2185 -->

## Where

- `driving-simulator/crates/sim-core/src/judge.rs` and `judge_tests.rs`: the fault engine and its tests.
- `driving-simulator/crates/sim-core/src/street.rs` and `street_tests.rs`: the checks on a road network and their tests.
- `driving-simulator/crates/sim-core/src/exercise.rs`, `rules.rs` and `profile.rs`: exercises, the kinds of fault with the rules preset, and the rules profile.
- `driving-simulator/crates/sim-core/tests/exercise.rs` and `texts.rs`: every exercise file, the solid obstacles, and the words.
- `driving-simulator/crates/sim-server/tests/scenarios.rs`: the recorded drives.
- `driving-simulator/data/exercises/`, `data/rules/presets/default.toml` and `data/rules/countries/generic-right.toml`: the exercises, the preset and the profile.
- `driving-simulator/data/text/texts.csv` and `data/scenarios/`: the words, and the recorded drives with their start files.

## Open work

<!-- track:begin open-work -->
4 open tasks for this page: 4 to do. The most urgent first:

- ☐ [T-2115](../../../project/tasks/T-2115.md) The first country\'s driving test\: its rules\, signs and faults\, and a mock exam · p1
- ☐ [T-2243](../../../project/tasks/T-2243.md) Touching the kerb is judged on every kerb\, and mounting the pavement is a fault · p2
- ☐ [T-2323](../../../project/tasks/T-2323.md) A hill\-start exercise measures rollback and faults it when it is too much · p2
- ☐ [T-2185](../../../project/tasks/T-2185.md) A struck cone moves and keeps its position and orientation in replay · p3
<!-- track:end -->
