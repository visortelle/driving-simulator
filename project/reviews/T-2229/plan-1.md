# Plan: T-2229, every vehicle leaves the district within 15 minutes for two simulated hours (plan 1)

Author: claude, 2026-12-08. Every fact with a file and line comes from a read in this session. The measurements come
from throwaway copies of the simulator in my scratch folder, never the checkout, as other sessions test in the
checkout and a traffic change there would break the two recorded drives with traffic.

## What is true today

- **One way in and one way out.** The district's only entries are lanes 8 and 9, the main road's two northbound
  lanes at its south end, each with 240 arrivals an hour. The only ways out are lanes 10 and 11, the same road's
  southbound lanes. Sources: `crates/sim-core/src/traffic_map.rs:244-255` (an entry is a lane with nothing before
  it, rate by its road's kind); `data/traffic/default.toml` `[arrivals] main_per_hour = 240`, "vehicles per hour
  arriving at each entry lane of a main road"; T-2104's topology dump (`.git/claude-handover-2026-12-06/sim-extra/
  T-2104/probe-topology.txt`: `entries [(8, 240.0), (9, 240.0)]`, `to_exit` 0 only for lanes 10 and 11).
- **A route is drawn per lane** (`traffic.rs:877-942`): lanes joined end to end are followed; at each junction one
  path among those from that lane that lead out, by the turning shares 0.2 left, 0.6 straight, 0.2 right
  (`default.toml [turns]`); after six junctions (`max_junctions`) the path nearest a way out. The arrival's lane is
  its entry's (`schedule`, `traffic.rs:851-875`).
- **The topology that overloads one turn.** At junction 9 (z -200, priority), lane 8 has paths 46 (straight into
  lane 12) and 48 (left); lane 9 has 47 (straight into lane 13) and 49 (right). Lane 12 continues as lane 14, whose
  only path is 32, the protected left at junction 6 (signal group 3, green for ticks 1800-2280 of the 4,620-tick
  plan: 8 s of 77 s). Lane 13 continues as lane 15, with 33 (right) and 34 (straight). So every vehicle that enters
  on lane 8 and goes straight at junction 9, 0.6 / 0.8 of them, 180 an hour, must turn left at junction 6.
- **Measured** (T-2104, seed 0x5eed4011): 54 vehicles into lane 12 and 28 through path 32 in 19.7 minutes, about 85
  an hour while the queue grew: what its 8 s carry. A model of today's routes (200,000 routes drawn as `route`
  draws them, over the topology dump; script `routes.py` in the evidence folder) gives 198 an hour into path 32.
- **The checks:** `traffic_keeps_its_rules_for_hours` (`traffic_tests.rs:516-526`, ignored) runs seeds 0x5EED_4011
  to 0x5EED_4015 for 120 simulated minutes each, through `long_run` (`traffic_tests.rs:441`); the leave check is
  `traffic_tests.rs:322-328` against `leave_within_s = 900`. It fails on all five seeds between 17 and 23 minutes
  (T-2104's `long-run-final.txt`).

## The choice

Four ways were open (the task's own list).

1. **Each arrival takes the lane its route needs** (chosen). A route is drawn over the turns the lanes side by side
   at the entry offer together, and the lane is fixed backward from the turns: a vehicle that will turn left at
   junction 6 enters on lane 8, one going straight or right there on lane 9. This removes the cause: a lane given
   by the entry's schedule, not by the route, forced a turn the driver never drew. The model gives 64 an hour into
   path 32 instead of 198, under the 85 it carries. The lanes' loads change with it: lane 8 takes the vehicles that
   turn left at junction 9 or at junction 6, 0.2 + 0.6 × 0.2 = 0.32 of the arrivals, and lane 9, the outer lane, the
   other 0.68.
2. **Fewer arrivals alone.** A third passes (T-2104), but two thirds do not: with today's routes, 160 an hour per
   lane fails on all five seeds, between 24 and 34 minutes (prototype evidence below). It hides the class: any entry
   whose straight path leads into a turn-only lane overloads that turn.
3. **A longer green or a second left lane at junction 6.** The world's signal plan or lanes change: the light
   timings the player meets change, so most district drives would be recorded again, and the generator serves every
   world.
4. **Lane changes (T-2107).** The full class: a driver changes lanes in the district where its route needs. A task of
   its own (size m), not started. Choice 1 is the part of it at the entry, and T-2107 keeps it: a vehicle entering
   the district still takes the lane its route needs.

**Choice 1 alone is not enough at 240 an hour per lane, and the rate goes down to 180 with it.** With the rule, the
long run stops after 36 to 46 minutes instead of 17 to 23: the jam moves to the way home, the stop-sign left from the
east side road at junction 9 (lane 40, path 57) and junction 6 from the east (lane 3). Every vehicle has to leave by
junction 9, the district's only way out. The runs, all five seeds of `traffic_keeps_its_rules_for_hours` each, the
longest time on the road printed by a scratch-only counter:

| Routes | Per lane an hour | Result | Longest on the road |
|---|---|---|---|
| today | 240 | stops at 17 to 23 min (T-2104) | 900 s |
| today | 160 | stops at 24 to 34 min | 900 s |
| today | 80 | holds two hours, at most 14 to 15 at once (T-2104) | 387 to 429 s |
| rule | 240 | stops at 36 to 46 min | 900 s |
| rule | 220 | stops at 52 to 67 min | 900 s |
| rule | 200 | holds two hours | 598 to 823 s |
| rule | 180 | holds two hours, at most 33 to 38 at once | 489 to 630 s |
| rule | 160 | holds two hours, at most 29 to 32 at once | 447 to 542 s |

**180 an hour per lane** is chosen: the highest rate tried that holds with a margin, the slowest vehicle at 630 s of
the 900. At 200 one vehicle took 823 s, too near the limit for a promise another seed must keep. A quarter fewer
arrivals than today, 360 an hour into the district instead of 480. The arrival rate is grade C, "chosen for this
slice" (`default.toml` header), and grade C allows "tuned to meet a target the file names and checked by the test it
names": the target is `leave_within_s`, the test `traffic_keeps_its_rules_for_hours`.

**Not chosen: the standoff winner's room** (T-2104's observation (b), junction 9). A prototype in which a driver held
only for lack of room after its path never takes the standoff's turn, with the rule, at 240 an hour: seeds
0x5eed4011, 0x5eed4012 and 0x5eed4015 stopped at the same ticks on the same vehicles, 0x5eed4013 and 0x5eed4014
later (49 and 43 minutes instead of 39 and 36), none passed. Observation (a), the 0.5 m/s floor on a standing car's time
of arrival, is not touched either. Both stay as they are; the handoff proposes them as tasks, filed only with the
owner's word.

## What is built

1. `route(ctx, identity, lanes: &[LaneId])` in `traffic.rs`, replacing `route(ctx, identity, lane)`, as the prototype
   has it (`prototype/traffic-rule.diff` in the evidence folder) but for the third point:
   - The walk holds the lanes the vehicle could be on, at first `lanes`. While all of them go on by a lane link,
     they step together. At a junction, the turns are those any of them offers toward a way out (`to_exit` not
     `u32::MAX`), each counted once, in the order first met; one is drawn by the turning shares with today's draw
     (counter 10 + n). After `max_junctions`, the turn of the first path nearest a way out, and of that turn only the
     paths as near. The lanes narrow to the targets of the chosen turn's paths.
   - At the end, the last lane is drawn among those left (counter 9, unused today), and the walk goes back step by
     step, taking the path or lane link that leads to the lane after it, the first in order if two do. The route is
     one chain from one of `lanes`.
   - If the lanes part (some go on by a lane link, others reach a junction), the walk goes on from the first of them
     alone. The prototype panicked there instead; neither the 44 traffic tests nor the district's long runs reached it.
   - With one lane whose paths at each junction differ in turn, the route is today's: the same draw at each junction
     gives the same path, and counter 9 picks the only lane left. No lane of the district has two paths of one turn
     (its 62 paths, T-2104's topology dump). Where a lane has, today's draw weighs that turn once per path, the walk
     once.
2. `schedule` (`traffic.rs:851-875`): the lanes are the arrival's entry lane and the entries beside it the same way
   (the lane's `left` and `right` sides whose `beyond` is `Beyond::Lane { same_direction: true }`,
   `crates/road-network/src/lib.rs:51-83`, followed across), in the entries' order; the arrival's
   lane is its route's first.
3. The step's arrivals (`traffic.rs:383-423`): every entry's due arrivals are scheduled first, then each waits at the
   entry of its own lane, in order of tick and identity; then each entry's first waiting arrival enters where there
   is room, as today. The identity stays the scheduling entry's (`arrival_identity`), the state check's rule that a
   waiting arrival's lane is its entry's (`traffic.rs:787-800`) holds, and no saved field changes: no format version.
   The step's report lists its arrivals in order of tick and identity instead of entry by entry; its one reader, a
   test at `traffic_tests.rs:1445`, collects their lanes into a set.
4. `data/traffic/default.toml`: `main_per_hour = 180` (from 240), its comment "for each entry lane of a main road;
   each arrival takes the lane its route needs (T-2229)", the arrivals' grade line ("tuned so that
   traffic_keeps_its_rules_for_hours holds on its five seeds, the slowest vehicle at 630 s of 900"), `version = 3`.
   Nothing reads the version but the data's label (`traffic_data.rs:108-110`, "default traffic v3"); no test, page
   or file names "traffic v2".

## Tests and evidence

- **The seeded test of the rule, red today:**
  `an_arrival_takes_the_lane_its_route_needs_and_its_turns_keep_the_shares` (`traffic_tests.rs`). Through
  `schedule(&run.ctx(None), e, lane, k, 0)` (the test harness's `Run::ctx`, `traffic_tests.rs:90`) it draws 2,000
  arrivals at each of the district's two entries with one fixed seed, and checks:
  - the first junction's turns are left, straight and right in shares 0.2, 0.6 and 0.2, each within 0.03 (today 0.125,
    0.75 and 0.125, since lane 8 has no right and lane 9 no left);
  - of the routes straight through it, the second junction's turns are 0.2, 0.6 and 0.2 within 0.03 (today 0.5, 0.375
    and 0.125: lane 8's straight routes all turn left at junction 6, lane 9's never do);
  - every route is one chain: each link follows the one before it (a lane link, or a path from that lane and then its
    target), the first lane is an entry, and the last lane a way out (`to_exit` 0);
  - an arrival's lane is its route's first lane.
  With 2,400 routes straight through, a share's standard error is at most 0.01 (at the share 0.6), so 0.03 is at
  least three of them; the seed is fixed, so the test gives the same answer on every run.
- **The long run**, by hand: `traffic_keeps_its_rules_for_hours` on its five seeds with every check, output in the
  handoff. The short version `traffic_keeps_its_rules_over_several_seeds` runs in the ordinary suite.
- **Every other traffic test** stays green as it is (44 passed with the prototype).
- **Recorded drives with traffic**, recorded again with `record_district`, and the scenario test holds every drive:
  - `district-route-traffic-clean.toml`: the recorder searches traffic seeds from 1 for a clean, finished drive
    (`record_district.rs:1073-1077`).
  - `district-contact.toml`: traffic seed 7, timed to the outer lane's first three arrivals (`record_district.rs:
    658-680`: they stand at the red light from 43, 55 and 63 s, and the car moves off at 44 s). With the rule, which
    arrivals take that lane changes. If seed 7 no longer puts the car into a standing queue's back, the recorder's
    contact drive changes its seed or its wait, and its comment gives the new times.
  - The other 32 drives have no traffic. A baseline compare (`project/reviews/T-2151/baseline/`) shows them unchanged.

## Documentation

- `docs/driving-simulator/sim-traffic/README.md`: rules 1 and 3 of "Who is on the road" (lines 43 and 45: the lane
  its route needs), the counters table (lines 121-126: counter 9), "Arrivals and routes" (lines 128-137: 180 an hour,
  the rule), and the known gap tagged T-2229 (lines 258-260) removed. The tool-written Open work block is not edited.
- `docs/driving-simulator/sim-traffic/checks.md`: the paragraph on the run of 2026-12-07 (lines 59-63) becomes the
  run after T-2229, with today's numbers, and what failed before.
- The system model's rule 19 stays true as written (who arrives where and when, with which route, is a keyed draw).

## Performance, authorization, boundaries

- Performance: a route is drawn once per arrival; the walk holds at most the lanes side by side (two in the district),
  a junction's paths a few. The step adds one sort of the arrivals due that tick, almost always none or one.
- Authorization: none; a local simulation, no data leaves it.
- Boundaries: inside the traffic module of sim-core (`traffic.rs` and its tests); `traffic_map.rs`'s entries and
  `to_exit` are read as they are. No new seam; the data file's values and meaning are the traffic's.

## Order, coordination and risks

- The build waits for T-2183's approval: `district-route-traffic-clean.toml` is one of its files.
- T-2100's item 5 (the frame time with 50 road users near, the owner's window): at the harness's spot a headless
  count gives 50 after 5.4 minutes and at most 60 today; with the rule, at most 52 at 240, 51 at 220, 50 at 200 and
  49 at 180, never 50 in 11 minutes. The harness needs 50 for 80 % of each view's frames, so after T-2229 it would
  print "not measured". The approving session was told (2026-12-08 03:39Z) to have item 5 measured before T-2229
  lands; otherwise the harness needs another place or threshold, under game/, T-2150's lane.
- T-2107 later adds lane changes inside the district; the entry rule stays. T-2190's grid has one lane each way
  (`measured_grid`, `traffic_tests.rs:3756-3775`: `lanes = 1`), where the rule changes nothing.
- Risk: a lower rate is a quieter district, a quarter fewer arrivals. Where today's jam stood, it looks much quieter.
  The owner hears of it in the report, with the numbers.
