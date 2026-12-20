---
id: 01a25b62-2e6b-7889-8700-512e3c39d773
title: How arrivals and routes are drawn
type: topic
visibility: internal
status: current
updated: 2026-12-09T15:22Z
rev: cb055619033addefab855db66998382a687cf82f
tasks:
  - T-2229
spec: []
code:
  - driving-simulator/crates/sim-core/src/traffic.rs
  - driving-simulator/crates/sim-core/src/traffic_map.rs
---
# How arrivals and routes are drawn

## In short

How an arrival enters the road and how its route is drawn. The rules these keep are on [the traffic's page](README.md);
this page gives the mechanism, for whoever changes it. The source is `driving-simulator/crates/sim-core/src/traffic.rs`;
each entry's lanes and each lane's entry are worked out once in `driving-simulator/crates/sim-core/src/traffic_map.rs`.

## The detail

### Entering

An arrival is scheduled at its entry and enters on the lane its route needs: its entry, or an entry beside it going the
same way. Arrivals that come due wait at the entry they enter on, in order of their time and identity.

The first waiting arrival enters when the nearest road user ahead, read along the lanes joined end to end, is farther
than its gap at its entry speed plus the entry margin of 1 m. Its box, from the lane's start back by its length, must
also clear the player's car by that margin. It enters at the lane's limit times its speed factor, or at the speed of
the road user ahead if that is lower.

### The route

A route is drawn over the lanes the vehicle may be on, at first its entry and the entries beside it going its way:

- Each of those lanes is followed along the lanes joined end to end to the junction it reaches, so where a lane is
  cut changes nothing.
- At the junction, the turns those lanes offer toward a way out are drawn by the turning shares: 0.2 left, 0.6
  straight and 0.2 right, each turn once however many paths make it.
- The lanes that the drawn turn's paths lead into are the lanes it may be on next. After six junctions it takes a path
  nearest a way out.
- Where its lanes end in different places, before different junctions or at the network's edge, a draw keeps one of
  them, with the others that end where it does.
- At the end, a draw picks the lane the route ends on, and the route is the lanes and paths that led there.

Every order the walk uses is the entries' or the network's list of each lane's successors, never an id, as rule 13 of
[the system model](../system-model.md#the-road-network) asks.
