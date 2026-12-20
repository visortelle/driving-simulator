# Plan: T-2190, every vehicle leaves a large road network within the traffic's time limit, or the limit is the network's (plan 3)

Plans 1 and 2 had the verdict revise (`project/reviews/T-2190/plan-1.answer.json`, `plan-2.answer.json`). Every point
raised is answered in the last section; this plan is complete on its own. It is plan 2 with item 3 amended as round 2
asked.

T-2190 is built on T-2229's change (each arrival takes the entry lane its route needs; the main road's arrivals 180 an
hour per lane, data version 3), now recorded as its dependency (`depends_on: T-2229`). T-2229 is built and tested in a
copy outside the checkout and lands once T-2183 is approved. T-2190 lands after T-2229 is approved: both edit
`traffic_tests.rs`, `data/traffic/default.toml`, the traffic page and its checks page. The evidence is in
`.git/claude-handover-2026-12-06/sim-extra/T-2190/` and on the work log; `prototype.diff` there is the prototype's
`traffic_tests.rs` against T-2229's build. Line numbers are the checkout's unless marked "after T-2229".

## What is true today

- **The limit.** `leave_within_s = 900` in `driving-simulator/data/traffic/default.toml:76`. The checks read it after
  every step (`traffic_tests.rs`, `Checks::after` from :255); the simulation never acts on it: configuration validation
  reads it (`traffic_data.rs:155`) and it is carried in the serialized configuration. The arrival rates were tuned to it
  on the district (T-2229: 180 an hour; on its five seeds of two hours, in the debug build, the slowest vehicle was on
  the road 489, 630, 572, 592 and 580 s).
- **The grid** (`measured_grid`, :3756): 72 streets each way, 100 m apart, one lane each way; every third vertical street a
  main road at 50 km/h, the others side streets at 30 km/h. A side street stops or gives way where it crosses a main road;
  two side streets cross under lights where both indices are multiples of three, and give way elsewhere. Every street
  runs 100 m past its last junction: 288 entries and 288 ways out.
- **The lights there.** The generator's fixed-time plan (`district-gen/src/junctions.rs:218-284`) gives each single-lane
  arm a phase of its own: the major street's arms 25 s each, the minor street's 12 s each, each followed by 3 s of amber
  and 2 s of all-red, a cycle of 94 s.
- **The run.** The shipped data with both rates doubled and no parked cars, as the measurement test (:3819) drives it;
  2,000 vehicles held by its `hold` (:3827), which delays every entry's next arrival a step while the count is at the
  target; 40 simulated minutes from the moment 2,000 is reached. All grid figures below are from the release build.
- **Seed 0x21052000, the trips.** In every minute's sample no arrival waited at an entry. 17,585 trips entered after the
  10th minute and left: median 170 s, 90 % 283 s, 99 % 434 s, 99.9 % 846 s, longest 1,006 s (trips still on the road at
  the end are not in these figures). All 13 completed trips over 900 s left through an exit at the grid's edge whose last
  junction is under lights giving their approach 12 s of the 94; each stood 176 to 355 s at the stop sign one block
  before, where the queue from the lights filled the block, and 209 to 283 s at the lights. By the last junction before
  the way out: lights giving 12 s, 1,380 trips, mean 265 s, longest 1,006 s; lights giving 25 s, 1,579 trips, mean 208 s,
  longest 593 s; give-way, priority and stop, 14,626 trips, means 159 to 167 s, longest 685 s.
- **The cause of the long stays** is not the distance to a way out but those exits. After six junctions a driver takes
  the path with the fewest junctions to a way out (`to_exit` counts junctions: `traffic_map.rs:256`, read in
  `traffic.rs:917`); a light counts as one junction, its wait not at all. Of 6,000 district routes per seed, 5,778,
  5,761, 5,761 and 5,764 (four seeds) end by that choice.
- **Seeds 0x5EED4021 to 0x5EED4025, every check after every step, the limit lifted.** With the check of plan 1 (bodies
  counted, the first 10 m read on the lane right after the path): every check passes on all five seeds; the slowest
  vehicle 1,226, 1,392, 1,091, 1,330 and 873 s. With the check as it is, seed 0x5EED4025 fails the clear-junction check at
  tick 98,240; the four others pass.
- **That failure is the check's.** At tick 98,240 vehicle 0x200000031 waits to turn left at a give-way junction while
  vehicle 0x4e0000002c stands with its front 1.04 m into the lane after the opposite straight path and 3.36 m of its
  tail on that path. The rules count every link a body covers (`Snapshot::of`, `traffic.rs:1110`) and hold the
  left-turner; the check reads `positions()` (:357), each vehicle's front link only, and calls the way clear.
- **The check has a second case of the same class** (the review's): it reads "the first 10 m after its path" on one
  piece, the lane right after the path (:363 for vehicles, :393 for the player's car). Where that lane is cut 1 m after
  the junction, a vehicle whose rear is 5 m beyond the junction stands only on the next piece and is not seen. The rules
  measure the room after a path along the route across pieces (`room_after`, `traffic.rs:1660`), as rule 13 asks.
- **How the tail stayed on the path** (a defect of the traffic's rules, outside this task). At tick 97,317 0x4e0000002c
  entered that path when the queue on the lane after it had its last rear 9.96 m in, room for one; the vehicle ahead of
  it on the same path, 0x5000000068, took that room. `room_after` scans the links after the path (`route[k + 1..]`), not
  the road users on the path ahead of the driver.
- **The checks' cost.** For each waiting vehicle the clear-junction check scans every vehicle, with a linear search for
  each one's dimensions and next path (`next_path_of`, `traffic.rs:2041`), and finds the waiting vehicle's own path by a
  linear search too. Timed over the first 18,000 steps of a seed, the climb to 2,000 included, all checks together took
  2,665 s (148 ms a step on average); with the scan replaced by maps worked out once a step, 12 s (0.67 ms).
- **The traffic page is over its size budget after T-2229.** By `docs.size`'s measure (`pageSize`, `docshape.ts:844`;
  20,000 characters, an error in `track check`) T-2229's built README measures 20,387. T-2229 moves the route walk's
  detail to a topic page beside it before it lands, which leaves the README near 18,800; T-2190's page edits assume that.

## The choice

**The acceptance's second outcome: the limit is the network's.** The 900 s is the district's promise, set with the
district's arrival rates; another network is driven with its own traffic data, its rates and its limit together. The
grid's slowest vehicles come from its lights at the exits, a property of that network, with no rule broken and no
vehicle stuck for good.

How: the limit stays a value of the traffic data a network is driven with, read by the checks as today. The shipped
file is the district's, and its comment says so. The grid is driven with its own data, written once in the tests
(`grid_data`): the shipped data with both rates doubled, no parked cars, and a limit of 1,800 s, against a slowest
vehicle of 1,392 s on five seeds. The 1,800 s is a measured threshold for this workload and these seeds, not a
guarantee: a failure is investigated before the limit is raised.

Not chosen:

1. **Drivers choose the way out by its time, the lights counted.** It would likely move load off the lit exits, but
   about 96 % of the district's routes end by that choice, so it can change many district routes, the recorded drives
   with traffic and T-2229's figures. It adds a cost model with values of its own to the walk, and costs must not depend
   on how lanes are cut (rule 13). A design change of its own: proposed to the owner, not filed.
2. **The grid without lights at its edge.** Untried; it would fit the network to the promise, and the grid also feeds the
   step-cost page.
3. **A longer limit in the shipped file.** The district's promise would weaken for another network's sake.
4. **Fixing `room_after` here.** It changes every network's traffic and the district's recordings: proposed to the owner,
   not filed. The page records it as a known gap meanwhile.

## The class and its rule (system model, rule 25)

**The class:** the clear-junction check places a road user other than where the rules place it. Case 1: a body counted
at its front only (the tail of seed 0x5EED4025). Case 2: the first 10 m after a path read on one piece of a cut lane.
**The rule**, written on the checks page and kept by the code: the check places every road user as the rules do, on
every link its body covers, and measures the first 10 m after a path along the driver's route across pieces, the
player's car included. A seeded test walks the class (item 3).

## What is built

1. **The clear-junction check, by the rule** (`traffic_tests.rs`, `Checks::after`). The loop over vehicles goes over the
   cars themselves (`run.traffic.cars`), so no vehicle is searched for. Once a step, for every car: every link its body
   covers, walked back from its front along its route as `Snapshot::of` walks it, with its rear's distance along each
   (`on`, by link); and its next path within 60 m (`coming`, by path, from `next_path` as `next_path_of` uses it). A
   waiting car's way is busy when another road user is on its path or a conflicting one; or comes to a conflicting path
   within 60 m; or is in the first 10 m after its path: walking its route's links after the path with their running
   offset, as `room_after` walks them, someone on a link with offset plus rear under 10 m. The player's car: a sample of
   its outline located within those 10 m counts, by the same walk; its other places are unchanged. On an uncut network
   with bodies within one link the verdicts are the old ones.
2. **The long run on any network**: `long_run_on(map, data, held, seeds)`; `long_run(seeds)` calls it with the district,
   the shipped data and no target, and keeps its printout. With a target held: `hold` (moved out of the measurement test,
   which then uses it) delays every entry's next arrival a step while the count is at the target; the target must be
   reached within 30 simulated minutes, or the seed fails saying so; the minutes count from then; after every step of
   them the count must stay within a tenth of the target, or the seed fails with the tick and the count; the printout
   adds when the target was reached and the least and most vehicles while held. The checks run after every step from
   the start.
3. **The class test, extended**: `the_clear_junction_check_is_defined_by_the_junction_alone` (checkout :3355). Each case
   is drawn once and run on two networks: the district, and the district cut across the road at a seeded 1 to 9 m after
   the start of every lane that leaves a junction (`cut_across` with the tests' `across`; pieces down to `MIN_PIECE_M`,
   0.5 m). A cut across the road also cuts the opposite lane, about 1 to 9 m before its line: on the cut district both
   the first 10 m after a path and the last metres before a line span pieces. Every road user and the player's car are
   placed by distance from a junction path's line: before it along the incoming lanes joined end to end, on the path,
   or past its end along the outgoing lanes joined end to end. Each road user's route reaches back over its whole body,
   so its body is where the distances put it on both networks. The waiting driver stands 2 m before its line, as today.
   A case the joined lanes are too short for is left out on both networks. On each network the check's verdict must be
   the scene's: caught exactly when the junction is clear. Two new scenes: 10, a road user on a conflicting path with
   its front 0.2 m to its length less 0.2 m past the path's end, its tail on the path (held); 11, a road user whose rear
   has just left a conflicting path, 0.05 to 5 m past its end, on a lane other than the one after the driver's path
   (caught). 400 cases; on each network every scene seen at least 10 times, each of scene 7's three placements of the
   player's car at least 5 times, at least 60 caught and 60 held. The fixed tail fixture of plan 1 is dropped: scene 10
   holds it.
4. **The grid's data and its test.** `grid_data()`: the measurement grid's traffic data with its limit, used by the
   measurement test too (which does not read the limit). The test `traffic_keeps_its_rules_on_a_large_grid` (ignored;
   run by hand in the release build): the grid of 72 streets each way, `grid_data()`, 2,000 vehicles held 40 minutes,
   seeds 0x5EED4021 to 0x5EED4025, every check after every step, the limit of 1,800 s included.
5. **The data file's comment** on `leave_within_s`: the district's limit; another network's traffic data sets its own
   (T-2190). A comment only: no value changes, the version stays 3.

## Tests and evidence

- **Item 3, red then green.** Against today's check the extended test fails with its seed printed (scene 10 on both
  networks; scenes 5 and 7's third placement on the cut one); with item 1 it passes. Three mutants of item 1 each fail it: fronts only;
  the first 10 m read on the lane after the path alone; a body taken 1 m longer than it is (scene 11). Their outputs
  are kept.
- **The one-way comparison**, kept in the copy only: with item 1, every way today's scan finds busy is busy, on a grid
  of 24 streets with 500 vehicles held 10 minutes and on the district's three seeds in full (plan 1's figures: bodies
  alone made a way busy in 34,624 vehicle-steps of 735 vehicles on the grid, 2,643 of 43 on the district). It cannot
  show that the new busy verdicts are right; item 3's scenes 6, 8 and 11 are the independent check that clear junctions
  are still caught, a tail that has left included.
- **Item 4 on its five seeds**, with its command and output in the handoff: every check holds, the limit included; the
  slowest vehicle and the count's range while held printed per seed.
- **The district** as before: `traffic_keeps_its_rules_over_several_seeds` (in the suite), its full twin and
  `traffic_keeps_its_rules_for_hours` with T-2229's figures; `cargo test -p sim-core`.
- **The measurement test** unchanged in behaviour: its counts (when the target was reached, entered, left, the share
  standing, the waiting, the longest on the road) the same for the same seeds before and after (the before is in the
  evidence folder, `t2190-measure-before.txt`).
- **The cost**, measured as rule 12 asks: `Checks::after` timed alone, today's and item 1's, over the same 600 steps with
  2,000 vehicles held on one seed (the traffic is the same in both, the checks read it only), with the work behind the
  cost model printed beside it: the body-link entries a step, the links per body, the conflict pairs per waiting path
  and the occupants read per lookup; and item 4's time a seed; each with its command, the machine and the date.
- **Acceptance comes from the final integrated files**: item 4's five seeds, item 3's red and green and the mutants'
  outputs are run again after the port; the prototype's logs are not acceptance.

## Documentation

- `docs/driving-simulator/sim-traffic/README.md` (after T-2229's split): the gap line tagged T-2190 removed; in the
  arrivals section, the limit belongs to the traffic data a network is driven with: 900 s on the district; on the grid,
  1,800 s, its slowest vehicles waiting at the lights of its edge's exits. A known gap, marked with the traffic's task
  T-2097 until the owner decides on a task of its own: the room after a junction path does not count the road users on
  the path ahead, so two can take room for one and the second stands with its tail on the path, holding those whose
  paths cross it. The Limits section's "keep every rule" points at that gap.
- `docs/driving-simulator/sim-traffic/checks.md`: line 37, every vehicle leaves within the limit of the traffic data it is
  driven with; the rule of the class under the clear-junction definition; a paragraph on the grid's run with its
  figures; a row in "Run by hand" with its command written out in full with `--release`; the class test's row.
- `track docs touch` on both; the docs lint; `track check`.

## Performance, authorization, boundaries

- **Performance.** Item 1 removes the full scan for each waiting vehicle. Its cost a step for n vehicles: one walk over
  each car's body links and its route to 60 m ahead, into ordered maps (O(n log n)); then, per waiting car, its own path,
  its junction's conflict pairs and at most 10 m of its route, each lookup O(log n). The rest of the checker is
  unchanged: the boxes sorted along x (O(n log n)) and compared with those within 12 m along x, linear while vehicles
  spread along x and quadratic at worst; the band and collider checks, linear. The figures come from the measurement
  above. Item 4 runs about 30 minutes in the release build and is ignored. Nothing in the simulation changes.
- **Authorization.** None: test code, a data comment and pages; no player data, no service.
- **Boundaries.** Test code in `crates/sim-core/src/traffic_tests.rs`, a child module of `traffic` that already reads
  its private `next_path`, `Car` and the give-way data; one comment in `data/traffic/default.toml`; two pages. No module
  boundary moves and no public surface changes. No scenario input and no recording format changes; like any change to
  sim-core's code it changes the build id (rule 5), so snapshots and replays saved by an earlier build are refused.

## Order, coordination and risks

- Built in a copy of T-2229's build; ported after T-2229 is approved, as one patch, with the hashes of the checkout's
  files checked first; every acceptance run repeated on the final integrated files.
- The session building T-2203 hears "T-2190 starts now" before the first edit under `driving-simulator/crates/` or
  `data/`, as agreed for T-2229.
- Risks: another seed may outlast the 1,800 s and the test then fails naming the vehicle; a check may fail at this scale
  on a seed not yet run; the count may leave its tenth on a seed, which the test then reports. The hashes of the
  checkout's files and the pages' sizes are checked again at the port, after T-2229's split.
- The pages say "every check holds" apart from the room after a path: that defect is a known gap that no check covers
  yet, not a check that passes.
- Proposed to the owner, not filed: (a) drivers choose the way out by its time, the lights counted; (b) the room after a
  junction path counts the road users on the path ahead of the driver.

## Answers to plan 1's review

- **Disagreement 1 (the first 10 m depends on cuts):** agreed; the class and its rule above, item 1's walk along the
  route, item 3's cut district and scenes 10 and 11; the fixed fixture is dropped.
- **Disagreement 2 (the held workload):** agreed; item 2 bounds the climb to 30 minutes and holds the count within a
  tenth after every step, reported.
- **Disagreement 3 (the cost claim):** agreed; the loop reads the cars directly, so no per-waiter search remains, and
  the claim is the cost model above with a measurement under rule 12.
- **Missing:** the dependency is recorded and the task's Why now gives the investigation's cause; `links.code` and
  `links.tests` are set at the build; the room limitation stays visible on the page; the build-id effect is under
  Boundaries; the grid test's release command is written out on the checks page.
- **Claims corrected:** the district's figures are from the debug build; 176 to 355 s and 209 to 283 s; the entries
  were empty in every minute's sample, not after every step; options 1 and 2 are stated as likely or untried; the timing
  includes the climb and every check.

## Answers to plan 2's review

- **Disagreement (incoming placements on the cut district):** agreed; item 3 places the waiting driver, the queued and
  approaching road users and the player's car by distance across the incoming pieces too, with whole body routes, and
  draws each case once for both networks, so a case the joined lanes are too short for is left out of both alike.
- **Missing (scene 7's placements):** counted one by one on each network, at least 5 each.
- **Risks:** the checks' wording keeps the room defect apart; the cost measurement prints the work behind each term;
  acceptance is rerun on the integrated files; hashes and page sizes are checked again at the port.
