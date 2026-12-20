#!/usr/bin/env python3
"""The sedan's baseline: every recorded drive's path and faults, before the vehicle's description changes shape.

    python3 baseline.py capture <raw folder>            run every scenario without a screen, one output file each
    python3 baseline.py derive  <raw folder>            write drives.tsv and one sample per drive beside this file
    python3 baseline.py compare <raw folder>            compare a later capture with drives.tsv; exit 1 on a difference

Run from the repository's root, inside its shell (nix develop), with the game built: capture calls
driving-simulator/target/debug/sim-headless and reads the district's pack from driving-simulator/local/worlds.
A drive's path is six columns of what sim-headless prints, found by their names (tick, x_m, y_m, z_m, heading_deg,
speed_kmh); its faults are the named fields of the comment lines that name a fault and of the line that says where the
exercise finished. A column or a field added later changes no hash. The state hash is kept but is expected to change
when the state's shape changes: the bar is the path and the faults.
"""
import hashlib
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
GAME = 'driving-simulator'


def scenarios():
    folder = f'{GAME}/data/scenarios'
    return sorted(n[:-5] for n in os.listdir(folder) if n.endswith('.toml'))


def capture(raw):
    os.makedirs(raw, exist_ok=True)
    failed = []
    for name in scenarios():
        run = subprocess.run(['target/debug/sim-headless', f'data/scenarios/{name}.toml', '--check'], cwd=GAME,
                             capture_output=True, text=True)
        open(f'{raw}/{name}.csv', 'w').write(run.stdout)
        if run.returncode != 0:
            failed.append(f'{name}: exit {run.returncode}: {run.stderr.strip()[:200]}')
    print(f'{len(scenarios())} drives captured into {raw}' + (f'; FAILED: {failed}' if failed else ''))
    return 1 if failed else 0


PATH_COLUMNS = ['tick', 'x_m', 'y_m', 'z_m', 'heading_deg', 'speed_kmh']
FAULT_KEYS = ['tick', 'kind', 'x', 'z', 'tier', 'points']
END_KEYS = ['finished_at', 'stop_signal_at']


def read(raw, name):
    """A drive's path is the six named columns, found by the header's names, so a column added later (a gear, an
    engine speed) changes no hash; its faults are the named fields of the fault lines and of the line that says where
    the exercise finished."""
    lines = open(f'{raw}/{name}.csv').read().splitlines()
    rows = [line for line in lines if not line.startswith('#')]
    header = rows[0].split(',')
    at = [header.index(column) for column in PATH_COLUMNS]
    path = [','.join(row.split(',')[i] for i in at) for row in rows[1:]]
    fields = lambda line: dict(part.split('=', 1) for part in line[2:].split() if '=' in part)
    marks = [line for line in lines if line.startswith('# fault') or line.startswith('# finished_at')]
    faults = []
    for line in marks:
        keys = FAULT_KEYS if line.startswith('# fault') else END_KEYS
        faults.append(' '.join(f'{key}={fields(line)[key]}' for key in keys))
    final = next(line for line in lines if line.startswith('# final_tick'))
    sha = lambda part: hashlib.sha256('\n'.join(part).encode()).hexdigest()[:16]
    return rows, marks, final, [name, str(len(path)), sha(path), str(len(faults) - 1), sha(faults), final[2:]]


HEAD = ['drive', 'ticks', 'path_sha256', 'faults', 'faults_sha256', 'final (the state hash may change)']


def derive(raw):
    table = ['\t'.join(HEAD)]
    for name in scenarios():
        rows, faults, final, line = read(raw, name)
        table.append('\t'.join(line))
        # the header, one row a second, the last row, then the faults: enough to see where two paths part
        sample = [rows[0]] + rows[1::60] + ([rows[-1]] if (len(rows) - 2) % 60 else []) + faults + [final]
        open(f'{HERE}/{name}.sample.csv', 'w').write('\n'.join(sample) + '\n')
    open(f'{HERE}/drives.tsv', 'w').write('\n'.join(table) + '\n')
    print(f'{len(table) - 1} drives written to {HERE}/drives.tsv')
    return 0


def compare(raw):
    want = {line.split('\t')[0]: line.split('\t') for line in open(f'{HERE}/drives.tsv').read().splitlines()[1:]}
    bad = []
    for name in scenarios():
        if name not in want:
            bad.append(f'{name}: not in the baseline (a new drive)')
            continue
        _, _, _, got = read(raw, name)
        if got[1:3] != want[name][1:3]:
            bad.append(f'{name}: the PATH differs (ticks {want[name][1]} -> {got[1]}, hash {want[name][2]} -> {got[2]})')
        if got[3:5] != want[name][3:5]:
            bad.append(f'{name}: the FAULTS differ ({want[name][3]} -> {got[3]})')
    for name in sorted(set(want) - set(scenarios())):
        bad.append(f'{name}: in the baseline, no longer a drive')
    print('\n'.join(bad) if bad else f'{len(want)} drives: the same path and the same faults as the baseline')
    return 1 if bad else 0


if __name__ == '__main__':
    steps = {'capture': capture, 'derive': derive, 'compare': compare}
    if len(sys.argv) != 3 or sys.argv[1] not in steps:
        raise SystemExit(__doc__)
    sys.exit(steps[sys.argv[1]](sys.argv[2]))
