#!/bin/sh
# Builds the Rust library the game loads (godot-bridge) and opens the Driving Simulator on macOS.
# Extra arguments go to Godot, for example: ./run.sh -- --screenshots="$PWD/local/screenshots"
# (drives a little, saves a picture per view, quits), or a test scene: ./run.sh --headless res://tests/smoke.tscn
# GODOT overrides the path of the Godot 4.7 binary.
set -eu

here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/.." && pwd)"
godot="${GODOT:-$HOME/.local/share/driving-simulator/tools/godot}"
# Godot builds its folders (its settings, caches, and the game's data: replays, logs) from HOME. A home inside
# local/ (git-ignored) keeps every file it writes in this folder; game/tests/paths.tscn checks that it does.
godot_home="$here/local/godot-home"

if [ ! -x "$godot" ]; then
    echo "Godot 4.7 not found at $godot (set GODOT to its path)." >&2
    exit 1
fi

# Only the route check asks for test-support. Each build replaces the same library,
# so run the check on its own and leave the feature off for the game.
if [ -n "${BRIDGE_FEATURES:-}" ]; then
    nix develop "$repo" --command cargo build --manifest-path "$here/Cargo.toml" -p godot-bridge --features "$BRIDGE_FEATURES"
else
    nix develop "$repo" --command cargo build --manifest-path "$here/Cargo.toml" -p godot-bridge
fi
# The district's road network, written by the generator from its description (a build product, kept in local/).
nix develop "$repo" --command cargo run --manifest-path "$here/Cargo.toml" -q -p district-gen -- \
    "$here/data/worlds/district.toml" "$here/local/worlds/district.network"

mkdir -p "$godot_home"
# Godot learns about the extension and the scripts' class names when it imports the project; import again
# whenever a script is newer than the last import.
cache="$here/game/.godot/global_script_class_cache.cfg"
if [ ! -f "$cache" ] || [ -n "$(find "$here/game" -name '*.gd' -newer "$cache" -print -quit)" ]; then
    HOME="$godot_home" "$godot" --headless --path "$here/game" --import
fi

# Godot can exit 0 at --quit-after, on a closed window, or after running a different scene. Only a picture
# command needs this guard. Check this process's output so an old log or an old picture cannot satisfy it.
pictures=
for arg do
    case "$arg" in
        --screenshots=*) pictures=SCREENSHOTS ;;
        res://tests/picture_output.tscn) pictures="PICTURE OUTPUT" ;;
        --case=files) if [ "$pictures" = "PICTURE OUTPUT" ]; then pictures="PICTURE FILES"; fi ;;
    esac
done
if [ -z "$pictures" ]; then
    HOME="$godot_home" exec "$godot" --path "$here/game" "$@"
fi

result=0
output=$(HOME="$godot_home" "$godot" --path "$here/game" "$@") || result=$?
printf '%s\n' "$output"
if [ "$result" -ne 0 ]; then
    case "$output" in
        *"$pictures FAIL "*) ;;
        *) echo "$pictures FAIL Godot exited with $result before the scene completed" >&2 ;;
    esac
    exit "$result"
fi
if ! printf '%s\n' "$output" | grep -Eq "^$pictures OK [1-9][0-9]* verified pictures$"; then
    case "$output" in
        *"verified "*) reason="ended before verifying all pictures" ;;
        *"SCREENSHOTS START"*) reason="ended before the first picture" ;;
        *) reason="expected scene did not start or ended before the first picture" ;;
    esac
    echo "$pictures FAIL $reason" >&2
    exit 1
fi
