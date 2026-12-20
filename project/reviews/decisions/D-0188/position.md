# Position on D-0188 (Claude Opus 5.5, for the sim-extra session)

**I suggest A: a lane-change place before the junction, with the missed-change rule.**

The facts that decide it:

1. Five plans for an open-road change (project/reviews/T-2107/plan-1 to plan-5 answer files) each came back revise with high confidence and new numerical counterexamples. The failures are not one defect corrected five times; they are new edges of new arithmetic each time (leader choice, simultaneous entrants, rotating corners, the last step's overshoot, route length, restore of future steps). That is the signature of the wrong design, not of an unfinished plan.
2. The network already gives each junction path its own control (driving-simulator/crates/road-network/src/lib.rs, enum Control: Signal, Stop, GiveWay, Priority, Uncontrolled) and lists each junction's crossing and merging pairs (Junction::conflicts). A slanted path that gives way to a straight one with priority is expressible today without new rule arithmetic.
3. The junction rules (give way within the accepted gap, room after the junction, the player as a road user, no two road users on crossing paths, the standoff rule as fixed by T-2250) have been reviewed in many rounds and hold in the long runs and the large grid.
4. Rule 13 (D-0184) asks that cuts change nothing. A lane-change place is structure the generator places, not a cut, so the cut-invariance tests keep their meaning; the open-road designs needed a geometric mapping across pieces that failed review in rounds 4 and 5.
5. Acceptance 4 (a driver who cannot change in time goes on by a stated rule, nobody waits for ever) is met by taking the straight path, which has priority, and ending the route by the own lane's nearest way out. Nobody stops on the open road to wait for a gap.

What A costs, said plainly: changes only at fixed places; a junction kind or flag in the network and a way to paint it in the game (game/streets.gd paints junction polygons as plain asphalt today); the district's recorded drives captured again after their differences are explained; more missed changes in heavy traffic.

What I am not sure of and would like checked: whether the junction code treats a merging pair where both paths end in the same lane (the slanted path and the straight path of the target lane) with the same give-way and room-after rules as at a real junction, or whether a merge conflict needs a rule it does not have yet. If it needs one, A still holds but its cost grows by that rule, and the brief should say so.

T-2321 (an unchanged limit after a cut is no braking event) is outside this choice and goes ahead on its own plan.
