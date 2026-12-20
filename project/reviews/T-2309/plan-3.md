# T-2309 plan 3

## What changed from plan 2

I retain the separate stored representation, format 3 and the load-time fold in [T-2310]. This revision answers `project/reviews/T-2309/plan-2.answer.json:283–308`, including the five disagreements below.

| # | Change |
|---|---|
| 1 | Bound every distance walk by the graph or the route visits, even when adding a positive length makes no floating-point progress. Specify empty and cyclic traffic results. |
| 2 | Prepare geometric directions independently of rounded station differences. Project into the authoritative station interval and return exact authored endpoints. Preserve the existing width-boundary answers. |
| 3 | Extend geometric selection to the fault engine's `judge_passage`, with a seeded comparison of actual faults. Detect unresolved original ownership before driving. |
| 4 | Validate shared forward coverage for lateral route visits, including both endpoint clips. Draw the move within that coverage and end at the actual route end. |
| 5 | Specify the sample calculation through its final `f32` rounding. Pin the complete station sets and the coincident cut at 251 m. |

Also added the cutter's physical-intersection evidence across serialization, the shifted stop-line return, deterministic stroke geometry for tied reciprocal centres, the omitted migration sites, executable reproductions before the fold, two genuine long-route boundaries, a player-present benchmark and the complete documentation and review gates. Both incorrect generator hashes are corrected.

The earlier record is `project/reviews/T-2309/plan-1.md:53–105,167–194`, `plan-1.answer.json:265–292` and `plan-2.md:1–532`. The handover and archived copies of plan 2 are identical.

## 1. Still needed

**Still needed, with part of the test infrastructure delivered.** [T-2309] is a medium-sized design task, in progress, with technical documentation pending and no linked spec (`project/tasks/T-2309.md:6–30,60–67`). Its work log contains no `build` verdict (`project/work/T-2309.md:5–12`).

Throughout this plan, `D` means `driving-simulator/`, `RN`, `DG`, `SC` and `GB` mean the `src/` directories of its `road-network`, `district-gen`, `sim-core` and `godot-bridge` crates. `SS` means `D/crates/sim-server/` and `G` means `D/game/`.

- `RN/lib.rs:49–90,112–121,252–279` stores independent lane and connector centres without original-line correspondence.
- [T-2328] fixed grouped cutting. `RN/transform.rs:96–108,204–359,513–527` retains physical intersections and interior vertices, checks materialized lengths, accepts whole rows of corresponding cuts and pairs opposing neighbours in reverse order. The earlier near-vertex deletion rule is gone. The handoff records the passing district and quiet-route regressions (`project/work/T-2328.md:11–14`).
- Correspondence is still temporary. `RN/transform.rs:35–201` materializes independent lane geometry and rewrites routes locally. `:9–33` densifies both kinds of centre.
- `RN/locate.rs:58–74,267–369,373–513` still measures individual lines, finalizes reach at first visit and retains index-dependent ties. `SC/traffic.rs:1391–1432,1988–2019` contains unbounded plain-successor walks. `G/streets.gd:62–84,178–203` chooses the lower lane number and restarts the marking rhythm.

[D-0184], `project/decisions/D-0184.md:30,38–44`, and [T-2308], `project/tasks/T-2308.md:65–68`, require the common coordinate and eventual exact agreement. The [system model], lines 190–216, keeps the whole-line, single-walk, ownership and canonical-description rules.

**Read-only baseline, 2026-12-13.** I ran the existing binaries. All 23 road-network tests, 25 district-generator tests and 17 selected simulation tests passed, including the expected bend panic. All 38 recorded drives passed `--check`, covering 86,725 tick rows. I independently checked the local district's format 2 header, 12,598 bytes, FNV-1a `c8d40bfd0edbb880`, 47 lanes and 62 connectors, and decoded the relevant original centres and references.

I reproduced the 28 connector endpoints classified as past their ends, connector 16's station discrepancy, cut 237's unequal reconstructed endpoints and the ten misplaced integer samples on A. These are arithmetic reproductions against the existing data. The binaries establish a baseline only. I made no checkout changes, ran no build or Godot check and used no network.

## 2. Exactly what each task lands

| Task | Deliverable |
|---|---|
| [T-2309] | Reviewed mapping and rollout contract, executable independent reference and captured results, technical pages, rule 13 gap list and links to the city and pilot work. |
| [T-2310] | Rust storage and checked preparation types, station and segment arrays, transform migration, versioned pack and fold, generator and caller migration, regenerated district, validation and compatibility tests. |
| [T-2311] | Whole-line queries, geometric selection, bounded walks, route progression and drawing coordinates, traffic consumers, fault and structural regressions, cost measurements and the pilot's coordinate fixtures. |
| [T-2312] | Shared marking records and phase, bridge getters, renderer and rendered checks. |

This design build adds `project/reviews/T-2309/mapping_evidence.py` and its captured `mapping_evidence.txt`. The standard-library program uses repository-relative inputs, explicit reference records and arithmetic, independent expected results, malformed variants and operation counts. It imports no production implementation. Preserve the earlier scripts as historical evidence without depending on their private paths.

No production Rust types, pack bytes, game scripts, movement state or production test edits land in [T-2309]. The types below are the implementation contract. No separate spec is needed for this child.

A separate run of `project-tracker/bin/plan-review T-2309 --plan <file>` archives the round (`project-tracker/bin/plan-review:2–8,50–68`). Record the actual `build` verdict in the work log before the first implementation edit. Repeat for every implementation child. A `revise` verdict requires another plan.

## 3. Boundaries under [D-0098]

The design follows `project/decisions/D-0098.md:26–35`, [D-0184] and the [module contracts], lines 112–143,182–220.

| Owner | Owns and consumes | Replacement obligation |
|---|---|---|
| `road-network` | `Network`, `Link`, stored records, validated correspondence, physical geometry, `RoadMap`, connectivity, signals and marking facts. Add `RN/lines.rs` under the single-file module exception. | Same accepted and refused inputs, station arithmetic, physical ownership, query order and read-only geometry. |
| `district-gen` | Canonical descriptions and authored geometry. Uses road-network's preparation, route validation and writer. | Produce equivalent checked original lines and deterministic packs. |
| `sim-core` | `Location`, `RoutePlan`, route progression, faults, traffic decisions and saved state. `TrafficMap` consumes `RoadMap`, profile, `TrafficConfig` and `DT`. | Preserve fixed-step decisions, keyed choices, one starting snapshot, priority and restore invariants. |
| `sim-server` | Checked world loading, recording, replay and timeline operations. | Preserve world and build safeguards, input ordering and timeline behaviour. |
| `godot-bridge` and game | Bridge converts Rust drawing facts to Godot types. Game builds meshes and displays answers. | Same layout, marking phase, route answers and drawing workload without deciding driving or faults. |

Keep `traffic_data` independent. Road-network knows no simulation step, driver, snapshot or Godot type. Preserve the module isolation tests and measure the affected modules against the repository's size guidelines.

**Migration and blast radius.** Regenerate local world packs and current-build test recordings. Build-bound snapshots and replays reject incompatible builds. A different persisted mapping requires another explicit pack migration. The affected behaviour includes matching, route display, faults, entry, priority, braking, labels and marking meshes. No database or simulation protocol migration is proposed.

## 4. Authoritative geometry and storage

### 4.1 Types and equivalence

An authored lane or connector is one oriented original line, identified by its existing tagged `Link`. Preserve every authored vertex in order, including repeated nonconsecutive vertices. Genuine changes of marking, limit, street, kind, neighbour or connectivity remain original boundaries.

[T-2310] introduces the following contract.

| Type | Meaning |
|---|---|
| `PieceId(u32)` | Stored lane-piece identity, distinct from `LaneId`. |
| `Span { owner, from, to }` | Original lane and increasing `f32` station endpoints. |
| `PathSpan { from, to }` | Corresponding interval nested under an original connector. |
| `Samples` | Ordered additional stations per original line, separate from authored vertices. |
| `Visit` | Original link, covered interval references and its transition to the following visit. |
| `Stored` | Private wire records with checked construction and read-only inspection. |
| `PreparedLine` | Original stations and segment geometry computed together. |
| `Checked` | Folded network, prepared lines, validated interval index, route ranges and verified world fingerprint. |
| `Owner::Start`, `Owner::End` | The two boundary conventions. |

Store a lane centre once and exactly one lane-facts record per span. The facts record has typed piece references, current lane attributes and no second centre. Connectors retain their centre, control, turn, width, junction and logical identity. They reference endpoint pieces and carry ordered intervals and samples.

There is no public intermediate `Network` with empty centres. Unchecked wire records, their indexing and the fold remain private.

Two subdivisions are equivalent when their supplied correspondence identifies the same directed authored vertices, attributes, normalized sides, real edges, controls, junctions, signs, zones, bays, crossings, road areas, route visits and global route stations. Ordered data keeps its order. Only artificial intervals, corresponding samples and their references differ.

Test three distinct classes.

1. Repartition and renumber pieces while preserving original records.
2. Renumber originals by a supplied bijection, remapping every reference and preserving meaningful order. Compare physical identities.
3. Independently authored geometry, including independently authored dense curves. It remains valid when checked, without a subdivision-equivalence guarantee.

Construct the expected original records independently. Check stored facts and coverage against them, then compare `postcard::to_stdvec(&folded_network)` to the serialized expected `Network`, after crossing normalization. Compare station arrays and physical answers independently. Mutating a marking, dropping a route visit or losing a vertex must fail even when two folds agree.

### 4.2 One station calculation

Use the accumulation order of `RN/locate.rs:61–73,554–557` for lanes and connectors.

```text
s[0] = +0
dx = x[i+1] - x[i]
dz = z[i+1] - z[i]
d = sqrt(dx*dx + dz*dz)
s[i+1] = s[i] + d
```

Round each operation to `f32`, in vertex order, without reassociation or fused multiply-add. Never sum artificial piece lengths to recover an original length.

Require at least two finite original points, finite differences, squares, sum, distance and cumulative stations, and `s[i+1] > s[i]`. Name the owner and segment on refusal. Check derived geometric arithmetic as well.

Reject independently on both kinds of line, directly and through correctly fingerprinted packs:

- `(0,0),(1024,0),(1024,0.00005),(1024,1)` gives `0,1024,1024,1025`.
- A first horizontal segment of `1e−23` has zero squared length in `f32`.
- Opposite extreme finite coordinates overflow a difference or square.

Today's finite-point checks at `RN/lib.rs:299–304,361–369` do not cover these cases.

`Network::check` and the stored checker share original-line and route validation. The direct constructor uses an identity subdivision. The checked loading path prepares stations once, validates against them, folds and transfers the arrays into `RoadMap` (`RN/locate.rs:37–74,140–180`). Avoid a checking pass that calculates and discards the arrays.

Expose `vertex_stations(Link) -> &[f32]`, interval lookup and local conversions alongside the existing map queries. Retain the compact interval index for inspection. Discard construction scratch. No correspondence reconstruction occurs during a tick.

### 4.3 Direction, projection and endpoints

A rounded station difference is unsuitable as a geometric divisor. Replace that use at `RN/locate.rs:197–211,443–513` and `RN/transform.rs:479–503`.

For each authored segment `A→B`, prepare the following from the original stored coordinates.

- Promote coordinates before subtraction. Compute `e=B−A`, `g²=e·e`, `g=sqrt(g²)` in `f64`, and `u=round32(e/g)` component by component. Retain the quantities needed for projection.
- Classify a query `P` using the signs of `(P−A)·e` and `(P−B)·e` in `f64`. Exact endpoint hits return the stored point and its stored station. A geometric endpoint flag remains independent of station rounding.
- In the interior, compute `t=clamp(((P−A)·e)/g²,0,1)` in `f64`. Return `round32(f64(s0)+(f64(s1)−f64(s0))*t)`.
- For the signed offset preserve the current `f32` residual calculation. Use the prepared unit vector, `along=dot32(P−A,u)`, and `Q=A+u*clamp(along,0,round32(g))` with separate `f32` operations. At a geometric endpoint use `A` or `B` directly. Compute `distance32(P,Q)` and the existing signed cross-product test. Pin the two width examples in section 7.
- `point_at` returns an authored vertex exactly on a station hit. In the interior interpolate by the fraction of the authoritative station interval, preserving `RN/locate.rs:205–210`'s `f32` interpolation order. Return the prepared geometric tangent. At an interior vertex retain the incoming tangent convention for `point_at`.

`Past::Start` and `Past::End` use geometric comparisons, with equality at the end assigned to the next plain lane where joined. Keep the outside-bend bisector, the shared-vertex bisector and signed-side rules (`RN/locate.rs:410–513`). Use the prepared directions in those rules. Repeated occurrences of a coordinate retain their distinct stations.

**Independent endpoint evidence.** On `(0,0)→(1024,0)→(1024,0.1)`, the final station is `1024.0999755859375`. The final station difference is `0.0999755859375`. Today's tangent magnitude is `1.0002442598342896`. Require tangent `(0,1)`, the exact stored final point and station, zero offset and no past-end result on the unjoined line. Check just before and after, joined and unjoined, on lanes and connectors.

Test every district vertex and endpoint by occurrence. The existing arithmetic puts 28 connector endpoints past their ends. Connector 16 returns `15.925371170043945` at its own endpoint instead of `15.925372123718262`. Require the latter. Distinguish testing a segment occurrence from the whole-line winner at a repeated coordinate.

Exercise the priority thresholds at `SC/traffic_map.rs:140–193`. For example, with equal controls, right-hand driving, arriving directions `(0,1)` and normalized `(0.6999,0.71424085)`, the crossing predicate stays below `0.7`. The erroneous scaled first direction crosses the threshold. Include equality and both sides of the crossing and oncoming predicates.

### 4.4 Interval ownership and conversion

For `[a,b]` on an original of length `L`:

- A forward position or start uses `[a,b)`, with `L` on the last piece.
- An end uses `(a,b]`, with zero on the first piece.
- Local distance is `s−a`. Its inverse is `a+local`, returning the stored endpoints directly at either end. Require finite in-range inputs.
- Keep `s` authoritative. Never base a driving comparison on an interior local round trip.

For example, `a=6.224050521850586`, `s=49.78693771362305` gives local `43.562889099121094` and reconstructed `49.78694152832031` in `f32`. The difference is real. It grants no decision tolerance.

### 4.5 Validation before folding

Validate each invariant before discarding the records it concerns.

1. **Shape and references.** Require representable counts, exactly one lane record per span, complete owner, connector and sample tables, and range checks before every dereference. Cover both link directions, sides, routes and nested references.
2. **Coverage.** Find one first piece per original. Walk its internal successor chain once. Require finite `0 ≤ from < to ≤ L`, exact adjacency, inverse predecessor, the same owner, exactly the required internal edges and every piece visited once. Last `to=L`. Reject gaps, overlaps, omitted owners, orphans, branches, reversed intervals and artificial cycles. A declared external last-to-first road link is legal. Check connector spans in supplied order.
3. **Facts.** Require equal width, road kind, optional limit, street, no-entry and both complete normalized `Side` values throughout each chain. Include the marking and `Kerb`, `Median` or neighbouring owner with `same_direction`. Preserve reciprocal original neighbours and allow different facing markings (`RN/lib.rs:333–359`). Validate paired-piece correspondence wherever supplied. Explicit line-wide neighbour references permit unequal piece counts.
4. **Connectivity.** Real edges leave last pieces and arrive at first pieces. Connector endpoints and stop lines name the corresponding endpoint pieces. Signs, crossings and bays reference valid owners. Normalize crossing membership by first occurrence of each owner. Retain whole-network alignment, control, conflict, signal, crossing and distance checks (`RN/lib.rs:432–461,519–689,736–741`).
5. **Samples.** Require finite, ordered stations on their original. Represent duplicate vertex, cut and sample roles at one station once. No sample changes the original centre.
6. **Routes.** Check section 4.6 in stored form, then check the normalized network and its original route contract.

The fold moves centres into one `Lane` per original, restores real edges in authored order, normalizes references and drops artificial edges. It uses no similarity search.

Run one malformed mutation per condition through the direct checker where applicable, the stored checker and the decoder with a recomputed valid fingerprint. Include unequal vectors, invalid indices in each chain direction, changed `Kerb`/`Median`, incorrect endpoint pieces, a hidden attribute change and a lost actual edge. Errors identify the record and failed condition.

### 4.6 Routes and lateral coverage

`RN/lib.rs:499–510,690–733` currently accepts more than the generator intends. Use a single route validator for generated, direct and decoded records.

Require a nonempty route whose first **and** last links are lanes, with finite start and end stations in their respective closed ranges. A one-visit route requires `end_s > start_s`. This is a new whole-line restriction.

Persist ordered visits with their original owners and first/last covered pieces, retaining global `start_s` and `end_s`. Check any expanded references against the exact consecutive cover before collapsing them. A visit beginning or ending exactly at its owner's outer boundary can retain the endpoint owner without manufacturing travel distance.

Classify transitions once:

- A declared end link takes precedence, including a real return to the same lane. Validate the real endpoint pieces.
- A connector must have the stated incoming and outgoing original.
- A lateral transition joins distinct reciprocal, same-direction lanes on a shared longitudinal stretch. Check every crossed side in the direction of the move. A solid departure-facing marking forbids it.

**Proof of a shared stretch.** The current generator supplies straight axis-aligned lanes with corresponding stretch ends (`DG/lib.rs:2,55`, `DG/lanes.rs:279–344`). For this domain validate a common directed longitudinal axis, matching longitudinal endpoints and increasing station correspondence across every crossed lane. Derive a common coordinate `u` from those endpoints. Validate a direct authored equivalent by the same geometry rule. More general geometry needs an explicit validated monotone correspondence with common physical cross-sections. In its absence refuse the lateral route by name. Do not refuse an otherwise valid road simply because its neighbouring lane has different coverage.

Intersect the shared coverage with the first visit's start, final visit's end, and the forward limits imposed by preceding and following real transitions. Reserve a forward window of at least `MOVE_OVER_M=20` for each lateral move, in route order, with no overlapping or backwards windows. For consecutive moves on one common stretch require the combined room. Use the latest eligible stretch as the generator does (`DG/extras.rs:611–719`). Use the prepared station calculation at **both** `:576–586` and `:680–691`. Bound generator continuation searches by visited lanes.

For a single move on `[lo,hi]`, use `[max(lo,hi−30), max(lo,hi−30)+20]` for drawing after the room check. Preserve the existing 30-to-10 placement when room permits. For consecutive moves reserve successive 20 m windows ending with up to 10 m of remaining travel. These are drawing ranges, not additional authored route links.

**Worked lateral case.** Two parallel 60 m lanes have cuts at `20,40` and `25`. Start at A10 and finish at B50. The respective stored candidate covers intersect `[10,60]` and `[0,50]`. Their shared forward coverage is `[10,50]`, the move is `[20,40]`, the distance to the end is 40 m and the overlay ends at **B50**. The first lane contributes three covered pieces, the second two. Preserve two logical visits.

Reject A30→B10, equal endpoints, less than 20 m shared room, a prohibited crossing, mismatched longitudinal coverage and impossible chained moves. Test all three construction paths, both transform orders and exact cut ownership.

`SC/route.rs:76–225,257–392` consumes validated transition kinds and ranges. Replace the `beside_or_same` inference in `changes_lane`, independent distance accumulation, `shorten` and the unbounded `along_back` walk. Clip the ordered route visits, borrow original vertex stations, and use `point_at` for both clipped endpoints. Always respect the final clip after moving across. Work is bounded by the visits and points emitted. Preserve forward progress, the two-junction lookahead, reversal within the last leg and actual finish-zone rules.

Retain `[R,R]` as two visits on a declared self-return. This proves representation and validation. Scored lap progression requires separate semantics because `advance` currently matches the first occurrence (`SC/route.rs:110–130`).

## 5. Worked geometry and transforms

### 5.1 Lane and junction path

Use a complete fixture with reciprocal real edges, a valid junction, an adjoining lane and a crossing.

| Original | Ordered points | Stations | Facts |
|---|---|---|---|
| A | `(0,0)→(800,600)` | `0,1000` | 50 km/h, broken boundary |
| B | `(800,600)→(800,700)` | `0,100` | 30 km/h, solid boundary |
| J | `(800,700)→(800,703)→(804,706)` | `0,3,8` | Left turn from B to C |
| C | `(804,706)→(904,706)` | `0,100` | Departure |

The route `[A,B,J,C]` starts at A20 and ends at C50. The turn is `1000−20+100 = 1080 m` ahead, excluding J (`SC/route.rs:203–225`).

**A.** A perpendicular cut extending 12 m either way at `(296,222)` gives station 370. The two intervals are `[0,370]`, `[370,1000]`. Only the second owns the real successor B. At 370.5 local distance is 0.5 on the second and returns 370.5. At 370 the start owner is the second and end owner the first.

Using the current cutter's point interpolation, the second cut through `point_at(370.25)` has endpoints `(303.3999938964844,212.54998779296875)` and `(288.9999694824219,231.75)`. Its station is `370.2499694824219`. The earlier all-`f32` intersection gave `370.2500305175781`. Preserve both as identified arithmetic fixtures. The default 0.5 m minimum cannot retain both close cuts. Use 0.1 m to retain both.

**J.** Cut at `(800,703)` and across `x=802` at `(802,704.5)`. Require `[0,3]`, `[3,5.5]`, `[5.5,8]`. Repetition changes nothing. The authored vertex at 3 remains once in the centre. J4 has local 1 on the middle interval, J6 local 0.5 on the last. Apply both ownership rules at 3 and 5.5. J0 and J8 belong to the outermost intervals.

Projection of `(802,704.5)` gives J5.5 and zero offset. `point_at(J,4)` gives `(800.7999877929688,703.5999755859375)`. J occurs once in `paths_ahead` at 1080 m. Its beginning, midpoint and end give radius approximately `5.5402648349182755 m` and curve speed `3.328742956408102 m/s` with lateral acceleration 2 (`SC/traffic_map.rs:340–364`, `D/data/traffic/default.toml:52`). Compare independently calculated bits and actual turn guidance.

A and B remain distinct. A mid-piece invented limit or marking change fails validation. An explicit one-lane subdivision preserves its original neighbour. A crossing referencing several pieces normalizes to its original membership.

### 5.2 Exact densification

For each authored segment use `d` from the fixed `f32` geometric-length calculation. Preflight a positive finite `step`, the division, representable integer count, total output and allocation budget.

```text
n = max(1, ceil(f64(d) / f64(step)))
for k = 1 .. n-1:
    delta = f64(s1) - f64(s0)
    product = delta * f64(k)
    sample = round32(f64(s0) + product / f64(n))
```

Require exact integer conversion into `f64`, separate displayed operations and one final `f32` conversion. Return authored endpoints directly. Reject an unrepresentable requested sampling where generated interiors collapse onto each other or an endpoint. Union exact existing station roles. Distinct representable stations one ULP apart remain distinct.

A at 1 m must have exactly the additional stations `1…999`. Today `f32(k/n)*1000` misses the integers `127,251,253,254,502,503,506,507,508,511`.

At 251 the old result is `250.99998474121094`. Cut from `(208,141)` to `(193.60000610351562,160.20001220703125)`. The rounded intersection is `(200.8000030517578,150.60000610351562)` and station **251**. The new union has one station at 251 carrying both roles. The same applies to 370. Retaining the close cut adds exactly `370.2499694824219` beyond the integer grid.

J at 1 m has original stations `0,3,8`, additional samples `1,2,4,5,6,7` and cut roles at `3,5.5`. Its ordered union is `0,1,2,3,4,5,5.5,6,7,8`.

Compare cut then densify, densify then cut, repeated operations and permuted input cuts. Assert complete station sets, original vertices, role flags, intervals and owners on both originals. No transform measures samples as authored geometry.

### 5.3 Grouped cuts and physical correspondence

Retain `RN/transform.rs:204–359,365–400,465–527`'s group orientation, repeated-visit matching, skew-cut rejection, raw intersections and actual materialized minimum checks. Operate on authored segments.

- Compute the intersection in `f64`, narrow the physical point once, and use the existing `f32` distance from the segment start for its cut station. Snap an actual vertex hit to its authored station. A rounded interior hit that cannot be represented strictly inside its intended interval is ineligible for that cutter row.
- Accept a row only when it crosses every member compatibly and both resulting materialized lengths and station differences meet the requested minimum on each member. Retain strictly interior authored vertices.
- Pair piece `k` with `k`, or `n−1−k` in the opposite direction. A tied choice of group orientation must give the same physical partition under renumbering. Exercise tied roots with reversed correspondence. Where the candidate order cannot be established consistently, drop the incompatible rows as a group.
- Explicit ordered subdivisions have no cutter minimum. A one-ULP interval can be legal even if its interpolated endpoints round to the same point.

**Preserve the raw intersection separately.** An accepted grouped cut carries a compact witness in the stored mapping. Record the cutter segment once per accepted row, and each member's original owner, authored segment index and corresponding boundary ordinal. At checked load, re-evaluate the indexed segment intersection, verify its station, membership, direction, inverse pairing and order against the stored intervals. Expose the resulting raw endpoint through the checked stored view for the physical checks. No independent piece centre is stored. The driving geometry remains the authored centre.

This requires one indexed intersection per supplied hit. Check the materialized spans with an ordered vertex cursor. No search across all segments for each stored hit.

In `DG/tests.rs:509–557`, seed `0x5EED_2280`, 240 cuts, cut 237 crosses lanes 37 and 38 at `x=−51.99472427368164`. Their stations are `89.75527954101562` and `40.49472427368164`. Reconstructing from stations gives `−51.994720458984375` and `−51.99472427368164`. Require the **raw** x coordinate on both lanes before and after decoding. Mutate a witness, ordinal and segment independently and require refusal.

**Batching.** The editing operation owns its complete requested cut set, including rejected candidates, and one common minimum. Recompute from the deduplicated union in canonical order. This gives batching independence within that operation. Serialization retains accepted rows and coverage. It makes no claim to recover rejected requests. Subsequent subdivision of a loaded partition preserves existing boundaries. Reoptimizing the entire partition requires the original request set.

Retain seed 39 and the skew case (`RN/tests.rs:626–713`), all twelve seeds starting `0x5EED_2280` in steps of two, counts 60/240/600, both orders, and the complete 600-cut quiet route. Test raw ends, actual minima, reciprocal piece references and original folded records separately.

### 5.4 Repeated-vertex cycle

Use [T-2312]'s ring (`project/tasks/T-2312.md:69`).

| Original | Vertices | Length | Raw intersection stations |
|---|---|---:|---|
| L1 | `(0,0),(15,−8),(15,0)` | 25 | `0.0000566666640` |
| L2 | `(15,0),(0,0),(15,8)` | 32 | `14.999950408935547`, `15.000056266784668` |
| L3 | `(15,8),(0,8),(0,0)` | 23 | none |

Cut across `x=0.00005`, `z=−1…1`. At the default 0.5 m minimum only the first L2 hit survives. At `0.00001 m` all three survive. L2's tiny interval retains its authored vertex at station 15. Test both minima, repeated cuts, added samples and permutations.

With the query rounded to `f32`, `(1.5,0.8)` projects to L2 at `16.700000762939453`, offset zero. Preserve the historical phase change from 1.7 to 5.69991 m as the failing evidence. Section 9's whole-cycle origin gives phase approximately `1.700000763 m` and **paint** in every variant.

## 6. Pack, migration and compatibility

[T-2310], `project/tasks/T-2310.md:63–67`, owns the first production change.

### 6.1 Format 3

Replace format 2 at `RN/pack.rs:9–12,36–75`. Retain `DNET`, a `u16` format version and FNV-1a 64 over the entire serialized `Stored` body. Include mapping, witnesses, samples, route correspondence and original geometry.

`pack(&Stored)` accepts checked construction. `unpack` verifies magic, format, length, fingerprint and complete consumption of envelope and body, validates private records, then consumes the checked result into a drivable map. Provide a checked stored/drawing path for inspection before the driving-ambiguity gate.

Test old format, damaged payload, wrong magic, truncation, outer trailing bytes, inner trailing bytes with a valid fingerprint and incompatible mappings separately.

Direct construction uses the same canonical identity subdivision and fingerprint as generation. Loaded maps retain the verified stored fingerprint. Changing only a boundary can change that fingerprint while preserving every driving answer.

`DG/lib.rs:180–215` retains canonicalization. `DG/lanes.rs:208–251,279–344` retains real stretch boundaries. Route construction uses shared prepared lengths including `DG/extras.rs:495–520,576–608,680–691`. The CLI prints the actual stored fingerprint (`DG/main.rs:13–33`).

Regenerate the district from `D/data/worlds/district.toml:35–44,152–158`. Record before and after versions, sizes, fingerprints and counts. Require byte-identical packs for shuffled equivalent descriptions and equivalent width declarations (`DG/tests.rs:704–735,1143–1159`). Exercise a generated road with a genuine limit transition authored before artificial subdivision. The current description has one speed per street.

### 6.2 Migration inventory

Before changing the transform or pack API, search all callers again. The current migration includes the following.

| Files and lines | Required evidence |
|---|---|
| `RN/tests.rs:182–203,626–713,869–926,1048–1115` | Round-trip checked storage, physical correspondence, bend and ring. Move additional lane counts to storage. |
| `RN/tests.rs:715–841` | Duplicate stop lines, reversed and misaligned ends, rotated crossing, two crossing references before fold, shifted paint. Mutate checked test inputs at the appropriate layer. |
| `DG/tests.rs:244–245,418–469,509–557,566–695,704–735,1153–1158` | Legal lateral moves, raw cutter results, original geometry, complete query comparisons and canonical bytes. |
| `SS/tests/scenarios.rs:42–47,457–589`, `SS/tests/traffic_choice.rs:24–28`, `SS/examples/contact_replay.rs:17–21` | Migrate every pack writer and preserve existing scenario inputs. |
| `SS/examples/route_display.rs:31–48,180–196`, `G/tests/route_display_queries.gd:184–196,707–727` | Manifest counts loaded logical visits. Retain the 600-cut pack. Add a genuinely long authored route to retain the workload independently. |
| `SC/route.rs:438–525,527–568` | Author the fork at `z=29`, 31 m along its approach, with genuine reciprocal successors. Then cut. Retain the 0.02 m route end, first tick at 0.15 m, one-junction success and two-junction refusal. |
| `SC/street_tests.rs:995–1004,1122,1291–1365` | Migrate transforms and retain the actual short-piece and shifted-line fault checks. |
| `SC/traffic_tests.rs:859–904,2041–2124,2490–2529,2572–2586,3117–3197,3955–4011,4455–4457,4755–4758,5157–5166` | Use explicit one-lane subdivision without artificial median isolation or repair. Check additional pieces and crossing references in storage. Preserve physical arrival, occupancy and crossing checks. |
| `SC/traffic_tests.rs:6433–6507,6634–6675,6688–6777` | Author genuine lower limits at 30 m before cutting. Verify the artificial 24 m boundary and 4 m remaining in storage, then independently verify free acceleration after loading. Retain genuine consecutive equal limits, the 5 m departure cut, curve, zero-distance and exact-threshold controls. |
| `D/crates/sim-core/tests/traffic_setup.rs:283–328` | Check storage counts and loaded physical room and refusal. |

### 6.3 Recordings

`D/crates/sim-core/build.rs:37–65` includes road-network and simulation sources in the build ID. `SC/snapshot.rs:108–130`, `SC/lib.rs:149–169,223–244,315–349` and `SC/replay.rs:235–254,274–293` check identities.

Extend `D/crates/sim-core/tests/world.rs:93–151`. Exercise matching build and world, wrong build alone, different world alone including a mapping-only change, header/body disagreement, missing versus supplied world and worldless restore. Include checkpoint, replay, seek and take-over.

Within one build and world require identical restored state hashes. Across equivalent worlds compare physical simulation state independently of the expected fingerprint and recording identity differences. Regenerate test recordings for each build. Preserve recorded scenario inputs and their expectations.

## 7. Queries, faults and structural closure

[T-2311], `project/tasks/T-2311.md:75–79`, owns the remaining consumer changes. Earlier linked fixes are welcome. Each corresponding regression must pass before this child closes.

### 7.1 Physical ordering and original ambiguity

At load, rank complete original geometries by finite coordinates, canonicalizing signed zero for comparisons. Use full keys for equality. Never resolve a tie by an ID, insertion order or hash collision.

- Keep `(absolute offset, signed-side preference, direction)` from `RN/locate.rs:29–34`. Extend it with the directed original centre sequence in lexicographic `(x,z)` order. For repeated occurrences on one line apply the bend rule, then the earliest station. Apply consistently in `locate`, `locate_along` and projection.
- For paths use entry point, descending squared end-to-end displacement, full directed geometry and geometries of the incoming and outgoing originals. For stop lines use the canonical endpoint pair and carrier geometry. Order by distance first.
- Rank overlapping junction candidates by canonical polygon geometry, including a canonical starting vertex and winding for comparison. Replace first-match selection at `RN/locate.rs:515–535`.
- For labels choose longest original lane, then earliest directed geometry. For tied entry starts extend `SC/traffic_map.rs:255–301` with the full lane rank. Preserve the keyed draws and meaningful movement-list order at `SC/traffic.rs:892–1041`.

**Ambiguity is a setup result.** Build equivalence groups of the complete keys by sorting once and comparing adjacent keys. Check original lane ownership, connector ownership including endpoint geometries, and overlapping junctions requiring a unique owner. When distinct originals remain indistinguishable and a unique choice could change driving, return a named `AmbiguousOriginal` with the conflicting records before constructing a drivable map. Test coincident originals with different limits, routes, controls and turns.

Keep structurally validated `Checked` data and its drawing view available, including reciprocal identical centres. Driving setup, traffic setup and restore must require the drivable result. `SC/road.rs:10–33` can retain `Option<Location>` without interpreting ambiguity as off-road.

Multi-result walks retain one result per logical path or stop line, deduplicating by logical identity only. Equal physical keys form a tied group. Compare tied groups as multisets under the supplied bijection. A consumer requiring one consequential member must resolve it geometrically or fail the driving gate. Identical artificial pieces alone are always legal.

### 7.2 One bounded distance walk

Replace first-visit reach and factor the existing single `ahead` walk at `RN/locate.rs:267–369`.

Use nonnegative-distance relaxation with a minimum-distance queue, best-known distances and finalized originals. Keep independent directional state for forward and backward reach. Expand a finalized original at most once per direction. Equal arrivals do not requeue it. Enumerate all permitted branches and deduplicate the final results. Preserve strict expansion for `run_around` and inclusive final horizons for `ahead`.

For `ahead`, handle the initial **partial** link as a separate source event. Evaluate its remaining distance and outgoing edges without finalizing its normal full-link entry. A normal shortest arrival back at that link must be possible. Emit a path at its entrance, including the starting path only on a return. Evaluate signed paint shifts and retain the shortest nonnegative qualifying occurrence per logical item. Preserve the `JOIN_M` extension for paint and use the inclusive comparison on the final shifted distance.

**Shifted ring.** In `RN/tests.rs:947–1086`, move lane 0's paint 0.03125 m before its end. Start at station 49.984375. The first paint is `−0.015625 m` away. The next is `0.015625 + 20 + 50 + 58.5 + 120 + 58.5 + 50 − 0.03125 = 356.984375 m`. Require one result at that horizon, none immediately below, and the same result above. Include a starting connector return and both signs of the original shifted-line tests.

Compare to an independently enumerated shortest-distance reference on small graphs. The shared walk must remain the only search for paths and stop lines. [T-2236], `project/tasks/T-2236.md:63–65`, owns the stronger branching complexity proof and many-partings measurement. A binary heap has a logarithmic factor. Do not claim its bound meets that separate acceptance criterion.

### 7.3 Fault selection

Keep one `lane_under` decision and the same `approach_lines` walk (`SC/street.rs:194–235,291–352,757–789`). Reorder qualified paint results by actual remeasured distance and physical rank after probing. Process simultaneous crossings in physical crossing order, with the same tie key.

`judge_passage` currently uses the first connector found (`SC/street.rs:581–667`). Select from the incoming lane's paths by the following key:

1. Exact outgoing lane.
2. Other members of the outgoing plain run.
3. Its same-direction beside family.
4. The prepared path geometry rank within the applicable class.

Retain `turn_between` only when there is no qualifying path. Preserve the wrong-way, backing and profile rules.

Add a seeded fixture with two distinct paths sharing the entry and exit, equal controls and different turns. Give the left path the lexicographically earlier intermediate point under the stated rank, with the same endpoints as the straight path. Swap connector storage and remap links, junction membership and conflicts, restoring lower-first conflict pairs. Repeat with cuts and samples.

Drive the passage with no observation or signal and a pending conditional red in a right-hand profile. Require the same dated `RedLight` at the original red crossing, `ObservationTurning` and `SignalTurning` at entry, and no `WrongLaneForTurn`. Check actual fault kind, order, tick and position. Add observed/signalled, straight, kerb-turn and genuinely absent-turn controls. A map-only ordering test cannot establish this result.

### 7.4 Traffic walks and occupied extents

`SC/traffic.rs:1217–1305,1391–1432,1958–1975,1988–2036` must terminate for every accepted original graph.

Use the shared map traversal with a plain-continuation policy for approach and entry. Retain `f64` traffic distances by promoting original lengths once at the arithmetic boundary. Use the same finalized-link invariant. Do not depend on a positive sum increasing.

- **Approach.** Collect the shortest approach to each first reachable junction path through plain continuations within look-ahead. Store path-specific distances where branches differ. Consult them at the existing `waits_for` call. No reachable path gives no approach. Never traverse through a junction to infer the first approach.
- **Entry.** Consider the nearest eligible occupied rear on all reachable plain branches, including the first lane. Require `offset + rear <= look`. Preserve vehicles straddling a join and negative rears, using their coverage on preceding links or a conservative search extension by the maximum occupied overhang. Resolve equal rears consistently, taking the limiting speed. An empty eligible set gives desired entry speed, subject to the existing footprint and margin checks. Keep arrival order.
- **Footprints.** Use the indexed original runs to project and clip the occupied extent across real joins. Include every covered original, with the player's nose and rear in the run coordinate. Do the corresponding traffic-car comparison. Preserve the physical overlap checks and conflict exclusion. The centre's current lane cannot clamp the whole vehicle.
- **Following and braking.** Retain the route's finite visit bounds, sibling-path coverage, stop and crossing room, hard clearance and actual desired-speed changes (`SC/traffic.rs:1592–1688`). Keep `GiveWay` and `waits_for` as the sole priority calculation (`SC/traffic_map.rs:140–194`, `SC/traffic.rs:1873–1895`).

**Nontermination regression.** A 10 m entry ending at `(0,0)` feeds the real self-return `(0,0)→(0,1e−18)→(0,0)`. Stations strictly increase to approximately `2.00000009162741e−18`. Adding this to 2.75 or 10 in `f64` does not increase either sum. Instrument the legacy test with an iteration guard so red evidence cannot hang. Require finite visits, no approach and clear entry at desired speed when empty. Add an occupant, a branch with a reachable junction, ordinary cycles, reversed storage and a one-ULP artificial span. Check the actual fixed step and bounded overlay execution.

### 7.5 Independent structural answers

The line ranges in this table refer to the respective files in `project/tasks/`.

| Case | Required physical result |
|---|---|
| [T-2313] `:64–66` | Longer branch first, 10 m via `(3,4)` versus 6 m direct, then 3 m. At reach 12 the following lane occurs once at 9 m. Split only the longer branch. Test both directions, loops, branch permutations and strict expansion immediately below, at and above 9. Compare `locate_along` and the fault family. |
| [T-2314] `:65–68` | Seed `0x5EED_2106`. Lane 0 at 20 gives straight then left once each at 30. Lane 1 at 10 gives both paths and their line at 327, absent at 326.5. Swap IDs. Add equidistant geometrically different stop lines and the shifted-return case. |
| [T-2315] `:63–65` | A `(0,0)→(10,0)` beats B `(4,0)→(20,0)` at `(8,0)`. Require A8, local 6 after cutting A at 2. Include identical local suffixes and original permutations. |
| [T-2316] `:62–64` | Seed 1, stationary northbound sedan at `(4.875,−170)`, no traffic, cut at 19.875 between midpoint about 19.730 and tour start 20. Immediately on route, `off_route=false`, `route.straight.junction`. Drawing starts at 20. Preserve the wrong-direction control. |
| [T-2317] `:63–65` | On a 60 m lane ending the route at 30, cut at 25, advance to 50, reverse and stand at 20. Finish on the last leg. Test both ±15 m edges, outside, moving and an outstanding real junction. |
| [T-2318] `:63–65` | Stationary rear at 200 on a 300 m entry is beyond 150 m look-ahead. Cut at 175. Enter at desired speed on the same tick. The rear at 150 counts. Exercise both sides, player and traffic, blocked and clear. |
| [T-2319] `:64–66` | Main road paths 47 and 56. Player `4.5×1.9 m` at `(4.875,−157.5)`, north at 5 m/s, cut at `z=−157.75`. Front distance 32 m, arrival 6.4 s, driver waits at the 6.5 s gap. Preserve the 34 m/6.8 s legacy trace. At equality the strict yielding predicate does not trigger. |
| [T-2320] `:63–65` | After cutting west South street at `x=−80`, label remains `(−76.625,−198.375,1,0)`. Verify one per street, empty result and actual map-layer transform under renumbering and description order. |
| [T-2321] `:70–72` | On clear parallel 200 m runs, source 45 km/h, target 36 throughout, front 20, speed 11, factor 1, acceleration 1.8 and comfort braking 2. Cut both at 24. Require `1.8×(1−(11/10)⁴) = −0.83538 m/s²`. The artificial deadline's `−2.625` is wrong. Retain genuine lower-limit and curve braking. The planner guard already exists at `SC/traffic.rs:1621–1638`. Admission belongs to [T-2107]. |

### 7.6 Numerical regressions

Apply [T-2306], `project/tasks/T-2306.md:70–82`. Retain actual historical inputs separately from the corrected correspondence fixtures.

| Fixture | Independent answer and historical discrepancy |
|---|---|
| Bend, `RN/tests.rs:900–926` | Preserve `cut_at_bend(-1)`, cut `[[-2,2],[2,-2]]`, seed `0x5EED_2307`, query 3 **`[-2.0792851,-0.26437002]`**. Both must return `[-2.0792847,0]`. The cut answer used the query's x. Keep the literal and the seed's original provenance. Remove the expected panic when fixed. |
| `(0,0)→(90,120)` | Inclusive 150 m. Retain 1 m densification and split at `(45,60)`. Historical `149.999969482` versus `150.000015259`. Corresponding samples of the two-point original give exactly 150. |
| Width 3.25, `(0,0)→(9,12)` | Insert `(3,4)`, query `(2,5.375)`. Original offset `1.625000119` is outside. Historical inserted result `1.624999881` is inside. |
| Width 3.75, two parallel lines | `(0,0)→(12,9)` and `(−2.25,3)→(9.75,12)`, split at 5, query `(3.375,4.875)`. First wins at `1.874999762` versus `1.875`. The historical tie chose the second. |
| `(0,0)→(998,63)` | Retain the actual 1 m dense vertices and split at `(499,31.5)`. Dense total `999.9987182617188`, split `f32` lengths added in `f64` give `999.9841003417969`, difference `14.6179199 mm`. Both folds of that dense original retain its dense total. The two-point original with corresponding samples retains `999.9865112304688`. |

**Braking.** Retain diagonal A, the actual legacy dense vertices and the cut at 370 before densifying. At `s=948.918932984` in `f64`, `v=50/3.6`, target 3, demand is `(v*v−9)/(2*d)`.

| Historical measurement | Length m | Demand m/s² |
|---|---:|---:|
| Original | 1000 | 1.800091945126 |
| Dense | 1000.005432129 | 1.799900537775 |
| Split then dense | 999.999786377 | 1.800099473213 |

Errors relative to the original are approximately `−0.000191407351` and `+0.000007528087 m/s²`. All corresponding subdivisions must use the original answer.

Anticipation uses `needed > anticipation_share × decel` with an actual desired-speed change (`SC/traffic.rs:1621–1638`). With share 0.3 and decel 1.8 the threshold is 0.54. Both historical demands trigger anticipation. Test equality and both sides.

The lane-change admission predicate is separately `needed <= 1.8` for this driver. Its critical distance is `d*=(v*v−9)/3.6 = 51.08367626886145`. At predecessor, exact value and successor in `f64`, demands are `1.8000000000000003`, `1.8`, `1.7999999999999998`. Require reject, admit, admit.

Exercise the predicate directly and through a 64 m final link, where `64−(64−d*)` preserves equality. On A, `1000−(1000−d*)` gives `51.083676268861495`. Bracket the change with adjacent representable progress values, and test the requested rounded `51.083676` and both sides separately.

**Tolerance is zero for equivalent subdivisions.** Compare `to_bits` within the specified arithmetic domain and require exact discrete results. The historical measurements provide no universal real-geometry error bound. Physical safe gaps, no overtaking and no overlap are unconditional.

## 8. City design and lane-change pilot

For [T-2234], `project/tasks/T-2234.md:62–66`, `project/work/T-2234.md:5–9` and `D/city-plan.md:111–143`, supply `(Link, station)`, oriented point, tangent, signed offset and original vertex stations. Width, height and border profiles can attach independent breakpoints. Dense authored curves remain intact. Levels, stacked-road ownership, renderer replacement fields and a possible common reference line belong to the city design. Any common reference line must supply an explicit validated mapping to these lane coordinates.

[D-0188], `project/decisions/D-0188.md:18,26–28,64–70`, fixes the traffic design. [T-2107]'s latest handoff (`project/work/T-2107.md:30–39`) retains the pilot and waits for this series.

I verified the generated northbound runs in the local district.

| Run coordinate `u` | Left | Right | Ground z |
|---|---|---|---|
| `0 ≤ u < 40` | Lane 20, `s=u` | Lane 21, `s=u` | `−408.25−u` |
| `40 ≤ u ≤ 85.125` | Lane 22, `s=u−40` | Lane 23, `s=u−40` | `−408.25−u` |

Their x coordinates are 1.625 and 4.875. The inner marking stays broken. The 40 m boundary is a genuine generated join associated with the opposite approach. Connector 16 turns left from 22. Connector 15 goes straight from 23. Connector 14 is the left run's straight alternative.

Supply ordered original ranges for each side, recording lane, `from`, `to` and run prefix. Prefixes use promoted original distances in travel order. Pair the two runs explicitly. At `u=40`, forward ownership is 22/23 at zero and end ownership is 20/21 at 40.

**Independent footprint result.** A 4.5 m vehicle centred at `u=39.75` covers `[37.5,42]`. Its occupied ranges are `[37.5,40]` and `[0,2]`. The nose is **43.125 m** from the junction. Test the player and corresponding traffic car on either run, and the paired coverage for a movement occupying both. Check the actual approach and rear clearance before, at and after the join, with artificial cuts through the footprint.

`JOIN_M=0.05` validates physical connections. It contributes no hidden run distance and erases no station. The pilot has coincident join endpoints. A displaced join within tolerance requires independently validated correspondence and a continuous physical clearance envelope for a place to be eligible. Otherwise the road remains valid and that proposed place is ineligible. A one-ULP artificial span cannot invalidate eligibility.

[T-2311] delivers the checked original coordinates, projection and run-conversion fixtures. [T-2107] owns place records and placement, its `TrafficMap` index, admission, movement, missed-change exit and snapshot state. It must demonstrate the intended turn and blocked fallback on the district and two-lane grid, account for interacting places and restores, maintain one movement through rear clearance, prevent swaps, overtaking and overlap, and measure attempts, completions and misses with a player at 100, 500 and 2,000 vehicles.

Pilot planning can resume on this interface when [T-2311] lands. The registered dependency on [T-2308] remains. This series implements no lane-changing behaviour.

## 9. Painting and the bridge

[T-2312], `project/tasks/T-2312.md:66–69`, shares the Rust connectivity work with [T-2179] and [T-2266].

Build marking runs once from declared sides and real continuation links. Continue phase across unambiguous end-to-end continuations of the same marking, including separately authored one-metre lines. Start a new run at an actual marking change, branch or merge. Index incoming and outgoing continuations once. No game-side graph search.

**Stroke ownership and position.**

- Treat reciprocal facing sides as one pair. For equal nonempty markings choose the canonical directed run by its complete ordered centre geometry. When those keys tie, compare the actual offset stroke geometry lexicographically, including each segment's directed offset endpoints. Use the selected trace for both placement and phase. If those keys also tie, the physical traces are interchangeable. Emit the pair once.
- For a same-direction eastbound fixture with coincident centres along `z=0`, the first lane's right side at width 3 lies at `z=1.5`. The second lane's facing left side at width 4 lies at `z=−2`. Under the stated tie key require one stroke at `z=−2`, with the same eastbound phase after swapping IDs. Verify absence at `z=1.5`. Include equal widths, opposing reciprocal centres and fully coincident stroke traces.
- Different facing markings emit their respective nonempty strokes 0.1 m inward. Preserve median markings and the existing kerb and `None` behaviour (`G/streets.gd:62–84,565–567`).
- For a cycle compare occurrences of the least `(x,z)` over the entire directed run, then descending outgoing successor coordinates and the remaining cyclic sequence. Use linear minimum rotation over these keys. Emit one canonical traversal, including periodic equal rotations. A repeated anchor is never a phase reset.
- The worked ring chooses L2's `(0,0)→(15,8)` over L1's `(0,0)→(15,−8)`. Accumulate original distances in fixed run order and use the borrowed vertex stations within lines.

`GB/streets.rs:49–66,90–156` and `GB/lib.rs:697–726,875–915` expose read-only centres, station arrays, selected stroke geometry, marking owners and phase origins. Preserve the cached `RoutePlan` and one `route_next` per state drawn. `G/streets.gd:20–23,143–203` consumes these records with the existing 3 m dash and 3 m gap rhythm. Interpolate mesh endpoints from station fractions. No frame rebuilds the runs.

**Rendered evidence.** Extend `G/tests/street_drawing.gd:23–61,95–151` with real checked packs through the bridge, including the drawing-only path for identical original centres.

Compare every one of the **116 individual** mesh coverage answers at `x=0`, `z=−1.25−0.5k`, `k=0…115`, against an independently phased reference. With the canonical western southbound centre, the reference station is `60+z` and paint occupies phase `[0,3)` modulo 6. Require 58 painted and retain the 35–65% check. The opposite orientation also paints 58 with different answers, so the count alone cannot pass.

Count actual emitted shared strokes separately from mesh coverage. Test one-metre pieces, one-metre authored continuations, seeded cuts, both densification orders, reversed numbering, tied centres and offset positions, different one-sided markings at `x=±0.1`, both ring minima and repeated anchors. Verify one cycle origin, the ring sample on its offset stroke, label transforms, kerbs, bays and crossing meshes. Measure high-degree joins with operation counters.

## 10. Performance and authorization

### Performance

Let `P` count authored points, `K` pieces, samples and accepted cut hits, `E` supplied links and references, `R` route visits, `X` explicitly expanded visit and lateral correspondence references, and `B` serialized bytes.

The incremental mapping validation and fold take **O(P+K+E+R+X)** time and storage. Decode and fingerprint cost O(B).

- Dense arrays track owner, first piece, ordinal and visitation. Walk each chain once. Merge ordered vertices, spans and samples by cursor.
- Validate a supplied grouped hit from its indexed segment once. Charge every supplied group member and paired reference.
- Label reciprocal beside components once. Index the ordered lateral chains and prohibited departure-facing edges in both directions. Check the represented lateral traversal against that index or charge its explicitly supplied references. Never scan an entire group for every repeated route visit.
- Bucket repeated real-edge membership requests by source. Mark each source's destinations with an epoch array, answer its bucket, then move on.
- Check compact visit covers by endpoint ordinals. Charge each supplied expanded reference once, including laps. Avoid expanding all pieces of every lap.
- Deduplicate crossing references with per-owner epoch stamps, retaining first occurrence.

Count operations on doubling fixtures for points, supplied intervals, repeated crossing references, high-degree joins, many visits, repeated laps and long stored routes. Report decode, validation, fold, remaining map setup and fixed-step work separately. Require zero station accumulation and correspondence construction in the 60 Hz step.

**Separate costs.** Offline candidate intersections, sorting and minimum checks are transform work. Geometric ranking, existing reciprocal and signal checks, route and traffic setup, and the spatial grid are separate costs. The grid at `RN/locate.rs:74–119` depends on cells and segment-cell references. `SC/traffic_map.rs:304–333`'s existing exit calculation can require repeated graph passes. The branching walk has its own [T-2236] gate. No end-to-end linear-load claim follows from the mapping bound.

Measure peak memory including input bytes, decoded records, prepared segment arrays, interval and owner tables, membership buckets, crossing stamps, ranking scratch, partial output, serialization buffers, grid and traffic indexes.

### Dynamic route length

`SC/traffic.rs:137–149,354–358,773–784,1369,1444,1510,1569,1934,2069,2230` uses `u16` cursor and grant fields and increments before testing exit.

Use one checked route-index representation for construction, step, grant and restore. A private `usize` index with checked serialized conversion is sufficient for the supported targets. Remove narrowing casts throughout production and fixtures. Check route-size arithmetic before construction. Test exit before attempting to index a successor. Validate waiting arrivals, active routes and grants on restore.

Keep three distinct tests:

1. `measured_grid(2)`, seed 3393, entry 0, arrival 0, 11,000 artificial intervals per internal run. The old dynamic route has 66,009 links (`project/reviews/T-2107/plan-5.answer.json:358`). The folded route must preserve the short original movement sequence, snapshot, restore and exit.
2. Genuinely authored dynamic routes of **65,535 and 65,536 links**. Exercise the last connector grant, last lane, restore immediately before exit and final increment in both debug and release. Require one exit event, no wrap and no stale grant. Include a grant index beyond `u16::MAX` on a longer control.
3. A long stored exercise route with repeated visits and crossing references. Measure its validation independently of dynamic arrival construction.

The future movement splice and fallback constructors must use the same invariant.

### Matched timing

`SC/traffic_tests.rs:3955–4011` has player-present comparisons. The existing measurement at `:5673–5754,5781–5783,5819–5852` explicitly passes `None`.

Add an ignored `one_step_of_the_traffic_measured_with_player` before any behavioural edit. Use the same grid sizes 10/24/72, seeds `0x2105_0100`, `0x2105_0500`, `0x2105_2000`, counts 100/500/2,000, warm-up, one settling minute and 10,800 measured steps. Supply a deterministic on-road player during warm-up, settling and measurement. Confirm that the player is located and participates in the measured workload. Keep timers in the test only.

Run both measurements before and after on the same host, build mode, compiler, traffic data and seeds. Record date, machine, load phases, peak memory, median, p99, worst, physics time, actual counts, entries, exits, queues and standing share. Compare repeated runs.

### Authorization and input safety

Worlds are local simulation inputs. No new permissions, remote service, tenant data, PII or network access. The renderer reads drawing data only. Keep the simulation's fixed clock, keyed traffic draws, one-step snapshot and plain arithmetic rules.

FNV identifies contents and provides no authenticity guarantee. Validate correctly fingerprinted malformed bodies.

Before allocation check byte sizes, aggregate decoded storage, sequence counts, ID conversions, arithmetic, transform output and grid budgets. Bound input reads at `SS/src/scenario.rs:144–154` and `GB/lib.rs:1263–1275`. Decode a bounded borrowed envelope and enforce sequence budgets before reserving vectors. Check finite extents, axis counts, products and total segment-cell references before grid allocation. Include signal tick sums and fallible reservations.

[T-2310]'s plan must set concrete byte, element, cell, reference and output ceilings from measurements of the district and supported stress grids. Test just below, at and above each ceiling, including a tiny pack with an enormous finite bounding rectangle. No numerical ceilings have been established by the current baseline.

## 11. Red-first evidence and regressions

### 11.1 Design acceptance

| [T-2309] acceptance at `project/tasks/T-2309.md:64–67` | Evidence in this design build |
|---|---|
| 1. Reviewed plan and responsibilities | Archived answer, logged actual `build` verdict, boundary table, work-log links from [T-2234] and [T-2107]. |
| 2. Lane, junction, transformations and ownership | Executable A/B/J/C, lateral route, repeated vertex, raw cutter, endpoint, station and four-line pilot examples. |
| 3. Equivalence and validation | Independent authored records, exact coverage, positive and negative variants, original ambiguity, shuffled pieces and original bijections. |
| 4. Format, arithmetic, cost and consumers | Version and migration contract, arithmetic transcripts, counter growth, consumer matrix and execution gates below. |

From the repository root, the proposed evidence command is:

```sh
python3 -B project/reviews/T-2309/mapping_evidence.py
```

First exercise the legacy predicates against independent answers and demonstrate the discrepancies. Then require the corrected reference to pass. Include a deliberate new discrepancy that fails and a corrected case that passes. Capture the results under the review directory.

### 11.2 Before the fold changes behaviour

The first production implementation stage is **test-only**, before introducing the fold or changing projection.

Run the linked structural reproductions through the affected Rust consumers on the legacy representation, including actual passage faults, held arrival speed, moving-player approach, shifted ring, lateral overlay, sampled station union, bend and bridge label. Land them in their linked tasks first or include them as the first stage of [T-2310]'s reviewed build. Capture the guarded cyclic failure and the two matched timing baselines then.

For every discrepancy record the task, class, seed, original inputs, transform order, first divergent query or tick, predicate, expected reference, observed result, measured error in the compared units, executable test, command and output. Preserve recorded historical behaviour separately from the new result.

Only individually named, measured expected failures may survive between stages. No broad panic, relaxed discrete assertion or resampling. Promote each to an ordinary passing regression when its fix lands, including the seeded bend as soon as the fold fixes it. Structural choices, safety and all unlisted differences remain unconditional. No exception survives the relevant acceptance gate.

### 11.3 Consumer coverage

Extend the three rule 13 suites.

- `DG/tests.rs:566–695` — retain seeds from `0x5EED_0500`, 24 cuts and 1,500 extra points. Remove the 1 mm allowance and the `<149` filter at lines 625 and 685. Compare ordered, complete inclusive horizons. Exercise `length`, `vertex_stations`, `point_at`, `project`, `locate_lane`, `locate_connector`, `locate_on`, `locate_along`, `run_around`, `junction_at`, `on_carriageway`, `stop_lines_ahead`, `paths_ahead`, signals, controls and limits.
- `SS/tests/scenarios.rs:457–589` — retain `0x5EED_0501` with 60 cuts and `0x5EED_2280` with 600. Compare physical ownership, membership, progress, instructions, faults, attempt and finish at every tick of the recorded district drives. Include the exact departure in `D/data/scenarios/district-route-clean.toml:6–19`.
- `SC/traffic_tests.rs:859–904,2099–2124,3955–4011` — retain `0x5EED_4301/4302` and `0x5EED_4901…4903`. Compare keyed arrivals, entry and exit ticks, front/rear ranges, priority, amber onset, stop and decision distances, braking, following gaps and physical poses. Include the player, permutations and actual crossing and room checks.

For all three compare direct, generated, serialized and reloaded variants, one-lane unequal subdivisions, both densification orders and renumbered originals. Preserve all existing discrete assertions, no-overtaking, no-overlap, conflict, replay and take-over checks.

### 11.4 Build-session commands

From `driving-simulator/`, run the workspace gate before and after each implementation child and on the combined checkout.

```sh
nix develop .. --command cargo fmt --all -- --check
nix develop .. --command cargo test --locked --workspace --no-fail-fast
nix develop .. --command cargo test --locked --workspace --all-targets --no-fail-fast
nix develop .. --command cargo build --locked --workspace --examples
nix develop .. --command cargo clippy --locked --workspace --all-targets -- -D warnings
```

Run the legacy and final matched benchmarks with the same command.

```sh
nix develop .. --command cargo test --locked --release -p sim-core --lib \
    one_step_of_the_traffic_measured -- --ignored --nocapture --test-threads=1
```

Capture each side of the 38-drive comparison in a fresh directory.

```sh
mkdir -p local/checks
out="$(mktemp -d "$PWD/local/checks/road-lines.XXXXXX")"
mkdir -p "$out/worlds"
nix develop .. --command cargo build --locked -p district-gen -p sim-server --bins
target/debug/district-gen data/worlds/district.toml "$out/worlds/district.network"
count=0
for f in data/scenarios/*.toml; do
    target/debug/sim-headless "$f" --check --worlds "$out/worlds" \
        > "$out/$(basename "$f" .toml).csv" || exit 1
    count=$((count + 1))
done
test "$count" -eq 38
printf '%s\n' "$out"
```

Preserve the pack, build identity and original CSVs. Compare every tick row, fault, finish, stop signal and final tick. Separately compare output with just the final `state_hash` value removed where build or world identity changed. The CSV rounds pose values (`SS/src/bin/sim-headless.rs:120–178`), so the Rust comparisons remain necessary. Explain every difference before changing an expectation.

Regenerate the current district after the format migration.

```sh
target/debug/district-gen data/worlds/district.toml local/worlds/district.network
```

### 11.5 Game checks

For bridge or game changes run **every headless check** in the [game checks table], lines 44–138, with its individual frame counts, fresh folders and replay-generation commands. Run both drawing rates. Require each positive scene's printed `OK`. A zero exit at the frame limit is insufficient.

Capture the ordinary pre-change route trace before behavioural edits. Generate recordings with the corresponding build on each side. Run the ordinary comparison with `--baseline` pointing to the earlier trace and the test-support sweep (`G/tests/route_display_queries.gd:1–8,476–485,707–727`). Preserve the one-plan and per-state query counts. Explain any corrected trace difference individually. Serialize bridge builds and restore the ordinary library (`D/run.sh:20–29`).

Focused marking check:

```sh
run="$(mktemp -d "$PWD/local/checks/street_drawing.XXXXXX")"
./run.sh --headless --log-file "$run/check.log" \
    res://tests/street_drawing.tscn --quit-after 600
```

Run the picture file check in a fresh folder.

```sh
run="$(mktemp -d "$PWD/local/checks/picture_files.XXXXXX")"
./run.sh --headless --log-file "$run/check.log" \
    res://tests/picture_output.tscn --quit-after 30000 -- \
    --run-dir="$run" --case=files
```

Require `PICTURE FILES OK`. The following two controls from the [game checks table], lines 183–195, **must fail**, respectively for the wrong scene and ending before the first picture.

```sh
run="$(mktemp -d "$PWD/local/checks/wrong.XXXXXX")"
./run.sh --headless res://tests/paths.tscn --quit-after 60 -- \
    --screenshots="$run/pictures"
run="$(mktemp -d "$PWD/local/checks/early.XXXXXX")"
./run.sh --headless res://main.tscn --quit-after 1 -- \
    --screenshots="$run/pictures"
```

### Window session

No window is needed for this design child. For the drawing child, run these commands from `driving-simulator/` with the ordinary bridge.

```sh
mkdir -p local/checks
run="$(mktemp -d "$PWD/local/checks/street_window.XXXXXX")"
./run.sh --resolution 1280x720 --log-file "$run/check.log" \
    res://tests/street_drawing.tscn --quit-after 600

run="$(mktemp -d "$PWD/local/checks/zebra_window.XXXXXX")"
./run.sh --resolution 1280x720 --log-file "$run/check.log" \
    res://tests/zebra_follows_road.tscn --quit-after 600 -- --run-dir="$run"

for size in 1280x720 960x540; do
    run="$(mktemp -d "$PWD/local/checks/road_pictures.XXXXXX")"
    ./run.sh --resolution "$size" --log-file "$run/check.log" \
        res://tests/picture_output.tscn --quit-after 30000 -- --run-dir="$run" \
        || exit 1
done
```

Check all sample vectors, actual stroke counts, both crossing pictures, route endpoint and map labels. Require `ZEBRA FOLLOWS ROAD OK`, verified `main-road.png` and `cross-street.png`, and matching `SCREENSHOTS OK` and `PICTURE OUTPUT OK` counts. Inspect the district views at both sizes. If the expanded street scene needs more frames, establish and document its measured limit in the painter's plan.

For traffic drawing and frame-cost verification, the window commands are:

```sh
./run.sh --resolution 1280x720 res://tests/traffic_pictures.tscn
./run.sh --resolution 1280x720 res://tests/traffic_frames.tscn
```

Record actual results, frame coverage and picture review. No visual result is claimed in this plan.

## 12. Documentation and handoff

I measured the current bodies with `splitFrontmatter` and `pageSize` (`project-tracker/packages/core/src/markdown.ts:14–21`, `docshape.ts:39,844–849`). The limit is **20,000 characters** per page, excluding the tracker's generated blocks and reference paths.

| Page | Current characters | Change |
|---|---:|---|
| [System model] | 19,930 | **[T-2309].** Compact rule 13 evidence at lines 190–198. Keep the promise verbatim. Name [T-2308], [T-2306], [T-2179] and each outstanding [T-2313] through [T-2321] gap in “Not kept yet”. Retire each only on passing evidence. |
| [Road network] | 19,987 | **[T-2309].** Replace repeated explanation with a link to the topic. Preserve current behaviour and gaps. Update lines 101–103,193–203,244–245,264–279 as the children land. |
| [Original lines and subdivisions] | 0, new | **[T-2309].** Current cutter behaviour, reviewed coordinate contract, examples, validation, boundaries, costs and rollout. Distinguish proposed and installed behaviour. |
| [Generator] | 7,251 | Pack child, authored breaks, correspondence, deterministic regeneration. |
| [Module contracts] | 14,847 | Pack and painting children, exposed types, dependency direction and replacement contracts. |
| [Simulation] | 19,292 | Pack/query children, compatibility, route progress and drawing coordinates. |
| [Faults] | 11,179 | Query child, physical passage selection and dated fault evidence. |
| [Traffic], [driver decisions], [traffic checks] | 19,814 / 6,596 / 18,360 | Query child, finite walks, footprint, horizon, braking and regressions. |
| [Step cost] | 4,980 | Matched player-absent and player-present measurements. |
| [Game], [drive], [game checks table] | 19,607 / 18,293 / 19,094 | Painting child, bridge facts, phase, ownership and rendered checks. |

Use the new topic to relieve the near-full pages. Re-measure every edited page. Create it from the tracker template before editing, as the [documentation rules], lines 35–53, require.

From the repository root:

```sh
project-tracker/track docs new docs/driving-simulator/sim-world/lines.md \
    "Original lines and subdivisions" --type topic
```

After the design evidence and pages are ready:

```sh
project-tracker/track docs touch T-2309 tech docs/driving-simulator/system-model.md
project-tracker/track docs touch T-2309 tech docs/driving-simulator/sim-world/README.md
project-tracker/track docs touch T-2309 tech docs/driving-simulator/sim-world/lines.md
project-tracker/track build
project-tracker/track check
(cd project-tracker && nix develop .. --command node --import tsx scripts/docs-lint.ts)
(cd project-tracker && nix develop .. --command npm run verify)
```

Record the accepted contract in [T-2234] and [T-2107]'s work logs. Tick only evidenced acceptance items. Leave the public side `not-needed`. Regenerate and verify affected views again after registry changes.

Retain an **independent recorded change review** before handoff, separate from plan review ([reviews], lines 35–55,128–153, `AGENTS.md:123–131`). Include the reference program, results, documentation and scoped changes. Test findings, fix confirmed material issues, record rounds and unresolved follow-ups. The session's Claude review follows the Codex build. Record what changed, boundaries, verification and skipped checks in the three-part handoff, then set `status=review` and check again ([workflow], lines 202–218). No self-approval, commit or push.

## 13. Risks and open decisions

1. **False agreement after folding.** Independent authored records, physical answers, frozen historical inputs and intentional mutations are required alongside fold-byte equality.
2. **Original ambiguity.** The proposed named driving refusal and separate drawing view need the plan review's explicit acceptance. A requirement to drive through genuinely indistinguishable owners would need a further decision defining ownership. The current contract supplies no such rule.
3. **General lateral correspondence.** The current axis-aligned generator supplies the worked proof. General curved or displaced lateral routes need an explicit physical correspondence. The city reference-line choice and scored multi-lap progression remain open design work.
4. **Resource ceilings.** Establish numerical limits from measurements in the pack plan before implementing the reader. Include existing setup costs and peak temporary storage. The incremental linear bound alone cannot establish safe total load cost.
5. **Pilot clearance.** The coordinate contract removes artificial-boundary dependence. [T-2107] still has to prove physical clearance, safe interacting movements and finite fallback for every admitted place.
6. **Evidence outstanding.** Format 3, the checked fold, strict query and fault comparisons, dynamic-route boundaries, matched measurements and rendered results remain unverified until their respective implementation reviews. This read-only round supplies the plan and baseline, with no `build` verdict.

## 14. SHA-256 prefixes

First 16 hexadecimal digits, computed and rechecked against this checkout. Paths are relative to their directory heading. Newly proposed files have no current digest.

```text
Repository root
AGENTS.md                                      c6c485c020233ca0
project-tracker/track                          86b746a3ae01d63e
project-tracker/bin/plan-review                ae2a7ef612c02c3c
project-tracker/bin/external-review-round      ad70ce89735f7952
project-tracker/scripts/docs-lint.ts           365b916ef01e2515
project-tracker/packages/core/src/docshape.ts  45d360bf3a92faf1
project-tracker/packages/core/src/markdown.ts  effe6500b453080b

project/decisions/
D-0098.md                         3a351e70029039ac
D-0184.md                         c057e80e458f7fe4
D-0188.md                         3debccfbcee361cf

project/tasks/
T-2107.md                         9186edf247dc17cc
T-2179.md                         eb19da933df6ddd5
T-2234.md                         5ef0e14b9a52cd3e
T-2236.md                         c28147891431abe3
T-2266.md                         b1f46d062df07318
T-2306.md                         2766e767aeaa6c18
T-2308.md                         b0f9dc0445f52ff3
T-2309.md                         dedb795b53a15859
T-2310.md                         23a111fa4fe1abce
T-2311.md                         ffc39058450c89f8
T-2312.md                         14ac851c6c12f52d
T-2313.md                         63d85c87fdbfe565
T-2314.md                         04c6975e99bd3072
T-2315.md                         69e776ee7a335e19
T-2316.md                         abeee6ab29e90376
T-2317.md                         fbabb553a050abcf
T-2318.md                         26669682aa1a8ee5
T-2319.md                         187c7a7f01ae0981
T-2320.md                         ba49bad28283fd2d
T-2321.md                         5dfc37c33cf07552
T-2328.md                         bbdd50e020dd170b

project/work/
T-2107.md                         3ae60d57e81c2d95
T-2234.md                         57a05deef417a720
T-2309.md                         9f95df47c34f445d
T-2328.md                         14f325869c49021a

project/reviews/
T-2107/plan-5.answer.json         5676512dfd00e9ea
T-2309/plan-1.md                  61daee71aa79d2e3
T-2309/plan-1.answer.json         7d29b4e15685f813
T-2309/plan-2.md                  825f8b695b22b3b4
T-2309/plan-2.answer.json         eae4d97921400321
decisions/D-0184/position-3.md    252ba1f72ae07ec6
decisions/D-0184/round-3.answer.json 90368b867c3cecb0

docs/tooling/
documentation-rules.md            993573035a6ab2ae
reviews.md                        9c6c4287d918630a
workflow.md                       e4c9d4ad6936a351

docs/driving-simulator/
system-model.md                   d423c6f88957012a
modules.md                        8d592ecc52860844
sim-world/README.md               744fa9df409cf424
sim-world/generator.md            8c6a6e70b3179ac0
sim-core/README.md                5c22d85f56ac9457
sim-rules/faults.md               7f22803eb2a68b35
sim-traffic/README.md             dee47ee9eb31b390
sim-traffic/driving.md            40e8b9041d0dd535
sim-traffic/checks.md             58ee70338b4a41cf
sim-traffic/step-cost.md          5b4b3e2f4425c50e
sim-game/README.md                c8b4b770a003f71e
sim-game/drive.md                 6037a136cfb4c338
sim-game/checks.md                dffdae5a886ec755

driving-simulator/
city-plan.md                      42bbbcb5751171e4
run.sh                            bc21b063514c81a4
data/worlds/district.toml         b2143cf3cb958361
data/traffic/default.toml         9288b77252541b96
data/scenarios/district-route-clean.toml 616295cac8f6ee53
local/worlds/district.network     fc38b62172913592

driving-simulator/crates/road-network/src/
lib.rs                            c92938e7ab7494b0
pack.rs                           284db918bdb4f430
transform.rs                      56261ff2fc4a8086
locate.rs                         cb07876ff8351980
tests.rs                          f54037697868a050

driving-simulator/crates/district-gen/src/
lib.rs                            1799a9fe48018329
main.rs                           3a1024f5cec735cd
lanes.rs                          3d57a63ee21dd9b2
extras.rs                         f6bdb68e2bd93798
tests.rs                          4a62bc34865869e6

driving-simulator/crates/sim-core/
build.rs                          9712426fc0e0465d
src/lib.rs                        05ee9e4c31b0b1de
src/road.rs                       06566a618ede175d
src/route.rs                      ff7b276aebb2736a
src/street.rs                     ebd055373e484ef9
src/street_tests.rs               a1a02302e9f454ab
src/traffic.rs                    c73a0eb6b1001d95
src/traffic_map.rs                6d0c3ca2260b1b9e
src/traffic_tests.rs              72946774ea516e8b
src/snapshot.rs                   b230bcb72349bcbf
src/replay.rs                     8803f3c8afe3674d
tests/traffic_setup.rs            d99a9fed3f6429a8
tests/world.rs                    b4c1b8a7eed386b3

driving-simulator/crates/sim-server/
tests/scenarios.rs                43cc2123af59c8f7
tests/traffic_choice.rs           596d4eb5a4e245c6
examples/contact_replay.rs        5d5957390793c2e6
examples/route_display.rs         61e467688b66ac12
src/scenario.rs                   73d6cdf27ebd06dc
src/bin/sim-headless.rs           bfef682dd824b23e

driving-simulator/crates/godot-bridge/src/
lib.rs                            30885a8b903979d5
streets.rs                        cd569c0c7c8999ff

driving-simulator/game/
streets.gd                        9637556578eb046e
main.tscn                         182b3989c0f1b294
tests/street_drawing.gd           9bb6415c5238af20
tests/route_display_queries.gd    7f61034a5a221698
tests/street_drawing.tscn         61d4b63e8545db0e
tests/zebra_follows_road.tscn     ae1fddcb24a61a5d
tests/picture_output.tscn         68efed5eba0036e2
tests/route_display_queries.tscn  da51e660a159d9c0
tests/paths.tscn                  b8c10c663b0b3f7e
tests/traffic_frames.tscn         8fd3e4b9d6a6100c
tests/traffic_pictures.tscn       e2c6d27c2e0fdb29

driving-simulator/target/debug/ (prebuilt baseline)
sim-headless                      2b181c148f2e1f93
deps/road_network-96e2c65d59836d98 e6923df69a707089
deps/district_gen-294aed6c0c884dd3 48eba9634ce249ed
deps/sim_core-66555dde34081c18     a69e6c290cc0bc24

.git/claude-handover-2026-12-06/sim-extra/T-2309/
plan-2.md                         825f8b695b22b3b4
scripts/f32.py                    be9527520e913339
scripts/f32b.py                   1ee96ccc4fcef036
scripts/highs.py                  0310f59641b6ef7f
scripts/verify.sh                 7af26d6f067721b4
```

[D-0098]: http://127.0.0.1:4400/decisions#D-0098
[D-0184]: http://127.0.0.1:4400/decisions#D-0184
[D-0188]: http://127.0.0.1:4400/decisions#D-0188
[T-2107]: http://127.0.0.1:4400/t/T-2107
[T-2179]: http://127.0.0.1:4400/t/T-2179
[T-2234]: http://127.0.0.1:4400/t/T-2234
[T-2236]: http://127.0.0.1:4400/t/T-2236
[T-2266]: http://127.0.0.1:4400/t/T-2266
[T-2306]: http://127.0.0.1:4400/t/T-2306
[T-2308]: http://127.0.0.1:4400/t/T-2308
[T-2309]: http://127.0.0.1:4400/t/T-2309
[T-2310]: http://127.0.0.1:4400/t/T-2310
[T-2311]: http://127.0.0.1:4400/t/T-2311
[T-2312]: http://127.0.0.1:4400/t/T-2312
[T-2313]: http://127.0.0.1:4400/t/T-2313
[T-2314]: http://127.0.0.1:4400/t/T-2314
[T-2315]: http://127.0.0.1:4400/t/T-2315
[T-2316]: http://127.0.0.1:4400/t/T-2316
[T-2317]: http://127.0.0.1:4400/t/T-2317
[T-2318]: http://127.0.0.1:4400/t/T-2318
[T-2319]: http://127.0.0.1:4400/t/T-2319
[T-2320]: http://127.0.0.1:4400/t/T-2320
[T-2321]: http://127.0.0.1:4400/t/T-2321
[T-2328]: http://127.0.0.1:4400/t/T-2328
[System model]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/system-model.md
[Module contracts]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/modules.md
[Road network]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-world/README.md
[Original lines and subdivisions]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-world/lines.md
[Generator]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-world/generator.md
[Simulation]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/README.md
[Faults]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-rules/faults.md
[Traffic]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-traffic/README.md
[driver decisions]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-traffic/driving.md
[traffic checks]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-traffic/checks.md
[Step cost]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-traffic/step-cost.md
[Game]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/README.md
[drive]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/drive.md
[game checks table]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/checks.md
[documentation rules]: http://127.0.0.1:4400/docs/page?file=docs/tooling/documentation-rules.md
[reviews]: http://127.0.0.1:4400/docs/page?file=docs/tooling/reviews.md
[workflow]: http://127.0.0.1:4400/docs/page?file=docs/tooling/workflow.md