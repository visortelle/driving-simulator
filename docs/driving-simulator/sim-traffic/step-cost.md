---
id: 01a2517b-05cc-768a-ba38-3adf7f893399
title: What one step of the traffic costs
type: reference
visibility: internal
status: current
updated: 2026-12-07T21:11Z
rev: cb055619033addefab855db66998382a687cf82f
tasks:
  - T-2105
  - T-2192
  - T-2191
spec: []
code:
  - driving-simulator/crates/sim-core/src/traffic_tests.rs
---
# What one step of the traffic costs

## What it covers

What one step of the other drivers costs in time, measured on one machine, and what the time goes to. The source is
the ignored test `one_step_of_the_traffic_measured_for_100_500_and_2000_vehicles` in
`driving-simulator/crates/sim-core/src/traffic_tests.rs`. How the traffic works is on [its page](README.md).

## Reference

The test times the step without a screen and without a player's car, on a generated square grid. Its streets are 100 m
apart with one lane each way, and every third north-south street is a main road with priority: the streets crossing it
stop and give way in turn. Where two side streets cross, lights stand at every third street each way, and one of the
two gives way elsewhere. The count driving is held at its target by delaying arrivals, never dropping them, and 10,800
steps (three simulated minutes) are timed after a settling minute. Only `Traffic::step` is timed, and the physics step
after it apart. From the repository's root:

```sh
nix develop --command cargo test --release --manifest-path driving-simulator/Cargo.toml -p sim-core --lib \
  one_step_of_the_traffic_measured -- --ignored --nocapture
```

Measured on 2026-12-07 on an Apple M4 Pro (12 cores, 24 GiB, macOS 26.5.2, on the charger), in the release build
`sim-core/0.1.0+dd9a5cc204bee470`. Over three runs the medians and the 99th percentiles agreed within 1 % at 500 and
2,000 vehicles and within 4 % at 100, where a step takes about 0.03 ms. The worst steps varied by up to 23 %, and the
physics step's by up to 54 %. The first run:

| Vehicles | Grid | Step: median | 99th percentile | Worst | Per vehicle | Physics step: median |
|---|---|---|---|---|---|---|
| 100 | 10 × 10 streets | 0.031 ms | 0.049 ms | 0.091 ms | 0.31 µs | 0.013 ms |
| 500 | 24 × 24 streets | 0.228 ms | 0.315 ms | 0.440 ms | 0.46 µs | 0.064 ms |
| 2,000 | 72 × 72 streets | 1.479 ms | 1.648 ms | 1.955 ms | 0.74 µs | 0.279 ms |

The traffic flowed while it was measured: none waited at the entries, and about a fifth stood. As many vehicles left
as entered at 100 and 500 vehicles; at 2,000, 1,985 entered and 2,004 left. The cost per vehicle grows with the size,
but so does the grid (16, 64 and 576 signal plans), so the growth is not the traffic's alone.

A light's plan is read from an index the map builds once (T-2192), where the build of the table above searches every
signal plan for it on each query. The two builds were run alternately, six times each, on 2026-12-07 on the same Mac
with other work running: three pairs on battery, three on the charger. At 2,000 vehicles every run with the index was
faster than the search's beside it, by 7 to 13 %. The medians of the six step medians are 1.445 ms with the index and
1.576 ms with the search (8 %).

At 500 vehicles they are 0.237 and 0.245 ms, less apart than the search's runs differ among themselves (0.234 to
0.255 ms), and at 100, 0.032 and 0.033 ms. The worst steps and the 99th percentiles moved with the machine's other
work, in both builds. The cost per vehicle still grows with the size, to 0.32, 0.47 and 0.72 µs with the index, so the
search is not the whole of the growth.

What the time goes to in the search's build, sampled in a fourth run at 2,000 vehicles: `plan` takes 50 % of the step
(32 % in itself), `Snapshot::of` 38 % (14 %), `junction` 26 % (21 %) and `amber_now` 7 %. That build works out
`junction` and `amber_now` twice for every vehicle in a step, once for the snapshot and once for the plan.

The plan reads both from the snapshot (T-2191), and works out `junction` again only for a vehicle the standoff rule
covers: the junction's winner, or one with a grant for its path. It and the index's build were run alternately, six
times each, on 2026-12-07 on the same Mac, on battery and with other work running. Every run reading the snapshot was
faster than the index's run beside it, at all three sizes; at 2,000 vehicles by 7 to 10 %.

At 2,000 vehicles the medians of the six step medians are 1.338 ms reading the snapshot and 1.475 ms without (9 %), and
the 99th percentile was lower in every pair. At 500 they are 0.222 and 0.242 ms (8 %), and at 100, 0.029 and
0.032 ms. At 500 and 100 the 99th percentiles, and at every size the worst steps, moved with the machine's other work.
The cost per vehicle is 0.30, 0.44 and 0.67 µs reading the snapshot, and still grows with the size.

The plan's line for a phone is at most 1 ms for 150 vehicles and 2 ms for 300, with the slowest 1 % of steps within
about 30 % (experiment 3 in Part 4 of `driving-simulator/reports/Driving simulator audience and architecture.md`).
These numbers are a Mac's, not a phone's, and say nothing of the line on a phone. They say what a phone's numbers
would have to become. Here 500 vehicles take 0.228 ms, so a phone up to 4.4 times slower than this Mac at this
work would meet 1 ms even with 500. Here the 99th percentile is 1.58, 1.38 and 1.11 times the median at the three sizes.
