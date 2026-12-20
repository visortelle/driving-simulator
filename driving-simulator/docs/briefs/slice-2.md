# Brief: Driving Simulator, slice 2: the training ground becomes a lesson

## Where this stands

Slice 1 is built and was reviewed clean in five rounds: the simulation server, the sedan, the messages, the Godot
client on macOS, replays with take-over, one parking exercise. Since then the owner's direction has been confirmed by
research (`reports/Driving simulator audience and architecture.md`, its summary table; and `development-plan.md`,
draft 2, the sections "In short", "The first release" and "Ground rules"): the game is a trainer for the
driving-licence exam. What learners ask for most, in what the research read, is **a fault engine that is correct and
explains every fault**, with a practice mode in which one error does not restart the run, and the manoeuvres of the
practical test.

This slice turns the training ground into a first lesson. The first exam country is not chosen yet, so everything
here is country-neutral: thresholds, fault tiers and texts live in data files, never in code.

**The weekly usage budget may run out in the middle of your work.** Same rule as before: small steps, each ending
with the workspace building, the tests passing and `PROGRESS.md` updated.

## What to build, in this order

1. **The car's controls, complete as inputs and as state.** Indicators (left, right, hazard; a turn cancels its
   indicator), lights (off, dipped, main beam), horn, wipers, and an automatic selector with P, R, N and D in place of
   "hold brake to reverse". Looking is an input too: left mirror, centre mirror, right mirror, left shoulder, right
   shoulder, each held for as long as the player looks; in the driver's view the camera turns with it. All of it
   travels in the input frame, lives in the simulation's state (so snapshots, replays and take-over keep it), and comes
   back in the state update. The game shows it: indicator arrows and a lights sign on the display; blinking
   indicators, brake lights, reversing lights and headlights on the car.
2. **Exercises as data.** Files under `data/exercises/`: bay parking forwards, bay parking in reverse, parallel parking
   between two parked cars, a slalom between cones, an emergency stop (reach a set speed, stop when the signal comes),
   stopping at a line. Each file gives the geometry, the start pose, the goal and the limits. The training ground is
   drawn from the chosen exercise; the player picks one with the number keys. Parked cars and cones are obstacles the
   car can touch.
3. **The fault engine, version 0**, inside `sim-core`, deterministic and part of the state. A fault is a record: tick,
   kind, where (position), tier, and the key of its explanation. First kinds: touching a line, a cone or an obstacle;
   finishing outside the bay or too far from the kerb; moving off, reversing or changing direction with no look in the
   matching mirror or over the shoulder in the seconds before; turning or moving off without the indicator; over the
   ground's speed limit for longer than the tolerance; not stopped at the line; in the emergency stop, a reaction or a
   stopping distance over the limit. The tiers and their points come from a preset file,
   `data/rules/presets/default.toml`: the owner's "yellow points" and "red points" per kind of fault, with the
   tolerances. An error never ends or restarts a practice run.
4. **Faults the player can understand.** At the end of an exercise, and on a key during it, the game lists the faults:
   what, where, why (one plain sentence per kind, from a text file under stable keys, ready for translation), and the
   points. Choosing a fault opens the replay a few seconds before it, and the player can take over from there.
5. **Recorded drives as tests.** Scenario files under `data/scenarios/` that must raise exactly the faults listed
   beside them, and at least one clean drive per exercise that must raise none. They run without a screen, through
   `sim-headless` and in `cargo test`.
6. **The build number travels.** Make sure every snapshot, checkpoint and replay carries the simulation's build number
   and the version of the rules preset it was recorded with, and that a file from another build is refused with a
   clear message instead of being played wrongly. Say in `docs/architecture.md` what counts as a new build.
7. **If budget remains:** a manual gearbox with a clutch (the car stalls when the clutch is misused; an H-pattern on
   keys and on a gamepad), and a ramp on the ground for a hill start with a "rolled back" fault.

## Done means

- The workspace's tests pass through the nix shell, with the new scenario tests among them.
- `./run.sh` opens the game; every exercise can be chosen, driven and finished; the fault list appears and a fault can
  be opened in the replay.
- The Godot checks without a screen (`tests/smoke.tscn`, `tests/drawing.tscn`, `tests/paths.tscn`) still pass, and a
  new one walks through one exercise by script and checks the fault list.
- `README.md`, `docs/architecture.md`, `THIRD_PARTY.md` and `PROGRESS.md` are current. New pictures of each exercise
  are under `local/screenshots/`.

## Rules

Every rule of the first brief still holds: write only inside this folder and your scratch directory; never edit
`overview.md`, `development-plan.md`, `reports/` or `research_notes/`; no git command that writes; no tracker
commands; Rust only through the nix shell; the licence list; the simulation's ground rules; no subagents; decide
instead of asking, and write the reason down. Two more:

- A fault must be judged the same way on every device and in every replay: nothing in the fault engine may depend on
  the frame rate, on the wall clock or on a drawing setting.
- Never state or suggest, in any text of the game, that it helps to pass an exam, saves lessons or counts toward a
  licence. It is practice.

Your scratch directory for this slice is the lane directory named in the stage message. Your last message: ten lines
at most: what works, how it was verified, what is blocked.
