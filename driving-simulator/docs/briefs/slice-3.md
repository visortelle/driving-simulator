# Brief: Driving Simulator, slice 3: the first streets

## Where this stands

Slices 1 and 2 are built and reviewed: the simulation server, the car with its full controls, the Godot client, replays
with take-over, exercises as data on the training ground, and a fault engine that records and explains each fault.
This slice gives the game its first streets: a small district with lanes the simulation understands, traffic lights,
signs, and the first faults of the road. It is still country-neutral: what differs between countries lives in a rules
profile in data, never in code. There is no other traffic yet; that is the next slice, so faults that need another
road user (giving way, following distance) are not part of this one.

**The weekly usage budget may run out in the middle of your work.** Same rule as before: small steps, each ending
with the workspace building, the tests passing and `PROGRESS.md` updated.

## Read first

- `development-plan.md` (draft 2): "In short", "The first release", "Ground rules".
- `reports/Driving simulator overview research.md`: Part 6, the paragraph "One lane network, many readers", and
  Part 2, points 3 (traffic lights) and 9 (rules and violations).
- `reports/Driving simulator audience and architecture.md`: point 5 (signal plans) and point 7 (one designed city).

## What to build, in this order

1. **The road network the simulation reads**, as a module or crate without Godot. It holds: lanes (a centre line in
   metres, width, kind, speed limit, direction, successors and predecessors, left and right neighbours with the kind of
   line between them: none, broken, solid); the paths through each junction from an incoming lane to an outgoing one,
   each with how it is controlled (a signal group, stop, give way, priority) and a table of which paths conflict; stop
   lines and give-way lines; pedestrian crossings; signal heads and their groups; signs from a small neutral
   vocabulary (stop, give way, priority road, speed limit, no entry, one way, pedestrian crossing); speed zones. It
   answers "which lane is this car on, how far along it, how far from its centre" quickly and deterministically. It is
   versioned, serialises to a pack file with a content fingerprint, and that fingerprint travels in snapshots,
   checkpoints and replays the way the build number and the rules preset already do.
2. **A generator for small test districts**, an offline tool of its own (never part of the game): from a short
   description of a rectilinear district (streets with their lanes per direction, speed limits, one-way streets,
   and for each junction how it is controlled) it writes the road network: lane centre lines, the turning paths
   through junctions as arcs, stop lines, the conflict table, signal groups with a fixed-time plan, crossings. Keep it
   to straight streets and right-angle junctions. It is the generator for tests and prototypes; the real city
   pipeline comes later and will write the same network format, so nothing in the game may depend on how a network
   was produced. Describe one district with it, under `data/worlds/`: a main road of two lanes each way at 50 km/h
   with one junction under traffic lights with a left-turn lane; side streets at 30 km/h; one junction with a stop
   sign, one with give-way signs, one with no signs at all; a one-way street; two pedestrian crossings; kerbside
   parking bays; and a link to the training ground. About 300 by 400 metres.
3. **The simulation uses it.** The world is part of the configuration. The player's car is matched to its lane every
   tick. Traffic lights run their plans on the simulation's clock, as state. A rules profile under
   `data/rules/countries/`, for now one generic right-hand profile, holds what differs by country: the driving side,
   whether red and amber show together before green, what amber demands, the speed tolerance, default speed limits by
   kind of road, whether turning on red is allowed.
4. **The faults of the road**, added to the existing fault engine and its preset file, each judged from the
   simulation's state alone: passing a stop line on red (amber by the profile's rule); not stopping at a stop sign;
   over the lane's speed limit beyond the tolerance for longer than the preset allows; crossing a solid line; driving
   against a lane's direction or into a no-entry street; leaving the carriageway; turning from a lane that has no path
   for that turn; turning at a junction without the indicator, or with no mirror look before it, building on the
   checks that already exist.
5. **The game shows it.** Roads, lane lines by their kind, kerbs and pavements, stop lines, zebra crossings, signal
   heads that show their state, signs as simple panels on posts with pictograms drawn in the game (no copied artwork),
   and plain box buildings along the streets in the game's clean style, for orientation. A choice at the start between
   the exercises and a drive through the district. In the district: free driving, and one fixed route with spoken-style
   instructions on screen ("at the traffic lights, turn left"), ending in the fault list that already exists. The top
   view serves as the map.
6. **Tests.** The generator and the lane matching on small networks built in the tests; the signal plans; recorded
   drives through the district that must raise exactly their listed faults (one per kind above) and a clean drive of
   the route that raises none; a Godot check without a screen that loads the district and drives a scripted piece of
   the route. New pictures of the district under `local/screenshots/`.
7. **If budget remains:** a roundabout in the generator and the district; the manual gearbox with a clutch, and the
   hill-start ramp, that slice 2 left open.

## Done means

- The workspace's tests pass through the nix shell.
- `./run.sh` opens the game; the district can be driven; the lights change; each fault of step 4 appears in the list
  with its place and reason, and can be opened in the replay.
- The Godot checks without a screen all pass.
- `README.md`, `docs/architecture.md` (the network format, the profile, what the generator does and does not do),
  `THIRD_PARTY.md` and `PROGRESS.md` are current.

## Rules

Every rule of the earlier briefs holds: write only inside this folder and your scratch directory; never edit
`overview.md`, `development-plan.md`, `reports/` or `research_notes/`; no git command that writes; no tracker
commands; Rust only through the nix shell; the licence list; the simulation's ground rules; a fault judged the same
way on every device and in every replay; no text that claims the game helps to pass an exam; no subagents; decide
instead of asking, and write the reason down. Three more:

- **Install nothing.** No new tool, package manager or download beyond the crates the workspace needs. In particular
  do not install the traffic simulator SUMO or its converter: the owner has not agreed to it yet.
- **No real map data and no copied sign artwork.** The district is invented, and its file starts empty.
- You may run the start script yourself, exactly as `./run.sh` with its arguments, from the project folder and with
  no variable in front.

Your scratch directory for this slice is the lane directory named in the stage message. Your last message: ten lines
at most: what works, how it was verified, what is blocked.
