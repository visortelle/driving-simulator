# About this folder

The measurements of T-2241, how a wheel meets a kerb, as they were run on 2026-12-09. In the order to read them:

- `README.md`: the questions, the marks and the results. `README.as-written-before-any-run.md` is the page as it stood
  before any program was compiled.
- `results-table.md`: every mark's result, made from the outputs by `results-table.py`.
- `FINDINGS.md`: what the results mean.
- `kerb_spike.rs` and its three earlier forms: the program. `run.sh`: the runner.
- the outputs, `*.out`.
- `copy-source.tar.gz` and `copy-manifest.tsv`: the code that the program ran on, packed by `pack-copy.py`.

No spec came of it: by the rule declared before the runs no option was chosen (`README.md`, section 5 and the results).

## The code the program ran on

The line of its `IDENTITY` file:

> 7357ba527f29af4b over 143 files, copied 2026-12-09T15:28Z from the working tree of driving-simulator/ (hash taken the
> way project/reviews/T-2151/measurements/run.sh takes it). The traffic session's patch for T-2229 was applied at 15:17Z
> with the workspace's tests green, by its own word; whether this copy compiles is the build's first check.

`check-1.out` shows that it has this hash and compiles. No commit holds these files, so two files here keep them:

| File | Bytes | sha256 |
|---|---|---|
| `copy-manifest.tsv`, a line for each file | 15,830 | `49a7aadc692dbde2211a987326fba536f316170c0d527896f5d8c8269145a5ed` |
| `copy-source.tar.gz`, the files themselves | 414,616 | `c39c5e3c25c54b7e292a088e43bbed6dc5c40db10219e1758a19eb3a371cc9d0` |

**The measurements belong to the copy: the sedan of 2026-12-09T15:28Z, four wheels. They are never moved to the live code
by line number. T-2242 builds the chosen option on the code as it stands then and runs the marks again on what it built,
the cost marks included.**

At 19:46Z, when the manifest was written, 127 of the 143 files were the same in the working tree. These 16 differed:

- of `crates/sim-core/`: `src/lib.rs`, `src/snapshot.rs`, `src/vehicle/mod.rs`, `src/vehicle/params.rs`,
  `tests/exercise.rs`, `tests/texts.rs`;
- of the other crates: `godot-bridge/src/lib.rs`; `sim-protocol/src/codec.rs`, `sim-protocol/src/lib.rs`,
  `sim-protocol/src/timeline.rs`; `sim-server/src/convert.rs`, `sim-server/src/host.rs`, `sim-server/tests/replay.rs`,
  `sim-server/tests/server.rs`;
- of `data/`: `text/texts.csv`, `vehicles/sedan.toml`.

## The outputs

They were copied here by `copy-outputs.py`. In the copies three names of folders are written as placeholders, and nothing
else differs: `<copy>` is the scratch folder that held the copy of the code, `<repository>` is this repository's root, and
`<home>` is the home folder. The last column counts the lines that differ from the file as run.

| File | Bytes as run | sha256 as run (first 16) | Lines changed |
|---|---|---|---|
| `check-1.out` | 3,876 | `0625f824217e049d` | 3 |
| `build-1.out` | 1,642 | `f207a55404ebf1e2` | 4 |
| `build-2.out` | 1,428 | `b0a529a6629129ef` | 2 |
| `build-3.out` | 1,530 | `d09d17f83b8b3559` | 3 |
| `build-4.out` | 1,530 | `7750f983144b9403` | 3 |
| `build-5.out` | 1,530 | `b214af4ac7df6b2d` | 3 |
| `marks-1.out` | 152,076 | `5fbeaed1acc176a9` | 2 |
| `ticks1-1.out` | 358,725 | `2d25b2e14f9e5ede` | 2 |
| `ticks2-1.out` | 337,431 | `8613f418b631f1b7` | 2 |
| `ticks3-1.out` | 330,046 | `4731ae60daef3e17` | 2 |
| `cost-1.out` | 11,651 | `4147095bf6493a53` | 2 |
| `cast-1.out` | 23,439 | `238c2bc41a2fbcc5` | 2 |
| `near-1.out` | 165,414 | `eea1207fe1691081` | 2 |
| `exact-2.out` | 165,338 | `777a9cab92319830` | 2 |
| `pace-1.out` | 4,922 | `56ba59656a2386bd` | 2 |
| `energy-1.out` | 18,580 | `23a81b37a645c97e` | 2 |

Two runs are kept beside the copy and not here, so that this folder stays under 3 MB. Their results all stand in
`marks-1.out` and `exact-2.out`: `marks-2.out`, 152,076 bytes, `a5fdd5f23d21f01a`; and `exact-1.out`, 162,286 bytes,
`4c21d87360834aa4`.

## The program

Each output names its program by its hash, in its head.

| File | Bytes | sha256 (first 16) | Its runs |
|---|---|---|---|
| `kerb_spike.as-run-1.rs` | 137,580 | `6792bc6b23996da5` | `build-1`, `marks-1`, `ticks1-1`, `ticks2-1`, `ticks3-1`, `cost-1`, `build-2` |
| `kerb_spike.as-run-2.rs` | 150,488 | `8581f4423440fa33` | `build-3`, `cast-1`, `exact-1` |
| `kerb_spike.as-run-3.rs` | 157,005 | `9577d1a61800b5b9` | `build-4`, `near-1`, `exact-2`, `pace-1` |
| `kerb_spike.rs` | 158,856 | `f7a0bebd2c866ea3` | `build-5`, `energy-1`, `marks-2` |

`run.sh` is here in its last form: it gained the diagnostic's modes after the first runs.
