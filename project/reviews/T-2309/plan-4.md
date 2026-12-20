# T-2309 plan 4

## What changed from plan 3

Retain the separate stored representation, format 3, and the checked load-time fold in [T-2310]. The archived and handover copies of plan 3 are identical. This revision addresses `project/reviews/T-2309/plan-3.answer.json:325–345` in full.

| Review finding | Resolution |
|---|---|
| A longer arrival through a merge can supply the nearest qualifying stop line. | §6.2 partitions arrivals by the downstream paint thresholds they can cross. Finalize the shortest arrival in each class. Prove dominance within a class, bound cycles and measure the additional work separately. |
| A neighbouring lane's station can differ from the route lane's station by 20 m. | §5 defines one Rust conversion for ordinary visits, lateral moves and continuations beyond the end. The judge supplies the resolved position for the bridge to read. |
| An indexed intersection and retained ordinal cannot prove matching occurrences on folded polylines. | §4.3 restricts persisted paired-piece certification to single-segment originals. The transform proves repeated-occurrence matching before filtering. General subdivisions retain line-wide neighbours. |
| Incomplete coverage and ownership contracts. | Require `first.from = 0` on every lane and connector. Add single-interval leading-gap mutations. `road-network` owns `Location`, which `sim-core` consumes and saves. |
| Missing execution evidence. | Add all three counterexamples to the independent evidence and the appropriate pre-fold Rust tests. Replace the lower-index API comments and ring assertions with the implementation. Run ordinary release tests as well as ignored benchmarks. |

The earlier review requirements remain binding. Their records are `project/reviews/T-2309/plan-1.md:53–105,167–194`, `plan-1.answer.json:265–292`, `plan-2.md:1–532`, `plan-2.answer.json:283–308` and `plan-3.md:19–733`.

## 1. Still needed

**Still needed, with part of the test infrastructure delivered.** [T-2309] is a medium-sized design task, in progress, with technical documentation pending, no linked spec and no recorded `build` verdict (`project/tasks/T-2309.md:6–30,60–67`, `project/work/T-2309.md:5–12`).

Throughout the plan, `D` denotes `driving-simulator/`. `RN`, `DG`, `SC`, `SP` and `GB` denote the `src/` directories of its `road-network`, `district-gen`, `sim-core`, `sim-protocol` and `godot-bridge` crates. `SS` denotes `D/crates/sim-server/` and `G` denotes `D/game/`.

- `RN/lib.rs:49–90,112–121,252–279` stores independent lane and connector centres without persistent subdivision correspondence.
- [T-2328] has fixed grouped cutting. `RN/transform.rs:96–108,204–359,513–527` retains intersections and interior vertices, checks materialized lengths, matches repeated crossings before filtering, accepts whole rows and pairs opposing pieces in reverse order. The earlier near-vertex deletion rule has gone. The handoff records the passing district and quiet-route checks (`project/work/T-2328.md:11–14`).
- Correspondence is still temporary. `RN/transform.rs:35–201` materializes independent lane geometry and rewrites routes locally. Densification at `:9–33` changes both kinds of centre.
- `RN/locate.rs:58–74,267–369,453–513` measures individual lines and retains first-visit and index-dependent choices. `SC/route.rs:110–225` accepts neighbouring lanes without converting their stations. `SC/traffic.rs:1391–1432,1988–2019` contains potentially unbounded walks. `G/streets.gd:62–84,178–203` chooses the lower lane number and restarts the marking rhythm.

[D-0184], `project/decisions/D-0184.md:30,38–44`, and [T-2308], `project/tasks/T-2308.md:65–68`, require the common coordinate and eventual exact agreement. Preserve the [system model], particularly rules 2–6, 12–16 and 18–25.

**Read-only baseline, 2026-12-13.** I ran the existing binaries. All 23 road-network tests, 25 district-generator tests, 11 selected route and traffic tests, and all 38 recorded drives passed. The drives produced 86,725 tick rows. The expected bend panic is still present.

I independently decoded the local district's relevant original records. It is format 2, 12,598 bytes, with a 12,581-byte body, FNV-1a `c8d40bfd0edbb880`, 47 lanes and 62 connectors. I reproduced 28 past-end connector classifications, connector 16's station discrepancy, cut 237's unequal reconstructed endpoints, the ten misplaced integer samples and the three new review counterexamples.

I also compared the proposed paint traversal with an exhaustive distinct-arrival reference on 512 small seeded graphs. Their answers agreed. These are arithmetic checks and a prebuilt baseline. No build, checkout change, network operation or Godot check was performed.

## 2. Scope and boundaries

### 2.1 Exactly what each task lands

| Task | Deliverable |
|---|---|
| [T-2309] | Reviewed mapping and rollout contract, executable independent reference and captured results, technical pages, rule 13 gap list, and the agreed interface recorded with the city and pilot work. |
| [T-2310] | Rust storage and checked preparation types, station and segment arrays, transform migration, versioned pack and fold, generator and caller migration, regenerated district, validation and compatibility tests. |
| [T-2311] | Whole-line queries, physical selection, bounded walks, route resolution and display coordinates, fault and traffic consumers, structural and numerical regressions, cost measurements and pilot coordinate fixtures. |
| [T-2312] | Shared marking records and phase, bridge getters, renderer and rendered checks. |

The design build adds `project/reviews/T-2309/mapping_evidence.py` and its captured `mapping_evidence.txt`. The standard-library program uses repository-relative inputs, explicit reference records, independent arithmetic, malformed variants and operation counts. It imports no production implementation. Preserve the earlier handover scripts as historical evidence without depending on their private paths.

No production Rust types, pack bytes, game scripts, movement state or production test edits land in [T-2309]. The types below are the implementation contract. No separate spec is needed for this child.

A separate Codex run invokes `project-tracker/bin/plan-review T-2309 --plan <file>` (`project-tracker/bin/plan-review:2–8,50–68`). Record the actual `build` verdict in the work log before the first implementation edit. Each implementation child has its own reviewed plan and verdict. A `revise` verdict requires another plan.

### 2.2 Boundaries under [D-0098]

Follow `project/decisions/D-0098.md:26–35`, [D-0184] and the [module contracts], lines 112–143,182–220.

| Owner | Owns and consumes | Replacement obligation |
|---|---|---|
| `road-network` | `Network`, `Link`, **`Location`**, stored records, validated correspondence, physical geometry, `RoadMap`, connectivity, signals and marking facts. Add `RN/lines.rs` under the single-file module exception. | Same accepted and refused inputs, station arithmetic, physical ownership, query order and read-only geometry. |
| `district-gen` | Canonical descriptions and authored geometry. Uses road-network's preparation, route validator and writer. | Produce equivalent checked original lines and deterministic packs. |
| `sim-core` | Consumes the public `road_network::Location` and saves it in `RoadState`. Owns `RoutePlan`, progress, faults, traffic decisions and saved state. `TrafficMap` consumes `RoadMap`, profile, `TrafficConfig` and `DT`. | Preserve fixed-step decisions, keyed choices, one starting snapshot, priority and restore invariants. |
| `sim-protocol` and `sim-server` | Protocol owns its wire records. Server translates resolved route progress, loads checked worlds and operates the recording and timeline. | Preserve message version checks, world and build safeguards, input ordering and timeline behaviour. |
| `godot-bridge` and game | Bridge converts Rust drawing facts to Godot types. Game builds meshes and displays answers. | Same layout, marking phase, route answers and drawing workload without deciding driving, progress or faults. |

`RN/lib.rs:22`, `RN/locate.rs:17–27` and `SC/road.rs:5–17` establish the existing direction of `Location` ownership and serialization. Keep it.

Keep `traffic_data` independent. Road-network knows no simulation step, driver, snapshot or Godot type. Preserve the module isolation tests and remeasure affected modules against the size guidelines.

**Migration and blast radius.** Regenerate local world packs and current-build test recordings. Build-bound snapshots and replays reject incompatible builds. The proposed route-position transport in §5 changes the protocol deliberately. A later stored mapping change requires another explicit pack migration. Affected behaviour includes matching, guidance, completion, faults, entry, priority, braking, labels and marking meshes. There is no database migration.

## 3. Authoritative geometry and storage

### 3.1 Types and equivalence

An authored lane or connector is one oriented original line, identified by its existing tagged `Link`. Preserve every authored vertex in order, including repeated nonconsecutive vertices. Genuine changes of marking, limit, street, kind, neighbour or connectivity remain original boundaries.

[T-2310] introduces the following contract.

| Type | Meaning |
|---|---|
| `PieceId(u32)` | Stored lane-piece identity, distinct from `LaneId`. |
| `Span { owner, from, to }` | Original lane and increasing `f32` station endpoints. |
| `PathSpan { from, to }` | Corresponding interval nested under an original connector. |
| `Samples` | Ordered additional stations per original, separate from authored vertices. |
| `StoredSide` | Marking and complete boundary facts, including the neighbour representation in §4.3. |
| `Visit` | Original link, covered interval references and transition to the following visit. |
| `Stored` | Private wire records with checked construction and read-only inspection. |
| `PreparedLine` | Original stations and segment geometry computed together. |
| `Checked` | Folded network, prepared lines, validated interval index, route ranges and verified world fingerprint. |
| `Owner::Start`, `Owner::End` | The two boundary conventions. |

Store a lane centre once and exactly one lane-facts record per span. Facts have typed references and no second centre. Connectors retain their centre, control, turn, width, junction and logical identity. They reference endpoint pieces and carry ordered intervals and samples.

There is no public intermediate `Network` with empty centres. Unchecked records, their indexing and the fold remain private.

Two subdivisions are equivalent when their validated correspondence identifies the same directed authored vertices, attributes, normalized sides, real edges, controls, junctions, signs, zones, bays, crossings, road areas, route visits and global route stations. Ordered data keeps its meaningful order. Artificial intervals, corresponding samples and their references may differ.

Test three classes separately.

1. Repartition and renumber pieces while preserving original records.
2. Renumber originals by a supplied bijection, remapping every reference and preserving meaningful order. Compare physical identities.
3. Independently authored geometry, including independently authored dense curves. It remains valid when checked, without a subdivision-equivalence guarantee.

Construct expected original records independently. Check stored facts and coverage against them. Compare `postcard::to_stdvec(&folded_network)` to the serialized expected `Network` after crossing normalization. Compare station arrays and physical answers independently.

Deliberately lose a vertex, alter a marking, remove a real edge or drop a route visit. The comparison must fail even when two folds agree. A self-consistent description of a different road can pass structural loading and still fail equivalence.

### 3.2 One station calculation

Use the accumulation order of `RN/locate.rs:61–73,554–557` for both kinds of line.

```text
s[0] = +0
dx = x[i+1] - x[i]
dz = z[i+1] - z[i]
d = sqrt(dx*dx + dz*dz)
s[i+1] = s[i] + d
```

Round each operation to `f32`, in vertex order, without reassociation or fused multiply-add. Never sum artificial piece lengths to recover an original length.

Require at least two finite original points, finite differences, squares, sum, distance and cumulative stations, and `s[i+1] > s[i]`. Name the owner and segment on refusal. Check derived geometric arithmetic too.

Reject independently on lanes and connectors, directly and through correctly fingerprinted packs.

- `(0,0),(1024,0),(1024,0.00005),(1024,1)` gives stations `0,1024,1024,1025`.
- A first horizontal segment of `1e−23` has zero squared length in `f32`.
- Opposite extreme finite coordinates overflow a difference or square.

Today's finite-point checks at `RN/lib.rs:299–304,361–369` do not cover these cases.

`Network::check` and the stored checker share original-line and route validation. Direct construction uses an identity subdivision. Checked loading prepares stations once, validates against them, folds and transfers the arrays into `RoadMap` (`RN/locate.rs:37–74,140–180`). Avoid a checking pass that calculates and discards the arrays.

Expose `vertex_stations(Link) -> &[f32]`, interval lookup and local conversions. Retain the compact interval index for inspection. Discard construction scratch. No correspondence reconstruction occurs during a tick.

### 3.3 Direction, projection and endpoints

Replace division by rounded station differences at `RN/locate.rs:197–211,443–513` and `RN/transform.rs:479–503`.

For each authored segment `A→B`:

- Promote coordinates before subtraction. Compute `e=B−A`, `g²=e·e`, `g=sqrt(g²)` in `f64`, and `u=round32(e/g)` component by component. Prepare the required quantities once.
- Classify `P` using the signs of `(P−A)·e` and `(P−B)·e` in `f64`. Exact endpoint hits return the stored point and station. Keep a geometric endpoint flag independent of station rounding.
- In the interior, compute `t=clamp(((P−A)·e)/g²,0,1)` in `f64`. Return `round32(f64(s0)+(f64(s1)−f64(s0))*t)`.
- Preserve the current `f32` offset calculation. Use `along=dot32(P−A,u)` and `Q=A+u*clamp(along,0,round32(g))` with separate `f32` operations. At a geometric endpoint use `A` or `B` directly. Compute `distance32(P,Q)` and the existing signed cross-product test.
- `point_at` returns an authored vertex exactly on a station hit. In the interior retain `RN/locate.rs:205–210`'s `f32` interpolation by station fraction. Return the prepared geometric tangent. At an interior vertex retain the incoming tangent convention for `point_at`.

`Past::Start` and `Past::End` use geometric comparisons. Equality at a joined end follows the next plain lane. Preserve the outside-bend bisector, the shared-vertex bisector and signed-side rules (`RN/locate.rs:410–513`). Repeated occurrences of a coordinate retain their distinct stations.

**Endpoint evidence.** On `(0,0)→(1024,0)→(1024,0.1)` the final station is `1024.0999755859375`. The final station difference is `0.0999755859375`. Today's tangent magnitude is `1.0002442598342896`. Require tangent `(0,1)`, exact final point and station, zero offset and no past-end result on the unjoined line. Check both sides, joined and unjoined, on lanes and connectors.

Test every district vertex and endpoint by occurrence. Connector 16 currently returns `15.925371170043945` at its own endpoint instead of `15.925372123718262`. Require the latter. Distinguish testing a segment occurrence from the whole-line winner at a repeated coordinate.

Exercise `SC/traffic_map.rs:140–193`'s priority thresholds. With equal controls, right-hand driving and arriving directions `(0,1)` and normalized `(0.6999,0.71424085)`, the crossing predicate stays below `0.7`. The erroneous scaled first direction crosses the threshold. Include equality and both sides of the crossing and oncoming predicates.

### 3.4 Interval ownership and conversion

For `[a,b]` on an original of length `L`:

- Forward position or start uses `[a,b)`, with `L` on the last piece.
- End uses `(a,b]`, with zero on the first piece.
- Local distance is `s−a`. Its inverse is `a+local`, returning stored endpoints directly at either end. Require finite in-range inputs.
- Keep `s` authoritative. Never base a driving comparison on an interior local round trip.

For example, `a=6.224050521850586`, `s=49.78693771362305` gives local `43.562889099121094` and reconstructed `49.78694152832031` in `f32`. This grants no decision tolerance.

### 3.5 Validation before folding

Validate each invariant before discarding the records it concerns.

1. **Shape and references.** Require representable counts, exactly one lane record per span, complete owner, connector and sample tables, and range checks before every dereference. Cover both link directions, sides, routes and nested references.
2. **Coverage.** Every original lane and connector has a nonempty cover with **`first.from = 0` and `last.to = L`**. Require finite `0 ≤ from < to ≤ L`, exact adjacency and supplied travel order. Walk each lane's internal successor chain once. Require inverse predecessors, the same owner, exactly the required internal edges and every piece visited once. Reject gaps, overlaps, omitted owners, orphans, branches, reversed intervals and artificial cycles. A declared external last-to-first road link is legal.
3. **Facts.** Require equal width, road kind, optional limit, street, no-entry and both complete normalized `Side` values throughout each chain. Include the marking and `Kerb`, `Median` or neighbouring owner with `same_direction`. Preserve reciprocal neighbours and allow different facing markings (`RN/lib.rs:333–359`). Apply §4.3's certification rules.
4. **Connectivity.** Real edges leave last pieces and arrive at first pieces. Connector endpoints and stop lines name the corresponding endpoint pieces. Signs, crossings and bays reference valid owners. Normalize crossing membership by first occurrence of each owner. Retain alignment, control, conflict, signal, crossing and distance checks (`RN/lib.rs:432–461,519–689,736–741`).
5. **Samples.** Require finite, ordered stations on their original. Represent duplicate vertex, cut and sample roles at one station once. Samples cannot change the authored centre.
6. **Routes.** Check §5 in stored form, then check the normalized network and its original route contract.

The fold moves centres into one `Lane` per original, restores real edges in authored order, normalizes references and drops artificial edges. It uses no similarity search.

Run one malformed mutation per condition through the direct checker where applicable, the stored checker and the decoder with a recomputed valid fingerprint. Include a **single interval `[next_up(0),L]` on each kind of original**, interior gap, overlap, missing final endpoint, unequal vectors, invalid indices in each chain direction, changed `Kerb`/`Median`, incorrect endpoint pieces and hidden attribute changes. Each refusal identifies the record and failed condition.

## 4. Worked geometry and transforms

### 4.1 Lane and junction path

Use a complete fixture with reciprocal real edges, a valid junction, an adjoining lane and a crossing.

| Original | Ordered points | Stations | Facts |
|---|---|---|---|
| A | `(0,0)→(800,600)` | `0,1000` | 50 km/h, broken boundary |
| B | `(800,600)→(800,700)` | `0,100` | 30 km/h, solid boundary |
| J | `(800,700)→(800,703)→(804,706)` | `0,3,8` | Left turn from B to C |
| C | `(804,706)→(904,706)` | `0,100` | Departure |

The route `[A,B,J,C]` starts at A20 and ends at C50. The turn is `1000−20+100 = 1080 m` ahead, excluding J (`SC/route.rs:203–225`).

**A.** A perpendicular cut extending 12 m either way at `(296,222)` gives station 370. The intervals are `[0,370]`, `[370,1000]`. Only the second owns real successor B. At 370.5 local distance is 0.5 on the second and returns 370.5. At 370 the start owner is the second and end owner the first.

Using the current cutter's point interpolation, the second cut through `point_at(370.25)` has endpoints `(303.3999938964844,212.54998779296875)` and `(288.9999694824219,231.75)`. Its station is `370.2499694824219`. The earlier all-`f32` intersection gave `370.2500305175781`. Preserve both as identified arithmetic fixtures. The default 0.5 m minimum cannot retain both close cuts. Use 0.1 m to retain both.

**J.** Cut at `(800,703)` and across `x=802` at `(802,704.5)`. Require `[0,3]`, `[3,5.5]`, `[5.5,8]`. Repetition changes nothing. The authored vertex at 3 remains once in the centre. J4 has local 1 on the middle interval, J6 local 0.5 on the last. Apply both ownership rules at 3 and 5.5. J0 and J8 belong to the outermost intervals.

Projection of `(802,704.5)` gives J5.5 and zero offset. `point_at(J,4)` gives `(800.7999877929688,703.5999755859375)`. J occurs once in `paths_ahead` at 1080 m. Its beginning, midpoint and end give radius approximately `5.5402648349182755 m` and curve speed `3.328742956408102 m/s` with lateral acceleration 2 (`SC/traffic_map.rs:340–364`, `D/data/traffic/default.toml:52`). Compare independently calculated bits and actual turn guidance.

A and B remain distinct. An invented mid-piece limit or marking change fails validation. An explicit one-lane subdivision preserves its original neighbour. A crossing referencing several pieces normalizes to its original membership.

### 4.2 Exact densification

For each authored segment use `d` from the fixed `f32` geometric-length calculation. Preflight a positive finite `step`, the division, representable integer count, total output and allocation budget.

```text
n = max(1, ceil(f64(d) / f64(step)))
for k = 1 .. n-1:
    delta = f64(s1) - f64(s0)
    product = delta * f64(k)
    sample = round32(f64(s0) + product / f64(n))
```

Require exact integer conversion into `f64`, separate displayed operations and one final `f32` conversion. Return authored endpoints directly. Reject requested sampling whose generated interiors collapse onto each other or an endpoint. Union exact existing station roles. Distinct representable stations one ULP apart remain distinct.

A at 1 m must have exactly the additional stations `1…999`. Today `f32(k/n)*1000` misses `127,251,253,254,502,503,506,507,508,511`.

At 251 the old result is `250.99998474121094`. Cut from `(208,141)` to `(193.60000610351562,160.20001220703125)`. The rounded intersection is `(200.8000030517578,150.60000610351562)` and station **251**. The union has one station at 251 carrying both roles. The same applies to 370. Retaining the close cut adds exactly `370.2499694824219` beyond the integer grid.

J at 1 m has original stations `0,3,8`, additional samples `1,2,4,5,6,7` and cut roles at `3,5.5`. Its ordered union is `0,1,2,3,4,5,5.5,6,7,8`.

Compare cut then densify, densify then cut, repeated operations and permuted input cuts. Assert complete station sets, original vertices, role flags, intervals and owners on both originals. Neither transform measures samples as authored geometry.

### 4.3 Grouped cuts and proof of correspondence

Retain `RN/transform.rs:204–359,365–400,465–527`'s group orientation, repeated-visit matching, skew-cut rejection, raw intersections and actual materialized minimum checks. Operate on authored segments.

**The transform's obligation.**

1. Traverse the reciprocal beside component, establishing orientation parity. Determine common travel order from full geometry. A tied root must produce the same physical partition under renumbering. Resolve both possible orientations canonically or drop incompatible rows together.
2. For each requested cutter collect **all** intersections on each member in authored order. Use the existing `f64` segment intersection, narrow the physical point once and calculate station from the segment start using the existing `f32` distance. Coalesce the two reports of an actual shared vertex. Keep separate visits to the same point. An unrepresentable interior hit makes its row ineligible.
3. Reverse each opposing list, require equal positive occurrence counts and zip corresponding occurrences **before** minimum and skew filtering. A retained ordinal never substitutes for the original occurrence number.
4. Accept a row only when it crosses every member compatibly and both resulting materialized lengths and station differences meet the requested minimum on each member. Retain strictly interior authored vertices. Pair piece `k` with `k`, or `n−1−k` in the opposite direction.

Explicit ordered subdivisions have no cutter minimum. A one-ULP interval can be legal even if its interpolated endpoints round to the same point.

**The persisted proof has two modes.**

| Mode | Allowed geometry | Checked claim |
|---|---|---|
| `LineWide(LaneId)` | Any original, including repeated bends, unequal neighbour coverage and unequal piece counts | Complete normalized original neighbour and orientation. No paired-piece claim. |
| `CertifiedPair(PieceId)` | A complete consistently oriented reciprocal component whose originals each have exactly two authored points | Every retained interior boundary comes from one common cutter row with a unique intersection on every member. Reciprocal pieces correspond in travel order or reverse order. |

A certified component supplies its common minimum, ordered rows, cutter endpoints and one indexed `RawHit` per member and boundary. Check mode uniformity, component membership and counts, oriented ordinal, matching station, exact re-evaluated raw point, non-collinear unique segment intersection, materialized minimum and inverse piece correspondence. Require one hit for every claimed interior boundary, with no extras or missing members. Reject a certified claim on **any** multi-segment member, even when the particular row looks unambiguous. Never infer or silently downgrade certification.

For general line-wide subdivisions, retain individual indexed raw hits where the cutter produced them. Validate each local intersection and station, without encoding a cross-member occurrence claim. An arbitrary explicit span need not claim an intersection. The transform and its independent tests retain the stronger grouped guarantee. Replay the complete requested cut list offline against authored geometry to compare the accepted raw boundaries before and after serialization. The checked loader never searches every segment for each cutter.

**Repeated-visit counterexample.** Use the review fixture exactly.

```text
A = [(-10,0),(10,0),(10,10),(-10,10),(-10,20),(10,20)]
B = [(-10,3),(7,3),(7,7),(-13,7),(-13,23),(10,23)]
cut = [(0,-5),(0,30)]
```

Both originals have length 80. The ordered `(station,z)` hits are A `(10,0),(40,10),(70,20)` and B `(10,3),(28,7),(70,23)`. The only corresponding station pairs are `(10,10),(40,28),(70,70)`.

A's first and B's third are authentic eastbound hits. When each is the only retained boundary, both have retained ordinal one. Demonstrate that plan 3's local predicate accepts the false pairing. Then require the following.

- The transform matches the three original occurrences in order, including when a minimum removes some rows.
- The general line-wide form round-trips with its individual raw hits.
- The correctly fingerprinted false `CertifiedPair` is refused before folding. A claimed paired representation of even the correct three rows on these multi-segment originals is outside the certified format.
- Changing a certified single-segment witness, membership, direction, ordinal or station independently is refused.

**District physical endpoints.** In `DG/tests.rs:509–557`, seed `0x5EED_2280`, 240 cuts, cut 237 crosses lanes 37 and 38 at `x=−51.99472427368164`. Their stations are `89.75527954101562` and `40.49472427368164`. Reconstructing from stations gives `−51.994720458984375` and `−51.99472427368164`. Require the **raw** x coordinate on both lanes before and after decoding. Driving geometry remains the authored centre.

**Batching.** An editing operation owns its complete requested cut set, including rejected candidates, and one common minimum. Recompute from the deduplicated union in canonical order. Serialization retains accepted boundaries. Subsequent subdivision of a loaded partition preserves existing boundaries. Reoptimizing the entire partition requires the original request set.

Retain seed 39 and the skew case (`RN/tests.rs:626–713`), all twelve seeds starting `0x5EED_2280` in steps of two, counts 60/240/600, both orders, and the complete 600-cut quiet route. Test raw ends, actual minima, reciprocal piece references where certified, transform correspondence on general curves and original folded records separately.

### 4.4 Repeated-vertex cycle

Use [T-2312]'s ring (`project/tasks/T-2312.md:69`).

| Original | Vertices | Length | Raw intersection stations |
|---|---|---:|---|
| L1 | `(0,0),(15,−8),(15,0)` | 25 | `0.0000566666640` |
| L2 | `(15,0),(0,0),(15,8)` | 32 | `14.999950408935547`, `15.000056266784668` |
| L3 | `(15,8),(0,8),(0,0)` | 23 | none |

Cut across `x=0.00005`, `z=−1…1`. At the default 0.5 m minimum only the first L2 hit survives. At `0.00001 m` all three survive. L2's tiny interval retains its authored vertex at station 15. Test both minima, repeated cuts, added samples and permutations.

With the query rounded to `f32`, `(1.5,0.8)` projects to L2 at `16.700000762939453`, offset zero. Preserve the historical phase change from 1.7 to 5.69991 m as failing evidence. §8's whole-cycle origin gives phase approximately `1.700000763 m` and **paint** in every variant.

## 5. Routes, neighbouring lanes and completion

### 5.1 Stored visits and lateral transitions

`RN/lib.rs:499–510,690–733` currently accepts more than the generator intends. Use a single route validator for generated, direct and decoded records.

Require a nonempty route whose first **and** last links are lanes, with finite start and end stations in their respective closed ranges. A one-visit route requires `end_s > start_s`. This is a new whole-line restriction.

Persist ordered visits with their original owners and first/last covered pieces, retaining global `start_s` and `end_s`. Check any expanded references against the exact consecutive cover before collapsing them. A visit beginning or ending exactly at its owner's outer boundary can retain the endpoint owner without manufacturing travel distance.

Classify transitions once.

- A declared end link takes precedence, including a real return to the same lane. Validate the real endpoint pieces.
- A connector must have the stated incoming and outgoing original.
- A lateral transition joins distinct reciprocal, same-direction lanes on a shared longitudinal stretch. Check every crossed side in the direction of the move. A solid departure-facing marking forbids it.

The generator supplies straight axis-aligned lanes with corresponding stretch ends (`DG/lanes.rs:279–344`). Validate a common directed longitudinal axis, matching longitudinal endpoints and increasing station correspondence across every crossed lane for these lateral routes. Use the same rule for direct authored equivalents. A more general lateral route needs an explicit validated monotone correspondence with common physical cross-sections. Refuse an unsupported move by name. Unequal neighbour coverage alone remains legal on a road.

Intersect shared coverage with the first visit's start, final visit's end, and forward limits imposed by real transitions. Reserve at least `MOVE_OVER_M=20` for each lateral move, in route order, with no overlapping or backwards windows. For consecutive moves on one common stretch require the combined room. Use the latest eligible stretch as the generator does (`DG/extras.rs:611–719`). Consume prepared lengths at both `:576–586` and `:680–691`. Bound continuation searches by visited lanes.

For a single move on `[lo,hi]`, use `[max(lo,hi−30), max(lo,hi−30)+20]` for drawing after the room check. Preserve the existing 30-to-10 placement when room permits. For consecutive moves reserve successive 20 m windows ending with up to 10 m of remaining travel.

**Worked lateral case.** Two parallel 60 m lanes have cuts at `20,40` and `25`. Start at A10 and finish at B50. The candidate covers intersect `[10,60]` and `[0,50]`. Their shared forward coverage is `[10,50]`, the move is `[20,40]`, the distance to the end is 40 m and the overlay ends at **B50**. The first lane contributes three covered pieces, the second two. Preserve two logical visits.

Reject A30→B10, equal endpoints, less than 20 m shared room, a prohibited crossing, missing longitudinal correspondence and impossible chained moves. Test all three construction paths, both transform orders and exact cut ownership.

### 5.2 One conversion for every accepted neighbouring match

The defect spans `SC/route.rs:110–255`, `SC/judge.rs:773–796` and `GB/streets.rs:124–155`.

Today `advance` accepts a neighbouring lane and `at_end` consumes its raw station. The bridge independently projects onto the selected route lane. Furthermore, the judge uses the outline midpoint (`SC/lib.rs:425–432,595–601`) while the bridge reads the centre of mass (`GB/lib.rs:1121–1143`, `SP/lib.rs:368–374`).

**Proposed contract.** Prepare the beside relationships and their usable longitudinal coverage once in road-network. Give `RoutePlan` a shared Rust resolution operation returning one of:

```text
OnVisit { step, s }
PastEnd { step, overrun }
Off
Hold
```

It takes the previous step, the matched `Location` and the physical outline midpoint used for that match. Cache the immutable plan outside saved mutable state at setup and restore, alongside the existing map-dependent preparation (`SC/lib.rs:118–146,221–249`). Remove the per-tick `RoutePlan::new` at `SC/judge.rs:775–776`.

Apply these rules to **every** route visit and every eligible plain continuation after the end.

1. On the same original, use its authoritative station.
2. Across a declared reciprocal same-direction neighbour chain, require a physical cross-section in common on every traversed member. For straight parallel originals derive it from their common forward axis and actual longitudinal extents. Origins and lengths may differ.
3. Project the outline midpoint onto the target original's prepared geometry. Test the geometric extent before clamping. Convert to the target station by §3.3. For transitive neighbours require that same cross-section throughout the chain.
4. For geometry lacking a proved unique cross-section, require an explicit monotone correspondence before accepting that neighbour match. Never substitute its station, extrapolate beyond common coverage, take the nearest unrelated bend, or clamp into the finish zone.
5. Where a candidate lacks coverage, continue considering the remaining eligible visits and continuations. If none qualifies while the car is on a lane, return `Off`. With no lane or inside a junction, retain `Hold`. Opposite-direction neighbours do not qualify.
6. Preserve whole-original membership before the route start and beyond its drawn end. At real joins apply geometric half-open ownership when the next member supplies that cross-section. Retain the endpoint on an unjoined original. Artificial cuts introduce no new matching boundaries.

The current route advances to the first qualifying visit from the previous step up to the second junction. Keep that limit. Count a lateral stretch once using its validated common coordinate. Compute instructions and signed remaining distance from the resolved station, using the ordered route and actual final clip. Use `max(0,distance)` for presentation only.

Prepare the shortest plain continuation distances from the last original's end, adding `L−end_s`. Keep every qualifying branch whose start is within 15 m, without crossing another junction. At a neighbouring continuation convert into the continuation's station first. Compare the **total** `start + converted_s` across matching candidates, with the physical tie rule. An eligible continuation can still be on route when its current station lies outside the finish zone, as `SC/route.rs:508–520` requires.

Finish only when stopped, with no outstanding required junction, and the signed remaining distance has magnitude at most 15 m. For `PastEnd`, use its actual nonnegative overrun. Reversal into the last leg can restore an eligible position. Preserve the two-junction refusal and the first tick out of the last junction.

### 5.3 Worked ordinary and continuation matches

Use reciprocal eastbound lanes A `(0,0)→(60,0)` and B `(−20,3)→(60,3)`, with a one-visit route A10→A50. There is **no lateral transition in the route**.

| Physical midpoint | Resolution | Stopped result |
|---|---|---|
| B at `x=−1` | Outside common coverage | Off route, no finish |
| B at `x=0` | A0 | On route, 50 m remaining |
| B at `x=30` | B50 converts to A30 | **20 m remaining, no finish** |
| B at `x=35` | A35 | Finish at the near edge |
| B at `x=50` | A50 | Finish |
| B at `x=60` with unjoined ends | A60 | Finish, 10 m beyond |

For the far edge, add a real continuation C `(60,0)→(90,0)` and its reciprocal neighbour D `(60.03125,3)→(90,3)`, with A→C and B→D. The latter join is within 5 cm. At `x=65`, D's station is `4.96875`, C's is `5`. The distance beyond the route end is `10+5=15`. Require completion at rest. The next representable x above 65 is outside.

Exercise the predecessor, exact value and successor at both edges, movement versus rest, reversal from past the zone, positions on both sides of the real join, disjoint coverage, a shorter middle neighbour, branches and an outstanding junction. Repeat with cuts through each boundary, unequal piece counts, samples and renumbering.

Drive through the **actual judge and bridge**, checking step, off-route flag, instruction key, distance bits and finish tick together. The original failure is the first stopped evaluation at `x=30`, where the judge finishes 20 m too early while the bridge reports 20 m remaining.

### 5.4 Transport and drawing

I propose carrying the resolved position explicitly. This makes the selected server state sufficient for the bridge and removes a second consequential projection.

- Extend the route progress saved by the judge and exposed in `RouteView` (`SC/judge.rs:131–135,181–186,207–211,246–251`). Store the resolved visit station or past-end overrun, with an explicit held state. Validate step, variant, finite ranges and consistency on restore. Initialize from the actual stationary match without scoring a synthetic tick. Preserve held, finished, restart and replay semantics.
- Translate at `SS/src/convert.rs:208–211` into a protocol-owned position variant in `RouteProgress` (`SP/lib.rs:389–390,451–457,671–674`). Use checked `u32` step conversion and exact `f32` bits for bounded positions. Reject malformed values at the appropriate boundary.
- Bump protocol 13 to **14**, subject to the next free version at implementation. Test round trips, mismatched versions, trailing bytes, replay, seek, takeover and restart (`SP/codec.rs:8–19,50–57`, [messages], lines 39–53).
- The bridge reads this position and calls the cached plan's instruction calculation. It never advances progress or decides completion. Preserve `route.off` and −1, empty/no-state answers, and lane-end fallback for a held position that cannot be located on its step. Retain one plan per active road/route and one `route_next` per drawn state (`GB/route_work.rs:63–132`, [T-2280], `project/tasks/T-2280.md:78–80`).

This is a proposed technical contract change for explicit review. Moving guidance from centre-of-mass projection to the judged midpoint can change visible distance bits on an uncut road. Measure that difference separately and obtain the decision in §12 before adopting any changed display convention.

`SC/route.rs:257–392` replaces independently accumulated drawing distances, `shorten` and the unbounded `along_back` walk with clipped ordered visits, borrowed vertex stations and `point_at` endpoints. Bound work by visits and emitted points. Always respect the final clip after moving across.

Retain `[R,R]` as two visits on a declared self-return. This proves representation and validation. Scored multi-lap progression requires separate semantics because current `advance` matches the first occurrence.

## 6. Queries, faults and structural closure

[T-2311], `project/tasks/T-2311.md:75–79`, owns the remaining consumer changes. Earlier linked fixes are welcome. Each corresponding regression must pass before this child closes.

### 6.1 Physical ordering and original ambiguity

At setup rank complete original geometries by finite coordinates, canonicalizing signed zero for comparisons. Use full keys for equality. No ID, insertion order or hash collision resolves a physical tie.

- Keep `(absolute offset, signed-side preference, direction)` from `RN/locate.rs:29–34`. Extend it with the directed original centre sequence in lexicographic `(x,z)` order. For repeated occurrences on one line apply the bend rule, then earliest station. Apply consistently in `locate`, `locate_along` and projection.
- For paths use entry point, descending squared end-to-end displacement, full directed geometry and geometries of incoming and outgoing originals. For stop lines use the canonical endpoint pair and carrier geometry. Order by distance first.
- Rank overlapping junction candidates by canonical polygon geometry, including starting vertex and winding for comparison. Replace first-match selection at `RN/locate.rs:515–535`.
- For labels choose longest original lane, then earliest directed geometry. For tied entry starts extend `SC/traffic_map.rs:255–301` with the full lane rank. Preserve keyed draws and meaningful movement-list order at `SC/traffic.rs:892–1041`.

**Ambiguity is a separate driving setup result.** Build equivalence groups of the complete keys by sorting once and comparing adjacent keys. Check original lane ownership, connector ownership including endpoint geometries, and overlapping junctions requiring a unique owner. When distinct originals remain indistinguishable and a unique choice could change driving, return a named `AmbiguousOriginal` with the conflicting records before constructing a drivable map.

Test coincident originals with different limits, routes, controls and turns. Keep structurally validated `Checked` data and its drawing view available, including reciprocal identical centres. Driving setup, traffic setup and restore require the drivable result. `SC/road.rs:10–33` retains `Option<Location>` without interpreting ambiguity as off-road.

Multi-result walks retain one result per logical path or stop line, deduplicating by logical identity only. Equal physical keys form a tied group. Compare tied groups as multisets under the supplied bijection. A consumer requiring one consequential member must resolve it geometrically or fail the driving gate.

Identical artificial pieces alone are always legal.

### 6.2 One bounded distance walk, including early paint

Replace first-visit reach and factor the existing single `ahead` walk at `RN/locate.rs:267–369`. Preserve rule 14 and `JOIN_M=0.05` (`RN/lib.rs:556–628,739–741`).

**Ordinary reach.** Use a minimum-distance queue, best distances and finalized originals. Keep independent directional state for forward and backward reach. Expand a finalized original at most once per direction. Equal arrivals do not requeue it. Enumerate permitted branches and deduplicate results. Preserve strict expansion for `run_around` and inclusive final horizons for `ahead`.

**Why ordinary finalization fails for paint.** Let `d=1/128 m`. Start `d` before `(0,0)`. Reach `(d,0)` directly or via `(0,2d),(d,2d)`. The branches measure `d` and `5d`. Two common eastbound originals of length `d` follow. Paint on the last lies at `x=−2d`, giving a legal shift of `−5d` from its end.

The common-lane arrivals are `2d` and `6d`. The paint distances are `−d` and `3d`. Finalizing only the shortest arrival discards the qualifying occurrence.

| Inclusive horizon, `f32` | Required result |
|---:|---|
| `0.02343749813735485` | None |
| `0.0234375` | One line at `0.0234375` |
| `0.02343750186264515` | Same one line |

A source-only exception cannot repair this merge.

**Prepare paint thresholds at setup.** Retain the signed shift calculation of `RN/locate.rs:120–128`, using the original final segment and finite checked arithmetic. Let `F` denote one `f32` rounding and `T_v(a)=F(a+L_v)` the end distance from nonnegative full-link arrival `a`.

For each original `v`, prepare a sorted set `B_v` of positive entry thresholds.

1. For a painted lane add the least nonnegative representable `a` satisfying `F(T_v(a)+shift_v) ≥ 0`, if positive.
2. Whenever a new threshold `b` enters `B_w`, for every real predecessor `v→w` add to `B_v` the least nonnegative representable `a` satisfying `T_v(a) ≥ b`, if positive.
3. Find each minimum by binary search over ordered nonnegative finite `f32` bits, at most 32 probes. Deduplicate `(original,threshold bits)` before scheduling further work. Stop at closure.

No subtraction-based inverse is assumed. The rounding boundary matters. In the fork above the entry thresholds for the final and preceding common lanes are respectively `0.03124999813735485` and `0.02343749813735485`, one representable value below `4d` and `3d`.

Thresholds partition arrivals by `class_v(a) = count(b in B_v where b ≤ a)`. Equality belongs to the upper class.

**One forward query.** Finalize `(original,arrival class)` at its smallest actual arrival. Expand its real successors by `T_v`. Evaluate the lane's paint and every entering junction path in this same walk. Retain the smallest nonnegative qualifying distance per logical item. Path-only queries can use the single ordinary class.

Process the initial partial link as a separate source event at `F(L−s)`, evaluating its paint and outgoing edges without finalizing its normal full-link entry. A normal return remains possible. Emit the starting path only upon return.

Include equality at expansion boundaries. For paint pruning use a conservative end-distance upper bound derived from the minimum signed shift, including the 5 cm allowance. Find the largest representable end distance whose rounded sum with that minimum shift is within the horizon. This avoids excluding an eligible boundary through rounded `horizon+JOIN_M`. Discard nonfinite path sums. Compare the actual shifted result to the inclusive horizon before emission.

**Dominance proof.** Within one class, arrivals agree on whether local paint is nonnegative. Closure guarantees their successors also enter the same respective classes. Induction gives identical sign decisions on every finite suffix. Rounded addition of a nonnegative length is monotone, so the earlier arrival can only improve an eligible distance and its upper-horizon comparison. It dominates the later arrival in that class. Distinct classes preserve the information lost by plan 3.

**Termination.** There are finitely many distinct positive `f32` thresholds. Each preceding threshold is no larger than the threshold that caused it. Deduplicated propagation and finalized query states terminate even when adding a positive length makes no floating-point progress. Neither phase enumerates routes. §9 costs the actual threshold sets and requires explicit resource budgets. No geometry minimum, arbitrary lap limit or truncated threshold set is introduced.

**Regression class.**

- Run the exact fork, branch permutations, original renumbering, samples and artificial subdivisions through the public query. Direct-first traversal supplies the red case.
- Add a loop at the merge, before the first common lane. A return of length `d` makes the nearest paint exactly zero after one lap. A return of length `d/4` takes four laps. Test horizon zero, equal arrivals, no-progress additions and multiple partings.
- On `RN/tests.rs:947–1086`'s ring move lane 0's paint 0.03125 m before its end. At station 49.984375 the first occurrence is `−0.015625 m`. The next is `0.015625+20+50+58.5+120+58.5+50−0.03125 = 356.984375 m`. Require one result at that horizon, none below, and the same result above. Include a starting connector return and both signs of the original shifted-line tests.
- Compare with an independent exhaustive `(link,arrival bits)` reference on finite small binary-fraction graphs, with visited-state termination. Reproduce the 512-graph experiment with seed `0x5EED2309`, lengths from 1 to 12 units of `1/256`, shifts from −12 to 12 units and horizons from 0 to 50 units. Extend to valid geographic fixtures and adversarial repeated forks.

Replace the lower-index API descriptions at `RN/locate.rs:294–329` **and** the lower-index and millimetre-tolerance ring assertions at `RN/tests.rs:1048–1110` together with physical ordering.

[T-2236], `project/tasks/T-2236.md:63–65`, retains the separate proof and measurement of reachable-link growth. The finite-state argument alone does not establish that stronger bound.

### 6.3 Fault selection

Keep one `lane_under` decision and the same `approach_lines` walk (`SC/street.rs:194–235,291–352,757–789`). Reorder qualified paint results by actual remeasured distance and physical rank after probing. Process simultaneous crossings in physical crossing order with the same tie key.

`judge_passage` currently uses the first connector found (`SC/street.rs:581–667`). Select from the incoming lane's paths in this order.

1. Exact outgoing lane.
2. Other members of the outgoing plain run.
3. Its same-direction beside family.
4. Prepared path geometry rank within the applicable class.

Retain `turn_between` only when there is no qualifying path. Preserve wrong-way, backing and profile rules.

Add a seeded fixture with two distinct paths sharing entry and exit, equal controls and different turns. Give the left path the lexicographically earlier intermediate point under the stated rank, with the same endpoints as the straight path. Swap connector storage and remap links, junction membership and conflicts, restoring lower-first conflict pairs. Repeat with cuts and samples.

Drive the passage with no observation or signal and a pending conditional red in a right-hand profile. Require the same dated `RedLight` at the original red crossing, `ObservationTurning` and `SignalTurning` at entry, and no `WrongLaneForTurn`. Check actual fault kind, order, tick and position. Add observed/signalled, straight, kerb-turn and genuinely absent-turn controls.

### 6.4 Traffic walks and occupied extents

`SC/traffic.rs:1217–1305,1391–1432,1958–1975,1988–2036` must terminate for every accepted original graph.

Use the shared traversal with a plain-continuation policy for approach and entry. Retain `f64` traffic distances by promoting original lengths once at the arithmetic boundary. Ordinary finalized-link states suffice here. Never depend on a positive sum increasing.

- **Approach.** Collect the shortest approach to each first reachable junction path through plain continuations within look-ahead. Store path-specific distances where branches differ. Consult them at the existing `waits_for` call. No reachable path gives no approach. Never traverse through a junction to infer the first approach.
- **Entry.** Consider the nearest eligible occupied rear on all reachable plain branches, including the first lane. Require `offset + rear ≤ look`. Preserve vehicles straddling a join and negative rears, using their coverage on preceding links or a conservative search extension by the maximum occupied overhang. Resolve equal rears consistently, taking the limiting speed. An empty eligible set gives desired entry speed, subject to existing footprint and margin checks. Keep arrival order.
- **Footprints.** Use indexed original runs to project and clip the occupied extent across genuine joins. Include every covered original, with the player's nose and rear in the run coordinate. Do the corresponding traffic-car comparison. Preserve physical overlap checks and conflict exclusion. The centre's lane cannot clamp the whole vehicle.
- **Following and braking.** Retain finite route-visit bounds, sibling-path coverage, stop and crossing room, hard clearance and actual desired-speed changes (`SC/traffic.rs:1592–1688`). Keep `GiveWay` and `waits_for` as the sole priority calculation (`SC/traffic_map.rs:140–194`, `SC/traffic.rs:1873–1895`).

**Nontermination regression.** A 10 m entry ending at `(0,0)` feeds the real self-return `(0,0)→(0,1e−18)→(0,0)`. Stations strictly increase to approximately `2.00000009162741e−18`. Adding this to 2.75 or 10 in `f64` does not increase either sum.

Instrument the legacy test with an iteration guard so red evidence cannot hang. Require finite visits, no approach and clear entry at desired speed when empty. Add an occupant, a branch with a reachable junction, ordinary cycles, reversed storage and a one-ULP artificial span. Check the actual fixed step and bounded overlay execution.

### 6.5 Independent structural answers

The line ranges in this table refer to the respective files in `project/tasks/`.

| Case | Required physical result |
|---|---|
| [T-2313] `:64–66` | Longer branch first, 10 m via `(3,4)` versus 6 m direct, then 3 m. At reach 12 the following lane occurs once at 9 m. Split only the longer branch. Test both directions, loops, permutations and strict expansion immediately below, at and above 9. Compare `locate_along` and the fault family. |
| [T-2314] `:65–68` | Seed `0x5EED_2106`. Lane 0 at 20 gives straight then left once each at 30. Lane 1 at 10 gives both paths and their line at 327, absent at 326.5. Swap IDs. Add equidistant geometrically different stop lines and §6.2's shifted cases. |
| [T-2315] `:63–65` | A `(0,0)→(10,0)` beats B `(4,0)→(20,0)` at `(8,0)`. Require A8, local 6 after cutting A at 2. Include identical local suffixes and original permutations. |
| [T-2316] `:62–64` | Seed 1, stationary northbound sedan at `(4.875,−170)`, no traffic, cut at 19.875 between midpoint about 19.730 and tour start 20. Immediately on route, `off_route=false`, `route.straight.junction`. Drawing starts at 20. Preserve the wrong-direction control. |
| [T-2317] `:63–65` | On a 60 m lane ending the route at 30, cut at 25, advance to 50, reverse and stand at 20. Finish on the last leg. Test both ±15 m edges, outside, moving, an outstanding junction and §5.3's unequal-origin neighbours. |
| [T-2318] `:63–65` | Stationary rear at 200 on a 300 m entry is beyond 150 m look-ahead. Cut at 175. Enter at desired speed on the same tick. The rear at 150 counts. Exercise both sides, player and traffic, blocked and clear. |
| [T-2319] `:64–66` | Main road paths 47 and 56. Player `4.5×1.9 m` at `(4.875,−157.5)`, north at 5 m/s, cut at `z=−157.75`. Front distance 32 m, arrival 6.4 s, driver waits at the 6.5 s gap. Preserve the 34 m/6.8 s legacy trace. At equality the strict yielding predicate does not trigger. |
| [T-2320] `:63–65` | After cutting west South street at `x=−80`, label remains `(−76.625,−198.375,1,0)`. Verify one per street, empty result and actual map-layer transform under renumbering and description order. |
| [T-2321] `:70–72` | On clear parallel 200 m runs, source 45 km/h, target 36 throughout, front 20, speed 11, factor 1, acceleration 1.8 and comfort braking 2. Cut both at 24. Require `1.8×(1−(11/10)⁴) = −0.83538 m/s²`. The artificial deadline's `−2.625` is wrong. Retain genuine lower-limit and curve braking. The planner guard already exists at `SC/traffic.rs:1621–1638`. Admission belongs to [T-2107]. |

### 6.6 Numerical regressions

Apply [T-2306], `project/tasks/T-2306.md:70–82`. Retain actual historical inputs separately from the corrected correspondence fixtures.

| Fixture | Independent answer and historical discrepancy |
|---|---|
| Bend, `RN/tests.rs:900–926` | Preserve `cut_at_bend(-1)`, cut `[[-2,2],[2,-2]]`, seed `0x5EED_2307`, query 3 **`[-2.0792851,-0.26437002]`**. Both must return `[-2.0792847,0]`. The cut answer used the query's x. Keep the literal and the seed's original provenance. Remove the expected panic when fixed. |
| `(0,0)→(90,120)` | Inclusive 150 m. Retain 1 m densification and split at `(45,60)`. Historical `149.999969482` versus `150.000015259`. Corresponding samples of the two-point original give exactly 150. |
| Width 3.25, `(0,0)→(9,12)` | Insert `(3,4)`, query `(2,5.375)`. Original offset `1.625000119` is outside. Historical inserted result `1.624999881` is inside. |
| Width 3.75, two parallel lines | `(0,0)→(12,9)` and `(−2.25,3)→(9.75,12)`, split at 5, query `(3.375,4.875)`. First wins at `1.874999762` versus `1.875`. The historical tie chose the second. |
| `(0,0)→(998,63)` | Retain actual 1 m dense vertices and split at `(499,31.5)`. Dense total `999.9987182617188`, split `f32` lengths added in `f64` give `999.9841003417969`, difference `14.6179199 mm`. Both folds of that dense original retain its dense total. The two-point original with corresponding samples retains `999.9865112304688`. |

**Braking.** Retain diagonal A, the actual legacy dense vertices and the cut at 370 before densifying. At `s=948.918932984` in `f64`, `v=50/3.6`, target 3, demand is `(v*v−9)/(2*d)`.

| Historical measurement | Length m | Demand m/s² |
|---|---:|---:|
| Original | 1000 | 1.800091945126 |
| Dense | 1000.005432129 | 1.799900537775 |
| Split then dense | 999.999786377 | 1.800099473213 |

Errors relative to the original are approximately `−0.000191407351` and `+0.000007528087 m/s²`. All corresponding subdivisions must use the original answer.

Anticipation uses `needed > anticipation_share × decel` with an actual desired-speed change (`SC/traffic.rs:1621–1638`). With share 0.3 and decel 1.8 the threshold is 0.54. Both historical demands trigger anticipation. Test equality and both sides.

The lane-change admission predicate is separately `needed ≤ 1.8` for this driver. Its critical distance is `d*=(v*v−9)/3.6 = 51.08367626886145`. At predecessor, exact value and successor in `f64`, demands are `1.8000000000000003`, `1.8`, `1.7999999999999998`. Require reject, admit, admit.

Exercise the predicate directly and through a 64 m final link, where `64−(64−d*)` preserves equality. On A, `1000−(1000−d*)` gives `51.083676268861495`. Bracket the change with adjacent representable progress values, and test the requested rounded `51.083676` and both sides separately.

**Tolerance is zero for equivalent subdivisions.** Compare `to_bits` within the specified arithmetic domain and require exact discrete results. The historical measurements provide no universal real-geometry error bound. Physical safe gaps, no overtaking and no overlap are unconditional.

## 7. Pack, migration and compatibility

[T-2310], `project/tasks/T-2310.md:63–67`, owns the first production change.

### 7.1 Format 3

Replace format 2 at `RN/pack.rs:9–12,36–75`. Retain `DNET`, a `u16` format version and FNV-1a 64 over the entire serialized `Stored` body. Include mapping modes, witnesses, samples, route correspondence and original geometry.

`pack(&Stored)` accepts checked construction. `unpack` verifies magic, format, length, fingerprint and complete consumption of envelope and body, validates private records, then consumes the checked result into a drivable map. Provide a checked stored/drawing path for inspection before the driving-ambiguity gate.

Test old format, damaged payload, wrong magic, truncation, outer trailing bytes, inner trailing bytes with a valid fingerprint and incompatible mappings separately.

Direct construction uses the same canonical identity subdivision and fingerprint as generation. Loaded maps retain the verified stored fingerprint. Changing only a boundary can change that fingerprint while preserving every driving answer.

`DG/lib.rs:180–215` retains canonicalization. `DG/lanes.rs:208–251,279–344` retains real stretch boundaries. Route construction uses shared prepared lengths including `DG/extras.rs:495–520,576–608,680–691`. The CLI prints the actual stored fingerprint (`DG/main.rs:13–33`).

Regenerate the district from `D/data/worlds/district.toml:35–44,152–158`. Record before and after versions, sizes, fingerprints and counts. Require byte-identical packs for shuffled equivalent descriptions and equivalent width declarations (`DG/tests.rs:704–735,1143–1159`). Exercise a generated road with a genuine limit transition authored before artificial subdivision. The current description has one speed per street.

### 7.2 Migration inventory

Search all callers again before changing the transform or pack API. The current inventory includes the following.

| Files and lines | Required evidence |
|---|---|
| `RN/tests.rs:182–203,626–713,869–926,1048–1115` | Round-trip checked storage, correspondence, bend and ring. Move additional lane counts to storage. Preserve physical assertions. |
| `RN/tests.rs:715–841` | Duplicate stop lines, reversed and misaligned ends, rotated crossing, two crossing references before fold, shifted paint. Mutate checked test inputs at the appropriate layer. |
| `DG/tests.rs:244–245,418–469,509–557,566–695,704–735,1153–1158` | Legal lateral moves, raw cutter results, original geometry, complete query comparisons and canonical bytes. |
| `SS/tests/scenarios.rs:42–47,457–589`, `SS/tests/traffic_choice.rs:24–28`, `SS/examples/contact_replay.rs:17–21` | Migrate every pack writer and preserve existing scenario inputs. |
| `SS/examples/route_display.rs:31–48,180–196`, `G/tests/route_display_queries.gd:184–196,707–727` | Manifest counts loaded logical visits. Retain the 600-cut pack. Add a genuinely long authored route to retain the workload independently. |
| `SC/route.rs:438–525,527–568` | Author the fork at `z=29`, 31 m along its approach, with genuine reciprocal successors. Then cut. Retain the 0.02 m route end, first tick at 0.15 m, one-junction success and two-junction refusal. |
| `SC/street_tests.rs:995–1004,1122,1291–1365` | Migrate transforms and retain the actual short-piece and shifted-line fault checks. |
| `SC/traffic_tests.rs:859–904,2041–2124,2490–2529,2572–2586,3117–3197,3955–4011,4455–4457,4755–4758,5157–5166` | Use explicit one-lane subdivision without artificial median isolation or repair. Check additional pieces and crossing references in storage. Preserve physical arrival, occupancy and crossing checks. |
| `SC/traffic_tests.rs:6433–6507,6634–6675,6688–6777` | Author genuine lower limits at 30 m before cutting. Verify the artificial 24 m boundary and 4 m remaining in storage, then independently verify free acceleration after loading. Retain genuine consecutive equal limits, the 5 m departure cut, curve, zero-distance and exact-threshold controls. |
| `D/crates/sim-core/tests/traffic_setup.rs:283–328` | Check storage counts and loaded physical room and refusal. |

### 7.3 Recordings

`D/crates/sim-core/build.rs:37–65` includes road-network and simulation sources in the build ID. `SC/snapshot.rs:108–130`, `SC/lib.rs:149–169,223–244,315–349` and `SC/replay.rs:235–254,274–293` check identities.

Extend `D/crates/sim-core/tests/world.rs:93–151`. Exercise matching build and world, wrong build alone, different world alone including a mapping-only change, header/body disagreement, missing versus supplied world and worldless restore. Include checkpoint, replay, seek and take-over.

Within one build and world require identical restored state hashes. Across equivalent worlds compare physical simulation state independently of the expected fingerprint and recording identity differences. Regenerate test recordings for each build. Preserve recorded scenario inputs and their expectations.

## 8. City design, lane-change pilot and painting

### 8.1 City and pilot coordinates

For [T-2234], `project/tasks/T-2234.md:62–66`, `project/work/T-2234.md:5–9` and `D/city-plan.md:111–143`, supply `(Link, station)`, oriented point, tangent, signed offset and original vertex stations. Width, height and border profiles can attach independent breakpoints. Dense authored curves remain intact.

Levels, stacked-road ownership, renderer replacement fields and a possible common reference line belong to the city design. Any common reference line must supply an explicit validated mapping to these lane coordinates.

[D-0188], `project/decisions/D-0188.md:18,26–28,64–70`, fixes the traffic design. [T-2107]'s latest handoff (`project/work/T-2107.md:30–39`) retains the pilot and waits for this series.

I verified the generated northbound runs in the local district.

| Run coordinate `u` | Left | Right | Ground z |
|---|---|---|---|
| `0 ≤ u < 40` | Lane 20, `s=u` | Lane 21, `s=u` | `−408.25−u` |
| `40 ≤ u ≤ 85.125` | Lane 22, `s=u−40` | Lane 23, `s=u−40` | `−408.25−u` |

Their x coordinates are 1.625 and 4.875. The inner marking stays broken. The 40 m boundary is a genuine generated join associated with the opposite approach. Connector 16 turns left from 22. Connector 15 goes straight from 23. Connector 14 is the left run's straight alternative.

Supply ordered original ranges for each side, recording lane, `from`, `to` and run prefix. Prefixes use promoted original distances in travel order. Pair the two runs explicitly. At `u=40`, forward ownership is 22/23 at zero and end ownership is 20/21 at 40.

**Independent footprint result.** A 4.5 m vehicle centred at `u=39.75` covers `[37.5,42]`. Its occupied ranges are `[37.5,40]` and `[0,2]`. The nose is **43.125 m** from the junction. Test the player and corresponding traffic car on either run, and paired coverage for a movement occupying both. Check actual approach and rear clearance before, at and after the join, with artificial cuts through the footprint.

`JOIN_M=0.05` validates physical connections. It contributes no hidden run distance and erases no station. The pilot has coincident join endpoints. A displaced join within tolerance requires independently validated correspondence and a continuous physical clearance envelope for a place to be eligible. Otherwise the road remains valid and that proposed place is ineligible. A one-ULP artificial span cannot invalidate eligibility.

[T-2311] delivers the checked original coordinates, projection and run-conversion fixtures. [T-2107] owns place records and placement, its `TrafficMap` index, admission, movement, missed-change exit and snapshot state. It must demonstrate the intended turn and blocked fallback on the district and two-lane grid, account for interacting places and restores, maintain one movement through rear clearance, prevent swaps, overtaking and overlap, and measure attempts, completions and misses with a player at 100, 500 and 2,000 vehicles.

Pilot planning can resume on this interface when [T-2311] lands. The registered dependency on [T-2308] remains. This series implements no lane-changing behaviour.

### 8.2 Marking ownership and phase

[T-2312], `project/tasks/T-2312.md:66–69`, shares the Rust connectivity work with [T-2179] and [T-2266].

Build marking runs once from declared sides and real continuation links. Continue phase across unambiguous end-to-end continuations of the same marking, including separately authored one-metre lines. Start a new run at an actual marking change, branch or merge. Index incoming and outgoing continuations once. No game-side graph search.

- Treat reciprocal facing sides as one pair. For equal nonempty markings choose the canonical directed run by its complete ordered centre geometry. When those keys tie, compare actual offset stroke geometry lexicographically, including each segment's directed offset endpoints. Use the selected trace for both placement and phase. If those keys also tie, the physical traces are interchangeable. Emit the pair once.
- For coincident eastbound centres along `z=0`, the first lane's right side at width 3 lies at `z=1.5`. The second lane's facing left side at width 4 lies at `z=−2`. Require one stroke at `z=−2`, with the same eastbound phase after swapping IDs. Verify absence at `z=1.5`. Include equal widths, opposing reciprocal centres and fully coincident stroke traces.
- Different facing markings emit their respective nonempty strokes 0.1 m inward. Preserve median markings and existing kerb and `None` behaviour (`G/streets.gd:62–84,565–567`).
- For a cycle compare occurrences of the least `(x,z)` over the entire directed run, then descending outgoing successor coordinates and the remaining cyclic sequence. Use linear minimum rotation over these keys. Emit one canonical traversal, including periodic equal rotations. A repeated anchor never resets phase.
- The worked ring chooses L2's `(0,0)→(15,8)` over L1's `(0,0)→(15,−8)`. Accumulate original distances in fixed run order and use borrowed vertex stations within lines.

`GB/streets.rs:49–66,90–156` and `GB/lib.rs:697–726,875–915` expose read-only centres, station arrays, selected stroke geometry, marking owners and phase origins. `G/streets.gd:20–23,143–203` consumes these records with the existing 3 m dash and 3 m gap rhythm. Interpolate mesh endpoints from station fractions. No frame rebuilds the runs.

### 8.3 Rendered evidence

Extend `G/tests/street_drawing.gd:23–61,95–151` with real checked packs through the bridge, including the drawing-only path for identical original centres.

Compare every one of the **116 individual** mesh coverage answers at `x=0`, `z=−1.25−0.5k`, `k=0…115`, against an independently phased reference. With the canonical western southbound centre, the reference station is `60+z` and paint occupies phase `[0,3)` modulo 6. Require 58 painted and retain the 35–65% check. The opposite orientation also paints 58 with different answers.

Count actual emitted shared strokes separately from mesh coverage. Test one-metre pieces, one-metre authored continuations, seeded cuts, both densification orders, reversed numbering, tied centres and offset positions, different one-sided markings at `x=±0.1`, both ring minima and repeated anchors. Verify one cycle origin, the ring sample on its offset stroke, label transforms, kerbs, bays and crossing meshes. Measure high-degree joins with operation counters.

## 9. Performance and authorization

### 9.1 Mapping and setup costs

Let `P` count authored points, `K` pieces and samples, `E` supplied links and references, `R` route visits, `X` explicitly expanded visit and lateral correspondence references, `W` supplied cutter witnesses and membership records, and `B` serialized bytes.

The incremental mapping validation and fold take **O(P+K+E+R+X+W)** time and storage. Decode and fingerprint cost O(B).

- Dense arrays track owner, first piece, ordinal and visitation. Walk each chain once. Merge ordered vertices, spans and samples by cursor.
- Check every supplied hit by its indexed segment once. Certified members have exactly one segment. Validate group membership and ordinals with indexed arrays and epoch stamps. Check materialized lengths with an ordered vertex cursor.
- Build reciprocal beside components once. Index ordered lateral chains, covered extents and prohibited departure-facing edges in both directions. Check represented lateral traversals against that index or charge their explicitly supplied references. Never scan an entire group for every repeated route visit.
- Bucket real-edge membership requests by source. Mark each source's destinations with an epoch array, answer its bucket, then move on.
- Check compact visit covers by endpoint ordinals. Charge each supplied expanded reference once, including laps. Avoid expanding all pieces of every lap.
- Deduplicate crossing references with per-owner epoch stamps, retaining first occurrence.

Count operations on doubling fixtures for points, supplied intervals, repeated crossing references, high-degree joins, many visits, repeated laps and long stored routes. Include adversarial repeated-crossing polylines and separate counts of supplied proof records, indexed intersection evaluations and offline transform intersection evaluations. The loader's indexed evaluations must grow with supplied hits, never `P×W`.

Offline candidate discovery, sorting and minimum checks are transform work. Physical ranking, existing reciprocal and signal checks, route and traffic setup, threshold preparation and the spatial grid are separate costs. The grid at `RN/locate.rs:74–119` depends on cells and segment-cell references. `SC/traffic_map.rs:304–333`'s exit calculation can require repeated graph passes.

There is no end-to-end linear-load claim. Measure decoding, validation, fold, remaining map setup, traffic setup and fixed-step work separately. Require zero station accumulation and correspondence construction in the 60 Hz step.

### 9.2 Cost of shifted-paint correctness

Let `b_v=|B_v|` and `c_v=1+b_v` from §6.2.

- Construct the reverse threshold closure once, using a deduplicated worklist and reverse adjacency. With fixed-width keys and radix indexing the bound is `O(32 × Σ_v c_v(1+indegree_v))` operations, with `O(Σ_v c_v + E)` stored records and scratch. Charge any comparison-based set or sort's actual logarithmic factor.
- A forward query finalizes at most `c_v` states per reached original. Charge `Σ_reached c_v(1+outdegree_v)` relaxations, queue work and result ordering separately. Threshold lookup takes at most 32 binary comparisons. Use scratch proportional to touched states.
- With no paint preceding the start of its original there are no positive thresholds. Ordinary shortest-distance reach and traffic walks retain one state per original per direction.
- The finite `f32` domain supplies a termination proof, **not a practical resource ceiling**. Different suffixes can induce many distinct thresholds. Count threshold states, queue occupancy and construction probes on equal and unequal repeated forks, short positive cycles, no-progress cycles, the district and stress grids.
- Set reviewed setup memory and work ceilings before allocation and before growing the worklist. On exhaustion return a named setup resource error. Never silently omit a threshold or replace the 5 cm permission with a minimum original length.

The independent 512-graph experiment visited 35,435 distinct arrival states in its exhaustive reference and finalized 2,341 threshold-class states. The largest threshold set contained 12 entries. These are operation counts for that small arithmetic experiment, with no claim about city costs.

[T-2236] must establish its stronger reachable-link bound on the actual implementation, including this exceptional case. If the measured or proved additional state prevents that bound within the supported domain, take the cost/domain choice back to technical review. Keep the existing known gap until evidence settles it.

### 9.3 Dynamic route length

`SC/traffic.rs:137–149,354–358,773–784,1369,1444,1510,1569,1934,2069,2230` uses `u16` cursor and grant fields and increments before testing exit.

Use one checked route-index representation for construction, step, grant and restore. A private `usize` index with checked serialized conversion is sufficient for supported targets. Remove narrowing casts throughout production and fixtures. Check route-size arithmetic before construction. Test exit before attempting to index a successor. Validate waiting arrivals, active routes and grants on restore.

Keep three distinct tests.

1. `measured_grid(2)`, seed 3393, entry 0, arrival 0, 11,000 artificial intervals per internal run. The old dynamic route has 66,009 links (`project/reviews/T-2107/plan-5.answer.json:358`). The folded route must preserve the short original movement sequence, snapshot, restore and exit.
2. Genuinely authored dynamic routes of **65,535 and 65,536 links**. Exercise the last connector grant, last lane, restore immediately before exit and final increment in both debug and ordinary release tests. Require one exit event, no wrap and no stale grant. Include a grant index beyond `u16::MAX` on a longer control.
3. A long stored exercise route with repeated visits and crossing references. Measure its validation independently of dynamic arrival construction.

The future movement splice and fallback constructors must use the same invariant.

### 9.4 Matched timing

`SC/traffic_tests.rs:3955–4011` has player-present comparisons. The existing measurement at `:5673–5758,5781–5783,5819–5852` explicitly passes `None`.

Add an ignored `one_step_of_the_traffic_measured_with_player` before any behavioural edit. Use the same grid sizes 10/24/72, seeds `0x2105_0100`, `0x2105_0500`, `0x2105_2000`, counts 100/500/2,000, warm-up, one settling minute and 10,800 measured steps. Supply a deterministic on-road player during warm-up, settling and measurement. Confirm that the player is located and participates in the measured workload. Keep timers in the test only.

Run both measurements before and after on the same host, build mode, compiler, traffic data and seeds. Record command, date, machine, load phases, peak memory, median, p99, worst, physics time, actual counts, entries, exits, queues and standing share. Compare repeated runs.

### 9.5 Authorization and input safety

Worlds are local simulation inputs. No new permissions, remote service, tenant data, PII or network access. The renderer reads drawing data only. Keep the fixed clock, keyed traffic draws, one-step snapshot and plain arithmetic rules.

FNV identifies contents and provides no authenticity guarantee. Validate correctly fingerprinted malformed bodies.

Before allocation check byte sizes, aggregate decoded storage, sequence counts, ID conversions, arithmetic, transform output and grid budgets. Bound input reads at `SS/src/scenario.rs:144–154` and `GB/lib.rs:1263–1275`. Decode a bounded borrowed envelope and enforce sequence budgets before reserving vectors. Check finite extents, axis counts, products and total segment-cell references before grid allocation. Include signal tick sums (`RN/signals.rs:20–35`), threshold budgets and fallible reservations.

Measure peak memory including input bytes, decoded records, prepared segment arrays, interval and owner tables, membership buckets, crossing stamps, ranking scratch, partial output, serialization buffers, grid, threshold sets and traffic indexes.

[T-2310]'s plan must set concrete byte, element, cell, reference and output ceilings from measurements of the district and supported stress grids. [T-2311] must set the additional threshold-work ceilings. Test immediately below, at and above each ceiling, including a tiny pack with an enormous finite bounding rectangle. No numerical ceilings have been established by the current baseline.

## 10. Red-first evidence and regressions

### 10.1 Design acceptance

| [T-2309] acceptance at `project/tasks/T-2309.md:64–67` | Evidence in this design build |
|---|---|
| 1. Reviewed plan and responsibilities | Archived answer, logged actual `build` verdict, boundary table, work-log links from [T-2234] and [T-2107]. |
| 2. Lane, junction, transformations and ownership | Executable A/B/J/C, lateral route, unequal-origin neighbour and continuation, repeated vertex, raw cutter, endpoint, station and four-line pilot examples. |
| 3. Equivalence and validation | Independent authored records, exact coverage including the leading gap, positive and negative variants, false repeated pairing, original ambiguity, shuffled pieces and original bijections. |
| 4. Format, arithmetic, cost and consumers | Version and migration contract, arithmetic transcripts, threshold-class proof and tests, counter growth, consumer matrix and execution gates below. |

From the repository root, the proposed evidence command is:

```sh
python3 -B project/reviews/T-2309/mapping_evidence.py
```

First exercise the legacy predicates against independent answers and demonstrate the discrepancies. Then require the corrected reference to pass. Include a deliberate new discrepancy that fails and a corrected case that passes. Capture the results under the review directory.

For the three new counterexamples, record the first divergence explicitly.

| Counterexample | First comparison | Physical reference |
|---|---|---|
| Shifted paint at merge | First `stop_lines_ahead` query at horizon `3/128`, direct branch visited first | One line at `3/128`. The shorter arrival alone gives none. |
| Unequal neighbouring origins | First stopped evaluation at B50, `x=30` | On route at A30, 20 m remaining, no finish. The current judge finishes. |
| Repeated crossing | First retained row in the malformed correspondence | A10 pairs with B10. The locally authentic A10/B70 combination cannot carry certification. |

The third example refutes plan 3's proposed checker. Format 2 has no persisted paired-piece certificate. Record that distinction.

### 10.2 Before the fold changes behaviour

The first production implementation stage is **test-only**, before introducing the fold or changing projection.

Run the linked structural reproductions through affected Rust consumers on the legacy representation. Include actual passage faults, held arrival speed, moving-player approach, shifted ring and fork, ordinary neighbour completion, continuation conversion, lateral overlay, sampled station union, bend and bridge label. Land them in their linked tasks first or include them as the first stage of [T-2310]'s reviewed build.

Add the repeated-crossing transform test against the current grouped cutter at this stage. Demonstrate the false local certificate in a test-only record checker. When format 3 decoding is available, make the correctly fingerprinted malformed pairing and leading-gap cases fail before implementing their acceptance checks.

Capture the guarded cyclic failure, ordinary route-display trace and two matched timing baselines before behavioural edits.

For every discrepancy record the task, class, seed, original inputs, transform order, first divergent query or tick, predicate, expected reference, observed result, measured error in the compared units, executable test, command and output. Preserve recorded historical behaviour separately from the new result.

Only individually named, measured expected failures may survive between stages. No broad panic, relaxed discrete assertion or resampling. Promote each to an ordinary passing regression when its fix lands, including the seeded bend as soon as the fold fixes it. Structural choices, safety and all unlisted differences remain unconditional. No exception survives the relevant acceptance gate.

### 10.3 Consumer coverage

Extend the three rule 13 suites.

- `DG/tests.rs:566–695` — retain seeds from `0x5EED_0500`, 24 cuts and 1,500 extra points. Remove the 1 mm allowance and `<149` filter at lines 625 and 685. Compare ordered, complete inclusive horizons. Exercise `length`, `vertex_stations`, `point_at`, `project`, `locate_lane`, `locate_connector`, `locate_on`, `locate_along`, `run_around`, `junction_at`, `on_carriageway`, `stop_lines_ahead`, `paths_ahead`, signals, controls and limits.
- `SS/tests/scenarios.rs:457–589` — retain `0x5EED_0501` with 60 cuts and `0x5EED_2280` with 600. Compare physical ownership, membership, resolved progress, instructions, faults, attempt and finish at every tick of the recorded district drives. Include the exact departure in `D/data/scenarios/district-route-clean.toml:6–19`.
- `SC/traffic_tests.rs:859–904,2099–2124,3955–4011` — retain `0x5EED_4301/4302` and `0x5EED_4901…4903`. Compare keyed arrivals, entry and exit ticks, front/rear ranges, priority, amber onset, stop and decision distances, braking, following gaps and physical poses. Include the player, permutations and actual crossing and room checks.

For all three compare direct, generated, serialized and reloaded variants, one-lane unequal subdivisions, both densification orders and renumbered originals. Preserve all existing discrete assertions, no-overtaking, no-overlap, conflict, replay and take-over checks.

### 10.4 Build-session commands

From `driving-simulator/`, run the workspace gate before and after each implementation child and on the combined checkout.

```sh
nix develop .. --command cargo fmt --all -- --check
nix develop .. --command cargo test --locked --workspace --no-fail-fast
nix develop .. --command cargo test --locked --workspace --all-targets --no-fail-fast
nix develop .. --command cargo build --locked --workspace --examples
nix develop .. --command cargo clippy --locked --workspace --all-targets -- -D warnings
```

Run the ordinary release suite containing the dynamic route boundaries, without an ignored-test filter.

```sh
nix develop .. --command cargo test --locked --release -p sim-core --lib --no-fail-fast
```

Run the legacy and final matched benchmarks separately.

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

### 10.5 Game checks

For bridge or game changes run **every headless check** in the [game checks table], lines 44–138, with its individual frame counts, fresh folders and replay-generation commands. Run both drawing rates. Require each positive scene's printed `OK`. A zero exit at the frame limit is insufficient.

Generate recordings with the corresponding build on each side. Run the ordinary comparison with `--baseline` pointing to the earlier trace and the test-support sweep (`G/tests/route_display_queries.gd:1–8,476–485,707–727`). Preserve the one-plan and per-state query counts. Explain corrected trace differences individually against the independent position reference. Keep an exact corrected comparison after review. Serialize bridge builds and restore the ordinary library (`D/run.sh:20–29`).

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

### 10.6 Window session

No window is needed for this design child. For the drawing and route-display changes, run these commands from `driving-simulator/` with the ordinary bridge.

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

Check all sample vectors, actual stroke counts, both crossing pictures, route endpoint and map labels. Require `ZEBRA FOLLOWS ROAD OK`, verified `main-road.png` and `cross-street.png`, and matching `SCREENSHOTS OK` and `PICTURE OUTPUT OK` counts. Inspect district views at both sizes. If the expanded street scene needs more frames, establish and document its measured limit in the painter's plan.

For fault-list pictures and contact descriptions affected by the server or bridge change:

```sh
run="$(mktemp -d "$PWD/local/checks/row_window.XXXXXX")"
nix develop .. --command cargo run -q --example replay_after_a_fault -- \
    "$run/after_a_fault.replay"
./run.sh --resolution 1280x720 --log-file "$run/check.log" \
    res://tests/row_gone.tscn --quit-after 3000 -- --run-dir="$run"

for size in 1280x720 960x540; do
    run="$(mktemp -d "$PWD/local/checks/contact_window.XXXXXX")"
    nix develop .. --command cargo run -q --example contact_replay -- "$run"
    ./run.sh --resolution "$size" --log-file "$run/check.log" \
        res://tests/contact_details.tscn --quit-after 40000 -- --run-dir="$run" \
        || exit 1
done
```

For traffic drawing and frame-cost verification:

```sh
./run.sh --resolution 1280x720 res://tests/traffic_pictures.tscn
./run.sh --resolution 1280x720 res://tests/traffic_frames.tscn
```

Record actual results, frame coverage and picture review. No visual result is claimed in this plan.

## 11. Documentation and handoff

I measured the current bodies with `splitFrontmatter` and `pageSize` (`project-tracker/packages/core/src/markdown.ts:14–21`, `docshape.ts:39,844–849`). The limit is **20,000 characters** per page, excluding the tracker's generated blocks and reference paths.

| Page | Current characters | Change |
|---|---:|---|
| [System model] | 19,930 | **[T-2309].** Compact rule 13 evidence at lines 190–198. Keep the promise verbatim. Name [T-2308], [T-2306], [T-2179] and each outstanding [T-2313] through [T-2321] gap in “Not kept yet”. Retire each only on passing evidence. |
| [Road network] | 19,987 | **[T-2309].** Replace repeated explanation with a link to the topic. Preserve current behaviour and gaps. Update lines 101–103,149–165,193–203,220–236,244–245,264–279 as the children land. |
| [Original lines and subdivisions] | 0, new | **[T-2309].** Current cutter behaviour, reviewed coordinate contract, examples, validation, boundaries, costs and rollout. Distinguish proposed and installed behaviour. |
| [Generator] | 7,251 | Pack child, authored breaks, correspondence, deterministic regeneration. |
| [Module contracts] | 14,847 | Pack, query and painting children, exposed types, dependency direction and replacement contracts. |
| [Simulation] | 19,292 | Pack/query children, compatibility, route progress and drawing coordinates. |
| [Messages] | 9,200 | Query child, reviewed route position transport, wire version and refusal behaviour. |
| [Faults] | 11,179 | Query child, physical passage selection and dated fault evidence. |
| [Traffic], [driver decisions], [traffic checks] | 19,814 / 6,596 / 18,360 | Query child, finite walks, footprint, horizon, braking and regressions. |
| [Step cost] | 4,980 | Matched player-absent and player-present measurements. |
| [Game], [drive], [game checks table] | 19,607 / 18,293 / 19,094 | Query and painting children, bridge facts, guidance, phase, ownership and rendered checks. |

Use the new topic to relieve the near-full pages. Keep the detailed evidence in the review directory. Remeasure every edited page. Create the topic from the tracker template before editing, as the [documentation rules], lines 35–53, require.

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

Retain an **independent recorded change review** before handoff, separate from plan review ([reviews], lines 35–55,128–153, `AGENTS.md:123–131`). Include the reference program, results, documentation and scoped changes. Test findings, fix confirmed material issues, record rounds and unresolved follow-ups.

The session's Claude review follows the Codex build. Record what changed, boundaries, verification and skipped checks in the three-part handoff, then set `status=review` and check again ([workflow], lines 202–218). No self-approval, commit or push.

## 12. Risks and open decisions

1. **False agreement after folding.** Independent authored records, physical answers, frozen historical inputs and intentional mutations are required alongside fold-byte equality. A matching fingerprint establishes neither correctness nor authenticity.
2. **Shifted-paint cost.** The threshold construction has a finite correctness argument and a small independent reproduction. Its practical worst case and [T-2236]'s stronger cost gate remain unproved. Measure them before selecting resource limits. A geometric restriction or change to the 5 cm allowance would require a separate reviewed decision.
3. **Neighbour coverage and guidance.** Use the outline midpoint for scoring. I recommend carrying its resolved route position to the bridge. The existing display uses centre-of-mass projection. Whether visible distances should change on otherwise unaffected drives is a UX choice the task does not settle. Record the measured alternatives for the owner before changing that convention. The technical transport and protocol bump require explicit review.
4. **Repeated intersections.** Format 3's certified representation deliberately excludes multi-segment originals. The transform retains the complete occurrence proof. If a future consumer needs persisted paired-piece identity on general curves, it needs a reviewed stronger proof and cost model.
5. **Original ambiguity.** The named driving refusal and separate drawing view need the plan review's explicit acceptance. Driving through genuinely indistinguishable owners would need a further decision defining ownership. Identical artificial pieces and the reciprocal-centre painting fixture remain accepted.
6. **City and pilot scope.** General curved cross-sections, displaced lane-change places, stacked-road ownership and scored multi-lap progression remain open design work. [T-2107] still has to prove physical clearance, safe interacting movements and finite fallback for every admitted place.
7. **Evidence outstanding.** Format 3, the checked fold, new projection, actual route and traffic implementations, dynamic-route boundaries, matched timings and rendered results remain unverified until their respective builds. This read-only round supplies the plan and baseline, with no `build` verdict.

## 13. SHA-256 prefixes

First 16 hexadecimal digits, computed and rechecked against this checkout. Paths are relative to their directory heading. Newly proposed files have no current digest. The prebuilt binaries and private handover inputs are identified separately.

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
T-2280.md                         58874731fb2cbc3a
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
T-2280.md                         18c95a39d3c3e9a9
T-2309.md                         9f95df47c34f445d
T-2328.md                         14f325869c49021a

project/reviews/
T-2107/plan-5.answer.json         5676512dfd00e9ea
T-2309/plan-1.md                  61daee71aa79d2e3
T-2309/plan-1.answer.json         7d29b4e15685f813
T-2309/plan-2.md                  825f8b695b22b3b4
T-2309/plan-2.answer.json         eae4d97921400321
T-2309/plan-3.md                  8a3238fce433bbd9
T-2309/plan-3.answer.json         2337ca963459faec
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
sim-core/messages.md              dadda6cad92e3156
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
signals.rs                        7a5d4ba20211d093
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
src/judge.rs                      db52d0d2f0950f6f
src/street.rs                     ebd055373e484ef9
src/street_tests.rs               a1a02302e9f454ab
src/traffic.rs                    c73a0eb6b1001d95
src/traffic_map.rs                6d0c3ca2260b1b9e
src/traffic_tests.rs              72946774ea516e8b
src/snapshot.rs                   b230bcb72349bcbf
src/replay.rs                     8803f3c8afe3674d
tests/traffic_setup.rs            d99a9fed3f6429a8
tests/world.rs                    b4c1b8a7eed386b3

driving-simulator/crates/sim-protocol/src/
lib.rs                            b0b9d7ef3d7d45e3
codec.rs                          bf8612a000e4ccfd

driving-simulator/crates/sim-server/
tests/scenarios.rs                43cc2123af59c8f7
tests/traffic_choice.rs           596d4eb5a4e245c6
examples/contact_replay.rs        5d5957390793c2e6
examples/replay_after_a_fault.rs  0b7253e6a9e814cf
examples/route_display.rs         61e467688b66ac12
src/convert.rs                    9d4a65bffa36f3ad
src/scenario.rs                   73d6cdf27ebd06dc
src/bin/sim-headless.rs           bfef682dd824b23e

driving-simulator/crates/godot-bridge/src/
lib.rs                            30885a8b903979d5
streets.rs                        cd569c0c7c8999ff
route_work.rs                     cfe41b26b45b1203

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
tests/row_gone.tscn               14864e3ccdb010c1
tests/contact_details.tscn        b0ffb273135882d8
tests/traffic_frames.tscn         8fd3e4b9d6a6100c
tests/traffic_pictures.tscn       e2c6d27c2e0fdb29

driving-simulator/target/debug/ (prebuilt baseline)
sim-headless                      2b181c148f2e1f93
deps/road_network-96e2c65d59836d98 e6923df69a707089
deps/district_gen-294aed6c0c884dd3 48eba9634ce249ed
deps/sim_core-66555dde34081c18     a69e6c290cc0bc24

.git/claude-handover-2026-12-06/sim-extra/T-2309/
plan-2.md                         825f8b695b22b3b4
plan-3.md                         8a3238fce433bbd9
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
[T-2280]: http://127.0.0.1:4400/t/T-2280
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
[Messages]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/messages.md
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