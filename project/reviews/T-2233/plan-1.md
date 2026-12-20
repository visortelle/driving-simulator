# The city plan: what the second model is asked to review (for T-2233, prepared 2026-12-08)

The plan is `driving-simulator/city-plan.md` (a draft of 2026-12-08). Its situations are in
`driving-simulator/city-coverage.md`, and its research in `driving-simulator/research_notes/city-design/`
(`situations.md`, `geometry.md`, `representation.md`, `borders.md`, and `inside-read.md`, which holds today's code facts).
Its tasks are filed as T-2233 (the parent) and T-2234 to T-2244.

Review these parts:

1. **The situations (`city-coverage.md`, 90 rows).**
   - Which situations a learner meets, or a test in the research names, have no row?
   - Which rows are wrong against the research files or the code? Check the "Asked by" countries and marks, the
     "Today" facts with their file:line, and the tier or step each row needs.
2. **The districts and exam routes (`city-plan.md`, section 4).**
   - Does every row's "Where" name a district that holds a place for it?
   - Does every district feature serve a row?
   - Does each route pass what it claims?
3. **The order of work (`city-plan.md`, section 2).** Is a step placed before something it needs? Check the two
   tracks, step 1b and tiers 0 to 4.
4. **The system model.** Does anything in sections 1, 2, 4 or 5 contradict `docs/driving-simulator/system-model.md`?

Do not review the options of section 3 (the road model and the wheel). They are reviewed inside their own design
tasks, T-2234 and T-2241, so they would be reviewed twice.

The verdict asked for is "build" if the matrix and the districts can serve as the plan's base, or "revise" with the
material points.
