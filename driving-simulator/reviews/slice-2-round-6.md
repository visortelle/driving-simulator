# Slice 2, review round 6: verdicts and fixes

The answers to the sixth external review of slice 2. Both findings were checked through the real bridge and server
with Godot started by `./run.sh`, before any change: both failed on the code as reviewed (confirmed). As the
coordinating session asked, they are fixed as one class rather than one by one: a change of the timeline meeting
messages already on their way. Commands run from `driving-simulator/`; `NIX` is
`nix develop .. --command`.

| Id | Severity | Verdict |
|---|---|---|
| F1 | medium | confirmed and fixed |
| F2 | medium | confirmed and fixed |

After the fixes: `NIX cargo test --workspace --manifest-path Cargo.toml` passes 126 tests (sim-core 74, sim-protocol
7, sim-server 45), the 15 recorded drives among them with their expected faults unchanged; `cargo clippy --workspace
--all-targets` has no warnings; `cargo fmt` is clean. Through `./run.sh`, the seven checks without a screen pass,
`REWIND FINISH OK` now with four cases (`PROGRESS.md` has their lines).

## The rule, once for the class

Reviews 2 (F4), 5 (F1) and 6 (F1, F2) each found one more ordering in which a change of the timeline (restart,
rewind, take-over, restore) met messages already on their way. The fix is one rule, written in
`sim_protocol::ServerMessage` and in `docs/architecture.md` (Protocol and server, "The timeline rule").

- **The server** (`crates/sim-server/src/host.rs`). An epoch counts the changes of the timeline it has carried out:
  restart, restore, playing a replay, playing from a tick, taking over (`Control::change`). It goes up exactly when
  one is carried out. Each is answered at once: carried out, with a state of the new epoch and no events; refused,
  with the new `ServerMessage::Declined`, which names the change and keeps the epoch. A restart used to be
  answered only by the next live tick, which never came while the drive was paused (F2's deadlock). It is now
  answered at once like the others; the reset itself still acts with the next live tick, whose input records it.
  Every message the server sends carries the epoch it was produced in: states, refusals, the welcome, errors,
  checkpoints and replays. This replaces round 5's count of jumps, which counted refused jumps too and left
  restarts out. The protocol is now version 4.
- **The client** (`crates/sim-protocol/src/timeline.rs`, `Timeline`, plain Rust without Godot). It shows the newest
  state of its epoch and drops whatever is older. While a change it asked for waits for its answer, it releases no
  event to act on, since the change may replace them. On the answer it drops the events the change replaced, or,
  on a refusal, releases them all, in order, as if the change had never been asked for. The server answers every
  change, so nothing waits for what cannot come. The bridge only feeds it (every control sent, every state and
  refusal received) and reads it (`crates/godot-bridge/src/lib.rs`); GDScript takes no timeline decision.
- **Where I departed from the coordinator's sketch, and why.**
  - The client keeps the changes waiting in order, not at most one. Normally one waits, but the game can ask
    twice in one frame (two keys). Answers come in the order the changes were sent, so they settle one by one,
    and refusals name what they refuse. This needs no queue of unsent requests in the client.
  - States are shown at once even while a change waits; only acting on events waits. My first version held the
    states too, and the walk below found that two changes in flight then left a state of an older epoch on
    screen. A state of the current epoch is true until the answer replaces it.
- **The test that walks the orderings** (`crates/sim-server/tests/timeline.rs`). `every_ordering_keeps_the_timeline_rule`
  has a real host in real time, on a clock the test moves, and the real `Timeline`. The game's reactions follow
  `main.gd` (a finish opens the list and pauses; a restart, rewind or take-over closes it first). Two queues, one
  each way, deliver in order. A seeded SplitMix64 picks each step: the host handles a message, the clock moves a
  tick, a message reaches the client, a frame, or a player action. The actions are opening or closing the list,
  restarting, playing from a tick, playing a replay (valid or damaged), taking over, restoring (valid or damaged),
  and driving. The replay is of bay parking forwards and ends on its finish.
  - After every step: no state of an older epoch is shown; events are acted on only while no change waits and
    the client's epoch is the host's; the list is held open by a finish only if that finish is of the current
    epoch.
  - Whenever both queues are empty: the client shows the last update the host sent; it has acted on exactly the
    events of the host's current epoch (nothing lost, nothing a refusal left out); and the host is paused exactly
    when the client asked.
  - 96 sequences of 400 steps: 31 finishes acted on, 1,502 refusals, 2,171 changes carried out, in 3.7 s. A
    failure names its seed and its last 40 steps.
  - The cases of earlier reviews are named sequences in the same harness:
    `review_2_f4_a_take_over_at_the_finish_does_not_finish_again`,
    `review_5_f1_a_finish_read_before_a_rewind_does_not_pause_it`,
    `review_5_f1_a_finish_and_a_rewind_in_one_batch_do_not_pause_it`,
    `review_6_f1_a_refused_replay_keeps_the_last_update_and_its_finish`,
    `review_6_f2_a_restart_with_an_unread_finish_starts_a_new_attempt`. Review 4's findings (turns, Godot's
    folders) were not of this class; review 3's change of exercise (F3) is a new connection with a new `Timeline`,
    covered by `exercise_change.tscn`.
  - Whether the walk finds what it is for: I broke `Timeline` twice on purpose and restored it after. First,
    releasing events while a change waits (F2's kind of bug): the walk failed at seed 0 ("[SelectorMoved(Drive)]
    acted on while a change asked for could still replace them"), and so did the named review-6 F2 case. Second, a
    refusal dropping what waited (F1's kind): the walk failed at seed 3, and so did the named review-6 F1 case.
- Also `the_epoch_counts_the_changes_carried_out_each_answered_at_once` (`crates/sim-server/tests/replay.rs`)
  replaces round 5's count test. It checks each change carried out and answered at once (epochs 0, 1, 1, 2, 2, 3,
  4, 5, 5), and each of the five refused by name with the epoch kept. Four unit tests of `Timeline` and one of
  `Control::change` are in `sim-protocol`. The server tests now expect `Declined` where a change is refused.
  `sim-headless` reads the restart's answer.

## F1. A refused jump can permanently discard the final replay update (medium)

Confirmed and fixed.

- Test: case C of `game/tests/rewind_finish.tscn`, through the real bridge and server. The saved drive of bay
  parking forwards, which ends on its finish, is played back while the game reads along, until shortly before the
  finish. Then the game stops reading, the replay runs to its end, and a damaged replay file is asked for. Once
  the game reads again, it must show the replay's last update, act on its finish (the list opens) and show the
  refusal.
- On the reviewed code: failed, `case C: finished at 106, saved and played back, 20 frames on at tick 66 of 106
  (finish -1), list closed, message "replay refused: not a replay file"`. The last updates were thrown away and
  the finish lost.
- Now: `case C: finished at 109, saved and played back, 20 frames on at tick 109 of 109 (finish 109), list open,
  message "replay refused: not a replay file"`. In Rust: `review_6_f1_a_refused_replay_keeps_the_last_update_and_its_finish`,
  and the walk.
- Change: the rule above. The refusal is `Declined`; the client never drops anything of its epoch for a change it
  asked for, and releases all of it when the change is refused.

## F2. A queued finish can still pause a pending restart (medium)

Confirmed and fixed.

- Test: case D of `game/tests/rewind_finish.tscn`. The car finishes while the game reads nothing. With the list
  closed, Backspace goes through the game's own input handler, and the game reads the old finish at once
  (`main._process` called before the next tick). Twenty frames later a new attempt must have started, with no
  faults, the list closed and the ticks running. (`-- --case=D` starts the check at this case.)
- On the reviewed code: failed, `case D: … attempt from tick 0 (was 0), 3 faults, list open, ticks 138 to 138`.
  The old finish reopened the list and paused the drive, and the reset never came.
- Now: `case D: restarted at tick 0 with the finish unread: attempt from tick 139 (was 0), 0 faults, list closed,
  ticks 157 to 177`. In Rust, with the host's clock moved only by the test (the gated clock the reviewer asks
  for): `review_6_f2_a_restart_with_an_unread_finish_starts_a_new_attempt`, and the walk.
- Change: the rule above. A restart is a change of the timeline, answered at once in a new epoch. While it waits,
  the old finish is not released; its answer drops it.
