# Plan: T-2229, every vehicle leaves the district within 15 minutes for two simulated hours (plan 2)

Author: claude, 2026-12-08. Every fact with a file and line comes from a read in this session. The measurements come
from throwaway copies of the simulator in my scratch folder, never the checkout. Their logs, complete, are in
`.git/claude-handover-2026-12-06/sim-extra/T-2229/prototype/`.

## What changed since plan 1 (review round 1: revise)

1. **The walk no longer depends on how the lanes are cut** (disagreement 1, accepted). Plan 1 stepped the candidate
   lanes together link by link, and fell back to the first lane where some went on by a lane link and others had
   reached a junction. That fallback depends on where a lane is cut, and rule 13 of the system model forbids it
   (`docs/driving-simulator/system-model.md:179-182`: an answer decided per stretch of a lane). Validation does not make
   the lanes after a turn share their cut points (`crates/road-network/src/lib.rs:332-358` checks only that lanes
   beside each other name each other back). Plan 2 follows each candidate along its lane links to the junction it
   reaches before comparing, so a cut changes nothing (What is built, 1). Where the candidates truly reach different
   places, a keyed draw decides. A test with one lane cut and its neighbour not is red on the prototype and plan 1.
2. **The 180 an hour evidence is attached complete** (disagreement 2). Plan 1's copies were taken while those runs had
   just started. All eight long-run logs are now in the evidence folder with all five seeds each (list in The choice).
   The data file's grade line and the documentation take their numbers from the long run of the built code, not from
   the prototype's (risk 3).
3. **The frame harness keeps its 50** (disagreement 3). Plan 1's "or threshold" is withdrawn; coordination names a
   place or seed with 50 near at the new rate.
4. Added tests (missing 1 and 2): different cuts, two paths of one turn, two paths into one lane, a generated grid with
   two lanes each way, a snapshot with arrivals of both entries in one waiting line, and the waiting lines' invariants
   in the long run's checks (risk 2).
5. Recordings (missing 3): a fresh capture of all 34 recorded drives before the first edit, compared after.
6. The data file's turns comment and its dates (missing 4); the general cost model (missing 5); the measured scope
   in the documentation (risk 1); the source state recorded with every run (risk 4).

## What is true today

- **One way in and one way out.** The district's only entries are lanes 8 and 9, the main road's two northbound
  lanes at its south end, each with 240 arrivals an hour; the only ways out are lanes 10 and 11
  (`crates/sim-core/src/traffic_map.rs:244-255`; `data/traffic/default.toml:72`; T-2104's topology dump,
  `.git/claude-handover-2026-12-06/sim-extra/T-2104/probe-topology.txt`).
- **A route is drawn per lane** (`traffic.rs:877-942`): lanes joined end to end are followed; at each junction one
  path among those from that lane that lead out, each weighted by its turn's share (0.2 left, 0.6 straight, 0.2
  right, `default.toml:79-83`); after six junctions (`max_junctions`) the path nearest a way out. The arrival's lane
  is its entry's (`schedule`, `traffic.rs:851-875`).
- **The topology that overloads one turn.** At junction 9, lane 8 has paths 46 (straight into lane 12) and 48 (left);
  lane 9 has 47 (straight into lane 13) and 49 (right). Lane 12 continues as lane 14, whose only path is 32, the
  protected left at junction 6 (8 s of green in a 77 s plan). So every vehicle entering on lane 8 that goes straight
  at junction 9, 0.6 / 0.8 of them, 180 an hour, must turn left at junction 6. T-2104 measured about 85 an hour
  through path 32 while its queue grew.
- **No district lane has two paths of one turn**: its 62 paths, parsed from the dump.
- **The checks:** `traffic_keeps_its_rules_for_hours` (`traffic_tests.rs:516-526`, ignored) runs seeds 0x5EED_4011 to
  0x5EED_4015 for 120 simulated minutes each through `long_run` (`traffic_tests.rs:441`); the leave check is
  `traffic_tests.rs:322-328`, against `leave_within_s = 900`. It fails on all five seeds between 17 and 23 minutes.
- **A waiting line restores without its entry's identity**: the state check on restore compares each waiting
  arrival's lane with its entry's and never decodes the identity (`traffic.rs:787-800`).

## The choice

1. **Each arrival takes the lane its route needs** (chosen). The route is drawn over the turns the entry lanes side by
   side offer together, and the lane is fixed backward from the turns: a vehicle that will turn left at junction 6
   enters on lane 8, one going straight or right there on lane 9. The model of the routes (`routes.py`) gives 64 an
   hour into path 32 instead of 198. Lane 8 then takes 0.2 + 0.6 × 0.2 = 0.32 of the arrivals, lane 9 the other 0.68.
2. **Fewer arrivals alone.** With today's routes, 160 an hour per lane fails on all five seeds, at 24 to 34 minutes;
   80 holds (T-2104). It hides the class: any entry whose straight path leads into a turn-only lane overloads that turn.
3. **A longer green or a second left lane at junction 6.** Changes the world's signal plan or lanes that the player
   meets; most district drives would be recorded again.
4. **Lane changes (T-2107).** A task of its own, not started; it keeps choice 1 at the entry.

**Choice 1 alone is not enough at 240 an hour, and the rate goes down to 180 with it.** With the rule, the run stops
after 36 to 46 minutes: the jam moves to the way home, the stop-sign left from the east side road at junction 9 (lane
40) and junction 6 from the east (lane 3). All five seeds, two hours each; the longest time on the road from a counter
added only in the scratch copies:

| Routes | Per lane an hour | Result | Longest on the road | Log |
|---|---|---|---|---|
| today | 240 | stops at 17 to 23 min | reaches 900 s | T-2104 `long-run-final.txt` |
| today | 160 | stops at 24 to 34 min | reaches 900 s | `long-base-160.txt` |
| today | 80 | holds; at most 14 to 15 at once | 387 to 429 s | T-2104 `investigation-arrivals-80.txt` |
| rule | 240 | stops at 36 to 46 min | reaches 900 s | `proto-long-run-1.txt` |
| rule | 220 | stops at 52 to 67 min | reaches 900 s | `long-proto-i-220.txt` |
| rule | 200 | holds | 598 to 823 s | `long-proto-200.txt`, `long-proto-i-200.txt` |
| rule | 180 | holds; at most 33 to 38 at once | 489 to 630 s | `long-proto-i-180.txt` |
| rule | 160 | holds; at most 29 to 32 at once | 447 to 542 s | `long-proto-160.txt`, `long-proto-i-160.txt` |

**180 an hour per lane** is chosen: the highest rate tried with a margin, the slowest vehicle at 630 s of 900 in the
prototype; at 200 one took 823 s. A quarter fewer arrivals than today. The arrival rate is grade C, and the header's
grade C allows "tuned to meet a target the file names and checked by the test it names" (`default.toml:12-13`): the
target is `leave_within_s`, the test `traffic_keeps_its_rules_for_hours`. The shipped figures are the built code's.

**Not chosen:** the standoff winner's room (T-2104's observation (b)): with the rule at 240, three seeds stopped at the
same ticks on the same vehicles and two later, none passed (`long-proto-b-240.txt`). Observation (a), the 0.5 m/s
floor on a standing car's time of arrival, is not touched. The handoff proposes both as tasks, filed only with the
owner's word.

## What is built

1. **`route(ctx, identity, lanes: &[LaneId])`** in `traffic.rs`, replacing `route(ctx, identity, lane)`:
   - **Candidates and runs.** The walk holds candidates, each a lane and the links that led to it. At the start, the
     candidates are `lanes`. Before anything is compared, each candidate follows its lane links (`next` holding a
     `Link::Lane`, as today's walk follows them) to the end of its run: the lane before a junction, or a lane with no
     successor. A cut adds pieces to a run and changes neither where it ends nor the order of anything.
   - **At a junction.** When every candidate's run ends before the same junction, the turns are those any candidate
     offers toward a way out (`to_exit` not `u32::MAX`), each counted once, in the order first met. One is drawn by
     the turning shares with today's draw (counter 10 + n). After `max_junctions`, the turn of the first path nearest
     a way out, and of that turn only the paths as near. The new candidates are the targets of the chosen turn's
     paths, one candidate per lane: a lane reached by two paths keeps the first (two paths into one lane).
   - **Different places.** Where the runs end before different junctions, or some at the network's edge, one
     candidate is drawn (counter 8, unused today), and the walk goes on with the candidates whose runs end where its
     run ends. No accepted network of the tests reaches this; a hand-made world may.
   - **The end.** When no candidate has a path toward a way out, the last candidate is drawn among those left (counter
     9, unused today), and its links are the route. The route is one chain from one of `lanes`.
   - **Orders.** Every order the walk uses is the entries' (by start point, x first, `traffic_map.rs`) and each lane's
     successors as the network lists them, which a cut keeps (`crates/road-network/src/transform.rs:35-40`). No lane
     id decides a tie (rule 13).
   - **One lane.** With one lane whose paths at each junction differ in turn, the route is today's: the same draw at
     each junction gives the same path, and counter 9 picks the only candidate. Where a lane has two paths of one
     turn, today weighs that turn once per path; the walk weighs each turn once.
2. **Worked out once** (`traffic_map.rs`, `TrafficMap::new`): for each entry, its candidates: the entries beside it
   going the same way (sides whose `beyond` is `Beyond::Lane { same_direction: true }`, `road-network/src/lib.rs:
   51-83`, followed across), with its own lane, in the entries' order; and for each lane, the entry it is, if any. The
   traffic map is built again on restore (`lib.rs:333`), never saved: no format change.
3. **`schedule`** (`traffic.rs:851-875`): `route(ctx, identity, &candidates[e])`; the arrival's lane is its route's
   first. Its identity stays the scheduling entry's (`arrival_identity`), so every draw keyed by it stays.
4. **The step's arrivals** (`traffic.rs:383-423`): every entry's due arrivals are scheduled first and sorted by tick
   and identity; each joins the waiting line of the entry its lane is (through the index of 2); then each entry's
   first waiting arrival enters where there is room, as today: at most one per entry per step. The report lists the
   step's arrivals in that order; its one reader, a test at `traffic_tests.rs:1445`, collects their lanes into a set.
5. **`data/traffic/default.toml`**: `main_per_hour = 180` (from 240), its comment "...; each takes the lane its route
   needs"; the `[arrivals]` note names it as tuned on 2026-12-08 (T-2229) to `leave_within_s`, checked by
   `traffic_keeps_its_rules_for_hours`, with the built code's slowest time; the `[turns]` comment (line 80) becomes
   "at each junction met, among the turns the lanes the vehicle may be on offer toward a way out"; the header's date
   line (line 11) names main_per_hour's date; `version = 3` with its note. Nothing reads the version but the data's
   label (`traffic_data.rs:108-110`).

## Tests and evidence

Every new test prints its seed when it fails.

- **The rule on the district, red today:** `an_arrival_takes_the_lane_its_route_needs_and_its_turns_keep_the_shares`.
  Through `schedule(&run.ctx(None), e, lane, k, 0)` (`Run::ctx`, `traffic_tests.rs:90`) it draws 2,000 arrivals at
  each of the two entries with seed 0x5EED_2229 and checks: the first junction's turns are 0.2, 0.6 and 0.2, each
  within 0.03; of the routes straight through it, the second junction's too; every route is one chain (each link
  follows the one before), its first lane an entry, its last a way out (`to_exit` 0); the arrival's lane is its
  route's first. Already run in the scratch copies: today's code fails at the first junction (0.109, 0.768, 0.123);
  the prototype passes (0.200, 0.618, 0.182; second 0.197, 0.605, 0.198 of 2,471). Over 40 other seeds the largest
  deviation was 0.023 (median 0.012); today's code misses by 0.075 or more.
- **Cuts change no route, red on plan 1:** `the_arrivals_routes_do_not_depend_on_how_the_lanes_are_cut`. The
  district, and the district with the lane after the first entry's straight path (lane 12) cut once in its middle
  while the lane beside it (13) is not: `cut_across` with a 2 m segment crossing only that lane, then the piece that
  lane 13 does not name back gets a median beside it, so that validation accepts the network. Also the cuts of
  `the_traffic_does_not_depend_on_how_the_lanes_are_cut` (`traffic_tests.rs:532-577`). For 1,000 arrivals per entry,
  each arrival's lane and its sequence of junction paths are equal on both networks.
- **Two paths of one turn and two paths into one lane:** the district with one more path, from the first entry's lane
  straight into the lane the second entry's straight path reaches (13), added to both lanes' links and to junction
  9's paths (validation checks a conflict's form, not that the list is complete, `lib.rs:389-393`; no vehicle drives
  here). Today's draw would give lane 8's arrivals left in 0.2 / 1.4 of cases, 0.071 of all; the walk keeps 0.2, 0.6
  and 0.2, and every route is one chain to a way out. A variant adds the straight path into the lane the first entry's
  left path reaches instead, so that the candidates' runs end at different places: the counter-8 draw sends about a
  third of the straight routes that way, and every route is still one chain to a way out.
- **A generated grid with two lanes each way:** `measured_grid` (`traffic_tests.rs:3756-3800`) with `lanes = 2` on
  its main streets, three seeds: every arrival's route is one chain from one of its entry's candidates to a way out,
  and its lane is the route's first.
- **Snapshots and replays with the new waiting lines.** `crates/sim-core/tests/traffic_replay.rs` (a snapshot in the
  middle of traffic, queued and entering vehicles included, restored into a new simulation and in place, resumes to
  the uninterrupted run's state hash; a replay reaches every key frame's hash), its ignored full twin run by hand. And
  a new traffic test: a district run at the new rate with a player's car standing in the outer entry lane near its
  start (the `Player` given to every step, as `players_car_among_the_traffic` does, `traffic_tests.rs:598`), until
  that lane's waiting line holds arrivals scheduled by both entries; the traffic and the physics round-tripped
  through postcard, `Traffic::check` (`traffic.rs:746-752`) passing; both runs stepped ten simulated minutes, their
  bytes equal (the method of `traffic_tests.rs:1506-1536`).
- **The waiting lines in the long run's checks** (`Checks`, `traffic_tests.rs:232`): after every step, each line is in
  order of tick and identity and every arrival's lane is its entry's; at most one vehicle enters per entry per step;
  every arrival is waiting, driving or gone.
- **The long run, by hand:** `traffic_keeps_its_rules_for_hours` on the built code, its five seeds, every check, with
  the slowest time from a counter kept in the test's own printout; the output in the handoff, the source state's hash
  beside it (the method of `project/reviews/T-2151/baseline/README.md`).
- **Every other test** of sim-core and sim-server stays green as it is; the prototype passed the 44 traffic tests.
- **Recordings.** Before the first edit, `baseline.py capture` of all 34 recorded drives into the evidence folder
  (`project/reviews/T-2151/baseline/README.md`), with a byte copy of `data/scenarios/`. After the change, the 17
  district drives are recorded again with `record_district`; the 15 without traffic must come out byte for byte the
  same, the other 17 drives are untouched, and a second capture compared with the first shows only
  `district-contact` and `district-route-traffic-clean` changed. Recorded in the scratch copy at 180 with the rule:
  the contact drive still meets the standing car, at tick 4089 instead of 4087, with only `vehicle_contact`; the route
  drive is still clean on traffic seed 1. The contact drive's comment (`record_district.rs:658-680`) gets the new
  times from its recording. The scenario test holds all 34.

## Documentation

- `docs/driving-simulator/sim-traffic/README.md`: rules 1 and 3 of "Who is on the road" (lines 43 and 45: the lane
  its route needs); the counters table (lines 121-126: counters 8 and 9); "Arrivals and routes" (lines 128-137: 180
  an hour, the walk); the known gap tagged T-2229 (lines 258-260) removed. A sentence gives the measured scope: the
  district's five seeds hold for two hours, which is no promise for every world, and the large grid's limit (T-2190)
  stays. The tool-written Open work block is not edited.
- `docs/driving-simulator/sim-traffic/checks.md`: the paragraph on the run of 2026-12-07 (lines 59-63) becomes the run
  of the built code; the earlier failures and the prototypes stay in the work log.
- The system model's rules 13 and 19 stay true as written.

## Performance, authorization, boundaries

- **Performance, in general.** Once per traffic map: each entry's candidates (a walk over the lanes beside it) and the
  lane-to-entry index, linear in lanes. Per arrival: C candidates, at most the lanes one way of a road; each followed
  along its run, the paths of all scanned at each junction, the links kept for the route: O(C × the route's links),
  with the walk's bound of today (`4 × lanes` steps). Per step: the due arrivals, almost always none or one, sorted;
  each placed through the index in O(1). No new per-vehicle state; the waiting lines hold the same arrivals.
- **Authorization:** none; a local simulation, no data leaves it.
- **Boundaries:** inside sim-core's traffic module (`traffic.rs`, `traffic_map.rs`, their tests). The road network's
  lanes, paths and sides are read as they are; nothing in the bridge, the game or the server changes. No new seam.

## Order, coordination and risks

- The build waits for T-2183's approval: `district-route-traffic-clean.toml` is one of its files.
- T-2100's item 5 (the frame time with 50 road users near, in the owner's window). At the harness's spot, with the
  rule at 180, a headless count gives at most 49 near in 11 minutes on its seed 1 and 39 to 46 on seeds 2 to 9;
  without a player the district holds at most 33 to 38 at once. So after T-2229 the shipped drive brings 50 near on
  no seed tried, and the harness would print "not measured" (`game/tests/traffic_frames.gd:67`). It keeps its 50.
  Its rule is to measure the drive the game ships (`crates/sim-core/tests/exercise.rs:93-94`); a workload of its own
  (its file names its traffic data, `game/tests/traffic_frames.toml:12`; at 240 with the rule 52 were near) would
  change T-2100's design, the approving session's call. The simplest order is item 5 measured before T-2229 lands.
  The harness file's comment (lines 3-4: 50 near after 6 minutes) becomes untrue when it lands; it is under game/,
  T-2150's lane. T-2229 changes neither file and tells the approving session before it lands. A frame time measured
  before the change names the build it measured.
- T-2107 later adds lane changes inside the district; the entry rule stays. T-2190's grid has one lane each way
  (`traffic_tests.rs:3756-3775`: `lanes = 1`); its limit stays.
- Risk: a quieter district, a quarter fewer arrivals. The owner hears of it in the report, with the numbers.
- Risk: other sessions change shared files while this builds. Every run records the hash of `crates/`, `data/`,
  `Cargo.toml` and `Cargo.lock`.
