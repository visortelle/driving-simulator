#!/usr/bin/env python3
"""The recorded drives the sedan's baseline (../drives.tsv, taken 2026-12-06) lacks, captured for T-2202 from the game
as it stood right before that task's first change, and the comparison of a later capture with both tables.

    python3 -B added.py derive  <raw folder>    write drives.tsv and a sample for each drive ../drives.tsv lacks, here
    python3 -B added.py compare <raw folder>    compare a capture with ../drives.tsv and drives.tsv; exit 1 on a difference

Run from the repository's root, inside its shell (nix develop), after `../baseline.py capture <raw folder>`. `-B` keeps
Python from writing a cache beside either file. Both steps use ../baseline.py's own reading, sampling and columns, so a
row here means what a row there means; nothing in ../ is written.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))
import baseline  # noqa: E402  (../baseline.py)


def table(folder):
    lines = open(f'{folder}/drives.tsv').read().splitlines()[1:]
    return {line.split('\t')[0]: line.split('\t') for line in lines}


def derive(raw):
    known = table(baseline.HERE)
    every = baseline.scenarios
    # The baseline's own derive, given only the drives it lacks and this folder to write into.
    baseline.scenarios = lambda: [name for name in every() if name not in known]
    baseline.HERE = HERE
    return baseline.derive(raw)


def compare(raw):
    old, new = table(baseline.HERE), table(HERE)
    bad = [f'{name}: in both tables' for name in sorted(set(old) & set(new))]
    want = {**old, **new}
    for name in baseline.scenarios():
        if name not in want:
            bad.append(f'{name}: in neither table (a new drive)')
            continue
        got = baseline.read(raw, name)[3]
        if got[1:3] != want[name][1:3]:
            bad.append(f'{name}: the PATH differs (ticks {want[name][1]} -> {got[1]}, hash {want[name][2]} -> {got[2]})')
        if got[3:5] != want[name][3:5]:
            bad.append(f'{name}: the FAULTS differ ({want[name][3]} -> {got[3]})')
    for name in sorted(set(want) - set(baseline.scenarios())):
        bad.append(f'{name}: in a table, no longer a drive')
    print('\n'.join(bad) if bad else f'{len(want)} drives: the same path and the same faults as the two tables')
    return 1 if bad else 0


if __name__ == '__main__':
    steps = {'derive': derive, 'compare': compare}
    if len(sys.argv) != 3 or sys.argv[1] not in steps:
        raise SystemExit(__doc__)
    sys.exit(steps[sys.argv[1]](sys.argv[2]))
