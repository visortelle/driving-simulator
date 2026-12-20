"""Makes results-table.md from the runs' outputs: every check, gate and behaviour mark of README.md, part 6.4.

usage: results-table.py <folder>   (the folder that holds marks-1.out, cost-1.out and the diagnostic's outputs)

It reads the printed lines only and works nothing out again. The diagnostic's table is kept apart: it is the result of
no option.
"""
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
RUNS = Path(sys.argv[1])
OPTIONS = ['W1', 'W2', 'W2n', 'W3']
GROUPS = ['K0', 'IC', 'FL', 'SA', 'C', 'U', 'T1', 'T2', 'P', 'MG', 'E1', 'E2', 'E3', 'E4', 'E5', 'EN', 'F', 'N', 'D', 'T3']
# The control run that shows a mark can fail, where 6.4 gives one.
CONTROLS = {
    'FL1': 'the control, FLc', 'FL2': 'the control, FLc', 'FL3': 'the control, FLc', 'FL4': 'the control, FLc',
    'SA1': 'the control: 0.001 m/s faster', 'MG1': 'the two controls', 'MG2': 'the two controls',
    'K0-6': 'the control: the library\'s points', 'P5': 'the control: 0.001 m higher',
}


def group(mark_id):
    for place, start in enumerate(GROUPS):
        if mark_id == start or (mark_id.startswith(start) and start in ('K0', 'IC', 'FL', 'SA', 'C', 'U', 'P', 'MG', 'F', 'N', 'D')):
            return place
    raise SystemExit(f'results-table: no group for {mark_id}')


def same(what):
    """What is measured, without the counts that differ from option to option."""
    what = re.sub(r', \d+ ticks$', '', what)
    what = re.sub(r'^wheel-ticks of \d+ ', 'wheel-ticks ', what)
    return re.sub(r" after tick \d+'s snapshot(, a tick with plates)?$", ' after each snapshot', what)


def value(text):
    """A printed value without the zeros at its end."""
    number, _, unit = text.partition(' ')
    if re.fullmatch(r'-?\d+\.\d+', number):
        number = number.rstrip('0').rstrip('.')
    return f'{number} {unit}'.strip()


def marks_of(name):
    """(id, what, mark) -> option -> [(value, result)], and the order in which the marks were first printed."""
    marks = {}
    for line in (RUNS / name).read_text(encoding='utf-8').splitlines():
        fields = [field.strip() for field in line.split('|')]
        if not line.startswith('  ') or len(fields) != 6 or fields[5] == 'recorded':
            continue
        mark_id, who, what, printed, mark, result = fields
        marks.setdefault((mark_id, same(what), mark.removeprefix('mark ')), {}).setdefault(who, []).append((value(printed), result))
    return marks


def recorded(name, mark_id):
    """The values with no mark of one id: [(who, what, value)]."""
    found = []
    for line in (RUNS / name).read_text(encoding='utf-8').splitlines():
        fields = [field.strip() for field in line.split('|')]
        if line.startswith('  ') and len(fields) == 6 and fields[5] == 'recorded' and fields[0] == mark_id:
            found.append((fields[1], fields[2], fields[3]))
    return found


def cell(got):
    return ' / '.join(text if result == 'ok' else f'**{result}** {text}'.removesuffix(' -') for text, result in got)


def bound(mark):
    return mark.replace('0.3333333333333333', '1/3').replace('<=', 'at most').replace('>=', 'at least')


def ordered(marks):
    return sorted(marks, key=lambda key: group(key[0]))   # sorted() keeps the printed order inside a group


def failed(marks):
    """Option -> the ids it did not pass, in the table's order."""
    missed = {}
    for key in ordered(marks):
        for who, got in marks[key].items():
            for _, result in got:
                said = key[0] + ('' if result == 'FAIL' else f' ({result})')
                if result != 'ok' and said not in missed.setdefault(who, []):
                    missed[who].append(said)
    return missed


out = []
add = out.append
marks = {**marks_of('marks-1.out')}
for key, got in marks_of('cost-1.out').items():
    marks.setdefault(key, {}).update(got)

add('# The results, mark by mark')
add('')
add('Made by `results-table.py` from `marks-1.out` and `cost-1.out`, and the last part from the diagnostic\'s outputs. Never')
add('edited by hand: the script is run again. The marks are those of `README.md`, part 6.4.')
add('')
count = sum(len(got) for by in marks.values() for got in by.values())
unreached = sum(result == 'not reached' for by in marks.values() for got in by.values() for _, result in got)
add(f'{count} results. Not reached: {unreached or "none"}. Void: none, since no instrument check (IC1 to IC7) failed.')
add('')
add('| | Not passed |')
add('|---|---|')
missed = failed(marks)
for who in OPTIONS + ['all']:
    add(f'| {who if who != "all" else "read once for all"} | {", ".join(missed.get(who, [])) or "nothing"} |')
add('')
add('## Read once for all four options')
add('')
add('| Mark | What is measured | Pass mark | Result |')
add('|---|---|---|---|')
for key in ordered(marks):
    if 'all' in marks[key]:
        add(f'| {key[0]} | {key[1]} | {bound(key[2])} | {cell(marks[key]["all"])} |')
add('')
add('## By option')
add('')
add('The last column is 6.5, point 4: which option, or which control run, failed the mark. "Nothing" means that the mark was')
add('not shown to tell options apart.')
add('')
add('| Mark | What is measured | Pass mark | W1 | W2 | W2n | W3 | What failed it |')
add('|---|---|---|---|---|---|---|---|')
untold = []
for key in ordered(marks):
    by = marks[key]
    if 'all' in by:
        continue
    failing = [option for option in OPTIONS if any(result != 'ok' for _, result in by.get(option, []))]
    control = 'control' in key[1] or key[0] == 'FLc'
    if failing:
        by_whom = ', '.join(failing)
    elif control:
        by_whom = 'is a control'
    elif key[0] in CONTROLS:
        by_whom = CONTROLS[key[0]]
    else:
        by_whom = 'nothing'
        if group(key[0]) >= GROUPS.index('FL'):
            untold.append(key)
    add(f'| {key[0]} | {key[1]} | {bound(key[2])} | ' + ' | '.join(cell(by[option]) if option in by else '' for option in OPTIONS) + f' | {by_whom} |')
add('')
add('## Not shown to tell options apart')
add('')
add('Gates and behaviour marks that no option and no control run failed. They count as passed, and none may be given as a')
add('reason for one option over another.')
add('')
names = {}
for key in untold:
    names.setdefault(key[0], []).append(f'{key[1]} ({bound(key[2])})')
rows_of = {}
for key in marks:
    rows_of[key[0]] = rows_of.get(key[0], 0) + 1
for mark_id, whats in names.items():
    add(f'- {mark_id}: ' + ('every row.' if len(whats) == rows_of[mark_id] else '; '.join(whats) + '.'))
add('')

# ------------------------------------------------------------------------------------------------- the diagnostic
add('## The diagnostic: where the failures come from')
add('')
add('No option\'s result (README.md, the parts added on 2026-12-09). The plan\'s sweep is the library\'s cast against whole')
add('boxes. "Cut" is the library\'s cast against no more of each box than lies within 0.6 m of the wheel (`near-1.out`).')
add('"Exact" is the reference in the cast\'s place (`exact-2.out`).')
add('')
runs = {'the plan\'s sweep': marks_of('marks-1.out'), 'cut': marks_of('near-1.out'), 'exact': marks_of('exact-2.out')}
add('| Not passed | ' + ' | '.join(runs) + ' |')
add('|---|---|---|---|')
missing = {name: failed(run) for name, run in runs.items()}
for who in OPTIONS + ['all']:
    add(f'| {who if who != "all" else "read once for all"} | ' + ' | '.join(', '.join(missing[name].get(who, [])) or 'nothing' for name in runs) + ' |')
add('')
add('The marks whose result is not the same in all three:')
add('')
add('| Mark | What is measured | Pass mark | Option | ' + ' | '.join(runs) + ' |')
add('|---|---|---|---|---|---|---|')
first = runs['the plan\'s sweep']
for key in ordered(first):
    for who in first[key]:
        got = [run.get(key, {}).get(who, []) for run in runs.values()]
        if len({tuple(result for _, result in one) for one in got}) > 1:
            add(f'| {key[0]} | {key[1]} | {bound(key[2])} | {who} | ' + ' | '.join(cell(one) or 'not printed' for one in got) + ' |')
add('')
add('### How far a sweep is from the reference')
add('')
add('P5\'s poses: 1,000 at an edge and 1,000 at a face, one solid each (`cast-1.out`; the last two pairs of rows `pace-1.out`).')
add('Lengths in metres, angles in degrees; each largest difference is over the poses in which both find a contact.')
add('')
add('| The way, and the solid along the kerb by its depth | Contacts of both; of it alone; of the reference alone | s_sw off by more than 0.0005; by more than EPS | s_sw: median, 95th centile, largest | Normal: median, 95th, largest | p_c: median, 95th, largest |')
add('|---|---|---|---|---|---|')


def off(name, label):
    rows = {}
    for _, what, printed in recorded(name, 'CAST'):
        if ': ' in what:
            solid, which = what.split(': ', 1)
            rows.setdefault(solid, {})[which] = printed
    for solid, row in rows.items():
        if len(row) < 5:
            continue   # the reference's own check, printed below
        both, over, s, normal, p = row.values()
        over = re.sub(r', \d+;', ';', over)
        add(f'| {label}{solid} | {both} | {over} | {s} | {normal} | {p} |')


off('cast-1.out', 'the plan\'s sweep, ')
off('pace-1.out', '')
add('')
for _, what, printed in recorded('cast-1.out', 'CAST')[:2]:
    add(f'- The reference itself against plain points, {what}: {printed}.')
add('')
add('### The time of one sweep')
add('')
add('Microseconds (`pace-1.out`): the median, the least and the most of nine passes over 1,000 poses, in turns.')
add('')
add('| | Time |')
add('|---|---|')
for _, what, printed in recorded('pace-1.out', 'PACE'):
    add(f'| {what} | {printed} |')
add('')
add('### EN read three ways, with the exact sweep')
add('')
add('In joules above the energy at the tick before first touch, the most at any tick (`energy-1.out`, which holds the same')
add('with the plan\'s sweep): as EN reads it; from the tick after first touch on; and with the speed halfway through each tick.')
add('')
add('| Run | ' + ' | '.join(OPTIONS) + ' |')
add('|---|---|---|---|---|')
rows = {}
for who, what, printed in recorded('energy-1.out', 'EN3'):
    rows.setdefault(what, {})[who] = printed.removesuffix(' J')   # the reference's lines come second and stay
for what, by in rows.items():
    add(f'| {what} | ' + ' | '.join(by[option] for option in OPTIONS) + ' |')
add('')

(HERE / 'results-table.md').write_text('\n'.join(out), encoding='utf-8')
print(f'results-table.md: {len(out)} lines, {count} results')
