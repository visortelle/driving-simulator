#!/usr/bin/env python3
"""The copy the measurements run on: its manifest, its archive, and the check that it is still itself.

usage: pack-copy.py manifest <copy> <the working tree's driving-simulator/> <manifest>
       pack-copy.py pack     <copy> <manifest> <archive> <a new folder to unpack into>
       pack-copy.py verify   <copy> <manifest>

"manifest" writes one line for each file of the copy's crates/, data/, Cargo.toml and Cargo.lock: its path, its bytes,
its sha256, and whether the working tree's file of that path has the same bytes at that moment (same, differs, absent).
"pack" writes those files and IDENTITY into a compressed tar archive whose entries carry owner 0, no owner's name and
the time the copy was made; lists it; stops if an entry carries this machine's name or the account's, or if the bytes
of a file hold the home folder's name; and unpacks it into the new folder, where every file must have the bytes and
the sha256 of its manifest line. "verify" checks every file of the manifest but vehicle/mod.rs, which the runner
writes, against its line, and the copy's untouched mod.rs.as-copied against mod.rs's line.
"""
import gzip
import hashlib
import io
import os
import re
import subprocess
import sys
import tarfile
from datetime import datetime, timezone

PARTS = ["crates", "data", "Cargo.toml", "Cargo.lock"]
MOD = "crates/sim-core/src/vehicle/mod.rs"
PROGRAM = "crates/sim-core/src/vehicle/kerb_spike.rs"


def stop(message):
    print("pack-copy.py: " + message)
    sys.exit(1)


def read(path):
    with open(path, "rb") as file:
        return file.read()


def sha(data):
    return hashlib.sha256(data).hexdigest()


def files_of(copy):
    """The copy's files, in the order LC_ALL=C sort gives them."""
    found = []
    for part in PARTS:
        top = os.path.join(copy, part)
        if os.path.isfile(top):
            found.append(part)
        for folder, _, names in os.walk(top):
            for name in names:
                found.append(os.path.relpath(os.path.join(folder, name), copy))
    return sorted(found, key=lambda path: path.encode())


def lines_of(manifest):
    """The manifest as a list of (path, bytes, sha256)."""
    rows = read(manifest).decode().splitlines()[1:]
    return [(row.split("\t")[0], int(row.split("\t")[1]), row.split("\t")[2]) for row in rows]


def copy_time(copy):
    """The time IDENTITY gives for the copy, in seconds since 1970."""
    found = re.search(r"copied (\d{4}-\d\d-\d\dT\d\d:\d\dZ)", read(os.path.join(copy, "IDENTITY")).decode())
    if not found:
        stop("IDENTITY names no time")
    made = datetime.strptime(found.group(1), "%Y-%m-%dT%H:%MZ").replace(tzinfo=timezone.utc)
    return int(made.timestamp())


def manifest(copy, tree, out):
    rows = ["path\tbytes\tsha256\tthe working tree's file"]
    counts = {"same": 0, "differs": 0, "absent": 0}
    for path in files_of(copy):
        data = read(os.path.join(copy, path))
        other = os.path.join(tree, path)
        if not os.path.isfile(other):
            state = "absent"
        else:
            state = "same" if read(other) == data else "differs"
        counts[state] += 1
        rows.append(f"{path}\t{len(data)}\t{sha(data)}\t{state}")
    with open(out, "w") as file:
        file.write("\n".join(rows) + "\n")
    print(f"   {len(rows) - 1} files; against the working tree: " + ", ".join(f"{n} {what}" for what, n in counts.items()))


def names_of_this_machine():
    """What no entry may carry: the machine's short name and the account's. Never printed."""
    host = subprocess.run(["hostname", "-s"], capture_output=True, text=True).stdout.strip()
    return [name for name in (host, os.path.basename(os.path.expanduser("~"))) if name]


def pack(copy, manifest_file, archive, unpacked):
    rows = lines_of(manifest_file)
    when = copy_time(copy)
    if os.path.exists(unpacked):
        stop("the folder to unpack into is there already")
    with open(archive, "wb") as file:
        with gzip.GzipFile(filename="", mode="wb", fileobj=file, mtime=when, compresslevel=9) as zipped:
            with tarfile.open(fileobj=zipped, mode="w", format=tarfile.USTAR_FORMAT) as tar:
                for path in [row[0] for row in rows] + ["IDENTITY"]:
                    data = read(os.path.join(copy, path))
                    entry = tarfile.TarInfo(path)
                    entry.size, entry.mtime, entry.mode = len(data), when, 0o644
                    entry.uid = entry.gid = 0
                    entry.uname = entry.gname = ""
                    tar.addfile(entry, io.BytesIO(data))

    ours = names_of_this_machine()
    home = os.path.expanduser("~")
    held = {}
    with tarfile.open(archive, "r:gz") as tar:
        for entry in tar.getmembers():
            if not entry.isfile() or entry.name.startswith("/") or ".." in entry.name.split("/"):
                stop(f"an entry that is no plain file inside the folder: {entry.name}")
            if (entry.uid, entry.gid, entry.uname, entry.gname) != (0, 0, "", "") or entry.mtime != when:
                stop(f"{entry.name}: an owner or another time")
            if any(name.lower() in entry.name.lower() for name in ours):
                stop("an entry's path carries a name of this machine or of the account")
            data = tar.extractfile(entry).read()
            if home.encode() in data or os.path.basename(home).encode() in data:
                stop(f"{entry.name} holds the home folder's name")
            held[entry.name] = data
    print(f"   the archive: {len(held)} entries, owner 0, no names, {os.path.getsize(archive)} bytes, sha256 {sha(read(archive))}")

    os.makedirs(unpacked)
    for path, data in held.items():
        target = os.path.join(unpacked, path)
        os.makedirs(os.path.dirname(target), exist_ok=True)
        with open(target, "wb") as file:
            file.write(data)
    expected = {path: (size, digest) for path, size, digest in rows}
    if set(held) != set(expected) | {"IDENTITY"}:
        stop("the archive holds other files than the manifest names")
    for path, (size, digest) in expected.items():
        data = read(os.path.join(unpacked, path))
        if (len(data), sha(data)) != (size, digest):
            stop(f"{path}: unpacked, it is not the file of its manifest line")
    if read(os.path.join(unpacked, "IDENTITY")) != read(os.path.join(copy, "IDENTITY")):
        stop("IDENTITY: unpacked, it is not the copy's")
    print(f"   unpacked into a new folder: {len(expected)} files and IDENTITY, every one with the bytes and the sha256 of its line")


def verify(copy, manifest_file):
    rows = lines_of(manifest_file)
    for path, size, digest in rows:
        data = read(os.path.join(copy, "mod.rs.as-copied" if path == MOD else path))
        if (len(data), sha(data)) != (size, digest):
            stop(f"{path}: not the file of its manifest line")
    extra = set(files_of(copy)) - {row[0] for row in rows} - {PROGRAM}
    if extra:
        stop("files the manifest does not name: " + ", ".join(sorted(extra)))
    print(f"the copy: {len(rows)} files as the manifest names them (vehicle/mod.rs by mod.rs.as-copied)")


if __name__ == "__main__":
    modes = {"manifest": (manifest, 3), "pack": (pack, 4), "verify": (verify, 2)}
    if len(sys.argv) < 2 or sys.argv[1] not in modes or len(sys.argv) - 2 != modes[sys.argv[1]][1]:
        stop(__doc__)
    modes[sys.argv[1]][0](*sys.argv[2:])
