# About this folder

The two measurements that T-2151 asked for, as they were run on 2026-12-06: the questions and pass marks
(`README.md`, and `README.as-written-before-any-run.md` for the marks as they stood before any program was
compiled), the programs (`hitch_spike.rs`, `hitch_diag.rs`, `swept_path.rs`, with the earlier forms that produced
the earlier runs), `run.sh`, the whole output of every run (`hitch-1.out` to `hitch-11.out`, `district-1.out`,
`district-2.out`), the table of every mark made from the outputs by script (`results-table.md`) and the working
notes (`FINDINGS.md`). The design that came of them is `project/specs/SPEC-sim-vehicles.md`.

The files were written in the planning session's notes and copied here by script on 2026-12-07. Three names of
folders on the machine that ran them are written as placeholders in the copies, and nothing else differs:
`<copy>` is the scratch folder that held the copy of the game's code, `<repository>` is this repository's root,
and `<home>` is the home folder (in one line of `hitch-4.out`, a message of the shell about its cache).
In `run.sh` the line that named the repository's root now works it out from this folder's place. The last column
counts the lines that differ from the file as run.

| File | Bytes as run | sha256 as run (first 16) | Lines changed |
|---|---|---|---|
| `FINDINGS.md` | 11,545 | `71e64f53f0ca0743` | 0 |
| `README.as-written-before-any-run.md` | 9,833 | `0cf87fb4d66d99b0` | 0 |
| `README.md` | 41,519 | `b6f66e6f79ab67c7` | 0 |
| `district-1.out` | 6,882 | `1c44104f945d5ed0` | 3 |
| `district-2.out` | 24,676 | `ccadd5d0ac5374ba` | 3 |
| `hitch-1.out` | 18,783 | `e6dcb096543f323c` | 5 |
| `hitch-10.out` | 42,638 | `a5defd5ebaccfb14` | 3 |
| `hitch-11.out` | 42,590 | `02f1367640291ebe` | 3 |
| `hitch-12.out` | 48,538 | `e7cfb6142bbddc82` | 3 |
| `hitch-13.out` | 48,481 | `b7a5da91850030e9` | 3 |
| `hitch-2.out` | 39,805 | `e71aec1aef9b2544` | 3 |
| `hitch-3.out` | 39,887 | `86d60aa4cc6fcc85` | 3 |
| `hitch-4.out` | 40,234 | `641532336c500c26` | 4 |
| `hitch-5.out` | 39,997 | `aedb572023a47547` | 3 |
| `hitch-6.out` | 40,050 | `c3238eaddb6714ba` | 3 |
| `hitch-7.out` | 40,902 | `be6fdbc30e2b3505` | 3 |
| `hitch-8.out` | 41,120 | `1f6e63f6af59a7e4` | 3 |
| `hitch-9.out` | 42,478 | `7eb2d4f9e19b7d6a` | 3 |
| `hitch_diag.as-run-8.rs` | 11,369 | `fe2f450fe55fca88` | 0 |
| `hitch_diag.rs` | 13,080 | `33fd314ac752f2a4` | 0 |
| `hitch_spike.as-run-1.rs` | 44,757 | `be6569a78481292e` | 0 |
| `hitch_spike.as-run-11.rs` | 52,126 | `75f72a086efc3582` | 0 |
| `hitch_spike.as-run-8.rs` | 50,647 | `9f4d9e3e0143ec47` | 0 |
| `hitch_spike.rs` | 52,126 | `75f72a086efc3582` | 0 |
| `results-table.md` | 13,266 | `c72cd5aa5e906ac1` | 0 |
| `run.sh` | 3,485 | `1186c58b529ab644` | 1 |
| `swept_path.as-run-1.rs` | 32,228 | `bbbc44ce17af60ef` | 0 |
| `swept_path.rs` | 33,538 | `8e9dd005f6454e2c` | 0 |

Added after the review's round 1, on 2026-12-07: runs 12 and 13, run on the same copy of the game and copied here the
same way (the rows of `hitch-12.out` and `hitch-13.out`). `hitch_spike.as-run-11.rs` is `hitch_spike.rs` as it ran
runs 9 to 11, which the row of `hitch_spike.rs` above describes; `hitch_spike.rs` is now the program of runs 12 and
13, 61,770 bytes, sha256 `45eec2a11f0b02c2`. `README.md` gained two sections before its part 2 (what was added,
written before the runs, and their results); without them it is the file of its row above, byte for byte.
`hitch_diag.rs` did not change.
