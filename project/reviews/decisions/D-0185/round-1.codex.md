| # | Verdict | Recommendation |
|---|---|---|
| 1 | Agree | A. Keep the sign’s original number and unit, with the conversion underneath. |
| 2 | Agree | C. Bright surroundings, darker roads and unmistakable markings. Compare all three styles from the same seat. |
| 3 | Agree | A. Give the next direction priority, except when an urgent warning needs attention. |
| 4 | Agree | A. Compact instruments must retain every applicable reading. |
| 5 | Agree | A. Keep the selected fault and its explanation visible together. |
| 6 | Agree | A. Only deliberate check controls earn credit. Explain free looking clearly. |
| 7 | **Disagree** | B. Decide now that an obstructed centre mirror requires usable side-mirror checks. Implement with towing. |
| 8 | Agree | A. Start behind the car, preserve the saved choice and revisit after cabin trials. |
| 9 | Agree | C. Keep both headset options open until the design establishes their requirements. |
| 10 | Agree | A. Lower and slope the bonnet, preserving the eye and physical vehicle. |
| 11 | Agree | C. Live mirrors where affordable, clearly labelled inactive glass at the lowest setting. |
| 12 | Agree | A. Accept the driven vehicle under an amended criterion and give trailer drawing its own criterion. |
| 13 | Agree | Offer four traffic presets as part of drive setup, subject to the simulation rules below. |
| 14 | **Disagree** | Preserve mandatory plan reviews for small boundary changes and the existing rules for key plans. |

## Disagreements and risks

**1 — A converted limit can mislead.** The stop-line exercise limits speed to 30 km/h. Its rounded conversion is 19 mph, which is already 30.58 km/h. The dashboard compares rounded numbers while the judge uses actual speed. Mark conversions as approximate and use unrounded values for the warning. Where a vehicle or trailer has a lower limit, make **Your limit** unmistakable. `driving-simulator/data/exercises/stop_line.toml:12`, `game/instruments.gd:130–146`, `crates/sim-core/src/judge.rs:524–540`, [SPEC-sim-vehicles.md:549–553](http://127.0.0.1:4400/specs/SPEC-sim-vehicles).

**2–3 — Visibility takes precedence.** C fits `driving-simulator/overview.md:23–31`. Check stop lines, kerbs, parking targets and signal colours in shade and on Low. Preserve emergency STOP above navigation and keep help accurate after rebinding. `driving-simulator/game/main.gd:356–366,665–702`.

**4 — Potential AC5 violation.** A compact panel that omits the rev counter, red line, or the truck’s engaged and preselected range and split fails the vehicle spec. Retain them digitally where applicable. The current automatic still gets no invented rev counter. [SPEC-sim-vehicles.md:393–400,708–710](http://127.0.0.1:4400/specs/SPEC-sim-vehicles).

**5 — The map must retain control while reviewing faults.** Prevent view changes from taking it away, mark the selected position by number and shape, and remove the unconditional three-second replay promise. The server may have less history. `driving-simulator/game/main.gd:410–412,514–524`, [system-model.md:212–216](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/system-model.md).

**6–7 — A recorded check does not establish that the driver saw anything.** Explicit checks preserve replay accuracy. Include gamepad and future touch controls. The current preset requires the centre mirror before reversing, and the spec expressly allows a caravan to obstruct it. That is a documented limitation, but teaching it would reward an ineffective observation. Choose B for obstructed combinations, retain the shoulder check, and refuse an assessed exercise if its required views are impossible. Amend the spec before offering scored towing. [SPEC-sim-vehicles.md:553–562,746–754](http://127.0.0.1:4400/specs/SPEC-sim-vehicles), `driving-simulator/data/rules/presets/default.toml:36–43`, `cabin-plan.md:448–454,754–764`.

**8–11 — Preserve trustworthy sight lines.** A check from behind should temporarily show the actual driver's view. The bonnet should remain generic, as the owner requests, with its first visible ground measured before and after. Changed drawing dimensions invalidate older recordings. An unavailable mirror must never display a frozen road. Measure first-image delay and image age before claiming phone support. `driving-simulator/overview.md:11,17,29–31,56`, `driving-simulator/data/vehicles/sedan.toml:110–132`, `driving-simulator/crates/sim-server/src/host.rs:339–352`, `cabin-plan.md:299–310,350–351,1064–1068`.

**12 — AC8 currently includes trailers.** The delivered work cannot satisfy its present wording. Waiting for the trailer would also create a dependency cycle. Trailer physics waits for the four vehicles, which wait for the drawing task. Amend AC8 and create the trailer criterion together. [SPEC-sim-vehicles.md:81–84,716–731](http://127.0.0.1:4400/specs/SPEC-sim-vehicles), [T-2210.md:13–16](http://127.0.0.1:4400/t/T-2210), [T-2211.md:13–14](http://127.0.0.1:4400/t/T-2211).

**13 — A client traffic switch would violate rules 7, 18 and 24.** Let the player choose among simulation-defined drive presets. Record the resolved traffic data and seed. Reopen a replay with its recorded setup, since the host currently refuses a different world configuration. Keep the training ground empty and prevent an easier traffic choice from qualifying as the same assessed drive. Heavy needs a congestion check because an earlier increase from 180 to 240 arrivals per hour jammed the district. [system-model.md:131–139,224–235,257–263](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/system-model.md), [sim-traffic/README.md:82,239–247](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-traffic/README.md), `driving-simulator/data/traffic/default.toml:39–41`.

**14 — Size alone cannot exempt a task from planning.** Every boundary change and every task sized m or larger needs a reviewed plan and a logged `build` verdict before editing. I would take option A for key plans, with Fable or the agreed Opus substitute planning and Codex reviewing. Delegate most implementation to Codex as requested, with Claude reviewing its final state. A simulator-specific reversal of planning roles should be recorded explicitly. `AGENTS.md:114–116`, [D-0160.md:114–138](http://127.0.0.1:4400/decisions#D-0160), [D-0154.md:18](http://127.0.0.1:4400/decisions#D-0154), `visual-review-check.md:194`.

## Add before recording

- **1, 3, 4, 5.** One driving-screen design covering both sizes, both speed units, emergency warnings, replay and fault review. Include [T-2155](http://127.0.0.1:4400/t/T-2155) and [T-2206](http://127.0.0.1:4400/t/T-2206).
- **6, 7.** Include [T-2222](http://127.0.0.1:4400/t/T-2222), [T-2211](http://127.0.0.1:4400/t/T-2211), [T-2214](http://127.0.0.1:4400/t/T-2214) and [T-2215](http://127.0.0.1:4400/t/T-2215). Correct the spec’s four-manoeuvre wording to cover the six already implemented, including both lane changes. Make fault explanations follow the actual available checks.
- **8–11.** Require a learner drive, measured sight lines, a blind-area demonstration and sustained mirror measurements through [T-2113](http://127.0.0.1:4400/t/T-2113). Leave [D-0166](http://127.0.0.1:4400/decisions#D-0166) entirely with the owner.
- **12.** Name [T-2209](http://127.0.0.1:4400/t/T-2209), [T-2211](http://127.0.0.1:4400/t/T-2211) and [T-2213](http://127.0.0.1:4400/t/T-2213). Require trailer pose, wheels, lamps, occlusion and replay evidence. Keep AC8 unticked until the amendment is in place.
- **13.** Extend [T-2158](http://127.0.0.1:4400/t/T-2158) alongside [T-2101](http://127.0.0.1:4400/t/T-2101). Keep [T-2102](http://127.0.0.1:4400/t/T-2102) strictly about drawing. Check every allowed preset through replay, take-over and changes of graphics quality.

Read-only review. Node was unavailable on PATH, so I read both simulator system pages directly. No builds, tests, edits or approvals were performed.