#!/usr/bin/env python3
"""Copies the runs' outputs from <copy> into this folder and prints the table of ABOUT-THIS-COPY.md.

usage: python3 copy-outputs.py <copy>

In the copied files <copy>, <repository> and <home> stand for the copy's folder, this repository's root and the home
folder; nothing else differs. It copies nothing if a file would hold this machine's name, if the folder would pass
3 MB, or if one file other than the archive would pass 500 kB.
"""

import hashlib
import pathlib
import socket
import sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[3]
WHOLE, ONE = 3_000_000, 500_000
NAMES = """check-1 build-1 build-2 build-3 build-4 build-5 marks-1 ticks1-1 ticks2-1 ticks3-1 cost-1
    cast-1 near-1 exact-2 pace-1 energy-1""".split()
# Not copied, so that the folder stays under its size: every result line of theirs stands in marks-1 and in exact-2.
LEFT = ["marks-2", "exact-1"]


def stop(why: str) -> None:
    sys.exit(f"copy-outputs.py: {why}; nothing was copied")


def row(name: str, text: bytes) -> str:
    return f"| `{name}.out` | {len(text):,} | `{hashlib.sha256(text).hexdigest()[:16]}` |"


def main() -> None:
    copy = pathlib.Path(sys.argv[1]).resolve()
    places = [(str(copy), "<copy>"), (str(ROOT), "<repository>"), (str(pathlib.Path.home()), "<home>")]
    host = socket.gethostname().split(".")[0].lower()
    made: dict[str, bytes] = {}
    rows = []
    for name in NAMES:
        as_run = (copy / f"{name}.out").read_bytes()
        text = as_run.decode()
        for place, stands_for in places:
            text = text.replace(place, stands_for)
        if host and host in text.lower():
            stop(f"{name}.out holds this machine's name")
        changed = sum(one != two for one, two in zip(as_run.decode().splitlines(), text.splitlines()))
        made[f"{name}.out"] = text.encode()
        rows.append(f"{row(name, as_run)} {changed} |")

    sizes = {path.name: path.stat().st_size for path in HERE.iterdir() if path.is_file()}
    sizes.update({name: len(text) for name, text in made.items()})
    for name, size in sizes.items():
        if size > ONE and not name.endswith(".tar.gz"):
            stop(f"{name} would be {size:,} bytes")
    if sum(sizes.values()) > WHOLE:
        stop(f"the folder would be {sum(sizes.values()):,} bytes")

    for name, text in made.items():
        (HERE / name).write_bytes(text)
    print("| File | Bytes as run | sha256 as run (first 16) | Lines changed |\n|---|---|---|---|")
    print("\n".join(rows))
    print("\nNot copied:\n")
    print("\n".join(row(name, (copy / f"{name}.out").read_bytes()) for name in LEFT))
    print(f"\nthe folder: {sum(sizes.values()):,} bytes in {len(sizes)} files")


main()
