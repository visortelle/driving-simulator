---
id: 01a25175-39a1-7eab-9eab-6e14c4267fdf
title: What the game is sent of the other drivers
type: reference
visibility: internal
status: current
updated: 2026-12-14T01:28Z
rev: cb055619033addefab855db66998382a687cf82f
tasks:
  - T-2095
  - T-2099
  - T-2098
  - T-2203
  - T-2205
spec: []
code:
  - driving-simulator/crates/sim-protocol/src/lib.rs
  - driving-simulator/crates/sim-server/src/convert.rs
  - driving-simulator/crates/godot-bridge/src/lib.rs
---
# What the game is sent of the other drivers

## What it covers

What the simulation sends the game about the other road users on every tick: the list, one vehicle's record, the
distance within which vehicles are sent, and the size of a message. The sources are
`driving-simulator/crates/sim-protocol/src/lib.rs` (`NearVehicle`, `VehicleKind`),
`driving-simulator/crates/sim-server/src/convert.rs` (`vehicles_near`) and
`driving-simulator/crates/godot-bridge/src/lib.rs` (`SimBridge::vehicles_near`). How the traffic works is on
[its page](README.md), and the messages around it on [the simulation's messages page](../sim-core/messages.md).

## Reference

### The list

Every state message (`StateUpdate::vehicles_near`, since protocol version 8) lists the road users within 460 m of the player's
car, driving and parked, nearest first and then by identity. It is `Sim::traffic_view` as the wire carries it: each
one's identity, kind, colour, centre, heading, speed, brake lights, indicator, and whether it is parked. A replay
therefore sends the same lists as the drive it recorded, and the order in which the simulation stores its vehicles
changes nothing: rules 4 and 20 of [the system model](../system-model.md#the-traffic).

### One vehicle's record

| Field | What it holds | Bytes on the district |
| --- | --- | --- |
| `id` | the road user's identity, its high and low 32 bits | 2 driving, 6 parked |
| `kind` | an index into the welcome's kinds of vehicle | 1 |
| `colour` | red, green and blue | 3 |
| `position` | the centre of its box on the ground, x and z | 8 |
| `heading` | a unit vector toward its front, x and z | 8 |
| `speed_mps` | its speed along its heading | 4 |
| `braking` | its brake lamps are lit | 1 |
| `indicator` | off, left or right | 1 |
| `parked` | a parked car rather than a driving vehicle | 1 |

A record is 29 bytes for a driving vehicle and 33 for a parked car, over 10,082 and 7,800 records weighed. It grows by
a byte or two where a number in its identity passes 127. Why it has this shape:

- The identity is in every record. The list is nearest first, so a road user's place in it changes. The game keeps
  only the newest state of an epoch, so anything sent once per vehicle could be lost with a state it never read.
- The identity goes as two halves, 2 or 6 bytes, where one 64-bit number takes 5 or 6 for a vehicle of any entry but
  the first, and 10 for a parked car.
- A kind's name and size go once, in the welcome (`Welcome::vehicle_kinds`): 12 bytes a record less. A recording of
  another world, its traffic included, is refused, so the table holds for the whole connection.
- The colour goes as its red, green and blue. An index would save 2 bytes, but the simulation's view gives none.
- The indicator gives its side only. The game flashes the lamp from the state's tick, and nothing judged depends on
  its rhythm.

### The distance

The distance is 460 m (`VIEW_RADIUS_M`). The district's longest straight sightline is the main road: 451.6 m from
where it leaves the training ground to North street's far lane. A car 1.8 m wide still measures 3.4 pixels at 250 m
in the driver's view, 75° over a window 720 pixels high, so a shorter distance would show it appear out of nothing.
At 460 m it measures 1.8 pixels; the fog dims it but does not hide it. The distance is what is drawn, not what is
simulated, by rule 7 of [the system model](../system-model.md#the-simulation), so it changes no driver.

Over ten simulated minutes of the district with one seed, 29.8 vehicles were within 460 m on average and 26.8 within
250 m. The most seen were 36 and 33 respectively.

### The size of a message

The busiest state held 36 vehicles near, 13 of them parked, and three faults. The message took 1,351 bytes,
including six for the player's ignition, engine phase and warning lamps.

| Vehicles near | A state message | At 60 a second |
| --- | --- | --- |
| 0 | 255 bytes | 15,300 bytes |
| 50, 14 of them parked | 1,761 bytes | 105,660 bytes |
| 200, 72 of them parked | 6,344 bytes | 380,640 bytes |

The test cuts or repeats that busiest list. At 50 the nearest 14 appear twice. It fails if a driving vehicle takes
outside 29 to 31 bytes or a parked car takes anything but 33 bytes.
Measured on an Apple M4 Pro (12 cores, 24 GB, macOS 26.5.2) with Rust 1.98.1 on 2026-12-14 from the repository root.

```sh
nix develop --command cargo test --locked --release --manifest-path driving-simulator/Cargo.toml -p sim-server \
  --test traffic_messages the_size_of_a_state_message_with_0_50_and_200_vehicles_near -- --nocapture
```

### The game's side

`SimBridge::vehicles_near` hands the list to the game's scripts as one packed array of 64-bit numbers, fifteen per
vehicle:

1. the identity's high and low halves;
2. the kind;
3. the colour as one number, `0xRRGGBB`;
4. x and z of its centre;
5. its heading's x and z;
6. its kind's width, height and length;
7. its speed in metres a second;
8. 1 while it brakes, else 0;
9. its indicator: -1 left, 0 none, 1 right;
10. 1 for a parked car, else 0.

The numbers are 64-bit because a 32-bit one holds an integer exactly only up to 24 bits, and each half of an
identity has 32. The array is empty without a state, a welcome or traffic.
