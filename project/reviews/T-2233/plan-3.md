# The city plan, round 3: what the second model is asked to review (for T-2233, 2026-12-09)

The plan is `driving-simulator/city-plan.md`, now draft 3. Its situations are in `driving-simulator/city-coverage.md`,
now draft 3, and its research is in `driving-simulator/research_notes/city-design/`. Its tasks are T-2233 (the parent)
and T-2234 to T-2244.

The scope is the same as rounds 1 and 2:

1. The situations (`city-coverage.md`, 90 rows): what is missing, and what is wrong against the research or the code.
2. The districts and exam routes (`city-plan.md`, section 4).
3. The order of work (`city-plan.md`, section 2).
4. Sections 1, 2, 4, 5 and 6 against `docs/driving-simulator/system-model.md`.

Section 3's options are still out of scope: T-2234 and T-2241 review them. The verdict asked for is "build" if the matrix
and the districts can serve as the plan's base, or "revise" with the material points. Check each correction below against
the research and the code; do not take it from this file. Round 2's input (`plan-2.md`) lists what changed after round 1.

## Changes since round 2

Each point of round 2 (`project/reviews/T-2233/plan-2.answer.json`) was checked against the files before it was changed.
Both disagreements, the three missing points and the seven claims it found false all held.

**Disagreement 1, a fault's name is not a judgment.** `judge.rs:575-591` reads only the exercise's parked cars and a
Park goal's kerb, and `judge.rs:380-402` judges the indicator only on a drive's first move-off and exempts a later
move-off from a stop in a lane.
- The class was audited, not only G7 and A14. Every Judged cell that names an existing fault was read against the
  faults page's "What the engine reads". Fourteen rows changed: A1, A7, A9, A10, A11, A14, A17, A18, A19, D7, G7, H1,
  H2 and H7. An exercise-only fault used outside its exercise is now marked "new", with T-2243 or T-2244 only where
  that task's acceptance names the judgment ("touched the kerb" on every kerb, "mounted the pavement", "hit an
  object"). A street's "too far from the kerb", a car park's bays, the street emergency stop and a later move-off are
  marked "new" with no task, since none is filed. H7's wheel stops no longer claim "hit an object": no source read
  names a fault for them.
- The Judged legend says a name holds only where its detector reads today, and is not evidence.
- Section 5: a situation is judged only when a recorded drive or a test raises that fault at a place of that kind,
  under that country's data and in that mode. Evidence is kept per situation, kind of place, country and mode, not per
  place. The negative cases include a fault named whose detector cannot judge the claimed place.
- Completeness is all three levels, placed, drivable and judged, for the situations that apply to the first country,
  apart from deferred or out-of-scope sub-cases. This is stated in section 5, T-2233's second item and T-2235's third
  item. T-2116's "A full mock exam works across the city" already asks the same. The first district still only reports
  what it misses (T-2114's third item).
- 83 rows now need a judgment that does not exist yet or a detector that must reach a new place (80 before).

**Disagreement 2, rule 6.** `docs/driving-simulator/system-model.md` rule 6 keeps the 27 drives of
`project/reviews/T-2151/baseline/` on the same path with the same faults, and a change that would bend a rule needs a
decision.
- Section 6's note, the road model's cost paragraph in section 3, T-2242 (item 3), T-2244 (item 5) and a new T-2243
  item 4 now say: the 27 drives keep their paths and faults, and new recorded drives show the new behaviour. A drive
  that would change keeps a world without the change, or a decision that bends rule 6 is recorded before its baseline
  changes. The changed drive's reason and its reviewed difference are that decision's evidence, not a substitute for
  it.
- The drive expected to meet it is named: `district-kerb` (`data/scenarios/district-kerb.toml`, in the baseline)
  drives with the car's right side over the kerb and raises only `left_carriageway`. Raised kerbs would move its path,
  and "touched the kerb" on every kerb would add a fault. No decision is raised now; the task that meets it raises it.
- The expected faults of the 27 were read (`data/scenarios/*.toml` against `drives.tsv`). No other drive on the
  district expects a kerb fault or `left_carriageway`. `parallel-faults` expects `kerb_touched` on the training
  ground's parking kerb, which T-2243 keeps as it is.

**Missing 1, the module's home and contract.** Section 5 proposes `crates/sim-server/src/coverage.rs`, with the
contract in the shape of the game's module page (owns, exposes, depends on, must never know, kind of code, page).
- sim-server already reads the road network's types through sim-core's re-export (`sim-core/src/lib.rs:42`, used at
  `sim-server/src/scenario.rs:144`) and runs the recorded drives that the judged level needs. So no module depends
  upward, and the game, which reaches the simulation through `godot-bridge` (sim-core and sim-protocol), never calls
  it.
- Data: `data/coverage/situations.toml` for the catalogue, and `data/worlds/district.coverage.toml` beside
  `data/worlds/district.toml`. The test is `crates/sim-server/tests/coverage.rs`, and `sim-headless` prints the report.
- The page is `docs/driving-simulator/sim-world/coverage.md`. Section 6's Boundaries note says the same, and T-2235's
  fifth item names all of these.

**Missing 2, sources.**
- A6 now reads "UK (when no hill start)", from DT1 1.25 in R7.
- The sub-cases table now cites the motorcyclist mention (the 2014 note on possible future UK hazard-perception clips,
  which E9 cites), and keeps it deferred.
- Method: every country listed without a mark was printed with its research fragments, unfiltered, and read by hand;
  rows with no research number were read against `borders.md` A5. That pass added:
  - A4 and A19: PL (exam yard), since both are Table 1 tasks;
  - A17, A18 and A20: JP (closed course), from the closed-course standard;
  - E12: EU (2025: a hazard met by chance, or on a simulator);
  - H2, H3 and H8: "(highway code)" for the countries whose source is a traffic law, not a test (DE, PL and NL on H2;
    every country on H3 and H8). The legend defines the mark.
- T-2235's catalogue tests now check that each qualification survives (item 1).

**Missing 3, T-2111.** T-2111 designs what a pack holds and how it is checked, not delivery. Section 6 now says that
downloading cities, signing them and their licences are not planned yet.

**Risks.**
- Sources: section 6, unchanged.
- Scale: section 6's Performance note, re-wrapped and unchanged in meaning.
- Replays and road users: section 6 now says schedules and encounters come from the drive's recorded settings, its
  seed and the simulation's ticks by keyed draws, never from a device setting (rule 7). What the physics holds near the
  car is built in a fixed order, proved by replay tests.
- Thresholds: section 5 says a predicate's threshold comes from the country's data (the hill start's grade no longer
  comes from the catalogue), and a kind with no predicate is reported as unchecked, never placed.

**Also fixed.** Both titles and the status line, section 6's heading ("The notes", since it holds seven), route A's line
lengths, and section 7's paragraph on the amendments.
