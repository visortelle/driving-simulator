# Slice 2, review round 7: verdicts and fixes

The two findings left from slice 2, handled at the start of slice 3 within the half hour the brief allows. Both were
checked through the real bridge and server, with Godot started by `./run.sh`, as two new cases of
`game/tests/rewind_finish.tscn`. Both failed with the game's behaviour of round 6 (confirmed) and pass now. Both
fixes are small and in the game's script; no timeline decision moved into it (`Timeline` still decides what is
shown and what may be acted on).

| Id | Severity | Verdict |
|---|---|---|
| F1 | medium | confirmed and fixed |
| F2 | medium | confirmed and fixed |

After the fixes, all six cases of the check pass: `REWIND FINISH OK case A … case F …`.

## F1. A separately delivered refusal leaves the finish event unprocessed (medium)

Confirmed and fixed.

- Test: case E of `game/tests/rewind_finish.tscn`, with `main.gd`'s own polling kept. As in case C, the saved drive
  is played to its end while the game reads nothing. Then a replay is asked for that is refused only after it has
  been checked: a drive of another exercise (the case records one first). The check reads the bridge once at
  once, so the drive's last updates arrive while the request waits. The game then reads again, and the refusal
  comes alone, in a later poll. The finish must open the list.
- With round 6's game (events taken only when `poll()` brought a new state): `case E: finished at 109, saved and
  played back, 20 frames on at tick 109 of 109 (finish 109), list closed, message "replay refused: it is a drive
  of the exercise "free" …"`. The last state showed, and the finish was never acted on.
- Change (`game/main.gd`, `_process`): the game takes the events the timeline releases every frame, not only when
  a new state came. A refusal releases the events that waited for its answer without bringing a state. Now: `case
  E: … tick 107 of 107 (finish 107), list open, message "replay refused: …"`. The ordering test's game model
  (`crates/sim-server/tests/timeline.rs`, `frame`) already took events every frame, which is why it missed this.
  It now matches the game.

## F2. Opening the fault list during a replay load leaves rows targeting the wrong state (medium)

Confirmed and fixed.

- Test: case F of the same check. From the results of a drive with faults (the list open at the finish), the
  drive is saved as the replay P plays. P and then Tab go through the game's own input handler, before any poll.
  Thirty frames later, once the replay's answer has come, the list must show the faults of the state now shown.
- With round 6's game: `case F: results open with 3 faults; P, then Tab before the replay's answer, 30 frames on:
  replay to 108, list open with 3 rows, 0 faults shown`. The rows still pointed at the old drive.
- Change (`game/main.gd`): the list remembers the epoch of the timeline its rows were filled from. When the epoch
  shown changes while the list is open, it is filled again from the state now shown (`_fill_fault_list`), so every
  row points at a fault of that state. The bridge gives the epoch to the script (`SimBridge.epoch`). Now: `case F:
  … list open with 0 rows, 0 faults shown`.
