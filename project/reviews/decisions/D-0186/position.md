## How you work in this run

This run is read-only: you read and run read-only commands, and you change nothing. Do not run cargo, Godot, run.sh or any build or test: another build is running its long runs in this checkout. Your final message is the whole result and is saved verbatim as the record.

Read first: AGENTS.md, `project-tracker/track system T-2085` (the simulator's system model; if node is missing, read docs/driving-simulator/system-model.md and docs/driving-simulator/README.md directly), and driving-simulator/overview.md (the owner's own page: the game's purpose and look). Cite file:line from this read.

## The task: a cross-review of product choices the owner delegated

The owner's words of 2026-12-12, in their chat: "Cross-review tasks with codex astra max where it's not clear. Approve the best decision from my behalf. Continue the implementation." Claude (the in-house engineer) has picked an answer for each open product question below. You are the second model. For each question: say agree or disagree; if you disagree, say which option you would take and the facts that decide it (file:line); flag any pick that breaks a rule of the system model, an existing spec criterion (project/specs/SPEC-sim-*.md), or the owner's stated wishes in overview.md. Judge as a driving trainer for learners: what the game shows must help a learner judge the road and never mislead. Keep each answer short.

The sources of the questions, which you may read in full:
- .git/claude-handover-2026-12-06/sim-extra/codex/results/visual-review.md (your own earlier review of the game's look),
- .git/claude-handover-2026-12-06/sim-extra/codex/results/visual-review-check.md (Claude's check of it; its section "The owner's questions"),
- .git/claude-handover-2026-12-06/sim-extra/codex/results/cabin-plan.md (your driver's-seat plan),
- .git/claude-handover-2026-12-06/sim-extra/codex/results/cabin-plan-review.md (Claude's review of it; its section "The owner's questions, rewritten").

## Claude's picks

1. Speed units on the dashboard (visual proposal 7): A. The dashboard shows the sign's own number and unit in the limit ring, with the converted speed under it (50 km/h, 31 mph). Road signs are never converted.
2. Daylight look (proposal 8): C. Roads dark enough for white paint to stand out, inside bright, clean surroundings in the spirit of the two games overview.md names; strong colour kept for what a learner must notice (signals, markings, targets, road users). The first step of the task renders the same driver's-seat view in all three styles, A, B and C, and the owner may switch to A or B by eye.
3. What the driving screen shows (proposal 13): A. The next direction first, a short goal, warnings and the instruments; the full key list on a key press. Drawn as one design that also answers 4 and 5.
4. The instrument panel on a small screen (proposal 14): A. A compact digital panel when the full one does not fit, keeping speed, limit, gear and every warning light; a Settings choice where both fit.
5. Where a fault is shown (proposal 16): A. The map beside the list on a wide screen, above a short list on a narrow one.
6. Does looking around freely count as a mirror check (cabin Q1): A. Only the check keys count; free looking only changes the view, and the screen says it is not a check.
7. A trailer hiding the centre mirror (Q2): decided with the trailer rules (T-2211, T-2214); until then the check still counts, as the vehicle spec says today.
8. The view a new player starts in (Q3): A. Behind the car, until the cabins are finished and measured on a cheap phone; then the question is asked again.
9. The first headset (Q5): C. Stay neutral; the headset design task lists what each kind needs and asks the owner at its end.
10. The sedan's bonnet (Q6): A. A lower, sloping bonnet from a measured reference car, the eye where it is today; its effect on saved recordings is stated.
11. Mirrors you are not checking (Q7): C. All mirrors live on the medium and high settings; on the lowest setting only the mirror being checked is live, the others show plain, labelled glass.
12. The trailer's drawing (T-2209's open question): A. T-2209 is judged on the driven vehicle; the trailer's drawing goes to the trailer work (T-2211) through SPEC-sim-vehicles.
13. A traffic switch: T-2158 (the weather and time-of-day panel design) also designs a traffic choice (off, light, normal, heavy), made when a drive is set up, recorded with the drive and replayed from the record, and locked during a scored drive like every result-affecting setting.
14. Who plans: tasks sized s or smaller are built by Codex without a plan; a task sized m or larger gets a plan written by Codex and reviewed by Claude before its build, on the owner's words of 2026-12-12 ("Delegate most of work to codex astra 6.3 max").

Not decided here: D-0166 (buying two phones: money, left to the owner).

## Output

A table: number, agree or disagree, one line. Then, for each disagreement or risk, a short paragraph with file:line. Then anything a pick needs added before it is recorded (a condition, a check, a task it must name).
