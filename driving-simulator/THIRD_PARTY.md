# Third-party software

Every direct dependency of the Driving Simulator, with its licence. The brief's rule: code that ships in the game
is MIT, BSD, Apache 2.0 or zlib, plus gdext under the Mozilla Public License 2.0, whose files are never modified;
nothing under GPL, LGPL or AGPL.

## Rust crates (direct dependencies)

| Crate | Version | Used by | Licence | Why |
|---|---|---|---|---|
| rapier3d | =0.36.1 | sim-core | Apache-2.0 | rigid bodies, collisions, ray-cast vehicle controller |
| postcard | =1.1.3 | sim-core, sim-protocol, sim-server, road-network | MIT OR Apache-2.0 | snapshot, replay, checkpoint, message and network-pack encoding |
| libm | =0.2.16 | sim-core | MIT | sin and cos with the same results on every platform |
| serde | 1.0.229 | sim-core, sim-protocol, sim-server, road-network, district-gen | MIT OR Apache-2.0 | serialisation framework |
| toml | 1.2.1 | sim-core, sim-server, district-gen | MIT OR Apache-2.0 | vehicle, exercise, rules preset and profile, scenario and district description files |
| godot (gdext) | =0.5.5 | godot-bridge | MPL-2.0 | Rust bindings to Godot |

Slice 2 added no dependency: sim-core's build script (`crates/sim-core/build.rs`, which hashes the sources into
the build id), the slalom recorder (`crates/sim-server/examples/record_slalom.rs`) and the texts loader use the
standard library and the crates above only.

Slice 3 added no third-party dependency either. Its two new crates are this project's own:
- `road-network`: the road network, lane matching, the network pack;
- `district-gen`: the offline district generator, used by `run.sh` and as a test dependency only, never shipped
  in the game.

The district recorder (`crates/sim-server/examples/record_district.rs`) and the game's street drawing
(`game/streets.gd`) use the crates above, Godot's own nodes and the standard library. The district, its signs and
their pictograms are invented and drawn in code; no map data and no sign artwork from elsewhere.

gdext (MPL-2.0): it is compiled unmodified into `godot-bridge`. When the game is distributed, its credits must
name gdext and say where its source is (https://github.com/godot-rust/gdext), and no licence term of the game may
restrict anyone's rights to that source (MPL-2.0 §3.2). Our own files contain no gdext code and stay under our
own terms.

## Runtime

| Software | Version | Licence | Where |
|---|---|---|---|
| Godot Engine | 4.7.2 stable (official build) | MIT | `~/.local/share/driving-simulator/tools/godot`, not in the repository |

## Transitive dependencies

Checked on 2026-11-15, and again on 2026-11-16 after slice 2 with the same counts, with `cargo metadata` over the
whole dependency graph (88 packages: our 4 crates and 84
others, including build-time crates such as gdext's code generator): 53 MIT OR Apache-2.0, 6 MIT, 6 Apache-2.0, 3 Zlib OR Apache-2.0 OR MIT,
3 Apache-2.0 OR MIT, 2 MIT/Apache-2.0, 1 Zlib (foldhash), 1 Unlicense OR MIT (byteorder), 1 (MIT OR
Apache-2.0) AND Unicode-3.0 (unicode-ident, used only at build time by procedural macros), 8 MPL-2.0 (the gdext
crates `godot`, `godot-bindings`, `godot-cell`, `godot-codegen`, `godot-core`, `godot-ffi`, `godot-macros`,
`gdextension-api`), and our own 4 crates. Nothing under GPL, LGPL or AGPL. To repeat the check:

```sh
nix develop .. --command sh -c \
  "cargo metadata --format-version 1 --manifest-path Cargo.toml | jq -r '.packages[] | .license' | sort | uniq -c"
```
