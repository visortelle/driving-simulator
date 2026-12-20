# T-2326 plan 3: the game, its bridge and the recorded drives on Google's Android Emulator (arm64), with owned ports, adb kept away from Godot, and evidence the comparator can prove

## What changed from plan 2

Planned on 2026-12-13 with reads only: nothing installed, built or edited, nothing written in the repository or the tracker. Besides reads, only scratch probes ran, in the scratchpad: `adb --help` in a scratch home, and dry runs of A.2's functions on this session's own processes and unused ports (4.5). It answers plan review 2 (`project/reviews/T-2326/plan-2.answer.json`, verdict revise). Godot citations are to `4.7.2-stable`; adb citations to AOSP `packages/modules/adb` on main unless a branch is named. Every repository file:line is from a read in this session, and every cited file was hashed again just before this handoff (list at the end).

**Every section is replaced in full. Nothing from plan 1 or plan 2 is appended or applies by reference.** Plan 3 is about 73 KB against plan 2's 75 KB, while it answers the review's 22 items: script text appears only in Appendix A, where the exact lines decide the review (A.1 the environment and tool functions, A.2 adb ownership and stopping, A.3 the build-id pattern, A.4 `data_folder.gd`, A.5 `local_home.gd`'s Android branch, A.6 the staging command); everything else is specified.

Kept as the review accepted them: the architecture, the fingerprint strategy, the read-only Homebrew SDK, API 34, the rustup toolchain, app-private staging, `DataFolder` and its contract, the four ignore patterns, six named presets, the cases in `paths.gd`, `district-contact` with `district-red-light` as fall-back, the 20 M-tick budget reported as an interval, and the silent scan.

Withdrawn or corrected:
- Plan 1's hash list lacked `drive.md` (verified[1]), so plan 2's claim that plan 1 read all three T-2269 pages after their edit is withdrawn.
- "Recordings made by rustup builds play only in rustup builds" is withdrawn (verified[11]). A recording plays where the build id matches (rule 5, `docs/driving-simulator/system-model.md:111-129`); the rustup builds share one id, the nix build has another.
- The CSV header is a non-comment line (verified[26]): counting is replaced by structure rules (6.3).
- The Mac reference has 22 screenless scenes, `contact_details` among them (verified[29]).
- `texts.gd`'s calls are now at `:25` and `:27`.
- `swiftshader_indirect` is deprecated; the software fall-back is `-gpu software`.
- No release build, not even as a retry (7).

| Review item | Plan 3 | Where |
|---|---|---|
| D1 Godot reaches the shared adb | All six presets `runnable=false`, so the exporter neither polls nor stops adb. The export's Godot home is pre-written with `shutdown_adb_on_exit=false`. Every Godot run has a guard adb environment and is proved to leave port 5037 alone. Export by preset name. The Mac checks' home keeps its SDK unconfigured. | 3.3, A.1 |
| D2 Fallback and cleanup | One port pair, chosen once and persisted; both serials derive from it. Ownership only from PIDs read right after start, recorded with their start time. `emu kill` only on a verified, owned console. | 4, A.2 |
| D3 Runner and validator | Header checked alone, data rows 1…t in order, T repetitions `#r01`-`#r10`, equal ids only for android-rustup, a real-output integration test before the cut sets. | 6.2, 6.3, 6.7 |
| D4 No fall-back inputs | Both K lists and both S lists are in the immutable inputs; `choice.tsv` binds the chosen lists, hashes, ticks and run id; overlaps derive from the chosen lists. | 6.1, 6.4 |
| D5 Expectation differences | P (`--check`) is conformance only; P0 (no `--check`, all 38) carries equality; equal failures never match; bounds for row-only, event-only and final-only differences. | 6.4-6.6 |
| D6 Disk and reproduction | Per-component disk; the fresh route takes the SDK root, starts with the command-line tools, and is labelled "newer packages, not run". | 2.2, 2.3 |
| D7 Diff and order | S0 manifests, a task-scoped S0 diff, the S0 snapshot commit as the review's range, nothing staged, verdict logged before any edit, external review before the handoff. | 8 |
| M Missing items | 22 scenes and window checks in fresh `local/checks` children (5.5); setup scripts first (2.4); installs and staging (5.1); the menu (5.3); device tests (4.5); the manifest (6.1, 6.7); independence (7); scan again, README and architecture.md in scope, links early (8, 10). | as named |
| R Risks | overrides cleared (4.1); `-gpu software` and the renderer recorded (5.4); the effective cap checked on each launch (3.1 i, 5.4); emulator figures are not phone numbers, a smoke blocker waives nothing (5.4, 7). | as named |

`npm run verify` and `track build` are not run by sessions in this lane (the coordinator's rule). The session runs `track check` and the docs lint only; `docs/tooling/workflow.md:217-218` lists both for the owner's commit.

## 1. Still needed, the scope and acceptance

**Still needed.** D-0166 asks for measurements now on "an Android emulator of Claude's choice", real phones later (`project/decisions/D-0166.md:15`, `:107-108`); the work log names Google's emulator and an arm64 Google APIs image (`project/work/T-2326.md:6`). Nothing for Android exists: `game/driving_simulator.gdextension:10-13` lists only macOS, there is no `game/export_presets.cfg`, the project's Godot home has an empty Java path (`local/godot-home/Library/Application Support/Godot/editor_settings-4.7.tres:314`, git-ignored), and `/usr/libexec/java_home` finds no Java runtime.

**In scope:**
- one arm64 debug export in six presets (the game and five checks), with the bridge cross-compiled;
- Google's Android Emulator, image `system-images;android-34;google_apis;arm64-v8a` r14, Hypervisor.Framework: paths, smoke, district, drawing at caps 30 and 120, and the menu;
- the 38 recorded drives (86,725 ticks) through a cross-built `sim-headless`: conformance with `--check`; rows, faults, finish, 60-tick samples and finals without it; whole-state hashes at every tick of `district-contact` (fall-back `district-red-light`);
- frame times with the rule-12 record, "not phone numbers";
- two new pages and the edits of 10.

**Out of scope:** real phones, iPhone, iPad, Windows, web, store accounts, buying devices (`project/tasks/T-2326.md:65-67`); release builds and signing; packing data into the APK; Gradle (only with a go); a fall-back bridge; x86_64; a runtime run on a 16 KB image or API 36; any change to a Rust file, `Cargo.toml` or `Cargo.lock`, a per-tick hash flag included (the review found the cuts sufficient, risk[4]).

**Acceptance** (`project/tasks/T-2326.md:61-63`), ticked only with evidence: A1 export, install, start, smoke, or each blocker with its fall-back (export and install records, `SMOKE OK`, `blockers.md`); A2 the same fingerprints as the Mac, or the first tick that differs (the two ordered per-tick lists, the report); A3 tools, versions, disk, reproduction, frame times (the pages).

## 2. The setup

### 2.1 Folders, tools and pins

| Name | Path | Holds |
|---|---|---|
| `T` | `~/.local/share/driving-simulator/tools` | Godot 4.7.2, already there (`driving-simulator/README.md:49`) |
| `EVID` | `~/.local/state/awsmdb-sim-extra/codex/T-2326` | inputs and runs |
| `GH` | `$T/android/godot-home` | the export's Godot home: settings, templates, debug keystore |
| `AHOME` | `$T/android/home` | `HOME` for adb, avdmanager and the emulator; `.android/` holds the adb keys and the AVD |

| Tool | Version, download |
|---|---|
| Export templates (the `android_*` files unzipped into `$GH/Library/Application Support/Godot/export_templates/4.7.2.stable/`, the `.tpz` then deleted) | 4.7.2 `.tpz`, 1,281,349,702 B, `SHA512-SUMS.txt` |
| JDK | Temurin 17.0.21.1+2 mac aarch64, 186,220,273 B, Adoptium SHA-256 |
| Rust | rustup 1.29.0 with `RUSTUP_HOME=$T/rustup`, toolchain 1.98.1 minimal + `aarch64-linux-android`, 117,060,940 B; output `target/rustup/` (git-ignored, `.gitignore:6`) |
| SDK (Homebrew `android-commandlinetools`, read-only) and AVD `ds-api34-arm64` | pins below |

Pins read today from `source.properties`: cmdline-tools 22.0, platform-tools 37.0.0, build-tools 35.0.0 (34.0.0 also installed), emulator 36.5.11, NDK 26.1.10909125, image r14. Preflight records each revision (the NDK file puts spaces around `=`), the licence file names, `file` on `qemu-system-aarch64`, `emulator -accel-check`, the AVD and `~/.android` names, `java_home`, `df -k /`, `pmset -g batt`, and process counts by name (`pgrep -x <name> | wc -l`, never arguments). A different revision stops a pinned run (`PINNED=1`, the default).

### 2.2 Disk, per component

`du -sk` today, KiB: emulator 1,171,020; system image 4,356,800; build-tools 35.0.0 190,508 (34.0.0 191,972); NDK 3,104,860; platform-tools 38,504; cmdline-tools 177,308; platforms 34 and 35, unused, 129,468 and 133,400; whole SDK 9,590,420; Godot editor 345,424.

`disk.sh <label>` prints one row each for those SDK parts, the JDK, the templates, `$T/rustup`, the AVD folder, `$GH`, `target/rustup`, each APK and `$EVID`, plus `df -k /`; a folder not yet made prints `absent`. D1 after setup, D2 after C1, D3 after the device runs. The guide's build-tools row is the folder Godot used (3.3). Stop rule: 20 GB free before each heavy step.

### 2.3 A fresh machine (in the guide; not run)

With `SDK_ROOT` as the parameter, after the JDK:
1. `commandlinetools-mac_arm64-15859902_latest.zip` (cmdline-tools 22.0, 156,083,281 B, SHA-1 `c4e0dbc53f1a4ce04fc2b11d4e2c4675001a95af`), unzipped into `$SDK_ROOT/cmdline-tools/`, its folder renamed `latest/`;
2. `sdkmanager --sdk_root="$SDK_ROOT" --licenses`, read and accepted by the person;
3. `sdkmanager --sdk_root="$SDK_ROOT" "platform-tools" "emulator" "build-tools;35.0.0" "ndk;26.1.10909125" "system-images;android-34;google_apis;arm64-v8a"`;
4. `SDK="$SDK_ROOT" PINNED=0 /bin/sh preflight.sh`, which lists the revisions that differ from the measured set without stopping.

Today's indexes (`repository2-3.xml`, `sys-img2-3.xml`) still serve build-tools 35.0.0 (76,857,898 B), NDK r26b (985,051,981 B) and image r14 (1,610,393,229 B), but only the newest emulator (37.3.10, 420,629,851 B) and platform-tools (37.0.3, 16,597,626 B). The guide keeps two lists: **measured** (the pins, run) and **newer packages** (not run).

### 2.4 Scripts and order

Every step is a POSIX `sh` file in `project/reviews/T-2326/android/` (precedent: `project/reviews/T-2151/baseline/baseline.py`), run as `/bin/sh <file>`: one assignment per line, commands in functions, `set -eu` unless the script records exit codes, outputs in the run folder. `env.sh` is sourced by every step and prints nothing (A.1).
- **C0** writes `env.sh`, `newrun.sh`, `preflight.sh`, `setup.sh`, `disk.sh` and `mac.sh`, which S1 uses. `mac.sh` is then frozen: its SHA-256 in `mac-before` must recur in `mac-after`.
- **C1** writes the rest (3.1 k).
- `newrun.sh` makes `$EVID/runs/<UTC stamp>-<pid>` with a plain `mkdir` and inside it `setup build export/apk device drives frames mac-before mac-after disk s0 scan`, then prints the path. The run id is its name.

## 3. The build

### 3.1 Code changes (C1)

Only in `game/`, `driving-simulator/.gitignore` and the tools. No Rust file, manifest or lock file. The edits apply to the files as they stand at S0, T-2279's changes kept.

- **(a) New `game/data_folder.gd`** and `.uid` (A.4). On a computer it returns `ProjectSettings.globalize_path(p)`; on Android a `res://` path maps under `user://project/game/`. An Android template's resource folder is `""`, so a globalised `res://../data/x` is relative, and the bridge opens paths with `std::fs` (`crates/godot-bridge/src/lib.rs:208-226`, `:973-999`, `:1201`, `:1220`); `user://` is the app's files folder (`os_android.cpp:741-752`).
- **(b) 14 call sites** to `DataFolder.path(`: `main.gd:82`, `:84`, `:232` (two), `:236`, `:875`, `:913`, `:1014`; `modes.gd:13`, `:15`; `texts.gd:25`, `:27`; `settings.gd:159`; `controls.gd:279`. Left alone: `main.gd:475`, `:480`, `settings.gd:53` (`user://`) and `main.gd:1179` (Mac-only picture run).
- **(c) `tests/smoke.gd`:** `REPLAY_FILE` (`:12-13`) and its calls (`:65-66`) give way to a member `_replays: DirAccess` from `DirAccess.create_temp("smoke-check")`, failing on null, with the replay at `_replays.get_current_dir().path_join("smoke.replay")`, as `tests/instruments.gd:67-72` does. The member keeps the folder alive to the end; assertions and output are unchanged.
- **(d) `game/local_home.gd`:** the computer branch unchanged (`:15-17`, `:21-22`); an Android branch on a pure `android_refusal(features, dirs, staged) -> String` (A.5); one header sentence. The game never calls it.
- **(e) `tests/paths.gd`:** after its verdict, seven cases on `android_refusal`: accepted; shared storage; one folder in `/data/local/tmp`; a computer's folders; not staged; mixed apps; no check feature. `PATHS OK` needs all. The refusal without `run.sh` (`:13-16`) is unchanged; literals avoid `/Users/`.
- **(f) `game/project.godot`:** after `:10`, `run/main_scene.android_<scene>="res://tests/<scene>.tscn"` for paths, smoke, district and drawing; under `[rendering]` (`:22-25`) `textures/vram_compression/import_etc2_astc=true` (`export_plugin.cpp:3148-3153`).
- **(g) `.gdextension`:** `android.debug.arm64 = "res://../target/rustup/aarch64-linux-android/debug/libgodot_bridge.so"`.
- **(h) New tracked `game/export_presets.cfg`:** `Android`, `Android paths`, `Android smoke`, `Android district`, `Android drawing`, `Android drawing 120`; features `android_paths|smoke|district|drawing` (drawing twice); `command_line/extra_args="-- --fps=120"` on the last. Each has `runnable=false`, no Gradle, arm64-v8a only, `package/unique_name="com.example.drivingsimulator"`, `package/signed=true`, `export_filter="all_resources"`, no `export_path`, no keystore line (secrets stay in `.godot/export_credentials.cfg`, `.gitignore:13`). If Godot rewrites it, the committed form is Godot's, after the scan and the runnable check.
- **(i) `tests/drawing.gd`:** the detail (`:66-67`) also prints `cap %d, vsync %d, refresh %.1f Hz` and `%.3f ms a frame`, from `Engine.max_fps`, `DisplayServer.window_get_vsync_mode()`, `DisplayServer.screen_get_refresh_rate()` and `seconds * 1000.0 / MEASURED_FRAMES`. Thresholds and the `DRAWING OK` prefix are unchanged.
- **(j) `.gitignore`:** `*.apk`, `*.aab`, `*.keystore`, `*.jks` under `:10-14`.
- **(k) Tools:** `build.sh`, `export.sh`, `scan.py`, `mkinputs.py`, `drives.sh`, `stagecheck.sh`, `device.sh` with `device-lib.sh`, `mkchoice.py`, `compare.py`, `s0diff.sh`; tests `test_compare.py`, `test_pipeline.sh`, `test_device.sh`. Each says in its first lines what it is.

### 3.2 Cross-compiling (`build.sh`)

Three builds through `rcargo` (A.1), `--locked --offline`, each run whatever the others gave, each with its log and exit code in `build/rc.tsv`: the bridge for `aarch64-linux-android`, `sim-headless` for it, and `sim-headless` for `aarch64-apple-darwin` (R1). The target folder, linker and 16 KB flags live only in `rcargo`; the repository's `.cargo/config.toml` sets only `RUST_MIN_STACK` (`:9-10`); `rcargo` also drops the flake's `RUSTC_WRAPPER` (`flake.nix:64-70`).

Checks in `build/`: the protected manifest (8.1) equal before and after; `llvm-readelf -lW` with every LOAD at Align 0x4000 on the `.so` and the Android binary, `-d` with NEEDED and SONAME recorded, `llvm-nm -D` holding `gdext_rust_init` (`.gdextension:6`); build ids (A.3): one id in each rustup file, the same in all three, and nix's other id recorded. The id covers sim-core's and road-network's sources and manifests, the workspace manifest and lock, `build.rs` and `rustc -V` (`crates/sim-core/build.rs:1-7`, `:15-32`; `snapshot.rs:25-30`), not the target.

### 3.3 Export, and proof that Godot leaves adb alone (`export.sh`)

1. **Export home.** Before Godot first runs in `$GH`, `export.sh` writes its `editor_settings-4.7.tres` with `export/android/android_sdk_path` (`$SDK`), `export/android/java_sdk_path` (`$JDK`) and `export/android/shutdown_adb_on_exit = false`. Otherwise Godot takes the paths from `JAVA_HOME` and `ANDROID_HOME` and keeps shutdown on (`export.cpp:58`, `:61`, `:79`). After each run the keys are checked by name, the paths by length.
2. **Mac checks' home unconfigured.** `local/godot-home`'s `android_sdk_path` (`editor_settings-4.7.tres:315`) has the length of Godot's default for that home, `local/godot-home/Library/Android/sdk` (`export.cpp:61`, `:91`), and no `platform-tools/adb` exists there (both read today without printing the value). Preflight and `mac.sh` recheck it; `env.sh` unsets `ANDROID_HOME`, `ANDROID_SDK_ROOT` and `JAVA_HOME`.
3. **No runnable preset.** The exporter runs `adb devices` only with a runnable preset and adb present (`export_plugin.cpp:349-352`) and `adb kill-server` only with a runnable preset and shutdown on (`:470-477`); the flag is the editor's runnable preset for Android (`:483-488`).
4. **Guard environment.** `godot_export` and `godot_mac` (A.1) give every Godot run its own `HOME`, `ANDROID_ADB_SERVER_PORT` set to a guard port (the first free of 5135, 5133, 5131, kept in the step's `guard.env`), adb discovery off, and no inherited adb or signing variables (`export_plugin.h:47-52`). An adb run from Godot would start a server on the guard port, with keys in that `HOME`.
5. **Proof around each Godot run** (the import, each export, each `mac.sh` group), in the step's `adb-proof.tsv`: no other Godot before (`pgrep -x Godot | wc -l` is 0); port 5037's listener PIDs (`lsof -t`) equal before and after; no listener on the guard port after; no `.android` in that Godot home after (any adb client call makes `$HOME/.android`, as `adb --help` did in a scratch home today); `export_presets.cfg` with six `runnable=false`, no `runnable=true`, its hash before and after. A failed proof stops the step.
6. **Export by name.** `godot_export --headless --path "$SIM/game" --import`, then per `slug|preset` line `godot_export --headless --path "$SIM/game" --log-file "$RUN/export/$slug.log" --export-debug "$preset" "$RUN/export/apk/$slug.apk"`. No `--verbose`, whose signing line prints the signing arguments (`export_plugin.cpp:3395`).
7. **Build-tools used.** Godot takes the folder whose major equals the target SDK (36 by default, `export_plugin.cpp:305`), else the first of 28-36 in its listing, logging "Could not find version of build tools that matches Target SDK, using <v>" (`:2735-2770`, `:2824-2826`). That line goes to `export/build-tools.txt`.
8. **Debug keystore:** made by Godot with keytool in `$GH` (`export_plugin.cpp:927-984`); existence and size only; no step reads `debug_keystore_pass`.
9. **APK checks** in `export/`: `zipalign -c -P 16 -v 4`; `aapt2 dump badging`; `debuggable` in the manifest; `apksigner verify --print-certs` (signer digest kept); SHA-256, size, `unzip -l`; `llvm-readelf -lW` on the unpacked `.so`. Static 16 KB checks, apart from runtime.

### 3.4 The scan (`scan.py`)

It reads the tracked candidates (presets, `project.godot`, `.gdextension`, changed scripts, tools, pages) and every APK entry. Pattern ids: keystore option or setting with a value; `GODOT_ANDROID_KEYSTORE_*` with a value; a private-key block; `-storepass`, `-keypass` or `--ks-pass` with a value; a key-file entry (`*.keystore`, `*.jks`, `*.p12`, `*.pem`, `export_credentials.cfg`, `editor_settings*`); in tracked files, `/Users/<name>/`. It prints only `SCAN OK <label> (<n> files)`, `SCAN FAIL <label>: <file>:<line or entry> <pattern id> (text withheld)` or `SCAN ERROR <label>: <file>: <reason>`, and exits 0, 1 or 2. Matched text is never printed or written. It runs after the export (C1) and after the pages (S3).

## 4. The device, isolated

### 4.1 The adb environment (A.1, A.2)

`env.sh` unsets, for every step, the inherited variables that would redirect adb, the emulator or signing: `ANDROID_SERIAL`; `ANDROID_ADB_SERVER_ADDRESS`, read even with `-P` (`client/commandline.cpp:1665-1677`); `ANDROID_ADB_SERVER_PORT`; `ADB_SERVER_SOCKET`; `ADBHOST` (`client/transport_emulator.cpp:143`); `ADB_VENDOR_KEYS`; `ADB_REJECT_KILL_SERVER` (`client/main.cpp:119-121`); `ADB_LIBUSB` and `ADB_MDNS_OPENSCREEN` (`adb.cpp:1361`, `:1368`); `ADB_EMU`; `ADB_LEAK`; the six `GODOT_ANDROID_KEYSTORE_*`; and the Android path variables, which the tool functions set themselves.

`adbp` sets `HOME=$AHOME` (adb keeps its keys in `$HOME/.android`, `adb_utils.cpp`); `ADB_LOCAL_TRANSPORT_MAX_PORT=5554`, so the scan from 5555 to that maximum runs no port (`client/transport_emulator.cpp:54-63`, `:166-172`); `ADB_MDNS=0` (`client/mdns_utils.cpp:77-78`); `ADB_MDNS_AUTO_CONNECT=0` (`adb_mdns.cpp:51-61`, in the installed help); `ADB_USB=0` (`client/main.cpp:142-150`); `ANDROID_ADB_LOG_PATH` for any server a client call starts (`adb_utils.cpp:322-325`); and `-P "$ADB_PORT"`.

### 4.2 The pair, and ownership

- **Candidates** k = 0…7: adb server 5137+2k, console 5640+2k, emulator adb 5641+2k. The last two lie inside the emulator's 5554-5682, outside every default server's scan, which ends at 5586, and away from 5601, which adb leaves to Wear (`client/transport_emulator.cpp:47-52`).
- **Selection, once** (`device.sh up`): the first k whose three ports have no listener (`lsof -nP -iTCP:<p> -sTCP:LISTEN -t`, PIDs only) goes to `$RUN/device/pair.env` with `SERIAL=emulator-<console>` and `TCP_SERIAL=127.0.0.1:<console+1>`. Every later function sources it; nothing else names those ports. A free observation only chooses; it never proves ownership.
- **Our adb server** is the foreground form, `adb -P <port> server nodaemon` under `nohup`, so its PID is `$!` from the start (`client/commandline.cpp:1577-1581`, `:1717-1723`; only a forked server sets up the log, `client/main.cpp:129-132`); `adb start-server` is never used. Within 10 s the one listener on the adb port must be that PID, named `adb`; if the port was taken, our server cannot bind and exits, and `up` stops. If ours dies and a client call starts another, that one logs `--- adb starting (pid N) ---` into the run's `adb-autostart.log` (`client/main.cpp:65`), and `down` takes it as ours only when N is the listener.
- **Our emulator**: its PID is recorded, and so are its descendants named `qemu-system-*` or `emulator*` (`pgrep -P` on each recorded PID, repeated), whether the launcher replaces itself with the engine or starts it as a child. Other children, such as helper daemons, go by name into `device/children.txt` and are never signalled. Within 60 s the console's and the emulator adb port's listeners must be recorded processes (`CONSOLE_OWNED=1`); anyone else's listener stops `up`.
- **Records** in `device/owned.tsv`: pid, role, start time (`ps -o lstart=`, our PIDs only) and, for the log, the command name. Identity is the PID with its start time, which an exec keeps; it is read again before any signal, so an exited or reused PID is skipped.
- **Registration:** the emulator registers with the server on `ANDROID_ADB_SERVER_PORT` (`AdbHostServer_unittest.cpp:55-74`), which adb accepts without a port-range check (`adb.cpp:1522-1533`; `transport_emulator.cpp:75-77`, `:135-150`). Any adb the emulator runs for itself inherits that `HOME` and port.

### 4.3 Boot and identity

Every 2 s up to 300 s: `adbp devices` lists `$SERIAL` as `device`, `prop sys.boot_completed` is 1, the emulator lives. After 120 s without registration, and only if the emulator adb port's listener is ours, `adbp connect "$TCP_SERIAL"`, and the TCP serial becomes `SERIAL_IN_USE` in `device/state.env`.

Identity before any install: AVD name `ds-api34-arm64` (`dev emu avd name` on the console serial, `prop ro.boot.qemu.avd_name` on the TCP serial or if that fails), `ro.build.version.sdk` 34, `ro.product.cpu.abi` arm64-v8a, `ro.boot.qemu` or `ro.kernel.qemu` 1, `get-state` device. `VERIFIED=1` only when identity passes and `CONSOLE_OWNED=1`. Also recorded, one `getprop` each: `ro.build.fingerprint`, `ro.hardware.vulkan`, `ro.hardware.egl`; and `getconf PAGE_SIZE`, `wm size`, `wm density`. No `adb root`.

### 4.4 Stopping (`device.sh down`, and `up`'s EXIT trap when `up` fails)

1. No `pair.env`: nothing was started; exit.
2. `dev emu kill` only if `VERIFIED=1`, the serial in use is the console serial, and the console's listener is still owned and matches its record. Never on the TCP serial: adb derives the console port from the serial (`client/console.cpp`, android15-qpr2-s8-release).
3. After an `emu kill`, wait up to 60 s for the owned emulator processes to exit; then TERM, and KILL 10 s later, to each one still matching its record.
4. `adbp kill-server` only if the adb port's listener is a recorded server matching its record; a recorded server still alive after it, or never listening, gets TERM on its own PID only.
5. A listener on our ports that is not ours is left alone and named in `device/cleanup.txt`. Port 5037, the helpers in `device/children.txt` and others' processes are never signalled; nothing is deleted on the device.

A failing `up` (no pair, a taken port, a boot timeout, identity) runs only these rules. `scenes` and `drives` failures leave the emulator up; `down` is explicit and safe to repeat.

### 4.5 `test_device.sh`

Stub `adb` and `emulator` scripts and real loopback listeners (a `python3 -I` socket each), on a test base of 15137/15640 so the real ports are never touched; child names come from symlinks (`qemu-system-stub`, a helper). The session runs it if the sandbox refuses sockets. For this plan, A.2's functions were dry-run on this session's own scratch processes and unused ports: a PID recorded before an exec stays owned after it, an engine-named child is recorded and stopped, and a helper child is listed and left running.

| # | Case | Expected |
|---|---|---|
| 1 | default pair occupied | k=1 chosen; the foreign listener alive after `down` |
| 2 | identity fails | no `emu kill` in the stub's log; only recorded PIDs signalled |
| 3 | boot timeout (deadline shortened) | `up` fails; only recorded PIDs signalled |
| 4 | TCP fallback | serial `127.0.0.1:<port>`; at `down` no `emu kill`, TERM to the recorded emulator |
| 5 | our server killed, a foreign listener on its port | no `kill-server`; the foreign listener alive and named |
| 6 | an exited process; a changed start time | skipped without error |
| 7 | a listener appears between selection and start | the stub server cannot bind; `up` stops; the foreign listener alive |
| 8 | two instances, one whose `down` fails | the other's listeners and processes alive |
| 9 | our server dies, a client call starts another (pid line in `adb-autostart.log`) | `down` proves and stops it; a listener without the line is left alone |
| 10 | the stub emulator starts a helper with another name | listed in `children.txt`; alive after `down` |

## 5. The checks on the emulator, and the Mac

### 5.1 Installs and staging (`device.sh scenes`)

1. `dev shell mkdir "$DEV"` (`DEV=/data/local/tmp/ds-<run id>`; no `-p`, so an existing folder stops). `dev push "$EVID/inputs/<id>" "$DEV/inputs"` carries `project`, `lists` and `tools` (with `stagecheck.sh` and `drives.sh`), checked against `manifest.sha256` (6.1).
2. `dev uninstall $PKG` once, on our AVD only; "not installed" is recorded.
3. Per scene: `dev install -r "$RUN/export/apk/<slug>.apk"` prints `Success`; the `base.apk` from `pm path $PKG` has the Mac APK's `sha256sum`; `lastUpdateTime` in `dumpsys package` changes. `device/install.tsv` keeps slug, both hashes, signer digest and both times. All six share the package and debug signer, so `-r` keeps the app's data.
4. After the first install the files are staged once (A.6). Before every launch `tools/stagecheck.sh` lists `files/project` through `run-as`, and the sorted list must equal `stage.sha256`; `run-as $PKG ls -A files` may show only `project` and Godot's own files.
5. Launch: `logcat -c`; `cmd package resolve-activity --brief $PKG` gives the launcher component (expected `com.example.drivingsimulator/com.godot.game.GodotAppLauncher`, the template's launcher alias, `AndroidManifest.xml:44-53`); `am start -W -n <component>`; `logcat -d -s godot` polled every 2 s until the scene's deadline; full `logcat -d -v threadtime` saved; `am force-stop`.

### 5.2 Scenes (A1)

| # | APK | Success line | Deadline | Proves |
|---|---|---|---|---|
| 1 | paths | `PATHS OK` | 60 s | the Android acceptance, Godot's four folders, the seven cases |
| 2 | smoke | `SMOKE OK` | 180 s | input path, replay in its own temp folder, take-over (`smoke.gd:22-87`) |
| 3 | district | `DISTRICT OK` | 300 s | traffic flags (`main.gd:875`); world, profile and traffic file (`main.gd:232-240`, `data/exercises/district.toml:16`); the quiet route's own copy (`district.gd:27`, `:85`) |
| 4 | drawing | `DRAWING OK cap 30, …` | 120 s | 5.4 |
| 5 | drawing 120 | `DRAWING OK cap 120, …` | 120 s | 5.4 |
| 6 | game | — | 60 s | 5.3 |

They run before any drive set, on an otherwise idle Mac. A `FAIL` line or none by the deadline is a failure; the log is kept and section 7 applies.

### 5.3 The menu

The first exercise runs behind the menu, and any start-up failure goes through `_fail`, which shows the reason on screen (`main.gd:198-214`, `:224-246`, `:1103-1110`). All three must hold:
1. `dumpsys activity activities` shows an activity of `com.example.drivingsimulator` resumed (polled up to 30 s), then 10 s for the menu to draw;
2. `dev exec-out screencap -p > device/menu.png`, which the session opens, writing in `device/menu.txt` what it shows: the main menu with its rows and no failure message;
3. logcat holds none of the fixed failure texts (`main.gd:201`, `:206`, `:229`, and "The simulation stopped." at `:403`) and no error line from the `godot` tag naming `res://main.gd`.

### 5.4 Frame times (A3)

- From the drawing check's own 90 timed frames after a warm-up of `max(30, cap)` (`drawing.gd:53-68`); its line now gives cap, vsync, refresh, frames per second and mean ms a frame (3.1 i).
- **The effective cap is checked on each launch:** 30 for `drawing`, 120 for `drawing 120`, on the emulator and the Mac. Otherwise the figure is invalid and the launch is repeated once.
- Each figure carries (rule 12, `docs/driving-simulator/system-model.md:179-183`) the command, the machine (Apple M4 Pro, 24 GiB, macOS 26.5.2, on the charger, no host name), the UTC time, the renderer (Godot's start-up device line in logcat, the emulator log's graphics lines), the cap, vsync and refresh, `ro.hardware.vulkan` and `ro.hardware.egl`, and the GPU mode: `-gpu host` (MoltenVK on macOS, acceleration guide), or `-gpu software`, the guide's recommended software mode, only if host rendering fails.
- The Mac's headless runs are pacing figures. All are "not phone numbers". If drawing is blocked, A3's frame part is reported unmeasured and stays unticked.

### 5.5 The Mac before and after (`mac.sh`, frozen after C0)

`mac-before` runs at S1, before C1; `mac-after` at S2 with the emulator stopped. Each Godot group runs under the proof of 3.3 step 5.
- **Without a screen:** the 22 checks of `docs/driving-simulator/sim-game/checks.md:83-104` at their frames; `drawing` at its default cap and with `-- --fps=120` (`:84`); `row_gone` and `contact_details` through their preparing commands (`:108-111`, `:120-123`); `--case=files` (`PICTURE FILES OK`, `:174-176`); the two commands that must fail (`:178-187`).
- **With a window:** the picture run at 1280x720 and 960x540 (`:148-153`), `SCREENSHOTS OK` and `PICTURE OUTPUT OK` giving the same count, and the visual comparisons of `:153-158`, made by the session opening the named pictures from both runs and noting what differs; `row_gone` at 1280x720 (`:113-115`); `contact_details` at both sizes, four `verified` pictures each (`:125-129`); `zebra_follows_road` at 1280x720 (`:133-136`). Not run: `traffic_pictures` and `traffic_frames`, which draw traffic this task does not change.
- **Folders:** each run folder is a fresh direct child of `local/checks` from `mktemp -d "$PWD/local/checks/<name>.XXXXXX"` (`checks.md:51`, `:61`), as `picture_output.gd:26-30` and five other checks demand, copied afterwards with `ditto` into `$RUN/mac-<when>/<name>/`.
- **R0:** nix's `target/debug/sim-headless` on the 38 originals from the repository, with and without `--check`, into `$RUN/mac-<when>/R0/`.
- **After only:** `env HOME="$RUN/mac-after/refusal-home" ANDROID_ADB_SERVER_PORT="$GUARD_PORT" "$G" --headless --path "$SIM/game" --log-file "$RUN/mac-after/paths-refusal.log" res://tests/paths.tscn --quit-after 60` prints `PATHS FAIL … started without run.sh` and exits 1.
- **Compare:** every OK line in both runs (timing may differ; `DRAWING OK` now names the cap); the must-fail pair fails in both; R0 byte-identical; no visual difference the change would explain.
- **First:** `godot_mac --headless --quit-after 1` (`run.sh` builds the bridge, writes `local/worlds/` and imports: `run.sh:20-31`, `:44`) and nix's `cargo build --bin sim-headless`.

## 6. The recorded drives and their fingerprints (A2)

### 6.1 Immutable inputs (`mkinputs.py`, C1)

Root `$EVID/inputs/<id>/`:
- `project/`: copies of `data/`, `local/worlds/`, `crates/sim-core/tests/vehicles/` and `game/tests/*.toml`; scenario paths are relative to their file (`scenario.rs:26-38`). Cut files `project/data/scenarios/<drive>@<t>.toml` are the original with only its single `ticks =` line changed (refused otherwise); `parse` bounds no input tick (`scenario.rs:94-117`), and `sim-headless` runs exactly the `ticks` inputs of `inputs()` (`scenario.rs:174-175`, `sim-headless.rs:122`); the review checked five prefixes (verified[24]).
- `lists/`, lines `name<TAB>file<TAB>check`, names unique per list:

| List | Holds | Cuts | Ticks |
|---|---|---|---|
| `P` / `P0` | the 38 originals, with / without `--check` | — | 86,725 each |
| `T` | `district-contact@1` as `…#r01` to `…#r10` | 10 | 10 |
| `S60` | every multiple of 60 below each drive's ticks | 1,420 | 5,395,920 |
| `S600r` | S60 with the two route drives every 600 ticks | 922 | 1,259,160 |
| `Kc` | `district-contact` 1-4,334 | 4,334 | 9,393,945 |
| `Kr` | `district-red-light` 1-2,799 | 2,799 | 3,918,600 |

- `tools/`: copies of `drives.sh` and `stagecheck.sh`; `expected.tsv`: list, name, file, drive, ticks.
- `manifest.sha256`: every file under `project/`, `lists/` and `tools/` as `sha256sum` lines (`<64 hex>  <path>`), paths relative to `<id>/` without `./`, sorted with `LC_ALL=C`. Names are ASCII `[A-Za-z0-9._@#/-]`; a source name holding `@` or `#` stops `mkinputs.py`.
- `stage.sha256`: the same for `project/data`, `project/local` and `project/game` minus names with `@`, relative to `project/`. `ID`: the first 16 hex of the SHA-256 of `manifest.sha256`. Then `chmod -R a-w`: about 8,435 cut files, 96 MB.

Verified where used: `cd "$DEV/inputs" && find project lists tools -type f -exec sha256sum {} +`, with `./` removed and sorted on the Mac, equals `manifest.sha256`; the same on the Mac before R1 runs.

### 6.2 The runner (`drives.sh <binary> <project> <list> <out> <run id>`)

POSIX `sh` for both shells, using `mkdir`, `date`, `sha256sum` (toybox; `/sbin/sha256sum` on macOS 26.5.2), `grep`, `head`, `tail`, `cut`, `seq`, `cmp`, `wc`, `tr`, `printf`; run from `<project>` with `--worlds local/worlds` (`sim-headless.rs:8-13`, `:33`).
- `mkdir "$out"` fails if it exists. `RUN` comes first: run id, inputs id (`../ID`), list name and SHA-256, binary SHA-256, its own SHA-256, start time.
- Originals (P, P0): `<name>.out`, `.err`, `.rc`; times in `times.tsv`.
- Cuts (T, S, K, L): output to one scratch file, then a `cuts.tsv` line: name, rc, `hdr` (line 1 is the header, `sim-headless.rs:120`), data rows, `seq` (their ticks are 1…t: `cut -d, -f1` against `seq 1 t` by `cmp`), first and last tick, last row, `# fault` count, `# finished_at=` count, last line. Stderr kept only when not empty.
- `DONE` last: end time and lines done.

### 6.3 What is valid (`compare.py`, exit 2 otherwise)

- `DONE` present. `RUN` names the expected run id, the inputs `ID`, the list's manifest hash (and `choice.tsv`'s for K and S), the expected binary's hash and the manifest's hash of `tools/drives.sh`.
- Exactly the list's names, each once; an extra one is stale or foreign.
- **An original:** line 1 is the header; then exactly t data rows with ticks 1…t in order; then any `# fault ` lines; then exactly one `# finished_at=` line; then, last, one line matching `^# final_tick=([0-9]+) state_hash=([0-9a-f]{16})$` with `final_tick` t (`sim-headless.rs:154-177`).
- **A cut at t:** `hdr` and `seq` 1, t rows from tick 1 to t, one `# finished_at=` line, a well-formed final with `final_tick` t, and a last row equal to row t of the same side's P0 original.
- Every rc in T, S, K, L and P0 is 0. P's rc's are conformance results (6.5), never validity.
- Within a side: P equals P0 wherever P's rc is 0; the ten T outputs are identical; cuts in both chosen S and K give one hash.
- **Pair modes:** `android-rustup` (A1 against R1) needs the three rustup ids equal and compares everything; `rustup-nix` (R1 against R0) records both ids, compares rows, faults and finish, and records finals; `same` is byte-identical.

### 6.4 Sets, timing and the choice

| Run | Binary | Where | Sets |
|---|---|---|---|
| R0 | nix `target/debug/sim-headless` | Mac | P, P0 from the repository (`mac.sh`, before and after); P0 from the inputs |
| R1 | `target/rustup/aarch64-apple-darwin/debug/sim-headless` | Mac | P, P0, T, chosen S and K |
| A1 | `target/rustup/aarch64-linux-android/debug/sim-headless` | `$DEV` | P, P0, T, chosen S and K |

- On the device the binary is pushed explicitly; its `sha256sum` equals the Mac file's, and with no arguments it exits 2 with its usage (`sim-headless.rs:25-31`). Each set runs detached in one quoted remote string (`nohup sh …/drives.sh … &`), polled for `DONE` up to twice its projection plus 10 minutes, then pulled.
- P, P0 and T run first on each side, alone. `mkchoice.py` projects per side with a start cost of T's wall time ÷ 10 and a tick cost of P0's time ÷ 86,725. K is `Kc` unless it projects over 2 h on either side, then `Kr` (traffic then covered by rows and samples only). S is `S60` unless over 2 h, then `S600r` (the report names the route drives). Only `district-contact` and `district-route-traffic-clean` have traffic.
- `choice.tsv` keeps the run id, the chosen lists, their manifest hashes, cuts, ticks and the projections. K and S then run on both sides at once.

### 6.5 Comparisons and the report (`drives/compare.txt`; exit 0 equal, 1 different or conformance failed, 2 invalid)

- **Conformance (P):** each side's 38 rc's. Non-zero is a conformance failure on that side; equal failures are reported as failures, never as a match.
- **Equality, A1 against R1 (P0, S, K):** every row, fault, finished and final line, every sample hash, and the K drive's ordered per-tick list (K plus P0's final). Each drive is "equal at every row, sample and the end", "differs" (first differing row tick, sample ticks, event ticks, final), or "final-only". For the K drive: the first and every differing tick, or equal at every tick 1…T. No tick that was not compared is called equal.
- **R1 against R0:** every row, fault and finished line equal; finals recorded, since the id is in the hashed header (`docs/driving-simulator/modules.md:108-109`). A difference is written down as a compiler finding.
- **R0:** before and after byte-identical; from the inputs equal to the repository's.
- The lists go to `drives/R1-K.hashes` and `drives/A1-K.hashes` (tick, hash).
- **What equality proves.** Under Hypervisor.Framework the emulator runs the arm64 code on the Mac's own cores. So equality shows that the Android build (the NDK's linker, bionic, Android's loader) computes what the Mac build computes, as Rapier's enhanced determinism and libm intend (`driving-simulator/Cargo.toml:28-29`, `:36-38`). Phone CPUs stay with T-2113's experiment 5 (`project/tasks/T-2113.md:63`; report `:386`).

### 6.6 The first divergence of another differing drive (L)

The bound u is the earliest difference seen: the first differing sample tick, row tick, fault or finish tick, or for final-only the final tick. The state must first differ at or before u. `mkinputs.py --localise <drive>:<u>` makes a new immutable set with cuts at every tick 1…m, m = u or the largest with 1+…+m ≤ 20,000,000 (at most 6,324). Both sides run it; the first tick whose hashes differ is the answer. No window before a sample; a divergence that heals is reported. If m < u and nothing differs: "equal at every tick up to m; the first difference lies after m and at or before u". Further runs wait for the coordinator.

### 6.7 Tests (C1, before any cut set)

**`test_compare.py`**, synthetic folders with the exit and report text each needs:
- **2:** header missing; rows out of order; a cut with t+1 rows; a name twice; two T repetitions with one id; an extra name; `RUN` of another run id; `RUN`'s list hash unlike `choice.tsv`'s; a final with 15 hex, upper case, trailing text, or none; android-rustup with two ids; a cut's last row not row t of its original; P and P0 differing on one side.
- **0:** identical sides; `Kr` chosen with `Kr` outputs (overlap `Kr` ∩ S); rustup-nix with different ids and finals.
- **1:** both sides rc 1 on one P drive with P0 equal ("equal failures are not a match"); A1 rc 1, R1 rc 0; per-tick difference only at 75 (first 75); differences at 10 and from 590, first differing sample 600 (first 10); final-only (u final); row-only at 33 (u 33); event-only at a fault's tick; a sample differing at 120 and agreeing at 180 and the end (120 listed).

**`test_pipeline.sh`**, real binaries on a small frozen input (`mkinputs.py --only manual-stall,district-kerb`, 360 and 870 ticks, every 60th tick and every tick of `manual-stall`): R1 twice in `same` and in `android-rustup` gives 0; R1 against R0 in `rustup-nix` gives 0 with both ids; copies with a dropped `cuts.tsv` line, a duplicated T id, two swapped rows, no header, or another run id give 2; a changed sample hash gives 1 naming its tick. It proves the header handling on real output: a one-tick cut has one data row.

## 7. Fall-backs and independence

Each blocker goes into `$EVID/blockers.md` and the guide with its message, what was tried and the fall-back. D-0166's fall-back is another bridge over the same messages (`D-0166.md:35-36`; `development-plan.md:122-123`; report `:187-191`).

| Blocker | First responses | If it holds |
|---|---|---|
| gdext fails to load | logcat; NEEDED, SONAME, `gdext_rust_init`, alignment; if logcat names the soname, relink the debug build with `-Wl,-soname,libgodot_bridge.so`. No release build, no Rust change. | the other bridge, written down |
| export fails | the log's configuration errors (`export_plugin.cpp:3040-3153`) | Gradle only with a go |
| renderer fails | Godot's own fall-back to OpenGL ES 3; `-gpu software`; `--rendering-method gl_compatibility --rendering-driver opengl3` in the preset | "the emulator's graphics on this Mac" |
| `run-as` refused | `debuggable` in the manifest | no `adb root`; the coordinator is asked |
| override ignored | `_custom_features` in the export | a user argument read by `main.gd`, with the reviewer's go |
| smoke fails | a `LocalHome` refusal: fix and rerun; a library error: row 1; a timing assertion (`smoke.gd:62`, `:74`): one rerun on an idle Mac | A1 not met, with the cause |
| no boot in 300 s | logs kept, `down`, one retry with `-gpu software` | blocker |
| ports taken | the next pair; never adopt a listener | — |

**Independence:** the three builds run whatever the others gave; the export needs only the bridge; `device.sh drives` needs only the Android `sim-headless` and the inputs, and `scenes` failures never stop it. A2 runs without the game; A3's frame times are measured or reported unmeasured, never waived; a smoke blocker waives nothing else.

## 8. Order, roles and the tracker

| Step | Who | What |
|---|---|---|
| S0 | session | below |
| C0 | Codex | the six setup scripts, each passing `sh -n` |
| S1 | session | `newrun.sh`; preflight; the first steps of 5.5; `mac-before` with R0; `setup.sh` (JDK, templates, toolchain, `rcargo fetch --locked`, the AVD via `avdm` with `no` piped to its question and the `~/.android` names compared); D1 |
| C1 | Codex | the code; tools and tests (`test_compare.py`, `test_device.sh`, `test_pipeline.sh` pass); `build.sh`; `export.sh` with its proofs; the scan; `mkinputs.py`; D2. The session reruns what the sandbox refuses, logged. |
| S2 | session | `device.sh up`, `scenes`; P, P0, T on both sides; `mkchoice.py`; K and S; `compare.py`; L if needed; `down`; `mac-after`; the S0 checks (8.1); `s0diff.sh`; D3; `track docs new` for the two pages |
| C2 | Codex | the pages and the handoff draft from `$EVID` |
| S3 | session | below |

**S0, before any edit:** claim (`/track-work`'s first step); log the build verdict on the work log (`docs/tooling/reviews.md:148-153`); agree the window with the coordinator (until approval no other lane edits `driving-simulator/` code, data or game files, `run.sh`, the flake or the pages of 10; T-2279, in review, may still land a fix, which 8.1 detects); take S0: `snap.sh`, the lane's review base, a dangling commit of HEAD plus the working tree of `driving-simulator/` and `docs/driving-simulator/` made in a temporary index with no ref moved, into `s0/snap.commit`, plus `protected.sha256`, `window.sha256` and base copies of every file C1 and C2 change; set `links.code` and `links.tests` (10).

**S3, in order:** the scan again; `track docs touch T-2326 tech <page>` per page; `track check`; the docs lint (`node --import tsx scripts/docs-lint.ts` in `project-tracker/` inside `nix develop`, `docs/tooling/tracker/docs-lint.md:62-67`); `/track-external-review T-2326` with `--diff <S0 snapshot commit>` (`project-tracker/bin/external-review-round:5`; `.claude/skills/track-external-review/SKILL.md:24`, `:31`), with its fixes and rounds; the three-part handoff, `track log T-2326 --what … --verified … --skipped …` (`workflow.md:209`); `track set T-2326 status=review`; `track check`.

Three Codex builder runs plus up to five review rounds. Nobody commits or stages; the owner's commit follows the same-commit rule (`AGENTS.md:66`). A fix after review reruns what it touches: for a game script, the affected scenes on both machines and R0.

### 8.1 S0 manifests and diffs

- `protected.sha256`: every file under `driving-simulator/crates/` and `driving-simulator/data/`, plus `driving-simulator/Cargo.toml`, `Cargo.lock`, `run.sh`, and the root's `flake.nix`, `flake.lock`, `.cargo/config.toml`. Equal around C1's builds and at the end of S2.
- `window.sha256`: every file under `driving-simulator/game/` and `docs/driving-simulator/`. At the end of S2 the changed files must be exactly the task's own; any other is a broken window, reported by name.
- `s0diff.sh`: `diff -u` of each base copy against the file now (labels `a/` and `b/`, new files from `/dev/null`) into `s0/T-2326.diff` with its SHA-256.
- The external review's diff is `git diff <snap commit>` over `links.code` and `links.tests` plus their untracked files (`project-tracker/packages/core/src/external.ts:409-425`, `git.ts:112-140`), so it shows T-2326's lines only. If a broken window makes it carry another task's lines, the lane's `base-minus.sh` with the task's `-U0` patch gives the base instead.

## 9. Boundaries, performance and security

**Touches:** the sim-game area (`project/areas.yaml:682-690`): `project.godot` (5 lines), the `.gdextension` (1), the new presets and `data_folder.gd`, 14 call sites, `local_home.gd`, and in the tests `smoke.gd`, `paths.gd` and `drawing.gd`'s detail line; `driving-simulator/.gitignore`, `README.md`, `docs/architecture.md`; the tools; the pages. The task's area is sim-platforms (`:706-720`).

**Must not change:** any Rust file, `Cargo.*`, `flake.*`, `run.sh`, `data/`, the bridge's API, the messages, the Mac checks' verdicts; no new `.cargo/config.toml`.

**Seam:** the messages are unchanged (`D-0166.md:35-36`); `DataFolder` is a game-side path rule and `LocalHome` a checks-side guard; Godot is known only to godot-bridge (`system-model.md:80-88`). No data migrates. On a computer both helpers run today's lines; the smoke replay moves to a temp folder (an old `local/replays/smoke.replay` stays, git-ignored). A phone build that packs the data replaces only `DataFolder.path`; where gdext fails, another bridge speaks the same messages.

**Performance:** `DataFolder.path` is a few string operations per file opened, never per frame. Per side: P and P0 86,725 ticks each, S 5,395,920 cut ticks (or 1,259,160), K 9,393,945 (or 3,918,600), L at most 20,000,000, each projected from P0 and T first. The emulator takes 4 GB and 4 cores; scenes run on an idle Mac and `mac-after` with the emulator stopped. These frame times are not floor numbers (`D-0166.md:15`).

**Security:** no secret in a tracked file, the work log, a message or a scratch file, and none printed (`AGENTS.md:260-262`): no keystore lines in the presets; keystore and editor settings in `$GH`; no read of `debug_keystore_pass`; no `--verbose` export; a scan that withholds matched text; pages naming variables only. Paths home-relative, no host name, loopback only. Our adb server has its own owned port, home and keys (names and modes checked only), discovery off; port 5037 is only proved untouched; only owned processes matching their records are signalled; no other process's arguments are read; no `adb root`. APKs, logcat and outputs stay in `$EVID`; no store accounts; the debuggable APK is never shared; downloads are checked against published sums; the drives are synthetic.

## 10. Pages, links and the handoff draft

**Sizes** by the tracker's measure (`docshape.ts:844-848`, limit 20,000, `documentation-rules.md:51`), as the review ran it (verified[30]); an approximation run today gives the same figures (the game page within one): game page 19,607 and `settings.md` 19,615 (under 400 to spare each), `checks.md` 18,085, `drive.md` 13,514, `controls.md` 15,753, system model 19,930 (not touched).

**New pages** (`track docs new <page> "<title>" --type <type>`, `documentation-rules.md:36`):
- `docs/driving-simulator/sim-platforms/README.md` (capability): platforms (macOS current; Android on the emulator, linked to the guide's results); Limits (the emulator draws with the Mac's GPU; an APK alone carries none of the project's files; 16 KB checked statically; API 34 only; packing the data has no task); how the data folder, presets and build ids work; Boundaries; Known gaps `<!-- T-2113 -->` (no real phone) and `<!-- T-2294 -->` (macOS export).
- `docs/driving-simulator/sim-platforms/android.md` (guide): the tools with versions, folders, downloads and per-component disk; the measured route and the fresh route of 2.3, labelled; the results worded as in 6.5 (per-tick verdict, coverage, conformance, scenes, menu, frame times with rule-12 lines); blockers and fall-backs.

**Edits:**
- `checks.md`: the smoke sentence (`:54-55`) for the private folder; one sentence in "Running a check" (`:41-75`) on the four Android presets with a link to the guide; the paths row (`:86`) on the Android cases; the drawing row (`:84`) on the cap in its line.
- `drive.md`: one sentence in "Godot's own folders" (`:220-229`) on the Android checks; a short section with the `DataFolder` contract (owns `game/data_folder.gd`; exposes the static `path(p)`; takes `res://` paths of project files, never `user://`; depends on `OS` and `ProjectSettings`; must never know the simulation, the bridge, a scene, the settings or the checks; replaced by a function with the same inputs; enforced by both machines' checks and review); `code:` (`:20-34`) gains `driving-simulator/game/data_folder.gd`.
- `settings.md:201` and `controls.md:202`: "Depends on" gains the data folder's `path` (about 40 characters each).
- The game page: `:122-126` on Android finding the files through `game/data_folder.gd` and a macOS export as T-2294; `:252` names `data_folder.gd`; net growth at most 100 characters.
- `driving-simulator/README.md`: `:56` names the rustup exception (the Android build and its Mac comparison build, see the guide); a row after `:44`. `driving-simulator/docs/architecture.md`: a platforms line under "The pieces" (`:6-22`).
- Not touched: `system-model.md`, `modules.md` (it does not measure the game's scripts, `:43-45`), `PROGRESS.md`. The new pages join the generated parts list (`docs/driving-simulator/README.md:35-44`) only through `track build`, left to the owner's commit; the handoff says so.

**Links**, set at S0, each a path (`external.ts:399-417`):
- `links.code`: `driving-simulator/game/data_folder.gd` and `.uid`, `local_home.gd`, `main.gd`, `modes.gd`, `texts.gd`, `settings.gd`, `controls.gd`, `project.godot`, `driving_simulator.gdextension`, `export_presets.cfg`; `driving-simulator/.gitignore`, `README.md`, `docs/architecture.md`; `project/reviews/T-2326/android`.
- `links.tests`: `driving-simulator/game/tests/smoke.gd`, `paths.gd`, `district.gd`, `drawing.gd`; the three test files of the tools.

**Handoff draft** (C2 fills the brackets from the evidence):
- **What:** Godot 4.7.2 exports the game for Android arm64 as six debug presets, with the bridge cross-compiled by a separate rustup Rust 1.98.1. On Google's emulator (API 34, Google APIs, arm64-v8a, `-gpu <mode>`, renderer <…>) paths, smoke and district printed OK [or: the blockers] and the menu opened. `<drive>` has the rustup Mac build's whole-state hash at every one of its <T> ticks [or: first differs at <t>]; all 38 conform on both sides and are equal at every row, every <60th> tick and the end [or: the list]; the nix build matches all but the final hash. Drawing: <f> fps (<ms> ms) at cap 30 and <f> (<ms>) at cap 120, with the rule-12 record, not phone numbers. Module boundaries: one game-side module added (`data_folder.gd`), on which settings and controls now depend; no Rust module or message changed.
- **How verified:** `$EVID/runs/<id>/` (setup, build, export, device, drives, frames, mac-before, mac-after); `compare.txt`, `choice.tsv`, `blockers.md`; APK and ELF checks; the scan; the three test suites; the S0 manifests and diff; the adb proofs.
- **Skipped:** real phones and other platforms (T-2113); store accounts, release builds and signing; packing the data; a 16 KB runtime image and API 36; `traffic_pictures` and `traffic_frames`; Gradle and any fall-back bridge; `track build` and `npm run verify`, left to the owner's commit.

**Risks:** gdext on Android is experimental (v0.5.5's ReadMe), and A2 runs without it; Vulkan through MoltenVK may fail (Godot's fall-back, then `-gpu software`); K's cost is known only after P0 and T (the choice bounds it); timing assertions in smoke and district; the two compilers may differ (R1 against R0 shows it); other lanes (the window and S0 manifests, T-2279 named); 42 GB free at planning (the stop rule); the sandbox may refuse Godot, Java, cargo, `lsof` or sockets (the session reruns); a `brew upgrade` (the pins stop the run); Godot rewriting the presets (the check after each run); writes into `~/.android` (names compared, a change stops the run); limited Codex runs (three planned).

**Questions for the reviewer:** none; the review answered plan 2's six.

## Appendix A: the lines the reviewer must read exactly

### A.1 `env.sh` (core) and the tool functions

```sh
REPO=$(cd "$(dirname "$0")/../../../.." && pwd)
SIM=$REPO/driving-simulator
T=$HOME/.local/share/driving-simulator/tools
EVID=$HOME/.local/state/awsmdb-sim-extra/codex/T-2326
SDK=${SDK:-/opt/homebrew/share/android-commandlinetools}
PINNED=${PINNED:-1}
NDK=$SDK/ndk/26.1.10909125
LLVM=$NDK/toolchains/llvm/prebuilt/darwin-x86_64/bin
BT=$SDK/build-tools/35.0.0
ADB_BIN=$SDK/platform-tools/adb
EMU_BIN=$SDK/emulator/emulator
JDK=$T/jdk-17.0.21.1+2/Contents/Home
AHOME=$T/android/home
GH=$T/android/godot-home
G=$T/godot
RUSTUP_HOME=$T/rustup
TC=$RUSTUP_HOME/toolchains/1.98.1-aarch64-apple-darwin
AVD=ds-api34-arm64
PKG=com.example.drivingsimulator
PAIR_BASE_ADB=${PAIR_BASE_ADB:-5137}
PAIR_BASE_CONSOLE=${PAIR_BASE_CONSOLE:-5640}
export RUSTUP_HOME
unset ANDROID_SERIAL ANDROID_ADB_SERVER_ADDRESS ANDROID_ADB_SERVER_PORT ADB_SERVER_SOCKET ADBHOST ADB_VENDOR_KEYS
unset ADB_REJECT_KILL_SERVER ADB_LIBUSB ADB_MDNS_OPENSCREEN ADB_EMU ADB_LEAK
unset GODOT_ANDROID_KEYSTORE_DEBUG_PATH GODOT_ANDROID_KEYSTORE_DEBUG_USER GODOT_ANDROID_KEYSTORE_DEBUG_PASSWORD
unset GODOT_ANDROID_KEYSTORE_RELEASE_PATH GODOT_ANDROID_KEYSTORE_RELEASE_USER GODOT_ANDROID_KEYSTORE_RELEASE_PASSWORD
unset ANDROID_HOME ANDROID_SDK_ROOT ANDROID_USER_HOME ANDROID_AVD_HOME ANDROID_EMULATOR_HOME JAVA_HOME

listeners() { lsof -nP -iTCP:"$1" -sTCP:LISTEN -t 2>/dev/null | sort -u; }   # PIDs only
pick_guard() {
  for p in 5135 5133 5131; do
    if [ -z "$(listeners "$p")" ]; then
      GUARD_PORT=$p
      return 0
    fi
  done
  return 1
}
rcargo() {
  env -u RUSTC_WRAPPER -u RUSTFLAGS -u CARGO_ENCODED_RUSTFLAGS -u CARGO_BUILD_RUSTFLAGS \
    CARGO_TARGET_DIR="$SIM/target/rustup" \
    RUSTC="$TC/bin/rustc" \
    CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$LLVM/aarch64-linux-android29-clang" \
    CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,-z,common-page-size=16384" \
    "$TC/bin/cargo" "$@"
}
godot_export() {
  env HOME="$GH" JAVA_HOME="$JDK" ANDROID_ADB_SERVER_PORT="$GUARD_PORT" \
    ADB_LOCAL_TRANSPORT_MAX_PORT=5554 ADB_MDNS=0 ADB_MDNS_AUTO_CONNECT=0 ADB_USB=0 "$G" "$@"
}
godot_mac() {   # run.sh points HOME at local/godot-home itself
  (cd "$SIM" && env ANDROID_ADB_SERVER_PORT="$GUARD_PORT" \
    ADB_LOCAL_TRANSPORT_MAX_PORT=5554 ADB_MDNS=0 ADB_MDNS_AUTO_CONNECT=0 ADB_USB=0 ./run.sh "$@")
}
avdm() {
  env HOME="$AHOME" JAVA_HOME="$JDK" ANDROID_SDK_ROOT="$SDK" ANDROID_USER_HOME="$AHOME/.android" \
    ANDROID_AVD_HOME="$AHOME/.android/avd" "$SDK/cmdline-tools/latest/bin/avdmanager" "$@"
}
```

### A.2 `device-lib.sh`: adb, ownership and stopping

```sh
TAB=$(printf '\t')
OWNED=$RUN/device/owned.tsv
adbp() {
  env HOME="$AHOME" ADB_LOCAL_TRANSPORT_MAX_PORT=5554 ADB_MDNS=0 ADB_MDNS_AUTO_CONNECT=0 ADB_USB=0 \
    ANDROID_ADB_LOG_PATH="$RUN/device/adb-autostart.log" "$ADB_BIN" -P "$ADB_PORT" "$@"
}
dev()   { adbp -s "$SERIAL_IN_USE" "$@"; }
prop()  { dev shell getprop "$1" | tr -d '\r'; }                 # one name per call
stamp() { ps -o lstart= -p "$1" 2>/dev/null; }                   # start time: an exec keeps it
name()  { ps -o comm= -p "$1" 2>/dev/null | sed 's#.*/##'; }    # our own PIDs and their children only
record() { printf '%s\t%s\t%s\t%s\n' "$1" "$2" "$(stamp "$1")" "$(name "$1")" >> "$OWNED"; }
role()  { grep "${TAB}$1${TAB}" "$OWNED" 2>/dev/null | cut -f1; }
owned_alive() {   # $1: one PID, recorded, and still the same process
  now=$(stamp "$1")
  was=$(grep "^$1${TAB}" "$OWNED" 2>/dev/null | head -n 1 | cut -f3)
  [ -n "$now" ] && [ "$now" = "$was" ]
}
pick_pair() {
  k=0
  while [ "$k" -lt 8 ]; do
    a=$((PAIR_BASE_ADB + 2 * k))
    c=$((PAIR_BASE_CONSOLE + 2 * k))
    t=$((c + 1))
    if [ -z "$(listeners "$a")$(listeners "$c")$(listeners "$t")" ]; then
      printf 'ADB_PORT=%s\nCONSOLE=%s\nADBT=%s\nSERIAL=emulator-%s\nTCP_SERIAL=127.0.0.1:%s\n' \
        "$a" "$c" "$t" "$c" "$t" > "$RUN/device/pair.env"
      return 0
    fi
    k=$((k + 1))
  done
  return 1
}
start_server() {   # the foreground server: its PID is ours from the start
  nohup env HOME="$AHOME" ADB_LOCAL_TRANSPORT_MAX_PORT=5554 ADB_MDNS=0 ADB_MDNS_AUTO_CONNECT=0 ADB_USB=0 \
    "$ADB_BIN" -P "$ADB_PORT" server nodaemon > "$RUN/device/adb-server.log" 2>&1 &
  srv=$!
  record "$srv" server
  end=$(($(date +%s) + 10))
  while [ "$(date +%s)" -lt "$end" ]; do
    if [ "$(listeners "$ADB_PORT")" = "$srv" ] && [ "$(name "$srv")" = adb ]; then
      return 0
    fi
    owned_alive "$srv" || return 1   # it could not bind: the port was taken
    sleep 1
  done
  return 1
}
start_emulator() {   # $1: host or software
  env HOME="$AHOME" ANDROID_SDK_ROOT="$SDK" ANDROID_USER_HOME="$AHOME/.android" \
    ANDROID_AVD_HOME="$AHOME/.android/avd" ANDROID_EMULATOR_HOME="$AHOME/.android" ANDROID_ADB_SERVER_PORT="$ADB_PORT" \
    "$EMU_BIN" -avd "$AVD" -port "$CONSOLE" -gpu "$1" -no-snapshot -no-boot-anim -no-audio \
    -memory 4096 -cores 4 -partition-size 6144 > "$RUN/device/emulator.log" 2>&1 &
  record "$!" emulator
}
descendants() {   # emulator processes a recorded one started are ours; any other child is only listed
  for p in $(role emulator); do
    for child in $(pgrep -P "$p"); do
      grep -q "^$child${TAB}" "$OWNED" && continue
      n=$(name "$child")
      case $n in
        qemu-system-*|emulator*) record "$child" emulator ;;
        *) grep -q "^$child " "$RUN/device/children.txt" 2>/dev/null || printf '%s %s\n' "$child" "$n" >> "$RUN/device/children.txt" ;;
      esac
    done
  done
}
own_console() {   # within 60 s the console's and the emulator adb port's listeners must be ours
  end=$(($(date +%s) + 60))
  while [ "$(date +%s)" -lt "$end" ]; do
    descendants
    c=$(listeners "$CONSOLE")
    t=$(listeners "$ADBT")
    if [ -n "$c" ] && [ -n "$t" ]; then
      owned_alive "$c" && owned_alive "$t" && return 0
      return 1
    fi
    sleep 2
  done
  return 1
}
down() {
  [ -f "$RUN/device/pair.env" ] || return 0
  . "$RUN/device/pair.env"
  [ -f "$RUN/device/state.env" ] && . "$RUN/device/state.env"
  descendants
  if [ "${VERIFIED:-0}" = 1 ] && [ "${SERIAL_IN_USE:-}" = "$SERIAL" ] && owned_alive "$(listeners "$CONSOLE")"; then
    dev emu kill > "$RUN/device/emu-kill.out" 2>&1 || true
    end=$(($(date +%s) + 60))
    while [ "$(date +%s)" -lt "$end" ]; do
      alive=0
      for p in $(role emulator); do owned_alive "$p" && alive=1; done
      [ "$alive" = 0 ] && break
      sleep 2
    done
  fi
  for sig in TERM KILL; do
    for p in $(role emulator); do owned_alive "$p" && kill -s "$sig" "$p" 2>/dev/null || true; done
    sleep 10
  done
  auto=$(sed -n 's/^--- adb starting (pid \([0-9][0-9]*\)) ---$/\1/p' "$RUN/device/adb-autostart.log" 2>/dev/null | tail -n 1)
  if [ -n "$auto" ] && [ "$(listeners "$ADB_PORT")" = "$auto" ] && ! grep -q "^$auto${TAB}" "$OWNED"; then
    record "$auto" server   # started by one of our own client calls, proved by our own log
  fi
  for s in $(role server); do
    owned_alive "$s" || continue
    if [ "$(listeners "$ADB_PORT")" = "$s" ]; then
      adbp kill-server > "$RUN/device/kill-server.out" 2>&1 || true
      sleep 2
    fi
    owned_alive "$s" && kill -s TERM "$s" 2>/dev/null || true
  done
  for port in "$ADB_PORT" "$CONSOLE" "$ADBT"; do
    for l in $(listeners "$port"); do
      owned_alive "$l" || printf 'port %s: a listener that is not ours, left alone\n' "$port" >> "$RUN/device/cleanup.txt"
    done
  done
}
# device.sh up: UP_DONE=0; trap '[ "$UP_DONE" = 1 ] || down' EXIT; trap 'exit 130' INT TERM;
# pick_pair; . pair.env; start_server; start_emulator "${GPU:-host}"; own_console; boot; identity;
# VERIFIED and SERIAL_IN_USE written to state.env; UP_DONE=1. Each failing step exits non-zero.
```

### A.3 Build ids

```sh
VER=$(sed -n 's/^version = "\([0-9][0-9.]*\)"$/\1/p' "$SIM/crates/sim-core/Cargo.toml" | head -n 1)
RE="sim-core/$(printf '%s' "$VER" | sed 's/[.]/[.]/g')[+][0-9a-f]{16}"
ids() { LC_ALL=C grep -aoE "$RE" "$1" | sort -u; }
```

### A.4 `game/data_folder.gd`

```gdscript
# Where a file of the project folder lies on disk, for the game's own reads and for the bridge (T-2326). On a
# computer: where the project folder is, as Godot's globalize_path gives it, as before. An Android app has no
# project folder on disk: adb copies the project's files into the app's private folder, where user://project/
# stands for driving-simulator/ and so user://project/game/ for res://.
extends RefCounted

const ANDROID_FOLDER := "user://project"


## The path on disk of `p`, a res:// path of a file in the project folder: res://../data/…, res://../local/… or a
## check's own copy under res://tests/. Any other path comes back as globalize_path gives it.
static func path(p: String) -> String:
	if not OS.has_feature("android") or not p.begins_with("res://"):
		return ProjectSettings.globalize_path(p)
	var folder := ProjectSettings.globalize_path(ANDROID_FOLDER).path_join("game")
	return folder.path_join(p.trim_prefix("res://")).simplify_path()
```

### A.5 `game/local_home.gd`: the Android branch

The lines `:1-22` stay. `inside()` and `outside()` each begin with the Android branch shown here, and their computer lines follow it unchanged.

```gdscript
const DataFolder := preload("res://data_folder.gd")
## The checks exported for Android, by their presets' custom features (game/export_presets.cfg).
const ANDROID_CHECKS: Array[String] = ["android_paths", "android_smoke", "android_district", "android_drawing"]
## A file every start reads, which adb must have copied into the app's folder.
const STAGED := "res://../data/modes/modes.csv"
## An Android app's private storage: /data/data/<app> or /data/user/<n>/<app>.
const APP_ROOT := "^/data/(data|user/[0-9]+)/[A-Za-z][A-Za-z0-9_]*(\\.[A-Za-z][A-Za-z0-9_]*)+$"

# first lines of inside():
	if OS.has_feature("android"):
		return android_refusal(_features(), folders(), FileAccess.file_exists(DataFolder.path(STAGED))) == ""
# first lines of outside():
	if OS.has_feature("android"):
		return android_refusal(_features(), folders(), FileAccess.file_exists(DataFolder.path(STAGED)))


## Why an Android run may not count as a check: "" when it is one of the exported checks, Godot's four folders (in
## the order folders() gives them) lie in one app's private storage, and the project's files are staged; else the
## first condition that failed. Pure, so tests/paths.gd tries it on made-up cases.
static func android_refusal(features: Array[String], dirs: Array[String], staged: bool) -> String:
	if not ANDROID_CHECKS.any(func(f: String) -> bool: return features.has(f)):
		return "not one of the checks exported for Android"
	if dirs.size() != 4:
		return "expected Godot's four folders, got %d" % dirs.size()
	var root := dirs[3].get_base_dir()
	if RegEx.create_from_string(APP_ROOT).search(root) == null \
			or not dirs.all(func(d: String) -> bool: return d.begins_with(root + "/")):
		return "Godot's folders are not all in one app's private storage: %s" % [dirs]
	if not staged:
		return "the project's files are not staged in " + DataFolder.path("res://../")
	return ""


static func _features() -> Array[String]:
	var found: Array[String] = []
	for f in ANDROID_CHECKS:
		if OS.has_feature(f):
			found.append(f)
	return found
```

On Android, Godot's folders are the user-data folder plus `/config`, the user-data folder itself, the cache and the user-data folder (`os_android.cpp:857-859`, `:501-503`, `:758-769`, `:741-752`). All four lie under one `/data/…/<app>/`.

### A.6 Staging

```sh
env COPYFILE_DISABLE=1 tar --no-mac-metadata --no-xattrs --format ustar --exclude '*@*' -C "$INPUTS/project" -cf - data local game \
  | dev exec-in "run-as $PKG sh -c 'mkdir -p files/project && tar -xf - -C files/project'"
```

The device command is one quoted string, so the device's shell parses it whole. A failed `tar` on either side shows in the next stage check.

## Sources outside the repository, read for this plan

**Godot `4.7.2-stable`:**
- `platform/android/export/export_plugin.cpp`: `:305`, `:349-352`, `:470-488`, `:927-984`, `:2735-2770`, `:2824-2826`, `:3040-3153`, `:3148-3153`, `:3395`;
- `export_plugin.h:47-55`;
- `platform/android/export/export.cpp`: `:58`, `:61`, `:79`, `:91`;
- `platform/android/os_android.cpp`: `:501-503`, `:741-752`, `:758-769`, `:857-859`;
- `platform/android/java/app/src/main/AndroidManifest.xml:32-53`.

**AOSP `packages/modules/adb`, main:**
- `client/main.cpp`: `:65`, `:119-121`, `:129-132`, `:142-150`;
- `adb_utils.cpp:322-325`, and its `$HOME/.android` rule;
- `client/commandline.cpp`: `:1577-1581`, `:1665-1677`, `:1717-1723`;
- `client/transport_emulator.cpp`: `:47-52`, `:54-63`, `:75-77`, `:135-150`, `:143`, `:166-172`;
- `client/mdns_utils.cpp:77-78`;
- `adb_mdns.cpp:51-61`;
- `adb.cpp`: `:1361`, `:1368`, `:1522-1533`;
- `client/console.cpp`, on android15-qpr2-s8-release, as the review cited.

**The emulator:**
- `platform/external/qemu`, emu-master-dev: `AdbHostServer_unittest.cpp:55-74`.
- The installed adb 37.0.0, its `--help` environment section.

**developer.android.com:**
- "Configure hardware acceleration": the `-gpu` modes (`host` with MoltenVK, `software` as the recommended software mode) and the deprecations (`guest`, `swiftshader_indirect`, `swangle_indirect` since 36.4.9);
- "Start the emulator from the command line": the port range 5554-5682, and `-partition-size`;
- the 16 KB page-size guide.

**Indexes and releases, read on 2026-12-13:**
- `dl.google.com/android/repository/repository2-3.xml`;
- `…/sys-img/google_apis/sys-img2-3.xml`;
- the Godot 4.7.2 release assets;
- the Adoptium API;
- `static.rust-lang.org/dist/channel-rust-1.98.1.toml`.

**The lane's tools, outside the repository:**
- `~/.local/state/awsmdb-sim-extra/bin/snap.sh`, SHA-256 first 16 hex 3cdbad4779d652aa;
- `~/.local/state/awsmdb-sim-extra/bin/base-minus.sh`, SHA-256 first 16 hex 2f6582f0ee5bd71d.

## Repository files cited (first 16 hex of SHA-256)

Hashed again just before this handoff, from the repository root; 65 files.

```text
c6c485c020233ca0  AGENTS.md
c6e2128a71fffb4f  flake.nix
ebcfc0f8c055d365  .cargo/config.toml
4baf46f3a3a74a04  project/tasks/T-2326.md
61afcb6407fcf292  project/work/T-2326.md
c630f526fbf98d3d  project/decisions/D-0166.md
583c99213a940493  project/tasks/T-2113.md
d53546267bbf31fe  project/tasks/T-2294.md
53b3d5727a968047  project/areas.yaml
d45133b703adc734  project/reviews/T-2151/baseline/baseline.py
88a99925dccfe88d  project/reviews/T-2326/plan-2.answer.json
f72b8af16f5968b9  project-tracker/packages/core/src/external.ts
c327dc42b1e7d018  project-tracker/packages/core/src/git.ts
45d360bf3a92faf1  project-tracker/packages/core/src/docshape.ts
ad70ce89735f7952  project-tracker/bin/external-review-round
993573035a6ab2ae  docs/tooling/documentation-rules.md
9c6c4287d918630a  docs/tooling/reviews.md
e4c9d4ad6936a351  docs/tooling/workflow.md
8d340d15bfc1dc7e  docs/driving-simulator/modules.md
d423c6f88957012a  docs/driving-simulator/system-model.md
0a86f2678d44acb9  docs/driving-simulator/README.md
c12f5cc557af2e6e  docs/driving-simulator/sim-game/README.md
462bad35431dcb74  docs/driving-simulator/sim-game/checks.md
2bce22ea52e761f2  docs/driving-simulator/sim-game/drive.md
61ce258ae302c7d4  docs/driving-simulator/sim-game/settings.md
f1f34435936a7f82  docs/driving-simulator/sim-game/controls.md
62498e80b0777bc7  driving-simulator/README.md
ebfb3de7fd235d0c  driving-simulator/run.sh
997850757c9cdf67  driving-simulator/.gitignore
e6bd34d71d859b97  driving-simulator/Cargo.toml
1d4c39c35a289de0  driving-simulator/Cargo.lock
5c64a2e5cbcc99b6  driving-simulator/development-plan.md
ba28cab4853d7801  driving-simulator/reports/Driving simulator audience and architecture.md
6e8f3e8dbf3788c3  driving-simulator/docs/architecture.md
c01890caaa1d3b14  driving-simulator/game/project.godot
f877aa25933df47f  driving-simulator/game/driving_simulator.gdextension
0dff52984d2aa5d0  driving-simulator/game/local_home.gd
13f9677899b5295c  driving-simulator/game/main.gd
d954464edfcfbf30  driving-simulator/game/modes.gd
8a82d8077f1d68e8  driving-simulator/game/texts.gd
280163c7a42efb26  driving-simulator/game/settings.gd
534a6a315070a5cb  driving-simulator/game/controls.gd
ae326954f2b49a50  driving-simulator/game/tests/smoke.gd
1d111c229a078a76  driving-simulator/game/tests/drawing.gd
3eeebb0e2b1062bf  driving-simulator/game/tests/paths.gd
9b2cb095e90f9418  driving-simulator/game/tests/district.gd
19c9aa0af90b3f01  driving-simulator/game/tests/instruments.gd
5a62a373fef7d423  driving-simulator/game/tests/picture_output.gd
f8d0a984c5aa789b  driving-simulator/crates/godot-bridge/src/lib.rs
90234d6f9ae3358d  driving-simulator/crates/sim-core/Cargo.toml
9712426fc0e0465d  driving-simulator/crates/sim-core/build.rs
b230bcb72349bcbf  driving-simulator/crates/sim-core/src/snapshot.rs
bfef682dd824b23e  driving-simulator/crates/sim-server/src/bin/sim-headless.rs
73d6cdf27ebd06dc  driving-simulator/crates/sim-server/src/scenario.rs
8f4cb072d3c2b7c8  driving-simulator/data/scenarios/district-contact.toml
e9ce8b8f8a4014e3  driving-simulator/data/scenarios/district-red-light.toml
616295cac8f6ee53  driving-simulator/data/scenarios/district-route-clean.toml
fb7aef47d464f11c  driving-simulator/data/scenarios/district-route-traffic-clean.toml
486c4856edf12312  driving-simulator/data/exercises/district.toml
c955e1c75c8d6ba5  driving-simulator/data/modes/modes.csv
5c9afb909d2ceab9  driving-simulator/local/godot-home/Library/Application Support/Godot/editor_settings-4.7.tres   (git-ignored)
1160061c9fa80a6d  docs/tooling/tracker/docs-lint.md
023bcc9a979d9bf6  .claude/skills/track-external-review/SKILL.md
f780b26b0c6c80a8  driving-simulator/data/scenarios/manual-stall.toml
f3a73a47ab4b62a0  driving-simulator/data/scenarios/district-kerb.toml
```
