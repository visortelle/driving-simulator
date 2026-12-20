# Plan: T-2179, the game paints a broken line with one rhythm however its lanes are cut (plan 2)

- **Task:** T-2179 (`project/tasks/T-2179.md`), size s, p3, parent T-2085 (Driving Simulator). Its area has no mark.
- **Level:** key. D-0160 counts an area without a mark as key (`project/decisions/D-0160.md:130-131`). Its table (123-128) assigns key work like this: Fable 5.2 at max writes the plan and Codex at max reviews it. Opus 5.5 at max builds, and Codex at max reviews each round of the change.
- **Planned by:** Claude Opus 5.5 at effort max, in Fable 5.2's place. Fable is at its usage limit until 2026-12-14 08:00Z. Plan 2 answers Codex's review of plan 1 (`project/reviews/T-2179/plan-1.answer.json`: revise, confidence high).
- **The owner's words,** in this session's chat on 2026-12-12. The question was:

  > May Claude Opus 5.5 at max effort write the plans for the simulator's key tasks while Fable is at its limit, with Codex at max reviewing them?

  The owner answered:

  > For this and nested sessions yes, opus 5.5 max may do it
- **How this plan was made:** by reading only, on 2026-12-12, from about 12:30Z to 14:05Z.
  - Nothing was changed. No cargo, Godot, build or test ran.
  - The builder re-reads every cited line before editing. The sha256 of every file read is at the end.
  - T-2096 and T-2237 are editing some of these files now, and some moved while I read. Section 5 quotes the sentences it changes, with their line numbers.

## Changes since round 1

### Disagreement 1, connectivity: accepted, option C

- **Joins come only from the network's declared links.** One new bridge question, `lane_next(lane)`, returns the lanes that a lane's `next` names as `Link::Lane`, each once (1.2).
- **No input contract makes geometric inference sound.**
  - `Network::check` holds declared joins to 5 cm (road-network `lib.rs:530-584`). It requires nothing more: no link where two ends meet, and no shortest lane.
  - Sim-core already builds 1 cm pieces that pass the check (`street_tests.rs:1238-1271`).
- **Both counterexamples now change nothing.**
  - An unlinked 13 m lane ending mid-lane never becomes the lane before the piece cut there, because nothing declares it.
  - Pieces under 5 cm add no join, because no join is inferred.
- **Geometry stays for the two uses the review allowed:** which lane paints a shared line, and where a ring's rhythm begins.
- **Where the details are.** Section 1.2 names the function and its cost, and says how the stand-ins answer it. Section 3.8 gives its Rust tests and the cargo checks.
- **No effect on the build id.** The bridge is outside sim-core's build id (`build.rs:1-7`, 41-66). No manifest or lock file changes. The build still waits for T-2249 and T-2250.

### Disagreement 2, cycles: accepted

- **Carrying and beginning.** A lane with exactly one lane joined before it goes on in that lane's rhythm, which covers every lane after a fork. A lane with no lane before it, or with two or more (a merge), begins a rhythm at its first point.
- **What is left.** Only cycles of such one-before lanes remain, with the exits hanging off them (proof in 1.4).
  - Each cycle begins at its least point among its own lanes' points, so an exit's far end is never a candidate.
  - Exits are carried on from the cycle once it is walked.
  - A ring with an entry is no such cycle: the lane after the entry is a merge, so it begins the rhythm.
- **No late arrivals.** A lane's start is fixed once: by its one lane before, or by its cycle's walk. Each lane is walked back at most once (cost in 4).
- **Proof and tests.** Section 1.5 proves that cuts and numbering do not change the result. The check draws eight forms of rings (3.6), each cut, given in centimetre pieces and renumbered. Among them:
  - a ring with an outgoing chain, also in every seeded round (3.4);
  - a ring with an entry;
  - a one-lane ring;
  - a ring a rounding step off the axes.

### Disagreement 3, shared ownership: accepted, one shared decision

- **One function for both lanes.** Both lanes of a pair call one function on the same stored values (2.2).
- **The same way:** the lane on the line's right paints it. That depends on the side alone, as in plan 1.
- **Opposite ways:** the lane whose rhythm comes first paints it. "First" is decided in this order:
  - its origin lies farther south-west, by x − z, then x, then z;
  - then, for the same origin, it is nearer that origin;
  - then its centre line is compared point by point, in the same order.
- **Exactly one.** The order is strict, so exactly one lane of a pair paints. Lanes running in opposite directions cannot tie, since their centre lines differ. A lane that names no lane beyond a side paints nothing there, as today.
- **No angle and no threshold.** The order's one boundary is a tie of x − z between two origins. The tests sit on that boundary and on each side of it. They also cover the review's near-opposite pairs, the exact diagonal and a hairpin (3.5).

### The five missing items

1. **Seeded regression cases.** Every seeded round draws four scenes, each cut at seeded places and renumbered by a seeded Fisher–Yates shuffle (3.4). Painted positions are compared with the uncut scene. Three of the scenes hold the review's cases:
   - the unlinked 13 m lane ending at the street's 10 m point;
   - three 1 cm pieces in a row;
   - the ring with an outgoing chain.
2. **Ownership tests and fixtures.**
   - The boundary cases of 3.5.
   - A same-direction pair, uncut, cut alike and cut apart, numbered both ways (3.3).
   - Direct calls of the decision, both ways.
   - The painted area, which doubles when a line is painted twice.
   - Every representative fixture is built again in Rust and passes `Network::check` (3.8).
   - Forms whose neighbours do not name each other back are called stress forms, in the code and in the report.
3. **Tolerance.** 1 cm. Samples sit 1 cm either side of every expected dash end, and of every piece boundary inside a dash. The rounding budget is well under 1 mm in every fixture (1.6).
4. **Cost model.** O(n + p + e) for n lanes, p points and e declared joins.
   - Every step is counted, including several disconnected cycles.
   - A timed run covers 10,000 lanes in 2,000 rings and a chain of 10,000 lanes (4).
5. **Documentation.** The pages say only what the code and the check establish (5).
   - The two shapes the rule does not cover stay recorded as a known gap.
   - Rule 13's "Not kept yet" is narrowed to them, not removed.

### Claims in plan 1 that did not hold

- "Geometry finds the same joins for every network the check accepts": withdrawn (disagreement 1).
- "The least point among all unprocessed lanes handles rings": withdrawn (disagreement 2).
- "The predicate selects exactly one painter": withdrawn (disagreement 3).
- "Only district-overview.png frames both spans": corrected.
  - The above pictures of the two district exercises frame them too (`main.gd:1039-1041`, 1189-1193).
  - By my reading of line 1192, those show about 0.65 m per pixel. A 0.12 m line is thinner than a pixel there.
- "The walk is linear except in crowded cells": replaced by the cost model (missing item 4).
- "The generator's straight streets justify assumptions": withdrawn.
  - The plan assumes only what `Network::check` enforces. That is the contract for any maker of networks (the road network page, line 264).
  - The plan says what the drawing does with any other shape.
- "The hashes match": refreshed at the end.
  - District-gen's `lanes.rs`, `lib.rs` and `tests.rs`, and the road network page, changed under T-2237.
  - The game's drive and checks pages and T-2096's task file changed again while I read.

### The four risks

1. **Hashes, not git status.** A sha256 manifest is written at the "before" pictures and compared at the "after" pictures. The district pack's hash stands for the generator and the data (3.9).
2. **Half-metre samples miss things.** Three answers (3.2-3.7):
   - samples 1 cm either side of every expected dash end;
   - the painted area;
   - the decision called directly for every pair.
3. **OK markers and pictures.**
   - Every check's printed OK line is read.
   - The screenshot run's log is read for script errors. The "after" run must save the same set of pictures as the "before" run (3.9).
4. **T-2096.** The pages are the last step, written against T-2096's and T-2237's results. The rules for the markings keep one home, the drive page's streets section (5).

## In short

- **Scope.** One read-only question in the bridge, the rhythm and the painter in `game/streets.gd`, and its check. The simulation, the network, the generator and the data do not change.
- **One rhythm.** A broken line's place in its rhythm is the distance along lanes that the network joins end to end.
  - It goes on past a fork.
  - It begins again at a merge, past a junction, and at a ring's least point.
- **Painted once.** One function decides for both lanes of a pair, from geometry. No lane's number is read.
- **The district** looks the same, except two lane lines on the main road beside the signals.
  - Today they restart 40 m from the junction; after the change they run on.
  - Every opposite pair keeps today's painter.
- **The check** gains:
  - the street renumbered;
  - the street in one-metre and in centimetre pieces;
  - the street cut at seeded places, and with an unlinked lane;
  - a same-direction pair;
  - eight forms of a ring;
  - the painter's boundary cases;
  - the district's lines through the real bridge;
  - timings.

  The parts that cover the fix fail today and pass after.
- **Pages,** last:
  - the road network page's gap goes;
  - the game's gap narrows to two shapes no network has yet;
  - rule 13's "Not kept yet" narrows to them, and the check joins "Kept by";
  - the drive page states the rule and its two exceptions.

## 0. Still worth doing

Yes, and nothing else has delivered it.
- `streets.gd:181` still starts every lane at `var walked := 0.0`. `streets.gd:80-82` still gives a shared line to the lower number.
- The check covers one lane, one lane given finely, and the one-sided line (`street_drawing.gd:95-150`). It never covers cut lanes.
- Rule 13 still names T-2179 under "Not kept yet" (`system-model.md:191-192`). Both Known gaps name it too.
- The acceptance holds as written. The check asserts more: the same samples as the uncut street, within 1 cm.
- No module boundary moves. The bridge gains one read-only drawing question beside `lane_neighbour` (godot-bridge `lib.rs:672-729`).
- The bridge's `lib.rs` stays under the size guide: 1,218 lines today (`modules.md:61`), plus about 8.
- The work is larger than size s, and the handoff proposes size m. Rough line counts:
  - about 110 lines in `streets.gd`;
  - 25 lines of Rust, and 150 of Rust tests;
  - 350 lines in the check.

## 1. One rhythm whatever the cut

### 1.1 What exists

- **The drawing.** `_line_along` (`streets.gd:177-203`) walks one lane's points.
  - It starts `walked` at 0 (line 181).
  - It paints where `fmod(walked + from, DASH + GAP)` is under DASH (193-198).
  - DASH and GAP are both 3 m (22-23).
- **The network's joins.** They are declared in `Lane::next` and `previous` (road-network `lib.rs:85-87`).
  - `Link::Lane` is a plain continuation; `Link::Connector` is a junction path (66-71).
  - `check_owners` makes declared joins name each other back (530-554).
  - It also makes them meet within `JOIN_M`, which is 0.05 m (555-584, 709-711).
  - Nothing else about joins is checked (289-511).
- **The bridge.** Its drawing questions are `lane_count`, `lane_centre`, `lane_width`, `lane_beyond`, `lane_neighbour`, `lane_line` and `polygons` (godot-bridge `lib.rs:672-729`). None is about joins.
- **`cut_across`** (`transform.rs:35-236`):
  - keeps a cut lane's first point exactly (80, 355-363);
  - gives two meeting pieces the same point (80, 86);
  - keeps the lane's own points, except any within 0.1 mm of a piece's end (81-85);
  - may move the last piece's end by a rounding step (86, 361-362);
  - joins its pieces one to one: the first piece takes what came before the lane, the last takes what came after (91-118);
  - has each piece name, as its neighbour, the piece of the old neighbour beside its middle (161-188).
- **The district's generator** joins stretches one to one (`lanes.rs:338-343`) and cuts both directions at the same places (208-235). It makes no fork, merge or ring of plain joins, and no curves or roundabouts (district-gen `lib.rs:9`).

### 1.2 The bridge question (option C)

`crates/godot-bridge/src/streets.rs` gains a plain function, so that the Rust tests need no Godot type:

```rust
/// The lanes joined to the end of lane `lane` with no junction between (its `Link::Lane` successors), each once,
/// in the network's order; none for a lane out of range. The drawing carries a broken line's rhythm along them.
pub fn lanes_after(map: &RoadMap, lane: usize) -> Vec<i32> {
    let mut after: Vec<i32> = Vec::new();
    let next = map.network().lanes.get(lane).map_or(&[][..], |lane| &lane.next[..]);
    for link in next {
        let Link::Lane(id) = *link else {
            continue;
        };
        if !after.contains(&(id as i32)) {
            after.push(id as i32);
        }
    }
    after
}
```

`crates/godot-bridge/src/lib.rs` gains this after `lane_neighbour` (700-715):

```rust
    /// The lanes joined to the lane's end with no junction between, each once; none for a lane out of range.
    #[func]
    fn lane_next(&self, lane: i32) -> PackedInt32Array {
        let (Some(map), Ok(lane)) = (self.road.as_ref(), usize::try_from(lane)) else {
            return PackedInt32Array::new();
        };
        streets::lanes_after(map, lane).into_iter().collect()
    }
```

- **Local style.** Both use let-else, as `lane_neighbour` does (703-705). `RoadMap` and `Link` are already imported in `streets.rs` (lines 5-6). `Link` is `Copy` (road-network `lib.rs:67`). Collecting into a packed array follows `lib.rs:473`.
- **Cost.** One call per lane each time a world's streets are built. A call is O(d²) for a lane with d plain successors, because of `contains`. In the district, d is at most 1.
- **The stand-ins.**
  - `Street` (`street_drawing.gd:26-82`) answers an empty array, since each of its lanes is a whole direction.
  - The new `Pieces` stand-in answers the lists it declares (3.1).
- **Build id.** Sim-core's build id hashes these inputs (`build.rs:1-7`, 41-66): the sources of sim-core and road-network, their manifests, the workspace manifest and lock file, the build script and the compiler.
  - The bridge is not among them.
  - Nothing is added to a manifest, so `Cargo.lock` and the build id stay as they are.
- **Rebuilding.** `run.sh:20` rebuilds the bridge on every run of the game.

### 1.3 The rule

- **Joined:** lane M is joined after lane L when `lane_next(L)` lists M. The lanes before a lane are counted from the same lists, so even a stand-in cannot contradict itself.
- **Carried:** a lane with exactly one lane joined before it starts where that lane ends: at that lane's start plus its length.
- **Begun:** a lane with no lane before it, or with two or more, begins a rhythm at its first point, at distance 0. That point is its origin.
- **Rings:** the lanes still left lie on cycles of one-before lanes, or after one (1.4).
  - A cycle begins at its least point among its own lanes' points: the least by x + 0.618034 z, then by x, then by z.
  - The distance is 0 at every point of the cycle equal to it.
- **Per lane:** the distance runs along the lane's centre line and serves both of its sides, whatever their lines. A broken line after a solid one in the same rhythm goes on in that rhythm; it does not start with a whole dash.
- **Why the weight 0.618034:** the level lines of x + 0.618 z run 31.7° off north–south, away from streets' usual axes and diagonals. With such a weight a side is almost never exactly level, and a tie falls to x, then z.
- **Why not x, then z:** that order fails on a ring whose side through its least point is a rounding step off north–south. Cuts near that point then move the start by up to about 1.5 m (3.6, form f).

### 1.4 Parting, meeting, loops and junctions

- **Part:** each lane after a fork has one lane before it, so each goes on in the rhythm.
- **Meet:** the lane after a merge begins a rhythm at its first point.
  - Two rhythms meet there, and a lane can go on in only one of them.
  - Choosing one would still break the other.
  - Choosing the longer would need an order that loops can break, as plan 1's did.
- **Loop:** a cycle of one-before lanes begins at its least point, and its exits go on in its rhythm. A ring that another lane enters is no such cycle: the lane after the entry begins the rhythm.
- **Junction:** a junction path is not a plain join.
  - A lane after a junction has no lane before it, unless it is also joined plainly, so the line begins again there.
  - Lanes end 5 m before the carriageway they meet (`lanes.rs:9-12`), and the paint stops there too.
- **Why only cycles are left:**
  - A lane left has exactly one lane before it; otherwise it would have begun a rhythm.
  - That lane is left too; otherwise it would have carried this one.
  - So walking back from a lane left stays among lanes left, and must come round to a cycle.
- **Why the walk back is safe:**
  - A lane has one lane before it, so it lies on at most one cycle.
  - Once a cycle is walked and its exits carried, every lane that led back into it is done.
  - A later walk back therefore meets only lanes left, and each lane is walked back at most once.

### 1.5 Why cuts and numbers change nothing

Take a network that `Network::check` accepts, and a cut of it made by `cut_across` that the check also accepts.
1. **Origins.**
   - A cut lane's first piece has the same lanes before it as the lane had (`transform.rs:97-105`).
   - Every other piece has exactly one lane before it, the piece before, and that piece has only this one after it (106-113).
   - So the origins are the same points, kept exactly (80).
2. **Distances.**
   - The pieces meet at shared points and keep the lane's points (80-86), so the distance to any point along a rhythm is the same, up to rounding (1.6).
   - The last piece takes the lanes that came after the lane (109-110), so carrying goes on as before.
3. **Cycles.**
   - A cycle becomes the cycle of all its lanes' pieces, and its points gain the cut points.
   - A cut point lies on a segment, where x + 0.618034 z lies between its values at the segment's ends.
   - So a cut point is never below both ends, except by rounding.
4. **Rounding at a ring's start.**
   - A cut point beats the least point only where the side through it is nearly level for the order.
   - The start then moves by at most about 1.4 u / sin β, where u is the coordinates' f32 step and β is the side's angle to level.
   - At coordinates under 1 km, that stays under 1 cm unless β is under about 0.5°. Under 128 m, the bound is about 0.06°.
5. **A dropped point.** A cut within 0.1 mm of the least point replaces that point with the cut point (81-85), so the start moves by at most 0.1 mm.
6. **Numbers.**
   - No step reads a lane's number.
   - The walk visits lanes in index order, but every value is fixed by the structure: an origin, the one lane before, or the cycle's least point.
7. **The painter:** see 2.3.

### 1.6 Tolerance

- **Precision.** Points are f32: Godot's `Vector2` and the network's `Point`. `distance_to` returns f32, and distances are summed in GDScript's 64-bit floats.
- **Rounding per piece.**
  - A cut point is off the exact line by about one f32 step of its coordinates: 3.8 µm below 64 m, 61 µm below 1,024 m.
  - A length rounds by a few parts in 10⁸.
- **Totals.**
  - The one-metre street has 60 pieces per rhythm, under 64 m: it drifts well under 1 mm.
  - The district has at most two pieces per rhythm, under 1 km: under 0.1 mm.
- **The check allows 1 cm** at every dash end (3.2).
- **Why most errors are large.** A restart at a cut moves the dashes by the cut's distance modulo 6 m. The fixtures' cuts make most such moves metres.

### 1.7 The change in streets.gd (a sketch; the builder writes it)

In `build` (37-84), read every centre line and every lane's joins once, before the lane loop. Today, line 45 reads each centre inside the loop. Then pass each lane's place in its rhythm to every `_line_along` call:

```gdscript
	var centres: Array[PackedVector2Array] = []
	var nexts: Array[PackedInt32Array] = []
	for lane in sim.lane_count():
		centres.append(sim.lane_centre(lane))
		nexts.append(sim.lane_next(lane))
	var rhythm := rhythms(centres, nexts)
	for lane in sim.lane_count():
		var centre := centres[lane]
		var start: float = rhythm.starts[lane]
		var again: PackedInt32Array = rhythm.restarts[lane]
		# ... lines 46-65 as today ...
		# in the side loop (66-84):
			if beyond == "median":
				_line_along(paint, centre, toward, line == "broken", start, again)
				continue
			# ... other, facing, theirs as today (75-79) ...
			if line == theirs:
				if line != "none" and paints(lane, side, beyond, other, rhythm):
					_line_along(paint, centre, toward, line == "broken", start, again)
			elif line != "none":
				_line_along(paint, centre, toward - signf(toward) * 0.1, line == "broken", start, again)
```

`_line_along` (177-203) takes the place and the restarts. Its local `var walked := 0.0` (181) goes, since the parameter takes its place. The rest of its body stays:

```gdscript
func _line_along(rects: Array[PackedVector2Array], centre: PackedVector2Array, offset: float, broken: bool,
		walked := 0.0, restarts := PackedInt32Array()) -> void:
	for i in centre.size() - 1:
		if restarts.has(i):
			walked = 0.0
		# ... lines 183-203 as today, ending with walked += length ...
```

The walk, as 1.3 and 1.4 state it:

```gdscript
## The weight of z in the order that picks where a ring of joined lanes begins (`rhythms`, T-2179).
const RING_Z := 0.6180339887498949


## Each lane's place in the rhythm of its broken lines, from the lanes' centre lines and the lanes joined after each
## (the bridge's `lane_next`): "starts", the distance at its first point; "restarts", the indices of its points where
## the rhythm begins again; "origins", the point its rhythm is measured from; "centres", as given. No lane's number
## decides anything.
static func rhythms(centres: Array[PackedVector2Array], nexts: Array[PackedInt32Array]) -> Dictionary:
	var n := centres.size()
	var lengths := PackedFloat64Array()
	var before := PackedInt32Array()
	var parent := PackedInt32Array()
	var starts := PackedFloat64Array()
	var ends := PackedFloat64Array()
	var origins := PackedVector2Array()
	var done := PackedByteArray()
	var seen := PackedInt32Array()
	lengths.resize(n)
	before.resize(n)
	parent.resize(n)
	starts.resize(n)
	ends.resize(n)
	origins.resize(n)
	done.resize(n)
	seen.resize(n)
	seen.fill(-1)
	var restarts: Array[PackedInt32Array] = []
	for lane in n:
		restarts.append(PackedInt32Array())
		var c := centres[lane]
		for i in c.size() - 1:
			lengths[lane] += c[i].distance_to(c[i + 1])
		for after in nexts[lane]:
			before[after] += 1
			parent[after] = lane
	var queue: Array[int] = []
	for lane in n:
		if before[lane] != 1:
			ends[lane] = lengths[lane]
			origins[lane] = centres[lane][0]
			done[lane] = 1
			queue.append(lane)
	var left := 0
	while true:
		# Each lane with one lane before it goes on in that lane's rhythm.
		while not queue.is_empty():
			var from: int = queue.pop_back()
			for after in nexts[from]:
				if before[after] == 1 and not done[after]:
					starts[after] = ends[from]
					ends[after] = starts[after] + lengths[after]
					origins[after] = origins[from]
					done[after] = 1
					queue.append(after)
		while left < n and done[left]:
			left += 1
		if left == n:
			break
		# A lane left lies on a cycle of lanes that each have one lane before them, or after one: walk back to it.
		var k := left
		while seen[k] != left:
			seen[k] = left
			k = parent[k]
		var ring: Array[int] = [k]
		var j := parent[k]
		while j != k:
			ring.append(j)
			j = parent[j]
		ring.reverse()
		var least := centres[k][0]
		for r in ring:
			for p in centres[r]:
				if _ring_less(p, least):
					least = p
		# Once round from a lane that holds the least point; that lane's part before it is reached last.
		var first := 0
		while not centres[ring[first]].has(least):
			first += 1
		var arrived := 0.0
		for step in ring.size():
			var r := ring[(first + step) % ring.size()]
			var c := centres[r]
			var marks := PackedInt32Array()
			var walked := arrived
			for i in c.size():
				if c[i] == least:
					marks.append(i)
					walked = 0.0
				if i + 1 < c.size():
					walked += c[i].distance_to(c[i + 1])
			starts[r] = arrived
			ends[r] = walked
			restarts[r] = marks
			origins[r] = least
			done[r] = 1
			queue.append(r)
			arrived = walked
		starts[ring[first]] = arrived
	return {"starts": starts, "restarts": restarts, "origins": origins, "centres": centres}


## The order that picks a ring's start: x + RING_Z z, then x, then z.
static func _ring_less(p: Vector2, q: Vector2) -> bool:
	var a := p.x + RING_Z * p.y
	var b := q.x + RING_Z * q.y
	if a != b:
		return a < b
	return p.x < q.x or p.x == q.x and p.y < q.y
```

- **Values that do not alias.** Each lane's restarts are built in a local array and assigned once. Changing a packed array through `restarts[r]` would change a copy.
- **Worked check, the ring of 3.6 form a.** C starts at 44 with a restart at its point 1, A runs from 15 to 29, and B from 29 to 44.
- **Comments.** Rewrite the comments at 62-65 and 179-180 to state the new rule and its sources: round 1 F9, round 2 F7, T-2179.
- **No new script,** so no new `.uid` file appears.

## 2. Who paints a line two lanes share

### 2.1 Today

- `streets.gd:79-82` gives a shared line to the lower number. A lane that names no lane there paints nothing, since `lane < -1` is false.
- The generator lays each segment's forward lanes first (`lanes.rs:236-251`, ids at 301-302).
- `district.toml` runs every two-way street west to east or south to north (34-90).
- So today's opposite painter heads east or north, and a same-direction line is painted by the inner lane.

### 2.2 The rule

```gdscript
## Whether `lane` paints the line it shares with `other` on its side `side` ("left" or "right"); `beyond` is "lane"
## (the same way) or "opposite". A lane that names no lane there paints nothing. The same way, the lane on the line's
## right paints it. Opposite ways, the lane whose rhythm comes first paints it: both lanes ask with the same values,
## so exactly one paints (T-2179).
static func paints(lane: int, side: String, beyond: String, other: int, rhythm: Dictionary) -> bool:
	if other < 0:
		return false
	if beyond == "lane":
		return side == "left"
	return not _rhythm_first(rhythm, other, lane)


## Whether lane `a`'s rhythm comes before lane `b`'s: its origin farther south-west, then, from one origin, nearer
## to it, then its centre line, point by point, farther south-west.
static func _rhythm_first(rhythm: Dictionary, a: int, b: int) -> bool:
	var p: Vector2 = rhythm.origins[a]
	var q: Vector2 = rhythm.origins[b]
	if p != q:
		return _south_west_first(p, q)
	if rhythm.starts[a] != rhythm.starts[b]:
		return rhythm.starts[a] < rhythm.starts[b]
	var line_a: PackedVector2Array = rhythm.centres[a]
	var line_b: PackedVector2Array = rhythm.centres[b]
	for i in mini(line_a.size(), line_b.size()):
		if line_a[i] != line_b[i]:
			return _south_west_first(line_a[i], line_b[i])
	return line_a.size() < line_b.size()


## For two different points: by x - z, then x, then z.
static func _south_west_first(p: Vector2, q: Vector2) -> bool:
	if p.x - p.y != q.x - q.y:
		return p.x - p.y < q.x - q.y
	if p.x != q.x:
		return p.x < q.x
	return p.y < q.y
```

- **The same way** (`beyond` is "lane"):
  - The lane on the line's right paints it, along its left edge. The map gives the line between two lanes to the lane on its right too (`locate.rs:384-386`).
  - The check makes a same-way neighbour name the lane back on its other side: "my left is its right" (road-network `lib.rs:332-359`). So exactly one of the two has the line on its left, and exactly one paints.
  - A stand-in whose neighbours do not name each other back still never gets two painters.
- **Opposite ways:**
  - A lane paints unless the other lane's rhythm comes first.
  - Both lanes compare the same stored values in opposite order, so exactly one paints unless every value ties.
- **Ties.** A tie needs equal origins, equal distances and equal centre lines. Lanes running in opposite directions cannot have equal centre lines.
- **No neighbour.** A lane that names no lane beyond a side paints nothing there, as today (`streets.gd:79-81`). A network the check accepts always names one there.
- **No angle.** Directions are never read, so nearly opposite lanes are not a special case.

### 2.3 Why it holds for every cut, including the seeded one

- **A piece decides as its lane did.** Every piece of a cut lane names a piece of the lane's old neighbour (`transform.rs:161-188`). Every piece of one rhythm keeps that rhythm's origin (1.5).
- **Two rhythms with different origins** decide the same way for every pair of their pieces, because origins decide first. Cuts never move origins, so this order is exact, not within a tolerance.
- **Stress forms.** These name the opposite piece beside each piece's middle without naming back. All northbound pieces share one origin, and all southbound pieces share another, so the decision still holds.
- **One origin.** When two rhythms have the same origin, distances from it decide, piece by piece.
  - That is the same for every cut when one lane lies wholly nearer the origin than the other.
  - A hairpin is such a case: every piece of its near part is nearer than every piece of its far part.
- **Not covered:** two shapes, which section 6 names.
  - Two lanes going opposite ways beside each other whose rhythms begin at one point, neither wholly nearer it: parts of one ring, two branches of one fork, or two lanes that begin at one point.
  - A ring whose side through its least point is nearly level for the ring order (1.5, item 4).

### 2.4 Why the district keeps today's painters

- **East–west streets.**
  - The eastbound rhythm begins at a segment's west end, on the south side. The westbound rhythm begins at the east end, on the north side.
  - For rhythms ℓ long, their x − z differ by −(ℓ + 3.25). So the eastbound lane paints, as today.
- **North–south streets.**
  - The northbound rhythm begins at the south end, on the east side.
  - Their x − z differ by 3.25 − ℓ, so the northbound lane paints whenever its rhythm is longer than 3.25 m.
  - Every district rhythm is longer than 40 m.
- **The same way.** The outer lane now paints a direction's middle line, with identical rectangles.
  - 1.625 + 1.625 and 4.875 − 1.625 are both exactly 3.25 in f32.
  - The two lanes' rhythms begin at the same places (`lanes.rs:208-211`, 301-343).
- **Result.** The district is drawn as today, except where rhythms run across cuts (3.7).

### 2.5 Options weighed

- **Plan 1's north-east predicate:** rejected. The review's pair gets no painter, or two.
- **An exact order of directions:** rejected.
  - A piece's direction changes with cuts on a bending lane.
  - `cut_across`'s last point can move by a rounding step, which flips an exact comparison.
- **A decision per segment:** rejected. Where the choice switches would depend on the cuts.
- **The map's order** (`locate.rs:384-393`): rejected. At equal distance it prefers the direction with the smaller x, so it would pick the westbound lane on east–west streets and mirror their dashes.
- **The ring order for painters too:** rejected. Any strict order works for origins, because cuts never move them. Of these orders, x − z is the one that keeps today's painters.

## 3. The tests

### 3.0 Order: red first, in the shared checkout

- **No stash** is allowed (AGENTS.md), so the red run comes before the first edit of `streets.gd`.
- **Step A, before the change:** write every part below except those marked "after".
  - These parts only call `build` and read the mesh, so the check still parses against today's `streets.gd`.
  - A call to a new static function would not parse.
- **The red run** prints FAIL.
  - Expected to fail:
    - parts 4, 5 and 7, the cut form of part 6, and the cut forms of part 8 (3.3);
    - every seeded round (3.4);
    - at least one numbering of each painter case (3.5);
    - every ring form (3.6);
    - windows W1 and W2 (3.7).
  - Expected to pass:
    - parts 1 to 3, the uncut form of part 6 and the uncut forms of part 8;
    - the district's scene, and windows W3 and W4;
    - the kerbs.
  - Any other outcome stops the build until it is understood.
- **Step B, after the change:** add the parts marked "after":
  - direct calls of `paints` and `rhythms`;
  - the district's painters;
  - the walk's timing.

### 3.1 The stand-in

- **`Street`** (`street_drawing.gd:26-82`) stays for today's parts. It gains a `lane_next` that answers an empty array.
- **New `class Pieces extends Street`.**
  - For each lane it holds the centre line, the lanes joined after it, and for each side the line, what lies beyond and the lane beside.
  - It overrides the lane questions and keeps `Street`'s empty answers for everything else.
- **Builders** make:
  - a lane split at given distances, each cut point computed as `a + (b − a) * t` in Vector2 (f32), as `cut_across` does (`transform.rs:355-363`);
  - neighbours named beside each piece's middle, as `oppose` (`lanes.rs:370-398`) and `cut_across` (161-188) do;
  - joins declared one to one, in order.
- **Representative forms** cut lanes beside each other at the same places, as `cut_across` requires (`transform.rs:39-40`).
  - Their neighbours name each other back, as `Network::check` requires (road-network `lib.rs:332-359`).
  - Their shapes are built again in Rust (3.8).
- **Stress forms** cut each direction at its own places.
  - Their neighbours do not name each other back, which no network the check accepts can have.
  - The code and the report call them stress forms.
- **Renumbering** uses a Fisher–Yates shuffle from a seeded `RandomNumberGenerator`.
  - It maps every id: in the lane list, in the neighbours and in the joins.
  - `Array.shuffle` would use the global generator, not the printed seed.

### 3.2 Sampling, tolerance and area

- **Reading meshes.** Read each mesh's vertices once per scene. Today `_covered` re-reads them on every call (line 181). Keep its skipping of degenerate triangles (186-187).
- **Expected pattern.** A line is painted exactly where the distance along the painter's rhythm, modulo 6 m, is under 3 m.
- **Samples.**
  - Every 0.5 m, as today. Each such sample is 0.25 m from a dash end.
  - 1 cm either side of every expected dash end.
  - 1 cm either side of every piece boundary that lies inside a dash.
  - The tolerance is 1 cm (1.6).
- **Area.** For the straight scenes, the painted area of the "Lines" mesh must equal one line's dashes, within 1 %.
  - For the 60 m street that is 3.6 m², or 30 m × 0.12 m.
  - A line painted twice, painted solid or half missing falls far outside 1 %.
  - The stand-ins have no bays, stop lines or zebras, so the mesh holds only lane lines (`streets.gd:91-112`).
- **Report.** One line carries every part's numbers. On a failure it prints the part, its seed, its cut places and the first sample that differs.

### 3.3 The street parts (the 60 m two-way street)

1. **Uncut** (lines 95-111), kept: 58 of 116.
2. **Fine** (112-125), kept: 58.
3. **One-sided, both numberings** (126-150), kept.
4. **Numbered the other way.**
   - `Street` with `swapped`, both lines broken.
   - Today the southbound lane paints from z = −60. 60 m is ten periods, so it paints exactly the complement: red, by samples. Its count, 58, still passes the 35-65 % rule.
   - After: green. This is the evidence for acceptance 2.
5. **One-metre pieces** (representative). 60 pieces on each side, numbered northbound first.
   - Scene: 120 lanes; each direction meets end to start over 60 m; neighbours name each other back.
   - Today 116 of 116 are painted: red. After: 58, the same samples: green.
   - This is the evidence for acceptance 1.
6. **Unlinked lane.** A 13 m lane from (10.817, −0.808) to (1.625, −10.0), with no lines, no joins and kerbs on both sides.
   - Forms: the street uncut, and the street with both directions cut alike at the northbound 10 m point.
   - Scene: no lane lists it after itself, and it lists none.
   - After: the same samples as part 1 in both forms. Today the cut form is red.
7. **Centimetre pieces** (representative). Both directions cut at 10.00, 10.01, 10.02 and 10.03 m.
   - Scene: three pieces of 1 cm, shorter than `JOIN_M`.
   - Today: red, because each piece is painted whole and the line restarts at 10.03. After: green.
8. **Same-direction pair.** A one-way street of two northbound lanes at x = 1.625 and x = 4.875, with a broken line between them, sampled along x = 3.25.
   - Forms, each numbered both ways:
     - uncut;
     - cut alike every metre (representative);
     - cut apart at seeded places (stress).
   - After: the same samples and area in every form.
   - Today the cut forms are red. The uncut forms pass, because both lanes give identical rectangles.

### 3.4 Seeded rounds

- **Rounds.** Eight rounds, with seeds `SEED` to `SEED + 7`. The seed is printed.
- **Scenes.** Each round draws four scenes, each renumbered by its own shuffle:
  - **street, cut alike** (representative): one to eight places drawn uniformly, plus a pair 1 m apart. Every piece is at least 0.5 m, as with `MIN_PIECE_M` (`transform.rs:340-341`).
  - **street, cut apart** (stress): each direction gets its own places plus a pair 1 m apart. The northbound side also gets three 1 cm pieces in a row at a seeded place.
  - **street with the unlinked lane:** the northbound lane is cut at 10 m and at one to four seeded places; the southbound is cut alike.
  - **the ring with its exit** (3.6 form g): the ring and the exit are each cut at one to eight seeded places.
- **Scene assertions first:**
  - the counts;
  - each direction or ring meets end to start;
  - in the stress form: a cut place on one direction that the other lacks, a piece shorter than 3 m, and a piece shorter than 5 cm.
- **Then:**
  - the same samples as the uncut scene, and as the expected pattern;
  - for the street scenes, the area;
  - after the change (step B), for every lane and the lane it names, exactly one of the two `paints` calls answers true.

### 3.5 The painter's cases

Each case is a representative pair going opposite ways beside each other, or a hairpin, numbered both ways. Each asserts which lane paints, in three ways:
- by samples near both ends of the line, because the two lanes' dashes start at opposite ends (both runs);
- by the painted area (both runs);
- by direct calls both ways (after).

Today the lower number paints, so each case fails in at least one of its two numberings.
1. **The review's near-opposite pairs.**
   - P runs from (0, 0) to (10, 10.02). Q runs from (12.300, 7.724) to (2.300, −2.256). Their directions are (1, 1.002) and (−1, −0.998).
   - The reversed perturbations: P to (10, 9.98), and Q from (12.296, 7.680) to (2.296, −2.340).
   - P paints in both: its origin's x − z is 0, and Q's is about 4.6.
2. **The exact diagonal.** P from (0, 0) to (10, 10); Q from (12.298, 7.702) to (2.298, −2.298). P paints.
3. **The rule's boundary.** N runs from (1.625, 0) to (1.625, −ℓ), and S from (−1.625, −ℓ) to (−1.625, 0), for ℓ = 3.24, 3.25 and 3.26 m.
   - S's origin has x − z = ℓ − 1.625; N's has 1.625.
   - At 3.24 S paints.
   - At 3.25 the x − z values tie, and S paints because its x is smaller.
   - At 3.26 N paints.
4. **A hairpin.** Three lanes joined in a row, forming one rhythm:
   - H1 from (0, 0) to (0, −20);
   - H2 from (0, −20) through (−1.625, −21.625) to (−3.25, −20);
   - H3 from (−3.25, −20) to (−3.25, 0).

   H1 and H3 are beside each other. H1 is nearer the origin and paints, both uncut and cut alike every metre.
5. **The last tie** (after). Direct calls with made-up values: one origin and one distance with different centre lines give exactly one painter.

### 3.6 Rings

- **The shape.** The rectangle from plan 1:
  - corners (20, −20), (34, −20), (34, −35) and (20, −35);
  - travel runs east, north, west, then south: 58 m, which is not a whole number of periods;
  - every lane has a broken line toward a median on its left (the inside) and a kerb on its right;
  - its least point by x + 0.618 z is (20, −35).
- **Forms,** each also renumbered:
  - **a.** Three lanes, one of which bends at the least point: A (20, −20)→(34, −20), B (34, −20)→(34, −35), C (34, −35)→(20, −35)→(20, −20).
  - **b.** Cut at the least point.
  - **c.** One-metre pieces starting half a metre past (20, −20), so that the least point lies inside a piece.
  - **d.** Pieces of 1 cm around the least point.
  - **e.** One lane joined to itself.
  - **f.** Form c with (20, −35) moved to (20.00001, −35), so the west side is a rounding step off north–south.
    - By x, then z, the least point would be (20, −20). Form c's cut points within about 1.5 m of it round to x = 20 and would replace it.
    - The ring order keeps (20.00001, −35).
  - **g.** Form a with an exit: three lanes from (20, −20) west to (5, −20), the first joined after C.
    - The exit's far end is lower in the ring order than any ring point (x + 0.618 z = −7.36 against −1.63), so a choice over all lanes left would pick it.
    - The exit begins at 15 m, carried from C. It is also cut into one-metre pieces, and it appears in the seeded rounds.
  - **h.** Form a with an entry: a lane from (34, −5) to (34, −20), joined before B. B begins the ring's rhythm.
- **Scene assertions first:**
  - the lane counts;
  - each declared join meets end to start exactly;
  - the lanes before and after each lane are as built.
- **Then the samples,** every 0.5 m along each lane's broken line, 1.25 m clear of each corner:
  - forms a to f give the same samples along the ring, matching the rhythm from (20, −35);
  - form g gives them too, and along its exit the rhythm carried on from 15 m;
  - form h gives the rhythm that begins at B's first point;
  - every cut and renumbered version gives the same samples as its uncut form.
- **Today:** red, because each lane restarts.

### 3.7 The district through the real bridge

- **Scene** (both runs):
  - 47 lanes and 94 points;
  - 8 joins from `lane_next`, each one to one;
  - 39 lanes with no lane before them;
  - every other lane is reached from one of those, so there is no ring.

  These figures follow from `district.toml` and `lanes.rs` (1.1). If they differ, the builder re-derives them from the pack and says so, before any other part is judged.
- **Painters** (after):
  - For every pair beside each other with the same line, exactly one of the two paints.
  - Every opposite pair's painter is the lane with the lower number, as today (2.4).
- **Windows** (both runs). These are plan 1's four windows, unchanged. Each is sampled every 0.5 m and 1 cm either side of each expected dash end.
  - **Their places come from:**
    - the signals at (0, −400), which have 40 m left-turn lanes (`district.toml:98-101`);
    - the junction box there, which reaches 8.25 m along the main road: Cross street's half width, 3.25, plus `SETBACK`, 5 (`lanes.rs:9-12`, 66-72, 145);
    - the cuts at the left-turn lanes (208-235);
    - a direction's middle line, which lies 3.25 m from the centre: the offsets are (i + 0.5) × 3.25 (284-290).

    The derivation goes in comments beside constants, as for the kerb constants (`street_drawing.gd:16-20`).
  - **W1, the cut on the southbound side.**
    - Line x = −3.25, z from −391.5 to −320.0, counted from (−3.25, −391.75), travelling +z.
    - The cut is at z = −351.75.
    - The window ends short of the zebra at z = −300 ± 2 (`district.toml:127-128`, `extras.rs:20`).
  - **W2, the cut on the northbound side.**
    - Line x = 3.25, z from −408.5 to −480.0, counted from (3.25, −408.25), travelling −z.
    - The cut is at z = −448.25.
    - The window ends short of the (0, −500) box, at −493.375.
  - **W3, uncut, painted by the eastbound lane.**
    - South street's centre line, z = −200, x from 30.25 to 90.25, counted from (11.5, −200), travelling +x.
    - The (0, −200) box reaches 11.5 m: the main road's half width, 6.5, plus 5.
  - **W4, uncut, painted by the northbound lane.** West street's centre line, x = −150, z from −220.5 to −280.5, counted from (−150, −208.25), travelling −z.
  - **Expected results:**
    - W1 and W2 are red today, because past the cut the dashes sit 2 m early. They are green after.
    - W3 and W4 are green in both runs.
    - If a window misses its line, its runs of red and green show it, and the builder corrects the derived place.
- **Kerbs** (151-172): kept.

### 3.8 In Rust

- **Where:** a `#[cfg(test)] mod tests` at the end of `crates/godot-bridge/src/streets.rs`.
- **How the networks are built:**
  - By hand with `..Network::default()`, as district-gen's `joined_lanes()` does (`tests.rs:732`).
  - Each is given to `RoadMap::new`, which runs `Network::check` (`locate.rs:50-51`).
  - `transform` is public (road-network `lib.rs:18`) and is reached as `sim_core::road_network::transform` (`sim-core/src/lib.rs:46-47`). `cut_across`, `cut_across_with` and `seeded_cuts` are public (`transform.rs:41`, 46, 241).
- **No Godot types.** No test creates one, because the engine is absent under `cargo test`. That is why `lanes_after` returns a `Vec<i32>`.
- **Tests:**
  1. `lanes_after_names_each_plain_join_once`:
     - a fork, where two lanes are joined after one;
     - a join declared twice, answered once;
     - a lane whose only successor is a junction path (one junction, one path), answered empty;
     - a lane out of range, answered empty.
  2. `every_piece_of_a_cut_street_names_the_piece_after_it`:
     - The 60 m street, cut across every metre with `cut_across`, and cut at `seeded_cuts` for eight seeds.
     - Each network is accepted.
     - Following `lanes_after` from each direction's first piece visits all its pieces in order, then stops.
  3. `centimetre_pieces_and_an_unlinked_end_add_no_join`:
     - The street cut across at 10.00, 10.01, 10.02 and 10.03 m with `cut_across_with(…, 0.005)`, as `street_tests.rs:1262-1269` does.
     - The street with the unlinked 13 m lane, both uncut and cut across at 10 m.
     - Each network is accepted. No lane names the unlinked lane after itself, and the unlinked lane names none.
  4. `the_street_drawing_checks_shapes_pass_the_networks_check`:
     - ring forms a, e, f, g and h from 3.6;
     - the pairs and the hairpin from 3.5;
     - the same-direction pair from 3.3, uncut and cut alike.

     Each network is accepted. In form g, C names both A and the exit's first lane after it.
- **Coordinates** are the GDScript check's, to the millimetre. Each side names the other in a comment.
- **Workspace membership.** The bridge is a workspace member, and its manifest has no `test = false` (`crates/godot-bridge/Cargo.toml:10-11`). So `cargo test --workspace` builds and runs these tests. It already builds and links the bridge's test harness today, which holds no test yet.
- **The cargo checks,** from `driving-simulator/`, as `PROGRESS.md:33` records them. Use `--no-fail-fast` because other lanes build in this tree, and sort any failure by file.

```sh
nix develop .. --command cargo fmt --manifest-path Cargo.toml --all -- --check
nix develop .. --command cargo test --workspace --no-fail-fast --manifest-path Cargo.toml
nix develop .. --command cargo clippy --workspace --all-targets --manifest-path Cargo.toml
```

### 3.9 Timings, pictures, the manifest and the other checks

- **Timings.**
  - The check prints the build time of part 5's one-metre street in both runs.
  - After the change, it also prints the time `rhythms` takes on two inputs: 10,000 lanes in 2,000 disconnected rings of five, and one chain of 10,000.
  - It fails if either takes over 2 s, which only a walk growing faster than its input would reach.
  - The handoff gives the figures with the command, the machine, its load and the date (rule 12).
- **The pictures.**
  - Run the screenshot run twice (README.md:190-196): before the first edit of `streets.gd`, and after the change. Save into `local/screenshots-T-2179-before` and `-after`.
  - Expect every marking to be the same except two spans, where the dashes move 2 m along travel:
    - the southbound lane line at x = −3.25, from z = −351.75 to −208.25;
    - the northbound lane line at x = 3.25, from z = −448.25 to −493.375.
  - 40 m walked before each cut is 4 m past six periods. That lies in a gap, so the next dash starts at 42 m instead of 40 m.
  - **Compared,** by name (`main.gd:1033-1089`):
    - `exercise-district-start.png` and `exercise-district-above.png`;
    - `exercise-district_route-start.png` and `exercise-district_route-above.png`;
    - `district-lights.png`, `district-stop-sign.png`, `district-signs.png`, `district-overview.png` and `district-map.png`;
    - `settings-draw-300.png`, `settings-draw-3000.png`, `district-route-driving.png` and the `view-*.png` pictures.
  - **What they can show.** The two above pictures frame the whole district, at about 0.65 m per pixel. So the windows carry the proof at the cuts, and the pictures guard the rest.
  - **Vehicles** may stand in other places between the two runs. They are not compared.
  - **Not used:** `game/tests/traffic_pictures.gd`. It waits for a moment of the traffic.
- **OK markers.**
  - Read each check's printed OK line (README.md:199).
  - For the screenshot run, read its log for script errors. The "after" run must save the same set of pictures as the "before" run.
- **The manifest.** At each capture, write to the session's handover folder the sha256 of:
  - every `.gd`, `.tscn` and `.rs` file under `game`, `crates/godot-bridge/src` and `crates/road-network/src`;
  - the district pack, `local/worlds/district.network`.

  Between the two captures, only `game/streets.gd` and `game/tests/street_drawing.gd` may differ. Any other difference voids the comparison by eye. The handoff then says so, and the windows remain the evidence.
- **Other checks:** run the drawing, district and paths checks (README.md:123-128, 148-152) in both runs.

## 4. Performance and security

- **When it runs:** once per world, in `StreetsView.build` (`main.gd:254-255`).
- **The cost of `rhythms`,** for n lanes, p points and e declared joins:
  - **reading:** 2n bridge calls, of which the n calls of `lane_centre` are made today; O(p + e) values copied;
  - **lengths:** p − n distances;
  - **lanes before:** e steps;
  - **origins and carrying:** each lane once and each join once, O(n + e);
  - **cycles:** each lane left is walked back at most once. Each cycle's lanes are listed once, and their points scanned twice, for the least point and for the restarts. That is O(n + p).
  - **several disconnected cycles:** each is found by the first walk that reaches it. No scan over the lanes left is repeated, so all cycles together cost O(n + p).
  - **the painter:** O(1) per side per lane. Ties compare centre lines point by point, and only for two lanes of one origin at the same distance.
  - **drawing:** unchanged, one rectangle per piece of a dash. Each segment adds one `restarts.has(i)`, over an array that is empty except on a ring's lanes.
  - **memory:** a few arrays of n numbers and points.
- **Total:** O(n + p + e), linear in the network's size. For the district, n = 47, p = 94 and e = 8.
- **The bridge:** `lane_next` costs O(d²) per lane, for d plain successors. In the district, d is at most 1.
- **Measured:** see 3.9. A linear walk on 10,000 lanes should take well under a second in GDScript.
- **Security:**
  - The drawing reads only the bridge's answers about the network that `Network::check` accepted when the pack was loaded.
  - `lane_next` refuses a lane out of range with an empty array.
  - Nothing new is read, written or sent.

## 5. The pages (the last step)

Edit these after T-2096's and T-2237's handoffs, or after asking the coordinator. Re-read each page first, since both tasks are editing them now. Every proposed sentence below has at most 35 words, and every paragraph at most 120.

1. **`docs/driving-simulator/sim-game/drive.md`, "The ground and the streets"** (lines 87-108 at 14:05Z).
   - In "They ask for the lanes and their lines, the areas, the stop lines, …" (94-95), add "the lanes joined to each lane's end" after "their lines".
   - Replace the paragraph "A line both lanes have alike is drawn once, from the lane with the lower number, …" (101-104) with these three paragraphs:
     - "A line two lanes share is drawn once. Going the same way, the lane on its right draws it. Going opposite ways, the lane whose rhythm begins farther south-west draws it, never the lane with the lower number. Where the two lanes have different lines, because one side may cross and the other not, each lane's own is drawn just inside it, side by side."
     - "A broken line is dashes of 3 m with gaps of 3 m. Its rhythm is the distance along lanes the network joins end to end. It goes on past a fork, and begins again where lanes merge, past a junction, and on a ring at its point where x + 0.618 z is least (x east, z south). So the same dashes are drawn, within 1 cm, however the lanes are cut or numbered, except in two shapes no network has yet."
     - "In the first, two lanes going opposite ways beside each other have rhythms that begin at the same point, as on a ring that runs beside itself. Cuts can then change which of them draws a stretch, unless one lies wholly nearer that point, as on a hairpin. In the second, a ring's side through that point runs within about half a degree of the line 31.7 degrees east of north. A cut on that side can then move the ring's start."
2. **`docs/driving-simulator/sim-game/README.md`.**
   - After the last behaviour of "The drive on screen" (40, at line 87), add: "41. A broken line keeps one rhythm along lanes joined end to end however the network cuts or numbers them, and a line two lanes share is painted once, chosen by geometry. <!-- T-2179 -->"
   - Rewrite the Known gaps bullet "A broken line's rhythm starts again at each lane's end, …" (220) as: "A broken line can still change with the cuts in two shapes no network has yet, described under the streets in [the drive](drive.md#the-ground-and-the-streets)." Its marker names the follow-up task once the owner files it.
3. **`docs/driving-simulator/sim-game/checks.md`.**
   - The `street_drawing.tscn` row (82) becomes: "A broken line is painted with the same dashes, within 1 cm, however a street's or a ring's lanes are cut or numbered. In the district its lines run on across their cuts. A line two lanes share is painted by one lane, and a line one side may cross shows each direction its own marking. No kerb crosses the entrance of a bay, and one runs behind it."
   - Add the two timings from 3.9 to "What the checks measured" (118), with the command, the machine and the date.
4. **`docs/driving-simulator/sim-world/README.md`.**
   - Remove the Known gaps bullet "A broken line's dashes restart at each lane's end, …" (273). The network keeps rule 13, and the drawing's two exceptions are recorded on the game's page.
   - Leave the Open work block (288 on), which the tracker writes.
   - Leave "How it is kept" (231-250), which lists the network's own tests.
5. **`docs/driving-simulator/system-model.md`, rule 13** (184-192).
   - Add to "Kept by": "the street drawing check (`game/tests/street_drawing.gd`), for the drawing: the same dashes, within 1 cm, however a street's or a ring's lanes are cut or numbered, and the district's lines across their cuts."
   - Narrow "Not kept yet" (191-192) to: "Not kept yet: the game's drawing of a broken line, in two shapes no network has yet ([the game's known gaps](sim-game/README.md#known-gaps)). The task that brings it is proposed in T-2179's handoff, for the owner to file."
   - Why narrowed, not removed: the code does not keep the rule in those two shapes, and the convention keeps such a case under "Not kept yet" (61-64).
   - Filing the task needs the owner's word. The line names it once it is filed.
6. **`driving-simulator/README.md:153-154`,** the check's comment: "# Without a screen: the streets' drawing. A broken line keeps the same dashes however a street's or a ring's lanes are cut or numbered, and the district's lines run on across their cuts. A shared line is painted once; no kerb crosses the entrances of parking bays, and one runs behind them. Prints STREET DRAWING OK or STREET DRAWING FAIL."
7. **Code comments:** the check's header (`street_drawing.gd:1-12`) lists its parts. For `streets.gd`, see 1.7.
8. **Left alone:** `driving-simulator/docs/architecture.md`, now a 33-line index of pages, and `PROGRESS.md:262-271`, which is slice 3's record.
9. **Then:**
   - run `project-tracker/track docs touch T-2179 tech <page>` for each changed page;
   - run the docs lint (`node --import tsx scripts/docs-lint.ts` in `project-tracker/`, inside `nix develop`);
   - run `project-tracker/track check`;
   - set `links.code` to `streets.gd`, the bridge's `lib.rs` and `streets.rs`;
   - set `links.tests` to `street_drawing.gd` and `streets.rs`.

## 6. What it does not do, and the risks

**What it does not do:**
- The simulation, the network, the generator and the data are unchanged. The bridge gains one read-only question.
- No line is drawn through a junction; lines still end at the lanes' ends.
- The training ground's lines stay as they are (`training_ground.gd:13-14`, 134-157). They come from the ground's own roads, not from the network's lanes.
- Dash and gap lengths, stop and give-way lines, zebras, bay outlines and kerbs are unchanged.
- **Two shapes are not covered.** No network has them yet: the generator makes no curves and no roundabouts (district-gen `lib.rs:9`).
  - Two lanes going opposite ways beside each other whose rhythms begin at one point, neither wholly nearer it: parts of one ring, two branches of one fork, or two lanes that begin at one point. Cuts can change which of them paints a stretch (2.3).
  - A ring whose side through its least point is within about 0.5° of level for the ring order: a cut on that side can move the ring's start (1.5, item 4).
- **One lane per side.** The network names one lane beside each side of a lane (road-network `lib.rs:56-64`, 332-359).
  - A lane whose neighbours change partway along it is painted by the one neighbour it names.
  - `cut_across` asks that lanes beside each other be cut at the same places (`transform.rs:39-40`), and the generator does so (`lanes.rs:208-211`).
- **Broken after solid.** A broken line after a solid one in the same rhythm goes on in that rhythm, without a whole dash first. No district rhythm has this: the solid stretch is always the last one before the signals (`lanes.rs:294`, 305-315).

**Risks:**
- **T-2237** is editing district-gen and the road network page now.
  - `run.sh:21-23` compiles district-gen for every game check, so a half-finished edit can stop the checks.
  - It keeps the district's widths, so that every recorded drive is unchanged (`project/tasks/T-2237.md:70`). The manifest checks that the pack stays the same between the two captures.
- **T-2096** is editing the game's pages now. The pages are the last step.
- **T-2249 and T-2250** may touch the bridge's `lib.rs` too. The build starts after both hand off.
- **Duplicated fixtures.** The Rust and GDScript fixtures repeat the same coordinates. Each names the other in a comment, and the GDScript check asserts its representative scenes itself.
- **The bridge's first tests.** They must never create a Godot type.
- **Derived window places.** Any change to `district.toml` would move them; the windows would then fail and say so.
- **Load.** Timings vary with the machine's load.
- **The system model.** The owner may want to see the narrowed "Not kept yet" line, and decide on the follow-up task.

## 7. Order, files and steps

- **Waits for:** T-2249 and T-2250 (in progress: traffic in sim-core). Both must be handed off with the tree compiling, and their traffic must be in place before the "before" pictures.
- **Others in the tree:**
  - T-2252 (in review) edits only `game/tests/rewind_finish.gd`.
  - T-2237 (in progress) edits district-gen and pages.
  - T-2096 (in progress) edits the game's pages.
- **Files this task edits:**
  - `driving-simulator/crates/godot-bridge/src/lib.rs` and `src/streets.rs`;
  - `driving-simulator/game/streets.gd` and `game/tests/street_drawing.gd`;
  - the six pages of section 5;
  - the task file and its work log.

  No new script, no manifest change, no lock file change.

**Steps.** The builder re-reads every cited line first, and compares each file's sha256 with the list below.
1. Continue the claim (by claude, since 12:22Z). Record the plan review's build verdict on the work log before the first edit.
2. Confirm that T-2249 and T-2250 are handed off and the tree compiles. Read T-2096's and T-2237's state with `project-tracker/track show`, and their files' hashes.
3. Write `lanes_after`, `lane_next` and their tests. Run the three cargo checks (3.8).
4. Baseline:
   - run the street drawing, drawing, district and paths checks on today's drawing, and confirm each prints OK;
   - write the manifest;
   - take the "before" pictures.
5. Write step A of the check (3.0). Run it and expect FAIL with exactly the parts listed. Log the FAIL line, the seed and the one-metre street's build time.
6. Change `streets.gd` (1.7, 2.2). Run the check until it prints OK. Then write step B and run again until OK.
7. Run drawing, district and paths. Take the "after" pictures. Compare the manifest and the pictures, and log both results.
8. Edit the pages (section 5). Run `track docs touch`, the docs lint and `track check`.
9. Write the three-part handoff, with the follow-up task proposed for the two shapes. Run Codex rounds at max, then set the status to review. Never approve or commit.

**Commands,** from `driving-simulator/`. Read each printed OK line: a scene that never ends exits 0 at `--quit-after` (README.md:199). Log names are this task's own, so another session can run the same check at once.

```sh
./run.sh --headless --log-file "$PWD/local/logs/T-2179-street_drawing.log" res://tests/street_drawing.tscn --quit-after 600
./run.sh --headless --log-file "$PWD/local/logs/T-2179-drawing.log" res://tests/drawing.tscn --quit-after 900
./run.sh --headless --log-file "$PWD/local/logs/T-2179-district.log" res://tests/district.tscn --quit-after 6000
./run.sh --headless --log-file "$PWD/local/logs/T-2179-paths.log" res://tests/paths.tscn --quit-after 60
./run.sh --resolution 1280x720 --log-file "$PWD/local/logs/T-2179-screenshots-before.log" -- --screenshots="$PWD/local/screenshots-T-2179-before"
./run.sh --resolution 1280x720 --log-file "$PWD/local/logs/T-2179-screenshots-after.log" -- --screenshots="$PWD/local/screenshots-T-2179-after"
```

**Files read, with their sha256** (2026-12-12, 14:04Z). Files marked "moving" changed while I read, or another task is editing them now.

```
570e8db4059d6b2aca21155379f2fc4b299e10ea62a91e801fa757299a2e8cfa  driving-simulator/game/streets.gd
9bb6415c5238af2092f658fe767fa3098215bb56bce502ce37ff4937dd4e41a4  driving-simulator/game/tests/street_drawing.gd
1f379ec7b5b856b8b82aed7b3e3d61e36dc9419426ca5c6eebee87f060472efd  driving-simulator/game/main.gd
441bb597f3b107ff35406a00ce56055d833a1ac860cf41381bfe7f8752639e1c  driving-simulator/game/training_ground.gd
a64d6d53cca530d72cf41b5e188ce301560f5cfe89acb836a73fe11efd00806a  driving-simulator/game/tests/traffic_pictures.gd
c955e1c75c8d6ba5705ecd0da1f0535d138644f6608367c1bb3297213e1b64e9  driving-simulator/data/modes/modes.csv
34eae3c00b08be080c41688bdc68b509160961946bd7d67ae8b3639726715ac7  driving-simulator/crates/godot-bridge/src/lib.rs
d1fb2d9a1b4923b4c8193339550d1bc43281bd640b2a88391f1a8e805a0bfd14  driving-simulator/crates/godot-bridge/src/streets.rs
3082db997692092604cbbb2a98ae4e2252053e78a6ccff01f2d16327af063e33  driving-simulator/crates/godot-bridge/Cargo.toml
e6bd34d71d859b97efab6cd2c872851cab2301b05ba47112ba6a2e486a3d66b3  driving-simulator/Cargo.toml
1d4c39c35a289de0c1e81a79e603fca7290ee6586931a5cfbadfb371bc4d58b1  driving-simulator/Cargo.lock
3bae1ff4f967fce75fb2b1840c33922073f268246ad42c6a76357fd9934541b9  driving-simulator/crates/road-network/src/lib.rs
5aa3056ae6bdd025e8ad9b78a61a9b703df538c6d1fa085974156cb399902bbf  driving-simulator/crates/road-network/src/locate.rs
b58b53b5b10b741dc2da4160a2ae7e06487f9583c9c2482fcada0d6c1df28248  driving-simulator/crates/road-network/src/transform.rs
7a18f45c2e6abc0a66a7f745fe09cc51d1baad6725e783a43df8e6ea553425b6  driving-simulator/crates/sim-core/src/street_tests.rs
9acdea7c0f9824ffb6427c3ef5a5a7dae520db83542e33ed9a8cbb3ceaede98f  driving-simulator/crates/sim-core/src/lib.rs
9712426fc0e0465dd19e059b72ca289bfdbd56739ff0ec5b66d311972960701c  driving-simulator/crates/sim-core/build.rs
3d57a63ee21dd9b27c9dcf30be132d303cf4cabca9d956bcf8965023edbd2454  driving-simulator/crates/district-gen/src/lanes.rs   (moving: T-2237)
1799a9fe48018329a2e547f7164990b3ff4d45be75072731fa0a97a20bd91dd1  driving-simulator/crates/district-gen/src/lib.rs   (moving: T-2237)
2e5521fa3babe588302d490a9af9e196e851d55d6cd9c77927fbbf25bfbe2d2c  driving-simulator/crates/district-gen/src/tests.rs   (moving: T-2237)
d08c38cf4c5020dbd4225afda019be368e560867dd21c7d5f38fc545e28ce568  driving-simulator/crates/district-gen/src/extras.rs   (moving: T-2237)
b2143cf3cb958361c6eeb69a8f4080e93781ac2e04f23a395bf1ff36ef8497ce  driving-simulator/data/worlds/district.toml
5a7e9d69b174c163d0e8457e256017a7579b99bd02ab752b0a691581a9ea3b39  driving-simulator/run.sh
62498e80b0777bc7130bc127e898dec7c4ff21d9508dce7c31845688f12a9e87  driving-simulator/README.md
4a14f7c51b8364cc9979c59befcab0786be90075358820bbd034893535939347  driving-simulator/PROGRESS.md
6e8f3e8dbf3788c33d134afe0d943f9ab01678de1f32700049690d1fdaa99f15  driving-simulator/docs/architecture.md
e72f5d7373e0dd4aa5c37036dbb59a93e5623d31e766f017cefd6bfcb57f1915  docs/driving-simulator/system-model.md
8d340d15bfc1dc7ede8c7883035b9ffff3f614635dc85478650afa985da10896  docs/driving-simulator/modules.md
55f7bae16c142b671d7164f2623625f1d1fa0c206a5e2c1226631dbab7daeeb5  docs/driving-simulator/sim-world/README.md   (moving: T-2237)
a381d2ce1b7552cba5055ffda30aa51a2b2a1b5268a90b01f6cdd845bb990db3  docs/driving-simulator/sim-game/README.md   (moving: T-2096)
52b70d5c27d80ac6ac21959d43e62583dc647116d613ce7c94fa4cfd5be66d7c  docs/driving-simulator/sim-game/drive.md   (moving: T-2096)
dbc048ab4287bec9f18a5678865333a4bd85fa261ab0a92de63317906b90978c  docs/driving-simulator/sim-game/checks.md   (moving: T-2096)
eb19da933df6ddd519217407bd712af11dce5603f29843607c98615c9774f1a3  project/tasks/T-2179.md
51e51ec618d11206436316b1814b995ef96c321c1b00356c4aebaac371549af3  project/work/T-2179.md
67147ab1e265b9dfe2ddf03d5eb822d4c28aea710ecd393260b88c676ce05a8f  project/tasks/T-2096.md   (moving)
e157b67a96e604d81a1062660f90f43b97be0d50617b3d6e4afbdd6097de1a0c  project/tasks/T-2237.md   (moving)
0b7f75271ac8ab4cc29a6678a4ddf668ede021ffb32ff0adc16ff2540462edea  project/decisions/D-0160.md
5b0a26005972ded5edf0bc3fa63d873a5606a0a218d68a1ad060f0ec82b9c745  project/reviews/T-2179/plan-1.md
5c560aa5538cd379902f139a739f8c7384e85f5c9516a23fa1bdc09d5dc8426f  project/reviews/T-2179/plan-1.answer.json
2a9821c2df0e7b6cf3052f787aee10c12e6740c9d1c626934a8ca080dc577f64  .git/claude-handover-2026-12-06/sim-extra/T-2179/opus-brief-1.md
153c917f8c2052bd86d77cd40ba03a24152781569981579bc87d4026cc3d9241  .git/claude-handover-2026-12-06/sim-extra/pages/sim-world/ledger.md
```
