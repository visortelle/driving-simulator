# Position on D-0184 (Claude, 2026-12-12)

I take option A.

Facts that decide it:

1. Rule 13 (docs/driving-simulator/system-model.md:184-192) forbids an answer decided per stretch of a lane and a tie broken by an id. Its tests compare a district with the same district densified (crates/sim-core/src/traffic_tests.rs:852, crates/district-gen/src/tests.rs, crates/sim-server/tests/scenarios.rs). None of the three can pass bit for bit on every state once a decision reads a summed f32 length near its threshold.
2. The planner's lower-speed anticipation sums f32 link lengths (crates/sim-core/src/traffic.rs:1610-1623). T-2107's third plan review reproduced 1000.0054 m against 999.9998 m for a 1 km diagonal cut at 1 m, and a braking demand of 1.79990 against 1.80009 m/s² at b = 1.8 (project/reviews/T-2107/plan-3.answer.json, first disagreement). The difference is about 5.6 mm per km, so a state within that distance of a threshold flips.
3. No representation removes it: a segment length is a square root, rounded in any type, so the sum of pieces is not the whole; merging chains back into one line needs a collinearity tolerance (option B). Refusing cut networks (option C) removes the property the rule protects: junction approaches and crossings cut lanes on purpose.
4. T-2179's plan review (project/reviews/T-2179/plan-2.answer.json) found two inputs the network check accepts on which no cut-stable painting exists: a lane revisiting a point away from its ends (crates/road-network/src/lib.rs:299-302 allows non-adjacent repeats) and two lanes with identical centres referencing each other as opposite (lib.rs:299-359 validates references, not geometry). Neither is a road.

What A means in practice:

- Rule 13's text gains: structural answers (lanes walked, their order, tie winners, projections) are exact across cuts; lengths summed over pieces may differ by rounding within a bound a test measures; a decision whose input lies within that bound of its threshold may go either way.
- A new test measures the bound on the generator's districts at the cut tests' densification and asserts it (the figure is expected near 1 cm per km; the test, not this position, fixes it).
- Each cut test asserts that its compared states sit at least that bound away from the thresholds it exercises, so a pass is not luck.
- Network::check refuses a lane whose centre has a non-adjacent repeated point, and two distinct lanes with identical centre lines; the builder runs the check over every world file in data/worlds to show none is refused.
- T-2107's plan 4 and T-2179's plan 3 cite this decision; T-2107 also bounds its saved redraw counter (its own finding, not this decision's).

Determinism (rule 3) is untouched: one file replays bit for bit; rule 13 compares two files describing the same roads.
