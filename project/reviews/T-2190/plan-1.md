# Plan: T-2190, every vehicle leaves a large road network within the traffic's time limit, or the limit is the network's (plan 1)

T-2190 is built on T-2229's change (each arrival takes the entry lane its route needs; the main road's arrivals 180 an
hour per lane, data version 3). T-2229 is built and tested in a copy outside the checkout and lands once T-2183 is
approved. T-2190 lands after T-2229 is approved, since both edit `traffic_tests.rs`, `data/traffic/default.toml`, the
traffic page and its checks page. Every figure below was measured in a copy of T-2229's build, in the release build;
the evidence is in `.git/claude-handover-2026-12-06/sim-extra/T-2190/` and on the work log. The prototype's
`traffic_tests.rs` against T-2229's build is `T-2190/prototype.diff` there: the check and the tail test as planned,
with a one-way comparison against the old scan kept for the evidence, and probes named `t2190_*` that are never
ported.

## What is true today

- **The limit.** `leave_within_s = 900` in `driving-simulator/data/traffic/default.toml:76`, "every vehicle that
  enters has left within this long (checked by the tests)". Only the checks read it (`traffic_tests.rs`,
  `Checks::after`, the loop from :329); the simulation never does. The file's arrival rates were tuned to it on the
  district (T-2229: 180 an hour, the slowest vehicle 630 s on five seeds of two hours).
- **The grid** (`measured_grid`, `traffic_tests.rs:3756`): 72 streets each way, 100 m apart, one lane each way; every
  third vertical street a main road at 50 km/h, the others side streets at 30 km/h. A side street stops or gives way
  where it crosses a main road; two side streets cross under lights where both indices are multiples of three (the
  horizontal one named minor), and give way elsewhere. Every street runs 100 m past its last junction: 288 entries and
  288 ways out.
- **The lights there.** The generator's fixed-time plan (`district-gen/src/junctions.rs:218-284`) gives each single-lane
  arm a phase of its own, since its one group turns left across the opposite arm's straight path: the major street's
  arms 25 s each, the minor street's 12 s each, each followed by 5 s of amber and all-red, a cycle of 94 s.
- **The run.** The shipped data with both rates doubled and no parked cars, as the measurement test
  (`traffic_tests.rs:3819`) drives it; 2,000 vehicles held by its `hold` (:3827); 40 simulated minutes from the moment
  2,000 is reached.
- **Seed 0x21052000, the trips.** No arrival waited at an entry. 17,585 trips entered after the 10th minute and left:
  median 170 s, 90 % 283 s, 99 % 434 s, 99.9 % 846 s, longest 1,006 s. All 13 over 900 s left through an exit at the
  grid's edge whose last junction is under lights giving their approach 12 s of the 94. Each stood 210 to 355 s at the
  stop sign one block before, where the queue from the lights filled the block, and 210 to 280 s at the lights. By the
  last junction before the way out: lights giving 12 s, 1,380 trips, mean 265 s, longest 1,006 s; lights giving 25 s,
  1,579 trips, mean 208 s, longest 593 s; give-way, priority and stop, 14,626 trips, means 159 to 167 s, longest 685 s,
  none over 900 s.
- **The cause of the long stays** is not the distance to a way out but those exits. A driver who has passed six
  junctions takes the path with the fewest junctions to a way out (`to_exit` counts junctions, `traffic_map.rs`), and
  a light counts as one junction. 96 % of the district's routes end that way too (5,761 to 5,778 of 6,000 per seed, four
  seeds).
- **Seeds 0x5EED4021 to 0x5EED4025, every check after every step, the limit lifted.** Four seeds pass every check; the
  slowest vehicle 1,226, 1,392, 1,091 and 1,330 s, and 35, 39, 23 and 41 vehicles over 900 s. Seed 0x5EED4025 fails the
  clear-junction check at tick 98,240, which is a fault of the check, below.
- **The clear-junction check counts a vehicle only where its front is.** At tick 98,240 vehicle 0x200000031 waits to
  turn left at a give-way junction. Vehicle 0x4e0000002c stands with its front 1.04 m into the lane after the opposite
  straight path and 3.36 m of its tail on that path. The rules count every link a body covers (`Snapshot::of`, slice 3's
  rule 1), so they hold the left-turner; the check (`traffic_tests.rs:329-420`) reads `positions()`, the front's link
  only, and calls the way clear. Its own words are "no road user is on its path or a path conflicting with it".
- **How the tail stayed on the path** (a defect of the traffic's rules, apart from this task). At tick 97,317
  0x4e0000002c entered that path when the queue on the lane after it had its last rear 9.96 m in, room for one. The
  vehicle ahead of it on the same path, 0x5000000068, then took that room. `room_after` counts the road users on the
  links after the path, not those on the path ahead of the driver.
- **The checks' cost.** The clear-junction check scans every vehicle for each waiting one, and finds each scanned vehicle
  by a linear search (`next_path_of`): 148 ms a step with 2,000 vehicles (2,665 s for 18,000 steps), about six hours for
  one seed of 40 minutes.

## The choice

**The acceptance's second outcome: the limit is the network's.** The 900 s is the district's promise, set with the
district's arrival rates; another network is driven with its own traffic data, its rates and its limit together. The
grid's slowest vehicles come from its lights at the exits, a property of that network, with no rule broken and no
vehicle stuck for good.

How: the limit stays a value of the traffic data a network is driven with, read by the checks as today. The shipped
file is the district's, and its comment says so. The grid's long test drives with its own data: the shipped data with
both rates doubled, no parked cars, and a limit of 1,800 s, against a slowest vehicle of 1,392 s on its five seeds:
a margin near the district's (630 of 900 s).

Not chosen:

1. **Drivers choose the way out by its time, the lights counted** (a light as its mean red wait, or as several
   junctions). It would move most of the load off the lit exits, but 96 % of the district's routes end by that
   choice: every district route with traffic would change, and with it every recorded drive with traffic and the
   figures T-2229 measured. It also adds a cost model with values of its own to the walk T-2229 builds, and the costs
   must stay independent of how lanes are cut (rule 13: whole numbers or rounded lengths). A design change of its own:
   proposed to the owner as a follow-up, not filed.
2. **The grid without lights at its edge.** It would pass at 900 s by fitting the network to the promise; the grid
   also feeds the step-cost page.
3. **A longer limit in the shipped file.** The district's promise would weaken for another network's sake.
4. **Fixing `room_after` here.** It changes every network's traffic, the district's recordings with it; proposed to the
   owner as a follow-up, not filed. The check's fault is fixed here, since the acceptance asks every check to hold.

## What is built

1. **The clear-junction check counts bodies and is worked out once a step** (`traffic_tests.rs`, `Checks::after`).
   Once a step: from the cars, on every link each body covers (back along its route from its front, as `Snapshot::of`
   does), the vehicles on each path and those whose rear is within 10 m of each lane's start; and each vehicle's next
   path within 60 m (`next_path` over the cars, as `next_path_of` does for one). A waiting vehicle's way is busy when
   another vehicle is on its path or a conflicting one, has its rear within 10 m of the lane after its path, or comes to
   a conflicting path within 60 m. The 60 m stays the front's distance; the player's part is unchanged. Measured in the
   copy: 0.67 ms a step with 2,000 vehicles (12 s for 18,000 steps).
2. **The long run on any network**: `long_run` becomes `long_run_on(map, data, held, seeds)`, and `long_run(seeds)`
   calls it with the district, the shipped data and no count held. With a count held, the minutes count from the moment
   it is first reached, and every entry's next arrival waits a step while the count is at it: the measurement test's
   `hold`, moved out of that test so both use one.
3. **The test** `traffic_keeps_its_rules_on_a_large_grid` (ignored; run by hand in the release build, about 5 minutes
   a seed): the grid of 72 streets each way, its data as above with its limit, 2,000 vehicles held 40 minutes, seeds
   0x5EED4021 to 0x5EED4025, every check after every step. The printout per seed is the long run's, the slowest vehicle
   included.
4. **The test** `a_tail_left_on_a_junction_path_keeps_a_waiting_drivers_way_busy` (in the suite, under a millisecond):
   on a grid of 4 streets, a vehicle standing 2 m before its give-way line to turn left, and another standing with its
   front 1 m into the lane after the straight path it crosses, 3.4 m of its 4.4 m on it; the checks after each of 12
   seconds pass. Against the check that counts fronts only it fails at tick 601: "has waited at a clear junction".
5. **The data file's comment** on `leave_within_s`: the district's limit; another network's traffic data sets its own
   (T-2190). A comment, no value changes: the version stays.

## Tests and evidence

- Item 1, worked out once a step with fronts only, gave the scan's verdict for every waiting vehicle after every step
  (a grid of 24 streets with 500 vehicles held 10 minutes, 42,861 steps; the district's three seeds in full); a mutant
  leaving out the rears near the lane's start failed at tick 2,710. With bodies counted, the busy ways are a superset
  of the scan's: on the same grid and on the district, every way the scan found busy was busy with bodies counted, and bodies alone
  made a way busy in 34,624 vehicle-steps of 735 vehicles on the grid and 2,643 of 43 on the district, most for about a
  second while a tail leaves a path. Repeated on the build and logged; the comparison code stays in the copy.
- Item 4 red on fronts only, green on bodies (above).
- Item 3 on its five seeds, with its command and output, in the handoff. With bodies counted, in the copy: every seed passes every check with the limit lifted, the slowest vehicle 1,226, 1,392, 1,091, 1,330
  and 873 s.
- The district's long runs and the suites pass as before (the several-seeds run in full and
  `traffic_keeps_its_rules_for_hours` on T-2229's figures; `cargo test -p sim-core`).
- The measurement test unchanged in behaviour: its printout for the same seed before and after the move of `hold`.

## Documentation

- `docs/driving-simulator/sim-traffic/README.md`: the gap line tagged T-2190 removed; where the limit is stated: the
  limit belongs to the traffic data a network is driven with, 900 s on the district; on the grid, 1,800 s, its slowest
  vehicles waiting at the lights of its edge's exits.
- `docs/driving-simulator/sim-traffic/checks.md`: "every vehicle leaves within the limit of the traffic data it is
  driven with" (line 37); the clear-junction check counting every link a body covers, worked out once a step; a
  paragraph and table rows for the two tests with their runs.
- `track docs touch` on both; the docs lint; `track check`.

## Performance, authorization, boundaries

- **Performance.** The long runs' checks become linear in the vehicles per step: 148 to 0.67 ms a step with 2,000. The
  district's runs keep their results and run a little faster. The new long test takes about 25 minutes in the release
  build and is ignored. Nothing in the simulation changes.
- **Authorization.** None: test code, a data comment and pages; no player data, no service.
- **Boundaries.** Test code in `crates/sim-core/src/traffic_tests.rs` (a child module of `traffic`, which reads
  `next_path` and the cars as it already reads them), one comment in `data/traffic/default.toml`, two pages. No module
  boundary moves, no public surface changes, no recording changes.

## Order, coordination and risks

- Built in a copy of T-2229's build; ported after T-2229 is approved, as one patch, with the hashes of the checkout's
  files checked first.
- The session building T-2203 hears "T-2190 starts now" before the first edit under `driving-simulator/crates/` or
  `data/`, as agreed for T-2229.
- Risks: another seed may outlast the margin, and the test then fails with the vehicle named; a check may fail at this
  scale on a seed not yet run.
- Proposed to the owner, not filed: (a) drivers choose the way out by its time, the lights counted; (b) the room after a
  junction path counts the road users on the path ahead of the driver.
