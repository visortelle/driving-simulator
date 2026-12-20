---
id: 01a24b80-c12a-7164-a907-2c2db55f7685
title: Driving Simulator
visibility: internal
status: current
updated: 2026-12-07T17:54Z
rev: cb055619033addefab855db66998382a687cf82f
tasks:
  - T-2084
  - T-2100
  - T-2101
spec: []
code: []
---
# Driving Simulator

## In short

Driving Simulator is a 3D driving game meant to help people prepare for a real driving test. The aim is a car with
realistic physics, driven among other drivers and people on foot under one country's real driving rules. An engine
is to detect each fault, say where and why, and show it in a replay that can be taken over at any moment. It is for
people preparing for a licence, people practising parking, and people interested in taxi or delivery work. The game
is drawn by Godot and simulated by a server written in Rust, which runs on the player's own machine. macOS comes
first; other computers, phones, tablets and the web follow. The code is in `driving-simulator/`.

Not all of that exists yet. Today a player drives one car, alone on a training ground with six exercises, and in a
small invented district with traffic lights, signs and a route. The fault engine, the explained list of faults and
the replay with take-over work there. The rules are placeholders that belong to no country. Other drivers run in the
simulation, its tests and the district's two drives in the game, which draws them as boxes; there are no people on
foot.
`driving-simulator/README.md` holds the state in detail.

## The parts

<!-- track:begin parts (written by `track build` from the pages under this folder; change the pages, not this list) -->
- [Driving Simulator — the system model](system-model.md)
- [Exercises and the fault engine](sim-rules/README.md) — no spec
- [The car and its controls](sim-vehicles/README.md) — [SPEC-sim-vehicles](../../project/specs/SPEC-sim-vehicles.md) live, 6 of 16 criteria done
- [The driving simulator\'s modules against the size guide](modules.md)
- [The game\: the Godot client\, its views and the bridge to the simulation](sim-game/README.md) — no spec
- [The other drivers](sim-traffic/README.md) — no spec
- [The road network](sim-world/README.md) — no spec
- [The simulation and its server](sim-core/README.md) — no spec
<!-- track:end -->

## The stack

In the owner's words, 2026-11-15:

> I prefer godot for the license. Also I'd like to use godot to rust bindings. They are published here:
> https://github.com/godot-rust/gdext

> Also I think it would be good to implement the application in client-server manner from start. Both client and
> server in most cases would run on the same machine, but it would open possibilities for automation if we'd like to
> have such in future.

> The first target platform is macos.

The choice is recorded as D-0162. The pinned versions are in `driving-simulator/README.md`.

## What is settled

Each line is the owner's. The messages, with their times, are in `project/reviews/T-2084/words.md`.

- **What the game is:** the owner's overview, `driving-simulator/overview.md`. No agent edits it.
- **The aim:** "My point is that should be useful and help in real world driving license exams."
- **One country's test first, and the next one easy to add.** To "The game rehearses one country's practical driving
  test first", on 2026-12-06: "Correct, but we should think from start how to adapt it to different rules, city and
  traffic characteristics, etc. I mean without rewriting the whole game. It should be relatively easy to add a new
  Country or City" (D-0163).
- **Real places:** "There is no need for full 1 to 1 replication. For the cities replication, playability is more
  important than 1 to 1 replication."
- **The weakest phone:** "Minimal target what is what is available on $200 phone for some xiaomi or samsung phone at
  this moment."
- **Time:** "It's not fixed. I'll decide it over our progress."

## What is not settled

The development plan, `driving-simulator/development-plan.md`, was written from two research reports on 2026-11-15.
Its ten assumptions wait for the owner's yes. Three of them are decision briefs:

- which country's test comes first (D-0164);
- one city of our own design first, with real districts later (D-0165);
- when the game is measured on phones, and whether two cheap phones are bought (D-0166).

## Where the detail is

The work is planned under the project's root task, T-2085, and its first milestone is `sim-slice`. What exists
today, and how to build, test and run it, is in `driving-simulator/README.md`.

Until the pages of the parts are written, the design lives in the game's folder:

- `driving-simulator/docs/architecture.md`: how each part works and why;
- `driving-simulator/docs/briefs/`: the four briefs the slices were built from;
- `driving-simulator/PROGRESS.md`: what was built and how it was checked;
- `driving-simulator/reviews/`: the second model's findings and their answers;
- `driving-simulator/reports/`: the two research reports behind the plan.

Until the project's system page is written, every task keeps the ground rules of the development plan. Its section
"Ground rules, kept from the first line of code" states them, under these names:

- one clock, and the simulation apart;
- every number has a source, and the licences;
- no real map data in the designed city's file;
- a vehicle's existence never depends on a device setting;
- scored drives lock the settings that could change a result;
- no claim of passing or savings, and done means measured.

Every task also keeps the rules the four briefs set for the game itself, in each brief's section "Rules":

- inside `sim-core` a fixed step only, with no wall clock, no threads, no global state and one seeded random source;
- a fault is judged the same way on every device and in every replay;
- no text of the game states or suggests that it helps to pass an exam, saves lessons or counts toward a licence;
- no copied sign artwork.

What a brief told its own builder ended with that session and binds no task: which folders it might edit, which
commands it might run, what it might install and how it reported. One of those stands for another reason: the
open-source traffic simulator that the third brief names is not installed, because the brief says the owner has not
agreed to it.
