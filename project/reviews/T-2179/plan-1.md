# Plan: T-2179, the game paints a broken line with one rhythm however its lanes are cut (plan 1)

- **Task:** T-2179 (`project/tasks/T-2179.md`), size s, p3, parent T-2085 (Driving Simulator). Its area has no mark.
- **Level:** key. D-0160 (`project/decisions/D-0160.md:130-131`) says an area without a mark counts as key. The table at lines 123-128 sets who does what at key. Fable 5.2 at max writes the plan and Codex at max reviews it. Opus 5.5 at max builds. Codex at max reviews each round of the change.
- **Planned by:** Claude Opus 5.5 at effort max, in Fable 5.2's place. Fable is at its usage limit until 2026-12-14 08:00Z.
- **The owner's word:** on 2026-12-12, in this session's chat, the owner was asked "May Claude Opus 5.5 at max effort write the plans for the simulator's key tasks while Fable is at its limit, with Codex at max reviewing them?" The answer was: "For this and nested sessions yes, opus 5.5 max may do it".
- **How this plan was made:** reading only. Nothing was changed, and no cargo, Godot, build or test was run. Every line cited is as read on 2026-12-12. The builder re-reads each cited line before editing. The sha256 of every file read is at the end.

## In short

- **Scope.** The fix is GDScript only: `game/streets.gd` and its check `game/tests/street_drawing.gd`. It needs no Rust, no new bridge question and no data change.
- **One rhythm.** A broken line's rhythm becomes the distance walked from where that line begins, carried from lane to lane. A join is found by geometry: a lane whose start lies within 5 cm of another lane's end, both with a broken line on that side. 5 cm is the network's own limit for joined ends (`JOIN_M`).
- **Painted once.** A line two lanes share is painted by one lane, chosen by geometry and never by a number. For lanes going the same way, the lane on the line's right paints it. For lanes going opposite ways, the lane heading east or north paints it, decided segment by segment.
- **The district.** Every line is painted as today except two lane lines on the main road beside the signals. Both restart today 40 m from the junction box; they will run on.
- **The check** gains six parts:
  - the street as one-metre lanes;
  - the street cut at seeded places, with its seed printed;
  - the street numbered the other way;
  - a ring of lanes;
  - four windows sampled on the real district;
  - a timing.

  Every new part that covers the fix fails on today's code and passes after. The district's two uncut windows pass on both, which shows those lines are unchanged.
- **Pages.** The road network page's Known gap goes. Rule 13's "Not kept yet" line goes, and the check joins its "Kept by". The game's page gets its sentences on the lines. T-2096 is writing that page now (see 6 and 8).

## 0. Still worth doing

Yes, and nothing else has delivered it.
- `streets.gd:181` still starts every lane at `var walked := 0.0`.
- `streets.gd:80-81` still reads `if line == theirs:` / `if line != "none" and lane < other:`.
- The check covers one lane, one lane given finely and the one-sided line (`street_drawing.gd:95-150`), never cut lanes.
- The ledger's reproduction (`ledger.md:136-150`) holds by reading: a one-metre piece is shorter than a 3 m dash, so it is painted whole.
- Rule 13 (`system-model.md:184-192`) still names T-2179.

The task moves no module boundary: the drawing keeps reading the bridge's existing questions.

## 1. One rhythm whatever the cut

### What exists

- `_line_along` (`streets.gd:177-203`) walks one lane's points. It starts `walked` at 0 (line 181) and paints where `fmod(walked + from, DASH + GAP) < DASH` (lines 193-198). DASH and GAP are both 3 m (lines 22-23). The rhythm therefore runs on along one lane's points (round 4, F6) and restarts at each lane's start.
- The network holds the joins: `Lane::next` and `previous` (road-network `lib.rs:85-87`), where `Link::Lane` is a plain continuation. `check_owners` refuses a lane that does not end within `JOIN_M` of its successor's start (`lib.rs:555-584`). `JOIN_M` is 0.05 m (`lib.rs:711`).
- The bridge answers `lane_count`, `lane_centre`, `lane_width`, `lane_beyond`, `lane_neighbour`, `lane_line` and `polygons` (godot-bridge `lib.rs:672-730`, `streets.rs:46-66`). It answers nothing about successors.
- The generator cuts a segment only where a left-turn lane begins, and cuts both directions at every such place (district-gen `lanes.rs:198-225`). It joins stretch to stretch one to one (`lanes.rs:328-333`).
- `cut_across` makes pieces with one piece before and one after (`transform.rs:91-118`).
- So no maker gives a lane two plain successors or two plain predecessors, and none makes a ring of plain joins.
- The tests' `joined_lanes()` joins lanes at a right-angled bend and at a 45° bend (district-gen `tests.rs:707-757`). The road network's `ring()` passes through a junction (road-network `tests.rs:683-687`).

### Options weighed

- **A. Carry the distance through joins found by geometry, in GDScript (chosen).**
  - It keeps rule 13.
  - The district stays unchanged wherever its lanes are not cut.
  - The check tests the real logic in `streets.gd` through its stand-in.
  - Cost: about 70 lines in `streets.gd`.
- **B. Anchor the phase to the world** (for example a point's place along its segment's axis, modulo 6 m). Rejected.
  - It is the smallest code, and a cut cannot change it.
  - But it moves every dashed line in the district, against the brief's "look the same".
  - It also breaks the rhythm at every bend: a finely given curve, and the 90° and 45° bends of `joined_lanes()`.
  - Opposite lanes would also need a shared sign for the axis.
- **C. A bridge question for a lane's successors** (`lane_next`). Not needed, because geometry finds the same joins for every network `check` accepts. Cost if the reviewer wants it anyway:
  - a `#[func]` of about 12 lines beside `lane_neighbour` (`lib.rs:700-716`);
  - the stand-in answering it too;
  - cargo fmt, cargo test and clippy in nix develop, with the bridge rebuilt (`run.sh:21` builds it on every start);
  - the check would then test the stand-in's own answer, not the network's.
- **D. A bridge question for a lane's distance from its line's start.** This is what `PROGRESS.md:270-271` suggested. Rejected.
  - The walk, its rules for meeting lines and rings, and the per-side line kinds would move into Rust, in the bridge or in road-network.
  - The GDScript check could no longer test them; it would read the stand-in's own number.

### The rule

- **What is computed.** For each side ("left", "right") and each lane: `walked`, how far along that side's painted line the lane begins. Also `restart`, the point of the lane where a ring begins, or none.
- **A join on a side.** Lane L's first point lies within `JOIN` = 0.05 m of lane P's last point, and both lanes have a broken line on that side. A constant in `streets.gd` names road-network's `JOIN_M` as its source.
- **No test of direction.** `joined_lanes()` joins lanes at a right angle. A direction test would restart the rhythm at a bend between two lanes, while the same bend inside one lane keeps it, which rule 13 forbids. A lane's end meeting another's start already says that travel goes on.
- **"The same line"** means a broken line on the same side of both lanes. Where a solid line or a kerb comes first, the broken line begins there with a full dash, as it does past a junction. A cut cannot move such a place, because one lane has one line on each side.
- **The walk.**
  - Lane starts go into a dictionary of 0.1 m cells. For each lane's end, the walk looks in the nine cells around it.
  - The walk starts from the lanes no join leads into, with walked 0. A lane is taken once every lane joined before it is taken.
  - A taken lane gets the largest `walked + length` among the lanes joined before it.
  - Distances are 64-bit (`PackedFloat64Array`).

### Where lanes part, meet, loop, and at a junction

- **Part (two successors).** Each successor carries the rhythm on.
- **Meet (two predecessors).** The longer way back counts. No tie needs breaking: equal values paint the same, and values that differ only by rounding paint the same to a micrometre. No id is read, and the order of the walk changes nothing.
- **Ring (no first lane).** The lanes left after the walk lie on a ring or after one.
  - The ring begins at its least point by x, then z, among all the points of the lanes left. If one or more of those lanes start there, each begins at 0.
  - Otherwise, the one lane holding the point inside begins its rhythm again at that point. It passes on its length beyond that point, and its part before the point takes the distance arriving round the ring.
  - The walk then goes on until no lane is left.
  - A cut cannot move that point. A cut lies strictly inside a segment, and the least point of a segment is one of its ends.
  - No network or test has such a ring. The ring part of the check covers it.
- **Junction.** Lanes end 5 m before the carriageway they meet (`lanes.rs:9-12`), and a box lies between them. No end meets a start across a junction, so the line starts again past it, where the paint on the ground starts again too.

### Why GDScript alone is enough

- `check_owners` holds every plain join within `JOIN_M`, so geometry finds all of the network's joins.
- Geometry cannot tell two ends that meet without a link; it joins them. Their lines are one line on the ground, so painting one rhythm is right for a picture. No network has such ends.
- The opposite case, a link whose ends do not meet, is refused by `check_owners`.

## 2. Who paints a line two lanes share

### Today

`streets.gd:80-82` gives a shared line to the lower-numbered lane.
- The generator lays the forward lanes of each segment first (`lanes.rs:226`, ids at 291-292). Forward means from the street's `from` toward its `to`.
- `district.toml` runs South, Cross and North streets west to east, and Main road, West and East streets south to north.
- So today's painter heads east or north on every street.
- Same-direction pairs are painted by their inner, left lane.

### The rule

The rule uses geometry, never a number, and it reads the line's own lanes, not the neighbour piece.
- **Going the same way** (`lane_beyond` is "lane"): the lane on the line's right paints it, as its left edge. The map gives the line between two lanes to the lane on its right (`locate.rs:384-386`; behaviour 6 on the road network page).
- **Going opposite ways** ("opposite"): the lane heading east, north or between paints it.
  - With x east and z south, its unit direction d has d.x − d.z > 0.001.
  - Where |d.x − d.z| ≤ 0.001, a street exactly from north-west to south-east, the lane heading south-east paints it (d.x > 0).
  - Of two lanes going exactly opposite ways, exactly one passes. The tolerance keeps it so for lanes not quite opposite.
- **Per segment, not per piece.** The opposite-way choice is made per segment of the centre line. A cut adds a point on a segment and keeps its direction, so the choice never depends on the cut. A segment that heads elsewhere adds its length to `walked` and paints nothing.

### Why the district looks the same

- **Same way.** The two lanes of a pair span the same stretches (`lanes.rs:198-201`, 291-333). So the right lane's left edge and the left lane's right edge give the same rectangles, at the same distances. For example, x 1.625 + 1.625 and 4.875 − 1.625 are both exactly 3.25.
- **Opposite ways.** Today's painter already heads east or north.
- **A small gain.** Today's choice depends on which way a description runs its street. The new one does not.

### Why not the map's order for opposite lanes

After its first key, `locate.rs:387-389` orders by direction, smaller x first. That picks the westbound lane on the east-west streets. It would mirror the dashes of South, Cross and North streets, which the brief wants unchanged.

The painter is a drawing choice, not the owner of a place. Rule 14's single owner of a place (`lane_under`) belongs to the simulation, which this task neither reads nor changes.

### How it agrees with item 1, also for the seeded cut

- On a straight street, every northbound piece heads north. Each therefore paints its stretch of the centre line, and no southbound piece paints any.
- What is painted is where the distance from z = 0 along the northbound pieces, modulo 6, is under 3. That is exactly the uncut street.
- The southbound cuts only change which piece each northbound piece names as its neighbour. The drawing reads that neighbour for the kind of its line only (broken equals broken). So one pattern is painted, however each direction is cut.
- A real network names lanes beside each other both ways (`lib.rs:332-359`), so its opposite pieces pair one to one.
- The stand-in names the opposite piece beside each piece's middle, as `oppose` (`lanes.rs:360-388`) and `cut_across` (`transform.rs:161-188`) do. That naming may not point back. The drawing does not depend on it pointing back.

## 3. The change in streets.gd (a sketch; the builder writes it)

- `const JOIN := 0.05`, with a comment naming road-network's `JOIN_M` (`lib.rs:711`).
- `build` (lines 37-84):
  - Read the centres once, into an array, before the lane loop (lines 44-45 read them per lane today).
  - Call `var walks := _walks(sim, centres)`.
  - In the side loop (lines 66-84), replace the shared-line branch (lines 80-82):

```gdscript
var walked: float = walks[side].walked[lane]
var restart: int = walks[side].restart[lane]
# median branch (72-74) and one-sided branch (83-84): pass walked and restart as well
if line == theirs:
	if line == "none":
		continue
	if beyond == "lane":
		if side == "left":
			_line_along(paint, centre, toward, line == "broken", walked, restart)
	else:
		_line_along(paint, centre, toward, line == "broken", walked, restart, true)
```

- Signature: `_line_along(rects, centre, offset, broken, walked := 0.0, restart_at := -1, north_east_only := false)`.
  - At the top of segment i: `if i == restart_at: walked = 0.0`.
  - If `north_east_only` is set and `_north_east(b - a)` is false: add the segment's length to `walked`, then `continue`. Both branches must add the length.
- `static func _north_east(direction: Vector2) -> bool` implements the rule in 2.
- `_walks(sim, centres)` implements 1. Per side it returns `walked` (`PackedFloat64Array`) and `restart` (`PackedInt32Array`, −1 for none). Points to get right:
  - What a lane passes on is fixed when it is taken. For most lanes that is `walked + length`. For a ring's first lane it is its length beyond its restart point.
  - Every later join into a lane only raises its `walked` (the max). For an ordinary lane this cannot happen. For a ring's first lane, it is the distance arriving round the ring.
  - A lane is queued once.
- Rewrite the comment at lines 62-65 to state the new rule and its sources: round 1 F9, round 2 F7, T-2179.

## 4. The tests

### Order: red first, in the shared checkout

There is no stash to go back with, so the order matters.
1. Before the first edit of `streets.gd`, write the check's new parts.
2. Run the check on today's code and record its FAIL line in the work log. Today's parts must still meet their own conditions in that run.
3. Take the "before" pictures.
4. Only then change `streets.gd`.

### The stand-in

- Keep `class Street` (`street_drawing.gd:26-82`) as it is for today's parts, so that their answers do not change.
- Add `class Pieces extends Street`. It holds a list of pieces, each with:
  - its centre points;
  - its line and what lies beyond, per side;
  - its left neighbour.

  It overrides the lane questions and inherits the empty answers.
- Builders make the one-metre street, the seeded street and the ring.
- A helper samples the 116 centre-line points of today's loop (lines 103-108) into a list, so that two scenes can be compared sample by sample.

### The parts, and what each asserts

1. **Uncut** (lines 95-111): kept. By reading it paints 58 of 116 samples: dashes from z = 0, every sample 0.25 m from a dash end.
2. **Fine** (lines 112-125): kept, 58.
3. **One-sided, both numberings** (lines 126-150): kept. East is 35-65 %, west is every sample. Each lane paints its own line inside itself, from 0, as today.
4. **New: numbered the other way.**
   - Scene: the uncut street, both lines broken, with `swapped`, so lane 0 is southbound.
   - Asserts the same samples as part 1.
   - Today the southbound lane paints from z = −60. 60 m is ten periods, so its 58 samples are exactly the 58 the uncut street leaves clear: red.
   - After the change: the same samples, green.
   - This part is the evidence for acceptance 2.
5. **New: one-metre lanes.**
   - Scene: 60 pieces each way, numbered northbound first. Each piece names the opposite piece beside its middle, which names it back.
   - It first asserts its scene:
     - 120 lanes;
     - each direction's pieces meet exactly, end to start, from one end of the street to the other (60 m);
     - each piece's neighbour is as described.
   - Then it asserts 35-65 % and the same samples as part 1.
   - Today: 116 of 116, red. After: 58, the same samples, green.
6. **New: cut at seeded places.**
   - Eight rounds, seeds `SEED` to `SEED + 7`. The seed is printed in the report.
   - Each round cuts each direction at its own places: one to eight uniform places, plus a pair one metre apart, with every piece at least 0.5 m (as `MIN_PIECE_M`).
   - Each round numbers the pieces in a seeded shuffle. Use Fisher-Yates with the round's `RandomNumberGenerator`. `Array.shuffle` uses the global generator and would not follow the printed seed.
   - Scene first:
     - the lane count;
     - each direction's pieces meet exactly end to start over the 60 m;
     - at least one cut place of one direction is not a cut place of the other;
     - at least one northbound piece is shorter than 3 m;
     - each piece names the opposite piece beside its middle.
   - Then it asserts 35-65 % and the same samples as part 1.
   - Today, short pieces are painted whole, the rhythm restarts and ids pick the painter: red. After: green.
   - On failure it prints the round, its seed, its cut places and the first sample that differs.
7. **New: a ring.**
   - Scene: three lanes round a 14 m by 15 m rectangle (58 m, not a whole number of periods). The corners are (20, −20), (34, −20), (34, −35) and (20, −35).
     - One lane bends: (34, −35) → (20, −35) → (20, −20). So the least point (20, −35) lies inside it.
     - Every lane has a broken line toward a median on its left (the inside) and a kerb on its right.
   - Variants: uncut; cut at the corner (20, −35); in one-metre pieces.
   - Scene first: the counts (3, 4, 58); each lane's last point is exactly one lane's first point; no lane lacks one before it.
   - Then it asserts the same samples in all three variants, taken along the inner line 1.25 m clear of each corner.
   - Today, pieces restart: red. A rule from the least lane start would also fail here, since the break would move.
   - After the change: green. Its OK line also shows that the build ends.
8. **District kerbs** (lines 151-172): kept.
9. **New: the district's lines, through the real bridge.**
   - Each window is sampled every 0.5 m. It asserts that a sample is painted exactly when its distance from a start, along travel, modulo 6, is under 3.
   - The places below are derived from `district.toml`, `lanes.rs:126-135` and `lanes.rs:186-225`. The derivation goes in comments beside constants, as for the kerb constants (lines 16-20):
     - the signals at (0, −400) have 40 m left-turn lanes;
     - their box reaches 8.25 m along the main road (Cross street's half width 3.25 plus `SETBACK` 5);
     - the line between a direction's two lanes lies 3.25 m from the centre (offsets (i + 0.5) × 3.25, `lanes.rs:274-280`).
   - **W1, the cut on the southbound side.** x = −3.25, z from −391.5 to −320.0, counted from (−3.25, −391.75), travelling +z. The cut is at z = −351.75. The window ends short of the zebra at z = −300 ± 2 (`extras.rs:20`).
   - **W2, the cut on the northbound side.** x = 3.25, z from −408.5 to −480.0, counted from (3.25, −408.25), travelling −z. The cut is at z = −448.25. The window ends short of the (0, −500) box at −493.375.
   - **W3, uncut, the eastbound lane paints.** South street's centre line, z = −200, x from 30.25 to 90.25, counted from (11.5, −200), travelling +x. The (0, −200) box reaches 11.5 m (the main road's half 6.5 plus 5).
   - **W4, uncut, the northbound lane paints.** West street's centre line, x = −150, z from −220.5 to −280.5, counted from (−150, −208.25), travelling −z.
   - W1 and W2 are red today (past the cut the dashes sit 2 m early) and green after.
   - W3 and W4 are green on both. They show that the painter and the phase of uncut lines are kept, numerically.
   - If a window misses its line, its red or green runs show it, and the builder corrects the derived place.
   - `_covered` reads the mesh's vertices on every call (line 181). If this part gets slow, read them once per mesh.
10. **New: timing.** The check prints how long part 5's drawing took to build: 120 joined lanes, more than the district's 47. See 5.

One report line carries every part's numbers, and `_finish` combines all the parts with "and". Update the check's header (lines 1-12) to list the parts.

### The district by eye

This is how the brief's "must look the same where its lanes are not cut differently" is checked by eye.
- **When.** Run the screenshot run (README.md line 196) twice: before the first edit of `streets.gd`, and after the change. Use `--screenshots="$PWD/local/screenshots-T-2179-before"` and then `-after`.
- **Pictures compared:**
  - `district-overview.png`;
  - `district-lights.png`;
  - `district-signs.png`;
  - `district-stop-sign.png`;
  - `district-route-driving.png`;
  - `exercise-district-start.png` and `exercise-district-above.png`;
  - `exercise-district_route-start.png` and `exercise-district_route-above.png`;
  - `settings-draw-300.png` and `settings-draw-3000.png`.
- **Expected.** Every marking is the same, except two spans, both derived:
  - the southbound lane line at x = −3.25, from z = −351.75 south to −208.25;
  - the northbound lane line at x = 3.25, from z = −448.25 north to −493.375.

  In both, the dashes move 2 m along travel. 40 m walked before the cut is 4 m past six periods, which lies in a gap, so the next dash starts at 42 m instead of 40 m.
- **What the pictures can show.** Only `district-overview.png` frames both spans (camera at `main.gd:1062`), and small: about 130 m and 210 m away, by my reading of its position. A 2 m shift may not be legible there.
  - `district-lights.png` (`main.gd:1055`) has the southern span behind its camera.
  - W1 to W4 carry the proof at the cuts. The pictures guard everything else.
  - The traffic's vehicles may stand in other places between the two runs. They are not compared.
- **Not used:** `game/tests/traffic_pictures.gd`. It waits for a moment of the traffic (20 road users near), so two of its runs do not frame the same street.
- **The window.** From the "before" pictures to approval, no other task may change what they draw: the drawing code in `game/`, `crates/godot-bridge`, `crates/road-network`, `crates/district-gen` and `data/worlds`. Check with `git status` at both captures. The traffic tasks land before the "before" pictures (see 8).

### Other checks run

From the `driving-simulator` folder, the commands are in 8:
- DRAWING (README.md lines 124-125);
- DISTRICT (lines 149-152);
- PATHS (lines 126-128).

No cargo is needed, because no Rust changes. `run.sh` still builds the bridge and the district's pack from the shared tree (`run.sh:21-24`).

## 5. Performance and security

- **When it runs.** The drawing runs once per world, in `StreetsView.build` (`main.gd:254-255`).
- **The bound,** for n lanes and each side:
  - n insertions into the dictionary and 9n cell reads;
  - one distance test per lane start found within reach;
  - n steps of the queue.
- **For the district,** n = 47. This is derived from `district.toml` and `lanes.rs`, and the builder prints `sim.lane_count()` once to confirm it.
  - Main road: four segments, six stretches each way, two lanes each way: 24.
  - South, Cross, North and East streets: two segments each: 16.
  - West street: three segments: 6.
  - Mill lane: 1.
- **The count.** Each lane end has at most its successor's start within reach. That makes about 2 × (47 + 9 × 47 + 47) ≈ 1,000 elementary steps.
- **Against today's build.** The build already paints a rectangle per dash. It also probes every half metre of kerb twice against the carriageway's polygons (`streets.gd:113-119`, 209-227, 244-248).
- **At city scale.** The cost is linear. Only many lane starts inside one 0.1 m cell would make the lookup quadratic, and the network is the game's own build product.
- **Measured, as rule 12 asks.** The check prints part 5's build time. Run it before the change (in the red run) and after. The handoff gives both figures, with the command, the machine and the date, and notes the machine's load.
- **Security.** The drawing reads only the bridge's answers about the network the simulation drives on, which `Network::check` accepted when the pack was loaded. Nothing new is read, written or sent, and nothing the player types reaches it.

## 6. The pages

Every proposed sentence below has at most 35 words, and every paragraph at most 120.

1. **`docs/driving-simulator/sim-world/README.md:264`:** remove the Known gaps bullet, since the gap is closed. The Open work block (line 280 onward) is written by the tracker; do not edit it.
2. **`docs/driving-simulator/system-model.md:184-192`, rule 13.**
   - Remove the "Not kept yet" line (lines 191-192), and do not reword it. Lines 61-64 keep such a line only while the code does not keep the rule. With the ring rule of 1, the drawing keeps it for every network.
   - Add this sentence to "Kept by": "The street drawing check (`game/tests/street_drawing.gd`) keeps it for the picture: a street painted with the same dashes however its lanes are cut or numbered, also in the district."
   - The system model's rules are marked proposed, and its text may be the owner's to approve. The handoff names this change for the owner.
3. **`docs/driving-simulator/sim-game/README.md`.**
   - Today it has no sentence on the lines (read on 2026-12-12).
   - T-2096 (in progress, claimed 2026-12-12T11:16Z) is moving the "Bridge and game" sections of `driving-simulator/docs/architecture.md` there. They include the sentence at `architecture.md:71-73`.
   - At build time, change that sentence wherever it then stands. If the game page has no section on the streets, add a section "The streets" after "The settings", with behaviours 33 and 34:
     - 33: "A broken line keeps one rhythm, 3 m painted and 3 m clear, along lanes joined end to end, however the network cuts them. It starts again past a junction and where the broken line begins. <!-- T-2179 -->"
     - 34: "A line two lanes share is painted once, by a lane chosen by geometry, never by its number. Going the same way, the lane on its right paints it; going opposite ways, the one heading east or north. <!-- T-2179 -->"
   - Add to How it works: "`streets.gd` finds the lanes joined end to end by geometry: a lane whose start lies within 5 cm of another's end, the network's own limit for joined ends. A broken line's rhythm is the distance walked along such lanes from where the line begins, on the same side. Where two lines meet in one lane, the longer way back counts. A ring with no first lane begins at its least point, by x and then z. On lanes going opposite ways, the direction of each segment picks the painter, so cutting a lane or giving it more points paints the same."
   - If T-2096's session has uncommitted edits in that file, wait for them or ask the coordinator first.
4. **If the sentence is still in `architecture.md:71-73`,** extend it there: "however finely it is given or its lanes are cut", "drawn once, by a lane chosen by geometry (T-2179)".
5. **`driving-simulator/README.md:153-155`,** the check's comment: "Without a screen: the streets' drawing: a broken centre line painted with the same dashes whether its street is one lane each way, one-metre lanes or lanes cut at seeded places, and however they are numbered. Also a ring of lanes, the district's lane lines running on across their cuts, and no kerb across the entrances of parking bays but one behind them. Prints STREET DRAWING OK or STREET DRAWING FAIL."
6. **The check's header** (`street_drawing.gd:1-12`) and the comment at `streets.gd:62-65`, as described in 3 and 4.
7. **Read and left as they are:**
   - `PROGRESS.md:262-271`. It is slice 3's record. T-2094 moved its F6 entry to the page (ledger, L8), and the registry and the pages hold the current state.
   - The road network page's "How it is kept" table (lines 225-240), which lists the network's own tests.
8. **Then:**
   - run `project-tracker/track docs touch T-2179 tech <page>` for each page changed;
   - run the docs lint;
   - set `links.code` to `driving-simulator/game/streets.gd` and `links.tests` to `driving-simulator/game/tests/street_drawing.gd`.

## 7. What it does not do, and the risks

**What it does not do:**
- It changes nothing in the simulation, the network, the bridge, the generator, the data or any Rust.
- It draws no line through a junction; lines still end there.
- The training ground's lines stay out of scope (`training_ground.gd:13-14`, 134-157).
  - They are drawn from the ground's own fixed roads, not from the network's lanes.
  - Their spans end only where a road meets the middle crossing, where the paint stops on the ground too.
  - Nothing in them depends on how a network is cut.
- Dash and gap lengths, stop and give-way lines, zebras, bay outlines and kerbs are unchanged.
- Curves exist in no network (the road network page's Limits; district-gen `lib.rs:9`). On a street that turns through north-west or south-east, the painter changes at that segment and the rhythm breaks once there. That still does not depend on the cut. T-2234 designs curves.
- The network names one lane beside each side (`lib.rs:56-64`). Where lanes beside each other are cut at different places and their lines change along the street, the drawing can compare the wrong pieces over the overlap. The generator cuts both directions at the same places (`lanes.rs:198-201`), and this task does not change that.
- No check exercises parting and meeting lanes, because no maker makes them. The rule is a maximum, so the order of the walk cannot change it.

**Risks:**
- Two ends that meet without a link are painted as one line. That is right for the ground, and no network has such ends.
- The district's places in the check are derived. A change of `district.toml` would move them, and the windows would then fail and say so, as the kerb samples would.
- T-2096 edits the game page and `architecture.md`, and may touch `driving-simulator/README.md`'s list of checks.
- `run.sh` compiles the shared Rust tree. Another session's half-finished Rust would stop the game checks.
- The timings vary with the machine's load.
- The owner may want to approve the system model's two edited lines.

## 8. Order, files and steps

- **Order.** This task builds after T-2249 and T-2250 (traffic in sim-core), which another build of this session runs first. Its game checks need that Rust tree to compile, and the "before" pictures need that traffic in place.
- **T-2252** edits only `game/tests/rewind_finish.gd`, so it does not overlap.
- **T-2096** overlaps on the docs (see 6). Edit those files last, after checking its state.
- **Files this task edits:**
  - `driving-simulator/game/streets.gd`;
  - `driving-simulator/game/tests/street_drawing.gd`;
  - `docs/driving-simulator/sim-world/README.md`;
  - `docs/driving-simulator/system-model.md`;
  - `docs/driving-simulator/sim-game/README.md`, or `driving-simulator/docs/architecture.md` (see 6.3 and 6.4);
  - `driving-simulator/README.md`;
  - the task file and its work log.

  No new script is added, so no new `.uid` file appears.

**Steps:**
1. Claim T-2179. Record the plan review's build verdict on the work log before the first edit.
2. Confirm that T-2249 and T-2250 are built and the tree compiles. Read T-2096's state with `track show T-2096` and `git status` on its files.
3. Re-read every cited line, and compare each file's sha256 with the list below.
4. Baseline: run the street drawing, drawing, district and paths checks on today's code, and take the "before" pictures.
5. Write the check's new parts. Run the check, and record the FAIL line and part 5's build time.
6. Change `streets.gd`. Run the street drawing check until it prints OK, then run drawing, district and paths.
7. Take the "after" pictures, compare them by eye, and note the result in the work log.
8. Edit the pages, run `track docs touch`, the docs lint and `track check`.
9. Write the three-part handoff. Run external review rounds with Codex at max, then set the status to review. Do not approve or commit.

**Commands,** from `driving-simulator/`. Read the printed OK line: a scene that never ends exits 0 at `--quit-after` (README.md, after the list of checks). If another session may run the same check at once, use a log name of the task's own.

```sh
./run.sh --headless --log-file "$PWD/local/logs/street_drawing.log" res://tests/street_drawing.tscn --quit-after 600
./run.sh --headless --log-file "$PWD/local/logs/drawing.log" res://tests/drawing.tscn --quit-after 900
./run.sh --headless --log-file "$PWD/local/logs/district.log" res://tests/district.tscn --quit-after 6000
./run.sh --headless --log-file "$PWD/local/logs/paths.log" res://tests/paths.tscn --quit-after 60
./run.sh --resolution 1280x720 --log-file "$PWD/local/logs/screenshots.log" -- --screenshots="$PWD/local/screenshots-T-2179-before"
```

If the plan review moves to option C, also run cargo fmt, `cargo test --workspace --no-fail-fast` and clippy inside nix develop before the game checks.

**Files read, with their sha256 (2026-12-12):**

```
570e8db4059d6b2aca21155379f2fc4b299e10ea62a91e801fa757299a2e8cfa  driving-simulator/game/streets.gd
9bb6415c5238af2092f658fe767fa3098215bb56bce502ce37ff4937dd4e41a4  driving-simulator/game/tests/street_drawing.gd
34eae3c00b08be080c41688bdc68b509160961946bd7d67ae8b3639726715ac7  driving-simulator/crates/godot-bridge/src/lib.rs
d1fb2d9a1b4923b4c8193339550d1bc43281bd640b2a88391f1a8e805a0bfd14  driving-simulator/crates/godot-bridge/src/streets.rs
3bae1ff4f967fce75fb2b1840c33922073f268246ad42c6a76357fd9934541b9  driving-simulator/crates/road-network/src/lib.rs
5aa3056ae6bdd025e8ad9b78a61a9b703df538c6d1fa085974156cb399902bbf  driving-simulator/crates/road-network/src/locate.rs
b58b53b5b10b741dc2da4160a2ae7e06487f9583c9c2482fcada0d6c1df28248  driving-simulator/crates/road-network/src/transform.rs
f88d4b067fac6f3da1b780a2ca5ddf6e1563f64662324b11062e54d81c961ea8  driving-simulator/crates/road-network/src/tests.rs
8341993c6263fe20c2469a8fab032bf27bcb133176b0ef3d31e93e1319b5ee6f  driving-simulator/crates/district-gen/src/lanes.rs
11b14b129db075fb7b20a1cdc74c4e32c32fe4d60df9bc5f889c1a34b56b0c2f  driving-simulator/crates/district-gen/src/lib.rs
4454ae26c956b0f1fdb790a3ef5e04f4a9f0370c9bc1d5defe66167c47d68f60  driving-simulator/crates/district-gen/src/tests.rs
b2143cf3cb958361c6eeb69a8f4080e93781ac2e04f23a395bf1ff36ef8497ce  driving-simulator/data/worlds/district.toml
441bb597f3b107ff35406a00ce56055d833a1ac860cf41381bfe7f8752639e1c  driving-simulator/game/training_ground.gd
1f379ec7b5b856b8b82aed7b3e3d61e36dc9419426ca5c6eebee87f060472efd  driving-simulator/game/main.gd
a64d6d53cca530d72cf41b5e188ce301560f5cfe89acb836a73fe11efd00806a  driving-simulator/game/tests/traffic_pictures.gd
5a7e9d69b174c163d0e8457e256017a7579b99bd02ab752b0a691581a9ea3b39  driving-simulator/run.sh
62498e80b0777bc7130bc127e898dec7c4ff21d9508dce7c31845688f12a9e87  driving-simulator/README.md
4a14f7c51b8364cc9979c59befcab0786be90075358820bbd034893535939347  driving-simulator/PROGRESS.md
2c2a7a8c5cb89cd69cb95da29b2373fbe557e197c1c6f7be4d0deb65ae9ef12b  driving-simulator/docs/architecture.md
e72f5d7373e0dd4aa5c37036dbb59a93e5623d31e766f017cefd6bfcb57f1915  docs/driving-simulator/system-model.md
1a15032f04ea6fc1e7e99742d040356a670801b0e57d74eac0ee3ad06b6b2a29  docs/driving-simulator/sim-world/README.md
f27a95be31b98eea185a3ca3b651e605566c4ccd068c07307cea6e521b1efb93  docs/driving-simulator/sim-game/README.md
8dc9bf29227b3a53c898dbd23c2456e2cc7e8e81dcc49927b89ee991313e5083  project/tasks/T-2179.md
1607f3fdeb8deac0d5c06ccce4d64de1c252db9817554b3b15935fa625ba35d7  project/work/T-2179.md
610d360dd79e5d1b89ae286098f308ab8f77bee0c2d3fc033b25e6df3d16172f  project/tasks/T-2096.md
0b7f75271ac8ab4cc29a6678a4ddf668ede021ffb32ff0adc16ff2540462edea  project/decisions/D-0160.md
153c917f8c2052bd86d77cd40ba03a24152781569981579bc87d4026cc3d9241  .git/claude-handover-2026-12-06/sim-extra/pages/sim-world/ledger.md
2a9821c2df0e7b6cf3052f787aee10c12e6740c9d1c626934a8ca080dc577f64  .git/claude-handover-2026-12-06/sim-extra/T-2179/opus-brief-1.md
```

Also read, in part and without a hash: `crates/district-gen/src/extras.rs` (the zebra at lines 20 and 154-187), `data/modes/modes.csv`, `data/exercises/district.toml`, and the task files of T-2249, T-2250 and T-2252.
