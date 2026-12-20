# The sedan's baseline, taken 2026-12-06

Every recorded drive of the game as it stood before the vehicles' design (T-2151) is built: its path and its faults.
The first task that changes how the sedan is described carries the bar that every one of these drives still gives
the same path and the same faults; the state hash may change with the state's shape.

- `drives.tsv`: one line per drive: its ticks, a hash of its path (six columns of what `sim-headless` prints, found by
  their names: the tick, the position to a tenth of a millimetre, the heading to a hundredth of a degree, the speed),
  its faults and a hash of them (the named fields of each fault and of the line that says where the exercise
  finished), and the final tick with the state hash of that day. A column or a field added later changes no hash.
- `<drive>.sample.csv`: the path once a second, then the faults: enough to see where two paths part.
- `baseline.py`: how it was made, and how a later capture is compared with it.

What it was taken from: the game's folder as it enters the repository with commit file 58, where the files under
`crates/` and `data/` with `Cargo.toml` and `Cargo.lock` (120 files) hash to `38659b7a06ee2856`
(`find crates data Cargo.toml Cargo.lock -type f | LC_ALL=C sort | xargs shasum -a 256 | shasum -a 256`, run in
`driving-simulator/`). The district's pack was generated the same minute: 47 lanes, 62 junction paths in 11
junctions, 52 signs, 1 route; fingerprint `c8d40bfd0edbb880`. All 27 drives passed `--check`.

To take it again and compare, from the repository's root inside its shell:

```
cargo build --manifest-path driving-simulator/Cargo.toml -p sim-server -p district-gen
cargo run --manifest-path driving-simulator/Cargo.toml -q -p district-gen -- driving-simulator/data/worlds/district.toml driving-simulator/local/worlds/district.network
python3 project/reviews/T-2151/baseline/baseline.py capture <a scratch folder>
python3 project/reviews/T-2151/baseline/baseline.py compare <that folder>
```
