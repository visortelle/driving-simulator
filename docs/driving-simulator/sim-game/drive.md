---
id: 01a26a29-5a57-7886-bbb1-554fe783f105
title: "The drive on screen: the bridge, the views, the instrument cluster and the fault list"
type: topic
visibility: internal
status: current
updated: 2026-12-14T03:36Z
rev: cb055619033addefab855db66998382a687cf82f
tasks:
  - T-2096
  - T-2264
  - T-2265
  - T-2277
  - T-2276
  - T-2307
  - T-2088
  - T-2269
  - T-2279
  - T-2280
  - T-2327
  - T-2259
  - T-2205
  - T-2222
spec: []
code:
  - driving-simulator/crates/godot-bridge
  - driving-simulator/crates/sim-protocol/src/timeline.rs
  - driving-simulator/crates/sim-core/src/route.rs
  - driving-simulator/game/main.gd
  - driving-simulator/game/training_ground.gd
  - driving-simulator/game/streets.gd
  - driving-simulator/game/instruments.gd
  - driving-simulator/game/fault_list.gd
  - driving-simulator/game/traffic_view.gd
  - driving-simulator/game/vehicle_box.gd
  - driving-simulator/game/texts.gd
  - driving-simulator/game/local_home.gd
  - driving-simulator/run.sh
  - driving-simulator/data/text/texts.csv
---
# The drive on screen: the bridge, the views, the instrument cluster and the fault list

## In short

How the game shows a drive: the bridge between the game and the simulation's server, and the timeline that says what is
shown. Then how the car, the ground, the streets, the other road users, the cluster, the display and the fault list are
drawn. Each of them draws the newest state the server sent, as rule 2 of [the system model](../system-model.md#the-game)
requires, and none decides anything a drive depends on. The rules of behaviour are on
[the game's page](README.md#the-drive-on-screen).

## The detail

### The bridge

`crates/godot-bridge` is the only crate that knows Godot. Its one node class, `SimBridge`, starts the simulation's
server, sends the driver's input and gives the game the newest state through getters. It holds no game logic: the input
map, the cameras, the drawing, the display and the fault list are scripts in `game/`.
See [the bridge's contract](../modules.md#contract--godot-bridge).

`start` reads the vehicle, exercise and rules. `start_world` adds the network pack, profile and traffic. Both start
a real-time server with the engine off. Recordings keep their own setup. The game shows any version refusal at hello.
Changing exercise calls `stop`, clearing connection, welcome, timeline, events, changes, presses, network and route.

The timeline takes every input, state and refusal and releases events. `press` queues switches such as ignition
for the next physics frame. Each frame `send_input` ends with the starter hold, false in menus.
The server supplies `ignition()`, `engine_phase()` (`stopped`, `turning`, `running`) and `engine_lamps()`
(lit names in battery, oil, engine, wait order). The dashboard does not yet draw these [lamps](../sim-vehicles/drivetrain.md).

`StarterRefused` shows the reason in the player's language. `EngineStarted` clears only that message if still
current. <!-- T-2205 -->

The welcome supplies `vehicle_class()` and `vehicle_mirrors()`. Each read returns fresh dictionaries in file order
with `look` (2, 3 or 4), `center`, `normal`, `width` and `height`. The centres share the frame of `driver_eye()`.
A failed start or stop clears the welcome, leaving an empty class, an empty list and a zero eye. <!-- T-2259 -->
Both start methods return the simulation's refusal for an empty or impossible [observation group](../sim-rules/faults.md#required-looks).
It names the preset, driven class, manoeuvre and group. <!-- T-2222 -->

### Threads

The server's thread owns the simulation and never calls Godot. The node lives on Godot's main thread. The two exchange
only encoded messages, through a channel each way. On the streets both also hold the road network, which neither
changes: the simulation drives on it, and the bridge answers the drawing's questions from it.

### What is shown, and which events count

Every frame, `poll` hands every message that has arrived to the timeline, `sim_protocol::timeline`. The timeline keeps
the newest state of the current epoch for drawing, and the events of the current epoch, so none is lost when two ticks
arrive in one frame. A state of an older epoch is dropped, and the first state of a newer one replaces the events of the
epoch before.

The events wait while a change the game asked for has no answer yet: a restart, a replay, playing from a moment or a
take-over, since its answer may replace them. A refusal releases them with no new state, so the game takes events every
frame, not only when a new state came. The rule itself is [the timeline rule](../sim-core/messages.md#the-timeline-rule).

### The route's answers

The bridge builds one plan from the road network and the route named in the welcome. A replay, rewind, take-over
or restart keeps that plan. The server refuses a replay for another road network or exercise. Starting another
exercise calls `stop`, which drops the plan with the road.

`route_next` returns the instruction's text key and distance in metres together for the state shown. Off the route
it returns `route.off` and −1. Without a route or state it returns an empty key and −1. If the car cannot be
located on its step's lane, the distance counts from that lane's end. This can happen before the lane starts,
at an end shared with the next lane or past the end in a junction. The two getters `route_instruction` and
`route_distance_m` still give the parts.

The game asks once when it draws a state. It hides the label at exercise start and reuses the answer when the
language changes. A paused frame or refused change with the same state adds no query. <!-- T-2280 -->

The [route check](checks.md#the-checks-without-a-screen) ran on 2026-12-13 on an Apple M4 Pro with macOS 26.5.2,
Godot 4.7.2 and a debug bridge, capped at 120 frames a second. The district has 47 lanes, 62 junction paths and
13 route steps. The extended pack subdivides the same trip into 285 steps across a network of 1,330 lanes and
62 junction paths. It uses 600 cuts with seed `0x5EED2280` and points at most a metre apart.

The quiet and cut recordings end at tick 16,130 and the traffic recording at 17,080. All three stay on route.
Only the departure leaves it, from tick 1,772 through its last tick, 1,952. Counts include startup and loading.
A frame can repeat a state or draw the newest of several ticks.

| Build | Drive | Frames | States drawn | Plans | Queries | On route | Off route | No state | Lane end used |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Before | Quiet | 32,343 | 16,132 | 64,686 | 64,686 | 64,686 | 0 | 0 | 7,752 |
| Before | Traffic | 34,557 | 17,080 | 69,114 | 69,114 | 69,114 | 0 | 0 | 7,754 |
| Before | Departure | 3,919 | 1,954 | 7,116 | 7,838 | 7,116 | 722 | 0 | 864 |
| Before | 600 cuts | 32,493 | 16,131 | 64,532 | 64,759 | 64,532 | 0 | 227 | 11,614 |
| After | Quiet | 32,340 | 16,132 | 1 | 16,132 | 16,132 | 0 | 0 | 1,938 |
| After | Traffic | 34,547 | 17,072 | 1 | 17,072 | 17,072 | 0 | 0 | 1,936 |
| After | Departure | 3,919 | 1,954 | 1 | 1,954 | 1,773 | 181 | 0 | 216 |
| After | 600 cuts | 32,490 | 16,128 | 1 | 16,128 | 16,128 | 0 | 0 | 2,901 |

The last column counts on-route answers that used the lane's length after a failed projection. All other query
branches counted zero in these four drives. With the new getter the bridge built its one plan at startup.

The check timed the ordinary build from GDScript, including both fields, the text lookup and formatting. Each value
is the median of 21 batches of 200 calls in microseconds per displayed answer. The pair uses the two getters.
The combined call uses `route_next`. These timings exclude the rest of the frame.

| Tick | Quiet pair before | Quiet pair after | Quiet combined | Cut pair before | Cut pair after | Cut combined |
|---:|---:|---:|---:|---:|---:|---:|
| 600 | 2.695 | 1.910 | 2.150 | 19.840 | 13.995 | 8.335 |
| 2,400 | 2.470 | 1.580 | 1.925 | 11.195 | 5.220 | 3.825 |
| 4,800 | 2.400 | 1.530 | 1.890 | 7.765 | 1.860 | 2.035 |
| 7,200 | 2.220 | 1.580 | 1.930 | 13.000 | 7.135 | 4.825 |
| 9,600 | 2.225 | 1.590 | 1.905 | 12.410 | 6.410 | 4.435 |
| 12,000 | 2.105 | 1.490 | 1.845 | 9.375 | 3.375 | 2.845 |
| 14,400 | 2.330 | 1.545 | 1.865 | 9.620 | 3.640 | 2.955 |

On the quiet drive the combined call took less time than the original pair at all seven ticks. With the plan
already built, the pair was faster there. On the cut drive the combined call beat the cached pair at six ticks.
An on-route query still scans the current lane and walks ahead to the next junction or the end of the route.

Run from `driving-simulator/` with the same input folder throughout. The first lines of
`game/tests/route_display_queries.gd` give the setup and the two `./run.sh` commands. For the original trace
and timings, append `--methods=none` to the ordinary command. Keep that run's `files/route-trace.txt`.
For the earlier build with counters only, append
`--methods=route_work --part=measure` to the test command. Its work assertions fail by design.

Run the test command unchanged for the current counts. The ordinary comparison uses the earlier trace as
`$baseline` and a fresh folder as `$run`.

```sh
./run.sh --headless --log-file "$run/check.log" res://tests/route_display_queries.tscn --quit-after 400000 -- --run-dir="$run" --input="$input" --build=ordinary --baseline="$baseline"
```

### Smooth drawing

The car and the other road users are drawn between the two newest states: a tick behind the newest when it comes, then
on at the simulation's pace. The glide's clock moves on by the ticks that came, rather than starting again at the frame
that read them. A state read a frame late is then drawn as far along as if it had come on time, and nothing stands still
at 120 frames a second.

The clock starts again when it would fall in the future or at least one tick in the past, as after a pause or stall.
The game compares the tick and epoch with the last drawing because saving a replay can read a state before the next poll.

The first state of a drive, epoch or attempt places the car, traffic, driver's head and chase camera at once, even
on a short rewind. A move of more than 5 m by the car does the same. The game holds that picture until the next state.

A restart can change the epoch while the car is still in place. The attempt's start tick changes when the car actually
resets, so that frame also skips the glide. A refusal leaves the current glide alone.

### The ground and the streets

The training ground is drawn from the exercise the simulation judges: its painted lines, the bay, the kerb, the stop
line, the finish, the cones and the parked cars (`game/training_ground.gd`). Everything is a flat-colour mesh without
textures. The simulation's ground is a plane at height 0, and the drawing judges nothing.

On the streets, `game/streets.gd` draws the network the simulation drives on. The bridge reads the pack once, hands it to
the server and keeps it to answer the drawing's questions. They ask for the lanes and their lines, the areas, the stop
lines, the signal heads, the signs, the street names and the route's line.

From them the game draws the carriageways, the lane lines, the kerbs and raised pavements, the stop and give-way lines,
the zebra crossings, the bays and box buildings on the blocks. A signal head's lamps follow its group's light in the
state shown. A sign is a panel of simple shapes and words, with no copied sign artwork.

The game spaces zebra stripes along the [crossing's first edge](../sim-world/README.md#what-a-network-must-be).
Each stripe runs parallel to traffic, even on a lane narrower than the crossing is long. <!-- T-2269 -->

A line both lanes have alike is drawn once, from the lane with the lower number, so the dashes of a broken one stay
dashes. Where the two lanes have different lines, because one side may cross and the other not, each lane's own is drawn
just inside it, side by side. A broken line is dashes of 3 m with gaps of 3 m. Its rhythm holds along one lane's centre
line however finely that is given, and starts again at the lane's end.

Kerbs run only where the ground beyond the carriageway is not carriageway too. None stands between a lane and the bay
beside it, between two bays, or where a lane leaves a junction.

### The views

The control that changes the view steps through three cameras:

- behind the car, 7 m back along its level heading and 2.6 m up, looking 0.8 m above its centre of mass,
- the driver's seat, at the eye the vehicle's file gives, with the cabin's glass not drawn; the head turns toward the mirror or over the shoulder while a look is held;
- above, looking straight down without perspective, 45 m from top to bottom on the training ground.

On the streets the view from above is the map, 150 m high, which follows the car. The street names and the route lie
on render layer 3, which only that view shows. While the fault list is open, the map centres on the fault selected. The
draw distance of the graphics page is the far plane of the other two views.

The [screen check](screen-checks.md) measured the horizontal field between rays at the left and right
edges on 2026-12-13. Both interface sizes keep the full viewport.
The cameras keep their vertical angles of 70° behind and 75° at the driver's eye (D-0185, T-2263).
The top view keeps its height. Its width below is the distance between the projected edges. <!-- T-2327 -->

| Ratio | Behind | Driver | Ground width | Street width |
| --- | ---: | ---: | ---: | ---: |
| 16:9 | 102.45° | 107.51° | 80 m | 266.67 m |
| 16:10 | 96.50° | 101.67° | 72 m | 240 m |
| 4:3 | 86.07° | 91.31° | 60 m | 200 m |
| 3:2 | 92.81° | 98.03° | 67.50 m | 225 m |
| 64:27 | 117.86° | 122.40° | 106.67 m | 355.56 m |
| 21:9 | 117.06° | 121.63° | 105 m | 350 m |
| 20:9 | 114.54° | 119.22° | 100 m | 333.33 m |

The route's line comes from `sim_core::route::overlay`, where it is tested, and is drawn as a translucent blue band 1.8 m
wide. Where the route moves into the lane beside, the line leaves its lane 30 m before the end of the stretch it moves
on, or at the start of a shorter stretch. It joins the lane beside 10 m before that lane's end, or, on a stretch shorter
than 10 m, right beside where it left, so there it steps straight across.

### The instrument cluster

`game/instruments.gd`, normally at the bottom right, shows:

- a speedometer from 0 to 200 km/h, or to 120 mph, with the number in its middle, amber above the limit; a red mark on its dial is the speed limit where the car is;
- the limit as a round sign;
- the selector, P R N D, with the position engaged;
- eight lamps with captions: both indicators and the hazard lights, which flash with the simulation's flash, the handbrake, dipped beam, main beam, the wipers with their speed, and the horn.

The number turns amber when the unrounded speed exceeds a positive limit. Switching units leaves the warning unchanged.
The cluster reads the state on screen, including in replay and after a take-over. It has no rev counter and no
gear: the sedan's drivetrain has no engine speed, and the game is sent none. On the car itself the indicators flash as
the simulation says, and the brake, reversing and head lamps follow the state.

### The display

At the top left the game shows the tick and, during replay, the time and the inputs that take over.
Below are the exercise, its number where the mode has several, its status, the fault count, the inputs that open the
list and the rules. Then come the goal, a line for messages and where the driver looks, in words. On the streets the
[route's next instruction and distance](#the-routes-answers) come from one query per state shown.

With the [placeholder profile](menu.md#the-screens), the exercise line shows “Practice rules” beside the preset
and version, even with the goal and key help hidden. The training ground uses no street profile. <!-- T-2276 -->

The optional [help](controls.md#the-input-map) lists current controls, exercise numbers where available and the
top view for the street map. The [layout](menu.md#contract--gameui_layout) measures wrapped lines left of the instruments.
Long bindings can fill that column. If the help still overflows at the smallest type, the layout tightens line spacing
by one pixel. Type stays at least 11 physical pixels at [supported sizes](settings.md#supported-windows). <!-- T-2327 -->

`STOP` follows the emergency signal until the finish, including replay, take-over and restart.
It normally appears in the middle and moves to clear help or the selected fault.
If the bridge fails to load, the game shows the reason and starts no drive.

### The fault list

`game/fault_list.gd` opens at the finish and on its key, Tab by default, and the drive pauses while it is open.
Each row shows what happened, the seconds since the attempt began and the number and colour of the points.
The explanation appears below the list. Pins mark every fault's place, and the map centres on the selected one.
When a replay replaces the list with an empty one, the map follows the car again. <!-- T-2307 -->

With room beside the map, the fault panel sits on the right above the instruments.
In a smaller window the instruments move up and the panel sits below the selected pin.
The heading, explanation and hint take their measured heights before the rows.
The list scrolls to the selection, keeping the whole selected row visible on resize.
Closing restores the ordinary layout. <!-- T-2327 -->

For a contact with another vehicle, the explanation ends with both recorded speeds. Replay and take-over keep
the same values. The bridge's `fault_speeds_kmh(index)` returns the pair unchanged from the state on screen,
the player's car first and the other vehicle second. It returns an empty array for any other fault or an index
out of range. The game converts and rounds the speeds in the chosen unit when it fills the list. <!-- T-2279 -->

The hint follows the selected row. In a live drive it says “Watch what led to this” because only a replay
tells the game where the recording starts. During replay the hint gives the time available before the fault,
up to 3 s within this attempt, or says the fault is no longer recorded.

Choosing a row sends `PlayMoment` with the requested start, the fault's tick and the epoch the list was read in.
The [server](../sim-core/recording.md#reference) can shorten the replay or refuse the choice.
Once the server accepts, the watching message gives the time from the later of the requested start and the first
recorded tick to the fault. A refusal stays on the message line even if the player changes a key.

The key that takes over then drives on from the moment on screen. Restarting, playing the saved replay and taking over
close the list, which lets the drive run again; under the pause menu it stays paused. The list takes no typed search,
since its letters are the game's keys.

### The other road users

`game/traffic_view.gd` draws the road users near the car, on the streets only, each as a box of `game/vehicle_box.gd`.
A box has its kind's size and its colour, with a darker roof over its front half, two brake lamps and four indicators.
It is kept by the road user's identity from state to state and glides between the two newest states, as the car does.

A new road user, one that moved more than 5 m and every one after a change of epoch are placed at once. A box whose road
user left the list is freed. The lamps follow the state. Only the indicators' rhythm is the game's, 20 ticks lit and 20
dark counted from the state's tick, so a replay flashes alike.

All boxes share their meshes and materials, which never change: a lamp switches by taking the lit or the dark material.
The glide of every frame makes no object.

### Replays on disk

The save key, K by default, asks the server for the replay so far, and the bridge writes it to
`user://replays/last.replay`, making its folder. The play key, P, has the bridge read the file and send it. The server
checks the replay on its own thread, and a refusal comes back as a message the game shows. The path is the game's
`replay_file`, which a check that presses the save key points at a file of its own.

### Godot's own folders

`driving-simulator/run.sh` starts Godot with its home in `local/godot-home/`. Godot 4.7.2 on macOS builds its settings,
cache and user-data folders from `HOME` and ignores the `XDG_*` variables. Its start-up comes before any code of this
project, so only a home set before Godot starts keeps everything inside. `game/tests/paths.tscn` shows where the folders
are.

The checks therefore stop at once unless Godot's folders are inside `local/` (`game/local_home.gd`), so their OK line
means a run that stayed inside from the start. The game itself never checks this, since a player's data belongs where
Godot keeps it.

### The words

`game/texts.gd` reads the fault list, exercises, route, menu, driving help and replay messages from `data/text/texts.csv`.
The file's form and its test are on [the fault engine's page](../sim-rules/README.md#the-words).
The scripts still give the driver's look, instrument captions and wiper speeds in English.
