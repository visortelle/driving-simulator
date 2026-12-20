---
id: 01a2517b-0a04-77bc-8ac3-f2e79d68d085
title: How the other drivers decide
type: topic
visibility: internal
status: current
updated: 2026-12-13T06:57Z
rev: cb055619033addefab855db66998382a687cf82f
tasks:
  - T-2095
  - T-2191
  - T-2230
  - T-2249
  - T-2250
  - T-2321
  - T-2088
spec: []
code:
  - driving-simulator/crates/sim-core/src/traffic.rs
  - driving-simulator/crates/sim-core/src/traffic_map.rs
---
# How the other drivers decide

## In short

How one of the other drivers sets its acceleration, whom it gives way to at a junction without lights, how a standoff
at a junction ends, and what room it needs after a junction. The rules these keep are on
[the traffic's page](README.md); this page gives the mechanism, for whoever changes it. The source is
`driving-simulator/crates/sim-core/src/traffic.rs`.

## The detail

### The driver model

The model is the Intelligent Driver Model (Treiber, Hennecke and Helbing, 2000). Its acceleration is
a·[1 − (v/v0)⁴ − (s*/s)²], with s* = s0 + max(0, v·T + v·Δv/(2√(ab))). The max keeps s* from falling below s0 while the
leader pulls away. A driver's a, b, s0 and T are its own draws.

The desired speed v0 is the lane's limit times the driver's speed factor. On a junction path it is the lesser of the
limit of the lane it came from, times the factor, and the path's curve speed. A driver brakes for a lower desired speed
ahead, within 150 m, once the deceleration this needs passes 0.3 times its comfortable deceleration. Only a change
from one link to the next counts, so a cut between two pieces with one limit asks for no braking. The model uses no
other number, by rule 23 of [the system model](../system-model.md#the-traffic). Its one guard is numerical: a gap under
1 cm counts as 1 cm, so that the division is defined.

A driver follows one leader: the nearest road user ahead along its route, measured to that road user's rear, out to
150 m. A road user on another path from the driver's own lane counts too, while it is ahead and its rear is less than
10 m along its path. The model's braking is held to 9 m/s². A hard limit then keeps the driver 20 cm short of its
leader's rear and of a line it must stop at.

### Who gives way

`GiveWay` is built once for every pair of conflicting paths at a junction, from the paths' controls and the profile,
in `traffic_map.rs` before the first step, as rule 22 of [the system model](../system-model.md#the-traffic) asks:

- When both paths are under signals, neither has priority: the plan keeps them apart in time.
- When the controls differ, the lower gives way, in the order signal, priority, no sign, then give way and stop alike.
- Under the same control, for paths from opposite sides, the turn across the other stream gives way: left in a right-hand profile.
- Under the same control, for paths that cross, the one from the right goes first in a right-hand profile, and the one from the left in a left-hand one.
- Otherwise neither has priority.

`waits_for` reads the table for every road user, the player's car included. The player's car is taken as coming to
every path it could take from the lane it is on, its distance measured from its front, as a vehicle's is.

A road user that gives way waits while the other is due within the accepted gap. The gap is 4.1 s for the turn across
from a road with priority or no sign, and 7.1 s for the turn across otherwise. It is 6.5 s straight on, and 6.2 s for
the other turn. Without signals or priority, the later arrival waits. At equal times both wait until the
standoff rule gives one a turn. The time to the line is the distance divided by the speed, using at least 0.5 m/s.

A driver also waits while any conflicting path holds a road user, or is reserved by another's grant. No driver enters
a junction while the middle of the player's car is inside it.

### The standoff

A step decides who enters in two phases. First it finds the vehicles that the rules alone let enter now
(`Snapshot::free`). For each vehicle they hold, it also notes whether only other road users hold it
(`AtJunction::others_only`).

Only other road users hold a vehicle when three things are true. Neither its light nor its stop sign holds it. The
road after its path has [room](#the-room-after-a-junction), or an amber has committed it to go on. And
`clear_to_enter` still says no. An amber commits a driver at its first tick if the profile's rule lets the driver go
on, it reaches its line before the red, and the road after its path has room. So a committed driver counts as having
room.

Then, at each junction, the step picks one winner among the vehicles that only other road users hold. Each must
stand at rest within 3 m of its line, and its wait at the line must have begun at least 4 s before. The wait begins at
the first tick the driver stands held at its line, whatever holds it. It is kept while the driver creeps forward
still held, so the 4 s need not be one unbroken stand. The winner is the first to have stopped, then the lower
identity.

A vehicle held by its light, by a stop it has not yet made or for lack of room after its path is no candidate. The
turn could not move it. Where every vehicle waiting at a junction is held so, the junction has no winner.

The winner may go past those it waits for that the rules hold too, never past one they let go. It passes the
player's car only while that car stands at its line. Like any driver, it waits while a conflicting path holds a road
user or another's grant, and while the middle of the player's car is in the junction. Its grant reserves its path
until it is on it, even if the room after the path goes meanwhile.

Each vehicle's plan reads its decision from the first phase, and the winner is chosen from that phase's
`others_only`. Only the winner and a vehicle with a grant for its path are decided again, under the standoff rule.
There `others_only` is false wherever the rule clears the way, and nothing reads it.

### The room after a junction

A driver enters a junction path only with room after it to stand clear of the junction (`room_after`). Within its own
length and minimum gap, every road user's rear refuses, moving or not. Each road user already on the path ahead of it
makes the room longer by its length and minimum gap, the gap it keeps when it stops behind another. The player's car
on the path counts with its length along the path and the driver's own gap. In that longer part only a queue refuses:
a road user slower than the data's `queue_speed_mps`, 3 m/s. A line the driver may have to stop at refuses anywhere
within the room.

So a driver waits at its line when the car ahead on the path takes the last room before a queue, and a line of cars
through a green keeps flowing. Paths into the same lane from other lanes are not counted: they conflict with the
driver's, and it never enters while one is occupied. With nobody on the path, the room is the driver's own length and
gap. The wait this adds therefore ends once the road users on the path have left it; that alone does not prove that
every queue clears.
