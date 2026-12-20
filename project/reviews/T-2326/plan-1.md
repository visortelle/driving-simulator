# T-2326 plan 1: the game, its bridge and the recorded drives on Google's Android Emulator (arm64), with a separate Rust 1.98.1 toolchain, an outside Godot home and one data-folder seam

Planned on 2026-12-13 with reads only. Nothing was installed, built or written. Every repository file:line below comes from a read made in this session, and the SHA-256 prefixes are listed at the end. The Godot citations are to the `4.7.2-stable` tag of `godotengine/godot`.

## 1. Still needed, and the scope

**Verdict: still needed. Nothing has been delivered, and nothing has overtaken it.**

D-0166 was decided on 2026-12-13 (`project/decisions/D-0166.md:15`, `:107-108`): measure now "on an Android emulator of Claude's choice", with real phones after the first milestone. The task was filed the same day with Google's emulator and an arm64 Google APIs image (`project/work/T-2326.md:6`).

Nothing for Android exists yet:
- `game/driving_simulator.gdextension:10-13` lists only `macos.debug` and `macos.release`.
- `game/` has no `export_presets.cfg`.
- There is no JDK. `/usr/libexec/java_home` finds none, and nothing is under `/Library/Java/JavaVirtualMachines`.
- There is no AVD and no export template.
- The git-ignored editor settings Godot uses for the Mac checks have an empty Java path (`local/godot-home/Library/Application Support/Godot/editor_settings-4.7.tres:314`). An export from them is refused, because `export_plugin.cpp:3048-3052` requires a Java SDK path.

**In scope:**
- One arm64 debug export of the game with the bridge cross-compiled. It is installed and run on Google's Android Emulator, image `system-images;android-34;google_apis;arm64-v8a` r14, accelerated by Hypervisor.Framework.
- The smoke scene on that emulator, plus the game's menu screen.
- The 38 recorded drives (`data/scenarios`, 86,725 ticks, recounted today) run on the emulator by a cross-built `sim-headless`. Their fingerprints are compared with the Mac's.
- Frame times on the emulator, labelled as not phone numbers.
- The platforms page and the Android guide.

**Out of scope:**
- Real phones, the iPhone, the iPad, Windows, the web, store accounts and buying devices (`project/tasks/T-2326.md:67`; T-2113 after the first milestone).
- Release builds and release signing.
- Packing the data into the APK. That is a later need for phones.
- The Gradle build. It is a fall-back only, and only with a go (section 5).
- Building a fall-back bridge. One is only written down, and only if gdext fails.
- An x86_64 image.

**Acceptance mapped to the checks** (`project/tasks/T-2326.md:61-63`):

| # | Acceptance | Covered by |
|---|---|---|
| A1 | Export, install, start, smoke | Section 4.1, or the blocker list (section 5) |
| A2 | The same fingerprints, or the first tick that differs | Section 4.2 |
| A3 | Tools, versions, disk use, reproduction and frame times | Sections 2 and 4.3, written on the new platforms page |

## 2. The setup

The machine today: an Apple M4 Pro with 24 GiB and macOS 26.5.2. `df -g /` shows 39 GB free.

The folders:
- `T=~/.local/share/driving-simulator/tools`. The README already keeps Godot there (`driving-simulator/README.md:49`; `.gitignore:29-30`).
- `EVID=~/.local/state/awsmdb-sim-extra/codex/T-2326`.

### Tools

None of these goes into the nix flake. D-0166's Boundaries bind "the build tools each platform needs outside the development shell (Xcode, the Android tools)" (`project/decisions/D-0166.md:30-33`).

| Tool | Version | Folder (outside the repo) | Download | Disk | Flake or manual |
|---|---|---|---|---|---|
| Godot editor | 4.7.2 stable, official | `$T/godot-4.7.2/Godot.app`, launched by `$T/godot` | already there | 337 MB | manual (README:49) |
| Godot export templates, Android files only | 4.7.2 stable | `$GH/Library/Application Support/Godot/export_templates/4.7.2.stable/` (`android_debug.apk`, `android_release.apk`, `version.txt`) | `Godot_v4.7.2-stable_export_templates.tpz`, 1,281,349,702 B (GitHub release; checked against `SHA512-SUMS.txt`); deleted after extracting | measured; estimated 0.2-0.5 GB | manual |
| JDK | Eclipse Temurin 17.0.21.1+2, macOS aarch64. Godot 4.7.2's `config.gradle:14` asks for Java 17, and `apksigner`, `keytool`, `sdkmanager` and `avdmanager` need it. | `$T/jdk-17.0.21.1+2` (JAVA_HOME `…/Contents/Home`) | 186,220,273 B (Adoptium API, `OpenJDK17U-jdk_aarch64_mac_hotspot_17.0.21.1_2.tar.gz`); checked against Adoptium's SHA-256 | measured; estimated 0.3 GB | manual |
| Android SDK, reused read-only | Homebrew cask `android-commandlinetools` 15859902. Revisions from `source.properties` today: cmdline-tools 22.0, platform-tools 37.0.0, build-tools 35.0.0 (and 34.0.0), emulator 36.5.11, ndk 26.1.10909125 (r26b), system image android-34 google_apis arm64-v8a r14. Licences are already accepted. | `/opt/homebrew/share/android-commandlinetools` | 0 | 0 new. In use today: 173M cmdline-tools, 38M platform-tools, 374M build-tools, 1.1G emulator, 3.0G NDK, 4.2G image. | manual |
| AVD `ds-api34-arm64` | as above | `$T/android/home/avd` (`ANDROID_USER_HOME=$T/android/home`, so `~/.android` is not used) | 0 | grows to at most 6 GB (`-partition-size 6144`); measured | manual |
| Rust for Android | rustup 1.29.0, the existing `~/.cargo/bin/rustup`, with its own `RUSTUP_HOME`. Toolchain 1.98.1 (`rustc 1.98.1 (48a229cea 2026-09-01)`, channel date 2026-09-03), profile minimal, target `aarch64-linux-android`. | `$T/rustup` | 117,060,940 B: rustc 48,951,152; cargo 8,898,152; rust-std darwin 29,763,340; rust-std android 29,448,296 | measured; estimated 0.6 GB | manual |
| Build output | — | `driving-simulator/target/rustup/`, git-ignored by `target/` (`.gitignore:6`) | crates from the existing registry | estimated 2-4 GB | — |
| Evidence | — | `$EVID` | — | about 1 GB or less | — |

Totals:
- About 1.59 GB downloaded.
- About 6-13 GB more disk once settled, plus 1.28 GB while the templates are unpacked.

Stop rule: before each heavy step (templates, builds, exports, emulator), `df -g /` must show at least 20 GB free. If it doesn't, stop and report.

### Why reuse the Homebrew SDK

- Every package the export and the emulator need is there, and the licences are accepted.
- A dedicated SDK would cost about 3.1 GB of downloads and about 9-10 GB more disk on a machine where other lanes' builds move free disk by gigabytes.
- Nothing is written into the Homebrew SDK. AVDs, adb keys and emulator settings go under `$T/android/home`.

To reproduce on a fresh machine, the page gives this route (not run now). It installs the same package ids into `$T/android-sdk`:

```
sdkmanager --sdk_root=$T/android-sdk "platform-tools" "build-tools;35.0.0" "emulator" "ndk;26.1.10909125" "system-images;android-34;google_apis;arm64-v8a"
```

Download sizes from Google's repository index, read today:

| Package | Revision | Download |
|---|---|---|
| platform-tools | 37.0.3 | 16.6 MB |
| build-tools | 35.0.0 | 76.9 MB |
| emulator | 37.3.10 (arm64) | 420.6 MB |
| NDK | r26b | 985.1 MB |
| system image | r14 | 1,610.4 MB |

That route downloads about 3.1 GB. sdkmanager serves only the newest emulator and platform-tools, so those two cannot be reproduced at the revisions used here. The page says so. The other three are still served at the same revisions.

### Why a second Rust toolchain

- The flake's compiler is nixpkgs' `pkgs.rustc` (`flake.nix:86`), which has no Android standard library. The flake also sets `RUSTC_WRAPPER=sccache` (`flake.nix:68-69`).
- Switching the flake's Rust would change every project's compiler. It would also change the simulator's build id on the Mac, because `crates/sim-core/build.rs:15-17` hashes `rustc -V`.
- The same comment says the id ignores the machine "so a build for a phone made by the same compiler keeps the id". That is exactly the like-for-like pair this task needs: a rustup build for the Mac and a rustup build for Android, with one build id.
- I was told the nix `rustc -V` ends in "(built from a source tarball)", which a rustup build does not print. I have not checked this myself, so the builder records both strings, and the build ids are expected to differ.
- `driving-simulator/README.md:56` ("Rust runs only through the repository's nix shell") gets "except the Android cross-build" and a link.
- Rejected:
  - `-Zbuild-std` with the nix compiler: nightly-only features, and rust-src is not in the shell.
  - Mixing a rustup Android std with the nix rustc: crate metadata does not match.
  - A nix cross toolchain: it changes the flake, which D-0166 keeps out.

### Environment for every step

```
T=~/.local/share/driving-simulator/tools; EVID=~/.local/state/awsmdb-sim-extra/codex/T-2326
export JAVA_HOME=$T/jdk-17.0.21.1+2/Contents/Home
export ANDROID_HOME=/opt/homebrew/share/android-commandlinetools ANDROID_SDK_ROOT=$ANDROID_HOME
export ANDROID_USER_HOME=$T/android/home
GH=$T/android/godot-home            # Godot's HOME for exports: editor settings, templates, the debug keystore
export RUSTUP_HOME=$T/rustup; TC=$RUSTUP_HOME/toolchains/1.98.1-aarch64-apple-darwin
NDK=$ANDROID_HOME/ndk/26.1.10909125; BT=$ANDROID_HOME/build-tools/35.0.0; ADB=$ANDROID_HOME/platform-tools/adb
PKG=com.example.drivingsimulator
```

### Setup steps (the session runs them; network, writes outside the repo)

1. **Pre-flight.**
   - `df -g /` and `pmset -g batt`. The Mac must be on the charger.
   - `caffeinate -dims` for the whole run.
   - `pgrep -fl "cargo|nextest|verify|qemu|adb"` must show nothing heavy running.
   - Copy each SDK package's `source.properties` revision into `$EVID/setup/sdk.txt`.
2. **JDK.**
   - Download it, check its SHA-256 against the Adoptium API's checksum, and unpack it into `$T`.
   - Delete the tarball.
   - Save `"$JAVA_HOME/bin/java" -version` to `setup/java.txt`.
3. **Templates.**
   - Download the `.tpz` and `SHA512-SUMS.txt`, and check the `.tpz` line with `shasum -a 512 -c`.
   - Unpack only the three Android files: `unzip -j … templates/android_debug.apk templates/android_release.apk templates/version.txt -d "$GH/Library/Application Support/Godot/export_templates/4.7.2.stable/"`.
   - `version.txt` must read `4.7.2.stable`.
   - Delete the `.tpz`.
4. **Rust.**
   - Install: `~/.cargo/bin/rustup toolchain install 1.98.1 --profile minimal --target aarch64-linux-android --no-self-update`, with RUSTUP_HOME set as above.
   - Record `$TC/bin/rustc -V` and `nix develop .. --command rustc -V` in `setup/rustc.txt`.
5. **Crates for offline builds.** In `driving-simulator/`, run `env -u RUSTC_WRAPPER RUSTC=$TC/bin/rustc $TC/bin/cargo fetch --locked`. The lock has no `cc`, `bindgen` or `clang-sys`: the godot crates are 0.5.5 with the prebuilt API (`Cargo.lock:120-121`, `:169-243`), so `CLANG_PATH` is not needed.
6. **AVD.**
   - `avdmanager create avd -n ds-api34-arm64 -k "system-images;android-34;google_apis;arm64-v8a" -d pixel_7`. Use `medium_phone` if `avdmanager list device -c` lacks `pixel_7`.
   - Save `emulator -accel-check` to `setup/accel.txt`.
   - Cmdline-tools 22.0 also ships the new native `android` CLI. Use it only if `avdmanager` fails, and record that it was used.
7. **Disk.** Save `du -sh` of every new folder, and `df -g /` before and after, to `setup/disk.txt`.

## 3. The build

### 3.1 Code changes

Every change is in the game's folder. No Rust file, manifest or lock file changes.

- **New `game/data_folder.gd`**, about 15 lines in the shape of `local_home.gd`: `extends RefCounted`, preloaded as a const.
  - It holds `static func path(p: String) -> String`.
  - On Android (`OS.has_feature("android")`), a `res://../X` path becomes `OS.get_user_data_dir().path_join(X)`.
  - Everywhere else it returns `ProjectSettings.globalize_path(p)`, which is exactly today's call, so the Mac is unchanged.

  Why the seam is needed:
  - In an Android template the resource dir is `"/"` (`os_android.cpp:471-477`), and it is chopped to `""` (`project_settings.cpp:678-684`). So `globalize_path("res://../data/x")` gives the relative `../data/x` (`project_settings.cpp:266-271`).
  - Godot's Android file access resolves relative paths against the resource dir (`StorageScope.kt`, `identifyStorageScope`). The bridge's `std::fs` (`crates/godot-bridge/src/lib.rs:205-233`, `:964`, `:989`, `:1185-1191`) resolves them against the process folder. Neither finds `data/`.
  - `user://` is the app's `getFilesDir()` (`os_android.cpp:741-752`; `GodotIO.java:162-163`). It is a real absolute path that both the bridge and Godot's file access can read.
- **16 call sites change** from `ProjectSettings.globalize_path(` to `DataFolder.path(`, and the same path argument is kept:
  - `main.gd:82`, `:84`, `:232` (two calls), `:236`, `:875`, `:913`, `:1014`
  - `modes.gd:13`, `:15`
  - `texts.gd:26`, `:28`
  - `settings.gd:159`
  - `controls.gd:279`
  - `tests/smoke.gd:65`, `:66`

  These are left alone:
  - `user://` and absolute paths: `main.gd:475`, `:480`, `settings.gd:53`.
  - The picture run's `main.gd:1179`.
- **`game/local_home.gd:15-17`.** `inside()` returns true on Android, with a one-line comment: an Android app's folders are its own. Today it would refuse, since the app folder is never under `res://../local` (`smoke.gd:22-25` and `drawing.gd:22-25` call it first).
- **`game/project.godot`** gets three lines:
  - `run/main_scene.android_smoke="res://tests/smoke.tscn"` and `run/main_scene.android_drawing="res://tests/drawing.tscn"` under `[application]`, next to `:10`.
  - `textures/vram_compression/import_etc2_astc=true` under `[rendering]` (`:22-25`). Android export is refused without it (`export_plugin.cpp:3148-3153`). The game imports no textures, so the Mac import does not change.

  The overrides are needed because the official 4.7.2 templates take no scene on the command line:
  - `disable_path_overrides` defaults to True (`SConstruct:272-278`, `:1101-1102`).
  - The 4.7 build script passes no override (godot-build-scripts, branch 4.7, `build-android/build.sh:10`, `:92-95`).
  - So a scene argument aborts (`main.cpp:4090-4111`), and so does `--path` (`main.cpp:1768-1786`).
  - Intent extras are stripped for the exported launcher (`GodotActivity.kt:96-121`).
  - A custom feature in the export preset does reach the exported game (`feature_tags.rst` 4.7, `:153-186`). `main.cpp:4336` reads the main scene with `GLOBAL_GET`, which applies overrides (`project_settings.h:265`).
- **`game/driving_simulator.gdextension`** gets one line: `android.debug.arm64 = "res://../target/rustup/aarch64-linux-android/debug/libgodot_bridge.so"`. This is the key the godot-rust book gives for `aarch64-linux-android`.
  - On the device the path does not exist. `os_android.cpp:220-228` then opens it by file name, and the export stores it at `lib/arm64-v8a/` (`export_plugin.cpp:799-831`).
- **New `game/export_presets.cfg`, tracked.**
  - Three presets: `Android` (the game, `runnable=true`), `Android smoke` (`custom_features="android_smoke"`) and `Android drawing` (`custom_features="android_drawing"`, `command_line/extra_args="--print-fps -- --fps=60"`).
  - All three: `gradle_build/use_gradle_build=false`, only `architectures/arm64-v8a=true`, `package/unique_name="com.example.drivingsimulator"`, `package/signed=true`, and `export_filter="all_resources"`.
  - No `export_path`, so no home path is tracked, and no keystore line. Godot keeps its secret options in `.godot/export_credentials.cfg`, which `.gitignore:13` ignores.
  - If Godot rewrites the file on the first export, the committed form is Godot's, after the scan in 3.4.
- **`driving-simulator/.gitignore`** gets four guard lines under `:10-14`: `*.apk`, `*.aab`, `*.keystore`, `*.jks`.
- **`.uid` file.** Godot adds `data_folder.gd.uid` on import, as for every script (README:205-208). It is committed with the script.

### 3.2 Cross-compiling (Codex; no nix, no network)

```
cd driving-simulator
export CARGO_TARGET_DIR=$PWD/target/rustup        # keeps nix's target/debug untouched
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$NDK/toolchains/llvm/prebuilt/darwin-x86_64/bin/aarch64-linux-android29-clang
export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"   # r26b has no 16 KB default
R="env -u RUSTC_WRAPPER -u RUSTFLAGS -u CARGO_ENCODED_RUSTFLAGS RUSTC=$TC/bin/rustc $TC/bin/cargo"
$R build --locked --offline --target aarch64-linux-android -p godot-bridge                 > $EVID/build/bridge-android.log 2>&1
$R build --locked --offline --target aarch64-linux-android -p sim-server --bin sim-headless > $EVID/build/headless-android.log 2>&1
$R build --locked --offline --target aarch64-apple-darwin  -p sim-server --bin sim-headless > $EVID/build/headless-mac-rustup.log 2>&1
```

Notes on the build:
- The NDK's clang is a universal binary (x86_64 and arm64; checked with `file` today).
- `aarch64-linux-android29-clang` matches Godot's Vulkan minimum of SDK 29 (`export_plugin.cpp:304`).
- `godot-bridge` is a cdylib (`crates/godot-bridge/Cargo.toml:10-11`).

Checks, saved in `build/`:
- `llvm-readelf -lW libgodot_bridge.so`: every LOAD has Align 0x4000.
- `llvm-readelf -d`: the NEEDED list.
- `llvm-nm -D --defined-only`: holds `gdext_rust_init`, the entry symbol (`.gdextension:6`).
- `strings | grep 'sim-core/0.0.0+'` on both rustup `sim-headless` builds: one build id, and it is not the nix one (`snapshot.rs:25-30`).

### 3.3 The Mac-side prerequisites (the session; nix)

- `./run.sh --headless --quit-after 1` (`run.sh:20`, `:22-23`, `:28-31`, `:44`). This builds nix's `target/debug/libgodot_bridge.dylib` (the editor loads it) and the district pack `local/worlds/district.network`, and imports the project.
- `nix develop .. --command cargo build --manifest-path Cargo.toml --bin sim-headless` gives R0's binary.

### 3.4 Export (Codex, with `--add-dir $GH`; the session if the sandbox refuses Godot or Java)

```
G=$T/godot; mkdir -p $EVID/export/apk
HOME=$GH $G --headless --path game --import
for pair in "Android:game" "Android smoke:smoke" "Android drawing:drawing"; do
  HOME=$GH $G --headless --path game --log-file $EVID/export/${pair#*:}.log --export-debug "${pair%%:*}" $EVID/export/apk/${pair#*:}.apk
done
```

A fresh `$GH` gets new editor settings: Godot's Java path defaults to `JAVA_HOME` and its SDK path to `ANDROID_HOME`. Check that `$GH/Library/Application Support/Godot/editor_settings-4.7.tres` shows both. If not, set them in that outside file and record it.

Godot makes the debug keystore with keytool at start-up and on Android settings changes (`export_plugin.cpp:927-984`, `:4500`). It lands at `$GH/Library/Application Support/Godot/keystores/debug.keystore`, outside the repo, under Godot's built-in debug user and password (`export_plugin.h:54-55`; a public debug default, never a release key). Only the variable names `GODOT_ANDROID_KEYSTORE_DEBUG_PATH`, `GODOT_ANDROID_KEYSTORE_DEBUG_USER` and `GODOT_ANDROID_KEYSTORE_DEBUG_PASSWORD` (`export_plugin.h:47-49`) appear on the page.

APK checks, saved in `export/`:
- `$BT/zipalign -c -P 16 -v 4`: Godot aligns stored `.so` files at 16 KB (`export_plugin.cpp:4376-4434`).
- `$BT/aapt2 dump badging`: package, SDK levels, native code arm64-v8a.
- `aapt2 dump xmltree --file AndroidManifest.xml`: `debuggable`.
- `apksigner verify --print-certs`.
- `sha256` of each APK.
- Scan: `grep -nE 'keystore/[a-z_]+=".+"|password|/Users/|\.local/' game/export_presets.cfg` must print nothing.

### 3.5 Install and launch (the session)

Emulator, with its window; host GPU, which is MoltenVK for Vulkan on macOS:

```
$ANDROID_HOME/emulator/emulator -avd ds-api34-arm64 -gpu host -no-snapshot -no-boot-anim -no-audio -memory 4096 -cores 4 -partition-size 6144 > $EVID/device/emulator.log 2>&1 &
$ADB wait-for-device; $ADB shell 'while [ "$(getprop sys.boot_completed)" != 1 ]; do sleep 2; done'
$ADB logcat -G 16M
```

Save device facts to `device/props.txt`: `getprop ro.build.version.sdk ro.product.cpu.abi ro.build.fingerprint`, plus `wm size`, `wm density` and `getconf PAGE_SIZE`.

Install and push the data:

```
$ADB install -r $EVID/export/apk/game.apk > $EVID/device/install-game.log 2>&1
$ADB shell run-as $PKG mkdir -p files
tar -C driving-simulator -cf - data local/worlds crates/sim-core/tests/vehicles | $ADB exec-in run-as $PKG tar -xf - -C files
```

The data is 604K of `data/` plus a 16K network.

Launch: `C=$($ADB shell cmd package resolve-activity --brief $PKG | tail -n 1)`, then `$ADB logcat -c; $ADB shell am start -W -n "$C"`. The activity is `com.godot.game.GodotAppLauncher`, the exported alias (`AndroidManifest.xml:44-53`).

Each run polls `$ADB logcat -d -s godot` every 2 s, for at most 180 s. Then:
- `adb logcat -d -v threadtime` goes to the run's file;
- `am force-stop $PKG`.

The three APKs share one package and one debug key, so `install -r` keeps the pushed data.

## 4. The checks

### 4.1 The smoke scene, and the game starting (A1)

- **The game** (`game.apk`):
  - Wait 20 s, then `adb exec-out screencap -p > device/menu.png`.
  - Evidence: `device/logcat-game.txt`, with the renderer line.
  - The log must not hold "The simulation library did not load" (`main.gd:198-201`), "Can't open dynamic library" or a crash (`AndroidRuntime`, `DEBUG`).
- **The smoke** (`smoke.apk`):
  - The scene is unchanged apart from the two path calls (`tests/smoke.gd:22-87`). It drives, saves and plays a replay, and takes over.
  - Success line: `SMOKE OK …` read from logcat under the tag `godot`, copied to `device/smoke-line.txt`.
  - Full log: `device/logcat-smoke.txt`.
  - Also: `adb exec-out run-as $PKG cat files/local/replays/smoke.replay > device/smoke.replay`, keeping its bytes and the build id inside them.
- **Other evidence:** `export/*.log`, `device/install-*.log` and `blockers.md`, empty if there are none.

### 4.2 The recorded drives and their fingerprints (A2)

**The mirror.** `project/reviews/T-2326/android/mirror.py` builds `$EVID/mirror/`:
- copies of `data/`, `crates/sim-core/tests/vehicles/` and `local/worlds/`;
- for each drive, cut copies `data/scenarios/<drive>@<t>.toml` at every multiple of 60 below its `ticks`, with only the `ticks =` line changed;
- `drives.sh`, a POSIX sh runner for macOS and toybox.

Why cut copies work, and why they sit in `data/scenarios/`:
- Scenario paths are relative to the scenario file (`scenario.rs:26`, `:30`, `:35`). Some name `starts/…` (`district-contact.toml:8`), so the cuts must sit in that folder.
- `parse` sets no bound on input ticks (`scenario.rs:94-117`).
- `sim-headless` runs exactly `inputs()` (`scenario.rs:174`; `sim-headless.rs:121-150`), then asks for the whole-state hash (`sim-headless.rs:176`). So a cut at `t` prints the full run's state hash at tick `t`.

**The runner.** For each original drive, `drives.sh <binary>` writes:
- `out/<d>.out` with `--check`;
- `out/<d>.err`;
- `out/<d>.code`.

For each cut it appends `<t> <hash>`, from the last line, to `cuts/<d>.hashes`.

**Cost.** Recounted today: 1,432 cut runs and 5,410,680 simulated ticks per side. Every 600 ticks would be 126 runs and 537,000 ticks.
- `replay.rs:301` puts a debug build at "tens of microseconds a tick". At 50 µs a tick that is about 5 minutes. Traffic drives cost more. The longest is `district-route-traffic-clean`, at 17,080 ticks.
- Measure one plain 38-drive pass on each side first, and project from it.
- If the projection exceeds 60 minutes on either side, use 600 ticks for the long drives, plus the bisection below.

**The three runs.**

| Run | Binary | Where |
|---|---|---|
| R0 (the Mac game's compiler) | nix `target/debug/sim-headless` | the mirror, on the Mac; originals only |
| R1 (same compiler as Android) | `target/rustup/aarch64-apple-darwin/debug/sim-headless` | the mirror, on the Mac; originals and cuts |
| A1 (Android) | `target/rustup/aarch64-linux-android/debug/sim-headless` | `/data/local/tmp/ds` on the emulator |

For A1, run `adb push $EVID/mirror /data/local/tmp/ds`, `chmod 755` the binary, then `adb shell 'cd /data/local/tmp/ds && sh drives.sh ./sim-headless'`, and `adb pull` `out/` and `cuts/`.

A sanity run: one drive run from the repo folder gives the same output as from the mirror.

**Comparisons**, by `compare.py`:
- **A1 against R1**: byte-identical `.out` files for all 38 drives (rows `tick,x_m,…` from `sim-headless.rs:120`, `:142`; faults `:159`; finish `:167`; final hash `:176`), identical hash lists and identical exit codes. Otherwise, the first differing line and its tick.
- **R1 against R0**: every line identical except the last one's `state_hash`, where `final_tick` must still match. The hash moves with the build id, as `docs/driving-simulator/modules.md:108-109` describes. A difference in other lines is a finding about the compiler, not about Android. It is written down, not fixed.
- **Bisection**, if a hash list first differs at `t`: make cuts at `t-59 … t-1` on both sides, and write down the exact first tick whose whole-state hash differs. The row compare gives the first rounded-row difference as well.

**Evidence:** `drives/{R0,R1,A1}/out/*`, `drives/{R1,A1}/cuts/*.hashes` (the "two fingerprint lists"), `drives/compare.txt` and `drives/timing.txt`.

**What it proves, and what it does not.**
- The emulator runs arm64 code on the Mac's own CPU. The differences tested are the operating system, the C library and the compiler target. Rapier runs with `enhanced-determinism` and sim-core's maths uses `libm` (`Cargo.toml:28-29`, `:37-38`).
- Phone CPUs are left for T-2113's experiment 5 ("every 60 steps across devices", report `:386`).

### 4.3 Frame times, not phone numbers (A3)

`drawing.apk` runs `tests/drawing.tscn` unchanged. It drives with a frame cap and prints `DRAWING OK n frames per second, worst lag …` (`tests/drawing.gd:1-5`, `:26-29`, `:64-68`).

Godot prints `Project FPS: N (X mspf)` every second (`main.cpp:5115-5135`, `:1975`).

Saved in `frames/`:
- those lines;
- the renderer line from the start-up log;
- the emulator's `-gpu` mode, the screen size and density;
- the machine model and macOS version (no host name).

Expected: about 60, the display's vsync. That number only shows whether the emulator holds 60 on the Mac's GPU, through the emulator's graphics translation. The page says these are not phone numbers.

### 4.4 The Mac stays the same

- **Before the first edit and again after the build** (the session, through `run.sh`): the 21 checks without a screen that `docs/driving-simulator/sim-game/checks.md:76` lists, saved in `mac-before/` and `mac-after/`. Compare their OK lines; timing numbers may vary.
- **After** (the session, with a window): the picture run, as T-2087 ran it.
- **R0 with `--check`, before and after**: identical output, since no Rust file changes.
- `git diff --stat` touches nothing under `crates/`, `data/`, `Cargo.toml`, `Cargo.lock`, `run.sh` or `flake.*`.

## 5. Fall-backs

No blocker is worked around silently. Each one goes into `$EVID/blockers.md` and onto the Android guide: what failed, the exact message and log, what was tried, and the fall-back chosen. D-0166's fall-back is another bridge that speaks the same messages (`project/decisions/D-0166.md:35-36`; plan `development-plan.md:122-123`; report `:191`, a C++ bridge).

| Blocker | First responses, all inside this task | Fall-back if it holds |
|---|---|---|
| gdext fails to load or start: a dlopen error, a missing symbol, or a panic at init | Read the logcat message. Check NEEDED, `gdext_rust_init` and LOAD alignment. Try a release build and an explicit `-Wl,-soname,libgodot_bridge.so`. No Rust code changes. | Written down: Android gets another bridge over the same messages, a C++ GDExtension calling a C interface of `sim-server`. Not built here; proposed as a follow-up for the owner. The fingerprint check (4.2) needs no gdext, so it still runs. |
| The export fails | Read Godot's configuration errors in the export log (`export_plugin.cpp:3040-3153`): templates, Java, SDK, apksigner, ETC2/ASTC, the library key. | The Gradle build (`gradle_build/use_gradle_build=true`) needs `android_source.zip` unpacked into `game/android/`, about 1-2 GB of Gradle downloads, and a new `.gitignore` line. It is used only with the plan reviewer's or coordinator's go. Otherwise it is a blocker. |
| The renderer fails | Godot falls back from Vulkan to OpenGL ES 3 by itself (`main.cpp:2396-2398`; mobile renderer by default, `:2492`, `:2648`). Then try emulator `-gpu swangle`, then `-gpu software`. Then try `--rendering-method gl_compatibility --rendering-driver opengl3` in the preset's arguments, which templates accept (`main.cpp:1323-1339`). | Written down as "the emulator's graphics on this Mac". Real phones decide later. |
| `run-as` refused (APK not debuggable) | Check `debuggable` in the manifest dump. | `adb root` (Google APIs images allow it), push, then `chown` the files to the app. |
| Main-scene override ignored | Check `_custom_features` in the exported `project.binary`. | A user argument after `--` (allowed in templates, `main.cpp:2069-2070`), read by `main.gd`. This is a game-script change, so it needs the reviewer's go. |
| Smoke fails on timing only (for example, replay tick above 90) | Read which assertion failed (`smoke.gd:54-81`). Look at the emulator's speed. | Recorded as timing, not as a bridge failure. Proven by the drawing run and the game. |

## 6. Who builds

**Codex** (gpt-6.3-astra at max, sandboxed):
- It can write the repository and the dirs given with `--add-dir`.
- Give it `--add-dir $EVID` and `$GH`, plus `~/.cargo` only if the offline cargo build is refused a lock-file write.
- It cannot write under `.git/` or open a window, may be refused process listing, and is given no network.

**The session** (Claude, unsandboxed) does every step that needs the network, nix, a window, the emulator or adb, plus every tracker write.

| Step | Who |
|---|---|
| S0. Pre-flight, the review-base snapshot at the claim, the `build` verdict logged, `mac-before/` | session |
| S1. Installs (section 2), `cargo fetch`, the AVD, `track docs new docs/driving-simulator/sim-platforms/README.md "…" --type capability` and `…/android.md "…" --type guide` | session |
| S2. `./run.sh` prerequisites and the nix `sim-headless` (3.3) | session |
| C1. Code (3.1); tools `project/reviews/T-2326/android/{mirror.py,drives.sh,compare.py}` (as `project/reviews/T-2151/baseline/baseline.py` was); rustup builds (3.2); exports (3.4); mirror; R0 and R1 runs | Codex. If the sandbox refuses Godot, Java or cargo, the session runs the same command and logs it. |
| S3. `mac-after/`, the picture run, the emulator, installs, game, smoke, drawing (4.1, 4.3); A1 (4.2); `compare.py`; bisection runs | session |
| C2. Pages and handoff draft from `$EVID` (section 9) | Codex |
| S4. `track docs touch`, `track build`, `track check`, docs lint, `track log --kind done`, `status=review`, external review | session |

That is two Codex builder runs before the external rounds. Nobody commits. One commit by the owner follows the same-commit rule (`AGENTS.md:66`).

## 7. Boundaries (D-0098)

**What it touches:**
- In the game, the sim-game area (`project/areas.yaml:682-690`): `project.godot` (3 lines), `driving_simulator.gdextension` (1 line), the new `export_presets.cfg`, the new `data_folder.gd` and its `.uid`, 16 call sites in `main.gd`, `modes.gd`, `texts.gd`, `settings.gd`, `controls.gd` and `tests/smoke.gd`, and `local_home.gd` (3 lines).
- `driving-simulator/.gitignore` (4 lines) and `driving-simulator/README.md` (2 lines).
- The docs in section 9.
- `project/reviews/T-2326/android/`.
- The area is sim-platforms (`project/areas.yaml:706-720`).

**What it must not change:**
- Every Rust file, `Cargo.toml` and `Cargo.lock`. `build.rs:38-64` hashes them into the build id.
- `flake.nix` and `flake.lock`, `run.sh`, and `data/`, including the 38 recorded drives.
- The bridge's API and the messages.
- The Mac's game checks and their results.
- No tracked `.cargo/config.toml`: the linker is an environment variable, since a config file would hold a home path.

**The seam and the rest:**
- The seam is unchanged: the messages between the game and the simulation (`project/decisions/D-0166.md:35-36`). `DataFolder` is a game-side path rule. Godot is still known only to `godot-bridge` (`system-model.md:68-88`, rule 2).
- Data that would have to migrate: none.
- Blast radius: how the game finds its folders, which is limited to Android by the feature check, and the export settings. The Android build's id is the rustup compiler's, and its recordings play only in rustup builds. Rule 5 (`system-model.md:110-121`) already says a recording belongs to its build.

## 8. Performance and security

### Performance

- `DataFolder.path` is one string operation per file opened when a drive starts, never per frame. On the Mac it is the same call as today.
- Cost of the fingerprint runs: about 5.4 million simulated ticks per side, measured and projected before committing to it (4.2).
- The emulator takes 4 GB of RAM and 4 cores. Run it only when other lanes are quiet, with `caffeinate`.
- The debug `.so` keeps its debug information. The APK size is recorded and does not matter for the emulator.
- Frame times are not floor numbers (D-0166 outcome).

### Security and privacy

- No secret in a tracked file (`AGENTS.md:260-261`):
  - no keystore lines in `export_presets.cfg` (scanned, 3.4);
  - the debug keystore and the editor settings live in `$GH`, outside the repo;
  - only variable names are written down.
- No machine-specific detail in a tracked file: paths are written as `~/.local/…`, as the README does, with no host name and no IP.
- APKs, logcat and outputs stay in `$EVID`. The `.gitignore` guard covers `*.apk`, `*.aab`, `*.keystore` and `*.jks`.
- Downloads are checked against published sums: the Godot SHA-512, the Adoptium SHA-256, and rustup's own checks.
- The debuggable APK is never distributed. There are no store accounts, and the Google APIs image is not signed in to any account.
- adb and the emulator console listen on loopback only. `adb root` is used only on the emulator.
- The drives are synthetic, so no personal data is involved.

## 9. Pages and the handoff draft

Sizes are counted with `wc -m` today. A page's limit is 20,000 characters (`docs/tooling/documentation-rules.md:51`).

- **New `docs/driving-simulator/sim-platforms/README.md`** (capability; `track docs new`, `documentation-rules.md:36`), about 6-9k characters.
  - Platforms: macOS is current. On the Android emulator: what worked, with links.
  - Limits: an emulator draws with the Mac's GPU; exported data folders on Android only.
  - How the data seam and the presets work, and the build-id twin.
  - Boundaries.
  - Known gaps: real phones, data packed for phones, other platforms' exports. Each bullet ends `<!-- T-2113 -->`.
- **New `docs/driving-simulator/sim-platforms/android.md`** (guide), about 10-15k characters.
  - The tools table from section 2, with versions, folders, downloads, disk use, and "manual, outside the flake".
  - The setup, build, export, install and check commands.
  - The results: fingerprint verdicts, frame times with the note.
  - Blockers and fall-backs.
- **`docs/driving-simulator/sim-game/checks.md`** (17,289): one short paragraph under "Running a check" (`:40`). The smoke and drawing checks also run on the emulator through their presets, with a link. Re-read it first, because other tasks are editing it.
- **`docs/driving-simulator/sim-game/README.md`** (22,417 including front matter and generated blocks): rewrite "A game exported from Godot would find neither" (`:120-121`) to say Android reads the folders from the app's folder. Net growth must be zero or less.
- **`driving-simulator/README.md`** (19,237): the qualifier on `:56`, and a pinned-versions row (`:42-49`) "Rust for Android | rustc 1.98.1, rustup, target aarch64-linux-android | outside the nix shell, see the Android guide". The page stays under 20,000.
- **`driving-simulator/docs/architecture.md`** (2,190): a platforms line under "The pieces" (`:6-22`) and its known-gaps link.
- **Touch:** `track docs touch T-2326 tech` for the two new pages, `checks.md` and `sim-game/README.md`. Then `track build`, which regenerates the parts list in `docs/driving-simulator/README.md:35-44`.
- **Not touched:**
  - `system-model.md`, which is already over 20,000 characters and gets no rule change.
  - `modules.md`, which does not measure the game's scripts (`:43-45`).
  - `PROGRESS.md`, the slices' log, which no recent task adds to.

### Handoff draft

**What.** The game is exported for Android arm64 as a debug APK, with the bridge cross-compiled by a separate rustup Rust 1.98.1 outside the nix shell (D-0166's build tools). It is installed on Google's Android Emulator: the API 34 Google APIs arm64-v8a image, Hypervisor.Framework, the Mac's GPU.
- It starts and draws its menu.
- The smoke scene printed `SMOKE OK …`.
- The 38 recorded drives ran on the emulator through a cross-built `sim-headless`. They match the rustup Mac build tick for tick, with whole-state hashes every 60 ticks and at the end equal [or: first differing tick <t> in <drive>]. The nix Mac build matches every line but the final hash, which moves with the build id.
- Drawing ran at <n> frames per second at a cap of 60. These are not phone numbers.
- The game finds the folders beside its project through `game/data_folder.gd`, which on Android means the app's folder, where adb copies them. `local_home.gd` accepts an Android app's own folders.
- There are three Android presets, ETC2/ASTC import is on, and the `android.debug.arm64` library entry is added.
- New pages: the platforms page and the Android guide.

**How verified.** `$EVID/{setup,build,export,device,drives,frames,mac-before,mac-after}/`, `blockers.md`, `compare.txt`, the APK checks (zipalign 16 KB, aapt2, apksigner) and the ELF checks (LOAD 0x4000). The 21 screenless Mac checks were run before and after, plus the picture run.

**Skipped.**
- Real phones, the iPhone, the iPad, Windows and the web (T-2113).
- Store accounts, release builds and signing.
- Packing the data into the APK.
- A 16 KB-page emulator image.
- The window-only frame check `traffic_frames`.
- The Gradle route.
- Any fall-back bridge (only written down, if needed).
- Loading the device-recorded `smoke.replay` on the Mac, since no command-line loader exists.

## 10. Risks, and questions for the plan reviewer

### Risks

- **gdext on Android is experimental.** Its v0.5.5 ReadMe.md, line 99, says so, with issue #470. If it fails, A1 ends in a written blocker, and A2 still runs without gdext.
- **The emulator's Vulkan through MoltenVK may fail.** Godot then falls back to OpenGL ES 3. Frame times are vsync-capped.
- **The smoke's timing assertions** (`smoke.gd:62`, `:74`) depend on the emulator's speed.
- **The two compilers may differ in codegen.** The nix rustc may link a different LLVM. That would show in R1 against R0, not hide in the Android compare.
- **Disk at 39 GB free** while other lanes build. There is a check before every heavy step, and the `.tpz` is deleted once unpacked.
- **Memory pressure** from the emulator plus exports or builds.
- **The sandbox may refuse** Godot, Java or cargo writes. The session then runs the same command.
- **Another adb on the machine** may kill the server. Use one adb only, and `kill-server` at the end.
- **The Homebrew SDK may change** if someone runs `brew upgrade` mid-task. Revisions are recorded at the start, and nothing is upgraded.
- **Godot may rewrite `export_presets.cfg`.** The committed form is Godot's, after the scan.
- **Codex runs are limited:** two builder runs, plus up to five review rounds.

### Questions for the reviewer

1. Reuse the Homebrew SDK read-only, or use a dedicated SDK under `$T` (about 3.1 GB download and 9-10 GB more disk)?
2. Is the data seam acceptable as planned (`DataFolder`, 16 call sites, the Android branch in `local_home.gd`)? Or would you rather have an Android-only check scene, or data packed into the APK now?
3. Is the main-scene override per feature (2 lines in `project.godot`, 3 presets) right? Or would you rather have a user-argument switch in `main.gd`?
4. Cut lists every 60 ticks (5.4M ticks a side), or every 600 (0.54M) plus bisection?
5. Is rustup-Mac against rustup-Android, with nix-Mac against rustup-Mac reported separately, the right reading of "the same state fingerprints as on the Mac"?
6. Does D-0166's "the Android tools" cover a second Rust toolchain outside the nix shell? Or should a decision brief be raised before the README line changes?
7. API 34 (present) or API 36 (Godot 4.7.2's target SDK 36, `export_plugin.cpp:305`; a 1,872.7 MB image)? And should a 16 KB-page image run be added (`google_apis_ps16k`, about 1.8-1.9 GB)?
8. Keep the four `.gitignore` guard lines?

## Sources outside the repository, read for this plan

- Godot `4.7.2-stable`:
  - `main.cpp` `:1323-1339`, `:1768-1799`, `:1973-1976`, `:2069-2070`, `:2396-2398`, `:2492`, `:2648`, `:4077-4111`, `:4336`, `:5115-5135`
  - `SConstruct:272-278`, `:1101-1102`
  - `platform/android/export/export_plugin.cpp` `:304-305`, `:799-831`, `:927-984`, `:2713-2800`, `:3040-3153`, `:4361-4434`, `:4500`
  - `export_plugin.h:47-55`
  - `os_android.cpp:220-228`, `:471-477`, `:741-752`
  - `core/config/project_settings.cpp:266-287`, `:678-684`
  - `core/config/project_settings.h:265`
  - `platform/android/java/lib/src/main/java/org/godotengine/godot/GodotActivity.kt:96-130`
  - `GodotIO.java:162-163`
  - `io/StorageScope.kt` (`identifyStorageScope`)
  - `platform/android/java/app/src/main/AndroidManifest.xml:27-53`
  - `platform/android/java/app/config.gradle:3-16`
- godot-build-scripts, branch 4.7: `build-android/build.sh:10`, `:92-95`.
- godot-docs, branch 4.7: `tutorials/export/feature_tags.rst:153-224`.
- godot-rust book: `src/toolchain/export-android.md`. gdext `v0.5.5`: `ReadMe.md:99`.
- Release assets: `Godot_v4.7.2-stable_export_templates.tpz` (1,281,349,702 B).
- Adoptium API: Temurin 17 for mac aarch64.
- `static.rust-lang.org`: `dist/channel-rust-1.98.1.toml` and the component sizes.
- Google's `repository2-3.xml` and `sys-img/google_apis` index.
- developer.android.com: emulator acceleration (`-gpu` modes, Hypervisor.Framework).

## Repository files cited (first 16 hex of SHA-256)

```
c6c485c020233ca0  AGENTS.md
c6e2128a71fffb4f  flake.nix
ebcfc0f8c055d365  .cargo/config.toml
4baf46f3a3a74a04  project/tasks/T-2326.md
61afcb6407fcf292  project/work/T-2326.md
c630f526fbf98d3d  project/decisions/D-0166.md
583c99213a940493  project/tasks/T-2113.md
53b3d5727a968047  project/areas.yaml
ce7f63b6ec92684b  project/projects.yaml
6eec1ba424b76ffd  project/work/T-2087.md
d45133b703adc734  project/reviews/T-2151/baseline/baseline.py
993573035a6ab2ae  docs/tooling/documentation-rules.md
8d340d15bfc1dc7e  docs/driving-simulator/modules.md
d423c6f88957012a  docs/driving-simulator/system-model.md
cf820df51ff025c8  docs/driving-simulator/sim-game/README.md
7435acdb58dc8503  docs/driving-simulator/sim-game/checks.md
0a86f2678d44acb9  docs/driving-simulator/README.md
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
6e2c5e001fcef16a  driving-simulator/game/texts.gd
280163c7a42efb26  driving-simulator/game/settings.gd
534a6a315070a5cb  driving-simulator/game/controls.gd
ae326954f2b49a50  driving-simulator/game/tests/smoke.gd
1d111c229a078a76  driving-simulator/game/tests/drawing.gd
54c9c475580328af  driving-simulator/game/tests/traffic_frames.gd
3082db9976920926  driving-simulator/crates/godot-bridge/Cargo.toml
34eae3c00b08be08  driving-simulator/crates/godot-bridge/src/lib.rs
9712426fc0e0465d  driving-simulator/crates/sim-core/build.rs
b230bcb72349bcbf  driving-simulator/crates/sim-core/src/snapshot.rs
05ee9e4c31b0b1de  driving-simulator/crates/sim-core/src/lib.rs
8803f3c8afe3674d  driving-simulator/crates/sim-core/src/replay.rs
bfef682dd824b23e  driving-simulator/crates/sim-server/src/bin/sim-headless.rs
73d6cdf27ebd06dc  driving-simulator/crates/sim-server/src/scenario.rs
8f4cb072d3c2b7c8  driving-simulator/data/scenarios/district-contact.toml
5c9afb909d2ceab9  driving-simulator/local/godot-home/Library/Application Support/Godot/editor_settings-4.7.tres   (git-ignored)
```
