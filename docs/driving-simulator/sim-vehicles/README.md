---
id: 01a25170-668d-77c4-a8c0-0163b52e5520
title: The car and its controls
visibility: internal
status: current
updated: 2026-12-14T03:36Z
rev: cb055619033addefab855db66998382a687cf82f
tasks:
  - T-2092
  - T-2187
  - T-2188
  - T-2202
  - T-2203
  - T-2231
  - T-2204
  - T-2209
  - T-2088
  - T-2259
  - T-2205
  - T-2222
spec:
  - SPEC-sim-vehicles
code:
  - driving-simulator/crates/sim-core/src/vehicle
  - driving-simulator/crates/sim-core/src/drivetrain
  - driving-simulator/crates/sim-core/src/controls.rs
  - driving-simulator/crates/sim-core/src/input.rs
  - driving-simulator/crates/sim-core/src/world.rs
  - driving-simulator/data/vehicles
---
# The car and its controls

## In short

The car is the player's vehicle: one family sedan with an automatic selector, carried by Rapier's ray-cast vehicle
controller. [One file](description.md) describes it, with each value's source and grade, and another vehicle is
another file. The player starts it with the key and drives with the pedals, steering, handbrake and selector. The player also
works the indicators, the hazard lights, the light and wiper switches and the horn, and looks into the mirrors and
over the shoulders. The rule everyone must know is rule 4 of [the system model](../system-model.md#the-simulation):
the switches and the looks reach the simulation only as recorded input, so a replay works them exactly as the drive
did.

## How it behaves

### The car

1. The player drives one car, a family sedan with an automatic selector, whose parameters come from its data file. <!-- T-2087 -->
2. A new car, and a car after a reset, stands in P, which holds it still even with the accelerator pressed. <!-- T-2087 -->
3. The selector goes into P only below 0.3 m/s, into R or D only when not rolling the other way at 0.3 m/s or more, and into N at any time. <!-- T-2087 -->
4. The selector leaves P only with the brake pressed past a tenth of its travel, and a move the car does not allow is refused with an event a client can show. <!-- T-2087 -->
5. The accelerator drives the way the selector points, any pressure on the brake brakes and cuts the drive, and in R the drive cuts out at 20 km/h on the sedan. <!-- T-2087 -->
6. The handbrake brakes only the axles that have it, on the sedan the rear one. <!-- T-2203 -->
7. The sedan's largest steering angle shrinks with speed, from 35 degrees at rest to under 5 at 100 km/h, and its wheels turn at most 90 degrees a second. <!-- T-2087 -->
8. The sedan reaches 100 km/h in 8 to 12 s, stops from 100 km/h in 35 to 45 m, and stands still without creeping or shaking. <!-- T-2087 -->
9. Driven at 30 % throttle into a parked car or a cone 6 m ahead, the car stops against it with its front less than 5 cm into it. <!-- T-2087 -->

### The switches

10. The stalk, the hazard switch, the light and wiper switches and the selector act once for each press; the pedals, the steering, the handbrake, the horn and the look hold while held. <!-- T-2087 -->
11. Pressing the stalk toward the side shown switches the indicator off; toward the other side, or with none shown, it shows that side. <!-- T-2087 -->
12. The indicator switches itself off as the road wheels come back after a turn, and a lane change leaves it on. <!-- T-2087 -->
13. The lamps flash at the vehicle file's rate, 90 times a minute on the sedan, counted from the tick they are switched on, so a replay shows each flash at the same tick. <!-- T-2087 -->
14. The hazard lights flash all four lamps and show no direction. <!-- T-2087 -->
15. The light switch steps through off, dipped beam and main beam, and the wiper switch through off, slow and fast. <!-- T-2087 -->

### The gaze and the state

16. The driver looks ahead, into a mirror or over a shoulder. The simulation applies and records the requested direction even when the vehicle lacks that mirror. <!-- T-2222 -->
17. Only looks available to the driven vehicle count toward its [required groups](../sim-rules/faults.md#required-looks). <!-- T-2222 -->
18. Every state update carries the selector, the brake lamps, the handbrake, the switches, the flash and the look, so a replay shows them as they were. <!-- T-2087 -->

### The controls to come

19. The input also carries the clutch, the lever's level, gear up and down, range, split and the flag for steering from a wheel. <!-- T-2202 -->
20. It also carries a unit's own controls: the coupling, the supports and the lift axle as presses, and the tipping body's two held controls, up and down. <!-- T-2202 -->
21. A manual gearbox reads the clutch, the lever and gear up and down, and nothing reads the rest yet. The sedan reads none of them: an input that sets them drives it exactly as one that leaves them at rest. <!-- T-2204 -->
22. None of them has a key yet: a control gets its key, and its row on [the controls page](../sim-game/controls.md), when a task declares its action in `driving-simulator/data/settings/controls.csv`. <!-- T-2231 -->

### A vehicle's file

23. A vehicle is described by its file, and a vehicle with another file drives with no change to the code. <!-- T-2203 -->
24. A vehicle has two to five axles of two wheels each, and the simulation, the messages and the drawn car take all of its wheels. <!-- T-2203 -->
25. A file with a wrong value is refused, with the value's name and what was found. <!-- T-2203 -->
26. A vehicle's variants differ only in their steering and drivetrain, and it drives as the first of them. <!-- T-2203 -->
27. On six, eight or ten wheels, a vehicle pushed sideways swings back at most 2 % of the push and is below 1 % of it within a tenth of a second. <!-- T-2203 -->
28. The menu says which wheels drive: the front ones, the rear ones, all of them, or front and rear ones but not on every axle. <!-- T-2203 -->
29. A trailer's file is read and checked in the same way, and nothing tows a trailer yet. <!-- T-2203 -->

### The drivetrain

30. A vehicle's file names its drivetrain's scheme: `automatic_v0`, the sedan's, or `manual`, which has an engine with a speed, a clutch pedal and a lever. <!-- T-2204 -->
31. A manual takes a gear with the clutch pressed past its bite, or while its engine turns near that gear's speed. It goes into neutral at any time, and into R only below 0.3 m/s. <!-- T-2204 -->
32. A manual's engine stalls when the clutch is let in too fast, or when the car is braked to a stand in gear. A stalled engine in gear holds the car and never pushes it. <!-- T-2204 -->
33. A drive and a brake at one wheel work against each other while the vehicle rolls with its gear, and together while it rolls against it. <!-- T-2204 -->
34. The simulation defaults to a running start. A reset restores the configured start. <!-- T-2204 -->
35. Every game mode starts with the engine off. In P or N, switch on the ignition and hold the starter until the sedan starts. Switching off cuts drive immediately. <!-- T-2205 -->
36. A manual's starter requires the clutch pressed or neutral taken, as its file specifies. Starting a diesel while its wait lamp is lit takes longer. A stalled engine can restart. <!-- T-2205 -->
37. The simulation reports starts and refusals. It sends the ignition, engine phase and battery, oil, engine and wait lamps with each update. [Starting with the key](drivetrain.md#starting-with-the-key) gives the order. <!-- T-2205 -->

## Limits

These limits of the car model are deliberate. The tyres have no slip model, so there is no realistic oversteer or
wheelspin, and a tyre's forward push counts at half against its grip. The controller applies the tyres' sideways push
close to the height of the centre of mass, so the body leans little in a corner, and Rapier offers no setting for it.
Both wheels of an axle turn by the same angle, with no Ackermann geometry. The body's inertia is that of a uniform
box. A vehicle has ten wheels at most, since [more did not settle](description.md#pushed-sideways) when pushed
sideways.

The physics runs one solver sub-step per tick, so contacts are soft: the car can sink a few centimetres into an
obstacle it is pushed against.

Looking is an explicit input: the player says where the driver looks, as the project's research asks for a flat
screen. Nothing infers it from the camera.

The horn is held and shown, but nothing in the simulation reacts to it.

## What exists

The car is four modules of the simulation's core and one data file. Paths are under `driving-simulator/`.

- `crates/sim-core/src/vehicle/mod.rs` holds the car: its body, the controller, the forces at its wheels, the brakes, the steering, the air drag, its outline and its view.
- `crates/sim-core/src/vehicle/params.rs` holds the form of a vehicle's and a trailer's file, and its checks.
- `crates/sim-core/src/drivetrain/` holds the ignition, starter, engine, clutch, gearbox and selector, on [its own page](drivetrain.md).
- `crates/sim-core/src/controls.rs` holds the switches and the look memory, and `input.rs` one tick's input.
- `data/vehicles/sedan.toml` is the one vehicle, the family sedan.
- `crates/sim-core/tests/vehicle.rs` holds the sedan to its targets.

The sedan's file states what rule 8 of [the system model](../system-model.md#the-simulation) asks of every number:
a source and a grade beside each value, and in its header the sources, one licence and the dates. The sedan has no
engine speed and no gears. A manual gearbox, with its engine and clutch, is built and tested, and no vehicle of the game
has one yet: T-2112's work brings the rev counter, four more vehicles and trailers.

## How it works

### The car model

The controller is Rapier's ray-cast vehicle controller, a port of Bullet's ray-cast vehicle. It gives the suspension,
one ray cast per wheel, and the tyres' sideways friction and braking as impulses, stable down to a standstill. It is
part of the car's state and is saved with it. The vehicle module adds what makes it a car: the force of its
[drivetrain](drivetrain.md), the brakes, the handbrake, the rolling resistance, the air drag and the steering. It also
turns the data file's physical units into the controller's.

The sedan's body is one box with the car's length and width, from the ground clearance up to the roof. It is centred
between the axles, so both overhangs are equal, and its outline on the ground is what the fault engine judges. The
axles sit where the static axle loads put them. Each wheel's spring is set so that the car at rest stands level, with
the wheel centre one radius above the ground. Each wheel can then still compress by the file's travel, 8 cm, before
its bump stop. The car's body never sleeps, since a sleeping body would ignore the controller's impulses. How a file
gives other shapes, axles and outlines is on [its own page](description.md#the-axles).

### Drive, brakes and the selector

The drivetrain gives the drive, and the vehicle the brakes. This is the sedan's scheme, `automatic_v0`; how a manual
drives is on [the drivetrain's page](drivetrain.md#a-tick-of-the-manual).

With the engine running, the drive force is the throttle times the smaller of the largest force and the power over the speed. It pushes the way
the selector points, D forwards and R backwards, and P and N give none. Any pressure on the brake cuts the drive, and
so does reaching the reverse limit in R. The driven wheels, the front ones on the sedan, share the force.

Each axle takes its share of the service brake, on the sedan 70 % in front and the rest behind. The handbrake adds to
the axles that have it. Rolling resistance is a small brake on every wheel, which also holds the car at rest. The
controller ignores the brakes of a wheel with a drive force. So a wheel that has a drive and a brake is given
[one force made of the two](drivetrain.md#the-forces-at-the-wheels), and the brake always brakes. In P the driven wheels
may brake with up to the whole car's weight, which locks them. Air drag is an impulse against the velocity, growing with
its square.

### Steering

The steering input sets a target angle up to a limit of `max_angle / (1 + (v / v_half)²)`, where v is the forward
speed. The sedan's limit is 35 degrees at rest, half that at 40 km/h and 4.83 degrees at 100 km/h. Well above
`v_half` the limit falls with the square of the speed, so the sideways grip it asks for levels off. The sedan's file
calls it a keyboard-friendly limit. The wheels move toward the target at most 90 degrees a second. Each axle's wheels
turn by its share of the angle, on the sedan all of it in front and none behind.

### The physics step

The world runs one solver sub-step per tick. The controller applies its impulses once per step, as Bullet integrates
gravity once per step. With Rapier's default of four sub-steps, a car at rest settles with a constant false vertical
velocity. The cost is softer contacts. Pushed at 30 % throttle into a parked car or a cone 6 m ahead, the front goes
less than 5 cm into it, the bound a test holds. A touch ends only once the car is 10 cm clear, so the car resting
against the obstacle raises no further fault.

The car takes the tick's input, and the controller applies its impulses, before the physics step. The fault engine
reads the car after it.

### The sedan's numbers

The sedan's values are in [its file](../../../driving-simulator/data/vehicles/sedan.toml), in physical units, each
with its source and grade. B is a typical published value for the class, rounded, and C an estimate, or tuned to
meet the targets the tests hold. The code reads an axle's spring and dampers for each wheel, and the forces for the
whole car, as the file's header says. What a vehicle's file holds and what its checks refuse is on
[its own page](description.md).

A few values are the code's own, the same for every vehicle. The car counts as stopped below 0.3 m/s, and leaving P takes the
brake past a tenth of its travel. The air's density is 1.2 kg/m³ and the body's friction 0.5. At full bump, 5 cm of
suspension remain between a wheel's centre and its mounting point.

### The switches

A tick's input holds the pedals, the clutch and the steering as whole numbers, so a recorded input is exact. It also
holds the handbrake, horn, look, starter, lever, tipping controls, steering source, presses and reset.
The ignition acts once per press. The starter acts while held. A press is a bit that
acts on its tick, and it keeps its bit for good, since a replay names its presses by their bits. Switching by presses
rather than by levels keeps the simulation the only owner of the switch states, so the self-cancel can switch an
indicator off without the client fighting it.

At rest an input takes 14 bytes in a replay or checkpoint, 16 in a message at tick zero. The same tests at the
widest values of the added controls give 18 and 20 bytes. The ignition and starter use the same fields as before.
The [recording measurements](../sim-core/recording.md) account for both snapshots and all 400 inputs.
The core's `input::tests` and the protocol's input size test measure the two formats. <!-- T-2205 -->

The self-cancel reads the road wheels after the car has taken the tick's input. Once they turn past 5 degrees toward
the side shown, it is armed; as they come back below 2 degrees, the indicator goes off. A lane change turns them less
and leaves it on. A press of the stalk disarms it.

The lamps are lit for 20 ticks and dark for 20 at 90 flashes a minute, counted from the tick they were switched on.
Under the hazard lights they count from the hazard switch, and no side is signalled. An indicator left on under them
counts from when they go off.

### The gaze

The simulation remembers the last tick the driver checked each of the five directions away from ahead. A held check refreshes it each tick.
Looking ahead leaves those times intact. A restored state with a switch or look dated after its tick is refused.
An absent mirror can have a remembered time but earns no credit. <!-- T-2222 -->

### Who can reach it

A simulation's car values are fixed when it is created, from its configuration, and nothing changes them while it
runs. A client reaches the car only through the input it sends each tick: the pedals, the steering, the handbrake, the
horn, look, starter and presses. A manual also reads the clutch, lever and gear presses.
A reset is a control of its own, and unknown bits are ignored. The welcome carries the car's
name, class and [drawing](description.md#what-is-drawn), including the eye and fitted mirrors.
[The simulation's page](../sim-core/README.md) explains who can connect. <!-- T-2259 -->

The server refuses a checkpoint or replay if the vehicle class, mirror arrangement or other drawn dimensions
differ from the welcome, under rule 5 of [the system model](../system-model.md#the-simulation).
The other values are restored as the recording holds them. They must pass the same checks as the vehicle file. The
drivetrain's state [is checked too](drivetrain.md#what-a-restored-start-must-satisfy), and a restored car's wheels must be turned as its
steering gives them. How far each has rolled and how long its spring is are not checked: an edited file could have them
drawn wrong. <!-- T-2247 -->

### Boundaries

The car owns the vehicle's physics, its parameters, its drivetrain, the switches and the look memory. It reads the
tick's input and the physics world. The drivetrain, with the selector, is
[a module below the vehicle's](../modules.md#contract--sim-coredrivetrain) that knows no physics. The car gives:

- the view a client draws, including pose, speed, selector, wheels, brake lamps, handbrake, ignition, engine phase and warning lamps.
- the class and fitted mirrors used to select and filter checks. <!-- T-2222 -->
- the outline, the centre, the speed, the road-wheel angle, the selector, the brake and the switches, which the fault engine reads;
- the chassis, through which [the other drivers](../sim-traffic/README.md) read the player's speed and contacts.

Another car model would have to give the same, with a reset to the start, an automatic in P, and the checks a restore
runs. [Its design](../../../project/specs/SPEC-sim-vehicles.md) has the engine, the gearbox and the other vehicles as
data, so the vehicle file's form is where they enter. A change to the car model keeps the recorded drives on their path with
their faults, by rule 6 of [the system model](../system-model.md#the-simulation).

## Known gaps

- No vehicle of the game has an engine speed or gears, so the player meets no clutch, no stalling and no hill start: the first one with a manual gearbox comes with the four vehicles. <!-- T-2210 -->
- The game receives no engine speed, manual gear or separate stall event. It has no rev counter. <!-- T-2206 -->
- The clutch and gear up and down have no key yet, and no task brings them; the lever is the shifter's. <!-- T-2152 -->
- There is one vehicle; a small hatchback, a delivery van, a rigid truck, a tractor unit and their trailers come with the same work. <!-- T-2112 -->
- Limits by vehicle class come with T-2214. <!-- T-2214 -->
- The menu lists no variant and lets the player choose none. <!-- T-2215 -->
- Nothing is towed: a hitch and a trailer's file are only read and checked. <!-- T-2211 -->
- An axle that can be lifted stays down. <!-- T-2212 -->
- The steering wheel's turns in a vehicle's file are used by nothing. <!-- T-2152 -->
- Nothing judges the lights or the wipers, and they change nothing, since the simulation has no weather and no hour of the day. <!-- T-2158 -->

## Where

- `driving-simulator/crates/sim-core/src/vehicle/mod.rs` and `vehicle/params.rs`: the car and its file's form.
- `driving-simulator/crates/sim-core/src/drawn.rs`: [what the file draws](description.md#what-is-drawn).
- `driving-simulator/crates/sim-core/src/drivetrain/`: [the drivetrain](drivetrain.md).
- `driving-simulator/crates/sim-core/src/controls.rs` and `input.rs`: the switches, the gaze and one tick's input.
- `driving-simulator/crates/sim-core/src/world.rs`: the physics world.
- `driving-simulator/crates/sim-core/tests/vehicle.rs`: the sedan against its targets.
- [The tests of a vehicle's file](description.md#the-tests), with the wheels check in the game.
- [The drivetrain's tests](drivetrain.md#the-tests) and the recorded drives of a manual and the sedan.
- `driving-simulator/crates/sim-core/tests/exercise.rs`: the car against a parked car and a cone.
- `driving-simulator/crates/sim-core/tests/input.rs`: the remaining unused controls change no byte of the sedan's state.
- `driving-simulator/data/vehicles/sedan.toml`: the sedan.

## Open work

<!-- track:begin open-work -->
19 open tasks for this page: 3 in progress · 16 to do. The most urgent first:

- ◐ [T-2206](../../../project/tasks/T-2206.md) AC5\: The instrument cluster shows the drivetrain\: the rev counter with its red line\, the… · p1
- ◐ [T-2241](../../../project/tasks/T-2241.md) How a wheel meets a kerb\: its edge\, its face and narrow strips\: the design · p2
- ◐ [T-2260](../../../project/tasks/T-2260.md) The game receives the checked interior and seat limits with the vehicle · p2
- ☐ [T-2112](../../../project/tasks/T-2112.md) Vehicles\: an engine and gearbox\, four more vehicles\, and trailers · p1
- ☐ [T-2152](../../../project/tasks/T-2152.md) Steering wheels\, pedals and gear shifters\: any controller\, set up from the menu · p1
- ☐ [T-2201](../../../project/tasks/T-2201.md) Vehicles\, variants\, gearboxes and trailers as data · p1
- ☐ [T-2207](../../../project/tasks/T-2207.md) AC6\: Sequential and automated gearboxes\: the two schemes as the table says\. Evidence\:… · p1
- ☐ [T-2208](../../../project/tasks/T-2208.md) AC7\: Range change and splitter\: the two switches as the table says\, chosen ahead and taken at… · p1
- ☐ [T-2210](../../../project/tasks/T-2210.md) AC9\: The four vehicles\: the files of the hatchback\, the van\, the rigid truck and the tractor… · p1
- ☐ [T-2211](../../../project/tasks/T-2211.md) AC10\: A trailer on a hitch\: the configuration takes a trailer\; the joint\, the hitch\'s force… · p1
- ☐ [T-2212](../../../project/tasks/T-2212.md) AC11\: Coupling\, supports\, a lifted axle\, a tipping body\: the four kinds of a unit\'s own… · p1
- ☐ [T-2213](../../../project/tasks/T-2213.md) AC12\: The trailers\: the files of a light trailer\, a caravan\, a drawbar trailer with its axles… · p1
- and 7 more (`project-tracker/track tree`, or the Tasks view)
<!-- track:end -->
