# What the game's world holds today (read 2026-12-08, 16:2xZ, working tree on HEAD cb0556190)

The gap column of the city plan's coverage matrix is read from here. Every line names the file and line it was read in.

## The road network (crates/road-network)

- A point is (x, z) in metres on the ground: `pub type Point = [f32; 2];` (`crates/road-network/src/lib.rs:26`). No
  height anywhere in the network.
- A lane (`lib.rs:74`): a polyline centre line, ONE `width: f32` for its whole length, a `kind: RoadKind`, an optional
  signposted limit, its street, what lies on each side (`Side { line, beyond }`), successors and predecessors, and
  `no_entry`. So a lane whose width changes along it (a taper, a lane added or dropped) cannot be said today.
- `RoadKind` (`lib.rs:34`): `Main`, `Side`, `Access`. No cycle lane, bus lane, tram track, car-park aisle, motorway.
- `Line` (`lib.rs:43`): `None`, `Broken`, `Solid`. No double line, no solid-beside-broken, no hatching, no box.
- `Beyond` (`lib.rs:57`): `Kerb`, `Lane { lane, same_direction }`, `Median`. No verge, cycle track, tram track, wall,
  barrier, parked cars.
- `Turn` (`lib.rs:94`): `Straight`, `Left`, `Right`. No U-turn, no "bear left/right", no roundabout exits.
- `Control` (`lib.rs:102`): `Signal(group)`, `Stop`, `GiveWay`, `Priority`, `Uncontrolled`. Uncontrolled exists, so
  priority to the right can be said (whether the give-way table and the fault engine treat it so: see the traffic).
- `JunctionKind` (`lib.rs:125`): `Crossing`, `Bend`. A junction's area is a polygon (`lib.rs:136`); the generator
  makes it a rectangle. No roundabout kind.
- `StopKind` (`lib.rs:143`): `Signal`, `Stop`, `GiveWay`.
- `SignKind` (`lib.rs:201`): `Stop`, `GiveWay`, `PriorityRoad`, `SpeedLimit(u16)`, `NoEntry`, `OneWay`,
  `PedestrianCrossing`: a fixed list in code (T-2111 names it among the one-country assumptions).
- `AreaKind` (`lib.rs:234`): `TrainingGround`, `Median`, `Pavement`, `Block`. No square, shared space, pedestrian zone,
  residential zone, car park, water, park.
- Also held: stop lines, pedestrian crossings (zebra area plus its lanes), signal groups, fixed-time plans and heads,
  signs, speed zones, parking bays (`area: [Point; 4]`, any orientation), routes.
- The map (`crates/road-network/src/locate.rs`): a grid of 8 m cells over the network's whole bounding rectangle
  (`locate.rs:15`, `:93-101`); `locate_lane`, `locate_connector`, `locate_on`, `locate_along`, `run_around`,
  `stop_lines_ahead`, `paths_ahead` (`locate.rs:202-295`). Every query takes a 2D point: where two drivable surfaces lie
  over one (x, z), a bridge over a road, it cannot tell them apart.
- `on_carriageway` (`locate.rs:512`): a lane, a junction path, a junction area, a bay, a median or the training ground;
  it tries every junction, bay and area in turn (the page says so under "What it costs").
- The walk ahead "can double with each such stretch" where lanes part and meet again within its horizon, and "no
  bound is proven" (`docs/driving-simulator/sim-world/README.md`, "What it costs"). A roundabout is a ring where lanes
  part and meet again; slip roads part and meet again. This must be bounded before either is added.
- The pack: magic `DNET`, `FORMAT_VERSION = 2` (`crates/road-network/src/pack.rs:9`, `:12`). Any type change raises it.
- Rule 13 of the system model: the network's answers never depend on how its lines are cut. Rule 21: plain arithmetic
  only. Both bind every new geometry.

## The generator (crates/district-gen) and the district

- Straight streets along x or z only, meeting at right angles; junction areas are rectangles; one lane width for the
  whole district (`data/worlds/district.toml:31`, `lane_width_m = 3.25`); right-hand traffic only
  (`docs/driving-simulator/sim-world/README.md`, Limits; T-2111's list).
- A street says: name, kind, from, to, lanes each way, limit, one way, centre line (`district.toml:34-90`).
  One-way streets exist (Mill lane, westbound).
- Junction controls: signals with left-turn lanes, stop, give way, none (`district.toml:92-125`).

## The simulation's ground and the vehicle

- The physics ground is one box whose top face is the plane y = 0, 2,000 m square
  (`crates/sim-core/src/world.rs:8-14`). The vehicle's suspension rays hit only that plane.
- The vehicles spec names slopes as future work in three places: a held vehicle "creeps at about the speed the pull
  gives it in a step ... no world of today has a slope. The task that adds slopes revisits both"
  (`project/specs/SPEC-sim-vehicles.md:298-301`); the fifth wheel's "no roll between the units" is exact only on flat
  ground (`:502-504`); a change of hitch load from a slope (`:651`). No task adds slopes yet.

## The game's drawing

- "the simulation's ground stays a plane at y = 0 and judges the network, not this" (`game/streets.gd:5`). Streets,
  lines, kerbs, zebras and box buildings are drawn flat from the network's polygons (`streets.gd:37-332`).

## The traffic

- Cars and vans arrive at entry lanes, follow routes, give way by one table, and leave; some bays hold parked
  vehicles; each driver follows the Intelligent Driver Model (`docs/driving-simulator/sim-traffic/README.md`, In
  short). Drivers follow their centre lines exactly, see 150 m ahead along their route, keep every rule; vehicles are
  boxes the step moves (Limits). No people on foot, cyclists, buses at stops, trams or trains.
- People on foot have a design task: T-2108 / T-2109 (SPEC-sim-road-users, "People on foot, and the faults that need
  another road user"). Nothing is filed for cyclists, trams, level crossings, roundabouts, slopes, car parks, curves or
  trees (track list under T-2085, searched 2026-12-08).

## The fault engine

- Faults on the training ground (lines, cones, parked cars, kerb, bay, kerb distance, direction, slalom, stop line,
  emergency stop), on moving off, reversing, turning and speed (looks, indicators, speeding), and on the streets (red
  light, stop sign, solid line, lane change looks and indicator, wrong way, no entry, left the carriageway, wrong lane
  for the turn, contact with another vehicle) (`docs/driving-simulator/sim-rules/faults.md:40-82`).
- The rules profile holds the driving side (right), red-with-amber, the amber rule, the speed tolerance, no turn on
  red, and the default limits by road kind (`docs/driving-simulator/sim-rules/README.md`, "The rules profile";
  `data/rules/countries/generic-right.toml`).
- Exercises: bay forwards, bay reverse, parallel, slalom, stop line, emergency stop, free, district, district route
  (`data/exercises/`).

## Tasks the city plan feeds, as they stand

- T-2111 (todo): the design of countries and cities as data, SPEC-sim-packs: what a city's pack holds.
- T-2114 (todo, blocked on D-0165 and the first country): one hand-drawn district of about 1 km² and the manoeuvre
  ground, drawn, timed; item 3: every item of the first country's exam checklist has a place or is listed as missing.
- T-2116 (todo): the whole designed city.
- T-2109 (todo): people on foot and the faults that need another road user (SPEC-sim-road-users).
- T-2112 (todo): vehicles (engine, gearbox, more vehicles, trailers); the slope work it names is not filed.
- T-2158 (todo, needs the owner's word): weather and time of day.
- D-0164 (open): the first country. D-0165 (open): the first world (own designed city, real, or the mix).
- The development plan lists "trams, cyclists and motorcycles" as not in the first release
  (`driving-simulator/development-plan.md`, "The first release").
