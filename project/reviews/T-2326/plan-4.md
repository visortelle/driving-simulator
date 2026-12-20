# T-2326 plan 4

## 1. Still needed

[T-2326](http://127.0.0.1:4400/t/T-2326) is **still needed**. All three acceptance items are open. The task is in progress, size `m`, with technical documentation pending and no linked spec or design requirement (`project/tasks/T-2326.md:6-35,55-67`). The work log records three `revise` verdicts and no completed installation (`project/work/T-2326.md:5-12`).

[D-0166](http://127.0.0.1:4400/decisions#D-0166), `project/decisions/D-0166.md:15,28-40,107-108`, settles the timing and permits the chosen emulator. [D-0162](http://127.0.0.1:4400/decisions#D-0162), `project/decisions/D-0162.md:15,28-36`, settles the Godot client and Rust server.

The extension currently names only macOS libraries (`driving-simulator/game/driving_simulator.gdextension:4-13`). There is no `export_presets.cfg` and no platforms page. The game expects files beside its project that an Android export would lack.

**Read-only evidence from this planning run.** The existing Mac `target/debug/sim-headless`, build `sim-core/0.1.0+a544091b4a9043e5`, passed all 38 original drives with and without `--check`. Each pass produced 86,725 sequential rows and 33 faults. The two outputs agreed for every drive. `--fingerprints` returned 2, unknown option. This executable is evidence for the design only. Rebuild before taking the baseline.

No file was changed, no build or installation was run, and no network or window was used.

### Changes since round 3

This plan replaces the previous three. I read all three plans and answers, including `project/reviews/T-2326/plan-3.answer.json:1`, whose seven disagreements are addressed as follows.

| Finding | Plan 4 |
|---|---|
| Commit-based baseline and unrelated untracked additions | A tree object made with a disposable index, reloaded for every review invocation. Inspect the complete scoped diff. |
| Process ownership | Exclusive run, one foreground supervisor, live ownership checks, no historical PID adoption, no TCP fallback. |
| Read-only directories in the archive | Explicit writable private directory modes in the transfer archive. Verify extraction and contents through `run-as`. |
| False first-difference bounds | Obtain every tick's hash in one drive. Compare from tick one. Report output differences independently. |
| Fingerprints depend on the bridge | Two headless builds and common device staging suffice. Check the bridge separately. |
| Unsatisfied prerequisites | Reserve evidence first, distinguish before and after Mac expectations, build before real-output tests, set Java's `PATH`. |
| Runnable presets | Check Godot 4.7.2's current selection as well as legacy fields. Compare settings by value. |

The principal change from plan 3 is **one optional flag in the existing headless client**. Round 2 explicitly identified this possibility (`plan-2.answer.json:235`). It removes the shortened-drive generator, projections, cut manifests, supplemental search budget and their failure modes. It changes no simulation or protocol code.

Real devices, purchases, accounts, publishing, release signing and other platforms remain outside scope. The wider measurement stage is [T-2113](http://127.0.0.1:4400/t/T-2113), `project/tasks/T-2113.md:61-65`. The standalone Mac export is [T-2294](http://127.0.0.1:4400/t/T-2294), `project/tasks/T-2294.md:56-67`.

## 2. Boundaries, performance and security

The binding references are the [system model](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/system-model.md), lines 80–183 and 273–278, the [module contracts](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/modules.md), lines 44–46 and 182–230, and [D-0098](http://127.0.0.1:4400/decisions#D-0098), `project/decisions/D-0098.md:26,30-37`.

### Boundaries

| Owns or changes | Consumes | Replacement must provide |
|---|---|---|
| Game-side `DataFolder`, export configuration and check guards | Godot `OS`, `ProjectSettings`, `FileAccess`, `DirAccess`, the existing file layout | Real readable filesystem paths for the same project files, preserving relative dependencies and desktop fixtures |
| `sim-headless` diagnostic output | `Scenario`, `Connection`, `Welcome`, `StateUpdate`, `Control::Snapshot`, `ServerMessage::Snapshot` | Ordered whole-state fingerprints for the same consumed inputs, with unchanged ordinary output |
| Experiment tools under `project/reviews/T-2326/android/` | The two CLIs, Android tools, Godot exports, hashes and logs | Reproducible inputs, ownership checks and independently verifiable evidence |
| Platforms documentation | Measured results, commands, limitations and the above contracts | Enough information to repeat and interpret the experiment |

`godot-bridge` remains the only crate that knows Godot. Its `SimBridge` API and its route, timeline, file-reading and message responsibilities stay unchanged. `crates/godot-bridge/Cargo.toml:10-20` builds a `cdylib`. The server and simulation retain their existing dependency direction.

No changes to simulation rules, seeds, clock, traffic, physics, replay compatibility, road generation, protocol, dependencies, Cargo manifests or lock, flake, launcher or shipped data. No migration. Existing player settings and replays remain where they are. An existing smoke-test replay is left alone after the change.

The blast radius is the five game file readers, the check guard, three check scripts, Android export configuration, the headless CLI and their documentation. The runner's diagnostic flag is the only production Rust change.

### Performance

- File resolution costs a few string operations per file opened. No new work in a frame or simulation step.
- Ordinary headless runs make the existing final snapshot request. Diagnostic runs make one additional synchronous request per consumed input. The server already serializes a checkpoint and computes a whole-state hash for that request.
- Cost is proportional to the sum of the serialized state sizes over the drive. The client discards each checkpoint immediately. The output grows linearly with ticks. There is no repeated replay of prefixes.
- A full diagnostic pass is 86,725 steps per target. Measure its actual time, including the two traffic drives. Do not extrapolate their cost from a quiet drive.
- Run one emulator with four virtual cores and 4 GiB RAM. Measure drawing on an otherwise idle, powered Mac. Stop the emulator before the final Mac regressions.

### Security and privacy

One private local experiment, synthetic inputs, no accounts or player data. Use `umask 077`, private keys and tool homes, a fresh virtual device per attempt and a loopback-only adb server. Never use `adb root`, shared storage, another person's emulator or a shared adb server.

No signing credentials, keys, private machine paths or raw environment dumps in tracked files, work-log entries or messages. No verbose signing output. Keep APKs, device logs and screenshots private. Scan candidate source files and APK contents with matches withheld.

Keep gdext unmodified and the existing dependency pins. No redistribution claim. `driving-simulator/THIRD_PARTY.md:31-34,42-50` describes the existing notice and audit obligations. The experiment adds no shipped dependency.

## 3. Sequence and review baseline

The steps below are **future execution instructions**. Codex implements the code and tests after the plan verdict. The Claude session owns installations, host access, windows, the emulator, device operations, inspection of evidence and subsequent review.

| Step | Owner | Prerequisite and result |
|---|---|---|
| S0 | Claude | Separate plan review gives `build`. Log it, reserve the run, coordinate exclusive access, take the baseline. |
| C0 | Codex | Write the Mac regression driver and the environment, ownership and preset checks it needs. Test them. Freeze the Mac driver before the first baseline run. |
| S1 | Claude | Run preflight, rebuild R0 and run Mac-before. Install and verify the external tools. Record disk usage. |
| C1 | Codex | Red tests, implementation, experiment tools and their tests. Run workspace gates. Build the three independent rustup artifacts once the toolchain is available. |
| S2 | Claude | Run the real-output test after the Mac rustup build. Export and inspect available APKs. Run the emulator experiment. Stop it and run Mac-after. |
| C2 | Codex | Write the pages and evidence-based handoff draft. Resolve implementation defects and repeat affected checks. |
| S3 | Claude | Inspect the result, refresh the review diff, run the recorded review and follow-up checks, then hand off if acceptance is satisfied. |

Claude runs any build or test command the Codex builder's sandbox cannot execute. Record who ran it and its actual result.

### S0 — before any implementation edit

Run the independent plan review with the model and effort requested by the owner.

```sh
EXTERNAL_REVIEW_MODEL=gpt-6.3-astra EXTERNAL_REVIEW_EFFORT=max \
  project-tracker/bin/plan-review T-2326 --plan "$plan"
```

`$plan` is a private file outside the review directory. The script allocates and archives the round (`project-tracker/bin/plan-review:15-18,47-66,90-124`). On `revise`, resolve the findings before building. On `build`, record `project-tracker/track log T-2326 "plan 4 reviewed: build"`.

The existing claim belongs to Claude. Keep it. Agree an exclusive window over the simulator sources, game, data, relevant build configuration and documentation through the final review. Preserve all existing uncommitted work.

From the repository root:

```sh
umask 077
REPO=$PWD
SIM=$REPO/driving-simulator
A=$REPO/project/reviews/T-2326/android
EVID=$HOME/.local/state/awsmdb-sim-extra/codex/T-2326
mkdir -p "$EVID"
RUN=$(mktemp -d "$EVID/run.XXXXXXXX")
mkdir "$RUN/s0"
export REPO SIM A RUN
```

Prepare a NUL-delimited list `$RUN/s0/files` of existing regular source files in the window. Enumerate tracked and nonignored untracked paths, filter to existing files, check the list before use, and record expected absent paths separately. Include the documentation, shared build inputs, launcher, game sources and UID files, Rust sources, data, and any existing Android experiment tools. Exclude generated caches, ignored outputs, credentials and `local/`. Record SHA-256 per file.

Take a tree-only baseline:

```sh
(
  set -eu
  export GIT_INDEX_FILE="$RUN/s0/index"
  git read-tree --empty
  git --literal-pathspecs add \
    --pathspec-from-file="$RUN/s0/files" --pathspec-file-nul
  git write-tree > "$RUN/s0/tree"
)
```

Require a nonempty inspected list, a new index path and a successful tree readback. The real index remains untouched. **No commit of any kind**, no worktree, stash, ref update or baseline helper from plan 3.

The protected manifest covers `crates/` except the two Rust files in §4.1, all `data/`, `Cargo.toml`, `Cargo.lock`, `run.sh`, and the repository's `flake.nix`, `flake.lock`, `.cargo/config.toml`. Record the rest of the window separately. Re-enumerate to catch additions and deletions. Compare protected content around builds and after review fixes. Inspect every changed hunk in permitted files, including changes inside files already dirty at S0. Stop and reconcile overlapping work with the coordinator without undoing it.

Set `links.code` and `links.tests` to the precise changed and new source, test and experiment files, including C0, the UID, ignore file, simulator README and architecture index. Add the technical pages through `docs touch`. Record new files as absent at S0 so they appear as additions.

## 4. Code design

Paths in this section are relative to `driving-simulator/`.

### 4.1 Whole-drive fingerprints

Change only `crates/sim-server/src/bin/sim-headless.rs` and `crates/sim-server/tests/headless.rs`.

The binary already drives the server in lockstep (`sim-headless.rs:64-87,109-153`), requests a snapshot for the final hash (`:172-185`) and checks the expected outcome after the drive (`:87-104`).

Add `--fingerprints` to the usage and parser at `:1-13,25-55`, pass it through both transports, and implement this output contract:

```text
# build_id=sim-core/0.1.0+<16 lowercase hex>
tick,x_m,y_m,z_m,heading_deg,speed_kmh,selector,state_hash
1,...,<16 lowercase hex>
...
# fault ...
# finished_at=... stop_signal_at=...
# final_tick=N state_hash=<16 lowercase hex>
```

- Take the ID from the actual `Welcome`. Keep the existing CSV fields and their formatting.
- Immediately after each successful `Input` response, synchronously request `Control::Snapshot` through the existing `request` function. Require `Snapshot.tick == state.tick` and `Snapshot.epoch == state.epoch`. Append its `state_hash`, then discard the bytes.
- A reset acknowledgement produces no additional row. Row `t` represents the state after consuming input `t-1`.
- Retain the independent final snapshot and all existing fault, finish, stop-signal and `--check` behavior. Reject inconsistent responses. Without the flag the existing successful output remains byte-identical.

The existing types supply everything needed (`crates/sim-protocol/src/lib.rs:123-126,171-181,211-218,232-248,368-396`). The host answers snapshots without advancing the simulation (`crates/sim-server/src/host.rs:126-150,182-200`).

`Sim::state_hash()` is FNV-1a 64 over the complete simulation snapshot (`crates/sim-core/src/lib.rs:525-533,581-584`). The snapshot contains its header, build, rules, world fingerprint and serialized state (`crates/sim-core/src/snapshot.rs:21-30,81-93`). Additional server checkpoint bookkeeping is outside that hash. Report fingerprint equality with that meaning.

### 4.2 Game files

**New `game/data_folder.gd`**, `RefCounted`, with static `path(p: String) -> String`. Keep its Godot-generated UID sibling.

On desktop use today's `ProjectSettings.globalize_path(p)`, including absolute fixture file and directory arguments (`game/tests/menu.gd:510-524`, `tests/settings.gd:949-954`, `tests/practice_profile_text.gd:43-54`). Preserve non-project paths. On Android map trusted project `res://` file arguments to the real equivalent of:

```text
user://project/game/<path after res://>
```

Globalize the private root, join `game` and the relative argument, simplify, and require containment under the root with a directory boundary. The intended `../data/` and `../local/worlds/` references remain within that root. Reject escape. Do not redirect player settings or replay paths.

Explicitly preload the helper in **each** of `main.gd`, `modes.gd`, `texts.gd`, `settings.gd`, `controls.gd` and in `local_home.gd`:

```gdscript
const DataFolder := preload("res://data_folder.gd")
```

Replace exactly fourteen project-file globalizations.

| File | Calls |
|---|---|
| `game/main.gd` | 82, 84, 234 twice, 238, 880, 918, 1019 |
| `game/modes.gd` | 13, 15 |
| `game/texts.gd` | 25, 27 |
| `game/settings.gd` | 159 |
| `game/controls.gd` | 279 |

Keep `main.gd:480,485,1185` and `settings.gd:53` unchanged.

The bridge uses real `std::fs` paths (`crates/godot-bridge/src/lib.rs:212-239,1005-1036,1240-1285`). In particular, it resolves traffic relative to the exercise file. Preserve that relationship (`data/exercises/district.toml:15-16`). The district check's quiet exercise remains at `game/tests/district_route_quiet.toml:6-12`.

### 4.3 Checks

- **`game/local_home.gd:9-22`** — keep the entire desktop rule. For an Android debug export require exactly one recognized check feature, all four Godot folders inside the expected app's private storage, and the staged modes file. Accept the equivalent `/data/data/<package>` and `/data/user/0/<package>` roots after canonical validation. Reject mixed packages, malformed paths, traversal, shared storage, absent staging and ambiguous features. Keep `android_refusal(features, dirs, staged)` pure. Obtain OS facts and format platform-dependent diagnostics outside it. The ordinary game never uses this guard.
- **`game/tests/paths.gd:10-16`** — exercise that rule with accepted roots, mixed applications, an ordinary desktop home, shared storage, one folder under `/data/local/tmp`, no staging, missing and conflicting features, boundary-prefix tricks and traversal. Require the real check and the cases to pass before printing `PATHS OK`.
- **`game/tests/smoke.gd:12-13,22-87`** — retain a member `DirAccess` from `DirAccess.create_temp("smoke-check")`, fail on null and use the same private replay path for save and playback. Follow `tests/instruments.gd:67-72`. Keep the directory alive through take-over. Preserve every motion, switch, replay and take-over assertion. Print the actual bridge build ID separately using `sim.build_id()` (`crates/godot-bridge/src/lib.rs:995-1003`).
- **`game/tests/drawing.gd:22-38,53-74`** — add effective `Engine.max_fps`, vsync mode, screen refresh, and `seconds * 1000.0 / MEASURED_FRAMES` to the existing detail. Retain the warm-up of `max(30, cap)`, the 90 measured frames and the existing movement and lag thresholds. Use the measured elapsed time directly.

`game/tests/district.gd:27-30,47-86,167-184` already covers traffic flags, nearby drivers, the quiet fixture and replay. Run it unchanged.

### 4.4 Export configuration

- `game/project.godot:6-11,22-25` — keep the ordinary main scene. Add the four `run/main_scene.android_<scene>` feature overrides for paths, smoke, district and drawing. Enable `textures/vram_compression/import_etc2_astc=true`.
- `game/driving_simulator.gdextension:6,10-13` — add:

```ini
android.debug.arm64 = "res://../target/rustup/aarch64-linux-android/debug/libgodot_bridge.so"
```

- New `game/export_presets.cfg` — six named debug exports:

| Name | Custom feature | Extra arguments |
|---|---|---|
| `Android` | none | none |
| `Android paths` | `android_paths` | none |
| `Android smoke` | `android_smoke` | none |
| `Android district` | `android_district` | none |
| `Android drawing` | `android_drawing` | none |
| `Android drawing 120` | `android_drawing` | `-- --fps=120` |

All six use Android, `all_resources`, arm64-v8a only, non-Gradle, signed debug packages, `com.example.drivingsimulator`, no configured export destination and no credentials. No runnable Android selection.

- `.gitignore:6-14,29-32` — add `*.apk`, `*.aab`, `*.keystore`, `*.jks`.

Check the configuration structurally before and after every import and export. Require the six names and their intended settings. Reject Android selection in `[runnable_presets]`, any legacy `runnable=true`, duplicate or ambiguous settings and signing overrides. Accept absent legacy false booleans. Review any Godot rewrite and repeat the credential scan.

## 5. Tools and setup

Keep the experiment machinery small. Under `project/reviews/T-2326/android/` use a portable `mac.sh`, Python standard-library checks for configuration, capture and comparison, one `device.py` foreground supervisor and their tests. Use subprocess argument arrays and explicit working directories. No persistent PID registry, shell command strings expanded as executables, background device daemon of our own or generated scenario variants.

The run directory holds separate `before`, `after`, `build`, `export`, `inputs`, `attempts`, `drives`, `disk` and `scan` records. Create output directories exclusively. Every retry gets a new directory and attempt ID.

### 5.1 Claude's installation and preflight

The following are **pins to verify**, taken from `project/reviews/T-2326/plan-3.md:55-83` and its review. I did not inspect or install host software in this planning run.

| Component | Intended measured setup |
|---|---|
| Host | Apple silicon Mac, verify architecture, memory, OS, power and hypervisor |
| Godot | Official 4.7.2 stable editor and matching export templates |
| JDK | Temurin 17.0.21.1+2, macOS aarch64 |
| Rust | Private rustup 1.29.0, minimal Rust 1.98.1, `aarch64-apple-darwin` and `aarch64-linux-android` |
| SDK | Read-only Homebrew installation, command-line tools 22.0, platform-tools 37.0.0 |
| Build tools | 35.0.0, with 34.0.0 also installed according to round 3 |
| Emulator | 36.5.11 |
| System image | `system-images;android-34;google_apis;arm64-v8a`, revision 14 |
| NDK | 26.1.10909125 |

Use `$T=$HOME/.local/share/driving-simulator/tools` conceptually, with `T` assigned as a shell variable. Keep the downloaded toolchain and JDK outside the checkout. Use the existing `$T/godot`. Put Godot's export home under `$RUN`, separate from `local/godot-home`. Give every device attempt its own Android home, keys and AVD.

Carry the following parameters throughout installation, build, guard checks, export, disk measurement and device operation:

```sh
T=$HOME/.local/share/driving-simulator/tools
SDK_ROOT=${SDK_ROOT:-/opt/homebrew/share/android-commandlinetools}
PINNED=${PINNED:-1}
JDK=$T/jdk-17.0.21.1+2/Contents/Home
RUSTUP_HOME=$T/rustup
TC=$RUSTUP_HOME/toolchains/1.98.1-aarch64-apple-darwin
LLVM=$SDK_ROOT/ndk/26.1.10909125/toolchains/llvm/prebuilt/darwin-x86_64/bin
GH=$RUN/export/home
G=$T/godot
export T SDK_ROOT PINNED JDK RUSTUP_HOME TC LLVM GH G
```

1. Check `source.properties` with whitespace-tolerant parsing, executables, package and licence presence, host architecture, `emulator -accel-check`, power and free space. Reject differing pins in measured mode. Require 20 GiB available before each heavy step.
2. Install the private JDK from its verified Adoptium archive. Verify the matching Godot templates against their published SHA-512 manifest and extract the Android templates and version file into `$GH/Library/Application Support/Godot/export_templates/4.7.2.stable/`.
3. Install the isolated rustup toolchain without altering shell startup files or the user's default toolchain. Verify both targets and exact `rustc -V`. Run its `cargo fetch --locked` before the offline builds.
4. Measure `du -sk` per SDK component, editor, templates, JDK, Rust installation, AVD, target folder, APK and evidence directory. Record absent components explicitly. Repeat before installation, after setup, after export and after device shutdown, with `df -k`. Record actual download bytes and verified checksums where obtained. Do not repeat unverified download-size claims.

**Fresh-machine guide.** Use a new writable `SDK_ROOT` and `PINNED=0` throughout the alternate route. Verify `commandlinetools-mac_arm64-15859902_latest.zip` against the vendor checksum, install its contents as `cmdline-tools/latest`, then run in the private Java environment:

```sh
export JAVA_HOME="$JDK"
export PATH="$JDK/bin:$PATH"
"$SDK_ROOT/cmdline-tools/latest/bin/sdkmanager" --sdk_root="$SDK_ROOT" --licenses
"$SDK_ROOT/cmdline-tools/latest/bin/sdkmanager" --sdk_root="$SDK_ROOT" \
  platform-tools emulator "build-tools;35.0.0" "ndk;26.1.10909125" \
  "system-images;android-34;google_apis;arm64-v8a"
```

The person operating the setup reviews any required licences. List actual revisions, distinguishing the measured installation from newer packages fetched by this route. Never run SDK installation or updates against the Homebrew SDK.

### 5.2 Independent builds

`driving-simulator/README.md:40-61`, `Cargo.toml:28-38`, `flake.nix:64-69,84-90` and `.cargo/config.toml:9-10` establish the existing pins and shell behavior.

The ordinary Mac build stays in Nix. The two comparison binaries use the same private Rust compiler outside Nix. From `driving-simulator/`, scope the Android linker and flags to this function:

```sh
rcargo() {
  env -u RUSTC_WRAPPER -u RUSTC_WORKSPACE_WRAPPER \
    -u RUSTFLAGS -u CARGO_ENCODED_RUSTFLAGS -u CARGO_BUILD_RUSTFLAGS \
    CARGO_TARGET_DIR="$PWD/target/rustup" RUSTC="$TC/bin/rustc" \
    CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$LLVM/aarch64-linux-android29-clang" \
    CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,-z,common-page-size=16384" \
    "$TC/bin/cargo" "$@"
}
```

Run and record each independently, including failure statuses.

```sh
rcargo build --locked --offline --target aarch64-apple-darwin \
  -p sim-server --bin sim-headless
rcargo build --locked --offline --target aarch64-linux-android \
  -p sim-server --bin sim-headless
rcargo build --locked --offline --target aarch64-linux-android \
  -p godot-bridge
```

Record binary SHA-256, size, target, compiler and build ID. Verify the Android ELF architecture, dependencies, SONAME where applicable, each LOAD alignment of at least 16 KiB with `llvm-readelf -lW -d`, and the exported `gdext_rust_init` with `llvm-nm -D`.

The simulation ID covers both relevant crates' `src/**/*.rs`, including test sources there, their manifests, workspace manifest and lock, `build.rs` and exact compiler version (`crates/sim-core/build.rs:15-32,37-89`). Its current format comes from `crates/sim-core/Cargo.toml:3-4` and `src/snapshot.rs:21-30`.

Require exactly one distinct ID of that format in each inspected artifact and verify the diagnostic `Welcome` against it. **Only the two headless rustup IDs must match for the fingerprint verdict.** Check the bridge against the intended rustup build separately when available. Record the Nix ID independently. Never override an ID or weaken replay validation (`crates/sim-server/src/host.rs:339-398`).

## 6. Export and emulator execution

### 6.1 Godot isolation and export

Use a sanitized child environment for every invocation. Remove inherited adb host, port, socket, serial, key, emulator and discovery overrides, Android home overrides and all six Godot Android debug/release keystore overrides. Set the intended values explicitly.

For Mac regressions leave Android and Java unconfigured in the Mac Godot home. Check its effective SDK path against the exact expected default and require that no adb exists there. For exports, preseed the private `$GH` editor settings with the exact JDK and SDK paths and `export/android/shutdown_adb_on_exit=false`. Check the effective values silently after execution. Give Godot a separate unused guard port and the discovery restrictions of §6.2. Require no other Godot, adb server or emulator before these runs, no unexpected listener or adb process afterwards, and no adb home created by Godot. Fail if inspection is unavailable.

The before run requires the original configuration with **no** presets. The after run and exports require §4.4's six presets.

Under the private export environment, with `HOME="$GH"`, `JAVA_HOME="$JDK"` and `$JDK/bin` first on `PATH`:

```sh
"$G" --headless --path "$SIM/game" --import
"$G" --headless --path "$SIM/game" --log-file "$RUN/export/$slug.log" \
  --export-debug "$preset" "$RUN/export/apk/$slug.apk"
```

Use unique outputs for the six names in §4.4. Capture each exit status, configuration errors, actual build-tools selection and output inventory. Preserve failures independently. No `--verbose`.

For each successful APK:

- Verify `zipalign -c -P 16 -v 4`, `aapt2 dump badging`, the manifest's debuggable flag, package, SDK and sole ABI.
- Run `apksigner verify --print-certs` with `JAVA_HOME` **and** `$JDK/bin` on `PATH`. Require the same debug signer across replacements.
- Verify `lib/arm64-v8a/libgodot_bridge.so` against the intended artifact, inspect its ELF headers and save the APK digest.
- Scan every entry and the candidate tracked files. Reject keys, credentials, signing values, private-key blocks, credential settings files and personal paths in tracked candidates. Report only file or entry, rule and status. Missing targets, unreadable content or scanner failure cannot pass.

These are static alignment checks. They establish no runtime result on a 16 KiB image.

### 6.2 One foreground owner

Claude's emulator window command, from the repository root, after preflight:

```sh
python3 -B "$A/device.py" --run "$RUN" --gpu host
```

`device.py` owns one entire attempt from creation through shutdown. No separately invokable `down` operating from historical records.

1. Acquire an exclusive per-user experiment lock. Refuse to start when any adb server, emulator, Android QEMU engine or Godot instance is running, when port 5037 is occupied, or when process/listener inspection fails. Inspect process names and identities without recording command arguments.
2. Create a fresh private `HOME`, `.android`, AVD directory and unique AVD name for this attempt. Explicitly set `ANDROID_USER_HOME`, `ANDROID_EMULATOR_HOME`, `ANDROID_AVD_HOME`, the SDK root and Java home. Keep Java's user home private. Never reuse an earlier AVD or verification flag.
3. Choose an available loopback adb port and an even console port in 5640–5654 with its following port available. The sole device serial is `emulator-<console>`. A free port is only a candidate.
4. Pass the same environment to the server, emulator, and every adb client, including `ANDROID_ADB_SERVER_PORT`, `ADB_LOCAL_TRANSPORT_MAX_PORT=5554`, `ADB_USB=0`, `ADB_MDNS=0`, `ADB_MDNS_AUTO_CONNECT=0`. No inherited server-address or key override.

The supervisor launches the following argument vectors with its private environment, retaining both live `Popen` handles:

```sh
printf 'no\n' | "$SDK_ROOT/cmdline-tools/latest/bin/avdmanager" create avd \
  -n "$avd" -k "system-images;android-34;google_apis;arm64-v8a" -d pixel_7

"$SDK_ROOT/platform-tools/adb" -P "$p" server nodaemon

"$SDK_ROOT/emulator/emulator" -avd "$avd" -port "$c" \
  -gpu "$gpu" -no-snapshot -no-boot-anim -no-audio \
  -memory 4096 -cores 4 -partition-size 6144
```

Verify the hardware profile exists before creating the AVD. Use a listed medium phone profile if necessary and record it.

**Ownership rule.** Before any client call, require the live foreground server handle, its original process start time and role, and its unique listener on the selected loopback port. Require the emulator handle to remain live. Once its listeners appear, require their unique owner to be the original process after exec, or its verified direct engine child in the new session with a still-live original parent. Check both identities and the parent relationship on every use. A changed identity, extra listener, detached replacement or unknown inspection result ends the attempt. Never adopt any PID from a log or an old parent record.

Use `adb -P "$p" devices` for registration. Every device operation uses `adb -P "$p" -s "emulator-$c" ...`. No `connect` fallback. Require exactly one transport, boot completion within 300 seconds, the chosen AVD name, emulator property, API 34, arm64-v8a and `device` state. Recheck identity before mutations, and ownership after calls. Record the boot identity, image fingerprint, `getconf PAGE_SIZE`, display size, density and graphics properties. Use bounded subprocess timeouts and monotonic deadlines.

On exit, use a verified console shutdown only while the whole identity holds. Otherwise terminate and wait only on the supervisor's own still-live direct child handles whose start identities still match. Never signal a discovered child PID, use `kill-server` or act on historical state. Report any survivor and refuse a retry until the machine is clear. Cleanup is idempotent.

If host graphics or boot fails, retain the attempt. After verified cleanup, allow one fresh attempt using a supported software backend:

```sh
python3 -B "$A/device.py" --run "$RUN" --gpu software
```

Do not retry an ownership failure automatically. Record the actual renderer in either mode.

### 6.3 Common inputs and private staging

Freeze a single host input tree before the device run, with sorted relative names, sizes and SHA-256. Include `data/`, the generated `local/worlds/district.network`, `crates/sim-core/tests/vehicles/manual.toml` and `game/tests/district_route_quiet.toml`. Validate paths, forbid links and refuse any dependency outside the selected tree.

`crates/sim-server/src/scenario.rs:26-47,119-160,173-206` explains relative files and input expansion. `data/scenarios/manual-stall.toml:7-14` requires the manual vehicle. Keep `data/scenarios/starts/` while enumerating only the 38 top-level scenarios.

Create uncompressed USTAR archives from that immutable source. **Assign directory entries mode `0700` and file entries `0600` explicitly**, irrespective of host source modes. No links, special entries, absolute names or traversal. Verify the archive's names, modes and contents before use.

Immediately after verified boot, independently of any APK:

- Create a fresh `/data/local/tmp/ds-<attempt>` with `mkdir` without `-p`.
- Extract the headless inputs there through a non-PTY shell with remote status propagation.
- If the Android binary exists, push it separately, set its executable mode, check its digest and require the no-argument usage exit 2.
- Traverse the device inputs and compare the complete sorted file manifest against the frozen host manifest. Check again at completion.

The app receives only its required data, network and quiet fixture. After installing the first suitable APK, stage once under its private files folder. The critical transfer is equivalent to the following, where `dev` is the supervisor's verified, serial-qualified client:

```sh
dev shell -T "run-as $PKG sh -c 'umask 077 && mkdir -p files &&
  mkdir files/project && cd files/project &&
  tar -xf - && echo STAGED'" < "$APP_TAR"
```

Require exit 0, the `STAGED` marker and a separate `run-as` traversal whose exact manifest matches. Use `shell -T` so the remote failure is observable. Verify again before each positive launch, including after package replacement. Never overwrite an unexpected pre-existing project folder.

### 6.4 A1 — game and bridge

Start with a clean AVD where the package is absent. Use the supervisor for the following commands, validating every installation and launch:

```sh
dev install -r "$apk"
dev shell pm path "$PKG"
dev shell cmd package resolve-activity --brief "$PKG"
dev logcat -c
dev shell am start -W -n "$component"
dev logcat -d -v threadtime
dev shell am force-stop "$PKG"
```

Require `Success`, one installed base APK with the expected SHA-256, and the resolved launcher belonging to the expected package. Record artifact, digest, signer and replacement evidence. Capture fresh, launch-specific logs. Require the intended scene's success line and absence of matching failure or crash. A timeout or exit alone cannot establish success.

| Export | Deadline | Evidence |
|---|---:|---|
| Paths | 60 s | First, an intentional unstaged rejection. After staging, `PATHS OK`, all four private folders and the guard cases |
| Smoke | 180 s | `SMOKE OK` with switches, motion, saved replay, playback and live take-over, plus the bridge build ID |
| District | 300 s | `DISTRICT OK`, covering traffic, network, profile, quiet exercise and red-light replay |
| Drawing | 120 s | `DRAWING OK` with effective cap 30 and frame measurement |
| Drawing 120 | 120 s | `DRAWING OK` with effective cap 120 and frame measurement |
| Ordinary game | 60 s | Resumed package, inspected foreground menu screenshot and clean startup |

For the ordinary game, observe the resumed activity, capture `dev exec-out screencap -p` into the attempt's private `menu.png`, verify the image and have Claude inspect it. Record the actual menu and any failure message. The first exercise starts behind the menu (`game/main.gd:200-216`). Inspect `_fail` paths at `:226-249,408,1109-1116` **and** direct reader errors from modes, texts, settings and controls.

An export or scene failure does not suppress independent headless execution. A smoke failure does not suppress an otherwise runnable drawing export.

### 6.5 A3 — frame times

Run both drawing exports on the idle emulator, outside the headless drive workload. Require the effective cap, 90 measured frames, positive elapsed time and the scene's existing pass conditions.

For each result keep the exact launch command, UTC date and time, Mac model, memory, OS, power, Godot and bridge builds, emulator version and image, GPU mode, actual renderer/device line, resolution, density, refresh, vsync, effective cap, mean milliseconds per frame, FPS, worst lag and stalls. If the cap is wrong, diagnose and repeat the affected launch once after correction. Do not substitute rounded-FPS reciprocals.

Label all such numbers **emulator frame times on this Mac, not phone measurements**. The Mac headless drawing figures are pacing checks.

## 7. A2 — replay and comparison

The task asks for a recorded drive. Use the repository's recorded scenario inputs through the real lockstep server, as documented in [the simulation page](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/README.md), lines 215–225. Smoke separately proves the game's saved replay and take-over path.

### 7.1 Runs

Three binaries:

| Name | Binary |
|---|---|
| R0 | Nix `target/debug/sim-headless`, freshly built before and after |
| R1 | rustup `target/rustup/aarch64-apple-darwin/debug/sim-headless` |
| Android | rustup `target/rustup/aarch64-linux-android/debug/sim-headless`, verified on the emulator |

For R0 run every original with and without `--check`, before and after. For R1 and Android, run the 38 frozen originals in two independent passes:

```sh
"$binary" "data/scenarios/$name.toml" --check
"$binary" "data/scenarios/$name.toml" --fingerprints
```

Use the frozen project as the working directory. On Android use the verified serial and `shell -T` with the equivalent `cd` and executable invocation. Keep stdout, stderr, status, elapsed time, run and attempt IDs, input manifest digest and binary digest separately on the host. Never copy host result files into the device inputs.

Give each invocation a fixed 600-second ceiling from the outset. Record actual coverage, runtime and timeout failures. No timing prediction or specially shortened scenario is needed.

Run the preferred **`district-contact`**, 4,335 ticks, traffic seed 7 (`data/scenarios/district-contact.toml:6-15`), and the fallback **`district-red-light`**, 2,800 ticks (`district-red-light.toml:6-15`), first. Prefer the former for the complete-drive evidence. Use the latter when the former cannot yield a valid complete pair. Never discard an observed divergence or failed outcome by selecting a different drive.

The headless path must work before any app installation, with no bridge file or APK supplied to the comparator.

### 7.2 Evidence and verdicts

The validator checks the expected input list against actual outputs, the two headless build IDs, manifest digests, run identity and executable identity. Require exactly one build header, the expected CSV header, rows `1…N` in order, one lowercase 16-hex hash per row, the ordered fault records, one finish/stop-signal record and one matching terminal tick and hash. Reject malformed, duplicated, stale, extra, missing or truncated evidence.

Compare:

1. **Conformance.** Record each original's `--check` result independently. Two failing exits cannot constitute a pass. A failed expectation still permits investigation of a separately valid diagnostic trace.
2. **Fingerprints.** For each valid matching-build pair, compare from tick 1 to `N`. Save both ordered `tick,state_hash` lists. Report the first differing tick and both hashes, including transient or final-only differences. Keep subsequent discrepancies in the report.
3. **Other output.** Compare all ordinary row fields, fault order and values, `finished_at` and `stop_signal_at` separately. On each side, removing the diagnostic additions must reproduce the ordinary trace when both completed. For R0 versus R1 record both build IDs. Compare the ordinary rows and outcomes. Compare the final hash for equality only when the IDs match.
4. **Coverage.** Report actual ticks compared and any missing pairs. The every-60-tick and terminal lists required by the wider experiment are simple projections of the full traces (`driving-simulator/reports/Driving simulator audience and architecture.md:386`). A partial or timed-out run cannot establish equality or an exact first difference. No interval without an observed differing hash.

The distinction matters. `crates/sim-core/src/judge.rs:403-450,611-626` can attribute faults to an earlier movement. `crates/sim-server/src/convert.rs:264-269` derives a heading with `atan2` for display.

I reproduced round 3's counterexample using `data/scenarios/stop_line-ran.toml:16-27` and a second input stream in memory, adding a brake input at tick 21. Both hashes were `34f7130cea35859d` after 21 steps. At 22 they were `7a4818fa9a036665` and `c92705b95562a3e3`. The original first showed the fault dated 21 after 67 steps. **Only the ordered hashes determine the first fingerprint difference.**

The comparison report distinguishes equal, differing, and invalid or incomplete evidence. A valid observed difference is an allowed A2 result and must remain visible as a determinism finding.

## 8. Red-first tests and regressions

Apply rule 25 of the system model. Name each repeated failure class, walk it with a fixed, overridable seed and print that seed on failure. Use real files, binaries, loopback listeners and the real emulator for integration evidence.

### 8.1 New tests

| Class | Red first and required green evidence |
|---|---|
| Headless trace | Extend `crates/sim-server/tests/headless.rs:14-85` before implementing the flag. Existing binary rejects it. Compare each emitted hash with `Sim::step` followed by `state_hash()` for the real `pull-away-brake-turn` drive including reset. Check both transports, `--check`, the final hash and unchanged default output. |
| Comparison | Missing/duplicate/swapped rows, malformed hex, missing header/final, foreign run, stale binary or inputs, unequal IDs, check failures on one or both sides. A one-tick discrepancy at 75 that heals, differences at 10 and 590, final-only difference, backdated fault, row-only, fault-only, stop-signal-only and timeout with no differing hash. |
| Coverage | Preferred and fallback complete drives. Verify filtered lists with no duplicate terminal, including the earlier fallback sampling rule for the two long routes. This checkout yields 1,458 entries at every 60 plus terminal and 960 when `district-route-clean` and `district-route-traffic-clean` use 600. These are test projections only. |
| Real-output pipeline | After R1 exists, run R1 twice on frozen `manual-stall` and `district-kerb`, 360 and 870 ticks (`manual-stall.toml:12`, `district-kerb.toml:13`). Compare to R0's ordinary output. Use actual measured elapsed times, with the same independent 600-second deadlines. Mutate copies to prove rejection. Repeat on the real device without requiring any APK. |
| Ownership | Occupied and raced ports, unavailable process or listener inspection, reused parent PID with a foreign engine child, stale autostart log PID, server replacement between boot and install, foreign transport, repeated cleanup, failed second boot following verified first boot. Real disposable child processes and listeners must survive whenever ownership is unproved. No issue of an adb operation after failed verification. |
| Private staging | Generate nested data from read-only source directories. Verify emitted modes. Try missing or corrupt input, unprivileged remote extraction failure, missing success marker and extra files. On the real image obtain successful `run-as` extraction and exact manifest evidence. |
| Export isolation | An Android mapping in `[runnable_presets]`, legacy true, wrong names/features/ABI, a missing false field after a valid rewrite, and equal-length incorrect SDK/JDK paths. Exercise scanner positives with synthetic markers and verify its failure output contains no matched value. |
| Game and timing | Existing desktop paths still pass. New Android guard cases initially fail before implementation. Missing staging fails on-device. Reject wrong cap, zero duration, absent success line, an earlier launch's logs and a drawing failure. |

Keep a diagnostic run independent of the expectation check even when both machines report the same unexpected verdict. Test all three result classes end to end.

### 8.2 Rust and recorded-drive gates

From `driving-simulator/`, before the product edit and after it:

```sh
nix develop .. --command cargo build --locked -p sim-server --bin sim-headless
nix develop .. --command cargo fmt --all -- --check
nix develop .. --command cargo clippy --workspace --all-targets --locked -- -D warnings
nix develop .. --command cargo test --workspace --locked --no-fail-fast
```

Record failures separately so one failure does not hide another gate. Run the new focused tests during implementation.

`./run.sh` builds the bridge and regenerates the district network (`run.sh:20-37`). Run its ordinary headless paths check before capturing the recorded drives. Require the generated network digest to match across phases.

Enumerate the original top-level files exactly as `crates/sim-server/tests/scenarios.rs:19-27,53-70` does. Require 38 names, 86,725 sequential rows and identical R0 before/after stdout for every drive, including faults, finish, stop signal and final hash. Investigate any change to the protected inputs or build ID before attributing a discrepancy.

### 8.3 Mac game regressions

Freeze the C0 Mac driver and record its hash in both phases. Invoke from the repository root:

```sh
/bin/sh "$A/mac.sh" "$RUN" before
/bin/sh "$A/mac.sh" "$RUN" after
```

The driver runs the **23** headless checks in [the current check table](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/checks.md), lines 42–113, using the listed forms, frame ceilings and fresh direct children of `local/checks/`. This includes the route check added since round 3. Run drawing twice. Require each check's own OK line and exit 0. Preserve logs, failures and seeds. Serialize all runs.

Use the documented preparation for `row_gone` and `contact_details` at lines 115–138. Run picture output's `--case=files` and both expected-failure screenshot commands at lines 183–196 in fresh folders.

For `route_display_queries`, generate a fresh input folder with `nix develop .. --command cargo run -q --example route_display -- "$input"`. Use the commands in `game/tests/route_display_queries.gd:1-8,124-150`. Run the test-support build at 200,000 frames, then the ordinary build at 400,000, in separate run folders. Preserve the before ordinary run's `files/route-trace.txt` under `local/checks/`. Supply it with `--baseline` on the after ordinary run (`:474-485`). Leave the bridge in its ordinary build.

**Before** accepts the existing drawing output and absent presets. **After** requires the new cap and timing output, the Android preset checks and the private smoke replay. After only, launch paths directly in a fresh private home outside the simulator's `local/` with the guard environment. Require exit 1 and `PATHS FAIL` mentioning `started without run.sh`.

### 8.4 Exact Mac window commands for Claude

Run the following in both phases from `driving-simulator/`, under §6.1's guarded Mac environment, with the emulator stopped. Capture each process's output and status. Keep each run folder for inspection.

```sh
set -eu
mkdir -p local/checks

window_check() {
  scene=$1
  resolution=$2
  frames=$3
  run=$(mktemp -d "$PWD/local/checks/$scene.XXXXXX")
  case "$scene" in
    row_gone)
      nix develop .. --command cargo run -q --example replay_after_a_fault \
        -- "$run/after_a_fault.replay"
      ;;
    contact_details)
      nix develop .. --command cargo run -q --example contact_replay \
        -- "$run"
      ;;
  esac
  ./run.sh --resolution "$resolution" --log-file "$run/check.log" \
    "res://tests/$scene.tscn" --quit-after "$frames" -- --run-dir="$run"
}

window_check row_gone 1280x720 3000
window_check zebra_follows_road 1280x720 600
window_check contact_details 1280x720 40000
window_check contact_details 960x540 40000
window_check picture_output 1280x720 30000
window_check picture_output 960x540 30000
```

The log and picture checks follow `checks.md:122-145,152-181`, `game/tests/picture_output.gd:21-35` and `run.sh:39-71`.

- Verify the fault-list picture against `parallel-faults`, including the parked car's two seconds.
- Verify both zebra pictures and their stripe directions.
- For each contact run verify the four replay/take-over pictures in both units against `contact.txt`, including clipping and hints.
- Require matching positive `SCREENSHOTS OK` and `PICTURE OUTPUT OK` counts. Compare the before and after menu, practice wording, long bindings, exposed and hidden help, district drive and cluster visually at both resolutions.

The separate traffic photography and sustained traffic benchmark at `checks.md:147-150` remain outside this experiment. No traffic drawing or load-generation code changes.

## 9. Documentation

Measured in this run with the tracker's `pageSize` on the parsed body (`project-tracker/packages/core/src/docshape.ts:39,844-848,871-880`). The limit is **20,000 characters**, excluding generated blocks and reference paths. Apply the [documentation rules](http://127.0.0.1:4400/docs/page?file=docs/tooling/documentation-rules.md), lines 35–58.

All tracker page paths below are under `docs/driving-simulator/`.

| Page | Current characters | Change |
|---|---:|---|
| [sim-platforms/README.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-platforms/README.md) | 0, new | Capability. Measured platform matrix, tool versions and disk table, reproduction summary, replay verdict, frame times, limitations, boundaries, blockers and links to the guide. |
| [sim-platforms/android.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-platforms/android.md) | 0, new | Guide. Exact measured setup, fresh-machine route, build, isolation, export, staging, run commands, evidence interpretation and fallback procedure. |
| [README.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/README.md) | 5,030 | Move the now-decided measurement timing out of the open questions at lines 61–84. Leave generated parts alone. |
| [sim-game/README.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/README.md) | 19,607 | Replace the export and check-folder limitations at 123–127, 144, 211–212 and 253 with the measured behavior and a short link. |
| [sim-game/drive.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/drive.md) | 18,293 | Add `DataFolder` to `code` at 21–35. Give its contract, absolute Mac fixtures, desktop behavior and Android guard beside 290–299. |
| [sim-game/checks.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/checks.md) | 19,094 | Replace the shared smoke-file statement at 58–60. Update running instructions, paths and drawing rows at 42–47 and 91–94. Link Android commands. |
| [sim-game/settings.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/settings.md) | 19,615 | Add the data-folder dependency to the store contract at 201. |
| [sim-game/controls.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/controls.md) | 15,753 | Add the data-folder dependency at 202. |
| [sim-core/messages.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/messages.md) | 9,200 | Document the diagnostic flag, boundaries and exact output at 142–149. |
| [sim-core/README.md](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/README.md) | 19,292 | Short link from recorded drives at 215–225. |
| `driving-simulator/README.md` | 19,076 measured, 19,237 raw | At 44–56, 201–225, document the scoped rustup exception, platform guide, launch roots and flag. |
| `driving-simulator/docs/architecture.md` | 1,374 measured, 2,190 raw | Add platforms and known-gaps links at 6–22 and 24–33. |

Use the new pages for detail. Replace text on the near-limit pages. Remeasure after edits and after tracker touches.

The platforms page itself contains the acceptance evidence, including actual per-component disk use and frame figures with their commands, machine, date and GPU caveat. Clearly separate observed success, failed attempts, static checks and unmeasured capabilities. The APK still requires private staging. Standalone packaging and real-phone measurement remain open.

No change to the system model (19,930), modules page (14,847), generated tables or existing module exceptions. The new helper and diagnostic client fit the current contracts and size guide (`project/areas.yaml:680-690,706-721`).

Create the new pages through `project-tracker/track docs new` with `--type capability` and `--type guide`. Touch each changed tracker page with `project-tracker/track docs touch T-2326 tech <page>`. Run:

```sh
project-tracker/track check
(cd project-tracker && nix develop .. --command node --import tsx scripts/docs-lint.ts)
```

Include Vale and the full lint, following [the lint guide](http://127.0.0.1:4400/docs/page?file=docs/tooling/tracker/docs-lint.md), lines 53–69. Repeat the silent credential scan after the documentation is written.

## 10. Review, acceptance and handoff

The [review procedure](http://127.0.0.1:4400/docs/page?file=docs/tooling/reviews.md), lines 35–55 and 134–153, and [workflow](http://127.0.0.1:4400/docs/page?file=docs/tooling/workflow.md), lines 202–219, apply.

Claude reviews the actual implementation, test results, pictures and device evidence after Codex builds. Keep the required tracker external-review rounds distinct from Claude's review.

Refresh the task-scoped diff **after C2, documentation touches and every review fix**. Use the original S0 tree and its disposable index for both preview and execution:

```sh
(
  set -eu
  export GIT_INDEX_FILE="$RUN/s0/index"
  tree=$(cat "$RUN/s0/tree")
  git read-tree "$tree"
  project-tracker/bin/external-review-round T-2326 \
    --diff "$tree" --print-context > "$RUN/review-preview.md"
)
```

Inspect the preview before invoking the reviewer. Require every intended file and hunk, including new tools and pages, no unrelated additions, no missing Git result and no unexamined truncation. Existing untracked `controls.gd`, `modes.gd` and `settings.gd` must appear only with this task's changes.

`project-tracker/packages/core/src/git.ts:9-15,118-161` separately appends files untracked in the active index. `external.ts:273-275,392-430` gives code a 200,000-byte default budget and documentation a separate 60,000-byte budget. Verify both sections against the independent S0 comparison.

Then run, in the same disposable-index environment:

```sh
(
  set -eu
  export GIT_INDEX_FILE="$RUN/s0/index"
  tree=$(cat "$RUN/s0/tree")
  git read-tree "$tree"
  project-tracker/bin/external-review-round T-2326 --diff "$tree"
)
```

Follow the recorded finding-verification loop, up to five rounds. Recheck the protected manifest after final fixes. Rerun every affected gate and regenerate affected device evidence before claiming it.

| Acceptance | Required evidence |
|---|---|
| A1 | Cross-build, export, signing and installation records, resolved launch, menu inspection, `SMOKE OK`, or an explicit blocker-by-blocker account with the chosen Android fallback. |
| A2 | Complete matching-build Mac and emulator fingerprint lists for the selected recorded drive, with equality or the exact first differing tick. Separate conformance and output reports. |
| A3 | The platforms page with measured versions, component disk use, reproduction instructions and actual emulator frame times identified as such. |

Only A1 expressly permits the blocker alternative. Missing A2 lists or unmeasured A3 frame times remain open. Tick only evidenced items.

When ready, Claude records the three-part handoff using `track log T-2326 --what … --verified … --skipped …`, including module boundaries, run location, evidence digests, real limitations and any remaining failures. Then `track set T-2326 status=review` and `track check`.

The coordinator's final checklist includes deferred `project-tracker/track build`, `(cd project-tracker && npm run verify)` and final `project-tracker/track check`. Nobody in this plan approves their own work, commits, pushes or changes the real index.

## 11. Risks and open questions

| Risk | Response |
|---|---|
| Installed revisions, available space, hypervisor or private JDK differ from the assumptions | Record preflight facts. Stop the pinned attempt on a mismatch. Preserve the read-only SDK. |
| gdext fails to link or load | Inspect ELF, entry symbol, dependencies, SONAME and logcat. Correct a demonstrated build configuration issue and repeat. If the bindings fail, choose the alternative engine bridge over the existing Rust messages as the Android fallback. |
| Exporter cannot use the templates or presets | Record the exact configuration error and selected build tools. Resolve within the named debug export approach. A Gradle migration or different launch mechanism requires a reviewed change of approach. |
| `run-as` fails, the image rejects execution, or private folders differ | Verify package, debug flag, actual paths and staged contents. Keep the failure evidence. No root or shared-storage workaround. |
| Hardware renderer fails | One clean software-rendered attempt. State its renderer explicitly. A remaining graphics failure leaves frame measurement open. |
| Ownership cannot be established | Stop. Preserve evidence and report the process or port conflict. Never adopt or terminate an unverified process. |
| Fingerprints diverge | Report the first verified tick and affected outputs. Preserve the original inputs and both lists. A simulator correction is separate work. |
| Other work changes the build ID or overlapping files | Reconcile with the coordinator and repeat the affected baseline and measurements. Do not silently absorb another lane's work. |

The fallback bridge follows `driving-simulator/development-plan.md:119-123` and the architecture report at `:189-191`. The report suggests a small C++ binding over a C interface to the existing Rust simulation. This plan records that choice if gdext actually fails. Implementing a second binding would require its own reviewed design.

No additional owner decision is needed for this experiment. The actual renderer, working export, tool disk consumption and cross-device equality remain empirical questions.

## 12. SHA-256 prefixes

First 16 hexadecimal digits, from this checkout during this run. Paths following a bracketed directory are relative to it. New implementation files and new documentation pages do not yet exist.

```text
[repository root]
c6c485c020233ca0 AGENTS.md
bf392a0dfb16c348 PROJECT_MANAGEMENT.md
c6e2128a71fffb4f flake.nix
2006d74524944233 flake.lock
ebcfc0f8c055d365 .cargo/config.toml
53b3d5727a968047 project/areas.yaml
a5e00e61f0482aa8 project/tasks/T-2326.md
3c32168e00807eee project/work/T-2326.md
583c99213a940493 project/tasks/T-2113.md
d53546267bbf31fe project/tasks/T-2294.md
3a351e70029039ac project/decisions/D-0098.md
6f123039c53483b5 project/decisions/D-0162.md
c630f526fbf98d3d project/decisions/D-0166.md

[project/reviews/T-2326]
baf50ffc8f6a3f60 plan-1.md
82af530ca39ec79e plan-1.answer.json
e21f55fbe6c2c910 plan-2.md
88a99925dccfe88d plan-2.answer.json
20bed1a02d5b2789 plan-3.md
8feff41040b07930 plan-3.answer.json

[project-tracker]
86b746a3ae01d63e track
ae2a7ef612c02c3c bin/plan-review
ad70ce89735f7952 bin/external-review-round
c327dc42b1e7d018 packages/core/src/git.ts
f72b8af16f5968b9 packages/core/src/external.ts
45d360bf3a92faf1 packages/core/src/docshape.ts
365b916ef01e2515 scripts/docs-lint.ts

[docs/tooling]
e4c9d4ad6936a351 workflow.md
993573035a6ab2ae documentation-rules.md
9c6c4287d918630a reviews.md
1160061c9fa80a6d tracker/docs-lint.md

[docs/driving-simulator]
0a86f2678d44acb9 README.md
8d592ecc52860844 modules.md
d423c6f88957012a system-model.md
c8b4b770a003f71e sim-game/README.md
dffdae5a886ec755 sim-game/checks.md
6037a136cfb4c338 sim-game/drive.md
f1f34435936a7f82 sim-game/controls.md
61ce258ae302c7d4 sim-game/settings.md
5c22d85f56ac9457 sim-core/README.md
dadda6cad92e3156 sim-core/messages.md

[driving-simulator]
62498e80b0777bc7 README.md
6e8f3e8dbf3788c3 docs/architecture.md
5c64a2e5cbcc99b6 development-plan.md
ba28cab4853d7801 reports/Driving simulator audience and architecture.md
80b16e087f2b1807 THIRD_PARTY.md
bc21b063514c81a4 run.sh
997850757c9cdf67 .gitignore
e6bd34d71d859b97 Cargo.toml
1d4c39c35a289de0 Cargo.lock

[driving-simulator/crates]
5d78da3cb842c021 godot-bridge/Cargo.toml
30885a8b903979d5 godot-bridge/src/lib.rs
14bbe2f4efac5525 road-network/Cargo.toml
90234d6f9ae3358d sim-core/Cargo.toml
9712426fc0e0465d sim-core/build.rs
05ee9e4c31b0b1de sim-core/src/lib.rs
db52d0d2f0950f6f sim-core/src/judge.rs
b230bcb72349bcbf sim-core/src/snapshot.rs
0e053a42c3fcb7c9 sim-core/tests/vehicles/manual.toml
b0b9d7ef3d7d45e3 sim-protocol/src/lib.rs
bfef682dd824b23e sim-server/src/bin/sim-headless.rs
34eeb3df43e9cb5b sim-server/src/host.rs
73d6cdf27ebd06dc sim-server/src/scenario.rs
9d4a65bffa36f3ad sim-server/src/convert.rs
98dcfba8f560f7d1 sim-server/tests/headless.rs
43cc2123af59c8f7 sim-server/tests/scenarios.rs
61e467688b66ac12 sim-server/examples/route_display.rs
0b7253e6a9e814cf sim-server/examples/replay_after_a_fault.rs
5d5957390793c2e6 sim-server/examples/contact_replay.rs

[driving-simulator/data]
486c4856edf12312 exercises/district.toml
c955e1c75c8d6ba5 modes/modes.csv
8f4cb072d3c2b7c8 scenarios/district-contact.toml
e9ce8b8f8a4014e3 scenarios/district-red-light.toml
616295cac8f6ee53 scenarios/district-route-clean.toml
fb7aef47d464f11c scenarios/district-route-traffic-clean.toml
f3a73a47ab4b62a0 scenarios/district-kerb.toml
f780b26b0c6c80a8 scenarios/manual-stall.toml
1b12bf20050a618d scenarios/stop_line-ran.toml
3fc97fe716227093 scenarios/parallel-faults.toml
93281f0bb29ce069 scenarios/pull-away-brake-turn.toml
b2143cf3cb958361 worlds/district.toml

[driving-simulator/game]
c01890caaa1d3b14 project.godot
f877aa25933df47f driving_simulator.gdextension
6e779dc2fcf6a541 main.gd
0dff52984d2aa5d0 local_home.gd
534a6a315070a5cb controls.gd
d954464edfcfbf30 modes.gd
8a82d8077f1d68e8 texts.gd
280163c7a42efb26 settings.gd
3eeebb0e2b1062bf tests/paths.gd
ae326954f2b49a50 tests/smoke.gd
1d111c229a078a76 tests/drawing.gd
9b2cb095e90f9418 tests/district.gd
b0595d3527fcb61b tests/district_route_quiet.toml
9e61d33521281540 tests/menu.gd
bb37b675d0143a75 tests/practice_profile_text.gd
8d39fb627f681648 tests/settings.gd
19c9aa0af90b3f01 tests/instruments.gd
5a62a373fef7d423 tests/picture_output.gd
7f61034a5a221698 tests/route_display_queries.gd
182b3989c0f1b294 main.tscn
99d979a818082831 tests/district.tscn
20d63b4f71843433 tests/smoke.tscn
fe6648e5025291c8 tests/drawing.tscn
b8c10c663b0b3f7e tests/paths.tscn
da51e660a159d9c0 tests/route_display_queries.tscn
14864e3ccdb010c1 tests/row_gone.tscn
ae1fddcb24a61a5d tests/zebra_follows_road.tscn
b0ffb273135882d8 tests/contact_details.tscn
68efed5eba0036e2 tests/picture_output.tscn

[driving-simulator — existing ignored artifacts, planning probes only]
ca32f97d7a438097 target/debug/sim-headless
fc38b62172913592 local/worlds/district.network
5c9afb909d2ceab9 local/godot-home/Library/Application Support/Godot/editor_settings-4.7.tres
```