#!/bin/bash
# usage: run.sh copy <copy folder>
#        run.sh hitch|district|both <copy folder> <folder of the recorded drives' output> [threads]
# "copy" copies the game's Rust workspace and data ONCE to <copy folder> (a scratch folder outside the repository) and
# writes what it copied to <copy folder>/IDENTITY: the hash of the files under crates/ and data/ with Cargo.toml and
# Cargo.lock, taken the way the baseline's README takes it (38659b7a06ee2856 over 120 files for the game as it enters
# the repository). The other three put this folder's two programs into the copy and run them there, with a build
# folder of its own; the copy of the game is not refreshed, so a builder editing the game meanwhile changes nothing
# measured. Nothing in the repository is changed or built. Each run's whole output is kept as
# <copy folder>/hitch-<n>.out and <copy folder>/district-<n>.out, with the exit code on its last line.
#   hitch_spike.rs -> crates/sim-core/src/vehicle/hitch_spike.rs, with the line "#[cfg(test)] mod hitch_spike;" added
#                     to the copy's crates/sim-core/src/vehicle/mod.rs (the program uses that module's private parts)
#   hitch_diag.rs  -> crates/sim-core/src/vehicle/hitch_diag.rs: diagnostics without pass marks, added after the first
#                     run; they run after the marks only when HITCH_DIAG is set in the environment
#   swept_path.rs  -> crates/sim-core/tests/swept_path.rs
# Both run as release builds: the cost mark H8 needs one, and the district search is slow without.
set -eu
ROOT="$(cd "$(dirname "$0")/../../../.." && pwd)"   # the repository's root, from this folder's place in it
M="$(cd "$(dirname "$0")" && pwd)"
WHAT="$1"; COPY="$2"
identity() { (cd "$1" && find crates data Cargo.toml Cargo.lock -type f -not -name hitch_spike.rs -not -name hitch_diag.rs -not -name swept_path.rs | LC_ALL=C sort | xargs shasum -a 256 | shasum -a 256 | cut -c1-16); }
if [ "$WHAT" = copy ]; then
  [ -e "$COPY/crates" ] && { echo "run.sh: $COPY holds a copy already: $(cat "$COPY/IDENTITY" 2>/dev/null)"; exit 1; }
  mkdir -p "$COPY"
  for part in crates data Cargo.toml Cargo.lock; do cp -R "$ROOT/driving-simulator/$part" "$COPY/"; done
  cp "$COPY/crates/sim-core/src/vehicle/mod.rs" "$COPY/mod.rs.as-copied"
  echo "$(identity "$COPY") over $(cd "$COPY" && find crates data Cargo.toml Cargo.lock -type f | wc -l | tr -d ' ') files, copied $(date -u +%Y-%m-%dT%H:%MZ)" > "$COPY/IDENTITY"
  cat "$COPY/IDENTITY"; exit 0
fi
RAW="$3"; THREADS="${4:-}"
[ -s "$COPY/IDENTITY" ] || { echo "run.sh: no copy in $COPY (run.sh copy first)"; exit 1; }
cp "$M/hitch_spike.rs" "$COPY/crates/sim-core/src/vehicle/hitch_spike.rs"
cp "$M/hitch_diag.rs" "$COPY/crates/sim-core/src/vehicle/hitch_diag.rs"
{ cat "$COPY/mod.rs.as-copied"; printf '\n#[cfg(test)]\nmod hitch_spike;\n'; } > "$COPY/crates/sim-core/src/vehicle/mod.rs"
cp "$M/swept_path.rs" "$COPY/crates/sim-core/tests/swept_path.rs"
cd "$ROOT"
run() { # <name> <cargo test arguments>...
  local name="$1" n=1; shift
  while [ -e "$COPY/$name-$n.out" ]; do n=$((n+1)); done
  set +e
  SWEPT_THREADS="$THREADS" BASELINE_RAW="$RAW" CARGO_TARGET_DIR="$COPY/target" nix develop --command cargo test --manifest-path "$COPY/Cargo.toml" -p sim-core --release "$@" -- --nocapture > "$COPY/$name-$n.out" 2>&1
  echo "exit=$?" >> "$COPY/$name-$n.out"
  set -e
  echo "$name-$n.out: $(tail -1 "$COPY/$name-$n.out")"
}
case "$WHAT" in hitch|both) run hitch --lib hitch_spike ;; esac
case "$WHAT" in district|both) run district --test swept_path ;; esac
