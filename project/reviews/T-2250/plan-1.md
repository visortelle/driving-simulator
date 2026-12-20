# Plan: T-2250, the standoff's turn goes only to a driver who can use it (plan 1)

Author: claude (Opus 5.5, xhigh), 2026-12-11. Level: routine (D-0160), as T-2229 and T-2190 were: the builder plans,
Opus builds, Codex reviews at high effort. Every fact with a file and line comes from a read in this session of the
main checkout. Its simulator code equals the snapshot commit c934ea4a829bf071fe3f8984bdcd7a5bbc7e9bf1. Paths starting
with `crates/` are under `driving-simulator/`. It is built after T-2249 (the room after a junction path counts those
on the path), on the same functions. Its long runs are run once on both changes; see "Order" below.

## What is wrong

- `crates/sim-core/src/traffic.rs:1332-1352`, in `Snapshot::of`: the standoff's winner at a junction is chosen
  among the vehicles that wait at their line (`waiting_since` is set), that the rules alone do not let go
  (`free[i]` false), that stand at rest within the stop zone, and that have waited at least `standoff_s` (4 s,
  `data/traffic/default.toml:65`). The earliest stop wins, then the lower identity.
- Whatever holds a vehicle counts the same there. `free[i]` is `junction(..., false).may` (`:1328-1331`). `junction`
  says no for four reasons: the signal (red, red with amber, or an amber decided as a stop, `:1533-1539`); the stop
  sign before the stand is made (`:1540-1550`); no room after the path (`:1554`, `room_after`); and `clear_to_enter`,
  which is the other road users: occupied or reserved conflicting paths, those it waits for, and the player
  (`:1555-1561`, `:1880-1954`).
- So a vehicle held by a red light or for lack of room can win. The winner is the only one the standoff rule decides
  again (`Snapshot::decision`, `:1362-1372`). It cannot use the turn, and nobody else at that junction gets one while
  it holds it. T-2104 saw the turn go to a driver with no room after its path while another with room waited, with no
  check failing (its work log, 2026-12-07, observation b).
- What the standoff is for, in the drivers' page's words (`docs/driving-simulator/sim-traffic/driving.md:67-73`): it
  picks one winner among the vehicles the rules hold, which may go past those it waits for that the rules hold too.
  The rule on the traffic's page (`docs/driving-simulator/sim-traffic/README.md:63`, rule 16) says "drivers who have
  waited at their lines for one another", which the code does not keep: a driver at a red light waits for its light.

## The change

### 1. Why a driver is held

`AtJunction` (`traffic.rs:1499-1510`) gains one field, `others_only: bool`: the rules hold the driver only because of
other road users. In `junction` it is true when the signal or the stop sign lets it go (`enter`), the room after the
path is there (or the amber committed it, `:1554`), and `clear_to_enter` says no. It is false when the driver may go,
and when its signal, its stop sign or the room holds it.

`AtJunction` lives in the step's `Snapshot`, never in the state (`Snapshot` is built from `&[Car]` each step,
`traffic.rs:1187-1206`). So the snapshot format, the protocol and the replay files do not change.

### 2. Who may win

In `Snapshot::of`'s winner loop (`:1335-1351`), a vehicle is a candidate only when `ahead[i]` holds a decision whose
`others_only` is true. The other conditions stay: waiting at its line, at rest within the stop zone, `standoff_s`
waited, the earliest stop then the lower identity. `ahead` is already worked out before the loop (`:1328-1330`), so the
loop reads it.

A grant already given is not touched. A winner keeps its grant until it is on its path (`traffic.rs:148`); if its room
goes after it won, it keeps the grant, as today. That case is named in "What it does not do".

### 3. A seeded test that fails without the change

In `traffic_tests.rs`, beside `round1::f5_the_standoff_winner_keeps_its_grant_until_it_has_entered`
(`traffic_tests.rs:2545-2621`), whose scene it reuses: the uncontrolled T-junction of the district, three vehicles in a
cycle of priority (each yields to the next), placed 2 m before their lines, standing. They stopped one after another,
the first five seconds ago (`set_waiting`).

- The vehicle without room has the player's car standing in the lane after its path, the car's rear within the room
  that vehicle needs. The cycle is chosen among the T-junction's cycles of priority so that neither other path of the
  cycle ends in that lane. The test asserts that the player's footprint is on that lane only, not in the junction and
  not on another path.
- In the main case the vehicle without room is the first to have stopped. Stepped for 20 simulated seconds, the
  second to have stopped enters its path, and the first stays before its line.
- Without the change the first wins, cannot go, and nobody enters: the test fails.
- Three seeds draw which of the three vehicles has no room, each printed on failure. Whichever it is, the earliest of
  the other two to have stopped enters its path, and the one without room stays before its line.

### 4. The runs, the pages

- The normal run inside `nix develop` (`cargo test --workspace --no-fail-fast`).
- `traffic_keeps_its_rules_for_hours` (five seeds of two hours on the district) and
  `traffic_keeps_its_rules_on_a_large_grid` (five seeds, 2,000 vehicles held 40 minutes, about 33 minutes in release),
  every check after every step. Today's figures (`docs/driving-simulator/sim-traffic/checks.md:68-69`, `:75-77`) are
  compared and renewed.
- The recorded drives (`crates/sim-server/tests/scenarios.rs` over `data/scenarios/`): a drive with traffic whose faults
  or finish change is recorded again, and the handoff names it.
- `crates/sim-core/tests/traffic_replay.rs` and the game's traffic check (`game/tests/traffic.tscn`, headless).
- Pages: rule 16 on the traffic's page (`README.md:63`) says the drivers who have waited "for one another" are those
  held only by other road users; the drivers' page's standoff section (`driving.md:69-73`) says which vehicles the rules
  hold count, and that one held by its signal, its stop sign or the room after its path is not a candidate. Each page
  whose `code:` lists `traffic.rs` or `traffic_tests.rs` is read against the change, and the handoff names each with the
  sentence corrected or "nothing to correct".

## Order with T-2249

T-2249 is built, verified and handed off first. T-2250 is then built on top, in the same checkout and on the same
functions. The long runs and the recorded drives are run on T-2249's state for its own handoff, and again on both
changes for T-2250's: the large grid takes about 33 minutes a run, and each task's figures must be its own.

## What it does not do

- A grant given to a driver that later loses its room is kept, as today. If the long runs show it, it is a new
  finding, written down and proposed, not fixed here.
- It does not change who wins among the candidates, nor the standoff time.
- No change of the traffic's data, the snapshot format or the protocol.

## Risks

- A junction where every waiting driver is held by its signal or its room has no winner now; before, one of them won
  without effect. Nothing waited on that winner, so nothing that moved before stops now.
- T-2229's prototype of this rule, at 240 arrivals an hour, left three seeds failing at the same ticks and two later
  (its work log, 2026-12-08). The shipped rate is 180 an hour; the long runs are the check.
