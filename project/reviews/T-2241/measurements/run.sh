#!/bin/bash
# usage: run.sh check|build|marks|ticks1|ticks2|ticks3|cost|cast|exact|near|pace|energy <copy>
# <copy> is the frozen copy of the game that the measurements of T-2241 run on: a scratch folder outside the
# repository that holds crates/, data/, Cargo.toml, Cargo.lock and IDENTITY. Nothing in the repository is changed or
# built; the copy's own build folder is <copy>/target.
#   check  on the untouched copy, before anything else: its hash, a release build of sim-core, copy-manifest.tsv and
#          copy-source.tar.gz (written into this folder, pack-copy.py), and the untouched vehicle/mod.rs kept as
#          <copy>/mod.rs.as-copied
#   build  puts the program into the copy and compiles its tests; runs none
#   marks  the test kerb_spike::marks: every mark but the cost marks, and what is recorded beside them
#   ticks1, ticks2, ticks3
#          the tests of those names: sixty ticks of two runs each in full, for every option (apart from marks, so that no
#          output grows past the size the folder may hold)
#   cost   the test kerb_spike::cost: the cost marks; to be run when no other build is seen running
#   cast, exact, near, pace, energy
#          the tests of those names: where the failures come from (README.md, the parts added on 2026-12-09); no mark is
#          read from them
# Every mode but check first checks the copy against the manifest. The program goes to
# crates/sim-core/src/vehicle/kerb_spike.rs, with two additions to the copy's vehicle/mod.rs (put_program below).
# Each run's whole output is kept as <copy>/<mode>-<n>.out, with the date, the machine, the toolchain, the load and
# the program's hash at its head, and the load and the exit code at its foot. The machine's name is written nowhere.
# It starts nothing while the file HOLD-RUNS stands beside <copy> (exit code 75), or with under 4 GiB of disk free (76).
set -u -o pipefail
ROOT="$(cd "$(dirname "$0")/../../../.." && pwd)"   # the repository's root, from this folder's place in it
M="$(cd "$(dirname "$0")" && pwd)"
MODE="${1:-}"; COPY="${2:-}"
case "$MODE" in
  check|build|marks|ticks1|ticks2|ticks3|cost|cast|exact|near|pace|energy) ;;
  *) echo "run.sh: usage: run.sh check|build|marks|ticks1|ticks2|ticks3|cost|cast|exact|near|pace|energy <copy>"; exit 2 ;;
esac
[ -s "$COPY/IDENTITY" ] || { echo "run.sh: no copy in the folder given"; exit 2; }
COPY="$(cd "$COPY" && pwd)"; SCRATCH="$(dirname "$COPY")"
WANT=7357ba527f29af4b; FILES=143
MOD="$COPY/crates/sim-core/src/vehicle/mod.rs"; PROGRAM="$COPY/crates/sim-core/src/vehicle/kerb_spike.rs"
OPENING='    pub fn update(&mut self, params: &VehicleParams, physics: &mut PhysicsWorld) {'

held() { [ -e "$SCRATCH/HOLD-RUNS" ] && echo "held: HOLD-RUNS stands"; }
room() { # the disk's free space, at least 4 GiB
  local free; free="$(/bin/df -g / | awk 'NR == 2 { print $4 }')"   # the system's own df: the shell's has no -g
  [ "${free:-0}" -ge 4 ] || { echo "run.sh: ${free:-unknown} GiB of disk free, under 4: nothing is started"; return 1; }
}
line() { # <name> <command>...: what the command prints, on one line, or "unknown"
  local name="$1" said; shift
  said="$("$@" 2>/dev/null | tr '\n' ' ' | sed -e 's/  */ /g' -e 's/^ //' -e 's/ $//')" || said=""
  echo "$name: ${said:-unknown}"
}
sha() { shasum -a 256 "$1" | cut -d ' ' -f 1; }
builds() { echo "cargo $(pgrep -x cargo | wc -l | tr -d ' '), rustc $(pgrep -x rustc | wc -l | tr -d ' ')"; }
head_lines() { # <what the program's line says> <what mod.rs's line says>
  echo "mode: $MODE"
  line "date" date -u +%Y-%m-%dT%H:%M:%SZ
  line "system" uname -srm
  line "system version" sw_vers -productVersion
  line "processor and how many" sysctl -n machdep.cpu.brand_string hw.ncpu
  (cd "$ROOT" && line "rustc -Vv" nix develop --command rustc -Vv && line "cargo -V" nix develop --command cargo -V)
  line "the copy" cat "$COPY/IDENTITY"
  echo "program, sha256: $1"
  echo "vehicle/mod.rs, sha256: $2"
  line "load" /usr/bin/uptime
  echo "builds running: $(builds)"
  echo "----"
}
foot_lines() { echo "----"; echo "builds running: $(builds)"; line "load" /usr/bin/uptime; echo "exit=$1"; }
cargo_run() { (cd "$ROOT" && CARGO_TARGET_DIR="$COPY/target" nix develop --command cargo "$@"); }

check_steps() {
  local id n
  id="$(cd "$COPY" && find crates data Cargo.toml Cargo.lock -type f | LC_ALL=C sort | xargs shasum -a 256 | shasum -a 256 | cut -c1-16)"
  n="$(cd "$COPY" && find crates data Cargo.toml Cargo.lock -type f | wc -l | tr -d ' ')"
  echo "1. the copy hashes to $id over $n files"
  if [ "$id" != "$WANT" ] || [ "$n" != "$FILES" ]; then echo "   it should be $WANT over $FILES files"; return 1; fi
  echo "2. a release build of sim-core"
  held && return 75
  cargo_run build --manifest-path "$COPY/Cargo.toml" -p sim-core --release || { echo "   the build failed"; return 1; }
  echo "3. the manifest"
  python3 "$M/pack-copy.py" manifest "$COPY" "$ROOT/driving-simulator" "$M/copy-manifest.tsv" || return 1
  echo "4. the archive"
  python3 "$M/pack-copy.py" pack "$COPY" "$M/copy-manifest.tsv" "$M/copy-source.tar.gz" "$SCRATCH/unpacked-$N" || return 1
  echo "5. the untouched vehicle/mod.rs"
  cp "$MOD" "$COPY/mod.rs.as-copied" || return 1
  echo "   kept, sha256 $(sha "$COPY/mod.rs.as-copied")"
}

put() { cmp -s "$1" "$2" || cp "$1" "$2"; }   # only when it differs, so that nothing is compiled twice
put_program() {
  local found written="$SCRATCH/mod.rs.written"
  found="$(grep -cxF "$OPENING" "$COPY/mod.rs.as-copied")"
  [ "$found" = 1 ] || { echo "run.sh: the line that opens update is in mod.rs $found times"; return 1; }
  OPENING="$OPENING" awk '
    { print }
    $0 == ENVIRON["OPENING"] {
      print "        #[cfg(test)]"
      print "        let handled = kerb_spike::update(self, params, physics);"
      print "        #[cfg(not(test))]"
      print "        let handled = false;"
      print "        if handled { return; }"
    }' "$COPY/mod.rs.as-copied" > "$written" || return 1
  printf '\n#[cfg(test)]\nmod kerb_spike;\n' >> "$written"
  put "$written" "$MOD" && put "$M/kerb_spike.rs" "$PROGRAM"
}

held && exit 75
room || exit 76
N=1; while [ -e "$COPY/$MODE-$N.out" ]; do N=$((N+1)); done
OUT="$COPY/$MODE-$N.out"
if [ "$MODE" = check ]; then
  head_lines "none: the copy as it was made" "$(sha "$MOD")" > "$OUT"
  check_steps >> "$OUT" 2>&1; CODE=$?
else
  python3 "$M/pack-copy.py" verify "$COPY" "$M/copy-manifest.tsv" || exit 1
  put_program || exit 1
  head_lines "$(sha "$PROGRAM")" "$(sha "$MOD")" > "$OUT"
  held && { rm "$OUT"; exit 75; }
  case "$MODE" in
    build) cargo_run test --manifest-path "$COPY/Cargo.toml" -p sim-core --release --lib --no-run >> "$OUT" 2>&1; CODE=$? ;;
    *)     cargo_run test --manifest-path "$COPY/Cargo.toml" -p sim-core --release --lib "kerb_spike::$MODE" -- --nocapture >> "$OUT" 2>&1; CODE=$? ;;
  esac
fi
foot_lines "$CODE" >> "$OUT"
echo "$MODE-$N.out: exit=$CODE"
exit "$CODE"
