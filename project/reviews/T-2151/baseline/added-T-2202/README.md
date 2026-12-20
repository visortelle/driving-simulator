# The drives the sedan's baseline lacks, taken 2026-12-08 for T-2202

The baseline beside this folder (`../drives.tsv`, taken 2026-12-06) holds 27 recorded drives. Four were recorded
after it: `district-contact`, `district-route-traffic-clean`, `parallel-far` and `slalom-cone`. They were captured with
the baseline's own command from the game as it stood right before T-2202's first change, where the files under
`crates/` and `data/` with `Cargo.toml` and `Cargo.lock` (135 files) hash to `37bed76608bb1635` (the command of
`../README.md`), the same before and after the capture. The district's pack had the fingerprint `c8d40bfd0edbb880`.
All 31 drives passed `--check`, and the 27 of the baseline gave its paths and faults.

- `drives.tsv` and `<drive>.sample.csv`: as in `../`, for these four drives only.
- `added.py`: how they were made, and how a later capture is compared with both tables.

To compare a later capture, from the repository's root inside its shell, after the first two commands of `../README.md`:

```
python3 project/reviews/T-2151/baseline/baseline.py capture <a scratch folder>
python3 -B project/reviews/T-2151/baseline/added-T-2202/added.py compare <that folder>
```
