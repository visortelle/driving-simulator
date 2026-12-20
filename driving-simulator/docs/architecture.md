# Architecture: where each part's design is

Each part's design, the decisions behind it and its known gaps are on its page under `docs/driving-simulator/`. This
page holds none of its own; it lists those pages.

## The pieces

- The simulation, its build id, its snapshots and replays, the messages and the server, and the recorded drives:
  [the simulation and its server](../../docs/driving-simulator/sim-core/README.md), with
  [the messages and the server](../../docs/driving-simulator/sim-core/messages.md).
- The car, its controls and the driver's gaze: [the car and its controls](../../docs/driving-simulator/sim-vehicles/README.md).
- Exercises, the fault engine, the rules preset and profile, and the words:
  [exercises and the fault engine](../../docs/driving-simulator/sim-rules/README.md), with
  [every fault the engine raises](../../docs/driving-simulator/sim-rules/faults.md).
- The road network, the district generator and routes:
  [the road network](../../docs/driving-simulator/sim-world/README.md).
- The other drivers: [the other drivers](../../docs/driving-simulator/sim-traffic/README.md), with the pages beside it.
- The Godot game, its bridge to the simulation, the views, the instrument cluster, the fault list and the checks:
  [the game](../../docs/driving-simulator/sim-game/README.md), with
  [the drive on screen](../../docs/driving-simulator/sim-game/drive.md) and
  [the game's checks](../../docs/driving-simulator/sim-game/checks.md).
- The rules every part keeps: [the system model](../../docs/driving-simulator/system-model.md).

## What is left open

Each capability's page lists its known gaps with the tasks that close them:

- [the simulation and its server](../../docs/driving-simulator/sim-core/README.md#known-gaps)
- [the car and its controls](../../docs/driving-simulator/sim-vehicles/README.md#known-gaps)
- [exercises and the fault engine](../../docs/driving-simulator/sim-rules/README.md#known-gaps)
- [the road network](../../docs/driving-simulator/sim-world/README.md#known-gaps)
- [the other drivers](../../docs/driving-simulator/sim-traffic/README.md#known-gaps)
- [the game](../../docs/driving-simulator/sim-game/README.md#known-gaps)
