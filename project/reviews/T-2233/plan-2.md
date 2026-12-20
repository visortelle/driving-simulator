# The city plan, round 2: what the second model is asked to review (for T-2233, 2026-12-09)

The plan is `driving-simulator/city-plan.md`, now draft 2. Its situations are in `driving-simulator/city-coverage.md`,
now draft 2, and its research is in `driving-simulator/research_notes/city-design/`. Its tasks are T-2233 (the parent)
and T-2234 to T-2244.

The scope is the same as round 1:

1. The situations (`city-coverage.md`, 90 rows): what is missing, and what is wrong against the research or the code.
2. The districts and exam routes (`city-plan.md`, section 4).
3. The order of work (`city-plan.md`, section 2).
4. Sections 1, 2, 4 and 5 against `docs/driving-simulator/system-model.md`.

Section 3's options are still out of scope: T-2234 and T-2241 review them. The verdict asked for is "build" if the matrix
and the districts can serve as the plan's base, or "revise" with the material points. Check each correction below against
the research and the code; do not take it from this file.

## Changes since round 1

Each point of round 1 (`project/reviews/T-2233/plan-1.answer.json`) was checked against the files before it was changed.
All six disagreements held.

**Disagreement 1, country qualifications.** The tagging script took a primary fragment as the strongest mark even when
it said "not in the test" or set a condition. The column is now corrected by rule, and each fix was read from the
source cell:
- Germany. FahrschAusbO (Annex 3 and 4) and FahrlAusbV give "(training)" or "(instructor training)": B7, B8, B9, C2,
  C5, C6, C13, E1, E5, E7 and G2. FeV Annex 7's group tasks give "(option)": A7, A8, A9, A11, A14 and A15. A9 also says
  forwards or reversing is not stated.
- The UK's syllabus and national standard give "(training)" (its tests are DT1, the marking sheet and the test page):
  C5, C13 and E5. A scan of every unmarked country against its fragments added the conditions the named rows did not
  show: A3, C4, C6, C7, C8, E7, E14 and G1 ("where possible", "if possible", "where the opportunity arises"), A4 (JP,
  closed course) and G6 (NL, theory exam).
- Conditions stated by the source are kept: "(if available)", "(if possible)", "(where possible)", "(supplemental tests
  only)", "(professional licence only)", "(exam yard)" and "(where trams run)".
- C3 now reads: UK (training; not in the test), US-CA (supplemental tests only), EU and PL (if available), DE (where
  possible), FR (the route may use it).
- Other rows: A16 has JP (professional licence only); C4 has PL (training) and UK (a 2025 trial; training); D3 has
  FR (S), DE (instructor training: crosswind) and NL (training: crosswind).
- Japan's closed course is kept: A6, A8, B2, C5, C8 and E7 say "(closed course)", and B1, B3, B4 and E1 say "(road
  and closed course)". 8G holds the course (section 4, district 8).
- The legend explains every mark. It says the column is a reading aid: T-2235's catalogue keeps, per country, the
  source, test or training, licence class, conditions and version, and selects by those (T-2235, item 1).

**Disagreement 2, judgments against their evidence.**
- B2 is now "the country's default priority", held in country data and worked out in the one give-way table (rules 1
  and 22).
- A12 names each country's own criterion; California's is three feet from the kerb over three vehicle lengths, with at
  most one correction.
- B13 has the clear-exit rule, the allowed wait to turn across oncoming traffic, and the rule at signalled roundabouts.

**Disagreement 3, the check's contract.** Section 5 is rewritten. The check reports each situation at three levels:
- placed, by a feature predicate for each kind of situation;
- drivable, by a route in its direction within its start and end, with the conditions for an encounter;
- judged.

It also covers:
- what fails and what is only reported;
- the negative cases;
- G6, listed apart;
- the catalogue, which holds no country rule.

T-2235's acceptance says the same (items 1, 2, 3 and 5).

**Disagreement 4, tiers.**
- The legend and section 2 say a tier gives places. A situation also needs its road users and its judgments, which the
  numbers now count apart, following a cell that reads "as" another row: 80 rows need a judgment that does not exist
  yet, and 62 need road users beside the learner.
- Tier 4 was added to A9, A10, A11, C1, D7 and D8, and then, scanned as a class (every row whose "Others" names a new
  kind of road user), to B4, B8, B9, B11, F1, F3 and H2. E1 now has tier 1 for a crossing tied to its signal, and section 2's
  tier 1 lists that crossing.
- Tier 0's row in section 2 names the clearance and queue judgments as fault-engine work and traffic by the hour as a
  new data form. C11's "Today" cell names the constant rates (`traffic_data.rs:64-68`).
- The numbers were recounted by a script: 41 rows need new road users, and 36 of them need neither heights nor roads
  over roads. The start of people on foot at today's zebras is kept.

**Disagreement 5, districts and routes.**
- Places now named in section 4:
  - A6: marker posts at the test centre's streets (8), and 8G;
  - B5: the arterial's two-way centre turn lane (8);
  - H4: the Countryside's edges (7);
  - H7: wheel stops in the car park (8) and pillars with guards in the multi-storey (2);
  - H8: a hard shoulder with a stretch signs open (6).
- Variants restored: flashing red (B4), a ramp meter (C3, district 6), and Japan's closed course in 8G.
- D5's low clearance is a design choice below the rigid truck's 3.60 m. The research's standard clearances let every
  planned vehicle through (`SPEC-sim-vehicles.md:410`).
- Routes A to F are ordered itineraries through named places, with row ids. Each (row, district) pair was checked
  against the row's "Where"; route A's lane change moved to a Centre avenue. Proving traversal is left to the check.
- The rows that cite no research row, and section H, were read against their districts' text. H5's barriers are now
  named in the Old Town (bollards), the Centre (bollards on the cycle tracks), the bridges (parapets), the ring (crash
  barriers) and the causeway (guard rails).

**Disagreement 6, the gate.** Section 5 and T-2233's second item now agree with T-2114's third item: the first
district's report lists what is missing. Completeness is asked of the designed city, apart from the sub-cases the
catalogue marks deferred or out of scope.

**False claims fixed.**
- D7 and H7 now give "hit an object" from T-2244, not `obstacle_touched`, which reads only the exercise's parked cars.
- G1 says a wrong turn raises no fault already (`exercise.rs:86-87`).
- E1's "Today" cell names the crossing without a signal (`lib.rs:157-160`).
- E3 gained the stopped school bus with flashing red lights (US-CA).

**Missing points.**
1. Qualifications and derived numbers are T-2235's item 1. The counting script is not kept in the repository: the
   catalogue replaces it, and the numbers section says that they count labels.
2. The negative cases are in section 5 and T-2235's item 3.
3. Judgment examples: T-2243's new item tests lawful access over a pavement and footway parking where a country allows
   it (`borders.md`, A5). B13's allowed wait is in its cell. A box-junction task is not filed: it waits for the road
   model's area kinds.
4. Dispositions: a new section at the end of `city-coverage.md` lists the sub-cases this review named, each covered,
   conditional, deferred or out of scope. The motorcyclist and second-train cases are deferred, not added. T-2235's
   item 1 asks for the same for every research row.
5. The module home is section 5's last paragraph and T-2235's item 5. Each building task updates its capability pages
   through the documentation gate.
6. The pack's new version is a note in section 6, naming rules 5, 13, 15 and 16 and the tests for each.

**Risks.**
- Recorded drives (rule 6): a note in section 6, with the same item in T-2242 (item 3) and T-2244 (item 5). Each
  changed drive is listed with its reason, and its new baseline is reviewed; there is no blanket re-recording.
- Seeds and the clock (rules 3, 4 and 19): the same section 6 note.
- Scale: section 6, Performance, measured before any figure is claimed (rule 12).
- Provenance: section 6, Sources, and the legend.
- Scope: the matrix's header says it is a catalogue of scope, not an approval.
