# Brief: Driving Simulator, slice 4: other drivers

## Where this stands

Slices 1 to 3 are built and reviewed: the simulation server, the car with its full controls, the Godot client, replays
with take-over, exercises as data, the fault engine, and a first district with lanes, traffic lights, signs and the
faults of the road. The player is still alone on it. This slice puts other drivers on the same network: vehicles that
follow the lanes, the lights, the signs, each other and the player. Pedestrians, and the faults that need another road
user (giving way, following distance), are the next slice, so that this one can get the traffic itself right first. It
stays country-neutral: what differs between countries lives in the rules profile.

**The weekly usage budget may run out in the middle of your work, and a turn is cut after four hours.** Same rule as
before: small steps, each ending with the workspace building, the tests passing and `PROGRESS.md` updated. If three
hours have passed, finish the step you are in and stop with what is left written down.

## Read first

- `development-plan.md`: "Ground rules", above all "a vehicle's existence never depends on a device setting".
- `reports/Driving simulator audience and architecture.md`: Point 1 (the same driver model on every device: relax
  quantities, not behaviour), Point 5 from "Found, on how much traffic to simulate" (the three rings this slice must
  not block), and in Part 4 the rows of experiments 3 and 6.
- `research_notes/Driving simulator overview research/ai_traffic_pedestrians_events.md` and
  `research_notes/Driving simulator audience and architecture/traffic_scope_signal_plans.md`, where a detail is needed.
- Your own `docs/architecture.md`: the five rules of the last round of slice 3. The traffic reads the network only
  through its queries, the look-ahead along the lanes that follow among them.

## The rules of the design

They come before the steps because every step keeps them. Write them into `docs/architecture.md`.

1. **The traffic is simulation state on the fixed clock.** It is complete in snapshots, simulated again in replays,
   and the same on every device. Nothing about it is decided in the client.
2. **No shared random stream.** Every random draw of the traffic is a function of the drive's traffic seed, the
   identity of the vehicle and a counter of its own. Who arrives where and when, with which route and which character,
   does not depend on what the player or any other road user does, nor on how many vehicles are simulated. A blocked
   entry delays an arrival; it never removes one and never changes the order.
3. **One step for all.** Each traffic step reads the state as it was at the start of the step and then writes. The
   result does not depend on the order in which the vehicles are stored or visited.
4. **Plain arithmetic only,** as in the lane matching: add, subtract, multiply, divide, square root, compare.
5. **Who gives way to whom is worked out once,** from the network and the rules profile, as a table over the pairs of
   conflicting junction paths. The other drivers read it now; the fault engine will read the same table in the next
   slice. No second place decides priority.
6. **Parameters are data.** The driver model's parameters and their ranges, the gaps drivers accept, the arrivals per
   entry lane, the turning shares, the vehicle sizes: in files under `data/`, versioned, and carried with the world's
   fingerprint or the preset's version as fits. None in code.
7. **Relax quantities, not behaviour.** A client setting may change how many vehicles are drawn. In this slice nothing
   that a client can set changes the simulation.

## What to build, in this order

1. **Drivers on lanes.** Vehicles as simulation state, moving along lane centre lines and junction paths. They are no
   rigid bodies: the player's car stays the only body that the physics moves, and the others are shapes that the
   physics is told about, so that a contact with the player's car is detected there. Arrivals at the lanes that enter
   the district, from the seed (rule 2), with routes drawn from turning shares; vehicles leave at the lanes that go
   out. The Intelligent Driver Model sets the speed: follow the leader, keep the lane's limit and the speed that a
   junction path's curve allows. At lights they stop for red, and for amber when they can, by the same rule of the
   profile that judges the player. Desired speeds stay at or under the limit.
2. **Junctions without lights.** The give-way table of rule 5: a stop sign, a give-way sign, a priority road, no
   signs (priority by the profile: from the right, in a right-hand profile), a turn across oncoming traffic. Drivers
   accept a gap by the values in data, stop fully at a stop sign, do not enter a junction or a pedestrian crossing
   unless there is room to leave it, and resolve a standoff by a stated rule, so that nobody waits for ever.
3. **The player among them.** To the other drivers the player's car is a road user like any other. It is a leader
   when it is ahead in their way, whatever lane it is matched to: anything standing or slow in the strip a driver is
   about to sweep counts. At a junction it has or lacks priority by the lane it is on, for every path it could take
   from there. A driver never drives into the player's car while it can still stop. Parked cars stand in some of the
   kerbside bays, by the seed.
4. **A contact is never silent.** A contact between the player's car and another vehicle or a parked car is recorded
   as a fault with its place, the speeds and a plain reason, and can be opened in the replay. Say in the preset
   whether it ends the drive. The other faults that need another road user wait for the next slice.
5. **The game shows it.** The messages carry the vehicles near the player: kind, place, heading, speed, brake lights,
   indicators; raise the protocol's version. Simple box vehicles in a few sizes and colours with brake lights and
   indicators, also on the top view. The district's free drive and its route get traffic; the exercises on the
   training ground stay as they are. A setting for how many vehicles are drawn (rule 7). A replay shows the same
   traffic, because it simulates it again.
6. **Tests that walk the class instead of naming cases.**
   - A long run without a screen, over several seeds and many simulated hours, with these checks after every step: no
     two vehicles overlap; none passes a line on red; none leaves the band of its lane or path; every vehicle that
     enters leaves within a stated time; nobody waits at a junction whose way is clear. It prints its seed when it
     fails.
   - The same run with the player's car standing or crawling at seeded places, also half across a lane and inside a
     junction: no driver touches it, and the queue behind it clears when it is taken away.
   - Rule 2: the list of arrivals (who, where, when, which route) is the same with and without the player, and with
     the player blocking a road.
   - Rule 3: storing the vehicles in another order changes no state. And rule 1 of slice 3: cutting the network's
     lanes at seeded places changes no vehicle's path or timing.
   - A snapshot taken at a seeded tick in the middle of traffic resumes to the same state fingerprint; a replay of a
     drive with traffic reaches the same fingerprint at each of its snapshots.
   - Recorded drives: a clean drive of the route in traffic that raises nothing, one with a contact, and the earlier
     drives, each saying in its scenario whether it has traffic and with which seed.
   - A Godot check without a screen that sees vehicles move, queue at a red light and go on green.
   - A measurement, not a test: the time of one traffic step without a screen for 100, 500 and 2,000 vehicles on a
     generated grid, typical and worst, written into `PROGRESS.md` with the machine it ran on. Experiment 3's pass
     line is for a phone; give the numbers and do not claim the line.
   New pictures of the district with traffic under `local/screenshots/`.
7. **If budget remains:** a change of lane by other drivers where a route needs it, with a safety check and no
   overtaking; then pedestrians at the two zebra crossings, to whom the other drivers give way.

## Done means

- The workspace's tests pass through the nix shell.
- `./run.sh` opens the game. In the district other cars drive, queue at red lights, give way at the junctions without
  lights and wait behind the player's car. A contact appears in the fault list with its place and reason and opens in
  the replay with the same traffic.
- The Godot checks without a screen all pass.
- `README.md`, `docs/architecture.md` (the seven rules, the give-way table, the driver model and its data),
  `THIRD_PARTY.md` and `PROGRESS.md` are current.

## Rules

Every rule of the earlier briefs holds: write only inside this folder and your scratch directory; never edit
`overview.md`, `development-plan.md`, `reports/` or `research_notes/`; no git command that writes; no tracker
commands; Rust only through the nix shell; the licence list; the simulation's ground rules; a fault judged the same
way on every device and in every replay; no text that claims the game helps to pass an exam; no subagents; decide
instead of asking, and write the reason down; install nothing (the traffic simulator SUMO included: the owner has not
agreed to it); no real map data and no copied artwork; run the start script exactly as `./run.sh` with its arguments.
One more:

- **Answer a review by its class.** When the reviewer finds a case, name the class it belongs to before you fix it.
  If it is the second case of a class, do not patch the case: write the rule that covers the class, make the code keep
  it, and add a seeded test that walks the class. Say so in your answers. This is what closed slice 3.

Your scratch directory for this slice is the lane directory named in the stage message. Your last message: ten lines
at most: what works, how it was verified, what is blocked.
