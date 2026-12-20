---
id: 01a25cef-59ea-7b67-84d5-992ebdc9710b
title: What a drive's recording costs
type: reference
visibility: internal
status: current
updated: 2026-12-14T03:36Z
rev: cb055619033addefab855db66998382a687cf82f
tasks:
  - T-2181
  - T-2204
  - T-2251
  - T-2209
  - T-2277
  - T-2259
  - T-2205
  - T-2222
spec: []
code:
  - driving-simulator/crates/sim-server/tests/recording.rs
  - driving-simulator/crates/sim-server/src/host.rs
  - driving-simulator/crates/sim-core/src/replay.rs
---
# What a drive's recording costs

## What it covers

What the server keeps of the drive it records, the bound it keeps it within, what a drive longer than that loses, and
the measured size of a recording and cost of loading one. The source is the ignored test `what_a_recording_costs` in
`driving-simulator/crates/sim-server/tests/recording.rs`. How replays and the server work is on [the simulation's
page](README.md). The tests of the bound, and of a
row of the fault list past it, are in `driving-simulator/crates/sim-server/src/host_tests.rs`.

## Reference

A recording holds the input of every tick from its start, and a key frame, a whole snapshot, at the start and
every 300 ticks. What the bound counts is the bytes of the key frames plus the inputs as they lie in memory, 24
bytes each (`Replay::held_bytes`). The spare room the vector of key frames and the queue of inputs keep for
growing is not counted, so the process holds a little more than the figure. In the file an input of these drives
takes 16 bytes, and one with every field at its largest 26.

The server holds a recording within 32 MiB (`RECORDING_BYTES` in `crates/sim-server/src/host.rs`), for three reasons.
First, it is half the largest frame the loopback transport accepts, 64 MiB, so the file of a recording within the
bound fits one message however many of its bytes are inputs. An input with every field at its largest takes 26 bytes
on the wire for the 24 the bound counts, so the worst case is about 35 MiB. The unit test
`the_file_of_a_recording_within_the_bound_fits_one_frame_whatever_its_inputs` in `crates/sim-server/src/tcp.rs` keeps
that true.

Second, it holds longer than a driving test lasts on the district. The measured history below covers 88.75 minutes
with the shipped traffic and 275.42 minutes without it. Third, a key frame grows with the number of road users.
Counting bytes keeps the memory budget the same on a busier road, where it holds a shorter drive.

Past the bound the oldest five seconds go. The recording is measured at each key frame, with room added for the
inputs of the interval now begun. While that figure would pass the bound, the oldest whole interval is forgotten:
its key frame goes, with the inputs before the next key frame, and the recording starts there. So more
than one interval goes if one is not enough, while the newest key frame and the inputs after it always stay.
A retained key frame can begin while the starter turns. It saves the ticks already turned, the initial wait lamp,
the preheat left and whether the starter was held. Loading resumes that turn without a second press.

Replay format 6 and checkpoint format 3 still wrap the saved simulation. Its snapshot format is now 13.
The server refuses another build or snapshot version, even inside a recording. The first retained frame must pass the
[drivetrain checks](../sim-vehicles/drivetrain.md). After that the recorded inputs must reproduce each later frame.

A state larger than the bound is therefore still recorded, as that key frame and those inputs alone, and the recording
then holds more than the bound. Nothing bounds a state, and a key frame is all of it, the configuration included.
Forgetting that key frame too would leave nothing to watch again or take over, and it is no more than one further copy
of what the simulation holds anyway. The shipped worlds are far from it, with measured key frames around 3 to 26 kB against 32 MiB.
The file of such a recording has no promise to fit one message. Past 64 MiB the server cannot send it over the
loopback transport and closes the connection.

The drive itself is never touched. The simulation's states are the same with any bound, and a drive past the bound
goes on tick for tick like the same drive recorded without one. A moment before what the recording still covers is
refused like any other moment outside it. Playing from such a tick is answered with `replay refused: tick 1499 is
outside the recording (1500 to 6000)`, and a take-over with `take-over refused: …`.

The server decides a row of the [fault list](../sim-game/drive.md#the-fault-list) when the request arrives.
The game sends the fault's tick and a start up to three seconds earlier within the attempt, in the control
`PlayMoment`. The server plays from the requested start or the recording's first tick, whichever is later.
If the recording has lost the fault itself, the game shows the server's reply,
`that moment is no longer recorded: the recording starts after it`.

A replay file can start after a fault it lists, since its first key frame holds the attempt's faults. The check
`driving-simulator/game/tests/row_gone.tscn` plays such a file and chooses that row. The example
`driving-simulator/crates/sim-server/examples/replay_after_a_fault.rs` writes the file.

A take-over inside the kept part keeps the history up to its tick and goes on recording live, and that recording is
cut the same way as the drive goes on. A recording a recorder is resumed from is not cut at once. One already over the
bound, from a take-over inside a replay longer than it, is cut at its next key frame, so it holds more than the bound
for up to 5 s.

These measurements come from an Apple M4 Pro (12 cores, 24 GB, macOS 26.5.2) with Rust 1.98.1 on 2026-12-14.
Both tests used `sim-core/0.1.0+3e8fa25c3f7dd108`. Run these commands from the repository root.

```sh
nix develop --command cargo test --locked --manifest-path driving-simulator/Cargo.toml -p sim-core \
  --test drawn cab_layout_bytes -- --ignored --nocapture
nix develop --command cargo test --locked --release --manifest-path driving-simulator/Cargo.toml -p sim-server \
  --test recording -- --ignored --nocapture
```

The first test measures the sedan on the training ground. Its three mirrors add 100 bytes to each snapshot body,
including one byte for the count. The [drawing](../sim-vehicles/description.md#what-is-drawn) takes 197 bytes
in all. The welcome sends the class separately. The saved vehicle already included it. <!-- T-2259 -->

| Default preset, seed 3 | Body | Checksum | Other header and length | Total |
|---|---:|---:|---:|---:|
| First key frame, tick 50 | 2,775 | 9 | 51 | 2,835 |
| Second key frame, tick 350 | 2,782 | 9 | 51 | 2,842 |
| Replay through tick 450 | 12,500 | 10 | 51 | 12,561 |

The three optional class tables together add 81 bytes to each default snapshot body.
Before class tables the two frames took 2,755 and 2,762 bytes. Each grew by 80 bytes because its checksum shrank by one.
The replay grew from 12,400 bytes by 161 bytes, including one extra checksum byte.
Its body also holds 400 inputs of 17 bytes each and 23 other bytes. <!-- T-2222 -->

The second test measures the district in release mode. The driver holds the brake. The quiet run has no traffic.
With the shipped traffic the car stands 8 m east of the start to let other drivers enter the main road.
The table gives the range over minutes one to three without traffic and eleven to twenty with it.
Loading includes checking the recorded inputs through the last key frame.

| District | File bytes per minute | Held bytes per minute | File bytes at one hour | Held bytes at one hour | Load one hour |
|---|---:|---:|---:|---:|---:|
| Quiet | 92,950 to 95,872 | 121,703 to 124,523 | 5,584,674 | 7,309,025 | 0.35 s |
| Shipped traffic | 331,918 to 365,322 | 360,646 to 394,050 | 20,586,390 | 22,310,056 | 2.64 s |

A minute includes 86,400 bytes of inputs in memory and twelve new key frames. The first minute also includes the
starting frame. The times are medians of three release runs. The 32 MiB limit applies to the held bytes. <!-- T-2259 -->

The recorder forgets whole intervals. The first tick where it drops one tells us when the recording started to
shrink. To measure how much history remained, the test drove another 900 ticks and subtracted the first retained
tick from the final tick. <!-- T-2259 -->

| District | First eviction tick | Retained ticks | Minutes | Held bytes | File bytes | Load and check |
|---|---:|---:|---:|---:|---:|---:|
| Quiet | 991,800 | 991,500 | 275.42 | 33,541,622 | 25,626,203 | 1.60 s |
| Shipped traffic | 321,300 | 319,500 | 88.75 | 33,535,084 | 30,985,507 | 3.94 s |

Before class tables these drives retained 277.67 minutes without traffic and 88.92 with traffic.
Over the last 900 ticks a step including recording took a median 1.6 µs without traffic and 12.6 µs with it.
The longest steps across all three runs took 18.4 and 68.2 µs respectively.
These times exclude the host's state message. <!-- T-2222 -->

The game launcher builds in debug mode. For comparison, the earlier build `sim-core/0.1.0+1881944dcbe6fe42`
on 2026-12-12 used the same machine and test without `--release`. Loading and checking an hour took 8.43 s
without traffic and 47.04 s with it. The full recordings took 39.43 and 71.26 s.

The honest limits. How long the bound holds follows the world's traffic, and the figures above are the district's. A
road user adds about 700 bytes to a key frame, from the key frames of the busy district against those of the quiet
one, allowing for what the traffic costs with nobody inside. A world with 2,000 of them would have key frames of about
1.4 MB, and the bound would then hold about two minutes of driving.

While a recorded moment plays, the server holds the recording twice, once in the recorder and once as the replay being
played, and playing from a tick clones it again. Asking for the recording writes the whole file and holds it in the
reply, which is another copy of that size. So the memory a drive needs is a small multiple of the bound rather than
the bound itself.

The containers' spare room is not counted, as above. A replay a client gives the server with `PlayReplay` is held as
it was given and is not cut to the bound; what limits it is the frame, 64 MiB over the loopback transport.
